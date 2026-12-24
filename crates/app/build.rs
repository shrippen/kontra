// Builds the QML module `io.github.shrippen.kontra` (pages compiled into the binary) and the Rust
// bridge. Kante is loaded from its folder at run time (see main.rs), copied unchanged.
use cxx_qt_build::{CxxQtBuilder, QmlModule};

const PAGES: &[&str] = &[
    "qml/SetupPage.qml",
    "qml/Main.qml",
    "qml/LibraryPage.qml",
    "qml/LibraryTree.qml",
    "qml/LibraryTable.qml",
    "qml/LibraryToolbar.qml",
    "qml/LibrarySetlist.qml",
    "qml/AddPiecesMenu.qml",
    "qml/AddFolderDialog.qml",
    "qml/DownloadDialog.qml",
    "qml/GenerateDialog.qml",
    "qml/RenameDialog.qml",
    "qml/PracticePage.qml",
    "qml/BackingRows.qml",
    "qml/BarRoom.qml",
    "qml/ScrollRows.qml",
    "qml/TunerPage.qml",
    "qml/SettingsPage.qml",
    "qml/CalibrationBeat.qml",
    "qml/CountInBeat.qml",
    "qml/BetweenRuns.qml",
    "qml/TaskPrompt.qml",
    "qml/SummarySheet.qml",
    "qml/SummaryDetails.qml",
    "qml/SummaryLayer.qml",
    "qml/Texts.qml",
    "qml/LevelAdvice.qml",
    "qml/ProgressPage.qml",
    "qml/StartPage.qml",
    "qml/Mixer.qml",
    "qml/MixerCard.qml",
    "qml/MixerLayer.qml",
    "qml/HeaderScrollBar.qml",
    "qml/CountKpi.qml",
    "qml/DayAge.qml",
    "qml/HintTip.qml",
    "qml/ExercisePage.qml",
    "qml/QuizPage.qml",
    "qml/EarPage.qml",
    "qml/BackingAlign.qml",
    "qml/ConnectionChoice.qml",
    "qml/InstrumentChoice.qml",
    "qml/TuningChoice.qml",
    "qml/SongSources.qml",
    "qml/LearnPage.qml",
    "qml/LessonPage.qml",
    "qml/LessonBlock.qml",
    "qml/LessonVideo.qml",
    "qml/GlossaryPage.qml",
    "qml/ReviewPage.qml",
    "qml/TermTip.qml",
    "qml/GoalLine.qml",
    "qml/CentsTip.qml",
    "qml/GlossaryReturn.qml",
    "qml/PieceOpener.qml",
    "qml/NoteBar.qml",
    "qml/InputStatus.qml",
    "qml/NavSeparator.qml",
    "qml/DrawerFocus.qml",
    "qml/CollapseBack.qml",
    "qml/PageFocusName.qml",
    "qml/NotationStaff.qml",
    "qml/TabStaff.qml",
    "qml/PracticeFooter.qml",
    "qml/NotesArea.qml",
    "qml/SidebarInset.qml",
    "qml/SidebarPalette.qml",
    "qml/DensityHint.qml",
    "qml/CourseFolderStatus.qml",
    "qml/UpdateNotice.qml",
    "qml/SongMap.qml",
    "qml/CallResponse.qml",
    "qml/TabCover.qml",
    "qml/LlmSettings.qml",
    "qml/KeysGroup.qml",
    "qml/KeysList.qml",
    "qml/CacheSettings.qml",
    "qml/AboutSettings.qml",
    "qml/KeysDialog.qml",
    "qml/BassParts.qml",
    "qml/WeekBars.qml",
    "qml/PieceWish.qml",
    "qml/DailyRound.qml",
    "qml/DailyBar.qml",
    "qml/DailyCard.qml",
];

fn main() {
    let mut builder =
        CxxQtBuilder::new_qml_module(QmlModule::new("io.github.shrippen.kontra").qml_files(PAGES))
            .files(["src/bridge.rs", "src/translator.rs", "src/qt_env.rs"])
            .crate_include_root(Some("cpp".into()))
            .cpp_file("cpp/translator.cpp")
            .cpp_file("cpp/qt_env.cpp");
    // QML reload without restart (KONTRA_LIVE_QML) is a development tool: debug builds only.
    if std::env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some() {
        builder = builder
            .files(["src/live_qml.rs"])
            .cpp_file("cpp/live_qml.cpp");
    }
    builder.build();
}
