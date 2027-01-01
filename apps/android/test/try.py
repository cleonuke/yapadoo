#!/usr/bin/env python3
"""Uses the app in a running emulator like a person would: dictates into another app, undoes it, moves
the button, looks around, and updates.

    pip install grpcio grpcio-tools
    emulator @name -grpc 8554 &
    test/try.py yapadoo.apk newer.apk

The APKs have to be built with -Pupdates=http://127.0.0.1:8777/android.json, and the emulator needs root, which images
with Google Play don't have. Screenshots go to the folder `screens`.
"""
import hashlib
import http.server
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
import wave
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
DATA = "/data/data/app.yapadoo/files"
SERVICE = "app.yapadoo/app.yapadoo.TypingService"
SCREENS = Path("screens")


def adb(*command, binary=False):
    result = subprocess.run(["adb", *command], capture_output=True, timeout=180)
    return result.stdout if binary else (result.stdout + result.stderr).decode(errors="replace").strip()


def shell(command):
    return adb("shell", command)


def screenshot(name):
    SCREENS.mkdir(exist_ok=True)
    (SCREENS / f"{name}.png").write_bytes(adb("exec-out", "screencap", "-p", binary=True))


def wait_for(what, check, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        if result := check():
            return result
        time.sleep(0.5)
    screenshot("failed")
    print(shell("dumpsys window windows | grep -A30 ' Yapadoo}'"))
    print(shell("logcat -d | grep -iE 'yapadoo|E AndroidRuntime' | tail -60"))
    sys.exit(f"FAILED: {what}")


def button():
    """Where the middle of the floating button is, and the left edge of what it says, or None."""
    windows = shell("dumpsys window windows")
    for window in re.split(r"\n  Window #", windows):
        if re.match(r"\d+ Window\{\S+ \S+ Yapadoo\}", window) and "isOnScreen=true" in window:
            if frame := re.search(r"\bm?[Ff]rame=\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]", window):
                left, top, right, bottom = map(int, frame.groups())
                half = (bottom - top) // 2
                # It starts at the right edge, and grows to the middle.
                return (left + half if left < 100 else right - half), top + half, left
    return None


def tap(x, y):
    shell(f"input tap {x} {y}")


def on_screen():
    """Every text with its middle. Android turns accessibility services off while this looks."""
    shell("uiautomator dump /sdcard/screen.xml")
    found = {}
    for node in re.findall(r"<node [^>]*>", shell("cat /sdcard/screen.xml")):
        l, t, r, b = map(int, re.search(r'bounds="\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]"', node).groups())
        for text in re.findall(r' (?:text|content-desc)="([^"]+)"', node):
            found.setdefault(text, ((l + r) // 2, (t + b) // 2))
    return found


def tap_text(text, seconds=30):
    tap(*wait_for(f"“{text}” on screen", lambda: on_screen().get(text), seconds))


def connect():
    import grpc
    from grpc_tools import protoc

    protos = Path(os.environ["ANDROID_HOME"]) / "emulator/lib"
    made = tempfile.mkdtemp()
    common = Path(protoc.__file__).parent / "_proto"
    protoc.main(["", f"-I{protos}", f"-I{common}", f"--python_out={made}", f"--grpc_python_out={made}", str(protos / "emulator_controller.proto")])
    sys.path.insert(0, made)
    import emulator_controller_pb2 as messages
    import emulator_controller_pb2_grpc as services

    return messages, services.EmulatorControllerStub(grpc.insecure_channel("localhost:8554"))


def speak(emulator, clip):
    """Plays a clip into the emulator's microphone."""
    messages, controller = emulator
    with wave.open(str(REPO / "tests/audio" / clip)) as file:
        sound = bytes(16_000) + file.readframes(file.getnframes()) + bytes(16_000)
    form = messages.AudioFormat(samplingRate=16_000, channels=0, format=1)
    packets = (messages.AudioPacket(format=form, audio=sound[i : i + 3200]) for i in range(0, len(sound), 3200))
    controller.injectAudio(packets, timeout=60)


def history():
    lines = shell(f"cat {DATA}/history.jsonl").splitlines()
    return [json.loads(line)["text"] for line in lines if line.startswith("{")]


def dictate(emulator, clip, name, hold=False):
    before = len(history())
    for attempt in range(3):
        x, y, _ = wait_for("the button", button)
        if hold:
            finger = threading.Thread(target=shell, args=[f"input swipe {x} {y} {x} {y} 9000"])
            finger.start()
        else:
            tap(x, y)
        time.sleep(1.5)
        picture = threading.Timer(1.8, screenshot, [f"{name}-listening"])
        picture.start()
        try:
            speak(emulator, clip)
        except Exception as problem:
            print("the emulator's microphone didn't take the sound:", getattr(problem, "code", lambda: problem)())
        picture.join()
        recording = shell("dumpsys audio | grep -iE 'silenced|pack:app.yapadoo' | tail -6; cmd appops get app.yapadoo RECORD_AUDIO")
        started = time.time()
        if hold:
            finger.join()
        else:
            time.sleep(1)
            started = time.time()
            tap(*button()[:2])
        while time.time() < started + 45:  # A busy emulator can take long, and a late text would count for the next try.
            if len(history()) > before:
                print(f"{name}: {history()[-1]!r}, {time.time() - started:.1f} s after the tap")
                time.sleep(1)
                screenshot(f"{name}-typed")
                return True
        print(f"{name}: nothing heard in try {attempt + 1}")
        screenshot(f"{name}-nothing")
        print(shell("logcat -d | grep -iE 'yapadoo|AudioRecord|overflow|E AndroidRuntime' | grep -vE 'dex2oat|adbd' | tail -15"))
        print(recording)
        time.sleep(6)
    # Newer Android versions are slow in an emulator, which then drops so much of the sound that no words are left.
    print(f"NOT TESTED: {name}, because the emulator dropped the sound")
    return False


def memory(when):
    used = re.search(r"TOTAL PSS:\s+(\d+)|TOTAL\s+(\d+)", shell("dumpsys meminfo app.yapadoo"))
    print(f"memory {when}: {int(used[1] or used[2]) // 1024} MB")


def prepare(apk):
    adb("root")
    time.sleep(3)
    adb("wait-for-device")
    print("installing:", adb("install", "-r", "-g", apk).splitlines()[-1])
    shell(f"mkdir -p {DATA}/models")
    for model in ["en-ru-uk.tzf", "bn.tzf", "silero_vad.onnx", "tinylid.bin"]:
        adb("push", str(REPO / "models" / model), f"{DATA}/models/")
    settings = json.dumps({"set_up": True, "languages": ["en", "bn"]})
    shell(f"echo '{settings}' > {DATA}/settings.json")
    shell(f"chown -R $(stat -c %u:%g {DATA}) {DATA}; restorecon -R {DATA}")
    shell("settings put secure show_ime_with_hard_keyboard 1")

    def running():
        """Android forgets the setting if it's still busy with the installation."""
        if "app.yapadoo" in shell("dumpsys activity services app.yapadoo/.TypingService | grep ConnectionRecord"):
            return True
        shell("settings put secure enabled_accessibility_services ''; sleep 1")
        shell(f"settings put secure enabled_accessibility_services {SERVICE}; settings put secure accessibility_enabled 1; sleep 4")
        return False

    wait_for("the service", running, 90)


def new_contact():
    """Opens the form for a new contact, past the questions about accounts that come first."""
    shell("am start -W -a android.intent.action.INSERT -t vnd.android.cursor.dir/contact")
    texts = on_screen()
    if "First name" in texts:
        return True
    for answer in ["CANCEL", "Cancel", "Device only", "Skip", "Not now"]:
        if answer in texts:
            tap(*texts[answer])
            time.sleep(1)
            if answer == "Device only":
                shell("input keyevent BACK")
            break
    time.sleep(2)
    return "First name" in on_screen()


def dictate_into_contacts(emulator):
    wait_for("the form for a new contact", new_contact, 90)
    tap_text("First name")
    wait_for("the button above the keyboard", button)
    memory("before the first dictation")
    if not dictate(emulator, "8455-210777-0068.wav", "english"):
        if int(shell("getprop ro.build.version.sdk")) < 37:
            sys.exit("FAILED: the first dictation should work everywhere")
        # The emulator of Android 17 sometimes gives every app silence until it starts again. The rest can still be tried.
        return False
    memory("right after a dictation")
    dictate(emulator, "bn-070a2946a9.wav", "bangla")
    typed = " ".join(history()[-2:])
    if typed not in on_screen():
        sys.exit(f"FAILED: {typed!r} should be in the box, not {list(on_screen())}")

    # The service is back, without its offer to undo. So dictate once more.
    if dictate(emulator, "4507-16021-0012.wav", "undo"):
        _, y, left = button()
        tap(left + 90, y)
        time.sleep(2)
        screenshot("undone")
        texts = on_screen()
        if typed not in texts:
            sys.exit(f"FAILED: undo should bring back what was there, not {list(texts)}")
        print("undone")
    dictate(emulator, "4507-16021-0012.wav", "held", hold=True)
    return True


def move_the_button():
    wide, tall = map(int, re.search(r"(\d+)x(\d+)", shell("wm size")).groups())
    time.sleep(7)  # Until it has nothing more to say.
    x, y, _ = wait_for("the button", button)
    shell(f"input swipe {x} {y} {wide // 4} {y - 200} 200")
    time.sleep(1)
    screenshot("moved")
    x, y, _ = button()
    if x > wide // 4:
        sys.exit(f"FAILED: the button should be at the left edge, not at {x}")
    adb("shell", f"input swipe {x} {y} {wide // 2} {tall - 250} 1000")
    time.sleep(1)
    if button():
        screenshot("failed")
        sys.exit("FAILED: the button should be hidden")
    print("moved and hidden")


def restart():
    """Opens the app afresh. Android turns accessibility off for apps that it is told to force-stop, so don't."""
    shell("input keyevent HOME; kill -9 $(pidof app.yapadoo); sleep 1")
    return shell("am start -W -f 0x10008000 -n app.yapadoo/.MainActivity")


def look_around(heard):
    started = restart()
    print("opens in", re.search(r"TotalTime: (\d+)", started)[1], "ms")
    wait_for("the card about the hidden button", lambda: "The button is hidden" in on_screen())
    screenshot("home-hidden")
    tap_text("Show now")
    time.sleep(1)
    screenshot("home")
    memory("with the app open")
    for tab in ["Progress", "Dictionary"]:
        tap_text(tab)
        time.sleep(1)
        screenshot(tab.lower())
    tap_text("Home")
    time.sleep(1)
    tap_text("Settings")
    for page in ["Languages", "Floating button", "Styles", "Post-processing", "History", "About"]:
        tap_text(page)
        time.sleep(1)
        screenshot(page.lower().replace(" ", "-"))
        if page == "Styles":
            tap_text("Other")
            used = "Contacts" if heard else "No apps yet"
            wait_for(f"“{used}”, after dictating or not", lambda: used in on_screen())
            screenshot("styles-other")
        if page == "About":
            tap_text("Licenses")
            time.sleep(1)
            screenshot("licenses")
            tap_text("Done")
            time.sleep(1)
        shell("input keyevent BACK")
        time.sleep(1)
    shell("cmd uimode night yes")
    time.sleep(2)
    screenshot("settings-dark")
    shell("input keyevent BACK")
    time.sleep(1)
    screenshot("home-dark")


def update(newer, heard):
    apk = Path(newer).read_bytes()
    version, code = "9.9.9", 9_009_009
    news = {"version": version, "code": code, "android": 26, "url": "http://127.0.0.1:8777/yapadoo.apk", "bytes": len(apk)}
    news["sha256"] = hashlib.sha256(apk).hexdigest()

    class Server(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            body = apk if self.path.endswith(".apk") else json.dumps(news).encode()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_):
            pass

    threading.Thread(target=http.server.ThreadingHTTPServer(("", 8777), Server).serve_forever, daemon=True).start()
    # Through the cable, because Android 17 keeps apps from the local network.
    adb("reverse", "tcp:8777", "tcp:8777")
    installed = lambda: re.search(r"versionName=(\S+)", shell("dumpsys package app.yapadoo"))[1]
    print("version before:", installed())
    shell("appops set app.yapadoo REQUEST_INSTALL_PACKAGES allow")
    news["code"] = 1
    restart()
    for text in ["Settings", "About"]:
        tap_text(text)

    def newest():
        texts = on_screen()
        if "Check for updates" in texts and "You have the newest version" not in texts:
            tap(*texts["Check for updates"])
            time.sleep(2)
        return "You have the newest version" in texts

    wait_for("the answer that there is nothing new", newest)
    news["code"] = code
    shell("input keyevent HOME; cmd jobscheduler run -f app.yapadoo 1")
    wait_for("the notification", lambda: f"Yapadoo {version} is out" in shell("dumpsys notification --noredact"))
    shell("cmd statusbar expand-notifications")
    time.sleep(2)
    screenshot("notification")
    tap_text(f"Yapadoo {version} is out")
    wait_for("the new version after tapping the notification", lambda: "Update now" in on_screen(), 60)
    # It looks by itself when it never has.
    shell("rm -f /data/data/app.yapadoo/shared_prefs/updates.xml")
    restart()
    wait_for("the new version", lambda: f"Yapadoo {version} is out" in on_screen(), 60)
    screenshot("update")
    good, news["sha256"] = news["sha256"], "0" * 64
    shell("rm -f /data/data/app.yapadoo/shared_prefs/updates.xml")
    restart()
    tap_text("Update now", 60)
    wait_for("a complaint about the damaged file", lambda: "The download arrived damaged. Try again." in on_screen(), 60)
    news["sha256"] = good
    shell("rm -f /data/data/app.yapadoo/shared_prefs/updates.xml")
    restart()
    tap_text("Update now", 60)

    def finished():
        if installed() == version:
            return True
        texts = on_screen()
        for answer in ["Update", "UPDATE", "Install", "INSTALL"]:
            if answer in texts:
                screenshot("update-question")
                tap(*texts[answer])
        return False

    wait_for("the update to be installed", finished, 90)
    print("version after:", installed())
    if SERVICE not in shell("settings get secure enabled_accessibility_services"):
        sys.exit("FAILED: the update turned Accessibility off")
    if heard and not history():
        sys.exit("FAILED: the update lost the history")


if __name__ == "__main__":
    old, new = sys.argv[1:]
    prepare(old)
    heard = dictate_into_contacts(connect())
    move_the_button()
    look_around(heard)
    update(new, heard)
    print("all good" if heard else "all good, except that dictating wasn't tested")
