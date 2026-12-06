import QtQuick
import Mosaic.Controls

// Numeric keypad: 1-9, then backspace / 0 / enter.
Grid {
    id: pad
    columns: 3
    spacing: 4

    signal digit(string d)
    signal backspace()
    signal submit()

    readonly property real keyWidth: (width - spacing * 2) / 3
    readonly property real keyHeight: 64

    Repeater {
        model: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "⌫", "0", "→"]

        delegate: Rectangle {
            id: key
            required property string modelData
            readonly property bool special: modelData === "⌫" || modelData === "→"

            width: pad.keyWidth
            height: pad.keyHeight
            color: area.pressed ? Theme.accent : (special ? "transparent" : Theme.chrome)

            // WP "tilt": the key sinks a little under the finger.
            scale: area.pressed ? 0.94 : 1.0
            Behavior on scale { NumberAnimation { duration: 80 } }

            Text {
                anchors.centerIn: parent
                text: key.modelData
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: key.special ? Theme.fontMedium : Theme.fontLarge
                font.weight: Font.Light
            }

            MouseArea {
                id: area
                anchors.fill: parent
                onClicked: {
                    if (key.modelData === "⌫") pad.backspace()
                    else if (key.modelData === "→") pad.submit()
                    else pad.digit(key.modelData)
                }
                onPressAndHold: if (key.modelData === "⌫") pad.backspace()
            }
        }
    }
}
