$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Cargo metadata failed' }
    $rules = Get-Content (Join-Path $PSScriptRoot 'dependencies.json') -Raw | ConvertFrom-Json -AsHashtable
    foreach ($package in $metadata.packages) {
        $name = $package.name
        if (!$rules.ContainsKey($name)) { throw "Missing rules for $name" }
        foreach ($dependency in $package.dependencies) {
            if ($dependency.kind -eq 'dev') { continue }
            if ($dependency.path -or $dependency.name -like 'kurova-*') {
                if ($dependency.name -notin $rules[$name]) {
                    throw "Forbidden dependency $name -> $($dependency.name)"
                }
            } elseif ($name -like '*-domain' -or $name -like '*-application') {
                throw "External dependency in pure layer $name -> $($dependency.name)"
            }
        }
    }
    Write-Host "Checked $($metadata.packages.Count) packages"
} finally {
    Pop-Location
}
