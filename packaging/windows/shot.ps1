# Saves a picture of the whole screen next to this script as <name>.png.
# Used by the end-to-end tests, so the look can be checked on real Windows.
param([string]$Name = "screen")
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$image = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($image)
$g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
$image.Save((Join-Path $PSScriptRoot "$Name.png"))
