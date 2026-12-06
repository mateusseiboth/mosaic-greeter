use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        QmlFile::from("qml/Main.qml"),
        QmlFile::from("qml/LockClock.qml"),
        QmlFile::from("qml/PinPad.qml"),
        QmlFile::from("qml/ListPicker.qml"),
    ];
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Greeter").qml_files(files))
        .qt_module("Quick")
        .file("src/bridge.rs")
        .build();
}
