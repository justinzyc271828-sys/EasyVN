Add-Type -AssemblyName System.Drawing
$bmp = New-Object System.Drawing.Bitmap 1024, 1024
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.Clear([System.Drawing.Color]::FromArgb(0x14, 0x15, 0x1a))
$brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(0x2f, 0x6f, 0xeb))
$font = New-Object System.Drawing.Font('Segoe UI', 400, [System.Drawing.FontStyle]::Bold)
$sf = New-Object System.Drawing.StringFormat
$sf.Alignment = 'Center'
$sf.LineAlignment = 'Center'
$rect = New-Object System.Drawing.RectangleF(0, 0, 1024, 1024)
$g.DrawString('EV', $font, $brush, $rect, $sf)
$out = 'D:\Workspaces\Github\EasyVN\apps\desktop\icon-source.png'
$bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
Write-Output "saved=$out"
