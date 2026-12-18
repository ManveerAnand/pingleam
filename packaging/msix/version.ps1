function Get-MsixPackageVersion([string] $Version) {
    if ($Version -cnotmatch '\A(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\z') {
        throw 'Use a stable release version such as 0.1.1, without a v prefix.'
    }
    # Store reserves the revision and requires a positive major. Each field is a UInt16.
    if ([long]$Matches[1] -gt 65534 -or [long]$Matches[2] -gt 65535 -or [long]$Matches[3] -gt 65535) {
        throw "Version $Version cannot be represented by the MSIX version mapping."
    }
    return "$([int]$Matches[1] + 1).$($Matches[2]).$($Matches[3]).0"
}
