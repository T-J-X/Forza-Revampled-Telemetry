Add-Type -AssemblyName System.Drawing
Get-ChildItem 'D:\FH6\dashes\glyph_dot_matrix\boards\r3\*.png','D:\FH6\dashes\glyph_dot_matrix\boards\r2\*.png' | ForEach-Object { $i=[System.Drawing.Image]::FromFile($_.FullName); "$($_.FullName) $($i.Width)x$($i.Height)"; $i.Dispose() }
