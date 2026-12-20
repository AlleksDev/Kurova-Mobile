# Android ARM64, invocado desde PowerShell 7.
$ErrorActionPreference='Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (!$env:ANDROID_HOME -or !$env:NDK_HOME -or !$env:JAVA_HOME) {throw 'Configura ANDROID_HOME, NDK_HOME y JAVA_HOME'}
    $env:NO_COLOR='true'
    $env:KUROVA_TAURI_CLI=Join-Path $PWD 'target/tools/node_modules/@tauri-apps/cli/tauri.js'
    if (!(Test-Path $env:KUROVA_TAURI_CLI)) {
        npm.cmd install --prefix target/tools @tauri-apps/cli@2.13.1 --no-audit --no-fund
        if ($LASTEXITCODE) {throw 'No se pudo instalar Tauri'}
    }
    $archive=Join-Path $PWD 'target/tools/sqlcipher-4.22.0.aar'
    if (!(Test-Path $archive)) {
        Invoke-WebRequest https://repo.maven.apache.org/maven2/net/zetetic/sqlcipher-android/4.22.0/sqlcipher-android-4.22.0.aar -OutFile $archive
    }
    if ((Get-FileHash $archive).Hash -ne 'A3E7A7B853436FB00114B27E3E61724B1FE8DC67A03CDC24F62047D235839615') {throw 'AAR de SQLCipher no verificado'}
    tar -xf $archive -C target/tools jni/arm64-v8a/libsqlcipher.so
    if ($LASTEXITCODE) {throw 'Falta libsqlcipher.so'}
    $env:SQLCIPHER_LIB_DIR=Join-Path $PWD 'target/tools/jni/arm64-v8a'
    Push-Location ui
    try {trunk build; if ($LASTEXITCODE) {throw 'Error WASM'}} finally {Pop-Location}
    node $env:KUROVA_TAURI_CLI android build --debug --apk --target aarch64 --features shell --ci
    if ($LASTEXITCODE) {throw 'Error APK'}
} finally {Pop-Location}
