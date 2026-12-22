# English: tray, menu bar, application menu, short messages and macOS permission texts.
# See main.ftl for how to write messages and comments.

# macOS permission prompt for Input Monitoring. Not shown by the app itself: the text is
# copied into build-aux/macos/<language>.lproj/InfoPlist.strings, and the system picks it by
# the system language. The two must match exactly (check K13).
macos-usage-input-monitoring = RoamKey needs Input Monitoring access to capture keyboard and mouse input and forward it to remote machines on your network.

# macOS permission prompt for Apple Events. Same rules as above.
macos-usage-apple-events = RoamKey uses Apple Events to deliver synthesized keyboard and mouse events to the system.
