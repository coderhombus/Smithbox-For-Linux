SHELL := /usr/bin/env bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := build

DOTNET ?= dotnet
SOLUTION ?= Smithbox.sln
RELEASE_PROJECT ?= Smithbox.Release/Smithbox.Release.csproj
VULKAN_PROJECT ?= src/Smithbox.Vulkan/Smithbox.Vulkan.csproj
OPENGL_PROJECT ?= src/Smithbox.OpenGL/Smithbox.OpenGL.csproj
TEST_PROJECT ?= src/Smithbox.Tests/Smithbox.Tests.csproj
CONFIG ?= Release-linux
# Linux arm64 port: x64 or arm64, the machine's own by default (arm64 on Asahi Linux on Apple Silicon)
HOST_MACHINE := $(shell uname -m)
LINUX_ARCH ?= $(if $(filter aarch64 arm64,$(HOST_MACHINE)),arm64,x64)
LINUX_RID := linux-$(LINUX_ARCH)
PUBLISH_DIR ?= $(LINUX_RID)
ARTIFACT_ROOT ?= artifacts/package
PACKAGING_DIR ?= scripts/packaging
PACKAGE_RELEASE ?= 1

# macOS port: the Apple Silicon build (cross-builds from Linux; packaging needs a Mac)
MACOS_CONFIG ?= Release-osx
MACOS_RID ?= osx-arm64
MACOS_PUBLISH_DIR ?= osx-arm64

VERSION := $(shell sed -n 's/.*<Version>\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' src/Version.props | head -n1)
TARBALL := $(ARTIFACT_ROOT)/tarball/Smithbox-$(VERSION)-$(PACKAGE_RELEASE)-$(LINUX_RID).tar.gz

export PUBLISH_CONFIGURATION := $(CONFIG)
export SMITHBOX_LINUX_ARCH := $(LINUX_ARCH)
export LINUX_RID
export ARTIFACT_ROOT
export PACKAGE_RELEASE
export PUBLISH_DIR := $(abspath $(PUBLISH_DIR))
export MACOS_PUBLISH_DIR := $(abspath $(MACOS_PUBLISH_DIR))

.PHONY: help native native-offline restore build build-debug run run-opengl publish publish-clean test clean \
	clobber tarball package package-deb package-rpm package-pacman package-appimage package-flatpak \
	native-macos publish-macos package-macos test-macos test-oodle-compat

help:
	@printf '%s\n' \
		'Smithbox for Linux - build & packaging' \
		'' \
		'Targets:' \
		'  make native           Build/fetch the Linux native libraries (NavGen, Oodle bridges, vgmstream)' \
		'  make build            native + build the Vulkan and OpenGL apps (default)' \
		'  make run              Run the Vulkan build' \
		'  make run-opengl       Run the OpenGL build' \
		'  make test             Run the unit tests' \
		'  make publish          Assemble the release folder in ./linux-x64 or ./linux-arm64 (with the launcher)' \
		'  make tarball          Portable tarball of the program folder' \
		'  make package          All Linux packages (deb/rpm/pacman/appimage/flatpak)' \
		'  make package-deb | package-rpm | package-pacman | package-appimage | package-flatpak' \
		'' \
		'macOS (Apple Silicon):' \
		'  make native-macos     Fetch MoltenVK; on a Mac also build libNavGen and libSmithboxOodleCompat' \
		'  make publish-macos    Assemble the macOS program folder in ./osx-arm64 (works on Linux too)' \
		'  make package-macos    Smithbox.app as .dmg and .zip (on a Mac: needs codesign, hdiutil)' \
		'  make test-macos       Run the unit tests on a Mac' \
		'  make test-oodle-compat  Test the Oodle-compatible library (on x86-64 Linux also against real Oodle)' \
		'' \
		'  make clean            Clean build outputs' \
		'  make clobber          clean + remove publish/artifacts/native build folders' \
		'' \
		'Variables:' \
		'  CONFIG=Release-linux          Debug-linux | Release-linux' \
		'  LINUX_ARCH=x64                x64 | arm64 (e.g. Asahi Linux); the build machine'"'"'s by default' \
		'  PUBLISH_DIR=linux-x64         Release folder (linux-arm64 for arm64)' \
		'  ARTIFACT_ROOT=artifacts/package' \
		'  PACKAGE_RELEASE=1             Linux release number of this Smithbox version' \
		'' \
		'native needs cmake, a C++ compiler, git, curl and unzip; without network use "make native-offline".' \
		'On arm64 native also needs pkg-config and GTK 3'"'"'s development files (Arch Linux ARM: gtk3).' \
		'Packaging needs dpkg-deb, rpmbuild, makepkg, appimagetool or flatpak-builder respectively.'

# Native pieces with no NuGet package (scripts/build-native.sh). Skipped with a warning when cmake or a compiler is
# missing, so a plain build still works; the features that need them then report as unavailable.
native:
	@if command -v cmake >/dev/null && command -v c++ >/dev/null; then \
		scripts/build-native.sh; \
	else \
		echo "warning: cmake or a C++ compiler is missing; skipping native libraries (scripts/build-native.sh)" >&2; \
	fi

native-offline:
	scripts/build-native.sh --offline

LINUX_PROPS := -p:SmithboxLinuxRid=$(LINUX_RID)

restore:
	$(DOTNET) restore "$(VULKAN_PROJECT)" -p:Configuration="$(CONFIG)" $(LINUX_PROPS)
	$(DOTNET) restore "$(OPENGL_PROJECT)" -p:Configuration="$(CONFIG)" $(LINUX_PROPS)

build: native
	$(DOTNET) build "$(VULKAN_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS)
	$(DOTNET) build "$(OPENGL_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS)

build-debug:
	$(MAKE) build CONFIG=Debug-linux

run:
	$(DOTNET) run --project "$(VULKAN_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS)

run-opengl:
	$(DOTNET) run --project "$(OPENGL_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS)

publish: native
	rm -rf "$(PUBLISH_DIR)"
	$(DOTNET) build "$(RELEASE_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS) -p:ReleaseDir="$(PUBLISH_DIR)/"
	install -m 0755 "$(PACKAGING_DIR)/smithbox-launcher.sh" "$(PUBLISH_DIR)/smithbox"
	@echo "Release folder: $(PUBLISH_DIR) (start it with $(PUBLISH_DIR)/smithbox)"

publish-clean:
	rm -rf "$(PUBLISH_DIR)"

test:
	$(DOTNET) test "$(TEST_PROJECT)" -c "$(CONFIG)" $(LINUX_PROPS)

# A portable tarball of the program folder, with one top-level Smithbox/ folder
tarball:
	@[ -x "$(PUBLISH_DIR)/smithbox" ] || { echo "Run 'make publish' first" >&2; exit 1; }
	mkdir -p "$(dir $(TARBALL))"
	tar -C "$(dir $(PUBLISH_DIR))" --transform 's|^$(notdir $(PUBLISH_DIR))|Smithbox|' \
		--exclude='oo2core_*' -czf "$(TARBALL)" "$(notdir $(PUBLISH_DIR))"
	@echo "Built $(TARBALL)"

native-macos:
	scripts/build-native-macos.sh

publish-macos: native-macos
	rm -rf "$(MACOS_PUBLISH_DIR)"
	$(DOTNET) build "$(RELEASE_PROJECT)" -c "$(MACOS_CONFIG)" -p:RuntimeIdentifier="$(MACOS_RID)" \
		-p:ReleaseDir="$(MACOS_PUBLISH_DIR)/"
	@echo "macOS program folder: $(MACOS_PUBLISH_DIR) (make package-macos turns it into Smithbox.app, on a Mac)"

package-macos:
	bash "$(PACKAGING_DIR)/package-macos.sh"

test-macos:
	$(DOTNET) test "$(TEST_PROJECT)" -c "$(MACOS_CONFIG)"

# The Oodle-compatible library (src/native/OodleCompat/tests/README.md): decodes the committed vectors and checks
# the stored writer; on x86-64 Linux also cross-checks both ways against the bundled real Oodle 2.9.
OODLE_COMPAT_BUILD := build/oodle-compat-test
test-oodle-compat:
	cmake -S src/native/OodleCompat -B "$(OODLE_COMPAT_BUILD)" -DCMAKE_BUILD_TYPE=Release \
		-DSMITHBOX_OODLE_COMPAT_TESTS=ON >/dev/null
	cmake --build "$(OODLE_COMPAT_BUILD)" --parallel
	"$(OODLE_COMPAT_BUILD)/checkvec" src/native/OodleCompat/tests/vectors
	scripts/ci/oodle-crosscheck.sh "$(OODLE_COMPAT_BUILD)"

clean:
	$(DOTNET) clean "$(VULKAN_PROJECT)" -c "$(CONFIG)" || true
	$(DOTNET) clean "$(OPENGL_PROJECT)" -c "$(CONFIG)" || true
	@find . \
		\( -path './.git' -o -path './.venv' \) -prune -o \
		-type d \( -name bin -o -name obj \) -print0 | xargs -0r rm -rf

clobber: clean
	rm -rf "$(PUBLISH_DIR)" "$(MACOS_PUBLISH_DIR)" artifacts build Smithbox.Release/Output

package-deb:
	bash "$(PACKAGING_DIR)/package-deb.sh"

package-rpm:
	bash "$(PACKAGING_DIR)/package-rpm.sh"

package-pacman:
	bash "$(PACKAGING_DIR)/package-pacman.sh"

package-appimage:
	bash "$(PACKAGING_DIR)/package-appimage.sh"

package-flatpak:
	bash "$(PACKAGING_DIR)/package-flatpak.sh"

package:
	$(MAKE) package-deb
	$(MAKE) package-rpm
	$(MAKE) package-pacman
	$(MAKE) package-appimage
	$(MAKE) package-flatpak
