import QtQuick
import Mosaic.Controls
import QtQuick.Window
import Mosaic.Greeter

Window {
    id: win
    // 1080x2400 at scale 2.5 = 432x960 logical, the size of the lisa screen.
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "mosaic-greeter"

    Greeter {
        id: greeter
        onLoginSucceeded: Qt.quit()
        onLoginRejected: (message) => { status.text = message; signIn.shake(); signIn.clearPin() }
        onLoginFailed: (message) => { status.text = message; signIn.clearPin() }
    }

    // ------------------------------------------------------------------
    // Sign-in page: lives under the lock screen and shows as it slides up.
    Item {
        id: signIn
        anchors.fill: parent
        opacity: Math.min(1, -lock.y / (win.height * 0.6))

        function clearPin() { pinField.text = "" }

        // The window colour, also for grabToImage() (it leaves the window out).
        Rectangle { anchors.fill: parent; color: Theme.background }
        function shake() { shakeAnim.restart() }
        function submit() {
            if (pinField.text.length === 0 || greeter.busy) return
            status.text = ""
            greeter.login(pinField.text)
        }

        // WP indeterminate progress: dots running across the top edge.
        Item {
            id: progress
            width: parent.width
            height: 4
            y: 6
            visible: greeter.busy
            Repeater {
                model: 5
                Rectangle {
                    id: dot
                    required property int index
                    width: 4; height: 4
                    color: Theme.accent
                    SequentialAnimation on x {
                        running: progress.visible
                        loops: Animation.Infinite
                        PauseAnimation { duration: dot.index * 120 }
                        NumberAnimation { from: -10; to: win.width * 0.4; duration: 500; easing.type: Easing.OutQuad }
                        NumberAnimation { to: win.width * 0.6; duration: 700 }
                        NumberAnimation { to: win.width + 10; duration: 500; easing.type: Easing.InQuad }
                        PauseAnimation { duration: (4 - dot.index) * 120 + 300 }
                    }
                }
            }
        }

        Column {
            id: form
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            y: parent.height * 0.12
            spacing: Theme.pageMargin

            transform: Translate { id: shakeX }
            SequentialAnimation {
                id: shakeAnim
                loops: 2
                NumberAnimation { target: shakeX; property: "x"; to: 14; duration: 50 }
                NumberAnimation { target: shakeX; property: "x"; to: -14; duration: 80 }
                NumberAnimation { target: shakeX; property: "x"; to: 0; duration: 50 }
            }

            // User: avatar with initial + name. Tap to switch if there is more than one.
            Row {
                spacing: 14
                Rectangle {
                    width: 64; height: 64; radius: 32
                    color: Theme.accent
                    Text {
                        anchors.centerIn: parent
                        text: (greeter.users[greeter.userIndex] || "?").charAt(0).toUpperCase()
                        color: "#ffffff"
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontLarge
                        font.weight: Font.Light
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: greeter.users[greeter.userIndex] || ""
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMedium
                    MouseArea {
                        anchors.fill: parent
                        enabled: greeter.users.length > 1
                        onClicked: userPicker.show()
                    }
                }
            }

            Text {
                text: "PIN"
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }

            Rectangle {
                width: parent.width
                height: 48
                color: "transparent"
                border.color: pinField.activeFocus ? Theme.accent : Theme.subtle
                border.width: 2

                TextInput {
                    id: pinField
                    anchors.fill: parent
                    anchors.margins: 10
                    verticalAlignment: TextInput.AlignVCenter
                    echoMode: TextInput.Password
                    passwordCharacter: "●"
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMedium
                    font.letterSpacing: 6
                    // Physical/USB keyboards: Enter submits.
                    onAccepted: signIn.submit()
                    focus: lock.y < 0
                }
            }

            Text {
                id: status
                width: parent.width
                wrapMode: Text.Wrap
                color: Theme.error
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
                visible: text.length > 0
            }

            // Session selector.
            Column {
                spacing: 2
                Text {
                    text: "sessão"
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
                Text {
                    text: (greeter.sessions[greeter.sessionIndex] || "nenhuma sessão encontrada") + "  ⌄"
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMedium
                    MouseArea {
                        anchors.fill: parent
                        anchors.margins: -10
                        enabled: greeter.sessions.length > 0
                        onClicked: sessionPicker.show()
                    }
                }
            }

            Text {
                visible: greeter.mock
                text: "modo teste (sem greetd) · PIN 1234"
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
        }

        PinPad {
            anchors {
                left: parent.left; right: parent.right; bottom: parent.bottom
                margins: Theme.pageMargin
            }
            onDigit: (d) => { pinField.text += d; status.text = "" }
            onBackspace: pinField.text = pinField.text.slice(0, -1)
            onSubmit: signIn.submit()
        }
    }

    // ------------------------------------------------------------------
    // Lock screen: clock over the accent color, drag up to reveal sign-in.
    Rectangle {
        id: lock
        width: win.width
        height: win.height
        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.darker(Theme.accent, 1.6) }
            GradientStop { position: 1.0; color: Qt.darker(Theme.accent, 3.5) }
        }

        LockClock {
            anchors {
                left: parent.left; bottom: parent.bottom
                leftMargin: Theme.pageMargin; bottomMargin: win.height * 0.14
            }
        }

        NumberAnimation on y {
            id: settle
            running: false
            duration: 250
            easing.type: Easing.OutCubic
        }
        function slideTo(target) { settle.to = target; settle.restart() }

        MouseArea {
            anchors.fill: parent
            drag.target: lock
            drag.axis: Drag.YAxis
            drag.minimumY: -win.height
            drag.maximumY: 0
            property real pressY

            onPressed: (m) => { settle.stop(); pressY = m.y }
            onReleased: lock.slideTo(lock.y < -win.height * 0.2 ? -win.height : 0)
            // A tap makes the lock screen hop, hinting that it slides up (WP behaviour).
            onClicked: if (Math.abs(lock.y) < 2) hop.restart()
        }

        SequentialAnimation {
            id: hop
            NumberAnimation { target: lock; property: "y"; to: -win.height * 0.08; duration: 150; easing.type: Easing.OutQuad }
            NumberAnimation { target: lock; property: "y"; to: 0; duration: 350; easing.type: Easing.OutBounce }
        }
    }

    // Any key on the lock screen goes straight to sign-in.
    Item {
        focus: lock.y === 0
        Keys.onPressed: lock.slideTo(-win.height)
    }

    // Back to the lock screen after a minute without input on sign-in.
    Timer {
        id: idle
        interval: 60000
        running: lock.y < 0 && !greeter.busy && !sessionPicker.open && !userPicker.open
        onTriggered: { signIn.clearPin(); status.text = ""; lock.slideTo(0) }
    }

    // Development: `--screenshots=<dir>` saves lock.png, signin.png and
    // picker.png, then quits. Works with QT_QPA_PLATFORM=offscreen.
    Timer {
        id: shots
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 900
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const names = ["lock", "signin", "picker"]
            if (step >= names.length) { Qt.quit(); return }
            const name = names[step]
            win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + name + ".png"))
            if (step === 0) lock.slideTo(-win.height)
            if (step === 1) sessionPicker.show()
            step++
        }
    }

    ListPicker {
        id: sessionPicker
        anchors.fill: parent
        title: "escolha a sessão"
        model: greeter.sessions
        currentIndex: greeter.sessionIndex
        onPicked: (i) => greeter.sessionIndex = i
    }

    ListPicker {
        id: userPicker
        anchors.fill: parent
        title: "escolha o usuário"
        model: greeter.users
        currentIndex: greeter.userIndex
        onPicked: (i) => greeter.userIndex = i
    }
}
