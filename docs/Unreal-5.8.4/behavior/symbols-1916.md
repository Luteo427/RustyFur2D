# Записи 1915001–1916000

[По модулям](README.md) · [Предыдущий том](symbols-1915.md) · [Следующий том](symbols-1917.md)

<a id="sym-1915001"></a>

## llvm::Triple::getEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 266 · function

```
EnvironmentType llvm::Triple::getEnvironment() const
```

AST · строки 266–266

```
266 Возвращает Environment
```

<a id="sym-1915002"></a>

## llvm::Triple::getEnvironmentVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 274 · prototype

```
void llvm::Triple::getEnvironmentVersion(unsigned & Major,unsigned & Minor,unsigned & Micro) const
```

Комментарий исходника

```
\brief Parse the version number from the OS name component of the
triple, if present.

For example, "fooos1.2.3" would return (1, 2, 3).

If an entry is not defined, it will be returned as 0.
```

<a id="sym-1915003"></a>

## llvm::Triple::getObjectFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 278 · function

```
ObjectFormatType llvm::Triple::getObjectFormat() const
```

AST · строки 278–278

```
278 Возвращает ObjectFormat
```

<a id="sym-1915004"></a>

## llvm::Triple::getOSVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 286 · prototype

```
void llvm::Triple::getOSVersion(unsigned & Major,unsigned & Minor,unsigned & Micro) const
```

Комментарий исходника

```
getOSVersion - Parse the version number from the OS name component of the
triple, if present.

For example, "fooos1.2.3" would return (1, 2, 3).

If an entry is not defined, it will be returned as 0.
```

<a id="sym-1915005"></a>

## llvm::Triple::getOSMajorVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 290 · function

```
unsigned llvm::Triple::getOSMajorVersion() const
```

AST · строки 290–294

```
291 Объявляет — unsigned Maj, Min, Micro;
292 Вызывает getOSVersion(Maj, Min, Micro)
293 Возвращает Maj
```

<a id="sym-1915006"></a>

## llvm::Triple::getMacOSXVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 300 · prototype

```
bool llvm::Triple::getMacOSXVersion(unsigned & Major,unsigned & Minor,unsigned & Micro) const
```

Комментарий исходника

```
getMacOSXVersion - Parse the version number as with getOSVersion and then
translate generic "darwin" versions to the corresponding OS X versions.
This may also be called with IOS triples but the OS X version number is
just set to a constant 10.4.0 in that case.  Returns true if successful.
```

<a id="sym-1915007"></a>

## llvm::Triple::getiOSVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 305 · prototype

```
void llvm::Triple::getiOSVersion(unsigned & Major,unsigned & Minor,unsigned & Micro) const
```

Комментарий исходника

```
getiOSVersion - Parse the version number as with getOSVersion.  This should
only be called with IOS triples.
```

<a id="sym-1915008"></a>

## llvm::Triple::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 312 · function

```
const std::string & llvm::Triple::str() const
```

Границы Ctags · строки 312–312

```
312 Возвращает Data
```

<a id="sym-1915009"></a>

## llvm::Triple::getTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 314 · function

```
const std::string & llvm::Triple::getTriple() const
```

Границы Ctags · строки 314–314

```
314 Возвращает Data
```

<a id="sym-1915010"></a>

## llvm::Triple::getArchName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 318 · prototype

```
StringRef llvm::Triple::getArchName() const
```

Комментарий исходника

```
getArchName - Get the architecture (first) component of the
triple.
```

<a id="sym-1915011"></a>

## llvm::Triple::getVendorName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 321 · prototype

```
StringRef llvm::Triple::getVendorName() const
```

Комментарий исходника

```
getVendorName - Get the vendor (second) component of the triple.
```

<a id="sym-1915012"></a>

## llvm::Triple::getOSName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 325 · prototype

```
StringRef llvm::Triple::getOSName() const
```

Комментарий исходника

```
getOSName - Get the operating system (third) component of the
triple.
```

<a id="sym-1915013"></a>

## llvm::Triple::getEnvironmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 329 · prototype

```
StringRef llvm::Triple::getEnvironmentName() const
```

Комментарий исходника

```
getEnvironmentName - Get the optional environment (fourth)
component of the triple, or "" if empty.
```

<a id="sym-1915014"></a>

## llvm::Triple::getOSAndEnvironmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 334 · prototype

```
StringRef llvm::Triple::getOSAndEnvironmentName() const
```

Комментарий исходника

```
getOSAndEnvironmentName - Get the operating system and optional
environment components as a single string (separated by a '-'
if the environment component is present).
```

<a id="sym-1915015"></a>

## llvm::Triple::isArch64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 347 · prototype

```
bool llvm::Triple::isArch64Bit() const
```

Комментарий исходника

```
\brief Test whether the architecture is 64-bit

Note that this tests for 64-bit pointer width, and nothing else. Note
that we intentionally expose only three predicates, 64-bit, 32-bit, and
16-bit. The inner details of pointer width for particular architectures
is not summed up in the triple, and so only a coarse grained predicate
system is provided.
```

<a id="sym-1915016"></a>

## llvm::Triple::isArch32Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 352 · prototype

```
bool llvm::Triple::isArch32Bit() const
```

Комментарий исходника

```
\brief Test whether the architecture is 32-bit

Note that this tests for 32-bit pointer width, and nothing else.
```

<a id="sym-1915017"></a>

## llvm::Triple::isArch16Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 357 · prototype

```
bool llvm::Triple::isArch16Bit() const
```

Комментарий исходника

```
\brief Test whether the architecture is 16-bit

Note that this tests for 16-bit pointer width, and nothing else.
```

<a id="sym-1915018"></a>

## llvm::Triple::isOSVersionLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 361 · function

```
bool llvm::Triple::isOSVersionLT(unsigned Major,unsigned Minor=0,unsigned Micro=0) const
```

AST · строки 361–374

```
363 Объявляет — unsigned LHS[3];
364 Вызывает getOSVersion(LHS[0], LHS[1], LHS[2])
366 Если (LHS[0] != Major)
367   Возвращает LHS[0] < Major
368 Если (LHS[1] != Minor)
369   Возвращает LHS[1] < Minor
370 Если (LHS[2] != Micro)
371   Возвращает LHS[1] < Micro
373 Возвращает false
```

<a id="sym-1915019"></a>

## llvm::Triple::isOSVersionLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 376 · function

```
bool llvm::Triple::isOSVersionLT(const Triple & Other) const
```

AST · строки 376–380

```
377 Объявляет — unsigned RHS[3];
378 Вызывает Other.getOSVersion(RHS[0], RHS[1], RHS[2])
379 Возвращает isOSVersionLT(RHS[0], RHS[1], RHS[2])
```

<a id="sym-1915020"></a>

## llvm::Triple::isMacOSXVersionLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 385 · function

```
unsigned llvm::Triple::isMacOSXVersionLT(unsigned Major,unsigned Minor=0,unsigned Micro=0) const
```

AST · строки 385–396

```
387 Вызывает assert(isMacOSX() && "Not an OS X triple!")
390 Если (getOS() == Triple::MacOSX)
391   Возвращает isOSVersionLT(Major, Minor, Micro)
394 Вызывает assert(Major == 10 && "Unexpected major version")
395 Возвращает isOSVersionLT(Minor + 4, Micro, 0)
```

<a id="sym-1915021"></a>

## llvm::Triple::isMacOSX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 400 · function

```
bool llvm::Triple::isMacOSX() const
```

AST · строки 400–402

```
401 Возвращает getOS() == Triple::Darwin || getOS() == Triple::MacOSX
```

<a id="sym-1915022"></a>

## llvm::Triple::isiOS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 405 · function

```
bool llvm::Triple::isiOS() const
```

AST · строки 405–407

```
406 Возвращает getOS() == Triple::IOS
```

<a id="sym-1915023"></a>

## llvm::Triple::isOSDarwin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 410 · function

```
bool llvm::Triple::isOSDarwin() const
```

AST · строки 410–412

```
411 Возвращает isMacOSX() || isiOS()
```

<a id="sym-1915024"></a>

## llvm::Triple::isOSNetBSD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 414 · function

```
bool llvm::Triple::isOSNetBSD() const
```

AST · строки 414–416

```
415 Возвращает getOS() == Triple::NetBSD
```

<a id="sym-1915025"></a>

## llvm::Triple::isOSOpenBSD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 418 · function

```
bool llvm::Triple::isOSOpenBSD() const
```

AST · строки 418–420

```
419 Возвращает getOS() == Triple::OpenBSD
```

<a id="sym-1915026"></a>

## llvm::Triple::isOSFreeBSD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 422 · function

```
bool llvm::Triple::isOSFreeBSD() const
```

AST · строки 422–424

```
423 Возвращает getOS() == Triple::FreeBSD
```

<a id="sym-1915027"></a>

## llvm::Triple::isOSDragonFly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 426 · function

```
bool llvm::Triple::isOSDragonFly() const
```

AST · строки 426–426

```
426 Возвращает getOS() == Triple::DragonFly
```

<a id="sym-1915028"></a>

## llvm::Triple::isOSSolaris

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 428 · function

```
bool llvm::Triple::isOSSolaris() const
```

AST · строки 428–430

```
429 Возвращает getOS() == Triple::Solaris
```

<a id="sym-1915029"></a>

## llvm::Triple::isOSBitrig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 432 · function

```
bool llvm::Triple::isOSBitrig() const
```

AST · строки 432–434

```
433 Возвращает getOS() == Triple::Bitrig
```

<a id="sym-1915030"></a>

## llvm::Triple::isWindowsMSVCEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 436 · function

```
bool llvm::Triple::isWindowsMSVCEnvironment() const
```

AST · строки 436–440

```
437 Возвращает getOS() == Triple::Win32 && (getEnvironment() == Triple::UnknownEnvironment || getEnvironment() == Triple::MSVC)
```

<a id="sym-1915031"></a>

## llvm::Triple::isKnownWindowsMSVCEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 442 · function

```
bool llvm::Triple::isKnownWindowsMSVCEnvironment() const
```

AST · строки 442–444

```
443 Возвращает getOS() == Triple::Win32 && getEnvironment() == Triple::MSVC
```

<a id="sym-1915032"></a>

## llvm::Triple::isWindowsItaniumEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 446 · function

```
bool llvm::Triple::isWindowsItaniumEnvironment() const
```

AST · строки 446–448

```
447 Возвращает getOS() == Triple::Win32 && getEnvironment() == Triple::Itanium
```

<a id="sym-1915033"></a>

## llvm::Triple::isWindowsCygwinEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 450 · function

```
bool llvm::Triple::isWindowsCygwinEnvironment() const
```

AST · строки 450–452

```
451 Возвращает getOS() == Triple::Win32 && getEnvironment() == Triple::Cygnus
```

<a id="sym-1915034"></a>

## llvm::Triple::isWindowsGNUEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 454 · function

```
bool llvm::Triple::isWindowsGNUEnvironment() const
```

AST · строки 454–456

```
455 Возвращает getOS() == Triple::Win32 && getEnvironment() == Triple::GNU
```

<a id="sym-1915035"></a>

## llvm::Triple::isOSCygMing

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 459 · function

```
bool llvm::Triple::isOSCygMing() const
```

AST · строки 459–461

```
460 Возвращает isWindowsCygwinEnvironment() || isWindowsGNUEnvironment()
```

<a id="sym-1915036"></a>

## llvm::Triple::isOSMSVCRT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 464 · function

```
bool llvm::Triple::isOSMSVCRT() const
```

AST · строки 464–467

```
465 Возвращает isWindowsMSVCEnvironment() || isWindowsGNUEnvironment() || isWindowsItaniumEnvironment()
```

<a id="sym-1915037"></a>

## llvm::Triple::isOSWindows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 470 · function

```
bool llvm::Triple::isOSWindows() const
```

AST · строки 470–472

```
471 Возвращает getOS() == Triple::Win32
```

<a id="sym-1915038"></a>

## llvm::Triple::isOSNaCl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 475 · function

```
bool llvm::Triple::isOSNaCl() const
```

AST · строки 475–477

```
476 Возвращает getOS() == Triple::NaCl
```

<a id="sym-1915039"></a>

## llvm::Triple::isOSLinux

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 480 · function

```
bool llvm::Triple::isOSLinux() const
```

AST · строки 480–482

```
481 Возвращает getOS() == Triple::Linux
```

<a id="sym-1915040"></a>

## llvm::Triple::isOSBinFormatELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 485 · function

```
bool llvm::Triple::isOSBinFormatELF() const
```

AST · строки 485–487

```
486 Возвращает getObjectFormat() == Triple::ELF
```

<a id="sym-1915041"></a>

## llvm::Triple::isOSBinFormatCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 490 · function

```
bool llvm::Triple::isOSBinFormatCOFF() const
```

AST · строки 490–492

```
491 Возвращает getObjectFormat() == Triple::COFF
```

<a id="sym-1915042"></a>

## llvm::Triple::isOSBinFormatMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 495 · function

```
bool llvm::Triple::isOSBinFormatMachO() const
```

AST · строки 495–497

```
496 Возвращает getObjectFormat() == Triple::MachO
```

<a id="sym-1915043"></a>

## llvm::Triple::isPS4CPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 500 · function

```
bool llvm::Triple::isPS4CPU() const
```

AST · строки 500–504

```
501 Возвращает getArch() == Triple::x86_64 && getVendor() == Triple::SCEI && getOS() == Triple::PS4
```

<a id="sym-1915044"></a>

## llvm::Triple::isPS4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 507 · function

```
bool llvm::Triple::isPS4() const
```

AST · строки 507–510

```
508 Возвращает getVendor() == Triple::SCEI && getOS() == Triple::PS4
```

<a id="sym-1915045"></a>

## llvm::Triple::isDXIL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 513 · function

```
bool llvm::Triple::isDXIL() const
```

AST · строки 513–515

```
514 Возвращает getArch() == Triple::dxil || getArch() == Triple::dxil64
```

<a id="sym-1915046"></a>

## llvm::Triple::setArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 524 · prototype

```
void llvm::Triple::setArch(ArchType Kind)
```

Комментарий исходника

```
setArch - Set the architecture (first) component of the triple
to a known type.
```

<a id="sym-1915047"></a>

## llvm::Triple::setVendor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 528 · prototype

```
void llvm::Triple::setVendor(VendorType Kind)
```

Комментарий исходника

```
setVendor - Set the vendor (second) component of the triple to a
known type.
```

<a id="sym-1915048"></a>

## llvm::Triple::setOS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 532 · prototype

```
void llvm::Triple::setOS(OSType Kind)
```

Комментарий исходника

```
setOS - Set the operating system (third) component of the triple
to a known type.
```

<a id="sym-1915049"></a>

## llvm::Triple::setEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 536 · prototype

```
void llvm::Triple::setEnvironment(EnvironmentType Kind)
```

Комментарий исходника

```
setEnvironment - Set the environment (fourth) component of the triple
to a known type.
```

<a id="sym-1915050"></a>

## llvm::Triple::setObjectFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 539 · prototype

```
void llvm::Triple::setObjectFormat(ObjectFormatType Kind)
```

Комментарий исходника

```
setObjectFormat - Set the object file format
```

<a id="sym-1915051"></a>

## llvm::Triple::setTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 542 · prototype

```
void llvm::Triple::setTriple(const Twine & Str)
```

Комментарий исходника

```
setTriple - Set all components to the new triple \p Str.
```

<a id="sym-1915052"></a>

## llvm::Triple::setArchName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 546 · prototype

```
void llvm::Triple::setArchName(StringRef Str)
```

Комментарий исходника

```
setArchName - Set the architecture (first) component of the
triple by name.
```

<a id="sym-1915053"></a>

## llvm::Triple::setVendorName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 550 · prototype

```
void llvm::Triple::setVendorName(StringRef Str)
```

Комментарий исходника

```
setVendorName - Set the vendor (second) component of the triple
by name.
```

<a id="sym-1915054"></a>

## llvm::Triple::setOSName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 554 · prototype

```
void llvm::Triple::setOSName(StringRef Str)
```

Комментарий исходника

```
setOSName - Set the operating system (third) component of the
triple by name.
```

<a id="sym-1915055"></a>

## llvm::Triple::setEnvironmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 558 · prototype

```
void llvm::Triple::setEnvironmentName(StringRef Str)
```

Комментарий исходника

```
setEnvironmentName - Set the optional environment (fourth)
component of the triple by name.
```

<a id="sym-1915056"></a>

## llvm::Triple::setOSAndEnvironmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 562 · prototype

```
void llvm::Triple::setOSAndEnvironmentName(StringRef Str)
```

Комментарий исходника

```
setOSAndEnvironmentName - Set the operating system and optional
environment components with a single string.
```

<a id="sym-1915057"></a>

## llvm::Triple::get32BitArchVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 574 · prototype

```
llvm::Triple llvm::Triple::get32BitArchVariant() const
```

Комментарий исходника

```
\brief Form a triple with a 32-bit variant of the current architecture.

This can be used to move across "families" of architectures where useful.

\returns A new triple with a 32-bit architecture or an unknown
architecture if no such variant can be found.
```

<a id="sym-1915058"></a>

## llvm::Triple::get64BitArchVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 582 · prototype

```
llvm::Triple llvm::Triple::get64BitArchVariant() const
```

Комментарий исходника

```
\brief Form a triple with a 64-bit variant of the current architecture.

This can be used to move across "families" of architectures where useful.

\returns A new triple with a 64-bit architecture or an unknown
architecture if no such variant can be found.
```

<a id="sym-1915059"></a>

## llvm::Triple::getBigEndianArchVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 590 · prototype

```
llvm::Triple llvm::Triple::getBigEndianArchVariant() const
```

Комментарий исходника

```
Form a triple with a big endian variant of the current architecture.

This can be used to move across "families" of architectures where useful.

\returns A new triple with a big endian architecture or an unknown
architecture if no such variant can be found.
```

<a id="sym-1915060"></a>

## llvm::Triple::getLittleEndianArchVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 598 · prototype

```
llvm::Triple llvm::Triple::getLittleEndianArchVariant() const
```

Комментарий исходника

```
Form a triple with a little endian variant of the current architecture.

This can be used to move across "families" of architectures where useful.

\returns A new triple with a little endian architecture or an unknown
architecture if no such variant can be found.
```

<a id="sym-1915061"></a>

## llvm::Triple::getARMCPUForArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 604 · prototype

```
const char * llvm::Triple::getARMCPUForArch(StringRef Arch=StringRef ()) const
```

Комментарий исходника

```
Get the (LLVM) name of the minimum ARM CPU for the arch we are targeting.

\param Arch the architecture name (e.g., "armv7s"). If it is an empty
string then the triple's arch name is used.
```

<a id="sym-1915062"></a>

## llvm::Triple::getArchTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 611 · prototype

```
const char * llvm::Triple::getArchTypeName(ArchType Kind)
```

Комментарий исходника

```
getArchTypeName - Get the canonical name for the \p Kind architecture.
```

<a id="sym-1915063"></a>

## llvm::Triple::getArchTypePrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 619 · prototype

```
const char * llvm::Triple::getArchTypePrefix(ArchType Kind)
```

Комментарий исходника

```
getArchTypePrefix - Get the "prefix" canonical name for the \p Kind
architecture. This is the prefix used by the architecture specific
builtins, and is suitable for passing to \see
Intrinsic::getIntrinsicForGCCBuiltin().

\return - The architecture prefix, or 0 if none is defined.
```

<a id="sym-1915064"></a>

## llvm::Triple::getVendorTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 622 · prototype

```
const char * llvm::Triple::getVendorTypeName(VendorType Kind)
```

Комментарий исходника

```
getVendorTypeName - Get the canonical name for the \p Kind vendor.
```

<a id="sym-1915065"></a>

## llvm::Triple::getOSTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 625 · prototype

```
const char * llvm::Triple::getOSTypeName(OSType Kind)
```

Комментарий исходника

```
getOSTypeName - Get the canonical name for the \p Kind operating system.
```

<a id="sym-1915066"></a>

## llvm::Triple::getEnvironmentTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 629 · prototype

```
const char * llvm::Triple::getEnvironmentTypeName(EnvironmentType Kind)
```

Комментарий исходника

```
getEnvironmentTypeName - Get the canonical name for the \p Kind
environment.
```

<a id="sym-1915067"></a>

## llvm::Triple::getArchTypeForLLVMName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 637 · prototype

```
ArchType llvm::Triple::getArchTypeForLLVMName(StringRef Str)
```

Комментарий исходника

```
getArchTypeForLLVMName - The canonical type for the given LLVM
architecture name (e.g., "x86").
```

<a id="sym-1915068"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 165 · function

```
llvm::Twine::Twine(NodeKind Kind)
```

AST · строки 165–168

```
166 Инициализирует — : LHSKind(Kind), RHSKind(EmptyKind)
167 Вызывает assert(isNullary() && "Invalid kind!")
```

<a id="sym-1915069"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 171 · function

```
llvm::Twine::Twine(const Twine & LHS,const Twine & RHS)
```

AST · строки 171–176

```
172 Инициализирует — : LHSKind(TwineKind), RHSKind(TwineKind)
173 Записывает в this->LHS.twine значение &LHS
174 Записывает в this->RHS.twine значение &RHS
175 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915070"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 179 · function

```
llvm::Twine::Twine(Child LHS,NodeKind LHSKind,Child RHS,NodeKind RHSKind)
```

AST · строки 179–182

```
180 Инициализирует — : LHS(LHS), RHS(RHS), LHSKind(LHSKind), RHSKind(RHSKind)
181 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915071"></a>

## llvm::Twine::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 186 · prototype

```
Twine & llvm::Twine::operator =(const Twine & Other)
```

Явное объявление · строки 186–186

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915072"></a>

## llvm::Twine::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 189 · function

```
bool llvm::Twine::isNull() const
```

AST · строки 189–191

```
190 Возвращает getLHSKind() == NullKind
```

<a id="sym-1915073"></a>

## llvm::Twine::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 194 · function

```
bool llvm::Twine::isEmpty() const
```

AST · строки 194–196

```
195 Возвращает getLHSKind() == EmptyKind
```

<a id="sym-1915074"></a>

## llvm::Twine::isNullary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 199 · function

```
bool llvm::Twine::isNullary() const
```

AST · строки 199–201

```
200 Возвращает isNull() || isEmpty()
```

<a id="sym-1915075"></a>

## llvm::Twine::isUnary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 204 · function

```
bool llvm::Twine::isUnary() const
```

AST · строки 204–206

```
205 Возвращает getRHSKind() == EmptyKind && !isNullary()
```

<a id="sym-1915076"></a>

## llvm::Twine::isBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 209 · function

```
bool llvm::Twine::isBinary() const
```

AST · строки 209–211

```
210 Возвращает getLHSKind() != NullKind && getRHSKind() != EmptyKind
```

<a id="sym-1915077"></a>

## llvm::Twine::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 215 · function

```
bool llvm::Twine::isValid() const
```

AST · строки 215–237

```
217 Если (isNullary() && getRHSKind() != EmptyKind)
218   Возвращает false
221 Если (getRHSKind() == NullKind)
222   Возвращает false
225 Если (getRHSKind() != EmptyKind && getLHSKind() == EmptyKind)
226   Возвращает false
229 Если (getLHSKind() == TwineKind && !LHS.twine->isBinary())
231   Возвращает false
232 Если (getRHSKind() == TwineKind && !RHS.twine->isBinary())
234   Возвращает false
236 Возвращает true
```

<a id="sym-1915078"></a>

## llvm::Twine::getLHSKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 240 · function

```
NodeKind llvm::Twine::getLHSKind() const
```

AST · строки 240–240

```
240 Возвращает LHSKind
```

<a id="sym-1915079"></a>

## llvm::Twine::getRHSKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 243 · function

```
NodeKind llvm::Twine::getRHSKind() const
```

AST · строки 243–243

```
243 Возвращает RHSKind
```

<a id="sym-1915080"></a>

## llvm::Twine::printOneChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 246 · prototype

```
void llvm::Twine::printOneChild(raw_ostream & OS,Child Ptr,NodeKind Kind) const
```

Комментарий исходника

```
Print one child from a twine.
```

<a id="sym-1915081"></a>

## llvm::Twine::printOneChildRepr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 249 · prototype

```
void llvm::Twine::printOneChildRepr(raw_ostream & OS,Child Ptr,NodeKind Kind) const
```

Комментарий исходника

```
Print the representation of one child from a twine.
```

<a id="sym-1915082"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 257 · function

```
llvm::Twine::Twine()
```

AST · строки 257–259

```
257 Инициализирует — : LHSKind(EmptyKind), RHSKind(EmptyKind)
258 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915083"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 261 · prototype

```
llvm::Twine::Twine(const Twine &)
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1915084"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 268 · function

```
llvm::Twine::Twine(const char * Str)
```

AST · строки 268–277

```
269 Инициализирует — : RHSKind(EmptyKind)
270 Если (Str[0] != '\0')
271   Записывает в LHS.cString значение Str
272   Записывает в LHSKind значение CStringKind
273 Иначе
274   Записывает в LHSKind значение EmptyKind
276 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915085"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 280 · function

```
llvm::Twine::Twine(const std::string & Str)
```

AST · строки 280–284

```
281 Инициализирует — : LHSKind(StdStringKind), RHSKind(EmptyKind)
282 Записывает в LHS.stdString значение &Str
283 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915086"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 287 · function

```
llvm::Twine::Twine(const StringRef & Str)
```

AST · строки 287–291

```
288 Инициализирует — : LHSKind(StringRefKind), RHSKind(EmptyKind)
289 Записывает в LHS.stringRef значение &Str
290 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915087"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 294 · function

```
llvm::Twine::Twine(const SmallVectorImpl<char> & Str)
```

AST · строки 294–298

```
295 Инициализирует — : LHSKind(SmallStringKind), RHSKind(EmptyKind)
296 Записывает в LHS.smallString значение &Str
297 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915088"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 301 · function

```
llvm::Twine::Twine(char Val)
```

AST · строки 301–304

```
302 Инициализирует — : LHSKind(CharKind), RHSKind(EmptyKind)
303 Записывает в LHS.character значение Val
```

<a id="sym-1915089"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 307 · function

```
llvm::Twine::Twine(signed char Val)
```

AST · строки 307–310

```
308 Инициализирует — : LHSKind(CharKind), RHSKind(EmptyKind)
309 Записывает в LHS.character значение static_cast<char>(Val)
```

<a id="sym-1915090"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 313 · function

```
llvm::Twine::Twine(unsigned char Val)
```

AST · строки 313–316

```
314 Инициализирует — : LHSKind(CharKind), RHSKind(EmptyKind)
315 Записывает в LHS.character значение static_cast<char>(Val)
```

<a id="sym-1915091"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 319 · function

```
llvm::Twine::Twine(unsigned Val)
```

AST · строки 319–322

```
320 Инициализирует — : LHSKind(DecUIKind), RHSKind(EmptyKind)
321 Записывает в LHS.decUI значение Val
```

<a id="sym-1915092"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 325 · function

```
llvm::Twine::Twine(int Val)
```

AST · строки 325–328

```
326 Инициализирует — : LHSKind(DecIKind), RHSKind(EmptyKind)
327 Записывает в LHS.decI значение Val
```

<a id="sym-1915093"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 331 · function

```
llvm::Twine::Twine(const unsigned long & Val)
```

AST · строки 331–334

```
332 Инициализирует — : LHSKind(DecULKind), RHSKind(EmptyKind)
333 Записывает в LHS.decUL значение &Val
```

<a id="sym-1915094"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 337 · function

```
llvm::Twine::Twine(const long & Val)
```

AST · строки 337–340

```
338 Инициализирует — : LHSKind(DecLKind), RHSKind(EmptyKind)
339 Записывает в LHS.decL значение &Val
```

<a id="sym-1915095"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 343 · function

```
llvm::Twine::Twine(const unsigned long long & Val)
```

AST · строки 343–346

```
344 Инициализирует — : LHSKind(DecULLKind), RHSKind(EmptyKind)
345 Записывает в LHS.decULL значение &Val
```

<a id="sym-1915096"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 349 · function

```
llvm::Twine::Twine(const long long & Val)
```

AST · строки 349–352

```
350 Инициализирует — : LHSKind(DecLLKind), RHSKind(EmptyKind)
351 Записывает в LHS.decLL значение &Val
```

<a id="sym-1915097"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 360 · function

```
llvm::Twine::Twine(const char * LHS,const StringRef & RHS)
```

AST · строки 360–365

```
361 Инициализирует — : LHSKind(CStringKind), RHSKind(StringRefKind)
362 Записывает в this->LHS.cString значение LHS
363 Записывает в this->RHS.stringRef значение &RHS
364 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915098"></a>

## llvm::Twine::Twine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 368 · function

```
llvm::Twine::Twine(const StringRef & LHS,const char * RHS)
```

AST · строки 368–373

```
369 Инициализирует — : LHSKind(StringRefKind), RHSKind(CStringKind)
370 Записывает в this->LHS.stringRef значение &LHS
371 Записывает в this->RHS.cString значение RHS
372 Вызывает assert(isValid() && "Invalid twine!")
```

<a id="sym-1915099"></a>

## llvm::Twine::createNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 377 · function

```
Twine llvm::Twine::createNull()
```

Возвращает результат Twine с аргументами NullKind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает Twine(NullKind)
```

<a id="sym-1915100"></a>

## llvm::Twine::utohexstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 386 · function

```
Twine llvm::Twine::utohexstr(const uint64_t & Val)
```

AST · строки 386–391

```
387 Объявляет — Child LHS, RHS;
388 Записывает в LHS.uHex значение &Val
389 Записывает в RHS.twine значение nullptr
390 Возвращает Twine(LHS, UHexKind, RHS, EmptyKind)
```

<a id="sym-1915101"></a>

## llvm::Twine::isTriviallyEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 399 · function

```
bool llvm::Twine::isTriviallyEmpty() const
```

Возвращает результат isNullary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–401

```
400 Возвращает isNullary()
```

<a id="sym-1915102"></a>

## llvm::Twine::isSingleStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 405 · function

```
bool llvm::Twine::isSingleStringRef() const
```

AST · строки 405–418

```
406 Если (getRHSKind() != EmptyKind)
406   Возвращает false
408 Выбор ветви — switch (getLHSKind())
409   Ветка EmptyKind
410   Ветка CStringKind
411   Ветка StdStringKind
412   Ветка StringRefKind
413   Ветка SmallStringKind
414     Возвращает true
415   Ветка default
416     Возвращает false
```

<a id="sym-1915103"></a>

## llvm::Twine::concat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 424 · prototype

```
Twine llvm::Twine::concat(const Twine & Suffix) const
```

[Разбор связанной реализации](symbols-1916.md#sym-1915113)

<a id="sym-1915104"></a>

## llvm::Twine::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 431 · prototype

```
std::string llvm::Twine::str() const
```

Комментарий исходника

```
Return the twine contents as a std::string.
```

<a id="sym-1915105"></a>

## llvm::Twine::toVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 434 · prototype

```
void llvm::Twine::toVector(SmallVectorImpl<char> & Out) const
```

Комментарий исходника

```
Append the concatenated string into the given SmallString or SmallVector.
```

<a id="sym-1915106"></a>

## llvm::Twine::getSingleStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 438 · function

```
StringRef llvm::Twine::getSingleStringRef() const
```

AST · строки 438–449

```
439 Вызывает assert(isSingleStringRef() &&"This cannot be had as a single stringref!")
440 Выбор ветви — switch (getLHSKind())
441   Ветка default
441     Вызывает llvm_unreachable("Out of sync with isSingleStringRef")
442   Ветка EmptyKind
442     Возвращает StringRef()
443   Ветка CStringKind
443     Возвращает StringRef(LHS.cString)
444   Ветка StdStringKind
444     Возвращает StringRef(*LHS.stdString)
445   Ветка StringRefKind
445     Возвращает *LHS.stringRef
446   Ветка SmallStringKind
447     Возвращает StringRef(LHS.smallString->data(), LHS.smallString->size())
```

<a id="sym-1915107"></a>

## llvm::Twine::toStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 454 · function

```
StringRef llvm::Twine::toStringRef(SmallVectorImpl<char> & Out) const
```

AST · строки 454–459

```
455 Если (isSingleStringRef())
456   Возвращает getSingleStringRef()
457 Вызывает toVector(Out)
458 Возвращает StringRef(Out.data(), Out.size())
```

<a id="sym-1915108"></a>

## llvm::Twine::toNullTerminatedStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 466 · prototype

```
StringRef llvm::Twine::toNullTerminatedStringRef(SmallVectorImpl<char> & Out) const
```

Комментарий исходника

```
This returns the twine as a single null terminated StringRef if it
can be represented as such. Otherwise the twine is written into the
given SmallVector and a StringRef to the SmallVector's data is returned.

The returned StringRef's size does not include the null terminator.
```

<a id="sym-1915109"></a>

## llvm::Twine::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 470 · prototype

```
void llvm::Twine::print(raw_ostream & OS) const
```

Комментарий исходника

```
Write the concatenated string represented by this twine to the
stream \p OS.
```

<a id="sym-1915110"></a>

## llvm::Twine::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 473 · prototype

```
void llvm::Twine::dump() const
```

Комментарий исходника

```
Dump the concatenated string represented by this twine to stderr.
```

<a id="sym-1915111"></a>

## llvm::Twine::printRepr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 476 · prototype

```
void llvm::Twine::printRepr(raw_ostream & OS) const
```

Комментарий исходника

```
Write the representation of this twine to the stream \p OS.
```

<a id="sym-1915112"></a>

## llvm::Twine::dumpRepr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 479 · prototype

```
void llvm::Twine::dumpRepr() const
```

Комментарий исходника

```
Dump the representation of this twine to stderr.
```

<a id="sym-1915113"></a>

## llvm::Twine::concat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 487 · function

```
Twine llvm::Twine::concat(const Twine & Suffix) const
```

AST · строки 487–514

```
489 Если (isNull() || Suffix.isNull())
490   Возвращает Twine(NullKind)
493 Если (isEmpty())
494   Возвращает Suffix
495 Если (Suffix.isEmpty())
496   Возвращает *this
500 Объявляет — Child NewLHS, NewRHS;
501 Записывает в NewLHS.twine значение this
502 Записывает в NewRHS.twine значение &Suffix
503 Объявляет — NodeKind NewLHSKind = TwineKind, NewRHSKind = TwineKind;
504 Если (isUnary())
505   Записывает в NewLHS значение LHS
506   Записывает в NewLHSKind значение getLHSKind()
508 Если (Suffix.isUnary())
509   Записывает в NewRHS значение Suffix.LHS
510   Записывает в NewRHSKind значение Suffix.getLHSKind()
513 Возвращает Twine(NewLHS, NewLHSKind, NewRHS, NewRHSKind)
```

<a id="sym-1915114"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 516 · function

```
Twine llvm::operator +(const Twine & LHS,const Twine & RHS)
```

Возвращает результат LHS.concat с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–518

```
517 Возвращает LHS.concat(RHS)
```

<a id="sym-1915115"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 523 · function

```
Twine llvm::operator +(const char * LHS,const StringRef & RHS)
```

Возвращает результат Twine с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–525

```
524 Возвращает Twine(LHS, RHS)
```

<a id="sym-1915116"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 530 · function

```
Twine llvm::operator +(const StringRef & LHS,const char * RHS)
```

Возвращает результат Twine с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–532

```
531 Возвращает Twine(LHS, RHS)
```

<a id="sym-1915117"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Twine.h, строка 534 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Twine & RHS)
```

Границы Ctags · строки 534–537

```
535 Вызывает RHS.print(OS)
536 Возвращает OS
```

<a id="sym-1915118"></a>

## llvm::UniqueVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 40 · function

```
unsigned llvm::UniqueVector::insert(const T & Entry)
```

AST · строки 40–53

```
42 Объявляет — unsigned &Val = Map[Entry];
45 Если (Val)
45   Возвращает Val
48 Записывает в Val значение static_cast<unsigned>(Vector.size()) + 1
51 Вызывает Vector.push_back(Entry)
52 Возвращает Val
```

<a id="sym-1915119"></a>

## llvm::UniqueVector::idFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 57 · function

```
unsigned llvm::UniqueVector::idFor(const T & Entry) const
```

AST · строки 57–66

```
59 Объявляет — typename std::map<T, unsigned>::const_iterator MI = Map.find(Entry);
62 Если (MI != Map.end())
62   Возвращает MI->second
65 Возвращает 0
```

<a id="sym-1915120"></a>

## llvm::UniqueVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 70 · function

```
const T & llvm::UniqueVector::operator [](unsigned ID) const
```

Границы Ctags · строки 70–73

```
71 Вызывает assert(ID-1 < size() && "ID is 0 or out of range!")
72 Возвращает Vector[ID - 1]
```

<a id="sym-1915121"></a>

## llvm::UniqueVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 76 · function

```
iterator llvm::UniqueVector::begin()
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Vector.begin()
```

<a id="sym-1915122"></a>

## llvm::UniqueVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 79 · function

```
const_iterator llvm::UniqueVector::begin() const
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Vector.begin()
```

<a id="sym-1915123"></a>

## llvm::UniqueVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 82 · function

```
iterator llvm::UniqueVector::end()
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Vector.end()
```

<a id="sym-1915124"></a>

## llvm::UniqueVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 85 · function

```
const_iterator llvm::UniqueVector::end() const
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает Vector.end()
```

<a id="sym-1915125"></a>

## llvm::UniqueVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 89 · function

```
size_t llvm::UniqueVector::size() const
```

Возвращает результат Vector.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Vector.size()
```

<a id="sym-1915126"></a>

## llvm::UniqueVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 93 · function

```
bool llvm::UniqueVector::empty() const
```

Возвращает результат Vector.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает Vector.empty()
```

<a id="sym-1915127"></a>

## llvm::UniqueVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/UniqueVector.h, строка 97 · function

```
void llvm::UniqueVector::reset()
```

AST · строки 97–100

```
98 Вызывает Map.clear()
99 Вызывает Vector.resize(0, 0)
```

<a id="sym-1915128"></a>

## llvm::VariadicFunction::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/VariadicFunction.h, строка 107 · function

```
ResultT llvm::VariadicFunction::operator ()() const
```

Возвращает результат Func с аргументами None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает Func(None)
```

<a id="sym-1915129"></a>

## llvm::VariadicFunction1::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/VariadicFunction.h, строка 154 · function

```
ResultT llvm::VariadicFunction1::operator ()(Param0T P0) const
```

Возвращает результат Func с аргументами P0, None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает Func(P0, None)
```

<a id="sym-1915130"></a>

## llvm::VariadicFunction2::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/VariadicFunction.h, строка 201 · function

```
ResultT llvm::VariadicFunction2::operator ()(Param0T P0,Param1T P1) const
```

Возвращает результат Func с аргументами P0, P1, None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает Func(P0, P1, None)
```

<a id="sym-1915131"></a>

## llvm::VariadicFunction3::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/VariadicFunction.h, строка 250 · function

```
ResultT llvm::VariadicFunction3::operator ()(Param0T P0,Param1T P1,Param2T P2) const
```

Возвращает результат Func с аргументами P0, P1, P2, None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает Func(P0, P1, P2, None)
```

<a id="sym-1915132"></a>

## llvm::ComputeEditDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/edit_distance.h, строка 43 · function

```
unsigned llvm::ComputeEditDistance(ArrayRef<T> FromArray,ArrayRef<T> ToArray,bool AllowReplacements=true,unsigned MaxEditDistance=0)
```

AST · строки 43–103

```
58 Объявляет — typename ArrayRef<T>::size_type m = FromArray.size();
59 Объявляет — typename ArrayRef<T>::size_type n = ToArray.size();
61 Объявляет — const unsigned SmallBufferSize = 64;
62 Объявляет — unsigned SmallBuffer[SmallBufferSize];
63 Объявляет — std::unique_ptr<unsigned[]> Allocated;
64 Объявляет — unsigned *Row = SmallBuffer;
65 Если (n + 1 > SmallBufferSize)
66   Записывает в Row значение new unsigned[n + 1]
67   Вызывает Allocated.reset(Row)
70 Цикл — for (unsigned i = 1; i <= n; ++i)
71   Записывает в Row[i] значение i
73 Цикл — for (typename ArrayRef<T>::size_type y = 1; y <= m; ++y)
74   Записывает в Row[0] значение y
75   Объявляет — unsigned BestThisRow = Row[0];
77   Объявляет — unsigned Previous = y - 1;
78   Цикл — for (typename ArrayRef<T>::size_type x = 1; x <= n; ++x)
79     Объявляет — int OldRow = Row[x];
80     Если (AllowReplacements)
81       Записывает в Row[x] значение std::min( Previous + (FromArray[y-1] == ToArray[x-1] ? 0u : 1u), std::min(Row[x-1], Row[x])+1)
85     Иначе
86       Если (FromArray[y-1] == ToArray[x-1])
86         Записывает в Row[x] значение Previous
87       Иначе
87         Записывает в Row[x] значение std::min(Row[x-1], Row[x]) + 1
89     Записывает в Previous значение OldRow
90     Записывает в BestThisRow значение std::min(BestThisRow, Row[x])
93   Если (MaxEditDistance && BestThisRow > MaxEditDistance)
94     Возвращает MaxEditDistance + 1
97 Операция — #pragma warning( push ) // HLSL Change - suppress this warning
98 Операция — #pragma warning( disable : 28199 ) // 'Using possibly uninitialized memory '*Row':  The variable has had its address taken but no assignment to it has been discovered.'
100 Объявляет — unsigned Result = Row[n];
101 Операция — #pragma warning( pop )
102 Возвращает Result
```

<a id="sym-1915133"></a>

## llvm::ilist_nextprev_traits::getPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 57 · function

```
NodeTy * llvm::ilist_nextprev_traits::getPrev(NodeTy * N)
```

Возвращает результат N->getPrev без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает N->getPrev()
```

<a id="sym-1915134"></a>

## llvm::ilist_nextprev_traits::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 58 · function

```
NodeTy * llvm::ilist_nextprev_traits::getNext(NodeTy * N)
```

Возвращает результат N->getNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает N->getNext()
```

<a id="sym-1915135"></a>

## llvm::ilist_nextprev_traits::getPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 59 · function

```
const NodeTy * llvm::ilist_nextprev_traits::getPrev(const NodeTy * N)
```

Возвращает результат N->getPrev без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает N->getPrev()
```

<a id="sym-1915136"></a>

## llvm::ilist_nextprev_traits::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 60 · function

```
const NodeTy * llvm::ilist_nextprev_traits::getNext(const NodeTy * N)
```

Возвращает результат N->getNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает N->getNext()
```

<a id="sym-1915137"></a>

## llvm::ilist_nextprev_traits::setPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 62 · function

```
void llvm::ilist_nextprev_traits::setPrev(NodeTy * N,NodeTy * Prev)
```

Передаёт управление N->setPrev с аргументами Prev. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает N->setPrev(Prev)
```

<a id="sym-1915138"></a>

## llvm::ilist_nextprev_traits::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 63 · function

```
void llvm::ilist_nextprev_traits::setNext(NodeTy * N,NodeTy * Next)
```

Передаёт управление N->setNext с аргументами Next. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает N->setNext(Next)
```

<a id="sym-1915139"></a>

## llvm::ilist_sentinel_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 78 · function

```
NodeTy * llvm::ilist_sentinel_traits::createSentinel()
```

AST · строки 78–78

```
78 Возвращает new NodeTy()
```

<a id="sym-1915140"></a>

## llvm::ilist_sentinel_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 81 · function

```
void llvm::ilist_sentinel_traits::destroySentinel(NodeTy * N)
```

AST · строки 81–81

```
81 Операция — delete N
```

<a id="sym-1915141"></a>

## llvm::ilist_sentinel_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 86 · function

```
NodeTy * llvm::ilist_sentinel_traits::provideInitialHead()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–86

```
86 Возвращает nullptr
```

<a id="sym-1915142"></a>

## llvm::ilist_sentinel_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 91 · function

```
NodeTy * llvm::ilist_sentinel_traits::ensureHead(NodeTy * & Head)
```

AST · строки 91–99

```
92 Если (!Head)
93   Записывает в Head значение ilist_traits<NodeTy>::createSentinel()
94   Вызывает ilist_traits<NodeTy>::noteHead(Head, Head)
95   Вызывает ilist_traits<NodeTy>::setNext(Head, nullptr)
96   Возвращает Head
98 Возвращает ilist_traits<NodeTy>::getPrev(Head)
```

<a id="sym-1915143"></a>

## llvm::ilist_sentinel_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 102 · function

```
void llvm::ilist_sentinel_traits::noteHead(NodeTy * NewHead,NodeTy * Sentinel)
```

AST · строки 102–104

```
103 Вызывает ilist_traits<NodeTy>::setPrev(NewHead, Sentinel)
```

<a id="sym-1915144"></a>

## llvm::ilist_node_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 112 · function

```
NodeTy * llvm::ilist_node_traits::createNode(const NodeTy & V)
```

AST · строки 112–112

```
112 Возвращает new NodeTy(V)
```

<a id="sym-1915145"></a>

## llvm::ilist_node_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 113 · function

```
void llvm::ilist_node_traits::deleteNode(NodeTy * V)
```

AST · строки 113–113

```
113 Операция — delete V
```

<a id="sym-1915146"></a>

## llvm::ilist_node_traits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 115 · function

```
void llvm::ilist_node_traits::addNodeToList(NodeTy *)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1915147"></a>

## llvm::ilist_node_traits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 116 · function

```
void llvm::ilist_node_traits::removeNodeFromList(NodeTy *)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1915148"></a>

## llvm::ilist_node_traits::transferNodesFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 117 · function

```
void llvm::ilist_node_traits::transferNodesFromList(ilist_node_traits &,ilist_iterator<NodeTy>,ilist_iterator<NodeTy>)
```

AST · строки 117–119

```
119 Пустое тело функции.
```

<a id="sym-1915149"></a>

## llvm::ilist_iterator::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 162 · prototype

```
void llvm::ilist_iterator::operator [](difference_type) const
```

Комментарий исходника

```
ilist_iterator is not a random-access iterator, but it has an
implicit conversion to pointer-type, which is. Declare (but
don't define) these functions as private to help catch
accidental misuse.
```

<a id="sym-1915150"></a>

## llvm::ilist_iterator::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 163 · prototype

```
void llvm::ilist_iterator::operator +(difference_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915151"></a>

## llvm::ilist_iterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 164 · prototype

```
void llvm::ilist_iterator::operator -(difference_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915152"></a>

## llvm::ilist_iterator::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 165 · prototype

```
void llvm::ilist_iterator::operator +=(difference_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915153"></a>

## llvm::ilist_iterator::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 166 · prototype

```
void llvm::ilist_iterator::operator -=(difference_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915154"></a>

## llvm::ilist_iterator::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 167 · prototype

```
void llvm::ilist_iterator::operator <(T) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915155"></a>

## llvm::ilist_iterator::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 168 · prototype

```
void llvm::ilist_iterator::operator <=(T) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915156"></a>

## llvm::ilist_iterator::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 169 · prototype

```
void llvm::ilist_iterator::operator >(T) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915157"></a>

## llvm::ilist_iterator::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 170 · prototype

```
void llvm::ilist_iterator::operator >=(T) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915158"></a>

## llvm::ilist_iterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 171 · prototype

```
void llvm::ilist_iterator::operator -(T) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915159"></a>

## llvm::ilist_iterator::ilist_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 174 · function

```
llvm::ilist_iterator::ilist_iterator(pointer NP)
```

AST · строки 174–174

```
174 Инициализирует — : NodePtr(NP)
174 Пустое тело функции.
```

<a id="sym-1915160"></a>

## llvm::ilist_iterator::ilist_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 175 · function

```
llvm::ilist_iterator::ilist_iterator(reference NR)
```

AST · строки 175–175

```
175 Инициализирует — : NodePtr(&NR)
175 Пустое тело функции.
```

<a id="sym-1915161"></a>

## llvm::ilist_iterator::ilist_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 176 · function

```
llvm::ilist_iterator::ilist_iterator()
```

AST · строки 176–176

```
176 Инициализирует — : NodePtr(nullptr)
176 Пустое тело функции.
```

<a id="sym-1915162"></a>

## llvm::ilist_iterator::ilist_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 181 · function

```
llvm::ilist_iterator::ilist_iterator(const ilist_iterator<node_ty> & RHS)
```

AST · строки 181–182

```
182 Инициализирует — : NodePtr(RHS.getNodePtrUnchecked())
182 Пустое тело функции.
```

<a id="sym-1915163"></a>

## llvm::ilist_iterator::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 187 · function

```
const ilist_iterator & llvm::ilist_iterator::operator =(const ilist_iterator<node_ty> & RHS)
```

Границы Ctags · строки 187–190

```
188 Записывает в NodePtr значение RHS.getNodePtrUnchecked()
189 Возвращает *this
```

<a id="sym-1915164"></a>

## llvm::ilist_iterator::operator pointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 193 · function

```
llvm::ilist_iterator::operator pointer() const
```

Границы Ctags · строки 193–195

```
194 Возвращает NodePtr
```

<a id="sym-1915165"></a>

## llvm::ilist_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 197 · function

```
reference llvm::ilist_iterator::operator *() const
```

AST · строки 197–199

```
198 Возвращает *NodePtr
```

<a id="sym-1915166"></a>

## llvm::ilist_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 200 · function

```
pointer llvm::ilist_iterator::operator ->() const
```

AST с фрагментами · строки 200–200

```
200 Возвращает &operator*()
```

<a id="sym-1915167"></a>

## llvm::ilist_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 203 · function

```
bool llvm::ilist_iterator::operator ==(const ilist_iterator & RHS) const
```

Результат определяет оператор == для левого операнда NodePtr и правого операнда RHS.NodePtr.

AST · строки 203–205

```
204 Возвращает NodePtr == RHS.NodePtr
```

<a id="sym-1915168"></a>

## llvm::ilist_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 206 · function

```
bool llvm::ilist_iterator::operator !=(const ilist_iterator & RHS) const
```

Результат определяет оператор != для левого операнда NodePtr и правого операнда RHS.NodePtr.

AST · строки 206–208

```
207 Возвращает NodePtr != RHS.NodePtr
```

<a id="sym-1915169"></a>

## llvm::ilist_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 211 · function

```
ilist_iterator & llvm::ilist_iterator::operator --()
```

Границы Ctags · строки 211–215

```
212 Записывает в NodePtr значение Traits::getPrev(NodePtr)
213 Вызывает assert(NodePtr && "--'d off the beginning of an ilist!")
214 Возвращает *this
```

<a id="sym-1915170"></a>

## llvm::ilist_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 216 · function

```
ilist_iterator & llvm::ilist_iterator::operator ++()
```

Границы Ctags · строки 216–219

```
217 Записывает в NodePtr значение Traits::getNext(NodePtr)
218 Возвращает *this
```

<a id="sym-1915171"></a>

## llvm::ilist_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 220 · function

```
ilist_iterator llvm::ilist_iterator::operator --(int)
```

AST · строки 220–224

```
221 Объявляет — ilist_iterator tmp = *this;
222 Операция — --*this
223 Возвращает tmp
```

<a id="sym-1915172"></a>

## llvm::ilist_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 225 · function

```
ilist_iterator llvm::ilist_iterator::operator ++(int)
```

AST · строки 225–229

```
226 Объявляет — ilist_iterator tmp = *this;
227 Операция — ++*this
228 Возвращает tmp
```

<a id="sym-1915173"></a>

## llvm::ilist_iterator::getNodePtrUnchecked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 232 · function

```
pointer llvm::ilist_iterator::getNodePtrUnchecked() const
```

AST · строки 232–232

```
232 Возвращает NodePtr
```

<a id="sym-1915174"></a>

## llvm::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 238 · prototype

```
void llvm::operator -(int,ilist_iterator<T>)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915175"></a>

## llvm::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 240 · prototype

```
void llvm::operator -(ilist_iterator<T>,int)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915176"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 243 · prototype

```
void llvm::operator +(int,ilist_iterator<T>)
```

Явное объявление · строки 243–243

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915177"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 245 · prototype

```
void llvm::operator +(ilist_iterator<T>,int)
```

Явное объявление · строки 245–245

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915178"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 251 · function

```
bool llvm::operator !=(const T * LHS,const ilist_iterator<const U> & RHS)
```

AST · строки 251–253

```
252 Возвращает LHS != RHS.getNodePtrUnchecked()
```

<a id="sym-1915179"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 255 · function

```
bool llvm::operator ==(const T * LHS,const ilist_iterator<const U> & RHS)
```

AST · строки 255–257

```
256 Возвращает LHS == RHS.getNodePtrUnchecked()
```

<a id="sym-1915180"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 259 · function

```
bool llvm::operator !=(T * LHS,const ilist_iterator<U> & RHS)
```

AST · строки 259–261

```
260 Возвращает LHS != RHS.getNodePtrUnchecked()
```

<a id="sym-1915181"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 263 · function

```
bool llvm::operator ==(T * LHS,const ilist_iterator<U> & RHS)
```

AST · строки 263–265

```
264 Возвращает LHS == RHS.getNodePtrUnchecked()
```

<a id="sym-1915182"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 277 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(ilist_iterator<NodeTy> & Node)
```

AST · строки 277–279

```
278 Возвращает &*Node
```

<a id="sym-1915183"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 284 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const ilist_iterator<NodeTy> & Node)
```

AST · строки 284–286

```
285 Возвращает &*Node
```

<a id="sym-1915184"></a>

## llvm::iplist::getTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 319 · function

```
NodeTy * llvm::iplist::getTail()
```

Возвращает результат this->ensureHead с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает this->ensureHead(Head)
```

<a id="sym-1915185"></a>

## llvm::iplist::getTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 320 · function

```
const NodeTy * llvm::iplist::getTail() const
```

Возвращает результат this->ensureHead с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает this->ensureHead(Head)
```

<a id="sym-1915186"></a>

## llvm::iplist::setTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 321 · function

```
void llvm::iplist::setTail(NodeTy * N) const
```

Передаёт управление this->noteHead с аргументами Head, N. Сам вызов записан как отдельная инструкция.

AST · строки 321–321

```
321 Вызывает this->noteHead(Head, N)
```

<a id="sym-1915187"></a>

## llvm::iplist::CreateLazySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 325 · function

```
void llvm::iplist::CreateLazySentinel() const
```

Передаёт управление this->ensureHead с аргументами Head. Сам вызов записан как отдельная инструкция.

AST · строки 325–327

```
326 Вызывает this->ensureHead(Head)
```

<a id="sym-1915188"></a>

## llvm::iplist::op_less

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 329 · function

```
bool llvm::iplist::op_less(NodeTy & L,NodeTy & R)
```

Результат определяет оператор < для левого операнда L и правого операнда R.

AST · строки 329–329

```
329 Возвращает L < R
```

<a id="sym-1915189"></a>

## llvm::iplist::op_equal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 330 · function

```
bool llvm::iplist::op_equal(NodeTy & L,NodeTy & R)
```

Результат определяет оператор == для левого операнда L и правого операнда R.

AST · строки 330–330

```
330 Возвращает L == R
```

<a id="sym-1915190"></a>

## llvm::iplist::iplist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 334 · prototype

```
llvm::iplist::iplist(const iplist &)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1915191"></a>

## llvm::iplist::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 335 · prototype

```
void llvm::iplist::operator =(const iplist &)
```

Явное объявление · строки 335–335

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915192"></a>

## llvm::iplist::iplist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 350 · function

```
llvm::iplist::iplist()
```

AST · строки 350–350

```
350 Инициализирует — : Head(this->provideInitialHead())
350 Пустое тело функции.
```

<a id="sym-1915193"></a>

## llvm::iplist::~iplist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 351 · function

```
llvm::iplist::~iplist()
```

AST · строки 351–355

```
352 Если (!Head)
352   Завершает вызов без значения
353 Вызывает clear()
354 Вызывает Traits::destroySentinel(getTail())
```

<a id="sym-1915194"></a>

## llvm::iplist::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 358 · function

```
iterator llvm::iplist::begin()
```

AST · строки 358–361

```
359 Вызывает CreateLazySentinel()
360 Возвращает iterator(Head)
```

<a id="sym-1915195"></a>

## llvm::iplist::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 362 · function

```
const_iterator llvm::iplist::begin() const
```

AST · строки 362–365

```
363 Вызывает CreateLazySentinel()
364 Возвращает const_iterator(Head)
```

<a id="sym-1915196"></a>

## llvm::iplist::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 366 · function

```
iterator llvm::iplist::end()
```

AST · строки 366–369

```
367 Вызывает CreateLazySentinel()
368 Возвращает iterator(getTail())
```

<a id="sym-1915197"></a>

## llvm::iplist::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 370 · function

```
const_iterator llvm::iplist::end() const
```

AST · строки 370–373

```
371 Вызывает CreateLazySentinel()
372 Возвращает const_iterator(getTail())
```

<a id="sym-1915198"></a>

## llvm::iplist::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 376 · function

```
reverse_iterator llvm::iplist::rbegin()
```

AST · строки 376–376

```
376 Возвращает reverse_iterator(end())
```

<a id="sym-1915199"></a>

## llvm::iplist::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 377 · function

```
const_reverse_iterator llvm::iplist::rbegin() const
```

AST · строки 377–377

```
377 Возвращает const_reverse_iterator(end())
```

<a id="sym-1915200"></a>

## llvm::iplist::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 378 · function

```
reverse_iterator llvm::iplist::rend()
```

AST · строки 378–378

```
378 Возвращает reverse_iterator(begin())
```

<a id="sym-1915201"></a>

## llvm::iplist::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 379 · function

```
const_reverse_iterator llvm::iplist::rend() const
```

AST · строки 379–379

```
379 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1915202"></a>

## llvm::iplist::max_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 383 · function

```
size_type llvm::iplist::max_size() const
```

Возвращает результат size_type с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает size_type(-1)
```

<a id="sym-1915203"></a>

## llvm::iplist::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 384 · function

```
bool LLVM_ATTRIBUTE_UNUSED_RESULT llvm::iplist::empty() const
```

AST · строки 384–386

```
385 Возвращает !Head || Head == getTail()
```

<a id="sym-1915204"></a>

## llvm::iplist::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 389 · function

```
reference llvm::iplist::front()
```

AST · строки 389–392

```
390 Вызывает assert(!empty() && "Called front() on empty list!")
391 Возвращает *Head
```

<a id="sym-1915205"></a>

## llvm::iplist::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 393 · function

```
const_reference llvm::iplist::front() const
```

AST · строки 393–396

```
394 Вызывает assert(!empty() && "Called front() on empty list!")
395 Возвращает *Head
```

<a id="sym-1915206"></a>

## llvm::iplist::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 397 · function

```
reference llvm::iplist::back()
```

AST · строки 397–400

```
398 Вызывает assert(!empty() && "Called back() on empty list!")
399 Возвращает *this->getPrev(getTail())
```

<a id="sym-1915207"></a>

## llvm::iplist::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 401 · function

```
const_reference llvm::iplist::back() const
```

AST · строки 401–404

```
402 Вызывает assert(!empty() && "Called back() on empty list!")
403 Возвращает *this->getPrev(getTail())
```

<a id="sym-1915208"></a>

## llvm::iplist::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 406 · function

```
void llvm::iplist::swap(iplist & RHS)
```

AST · строки 406–409

```
407 Вызывает assert(0 && "Swap does not use list traits callback correctly yet!")
408 Вызывает std::swap(Head, RHS.Head)
```

<a id="sym-1915209"></a>

## llvm::iplist::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 411 · function

```
iterator llvm::iplist::insert(iterator where,NodeTy * New)
```

AST · строки 411–439

```
412 Объявляет — NodeTy *CurNode = where.getNodePtrUnchecked();
413 Объявляет — NodeTy *PrevNode = this->getPrev(CurNode);
414 Вызывает this->setNext(New, CurNode)
415 Вызывает this->setPrev(New, PrevNode)
417 Если (CurNode != Head)
418   Вызывает this->setNext(PrevNode, New)
419 Иначе
420   Записывает в Head значение New
421 Вызывает this->setPrev(CurNode, New)
424 Защищённый блок — try
425   Вызывает this->addNodeToList(New)
426   Обработчик исключения — catch (...)
428     Если (New == Head)
429       Записывает в Head значение CurNode
430     Иначе
431       Вызывает this->setNext(PrevNode, CurNode)
432     Вызывает this->setPrev(CurNode, PrevNode)
433     Вызывает this->setPrev(New, nullptr)
434     Вызывает this->setNext(New, nullptr)
435     Выбрасывает исключение — throw;
438 Возвращает New
```

<a id="sym-1915210"></a>

## llvm::iplist::insertAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 441 · function

```
iterator llvm::iplist::insertAfter(iterator where,NodeTy * New)
```

AST · строки 441–446

```
442 Если (empty())
443   Возвращает insert(begin(), New)
444 Иначе
445   Возвращает insert(++where, New)
```

<a id="sym-1915211"></a>

## llvm::iplist::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 448 · function

```
NodeTy * llvm::iplist::remove(iterator & IT)
```

AST · строки 448–470

```
449 Вызывает assert(IT != end() && "Cannot remove end of list!")
450 Объявляет — NodeTy *Node = &*IT;
451 Объявляет — NodeTy *NextNode = this->getNext(Node);
452 Объявляет — NodeTy *PrevNode = this->getPrev(Node);
454 Если (Node != Head)
455   Вызывает this->setNext(PrevNode, NextNode)
456 Иначе
457   Записывает в Head значение NextNode
458 Вызывает this->setPrev(NextNode, PrevNode)
459 Записывает в IT значение NextNode
460 Вызывает this->removeNodeFromList(Node)
467 Вызывает this->setNext(Node, nullptr)
468 Вызывает this->setPrev(Node, nullptr)
469 Возвращает Node
```

<a id="sym-1915212"></a>

## llvm::iplist::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 472 · function

```
NodeTy * llvm::iplist::remove(const iterator & IT)
```

AST · строки 472–475

```
473 Объявляет — iterator MutIt = IT;
474 Возвращает remove(MutIt)
```

<a id="sym-1915213"></a>

## llvm::iplist::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 478 · function

```
iterator llvm::iplist::erase(iterator where)
```

AST · строки 478–481

```
479 Вызывает this->deleteNode(remove(where))
480 Возвращает where
```

<a id="sym-1915214"></a>

## llvm::iplist::clearAndLeakNodesUnsafely

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 488 · function

```
void llvm::iplist::clearAndLeakNodesUnsafely()
```

AST · строки 488–493

```
489 Если (Head)
490   Записывает в Head значение getTail()
491   Вызывает this->setPrev(Head, Head)
```

<a id="sym-1915215"></a>

## llvm::iplist::transfer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 499 · function

```
void llvm::iplist::transfer(iterator position,iplist & L2,iterator first,iterator last)
```

AST · строки 499–544

```
500 Вызывает assert(first != last && "Should be checked by callers")
503 Вызывает assert(position != first && "Insertion point can't be one of the transferred nodes")
506 Если (position != last)
509   Объявляет — NodeTy *ThisSentinel = getTail();
510   Вызывает setTail(nullptr)
511   Объявляет — NodeTy *L2Sentinel = L2.getTail();
512   Вызывает L2.setTail(nullptr)
515   Объявляет — NodeTy *First = &*first, *Prev = this->getPrev(First);
516   Объявляет — NodeTy *Next = last.getNodePtrUnchecked(), *Last = this->getPrev(Next);
517   Если (Prev)
518     Вызывает this->setNext(Prev, Next)
519   Иначе
520     Записывает в L2.Head значение Next
521   Вызывает this->setPrev(Next, Prev)
524   Объявляет — NodeTy *PosNext = position.getNodePtrUnchecked();
525   Объявляет — NodeTy *PosPrev = this->getPrev(PosNext);
528   Если (PosPrev)
529     Вызывает this->setNext(PosPrev, First)
530   Иначе
531     Записывает в Head значение First
532   Вызывает this->setPrev(First, PosPrev)
535   Вызывает this->setNext(Last, PosNext)
536   Вызывает this->setPrev(PosNext, Last)
538   Вызывает this->transferNodesFromList(L2, First, PosNext)
541   Вызывает L2.setTail(L2Sentinel)
542   Вызывает setTail(ThisSentinel)
```

<a id="sym-1915216"></a>

## llvm::iplist::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 552 · function

```
size_type LLVM_ATTRIBUTE_UNUSED_RESULT llvm::iplist::size() const
```

AST · строки 552–555

```
553 Если (!Head)
553   Возвращает 0
554 Возвращает std::distance(begin(), end())
```

<a id="sym-1915217"></a>

## llvm::iplist::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 557 · function

```
iterator llvm::iplist::erase(iterator first,iterator last)
```

AST · строки 557–561

```
558 Цикл с условием — while (first != last)
559   Записывает в first значение erase(first)
560 Возвращает last
```

<a id="sym-1915218"></a>

## llvm::iplist::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 563 · function

```
void llvm::iplist::clear()
```

AST · строки 563–563

```
563 Если (Head)
563   Вызывает erase(begin(), end())
```

<a id="sym-1915219"></a>

## llvm::iplist::push_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 566 · function

```
void llvm::iplist::push_front(NodeTy * val)
```

AST · строки 566–566

```
566 Вызывает insert(begin(), val)
```

<a id="sym-1915220"></a>

## llvm::iplist::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 567 · function

```
void llvm::iplist::push_back(NodeTy * val)
```

AST · строки 567–567

```
567 Вызывает insert(end(), val)
```

<a id="sym-1915221"></a>

## llvm::iplist::pop_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 568 · function

```
void llvm::iplist::pop_front()
```

AST · строки 568–571

```
569 Вызывает assert(!empty() && "pop_front() on empty list!")
570 Вызывает erase(begin())
```

<a id="sym-1915222"></a>

## llvm::iplist::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 572 · function

```
void llvm::iplist::pop_back()
```

AST · строки 572–575

```
573 Вызывает assert(!empty() && "pop_back() on empty list!")
574 Объявляет — iterator t = end();
574 Вызывает erase(--t)
```

<a id="sym-1915223"></a>

## llvm::iplist::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 578 · function

```
void llvm::iplist::insert(iterator where,InIt first,InIt last)
```

AST · строки 578–580

```
579 Цикл — for (; first != last; ++first)
579   Вызывает insert(where, *first)
```

<a id="sym-1915224"></a>

## llvm::iplist::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 583 · function

```
void llvm::iplist::splice(iterator where,iplist & L2)
```

AST · строки 583–586

```
584 Если (!L2.empty())
585   Вызывает transfer(where, L2, L2.begin(), L2.end())
```

<a id="sym-1915225"></a>

## llvm::iplist::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 587 · function

```
void llvm::iplist::splice(iterator where,iplist & L2,iterator first)
```

AST · строки 587–591

```
588 Объявляет — iterator last = first;
588 Операция — ++last
589 Если (where == first || where == last)
589   Завершает вызов без значения
590 Вызывает transfer(where, L2, first, last)
```

<a id="sym-1915226"></a>

## llvm::iplist::splice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 592 · function

```
void llvm::iplist::splice(iterator where,iplist & L2,iterator first,iterator last)
```

AST · строки 592–594

```
593 Если (first != last)
593   Вызывает transfer(where, L2, first, last)
```

<a id="sym-1915227"></a>

## llvm::ilist::ilist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 603 · function

```
llvm::ilist::ilist()
```

AST · строки 603–603

```
603 Пустое тело функции.
```

<a id="sym-1915228"></a>

## llvm::ilist::ilist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 604 · function

```
llvm::ilist::ilist(const ilist & right)
```

AST · строки 604–606

```
605 Вызывает insert(this->begin(), right.begin(), right.end())
```

<a id="sym-1915229"></a>

## llvm::ilist::ilist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 607 · function

```
llvm::ilist::ilist(size_type count)
```

AST · строки 607–609

```
608 Вызывает insert(this->begin(), count, NodeTy())
```

<a id="sym-1915230"></a>

## llvm::ilist::ilist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 610 · function

```
llvm::ilist::ilist(size_type count,const NodeTy & val)
```

AST · строки 610–612

```
611 Вызывает insert(this->begin(), count, val)
```

<a id="sym-1915231"></a>

## llvm::ilist::ilist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 613 · function

```
llvm::ilist::ilist(InIt first,InIt last)
```

AST · строки 613–615

```
614 Вызывает insert(this->begin(), first, last)
```

<a id="sym-1915232"></a>

## llvm::ilist::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 623 · function

```
iterator llvm::ilist::insert(iterator where,const NodeTy & val)
```

AST · строки 623–625

```
624 Возвращает insert(where, this->createNode(val))
```

<a id="sym-1915233"></a>

## llvm::ilist::push_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 629 · function

```
void llvm::ilist::push_front(const NodeTy & val)
```

AST · строки 629–629

```
629 Вызывает insert(this->begin(), val)
```

<a id="sym-1915234"></a>

## llvm::ilist::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 630 · function

```
void llvm::ilist::push_back(const NodeTy & val)
```

AST · строки 630–630

```
630 Вызывает insert(this->end(), val)
```

<a id="sym-1915235"></a>

## llvm::ilist::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 632 · function

```
void llvm::ilist::insert(iterator where,size_type count,const NodeTy & val)
```

AST · строки 632–634

```
633 Цикл — for (; count != 0; --count)
633   Вызывает insert(where, val)
```

<a id="sym-1915236"></a>

## llvm::ilist::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 637 · function

```
void llvm::ilist::assign(size_type count,const NodeTy & val)
```

AST · строки 637–645

```
638 Объявляет — iterator I = this->begin();
639 Цикл — for (; I != this->end() && count != 0; ++I, --count)
640   Записывает в *I значение val
641 Если (count != 0)
642   Вызывает insert(this->end(), val, val)
643 Иначе
644   Вызывает erase(I, this->end())
```

<a id="sym-1915237"></a>

## llvm::ilist::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 646 · function

```
void llvm::ilist::assign(InIt first1,InIt last1)
```

AST · строки 646–654

```
647 Объявляет — iterator first2 = this->begin(), last2 = this->end();
648 Цикл — for ( ; first1 != last1 && first2 != last2; ++first1, ++first2)
649   Записывает в *first1 значение *first2
650 Если (first2 == last2)
651   Вызывает erase(first1, last1)
652 Иначе
653   Вызывает insert(last1, first2, last2)
```

<a id="sym-1915238"></a>

## llvm::ilist::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 658 · function

```
void llvm::ilist::resize(size_type newsize,NodeTy val)
```

AST · строки 658–667

```
659 Объявляет — iterator i = this->begin();
660 Объявляет — size_type len = 0;
661 Цикл — for ( ; i != this->end() && len < newsize; ++i, ++len) /* empty*/
661   Операция — ;
663 Если (len == newsize)
664   Вызывает erase(i, this->end())
665 Иначе
666   Вызывает insert(this->end(), newsize - len, val)
```

<a id="sym-1915239"></a>

## llvm::ilist::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 668 · function

```
void llvm::ilist::resize(size_type newsize)
```

AST · строки 668–668

```
668 Вызывает resize(newsize, NodeTy())
```

<a id="sym-1915240"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist.h, строка 676 · function

```
void std::swap(llvm::iplist<Ty> & Left,llvm::iplist<Ty> & Right)
```

Передаёт управление Left.swap с аргументами Right. Сам вызов записан как отдельная инструкция.

AST · строки 676–678

```
677 Вызывает Left.swap(Right)
```

<a id="sym-1915241"></a>

## llvm::ilist_half_node::getPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 32 · function

```
NodeTy * llvm::ilist_half_node::getPrev()
```

AST · строки 32–32

```
32 Возвращает Prev
```

<a id="sym-1915242"></a>

## llvm::ilist_half_node::getPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 33 · function

```
const NodeTy * llvm::ilist_half_node::getPrev() const
```

AST · строки 33–33

```
33 Возвращает Prev
```

<a id="sym-1915243"></a>

## llvm::ilist_half_node::setPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 34 · function

```
void llvm::ilist_half_node::setPrev(NodeTy * P)
```

Выполняет присваивание Prev из P. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в Prev значение P
```

<a id="sym-1915244"></a>

## llvm::ilist_half_node::ilist_half_node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 35 · function

```
llvm::ilist_half_node::ilist_half_node()
```

AST · строки 35–35

```
35 Инициализирует — : Prev(nullptr)
35 Пустое тело функции.
```

<a id="sym-1915245"></a>

## llvm::ilist_node::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 49 · function

```
NodeTy * llvm::ilist_node::getNext()
```

AST · строки 49–49

```
49 Возвращает Next
```

<a id="sym-1915246"></a>

## llvm::ilist_node::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 50 · function

```
const NodeTy * llvm::ilist_node::getNext() const
```

AST · строки 50–50

```
50 Возвращает Next
```

<a id="sym-1915247"></a>

## llvm::ilist_node::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 51 · function

```
void llvm::ilist_node::setNext(NodeTy * N)
```

Выполняет присваивание Next из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Next значение N
```

<a id="sym-1915248"></a>

## llvm::ilist_node::ilist_node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 53 · function

```
llvm::ilist_node::ilist_node()
```

AST · строки 53–53

```
53 Инициализирует — : Next(nullptr)
53 Пустое тело функции.
```

<a id="sym-1915249"></a>

## llvm::ilist_node::getPrevNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 60 · function

```
NodeTy * llvm::ilist_node::getPrevNode()
```

AST · строки 60–68

```
61 Объявляет — NodeTy *Prev = this->getPrev();
64 Если (Prev && !Prev->getNext())
65   Возвращает nullptr
67 Возвращает Prev
```

<a id="sym-1915250"></a>

## llvm::ilist_node::getPrevNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 71 · function

```
const NodeTy * llvm::ilist_node::getPrevNode() const
```

AST · строки 71–79

```
72 Объявляет — const NodeTy *Prev = this->getPrev();
75 Если (Prev && !Prev->getNext())
76   Возвращает nullptr
78 Возвращает Prev
```

<a id="sym-1915251"></a>

## llvm::ilist_node::getNextNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 82 · function

```
NodeTy * llvm::ilist_node::getNextNode()
```

AST · строки 82–90

```
83 Объявляет — NodeTy *Next = getNext();
86 Если (Next && !Next->getNext())
87   Возвращает nullptr
89 Возвращает Next
```

<a id="sym-1915252"></a>

## llvm::ilist_node::getNextNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ilist_node.h, строка 93 · function

```
const NodeTy * llvm::ilist_node::getNextNode() const
```

AST · строки 93–101

```
94 Объявляет — const NodeTy *Next = getNext();
97 Если (Next && !Next->getNext())
98   Возвращает nullptr
100 Возвращает Next
```

<a id="sym-1915253"></a>

## llvm::iterator_facade_base::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 55 · function

```
DerivedT llvm::iterator_facade_base::operator +(DifferenceTypeT n) const
```

AST · строки 55–62

```
56 Операция — static_assert( IsRandomAccess, "The '+' operator is only defined for random access iterators.");
59 Объявляет — DerivedT tmp = *static_cast<const DerivedT *>(this);
60 Обновляет tmp операцией += с n
61 Возвращает tmp
```

<a id="sym-1915254"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 63 · function

```
DerivedT llvm::operator +(DifferenceTypeT n,const DerivedT & i)
```

AST · строки 63–68

```
64 Операция — static_assert( IsRandomAccess, "The '+' operator is only defined for random access iterators.");
67 Возвращает i + n
```

<a id="sym-1915255"></a>

## llvm::iterator_facade_base::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 69 · function

```
DerivedT llvm::iterator_facade_base::operator -(DifferenceTypeT n) const
```

AST · строки 69–76

```
70 Операция — static_assert( IsRandomAccess, "The '-' operator is only defined for random access iterators.");
73 Объявляет — DerivedT tmp = *static_cast<const DerivedT *>(this);
74 Обновляет tmp операцией -= с n
75 Возвращает tmp
```

<a id="sym-1915256"></a>

## llvm::iterator_facade_base::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 78 · function

```
DerivedT & llvm::iterator_facade_base::operator ++()
```

Границы Ctags с фрагментами · строки 78–80

```
79 Возвращает static_cast<DerivedT *>(this)->operator+=(1)
```

<a id="sym-1915257"></a>

## llvm::iterator_facade_base::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 81 · function

```
DerivedT llvm::iterator_facade_base::operator ++(int)
```

AST · строки 81–85

```
82 Объявляет — DerivedT tmp = *static_cast<DerivedT *>(this);
83 Операция — ++*static_cast<DerivedT *>(this)
84 Возвращает tmp
```

<a id="sym-1915258"></a>

## llvm::iterator_facade_base::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 86 · function

```
DerivedT & llvm::iterator_facade_base::operator --()
```

Границы Ctags с фрагментами · строки 86–91

```
87 Операция — static_assert( IsBidirectional, "The decrement operator is only defined for bidirectional iterators.");
90 Возвращает static_cast<DerivedT *>(this)->operator-=(1)
```

<a id="sym-1915259"></a>

## llvm::iterator_facade_base::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 92 · function

```
DerivedT llvm::iterator_facade_base::operator --(int)
```

AST · строки 92–99

```
93 Операция — static_assert( IsBidirectional, "The decrement operator is only defined for bidirectional iterators.");
96 Объявляет — DerivedT tmp = *static_cast<DerivedT *>(this);
97 Операция — --*static_cast<DerivedT *>(this)
98 Возвращает tmp
```

<a id="sym-1915260"></a>

## llvm::iterator_facade_base::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 101 · function

```
bool llvm::iterator_facade_base::operator !=(const DerivedT & RHS) const
```

AST с фрагментами · строки 101–103

```
102 Возвращает !static_cast<const DerivedT *>(this)->operator==(RHS)
```

<a id="sym-1915261"></a>

## llvm::iterator_facade_base::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 105 · function

```
bool llvm::iterator_facade_base::operator >(const DerivedT & RHS) const
```

AST с фрагментами · строки 105–111

```
106 Операция — static_assert( IsRandomAccess, "Relational operators are only defined for random access iterators.");
109 Возвращает !static_cast<const DerivedT *>(this)->operator<(RHS) && !static_cast<const DerivedT *>(this)->operator==(RHS)
```

<a id="sym-1915262"></a>

## llvm::iterator_facade_base::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 112 · function

```
bool llvm::iterator_facade_base::operator <=(const DerivedT & RHS) const
```

AST с фрагментами · строки 112–117

```
113 Операция — static_assert( IsRandomAccess, "Relational operators are only defined for random access iterators.");
116 Возвращает !static_cast<const DerivedT *>(this)->operator>(RHS)
```

<a id="sym-1915263"></a>

## llvm::iterator_facade_base::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 118 · function

```
bool llvm::iterator_facade_base::operator >=(const DerivedT & RHS) const
```

AST с фрагментами · строки 118–123

```
119 Операция — static_assert( IsRandomAccess, "Relational operators are only defined for random access iterators.");
122 Возвращает !static_cast<const DerivedT *>(this)->operator<(RHS)
```

<a id="sym-1915264"></a>

## llvm::iterator_facade_base::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 125 · function

```
PointerT llvm::iterator_facade_base::operator ->() const
```

AST с фрагментами · строки 125–127

```
126 Возвращает &static_cast<const DerivedT *>(this)->operator*()
```

<a id="sym-1915265"></a>

## llvm::iterator_facade_base::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 128 · function

```
ReferenceT llvm::iterator_facade_base::operator [](DifferenceTypeT n) const
```

AST с фрагментами · строки 128–132

```
129 Операция — static_assert(IsRandomAccess, "Subscripting is only defined for random access iterators.");
131 Возвращает *static_cast<const DerivedT *>(this)->operator+(n)
```

<a id="sym-1915266"></a>

## llvm::iterator_adaptor_base::iterator_adaptor_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 158 · prototype

```
llvm::iterator_adaptor_base::iterator_adaptor_base()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1915267"></a>

## llvm::iterator_adaptor_base::iterator_adaptor_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 160 · function

```
llvm::iterator_adaptor_base::iterator_adaptor_base(WrappedIteratorT u)
```

AST · строки 160–160

```
160 Инициализирует — : I(std::move(u))
160 Пустое тело функции.
```

<a id="sym-1915268"></a>

## llvm::iterator_adaptor_base::wrapped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 162 · function

```
const WrappedIteratorT & llvm::iterator_adaptor_base::wrapped() const
```

Границы Ctags · строки 162–162

```
162 Возвращает I
```

<a id="sym-1915269"></a>

## llvm::iterator_adaptor_base::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 167 · function

```
DerivedT & llvm::iterator_adaptor_base::operator +=(difference_type n)
```

Границы Ctags · строки 167–173

```
168 Операция — static_assert( BaseT::IsRandomAccess, "The '+=' operator is only defined for random access iterators.");
171 Обновляет I операцией += с n
172 Возвращает *static_cast<DerivedT *>(this)
```

<a id="sym-1915270"></a>

## llvm::iterator_adaptor_base::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 174 · function

```
DerivedT & llvm::iterator_adaptor_base::operator -=(difference_type n)
```

Границы Ctags · строки 174–180

```
175 Операция — static_assert( BaseT::IsRandomAccess, "The '-=' operator is only defined for random access iterators.");
178 Обновляет I операцией -= с n
179 Возвращает *static_cast<DerivedT *>(this)
```

<a id="sym-1915271"></a>

## llvm::iterator_adaptor_base::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 182 · function

```
difference_type llvm::iterator_adaptor_base::operator -(const DerivedT & RHS) const
```

AST · строки 182–187

```
183 Операция — static_assert( BaseT::IsRandomAccess, "The '-' operator is only defined for random access iterators.");
186 Возвращает I - RHS.I
```

<a id="sym-1915272"></a>

## llvm::iterator_adaptor_base::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 192 · function

```
DerivedT & llvm::iterator_adaptor_base::operator ++()
```

Границы Ctags · строки 192–195

```
193 Операция — ++I
194 Возвращает *static_cast<DerivedT *>(this)
```

<a id="sym-1915273"></a>

## llvm::iterator_adaptor_base::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 197 · function

```
DerivedT & llvm::iterator_adaptor_base::operator --()
```

Границы Ctags · строки 197–203

```
198 Операция — static_assert( BaseT::IsBidirectional, "The decrement operator is only defined for bidirectional iterators.");
201 Операция — --I
202 Возвращает *static_cast<DerivedT *>(this)
```

<a id="sym-1915274"></a>

## llvm::iterator_adaptor_base::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 205 · function

```
bool llvm::iterator_adaptor_base::operator ==(const DerivedT & RHS) const
```

Результат определяет оператор == для левого операнда I и правого операнда RHS.I.

AST · строки 205–205

```
205 Возвращает I == RHS.I
```

<a id="sym-1915275"></a>

## llvm::iterator_adaptor_base::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 206 · function

```
bool llvm::iterator_adaptor_base::operator <(const DerivedT & RHS) const
```

AST · строки 206–211

```
207 Операция — static_assert( BaseT::IsRandomAccess, "Relational operators are only defined for random access iterators.");
210 Возвращает I < RHS.I
```

<a id="sym-1915276"></a>

## llvm::iterator_adaptor_base::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 213 · function

```
ReferenceT llvm::iterator_adaptor_base::operator *() const
```

AST · строки 213–213

```
213 Возвращает *I
```

<a id="sym-1915277"></a>

## llvm::pointee_iterator::pointee_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 233 · prototype

```
llvm::pointee_iterator::pointee_iterator()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1915278"></a>

## llvm::pointee_iterator::pointee_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 235 · function

```
llvm::pointee_iterator::pointee_iterator(U && u)
```

AST · строки 235–236

```
236 Инициализирует — : pointee_iterator::iterator_adaptor_base(std::forward<U &&>(u))
236 Пустое тело функции.
```

<a id="sym-1915279"></a>

## llvm::pointee_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 238 · function

```
T & llvm::pointee_iterator::operator *() const
```

Границы Ctags · строки 238–238

```
238 Возвращает **this->I
```

<a id="sym-1915280"></a>

## llvm::pointer_iterator::pointer_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 249 · function

```
llvm::pointer_iterator::pointer_iterator()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1915281"></a>

## llvm::pointer_iterator::pointer_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 251 · function

```
llvm::pointer_iterator::pointer_iterator(WrappedIteratorT u)
```

AST · строки 251–252

```
252 Инициализирует — : pointer_iterator::iterator_adaptor_base(std::move(u))
252 Пустое тело функции.
```

<a id="sym-1915282"></a>

## llvm::pointer_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 254 · function

```
T & llvm::pointer_iterator::operator *()
```

Границы Ctags · строки 254–254

```
254 Возвращает Ptr = &*this->I
```

<a id="sym-1915283"></a>

## llvm::pointer_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator.h, строка 255 · function

```
const T & llvm::pointer_iterator::operator *() const
```

Границы Ctags · строки 255–255

```
255 Возвращает Ptr = &*this->I
```

<a id="sym-1915284"></a>

## llvm::iterator_range::iterator_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator_range.h, строка 35 · function

```
llvm::iterator_range::iterator_range(IteratorT begin_iterator,IteratorT end_iterator)
```

AST · строки 35–37

```
36 Инициализирует — : begin_iterator(std::move(begin_iterator)), end_iterator(std::move(end_iterator))
37 Пустое тело функции.
```

<a id="sym-1915285"></a>

## llvm::iterator_range::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator_range.h, строка 39 · function

```
IteratorT llvm::iterator_range::begin() const
```

AST · строки 39–39

```
39 Возвращает begin_iterator
```

<a id="sym-1915286"></a>

## llvm::iterator_range::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator_range.h, строка 40 · function

```
IteratorT llvm::iterator_range::end() const
```

AST · строки 40–40

```
40 Возвращает end_iterator
```

<a id="sym-1915287"></a>

## llvm::make_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator_range.h, строка 47 · function

```
iterator_range<T> llvm::make_range(T x,T y)
```

AST · строки 47–49

```
48 Возвращает iterator_range<T>(std::move(x), std::move(y))
```

<a id="sym-1915288"></a>

## llvm::make_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/iterator_range.h, строка 51 · function

```
iterator_range<T> llvm::make_range(std::pair<T,T> p)
```

AST · строки 51–53

```
52 Возвращает iterator_range<T>(std::move(p.first), std::move(p.second))
```

<a id="sym-1915289"></a>

## llvm::AliasAnalysis::InitializeAliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 101 · prototype

```
void llvm::AliasAnalysis::InitializeAliasAnalysis(Pass * P,const DataLayout * DL)
```

Комментарий исходника

```
InitializeAliasAnalysis - Subclasses must call this method to initialize
the AliasAnalysis interface before any other methods are called.  This is
typically called by the run* methods of these subclasses.  This may be
called multiple times.
```

<a id="sym-1915290"></a>

## llvm::AliasAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 105 · prototype

```
void llvm::AliasAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
getAnalysisUsage - All alias analysis implementations should invoke this
directly (using AliasAnalysis::getAnalysisUsage(AU)).
```

<a id="sym-1915291"></a>

## llvm::AliasAnalysis::AliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 109 · function

```
llvm::AliasAnalysis::AliasAnalysis()
```

AST · строки 109–109

```
109 Инициализирует — : DL(nullptr), TLI(nullptr), AA(nullptr)
109 Пустое тело функции.
```

<a id="sym-1915292"></a>

## llvm::AliasAnalysis::~AliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 110 · prototype

```
llvm::AliasAnalysis::~AliasAnalysis()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915293"></a>

## llvm::AliasAnalysis::getTargetLibraryInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 115 · function

```
const TargetLibraryInfo * llvm::AliasAnalysis::getTargetLibraryInfo() const
```

AST · строки 115–115

```
115 Возвращает TLI
```

<a id="sym-1915294"></a>

## llvm::AliasAnalysis::getTypeStoreSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 120 · prototype

```
uint64_t llvm::AliasAnalysis::getTypeStoreSize(Type * Ty)
```

Комментарий исходника

```
getTypeStoreSize - Return the DataLayout store size for the given type,
if known, or a conservative value otherwise.
```

<a id="sym-1915295"></a>

## llvm::AliasAnalysis::alias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 130 · prototype

```
AliasResult llvm::AliasAnalysis::alias(const MemoryLocation & LocA,const MemoryLocation & LocB)
```

Комментарий исходника

```
alias - The main low level interface to the alias analysis implementation.
Returns an AliasResult indicating whether the two pointers are aliased to
each other.  This is the interface that must be implemented by specific
alias analysis implementations.
```

<a id="sym-1915296"></a>

## llvm::AliasAnalysis::alias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 134 · function

```
AliasResult llvm::AliasAnalysis::alias(const Value * V1,uint64_t V1Size,const Value * V2,uint64_t V2Size)
```

AST · строки 134–137

```
136 Возвращает alias(MemoryLocation(V1, V1Size), MemoryLocation(V2, V2Size))
```

<a id="sym-1915297"></a>

## llvm::AliasAnalysis::alias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 140 · function

```
AliasResult llvm::AliasAnalysis::alias(const Value * V1,const Value * V2)
```

Возвращает результат alias с аргументами V1, MemoryLocation::UnknownSize, V2, MemoryLocation::UnknownSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
141 Возвращает alias(V1, MemoryLocation::UnknownSize, V2, MemoryLocation::UnknownSize)
```

<a id="sym-1915298"></a>

## llvm::AliasAnalysis::isNoAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 147 · function

```
bool llvm::AliasAnalysis::isNoAlias(const MemoryLocation & LocA,const MemoryLocation & LocB)
```

AST · строки 147–149

```
148 Возвращает alias(LocA, LocB) == NoAlias
```

<a id="sym-1915299"></a>

## llvm::AliasAnalysis::isNoAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 152 · function

```
bool llvm::AliasAnalysis::isNoAlias(const Value * V1,uint64_t V1Size,const Value * V2,uint64_t V2Size)
```

AST · строки 152–155

```
154 Возвращает isNoAlias(MemoryLocation(V1, V1Size), MemoryLocation(V2, V2Size))
```

<a id="sym-1915300"></a>

## llvm::AliasAnalysis::isNoAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 158 · function

```
bool llvm::AliasAnalysis::isNoAlias(const Value * V1,const Value * V2)
```

AST · строки 158–160

```
159 Возвращает isNoAlias(MemoryLocation(V1), MemoryLocation(V2))
```

<a id="sym-1915301"></a>

## llvm::AliasAnalysis::isMustAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 163 · function

```
bool llvm::AliasAnalysis::isMustAlias(const MemoryLocation & LocA,const MemoryLocation & LocB)
```

AST · строки 163–165

```
164 Возвращает alias(LocA, LocB) == MustAlias
```

<a id="sym-1915302"></a>

## llvm::AliasAnalysis::isMustAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 168 · function

```
bool llvm::AliasAnalysis::isMustAlias(const Value * V1,const Value * V2)
```

AST · строки 168–170

```
169 Возвращает alias(V1, 1, V2, 1) == MustAlias
```

<a id="sym-1915303"></a>

## llvm::AliasAnalysis::pointsToConstantMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 176 · prototype

```
bool llvm::AliasAnalysis::pointsToConstantMemory(const MemoryLocation & Loc,bool OrLocal=false)
```

Комментарий исходника

```
pointsToConstantMemory - If the specified memory location is
known to be constant, return true. If OrLocal is true and the
specified memory location is known to be "local" (derived from
an alloca), return true. Otherwise return false.
```

<a id="sym-1915304"></a>

## llvm::AliasAnalysis::pointsToConstantMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 180 · function

```
bool llvm::AliasAnalysis::pointsToConstantMemory(const Value * P,bool OrLocal=false)
```

AST · строки 180–182

```
181 Возвращает pointsToConstantMemory(MemoryLocation(P), OrLocal)
```

<a id="sym-1915305"></a>

## llvm::AliasAnalysis::getArgModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 245 · prototype

```
ModRefResult llvm::AliasAnalysis::getArgModRefInfo(ImmutableCallSite CS,unsigned ArgIdx)
```

Комментарий исходника

```
Get the ModRef info associated with a pointer argument of a callsite. The
result's bits are set to indicate the allowed aliasing ModRef kinds. Note
that these bits do not necessarily account for the overall behavior of
the function, but rather only provide additional per-argument
information.
```

<a id="sym-1915306"></a>

## llvm::AliasAnalysis::getModRefBehavior

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 248 · prototype

```
ModRefBehavior llvm::AliasAnalysis::getModRefBehavior(ImmutableCallSite CS)
```

Комментарий исходника

```
getModRefBehavior - Return the behavior when calling the given call site.
```

<a id="sym-1915307"></a>

## llvm::AliasAnalysis::getModRefBehavior

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 252 · prototype

```
ModRefBehavior llvm::AliasAnalysis::getModRefBehavior(const Function * F)
```

Комментарий исходника

```
getModRefBehavior - Return the behavior when calling the given function.
For use when the call site is not known.
```

<a id="sym-1915308"></a>

## llvm::AliasAnalysis::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 265 · function

```
bool llvm::AliasAnalysis::doesNotAccessMemory(ImmutableCallSite CS)
```

AST · строки 265–267

```
266 Возвращает getModRefBehavior(CS) == DoesNotAccessMemory
```

<a id="sym-1915309"></a>

## llvm::AliasAnalysis::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 272 · function

```
bool llvm::AliasAnalysis::doesNotAccessMemory(const Function * F)
```

AST · строки 272–274

```
273 Возвращает getModRefBehavior(F) == DoesNotAccessMemory
```

<a id="sym-1915310"></a>

## llvm::AliasAnalysis::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 285 · function

```
bool llvm::AliasAnalysis::onlyReadsMemory(ImmutableCallSite CS)
```

AST · строки 285–287

```
286 Возвращает onlyReadsMemory(getModRefBehavior(CS))
```

<a id="sym-1915311"></a>

## llvm::AliasAnalysis::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 293 · function

```
bool llvm::AliasAnalysis::onlyReadsMemory(const Function * F)
```

AST · строки 293–295

```
294 Возвращает onlyReadsMemory(getModRefBehavior(F))
```

<a id="sym-1915312"></a>

## llvm::AliasAnalysis::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 300 · function

```
bool llvm::AliasAnalysis::onlyReadsMemory(ModRefBehavior MRB)
```

AST · строки 300–302

```
301 Возвращает !(MRB & Mod)
```

<a id="sym-1915313"></a>

## llvm::AliasAnalysis::onlyAccessesArgPointees

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 308 · function

```
bool llvm::AliasAnalysis::onlyAccessesArgPointees(ModRefBehavior MRB)
```

AST · строки 308–310

```
309 Возвращает !(MRB & Anywhere & ~ArgumentPointees)
```

<a id="sym-1915314"></a>

## llvm::AliasAnalysis::doesAccessArgPointees

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 316 · function

```
bool llvm::AliasAnalysis::doesAccessArgPointees(ModRefBehavior MRB)
```

AST · строки 316–318

```
317 Возвращает (MRB & ModRef) && (MRB & ArgumentPointees)
```

<a id="sym-1915315"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 323 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const Instruction * I)
```

AST · строки 323–336

```
324 Если (auto CS = ImmutableCallSite(I))
325   Объявляет — auto MRB = getModRefBehavior(CS);
326   Если (MRB & ModRef)
327     Возвращает ModRef
328   Иначе
328     Если (MRB & Ref)
329       Возвращает Ref
330     Иначе
330       Если (MRB & Mod)
331         Возвращает Mod
332   Возвращает NoModRef
335 Возвращает getModRefInfo(I, MemoryLocation())
```

<a id="sym-1915316"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 341 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const Instruction * I,const MemoryLocation & Loc)
```

AST · строки 341–355

```
342 Выбор ветви — switch (I->getOpcode())
343   Ветка Instruction::VAArg
343     Возвращает getModRefInfo((const VAArgInst*)I, Loc)
344   Ветка Instruction::Load
344     Возвращает getModRefInfo((const LoadInst*)I, Loc)
345   Ветка Instruction::Store
345     Возвращает getModRefInfo((const StoreInst*)I, Loc)
346   Ветка Instruction::Fence
346     Возвращает getModRefInfo((const FenceInst*)I, Loc)
347   Ветка Instruction::AtomicCmpXchg
348     Возвращает getModRefInfo((const AtomicCmpXchgInst*)I, Loc)
349   Ветка Instruction::AtomicRMW
350     Возвращает getModRefInfo((const AtomicRMWInst*)I, Loc)
351   Ветка Instruction::Call
351     Возвращает getModRefInfo((const CallInst*)I, Loc)
352   Ветка Instruction::Invoke
352     Возвращает getModRefInfo((const InvokeInst*)I,Loc)
353   Ветка default
353     Возвращает NoModRef
```

<a id="sym-1915317"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 358 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const Instruction * I,const Value * P,uint64_t Size)
```

AST · строки 358–361

```
360 Возвращает getModRefInfo(I, MemoryLocation(P, Size))
```

<a id="sym-1915318"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 365 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(ImmutableCallSite CS,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for call sites) - Return information about whether
a particular call site modifies or reads the specified memory location.
```

<a id="sym-1915319"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 369 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(ImmutableCallSite CS,const Value * P,uint64_t Size)
```

AST · строки 369–372

```
371 Возвращает getModRefInfo(CS, MemoryLocation(P, Size))
```

<a id="sym-1915320"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 376 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const CallInst * C,const MemoryLocation & Loc)
```

AST · строки 376–378

```
377 Возвращает getModRefInfo(ImmutableCallSite(C), Loc)
```

<a id="sym-1915321"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 381 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const CallInst * C,const Value * P,uint64_t Size)
```

AST · строки 381–383

```
382 Возвращает getModRefInfo(C, MemoryLocation(P, Size))
```

<a id="sym-1915322"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 387 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const InvokeInst * I,const MemoryLocation & Loc)
```

AST · строки 387–389

```
388 Возвращает getModRefInfo(ImmutableCallSite(I), Loc)
```

<a id="sym-1915323"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 392 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const InvokeInst * I,const Value * P,uint64_t Size)
```

AST · строки 392–395

```
394 Возвращает getModRefInfo(I, MemoryLocation(P, Size))
```

<a id="sym-1915324"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 399 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const LoadInst * L,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for loads) - Return information about whether
a particular load modifies or reads the specified memory location.
```

<a id="sym-1915325"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 402 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const LoadInst * L,const Value * P,uint64_t Size)
```

AST · строки 402–404

```
403 Возвращает getModRefInfo(L, MemoryLocation(P, Size))
```

<a id="sym-1915326"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 408 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const StoreInst * S,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for stores) - Return information about whether
a particular store modifies or reads the specified memory location.
```

<a id="sym-1915327"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 411 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const StoreInst * S,const Value * P,uint64_t Size)
```

AST · строки 411–413

```
412 Возвращает getModRefInfo(S, MemoryLocation(P, Size))
```

<a id="sym-1915328"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 417 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const FenceInst * S,const MemoryLocation & Loc)
```

AST · строки 417–421

```
420 Возвращает ModRef
```

<a id="sym-1915329"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 424 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const FenceInst * S,const Value * P,uint64_t Size)
```

AST · строки 424–426

```
425 Возвращает getModRefInfo(S, MemoryLocation(P, Size))
```

<a id="sym-1915330"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 430 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const AtomicCmpXchgInst * CX,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for cmpxchges) - Return information about whether
a particular cmpxchg modifies or reads the specified memory location.
```

<a id="sym-1915331"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 434 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const AtomicCmpXchgInst * CX,const Value * P,unsigned Size)
```

AST · строки 434–437

```
436 Возвращает getModRefInfo(CX, MemoryLocation(P, Size))
```

<a id="sym-1915332"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 441 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const AtomicRMWInst * RMW,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for atomicrmws) - Return information about whether
a particular atomicrmw modifies or reads the specified memory location.
```

<a id="sym-1915333"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 445 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const AtomicRMWInst * RMW,const Value * P,unsigned Size)
```

AST · строки 445–448

```
447 Возвращает getModRefInfo(RMW, MemoryLocation(P, Size))
```

<a id="sym-1915334"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 452 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const VAArgInst * I,const MemoryLocation & Loc)
```

Комментарий исходника

```
getModRefInfo (for va_args) - Return information about whether
a particular va_arg modifies or reads the specified memory location.
```

<a id="sym-1915335"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 455 · function

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(const VAArgInst * I,const Value * P,uint64_t Size)
```

AST · строки 455–457

```
456 Возвращает getModRefInfo(I, MemoryLocation(P, Size))
```

<a id="sym-1915336"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 460 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(Instruction * I,ImmutableCallSite Call)
```

Комментарий исходника

```
getModRefInfo - Return information about whether a call and an instruction
may refer to the same memory locations.
```

<a id="sym-1915337"></a>

## llvm::AliasAnalysis::getModRefInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 467 · prototype

```
ModRefResult llvm::AliasAnalysis::getModRefInfo(ImmutableCallSite CS1,ImmutableCallSite CS2)
```

Комментарий исходника

```
getModRefInfo - Return information about whether two call sites may refer
to the same set of memory locations.  See
http://llvm.org/docs/AliasAnalysis.html#ModRefInfo
for details.
```

<a id="sym-1915338"></a>

## llvm::AliasAnalysis::callCapturesBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 472 · prototype

```
ModRefResult llvm::AliasAnalysis::callCapturesBefore(const Instruction * I,const MemoryLocation & MemLoc,DominatorTree * DT)
```

Комментарий исходника

```
callCapturesBefore - Return information about whether a particular call
site modifies or reads the specified memory location.
```

<a id="sym-1915339"></a>

## llvm::AliasAnalysis::callCapturesBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 477 · function

```
ModRefResult llvm::AliasAnalysis::callCapturesBefore(const Instruction * I,const Value * P,uint64_t Size,DominatorTree * DT)
```

AST · строки 477–480

```
479 Возвращает callCapturesBefore(I, MemoryLocation(P, Size), DT)
```

<a id="sym-1915340"></a>

## llvm::AliasAnalysis::canBasicBlockModify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 488 · prototype

```
bool llvm::AliasAnalysis::canBasicBlockModify(const BasicBlock & BB,const MemoryLocation & Loc)
```

Комментарий исходника

```
canBasicBlockModify - Return true if it is possible for execution of the
specified basic block to modify the location Loc.
```

<a id="sym-1915341"></a>

## llvm::AliasAnalysis::canBasicBlockModify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 491 · function

```
bool llvm::AliasAnalysis::canBasicBlockModify(const BasicBlock & BB,const Value * P,uint64_t Size)
```

AST · строки 491–493

```
492 Возвращает canBasicBlockModify(BB, MemoryLocation(P, Size))
```

<a id="sym-1915342"></a>

## llvm::AliasAnalysis::canInstructionRangeModRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 500 · prototype

```
bool llvm::AliasAnalysis::canInstructionRangeModRef(const Instruction & I1,const Instruction & I2,const MemoryLocation & Loc,const ModRefResult Mode)
```

Комментарий исходника

```
canInstructionRangeModRef - Return true if it is possible for the
execution of the specified instructions to mod\ref (according to the
mode) the location Loc. The instructions to consider are all
of the instructions in the range of [I1,I2] INCLUSIVE.
I1 and I2 must be in the same basic block.
```

<a id="sym-1915343"></a>

## llvm::AliasAnalysis::canInstructionRangeModRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 505 · function

```
bool llvm::AliasAnalysis::canInstructionRangeModRef(const Instruction & I1,const Instruction & I2,const Value * Ptr,uint64_t Size,const ModRefResult Mode)
```

AST · строки 505–509

```
508 Возвращает canInstructionRangeModRef(I1, I2, MemoryLocation(Ptr, Size), Mode)
```

<a id="sym-1915344"></a>

## llvm::AliasAnalysis::deleteValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 522 · prototype

```
void llvm::AliasAnalysis::deleteValue(Value * V)
```

Комментарий исходника

```
deleteValue - This method should be called whenever an LLVM Value is
deleted from the program, for example when an instruction is found to be
redundant and is eliminated.
```

<a id="sym-1915345"></a>

## llvm::AliasAnalysis::addEscapingUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 533 · prototype

```
void llvm::AliasAnalysis::addEscapingUse(Use & U)
```

Комментарий исходника

```
addEscapingUse - This method should be used whenever an escaping use is
added to a pointer value.  Analysis implementations may either return
conservative responses for that value in the future, or may recompute
some or all internal state to continue providing precise responses.

Escaping uses are considered by anything _except_ the following:
- GEPs or bitcasts of the pointer
- Loads through the pointer
- Stores through (but not of) the pointer
```

<a id="sym-1915346"></a>

## llvm::AliasAnalysis::replaceWithNewValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 538 · function

```
void llvm::AliasAnalysis::replaceWithNewValue(Value * Old,Value * New)
```

Передаёт управление deleteValue с аргументами Old. Сам вызов записан как отдельная инструкция.

AST · строки 538–540

```
539 Вызывает deleteValue(Old)
```

<a id="sym-1915347"></a>

## llvm::isNoAliasCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 545 · prototype

```
bool llvm::isNoAliasCall(const Value * V)
```

Комментарий исходника

```
isNoAliasCall - Return true if this pointer is returned by a noalias
function.
```

<a id="sym-1915348"></a>

## llvm::isNoAliasArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 549 · prototype

```
bool llvm::isNoAliasArgument(const Value * V)
```

Комментарий исходника

```
isNoAliasArgument - Return true if this is an argument with the noalias
attribute.
```

<a id="sym-1915349"></a>

## llvm::isIdentifiedObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 558 · prototype

```
bool llvm::isIdentifiedObject(const Value * V)
```

Комментарий исходника

```
isIdentifiedObject - Return true if this pointer refers to a distinct and
identifiable object.  This returns true for:
Global Variables and Functions (but not Global Aliases)
Allocas
ByVal and NoAlias Arguments
NoAlias returns (e.g. calls to malloc)
```

<a id="sym-1915350"></a>

## llvm::isIdentifiedFunctionLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasAnalysis.h, строка 565 · prototype

```
bool llvm::isIdentifiedFunctionLocal(const Value * V)
```

Комментарий исходника

```
isIdentifiedFunctionLocal - Return true if V is umabigously identified
at the function-level. Different IdentifiedFunctionLocals can't alias.
Further, an IdentifiedFunctionLocal can not alias with any function
arguments other than itself, which is not necessarily true for
IdentifiedObjects.
```

<a id="sym-1915351"></a>

## llvm::AliasSet::PointerRec::PointerRec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 46 · function

```
llvm::AliasSet::PointerRec::PointerRec(Value * V)
```

AST · строки 46–48

```
47 Инициализирует — : Val(V), PrevInList(nullptr), NextInList(nullptr), AS(nullptr), Size(0), AAInfo(DenseMapInfo<AAMDNodes>::getEmptyKey())
48 Пустое тело функции.
```

<a id="sym-1915352"></a>

## llvm::AliasSet::PointerRec::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 50 · function

```
Value * llvm::AliasSet::PointerRec::getValue() const
```

AST · строки 50–50

```
50 Возвращает Val
```

<a id="sym-1915353"></a>

## llvm::AliasSet::PointerRec::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 52 · function

```
PointerRec * llvm::AliasSet::PointerRec::getNext() const
```

AST · строки 52–52

```
52 Возвращает NextInList
```

<a id="sym-1915354"></a>

## llvm::AliasSet::PointerRec::hasAliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 53 · function

```
bool llvm::AliasSet::PointerRec::hasAliasSet() const
```

Результат определяет оператор != для левого операнда AS и правого операнда nullptr.

AST · строки 53–53

```
53 Возвращает AS != nullptr
```

<a id="sym-1915355"></a>

## llvm::AliasSet::PointerRec::setPrevInList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 55 · function

```
PointerRec ** llvm::AliasSet::PointerRec::setPrevInList(PointerRec ** PIL)
```

AST · строки 55–58

```
56 Записывает в PrevInList значение PIL
57 Возвращает &NextInList
```

<a id="sym-1915356"></a>

## llvm::AliasSet::PointerRec::updateSizeAndAAInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 60 · function

```
void llvm::AliasSet::PointerRec::updateSizeAndAAInfo(uint64_t NewSize,const AAMDNodes & NewAAInfo)
```

AST · строки 60–69

```
61 Если (NewSize > Size)
61   Записывает в Size значение NewSize
63 Если (AAInfo == DenseMapInfo<AAMDNodes>::getEmptyKey())
65   Записывает в AAInfo значение NewAAInfo
66 Иначе
66   Если (AAInfo != NewAAInfo)
68     Записывает в AAInfo значение DenseMapInfo<AAMDNodes>::getTombstoneKey()
```

<a id="sym-1915357"></a>

## llvm::AliasSet::PointerRec::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 71 · function

```
uint64_t llvm::AliasSet::PointerRec::getSize() const
```

AST · строки 71–71

```
71 Возвращает Size
```

<a id="sym-1915358"></a>

## llvm::AliasSet::PointerRec::getAAInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 75 · function

```
AAMDNodes llvm::AliasSet::PointerRec::getAAInfo() const
```

AST · строки 75–81

```
77 Если (AAInfo == DenseMapInfo<AAMDNodes>::getEmptyKey() || AAInfo == DenseMapInfo<AAMDNodes>::getTombstoneKey())
79   Возвращает AAMDNodes()
80 Возвращает AAInfo
```

<a id="sym-1915359"></a>

## llvm::AliasSet::PointerRec::getAliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 83 · function

```
AliasSet * llvm::AliasSet::PointerRec::getAliasSet(AliasSetTracker & AST)
```

AST · строки 83–92

```
84 Вызывает assert(AS && "No AliasSet yet!")
85 Если (AS->Forward)
86   Объявляет — AliasSet *OldAS = AS;
87   Записывает в AS значение OldAS->getForwardedTarget(AST)
88   Вызывает AS->addRef()
89   Вызывает OldAS->dropRef(AST)
91 Возвращает AS
```

<a id="sym-1915360"></a>

## llvm::AliasSet::PointerRec::setAliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 94 · function

```
void llvm::AliasSet::PointerRec::setAliasSet(AliasSet * as)
```

AST · строки 94–97

```
95 Вызывает assert(!AS && "Already have an alias set!")
96 Записывает в AS значение as
```

<a id="sym-1915361"></a>

## llvm::AliasSet::PointerRec::eraseFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 99 · function

```
void llvm::AliasSet::PointerRec::eraseFromList()
```

AST · строки 99–107

```
100 Если (NextInList)
100   Записывает в NextInList->PrevInList значение PrevInList
101 Записывает в *PrevInList значение NextInList
102 Если (AS->PtrListEnd == &NextInList)
103   Записывает в AS->PtrListEnd значение PrevInList
104   Вызывает assert(*AS->PtrListEnd == nullptr && "List not terminated right!")
106 Операция — delete this
```

<a id="sym-1915362"></a>

## llvm::AliasSet::addRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 148 · function

```
void llvm::AliasSet::addRef()
```

AST · строки 148–148

```
148 Операция — ++RefCount
```

<a id="sym-1915363"></a>

## llvm::AliasSet::dropRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 149 · function

```
void llvm::AliasSet::dropRef(AliasSetTracker & AST)
```

AST · строки 149–153

```
150 Вызывает assert(RefCount >= 1 && "Invalid reference count detected!")
151 Если (--RefCount == 0)
152   Вызывает removeFromTracker(AST)
```

<a id="sym-1915364"></a>

## llvm::AliasSet::getUnknownInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 155 · function

```
Instruction * llvm::AliasSet::getUnknownInst(unsigned i) const
```

AST · строки 155–158

```
156 Вызывает assert(i < UnknownInsts.size())
157 Возвращает UnknownInsts[i]
```

<a id="sym-1915365"></a>

## llvm::AliasSet::isRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 162 · function

```
bool llvm::AliasSet::isRef() const
```

AST · строки 162–162

```
162 Возвращает Access & RefAccess
```

<a id="sym-1915366"></a>

## llvm::AliasSet::isMod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 163 · function

```
bool llvm::AliasSet::isMod() const
```

AST · строки 163–163

```
163 Возвращает Access & ModAccess
```

<a id="sym-1915367"></a>

## llvm::AliasSet::isMustAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 164 · function

```
bool llvm::AliasSet::isMustAlias() const
```

Результат определяет оператор == для левого операнда Alias и правого операнда SetMustAlias.

AST · строки 164–164

```
164 Возвращает Alias == SetMustAlias
```

<a id="sym-1915368"></a>

## llvm::AliasSet::isMayAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 165 · function

```
bool llvm::AliasSet::isMayAlias() const
```

Результат определяет оператор == для левого операнда Alias и правого операнда SetMayAlias.

AST · строки 165–165

```
165 Возвращает Alias == SetMayAlias
```

<a id="sym-1915369"></a>

## llvm::AliasSet::isVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 169 · function

```
bool llvm::AliasSet::isVolatile() const
```

AST · строки 169–169

```
169 Возвращает Volatile
```

<a id="sym-1915370"></a>

## llvm::AliasSet::isForwardingAliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 173 · function

```
bool llvm::AliasSet::isForwardingAliasSet() const
```

AST · строки 173–173

```
173 Возвращает Forward
```

<a id="sym-1915371"></a>

## llvm::AliasSet::mergeSetIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 177 · prototype

```
void llvm::AliasSet::mergeSetIn(AliasSet & AS,AliasSetTracker & AST)
```

Комментарий исходника

```
mergeSetIn - Merge the specified alias set into this alias set...
```

<a id="sym-1915372"></a>

## llvm::AliasSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 182 · function

```
iterator llvm::AliasSet::begin() const
```

Возвращает результат iterator с аргументами PtrList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает iterator(PtrList)
```

<a id="sym-1915373"></a>

## llvm::AliasSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 183 · function

```
iterator llvm::AliasSet::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает iterator()
```

<a id="sym-1915374"></a>

## llvm::AliasSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 184 · function

```
bool llvm::AliasSet::empty() const
```

Результат определяет оператор == для левого операнда PtrList и правого операнда nullptr.

AST · строки 184–184

```
184 Возвращает PtrList == nullptr
```

<a id="sym-1915375"></a>

## llvm::AliasSet::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 186 · prototype

```
void llvm::AliasSet::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915376"></a>

## llvm::AliasSet::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 187 · prototype

```
void llvm::AliasSet::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915377"></a>

## llvm::AliasSet::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 199 · function

```
llvm::AliasSet::iterator::iterator(PointerRec * CN=nullptr)
```

AST · строки 199–199

```
199 Инициализирует — : CurNode(CN)
199 Пустое тело функции.
```

<a id="sym-1915378"></a>

## llvm::AliasSet::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 201 · function

```
bool llvm::AliasSet::iterator::operator ==(const iterator & x) const
```

Результат определяет оператор == для левого операнда CurNode и правого операнда x.CurNode.

AST · строки 201–203

```
202 Возвращает CurNode == x.CurNode
```

<a id="sym-1915379"></a>

## llvm::AliasSet::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 204 · function

```
bool llvm::AliasSet::iterator::operator !=(const iterator & x) const
```

AST · строки 204–204

```
204 Возвращает !operator==(x)
```

<a id="sym-1915380"></a>

## llvm::AliasSet::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 206 · function

```
value_type & llvm::AliasSet::iterator::operator *() const
```

Границы Ctags · строки 206–209

```
207 Вызывает assert(CurNode && "Dereferencing AliasSet.end()!")
208 Возвращает *CurNode
```

<a id="sym-1915381"></a>

## llvm::AliasSet::iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 210 · function

```
value_type * llvm::AliasSet::iterator::operator ->() const
```

AST с фрагментами · строки 210–210

```
210 Возвращает &operator*()
```

<a id="sym-1915382"></a>

## llvm::AliasSet::iterator::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 212 · function

```
Value * llvm::AliasSet::iterator::getPointer() const
```

Возвращает результат CurNode->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает CurNode->getValue()
```

<a id="sym-1915383"></a>

## llvm::AliasSet::iterator::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 213 · function

```
uint64_t llvm::AliasSet::iterator::getSize() const
```

Возвращает результат CurNode->getSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает CurNode->getSize()
```

<a id="sym-1915384"></a>

## llvm::AliasSet::iterator::getAAInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 214 · function

```
AAMDNodes llvm::AliasSet::iterator::getAAInfo() const
```

Возвращает результат CurNode->getAAInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает CurNode->getAAInfo()
```

<a id="sym-1915385"></a>

## llvm::AliasSet::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 216 · function

```
iterator & llvm::AliasSet::iterator::operator ++()
```

Границы Ctags · строки 216–220

```
217 Вызывает assert(CurNode && "Advancing past AliasSet.end()!")
218 Записывает в CurNode значение CurNode->getNext()
219 Возвращает *this
```

<a id="sym-1915386"></a>

## llvm::AliasSet::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 221 · function

```
iterator llvm::AliasSet::iterator::operator ++(int)
```

AST · строки 221–223

```
222 Объявляет — iterator tmp = *this;
222 Операция — ++*this
222 Возвращает tmp
```

<a id="sym-1915387"></a>

## llvm::AliasSet::AliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 230 · function

```
llvm::AliasSet::AliasSet()
```

AST · строки 230–233

```
231 Инициализирует — : PtrList(nullptr), PtrListEnd(&PtrList), Forward(nullptr), RefCount(0), Access(NoAccess), Alias(SetMustAlias), Volatile(false)
232 Пустое тело функции.
```

<a id="sym-1915388"></a>

## llvm::AliasSet::AliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 235 · prototype

```
llvm::AliasSet::AliasSet(const AliasSet & AS)
```

Явное объявление · строки 235–235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1915389"></a>

## llvm::AliasSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 236 · prototype

```
void llvm::AliasSet::operator =(const AliasSet & AS)
```

Явное объявление · строки 236–236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915390"></a>

## llvm::AliasSet::getSomePointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 238 · function

```
PointerRec * llvm::AliasSet::getSomePointer() const
```

AST · строки 238–240

```
239 Возвращает PtrList
```

<a id="sym-1915391"></a>

## llvm::AliasSet::getForwardedTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 245 · function

```
AliasSet * llvm::AliasSet::getForwardedTarget(AliasSetTracker & AST)
```

AST · строки 245–255

```
246 Если (!Forward)
246   Возвращает this
248 Объявляет — AliasSet *Dest = Forward->getForwardedTarget(AST);
249 Если (Dest != Forward)
250   Вызывает Dest->addRef()
251   Вызывает Forward->dropRef(AST)
252   Записывает в Forward значение Dest
254 Возвращает Dest
```

<a id="sym-1915392"></a>

## llvm::AliasSet::removeFromTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 257 · prototype

```
void llvm::AliasSet::removeFromTracker(AliasSetTracker & AST)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 152](symbols-1916.md#sym-1915363)

<a id="sym-1915393"></a>

## llvm::AliasSet::addPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 259 · prototype

```
void llvm::AliasSet::addPointer(AliasSetTracker & AST,PointerRec & Entry,uint64_t Size,const AAMDNodes & AAInfo,bool KnownMustAlias=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915394"></a>

## llvm::AliasSet::addUnknownInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 262 · prototype

```
void llvm::AliasSet::addUnknownInst(Instruction * I,AliasAnalysis & AA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915395"></a>

## llvm::AliasSet::removeUnknownInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 263 · function

```
void llvm::AliasSet::removeUnknownInst(AliasSetTracker & AST,Instruction * I)
```

AST · строки 263–273

```
264 Объявляет — bool WasEmpty = UnknownInsts.empty();
265 Цикл — for (size_t i = 0, e = UnknownInsts.size(); i != e; ++i)
266   Если (UnknownInsts[i] == I)
267     Записывает в UnknownInsts[i] значение UnknownInsts.back()
268     Вызывает UnknownInsts.pop_back()
269     Операция — --i
269     Операция — --e
271 Если (!WasEmpty && UnknownInsts.empty())
272   Вызывает dropRef(AST)
```

<a id="sym-1915396"></a>

## llvm::AliasSet::setVolatile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 274 · function

```
void llvm::AliasSet::setVolatile()
```

Выполняет присваивание Volatile из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–274

```
274 Записывает в Volatile значение true
```

<a id="sym-1915397"></a>

## llvm::AliasSet::aliasesPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 280 · prototype

```
bool llvm::AliasSet::aliasesPointer(const Value * Ptr,uint64_t Size,const AAMDNodes & AAInfo,AliasAnalysis & AA) const
```

Комментарий исходника

```
aliasesPointer - Return true if the specified pointer "may" (or must)
alias one of the members in the set.
```

<a id="sym-1915398"></a>

## llvm::AliasSet::aliasesUnknownInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 282 · prototype

```
bool llvm::AliasSet::aliasesUnknownInst(const Instruction * Inst,AliasAnalysis & AA) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915399"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 285 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const AliasSet & AS)
```

Границы Ctags · строки 285–288

```
286 Вызывает AS.print(OS)
287 Возвращает OS
```

<a id="sym-1915400"></a>

## llvm::AliasSetTracker::ASTCallbackVH::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 296 · prototype

```
void llvm::AliasSetTracker::ASTCallbackVH::deleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915401"></a>

## llvm::AliasSetTracker::ASTCallbackVH::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 297 · prototype

```
void llvm::AliasSetTracker::ASTCallbackVH::allUsesReplacedWith(Value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915402"></a>

## llvm::AliasSetTracker::ASTCallbackVH::ASTCallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 299 · prototype

```
llvm::AliasSetTracker::ASTCallbackVH::ASTCallbackVH(Value * V,AliasSetTracker * AST=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915403"></a>

## llvm::AliasSetTracker::ASTCallbackVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 300 · prototype

```
ASTCallbackVH & llvm::AliasSetTracker::ASTCallbackVH::operator =(Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915404"></a>

## llvm::AliasSetTracker::AliasSetTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 320 · function

```
llvm::AliasSetTracker::AliasSetTracker(AliasAnalysis & aa)
```

AST · строки 320–320

```
320 Инициализирует — : AA(aa)
320 Пустое тело функции.
```

<a id="sym-1915405"></a>

## llvm::AliasSetTracker::~AliasSetTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 321 · function

```
llvm::AliasSetTracker::~AliasSetTracker()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–321

```
321 Вызывает clear()
```

<a id="sym-1915406"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 335 · prototype

```
bool llvm::AliasSetTracker::add(Value * Ptr,uint64_t Size,const AAMDNodes & AAInfo)
```

Комментарий исходника

```
add methods - These methods are used to add different types of
instructions to the alias sets.  Adding a new instruction can result in
one of three actions happening:

1. If the instruction doesn't alias any other sets, create a new set.
2. If the instruction aliases exactly one set, add it to the set
3. If the instruction aliases multiple sets, merge the sets, and add
the instruction to the result.

These methods return true if inserting the instruction resulted in the
addition of a new alias set (i.e., the pointer did not alias anything).
```

<a id="sym-1915407"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 336 · prototype

```
bool llvm::AliasSetTracker::add(LoadInst * LI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915408"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 337 · prototype

```
bool llvm::AliasSetTracker::add(StoreInst * SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915409"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 338 · prototype

```
bool llvm::AliasSetTracker::add(VAArgInst * VAAI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915410"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 339 · prototype

```
bool llvm::AliasSetTracker::add(Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915411"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 340 · prototype

```
void llvm::AliasSetTracker::add(BasicBlock & BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915412"></a>

## llvm::AliasSetTracker::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 341 · prototype

```
void llvm::AliasSetTracker::add(const AliasSetTracker & AST)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915413"></a>

## llvm::AliasSetTracker::addUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 342 · prototype

```
bool llvm::AliasSetTracker::addUnknown(Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915414"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 348 · prototype

```
bool llvm::AliasSetTracker::remove(Value * Ptr,uint64_t Size,const AAMDNodes & AAInfo)
```

Комментарий исходника

```
remove methods - These methods are used to remove all entries that might
be aliased by the specified instruction.  These methods return true if any
alias sets were eliminated.
Remove a location
```

<a id="sym-1915415"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 349 · prototype

```
bool llvm::AliasSetTracker::remove(LoadInst * LI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915416"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 350 · prototype

```
bool llvm::AliasSetTracker::remove(StoreInst * SI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915417"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 351 · prototype

```
bool llvm::AliasSetTracker::remove(VAArgInst * VAAI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915418"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 352 · prototype

```
bool llvm::AliasSetTracker::remove(Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915419"></a>

## llvm::AliasSetTracker::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 353 · prototype

```
void llvm::AliasSetTracker::remove(AliasSet & AS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915420"></a>

## llvm::AliasSetTracker::removeUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 354 · prototype

```
bool llvm::AliasSetTracker::removeUnknown(Instruction * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915421"></a>

## llvm::AliasSetTracker::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 356 · prototype

```
void llvm::AliasSetTracker::clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-1916.md#sym-1915405)

<a id="sym-1915422"></a>

## llvm::AliasSetTracker::getAliasSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 360 · function

```
const ilist<AliasSet> & llvm::AliasSetTracker::getAliasSets() const
```

Границы Ctags · строки 360–360

```
360 Возвращает AliasSets
```

<a id="sym-1915423"></a>

## llvm::AliasSetTracker::getAliasSetForPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 366 · prototype

```
AliasSet & llvm::AliasSetTracker::getAliasSetForPointer(Value * P,uint64_t Size,const AAMDNodes & AAInfo,bool * New=nullptr)
```

Комментарий исходника

```
getAliasSetForPointer - Return the alias set that the specified pointer
lives in.  If the New argument is non-null, this method sets the value to
true if a new alias set is created to contain the pointer (because the
pointer didn't alias anything).
```

<a id="sym-1915424"></a>

## llvm::AliasSetTracker::getAliasSetForPointerIfExists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 372 · function

```
AliasSet * llvm::AliasSetTracker::getAliasSetForPointerIfExists(const Value * P,uint64_t Size,const AAMDNodes & AAInfo)
```

Возвращает результат findAliasSetForPointer с аргументами P, Size, AAInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает findAliasSetForPointer(P, Size, AAInfo)
```

<a id="sym-1915425"></a>

## llvm::AliasSetTracker::containsPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 380 · prototype

```
bool llvm::AliasSetTracker::containsPointer(const Value * P,uint64_t Size,const AAMDNodes & AAInfo) const
```

Комментарий исходника

```
containsPointer - Return true if the specified location is represented by
this alias set, false otherwise.  This does not modify the AST object or
alias sets.
```

<a id="sym-1915426"></a>

## llvm::AliasSetTracker::containsUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 385 · prototype

```
bool llvm::AliasSetTracker::containsUnknown(const Instruction * I) const
```

Комментарий исходника

```
Return true if the specified instruction "may" (or must) alias one of the
members in any of the sets.
```

<a id="sym-1915427"></a>

## llvm::AliasSetTracker::getAliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 389 · function

```
AliasAnalysis & llvm::AliasSetTracker::getAliasAnalysis() const
```

Границы Ctags · строки 389–389

```
389 Возвращает AA
```

<a id="sym-1915428"></a>

## llvm::AliasSetTracker::deleteValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 396 · prototype

```
void llvm::AliasSetTracker::deleteValue(Value * PtrVal)
```

Комментарий исходника

```
deleteValue method - This method is used to remove a pointer value from
the AliasSetTracker entirely.  It should be used when an instruction is
deleted from the program to update the AST.  If you don't use this, you
would have dangling pointers to deleted instructions.
```

<a id="sym-1915429"></a>

## llvm::AliasSetTracker::copyValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 404 · prototype

```
void llvm::AliasSetTracker::copyValue(Value * From,Value * To)
```

Комментарий исходника

```
copyValue - This method should be used whenever a preexisting value in the
program is copied or cloned, introducing a new value.  Note that it is ok
for clients that use this method to introduce the same value multiple
times: if the tracker already knows about a value, it will ignore the
request.
```

<a id="sym-1915430"></a>

## llvm::AliasSetTracker::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 410 · function

```
const_iterator llvm::AliasSetTracker::begin() const
```

Возвращает результат AliasSets.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает AliasSets.begin()
```

<a id="sym-1915431"></a>

## llvm::AliasSetTracker::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 411 · function

```
const_iterator llvm::AliasSetTracker::end() const
```

Возвращает результат AliasSets.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает AliasSets.end()
```

<a id="sym-1915432"></a>

## llvm::AliasSetTracker::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 413 · function

```
iterator llvm::AliasSetTracker::begin()
```

Возвращает результат AliasSets.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает AliasSets.begin()
```

<a id="sym-1915433"></a>

## llvm::AliasSetTracker::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 414 · function

```
iterator llvm::AliasSetTracker::end()
```

Возвращает результат AliasSets.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает AliasSets.end()
```

<a id="sym-1915434"></a>

## llvm::AliasSetTracker::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 416 · prototype

```
void llvm::AliasSetTracker::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915435"></a>

## llvm::AliasSetTracker::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 417 · prototype

```
void llvm::AliasSetTracker::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915436"></a>

## llvm::AliasSetTracker::removeAliasSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 421 · prototype

```
void llvm::AliasSetTracker::removeAliasSet(AliasSet * AS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915437"></a>

## llvm::AliasSetTracker::getEntryFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 425 · function

```
AliasSet::PointerRec & llvm::AliasSetTracker::getEntryFor(Value * V)
```

Границы Ctags · строки 425–430

```
426 Объявляет — AliasSet::PointerRec *&Entry = PointerMap[ASTCallbackVH(V, this)];
427 Если (!Entry)
428   Записывает в Entry значение new AliasSet::PointerRec(V)
429 Возвращает *Entry
```

<a id="sym-1915438"></a>

## llvm::AliasSetTracker::addPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 432 · function

```
AliasSet & llvm::AliasSetTracker::addPointer(Value * P,uint64_t Size,const AAMDNodes & AAInfo,AliasSet::AccessLattice E,bool & NewSet)
```

Границы Ctags · строки 432–439

```
435 Записывает в NewSet значение false
436 Объявляет — AliasSet &AS = getAliasSetForPointer(P, Size, AAInfo, &NewSet);
437 Обновляет AS.Access операцией |= с E
438 Возвращает AS
```

<a id="sym-1915439"></a>

## llvm::AliasSetTracker::findAliasSetForPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 440 · prototype

```
AliasSet * llvm::AliasSetTracker::findAliasSetForPointer(const Value * Ptr,uint64_t Size,const AAMDNodes & AAInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 374](symbols-1916.md#sym-1915424)

<a id="sym-1915440"></a>

## llvm::AliasSetTracker::findAliasSetForUnknownInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 443 · prototype

```
AliasSet * llvm::AliasSetTracker::findAliasSetForUnknownInst(Instruction * Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915441"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AliasSetTracker.h, строка 446 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const AliasSetTracker & AST)
```

Границы Ctags · строки 446–449

```
447 Вызывает AST.print(OS)
448 Возвращает OS
```

<a id="sym-1915442"></a>

## llvm::AssumptionCache::scanFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 60 · prototype

```
void llvm::AssumptionCache::scanFunction()
```

Комментарий исходника

```
\brief Scan the function for assumptions and add them to the cache.
```

<a id="sym-1915443"></a>

## llvm::AssumptionCache::AssumptionCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 65 · function

```
llvm::AssumptionCache::AssumptionCache(Function & F)
```

AST · строки 65–65

```
65 Инициализирует — : F(F), Scanned(false)
65 Пустое тело функции.
```

<a id="sym-1915444"></a>

## llvm::AssumptionCache::registerAssumption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 71 · prototype

```
void llvm::AssumptionCache::registerAssumption(CallInst * CI)
```

Комментарий исходника

```
\brief Add an @llvm.assume intrinsic to this function's cache.

The call passed in must be an instruction within this fuction and must
not already be in the cache.
```

<a id="sym-1915445"></a>

## llvm::AssumptionCache::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 76 · function

```
void llvm::AssumptionCache::clear()
```

AST · строки 76–79

```
77 Вызывает AssumeHandles.clear()
78 Записывает в Scanned значение false
```

<a id="sym-1915446"></a>

## llvm::AssumptionCache::assumptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 89 · function

```
MutableArrayRef<WeakVH> llvm::AssumptionCache::assumptions()
```

AST · строки 89–93

```
90 Если (!Scanned)
91   Вызывает scanFunction()
92 Возвращает AssumeHandles
```

<a id="sym-1915447"></a>

## llvm::AssumptionAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 107 · function

```
void * llvm::AssumptionAnalysis::ID()
```

AST · строки 107–107

```
107 Возвращает (void *)&PassID
```

<a id="sym-1915448"></a>

## llvm::AssumptionAnalysis::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 110 · function

```
StringRef llvm::AssumptionAnalysis::name()
```

AST · строки 110–110

```
110 Возвращает "AssumptionAnalysis"
```

<a id="sym-1915449"></a>

## llvm::AssumptionAnalysis::AssumptionAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 112 · function

```
llvm::AssumptionAnalysis::AssumptionAnalysis()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1915450"></a>

## llvm::AssumptionAnalysis::AssumptionAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 113 · function

```
llvm::AssumptionAnalysis::AssumptionAnalysis(const AssumptionAnalysis & Arg)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1915451"></a>

## llvm::AssumptionAnalysis::AssumptionAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 114 · function

```
llvm::AssumptionAnalysis::AssumptionAnalysis(AssumptionAnalysis && Arg)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1915452"></a>

## llvm::AssumptionAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 115 · function

```
AssumptionAnalysis & llvm::AssumptionAnalysis::operator =(const AssumptionAnalysis & RHS)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 115–115

```
115 Возвращает *this
```

<a id="sym-1915453"></a>

## llvm::AssumptionAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 116 · function

```
AssumptionAnalysis & llvm::AssumptionAnalysis::operator =(AssumptionAnalysis && RHS)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 116–116

```
116 Возвращает *this
```

<a id="sym-1915454"></a>

## llvm::AssumptionAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 118 · function

```
AssumptionCache llvm::AssumptionAnalysis::run(Function & F)
```

Возвращает результат AssumptionCache с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает AssumptionCache(F)
```

<a id="sym-1915455"></a>

## llvm::AssumptionPrinterPass::AssumptionPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 126 · function

```
llvm::AssumptionPrinterPass::AssumptionPrinterPass(raw_ostream & OS)
```

AST · строки 126–126

```
126 Инициализирует — : OS(OS)
126 Пустое тело функции.
```

<a id="sym-1915456"></a>

## llvm::AssumptionPrinterPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 127 · prototype

```
PreservedAnalyses llvm::AssumptionPrinterPass::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915457"></a>

## llvm::AssumptionPrinterPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 129 · function

```
StringRef llvm::AssumptionPrinterPass::name()
```

AST · строки 129–129

```
129 Возвращает "AssumptionPrinterPass"
```

<a id="sym-1915458"></a>

## llvm::AssumptionCacheTracker::FunctionCallbackVH::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 145 · prototype

```
void llvm::AssumptionCacheTracker::FunctionCallbackVH::deleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915459"></a>

## llvm::AssumptionCacheTracker::FunctionCallbackVH::FunctionCallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 150 · function

```
llvm::AssumptionCacheTracker::FunctionCallbackVH::FunctionCallbackVH(Value * V,AssumptionCacheTracker * ACT=nullptr)
```

AST · строки 150–151

```
151 Инициализирует — : CallbackVH(V), ACT(ACT)
151 Пустое тело функции.
```

<a id="sym-1915460"></a>

## llvm::AssumptionCacheTracker::getAssumptionCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 165 · prototype

```
AssumptionCache & llvm::AssumptionCacheTracker::getAssumptionCache(Function & F)
```

Комментарий исходника

```
\brief Get the cached assumptions for a function.

If no assumptions are cached, this will scan the function. Otherwise, the
existing cache will be returned.
```

<a id="sym-1915461"></a>

## llvm::AssumptionCacheTracker::AssumptionCacheTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 167 · prototype

```
llvm::AssumptionCacheTracker::AssumptionCacheTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915462"></a>

## llvm::AssumptionCacheTracker::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 170 · function

```
void llvm::AssumptionCacheTracker::releaseMemory()
```

Передаёт управление AssumptionCaches.shrink_and_clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает AssumptionCaches.shrink_and_clear()
```

<a id="sym-1915463"></a>

## llvm::AssumptionCacheTracker::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 172 · prototype

```
void llvm::AssumptionCacheTracker::verifyAnalysis() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-1916.md#sym-1915464)

<a id="sym-1915464"></a>

## llvm::AssumptionCacheTracker::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/AssumptionCache.h, строка 173 · function

```
bool llvm::AssumptionCacheTracker::doFinalization(Module &)
```

AST · строки 173–176

```
174 Вызывает verifyAnalysis()
175 Возвращает false
```

<a id="sym-1915465"></a>

## llvm::BlockFrequencyInfo::BlockFrequencyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 35 · prototype

```
llvm::BlockFrequencyInfo::BlockFrequencyInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915466"></a>

## llvm::BlockFrequencyInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 39 · prototype

```
void llvm::BlockFrequencyInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915467"></a>

## llvm::BlockFrequencyInfo::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 41 · prototype

```
bool llvm::BlockFrequencyInfo::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915468"></a>

## llvm::BlockFrequencyInfo::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 42 · prototype

```
void llvm::BlockFrequencyInfo::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915469"></a>

## llvm::BlockFrequencyInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 43 · prototype

```
void llvm::BlockFrequencyInfo::print(raw_ostream & O,const Module * M) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915470"></a>

## llvm::BlockFrequencyInfo::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 44 · prototype

```
const Function * llvm::BlockFrequencyInfo::getFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915471"></a>

## llvm::BlockFrequencyInfo::view

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 45 · prototype

```
void llvm::BlockFrequencyInfo::view() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915472"></a>

## llvm::BlockFrequencyInfo::getBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 52 · prototype

```
BlockFrequency llvm::BlockFrequencyInfo::getBlockFreq(const BasicBlock * BB) const
```

Комментарий исходника

```
getblockFreq - Return block frequency. Return 0 if we don't have the
information. Please note that initial frequency is equal to ENTRY_FREQ. It
means that we should not rely on the value itself, but only on the
comparison to the other block frequencies. We do this to avoid using of
floating points.
```

<a id="sym-1915473"></a>

## llvm::BlockFrequencyInfo::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 56 · prototype

```
raw_ostream & llvm::BlockFrequencyInfo::printBlockFreq(raw_ostream & OS,const BlockFrequency Freq) const
```

Комментарий исходника

```
Print the block frequency Freq to OS using the current functions entry
frequency to convert freq into a relative decimal form.
```

<a id="sym-1915474"></a>

## llvm::BlockFrequencyInfo::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 60 · prototype

```
raw_ostream & llvm::BlockFrequencyInfo::printBlockFreq(raw_ostream & OS,const BasicBlock * BB) const
```

Комментарий исходника

```
Convenience method that attempts to look up the frequency associated with
BB and print it to OS.
```

<a id="sym-1915475"></a>

## llvm::BlockFrequencyInfo::getEntryFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfo.h, строка 62 · prototype

```
uint64_t llvm::BlockFrequencyInfo::getEntryFreq() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915476"></a>

## llvm::bfi_detail::BlockMass::BlockMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 71 · function

```
llvm::bfi_detail::BlockMass::BlockMass()
```

AST · строки 71–71

```
71 Инициализирует — : Mass(0)
71 Пустое тело функции.
```

<a id="sym-1915477"></a>

## llvm::bfi_detail::BlockMass::BlockMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 72 · function

```
llvm::bfi_detail::BlockMass::BlockMass(uint64_t Mass)
```

AST · строки 72–72

```
72 Инициализирует — : Mass(Mass)
72 Пустое тело функции.
```

<a id="sym-1915478"></a>

## llvm::bfi_detail::BlockMass::getEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 74 · function

```
BlockMass llvm::bfi_detail::BlockMass::getEmpty()
```

Возвращает результат BlockMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает BlockMass()
```

<a id="sym-1915479"></a>

## llvm::bfi_detail::BlockMass::getFull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 75 · function

```
BlockMass llvm::bfi_detail::BlockMass::getFull()
```

Возвращает результат BlockMass с аргументами UINT64_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает BlockMass(UINT64_MAX)
```

<a id="sym-1915480"></a>

## llvm::bfi_detail::BlockMass::getMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 77 · function

```
uint64_t llvm::bfi_detail::BlockMass::getMass() const
```

AST · строки 77–77

```
77 Возвращает Mass
```

<a id="sym-1915481"></a>

## llvm::bfi_detail::BlockMass::isFull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 79 · function

```
bool llvm::bfi_detail::BlockMass::isFull() const
```

Результат определяет оператор == для левого операнда Mass и правого операнда UINT64_MAX.

AST · строки 79–79

```
79 Возвращает Mass == UINT64_MAX
```

<a id="sym-1915482"></a>

## llvm::bfi_detail::BlockMass::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 80 · function

```
bool llvm::bfi_detail::BlockMass::isEmpty() const
```

Возвращает результат применения оператора ! к Mass.

AST · строки 80–80

```
80 Возвращает !Mass
```

<a id="sym-1915483"></a>

## llvm::bfi_detail::BlockMass::operator !

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 82 · function

```
bool llvm::bfi_detail::BlockMass::operator !() const
```

Возвращает результат isEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает isEmpty()
```

<a id="sym-1915484"></a>

## llvm::bfi_detail::BlockMass::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 87 · function

```
BlockMass & llvm::bfi_detail::BlockMass::operator +=(const BlockMass & X)
```

Границы Ctags · строки 87–91

```
88 Объявляет — uint64_t Sum = Mass + X.Mass;
89 Записывает в Mass значение Sum < Mass ? UINT64_MAX : Sum
90 Возвращает *this
```

<a id="sym-1915485"></a>

## llvm::bfi_detail::BlockMass::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 97 · function

```
BlockMass & llvm::bfi_detail::BlockMass::operator -=(const BlockMass & X)
```

Границы Ctags · строки 97–101

```
98 Объявляет — uint64_t Diff = Mass - X.Mass;
99 Записывает в Mass значение Diff > Mass ? 0 : Diff
100 Возвращает *this
```

<a id="sym-1915486"></a>

## llvm::bfi_detail::BlockMass::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 103 · function

```
BlockMass & llvm::bfi_detail::BlockMass::operator *=(const BranchProbability & P)
```

Границы Ctags · строки 103–106

```
104 Записывает в Mass значение P.scale(Mass)
105 Возвращает *this
```

<a id="sym-1915487"></a>

## llvm::bfi_detail::BlockMass::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 108 · function

```
bool llvm::bfi_detail::BlockMass::operator ==(const BlockMass & X) const
```

Результат определяет оператор == для левого операнда Mass и правого операнда X.Mass.

AST · строки 108–108

```
108 Возвращает Mass == X.Mass
```

<a id="sym-1915488"></a>

## llvm::bfi_detail::BlockMass::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 109 · function

```
bool llvm::bfi_detail::BlockMass::operator !=(const BlockMass & X) const
```

Результат определяет оператор != для левого операнда Mass и правого операнда X.Mass.

AST · строки 109–109

```
109 Возвращает Mass != X.Mass
```

<a id="sym-1915489"></a>

## llvm::bfi_detail::BlockMass::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 110 · function

```
bool llvm::bfi_detail::BlockMass::operator <=(const BlockMass & X) const
```

Результат определяет оператор <= для левого операнда Mass и правого операнда X.Mass.

AST · строки 110–110

```
110 Возвращает Mass <= X.Mass
```

<a id="sym-1915490"></a>

## llvm::bfi_detail::BlockMass::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 111 · function

```
bool llvm::bfi_detail::BlockMass::operator >=(const BlockMass & X) const
```

Результат определяет оператор >= для левого операнда Mass и правого операнда X.Mass.

AST · строки 111–111

```
111 Возвращает Mass >= X.Mass
```

<a id="sym-1915491"></a>

## llvm::bfi_detail::BlockMass::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 112 · function

```
bool llvm::bfi_detail::BlockMass::operator <(const BlockMass & X) const
```

Результат определяет оператор < для левого операнда Mass и правого операнда X.Mass.

AST · строки 112–112

```
112 Возвращает Mass < X.Mass
```

<a id="sym-1915492"></a>

## llvm::bfi_detail::BlockMass::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 113 · function

```
bool llvm::bfi_detail::BlockMass::operator >(const BlockMass & X) const
```

Результат определяет оператор > для левого операнда Mass и правого операнда X.Mass.

AST · строки 113–113

```
113 Возвращает Mass > X.Mass
```

<a id="sym-1915493"></a>

## llvm::bfi_detail::BlockMass::toScaled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 119 · prototype

```
ScaledNumber<uint64_t> llvm::bfi_detail::BlockMass::toScaled() const
```

Комментарий исходника

```
\brief Convert to scaled number.

Convert to \a ScaledNumber.  \a isFull() gives 1.0, while \a isEmpty()
gives slightly above 0.0.
```

<a id="sym-1915494"></a>

## llvm::bfi_detail::BlockMass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 121 · prototype

```
void llvm::bfi_detail::BlockMass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915495"></a>

## llvm::bfi_detail::BlockMass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 122 · prototype

```
raw_ostream & llvm::bfi_detail::BlockMass::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915496"></a>

## llvm::bfi_detail::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 125 · function

```
BlockMass llvm::bfi_detail::operator +(const BlockMass & L,const BlockMass & R)
```

AST · строки 125–127

```
126 Возвращает BlockMass(L) += R
```

<a id="sym-1915497"></a>

## llvm::bfi_detail::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 128 · function

```
BlockMass llvm::bfi_detail::operator -(const BlockMass & L,const BlockMass & R)
```

AST · строки 128–130

```
129 Возвращает BlockMass(L) -= R
```

<a id="sym-1915498"></a>

## llvm::bfi_detail::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 131 · function

```
BlockMass llvm::bfi_detail::operator *(const BlockMass & L,const BranchProbability & R)
```

AST · строки 131–133

```
132 Возвращает BlockMass(L) *= R
```

<a id="sym-1915499"></a>

## llvm::bfi_detail::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 134 · function

```
BlockMass llvm::bfi_detail::operator *(const BranchProbability & L,const BlockMass & R)
```

AST · строки 134–136

```
135 Возвращает BlockMass(R) *= L
```

<a id="sym-1915500"></a>

## llvm::bfi_detail::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 138 · function

```
raw_ostream & llvm::bfi_detail::operator <<(raw_ostream & OS,const BlockMass & X)
```

Возвращает результат X.print с аргументами OS. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–140

```
139 Возвращает X.print(OS)
```

<a id="sym-1915501"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 172 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator ==(const BlockNode & X) const
```

Результат определяет оператор == для левого операнда Index и правого операнда X.Index.

AST · строки 172–172

```
172 Возвращает Index == X.Index
```

<a id="sym-1915502"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 173 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator !=(const BlockNode & X) const
```

Результат определяет оператор != для левого операнда Index и правого операнда X.Index.

AST · строки 173–173

```
173 Возвращает Index != X.Index
```

<a id="sym-1915503"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 174 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator <=(const BlockNode & X) const
```

Результат определяет оператор <= для левого операнда Index и правого операнда X.Index.

AST · строки 174–174

```
174 Возвращает Index <= X.Index
```

<a id="sym-1915504"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 175 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator >=(const BlockNode & X) const
```

Результат определяет оператор >= для левого операнда Index и правого операнда X.Index.

AST · строки 175–175

```
175 Возвращает Index >= X.Index
```

<a id="sym-1915505"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 176 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator <(const BlockNode & X) const
```

Результат определяет оператор < для левого операнда Index и правого операнда X.Index.

AST · строки 176–176

```
176 Возвращает Index < X.Index
```

<a id="sym-1915506"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 177 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::operator >(const BlockNode & X) const
```

Результат определяет оператор > для левого операнда Index и правого операнда X.Index.

AST · строки 177–177

```
177 Возвращает Index > X.Index
```

<a id="sym-1915507"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::BlockNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 179 · function

```
llvm::BlockFrequencyInfoImplBase::BlockNode::BlockNode()
```

AST · строки 179–179

```
179 Инициализирует — : Index(UINT32_MAX)
179 Пустое тело функции.
```

<a id="sym-1915508"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::BlockNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 180 · function

```
llvm::BlockFrequencyInfoImplBase::BlockNode::BlockNode(IndexType Index)
```

AST · строки 180–180

```
180 Инициализирует — : Index(Index)
180 Пустое тело функции.
```

<a id="sym-1915509"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 182 · function

```
bool llvm::BlockFrequencyInfoImplBase::BlockNode::isValid() const
```

AST · строки 182–182

```
182 Возвращает Index <= getMaxIndex()
```

<a id="sym-1915510"></a>

## llvm::BlockFrequencyInfoImplBase::BlockNode::getMaxIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 183 · function

```
size_t llvm::BlockFrequencyInfoImplBase::BlockNode::getMaxIndex()
```

AST · строки 183–183

```
183 Возвращает UINT32_MAX - 1
```

<a id="sym-1915511"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::LoopData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 209 · function

```
llvm::BlockFrequencyInfoImplBase::LoopData::LoopData(LoopData * Parent,const BlockNode & Header)
```

AST · строки 209–211

```
210 Инициализирует — : Parent(Parent), IsPackaged(false), NumHeaders(1), Nodes(1, Header), BackedgeMass(1)
211 Пустое тело функции.
```

<a id="sym-1915512"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::LoopData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 213 · function

```
llvm::BlockFrequencyInfoImplBase::LoopData::LoopData(LoopData * Parent,It1 FirstHeader,It1 LastHeader,It2 FirstOther,It2 LastOther)
```

AST · строки 213–219

```
215 Инициализирует — : Parent(Parent), IsPackaged(false), Nodes(FirstHeader, LastHeader)
216 Записывает в NumHeaders значение Nodes.size()
217 Вызывает Nodes.insert(Nodes.end(), FirstOther, LastOther)
218 Вызывает BackedgeMass.resize(NumHeaders)
```

<a id="sym-1915513"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::isHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 220 · function

```
bool llvm::BlockFrequencyInfoImplBase::LoopData::isHeader(const BlockNode & Node) const
```

AST · строки 220–225

```
221 Если (isIrreducible())
222   Возвращает std::binary_search(Nodes.begin(), Nodes.begin() + NumHeaders, Node)
224 Возвращает Node == Nodes[0]
```

<a id="sym-1915514"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 226 · function

```
BlockNode llvm::BlockFrequencyInfoImplBase::LoopData::getHeader() const
```

Возвращает результат индексирования Nodes значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Nodes.

AST · строки 226–226

```
226 Возвращает Nodes[0]
```

<a id="sym-1915515"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::isIrreducible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 227 · function

```
bool llvm::BlockFrequencyInfoImplBase::LoopData::isIrreducible() const
```

Результат определяет оператор > для левого операнда NumHeaders и правого операнда 1.

AST · строки 227–227

```
227 Возвращает NumHeaders > 1
```

<a id="sym-1915516"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::getHeaderIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 229 · function

```
HeaderMassList::difference_type llvm::BlockFrequencyInfoImplBase::LoopData::getHeaderIndex(const BlockNode & B)
```

AST · строки 229–235

```
230 Вызывает assert(isHeader(B) && "this is only valid on loop header blocks")
231 Если (isIrreducible())
232   Возвращает std::lower_bound(Nodes.begin(), Nodes.begin() + NumHeaders, B) - Nodes.begin()
234 Возвращает 0
```

<a id="sym-1915517"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::members_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 237 · function

```
NodeList::const_iterator llvm::BlockFrequencyInfoImplBase::LoopData::members_begin() const
```

AST · строки 237–239

```
238 Возвращает Nodes.begin() + NumHeaders
```

<a id="sym-1915518"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::members_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 240 · function

```
NodeList::const_iterator llvm::BlockFrequencyInfoImplBase::LoopData::members_end() const
```

Возвращает результат Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Nodes.end()
```

<a id="sym-1915519"></a>

## llvm::BlockFrequencyInfoImplBase::LoopData::members

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 241 · function

```
iterator_range<NodeList::const_iterator> llvm::BlockFrequencyInfoImplBase::LoopData::members() const
```

AST · строки 241–243

```
242 Возвращает make_range(members_begin(), members_end())
```

<a id="sym-1915520"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::WorkingData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 252 · function

```
llvm::BlockFrequencyInfoImplBase::WorkingData::WorkingData(const BlockNode & Node)
```

AST · строки 252–252

```
252 Инициализирует — : Node(Node), Loop(nullptr)
252 Пустое тело функции.
```

<a id="sym-1915521"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::isLoopHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 254 · function

```
bool llvm::BlockFrequencyInfoImplBase::WorkingData::isLoopHeader() const
```

AST · строки 254–254

```
254 Возвращает Loop && Loop->isHeader(Node)
```

<a id="sym-1915522"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::isDoubleLoopHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 255 · function

```
bool llvm::BlockFrequencyInfoImplBase::WorkingData::isDoubleLoopHeader() const
```

AST · строки 255–258

```
256 Возвращает isLoopHeader() && Loop->Parent && Loop->Parent->isIrreducible() && Loop->Parent->isHeader(Node)
```

<a id="sym-1915523"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::getContainingLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 260 · function

```
LoopData * llvm::BlockFrequencyInfoImplBase::WorkingData::getContainingLoop() const
```

AST · строки 260–266

```
261 Если (!isLoopHeader())
262   Возвращает Loop
263 Если (!isDoubleLoopHeader())
264   Возвращает Loop->Parent
265 Возвращает Loop->Parent->Parent
```

<a id="sym-1915524"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::getResolvedNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 281 · function

```
BlockNode llvm::BlockFrequencyInfoImplBase::WorkingData::getResolvedNode() const
```

AST · строки 281–284

```
282 Объявляет — auto L = getPackagedLoop();
283 Возвращает L ? L->getHeader() : Node
```

<a id="sym-1915525"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::getPackagedLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 285 · function

```
LoopData * llvm::BlockFrequencyInfoImplBase::WorkingData::getPackagedLoop() const
```

AST · строки 285–292

```
286 Если (!Loop || !Loop->IsPackaged)
287   Возвращает nullptr
288 Объявляет — auto L = Loop;
289 Цикл с условием — while (L->Parent && L->Parent->IsPackaged)
290   Записывает в L значение L->Parent
291 Возвращает L
```

<a id="sym-1915526"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::getMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 299 · function

```
BlockMass & llvm::BlockFrequencyInfoImplBase::WorkingData::getMass()
```

Границы Ctags · строки 299–305

```
300 Если (!isAPackage())
301   Возвращает Mass
302 Если (!isADoublePackage())
303   Возвращает Loop->Mass
304 Возвращает Loop->Parent->Mass
```

<a id="sym-1915527"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::isPackaged

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 308 · function

```
bool llvm::BlockFrequencyInfoImplBase::WorkingData::isPackaged() const
```

AST · строки 308–308

```
308 Возвращает getResolvedNode() != Node
```

<a id="sym-1915528"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::isAPackage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 310 · function

```
bool llvm::BlockFrequencyInfoImplBase::WorkingData::isAPackage() const
```

AST · строки 310–310

```
310 Возвращает isLoopHeader() && Loop->IsPackaged
```

<a id="sym-1915529"></a>

## llvm::BlockFrequencyInfoImplBase::WorkingData::isADoublePackage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 312 · function

```
bool llvm::BlockFrequencyInfoImplBase::WorkingData::isADoublePackage() const
```

AST · строки 312–314

```
313 Возвращает isDoubleLoopHeader() && Loop->Parent->IsPackaged
```

<a id="sym-1915530"></a>

## llvm::BlockFrequencyInfoImplBase::Weight::Weight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 335 · function

```
llvm::BlockFrequencyInfoImplBase::Weight::Weight()
```

AST · строки 335–335

```
335 Инициализирует — : Type(Local), Amount(0)
335 Пустое тело функции.
```

<a id="sym-1915531"></a>

## llvm::BlockFrequencyInfoImplBase::Weight::Weight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 336 · function

```
llvm::BlockFrequencyInfoImplBase::Weight::Weight(DistType Type,BlockNode TargetNode,uint64_t Amount)
```

AST · строки 336–337

```
337 Инициализирует — : Type(Type), TargetNode(TargetNode), Amount(Amount)
337 Пустое тело функции.
```

<a id="sym-1915532"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::Distribution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 354 · function

```
llvm::BlockFrequencyInfoImplBase::Distribution::Distribution()
```

AST · строки 354–354

```
354 Инициализирует — : Total(0), DidOverflow(false)
354 Пустое тело функции.
```

<a id="sym-1915533"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::addLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 355 · function

```
void llvm::BlockFrequencyInfoImplBase::Distribution::addLocal(const BlockNode & Node,uint64_t Amount)
```

Передаёт управление add с аргументами Node, Amount, Weight::Local. Сам вызов записан как отдельная инструкция.

AST · строки 355–357

```
356 Вызывает add(Node, Amount, Weight::Local)
```

<a id="sym-1915534"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::addExit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 358 · function

```
void llvm::BlockFrequencyInfoImplBase::Distribution::addExit(const BlockNode & Node,uint64_t Amount)
```

Передаёт управление add с аргументами Node, Amount, Weight::Exit. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает add(Node, Amount, Weight::Exit)
```

<a id="sym-1915535"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::addBackedge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 361 · function

```
void llvm::BlockFrequencyInfoImplBase::Distribution::addBackedge(const BlockNode & Node,uint64_t Amount)
```

Передаёт управление add с аргументами Node, Amount, Weight::Backedge. Сам вызов записан как отдельная инструкция.

AST · строки 361–363

```
362 Вызывает add(Node, Amount, Weight::Backedge)
```

<a id="sym-1915536"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::normalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 374 · prototype

```
void llvm::BlockFrequencyInfoImplBase::Distribution::normalize()
```

Комментарий исходника

```
\brief Normalize the distribution.

Combines multiple edges to the same \a Weight::TargetNode and scales
down so that \a Total fits into 32-bits.

This is linear in the size of \a Weights.  For the vast majority of
cases, adjacent edge weights are combined by sorting WeightList and
combining adjacent weights.  However, for very large edge lists an
auxiliary hash table is used.
```

<a id="sym-1915537"></a>

## llvm::BlockFrequencyInfoImplBase::Distribution::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 377 · prototype

```
void llvm::BlockFrequencyInfoImplBase::Distribution::add(const BlockNode & Node,uint64_t Amount,Weight::DistType Type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 356](symbols-1916.md#sym-1915533) · [строка 359](symbols-1916.md#sym-1915534) · [строка 362](symbols-1916.md#sym-1915535)

<a id="sym-1915538"></a>

## llvm::BlockFrequencyInfoImplBase::addLoopSuccessorsToDist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 395 · prototype

```
bool llvm::BlockFrequencyInfoImplBase::addLoopSuccessorsToDist(const LoopData * OuterLoop,LoopData & Loop,Distribution & Dist)
```

Комментарий исходника

```
\brief Add all edges out of a packaged loop to the distribution.

Adds all edges from LocalLoopHead to Dist.  Calls addToDist() to add each
successor edge.

\return \c true unless there's an irreducible backedge.
```

<a id="sym-1915539"></a>

## llvm::BlockFrequencyInfoImplBase::addToDist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 405 · prototype

```
bool llvm::BlockFrequencyInfoImplBase::addToDist(Distribution & Dist,const LoopData * OuterLoop,const BlockNode & Pred,const BlockNode & Succ,uint64_t Weight)
```

Комментарий исходника

```
\brief Add an edge to the distribution.

Adds an edge to Succ to Dist.  If \c LoopHead.isValid(), then whether the
edge is local/exit/backedge is in the context of LoopHead.  Otherwise,
every edge should be a local edge (since all the loops are packaged up).

\return \c true unless aborted due to an irreducible backedge.
```

<a id="sym-1915540"></a>

## llvm::BlockFrequencyInfoImplBase::getLoopPackage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 408 · function

```
LoopData & llvm::BlockFrequencyInfoImplBase::getLoopPackage(const BlockNode & Head)
```

Границы Ctags · строки 408–412

```
409 Вызывает assert(Head.Index < Working.size())
410 Вызывает assert(Working[Head.Index].isLoopHeader())
411 Возвращает *Working[Head.Index].Loop
```

<a id="sym-1915541"></a>

## llvm::BlockFrequencyInfoImplBase::analyzeIrreducible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 422 · prototype

```
iterator_range<std::list<LoopData>::iterator> llvm::BlockFrequencyInfoImplBase::analyzeIrreducible(const bfi_detail::IrreducibleGraph & G,LoopData * OuterLoop,std::list<LoopData>::iterator Insert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915542"></a>

## llvm::BlockFrequencyInfoImplBase::updateLoopWithIrreducible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 431 · prototype

```
void llvm::BlockFrequencyInfoImplBase::updateLoopWithIrreducible(LoopData & OuterLoop)
```

Комментарий исходника

```
\brief Update a loop after packaging irreducible SCCs inside of it.

Update \c OuterLoop.  Before finding irreducible control flow, it was
partway through \a computeMassInLoop(), so \a LoopData::Exits and \a
LoopData::BackedgeMass need to be reset.  Also, nodes that were packaged
up need to be removed from \a OuterLoop::Nodes.
```

<a id="sym-1915543"></a>

## llvm::BlockFrequencyInfoImplBase::distributeMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 439 · prototype

```
void llvm::BlockFrequencyInfoImplBase::distributeMass(const BlockNode & Source,LoopData * OuterLoop,Distribution & Dist)
```

Комментарий исходника

```
\brief Distribute mass according to a distribution.

Distributes the mass in Source according to Dist.  If LoopHead.isValid(),
backedges and exits are stored in its entry in Loops.

Mass is distributed in parallel from two copies of the source mass.
```

<a id="sym-1915544"></a>

## llvm::BlockFrequencyInfoImplBase::computeLoopScale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 443 · prototype

```
void llvm::BlockFrequencyInfoImplBase::computeLoopScale(LoopData & Loop)
```

Комментарий исходника

```
\brief Compute the loop scale for a loop.
```

<a id="sym-1915545"></a>

## llvm::BlockFrequencyInfoImplBase::adjustLoopHeaderMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 453 · prototype

```
void llvm::BlockFrequencyInfoImplBase::adjustLoopHeaderMass(LoopData & Loop)
```

Комментарий исходника

```
Adjust the mass of all headers in an irreducible loop.

Initially, irreducible loops are assumed to distribute their mass
equally among its headers. This can lead to wrong frequency estimates
since some headers may be executed more frequently than others.

This adjusts header mass distribution so it matches the weights of
the backedges going into each of the loop headers.
```

<a id="sym-1915546"></a>

## llvm::BlockFrequencyInfoImplBase::packageLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 456 · prototype

```
void llvm::BlockFrequencyInfoImplBase::packageLoop(LoopData & Loop)
```

Комментарий исходника

```
\brief Package up a loop.
```

<a id="sym-1915547"></a>

## llvm::BlockFrequencyInfoImplBase::unwrapLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 459 · prototype

```
void llvm::BlockFrequencyInfoImplBase::unwrapLoops()
```

Комментарий исходника

```
\brief Unwrap loops.
```

<a id="sym-1915548"></a>

## llvm::BlockFrequencyInfoImplBase::finalizeMetrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 465 · prototype

```
void llvm::BlockFrequencyInfoImplBase::finalizeMetrics()
```

Комментарий исходника

```
\brief Finalize frequency metrics.

Calculates final frequencies and cleans up no-longer-needed data
structures.
```

<a id="sym-1915549"></a>

## llvm::BlockFrequencyInfoImplBase::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 468 · prototype

```
void llvm::BlockFrequencyInfoImplBase::clear()
```

Комментарий исходника

```
\brief Clear all memory.
```

<a id="sym-1915550"></a>

## llvm::BlockFrequencyInfoImplBase::getBlockName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 470 · prototype

```
std::string llvm::BlockFrequencyInfoImplBase::getBlockName(const BlockNode & Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915551"></a>

## llvm::BlockFrequencyInfoImplBase::getLoopName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 471 · prototype

```
std::string llvm::BlockFrequencyInfoImplBase::getLoopName(const LoopData & Loop) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915552"></a>

## llvm::BlockFrequencyInfoImplBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 473 · function

```
raw_ostream & llvm::BlockFrequencyInfoImplBase::print(raw_ostream & OS) const
```

Границы Ctags · строки 473–473

```
473 Возвращает OS
```

<a id="sym-1915553"></a>

## llvm::BlockFrequencyInfoImplBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 474 · function

```
void llvm::BlockFrequencyInfoImplBase::dump() const
```

AST · строки 474–474

```
474 Вызывает print(dbgs())
```

<a id="sym-1915554"></a>

## llvm::BlockFrequencyInfoImplBase::getFloatingBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 476 · prototype

```
Scaled64 llvm::BlockFrequencyInfoImplBase::getFloatingBlockFreq(const BlockNode & Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915555"></a>

## llvm::BlockFrequencyInfoImplBase::getBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 478 · prototype

```
BlockFrequency llvm::BlockFrequencyInfoImplBase::getBlockFreq(const BlockNode & Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915556"></a>

## llvm::BlockFrequencyInfoImplBase::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 480 · prototype

```
raw_ostream & llvm::BlockFrequencyInfoImplBase::printBlockFreq(raw_ostream & OS,const BlockNode & Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915557"></a>

## llvm::BlockFrequencyInfoImplBase::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 481 · prototype

```
raw_ostream & llvm::BlockFrequencyInfoImplBase::printBlockFreq(raw_ostream & OS,const BlockFrequency & Freq) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915558"></a>

## llvm::BlockFrequencyInfoImplBase::getEntryFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 484 · function

```
uint64_t llvm::BlockFrequencyInfoImplBase::getEntryFreq() const
```

AST · строки 484–487

```
485 Вызывает assert(!Freqs.empty())
486 Возвращает Freqs[0].Integer
```

<a id="sym-1915559"></a>

## llvm::BlockFrequencyInfoImplBase::~BlockFrequencyInfoImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 492 · function

```
llvm::BlockFrequencyInfoImplBase::~BlockFrequencyInfoImplBase()
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-1915560"></a>

## llvm::bfi_detail::getBlockName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 519 · function

```
std::string llvm::bfi_detail::getBlockName(const BlockT * BB)
```

AST · строки 519–525

```
520 Вызывает assert(BB && "Unexpected nullptr")
521 Объявляет — auto MachineName = "BB" + Twine(BB->getNumber());
522 Если (BB->getBasicBlock())
523   Возвращает (MachineName + "[" + BB->getName() + "]").str()
524 Возвращает MachineName.str()
```

<a id="sym-1915561"></a>

## llvm::bfi_detail::getBlockName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 527 · function

```
std::string llvm::bfi_detail::getBlockName(const BasicBlock * BB)
```

AST · строки 527–530

```
528 Вызывает assert(BB && "Unexpected nullptr")
529 Возвращает BB->getName().str()
```

<a id="sym-1915562"></a>

## llvm::bfi_detail::IrreducibleGraph::IrrNode::IrrNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 556 · function

```
llvm::bfi_detail::IrreducibleGraph::IrrNode::IrrNode(const BlockNode & Node)
```

AST · строки 556–556

```
556 Инициализирует — : Node(Node), NumIn(0)
556 Пустое тело функции.
```

<a id="sym-1915563"></a>

## llvm::bfi_detail::IrreducibleGraph::IrrNode::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 559 · function

```
iterator llvm::bfi_detail::IrreducibleGraph::IrrNode::pred_begin() const
```

Возвращает результат Edges.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает Edges.begin()
```

<a id="sym-1915564"></a>

## llvm::bfi_detail::IrreducibleGraph::IrrNode::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 560 · function

```
iterator llvm::bfi_detail::IrreducibleGraph::IrrNode::succ_begin() const
```

AST · строки 560–560

```
560 Возвращает Edges.begin() + NumIn
```

<a id="sym-1915565"></a>

## llvm::bfi_detail::IrreducibleGraph::IrrNode::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 561 · function

```
iterator llvm::bfi_detail::IrreducibleGraph::IrrNode::pred_end() const
```

Возвращает результат succ_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает succ_begin()
```

<a id="sym-1915566"></a>

## llvm::bfi_detail::IrreducibleGraph::IrrNode::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 562 · function

```
iterator llvm::bfi_detail::IrreducibleGraph::IrrNode::succ_end() const
```

Возвращает результат Edges.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает Edges.end()
```

<a id="sym-1915567"></a>

## llvm::bfi_detail::IrreducibleGraph::IrreducibleGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 579 · function

```
llvm::bfi_detail::IrreducibleGraph::IrreducibleGraph(BFIBase & BFI,const BFIBase::LoopData * OuterLoop,BlockEdgesAdder addBlockEdges)
```

AST · строки 579–583

```
581 Инициализирует — : BFI(BFI), StartIrr(nullptr)
582 Вызывает initialize(OuterLoop, addBlockEdges)
```

<a id="sym-1915568"></a>

## llvm::bfi_detail::IrreducibleGraph::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 586 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::initialize(const BFIBase::LoopData * OuterLoop,BlockEdgesAdder addBlockEdges)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915575)

<a id="sym-1915569"></a>

## llvm::bfi_detail::IrreducibleGraph::addNodesInLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 588 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::addNodesInLoop(const BFIBase::LoopData & OuterLoop)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 605](symbols-1916.md#sym-1915575)

<a id="sym-1915570"></a>

## llvm::bfi_detail::IrreducibleGraph::addNodesInFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 589 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::addNodesInFunction()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 609](symbols-1916.md#sym-1915575)

<a id="sym-1915571"></a>

## llvm::bfi_detail::IrreducibleGraph::addNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 590 · function

```
void llvm::bfi_detail::IrreducibleGraph::addNode(const BlockNode & Node)
```

AST · строки 590–593

```
591 Вызывает Nodes.emplace_back(Node)
592 Записывает в BFI.Working[Node.Index].getMass() значение BlockMass::getEmpty()
```

<a id="sym-1915572"></a>

## llvm::bfi_detail::IrreducibleGraph::indexNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 594 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::indexNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915573"></a>

## llvm::bfi_detail::IrreducibleGraph::addEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 596 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::addEdges(const BlockNode & Node,const BFIBase::LoopData * OuterLoop,BlockEdgesAdder addBlockEdges)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915576)

<a id="sym-1915574"></a>

## llvm::bfi_detail::IrreducibleGraph::addEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 598 · prototype

```
void llvm::bfi_detail::IrreducibleGraph::addEdge(IrrNode & Irr,const BlockNode & Succ,const BFIBase::LoopData * OuterLoop)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 627](symbols-1916.md#sym-1915576)

<a id="sym-1915575"></a>

## llvm::bfi_detail::IrreducibleGraph::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 602 · function

```
void llvm::bfi_detail::IrreducibleGraph::initialize(const BFIBase::LoopData * OuterLoop,BlockEdgesAdder addBlockEdges)
```

AST · строки 602–614

```
604 Если (OuterLoop)
605   Вызывает addNodesInLoop(*OuterLoop)
606   Перебор — for (auto N : OuterLoop->Nodes)
607     Вызывает addEdges(N, OuterLoop, addBlockEdges)
608 Иначе
609   Вызывает addNodesInFunction()
610   Цикл — for (uint32_t Index = 0; Index < BFI.Working.size(); ++Index)
611     Вызывает addEdges(Index, OuterLoop, addBlockEdges)
613 Записывает в StartIrr значение Lookup[Start.Index]
```

<a id="sym-1915576"></a>

## llvm::bfi_detail::IrreducibleGraph::addEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 616 · function

```
void llvm::bfi_detail::IrreducibleGraph::addEdges(const BlockNode & Node,const BFIBase::LoopData * OuterLoop,BlockEdgesAdder addBlockEdges)
```

AST · строки 616–630

```
619 Объявляет — auto L = Lookup.find(Node.Index);
620 Если (L == Lookup.end())
621   Завершает вызов без значения
622 Объявляет — IrrNode &Irr = *L->second;
623 Объявляет — const auto &Working = BFI.Working[Node.Index];
625 Если (Working.isAPackage())
626   Перебор — for (const auto &I : Working.Loop->Exits)
627     Вызывает addEdge(Irr, I.first, OuterLoop)
628 Иначе
629   Вызывает addBlockEdges(*this, Irr, OuterLoop)
```

<a id="sym-1915577"></a>

## llvm::BlockFrequencyInfoImpl::rpot_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 810 · function

```
rpot_iterator llvm::BlockFrequencyInfoImpl::rpot_begin() const
```

Возвращает результат RPOT.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает RPOT.begin()
```

<a id="sym-1915578"></a>

## llvm::BlockFrequencyInfoImpl::rpot_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 811 · function

```
rpot_iterator llvm::BlockFrequencyInfoImpl::rpot_end() const
```

Возвращает результат RPOT.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает RPOT.end()
```

<a id="sym-1915579"></a>

## llvm::BlockFrequencyInfoImpl::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 813 · function

```
size_t llvm::BlockFrequencyInfoImpl::getIndex(const rpot_iterator & I) const
```

AST · строки 813–813

```
813 Возвращает I - rpot_begin()
```

<a id="sym-1915580"></a>

## llvm::BlockFrequencyInfoImpl::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 815 · function

```
BlockNode llvm::BlockFrequencyInfoImpl::getNode(const rpot_iterator & I) const
```

AST · строки 815–817

```
816 Возвращает BlockNode(getIndex(I))
```

<a id="sym-1915581"></a>

## llvm::BlockFrequencyInfoImpl::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 818 · function

```
BlockNode llvm::BlockFrequencyInfoImpl::getNode(const BlockT * BB) const
```

Возвращает результат Nodes.lookup с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает Nodes.lookup(BB)
```

<a id="sym-1915582"></a>

## llvm::BlockFrequencyInfoImpl::getBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 820 · function

```
const BlockT * llvm::BlockFrequencyInfoImpl::getBlock(const BlockNode & Node) const
```

AST · строки 820–823

```
821 Вызывает assert(Node.Index < RPOT.size())
822 Возвращает RPOT[Node.Index]
```

<a id="sym-1915583"></a>

## llvm::BlockFrequencyInfoImpl::initializeRPOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 828 · prototype

```
void llvm::BlockFrequencyInfoImpl::initializeRPOT()
```

[Разбор связанной реализации](symbols-1916.md#sym-1915600)

Комментарий исходника

```
\brief Run (and save) a post-order traversal.

Saves a reverse post-order traversal of all the nodes in \a F.
```

<a id="sym-1915584"></a>

## llvm::BlockFrequencyInfoImpl::initializeLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 837 · prototype

```
void llvm::BlockFrequencyInfoImpl::initializeLoops()
```

[Разбор связанной реализации](symbols-1916.md#sym-1915601)

Комментарий исходника

```
\brief Initialize loop data.

Build up \a Loops using \a LoopInfo.  \a LoopInfo gives us a mapping from
each block to the deepest loop it's in, but we need the inverse.  For each
loop, we store in reverse post-order its "immediate" members, defined as
the header, the headers of immediate sub-loops, and all other blocks in
the loop that are not in sub-loops.
```

<a id="sym-1915585"></a>

## llvm::BlockFrequencyInfoImpl::propagateMassToSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 845 · prototype

```
bool llvm::BlockFrequencyInfoImpl::propagateMassToSuccessors(LoopData * OuterLoop,const BlockNode & Node)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915609)

Комментарий исходника

```
\brief Propagate to a block's successors.

In the context of distributing mass through \c OuterLoop, divide the mass
currently assigned to \c Node between its successors.

\return \c true unless there's an irreducible backedge.
```

<a id="sym-1915586"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 855 · prototype

```
bool llvm::BlockFrequencyInfoImpl::computeMassInLoop(LoopData & Loop)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915603)

Комментарий исходника

```
\brief Compute mass in a particular loop.

Assign mass to \c Loop's header, and then for each block in \c Loop in
reverse post-order, distribute mass to its successors.  Only visits nodes
that have not been packaged into sub-loops.

\pre \a computeMassInLoop() has been called for each subloop of \c Loop.
\return \c true unless there's an irreducible backedge.
```

<a id="sym-1915587"></a>

## llvm::BlockFrequencyInfoImpl::tryToComputeMassInFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 865 · prototype

```
bool llvm::BlockFrequencyInfoImpl::tryToComputeMassInFunction()
```

[Разбор связанной реализации](symbols-1916.md#sym-1915604)

Комментарий исходника

```
\brief Try to compute mass in the top-level function.

Assign mass to the entry block, and then for each block in reverse
post-order, distribute mass to its successors.  Skips nodes that have
been packaged into loops.

\pre \a computeMassInLoops() has been called.
\return \c true unless there's an irreducible backedge.
```

<a id="sym-1915588"></a>

## llvm::BlockFrequencyInfoImpl::computeIrreducibleMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 879 · prototype

```
void llvm::BlockFrequencyInfoImpl::computeIrreducibleMass(LoopData * OuterLoop,std::list<LoopData>::iterator Insert)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915608)

Комментарий исходника

```
\brief Compute mass in (and package up) irreducible SCCs.

Find the irreducible SCCs in \c OuterLoop, add them to \a Loops (in front
of \c Insert), and call \a computeMassInLoop() on each of them.

If \c OuterLoop is \c nullptr, it refers to the top-level function.

\pre \a computeMassInLoop() has been called for each subloop of \c
OuterLoop.
\pre \c Insert points at the last loop successfully processed by \a
computeMassInLoop().
\pre \c OuterLoop has irreducible SCCs.
```

<a id="sym-1915589"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 891 · prototype

```
void llvm::BlockFrequencyInfoImpl::computeMassInLoops()
```

[Разбор связанной реализации](symbols-1916.md#sym-1915602)

Комментарий исходника

```
\brief Compute mass in all loops.

For each loop bottom-up, call \a computeMassInLoop().

\a computeMassInLoop() aborts (and returns \c false) on loops that
contain a irreducible sub-SCCs.  Use \a computeIrreducibleMass() and then
re-enter \a computeMassInLoop().

\post \a computeMassInLoop() has returned \c true for every loop.
```

<a id="sym-1915590"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 899 · prototype

```
void llvm::BlockFrequencyInfoImpl::computeMassInFunction()
```

[Разбор связанной реализации](symbols-1916.md#sym-1915605)

Комментарий исходника

```
\brief Compute mass in the top-level function.

Uses \a tryToComputeMassInFunction() and \a computeIrreducibleMass() to
compute mass in the top-level function.

\post \a tryToComputeMassInFunction() has returned \c true.
```

<a id="sym-1915591"></a>

## llvm::BlockFrequencyInfoImpl::getBlockName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 901 · function

```
std::string llvm::BlockFrequencyInfoImpl::getBlockName(const BlockNode & Node) const
```

AST · строки 901–903

```
902 Возвращает bfi_detail::getBlockName(getBlock(Node))
```

<a id="sym-1915592"></a>

## llvm::BlockFrequencyInfoImpl::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 906 · function

```
const FunctionT * llvm::BlockFrequencyInfoImpl::getFunction() const
```

AST · строки 906–906

```
906 Возвращает F
```

<a id="sym-1915593"></a>

## llvm::BlockFrequencyInfoImpl::doFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 908 · prototype

```
void llvm::BlockFrequencyInfoImpl::doFunction(const FunctionT * F,const BranchProbabilityInfoT * BPI,const LoopInfoT * LI)
```

[Разбор связанной реализации](symbols-1916.md#sym-1915599)

<a id="sym-1915594"></a>

## llvm::BlockFrequencyInfoImpl::BlockFrequencyInfoImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 910 · function

```
llvm::BlockFrequencyInfoImpl::BlockFrequencyInfoImpl()
```

AST · строки 910–910

```
910 Инициализирует — : BPI(nullptr), LI(nullptr), F(nullptr)
910 Пустое тело функции.
```

<a id="sym-1915595"></a>

## llvm::BlockFrequencyInfoImpl::getBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 913 · function

```
BlockFrequency llvm::BlockFrequencyInfoImpl::getBlockFreq(const BlockT * BB) const
```

AST · строки 913–915

```
914 Возвращает BlockFrequencyInfoImplBase::getBlockFreq(getNode(BB))
```

<a id="sym-1915596"></a>

## llvm::BlockFrequencyInfoImpl::getFloatingBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 916 · function

```
Scaled64 llvm::BlockFrequencyInfoImpl::getFloatingBlockFreq(const BlockT * BB) const
```

AST · строки 916–918

```
917 Возвращает BlockFrequencyInfoImplBase::getFloatingBlockFreq(getNode(BB))
```

<a id="sym-1915597"></a>

## llvm::BlockFrequencyInfoImpl::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 931 · prototype

```
raw_ostream & llvm::BlockFrequencyInfoImpl::print(raw_ostream & OS) const
```

[Разбор связанной реализации](symbols-1916.md#sym-1915610)

Комментарий исходника

```
\brief Print the frequencies for the current function.

Prints the frequencies for the blocks in the current function.

Blocks are printed in the natural iteration order of the function, rather
than reverse post-order.  This provides two advantages:  writing -analyze
tests is easier (since blocks come out in source order), and even
unreachable blocks are printed.

\a BlockFrequencyInfoImplBase::print() only knows reverse post-order, so
we need to override it here.
```

<a id="sym-1915598"></a>

## llvm::BlockFrequencyInfoImpl::printBlockFreq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 935 · function

```
raw_ostream & llvm::BlockFrequencyInfoImpl::printBlockFreq(raw_ostream & OS,const BlockT * BB) const
```

Границы Ctags · строки 935–937

```
936 Возвращает BlockFrequencyInfoImplBase::printBlockFreq(OS, getNode(BB))
```

<a id="sym-1915599"></a>

## llvm::BlockFrequencyInfoImpl::doFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 941 · function

```
void llvm::BlockFrequencyInfoImpl::doFunction(const FunctionT * F,const BranchProbabilityInfoT * BPI,const LoopInfoT * LI)
```

AST · строки 941–966

```
945 Записывает в this->BPI значение BPI
946 Записывает в this->LI значение LI
947 Записывает в this->F значение F
950 Вызывает BlockFrequencyInfoImplBase::clear()
951 Вызывает RPOT.clear()
952 Вызывает Nodes.clear()
955 Вызывает DEBUG(dbgs() << "\nblock-frequency: " << F->getName() << "\n=================" << std::string(F->getName().size(), '=') << "\n")
957 Вызывает initializeRPOT()
958 Вызывает initializeLoops()
962 Вызывает computeMassInLoops()
963 Вызывает computeMassInFunction()
964 Вызывает unwrapLoops()
965 Вызывает finalizeMetrics()
```

<a id="sym-1915600"></a>

## llvm::BlockFrequencyInfoImpl::initializeRPOT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 968 · function

```
void llvm::BlockFrequencyInfoImpl::initializeRPOT()
```

AST · строки 968–988

```
969 Объявляет — const BlockT *Entry = F->begin();
970 Вызывает RPOT.reserve(F->size())
971 Вызывает std::copy(po_begin(Entry), po_end(Entry), std::back_inserter(RPOT))
972 Вызывает std::reverse(RPOT.begin(), RPOT.end())
974 Вызывает assert(RPOT.size() - 1 <= BlockNode::getMaxIndex() && "More nodes in function than Block Frequency Info supports")
977 Вызывает DEBUG(dbgs() << "reverse-post-order-traversal\n")
978 Цикл — for (rpot_iterator I = rpot_begin(), E = rpot_end(); I != E; ++I)
979   Объявляет — BlockNode Node = getNode(I);
980   Вызывает DEBUG(dbgs() << " - " << getIndex(I) << ": " << getBlockName(Node) << "\n")
981   Записывает в Nodes[*I] значение Node
984 Вызывает Working.reserve(RPOT.size())
985 Цикл — for (size_t Index = 0; Index < RPOT.size(); ++Index)
986   Вызывает Working.emplace_back(Index)
987 Вызывает Freqs.resize(RPOT.size())
```

<a id="sym-1915601"></a>

## llvm::BlockFrequencyInfoImpl::initializeLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 990 · function

```
void llvm::BlockFrequencyInfoImpl::initializeLoops()
```

AST · строки 990–1041

```
991 Вызывает DEBUG(dbgs() << "loop-detection\n")
992 Если (LI->empty())
993   Завершает вызов без значения
996 Объявляет — std::deque<std::pair<const LoopT *, LoopData *>> Q;
997 Перебор — for (const LoopT *L : *LI)
998   Вызывает Q.emplace_back(L, nullptr)
999 Цикл с условием — while (!Q.empty())
1000   Объявляет — const LoopT *Loop = Q.front().first;
1001   Объявляет — LoopData *Parent = Q.front().second;
1002   Вызывает Q.pop_front()
1004   Объявляет — BlockNode Header = getNode(Loop->getHeader());
1005   Вызывает assert(Header.isValid())
1007   Вызывает Loops.emplace_back(Parent, Header)
1008   Записывает в Working[Header.Index].Loop значение &Loops.back()
1009   Вызывает DEBUG(dbgs() << " - loop = " << getBlockName(Header) << "\n")
1011   Перебор — for (const LoopT *L : *Loop)
1012     Вызывает Q.emplace_back(L, &Loops.back())
1017 Цикл — for (size_t Index = 0; Index < RPOT.size(); ++Index)
1019   Если (Working[Index].isLoopHeader())
1020     Объявляет — LoopData *ContainingLoop = Working[Index].getContainingLoop();
1021     Если (ContainingLoop)
1022       Вызывает ContainingLoop->Nodes.push_back(Index)
1023     Переходит к следующей итерации — continue;
1026   Объявляет — const LoopT *Loop = LI->getLoopFor(RPOT[Index]);
1027   Если (!Loop)
1028     Переходит к следующей итерации — continue;
1031   Объявляет — BlockNode Header = getNode(Loop->getHeader());
1032   Вызывает assert(Header.isValid())
1033   Объявляет — const auto &HeaderData = Working[Header.Index];
1034   Вызывает assert(HeaderData.isLoopHeader())
1036   Записывает в Working[Index].Loop значение HeaderData.Loop
1037   Вызывает HeaderData.Loop->Nodes.push_back(Index)
1038   Вызывает DEBUG(dbgs() << " - loop = " << getBlockName(Header) << ": member = " << getBlockName(Index) << "\n")
```

<a id="sym-1915602"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1043 · function

```
void llvm::BlockFrequencyInfoImpl::computeMassInLoops()
```

AST · строки 1043–1055

```
1045 Цикл — for (auto L = Loops.rbegin(), E = Loops.rend(); L != E; ++L)
1046   Если (computeMassInLoop(*L))
1047     Переходит к следующей итерации — continue;
1048   Объявляет — auto Next = std::next(L);
1049   Вызывает computeIrreducibleMass(&*L, L.base())
1050   Записывает в L значение std::prev(Next)
1051   Если (computeMassInLoop(*L))
1052     Переходит к следующей итерации — continue;
1053   Вызывает llvm_unreachable("unhandled irreducible control flow")
```

<a id="sym-1915603"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1058 · function

```
bool llvm::BlockFrequencyInfoImpl::computeMassInLoop(LoopData & Loop)
```

AST · строки 1058–1087

```
1060 Вызывает DEBUG(dbgs() << "compute-mass-in-loop: " << getLoopName(Loop) << "\n")
1062 Если (Loop.isIrreducible())
1063   Объявляет — BlockMass Remaining = BlockMass::getFull();
1064   Цикл — for (uint32_t H = 0; H < Loop.NumHeaders; ++H)
1065     Объявляет — auto &Mass = Working[Loop.Nodes[H].Index].getMass();
1066     Записывает в Mass значение Remaining * BranchProbability(1, Loop.NumHeaders - H)
1067     Обновляет Remaining операцией -= с Mass
1069   Перебор — for (const BlockNode &M : Loop.Nodes)
1070     Если (!propagateMassToSuccessors(&Loop, M))
1071       Вызывает llvm_unreachable("unhandled irreducible control flow")
1073   Вызывает adjustLoopHeaderMass(Loop)
1074 Иначе
1075   Записывает в Working[Loop.getHeader().Index].getMass() значение BlockMass::getFull()
1076   Если (!propagateMassToSuccessors(&Loop, Loop.getHeader()))
1077     Вызывает llvm_unreachable("irreducible control flow to loop header!?")
1078   Перебор — for (const BlockNode &M : Loop.members())
1079     Если (!propagateMassToSuccessors(&Loop, M))
1081       Возвращает false
1084 Вызывает computeLoopScale(Loop)
1085 Вызывает packageLoop(Loop)
1086 Возвращает true
```

<a id="sym-1915604"></a>

## llvm::BlockFrequencyInfoImpl::tryToComputeMassInFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1090 · function

```
bool llvm::BlockFrequencyInfoImpl::tryToComputeMassInFunction()
```

AST · строки 1090–1107

```
1092 Вызывает DEBUG(dbgs() << "compute-mass-in-function\n")
1093 Вызывает assert(!Working.empty() && "no blocks in function")
1094 Вызывает assert(!Working[0].isLoopHeader() && "entry block is a loop header")
1096 Записывает в Working[0].getMass() значение BlockMass::getFull()
1097 Цикл — for (rpot_iterator I = rpot_begin(), IE = rpot_end(); I != IE; ++I)
1099   Объявляет — BlockNode Node = getNode(I);
1100   Если (Working[Node.Index].isPackaged())
1101     Переходит к следующей итерации — continue;
1103   Если (!propagateMassToSuccessors(nullptr, Node))
1104     Возвращает false
1106 Возвращает true
```

<a id="sym-1915605"></a>

## llvm::BlockFrequencyInfoImpl::computeMassInFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1109 · function

```
void llvm::BlockFrequencyInfoImpl::computeMassInFunction()
```

AST · строки 1109–1116

```
1110 Если (tryToComputeMassInFunction())
1111   Завершает вызов без значения
1112 Вызывает computeIrreducibleMass(nullptr, Loops.begin())
1113 Если (tryToComputeMassInFunction())
1114   Завершает вызов без значения
1115 Вызывает llvm_unreachable("unhandled irreducible control flow")
```

<a id="sym-1915606"></a>

## llvm::bfi_detail::BlockEdgesAdder::BlockEdgesAdder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1126 · function

```
llvm::bfi_detail::BlockEdgesAdder::BlockEdgesAdder(const BlockFrequencyInfoImpl<BT> & BFI)
```

AST · строки 1126–1127

```
1127 Инициализирует — : BFI(BFI)
1127 Пустое тело функции.
```

<a id="sym-1915607"></a>

## llvm::bfi_detail::BlockEdgesAdder::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1128 · function

```
void llvm::bfi_detail::BlockEdgesAdder::operator ()(IrreducibleGraph & G,IrreducibleGraph::IrrNode & Irr,const LoopData * OuterLoop)
```

AST · строки 1128–1134

```
1130 Объявляет — const BlockT *BB = BFI.RPOT[Irr.Node.Index];
1131 Цикл — for (auto I = Successor::child_begin(BB), E = Successor::child_end(BB); I != E; ++I)
1133   Вызывает G.addEdge(Irr, BFI.getNode(*I), OuterLoop)
```

<a id="sym-1915608"></a>

## llvm::BlockFrequencyInfoImpl::computeIrreducibleMass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1138 · function

```
void llvm::BlockFrequencyInfoImpl::computeIrreducibleMass(LoopData * OuterLoop,std::list<LoopData>::iterator Insert)
```

AST с фрагментами · строки 1138–1156

```
1140 Вызывает DEBUG(dbgs() << "analyze-irreducible-in-"
1141 Если (OuterLoop)
1141   Операция — dbgs() << "loop: " << getLoopName(*OuterLoop) << "\n"
1142 Иначе
1142   Операция — dbgs() << "function\n"
1144 Объявляет — using namespace bfi_detail;
1147 Объявляет — BlockEdgesAdder<BT> addBlockEdges(*this);
1148 Объявляет — IrreducibleGraph G(*this, OuterLoop, addBlockEdges);
1150 Перебор — for (auto &L : analyzeIrreducible(G, OuterLoop, Insert))
1151   Вызывает computeMassInLoop(L)
1153 Если (!OuterLoop)
1154   Завершает вызов без значения
1155 Вызывает updateLoopWithIrreducible(*OuterLoop)
```

<a id="sym-1915609"></a>

## llvm::BlockFrequencyInfoImpl::propagateMassToSuccessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1160 · function

```
bool llvm::BlockFrequencyInfoImpl::propagateMassToSuccessors(LoopData * OuterLoop,const BlockNode & Node)
```

AST · строки 1160–1186

```
1162 Вызывает DEBUG(dbgs() << " - node: " << getBlockName(Node) << "\n")
1164 Объявляет — Distribution Dist;
1165 Если (auto *Loop = Working[Node.Index].getPackagedLoop())
1166   Вызывает assert(Loop != OuterLoop && "Cannot propagate mass in a packaged loop")
1167   Если (!addLoopSuccessorsToDist(OuterLoop, *Loop, Dist))
1169     Возвращает false
1170 Иначе
1171   Объявляет — const BlockT *BB = getBlock(Node);
1172   Цикл — for (auto SI = Successor::child_begin(BB), SE = Successor::child_end(BB); SI != SE; ++SI) // Do not dereference SI, or getEdgeWeight() is linear in the number of // successors.
1176     Если (!addToDist(Dist, OuterLoop, Node, getNode(*SI), BPI->getEdgeWeight(BB, SI)))
1179       Возвращает false
1184 Вызывает distributeMass(Node, OuterLoop, Dist)
1185 Возвращает true
```

<a id="sym-1915610"></a>

## llvm::BlockFrequencyInfoImpl::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BlockFrequencyInfoImpl.h, строка 1189 · function

```
raw_ostream & llvm::BlockFrequencyInfoImpl::print(raw_ostream & OS) const
```

Границы Ctags · строки 1189–1201

```
1190 Если (!F)
1191   Возвращает OS
1192 Операция — OS << "block-frequency-info: " << F->getName() << "\n"
1193 Перебор — for (const BlockT &BB : *F)
1194   Операция — OS << " - " << bfi_detail::getBlockName(&BB) << ": float = " << getFloatingBlockFreq(&BB) << ", int = " << getBlockFreq(&BB).getFrequency() << "\n"
1199 Операция — OS << "\n"
1200 Возвращает OS
```

<a id="sym-1915611"></a>

## llvm::BranchProbabilityInfo::BranchProbabilityInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 44 · function

```
llvm::BranchProbabilityInfo::BranchProbabilityInfo()
```

AST · строки 44–46

```
44 Инициализирует — : FunctionPass(ID)
45 Вызывает initializeBranchProbabilityInfoPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1915612"></a>

## llvm::BranchProbabilityInfo::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 48 · prototype

```
void llvm::BranchProbabilityInfo::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915613"></a>

## llvm::BranchProbabilityInfo::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 49 · prototype

```
bool llvm::BranchProbabilityInfo::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915614"></a>

## llvm::BranchProbabilityInfo::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 51 · prototype

```
void llvm::BranchProbabilityInfo::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915615"></a>

## llvm::BranchProbabilityInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 53 · prototype

```
void llvm::BranchProbabilityInfo::print(raw_ostream & OS,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915616"></a>

## llvm::BranchProbabilityInfo::getEdgeProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 61 · prototype

```
BranchProbability llvm::BranchProbabilityInfo::getEdgeProbability(const BasicBlock * Src,unsigned IndexInSuccessors) const
```

Комментарий исходника

```
\brief Get an edge's probability, relative to other out-edges of the Src.

This routine provides access to the fractional probability between zero
(0%) and one (100%) of this edge executing, relative to other edges
leaving the 'Src' block. The returned probability is never zero, and can
only be one if the source block has only one successor.
```

<a id="sym-1915617"></a>

## llvm::BranchProbabilityInfo::getEdgeProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 67 · prototype

```
BranchProbability llvm::BranchProbabilityInfo::getEdgeProbability(const BasicBlock * Src,const BasicBlock * Dst) const
```

Комментарий исходника

```
\brief Get the probability of going from Src to Dst.

It returns the sum of all probabilities for edges from Src to Dst.
```

<a id="sym-1915618"></a>

## llvm::BranchProbabilityInfo::isEdgeHot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 74 · prototype

```
bool llvm::BranchProbabilityInfo::isEdgeHot(const BasicBlock * Src,const BasicBlock * Dst) const
```

Комментарий исходника

```
\brief Test if an edge is hot relative to other out-edges of the Src.

Check whether this edge out of the source block is 'hot'. We define hot
as having a relative probability >= 80%.
```

<a id="sym-1915619"></a>

## llvm::BranchProbabilityInfo::getHotSucc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 80 · prototype

```
BasicBlock * llvm::BranchProbabilityInfo::getHotSucc(BasicBlock * BB) const
```

Комментарий исходника

```
\brief Retrieve the hot successor of a block if one exists.

Given a basic block, look through its successors and if one exists for
which \see isEdgeHot would return true, return that successor block.
```

<a id="sym-1915620"></a>

## llvm::BranchProbabilityInfo::printEdgeProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 87 · prototype

```
raw_ostream & llvm::BranchProbabilityInfo::printEdgeProbability(raw_ostream & OS,const BasicBlock * Src,const BasicBlock * Dst) const
```

Комментарий исходника

```
\brief Print an edge's probability.

Retrieves an edge's probability similarly to \see getEdgeProbability, but
then prints that probability to the provided stream. That stream is then
returned.
```

<a id="sym-1915621"></a>

## llvm::BranchProbabilityInfo::getEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 96 · prototype

```
uint32_t llvm::BranchProbabilityInfo::getEdgeWeight(const BasicBlock * Src,unsigned IndexInSuccessors) const
```

Комментарий исходника

```
\brief Get the raw edge weight calculated for the edge.

This returns the raw edge weight. It is guaranteed to fall between 1 and
UINT32_MAX. Note that the raw edge weight is not meaningful in isolation.
This interface should be very carefully, and primarily by routines that
are updating the analysis by later calling setEdgeWeight.
```

<a id="sym-1915622"></a>

## llvm::BranchProbabilityInfo::getEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 103 · prototype

```
uint32_t llvm::BranchProbabilityInfo::getEdgeWeight(const BasicBlock * Src,const BasicBlock * Dst) const
```

Комментарий исходника

```
\brief Get the raw edge weight calculated for the block pair.

This returns the sum of all raw edge weights from Src to Dst.
It is guaranteed to fall between 1 and UINT32_MAX.
```

<a id="sym-1915623"></a>

## llvm::BranchProbabilityInfo::getEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 105 · prototype

```
uint32_t llvm::BranchProbabilityInfo::getEdgeWeight(const BasicBlock * Src,succ_const_iterator Dst) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915624"></a>

## llvm::BranchProbabilityInfo::setEdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 114 · prototype

```
void llvm::BranchProbabilityInfo::setEdgeWeight(const BasicBlock * Src,unsigned IndexInSuccessors,uint32_t Weight)
```

Комментарий исходника

```
\brief Set the raw edge weight for a given edge.

This allows a pass to explicitly set the edge weight for an edge. It can
be used when updating the CFG to update and preserve the branch
probability information. Read the implementation of how these edge
weights are calculated carefully before using!
```

<a id="sym-1915625"></a>

## llvm::BranchProbabilityInfo::getBranchWeightStackProtector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 117 · function

```
uint32_t llvm::BranchProbabilityInfo::getBranchWeightStackProtector(bool IsLikely)
```

AST · строки 117–119

```
118 Возвращает IsLikely ? (1u << 20) - 1 : 1
```

<a id="sym-1915626"></a>

## llvm::BranchProbabilityInfo::getSumForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 149 · prototype

```
uint32_t llvm::BranchProbabilityInfo::getSumForBlock(const BasicBlock * BB) const
```

Комментарий исходника

```
\brief Get sum of the block successors' weights.
```

<a id="sym-1915627"></a>

## llvm::BranchProbabilityInfo::calcUnreachableHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 151 · prototype

```
bool llvm::BranchProbabilityInfo::calcUnreachableHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915628"></a>

## llvm::BranchProbabilityInfo::calcMetadataWeights

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 152 · prototype

```
bool llvm::BranchProbabilityInfo::calcMetadataWeights(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915629"></a>

## llvm::BranchProbabilityInfo::calcColdCallHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 153 · prototype

```
bool llvm::BranchProbabilityInfo::calcColdCallHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915630"></a>

## llvm::BranchProbabilityInfo::calcPointerHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 154 · prototype

```
bool llvm::BranchProbabilityInfo::calcPointerHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915631"></a>

## llvm::BranchProbabilityInfo::calcLoopBranchHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 155 · prototype

```
bool llvm::BranchProbabilityInfo::calcLoopBranchHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915632"></a>

## llvm::BranchProbabilityInfo::calcZeroHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 156 · prototype

```
bool llvm::BranchProbabilityInfo::calcZeroHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915633"></a>

## llvm::BranchProbabilityInfo::calcFloatingPointHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 157 · prototype

```
bool llvm::BranchProbabilityInfo::calcFloatingPointHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915634"></a>

## llvm::BranchProbabilityInfo::calcInvokeHeuristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/BranchProbabilityInfo.h, строка 158 · prototype

```
bool llvm::BranchProbabilityInfo::calcInvokeHeuristics(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915635"></a>

## llvm::FindFunctionBackedges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 35 · prototype

```
void llvm::FindFunctionBackedges(const Function & F,SmallVectorImpl<std::pair<const BasicBlock *,const BasicBlock * >> & Result)
```

Комментарий исходника

```
Analyze the specified function to find all of the loop backedges in the
function and return them.  This is a relatively cheap (compared to
computing dominators and loop info) analysis.

The output is added to Result, as pairs of <from,to> edge info.
```

<a id="sym-1915636"></a>

## llvm::GetSuccessorNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 43 · prototype

```
unsigned llvm::GetSuccessorNumber(BasicBlock * BB,BasicBlock * Succ)
```

Комментарий исходника

```
Search for the specified successor of basic block BB and return its position
in the terminator instruction's list of successors.  It is an error to call
this with a block that is not a successor.
```

<a id="sym-1915637"></a>

## llvm::isCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 49 · prototype

```
bool llvm::isCriticalEdge(const TerminatorInst * TI,unsigned SuccNum,bool AllowIdenticalEdges=false)
```

Комментарий исходника

```
Return true if the specified edge is a critical edge. Critical edges are
edges from a block with multiple successors to a block with multiple
predecessors.
```

<a id="sym-1915638"></a>

## llvm::isPotentiallyReachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 67 · prototype

```
bool llvm::isPotentiallyReachable(const Instruction * From,const Instruction * To,const DominatorTree * DT=nullptr,const LoopInfo * LI=nullptr)
```

Комментарий исходника

```
\brief Determine whether instruction 'To' is reachable from 'From',
returning true if uncertain.

Determine whether there is a path from From to To within a single function.
Returns false only if we can prove that once 'From' has been executed then
'To' can not be executed. Conservatively returns true.

This function is linear with respect to the number of blocks in the CFG,
walking down successors from From to reach To, with a fixed threshold.
Using DT or LI allows us to answer more quickly. LI reduces the cost of
an entire loop of any number of blocsk to be the same as the cost of a
single block. DT reduces the cost by allowing the search to terminate when
we find a block that dominates the block containing 'To'. DT is most useful
on branchy code but not loops, and LI is most useful on code with loops but
does not help on branchy code outside loops.
```

<a id="sym-1915639"></a>

## llvm::isPotentiallyReachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 77 · prototype

```
bool llvm::isPotentiallyReachable(const BasicBlock * From,const BasicBlock * To,const DominatorTree * DT=nullptr,const LoopInfo * LI=nullptr)
```

Комментарий исходника

```
\brief Determine whether block 'To' is reachable from 'From', returning
true if uncertain.

Determine whether there is a path from From to To within a single function.
Returns false only if we can prove that once 'From' has been reached then
'To' can not be executed. Conservatively returns true.
```

<a id="sym-1915640"></a>

## llvm::isPotentiallyReachableFromMany

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFG.h, строка 88 · prototype

```
bool llvm::isPotentiallyReachableFromMany(SmallVectorImpl<BasicBlock * > & Worklist,BasicBlock * StopBB,const DominatorTree * DT=nullptr,const LoopInfo * LI=nullptr)
```

Комментарий исходника

```
\brief Determine whether there is at least one path from a block in
'Worklist' to 'StopBB', returning true if uncertain.

Determine whether there is a path from at least one block in Worklist to
StopBB within a single function. Returns false only if we can prove that
once any block in 'Worklist' has been reached then 'StopBB' can not be
executed. Conservatively returns true.
```

<a id="sym-1915641"></a>

## llvm::DOTGraphTraits::DOTGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 28 · function

```
llvm::DOTGraphTraits::DOTGraphTraits(bool isSimple=false)
```

AST · строки 28–28

```
28 Инициализирует — : DefaultDOTGraphTraits(isSimple)
28 Пустое тело функции.
```

<a id="sym-1915642"></a>

## llvm::DOTGraphTraits::getGraphName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 30 · function

```
std::string llvm::DOTGraphTraits::getGraphName(const Function * F)
```

AST · строки 30–32

```
31 Возвращает "CFG for '" + F->getName().str() + "' function"
```

<a id="sym-1915643"></a>

## llvm::DOTGraphTraits::getSimpleNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 34 · function

```
std::string llvm::DOTGraphTraits::getSimpleNodeLabel(const BasicBlock * Node,const Function *)
```

AST · строки 34–44

```
36 Если (!Node->getName().empty())
37   Возвращает Node->getName().str()
39 Объявляет — std::string Str;
40 Объявляет — raw_string_ostream OS(Str);
42 Вызывает Node->printAsOperand(OS, false)
43 Возвращает OS.str()
```

<a id="sym-1915644"></a>

## llvm::DOTGraphTraits::getCompleteNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 46 · function

```
std::string llvm::DOTGraphTraits::getCompleteNodeLabel(const BasicBlock * Node,const Function *)
```

AST · строки 46–89

```
48 Операция — enum { MaxColumns = 80 }
49 Объявляет — std::string Str;
50 Объявляет — raw_string_ostream OS(Str);
52 Если (Node->getName().empty())
53   Вызывает Node->printAsOperand(OS, false)
54   Операция — OS << ":"
57 Операция — OS << *Node
58 Объявляет — std::string OutStr = OS.str();
59 Если (OutStr[0] == '\n')
59   Вызывает OutStr.erase(OutStr.begin())
62 Объявляет — unsigned ColNum = 0;
63 Объявляет — unsigned LastSpace = 0;
64 Цикл — for (unsigned i = 0; i != OutStr.length(); ++i)
65   Если (OutStr[i] == '\n')
66     Записывает в OutStr[i] значение '\\'
67     Вызывает OutStr.insert(OutStr.begin()+i+1, 'l')
68     Записывает в ColNum значение 0
69     Записывает в LastSpace значение 0
70   Иначе
70     Если (OutStr[i] == ';')
71       Объявляет — unsigned Idx = OutStr.find('\n', i+1);
72       Вызывает OutStr.erase(OutStr.begin()+i, OutStr.begin()+Idx)
73       Операция — --i
74     Иначе
74       Если (ColNum == MaxColumns)
76         Если (!LastSpace)
77           Записывает в LastSpace значение i
78         Вызывает OutStr.insert(LastSpace, "\\l...")
79         Записывает в ColNum значение i - LastSpace
80         Записывает в LastSpace значение 0
81         Обновляет i операцией += с 3
83       Иначе
84         Операция — ++ColNum
85   Если (OutStr[i] == ' ')
86     Записывает в LastSpace значение i
88 Возвращает OutStr
```

<a id="sym-1915645"></a>

## llvm::DOTGraphTraits::getNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 91 · function

```
std::string llvm::DOTGraphTraits::getNodeLabel(const BasicBlock * Node,const Function * Graph)
```

AST · строки 91–97

```
93 Если (isSimple())
94   Возвращает getSimpleNodeLabel(Node, Graph)
95 Иначе
96   Возвращает getCompleteNodeLabel(Node, Graph)
```

<a id="sym-1915646"></a>

## llvm::DOTGraphTraits::getEdgeSourceLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 99 · function

```
std::string llvm::DOTGraphTraits::getEdgeSourceLabel(const BasicBlock * Node,succ_const_iterator I)
```

AST · строки 99–120

```
102 Если (const BranchInst *BI = dyn_cast<BranchInst>(Node->getTerminator()))
103   Если (BI->isConditional())
104     Возвращает (I == succ_begin(Node)) ? "T" : "F"
107 Если (const SwitchInst *SI = dyn_cast<SwitchInst>(Node->getTerminator()))
108   Объявляет — unsigned SuccNo = I.getSuccessorIndex();
110   Если (SuccNo == 0)
110     Возвращает "def"
112   Объявляет — std::string Str;
113   Объявляет — raw_string_ostream OS(Str);
114   Объявляет — SwitchInst::ConstCaseIt Case = SwitchInst::ConstCaseIt::fromSuccessorIndex(SI, SuccNo);
116   Операция — OS << Case.getCaseValue()->getValue()
117   Возвращает OS.str()
119 Возвращает ""
```

<a id="sym-1915647"></a>

## llvm::createCFGPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 127 · prototype

```
FunctionPass * llvm::createCFGPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915648"></a>

## llvm::createCFGOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 128 · prototype

```
FunctionPass * llvm::createCFGOnlyPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915649"></a>

## llvm::initializeCFGPrinterPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CFGPrinter.h, строка 129 · prototype

```
void llvm::initializeCFGPrinterPasses(PassRegistry & Registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915650"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 56 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::Result::Result(CGSCCAnalysisManager & CGAM)
```

AST · строки 56–56

```
56 Инициализирует — : CGAM(&CGAM)
56 Пустое тело функции.
```

<a id="sym-1915651"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 59 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::Result::Result(const Result & Arg)
```

AST · строки 59–59

```
59 Инициализирует — : CGAM(Arg.CGAM)
59 Пустое тело функции.
```

<a id="sym-1915652"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 60 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::Result::Result(Result && Arg)
```

AST · строки 60–60

```
60 Инициализирует — : CGAM(std::move(Arg.CGAM))
60 Пустое тело функции.
```

<a id="sym-1915653"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 61 · function

```
Result & llvm::CGSCCAnalysisManagerModuleProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 61–64

```
62 Вызывает std::swap(CGAM, RHS.CGAM)
63 Возвращает *this
```

<a id="sym-1915654"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::~Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 65 · prototype

```
llvm::CGSCCAnalysisManagerModuleProxy::Result::~Result()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915655"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 68 · function

```
CGSCCAnalysisManager & llvm::CGSCCAnalysisManagerModuleProxy::Result::getManager()
```

Границы Ctags · строки 68–68

```
68 Возвращает *CGAM
```

<a id="sym-1915656"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 80 · prototype

```
bool llvm::CGSCCAnalysisManagerModuleProxy::Result::invalidate(Module & M,const PreservedAnalyses & PA)
```

Комментарий исходника

```
\brief Handler for invalidation of the module.

If this analysis itself is preserved, then we assume that the call
graph of the module hasn't changed and thus we don't need to invalidate
*all* cached data associated with a \c SCC* in the \c
CGSCCAnalysisManager.

Regardless of whether this analysis is marked as preserved, all of the
analyses in the \c CGSCCAnalysisManager are potentially invalidated
based on the set of preserved analyses.
```

<a id="sym-1915657"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 86 · function

```
void * llvm::CGSCCAnalysisManagerModuleProxy::ID()
```

AST · строки 86–86

```
86 Возвращает (void *)&PassID
```

<a id="sym-1915658"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 88 · function

```
StringRef llvm::CGSCCAnalysisManagerModuleProxy::name()
```

AST · строки 88–88

```
88 Возвращает "CGSCCAnalysisManagerModuleProxy"
```

<a id="sym-1915659"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 90 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy(CGSCCAnalysisManager & CGAM)
```

AST · строки 90–91

```
91 Инициализирует — : CGAM(&CGAM)
91 Пустое тело функции.
```

<a id="sym-1915660"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 94 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy(const CGSCCAnalysisManagerModuleProxy & Arg)
```

AST · строки 94–95

```
95 Инициализирует — : CGAM(Arg.CGAM)
95 Пустое тело функции.
```

<a id="sym-1915661"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 96 · function

```
llvm::CGSCCAnalysisManagerModuleProxy::CGSCCAnalysisManagerModuleProxy(CGSCCAnalysisManagerModuleProxy && Arg)
```

AST · строки 96–97

```
97 Инициализирует — : CGAM(std::move(Arg.CGAM))
97 Пустое тело функции.
```

<a id="sym-1915662"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 99 · function

```
CGSCCAnalysisManagerModuleProxy & llvm::CGSCCAnalysisManagerModuleProxy::operator =(CGSCCAnalysisManagerModuleProxy RHS)
```

AST · строки 99–102

```
100 Вызывает std::swap(CGAM, RHS.CGAM)
101 Возвращает *this
```

<a id="sym-1915663"></a>

## llvm::CGSCCAnalysisManagerModuleProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 113 · prototype

```
Result llvm::CGSCCAnalysisManagerModuleProxy::run(Module & M)
```

Комментарий исходника

```
\brief Run the analysis pass and create our proxy result object.

This doesn't do any interesting work, it is primarily used to insert our
proxy result object into the module analysis cache so that we can proxy
invalidation to the CGSCC analysis manager.

In debug builds, it will also assert that the analysis manager is empty
as no queries should arrive at the CGSCC analysis manager prior to
this analysis being requested.
```

<a id="sym-1915664"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 138 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result(const ModuleAnalysisManager & MAM)
```

AST · строки 138–138

```
138 Инициализирует — : MAM(&MAM)
138 Пустое тело функции.
```

<a id="sym-1915665"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 141 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result(const Result & Arg)
```

AST · строки 141–141

```
141 Инициализирует — : MAM(Arg.MAM)
141 Пустое тело функции.
```

<a id="sym-1915666"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 142 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::Result::Result(Result && Arg)
```

AST · строки 142–142

```
142 Инициализирует — : MAM(std::move(Arg.MAM))
142 Пустое тело функции.
```

<a id="sym-1915667"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 143 · function

```
Result & llvm::ModuleAnalysisManagerCGSCCProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 143–146

```
144 Вызывает std::swap(MAM, RHS.MAM)
145 Возвращает *this
```

<a id="sym-1915668"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 148 · function

```
const ModuleAnalysisManager & llvm::ModuleAnalysisManagerCGSCCProxy::Result::getManager() const
```

Границы Ctags · строки 148–148

```
148 Возвращает *MAM
```

<a id="sym-1915669"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 151 · function

```
bool llvm::ModuleAnalysisManagerCGSCCProxy::Result::invalidate(LazyCallGraph::SCC &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1915670"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 157 · function

```
void * llvm::ModuleAnalysisManagerCGSCCProxy::ID()
```

AST · строки 157–157

```
157 Возвращает (void *)&PassID
```

<a id="sym-1915671"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 159 · function

```
StringRef llvm::ModuleAnalysisManagerCGSCCProxy::name()
```

AST · строки 159–159

```
159 Возвращает "ModuleAnalysisManagerCGSCCProxy"
```

<a id="sym-1915672"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 161 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy(const ModuleAnalysisManager & MAM)
```

AST · строки 161–162

```
162 Инициализирует — : MAM(&MAM)
162 Пустое тело функции.
```

<a id="sym-1915673"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 165 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy(const ModuleAnalysisManagerCGSCCProxy & Arg)
```

AST · строки 165–166

```
166 Инициализирует — : MAM(Arg.MAM)
166 Пустое тело функции.
```

<a id="sym-1915674"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 167 · function

```
llvm::ModuleAnalysisManagerCGSCCProxy::ModuleAnalysisManagerCGSCCProxy(ModuleAnalysisManagerCGSCCProxy && Arg)
```

AST · строки 167–168

```
168 Инициализирует — : MAM(std::move(Arg.MAM))
168 Пустое тело функции.
```

<a id="sym-1915675"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 170 · function

```
ModuleAnalysisManagerCGSCCProxy & llvm::ModuleAnalysisManagerCGSCCProxy::operator =(ModuleAnalysisManagerCGSCCProxy RHS)
```

AST · строки 170–173

```
171 Вызывает std::swap(MAM, RHS.MAM)
172 Возвращает *this
```

<a id="sym-1915676"></a>

## llvm::ModuleAnalysisManagerCGSCCProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 178 · function

```
Result llvm::ModuleAnalysisManagerCGSCCProxy::run(LazyCallGraph::SCC &)
```

Возвращает результат Result с аргументами *MAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает Result(*MAM)
```

<a id="sym-1915677"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 197 · function

```
llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor(CGSCCPassT Pass)
```

AST · строки 197–198

```
198 Инициализирует — : Pass(std::move(Pass))
198 Пустое тело функции.
```

<a id="sym-1915678"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 201 · function

```
llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor(const ModuleToPostOrderCGSCCPassAdaptor & Arg)
```

AST · строки 201–203

```
203 Инициализирует — : Pass(Arg.Pass)
203 Пустое тело функции.
```

<a id="sym-1915679"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 204 · function

```
llvm::ModuleToPostOrderCGSCCPassAdaptor::ModuleToPostOrderCGSCCPassAdaptor(ModuleToPostOrderCGSCCPassAdaptor && Arg)
```

AST · строки 204–205

```
205 Инициализирует — : Pass(std::move(Arg.Pass))
205 Пустое тело функции.
```

<a id="sym-1915680"></a>

## llvm::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 206 · function

```
void llvm::swap(ModuleToPostOrderCGSCCPassAdaptor & LHS,ModuleToPostOrderCGSCCPassAdaptor & RHS)
```

AST · строки 206–210

```
208 Объявляет — using std::swap;
209 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1915681"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 212 · function

```
ModuleToPostOrderCGSCCPassAdaptor & llvm::ModuleToPostOrderCGSCCPassAdaptor::operator =(ModuleToPostOrderCGSCCPassAdaptor RHS)
```

AST · строки 212–215

```
213 Вызывает swap(*this, RHS)
214 Возвращает *this
```

<a id="sym-1915682"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 218 · function

```
PreservedAnalyses llvm::ModuleToPostOrderCGSCCPassAdaptor::run(Module & M,ModuleAnalysisManager * AM)
```

AST · строки 218–253

```
219 Вызывает assert(AM && "We need analyses to compute the call graph!")
222 Объявляет — CGSCCAnalysisManager &CGAM = AM->getResult<CGSCCAnalysisManagerModuleProxy>(M).getManager();
226 Объявляет — LazyCallGraph &CG = AM->getResult<LazyCallGraphAnalysis>(M);
228 Объявляет — PreservedAnalyses PA = PreservedAnalyses::all();
229 Перебор — for (LazyCallGraph::SCC &C : CG.postorder_sccs())
230   Объявляет — PreservedAnalyses PassPA = Pass.run(C, &CGAM);
240   Записывает в PassPA значение CGAM.invalidate(C, std::move(PassPA))
244   Вызывает PA.intersect(std::move(PassPA))
251 Вызывает PA.preserve<CGSCCAnalysisManagerModuleProxy>()
252 Возвращает PA
```

<a id="sym-1915683"></a>

## llvm::ModuleToPostOrderCGSCCPassAdaptor::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 255 · function

```
StringRef llvm::ModuleToPostOrderCGSCCPassAdaptor::name()
```

AST · строки 255–255

```
255 Возвращает "ModuleToPostOrderCGSCCPassAdaptor"
```

<a id="sym-1915684"></a>

## llvm::createModuleToPostOrderCGSCCPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 265 · function

```
ModuleToPostOrderCGSCCPassAdaptor<CGSCCPassT> llvm::createModuleToPostOrderCGSCCPassAdaptor(CGSCCPassT Pass)
```

AST · строки 265–267

```
266 Возвращает ModuleToPostOrderCGSCCPassAdaptor<CGSCCPassT>(std::move(Pass))
```

<a id="sym-1915685"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 281 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result(FunctionAnalysisManager & FAM)
```

AST · строки 281–281

```
281 Инициализирует — : FAM(&FAM)
281 Пустое тело функции.
```

<a id="sym-1915686"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 284 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result(const Result & Arg)
```

AST · строки 284–284

```
284 Инициализирует — : FAM(Arg.FAM)
284 Пустое тело функции.
```

<a id="sym-1915687"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 285 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::Result::Result(Result && Arg)
```

AST · строки 285–285

```
285 Инициализирует — : FAM(std::move(Arg.FAM))
285 Пустое тело функции.
```

<a id="sym-1915688"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 286 · function

```
Result & llvm::FunctionAnalysisManagerCGSCCProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 286–289

```
287 Вызывает std::swap(FAM, RHS.FAM)
288 Возвращает *this
```

<a id="sym-1915689"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::~Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 290 · prototype

```
llvm::FunctionAnalysisManagerCGSCCProxy::Result::~Result()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915690"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 293 · function

```
FunctionAnalysisManager & llvm::FunctionAnalysisManagerCGSCCProxy::Result::getManager()
```

Границы Ctags · строки 293–293

```
293 Возвращает *FAM
```

<a id="sym-1915691"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 305 · prototype

```
bool llvm::FunctionAnalysisManagerCGSCCProxy::Result::invalidate(LazyCallGraph::SCC & C,const PreservedAnalyses & PA)
```

Комментарий исходника

```
\brief Handler for invalidation of the SCC.

If this analysis itself is preserved, then we assume that the set of \c
Function objects in the \c SCC hasn't changed and thus we don't need
to invalidate *all* cached data associated with a \c Function* in the \c
FunctionAnalysisManager.

Regardless of whether this analysis is marked as preserved, all of the
analyses in the \c FunctionAnalysisManager are potentially invalidated
based on the set of preserved analyses.
```

<a id="sym-1915692"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 311 · function

```
void * llvm::FunctionAnalysisManagerCGSCCProxy::ID()
```

AST · строки 311–311

```
311 Возвращает (void *)&PassID
```

<a id="sym-1915693"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 313 · function

```
StringRef llvm::FunctionAnalysisManagerCGSCCProxy::name()
```

AST · строки 313–313

```
313 Возвращает "FunctionAnalysisManagerCGSCCProxy"
```

<a id="sym-1915694"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 315 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy(FunctionAnalysisManager & FAM)
```

AST · строки 315–316

```
316 Инициализирует — : FAM(&FAM)
316 Пустое тело функции.
```

<a id="sym-1915695"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 319 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy(const FunctionAnalysisManagerCGSCCProxy & Arg)
```

AST · строки 319–321

```
321 Инициализирует — : FAM(Arg.FAM)
321 Пустое тело функции.
```

<a id="sym-1915696"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 322 · function

```
llvm::FunctionAnalysisManagerCGSCCProxy::FunctionAnalysisManagerCGSCCProxy(FunctionAnalysisManagerCGSCCProxy && Arg)
```

AST · строки 322–323

```
323 Инициализирует — : FAM(std::move(Arg.FAM))
323 Пустое тело функции.
```

<a id="sym-1915697"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 325 · function

```
FunctionAnalysisManagerCGSCCProxy & llvm::FunctionAnalysisManagerCGSCCProxy::operator =(FunctionAnalysisManagerCGSCCProxy RHS)
```

AST · строки 325–328

```
326 Вызывает std::swap(FAM, RHS.FAM)
327 Возвращает *this
```

<a id="sym-1915698"></a>

## llvm::FunctionAnalysisManagerCGSCCProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 339 · prototype

```
Result llvm::FunctionAnalysisManagerCGSCCProxy::run(LazyCallGraph::SCC & C)
```

Комментарий исходника

```
\brief Run the analysis pass and create our proxy result object.

This doesn't do any interesting work, it is primarily used to insert our
proxy result object into the module analysis cache so that we can proxy
invalidation to the function analysis manager.

In debug builds, it will also assert that the analysis manager is empty
as no queries should arrive at the function analysis manager prior to
this analysis being requested.
```

<a id="sym-1915699"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 364 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result(const CGSCCAnalysisManager & CGAM)
```

AST · строки 364–364

```
364 Инициализирует — : CGAM(&CGAM)
364 Пустое тело функции.
```

<a id="sym-1915700"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 367 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result(const Result & Arg)
```

AST · строки 367–367

```
367 Инициализирует — : CGAM(Arg.CGAM)
367 Пустое тело функции.
```

<a id="sym-1915701"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 368 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::Result::Result(Result && Arg)
```

AST · строки 368–368

```
368 Инициализирует — : CGAM(std::move(Arg.CGAM))
368 Пустое тело функции.
```

<a id="sym-1915702"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 369 · function

```
Result & llvm::CGSCCAnalysisManagerFunctionProxy::Result::operator =(Result RHS)
```

Границы Ctags · строки 369–372

```
370 Вызывает std::swap(CGAM, RHS.CGAM)
371 Возвращает *this
```

<a id="sym-1915703"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::getManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 374 · function

```
const CGSCCAnalysisManager & llvm::CGSCCAnalysisManagerFunctionProxy::Result::getManager() const
```

Границы Ctags · строки 374–374

```
374 Возвращает *CGAM
```

<a id="sym-1915704"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::Result::invalidate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 377 · function

```
bool llvm::CGSCCAnalysisManagerFunctionProxy::Result::invalidate(Function &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 377–377

```
377 Возвращает false
```

<a id="sym-1915705"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 383 · function

```
void * llvm::CGSCCAnalysisManagerFunctionProxy::ID()
```

AST · строки 383–383

```
383 Возвращает (void *)&PassID
```

<a id="sym-1915706"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 385 · function

```
StringRef llvm::CGSCCAnalysisManagerFunctionProxy::name()
```

AST · строки 385–385

```
385 Возвращает "CGSCCAnalysisManagerFunctionProxy"
```

<a id="sym-1915707"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 387 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy(const CGSCCAnalysisManager & CGAM)
```

AST · строки 387–388

```
388 Инициализирует — : CGAM(&CGAM)
388 Пустое тело функции.
```

<a id="sym-1915708"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 391 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy(const CGSCCAnalysisManagerFunctionProxy & Arg)
```

AST · строки 391–393

```
393 Инициализирует — : CGAM(Arg.CGAM)
393 Пустое тело функции.
```

<a id="sym-1915709"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 394 · function

```
llvm::CGSCCAnalysisManagerFunctionProxy::CGSCCAnalysisManagerFunctionProxy(CGSCCAnalysisManagerFunctionProxy && Arg)
```

AST · строки 394–395

```
395 Инициализирует — : CGAM(std::move(Arg.CGAM))
395 Пустое тело функции.
```

<a id="sym-1915710"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 397 · function

```
CGSCCAnalysisManagerFunctionProxy & llvm::CGSCCAnalysisManagerFunctionProxy::operator =(CGSCCAnalysisManagerFunctionProxy RHS)
```

AST · строки 397–400

```
398 Вызывает std::swap(CGAM, RHS.CGAM)
399 Возвращает *this
```

<a id="sym-1915711"></a>

## llvm::CGSCCAnalysisManagerFunctionProxy::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 405 · function

```
Result llvm::CGSCCAnalysisManagerFunctionProxy::run(Function &)
```

Возвращает результат Result с аргументами *CGAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает Result(*CGAM)
```

<a id="sym-1915712"></a>

## llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 423 · function

```
llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor(FunctionPassT Pass)
```

AST · строки 423–424

```
424 Инициализирует — : Pass(std::move(Pass))
424 Пустое тело функции.
```

<a id="sym-1915713"></a>

## llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 427 · function

```
llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor(const CGSCCToFunctionPassAdaptor & Arg)
```

AST · строки 427–428

```
428 Инициализирует — : Pass(Arg.Pass)
428 Пустое тело функции.
```

<a id="sym-1915714"></a>

## llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 429 · function

```
llvm::CGSCCToFunctionPassAdaptor::CGSCCToFunctionPassAdaptor(CGSCCToFunctionPassAdaptor && Arg)
```

AST · строки 429–430

```
430 Инициализирует — : Pass(std::move(Arg.Pass))
430 Пустое тело функции.
```

<a id="sym-1915715"></a>

## llvm::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 431 · function

```
void llvm::swap(CGSCCToFunctionPassAdaptor & LHS,CGSCCToFunctionPassAdaptor & RHS)
```

AST · строки 431–435

```
433 Объявляет — using std::swap;
434 Вызывает swap(LHS.Pass, RHS.Pass)
```

<a id="sym-1915716"></a>

## llvm::CGSCCToFunctionPassAdaptor::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 436 · function

```
CGSCCToFunctionPassAdaptor & llvm::CGSCCToFunctionPassAdaptor::operator =(CGSCCToFunctionPassAdaptor RHS)
```

Границы Ctags · строки 436–439

```
437 Вызывает swap(*this, RHS)
438 Возвращает *this
```

<a id="sym-1915717"></a>

## llvm::CGSCCToFunctionPassAdaptor::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 442 · function

```
PreservedAnalyses llvm::CGSCCToFunctionPassAdaptor::run(LazyCallGraph::SCC & C,CGSCCAnalysisManager * AM)
```

AST · строки 442–473

```
443 Объявляет — FunctionAnalysisManager *FAM = nullptr;
444 Если (AM)
446   Записывает в FAM значение &AM->getResult<FunctionAnalysisManagerCGSCCProxy>(C).getManager()
448 Объявляет — PreservedAnalyses PA = PreservedAnalyses::all();
449 Перебор — for (LazyCallGraph::Node *N : C)
450   Объявляет — PreservedAnalyses PassPA = Pass.run(N->getFunction(), FAM);
457   Если (FAM)
458     Записывает в PassPA значение FAM->invalidate(N->getFunction(), std::move(PassPA))
462   Вызывает PA.intersect(std::move(PassPA))
471 Вызывает PA.preserve<FunctionAnalysisManagerCGSCCProxy>()
472 Возвращает PA
```

<a id="sym-1915718"></a>

## llvm::CGSCCToFunctionPassAdaptor::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 475 · function

```
StringRef llvm::CGSCCToFunctionPassAdaptor::name()
```

AST · строки 475–475

```
475 Возвращает "CGSCCToFunctionPassAdaptor"
```

<a id="sym-1915719"></a>

## llvm::createCGSCCToFunctionPassAdaptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CGSCCPassManager.h, строка 485 · function

```
CGSCCToFunctionPassAdaptor<FunctionPassT> llvm::createCGSCCToFunctionPassAdaptor(FunctionPassT Pass)
```

AST · строки 485–487

```
486 Возвращает CGSCCToFunctionPassAdaptor<FunctionPassT>(std::move(Pass))
```

<a id="sym-1915720"></a>

## llvm::CallGraph::spliceFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 100 · prototype

```
void llvm::CallGraph::spliceFunction(const Function * From,const Function * To)
```

Комментарий исходника

```
\brief Replace the function represented by this node by another.

This does not rescan the body of the function, so it is suitable when
splicing the body of one function to another while also updating all
callers from the old function to the new.
```

<a id="sym-1915721"></a>

## llvm::CallGraph::addToCallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 104 · prototype

```
void llvm::CallGraph::addToCallGraph(Function * F)
```

Комментарий исходника

```
\brief Add a function to the call graph, and link the node to all of the
functions that it calls.
```

<a id="sym-1915722"></a>

## llvm::CallGraph::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 106 · prototype

```
void llvm::CallGraph::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915723"></a>

## llvm::CallGraph::CallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 108 · prototype

```
llvm::CallGraph::CallGraph(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915724"></a>

## llvm::CallGraph::CallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 109 · prototype

```
llvm::CallGraph::CallGraph(CallGraph && Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915725"></a>

## llvm::CallGraph::~CallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 110 · prototype

```
llvm::CallGraph::~CallGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915726"></a>

## llvm::CallGraph::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 112 · prototype

```
void llvm::CallGraph::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915727"></a>

## llvm::CallGraph::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 113 · prototype

```
void llvm::CallGraph::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915728"></a>

## llvm::CallGraph::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 119 · function

```
Module & llvm::CallGraph::getModule() const
```

Границы Ctags · строки 119–119

```
119 Возвращает M
```

<a id="sym-1915729"></a>

## llvm::CallGraph::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 121 · function

```
iterator llvm::CallGraph::begin()
```

Возвращает результат FunctionMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает FunctionMap.begin()
```

<a id="sym-1915730"></a>

## llvm::CallGraph::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 122 · function

```
iterator llvm::CallGraph::end()
```

Возвращает результат FunctionMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает FunctionMap.end()
```

<a id="sym-1915731"></a>

## llvm::CallGraph::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 123 · function

```
const_iterator llvm::CallGraph::begin() const
```

Возвращает результат FunctionMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает FunctionMap.begin()
```

<a id="sym-1915732"></a>

## llvm::CallGraph::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 124 · function

```
const_iterator llvm::CallGraph::end() const
```

Возвращает результат FunctionMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает FunctionMap.end()
```

<a id="sym-1915733"></a>

## llvm::CallGraph::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 127 · function

```
const CallGraphNode * llvm::CallGraph::operator [](const Function * F) const
```

AST · строки 127–131

```
128 Объявляет — const_iterator I = FunctionMap.find(F);
129 Вызывает assert(I != FunctionMap.end() && "Function not in callgraph!")
130 Возвращает I->second.get()
```

<a id="sym-1915734"></a>

## llvm::CallGraph::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 134 · function

```
CallGraphNode * llvm::CallGraph::operator [](const Function * F)
```

AST · строки 134–138

```
135 Объявляет — const_iterator I = FunctionMap.find(F);
136 Вызывает assert(I != FunctionMap.end() && "Function not in callgraph!")
137 Возвращает I->second.get()
```

<a id="sym-1915735"></a>

## llvm::CallGraph::getExternalCallingNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 142 · function

```
CallGraphNode * llvm::CallGraph::getExternalCallingNode() const
```

AST · строки 142–142

```
142 Возвращает ExternalCallingNode
```

<a id="sym-1915736"></a>

## llvm::CallGraph::getCallsExternalNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 144 · function

```
CallGraphNode * llvm::CallGraph::getCallsExternalNode() const
```

Возвращает результат CallsExternalNode.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает CallsExternalNode.get()
```

<a id="sym-1915737"></a>

## llvm::CallGraph::removeFunctionFromModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 157 · prototype

```
Function * llvm::CallGraph::removeFunctionFromModule(CallGraphNode * CGN)
```

Комментарий исходника

```
\brief Unlink the function from this module, returning it.

Because this removes the function from the module, the call graph node is
destroyed.  This is only valid if the function does not call any other
functions (ie, there are no edges in it's CGN).  The easiest way to do
this is to dropAllReferences before calling this.
```

<a id="sym-1915738"></a>

## llvm::CallGraph::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 161 · prototype

```
CallGraphNode * llvm::CallGraph::getOrInsertFunction(const Function * F)
```

Комментарий исходника

```
\brief Similar to operator[], but this will insert a new CallGraphNode for
\c F if one does not already exist.
```

<a id="sym-1915739"></a>

## llvm::CallGraphNode::CallGraphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 178 · function

```
llvm::CallGraphNode::CallGraphNode(Function * F)
```

AST · строки 178–178

```
178 Инициализирует — : F(F), NumReferences(0)
178 Пустое тело функции.
```

<a id="sym-1915740"></a>

## llvm::CallGraphNode::~CallGraphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 180 · function

```
llvm::CallGraphNode::~CallGraphNode()
```

Передаёт управление assert с аргументами NumReferences == 0 && "Node deleted while references remain". Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает assert(NumReferences == 0 && "Node deleted while references remain")
```

<a id="sym-1915741"></a>

## llvm::CallGraphNode::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 188 · function

```
Function * llvm::CallGraphNode::getFunction() const
```

AST · строки 188–188

```
188 Возвращает F
```

<a id="sym-1915742"></a>

## llvm::CallGraphNode::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 190 · function

```
iterator llvm::CallGraphNode::begin()
```

Возвращает результат CalledFunctions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает CalledFunctions.begin()
```

<a id="sym-1915743"></a>

## llvm::CallGraphNode::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 191 · function

```
iterator llvm::CallGraphNode::end()
```

Возвращает результат CalledFunctions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает CalledFunctions.end()
```

<a id="sym-1915744"></a>

## llvm::CallGraphNode::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 192 · function

```
const_iterator llvm::CallGraphNode::begin() const
```

Возвращает результат CalledFunctions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает CalledFunctions.begin()
```

<a id="sym-1915745"></a>

## llvm::CallGraphNode::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 193 · function

```
const_iterator llvm::CallGraphNode::end() const
```

Возвращает результат CalledFunctions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает CalledFunctions.end()
```

<a id="sym-1915746"></a>

## llvm::CallGraphNode::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 194 · function

```
bool llvm::CallGraphNode::empty() const
```

Возвращает результат CalledFunctions.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает CalledFunctions.empty()
```

<a id="sym-1915747"></a>

## llvm::CallGraphNode::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 195 · function

```
unsigned llvm::CallGraphNode::size() const
```

AST · строки 195–195

```
195 Возвращает (unsigned)CalledFunctions.size()
```

<a id="sym-1915748"></a>

## llvm::CallGraphNode::getNumReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 199 · function

```
unsigned llvm::CallGraphNode::getNumReferences() const
```

AST · строки 199–199

```
199 Возвращает NumReferences
```

<a id="sym-1915749"></a>

## llvm::CallGraphNode::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 202 · function

```
CallGraphNode * llvm::CallGraphNode::operator [](unsigned i) const
```

AST · строки 202–205

```
203 Вызывает assert(i < CalledFunctions.size() && "Invalid index")
204 Возвращает CalledFunctions[i].second
```

<a id="sym-1915750"></a>

## llvm::CallGraphNode::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 208 · prototype

```
void llvm::CallGraphNode::dump() const
```

Комментарий исходника

```
\brief Print out this call graph node.
```

<a id="sym-1915751"></a>

## llvm::CallGraphNode::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 209 · prototype

```
void llvm::CallGraphNode::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915752"></a>

## llvm::CallGraphNode::removeAllCalledFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 218 · function

```
void llvm::CallGraphNode::removeAllCalledFunctions()
```

AST · строки 218–223

```
219 Цикл с условием — while (!CalledFunctions.empty())
220   Вызывает CalledFunctions.back().second->DropRef()
221   Вызывает CalledFunctions.pop_back()
```

<a id="sym-1915753"></a>

## llvm::CallGraphNode::stealCalledFunctionsFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 226 · function

```
void llvm::CallGraphNode::stealCalledFunctionsFrom(CallGraphNode * N)
```

AST · строки 226–230

```
227 Вызывает assert(CalledFunctions.empty() && "Cannot steal callsite information if I already have some")
229 Вызывает std::swap(CalledFunctions, N->CalledFunctions)
```

<a id="sym-1915754"></a>

## llvm::CallGraphNode::addCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 233 · function

```
void llvm::CallGraphNode::addCalledFunction(CallSite CS,CallGraphNode * M)
```

AST · строки 233–239

```
234 Вызывает assert(!CS.getInstruction() || !CS.getCalledFunction() || !CS.getCalledFunction()->isIntrinsic() || !Intrinsic::isLeaf(CS.getCalledFunction()->getIntrinsicID()))
237 Вызывает CalledFunctions.emplace_back(CS.getInstruction(), M)
238 Вызывает M->AddRef()
```

<a id="sym-1915755"></a>

## llvm::CallGraphNode::removeCallEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 241 · function

```
void llvm::CallGraphNode::removeCallEdge(iterator I)
```

AST · строки 241–245

```
242 Вызывает I->second->DropRef()
243 Записывает в *I значение CalledFunctions.back()
244 Вызывает CalledFunctions.pop_back()
```

<a id="sym-1915756"></a>

## llvm::CallGraphNode::removeCallEdgeFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 250 · prototype

```
void llvm::CallGraphNode::removeCallEdgeFor(CallSite CS)
```

Комментарий исходника

```
\brief Removes the edge in the node for the specified call site.

Note that this method takes linear time, so it should be used sparingly.
```

<a id="sym-1915757"></a>

## llvm::CallGraphNode::removeAnyCallEdgeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 257 · prototype

```
void llvm::CallGraphNode::removeAnyCallEdgeTo(CallGraphNode * Callee)
```

Комментарий исходника

```
\brief Removes all call edges from this node to the specified callee
function.

This takes more time to execute than removeCallEdgeTo, so it should not
be used unless necessary.
```

<a id="sym-1915758"></a>

## llvm::CallGraphNode::removeOneAbstractEdgeTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 261 · prototype

```
void llvm::CallGraphNode::removeOneAbstractEdgeTo(CallGraphNode * Callee)
```

Комментарий исходника

```
\brief Removes one edge associated with a null callsite from this node to
the specified callee function.
```

<a id="sym-1915759"></a>

## llvm::CallGraphNode::replaceCallEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 267 · prototype

```
void llvm::CallGraphNode::replaceCallEdge(CallSite CS,CallSite NewCS,CallGraphNode * NewNode)
```

Комментарий исходника

```
\brief Replaces the edge in the node for the specified call site with a
new one.

Note that this method takes linear time, so it should be used sparingly.
```

<a id="sym-1915760"></a>

## llvm::CallGraphNode::CallGraphNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 280 · prototype

```
llvm::CallGraphNode::CallGraphNode(const CallGraphNode &)
```

Явное объявление · строки 280–280

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1915761"></a>

## llvm::CallGraphNode::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 281 · prototype

```
void llvm::CallGraphNode::operator =(const CallGraphNode &)
```

Явное объявление · строки 281–281

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915762"></a>

## llvm::CallGraphNode::DropRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 283 · function

```
void llvm::CallGraphNode::DropRef()
```

AST · строки 283–283

```
283 Операция — --NumReferences
```

<a id="sym-1915763"></a>

## llvm::CallGraphNode::AddRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 284 · function

```
void llvm::CallGraphNode::AddRef()
```

AST · строки 284–284

```
284 Операция — ++NumReferences
```

<a id="sym-1915764"></a>

## llvm::CallGraphNode::allReferencesDropped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 287 · function

```
void llvm::CallGraphNode::allReferencesDropped()
```

Выполняет присваивание NumReferences из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в NumReferences значение 0
```

<a id="sym-1915765"></a>

## llvm::CallGraphAnalysis::ID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 300 · function

```
void * llvm::CallGraphAnalysis::ID()
```

AST · строки 300–300

```
300 Возвращает (void *)&PassID
```

<a id="sym-1915766"></a>

## llvm::CallGraphAnalysis::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 305 · function

```
CallGraph llvm::CallGraphAnalysis::run(Module * M)
```

Возвращает результат CallGraph с аргументами *M. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает CallGraph(*M)
```

<a id="sym-1915767"></a>

## llvm::CallGraphWrapperPass::CallGraphWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 324 · prototype

```
llvm::CallGraphWrapperPass::CallGraphWrapperPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915768"></a>

## llvm::CallGraphWrapperPass::getCallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 329 · function

```
const CallGraph & llvm::CallGraphWrapperPass::getCallGraph() const
```

Границы Ctags · строки 329–329

```
329 Возвращает *G
```

<a id="sym-1915769"></a>

## llvm::CallGraphWrapperPass::getCallGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 330 · function

```
CallGraph & llvm::CallGraphWrapperPass::getCallGraph()
```

Границы Ctags · строки 330–330

```
330 Возвращает *G
```

<a id="sym-1915770"></a>

## llvm::CallGraphWrapperPass::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 336 · function

```
Module & llvm::CallGraphWrapperPass::getModule() const
```

Возвращает результат G->getModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 336–336

```
336 Возвращает G->getModule()
```

<a id="sym-1915771"></a>

## llvm::CallGraphWrapperPass::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 338 · function

```
iterator llvm::CallGraphWrapperPass::begin()
```

Возвращает результат G->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает G->begin()
```

<a id="sym-1915772"></a>

## llvm::CallGraphWrapperPass::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 339 · function

```
iterator llvm::CallGraphWrapperPass::end()
```

Возвращает результат G->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает G->end()
```

<a id="sym-1915773"></a>

## llvm::CallGraphWrapperPass::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 340 · function

```
const_iterator llvm::CallGraphWrapperPass::begin() const
```

Возвращает результат G->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает G->begin()
```

<a id="sym-1915774"></a>

## llvm::CallGraphWrapperPass::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 341 · function

```
const_iterator llvm::CallGraphWrapperPass::end() const
```

Возвращает результат G->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает G->end()
```

<a id="sym-1915775"></a>

## llvm::CallGraphWrapperPass::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 344 · function

```
const CallGraphNode * llvm::CallGraphWrapperPass::operator [](const Function * F) const
```

AST · строки 344–346

```
345 Возвращает (*G)[F]
```

<a id="sym-1915776"></a>

## llvm::CallGraphWrapperPass::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 349 · function

```
CallGraphNode * llvm::CallGraphWrapperPass::operator [](const Function * F)
```

AST · строки 349–349

```
349 Возвращает (*G)[F]
```

<a id="sym-1915777"></a>

## llvm::CallGraphWrapperPass::getExternalCallingNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 353 · function

```
CallGraphNode * llvm::CallGraphWrapperPass::getExternalCallingNode() const
```

Возвращает результат G->getExternalCallingNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–355

```
354 Возвращает G->getExternalCallingNode()
```

<a id="sym-1915778"></a>

## llvm::CallGraphWrapperPass::getCallsExternalNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 357 · function

```
CallGraphNode * llvm::CallGraphWrapperPass::getCallsExternalNode() const
```

Возвращает результат G->getCallsExternalNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–359

```
358 Возвращает G->getCallsExternalNode()
```

<a id="sym-1915779"></a>

## llvm::CallGraphWrapperPass::removeFunctionFromModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 372 · function

```
Function * llvm::CallGraphWrapperPass::removeFunctionFromModule(CallGraphNode * CGN)
```

Возвращает результат G->removeFunctionFromModule с аргументами CGN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает G->removeFunctionFromModule(CGN)
```

<a id="sym-1915780"></a>

## llvm::CallGraphWrapperPass::getOrInsertFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 378 · function

```
CallGraphNode * llvm::CallGraphWrapperPass::getOrInsertFunction(const Function * F)
```

Возвращает результат G->getOrInsertFunction с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–380

```
379 Возвращает G->getOrInsertFunction(F)
```

<a id="sym-1915781"></a>

## llvm::CallGraphWrapperPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 386 · prototype

```
void llvm::CallGraphWrapperPass::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915782"></a>

## llvm::CallGraphWrapperPass::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 387 · prototype

```
bool llvm::CallGraphWrapperPass::runOnModule(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915783"></a>

## llvm::CallGraphWrapperPass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 388 · prototype

```
void llvm::CallGraphWrapperPass::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915784"></a>

## llvm::CallGraphWrapperPass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 390 · prototype

```
void llvm::CallGraphWrapperPass::print(raw_ostream & o,const Module *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915785"></a>

## llvm::CallGraphWrapperPass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 391 · prototype

```
void llvm::CallGraphWrapperPass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915786"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 406 · function

```
NodeType * llvm::GraphTraits::getEntryNode(CallGraphNode * CGN)
```

AST · строки 406–406

```
406 Возвращает CGN
```

<a id="sym-1915787"></a>

## llvm::GraphTraits::CGNGetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 408 · function

```
CallGraphNode * llvm::GraphTraits::CGNGetValue(CGNPairTy P)
```

AST · строки 408–408

```
408 Возвращает P.second
```

<a id="sym-1915788"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 411 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

AST · строки 411–413

```
412 Возвращает ChildIteratorType(N->begin(), &CGNGetValue)
```

<a id="sym-1915789"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 414 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

AST · строки 414–416

```
415 Возвращает ChildIteratorType(N->end(), &CGNGetValue)
```

<a id="sym-1915790"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 424 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const CallGraphNode * CGN)
```

AST · строки 424–424

```
424 Возвращает CGN
```

<a id="sym-1915791"></a>

## llvm::GraphTraits::CGNGetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 426 · function

```
const CallGraphNode * llvm::GraphTraits::CGNGetValue(CGNPairTy P)
```

AST · строки 426–426

```
426 Возвращает P.second
```

<a id="sym-1915792"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 431 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

AST · строки 431–433

```
432 Возвращает ChildIteratorType(N->begin(), &CGNGetValue)
```

<a id="sym-1915793"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 434 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

AST · строки 434–436

```
435 Возвращает ChildIteratorType(N->end(), &CGNGetValue)
```

<a id="sym-1915794"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 442 · function

```
NodeType * llvm::GraphTraits::getEntryNode(CallGraph * CGN)
```

Возвращает результат CGN->getExternalCallingNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–444

```
443 Возвращает CGN->getExternalCallingNode()
```

<a id="sym-1915795"></a>

## llvm::GraphTraits::CGGetValuePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 448 · function

```
CallGraphNode * llvm::GraphTraits::CGGetValuePtr(const PairTy & P)
```

Возвращает результат P.second.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–450

```
449 Возвращает P.second.get()
```

<a id="sym-1915796"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 454 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(CallGraph * CG)
```

AST · строки 454–456

```
455 Возвращает nodes_iterator(CG->begin(), &CGGetValuePtr)
```

<a id="sym-1915797"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 457 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(CallGraph * CG)
```

AST · строки 457–459

```
458 Возвращает nodes_iterator(CG->end(), &CGGetValuePtr)
```

<a id="sym-1915798"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 465 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const CallGraph * CGN)
```

Возвращает результат CGN->getExternalCallingNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–467

```
466 Возвращает CGN->getExternalCallingNode()
```

<a id="sym-1915799"></a>

## llvm::GraphTraits::CGGetValuePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 471 · function

```
const CallGraphNode * llvm::GraphTraits::CGGetValuePtr(const PairTy & P)
```

Возвращает результат P.second.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–473

```
472 Возвращает P.second.get()
```

<a id="sym-1915800"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 478 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(const CallGraph * CG)
```

AST · строки 478–480

```
479 Возвращает nodes_iterator(CG->begin(), &CGGetValuePtr)
```

<a id="sym-1915801"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraph.h, строка 481 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(const CallGraph * CG)
```

AST · строки 481–483

```
482 Возвращает nodes_iterator(CG->end(), &CGGetValuePtr)
```

<a id="sym-1915802"></a>

## llvm::CallGraphSCCPass::CallGraphSCCPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 36 · function

```
llvm::CallGraphSCCPass::CallGraphSCCPass(char & pid)
```

AST · строки 36–36

```
36 Инициализирует — : Pass(PT_CallGraphSCC, pid)
36 Пустое тело функции.
```

<a id="sym-1915803"></a>

## llvm::CallGraphSCCPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 40 · prototype

```
Pass * llvm::CallGraphSCCPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
createPrinterPass - Get a pass that prints the Module
corresponding to a CallGraph.
```

<a id="sym-1915804"></a>

## llvm::CallGraphSCCPass::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 48 · function

```
bool llvm::CallGraphSCCPass::doInitialization(CallGraph & CG)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–50

```
49 Возвращает false
```

<a id="sym-1915805"></a>

## llvm::CallGraphSCCPass::runOnSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 60 · prototype

```
bool llvm::CallGraphSCCPass::runOnSCC(CallGraphSCC & SCC)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1915806"></a>

## llvm::CallGraphSCCPass::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 64 · function

```
bool llvm::CallGraphSCCPass::doFinalization(CallGraph & CG)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–66

```
65 Возвращает false
```

<a id="sym-1915807"></a>

## llvm::CallGraphSCCPass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 69 · prototype

```
void llvm::CallGraphSCCPass::assignPassManager(PMStack & PMS,PassManagerType PMT)
```

Комментарий исходника

```
Assign pass manager to manager this pass
```

<a id="sym-1915808"></a>

## llvm::CallGraphSCCPass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 72 · function

```
PassManagerType llvm::CallGraphSCCPass::getPotentialPassManagerType() const
```

AST · строки 72–74

```
73 Возвращает PMT_CallGraphPassManager
```

<a id="sym-1915809"></a>

## llvm::CallGraphSCCPass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 79 · prototype

```
void llvm::CallGraphSCCPass::getAnalysisUsage(AnalysisUsage & Info) const
```

Комментарий исходника

```
getAnalysisUsage - For this class, we declare that we require and preserve
the call graph.  If the derived class implements this method, it should
always explicitly call the implementation here.
```

<a id="sym-1915810"></a>

## llvm::CallGraphSCC::CallGraphSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 87 · function

```
llvm::CallGraphSCC::CallGraphSCC(void * context)
```

AST · строки 87–87

```
87 Инициализирует — : Context(context)
87 Пустое тело функции.
```

<a id="sym-1915811"></a>

## llvm::CallGraphSCC::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 89 · function

```
void llvm::CallGraphSCC::initialize(CallGraphNode * const * I,CallGraphNode * const * E)
```

Передаёт управление Nodes.assign с аргументами I, E. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает Nodes.assign(I, E)
```

<a id="sym-1915812"></a>

## llvm::CallGraphSCC::isSingular

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 93 · function

```
bool llvm::CallGraphSCC::isSingular() const
```

AST · строки 93–93

```
93 Возвращает Nodes.size() == 1
```

<a id="sym-1915813"></a>

## llvm::CallGraphSCC::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 94 · function

```
unsigned llvm::CallGraphSCC::size() const
```

Возвращает результат Nodes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Nodes.size()
```

<a id="sym-1915814"></a>

## llvm::CallGraphSCC::ReplaceNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 98 · prototype

```
void llvm::CallGraphSCC::ReplaceNode(CallGraphNode * Old,CallGraphNode * New)
```

Комментарий исходника

```
ReplaceNode - This informs the SCC and the pass manager that the specified
Old node has been deleted, and New is to be used in its place.
```

<a id="sym-1915815"></a>

## llvm::CallGraphSCC::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 101 · function

```
iterator llvm::CallGraphSCC::begin() const
```

Возвращает результат Nodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Nodes.begin()
```

<a id="sym-1915816"></a>

## llvm::CallGraphSCC::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallGraphSCCPass.h, строка 102 · function

```
iterator llvm::CallGraphSCC::end() const
```

Возвращает результат Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Nodes.end()
```

<a id="sym-1915817"></a>

## llvm::createCallGraphViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallPrinter.h, строка 22 · prototype

```
ModulePass * llvm::createCallGraphViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915818"></a>

## llvm::createCallGraphPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CallPrinter.h, строка 23 · prototype

```
ModulePass * llvm::createCallGraphPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915819"></a>

## llvm::PointerMayBeCaptured

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 31 · prototype

```
bool llvm::PointerMayBeCaptured(const Value * V,bool ReturnCaptures,bool StoreCaptures)
```

Комментарий исходника

```
PointerMayBeCaptured - Return true if this pointer value may be captured
by the enclosing function (which is required to exist).  This routine can
be expensive, so consider caching the results.  The boolean ReturnCaptures
specifies whether returning the value (or part of it) from the function
counts as capturing it or not.  The boolean StoreCaptures specified
whether storing the value (or part of it) into memory anywhere
automatically counts as capturing it or not.
```

<a id="sym-1915820"></a>

## llvm::PointerMayBeCapturedBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 45 · prototype

```
bool llvm::PointerMayBeCapturedBefore(const Value * V,bool ReturnCaptures,bool StoreCaptures,const Instruction * I,DominatorTree * DT,bool IncludeI=false)
```

Комментарий исходника

```
PointerMayBeCapturedBefore - Return true if this pointer value may be
captured by the enclosing function (which is required to exist). If a
DominatorTree is provided, only captures which happen before the given
instruction are considered. This routine can be expensive, so consider
caching the results.  The boolean ReturnCaptures specifies whether
returning the value (or part of it) from the function counts as capturing
it or not.  The boolean StoreCaptures specified whether storing the value
(or part of it) into memory anywhere automatically counts as capturing it
or not. Captures by the provided instruction are considered if the
final parameter is true.
```

<a id="sym-1915821"></a>

## llvm::CaptureTracker::~CaptureTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 53 · prototype

```
llvm::CaptureTracker::~CaptureTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915822"></a>

## llvm::CaptureTracker::tooManyUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 57 · prototype

```
void llvm::CaptureTracker::tooManyUses()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1915823"></a>

## llvm::CaptureTracker::shouldExplore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 64 · prototype

```
bool llvm::CaptureTracker::shouldExplore(const Use * U)
```

Комментарий исходника

```
shouldExplore - This is the use of a value derived from the pointer.
To prune the search (ie., assume that none of its users could possibly
capture) return false. To search it, return true.

U->getUser() is always an Instruction.
```

<a id="sym-1915824"></a>

## llvm::CaptureTracker::captured

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 69 · prototype

```
bool llvm::CaptureTracker::captured(const Use * U)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1915825"></a>

## llvm::PointerMayBeCaptured

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CaptureTracking.h, строка 75 · prototype

```
void llvm::PointerMayBeCaptured(const Value * V,CaptureTracker * Tracker)
```

Комментарий исходника

```
PointerMayBeCaptured - Visit the value and the values derived from it and
find values which appear to be capturing the pointer value. This feeds
results into and is controlled by the CaptureTracker object.
```

<a id="sym-1915826"></a>

## llvm::callIsSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CodeMetrics.h, строка 38 · prototype

```
bool llvm::callIsSmall(ImmutableCallSite CS)
```

Комментарий исходника

```
\brief Check whether a call will lower to something small.

This tests checks whether this callsite will lower to something
significantly cheaper than a traditional call, often a single
instruction. Note that if isInstructionFree(CS.getInstruction()) would
return true, so will this function.
```

<a id="sym-1915827"></a>

## llvm::CodeMetrics::CodeMetrics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CodeMetrics.h, строка 85 · function

```
llvm::CodeMetrics::CodeMetrics()
```

AST · строки 85–88

```
86 Инициализирует — : exposesReturnsTwice(false), isRecursive(false), notDuplicatable(false), usesDynamicAlloca(false), NumInsts(0), NumBlocks(0), NumCalls(0), NumInlineCandidates(0), NumVectorInsts(0), NumRets(0)
88 Пустое тело функции.
```

<a id="sym-1915828"></a>

## llvm::CodeMetrics::analyzeBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CodeMetrics.h, строка 91 · prototype

```
void llvm::CodeMetrics::analyzeBasicBlock(const BasicBlock * BB,const TargetTransformInfo & TTI,SmallPtrSetImpl<const Value * > & EphValues)
```

Комментарий исходника

```
\brief Add information about a block to the current state.
```

<a id="sym-1915829"></a>

## llvm::CodeMetrics::collectEphemeralValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CodeMetrics.h, строка 96 · prototype

```
void llvm::CodeMetrics::collectEphemeralValues(const Loop * L,AssumptionCache * AC,SmallPtrSetImpl<const Value * > & EphValues)
```

Комментарий исходника

```
\brief Collect a loop's ephemeral values (those used only by an assume
or similar intrinsics in the loop).
```

<a id="sym-1915830"></a>

## llvm::CodeMetrics::collectEphemeralValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/CodeMetrics.h, строка 101 · prototype

```
void llvm::CodeMetrics::collectEphemeralValues(const Function * L,AssumptionCache * AC,SmallPtrSetImpl<const Value * > & EphValues)
```

Комментарий исходника

```
\brief Collect a functions's ephemeral values (those used only by an
assume or similar intrinsics in the function).
```

<a id="sym-1915831"></a>

## llvm::ConstantFoldInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 42 · prototype

```
Constant * llvm::ConstantFoldInstruction(Instruction * I,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
ConstantFoldInstruction - Try to constant fold the specified instruction.
If successful, the constant result is returned, if not, null is returned.
Note that this fails if not all of the operands are constant.  Otherwise,
this function can only fail when attempting to fold instructions like loads
and stores, which have no constant expression form.
```

<a id="sym-1915832"></a>

## llvm::ConstantFoldConstantExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 49 · prototype

```
Constant * llvm::ConstantFoldConstantExpression(const ConstantExpr * CE,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915833"></a>

## llvm::ConstantFoldInstOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 58 · prototype

```
Constant * llvm::ConstantFoldInstOperands(unsigned Opcode,Type * DestTy,ArrayRef<Constant * > Ops,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
ConstantFoldInstOperands - Attempt to constant fold an instruction with the
specified operands.  If successful, the constant result is returned, if not,
null is returned.  Note that this function can fail when attempting to
fold instructions like loads and stores, which have no constant expression
form.
```

<a id="sym-1915834"></a>

## llvm::ConstantFoldCompareInstOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 68 · prototype

```
Constant * llvm::ConstantFoldCompareInstOperands(unsigned Predicate,Constant * LHS,Constant * RHS,const DataLayout & DL,const TargetLibraryInfo * TLI=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915835"></a>

## llvm::ConstantFoldInsertValueInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 75 · prototype

```
Constant * llvm::ConstantFoldInsertValueInstruction(Constant * Agg,Constant * Val,ArrayRef<unsigned> Idxs)
```

Комментарий исходника

```
ConstantFoldInsertValueInstruction - Attempt to constant fold an insertvalue
instruction with the specified operands and indices.  The constant result is
returned if successful; if not, null is returned.
```

<a id="sym-1915836"></a>

## llvm::ConstantFoldExtractValueInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 81 · prototype

```
Constant * llvm::ConstantFoldExtractValueInstruction(Constant * Agg,ArrayRef<unsigned> Idxs)
```

Комментарий исходника

```
\brief Attempt to constant fold an extractvalue instruction with the
specified operands and indices.  The constant result is returned if
successful; if not, null is returned.
```

<a id="sym-1915837"></a>

## llvm::ConstantFoldExtractElementInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 87 · prototype

```
Constant * llvm::ConstantFoldExtractElementInstruction(Constant * Val,Constant * Idx)
```

Комментарий исходника

```
\brief Attempt to constant fold an extractelement instruction with the
specified operands and indices.  The constant result is returned if
successful; if not, null is returned.
```

<a id="sym-1915838"></a>

## llvm::ConstantFoldLoadFromConstPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 92 · prototype

```
Constant * llvm::ConstantFoldLoadFromConstPtr(Constant * C,const DataLayout & DL)
```

Комментарий исходника

```
ConstantFoldLoadFromConstPtr - Return the value that a load from C would
produce if it is constant and determinable.  If this is not determinable,
return null.
```

<a id="sym-1915839"></a>

## llvm::ConstantFoldLoadThroughGEPConstantExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 97 · prototype

```
Constant * llvm::ConstantFoldLoadThroughGEPConstantExpr(Constant * C,ConstantExpr * CE)
```

Комментарий исходника

```
ConstantFoldLoadThroughGEPConstantExpr - Given a constant and a
getelementptr constantexpr, return the constant value being addressed by the
constant expression, or null if something is funny and we can't decide.
```

<a id="sym-1915840"></a>

## llvm::ConstantFoldLoadThroughGEPIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 103 · prototype

```
Constant * llvm::ConstantFoldLoadThroughGEPIndices(Constant * C,ArrayRef<Constant * > Indices)
```

Комментарий исходника

```
ConstantFoldLoadThroughGEPIndices - Given a constant and getelementptr
indices (with an *implied* zero pointer index that is not in the list),
return the constant value being addressed by a virtual load, or null if
something is funny and we can't decide.
```

<a id="sym-1915841"></a>

## llvm::canConstantFoldCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 108 · prototype

```
bool llvm::canConstantFoldCallTo(const Function * F)
```

Комментарий исходника

```
canConstantFoldCallTo - Return true if its even possible to fold a call to
the specified function.
```

<a id="sym-1915842"></a>

## llvm::ConstantFoldCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 112 · prototype

```
Constant * llvm::ConstantFoldCall(Function * F,ArrayRef<Constant * > Operands,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
ConstantFoldCall - Attempt to constant fold a call to the specified function
with the specified arguments, returning null if unsuccessful.
```

<a id="sym-1915843"></a>

## llvm::ConstantFoldFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 117 · prototype

```
Constant * llvm::ConstantFoldFP(double (__cdecl * NativeFP)(double),double V,Type * Ty)
```

Комментарий исходника

```
HLSL Change - make these functions external so we can call them from
DxilConstantFolding.cpp.
```

<a id="sym-1915844"></a>

## llvm::getValueAsDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/ConstantFolding.h, строка 118 · prototype

```
double llvm::getValueAsDouble(ConstantFP * Op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915845"></a>

## llvm::DefaultAnalysisGraphTraits::getGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 28 · function

```
GraphT llvm::DefaultAnalysisGraphTraits::getGraph(AnalysisT * A)
```

AST · строки 28–28

```
28 Возвращает A
```

<a id="sym-1915846"></a>

## llvm::DOTGraphTraitsViewer::DOTGraphTraitsViewer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 36 · function

```
llvm::DOTGraphTraitsViewer::DOTGraphTraitsViewer(StringRef GraphName,char & ID)
```

AST · строки 36–37

```
37 Инициализирует — : FunctionPass(ID), Name(GraphName)
37 Пустое тело функции.
```

<a id="sym-1915847"></a>

## llvm::DOTGraphTraitsViewer::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 39 · function

```
bool llvm::DOTGraphTraitsViewer::runOnFunction(Function & F)
```

AST · строки 39–55

```
40 Объявляет — GraphT Graph = AnalysisGraphTraitsT::getGraph(&getAnalysis<AnalysisT>());
41 Объявляет — std::string GraphName = DOTGraphTraits<GraphT>::getGraphName(Graph);
42 Объявляет — std::string Title = GraphName + " for '" + F.getName().str() + "' function";
45 Если (OSOverride != nullptr)
46   Операция — *OSOverride << "\ngraph: " << GraphName << ".dot\n"
47   Вызывает llvm::WriteGraph(*OSOverride, Graph, false, Title)
48   Возвращает false
52 Вызывает ViewGraph(Graph, Name, IsSimple, Title)
54 Возвращает false
```

<a id="sym-1915848"></a>

## llvm::DOTGraphTraitsViewer::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 57 · function

```
void llvm::DOTGraphTraitsViewer::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 57–60

```
58 Вызывает AU.setPreservesAll()
59 Вызывает AU.addRequired<AnalysisT>()
```

<a id="sym-1915849"></a>

## llvm::DOTGraphTraitsPrinter::DOTGraphTraitsPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 71 · function

```
llvm::DOTGraphTraitsPrinter::DOTGraphTraitsPrinter(StringRef GraphName,char & ID)
```

AST · строки 71–72

```
72 Инициализирует — : FunctionPass(ID), Name(GraphName)
72 Пустое тело функции.
```

<a id="sym-1915850"></a>

## llvm::DOTGraphTraitsPrinter::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 74 · function

```
bool llvm::DOTGraphTraitsPrinter::runOnFunction(Function & F)
```

AST · строки 74–99

```
75 Объявляет — GraphT Graph = AnalysisGraphTraitsT::getGraph(&getAnalysis<AnalysisT>());
77 Если (OSOverride != nullptr)
78   Операция — *OSOverride << "\ngraph: " << Name + "." + F.getName().str() + ".dot\n"
79   Вызывает llvm::WriteGraph(*OSOverride, Graph, false, DOTGraphTraits<GraphT>::getGraphName(Graph))
80   Возвращает false
83 Объявляет — std::string Filename = Name + "." + F.getName().str() + ".dot";
84 Объявляет — std::error_code EC;
86 Операция — errs() << "Writing '" << Filename << "'..."
88 Объявляет — raw_fd_ostream File(Filename, EC, sys::fs::F_Text);
89 Объявляет — std::string GraphName = DOTGraphTraits<GraphT>::getGraphName(Graph);
90 Объявляет — std::string Title = GraphName + " for '" + F.getName().str() + "' function";
92 Если (!EC)
93   Вызывает WriteGraph(File, Graph, IsSimple, Title)
94 Иначе
95   Операция — errs() << "  error opening file for writing!"
96 Операция — errs() << "\n"
98 Возвращает false
```

<a id="sym-1915851"></a>

## llvm::DOTGraphTraitsPrinter::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 101 · function

```
void llvm::DOTGraphTraitsPrinter::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 101–104

```
102 Вызывает AU.setPreservesAll()
103 Вызывает AU.addRequired<AnalysisT>()
```

<a id="sym-1915852"></a>

## llvm::DOTGraphTraitsModuleViewer::DOTGraphTraitsModuleViewer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 115 · function

```
llvm::DOTGraphTraitsModuleViewer::DOTGraphTraitsModuleViewer(StringRef GraphName,char & ID)
```

AST · строки 115–116

```
116 Инициализирует — : ModulePass(ID), Name(GraphName)
116 Пустое тело функции.
```

<a id="sym-1915853"></a>

## llvm::DOTGraphTraitsModuleViewer::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 118 · function

```
bool llvm::DOTGraphTraitsModuleViewer::runOnModule(Module & M)
```

AST · строки 118–132

```
119 Объявляет — GraphT Graph = AnalysisGraphTraitsT::getGraph(&getAnalysis<AnalysisT>());
120 Объявляет — std::string Title = DOTGraphTraits<GraphT>::getGraphName(Graph);
122 Если (OSOverride != nullptr)
123   Операция — *OSOverride << "\ngraph: " << Title << ".dot\n"
124   Вызывает llvm::WriteGraph(*OSOverride, Graph, false, Title)
125   Возвращает false
129 Вызывает ViewGraph(Graph, Name, IsSimple, Title)
131 Возвращает false
```

<a id="sym-1915854"></a>

## llvm::DOTGraphTraitsModuleViewer::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 134 · function

```
void llvm::DOTGraphTraitsModuleViewer::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 134–137

```
135 Вызывает AU.setPreservesAll()
136 Вызывает AU.addRequired<AnalysisT>()
```

<a id="sym-1915855"></a>

## llvm::DOTGraphTraitsModulePrinter::DOTGraphTraitsModulePrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 148 · function

```
llvm::DOTGraphTraitsModulePrinter::DOTGraphTraitsModulePrinter(StringRef GraphName,char & ID)
```

AST · строки 148–149

```
149 Инициализирует — : ModulePass(ID), Name(GraphName)
149 Пустое тело функции.
```

<a id="sym-1915856"></a>

## llvm::DOTGraphTraitsModulePrinter::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 151 · function

```
bool llvm::DOTGraphTraitsModulePrinter::runOnModule(Module & M)
```

AST · строки 151–176

```
152 Объявляет — GraphT Graph = AnalysisGraphTraitsT::getGraph(&getAnalysis<AnalysisT>());
154 Если (OSOverride != nullptr)
155   Операция — *OSOverride << "\ngraph: " << Name << ".dot\n"
156   Вызывает llvm::WriteGraph(*OSOverride, Graph, false, DOTGraphTraits<GraphT>::getGraphName(Graph))
157   Возвращает false
161 Объявляет — std::string Filename = Name + ".dot";
162 Объявляет — std::error_code EC;
164 Операция — errs() << "Writing '" << Filename << "'..."
166 Объявляет — raw_fd_ostream File(Filename, EC, sys::fs::F_Text);
167 Объявляет — std::string Title = DOTGraphTraits<GraphT>::getGraphName(Graph);
169 Если (!EC)
170   Вызывает WriteGraph(File, Graph, IsSimple, Title)
171 Иначе
172   Операция — errs() << "  error opening file for writing!"
173 Операция — errs() << "\n"
175 Возвращает false
```

<a id="sym-1915857"></a>

## llvm::DOTGraphTraitsModulePrinter::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DOTGraphTraitsPass.h, строка 178 · function

```
void llvm::DOTGraphTraitsModulePrinter::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 178–181

```
179 Вызывает AU.setPreservesAll()
180 Вызывает AU.addRequired<AnalysisT>()
```

<a id="sym-1915858"></a>

## llvm::Dependence::Dependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 73 · function

```
llvm::Dependence::Dependence(Instruction * Source,Instruction * Destination)
```

AST · строки 73–78

```
74 Инициализирует — : Src(Source), Dst(Destination), NextPredecessor(nullptr), NextSuccessor(nullptr)
78 Пустое тело функции.
```

<a id="sym-1915859"></a>

## llvm::Dependence::~Dependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 79 · function

```
llvm::Dependence::~Dependence()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1915860"></a>

## llvm::Dependence::DVEntry::DVEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 99 · function

```
llvm::Dependence::DVEntry::DVEntry()
```

AST · строки 99–100

```
99 Инициализирует — : Direction(ALL), Scalar(true), PeelFirst(false), PeelLast(false), Splitable(false), Distance(nullptr)
100 Пустое тело функции.
```

<a id="sym-1915861"></a>

## llvm::Dependence::getSrc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 105 · function

```
Instruction * llvm::Dependence::getSrc() const
```

AST · строки 105–105

```
105 Возвращает Src
```

<a id="sym-1915862"></a>

## llvm::Dependence::getDst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 109 · function

```
Instruction * llvm::Dependence::getDst() const
```

AST · строки 109–109

```
109 Возвращает Dst
```

<a id="sym-1915863"></a>

## llvm::Dependence::isInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 113 · prototype

```
bool llvm::Dependence::isInput() const
```

Комментарий исходника

```
isInput - Returns true if this is an input dependence.
```

<a id="sym-1915864"></a>

## llvm::Dependence::isOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 117 · prototype

```
bool llvm::Dependence::isOutput() const
```

Комментарий исходника

```
isOutput - Returns true if this is an output dependence.
```

<a id="sym-1915865"></a>

## llvm::Dependence::isFlow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 121 · prototype

```
bool llvm::Dependence::isFlow() const
```

Комментарий исходника

```
isFlow - Returns true if this is a flow (aka true) dependence.
```

<a id="sym-1915866"></a>

## llvm::Dependence::isAnti

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 125 · prototype

```
bool llvm::Dependence::isAnti() const
```

Комментарий исходника

```
isAnti - Returns true if this is an anti dependence.
```

<a id="sym-1915867"></a>

## llvm::Dependence::isOrdered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 129 · function

```
bool llvm::Dependence::isOrdered() const
```

AST · строки 129–129

```
129 Возвращает isOutput() || isFlow() || isAnti()
```

<a id="sym-1915868"></a>

## llvm::Dependence::isUnordered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 133 · function

```
bool llvm::Dependence::isUnordered() const
```

Возвращает результат isInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает isInput()
```

<a id="sym-1915869"></a>

## llvm::Dependence::isLoopIndependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 137 · function

```
bool llvm::Dependence::isLoopIndependent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–137

```
137 Возвращает true
```

<a id="sym-1915870"></a>

## llvm::Dependence::isConfused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 142 · function

```
bool llvm::Dependence::isConfused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-1915871"></a>

## llvm::Dependence::isConsistent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 146 · function

```
bool llvm::Dependence::isConsistent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-1915872"></a>

## llvm::Dependence::getLevels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 150 · function

```
unsigned llvm::Dependence::getLevels() const
```

AST · строки 150–150

```
150 Возвращает 0
```

<a id="sym-1915873"></a>

## llvm::Dependence::getDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 154 · function

```
unsigned llvm::Dependence::getDirection(unsigned Level) const
```

AST · строки 154–154

```
154 Возвращает DVEntry::ALL
```

<a id="sym-1915874"></a>

## llvm::Dependence::getDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 158 · function

```
const SCEV * llvm::Dependence::getDistance(unsigned Level) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 158–158

```
158 Возвращает nullptr
```

<a id="sym-1915875"></a>

## llvm::Dependence::isPeelFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 162 · function

```
bool llvm::Dependence::isPeelFirst(unsigned Level) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–162

```
162 Возвращает false
```

<a id="sym-1915876"></a>

## llvm::Dependence::isPeelLast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 166 · function

```
bool llvm::Dependence::isPeelLast(unsigned Level) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-1915877"></a>

## llvm::Dependence::isSplitable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 170 · function

```
bool llvm::Dependence::isSplitable(unsigned Level) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-1915878"></a>

## llvm::Dependence::isScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 175 · prototype

```
bool llvm::Dependence::isScalar(unsigned Level) const
```

Комментарий исходника

```
isScalar - Returns true if a particular level is scalar; that is,
if no subscript in the source or destination mention the induction
variable associated with the loop at this level.
```

<a id="sym-1915879"></a>

## llvm::Dependence::getNextPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 179 · function

```
const Dependence * llvm::Dependence::getNextPredecessor() const
```

AST · строки 179–181

```
180 Возвращает NextPredecessor
```

<a id="sym-1915880"></a>

## llvm::Dependence::getNextSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 185 · function

```
const Dependence * llvm::Dependence::getNextSuccessor() const
```

AST · строки 185–187

```
186 Возвращает NextSuccessor
```

<a id="sym-1915881"></a>

## llvm::Dependence::setNextPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 191 · function

```
void llvm::Dependence::setNextPredecessor(const Dependence * pred)
```

Выполняет присваивание NextPredecessor из pred. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–193

```
192 Записывает в NextPredecessor значение pred
```

<a id="sym-1915882"></a>

## llvm::Dependence::setNextSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 197 · function

```
void llvm::Dependence::setNextSuccessor(const Dependence * succ)
```

Выполняет присваивание NextSuccessor из succ. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–199

```
198 Записывает в NextSuccessor значение succ
```

<a id="sym-1915883"></a>

## llvm::Dependence::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 203 · prototype

```
void llvm::Dependence::dump(raw_ostream & OS) const
```

Комментарий исходника

```
dump - For debugging purposes, dumps a dependence to OS.
```

<a id="sym-1915884"></a>

## llvm::FullDependence::FullDependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 221 · prototype

```
llvm::FullDependence::FullDependence(Instruction * Src,Instruction * Dst,bool LoopIndependent,unsigned Levels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915885"></a>

## llvm::FullDependence::~FullDependence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 223 · function

```
llvm::FullDependence::~FullDependence()
```

AST · строки 223–223

```
223 Операция — delete[] DV
```

<a id="sym-1915886"></a>

## llvm::FullDependence::isLoopIndependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 227 · function

```
bool llvm::FullDependence::isLoopIndependent() const
```

AST · строки 227–227

```
227 Возвращает LoopIndependent
```

<a id="sym-1915887"></a>

## llvm::FullDependence::isConfused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 232 · function

```
bool llvm::FullDependence::isConfused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 232–232

```
232 Возвращает false
```

<a id="sym-1915888"></a>

## llvm::FullDependence::isConsistent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 236 · function

```
bool llvm::FullDependence::isConsistent() const
```

AST · строки 236–236

```
236 Возвращает Consistent
```

<a id="sym-1915889"></a>

## llvm::FullDependence::getLevels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 240 · function

```
unsigned llvm::FullDependence::getLevels() const
```

AST · строки 240–240

```
240 Возвращает Levels
```

<a id="sym-1915890"></a>

## llvm::FullDependence::getDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 244 · prototype

```
unsigned llvm::FullDependence::getDirection(unsigned Level) const
```

Комментарий исходника

```
getDirection - Returns the direction associated with a particular
level.
```

<a id="sym-1915891"></a>

## llvm::FullDependence::getDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 248 · prototype

```
const SCEV * llvm::FullDependence::getDistance(unsigned Level) const
```

Комментарий исходника

```
getDistance - Returns the distance (or NULL) associated with a
particular level.
```

<a id="sym-1915892"></a>

## llvm::FullDependence::isPeelFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 252 · prototype

```
bool llvm::FullDependence::isPeelFirst(unsigned Level) const
```

Комментарий исходника

```
isPeelFirst - Returns true if peeling the first iteration from
this loop will break this dependence.
```

<a id="sym-1915893"></a>

## llvm::FullDependence::isPeelLast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 256 · prototype

```
bool llvm::FullDependence::isPeelLast(unsigned Level) const
```

Комментарий исходника

```
isPeelLast - Returns true if peeling the last iteration from
this loop will break this dependence.
```

<a id="sym-1915894"></a>

## llvm::FullDependence::isSplitable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 260 · prototype

```
bool llvm::FullDependence::isSplitable(unsigned Level) const
```

Комментарий исходника

```
isSplitable - Returns true if splitting the loop will break
the dependence.
```

<a id="sym-1915895"></a>

## llvm::FullDependence::isScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 265 · prototype

```
bool llvm::FullDependence::isScalar(unsigned Level) const
```

Комментарий исходника

```
isScalar - Returns true if a particular level is scalar; that is,
if no subscript in the source or destination mention the induction
variable associated with the loop at this level.
```

<a id="sym-1915896"></a>

## llvm::DependenceAnalysis::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 279 · prototype

```
void llvm::DependenceAnalysis::operator =(const DependenceAnalysis &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1915897"></a>

## llvm::DependenceAnalysis::DependenceAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 280 · prototype

```
llvm::DependenceAnalysis::DependenceAnalysis(const DependenceAnalysis &)
```

Явное объявление · строки 280–280

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1915898"></a>

## llvm::DependenceAnalysis::depends

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 288 · prototype

```
std::unique_ptr<Dependence> llvm::DependenceAnalysis::depends(Instruction * Src,Instruction * Dst,bool PossiblyLoopIndependent)
```

Комментарий исходника

```
depends - Tests for a dependence between the Src and Dst instructions.
Returns NULL if no dependence; otherwise, returns a Dependence (or a
FullDependence) with as much information as can be gleaned.
The flag PossiblyLoopIndependent should be set by the caller
if it appears that control flow can reach from Src to Dst
without traversing a loop back edge.
```

<a id="sym-1915899"></a>

## llvm::DependenceAnalysis::getSplitIteration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 332 · prototype

```
const SCEV * llvm::DependenceAnalysis::getSplitIteration(const Dependence & Dep,unsigned Level)
```

Комментарий исходника

```
getSplitIteration - Give a dependence that's splittable at some
particular level, return the iteration that should be used to split
the loop.

Generally, the dependence analyzer will be used to build
a dependence graph for a function (basically a map from instructions
to dependences). Looking for cycles in the graph shows us loops
that cannot be trivially vectorized/parallelized.

We can try to improve the situation by examining all the dependences
that make up the cycle, looking for ones we can break.
Sometimes, peeling the first or last iteration of a loop will break
dependences, and there are flags for those possibilities.
Sometimes, splitting a loop at some other iteration will do the trick,
and we've got a flag for that case. Rather than waste the space to
record the exact iteration (since we rarely know), we provide
a method that calculates the iteration. It's a drag that it must work
from scratch, but wonderful in that it's possible.

Here's an example:

for (i = 0; i < 10; i++)
A[i] = ...
... = A[11 - i]

There's a loop-carried flow dependence from the store to the load,
found by the weak-crossing SIV test. The dependence will have a flag,
indicating that the dependence can be broken by splitting the loop.
Calling getSplitIteration will return 5.
Splitting the loop breaks the dependence, like so:

for (i = 0; i <= 5; i++)
A[i] = ...
... = A[11 - i]
for (i = 6; i < 10; i++)
A[i] = ...
... = A[11 - i]

breaks the dependence and allows us to vectorize/parallelize
both loops.
```

<a id="sym-1915900"></a>

## llvm::DependenceAnalysis::Constraint::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 392 · function

```
bool llvm::DependenceAnalysis::Constraint::isEmpty() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Empty.

AST · строки 392–392

```
392 Возвращает Kind == Empty
```

<a id="sym-1915901"></a>

## llvm::DependenceAnalysis::Constraint::isPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 395 · function

```
bool llvm::DependenceAnalysis::Constraint::isPoint() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Point.

AST · строки 395–395

```
395 Возвращает Kind == Point
```

<a id="sym-1915902"></a>

## llvm::DependenceAnalysis::Constraint::isDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 398 · function

```
bool llvm::DependenceAnalysis::Constraint::isDistance() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Distance.

AST · строки 398–398

```
398 Возвращает Kind == Distance
```

<a id="sym-1915903"></a>

## llvm::DependenceAnalysis::Constraint::isLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 403 · function

```
bool llvm::DependenceAnalysis::Constraint::isLine() const
```

AST · строки 403–403

```
403 Возвращает Kind == Line || Kind == Distance
```

<a id="sym-1915904"></a>

## llvm::DependenceAnalysis::Constraint::isAny

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 406 · function

```
bool llvm::DependenceAnalysis::Constraint::isAny() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Any.

AST · строки 406–406

```
406 Возвращает Kind == Any
```

<a id="sym-1915905"></a>

## llvm::DependenceAnalysis::Constraint::getX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 410 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getX() const
```

Комментарий исходника

```
getX - If constraint is a point <X, Y>, returns X.
Otherwise assert.
```

<a id="sym-1915906"></a>

## llvm::DependenceAnalysis::Constraint::getY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 414 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getY() const
```

Комментарий исходника

```
getY - If constraint is a point <X, Y>, returns Y.
Otherwise assert.
```

<a id="sym-1915907"></a>

## llvm::DependenceAnalysis::Constraint::getA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 418 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getA() const
```

Комментарий исходника

```
getA - If constraint is a line AX + BY = C, returns A.
Otherwise assert.
```

<a id="sym-1915908"></a>

## llvm::DependenceAnalysis::Constraint::getB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 422 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getB() const
```

Комментарий исходника

```
getB - If constraint is a line AX + BY = C, returns B.
Otherwise assert.
```

<a id="sym-1915909"></a>

## llvm::DependenceAnalysis::Constraint::getC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 426 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getC() const
```

Комментарий исходника

```
getC - If constraint is a line AX + BY = C, returns C.
Otherwise assert.
```

<a id="sym-1915910"></a>

## llvm::DependenceAnalysis::Constraint::getD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 430 · prototype

```
const SCEV * llvm::DependenceAnalysis::Constraint::getD() const
```

Комментарий исходника

```
getD - If constraint is a distance, returns D.
Otherwise assert.
```

<a id="sym-1915911"></a>

## llvm::DependenceAnalysis::Constraint::getAssociatedLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 433 · prototype

```
const Loop * llvm::DependenceAnalysis::Constraint::getAssociatedLoop() const
```

Комментарий исходника

```
getAssociatedLoop - Returns the loop associated with this constraint.
```

<a id="sym-1915912"></a>

## llvm::DependenceAnalysis::Constraint::setPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 436 · prototype

```
void llvm::DependenceAnalysis::Constraint::setPoint(const SCEV * X,const SCEV * Y,const Loop * CurrentLoop)
```

Комментарий исходника

```
setPoint - Change a constraint to Point.
```

<a id="sym-1915913"></a>

## llvm::DependenceAnalysis::Constraint::setLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 439 · prototype

```
void llvm::DependenceAnalysis::Constraint::setLine(const SCEV * A,const SCEV * B,const SCEV * C,const Loop * CurrentLoop)
```

Комментарий исходника

```
setLine - Change a constraint to Line.
```

<a id="sym-1915914"></a>

## llvm::DependenceAnalysis::Constraint::setDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 443 · prototype

```
void llvm::DependenceAnalysis::Constraint::setDistance(const SCEV * D,const Loop * CurrentLoop)
```

Комментарий исходника

```
setDistance - Change a constraint to Distance.
```

<a id="sym-1915915"></a>

## llvm::DependenceAnalysis::Constraint::setEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 446 · prototype

```
void llvm::DependenceAnalysis::Constraint::setEmpty()
```

Комментарий исходника

```
setEmpty - Change a constraint to Empty.
```

<a id="sym-1915916"></a>

## llvm::DependenceAnalysis::Constraint::setAny

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 449 · prototype

```
void llvm::DependenceAnalysis::Constraint::setAny(ScalarEvolution * SE)
```

Комментарий исходника

```
setAny - Change a constraint to Any.
```

<a id="sym-1915917"></a>

## llvm::DependenceAnalysis::Constraint::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 453 · prototype

```
void llvm::DependenceAnalysis::Constraint::dump(raw_ostream & OS) const
```

Комментарий исходника

```
dump - For debugging purposes. Dumps the constraint
out to OS.
```

<a id="sym-1915918"></a>

## llvm::DependenceAnalysis::establishNestingLevels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 507 · prototype

```
void llvm::DependenceAnalysis::establishNestingLevels(const Instruction * Src,const Instruction * Dst)
```

Комментарий исходника

```
establishNestingLevels - Examines the loop nesting of the Src and Dst
instructions and establishes their shared loops. Sets the variables
CommonLevels, SrcLevels, and MaxLevels.
The source and destination instructions needn't be contained in the same
loop. The routine establishNestingLevels finds the level of most deeply
nested loop that contains them both, CommonLevels. An instruction that's
not contained in a loop is at level = 0. MaxLevels is equal to the level
of the source plus the level of the destination, minus CommonLevels.
This lets us allocate vectors MaxLevels in length, with room for every
distinct loop referenced in both the source and destination subscripts.
The variable SrcLevels is the nesting depth of the source instruction.
It's used to help calculate distinct loops referenced by the destination.
Here's the map from loops to levels:
0 - unused
1 - outermost common loop
... - other common loops
CommonLevels - innermost common loop
... - loops containing Src but not Dst
SrcLevels - innermost loop containing Src but not Dst
... - loops containing Dst but not Src
MaxLevels - innermost loop containing Dst but not Src
Consider the follow code fragment:
for (a = ...) {
for (b = ...) {
for (c = ...) {
for (d = ...) {
A[] = ...;
}
}
for (e = ...) {
for (f = ...) {
for (g = ...) {
... = A[];
}
}
}
}
}
If we're looking at the possibility of a dependence between the store
to A (the Src) and the load from A (the Dst), we'll note that they
have 2 loops in common, so CommonLevels will equal 2 and the direction
vector for Result will have 2 entries. SrcLevels = 4 and MaxLevels = 7.
A map from loop names to level indices would look like
a - 1
b - 2 = CommonLevels
c - 3
d - 4 = SrcLevels
e - 5
f - 6
g - 7 = MaxLevels
```

<a id="sym-1915919"></a>

## llvm::DependenceAnalysis::mapSrcLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 514 · prototype

```
unsigned llvm::DependenceAnalysis::mapSrcLoop(const Loop * SrcLoop) const
```

Комментарий исходника

```
mapSrcLoop - Given one of the loops containing the source, return
its level index in our numbering scheme.
```

<a id="sym-1915920"></a>

## llvm::DependenceAnalysis::mapDstLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 518 · prototype

```
unsigned llvm::DependenceAnalysis::mapDstLoop(const Loop * DstLoop) const
```

Комментарий исходника

```
mapDstLoop - Given one of the loops containing the destination,
return its level index in our numbering scheme.
```

<a id="sym-1915921"></a>

## llvm::DependenceAnalysis::isLoopInvariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 522 · prototype

```
bool llvm::DependenceAnalysis::isLoopInvariant(const SCEV * Expression,const Loop * LoopNest) const
```

Комментарий исходника

```
isLoopInvariant - Returns true if Expression is loop invariant
in LoopNest.
```

<a id="sym-1915922"></a>

## llvm::DependenceAnalysis::unifySubscriptType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 528 · prototype

```
void llvm::DependenceAnalysis::unifySubscriptType(ArrayRef<Subscript * > Pairs)
```

Комментарий исходника

```
Makes sure all subscript pairs share the same integer type by
sign-extending as necessary.
Sign-extending a subscript is safe because getelementptr assumes the
array subscripts are signed.
```

<a id="sym-1915923"></a>

## llvm::DependenceAnalysis::removeMatchingExtensions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 534 · prototype

```
void llvm::DependenceAnalysis::removeMatchingExtensions(Subscript * Pair)
```

Комментарий исходника

```
removeMatchingExtensions - Examines a subscript pair.
If the source and destination are identically sign (or zero)
extended, it strips off the extension in an effort to
simplify the actual analysis.
```

<a id="sym-1915924"></a>

## llvm::DependenceAnalysis::collectCommonLoops

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 538 · prototype

```
void llvm::DependenceAnalysis::collectCommonLoops(const SCEV * Expression,const Loop * LoopNest,SmallBitVector & Loops) const
```

Комментарий исходника

```
collectCommonLoops - Finds the set of loops from the LoopNest that
have a level <= CommonLevels and are referred to by the SCEV Expression.
```

<a id="sym-1915925"></a>

## llvm::DependenceAnalysis::checkSrcSubscript

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 544 · prototype

```
bool llvm::DependenceAnalysis::checkSrcSubscript(const SCEV * Src,const Loop * LoopNest,SmallBitVector & Loops)
```

Комментарий исходника

```
checkSrcSubscript - Examines the SCEV Src, returning true iff it's
linear. Collect the set of loops mentioned by Src.
```

<a id="sym-1915926"></a>

## llvm::DependenceAnalysis::checkDstSubscript

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 550 · prototype

```
bool llvm::DependenceAnalysis::checkDstSubscript(const SCEV * Dst,const Loop * LoopNest,SmallBitVector & Loops)
```

Комментарий исходника

```
checkDstSubscript - Examines the SCEV Dst, returning true iff it's
linear. Collect the set of loops mentioned by Dst.
```

<a id="sym-1915927"></a>

## llvm::DependenceAnalysis::isKnownPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 558 · prototype

```
bool llvm::DependenceAnalysis::isKnownPredicate(ICmpInst::Predicate Pred,const SCEV * X,const SCEV * Y) const
```

Комментарий исходника

```
isKnownPredicate - Compare X and Y using the predicate Pred.
Basically a wrapper for SCEV::isKnownPredicate,
but tries harder, especially in the presence of sign and zero
extensions and symbolics.
```

<a id="sym-1915928"></a>

## llvm::DependenceAnalysis::collectUpperBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 567 · prototype

```
const SCEV * llvm::DependenceAnalysis::collectUpperBound(const Loop * l,Type * T) const
```

Комментарий исходника

```
collectUpperBound - All subscripts are the same type (on my machine,
an i64). The loop bound may be a smaller type. collectUpperBound
find the bound, if available, and zero extends it to the Type T.
(I zero extend since the bound should always be >= 0.)
If no upper bound is available, return NULL.
```

<a id="sym-1915929"></a>

## llvm::DependenceAnalysis::collectConstantUpperBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 572 · prototype

```
const SCEVConstant * llvm::DependenceAnalysis::collectConstantUpperBound(const Loop * l,Type * T) const
```

Комментарий исходника

```
collectConstantUpperBound - Calls collectUpperBound(), then
attempts to cast it to SCEVConstant. If the cast fails,
returns NULL.
```

<a id="sym-1915930"></a>

## llvm::DependenceAnalysis::classifyPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 577 · prototype

```
Subscript::ClassificationKind llvm::DependenceAnalysis::classifyPair(const SCEV * Src,const Loop * SrcLoopNest,const SCEV * Dst,const Loop * DstLoopNest,SmallBitVector & Loops)
```

Комментарий исходника

```
classifyPair - Examines the subscript pair (the Src and Dst SCEVs)
and classifies it as either ZIV, SIV, RDIV, MIV, or Nonlinear.
Collects the associated loops in a set.
```

<a id="sym-1915931"></a>

## llvm::DependenceAnalysis::testZIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 588 · prototype

```
bool llvm::DependenceAnalysis::testZIV(const SCEV * Src,const SCEV * Dst,FullDependence & Result) const
```

Комментарий исходника

```
testZIV - Tests the ZIV subscript pair (Src and Dst) for dependence.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
If the dependence isn't proven to exist,
marks the Result as inconsistent.
```

<a id="sym-1915932"></a>

## llvm::DependenceAnalysis::testSIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 602 · prototype

```
bool llvm::DependenceAnalysis::testSIV(const SCEV * Src,const SCEV * Dst,unsigned & Level,FullDependence & Result,Constraint & NewConstraint,const SCEV * & SplitIter) const
```

Комментарий исходника

```
testSIV - Tests the SIV subscript pair (Src and Dst) for dependence.
Things of the form [c1 + a1*i] and [c2 + a2*j], where
i and j are induction variables, c1 and c2 are loop invariant,
and a1 and a2 are constant.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction vector entry and, when possible,
the distance vector entry.
If the dependence isn't proven to exist,
marks the Result as inconsistent.
```

<a id="sym-1915933"></a>

## llvm::DependenceAnalysis::testRDIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 618 · prototype

```
bool llvm::DependenceAnalysis::testRDIV(const SCEV * Src,const SCEV * Dst,FullDependence & Result) const
```

Комментарий исходника

```
testRDIV - Tests the RDIV subscript pair (Src and Dst) for dependence.
Things of the form [c1 + a1*i] and [c2 + a2*j]
where i and j are induction variables, c1 and c2 are loop invariant,
and a1 and a2 are constant.
With minor algebra, this test can also be used for things like
[c1 + a1*i + a2*j][c2].
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Marks the Result as inconsistent.
```

<a id="sym-1915934"></a>

## llvm::DependenceAnalysis::testMIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 625 · prototype

```
bool llvm::DependenceAnalysis::testMIV(const SCEV * Src,const SCEV * Dst,const SmallBitVector & Loops,FullDependence & Result) const
```

Комментарий исходника

```
testMIV - Tests the MIV subscript pair (Src and Dst) for dependence.
Returns true if dependence disproved.
Can sometimes refine direction vectors.
```

<a id="sym-1915935"></a>

## llvm::DependenceAnalysis::strongSIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 638 · prototype

```
bool llvm::DependenceAnalysis::strongSIVtest(const SCEV * Coeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * CurrentLoop,unsigned Level,FullDependence & Result,Constraint & NewConstraint) const
```

Комментарий исходника

```
strongSIVtest - Tests the strong SIV subscript pair (Src and Dst)
for dependence.
Things of the form [c1 + a*i] and [c2 + a*i],
where i is an induction variable, c1 and c2 are loop invariant,
and a is a constant
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction and distance.
```

<a id="sym-1915936"></a>

## llvm::DependenceAnalysis::weakCrossingSIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 656 · prototype

```
bool llvm::DependenceAnalysis::weakCrossingSIVtest(const SCEV * SrcCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * CurrentLoop,unsigned Level,FullDependence & Result,Constraint & NewConstraint,const SCEV * & SplitIter) const
```

Комментарий исходника

```
weakCrossingSIVtest - Tests the weak-crossing SIV subscript pair
(Src and Dst) for dependence.
Things of the form [c1 + a*i] and [c2 - a*i],
where i is an induction variable, c1 and c2 are loop invariant,
and a is a constant.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction entry.
Set consistent to false.
Marks the dependence as splitable.
```

<a id="sym-1915937"></a>

## llvm::DependenceAnalysis::exactSIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 674 · prototype

```
bool llvm::DependenceAnalysis::exactSIVtest(const SCEV * SrcCoeff,const SCEV * DstCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * CurrentLoop,unsigned Level,FullDependence & Result,Constraint & NewConstraint) const
```

Комментарий исходника

```
ExactSIVtest - Tests the SIV subscript pair
(Src and Dst) for dependence.
Things of the form [c1 + a1*i] and [c2 + a2*i],
where i is an induction variable, c1 and c2 are loop invariant,
and a1 and a2 are constant.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction entry.
Set consistent to false.
```

<a id="sym-1915938"></a>

## llvm::DependenceAnalysis::weakZeroSrcSIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 693 · prototype

```
bool llvm::DependenceAnalysis::weakZeroSrcSIVtest(const SCEV * DstCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * CurrentLoop,unsigned Level,FullDependence & Result,Constraint & NewConstraint) const
```

Комментарий исходника

```
weakZeroSrcSIVtest - Tests the weak-zero SIV subscript pair
(Src and Dst) for dependence.
Things of the form [c1] and [c2 + a*i],
where i is an induction variable, c1 and c2 are loop invariant,
and a is a constant. See also weakZeroDstSIVtest.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction entry.
Set consistent to false.
If loop peeling will break the dependence, mark appropriately.
```

<a id="sym-1915939"></a>

## llvm::DependenceAnalysis::weakZeroDstSIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 711 · prototype

```
bool llvm::DependenceAnalysis::weakZeroDstSIVtest(const SCEV * SrcCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * CurrentLoop,unsigned Level,FullDependence & Result,Constraint & NewConstraint) const
```

Комментарий исходника

```
weakZeroDstSIVtest - Tests the weak-zero SIV subscript pair
(Src and Dst) for dependence.
Things of the form [c1 + a*i] and [c2],
where i is an induction variable, c1 and c2 are loop invariant,
and a is a constant. See also weakZeroSrcSIVtest.
Returns true if any possible dependence is disproved.
If there might be a dependence, returns false.
Sets appropriate direction entry.
Set consistent to false.
If loop peeling will break the dependence, mark appropriately.
```

<a id="sym-1915940"></a>

## llvm::DependenceAnalysis::exactRDIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 727 · prototype

```
bool llvm::DependenceAnalysis::exactRDIVtest(const SCEV * SrcCoeff,const SCEV * DstCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * SrcLoop,const Loop * DstLoop,FullDependence & Result) const
```

Комментарий исходника

```
exactRDIVtest - Tests the RDIV subscript pair for dependence.
Things of the form [c1 + a*i] and [c2 + b*j],
where i and j are induction variable, c1 and c2 are loop invariant,
and a and b are constants.
Returns true if any possible dependence is disproved.
Marks the result as inconsistent.
Works in some cases that symbolicRDIVtest doesn't,
and vice versa.
```

<a id="sym-1915941"></a>

## llvm::DependenceAnalysis::symbolicRDIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 744 · prototype

```
bool llvm::DependenceAnalysis::symbolicRDIVtest(const SCEV * SrcCoeff,const SCEV * DstCoeff,const SCEV * SrcConst,const SCEV * DstConst,const Loop * SrcLoop,const Loop * DstLoop) const
```

Комментарий исходника

```
symbolicRDIVtest - Tests the RDIV subscript pair for dependence.
Things of the form [c1 + a*i] and [c2 + b*j],
where i and j are induction variable, c1 and c2 are loop invariant,
and a and b are constants.
Returns true if any possible dependence is disproved.
Marks the result as inconsistent.
Works in some cases that exactRDIVtest doesn't,
and vice versa. Can also be used as a backup for
ordinary SIV tests.
```

<a id="sym-1915942"></a>

## llvm::DependenceAnalysis::gcdMIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 757 · prototype

```
bool llvm::DependenceAnalysis::gcdMIVtest(const SCEV * Src,const SCEV * Dst,FullDependence & Result) const
```

Комментарий исходника

```
gcdMIVtest - Tests an MIV subscript pair for dependence.
Returns true if any possible dependence is disproved.
Marks the result as inconsistent.
Can sometimes disprove the equal direction for 1 or more loops.
Can handle some symbolics that even the SIV tests don't get,
so we use it as a backup for everything.
```

<a id="sym-1915943"></a>

## llvm::DependenceAnalysis::banerjeeMIVtest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 765 · prototype

```
bool llvm::DependenceAnalysis::banerjeeMIVtest(const SCEV * Src,const SCEV * Dst,const SmallBitVector & Loops,FullDependence & Result) const
```

Комментарий исходника

```
banerjeeMIVtest - Tests an MIV subscript pair for dependence.
Returns true if any possible dependence is disproved.
Marks the result as inconsistent.
Computes directions.
```

<a id="sym-1915944"></a>

## llvm::DependenceAnalysis::collectCoeffInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 773 · prototype

```
CoefficientInfo * llvm::DependenceAnalysis::collectCoeffInfo(const SCEV * Subscript,bool SrcFlag,const SCEV * & Constant) const
```

Комментарий исходника

```
collectCoefficientInfo - Walks through the subscript,
collecting each coefficient, the associated loop bounds,
and recording its positive and negative parts for later use.
```

<a id="sym-1915945"></a>

## llvm::DependenceAnalysis::getPositivePart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 779 · prototype

```
const SCEV * llvm::DependenceAnalysis::getPositivePart(const SCEV * X) const
```

Комментарий исходника

```
getPositivePart - X^+ = max(X, 0).
```

<a id="sym-1915946"></a>

## llvm::DependenceAnalysis::getNegativePart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 783 · prototype

```
const SCEV * llvm::DependenceAnalysis::getNegativePart(const SCEV * X) const
```

Комментарий исходника

```
getNegativePart - X^- = min(X, 0).
```

<a id="sym-1915947"></a>

## llvm::DependenceAnalysis::getLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 788 · prototype

```
const SCEV * llvm::DependenceAnalysis::getLowerBound(BoundInfo * Bound) const
```

Комментарий исходника

```
getLowerBound - Looks through all the bounds info and
computes the lower bound given the current direction settings
at each level.
```

<a id="sym-1915948"></a>

## llvm::DependenceAnalysis::getUpperBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 793 · prototype

```
const SCEV * llvm::DependenceAnalysis::getUpperBound(BoundInfo * Bound) const
```

Комментарий исходника

```
getUpperBound - Looks through all the bounds info and
computes the upper bound given the current direction settings
at each level.
```

<a id="sym-1915949"></a>

## llvm::DependenceAnalysis::exploreDirections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 800 · prototype

```
unsigned llvm::DependenceAnalysis::exploreDirections(unsigned Level,CoefficientInfo * A,CoefficientInfo * B,BoundInfo * Bound,const SmallBitVector & Loops,unsigned & DepthExpanded,const SCEV * Delta) const
```

Комментарий исходника

```
exploreDirections - Hierarchically expands the direction vector
search space, combining the directions of discovered dependences
in the DirSet field of Bound. Returns the number of distinct
dependences discovered. If the dependence is disproved,
it will return 0.
```

<a id="sym-1915950"></a>

## llvm::DependenceAnalysis::testBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 810 · prototype

```
bool llvm::DependenceAnalysis::testBounds(unsigned char DirKind,unsigned Level,BoundInfo * Bound,const SCEV * Delta) const
```

Комментарий исходника

```
testBounds - Returns true iff the current bounds are plausible.
```

<a id="sym-1915951"></a>

## llvm::DependenceAnalysis::findBoundsALL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 817 · prototype

```
void llvm::DependenceAnalysis::findBoundsALL(CoefficientInfo * A,CoefficientInfo * B,BoundInfo * Bound,unsigned K) const
```

Комментарий исходника

```
findBoundsALL - Computes the upper and lower bounds for level K
using the * direction. Records them in Bound.
```

<a id="sym-1915952"></a>

## llvm::DependenceAnalysis::findBoundsLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 824 · prototype

```
void llvm::DependenceAnalysis::findBoundsLT(CoefficientInfo * A,CoefficientInfo * B,BoundInfo * Bound,unsigned K) const
```

Комментарий исходника

```
findBoundsLT - Computes the upper and lower bounds for level K
using the < direction. Records them in Bound.
```

<a id="sym-1915953"></a>

## llvm::DependenceAnalysis::findBoundsGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 831 · prototype

```
void llvm::DependenceAnalysis::findBoundsGT(CoefficientInfo * A,CoefficientInfo * B,BoundInfo * Bound,unsigned K) const
```

Комментарий исходника

```
findBoundsGT - Computes the upper and lower bounds for level K
using the > direction. Records them in Bound.
```

<a id="sym-1915954"></a>

## llvm::DependenceAnalysis::findBoundsEQ

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 838 · prototype

```
void llvm::DependenceAnalysis::findBoundsEQ(CoefficientInfo * A,CoefficientInfo * B,BoundInfo * Bound,unsigned K) const
```

Комментарий исходника

```
findBoundsEQ - Computes the upper and lower bounds for level K
using the = direction. Records them in Bound.
```

<a id="sym-1915955"></a>

## llvm::DependenceAnalysis::intersectConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 845 · prototype

```
bool llvm::DependenceAnalysis::intersectConstraints(Constraint * X,const Constraint * Y)
```

Комментарий исходника

```
intersectConstraints - Updates X with the intersection
of the Constraints X and Y. Returns true if X has changed.
```

<a id="sym-1915956"></a>

## llvm::DependenceAnalysis::propagate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 853 · prototype

```
bool llvm::DependenceAnalysis::propagate(const SCEV * & Src,const SCEV * & Dst,SmallBitVector & Loops,SmallVectorImpl<Constraint> & Constraints,bool & Consistent)
```

Комментарий исходника

```
propagate - Review the constraints, looking for opportunities
to simplify a subscript pair (Src and Dst).
Return true if some simplification occurs.
If the simplification isn't exact (that is, if it is conservative
in terms of dependence), set consistent to false.
```

<a id="sym-1915957"></a>

## llvm::DependenceAnalysis::propagateDistance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 864 · prototype

```
bool llvm::DependenceAnalysis::propagateDistance(const SCEV * & Src,const SCEV * & Dst,Constraint & CurConstraint,bool & Consistent)
```

Комментарий исходника

```
propagateDistance - Attempt to propagate a distance
constraint into a subscript pair (Src and Dst).
Return true if some simplification occurs.
If the simplification isn't exact (that is, if it is conservative
in terms of dependence), set consistent to false.
```

<a id="sym-1915958"></a>

## llvm::DependenceAnalysis::propagatePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 872 · prototype

```
bool llvm::DependenceAnalysis::propagatePoint(const SCEV * & Src,const SCEV * & Dst,Constraint & CurConstraint)
```

Комментарий исходника

```
propagatePoint - Attempt to propagate a point
constraint into a subscript pair (Src and Dst).
Return true if some simplification occurs.
```

<a id="sym-1915959"></a>

## llvm::DependenceAnalysis::propagateLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 881 · prototype

```
bool llvm::DependenceAnalysis::propagateLine(const SCEV * & Src,const SCEV * & Dst,Constraint & CurConstraint,bool & Consistent)
```

Комментарий исходника

```
propagateLine - Attempt to propagate a line
constraint into a subscript pair (Src and Dst).
Return true if some simplification occurs.
If the simplification isn't exact (that is, if it is conservative
in terms of dependence), set consistent to false.
```

<a id="sym-1915960"></a>

## llvm::DependenceAnalysis::findCoefficient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 891 · prototype

```
const SCEV * llvm::DependenceAnalysis::findCoefficient(const SCEV * Expr,const Loop * TargetLoop) const
```

Комментарий исходника

```
findCoefficient - Given a linear SCEV,
return the coefficient corresponding to specified loop.
If there isn't one, return the SCEV constant 0.
For example, given a*i + b*j + c*k, returning the coefficient
corresponding to the j loop would yield b.
```

<a id="sym-1915961"></a>

## llvm::DependenceAnalysis::zeroCoefficient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 899 · prototype

```
const SCEV * llvm::DependenceAnalysis::zeroCoefficient(const SCEV * Expr,const Loop * TargetLoop) const
```

Комментарий исходника

```
zeroCoefficient - Given a linear SCEV,
return the SCEV given by zeroing out the coefficient
corresponding to the specified loop.
For example, given a*i + b*j + c*k, zeroing the coefficient
corresponding to the j loop would yield a*i + c*k.
```

<a id="sym-1915962"></a>

## llvm::DependenceAnalysis::addToCoefficient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 907 · prototype

```
const SCEV * llvm::DependenceAnalysis::addToCoefficient(const SCEV * Expr,const Loop * TargetLoop,const SCEV * Value) const
```

Комментарий исходника

```
addToCoefficient - Given a linear SCEV Expr,
return the SCEV given by adding some Value to the
coefficient corresponding to the specified TargetLoop.
For example, given a*i + b*j + c*k, adding 1 to the coefficient
corresponding to the j loop would yield a*i + (b+1)*j + c*k.
```

<a id="sym-1915963"></a>

## llvm::DependenceAnalysis::updateDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 913 · prototype

```
void llvm::DependenceAnalysis::updateDirection(Dependence::DVEntry & Level,const Constraint & CurConstraint) const
```

Комментарий исходника

```
updateDirection - Update direction vector entry
based on the current constraint.
```

<a id="sym-1915964"></a>

## llvm::DependenceAnalysis::tryDelinearize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 916 · prototype

```
bool llvm::DependenceAnalysis::tryDelinearize(const SCEV * SrcSCEV,const SCEV * DstSCEV,SmallVectorImpl<Subscript> & Pair,const SCEV * ElementSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915965"></a>

## llvm::DependenceAnalysis::DependenceAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 922 · function

```
llvm::DependenceAnalysis::DependenceAnalysis()
```

AST · строки 922–924

```
922 Инициализирует — : FunctionPass(ID)
923 Вызывает initializeDependenceAnalysisPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1915966"></a>

## llvm::DependenceAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 926 · prototype

```
bool llvm::DependenceAnalysis::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915967"></a>

## llvm::DependenceAnalysis::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 927 · prototype

```
void llvm::DependenceAnalysis::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915968"></a>

## llvm::DependenceAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 928 · prototype

```
void llvm::DependenceAnalysis::getAnalysisUsage(AnalysisUsage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915969"></a>

## llvm::DependenceAnalysis::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 929 · prototype

```
void llvm::DependenceAnalysis::print(raw_ostream &,const Module * =nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915970"></a>

## llvm::createDependenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DependenceAnalysis.h, строка 934 · prototype

```
FunctionPass * llvm::createDependenceAnalysisPass()
```

Комментарий исходника

```
createDependenceAnalysisPass - This creates an instance of the
DependenceAnalysis pass.
```

<a id="sym-1915971"></a>

## llvm::DivergenceAnalysis::DivergenceAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 27 · function

```
llvm::DivergenceAnalysis::DivergenceAnalysis()
```

AST · строки 27–29

```
27 Инициализирует — : FunctionPass(ID)
28 Вызывает initializeDivergenceAnalysisPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1915972"></a>

## llvm::DivergenceAnalysis::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 31 · prototype

```
void llvm::DivergenceAnalysis::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1915973"></a>

## llvm::DivergenceAnalysis::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 33 · prototype

```
bool llvm::DivergenceAnalysis::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1915974"></a>

## llvm::DivergenceAnalysis::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 36 · prototype

```
void llvm::DivergenceAnalysis::print(raw_ostream & OS,const Module *) const
```

Комментарий исходника

```
Print all divergent branches in the function.
```

<a id="sym-1915975"></a>

## llvm::DivergenceAnalysis::isDivergent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 39 · function

```
bool llvm::DivergenceAnalysis::isDivergent(const Value * V) const
```

Возвращает результат DivergentValues.count с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает DivergentValues.count(V)
```

<a id="sym-1915976"></a>

## llvm::DivergenceAnalysis::isUniform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DivergenceAnalysis.h, строка 42 · function

```
bool llvm::DivergenceAnalysis::isUniform(const Value * V) const
```

AST · строки 42–42

```
42 Возвращает !isDivergent(V)
```

<a id="sym-1915977"></a>

## llvm::createDomPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 20 · prototype

```
FunctionPass * llvm::createDomPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915978"></a>

## llvm::createDomOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 21 · prototype

```
FunctionPass * llvm::createDomOnlyPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915979"></a>

## llvm::createDomViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 22 · prototype

```
FunctionPass * llvm::createDomViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915980"></a>

## llvm::createDomOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 23 · prototype

```
FunctionPass * llvm::createDomOnlyViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915981"></a>

## llvm::createPostDomPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 24 · prototype

```
FunctionPass * llvm::createPostDomPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915982"></a>

## llvm::createPostDomOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 25 · prototype

```
FunctionPass * llvm::createPostDomOnlyPrinterPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915983"></a>

## llvm::createPostDomViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 26 · prototype

```
FunctionPass * llvm::createPostDomViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915984"></a>

## llvm::createPostDomOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DomPrinter.h, строка 27 · prototype

```
FunctionPass * llvm::createPostDomOnlyViewerPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1915985"></a>

## llvm::DominanceFrontierBase::DominanceFrontierBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 45 · function

```
llvm::DominanceFrontierBase::DominanceFrontierBase(bool isPostDom)
```

AST · строки 45–45

```
45 Инициализирует — : IsPostDominators(isPostDom)
45 Пустое тело функции.
```

<a id="sym-1915986"></a>

## llvm::DominanceFrontierBase::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 51 · function

```
const std::vector<BlockT * > & llvm::DominanceFrontierBase::getRoots() const
```

Границы Ctags · строки 51–53

```
52 Возвращает Roots
```

<a id="sym-1915987"></a>

## llvm::DominanceFrontierBase::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 55 · function

```
BlockT * llvm::DominanceFrontierBase::getRoot() const
```

AST · строки 55–58

```
56 Вызывает assert(Roots.size() == 1 && "Should always have entry node!")
57 Возвращает Roots[0]
```

<a id="sym-1915988"></a>

## llvm::DominanceFrontierBase::isPostDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 62 · function

```
bool llvm::DominanceFrontierBase::isPostDominator() const
```

AST · строки 62–64

```
63 Возвращает IsPostDominators
```

<a id="sym-1915989"></a>

## llvm::DominanceFrontierBase::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 66 · function

```
void llvm::DominanceFrontierBase::releaseMemory()
```

Передаёт управление Frontiers.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает Frontiers.clear()
```

<a id="sym-1915990"></a>

## llvm::DominanceFrontierBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 73 · function

```
iterator llvm::DominanceFrontierBase::begin()
```

Возвращает результат Frontiers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Frontiers.begin()
```

<a id="sym-1915991"></a>

## llvm::DominanceFrontierBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 74 · function

```
const_iterator llvm::DominanceFrontierBase::begin() const
```

Возвращает результат Frontiers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Frontiers.begin()
```

<a id="sym-1915992"></a>

## llvm::DominanceFrontierBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 75 · function

```
iterator llvm::DominanceFrontierBase::end()
```

Возвращает результат Frontiers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает Frontiers.end()
```

<a id="sym-1915993"></a>

## llvm::DominanceFrontierBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 76 · function

```
const_iterator llvm::DominanceFrontierBase::end() const
```

Возвращает результат Frontiers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Frontiers.end()
```

<a id="sym-1915994"></a>

## llvm::DominanceFrontierBase::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 77 · function

```
iterator llvm::DominanceFrontierBase::find(BlockT * B)
```

Возвращает результат Frontiers.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Frontiers.find(B)
```

<a id="sym-1915995"></a>

## llvm::DominanceFrontierBase::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 78 · function

```
const_iterator llvm::DominanceFrontierBase::find(BlockT * B) const
```

Возвращает результат Frontiers.find с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает Frontiers.find(B)
```

<a id="sym-1915996"></a>

## llvm::DominanceFrontierBase::addBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 80 · function

```
iterator llvm::DominanceFrontierBase::addBasicBlock(BlockT * BB,const DomSetType & frontier)
```

AST · строки 80–83

```
81 Вызывает assert(find(BB) == end() && "Block already in DominanceFrontier!")
82 Возвращает Frontiers.insert(std::make_pair(BB, frontier)).first
```

<a id="sym-1915997"></a>

## llvm::DominanceFrontierBase::removeBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 86 · prototype

```
void llvm::DominanceFrontierBase::removeBlock(BlockT * BB)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916030)

Комментарий исходника

```
removeBlock - Remove basic block BB's frontier.
```

<a id="sym-1915998"></a>

## llvm::DominanceFrontierBase::addToFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 88 · prototype

```
void llvm::DominanceFrontierBase::addToFrontier(iterator I,BlockT * Node)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916031)

<a id="sym-1915999"></a>

## llvm::DominanceFrontierBase::removeFromFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 90 · prototype

```
void llvm::DominanceFrontierBase::removeFromFrontier(iterator I,BlockT * Node)
```

[Разбор связанной реализации](symbols-1917.md#sym-1916032)

<a id="sym-1916000"></a>

## llvm::DominanceFrontierBase::compareDomSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Analysis/DominanceFrontier.h, строка 94 · prototype

```
bool llvm::DominanceFrontierBase::compareDomSet(DomSetType & DS1,const DomSetType & DS2) const
```

[Разбор связанной реализации](symbols-1917.md#sym-1916033)

Комментарий исходника

```
compareDomSet - Return false if two domsets match. Otherwise
return true;
```

