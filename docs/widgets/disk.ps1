# Run this yourself to publish a snapshot of the disk holding your SmoothX data.
$ErrorActionPreference = 'Stop'
$data = if ($env:SMOOTHX_HOME) { $env:SMOOTHX_HOME } else { Join-Path $env:LOCALAPPDATA 'SmoothX' }
$folder = [IO.Directory]::CreateDirectory((Join-Path $data 'widgets'))
$drive = [IO.DriveInfo]::new($folder.Root.FullName)
$percent = [int](100 * $drive.AvailableFreeSpace / $drive.TotalSize)
$widget = @{
    version = 1
    title = "Free space on $($drive.Name)"
    value = '{0:N1} GB' -f ($drive.AvailableFreeSpace / 1GB)
    detail = "Updated $(Get-Date -Format HH:mm)"
    progress = $percent
    tone = if ($percent -lt 10) { 'warn' } else { 'good' }
}
$file = Join-Path $folder.FullName 'disk.json'
$temp = Join-Path $folder.FullName ([IO.Path]::GetRandomFileName())
[IO.File]::WriteAllText($temp, ($widget | ConvertTo-Json))
if ([IO.File]::Exists($file)) {
    [IO.File]::Replace($temp, $file, [NullString]::Value)
} else {
    [IO.File]::Move($temp, $file)
}
