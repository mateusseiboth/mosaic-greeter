import QtQuick
import Mosaic.Controls

// Full-screen picker in the WP "ListPicker" style: small upper-case header,
// big lower-case items, the current one in the accent color. Items swing in
// like a turnstile when it opens.
Rectangle {
    id: picker
    color: Theme.background
    visible: opacity > 0
    opacity: open ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: 120 } }

    property bool open: false
    property string title
    property var model: []
    property int currentIndex: 0

    signal picked(int index)

    function show() { open = true; list.positionViewAtIndex(currentIndex, ListView.Contain) }
    function hide() { open = false }

    // Swallow taps so they don't reach the page below.
    MouseArea { anchors.fill: parent }

    Text {
        id: header
        x: Theme.pageMargin
        y: Theme.pageMargin * 2
        text: picker.title.toUpperCase()
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
        font.weight: Font.DemiBold
    }

    ListView {
        id: list
        anchors {
            top: header.bottom; topMargin: Theme.pageMargin
            left: parent.left; right: parent.right; bottom: parent.bottom
        }
        model: picker.model
        clip: true

        delegate: Item {
            id: row
            required property string modelData
            required property int index

            width: ListView.view.width
            height: 64

            transform: Rotation {
                id: swing
                origin.x: 0
                origin.y: row.height / 2
                axis { x: 0; y: 1; z: 0 }
                angle: picker.open ? 0 : -80
                Behavior on angle {
                    SequentialAnimation {
                        PauseAnimation { duration: row.index * 35 }
                        NumberAnimation { duration: 260; easing.type: Easing.OutQuart }
                    }
                }
            }

            Text {
                x: Theme.pageMargin
                anchors.verticalCenter: parent.verticalCenter
                text: row.modelData.toLowerCase()
                color: row.index === picker.currentIndex ? Theme.accent : Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontLarge
                font.weight: Font.Light
                scale: tap.pressed ? 0.96 : 1
                transformOrigin: Item.Left
            }

            MouseArea {
                id: tap
                anchors.fill: parent
                onClicked: {
                    picker.picked(row.index)
                    picker.hide()
                }
            }
        }
    }

    Keys.onEscapePressed: hide()
}
