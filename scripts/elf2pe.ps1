# ============================================================================
# ELF to PE Converter for Windows CE 6.0
# ============================================================================
# Converts the ELF binary produced by rust-lld into a PE executable
# compatible with Windows CE 6.0.
#
# Usage:
#   .\scripts\elf2pe.ps1 <input.exe> [output.exe]
# ============================================================================

param(
    [Parameter(Mandatory=$true)]
    [string]$InputFile,
    [string]$OutputFile = "",
    [uint32]$ImageBase = 0x00010000,
    [uint16]$Subsystem = 9  # IMAGE_SUBSYSTEM_WINDOWS_CE_GUI
)

$ErrorActionPreference = "Stop"

if (-not $OutputFile) {
    $dir = [IO.Path]::GetDirectoryName($InputFile)
    $name = [IO.Path]::GetFileNameWithoutExtension($InputFile)
    $OutputFile = Join-Path $dir "${name}_ce.exe"
}

Write-Host "ELF to PE Converter for Windows CE" -ForegroundColor Cyan
Write-Host "  Input:  $InputFile" -ForegroundColor White
Write-Host "  Output: $OutputFile" -ForegroundColor White

# Read ELF file
$elfBytes = [System.IO.File]::ReadAllBytes($InputFile)

# Verify ELF magic
if ($elfBytes[0] -ne 0x7F -or $elfBytes[1] -ne 0x45 -or $elfBytes[2] -ne 0x4C -or $elfBytes[3] -ne 0x46) {
    Write-Host "ERROR: Input is not an ELF file!" -ForegroundColor Red
    exit 1
}

# Parse ELF header to find loadable segments
$ei_class = $elfBytes[4]  # 1 = 32-bit, 2 = 64-bit
$ei_data = $elfBytes[5]   # 1 = LE, 2 = BE

if ($ei_class -ne 1) {
    Write-Host "ERROR: Only 32-bit ELF is supported" -ForegroundColor Red
    exit 1
}

function Read-UInt16LE($bytes, $offset) {
    [BitConverter]::ToUInt16($bytes, $offset)
}

function Read-UInt32LE($bytes, $offset) {
    [BitConverter]::ToUInt32($bytes, $offset)
}

# ELF header fields (32-bit)
$e_type    = Read-UInt16LE $elfBytes 16
$e_machine = Read-UInt16LE $elfBytes 18
$e_entry   = Read-UInt32LE $elfBytes 24
$e_phoff   = Read-UInt32LE $elfBytes 28
$e_phnum   = Read-UInt16LE $elfBytes 44
$e_phentsize = Read-UInt16LE $elfBytes 42

Write-Host "  ELF entry: 0x$($e_entry.ToString('X8'))" -ForegroundColor Gray
Write-Host "  ELF machine: $e_machine (40=ARM)" -ForegroundColor Gray
Write-Host "  Program headers: $e_phnum" -ForegroundColor Gray

# Collect LOAD segments
$segments = @()
$minVaddr = [uint32]::MaxValue
$maxVaddr = [uint32]0

for ($i = 0; $i -lt $e_phnum; $i++) {
    $phdr_off = $e_phoff + ($i * $e_phentsize)
    $p_type   = Read-UInt32LE $elfBytes $phdr_off
    $p_offset = Read-UInt32LE $elfBytes ($phdr_off + 4)
    $p_vaddr  = Read-UInt32LE $elfBytes ($phdr_off + 8)
    $p_filesz = Read-UInt32LE $elfBytes ($phdr_off + 16)
    $p_memsz  = Read-UInt32LE $elfBytes ($phdr_off + 20)
    $p_flags  = Read-UInt32LE $elfBytes ($phdr_off + 24)

    # PT_LOAD = 1
    if ($p_type -eq 1 -and $p_filesz -gt 0) {
        $segments += @{
            offset = $p_offset
            vaddr  = $p_vaddr
            filesz = $p_filesz
            memsz  = $p_memsz
            flags  = $p_flags
        }
        if ($p_vaddr -lt $minVaddr) { $minVaddr = $p_vaddr }
        $endAddr = $p_vaddr + $p_memsz
        if ($endAddr -gt $maxVaddr) { $maxVaddr = $endAddr }
        Write-Host "  LOAD segment: vaddr=0x$($p_vaddr.ToString('X8')), filesz=$p_filesz, memsz=$p_memsz" -ForegroundColor Gray
    }
}

if ($segments.Count -eq 0) {
    Write-Host "ERROR: No LOAD segments found in ELF" -ForegroundColor Red
    exit 1
}

# Build a flat binary from all LOAD segments
$totalSize = $maxVaddr - $minVaddr
$flatBin = New-Object byte[] $totalSize

foreach ($seg in $segments) {
    $destOff = $seg.vaddr - $minVaddr
    [Array]::Copy($elfBytes, $seg.offset, $flatBin, $destOff, $seg.filesz)
}

$entryRVA = $e_entry - $minVaddr

Write-Host "  Flat binary size: $($flatBin.Length) bytes" -ForegroundColor Gray
Write-Host "  Entry RVA: 0x$($entryRVA.ToString('X8'))" -ForegroundColor Gray

# ============================================================================
# Build PE Header
# ============================================================================

$SectionAlignment = 0x1000
$FileAlignment = 0x200

# Align code size to file alignment
$codeSize = $flatBin.Length
$alignedCodeSize = [math]::Ceiling($codeSize / $FileAlignment) * $FileAlignment

# PE Header sizes
$dosHeaderSize = 64
$peSignatureSize = 4
$coffHeaderSize = 20
$optionalHeaderSize = 224  # PE32 optional header
$sectionHeaderSize = 40
$numberOfSections = 1
$headersSize = $dosHeaderSize + $peSignatureSize + $coffHeaderSize + $optionalHeaderSize + ($sectionHeaderSize * $numberOfSections)
$alignedHeadersSize = [math]::Ceiling($headersSize / $FileAlignment) * $FileAlignment

$totalFileSize = $alignedHeadersSize + $alignedCodeSize
$peBytes = New-Object byte[] $totalFileSize

$ms = New-Object System.IO.MemoryStream($peBytes, $true)
$bw = New-Object System.IO.BinaryWriter($ms)

# --- DOS Header ---
$bw.Write([uint16]0x5A4D)         # e_magic = "MZ"
$ms.Position = 60
$bw.Write([uint32]$dosHeaderSize)  # e_lfanew = offset to PE signature

# --- PE Signature ---
$ms.Position = $dosHeaderSize
$bw.Write([uint32]0x00004550)     # "PE\0\0"

# --- COFF Header ---
$bw.Write([uint16]0x01C0)         # Machine: ARM (0x01C0)
$bw.Write([uint16]$numberOfSections) # NumberOfSections
$bw.Write([uint32]0)              # TimeDateStamp
$bw.Write([uint32]0)              # PointerToSymbolTable
$bw.Write([uint32]0)              # NumberOfSymbols
$bw.Write([uint16]$optionalHeaderSize) # SizeOfOptionalHeader

# Characteristics: EXECUTABLE_IMAGE | 32BIT_MACHINE | RELOCS_STRIPPED
$bw.Write([uint16](0x0002 -bor 0x0100 -bor 0x0001))

# --- Optional Header (PE32) ---
$bw.Write([uint16]0x010B)         # Magic: PE32
$bw.Write([byte]1)                # MajorLinkerVersion
$bw.Write([byte]0)                # MinorLinkerVersion
$bw.Write([uint32]$alignedCodeSize)  # SizeOfCode
$bw.Write([uint32]0)              # SizeOfInitializedData
$bw.Write([uint32]0)              # SizeOfUninitializedData
$bw.Write([uint32]$entryRVA)      # AddressOfEntryPoint (RVA)
$bw.Write([uint32]0x1000)         # BaseOfCode
$bw.Write([uint32]0)              # BaseOfData

# --- NT-specific fields ---
$bw.Write([uint32]$ImageBase)     # ImageBase
$bw.Write([uint32]$SectionAlignment) # SectionAlignment
$bw.Write([uint32]$FileAlignment) # FileAlignment
$bw.Write([uint16]6)              # MajorOperatingSystemVersion (CE 6)
$bw.Write([uint16]0)              # MinorOperatingSystemVersion
$bw.Write([uint16]0)              # MajorImageVersion
$bw.Write([uint16]0)              # MinorImageVersion
$bw.Write([uint16]6)              # MajorSubsystemVersion
$bw.Write([uint16]0)              # MinorSubsystemVersion
$bw.Write([uint32]0)              # Win32VersionValue

# SizeOfImage: headers + code section (aligned to section alignment)
$sizeOfImage = [math]::Ceiling($alignedHeadersSize / $SectionAlignment) * $SectionAlignment
$sizeOfImage += [math]::Ceiling($alignedCodeSize / $SectionAlignment) * $SectionAlignment
$bw.Write([uint32]$sizeOfImage)   # SizeOfImage
$bw.Write([uint32]$alignedHeadersSize) # SizeOfHeaders
$bw.Write([uint32]0)              # CheckSum
$bw.Write([uint16]$Subsystem)     # Subsystem (9 = WINDOWS_CE_GUI)
$bw.Write([uint16]0)              # DllCharacteristics
$bw.Write([uint32]0x10000)        # SizeOfStackReserve
$bw.Write([uint32]0x1000)         # SizeOfStackCommit
$bw.Write([uint32]0x10000)        # SizeOfHeapReserve
$bw.Write([uint32]0x1000)         # SizeOfHeapCommit
$bw.Write([uint32]0)              # LoaderFlags
$bw.Write([uint32]16)             # NumberOfRvaAndSizes

# Data directories (16 entries, all zero)
for ($i = 0; $i -lt 16; $i++) {
    $bw.Write([uint32]0)          # VirtualAddress
    $bw.Write([uint32]0)          # Size
}

# --- Section Header: .text ---
$sectionNameBytes = [System.Text.Encoding]::ASCII.GetBytes(".text`0`0`0")
$bw.Write([byte]0x2E)  # '.'
$bw.Write([byte]0x74)  # 't'
$bw.Write([byte]0x65)  # 'e'
$bw.Write([byte]0x78)  # 'x'
$bw.Write([byte]0x74)  # 't'
$bw.Write([byte]0)
$bw.Write([byte]0)
$bw.Write([byte]0)
$bw.Write([uint32]$codeSize)         # VirtualSize
$bw.Write([uint32]0x1000)            # VirtualAddress (RVA)
$bw.Write([uint32]$alignedCodeSize)  # SizeOfRawData
$bw.Write([uint32]$alignedHeadersSize) # PointerToRawData
$bw.Write([uint32]0)                 # PointerToRelocations
$bw.Write([uint32]0)                 # PointerToLinenumbers
$bw.Write([uint16]0)                 # NumberOfRelocations
$bw.Write([uint16]0)                 # NumberOfLinenumbers
# Characteristics: CODE | EXECUTE | READ
$bw.Write([uint32](0x20 -bor 0x20000000 -bor 0x40000000))

# --- Write code section ---
$ms.Position = $alignedHeadersSize
$bw.Write($flatBin)

$bw.Close()
$ms.Close()

# Write output
[System.IO.File]::WriteAllBytes($OutputFile, $peBytes)

$fileInfo = Get-Item $OutputFile
Write-Host ""
Write-Host "============================================" -ForegroundColor Green
Write-Host " PE executable created successfully!" -ForegroundColor Green
Write-Host "============================================" -ForegroundColor Green
Write-Host "  File: $OutputFile" -ForegroundColor White
Write-Host "  Size: $($fileInfo.Length) bytes" -ForegroundColor White
Write-Host "  Subsystem: Windows CE GUI ($Subsystem)" -ForegroundColor White
Write-Host "  Machine: ARM (0x01C0)" -ForegroundColor White
Write-Host "  Entry RVA: 0x$($entryRVA.ToString('X8'))" -ForegroundColor White
Write-Host ""
Write-Host "  Deploy: Copy to CE device and run!" -ForegroundColor Cyan
