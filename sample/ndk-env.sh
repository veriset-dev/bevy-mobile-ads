# Android NDK ortamı (cargo-ndk olmadan): `source sample/ndk-env.sh`
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
_T="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/darwin-x86_64/bin"
export CC_aarch64_linux_android="$_T/aarch64-linux-android24-clang"
export CXX_aarch64_linux_android="$_T/aarch64-linux-android24-clang++"
export AR_aarch64_linux_android="$_T/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$_T/aarch64-linux-android24-clang"
export JAVA_HOME="${JAVA_HOME:-/opt/homebrew/opt/openjdk@17}"
