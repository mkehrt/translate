APP      := Translate
BUILD    := .build/release
BUNDLE   := build/$(APP).app
# Optional JSON file to open on launch: make run FILE=sample.json
FILE     ?=

.PHONY: all build app run clean

all: app

build:
	swift build -c release

app: build
	rm -rf $(BUNDLE)
	mkdir -p $(BUNDLE)/Contents/MacOS
	cp $(BUILD)/$(APP) $(BUNDLE)/Contents/MacOS/$(APP)
	printf '%s\n' \
	  '<?xml version="1.0" encoding="UTF-8"?>' \
	  '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
	  '<plist version="1.0"><dict>' \
	  '<key>CFBundleName</key><string>$(APP)</string>' \
	  '<key>CFBundleIdentifier</key><string>local.$(APP)</string>' \
	  '<key>CFBundleExecutable</key><string>$(APP)</string>' \
	  '<key>CFBundlePackageType</key><string>APPL</string>' \
	  '<key>LSMinimumSystemVersion</key><string>13.0</string>' \
	  '<key>NSHighResolutionCapable</key><true/>' \
	  '</dict></plist>' > $(BUNDLE)/Contents/Info.plist

run: app
ifeq ($(FILE),)
	open $(BUNDLE)
else
	open $(BUNDLE) --args $(abspath $(FILE))
endif

clean:
	rm -rf .build build
