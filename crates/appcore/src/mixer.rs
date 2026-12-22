//! The mixer's settings as the player's gains (LH-WIE-03, LH-EIN-08, LH-EIN-17).

use crate::fx_plugins::Plugins;
use crate::{instrument_from, standby, Settings};
use kontra_model::ChainSpec;
use kontra_session::{Gains, Limit, Shaping};

/// The mixer's volumes for the player; monitoring off mutes the input.
pub(crate) fn gains(settings: &Settings, plugins: &Plugins) -> Gains {
    let volume = |v: f64| v.clamp(0.0, 1.0) as f32;
    Gains {
        click: volume(settings.metronome_volume),
        tone: volume(settings.tone_volume),
        backing: volume(settings.backing_volume),
        drums: volume(settings.drums_volume),
        bass: volume(settings.bass_volume),
        monitor: if settings.monitor {
            volume(settings.monitor_volume)
        } else {
            0.0
        },
        // The shaper clamps the ranges itself.
        shaping: Shaping {
            low_db: settings.monitor_low_db as f32,
            mid_db: settings.monitor_mid_db as f32,
            high_db: settings.monitor_high_db as f32,
            compress: settings.monitor_compress as f32,
            warmth: settings.monitor_warmth as f32,
            chain: settings.monitor_chain,
            limit: if settings.monitor_limit {
                Limit::On
            } else {
                Limit::Off
            },
            bands: instrument_from(settings).tone_bands(),
        },
        plugins: Some(plugins.bank(settings)),
    }
}

/// Ear training plays its prompts as tones at the "Vorspielen" volume (round 8).
pub(crate) fn ear_gains(settings: &Settings, plugins: &Plugins) -> Gains {
    Gains {
        tone: settings.prompt_volume.clamp(0.0, 1.0) as f32,
        ..gains(settings, plugins)
    }
}

impl crate::Core {
    /// Changes the mixer (volumes, monitoring) and saves; a running practice hears it at once.
    /// Returns a hint when monitoring is on but cannot work.
    pub fn remix(&mut self, change: impl FnOnce(&mut Settings)) -> Option<String> {
        let was_on = self.settings.monitor;
        let passed = self.tuner_monitor().is_some();
        self.update_settings(change);
        let gains = gains(&self.settings, &self.plugins);
        if let Some(live) = self.live.as_mut() {
            live.practice_mut().set_gains(gains);
        }
        if let Some(live_ear) = self.live_ear.as_mut() {
            live_ear.set_gains(ear_gains(&self.settings, &self.plugins));
        }
        self.remix_standby();
        // The tuner's output opens or closes with "Bass hören" (only on a cable input); on
        // devices the app keeps open it stays, the gains carry the switch.
        if self.tuner.is_some() && passed != self.tuner_monitor().is_some() {
            let _ = self.start_tuner();
        }
        let change = if !was_on && self.settings.monitor {
            // Look for the input at once, not at the next retry.
            self.wake_standby();
            standby::MixerChange::MonitorOn
        } else {
            standby::MixerChange::Other
        };
        self.monitor_hint().or_else(|| self.standby_hint(change))
    }

    /// Monitoring is on, but the running practice or tuner cannot pass the bass to its output:
    /// the devices run at different rates.
    pub(crate) fn monitor_hint(&self) -> Option<String> {
        if !self.settings.monitor {
            return None;
        }
        let unheard = match (self.live.as_ref(), self.tuner.as_ref()) {
            (Some(live), _) => !live.can_monitor() && !live.output_is_silent,
            // The tuner plays only a cable input (`tuner_monitor`).
            (None, Some(tuner)) => {
                let asked = self.tuner_monitor().is_some();
                asked && !tuner.is_monitoring() && !tuner.output_is_silent()
            }
            (None, None) => false,
        };
        unheard.then(|| self.tr("hint.monitor.rate", &[]))
    }

    /// "Neutral": no shaping and no effects, the limiter on (it protects, it does not colour).
    /// Returns a hint as `remix` does.
    pub fn neutral_shaping(&mut self) -> Option<String> {
        // A plugin still loading to be added would come back into the neutral chain.
        self.plugins.adding = None;
        self.remix(|s| {
            s.monitor_low_db = 0.0;
            s.monitor_mid_db = 0.0;
            s.monitor_high_db = 0.0;
            s.monitor_compress = 0.0;
            s.monitor_warmth = 0.0;
            s.monitor_chain = ChainSpec::EMPTY;
            s.plugins.clear();
            s.monitor_limit = true;
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Core, InputKind, QaOptions, UiEvent};
    use std::path::PathBuf;

    /// The null output's rate, and one that differs.
    const OUTPUT_RATE: u32 = 48_000;
    const OTHER_RATE: u32 = 44_100;

    /// A core with the null output and a silent recording at `rate` as its cable input.
    fn core(name: &str, rate: u32) -> (Core, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kontra-mixer-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let settings = serde_json::json!({ "output_device": "kontra:null" });
        let _ = std::fs::write(dir.join("settings.json"), settings.to_string());
        let take = dir.join("take.wav");
        kontra_session::write_mono_wav(&take, &vec![0.0; rate as usize], rate).unwrap();
        let qa = QaOptions {
            input_file: Some(take),
            laptop_jack: false,
        };
        (Core::new(&dir, qa), dir)
    }

    /// The messages of the next tick.
    fn told(core: &mut Core) -> Vec<String> {
        let messages = core.tick().into_iter().filter_map(|e| match e {
            UiEvent::Message(text) => Some(text),
            _ => None,
        });
        messages.collect()
    }

    /// 22.12.: the tuner stayed silent at different rates and did not say why.
    #[test]
    fn a_tuner_start_names_the_rates() {
        let (mut core, dir) = core("start", OTHER_RATE);
        core.update_settings(|s| s.monitor = true);
        core.start_tuner().unwrap();
        assert_eq!(told(&mut core), [core.tr("hint.monitor.rate", &[])]);
        assert!(told(&mut core).is_empty(), "once, not every tick");

        // A new choice of strings restarts the tuner: nothing new to say.
        core.start_tuner().unwrap();
        assert!(told(&mut core).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn switching_monitoring_on_names_the_rates() {
        let (mut core, dir) = core("switch", OTHER_RATE);
        core.start_tuner().unwrap();
        assert!(told(&mut core).is_empty(), "monitoring is off");
        let hint = core.remix(|s| s.monitor = true);
        assert_eq!(hint, Some(core.tr("hint.monitor.rate", &[])));
        assert!(told(&mut core).is_empty(), "told once");
        assert_eq!(core.remix(|s| s.monitor = false), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_heard_tuner_says_nothing() {
        let (mut core, dir) = core("same", OUTPUT_RATE);
        assert_eq!(core.remix(|s| s.monitor = true), None);
        core.start_tuner().unwrap();
        assert!(told(&mut core).is_empty());
        assert_eq!(core.remix(|s| s.monitor_volume = 0.5), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// No rates to blame: a microphone is never played, a missing output is another fault.
    #[test]
    fn an_unplayed_tuner_says_nothing() {
        let (mut core, dir) = core("silent", OTHER_RATE);
        core.update_settings(|s| {
            s.monitor = true;
            s.input_kind = InputKind::Microphone;
        });
        core.qa.laptop_jack = false;
        core.start_tuner().unwrap();
        assert!(told(&mut core).is_empty(), "microphone");
        core.stop_tuner();

        core.update_settings(|s| {
            s.input_kind = InputKind::Line;
            s.output_device = Some("kontra-test:no-such-output".into());
        });
        core.start_tuner().unwrap();
        assert!(told(&mut core).is_empty(), "no output");
        assert_eq!(core.remix(|s| s.monitor_volume = 0.5), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
