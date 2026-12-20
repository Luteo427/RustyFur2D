# Записи 1931001–1932000

[По модулям](README.md) · [Предыдущий том](symbols-1931.md) · [Следующий том](symbols-1933.md)

<a id="sym-1931001"></a>

## llvm::object::COFFObjectFile::getNumberOfSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 641 · function

```
uint32_t llvm::object::COFFObjectFile::getNumberOfSymbols() const
```

AST · строки 641–647

```
642 Если (COFFHeader)
643   Возвращает COFFHeader->isImportLibrary() ? 0 : COFFHeader->NumberOfSymbols
644 Если (COFFBigObjHeader)
645   Возвращает COFFBigObjHeader->NumberOfSymbols
646 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1931002"></a>

## llvm::object::COFFObjectFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 649 · prototype

```
void llvm::object::COFFObjectFile::moveSymbolNext(DataRefImpl & Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931003"></a>

## llvm::object::COFFObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 650 · prototype

```
ErrorOr<StringRef> llvm::object::COFFObjectFile::getSymbolName(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931004"></a>

## llvm::object::COFFObjectFile::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 651 · prototype

```
ErrorOr<uint64_t> llvm::object::COFFObjectFile::getSymbolAddress(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931005"></a>

## llvm::object::COFFObjectFile::getSymbolValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 652 · prototype

```
uint64_t llvm::object::COFFObjectFile::getSymbolValueImpl(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931006"></a>

## llvm::object::COFFObjectFile::getCommonSymbolSizeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 653 · prototype

```
uint64_t llvm::object::COFFObjectFile::getCommonSymbolSizeImpl(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931007"></a>

## llvm::object::COFFObjectFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 654 · prototype

```
uint32_t llvm::object::COFFObjectFile::getSymbolFlags(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931008"></a>

## llvm::object::COFFObjectFile::getSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 655 · prototype

```
SymbolRef::Type llvm::object::COFFObjectFile::getSymbolType(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931009"></a>

## llvm::object::COFFObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 656 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSymbolSection(DataRefImpl Symb,section_iterator & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931010"></a>

## llvm::object::COFFObjectFile::moveSectionNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 658 · prototype

```
void llvm::object::COFFObjectFile::moveSectionNext(DataRefImpl & Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931011"></a>

## llvm::object::COFFObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 659 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSectionName(DataRefImpl Sec,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931012"></a>

## llvm::object::COFFObjectFile::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 661 · prototype

```
uint64_t llvm::object::COFFObjectFile::getSectionAddress(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931013"></a>

## llvm::object::COFFObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 662 · prototype

```
uint64_t llvm::object::COFFObjectFile::getSectionSize(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931014"></a>

## llvm::object::COFFObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 663 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSectionContents(DataRefImpl Sec,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931015"></a>

## llvm::object::COFFObjectFile::getSectionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 665 · prototype

```
uint64_t llvm::object::COFFObjectFile::getSectionAlignment(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931016"></a>

## llvm::object::COFFObjectFile::isSectionText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 666 · prototype

```
bool llvm::object::COFFObjectFile::isSectionText(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931017"></a>

## llvm::object::COFFObjectFile::isSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 667 · prototype

```
bool llvm::object::COFFObjectFile::isSectionData(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931018"></a>

## llvm::object::COFFObjectFile::isSectionBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 668 · prototype

```
bool llvm::object::COFFObjectFile::isSectionBSS(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931019"></a>

## llvm::object::COFFObjectFile::isSectionVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 669 · prototype

```
bool llvm::object::COFFObjectFile::isSectionVirtual(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931020"></a>

## llvm::object::COFFObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 670 · prototype

```
relocation_iterator llvm::object::COFFObjectFile::section_rel_begin(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931021"></a>

## llvm::object::COFFObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 671 · prototype

```
relocation_iterator llvm::object::COFFObjectFile::section_rel_end(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931022"></a>

## llvm::object::COFFObjectFile::moveRelocationNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 673 · prototype

```
void llvm::object::COFFObjectFile::moveRelocationNext(DataRefImpl & Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931023"></a>

## llvm::object::COFFObjectFile::getRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 674 · prototype

```
uint64_t llvm::object::COFFObjectFile::getRelocationOffset(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931024"></a>

## llvm::object::COFFObjectFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 675 · prototype

```
symbol_iterator llvm::object::COFFObjectFile::getRelocationSymbol(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931025"></a>

## llvm::object::COFFObjectFile::getRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 676 · prototype

```
uint64_t llvm::object::COFFObjectFile::getRelocationType(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931026"></a>

## llvm::object::COFFObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 677 · prototype

```
void llvm::object::COFFObjectFile::getRelocationTypeName(DataRefImpl Rel,SmallVectorImpl<char> & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931027"></a>

## llvm::object::COFFObjectFile::COFFObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 681 · prototype

```
llvm::object::COFFObjectFile::COFFObjectFile(MemoryBufferRef Object,std::error_code & EC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931028"></a>

## llvm::object::COFFObjectFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 682 · prototype

```
basic_symbol_iterator llvm::object::COFFObjectFile::symbol_begin_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931029"></a>

## llvm::object::COFFObjectFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 683 · prototype

```
basic_symbol_iterator llvm::object::COFFObjectFile::symbol_end_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931030"></a>

## llvm::object::COFFObjectFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 684 · prototype

```
section_iterator llvm::object::COFFObjectFile::section_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931031"></a>

## llvm::object::COFFObjectFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 685 · prototype

```
section_iterator llvm::object::COFFObjectFile::section_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931032"></a>

## llvm::object::COFFObjectFile::getCOFFSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 687 · prototype

```
const coff_section * llvm::object::COFFObjectFile::getCOFFSection(const SectionRef & Section) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931033"></a>

## llvm::object::COFFObjectFile::getCOFFSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 688 · prototype

```
COFFSymbolRef llvm::object::COFFObjectFile::getCOFFSymbol(const DataRefImpl & Ref) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931034"></a>

## llvm::object::COFFObjectFile::getCOFFSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 689 · prototype

```
COFFSymbolRef llvm::object::COFFObjectFile::getCOFFSymbol(const SymbolRef & Symbol) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931035"></a>

## llvm::object::COFFObjectFile::getCOFFRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 690 · prototype

```
const coff_relocation * llvm::object::COFFObjectFile::getCOFFRelocation(const RelocationRef & Reloc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931036"></a>

## llvm::object::COFFObjectFile::getSectionID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 691 · prototype

```
unsigned llvm::object::COFFObjectFile::getSectionID(SectionRef Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931037"></a>

## llvm::object::COFFObjectFile::getSymbolSectionID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 692 · prototype

```
unsigned llvm::object::COFFObjectFile::getSymbolSectionID(SymbolRef Sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931038"></a>

## llvm::object::COFFObjectFile::getBytesInAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 694 · prototype

```
uint8_t llvm::object::COFFObjectFile::getBytesInAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931039"></a>

## llvm::object::COFFObjectFile::getFileFormatName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 695 · prototype

```
StringRef llvm::object::COFFObjectFile::getFileFormatName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931040"></a>

## llvm::object::COFFObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 696 · prototype

```
unsigned llvm::object::COFFObjectFile::getArch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931041"></a>

## llvm::object::COFFObjectFile::import_directory_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 698 · prototype

```
import_directory_iterator llvm::object::COFFObjectFile::import_directory_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931042"></a>

## llvm::object::COFFObjectFile::import_directory_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 699 · prototype

```
import_directory_iterator llvm::object::COFFObjectFile::import_directory_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931043"></a>

## llvm::object::COFFObjectFile::delay_import_directory_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 700 · prototype

```
delay_import_directory_iterator llvm::object::COFFObjectFile::delay_import_directory_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931044"></a>

## llvm::object::COFFObjectFile::delay_import_directory_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 701 · prototype

```
delay_import_directory_iterator llvm::object::COFFObjectFile::delay_import_directory_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931045"></a>

## llvm::object::COFFObjectFile::export_directory_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 702 · prototype

```
export_directory_iterator llvm::object::COFFObjectFile::export_directory_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931046"></a>

## llvm::object::COFFObjectFile::export_directory_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 703 · prototype

```
export_directory_iterator llvm::object::COFFObjectFile::export_directory_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931047"></a>

## llvm::object::COFFObjectFile::base_reloc_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 704 · prototype

```
base_reloc_iterator llvm::object::COFFObjectFile::base_reloc_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931048"></a>

## llvm::object::COFFObjectFile::base_reloc_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 705 · prototype

```
base_reloc_iterator llvm::object::COFFObjectFile::base_reloc_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931049"></a>

## llvm::object::COFFObjectFile::import_directories

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 707 · prototype

```
iterator_range<import_directory_iterator> llvm::object::COFFObjectFile::import_directories() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931050"></a>

## llvm::object::COFFObjectFile::delay_import_directories

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 709 · prototype

```
iterator_range<delay_import_directory_iterator> llvm::object::COFFObjectFile::delay_import_directories() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931051"></a>

## llvm::object::COFFObjectFile::export_directories

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 710 · prototype

```
iterator_range<export_directory_iterator> llvm::object::COFFObjectFile::export_directories() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931052"></a>

## llvm::object::COFFObjectFile::base_relocs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 711 · prototype

```
iterator_range<base_reloc_iterator> llvm::object::COFFObjectFile::base_relocs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931053"></a>

## llvm::object::COFFObjectFile::getDOSHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 713 · function

```
const dos_header * llvm::object::COFFObjectFile::getDOSHeader() const
```

AST · строки 713–717

```
714 Если (!PE32Header && !PE32PlusHeader)
715   Возвращает nullptr
716 Возвращает reinterpret_cast<const dos_header *>(base())
```

<a id="sym-1931054"></a>

## llvm::object::COFFObjectFile::getPE32Header

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 718 · prototype

```
std::error_code llvm::object::COFFObjectFile::getPE32Header(const pe32_header * & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931055"></a>

## llvm::object::COFFObjectFile::getPE32PlusHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 719 · prototype

```
std::error_code llvm::object::COFFObjectFile::getPE32PlusHeader(const pe32plus_header * & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931056"></a>

## llvm::object::COFFObjectFile::getDataDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 720 · prototype

```
std::error_code llvm::object::COFFObjectFile::getDataDirectory(uint32_t index,const data_directory * & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931057"></a>

## llvm::object::COFFObjectFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 722 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSection(int32_t index,const coff_section * & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931058"></a>

## llvm::object::COFFObjectFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 724 · function

```
std::error_code llvm::object::COFFObjectFile::getSymbol(uint32_t Index,const coff_symbol_type * & Res) const
```

AST · строки 724–731

```
726 Если (Index >= getNumberOfSymbols())
727   Возвращает object_error::parse_failed
729 Записывает в Res значение reinterpret_cast<coff_symbol_type *>(getSymbolTable()) + Index
730 Возвращает std::error_code()
```

<a id="sym-1931059"></a>

## llvm::object::COFFObjectFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 732 · function

```
ErrorOr<COFFSymbolRef> llvm::object::COFFObjectFile::getSymbol(uint32_t index) const
```

AST · строки 732–746

```
733 Если (SymbolTable16)
734   Объявляет — const coff_symbol16 *Symb = nullptr;
735   Если (std::error_code EC = getSymbol(index, Symb))
736     Возвращает EC
737   Возвращает COFFSymbolRef(Symb)
739 Если (SymbolTable32)
740   Объявляет — const coff_symbol32 *Symb = nullptr;
741   Если (std::error_code EC = getSymbol(index, Symb))
742     Возвращает EC
743   Возвращает COFFSymbolRef(Symb)
745 Возвращает object_error::parse_failed
```

<a id="sym-1931060"></a>

## llvm::object::COFFObjectFile::getAuxSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 748 · function

```
std::error_code llvm::object::COFFObjectFile::getAuxSymbol(uint32_t index,const T * & Res) const
```

AST · строки 748–754

```
749 Объявляет — ErrorOr<COFFSymbolRef> s = getSymbol(index);
750 Если (std::error_code EC = s.getError())
751   Возвращает EC
752 Записывает в Res значение reinterpret_cast<const T *>(s->getRawPtr())
753 Возвращает std::error_code()
```

<a id="sym-1931061"></a>

## llvm::object::COFFObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 755 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSymbolName(COFFSymbolRef Symbol,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931062"></a>

## llvm::object::COFFObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 756 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSymbolName(const coff_symbol_generic * Symbol,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931063"></a>

## llvm::object::COFFObjectFile::getSymbolAuxData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 759 · prototype

```
ArrayRef<uint8_t> llvm::object::COFFObjectFile::getSymbolAuxData(COFFSymbolRef Symbol) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931064"></a>

## llvm::object::COFFObjectFile::getSymbolTableEntrySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 761 · function

```
size_t llvm::object::COFFObjectFile::getSymbolTableEntrySize() const
```

AST · строки 761–767

```
762 Если (COFFHeader)
763   Возвращает sizeof(coff_symbol16)
764 Если (COFFBigObjHeader)
765   Возвращает sizeof(coff_symbol32)
766 Вызывает llvm_unreachable("null symbol table pointer!")
```

<a id="sym-1931065"></a>

## llvm::object::COFFObjectFile::getRelocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 770 · prototype

```
iterator_range<const coff_relocation * > llvm::object::COFFObjectFile::getRelocations(const coff_section * Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931066"></a>

## llvm::object::COFFObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 772 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSectionName(const coff_section * Sec,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931067"></a>

## llvm::object::COFFObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 773 · prototype

```
uint64_t llvm::object::COFFObjectFile::getSectionSize(const coff_section * Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931068"></a>

## llvm::object::COFFObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 774 · prototype

```
std::error_code llvm::object::COFFObjectFile::getSectionContents(const coff_section * Sec,ArrayRef<uint8_t> & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931069"></a>

## llvm::object::COFFObjectFile::getVaPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 777 · prototype

```
std::error_code llvm::object::COFFObjectFile::getVaPtr(uint64_t VA,uintptr_t & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931070"></a>

## llvm::object::COFFObjectFile::getRvaPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 778 · prototype

```
std::error_code llvm::object::COFFObjectFile::getRvaPtr(uint32_t Rva,uintptr_t & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931071"></a>

## llvm::object::COFFObjectFile::getHintName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 779 · prototype

```
std::error_code llvm::object::COFFObjectFile::getHintName(uint32_t Rva,uint16_t & Hint,StringRef & Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931072"></a>

## llvm::object::COFFObjectFile::isRelocatableObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 782 · prototype

```
bool llvm::object::COFFObjectFile::isRelocatableObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931073"></a>

## llvm::object::COFFObjectFile::is64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 783 · function

```
bool llvm::object::COFFObjectFile::is64() const
```

AST · строки 783–783

```
783 Возвращает PE32PlusHeader
```

<a id="sym-1931074"></a>

## llvm::object::COFFObjectFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 785 · function

```
bool llvm::object::COFFObjectFile::classof(const Binary * v)
```

Возвращает результат v->isCOFF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–785

```
785 Возвращает v->isCOFF()
```

<a id="sym-1931075"></a>

## llvm::object::ImportDirectoryEntryRef::ImportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 791 · function

```
llvm::object::ImportDirectoryEntryRef::ImportDirectoryEntryRef()
```

AST · строки 791–791

```
791 Инициализирует — : OwningObject(nullptr)
791 Пустое тело функции.
```

<a id="sym-1931076"></a>

## llvm::object::ImportDirectoryEntryRef::ImportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 792 · function

```
llvm::object::ImportDirectoryEntryRef::ImportDirectoryEntryRef(const import_directory_table_entry * Table,uint32_t I,const COFFObjectFile * Owner)
```

AST · строки 792–794

```
794 Инициализирует — : ImportTable(Table), Index(I), OwningObject(Owner)
794 Пустое тело функции.
```

<a id="sym-1931077"></a>

## llvm::object::ImportDirectoryEntryRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 796 · prototype

```
bool llvm::object::ImportDirectoryEntryRef::operator ==(const ImportDirectoryEntryRef & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931078"></a>

## llvm::object::ImportDirectoryEntryRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 797 · prototype

```
void llvm::object::ImportDirectoryEntryRef::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931079"></a>

## llvm::object::ImportDirectoryEntryRef::imported_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 799 · prototype

```
imported_symbol_iterator llvm::object::ImportDirectoryEntryRef::imported_symbol_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931080"></a>

## llvm::object::ImportDirectoryEntryRef::imported_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 800 · prototype

```
imported_symbol_iterator llvm::object::ImportDirectoryEntryRef::imported_symbol_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931081"></a>

## llvm::object::ImportDirectoryEntryRef::imported_symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 801 · prototype

```
iterator_range<imported_symbol_iterator> llvm::object::ImportDirectoryEntryRef::imported_symbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931082"></a>

## llvm::object::ImportDirectoryEntryRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 803 · prototype

```
std::error_code llvm::object::ImportDirectoryEntryRef::getName(StringRef & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931083"></a>

## llvm::object::ImportDirectoryEntryRef::getImportLookupTableRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 804 · prototype

```
std::error_code llvm::object::ImportDirectoryEntryRef::getImportLookupTableRVA(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931084"></a>

## llvm::object::ImportDirectoryEntryRef::getImportAddressTableRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 805 · prototype

```
std::error_code llvm::object::ImportDirectoryEntryRef::getImportAddressTableRVA(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931085"></a>

## llvm::object::ImportDirectoryEntryRef::getImportTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 808 · prototype

```
std::error_code llvm::object::ImportDirectoryEntryRef::getImportTableEntry(const import_directory_table_entry * & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931086"></a>

## llvm::object::ImportDirectoryEntryRef::getImportLookupEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 811 · prototype

```
std::error_code llvm::object::ImportDirectoryEntryRef::getImportLookupEntry(const import_lookup_table_entry32 * & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931087"></a>

## llvm::object::DelayImportDirectoryEntryRef::DelayImportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 821 · function

```
llvm::object::DelayImportDirectoryEntryRef::DelayImportDirectoryEntryRef()
```

AST · строки 821–821

```
821 Инициализирует — : OwningObject(nullptr)
821 Пустое тело функции.
```

<a id="sym-1931088"></a>

## llvm::object::DelayImportDirectoryEntryRef::DelayImportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 822 · function

```
llvm::object::DelayImportDirectoryEntryRef::DelayImportDirectoryEntryRef(const delay_import_directory_table_entry * T,uint32_t I,const COFFObjectFile * Owner)
```

AST · строки 822–824

```
824 Инициализирует — : Table(T), Index(I), OwningObject(Owner)
824 Пустое тело функции.
```

<a id="sym-1931089"></a>

## llvm::object::DelayImportDirectoryEntryRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 826 · prototype

```
bool llvm::object::DelayImportDirectoryEntryRef::operator ==(const DelayImportDirectoryEntryRef & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931090"></a>

## llvm::object::DelayImportDirectoryEntryRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 827 · prototype

```
void llvm::object::DelayImportDirectoryEntryRef::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931091"></a>

## llvm::object::DelayImportDirectoryEntryRef::imported_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 829 · prototype

```
imported_symbol_iterator llvm::object::DelayImportDirectoryEntryRef::imported_symbol_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931092"></a>

## llvm::object::DelayImportDirectoryEntryRef::imported_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 830 · prototype

```
imported_symbol_iterator llvm::object::DelayImportDirectoryEntryRef::imported_symbol_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931093"></a>

## llvm::object::DelayImportDirectoryEntryRef::imported_symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 831 · prototype

```
iterator_range<imported_symbol_iterator> llvm::object::DelayImportDirectoryEntryRef::imported_symbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931094"></a>

## llvm::object::DelayImportDirectoryEntryRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 833 · prototype

```
std::error_code llvm::object::DelayImportDirectoryEntryRef::getName(StringRef & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931095"></a>

## llvm::object::DelayImportDirectoryEntryRef::getDelayImportTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 834 · prototype

```
std::error_code llvm::object::DelayImportDirectoryEntryRef::getDelayImportTable(const delay_import_directory_table_entry * & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931096"></a>

## llvm::object::DelayImportDirectoryEntryRef::getImportAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 836 · prototype

```
std::error_code llvm::object::DelayImportDirectoryEntryRef::getImportAddress(int AddrIndex,uint64_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931097"></a>

## llvm::object::ExportDirectoryEntryRef::ExportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 847 · function

```
llvm::object::ExportDirectoryEntryRef::ExportDirectoryEntryRef()
```

AST · строки 847–847

```
847 Инициализирует — : OwningObject(nullptr)
847 Пустое тело функции.
```

<a id="sym-1931098"></a>

## llvm::object::ExportDirectoryEntryRef::ExportDirectoryEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 848 · function

```
llvm::object::ExportDirectoryEntryRef::ExportDirectoryEntryRef(const export_directory_table_entry * Table,uint32_t I,const COFFObjectFile * Owner)
```

AST · строки 848–850

```
850 Инициализирует — : ExportTable(Table), Index(I), OwningObject(Owner)
850 Пустое тело функции.
```

<a id="sym-1931099"></a>

## llvm::object::ExportDirectoryEntryRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 852 · prototype

```
bool llvm::object::ExportDirectoryEntryRef::operator ==(const ExportDirectoryEntryRef & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931100"></a>

## llvm::object::ExportDirectoryEntryRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 853 · prototype

```
void llvm::object::ExportDirectoryEntryRef::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931101"></a>

## llvm::object::ExportDirectoryEntryRef::getDllName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 855 · prototype

```
std::error_code llvm::object::ExportDirectoryEntryRef::getDllName(StringRef & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931102"></a>

## llvm::object::ExportDirectoryEntryRef::getOrdinalBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 856 · prototype

```
std::error_code llvm::object::ExportDirectoryEntryRef::getOrdinalBase(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931103"></a>

## llvm::object::ExportDirectoryEntryRef::getOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 857 · prototype

```
std::error_code llvm::object::ExportDirectoryEntryRef::getOrdinal(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931104"></a>

## llvm::object::ExportDirectoryEntryRef::getExportRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 858 · prototype

```
std::error_code llvm::object::ExportDirectoryEntryRef::getExportRVA(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931105"></a>

## llvm::object::ExportDirectoryEntryRef::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 859 · prototype

```
std::error_code llvm::object::ExportDirectoryEntryRef::getSymbolName(StringRef & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931106"></a>

## llvm::object::ImportedSymbolRef::ImportedSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 869 · function

```
llvm::object::ImportedSymbolRef::ImportedSymbolRef()
```

AST · строки 869–869

```
869 Инициализирует — : OwningObject(nullptr)
869 Пустое тело функции.
```

<a id="sym-1931107"></a>

## llvm::object::ImportedSymbolRef::ImportedSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 870 · function

```
llvm::object::ImportedSymbolRef::ImportedSymbolRef(const import_lookup_table_entry32 * Entry,uint32_t I,const COFFObjectFile * Owner)
```

AST · строки 870–872

```
872 Инициализирует — : Entry32(Entry), Entry64(nullptr), Index(I), OwningObject(Owner)
872 Пустое тело функции.
```

<a id="sym-1931108"></a>

## llvm::object::ImportedSymbolRef::ImportedSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 873 · function

```
llvm::object::ImportedSymbolRef::ImportedSymbolRef(const import_lookup_table_entry64 * Entry,uint32_t I,const COFFObjectFile * Owner)
```

AST · строки 873–875

```
875 Инициализирует — : Entry32(nullptr), Entry64(Entry), Index(I), OwningObject(Owner)
875 Пустое тело функции.
```

<a id="sym-1931109"></a>

## llvm::object::ImportedSymbolRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 877 · prototype

```
bool llvm::object::ImportedSymbolRef::operator ==(const ImportedSymbolRef & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931110"></a>

## llvm::object::ImportedSymbolRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 878 · prototype

```
void llvm::object::ImportedSymbolRef::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931111"></a>

## llvm::object::ImportedSymbolRef::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 880 · prototype

```
std::error_code llvm::object::ImportedSymbolRef::getSymbolName(StringRef & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931112"></a>

## llvm::object::ImportedSymbolRef::getOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 881 · prototype

```
std::error_code llvm::object::ImportedSymbolRef::getOrdinal(uint16_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931113"></a>

## llvm::object::BaseRelocRef::BaseRelocRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 892 · function

```
llvm::object::BaseRelocRef::BaseRelocRef()
```

AST · строки 892–892

```
892 Инициализирует — : OwningObject(nullptr)
892 Пустое тело функции.
```

<a id="sym-1931114"></a>

## llvm::object::BaseRelocRef::BaseRelocRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 893 · function

```
llvm::object::BaseRelocRef::BaseRelocRef(const coff_base_reloc_block_header * Header,const COFFObjectFile * Owner)
```

AST · строки 893–895

```
895 Инициализирует — : Header(Header), Index(0), OwningObject(Owner)
895 Пустое тело функции.
```

<a id="sym-1931115"></a>

## llvm::object::BaseRelocRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 897 · prototype

```
bool llvm::object::BaseRelocRef::operator ==(const BaseRelocRef & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931116"></a>

## llvm::object::BaseRelocRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 898 · prototype

```
void llvm::object::BaseRelocRef::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931117"></a>

## llvm::object::BaseRelocRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 900 · prototype

```
std::error_code llvm::object::BaseRelocRef::getType(uint8_t & Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931118"></a>

## llvm::object::BaseRelocRef::getRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 901 · prototype

```
std::error_code llvm::object::BaseRelocRef::getRVA(uint32_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931119"></a>

## llvm::COFF::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 24 · function

```
Characteristics llvm::COFF::operator |(Characteristics a,Characteristics b)
```

AST · строки 24–27

```
25 Объявляет — uint32_t Ret = static_cast<uint32_t>(a) | static_cast<uint32_t>(b);
26 Возвращает static_cast<Characteristics>(Ret)
```

<a id="sym-1931120"></a>

## llvm::COFF::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 29 · function

```
SectionCharacteristics llvm::COFF::operator |(SectionCharacteristics a,SectionCharacteristics b)
```

AST · строки 29–33

```
31 Объявляет — uint32_t Ret = static_cast<uint32_t>(a) | static_cast<uint32_t>(b);
32 Возвращает static_cast<SectionCharacteristics>(Ret)
```

<a id="sym-1931121"></a>

## llvm::COFF::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 35 · function

```
DLLCharacteristics llvm::COFF::operator |(DLLCharacteristics a,DLLCharacteristics b)
```

AST · строки 35–39

```
37 Объявляет — uint16_t Ret = static_cast<uint16_t>(a) | static_cast<uint16_t>(b);
38 Возвращает static_cast<DLLCharacteristics>(Ret)
```

<a id="sym-1931122"></a>

## llvm::COFFYAML::Section::Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 61 · prototype

```
llvm::COFFYAML::Section::Section()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931123"></a>

## llvm::COFFYAML::Symbol::Symbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 75 · prototype

```
llvm::COFFYAML::Symbol::Symbol()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931124"></a>

## llvm::COFFYAML::Object::Object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 88 · prototype

```
llvm::COFFYAML::Object::Object()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931125"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 102 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFFYAML::WeakExternalCharacteristics & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931126"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 107 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFFYAML::AuxSymbolType & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931127"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 112 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFFYAML::COMDATType & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931128"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 117 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::MachineTypes & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931129"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 122 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::SymbolBaseType & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931130"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 127 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::SymbolStorageClass & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931131"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 132 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::SymbolComplexType & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931132"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 137 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::RelocationTypeI386 & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931133"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 142 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::RelocationTypeAMD64 & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931134"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 147 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,COFF::WindowsSubsystem & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931135"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 152 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,COFF::Characteristics & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931136"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 157 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,COFF::SectionCharacteristics & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931137"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 162 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,COFF::DLLCharacteristics & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931138"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 167 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFFYAML::Relocation & Rel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931139"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 172 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFFYAML::PEHeader & PH)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931140"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 177 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::DataDirectory & DD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931141"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 182 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::header & H)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931142"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 186 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::AuxiliaryFunctionDefinition & AFD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931143"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 190 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::AuxiliarybfAndefSymbol & AAS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931144"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 194 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::AuxiliaryWeakExternal & AWE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931145"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 198 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::AuxiliarySectionDefinition & ASD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931146"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 202 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFF::AuxiliaryCLRToken & ACT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931147"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 207 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFFYAML::Symbol & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931148"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 212 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFFYAML::Section & Sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931149"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFFYAML.h, строка 217 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,COFFYAML::Object & Obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931150"></a>

## llvm::object::getELFRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 40 · prototype

```
StringRef llvm::object::getELFRelocationTypeName(uint32_t Machine,uint32_t Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931151"></a>

## llvm::object::getElfArchType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 44 · function

```
std::pair<unsigned char,unsigned char> llvm::object::getElfArchType(StringRef Object)
```

AST · строки 44–50

```
45 Если (Object.size() < ELF::EI_NIDENT)
46   Возвращает std::make_pair((uint8_t)ELF::ELFCLASSNONE, (uint8_t)ELF::ELFDATANONE)
48 Возвращает std::make_pair((uint8_t)Object[ELF::EI_CLASS], (uint8_t)Object[ELF::EI_DATA])
```

<a id="sym-1931152"></a>

## llvm::object::ELFFile::ELFEntityIterator::ELFEntityIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 70 · function

```
llvm::object::ELFFile::ELFEntityIterator::ELFEntityIterator()
```

AST · строки 70–70

```
70 Инициализирует — : EntitySize(0), Current(nullptr)
70 Пустое тело функции.
```

<a id="sym-1931153"></a>

## llvm::object::ELFFile::ELFEntityIterator::ELFEntityIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 71 · function

```
llvm::object::ELFFile::ELFEntityIterator::ELFEntityIterator(uintX_t EntSize,const char * Start)
```

AST · строки 71–72

```
72 Инициализирует — : EntitySize(EntSize), Current(Start)
72 Пустое тело функции.
```

<a id="sym-1931154"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 74 · function

```
reference llvm::object::ELFFile::ELFEntityIterator::operator *()
```

AST · строки 74–77

```
75 Вызывает assert(Current && "Attempted to dereference an invalid iterator!")
76 Возвращает *reinterpret_cast<pointer>(Current)
```

<a id="sym-1931155"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 79 · function

```
pointer llvm::object::ELFFile::ELFEntityIterator::operator ->()
```

AST · строки 79–82

```
80 Вызывает assert(Current && "Attempted to dereference an invalid iterator!")
81 Возвращает reinterpret_cast<pointer>(Current)
```

<a id="sym-1931156"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 84 · function

```
bool llvm::object::ELFFile::ELFEntityIterator::operator ==(const ELFEntityIterator & Other)
```

Результат определяет оператор == для левого операнда Current и правого операнда Other.Current.

AST · строки 84–86

```
85 Возвращает Current == Other.Current
```

<a id="sym-1931157"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 88 · function

```
bool llvm::object::ELFFile::ELFEntityIterator::operator !=(const ELFEntityIterator & Other)
```

AST · строки 88–90

```
89 Возвращает !(*this == Other)
```

<a id="sym-1931158"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 92 · function

```
ELFEntityIterator & llvm::object::ELFFile::ELFEntityIterator::operator ++()
```

Границы Ctags · строки 92–96

```
93 Вызывает assert(Current && "Attempted to increment an invalid iterator!")
94 Обновляет Current операцией += с EntitySize
95 Возвращает *this
```

<a id="sym-1931159"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 98 · function

```
ELFEntityIterator & llvm::object::ELFFile::ELFEntityIterator::operator +(difference_type n)
```

Границы Ctags · строки 98–102

```
99 Вызывает assert(Current && "Attempted to increment an invalid iterator!")
100 Обновляет Current операцией += с (n * EntitySize)
101 Возвращает *this
```

<a id="sym-1931160"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 104 · function

```
ELFEntityIterator & llvm::object::ELFFile::ELFEntityIterator::operator -(difference_type n)
```

Границы Ctags · строки 104–108

```
105 Вызывает assert(Current && "Attempted to subtract an invalid iterator!")
106 Обновляет Current операцией -= с (n * EntitySize)
107 Возвращает *this
```

<a id="sym-1931161"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 110 · function

```
ELFEntityIterator llvm::object::ELFFile::ELFEntityIterator::operator ++(int)
```

AST · строки 110–114

```
111 Объявляет — ELFEntityIterator Tmp = *this;
112 Операция — ++*this
113 Возвращает Tmp
```

<a id="sym-1931162"></a>

## llvm::object::ELFFile::ELFEntityIterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 116 · function

```
difference_type llvm::object::ELFFile::ELFEntityIterator::operator -(const ELFEntityIterator & Other) const
```

AST · строки 116–120

```
117 Вызывает assert(EntitySize == Other.EntitySize && "Subtracting iterators of different EntitySize!")
119 Возвращает (Current - Other.Current) / EntitySize
```

<a id="sym-1931163"></a>

## llvm::object::ELFFile::ELFEntityIterator::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 122 · function

```
const char * llvm::object::ELFFile::ELFEntityIterator::get() const
```

AST · строки 122–122

```
122 Возвращает Current
```

<a id="sym-1931164"></a>

## llvm::object::ELFFile::ELFEntityIterator::getEntSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 124 · function

```
uintX_t llvm::object::ELFFile::ELFEntityIterator::getEntSize() const
```

AST · строки 124–124

```
124 Возвращает EntitySize
```

<a id="sym-1931165"></a>

## llvm::object::ELFFile::ArchivePointerTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 155 · function

```
const void * llvm::object::ELFFile::ArchivePointerTypeTraits::getAsVoidPointer(T * P)
```

AST · строки 155–155

```
155 Возвращает P
```

<a id="sym-1931166"></a>

## llvm::object::ELFFile::ArchivePointerTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 156 · function

```
T * llvm::object::ELFFile::ArchivePointerTypeTraits::getFromVoidPointer(const void * P)
```

AST · строки 156–158

```
157 Возвращает static_cast<T *>(P)
```

<a id="sym-1931167"></a>

## llvm::object::ELFFile::base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 170 · function

```
const uint8_t * llvm::object::ELFFile::base() const
```

AST · строки 170–172

```
171 Возвращает reinterpret_cast<const uint8_t *>(Buf.data())
```

<a id="sym-1931168"></a>

## llvm::object::ELFFile::DynRegionInfo::DynRegionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 191 · function

```
llvm::object::ELFFile::DynRegionInfo::DynRegionInfo()
```

AST · строки 191–191

```
191 Инициализирует — : Addr(nullptr), Size(0), EntSize(0)
191 Пустое тело функции.
```

<a id="sym-1931169"></a>

## llvm::object::ELFFile::VersionMapEntry::VersionMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 215 · function

```
llvm::object::ELFFile::VersionMapEntry::VersionMapEntry()
```

AST · строки 215–215

```
215 Инициализирует — : PointerIntPair<const void*, 1>(nullptr, 0)
215 Пустое тело функции.
```

<a id="sym-1931170"></a>

## llvm::object::ELFFile::VersionMapEntry::VersionMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 216 · function

```
llvm::object::ELFFile::VersionMapEntry::VersionMapEntry(const Elf_Verdef * verdef)
```

AST · строки 216–217

```
217 Инициализирует — : PointerIntPair<const void*, 1>(verdef, 0)
217 Пустое тело функции.
```

<a id="sym-1931171"></a>

## llvm::object::ELFFile::VersionMapEntry::VersionMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 218 · function

```
llvm::object::ELFFile::VersionMapEntry::VersionMapEntry(const Elf_Vernaux * vernaux)
```

AST · строки 218–219

```
219 Инициализирует — : PointerIntPair<const void*, 1>(vernaux, 1)
219 Пустое тело функции.
```

<a id="sym-1931172"></a>

## llvm::object::ELFFile::VersionMapEntry::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 220 · function

```
bool llvm::object::ELFFile::VersionMapEntry::isNull() const
```

AST · строки 220–220

```
220 Возвращает getPointer() == nullptr
```

<a id="sym-1931173"></a>

## llvm::object::ELFFile::VersionMapEntry::isVerdef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 221 · function

```
bool llvm::object::ELFFile::VersionMapEntry::isVerdef() const
```

AST · строки 221–221

```
221 Возвращает !isNull() && getInt() == 0
```

<a id="sym-1931174"></a>

## llvm::object::ELFFile::VersionMapEntry::isVernaux

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 222 · function

```
bool llvm::object::ELFFile::VersionMapEntry::isVernaux() const
```

AST · строки 222–222

```
222 Возвращает !isNull() && getInt() == 1
```

<a id="sym-1931175"></a>

## llvm::object::ELFFile::VersionMapEntry::getVerdef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 223 · function

```
const Elf_Verdef * llvm::object::ELFFile::VersionMapEntry::getVerdef() const
```

AST · строки 223–225

```
224 Возвращает isVerdef() ? (const Elf_Verdef*)getPointer() : nullptr
```

<a id="sym-1931176"></a>

## llvm::object::ELFFile::VersionMapEntry::getVernaux

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 226 · function

```
const Elf_Vernaux * llvm::object::ELFFile::VersionMapEntry::getVernaux() const
```

AST · строки 226–228

```
227 Возвращает isVernaux() ? (const Elf_Vernaux*)getPointer() : nullptr
```

<a id="sym-1931177"></a>

## llvm::object::ELFFile::LoadVersionDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 231 · prototype

```
void llvm::object::ELFFile::LoadVersionDefs(const Elf_Shdr * sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931229)

<a id="sym-1931178"></a>

## llvm::object::ELFFile::LoadVersionNeeds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 232 · prototype

```
void llvm::object::ELFFile::LoadVersionNeeds(const Elf_Shdr * ec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931230)

<a id="sym-1931179"></a>

## llvm::object::ELFFile::LoadVersionMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 233 · prototype

```
void llvm::object::ELFFile::LoadVersionMap() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931231)

<a id="sym-1931180"></a>

## llvm::object::ELFFile::scanDynamicTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 235 · prototype

```
void llvm::object::ELFFile::scanDynamicTable()
```

[Разбор связанной реализации](symbols-1932.md#sym-1931242)

<a id="sym-1931181"></a>

## llvm::object::ELFFile::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 239 · prototype

```
const T * llvm::object::ELFFile::getEntry(uint32_t Section,uint32_t Entry) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931251)

<a id="sym-1931182"></a>

## llvm::object::ELFFile::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 241 · prototype

```
const T * llvm::object::ELFFile::getEntry(const Elf_Shdr * Section,uint32_t Entry) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931252)

<a id="sym-1931183"></a>

## llvm::object::ELFFile::getDotSymtabSec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 243 · function

```
const Elf_Shdr * llvm::object::ELFFile::getDotSymtabSec() const
```

AST · строки 243–243

```
243 Возвращает dot_symtab_sec
```

<a id="sym-1931184"></a>

## llvm::object::ELFFile::getDotDynSymSec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 244 · function

```
const Elf_Shdr * llvm::object::ELFFile::getDotDynSymSec() const
```

AST · строки 244–244

```
244 Возвращает DotDynSymSec
```

<a id="sym-1931185"></a>

## llvm::object::ELFFile::getHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 245 · function

```
const Elf_Hash * llvm::object::ELFFile::getHashTable() const
```

AST · строки 245–245

```
245 Возвращает HashTable
```

<a id="sym-1931186"></a>

## llvm::object::ELFFile::getStringTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 247 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getStringTable(const Elf_Shdr * Section) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931254)

<a id="sym-1931187"></a>

## llvm::object::ELFFile::getDynamicString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 248 · prototype

```
const char * llvm::object::ELFFile::getDynamicString(uintX_t Offset) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931255)

<a id="sym-1931188"></a>

## llvm::object::ELFFile::getSymbolVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 249 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getSymbolVersion(const Elf_Shdr * section,const Elf_Sym * Symb,bool & IsDefault) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931260)

<a id="sym-1931189"></a>

## llvm::object::ELFFile::VerifyStrTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 252 · prototype

```
void llvm::object::ELFFile::VerifyStrTab(const Elf_Shdr * sh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931190"></a>

## llvm::object::ELFFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 254 · prototype

```
StringRef llvm::object::ELFFile::getRelocationTypeName(uint32_t Type) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931236)

<a id="sym-1931191"></a>

## llvm::object::ELFFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 255 · prototype

```
void llvm::object::ELFFile::getRelocationTypeName(uint32_t Type,SmallVectorImpl<char> & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931237)

<a id="sym-1931192"></a>

## llvm::object::ELFFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 261 · prototype

```
std::pair<const Elf_Shdr *,const Elf_Sym * > llvm::object::ELFFile::getRelocationSymbol(const Elf_Shdr * RelSec,const RelT * Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931193"></a>

## llvm::object::ELFFile::ELFFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 263 · prototype

```
llvm::object::ELFFile::ELFFile(StringRef Object,std::error_code & EC)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931241)

<a id="sym-1931194"></a>

## llvm::object::ELFFile::isMipsELF64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 265 · function

```
bool llvm::object::ELFFile::isMipsELF64() const
```

AST · строки 265–268

```
266 Возвращает Header->e_machine == ELF::EM_MIPS && Header->getFileClass() == ELF::ELFCLASS64
```

<a id="sym-1931195"></a>

## llvm::object::ELFFile::isMips64EL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 270 · function

```
bool llvm::object::ELFFile::isMips64EL() const
```

AST · строки 270–274

```
271 Возвращает Header->e_machine == ELF::EM_MIPS && Header->getFileClass() == ELF::ELFCLASS64 && Header->getDataEncoding() == ELF::ELFDATA2LSB
```

<a id="sym-1931196"></a>

## llvm::object::ELFFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 276 · prototype

```
const Elf_Shdr * llvm::object::ELFFile::section_begin() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 802](symbols-1932.md#sym-1931245)

<a id="sym-1931197"></a>

## llvm::object::ELFFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 277 · prototype

```
const Elf_Shdr * llvm::object::ELFFile::section_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931198"></a>

## llvm::object::ELFFile::sections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 278 · function

```
Elf_Shdr_Range llvm::object::ELFFile::sections() const
```

AST · строки 278–280

```
279 Возвращает make_range(section_begin(), section_end())
```

<a id="sym-1931199"></a>

## llvm::object::ELFFile::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 282 · prototype

```
const Elf_Sym * llvm::object::ELFFile::symbol_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931200"></a>

## llvm::object::ELFFile::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 283 · prototype

```
const Elf_Sym * llvm::object::ELFFile::symbol_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931201"></a>

## llvm::object::ELFFile::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 284 · function

```
Elf_Sym_Range llvm::object::ELFFile::symbols() const
```

AST · строки 284–286

```
285 Возвращает make_range(symbol_begin(), symbol_end())
```

<a id="sym-1931202"></a>

## llvm::object::ELFFile::dynamic_table_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 288 · prototype

```
Elf_Dyn_Iter llvm::object::ELFFile::dynamic_table_begin() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931248)

<a id="sym-1931203"></a>

## llvm::object::ELFFile::dynamic_table_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 291 · prototype

```
Elf_Dyn_Iter llvm::object::ELFFile::dynamic_table_end(bool NULLEnd=false) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931249)

Комментарий исходника

```
\param NULLEnd use one past the first DT_NULL entry as the end instead of
the section size.
```

<a id="sym-1931204"></a>

## llvm::object::ELFFile::dynamic_table

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 292 · function

```
Elf_Dyn_Range llvm::object::ELFFile::dynamic_table(bool NULLEnd=false) const
```

AST · строки 292–294

```
293 Возвращает make_range(dynamic_table_begin(), dynamic_table_end(NULLEnd))
```

<a id="sym-1931205"></a>

## llvm::object::ELFFile::dynamic_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 296 · function

```
const Elf_Sym * llvm::object::ELFFile::dynamic_symbol_begin() const
```

AST · строки 296–302

```
297 Если (!DotDynSymSec)
298   Возвращает nullptr
299 Если (DotDynSymSec->sh_entsize != sizeof(Elf_Sym))
300   Вызывает report_fatal_error("Invalid symbol size")
301 Возвращает reinterpret_cast<const Elf_Sym *>(base() + DotDynSymSec->sh_offset)
```

<a id="sym-1931206"></a>

## llvm::object::ELFFile::dynamic_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 304 · function

```
const Elf_Sym * llvm::object::ELFFile::dynamic_symbol_end() const
```

AST · строки 304–309

```
305 Если (!DotDynSymSec)
306   Возвращает nullptr
307 Возвращает reinterpret_cast<const Elf_Sym *>(base() + DotDynSymSec->sh_offset + DotDynSymSec->sh_size)
```

<a id="sym-1931207"></a>

## llvm::object::ELFFile::dynamic_symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 311 · function

```
Elf_Sym_Range llvm::object::ELFFile::dynamic_symbols() const
```

AST · строки 311–313

```
312 Возвращает make_range(dynamic_symbol_begin(), dynamic_symbol_end())
```

<a id="sym-1931208"></a>

## llvm::object::ELFFile::dyn_rela_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 315 · function

```
Elf_Rela_Iter llvm::object::ELFFile::dyn_rela_begin() const
```

AST · строки 315–320

```
316 Если (DynRelaRegion.Addr)
317   Возвращает Elf_Rela_Iter(DynRelaRegion.EntSize, (const char *)DynRelaRegion.Addr)
319 Возвращает Elf_Rela_Iter(0, nullptr)
```

<a id="sym-1931209"></a>

## llvm::object::ELFFile::dyn_rela_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 322 · function

```
Elf_Rela_Iter llvm::object::ELFFile::dyn_rela_end() const
```

AST · строки 322–328

```
323 Если (DynRelaRegion.Addr)
324   Возвращает Elf_Rela_Iter( DynRelaRegion.EntSize, (const char *)DynRelaRegion.Addr + DynRelaRegion.Size)
327 Возвращает Elf_Rela_Iter(0, nullptr)
```

<a id="sym-1931210"></a>

## llvm::object::ELFFile::rela_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 330 · function

```
Elf_Rela_Iter llvm::object::ELFFile::rela_begin(const Elf_Shdr * sec) const
```

AST · строки 330–333

```
331 Возвращает Elf_Rela_Iter(sec->sh_entsize, (const char *)(base() + sec->sh_offset))
```

<a id="sym-1931211"></a>

## llvm::object::ELFFile::rela_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 335 · function

```
Elf_Rela_Iter llvm::object::ELFFile::rela_end(const Elf_Shdr * sec) const
```

AST · строки 335–339

```
336 Возвращает Elf_Rela_Iter( sec->sh_entsize, (const char *)(base() + sec->sh_offset + sec->sh_size))
```

<a id="sym-1931212"></a>

## llvm::object::ELFFile::rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 341 · function

```
Elf_Rel_Iter llvm::object::ELFFile::rel_begin(const Elf_Shdr * sec) const
```

AST · строки 341–344

```
342 Возвращает Elf_Rel_Iter(sec->sh_entsize, (const char *)(base() + sec->sh_offset))
```

<a id="sym-1931213"></a>

## llvm::object::ELFFile::rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 346 · function

```
Elf_Rel_Iter llvm::object::ELFFile::rel_end(const Elf_Shdr * sec) const
```

AST · строки 346–349

```
347 Возвращает Elf_Rel_Iter(sec->sh_entsize, (const char *)(base() + sec->sh_offset + sec->sh_size))
```

<a id="sym-1931214"></a>

## llvm::object::ELFFile::program_header_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 354 · function

```
Elf_Phdr_Iter llvm::object::ELFFile::program_header_begin() const
```

AST · строки 354–357

```
355 Возвращает Elf_Phdr_Iter(Header->e_phentsize, (const char*)base() + Header->e_phoff)
```

<a id="sym-1931215"></a>

## llvm::object::ELFFile::program_header_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 359 · function

```
Elf_Phdr_Iter llvm::object::ELFFile::program_header_end() const
```

AST · строки 359–364

```
360 Возвращает Elf_Phdr_Iter(Header->e_phentsize, (const char*)base() + Header->e_phoff + (Header->e_phnum * Header->e_phentsize))
```

<a id="sym-1931216"></a>

## llvm::object::ELFFile::getNumSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 366 · prototype

```
uint64_t llvm::object::ELFFile::getNumSections() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931239)

<a id="sym-1931217"></a>

## llvm::object::ELFFile::getStringTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 367 · prototype

```
uintX_t llvm::object::ELFFile::getStringTableIndex() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931240)

<a id="sym-1931218"></a>

## llvm::object::ELFFile::getExtendedSymbolTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 368 · prototype

```
ELF::Elf64_Word llvm::object::ELFFile::getExtendedSymbolTableIndex(const Elf_Sym * symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931232)

<a id="sym-1931219"></a>

## llvm::object::ELFFile::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 369 · function

```
const Elf_Ehdr * llvm::object::ELFFile::getHeader() const
```

AST · строки 369–369

```
369 Возвращает Header
```

<a id="sym-1931220"></a>

## llvm::object::ELFFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 370 · prototype

```
ErrorOr<const Elf_Shdr * > llvm::object::ELFFile::getSection(const Elf_Sym * symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931221"></a>

## llvm::object::ELFFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 371 · prototype

```
ErrorOr<const Elf_Shdr * > llvm::object::ELFFile::getSection(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931222"></a>

## llvm::object::ELFFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 372 · prototype

```
const Elf_Sym * llvm::object::ELFFile::getSymbol(uint32_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931223"></a>

## llvm::object::ELFFile::getStaticSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 374 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getStaticSymbolName(const Elf_Sym * Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931256)

<a id="sym-1931224"></a>

## llvm::object::ELFFile::getDynamicSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 375 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getDynamicSymbolName(const Elf_Sym * Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931257)

<a id="sym-1931225"></a>

## llvm::object::ELFFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 376 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getSymbolName(const Elf_Sym * Symb,bool IsDynamic) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931258)

<a id="sym-1931226"></a>

## llvm::object::ELFFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 378 · prototype

```
ErrorOr<StringRef> llvm::object::ELFFile::getSectionName(const Elf_Shdr * Section) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931259)

<a id="sym-1931227"></a>

## llvm::object::ELFFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 379 · prototype

```
ErrorOr<ArrayRef<uint8_t>> llvm::object::ELFFile::getSectionContents(const Elf_Shdr * Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931235)

<a id="sym-1931228"></a>

## llvm::object::ELFFile::getLoadName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 380 · prototype

```
StringRef llvm::object::ELFFile::getLoadName() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931250)

<a id="sym-1931229"></a>

## llvm::object::ELFFile::LoadVersionDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 391 · function

```
void llvm::object::ELFFile::LoadVersionDefs(const Elf_Shdr * sec) const
```

AST · строки 391–411

```
392 Объявляет — unsigned vd_size = sec->sh_size;
393 Объявляет — unsigned vd_count = sec->sh_info;
394 Объявляет — const char *sec_start = (const char*)base() + sec->sh_offset;
395 Объявляет — const char *sec_end = sec_start + vd_size;
397 Объявляет — const char *p = sec_start;
398 Цикл — for (unsigned i = 0; i < vd_count; i++)
399   Если (p + sizeof(Elf_Verdef) > sec_end)
400     Вызывает report_fatal_error("Section ended unexpectedly while scanning " "version definitions.")
402   Объявляет — const Elf_Verdef *vd = reinterpret_cast<const Elf_Verdef *>(p);
403   Если (vd->vd_version != ELF::VER_DEF_CURRENT)
404     Вызывает report_fatal_error("Unexpected verdef version")
405   Объявляет — size_t index = vd->vd_ndx & ELF::VERSYM_VERSION;
406   Если (index >= VersionMap.size())
407     Вызывает VersionMap.resize(index + 1)
408   Записывает в VersionMap[index] значение VersionMapEntry(vd)
409   Обновляет p операцией += с vd->vd_next
```

<a id="sym-1931230"></a>

## llvm::object::ELFFile::LoadVersionNeeds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 416 · function

```
void llvm::object::ELFFile::LoadVersionNeeds(const Elf_Shdr * sec) const
```

AST · строки 416–445

```
417 Объявляет — unsigned vn_size = sec->sh_size;
418 Объявляет — unsigned vn_count = sec->sh_info;
419 Объявляет — const char *sec_start = (const char *)base() + sec->sh_offset;
420 Объявляет — const char *sec_end = sec_start + vn_size;
422 Объявляет — const char *p = sec_start;
423 Цикл — for (unsigned i = 0; i < vn_count; i++)
424   Если (p + sizeof(Elf_Verneed) > sec_end)
425     Вызывает report_fatal_error("Section ended unexpectedly while scanning " "version needed records.")
427   Объявляет — const Elf_Verneed *vn = reinterpret_cast<const Elf_Verneed *>(p);
428   Если (vn->vn_version != ELF::VER_NEED_CURRENT)
429     Вызывает report_fatal_error("Unexpected verneed version")
431   Объявляет — const char *paux = p + vn->vn_aux;
432   Цикл — for (unsigned j = 0; j < vn->vn_cnt; j++)
433     Если (paux + sizeof(Elf_Vernaux) > sec_end)
434       Вызывает report_fatal_error("Section ended unexpected while scanning auxiliary " "version needed records.")
436     Объявляет — const Elf_Vernaux *vna = reinterpret_cast<const Elf_Vernaux *>(paux);
437     Объявляет — size_t index = vna->vna_other & ELF::VERSYM_VERSION;
438     Если (index >= VersionMap.size())
439       Вызывает VersionMap.resize(index + 1)
440     Записывает в VersionMap[index] значение VersionMapEntry(vna)
441     Обновляет paux операцией += с vna->vna_next
443   Обновляет p операцией += с vn->vn_next
```

<a id="sym-1931231"></a>

## llvm::object::ELFFile::LoadVersionMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 448 · function

```
void llvm::object::ELFFile::LoadVersionMap() const
```

AST · строки 448–467

```
450 Если (!DotDynSymSec || !dot_gnu_version_sec)
451   Завершает вызов без значения
454 Если (VersionMap.size() > 0)
455   Завершает вызов без значения
459 Вызывает VersionMap.push_back(VersionMapEntry())
460 Вызывает VersionMap.push_back(VersionMapEntry())
462 Если (dot_gnu_version_d_sec)
463   Вызывает LoadVersionDefs(dot_gnu_version_d_sec)
465 Если (dot_gnu_version_r_sec)
466   Вызывает LoadVersionNeeds(dot_gnu_version_r_sec)
```

<a id="sym-1931232"></a>

## llvm::object::ELFFile::getExtendedSymbolTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 471 · function

```
ELF::Elf64_Word llvm::object::ELFFile::getExtendedSymbolTableIndex(const Elf_Sym * symb) const
```

AST · строки 471–474

```
472 Вызывает assert(symb->st_shndx == ELF::SHN_XINDEX)
473 Возвращает ExtendedSymbolTable.lookup(symb)
```

<a id="sym-1931233"></a>

## llvm::object::ELFFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 478 · function

```
ErrorOr<const typename ELFFile<ELFT>::Elf_Shdr * > llvm::object::ELFFile::getSection(const Elf_Sym * symb) const
```

AST · строки 478–485

```
479 Объявляет — uint32_t Index = symb->st_shndx;
480 Если (Index == ELF::SHN_XINDEX)
481   Возвращает getSection(ExtendedSymbolTable.lookup(symb))
482 Если (Index == ELF::SHN_UNDEF || Index >= ELF::SHN_LORESERVE)
483   Возвращает nullptr
484 Возвращает getSection(symb->st_shndx)
```

<a id="sym-1931234"></a>

## llvm::object::ELFFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 489 · function

```
const typename ELFFile<ELFT>::Elf_Sym * llvm::object::ELFFile::getSymbol(uint32_t Index) const
```

AST · строки 489–491

```
490 Возвращает &*(symbol_begin() + Index)
```

<a id="sym-1931235"></a>

## llvm::object::ELFFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 495 · function

```
ErrorOr<ArrayRef<uint8_t>> llvm::object::ELFFile::getSectionContents(const Elf_Shdr * Sec) const
```

AST · строки 495–500

```
496 Если (Sec->sh_offset + Sec->sh_size > Buf.size())
497   Возвращает object_error::parse_failed
498 Объявляет — const uint8_t *Start = base() + Sec->sh_offset;
499 Возвращает makeArrayRef(Start, Sec->sh_size)
```

<a id="sym-1931236"></a>

## llvm::object::ELFFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 503 · function

```
StringRef llvm::object::ELFFile::getRelocationTypeName(uint32_t Type) const
```

Возвращает результат getELFRelocationTypeName с аргументами Header->e_machine, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–505

```
504 Возвращает getELFRelocationTypeName(Header->e_machine, Type)
```

<a id="sym-1931237"></a>

## llvm::object::ELFFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 508 · function

```
void llvm::object::ELFFile::getRelocationTypeName(uint32_t Type,SmallVectorImpl<char> & Result) const
```

AST · строки 508–536

```
510 Если (!isMipsELF64())
511   Объявляет — StringRef Name = getRelocationTypeName(Type);
512   Вызывает Result.append(Name.begin(), Name.end())
513 Иначе
520   Объявляет — uint8_t Type1 = (Type >> 0) & 0xFF;
521   Объявляет — uint8_t Type2 = (Type >> 8) & 0xFF;
522   Объявляет — uint8_t Type3 = (Type >> 16) & 0xFF;
525   Объявляет — StringRef Name = getRelocationTypeName(Type1);
526   Вызывает Result.append(Name.begin(), Name.end())
528   Записывает в Name значение getRelocationTypeName(Type2)
529   Вызывает Result.append(1, '/')
530   Вызывает Result.append(Name.begin(), Name.end())
532   Записывает в Name значение getRelocationTypeName(Type3)
533   Вызывает Result.append(1, '/')
534   Вызывает Result.append(Name.begin(), Name.end())
```

<a id="sym-1931238"></a>

## llvm::object::ELFFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 542 · function

```
std::pair<const typename ELFFile<ELFT>::Elf_Shdr *,const typename ELFFile<ELFT>::Elf_Sym * > llvm::object::ELFFile::getRelocationSymbol(const Elf_Shdr * Sec,const RelT * Rel) const
```

AST · строки 542–551

```
543 Если (!Sec->sh_link)
544   Возвращает std::make_pair(nullptr, nullptr)
545 Объявляет — ErrorOr<const Elf_Shdr *> SymTableOrErr = getSection(Sec->sh_link);
546 Если (std::error_code EC = SymTableOrErr.getError())
547   Вызывает report_fatal_error(EC.message())
548 Объявляет — const Elf_Shdr *SymTable = *SymTableOrErr;
549 Возвращает std::make_pair( SymTable, getEntry<Elf_Sym>(SymTable, Rel->getSymbol(isMips64EL())))
```

<a id="sym-1931239"></a>

## llvm::object::ELFFile::getNumSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 554 · function

```
uint64_t llvm::object::ELFFile::getNumSections() const
```

AST · строки 554–561

```
555 Вызывает assert(Header && "Header not initialized!")
556 Если (Header->e_shnum == ELF::SHN_UNDEF && Header->e_shoff > 0)
557   Вызывает assert(SectionHeaderTable && "SectionHeaderTable not initialized!")
558   Возвращает SectionHeaderTable->sh_size
560 Возвращает Header->e_shnum
```

<a id="sym-1931240"></a>

## llvm::object::ELFFile::getStringTableIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 564 · function

```
ELFFile<ELFT>::uintX_t llvm::object::ELFFile::getStringTableIndex() const
```

AST · строки 564–572

```
565 Если (Header->e_shnum == ELF::SHN_UNDEF)
566   Если (Header->e_shstrndx == ELF::SHN_HIRESERVE)
567     Возвращает SectionHeaderTable->sh_link
568   Если (Header->e_shstrndx >= getNumSections())
569     Возвращает 0
571 Возвращает Header->e_shstrndx
```

<a id="sym-1931241"></a>

## llvm::object::ELFFile::ELFFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 575 · function

```
llvm::object::ELFFile::ELFFile(StringRef Object,std::error_code & EC)
```

AST · строки 575–724

```
576 Инициализирует — : Buf(Object)
577 Объявляет — const uint64_t FileSize = Buf.size();
579 Если (sizeof(Elf_Ehdr) > FileSize)
581   Записывает в EC значение object_error::parse_failed
582   Завершает вызов без значения
585 Записывает в Header значение reinterpret_cast<const Elf_Ehdr *>(base())
587 Если (Header->e_shoff == 0)
588   Вызывает scanDynamicTable()
589   Завершает вызов без значения
592 Объявляет — const uint64_t SectionTableOffset = Header->e_shoff;
594 Если (SectionTableOffset + sizeof(Elf_Shdr) > FileSize)
596   Записывает в EC значение object_error::parse_failed
597   Завершает вызов без значения
601 Записывает в SectionHeaderTable значение reinterpret_cast<const Elf_Shdr *>(base() + SectionTableOffset)
603 Объявляет — const uint64_t SectionTableSize = getNumSections() * Header->e_shentsize;
605 Если (SectionTableOffset + SectionTableSize > FileSize)
607   Записывает в EC значение object_error::parse_failed
608   Завершает вызов без значения
613 Перебор — for (const Elf_Shdr &Sec : sections())
614   Выбор ветви — switch (Sec.sh_type)
615     Ветка ELF::SHT_HASH
616       Если (HashTable)
617         Записывает в EC значение object_error::parse_failed
618         Завершает вызов без значения
620       Записывает в HashTable значение reinterpret_cast<const Elf_Hash *>(base() + Sec.sh_offset)
621       Выходит из ближайшего цикла или switch — break;
622     Ветка ELF::SHT_SYMTAB_SHNDX
623       Если (SymbolTableSectionHeaderIndex)
625         Записывает в EC значение object_error::parse_failed
626         Завершает вызов без значения
628       Записывает в SymbolTableSectionHeaderIndex значение &Sec
629       Выходит из ближайшего цикла или switch — break;
630     Ветка ELF::SHT_SYMTAB
631       Если (dot_symtab_sec)
633         Записывает в EC значение object_error::parse_failed
634         Завершает вызов без значения
636       Записывает в dot_symtab_sec значение &Sec
637       Объявляет — ErrorOr<const Elf_Shdr *> SectionOrErr = getSection(Sec.sh_link);
638       Если ((EC = SectionOrErr.getError()))
639         Завершает вызов без значения
640       Объявляет — ErrorOr<StringRef> SymtabOrErr = getStringTable(*SectionOrErr);
641       Если ((EC = SymtabOrErr.getError()))
642         Завершает вызов без значения
643       Записывает в DotStrtab значение *SymtabOrErr
644       Выходит из ближайшего цикла или switch — break;
645     Ветка ELF::SHT_DYNSYM
646       Если (DotDynSymSec)
648         Записывает в EC значение object_error::parse_failed
649         Завершает вызов без значения
651       Записывает в DotDynSymSec значение &Sec
652       Объявляет — ErrorOr<const Elf_Shdr *> SectionOrErr = getSection(Sec.sh_link);
653       Если ((EC = SectionOrErr.getError()))
654         Завершает вызов без значения
655       Объявляет — ErrorOr<StringRef> SymtabOrErr = getStringTable(*SectionOrErr);
656       Если ((EC = SymtabOrErr.getError()))
657         Завершает вызов без значения
658       Записывает в DynStrRegion.Addr значение SymtabOrErr->data()
659       Записывает в DynStrRegion.Size значение SymtabOrErr->size()
660       Записывает в DynStrRegion.EntSize значение 1
661       Выходит из ближайшего цикла или switch — break;
663     Ветка ELF::SHT_DYNAMIC
664       Если (DynamicRegion.Addr)
666         Записывает в EC значение object_error::parse_failed
667         Завершает вызов без значения
669       Записывает в DynamicRegion.Addr значение base() + Sec.sh_offset
670       Записывает в DynamicRegion.Size значение Sec.sh_size
671       Записывает в DynamicRegion.EntSize значение Sec.sh_entsize
672       Выходит из ближайшего цикла или switch — break;
673     Ветка ELF::SHT_GNU_versym
674       Если (dot_gnu_version_sec != nullptr)
676         Записывает в EC значение object_error::parse_failed
677         Завершает вызов без значения
679       Записывает в dot_gnu_version_sec значение &Sec
680       Выходит из ближайшего цикла или switch — break;
681     Ветка ELF::SHT_GNU_verdef
682       Если (dot_gnu_version_d_sec != nullptr)
684         Записывает в EC значение object_error::parse_failed
685         Завершает вызов без значения
687       Записывает в dot_gnu_version_d_sec значение &Sec
688       Выходит из ближайшего цикла или switch — break;
689     Ветка ELF::SHT_GNU_verneed
690       Если (dot_gnu_version_r_sec != nullptr)
692         Записывает в EC значение object_error::parse_failed
693         Завершает вызов без значения
695       Записывает в dot_gnu_version_r_sec значение &Sec
696       Выходит из ближайшего цикла или switch — break;
701 Объявляет — ErrorOr<const Elf_Shdr *> StrTabSecOrErr = getSection(getStringTableIndex());
702 Если ((EC = StrTabSecOrErr.getError()))
703   Завершает вызов без значения
705 Объявляет — ErrorOr<StringRef> SymtabOrErr = getStringTable(*StrTabSecOrErr);
706 Если ((EC = SymtabOrErr.getError()))
707   Завершает вызов без значения
708 Записывает в DotShstrtab значение *SymtabOrErr
711 Если (SymbolTableSectionHeaderIndex)
712   Объявляет — const Elf_Word *ShndxTable = reinterpret_cast<const Elf_Word*>(base() + SymbolTableSectionHeaderIndex->sh_offset);
714   Перебор — for (const Elf_Sym &S : symbols())
715     Если (*ShndxTable != ELF::SHN_UNDEF)
716       Записывает в ExtendedSymbolTable[&S] значение *ShndxTable
717     Операция — ++ShndxTable
721 Вызывает scanDynamicTable()
723 Записывает в EC значение std::error_code()
```

<a id="sym-1931242"></a>

## llvm::object::ELFFile::scanDynamicTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 727 · function

```
void llvm::object::ELFFile::scanDynamicTable()
```

AST · строки 727–790

```
729 Операция — typedef IntervalMap< uintX_t, uintptr_t, IntervalMapImpl::NodeSizer<uintX_t, uintptr_t>::LeafSize, IntervalMapHalfOpenInfo<uintX_t>> LoadMapT;
733 Объявляет — typename LoadMapT::Allocator Alloc;
736 Объявляет — std::unique_ptr<LoadMapT> LoadMap(new LoadMapT(Alloc));
738 Цикл — for (Elf_Phdr_Iter PhdrI = program_header_begin(), PhdrE = program_header_end(); PhdrI != PhdrE; ++PhdrI)
741   Если (PhdrI->p_type == ELF::PT_DYNAMIC)
742     Записывает в DynamicRegion.Addr значение base() + PhdrI->p_offset
743     Записывает в DynamicRegion.Size значение PhdrI->p_filesz
744     Записывает в DynamicRegion.EntSize значение sizeof(Elf_Dyn)
745     Переходит к следующей итерации — continue;
747   Если (PhdrI->p_type != ELF::PT_LOAD)
748     Переходит к следующей итерации — continue;
749   Если (PhdrI->p_filesz == 0)
750     Переходит к следующей итерации — continue;
751   Вызывает LoadMap->insert(PhdrI->p_vaddr, PhdrI->p_vaddr + PhdrI->p_filesz, PhdrI->p_offset)
755 Объявляет — auto toMappedAddr = [&](uint64_t VAddr) -> const uint8_t * { auto I = LoadMap->find(VAddr); if (I == LoadMap->end()) return nullptr; return this->base() + I.value() + (VAddr - I.start()); };
762 Цикл — for (Elf_Dyn_Iter DynI = dynamic_table_begin(), DynE = dynamic_table_end(); DynI != DynE; ++DynI)
764   Выбор ветви — switch (DynI->d_tag)
765     Ветка ELF::DT_HASH
766       Если (HashTable)
767         Переходит к следующей итерации — continue;
768       Записывает в HashTable значение reinterpret_cast<const Elf_Hash *>(toMappedAddr(DynI->getPtr()))
770       Выходит из ближайшего цикла или switch — break;
771     Ветка ELF::DT_STRTAB
772       Если (!DynStrRegion.Addr)
773         Записывает в DynStrRegion.Addr значение toMappedAddr(DynI->getPtr())
774       Выходит из ближайшего цикла или switch — break;
775     Ветка ELF::DT_STRSZ
776       Если (!DynStrRegion.Size)
777         Записывает в DynStrRegion.Size значение DynI->getVal()
778       Выходит из ближайшего цикла или switch — break;
779     Ветка ELF::DT_RELA
780       Если (!DynRelaRegion.Addr)
781         Записывает в DynRelaRegion.Addr значение toMappedAddr(DynI->getPtr())
782       Выходит из ближайшего цикла или switch — break;
783     Ветка ELF::DT_RELASZ
784       Записывает в DynRelaRegion.Size значение DynI->getVal()
785       Выходит из ближайшего цикла или switch — break;
786     Ветка ELF::DT_RELAENT
787       Записывает в DynRelaRegion.EntSize значение DynI->getVal()
```

<a id="sym-1931243"></a>

## llvm::object::ELFFile::scanDynamicTable::__anonad2b3fc30202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 755 · function

```
const uint8_t * llvm::object::ELFFile::scanDynamicTable::__anonad2b3fc30202(uint64_t VAddr)
```

Лямбда AST · строки 755–760

```
755 Захват лямбды — [&]
756 Объявляет — auto I = LoadMap->find(VAddr);
757 Если (I == LoadMap->end())
758   Возвращает nullptr
759 Возвращает this->base() + I.value() + (VAddr - I.start())
```

<a id="sym-1931244"></a>

## llvm::object::ELFFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 793 · function

```
const typename ELFFile<ELFT>::Elf_Shdr * llvm::object::ELFFile::section_begin() const
```

AST · строки 793–798

```
794 Если (Header->e_shentsize != sizeof(Elf_Shdr))
795   Вызывает report_fatal_error( "Invalid section header entry size (e_shentsize) in ELF header")
797 Возвращает reinterpret_cast<const Elf_Shdr *>(base() + Header->e_shoff)
```

<a id="sym-1931245"></a>

## llvm::object::ELFFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 801 · function

```
const typename ELFFile<ELFT>::Elf_Shdr * llvm::object::ELFFile::section_end() const
```

AST · строки 801–803

```
802 Возвращает section_begin() + getNumSections()
```

<a id="sym-1931246"></a>

## llvm::object::ELFFile::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 806 · function

```
const typename ELFFile<ELFT>::Elf_Sym * llvm::object::ELFFile::symbol_begin() const
```

AST · строки 806–812

```
807 Если (!dot_symtab_sec)
808   Возвращает nullptr
809 Если (dot_symtab_sec->sh_entsize != sizeof(Elf_Sym))
810   Вызывает report_fatal_error("Invalid symbol size")
811 Возвращает reinterpret_cast<const Elf_Sym *>(base() + dot_symtab_sec->sh_offset)
```

<a id="sym-1931247"></a>

## llvm::object::ELFFile::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 815 · function

```
const typename ELFFile<ELFT>::Elf_Sym * llvm::object::ELFFile::symbol_end() const
```

AST · строки 815–820

```
816 Если (!dot_symtab_sec)
817   Возвращает nullptr
818 Возвращает reinterpret_cast<const Elf_Sym *>(base() + dot_symtab_sec->sh_offset + dot_symtab_sec->sh_size)
```

<a id="sym-1931248"></a>

## llvm::object::ELFFile::dynamic_table_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 824 · function

```
ELFFile<ELFT>::Elf_Dyn_Iter llvm::object::ELFFile::dynamic_table_begin() const
```

AST · строки 824–829

```
825 Если (DynamicRegion.Addr)
826   Возвращает Elf_Dyn_Iter(DynamicRegion.EntSize, (const char *)DynamicRegion.Addr)
828 Возвращает Elf_Dyn_Iter(0, nullptr)
```

<a id="sym-1931249"></a>

## llvm::object::ELFFile::dynamic_table_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 833 · function

```
ELFFile<ELFT>::Elf_Dyn_Iter llvm::object::ELFFile::dynamic_table_end(bool NULLEnd) const
```

AST · строки 833–850

```
834 Если (!DynamicRegion.Addr)
835   Возвращает Elf_Dyn_Iter(0, nullptr)
836 Объявляет — Elf_Dyn_Iter Ret(DynamicRegion.EntSize, (const char *)DynamicRegion.Addr + DynamicRegion.Size);
839 Если (NULLEnd)
840   Объявляет — Elf_Dyn_Iter Start = dynamic_table_begin();
841   Цикл с условием — while (Start != Ret && Start->getTag() != ELF::DT_NULL)
842     Операция — ++Start
845   Если (Start != Ret)
846     Операция — ++Start
847   Записывает в Ret значение Start
849 Возвращает Ret
```

<a id="sym-1931250"></a>

## llvm::object::ELFFile::getLoadName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 853 · function

```
StringRef llvm::object::ELFFile::getLoadName() const
```

AST · строки 853–864

```
854 Если (!dt_soname)
855   Записывает в dt_soname значение ""
857   Перебор — for (const auto &Entry : dynamic_table())
858     Если (Entry.getTag() == ELF::DT_SONAME)
859       Записывает в dt_soname значение getDynamicString(Entry.getVal())
860       Выходит из ближайшего цикла или switch — break;
863 Возвращает dt_soname
```

<a id="sym-1931251"></a>

## llvm::object::ELFFile::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 868 · function

```
const T * llvm::object::ELFFile::getEntry(uint32_t Section,uint32_t Entry) const
```

AST · строки 868–873

```
869 Объявляет — ErrorOr<const Elf_Shdr *> Sec = getSection(Section);
870 Если (std::error_code EC = Sec.getError())
871   Вызывает report_fatal_error(EC.message())
872 Возвращает getEntry<T>(*Sec, Entry)
```

<a id="sym-1931252"></a>

## llvm::object::ELFFile::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 877 · function

```
const T * llvm::object::ELFFile::getEntry(const Elf_Shdr * Section,uint32_t Entry) const
```

AST · строки 877–881

```
879 Возвращает reinterpret_cast<const T *>(base() + Section->sh_offset + (Entry * Section->sh_entsize))
```

<a id="sym-1931253"></a>

## llvm::object::ELFFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 885 · function

```
ErrorOr<const typename ELFFile<ELFT>::Elf_Shdr * > llvm::object::ELFFile::getSection(uint32_t Index) const
```

AST · строки 885–893

```
886 Вызывает assert(SectionHeaderTable && "SectionHeaderTable not initialized!")
887 Если (Index >= getNumSections())
888   Возвращает object_error::invalid_section_index
890 Возвращает reinterpret_cast<const Elf_Shdr *>( reinterpret_cast<const char *>(SectionHeaderTable) + (Index * Header->e_shentsize))
```

<a id="sym-1931254"></a>

## llvm::object::ELFFile::getStringTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 897 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getStringTable(const Elf_Shdr * Section) const
```

AST · строки 897–908

```
898 Если (Section->sh_type != ELF::SHT_STRTAB)
899   Возвращает object_error::parse_failed
900 Объявляет — uint64_t Offset = Section->sh_offset;
901 Объявляет — uint64_t Size = Section->sh_size;
902 Если (Offset + Size > Buf.size())
903   Возвращает object_error::parse_failed
904 Объявляет — StringRef Data((const char *)base() + Section->sh_offset, Size);
905 Если (Data[Size - 1] != '\0')
906   Возвращает object_error::string_table_non_null_end
907 Возвращает Data
```

<a id="sym-1931255"></a>

## llvm::object::ELFFile::getDynamicString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 911 · function

```
const char * llvm::object::ELFFile::getDynamicString(uintX_t Offset) const
```

AST · строки 911–915

```
912 Если (Offset >= DynStrRegion.Size)
913   Возвращает nullptr
914 Возвращает (const char *)DynStrRegion.Addr + Offset
```

<a id="sym-1931256"></a>

## llvm::object::ELFFile::getStaticSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 919 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getStaticSymbolName(const Elf_Sym * Symb) const
```

Возвращает результат Symb->getName с аргументами DotStrtab. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–921

```
920 Возвращает Symb->getName(DotStrtab)
```

<a id="sym-1931257"></a>

## llvm::object::ELFFile::getDynamicSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 925 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getDynamicSymbolName(const Elf_Sym * Symb) const
```

AST · строки 925–927

```
926 Возвращает StringRef(getDynamicString(Symb->st_name))
```

<a id="sym-1931258"></a>

## llvm::object::ELFFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 930 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getSymbolName(const Elf_Sym * Symb,bool IsDynamic) const
```

AST · строки 930–935

```
932 Если (IsDynamic)
933   Возвращает getDynamicSymbolName(Symb)
934 Возвращает getStaticSymbolName(Symb)
```

<a id="sym-1931259"></a>

## llvm::object::ELFFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 939 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getSectionName(const Elf_Shdr * Section) const
```

AST · строки 939–944

```
940 Объявляет — uint32_t Offset = Section->sh_name;
941 Если (Offset >= DotShstrtab.size())
942   Возвращает object_error::parse_failed
943 Возвращает StringRef(DotShstrtab.data() + Offset)
```

<a id="sym-1931260"></a>

## llvm::object::ELFFile::getSymbolVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 947 · function

```
ErrorOr<StringRef> llvm::object::ELFFile::getSymbolVersion(const Elf_Shdr * section,const Elf_Sym * symb,bool & IsDefault) const
```

AST · строки 947–1030

```
950 Объявляет — StringRef StrTab;
951 Если (section)
952   Объявляет — ErrorOr<StringRef> StrTabOrErr = getStringTable(section);
953   Если (std::error_code EC = StrTabOrErr.getError())
954     Возвращает EC
955   Записывает в StrTab значение *StrTabOrErr
958 Если (section != DotDynSymSec && section != nullptr)
962   Объявляет — ErrorOr<StringRef> SymName = symb->getName(StrTab);
963   Если (!SymName)
964     Возвращает SymName
965   Объявляет — StringRef Name = *SymName;
966   Объявляет — size_t atpos = Name.find('@');
967   Если (atpos == StringRef::npos)
968     Записывает в IsDefault значение false
969     Возвращает StringRef("")
971   Операция — ++atpos
972   Если (atpos < Name.size() && Name[atpos] == '@')
973     Записывает в IsDefault значение true
974     Операция — ++atpos
975   Иначе
976     Записывает в IsDefault значение false
978   Возвращает Name.substr(atpos)
982 Если (!dot_gnu_version_sec)
984   Записывает в IsDefault значение false
985   Возвращает StringRef("")
989 Объявляет — size_t entry_index = (reinterpret_cast<uintptr_t>(symb) - DotDynSymSec->sh_offset - reinterpret_cast<uintptr_t>(base())) / sizeof(Elf_Sym);
995 Объявляет — const Elf_Versym *vs = getEntry<Elf_Versym>(dot_gnu_version_sec, entry_index);
996 Объявляет — size_t version_index = vs->vs_index & ELF::VERSYM_VERSION;
999 Если (version_index == ELF::VER_NDX_LOCAL || version_index == ELF::VER_NDX_GLOBAL)
1001   Записывает в IsDefault значение false
1002   Возвращает StringRef("")
1006 Вызывает LoadVersionMap()
1007 Если (version_index >= VersionMap.size() || VersionMap[version_index].isNull())
1008   Возвращает object_error::parse_failed
1009 Объявляет — const VersionMapEntry &entry = VersionMap[version_index];
1012 Объявляет — size_t name_offset;
1013 Если (entry.isVerdef())
1015   Записывает в name_offset значение entry.getVerdef()->getAux()->vda_name
1016 Иначе
1017   Записывает в name_offset значение entry.getVernaux()->vna_name
1021 Если (entry.isVerdef())
1022   Записывает в IsDefault значение !(vs->vs_index & ELF::VERSYM_HIDDEN)
1023 Иначе
1024   Записывает в IsDefault значение false
1027 Если (name_offset >= DynStrRegion.Size)
1028   Возвращает object_error::parse_failed
1029 Возвращает StringRef(getDynamicString(name_offset))
```

<a id="sym-1931261"></a>

## llvm::object::elf_hash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELF.h, строка 1035 · function

```
unsigned llvm::object::elf_hash(StringRef & symbolName)
```

AST · строки 1035–1045

```
1036 Объявляет — unsigned h = 0, g;
1037 Цикл — for (unsigned i = 0, j = symbolName.size(); i < j; i++)
1038   Записывает в h значение (h << 4) + symbolName[i]
1039   Записывает в g значение h & 0xf0000000L
1040   Если (g != 0)
1041     Обновляет h операцией ^= с g >> 24
1042   Обновляет h операцией &= с ~g
1044 Возвращает h
```

<a id="sym-1931262"></a>

## llvm::object::ELFObjectFileBase::ELFObjectFileBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 48 · prototype

```
llvm::object::ELFObjectFileBase::ELFObjectFileBase(unsigned int Type,MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931263"></a>

## llvm::object::ELFObjectFileBase::getSymbolSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 50 · prototype

```
uint64_t llvm::object::ELFObjectFileBase::getSymbolSize(DataRefImpl Symb) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931264"></a>

## llvm::object::ELFObjectFileBase::getSymbolOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 51 · prototype

```
uint8_t llvm::object::ELFObjectFileBase::getSymbolOther(DataRefImpl Symb) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931265"></a>

## llvm::object::ELFObjectFileBase::getSymbolELFType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 52 · prototype

```
uint8_t llvm::object::ELFObjectFileBase::getSymbolELFType(DataRefImpl Symb) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931266"></a>

## llvm::object::ELFObjectFileBase::getSectionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 54 · prototype

```
uint32_t llvm::object::ELFObjectFileBase::getSectionType(DataRefImpl Sec) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931267"></a>

## llvm::object::ELFObjectFileBase::getSectionFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 55 · prototype

```
uint64_t llvm::object::ELFObjectFileBase::getSectionFlags(DataRefImpl Sec) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931268"></a>

## llvm::object::ELFObjectFileBase::getRelocationAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 57 · prototype

```
ErrorOr<int64_t> llvm::object::ELFObjectFileBase::getRelocationAddend(DataRefImpl Rel) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931269"></a>

## llvm::object::ELFObjectFileBase::getDynamicSymbolIterators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 61 · prototype

```
elf_symbol_iterator_range llvm::object::ELFObjectFileBase::getDynamicSymbolIterators() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931270"></a>

## llvm::object::ELFObjectFileBase::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 63 · prototype

```
elf_symbol_iterator_range llvm::object::ELFObjectFileBase::symbols() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931293)

<a id="sym-1931271"></a>

## llvm::object::ELFObjectFileBase::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 65 · function

```
bool llvm::object::ELFObjectFileBase::classof(const Binary * v)
```

Возвращает результат v->isELF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает v->isELF()
```

<a id="sym-1931272"></a>

## llvm::object::ELFSectionRef::ELFSectionRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 70 · function

```
llvm::object::ELFSectionRef::ELFSectionRef(const SectionRef & B)
```

AST · строки 70–72

```
70 Инициализирует — : SectionRef(B)
71 Вызывает assert(isa<ELFObjectFileBase>(SectionRef::getObject()))
```

<a id="sym-1931273"></a>

## llvm::object::ELFSectionRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 74 · function

```
const ELFObjectFileBase * llvm::object::ELFSectionRef::getObject() const
```

AST · строки 74–76

```
75 Возвращает cast<ELFObjectFileBase>(SectionRef::getObject())
```

<a id="sym-1931274"></a>

## llvm::object::ELFSectionRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 78 · function

```
uint32_t llvm::object::ELFSectionRef::getType() const
```

AST · строки 78–80

```
79 Возвращает getObject()->getSectionType(getRawDataRefImpl())
```

<a id="sym-1931275"></a>

## llvm::object::ELFSectionRef::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 82 · function

```
uint64_t llvm::object::ELFSectionRef::getFlags() const
```

AST · строки 82–84

```
83 Возвращает getObject()->getSectionFlags(getRawDataRefImpl())
```

<a id="sym-1931276"></a>

## llvm::object::elf_section_iterator::elf_section_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 89 · function

```
llvm::object::elf_section_iterator::elf_section_iterator(const section_iterator & B)
```

AST · строки 89–91

```
89 Инициализирует — : section_iterator(B)
90 Вызывает assert(isa<ELFObjectFileBase>(B->getObject()))
```

<a id="sym-1931277"></a>

## llvm::object::elf_section_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 93 · function

```
const ELFSectionRef * llvm::object::elf_section_iterator::operator ->() const
```

AST · строки 93–95

```
94 Возвращает static_cast<const ELFSectionRef *>(section_iterator::operator->())
```

<a id="sym-1931278"></a>

## llvm::object::elf_section_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 97 · function

```
const ELFSectionRef & llvm::object::elf_section_iterator::operator *() const
```

Границы Ctags · строки 97–99

```
98 Возвращает static_cast<const ELFSectionRef &>(section_iterator::operator*())
```

<a id="sym-1931279"></a>

## llvm::object::ELFSymbolRef::ELFSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 104 · function

```
llvm::object::ELFSymbolRef::ELFSymbolRef(const SymbolRef & B)
```

AST · строки 104–106

```
104 Инициализирует — : SymbolRef(B)
105 Вызывает assert(isa<ELFObjectFileBase>(SymbolRef::getObject()))
```

<a id="sym-1931280"></a>

## llvm::object::ELFSymbolRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 108 · function

```
const ELFObjectFileBase * llvm::object::ELFSymbolRef::getObject() const
```

AST · строки 108–110

```
109 Возвращает cast<ELFObjectFileBase>(BasicSymbolRef::getObject())
```

<a id="sym-1931281"></a>

## llvm::object::ELFSymbolRef::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 112 · function

```
uint64_t llvm::object::ELFSymbolRef::getSize() const
```

AST · строки 112–114

```
113 Возвращает getObject()->getSymbolSize(getRawDataRefImpl())
```

<a id="sym-1931282"></a>

## llvm::object::ELFSymbolRef::getOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 116 · function

```
uint8_t llvm::object::ELFSymbolRef::getOther() const
```

AST · строки 116–118

```
117 Возвращает getObject()->getSymbolOther(getRawDataRefImpl())
```

<a id="sym-1931283"></a>

## llvm::object::ELFSymbolRef::getELFType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 120 · function

```
uint8_t llvm::object::ELFSymbolRef::getELFType() const
```

AST · строки 120–122

```
121 Возвращает getObject()->getSymbolELFType(getRawDataRefImpl())
```

<a id="sym-1931284"></a>

## llvm::object::elf_symbol_iterator::elf_symbol_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 127 · function

```
llvm::object::elf_symbol_iterator::elf_symbol_iterator(const basic_symbol_iterator & B)
```

AST · строки 127–129

```
128 Инициализирует — : symbol_iterator(SymbolRef(B->getRawDataRefImpl(), cast<ELFObjectFileBase>(B->getObject())))
129 Пустое тело функции.
```

<a id="sym-1931285"></a>

## llvm::object::elf_symbol_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 131 · function

```
const ELFSymbolRef * llvm::object::elf_symbol_iterator::operator ->() const
```

AST · строки 131–133

```
132 Возвращает static_cast<const ELFSymbolRef *>(symbol_iterator::operator->())
```

<a id="sym-1931286"></a>

## llvm::object::elf_symbol_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 135 · function

```
const ELFSymbolRef & llvm::object::elf_symbol_iterator::operator *() const
```

Границы Ctags · строки 135–137

```
136 Возвращает static_cast<const ELFSymbolRef &>(symbol_iterator::operator*())
```

<a id="sym-1931287"></a>

## llvm::object::ELFRelocationRef::ELFRelocationRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 142 · function

```
llvm::object::ELFRelocationRef::ELFRelocationRef(const RelocationRef & B)
```

AST · строки 142–144

```
142 Инициализирует — : RelocationRef(B)
143 Вызывает assert(isa<ELFObjectFileBase>(RelocationRef::getObject()))
```

<a id="sym-1931288"></a>

## llvm::object::ELFRelocationRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 146 · function

```
const ELFObjectFileBase * llvm::object::ELFRelocationRef::getObject() const
```

AST · строки 146–148

```
147 Возвращает cast<ELFObjectFileBase>(RelocationRef::getObject())
```

<a id="sym-1931289"></a>

## llvm::object::ELFRelocationRef::getAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 150 · function

```
ErrorOr<int64_t> llvm::object::ELFRelocationRef::getAddend() const
```

AST · строки 150–152

```
151 Возвращает getObject()->getRelocationAddend(getRawDataRefImpl())
```

<a id="sym-1931290"></a>

## llvm::object::elf_relocation_iterator::elf_relocation_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 157 · function

```
llvm::object::elf_relocation_iterator::elf_relocation_iterator(const relocation_iterator & B)
```

AST · строки 157–159

```
158 Инициализирует — : relocation_iterator(RelocationRef( B->getRawDataRefImpl(), cast<ELFObjectFileBase>(B->getObject())))
159 Пустое тело функции.
```

<a id="sym-1931291"></a>

## llvm::object::elf_relocation_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 161 · function

```
const ELFRelocationRef * llvm::object::elf_relocation_iterator::operator ->() const
```

AST · строки 161–164

```
162 Возвращает static_cast<const ELFRelocationRef *>( relocation_iterator::operator->())
```

<a id="sym-1931292"></a>

## llvm::object::elf_relocation_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 166 · function

```
const ELFRelocationRef & llvm::object::elf_relocation_iterator::operator *() const
```

Границы Ctags · строки 166–169

```
167 Возвращает static_cast<const ELFRelocationRef &>( relocation_iterator::operator*())
```

<a id="sym-1931293"></a>

## llvm::object::ELFObjectFileBase::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 173 · function

```
ELFObjectFileBase::elf_symbol_iterator_range llvm::object::ELFObjectFileBase::symbols() const
```

AST · строки 173–175

```
174 Возвращает elf_symbol_iterator_range(symbol_begin(), symbol_end())
```

<a id="sym-1931294"></a>

## llvm::object::ELFObjectFile::getSymbolSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 178 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSymbolSize(DataRefImpl Sym) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931363)

<a id="sym-1931295"></a>

## llvm::object::ELFObjectFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 197 · prototype

```
void llvm::object::ELFObjectFile::moveSymbolNext(DataRefImpl & Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931356)

<a id="sym-1931296"></a>

## llvm::object::ELFObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 198 · prototype

```
ErrorOr<StringRef> llvm::object::ELFObjectFile::getSymbolName(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931357)

<a id="sym-1931297"></a>

## llvm::object::ELFObjectFile::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 199 · prototype

```
ErrorOr<uint64_t> llvm::object::ELFObjectFile::getSymbolAddress(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931361)

<a id="sym-1931298"></a>

## llvm::object::ELFObjectFile::getSymbolValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 200 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSymbolValueImpl(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931360)

<a id="sym-1931299"></a>

## llvm::object::ELFObjectFile::getSymbolAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 201 · prototype

```
uint32_t llvm::object::ELFObjectFile::getSymbolAlignment(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931362)

<a id="sym-1931300"></a>

## llvm::object::ELFObjectFile::getCommonSymbolSizeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 202 · prototype

```
uint64_t llvm::object::ELFObjectFile::getCommonSymbolSizeImpl(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931364)

<a id="sym-1931301"></a>

## llvm::object::ELFObjectFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 203 · prototype

```
uint32_t llvm::object::ELFObjectFile::getSymbolFlags(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931368)

<a id="sym-1931302"></a>

## llvm::object::ELFObjectFile::getSymbolOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 204 · prototype

```
uint8_t llvm::object::ELFObjectFile::getSymbolOther(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931365)

<a id="sym-1931303"></a>

## llvm::object::ELFObjectFile::getSymbolELFType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 205 · prototype

```
uint8_t llvm::object::ELFObjectFile::getSymbolELFType(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931366)

<a id="sym-1931304"></a>

## llvm::object::ELFObjectFile::getSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 206 · prototype

```
SymbolRef::Type llvm::object::ELFObjectFile::getSymbolType(DataRefImpl Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931367)

<a id="sym-1931305"></a>

## llvm::object::ELFObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 207 · prototype

```
section_iterator llvm::object::ELFObjectFile::getSymbolSection(const Elf_Sym * Symb) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931369)

<a id="sym-1931306"></a>

## llvm::object::ELFObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 208 · prototype

```
std::error_code llvm::object::ELFObjectFile::getSymbolSection(DataRefImpl Symb,section_iterator & Res) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931370)

<a id="sym-1931307"></a>

## llvm::object::ELFObjectFile::moveSectionNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 211 · prototype

```
void llvm::object::ELFObjectFile::moveSectionNext(DataRefImpl & Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931371)

<a id="sym-1931308"></a>

## llvm::object::ELFObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 212 · prototype

```
std::error_code llvm::object::ELFObjectFile::getSectionName(DataRefImpl Sec,StringRef & Res) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931372)

<a id="sym-1931309"></a>

## llvm::object::ELFObjectFile::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 214 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSectionAddress(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931373)

<a id="sym-1931310"></a>

## llvm::object::ELFObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 215 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSectionSize(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931374)

<a id="sym-1931311"></a>

## llvm::object::ELFObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 216 · prototype

```
std::error_code llvm::object::ELFObjectFile::getSectionContents(DataRefImpl Sec,StringRef & Res) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931375)

<a id="sym-1931312"></a>

## llvm::object::ELFObjectFile::getSectionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 218 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSectionAlignment(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931376)

<a id="sym-1931313"></a>

## llvm::object::ELFObjectFile::isSectionText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 219 · prototype

```
bool llvm::object::ELFObjectFile::isSectionText(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931377)

<a id="sym-1931314"></a>

## llvm::object::ELFObjectFile::isSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 220 · prototype

```
bool llvm::object::ELFObjectFile::isSectionData(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931378)

<a id="sym-1931315"></a>

## llvm::object::ELFObjectFile::isSectionBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 221 · prototype

```
bool llvm::object::ELFObjectFile::isSectionBSS(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931379)

<a id="sym-1931316"></a>

## llvm::object::ELFObjectFile::isSectionVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 222 · prototype

```
bool llvm::object::ELFObjectFile::isSectionVirtual(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931380)

<a id="sym-1931317"></a>

## llvm::object::ELFObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 223 · prototype

```
relocation_iterator llvm::object::ELFObjectFile::section_rel_begin(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931381)

<a id="sym-1931318"></a>

## llvm::object::ELFObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 224 · prototype

```
relocation_iterator llvm::object::ELFObjectFile::section_rel_end(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931382)

<a id="sym-1931319"></a>

## llvm::object::ELFObjectFile::getRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 225 · prototype

```
section_iterator llvm::object::ELFObjectFile::getRelocatedSection(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931383)

<a id="sym-1931320"></a>

## llvm::object::ELFObjectFile::moveRelocationNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 227 · prototype

```
void llvm::object::ELFObjectFile::moveRelocationNext(DataRefImpl & Rel) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931384)

<a id="sym-1931321"></a>

## llvm::object::ELFObjectFile::getRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 228 · prototype

```
uint64_t llvm::object::ELFObjectFile::getRelocationOffset(DataRefImpl Rel) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931386)

<a id="sym-1931322"></a>

## llvm::object::ELFObjectFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 229 · prototype

```
symbol_iterator llvm::object::ELFObjectFile::getRelocationSymbol(DataRefImpl Rel) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931385)

<a id="sym-1931323"></a>

## llvm::object::ELFObjectFile::getRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 230 · prototype

```
uint64_t llvm::object::ELFObjectFile::getRelocationType(DataRefImpl Rel) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931387)

<a id="sym-1931324"></a>

## llvm::object::ELFObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 231 · prototype

```
void llvm::object::ELFObjectFile::getRelocationTypeName(DataRefImpl Rel,SmallVectorImpl<char> & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931389)

<a id="sym-1931325"></a>

## llvm::object::ELFObjectFile::getSectionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 234 · prototype

```
uint32_t llvm::object::ELFObjectFile::getSectionType(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931359)

<a id="sym-1931326"></a>

## llvm::object::ELFObjectFile::getSectionFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 235 · prototype

```
uint64_t llvm::object::ELFObjectFile::getSectionFlags(DataRefImpl Sec) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931358)

<a id="sym-1931327"></a>

## llvm::object::ELFObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 236 · prototype

```
StringRef llvm::object::ELFObjectFile::getRelocationTypeName(uint32_t Type) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931388)

<a id="sym-1931328"></a>

## llvm::object::ELFObjectFile::getRelSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 239 · function

```
const Elf_Shdr * llvm::object::ELFObjectFile::getRelSection(DataRefImpl Rel) const
```

AST · строки 239–241

```
240 Возвращает *EF.getSection(Rel.d.a)
```

<a id="sym-1931329"></a>

## llvm::object::ELFObjectFile::toELFSymIter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 243 · function

```
const Elf_Sym * llvm::object::ELFObjectFile::toELFSymIter(DataRefImpl Sym) const
```

AST · строки 243–245

```
244 Возвращает EF.template getEntry<Elf_Sym>(Sym.d.a, Sym.d.b)
```

<a id="sym-1931330"></a>

## llvm::object::ELFObjectFile::toDRI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 247 · function

```
DataRefImpl llvm::object::ELFObjectFile::toDRI(const Elf_Shdr * SymTable,unsigned SymbolNum) const
```

AST · строки 247–264

```
248 Объявляет — DataRefImpl DRI;
249 Если (!SymTable)
250   Записывает в DRI.d.a значение 0
251   Записывает в DRI.d.b значение 0
252   Возвращает DRI
254 Вызывает assert(SymTable->sh_type == ELF::SHT_SYMTAB || SymTable->sh_type == ELF::SHT_DYNSYM)
257 Объявляет — uintptr_t SHT = reinterpret_cast<uintptr_t>(EF.section_begin());
258 Объявляет — unsigned SymTableIndex = (reinterpret_cast<uintptr_t>(SymTable) - SHT) / sizeof(Elf_Shdr);
261 Записывает в DRI.d.a значение SymTableIndex
262 Записывает в DRI.d.b значение SymbolNum
263 Возвращает DRI
```

<a id="sym-1931331"></a>

## llvm::object::ELFObjectFile::toELFShdrIter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 266 · function

```
const Elf_Shdr * llvm::object::ELFObjectFile::toELFShdrIter(DataRefImpl Sec) const
```

AST · строки 266–268

```
267 Возвращает reinterpret_cast<const Elf_Shdr *>(Sec.p)
```

<a id="sym-1931332"></a>

## llvm::object::ELFObjectFile::toDRI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 270 · function

```
DataRefImpl llvm::object::ELFObjectFile::toDRI(const Elf_Shdr * Sec) const
```

AST · строки 270–274

```
271 Объявляет — DataRefImpl DRI;
272 Записывает в DRI.p значение reinterpret_cast<uintptr_t>(Sec)
273 Возвращает DRI
```

<a id="sym-1931333"></a>

## llvm::object::ELFObjectFile::toDRI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 276 · function

```
DataRefImpl llvm::object::ELFObjectFile::toDRI(Elf_Dyn_Iter Dyn) const
```

AST · строки 276–280

```
277 Объявляет — DataRefImpl DRI;
278 Записывает в DRI.p значение reinterpret_cast<uintptr_t>(Dyn.get())
279 Возвращает DRI
```

<a id="sym-1931334"></a>

## llvm::object::ELFObjectFile::isExportedToOtherDSO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 282 · function

```
bool llvm::object::ELFObjectFile::isExportedToOtherDSO(const Elf_Sym * ESym) const
```

AST · строки 282–294

```
283 Объявляет — unsigned char Binding = ESym->getBinding();
284 Объявляет — unsigned char Visibility = ESym->getVisibility();
289 Если ((Binding == ELF::STB_GLOBAL || Binding == ELF::STB_WEAK) && (Visibility == ELF::STV_DEFAULT || Visibility == ELF::STV_PROTECTED))
291   Возвращает true
293 Возвращает false
```

<a id="sym-1931335"></a>

## llvm::object::ELFObjectFile::ELFObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 302 · prototype

```
llvm::object::ELFObjectFile::ELFObjectFile(MemoryBufferRef Object,std::error_code & EC)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931394)

<a id="sym-1931336"></a>

## llvm::object::ELFObjectFile::getRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 304 · prototype

```
const Elf_Rel * llvm::object::ELFObjectFile::getRel(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 683](symbols-1932.md#sym-1931386) · [строка 692](symbols-1932.md#sym-1931387)

<a id="sym-1931337"></a>

## llvm::object::ELFObjectFile::getRela

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 305 · prototype

```
const Elf_Rela * llvm::object::ELFObjectFile::getRela(DataRefImpl Rela) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 685](symbols-1932.md#sym-1931386) · [строка 694](symbols-1932.md#sym-1931387)

<a id="sym-1931338"></a>

## llvm::object::ELFObjectFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 307 · prototype

```
const Elf_Sym * llvm::object::ELFObjectFile::getSymbol(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931339"></a>

## llvm::object::ELFObjectFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 309 · prototype

```
basic_symbol_iterator llvm::object::ELFObjectFile::symbol_begin_impl() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931395)

<a id="sym-1931340"></a>

## llvm::object::ELFObjectFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 310 · prototype

```
basic_symbol_iterator llvm::object::ELFObjectFile::symbol_end_impl() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931396)

<a id="sym-1931341"></a>

## llvm::object::ELFObjectFile::dynamic_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 312 · prototype

```
elf_symbol_iterator llvm::object::ELFObjectFile::dynamic_symbol_begin() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931397)

<a id="sym-1931342"></a>

## llvm::object::ELFObjectFile::dynamic_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 313 · prototype

```
elf_symbol_iterator llvm::object::ELFObjectFile::dynamic_symbol_end() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931398)

<a id="sym-1931343"></a>

## llvm::object::ELFObjectFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 315 · prototype

```
section_iterator llvm::object::ELFObjectFile::section_begin() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931399)

<a id="sym-1931344"></a>

## llvm::object::ELFObjectFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 316 · prototype

```
section_iterator llvm::object::ELFObjectFile::section_end() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931400)

<a id="sym-1931345"></a>

## llvm::object::ELFObjectFile::getRelocationAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 318 · prototype

```
ErrorOr<int64_t> llvm::object::ELFObjectFile::getRelocationAddend(DataRefImpl Rel) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931390)

<a id="sym-1931346"></a>

## llvm::object::ELFObjectFile::getBytesInAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 320 · prototype

```
uint8_t llvm::object::ELFObjectFile::getBytesInAddress() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931402)

<a id="sym-1931347"></a>

## llvm::object::ELFObjectFile::getFileFormatName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 321 · prototype

```
StringRef llvm::object::ELFObjectFile::getFileFormatName() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931403)

<a id="sym-1931348"></a>

## llvm::object::ELFObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 322 · prototype

```
unsigned llvm::object::ELFObjectFile::getArch() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931404)

<a id="sym-1931349"></a>

## llvm::object::ELFObjectFile::getLoadName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 323 · prototype

```
StringRef llvm::object::ELFObjectFile::getLoadName() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931401)

<a id="sym-1931350"></a>

## llvm::object::ELFObjectFile::getPlatformFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 325 · function

```
std::error_code llvm::object::ELFObjectFile::getPlatformFlags(unsigned & Result) const
```

AST · строки 325–328

```
326 Записывает в Result значение EF.getHeader()->e_flags
327 Возвращает std::error_code()
```

<a id="sym-1931351"></a>

## llvm::object::ELFObjectFile::getELFFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 330 · function

```
const ELFFile<ELFT> * llvm::object::ELFObjectFile::getELFFile() const
```

Применяет унарный оператор & к EF и возвращает результат.

AST · строки 330–330

```
330 Возвращает &EF
```

<a id="sym-1931352"></a>

## llvm::object::ELFObjectFile::isDyldType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 332 · function

```
bool llvm::object::ELFObjectFile::isDyldType() const
```

AST · строки 332–332

```
332 Возвращает isDyldELFObject
```

<a id="sym-1931353"></a>

## llvm::object::ELFObjectFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 333 · function

```
bool llvm::object::ELFObjectFile::classof(const Binary * v)
```

AST · строки 333–336

```
334 Возвращает v->getType() == getELFType(ELFT::TargetEndianness == support::little, ELFT::Is64Bits)
```

<a id="sym-1931354"></a>

## llvm::object::ELFObjectFile::getDynamicSymbolIterators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 338 · prototype

```
elf_symbol_iterator_range llvm::object::ELFObjectFile::getDynamicSymbolIterators() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931405)

<a id="sym-1931355"></a>

## llvm::object::ELFObjectFile::isRelocatableObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 340 · prototype

```
bool llvm::object::ELFObjectFile::isRelocatableObject() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931406)

<a id="sym-1931356"></a>

## llvm::object::ELFObjectFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 349 · function

```
void llvm::object::ELFObjectFile::moveSymbolNext(DataRefImpl & Sym) const
```

AST · строки 349–351

```
350 Операция — ++Sym.d.b
```

<a id="sym-1931357"></a>

## llvm::object::ELFObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 354 · function

```
ErrorOr<StringRef> llvm::object::ELFObjectFile::getSymbolName(DataRefImpl Sym) const
```

AST · строки 354–360

```
355 Объявляет — const Elf_Sym *ESym = toELFSymIter(Sym);
356 Объявляет — const Elf_Shdr *SymTableSec = *EF.getSection(Sym.d.a);
357 Объявляет — const Elf_Shdr *StringTableSec = *EF.getSection(SymTableSec->sh_link);
358 Объявляет — StringRef SymTable = *EF.getStringTable(StringTableSec);
359 Возвращает ESym->getName(SymTable)
```

<a id="sym-1931358"></a>

## llvm::object::ELFObjectFile::getSectionFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 363 · function

```
uint64_t llvm::object::ELFObjectFile::getSectionFlags(DataRefImpl Sec) const
```

AST · строки 363–365

```
364 Возвращает toELFShdrIter(Sec)->sh_flags
```

<a id="sym-1931359"></a>

## llvm::object::ELFObjectFile::getSectionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 368 · function

```
uint32_t llvm::object::ELFObjectFile::getSectionType(DataRefImpl Sec) const
```

AST · строки 368–370

```
369 Возвращает toELFShdrIter(Sec)->sh_type
```

<a id="sym-1931360"></a>

## llvm::object::ELFObjectFile::getSymbolValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 373 · function

```
uint64_t llvm::object::ELFObjectFile::getSymbolValueImpl(DataRefImpl Symb) const
```

AST · строки 373–386

```
374 Объявляет — const Elf_Sym *ESym = getSymbol(Symb);
375 Объявляет — uint64_t Ret = ESym->st_value;
376 Если (ESym->st_shndx == ELF::SHN_ABS)
377   Возвращает Ret
379 Объявляет — const Elf_Ehdr *Header = EF.getHeader();
381 Если ((Header->e_machine == ELF::EM_ARM || Header->e_machine == ELF::EM_MIPS) && ESym->getType() == ELF::STT_FUNC)
383   Обновляет Ret операцией &= с ~1
385 Возвращает Ret
```

<a id="sym-1931361"></a>

## llvm::object::ELFObjectFile::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 390 · function

```
ErrorOr<uint64_t> llvm::object::ELFObjectFile::getSymbolAddress(DataRefImpl Symb) const
```

AST · строки 390–412

```
391 Объявляет — uint64_t Result = getSymbolValue(Symb);
392 Объявляет — const Elf_Sym *ESym = getSymbol(Symb);
393 Выбор ветви — switch (ESym->st_shndx)
394   Ветка ELF::SHN_COMMON
395   Ветка ELF::SHN_UNDEF
396   Ветка ELF::SHN_ABS
397     Возвращает Result
400 Объявляет — const Elf_Ehdr *Header = EF.getHeader();
402 Если (Header->e_type == ELF::ET_REL)
403   Объявляет — ErrorOr<const Elf_Shdr *> SectionOrErr = EF.getSection(ESym);
404   Если (std::error_code EC = SectionOrErr.getError())
405     Возвращает EC
406   Объявляет — const Elf_Shdr *Section = *SectionOrErr;
407   Если (Section)
408     Обновляет Result операцией += с Section->sh_addr
411 Возвращает Result
```

<a id="sym-1931362"></a>

## llvm::object::ELFObjectFile::getSymbolAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 415 · function

```
uint32_t llvm::object::ELFObjectFile::getSymbolAlignment(DataRefImpl Symb) const
```

AST · строки 415–420

```
416 Объявляет — const Elf_Sym *Sym = toELFSymIter(Symb);
417 Если (Sym->st_shndx == ELF::SHN_COMMON)
418   Возвращает Sym->st_value
419 Возвращает 0
```

<a id="sym-1931363"></a>

## llvm::object::ELFObjectFile::getSymbolSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 423 · function

```
uint64_t llvm::object::ELFObjectFile::getSymbolSize(DataRefImpl Sym) const
```

AST · строки 423–425

```
424 Возвращает toELFSymIter(Sym)->st_size
```

<a id="sym-1931364"></a>

## llvm::object::ELFObjectFile::getCommonSymbolSizeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 428 · function

```
uint64_t llvm::object::ELFObjectFile::getCommonSymbolSizeImpl(DataRefImpl Symb) const
```

AST · строки 428–430

```
429 Возвращает toELFSymIter(Symb)->st_size
```

<a id="sym-1931365"></a>

## llvm::object::ELFObjectFile::getSymbolOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 433 · function

```
uint8_t llvm::object::ELFObjectFile::getSymbolOther(DataRefImpl Symb) const
```

AST · строки 433–435

```
434 Возвращает toELFSymIter(Symb)->st_other
```

<a id="sym-1931366"></a>

## llvm::object::ELFObjectFile::getSymbolELFType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 438 · function

```
uint8_t llvm::object::ELFObjectFile::getSymbolELFType(DataRefImpl Symb) const
```

AST · строки 438–440

```
439 Возвращает toELFSymIter(Symb)->getType()
```

<a id="sym-1931367"></a>

## llvm::object::ELFObjectFile::getSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 443 · function

```
SymbolRef::Type llvm::object::ELFObjectFile::getSymbolType(DataRefImpl Symb) const
```

AST · строки 443–462

```
444 Объявляет — const Elf_Sym *ESym = getSymbol(Symb);
446 Выбор ветви — switch (ESym->getType())
447   Ветка ELF::STT_NOTYPE
448     Возвращает SymbolRef::ST_Unknown
449   Ветка ELF::STT_SECTION
450     Возвращает SymbolRef::ST_Debug
451   Ветка ELF::STT_FILE
452     Возвращает SymbolRef::ST_File
453   Ветка ELF::STT_FUNC
454     Возвращает SymbolRef::ST_Function
455   Ветка ELF::STT_OBJECT
456   Ветка ELF::STT_COMMON
457   Ветка ELF::STT_TLS
458     Возвращает SymbolRef::ST_Data
459   Ветка default
460     Возвращает SymbolRef::ST_Other
```

<a id="sym-1931368"></a>

## llvm::object::ELFObjectFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 465 · function

```
uint32_t llvm::object::ELFObjectFile::getSymbolFlags(DataRefImpl Sym) const
```

AST · строки 465–505

```
466 Объявляет — const Elf_Sym *ESym = toELFSymIter(Sym);
468 Объявляет — uint32_t Result = SymbolRef::SF_None;
470 Если (ESym->getBinding() != ELF::STB_LOCAL)
471   Обновляет Result операцией |= с SymbolRef::SF_Global
473 Если (ESym->getBinding() == ELF::STB_WEAK)
474   Обновляет Result операцией |= с SymbolRef::SF_Weak
476 Если (ESym->st_shndx == ELF::SHN_ABS)
477   Обновляет Result операцией |= с SymbolRef::SF_Absolute
479 Если (ESym->getType() == ELF::STT_FILE || ESym->getType() == ELF::STT_SECTION || ESym == EF.symbol_begin() || ESym == EF.dynamic_symbol_begin())
481   Обновляет Result операцией |= с SymbolRef::SF_FormatSpecific
483 Если (EF.getHeader()->e_machine == ELF::EM_ARM)
484   Если (ErrorOr<StringRef> NameOrErr = getSymbolName(Sym))
485     Объявляет — StringRef Name = *NameOrErr;
486     Если (Name.startswith("$d") || Name.startswith("$t") || Name.startswith("$a"))
488       Обновляет Result операцией |= с SymbolRef::SF_FormatSpecific
492 Если (ESym->st_shndx == ELF::SHN_UNDEF)
493   Обновляет Result операцией |= с SymbolRef::SF_Undefined
495 Если (ESym->getType() == ELF::STT_COMMON || ESym->st_shndx == ELF::SHN_COMMON)
496   Обновляет Result операцией |= с SymbolRef::SF_Common
498 Если (isExportedToOtherDSO(ESym))
499   Обновляет Result операцией |= с SymbolRef::SF_Exported
501 Если (ESym->getVisibility() == ELF::STV_HIDDEN)
502   Обновляет Result операцией |= с SymbolRef::SF_Hidden
504 Возвращает Result
```

<a id="sym-1931369"></a>

## llvm::object::ELFObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 509 · function

```
section_iterator llvm::object::ELFObjectFile::getSymbolSection(const Elf_Sym * ESym) const
```

AST · строки 509–521

```
510 Объявляет — ErrorOr<const Elf_Shdr *> ESecOrErr = EF.getSection(ESym);
511 Если (std::error_code EC = ESecOrErr.getError())
512   Вызывает report_fatal_error(EC.message())
514 Объявляет — const Elf_Shdr *ESec = *ESecOrErr;
515 Если (!ESec)
516   Возвращает section_end()
518 Объявляет — DataRefImpl Sec;
519 Записывает в Sec.p значение reinterpret_cast<intptr_t>(ESec)
520 Возвращает section_iterator(SectionRef(Sec, this))
```

<a id="sym-1931370"></a>

## llvm::object::ELFObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 525 · function

```
std::error_code llvm::object::ELFObjectFile::getSymbolSection(DataRefImpl Symb,section_iterator & Res) const
```

AST · строки 525–529

```
527 Записывает в Res значение getSymbolSection(getSymbol(Symb))
528 Возвращает std::error_code()
```

<a id="sym-1931371"></a>

## llvm::object::ELFObjectFile::moveSectionNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 532 · function

```
void llvm::object::ELFObjectFile::moveSectionNext(DataRefImpl & Sec) const
```

AST · строки 532–535

```
533 Объявляет — const Elf_Shdr *ESec = toELFShdrIter(Sec);
534 Записывает в Sec значение toDRI(++ESec)
```

<a id="sym-1931372"></a>

## llvm::object::ELFObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 538 · function

```
std::error_code llvm::object::ELFObjectFile::getSectionName(DataRefImpl Sec,StringRef & Result) const
```

AST · строки 538–545

```
540 Объявляет — ErrorOr<StringRef> Name = EF.getSectionName(&*toELFShdrIter(Sec));
541 Если (!Name)
542   Возвращает Name.getError()
543 Записывает в Result значение *Name
544 Возвращает std::error_code()
```

<a id="sym-1931373"></a>

## llvm::object::ELFObjectFile::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 548 · function

```
uint64_t llvm::object::ELFObjectFile::getSectionAddress(DataRefImpl Sec) const
```

AST · строки 548–550

```
549 Возвращает toELFShdrIter(Sec)->sh_addr
```

<a id="sym-1931374"></a>

## llvm::object::ELFObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 553 · function

```
uint64_t llvm::object::ELFObjectFile::getSectionSize(DataRefImpl Sec) const
```

AST · строки 553–555

```
554 Возвращает toELFShdrIter(Sec)->sh_size
```

<a id="sym-1931375"></a>

## llvm::object::ELFObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 559 · function

```
std::error_code llvm::object::ELFObjectFile::getSectionContents(DataRefImpl Sec,StringRef & Result) const
```

AST · строки 559–564

```
561 Объявляет — const Elf_Shdr *EShdr = toELFShdrIter(Sec);
562 Записывает в Result значение StringRef((const char *)base() + EShdr->sh_offset, EShdr->sh_size)
563 Возвращает std::error_code()
```

<a id="sym-1931376"></a>

## llvm::object::ELFObjectFile::getSectionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 567 · function

```
uint64_t llvm::object::ELFObjectFile::getSectionAlignment(DataRefImpl Sec) const
```

AST · строки 567–569

```
568 Возвращает toELFShdrIter(Sec)->sh_addralign
```

<a id="sym-1931377"></a>

## llvm::object::ELFObjectFile::isSectionText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 572 · function

```
bool llvm::object::ELFObjectFile::isSectionText(DataRefImpl Sec) const
```

AST · строки 572–574

```
573 Возвращает toELFShdrIter(Sec)->sh_flags & ELF::SHF_EXECINSTR
```

<a id="sym-1931378"></a>

## llvm::object::ELFObjectFile::isSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 577 · function

```
bool llvm::object::ELFObjectFile::isSectionData(DataRefImpl Sec) const
```

AST · строки 577–581

```
578 Объявляет — const Elf_Shdr *EShdr = toELFShdrIter(Sec);
579 Возвращает EShdr->sh_flags & (ELF::SHF_ALLOC | ELF::SHF_WRITE) && EShdr->sh_type == ELF::SHT_PROGBITS
```

<a id="sym-1931379"></a>

## llvm::object::ELFObjectFile::isSectionBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 584 · function

```
bool llvm::object::ELFObjectFile::isSectionBSS(DataRefImpl Sec) const
```

AST · строки 584–588

```
585 Объявляет — const Elf_Shdr *EShdr = toELFShdrIter(Sec);
586 Возвращает EShdr->sh_flags & (ELF::SHF_ALLOC | ELF::SHF_WRITE) && EShdr->sh_type == ELF::SHT_NOBITS
```

<a id="sym-1931380"></a>

## llvm::object::ELFObjectFile::isSectionVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 591 · function

```
bool llvm::object::ELFObjectFile::isSectionVirtual(DataRefImpl Sec) const
```

AST · строки 591–593

```
592 Возвращает toELFShdrIter(Sec)->sh_type == ELF::SHT_NOBITS
```

<a id="sym-1931381"></a>

## llvm::object::ELFObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 597 · function

```
relocation_iterator llvm::object::ELFObjectFile::section_rel_begin(DataRefImpl Sec) const
```

AST · строки 597–619

```
598 Объявляет — DataRefImpl RelData;
599 Объявляет — uintptr_t SHT = reinterpret_cast<uintptr_t>(EF.section_begin());
600 Записывает в RelData.d.a значение (Sec.p - SHT) / EF.getHeader()->e_shentsize
601 Записывает в RelData.d.b значение 0
603 Объявляет — const Elf_Shdr *S = reinterpret_cast<const Elf_Shdr *>(Sec.p);
604 Если (S->sh_type != ELF::SHT_RELA && S->sh_type != ELF::SHT_REL)
605   Возвращает relocation_iterator(RelocationRef(RelData, this))
607 Объявляет — const Elf_Shdr *RelSec = getRelSection(RelData);
608 Объявляет — ErrorOr<const Elf_Shdr *> SymSecOrErr = EF.getSection(RelSec->sh_link);
609 Если (std::error_code EC = SymSecOrErr.getError())
610   Вызывает report_fatal_error(EC.message())
611 Объявляет — const Elf_Shdr *SymSec = *SymSecOrErr;
612 Объявляет — uint32_t SymSecType = SymSec->sh_type;
613 Если (SymSecType != ELF::SHT_SYMTAB && SymSecType != ELF::SHT_DYNSYM)
614   Вызывает report_fatal_error("Invalid symbol table section type!")
615 Если (SymSecType == ELF::SHT_DYNSYM)
616   Записывает в RelData.d.b значение 1
618 Возвращает relocation_iterator(RelocationRef(RelData, this))
```

<a id="sym-1931382"></a>

## llvm::object::ELFObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 623 · function

```
relocation_iterator llvm::object::ELFObjectFile::section_rel_end(DataRefImpl Sec) const
```

AST · строки 623–631

```
624 Объявляет — const Elf_Shdr *S = reinterpret_cast<const Elf_Shdr *>(Sec.p);
625 Объявляет — relocation_iterator Begin = section_rel_begin(Sec);
626 Если (S->sh_type != ELF::SHT_RELA && S->sh_type != ELF::SHT_REL)
627   Возвращает Begin
628 Объявляет — DataRefImpl RelData = Begin->getRawDataRefImpl();
629 Обновляет RelData.d.b операцией += с (S->sh_size / S->sh_entsize) << 1
630 Возвращает relocation_iterator(RelocationRef(RelData, this))
```

<a id="sym-1931383"></a>

## llvm::object::ELFObjectFile::getRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 635 · function

```
section_iterator llvm::object::ELFObjectFile::getRelocatedSection(DataRefImpl Sec) const
```

AST · строки 635–648

```
636 Если (EF.getHeader()->e_type != ELF::ET_REL)
637   Возвращает section_end()
639 Объявляет — const Elf_Shdr *EShdr = toELFShdrIter(Sec);
640 Объявляет — uintX_t Type = EShdr->sh_type;
641 Если (Type != ELF::SHT_REL && Type != ELF::SHT_RELA)
642   Возвращает section_end()
644 Объявляет — ErrorOr<const Elf_Shdr *> R = EF.getSection(EShdr->sh_info);
645 Если (std::error_code EC = R.getError())
646   Вызывает report_fatal_error(EC.message())
647 Возвращает section_iterator(SectionRef(toDRI(*R), this))
```

<a id="sym-1931384"></a>

## llvm::object::ELFObjectFile::moveRelocationNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 652 · function

```
void llvm::object::ELFObjectFile::moveRelocationNext(DataRefImpl & Rel) const
```

AST · строки 652–654

```
653 Обновляет Rel.d.b операцией += с 2
```

<a id="sym-1931385"></a>

## llvm::object::ELFObjectFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 658 · function

```
symbol_iterator llvm::object::ELFObjectFile::getRelocationSymbol(DataRefImpl Rel) const
```

AST · строки 658–675

```
659 Объявляет — uint32_t symbolIdx;
660 Объявляет — const Elf_Shdr *sec = getRelSection(Rel);
661 Если (sec->sh_type == ELF::SHT_REL)
662   Записывает в symbolIdx значение getRel(Rel)->getSymbol(EF.isMips64EL())
663 Иначе
664   Записывает в symbolIdx значение getRela(Rel)->getSymbol(EF.isMips64EL())
665 Если (!symbolIdx)
666   Возвращает symbol_end()
668 Объявляет — bool IsDyn = Rel.d.b & 1;
669 Объявляет — DataRefImpl SymbolData;
670 Если (IsDyn)
671   Записывает в SymbolData значение toDRI(EF.getDotDynSymSec(), symbolIdx)
672 Иначе
673   Записывает в SymbolData значение toDRI(EF.getDotSymtabSec(), symbolIdx)
674 Возвращает symbol_iterator(SymbolRef(SymbolData, this))
```

<a id="sym-1931386"></a>

## llvm::object::ELFObjectFile::getRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 678 · function

```
uint64_t llvm::object::ELFObjectFile::getRelocationOffset(DataRefImpl Rel) const
```

AST · строки 678–686

```
679 Вызывает assert(EF.getHeader()->e_type == ELF::ET_REL && "Only relocatable object files have relocation offsets")
681 Объявляет — const Elf_Shdr *sec = getRelSection(Rel);
682 Если (sec->sh_type == ELF::SHT_REL)
683   Возвращает getRel(Rel)->r_offset
685 Возвращает getRela(Rel)->r_offset
```

<a id="sym-1931387"></a>

## llvm::object::ELFObjectFile::getRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 689 · function

```
uint64_t llvm::object::ELFObjectFile::getRelocationType(DataRefImpl Rel) const
```

AST · строки 689–695

```
690 Объявляет — const Elf_Shdr *sec = getRelSection(Rel);
691 Если (sec->sh_type == ELF::SHT_REL)
692   Возвращает getRel(Rel)->getType(EF.isMips64EL())
693 Иначе
694   Возвращает getRela(Rel)->getType(EF.isMips64EL())
```

<a id="sym-1931388"></a>

## llvm::object::ELFObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 698 · function

```
StringRef llvm::object::ELFObjectFile::getRelocationTypeName(uint32_t Type) const
```

AST · строки 698–700

```
699 Возвращает getELFRelocationTypeName(EF.getHeader()->e_machine, Type)
```

<a id="sym-1931389"></a>

## llvm::object::ELFObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 703 · function

```
void llvm::object::ELFObjectFile::getRelocationTypeName(DataRefImpl Rel,SmallVectorImpl<char> & Result) const
```

AST · строки 703–707

```
705 Объявляет — uint32_t type = getRelocationType(Rel);
706 Вызывает EF.getRelocationTypeName(type, Result)
```

<a id="sym-1931390"></a>

## llvm::object::ELFObjectFile::getRelocationAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 711 · function

```
ErrorOr<int64_t> llvm::object::ELFObjectFile::getRelocationAddend(DataRefImpl Rel) const
```

AST · строки 711–715

```
712 Если (getRelSection(Rel)->sh_type != ELF::SHT_RELA)
713   Возвращает object_error::parse_failed
714 Возвращает (int64_t)getRela(Rel)->r_addend
```

<a id="sym-1931391"></a>

## llvm::object::ELFObjectFile::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 719 · function

```
const typename ELFFile<ELFT>::Elf_Sym * llvm::object::ELFObjectFile::getSymbol(DataRefImpl Symb) const
```

AST · строки 719–721

```
720 Возвращает &*toELFSymIter(Symb)
```

<a id="sym-1931392"></a>

## llvm::object::ELFObjectFile::getRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 725 · function

```
const typename ELFObjectFile<ELFT>::Elf_Rel * llvm::object::ELFObjectFile::getRel(DataRefImpl Rel) const
```

AST · строки 725–728

```
726 Вызывает assert(getRelSection(Rel)->sh_type == ELF::SHT_REL)
727 Возвращает EF.template getEntry<Elf_Rel>(Rel.d.a, Rel.d.b >> 1)
```

<a id="sym-1931393"></a>

## llvm::object::ELFObjectFile::getRela

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 732 · function

```
const typename ELFObjectFile<ELFT>::Elf_Rela * llvm::object::ELFObjectFile::getRela(DataRefImpl Rela) const
```

AST · строки 732–735

```
733 Вызывает assert(getRelSection(Rela)->sh_type == ELF::SHT_RELA)
734 Возвращает EF.template getEntry<Elf_Rela>(Rela.d.a, Rela.d.b >> 1)
```

<a id="sym-1931394"></a>

## llvm::object::ELFObjectFile::ELFObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 738 · function

```
llvm::object::ELFObjectFile::ELFObjectFile(MemoryBufferRef Object,std::error_code & EC)
```

AST · строки 738–744

```
739 Инициализирует — : ELFObjectFileBase( getELFType(static_cast<endianness>(ELFT::TargetEndianness) == support::little, ELFT::Is64Bits), Object), EF(Data.getBuffer(), EC)
744 Пустое тело функции.
```

<a id="sym-1931395"></a>

## llvm::object::ELFObjectFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 747 · function

```
basic_symbol_iterator llvm::object::ELFObjectFile::symbol_begin_impl() const
```

AST · строки 747–750

```
748 Объявляет — DataRefImpl Sym = toDRI(EF.getDotSymtabSec(), 0);
749 Возвращает basic_symbol_iterator(SymbolRef(Sym, this))
```

<a id="sym-1931396"></a>

## llvm::object::ELFObjectFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 753 · function

```
basic_symbol_iterator llvm::object::ELFObjectFile::symbol_end_impl() const
```

AST · строки 753–759

```
754 Объявляет — const Elf_Shdr *SymTab = EF.getDotSymtabSec();
755 Если (!SymTab)
756   Возвращает symbol_begin_impl()
757 Объявляет — DataRefImpl Sym = toDRI(SymTab, SymTab->sh_size / sizeof(Elf_Sym));
758 Возвращает basic_symbol_iterator(SymbolRef(Sym, this))
```

<a id="sym-1931397"></a>

## llvm::object::ELFObjectFile::dynamic_symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 762 · function

```
elf_symbol_iterator llvm::object::ELFObjectFile::dynamic_symbol_begin() const
```

AST · строки 762–765

```
763 Объявляет — DataRefImpl Sym = toDRI(EF.getDotDynSymSec(), 0);
764 Возвращает symbol_iterator(SymbolRef(Sym, this))
```

<a id="sym-1931398"></a>

## llvm::object::ELFObjectFile::dynamic_symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 768 · function

```
elf_symbol_iterator llvm::object::ELFObjectFile::dynamic_symbol_end() const
```

AST · строки 768–772

```
769 Объявляет — const Elf_Shdr *SymTab = EF.getDotDynSymSec();
770 Объявляет — DataRefImpl Sym = toDRI(SymTab, SymTab->sh_size / sizeof(Elf_Sym));
771 Возвращает basic_symbol_iterator(SymbolRef(Sym, this))
```

<a id="sym-1931399"></a>

## llvm::object::ELFObjectFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 775 · function

```
section_iterator llvm::object::ELFObjectFile::section_begin() const
```

AST · строки 775–777

```
776 Возвращает section_iterator(SectionRef(toDRI(EF.section_begin()), this))
```

<a id="sym-1931400"></a>

## llvm::object::ELFObjectFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 780 · function

```
section_iterator llvm::object::ELFObjectFile::section_end() const
```

AST · строки 780–782

```
781 Возвращает section_iterator(SectionRef(toDRI(EF.section_end()), this))
```

<a id="sym-1931401"></a>

## llvm::object::ELFObjectFile::getLoadName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 785 · function

```
StringRef llvm::object::ELFObjectFile::getLoadName() const
```

AST · строки 785–795

```
786 Объявляет — Elf_Dyn_Iter DI = EF.dynamic_table_begin();
787 Объявляет — Elf_Dyn_Iter DE = EF.dynamic_table_end();
789 Цикл с условием — while (DI != DE && DI->getTag() != ELF::DT_SONAME)
790   Операция — ++DI
792 Если (DI != DE)
793   Возвращает EF.getDynamicString(DI->getVal())
794 Возвращает ""
```

<a id="sym-1931402"></a>

## llvm::object::ELFObjectFile::getBytesInAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 798 · function

```
uint8_t llvm::object::ELFObjectFile::getBytesInAddress() const
```

Выбирает возвращаемое выражение по условию ELFT::Is64Bits. При истинном условии вычисляется 8, при ложном — 4.

AST · строки 798–800

```
799 Возвращает ELFT::Is64Bits ? 8 : 4
```

<a id="sym-1931403"></a>

## llvm::object::ELFObjectFile::getFileFormatName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 803 · function

```
StringRef llvm::object::ELFObjectFile::getFileFormatName() const
```

AST · строки 803–849

```
804 Объявляет — bool IsLittleEndian = ELFT::TargetEndianness == support::little;
805 Выбор ветви — switch (EF.getHeader()->e_ident[ELF::EI_CLASS])
806   Ветка ELF::ELFCLASS32
807     Выбор ветви — switch (EF.getHeader()->e_machine)
808       Ветка ELF::EM_386
809         Возвращает "ELF32-i386"
810       Ветка ELF::EM_X86_64
811         Возвращает "ELF32-x86-64"
812       Ветка ELF::EM_ARM
813         Возвращает (IsLittleEndian ? "ELF32-arm-little" : "ELF32-arm-big")
814       Ветка ELF::EM_HEXAGON
815         Возвращает "ELF32-hexagon"
816       Ветка ELF::EM_MIPS
817         Возвращает "ELF32-mips"
818       Ветка ELF::EM_PPC
819         Возвращает "ELF32-ppc"
820       Ветка ELF::EM_SPARC
821       Ветка ELF::EM_SPARC32PLUS
822         Возвращает "ELF32-sparc"
823       Ветка default
824         Возвращает "ELF32-unknown"
826   Ветка ELF::ELFCLASS64
827     Выбор ветви — switch (EF.getHeader()->e_machine)
828       Ветка ELF::EM_386
829         Возвращает "ELF64-i386"
830       Ветка ELF::EM_X86_64
831         Возвращает "ELF64-x86-64"
832       Ветка ELF::EM_AARCH64
833         Возвращает (IsLittleEndian ? "ELF64-aarch64-little" : "ELF64-aarch64-big")
834       Ветка ELF::EM_PPC64
835         Возвращает "ELF64-ppc64"
836       Ветка ELF::EM_S390
837         Возвращает "ELF64-s390"
838       Ветка ELF::EM_SPARCV9
839         Возвращает "ELF64-sparc"
840       Ветка ELF::EM_MIPS
841         Возвращает "ELF64-mips"
842       Ветка default
843         Возвращает "ELF64-unknown"
845   Ветка default
847     Вызывает report_fatal_error("Invalid ELFCLASS!")
```

<a id="sym-1931404"></a>

## llvm::object::ELFObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 852 · function

```
unsigned llvm::object::ELFObjectFile::getArch() const
```

AST · строки 852–890

```
853 Объявляет — bool IsLittleEndian = ELFT::TargetEndianness == support::little;
854 Выбор ветви — switch (EF.getHeader()->e_machine)
855   Ветка ELF::EM_386
856     Возвращает Triple::x86
857   Ветка ELF::EM_X86_64
858     Возвращает Triple::x86_64
859   Ветка ELF::EM_AARCH64
860     Возвращает Triple::aarch64
861   Ветка ELF::EM_ARM
862     Возвращает Triple::arm
863   Ветка ELF::EM_HEXAGON
864     Возвращает Triple::hexagon
865   Ветка ELF::EM_MIPS
866     Выбор ветви — switch (EF.getHeader()->e_ident[ELF::EI_CLASS])
867       Ветка ELF::ELFCLASS32
868         Возвращает IsLittleEndian ? Triple::mipsel : Triple::mips
869       Ветка ELF::ELFCLASS64
870         Возвращает IsLittleEndian ? Triple::mips64el : Triple::mips64
871       Ветка default
872         Вызывает report_fatal_error("Invalid ELFCLASS!")
874   Ветка ELF::EM_PPC
875     Возвращает Triple::ppc
876   Ветка ELF::EM_PPC64
877     Возвращает IsLittleEndian ? Triple::ppc64le : Triple::ppc64
878   Ветка ELF::EM_S390
879     Возвращает Triple::systemz
881   Ветка ELF::EM_SPARC
882   Ветка ELF::EM_SPARC32PLUS
883     Возвращает IsLittleEndian ? Triple::sparcel : Triple::sparc
884   Ветка ELF::EM_SPARCV9
885     Возвращает Triple::sparcv9
887   Ветка default
888     Возвращает Triple::UnknownArch
```

<a id="sym-1931405"></a>

## llvm::object::ELFObjectFile::getDynamicSymbolIterators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 894 · function

```
ELFObjectFileBase::elf_symbol_iterator_range llvm::object::ELFObjectFile::getDynamicSymbolIterators() const
```

AST · строки 894–896

```
895 Возвращает make_range(dynamic_symbol_begin(), dynamic_symbol_end())
```

<a id="sym-1931406"></a>

## llvm::object::ELFObjectFile::isRelocatableObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFObjectFile.h, строка 898 · function

```
bool llvm::object::ELFObjectFile::isRelocatableObject() const
```

AST · строки 898–900

```
899 Возвращает EF.getHeader()->e_type == ELF::ET_REL
```

<a id="sym-1931407"></a>

## llvm::object::Elf_Shdr_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 97 · prototype

```
llvm::object::Elf_Shdr_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931408"></a>

## llvm::object::Elf_Shdr_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 112 · prototype

```
llvm::object::Elf_Shdr_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931409"></a>

## llvm::object::Elf_Shdr_Impl::getEntityCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 131 · function

```
unsigned llvm::object::Elf_Shdr_Impl::getEntityCount() const
```

AST · строки 131–135

```
132 Если (sh_entsize == 0)
133   Возвращает 0
134 Возвращает sh_size / sh_entsize
```

<a id="sym-1931410"></a>

## llvm::object::Elf_Sym_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 142 · prototype

```
llvm::object::Elf_Sym_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931411"></a>

## llvm::object::Elf_Sym_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 153 · prototype

```
llvm::object::Elf_Sym_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931412"></a>

## llvm::object::Elf_Sym_Impl::getBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 171 · function

```
unsigned char llvm::object::Elf_Sym_Impl::getBinding() const
```

AST · строки 171–171

```
171 Возвращает st_info >> 4
```

<a id="sym-1931413"></a>

## llvm::object::Elf_Sym_Impl::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 172 · function

```
unsigned char llvm::object::Elf_Sym_Impl::getType() const
```

AST · строки 172–172

```
172 Возвращает st_info & 0x0f
```

<a id="sym-1931414"></a>

## llvm::object::Elf_Sym_Impl::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 173 · function

```
uint64_t llvm::object::Elf_Sym_Impl::getValue() const
```

AST · строки 173–173

```
173 Возвращает st_value
```

<a id="sym-1931415"></a>

## llvm::object::Elf_Sym_Impl::setBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 174 · function

```
void llvm::object::Elf_Sym_Impl::setBinding(unsigned char b)
```

AST · строки 174–174

```
174 Вызывает setBindingAndType(b, getType())
```

<a id="sym-1931416"></a>

## llvm::object::Elf_Sym_Impl::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 175 · function

```
void llvm::object::Elf_Sym_Impl::setType(unsigned char t)
```

AST · строки 175–175

```
175 Вызывает setBindingAndType(getBinding(), t)
```

<a id="sym-1931417"></a>

## llvm::object::Elf_Sym_Impl::setBindingAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 176 · function

```
void llvm::object::Elf_Sym_Impl::setBindingAndType(unsigned char b,unsigned char t)
```

AST · строки 176–178

```
177 Записывает в st_info значение (b << 4) + (t & 0x0f)
```

<a id="sym-1931418"></a>

## llvm::object::Elf_Sym_Impl::getVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 185 · function

```
unsigned char llvm::object::Elf_Sym_Impl::getVisibility() const
```

AST · строки 185–185

```
185 Возвращает st_other & 0x3
```

<a id="sym-1931419"></a>

## llvm::object::Elf_Sym_Impl::setVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 186 · function

```
void llvm::object::Elf_Sym_Impl::setVisibility(unsigned char v)
```

AST · строки 186–189

```
187 Вызывает assert(v < 4 && "Invalid value for visibility")
188 Записывает в st_other значение (st_other & ~0x3) | v
```

<a id="sym-1931420"></a>

## llvm::object::Elf_Sym_Impl::isAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 191 · function

```
bool llvm::object::Elf_Sym_Impl::isAbsolute() const
```

Результат определяет оператор == для левого операнда st_shndx и правого операнда ELF::SHN_ABS.

AST · строки 191–191

```
191 Возвращает st_shndx == ELF::SHN_ABS
```

<a id="sym-1931421"></a>

## llvm::object::Elf_Sym_Impl::isCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 192 · function

```
bool llvm::object::Elf_Sym_Impl::isCommon() const
```

AST · строки 192–194

```
193 Возвращает getType() == ELF::STT_COMMON || st_shndx == ELF::SHN_COMMON
```

<a id="sym-1931422"></a>

## llvm::object::Elf_Sym_Impl::isDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 195 · function

```
bool llvm::object::Elf_Sym_Impl::isDefined() const
```

AST · строки 195–195

```
195 Возвращает !isUndefined()
```

<a id="sym-1931423"></a>

## llvm::object::Elf_Sym_Impl::isProcessorSpecific

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 196 · function

```
bool llvm::object::Elf_Sym_Impl::isProcessorSpecific() const
```

AST · строки 196–198

```
197 Возвращает st_shndx >= ELF::SHN_LOPROC && st_shndx <= ELF::SHN_HIPROC
```

<a id="sym-1931424"></a>

## llvm::object::Elf_Sym_Impl::isOSSpecific

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 199 · function

```
bool llvm::object::Elf_Sym_Impl::isOSSpecific() const
```

AST · строки 199–201

```
200 Возвращает st_shndx >= ELF::SHN_LOOS && st_shndx <= ELF::SHN_HIOS
```

<a id="sym-1931425"></a>

## llvm::object::Elf_Sym_Impl::isReserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 202 · function

```
bool llvm::object::Elf_Sym_Impl::isReserved() const
```

Результат определяет оператор >= для левого операнда st_shndx и правого операнда ELF::SHN_LORESERVE.

AST · строки 202–206

```
205 Возвращает st_shndx >= ELF::SHN_LORESERVE
```

<a id="sym-1931426"></a>

## llvm::object::Elf_Sym_Impl::isUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 207 · function

```
bool llvm::object::Elf_Sym_Impl::isUndefined() const
```

Результат определяет оператор == для левого операнда st_shndx и правого операнда ELF::SHN_UNDEF.

AST · строки 207–207

```
207 Возвращает st_shndx == ELF::SHN_UNDEF
```

<a id="sym-1931427"></a>

## llvm::object::Elf_Sym_Impl::isExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 208 · function

```
bool llvm::object::Elf_Sym_Impl::isExternal() const
```

AST · строки 208–210

```
209 Возвращает getBinding() != ELF::STB_LOCAL
```

<a id="sym-1931428"></a>

## llvm::object::Elf_Sym_Impl::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 212 · prototype

```
ErrorOr<StringRef> llvm::object::Elf_Sym_Impl::getName(StringRef StrTab) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931429)

<a id="sym-1931429"></a>

## llvm::object::Elf_Sym_Impl::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 216 · function

```
ErrorOr<StringRef> llvm::object::Elf_Sym_Impl::getName(StringRef StrTab) const
```

AST · строки 216–221

```
217 Объявляет — uint32_t Offset = this->st_name;
218 Если (Offset >= StrTab.size())
219   Возвращает object_error::parse_failed
220 Возвращает StringRef(StrTab.data() + Offset)
```

<a id="sym-1931430"></a>

## llvm::object::Elf_Versym_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 227 · prototype

```
llvm::object::Elf_Versym_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931431"></a>

## llvm::object::Elf_Verdef_Impl::getAux

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 248 · function

```
const Elf_Verdaux * llvm::object::Elf_Verdef_Impl::getAux() const
```

AST · строки 248–250

```
249 Возвращает reinterpret_cast<const Elf_Verdaux *>((const char *)this + vd_aux)
```

<a id="sym-1931432"></a>

## llvm::object::Elf_Verdaux_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 257 · prototype

```
llvm::object::Elf_Verdaux_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931433"></a>

## llvm::object::Elf_Verneed_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 266 · prototype

```
llvm::object::Elf_Verneed_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931434"></a>

## llvm::object::Elf_Vernaux_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 278 · prototype

```
llvm::object::Elf_Vernaux_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931435"></a>

## llvm::object::Elf_Dyn_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 292 · prototype

```
llvm::object::Elf_Dyn_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931436"></a>

## llvm::object::Elf_Dyn_Base::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 302 · prototype

```
llvm::object::Elf_Dyn_Base::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931437"></a>

## llvm::object::Elf_Dyn_Impl::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 315 · function

```
int64_t llvm::object::Elf_Dyn_Impl::getTag() const
```

AST · строки 315–315

```
315 Возвращает d_tag
```

<a id="sym-1931438"></a>

## llvm::object::Elf_Dyn_Impl::getVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 316 · function

```
uint64_t llvm::object::Elf_Dyn_Impl::getVal() const
```

AST · строки 316–316

```
316 Возвращает d_un.d_val
```

<a id="sym-1931439"></a>

## llvm::object::Elf_Dyn_Impl::getPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 317 · function

```
uint64_t llvm::object::Elf_Dyn_Impl::getPtr() const
```

AST · строки 317–317

```
317 Возвращает d_un.d_ptr
```

<a id="sym-1931440"></a>

## llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 325 · prototype

```
llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931441"></a>

## llvm::object::Elf_Rel_Impl::getRInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 329 · function

```
uint32_t llvm::object::Elf_Rel_Impl::getRInfo(bool isMips64EL) const
```

AST · строки 329–332

```
330 Вызывает assert(!isMips64EL)
331 Возвращает r_info
```

<a id="sym-1931442"></a>

## llvm::object::Elf_Rel_Impl::setRInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 333 · function

```
void llvm::object::Elf_Rel_Impl::setRInfo(uint32_t R,bool IsMips64EL)
```

AST · строки 333–336

```
334 Вызывает assert(!IsMips64EL)
335 Записывает в r_info значение R
```

<a id="sym-1931443"></a>

## llvm::object::Elf_Rel_Impl::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 340 · function

```
uint32_t llvm::object::Elf_Rel_Impl::getSymbol(bool isMips64EL) const
```

AST · строки 340–342

```
341 Возвращает this->getRInfo(isMips64EL) >> 8
```

<a id="sym-1931444"></a>

## llvm::object::Elf_Rel_Impl::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 343 · function

```
unsigned char llvm::object::Elf_Rel_Impl::getType(bool isMips64EL) const
```

AST · строки 343–345

```
344 Возвращает (unsigned char)(this->getRInfo(isMips64EL) & 0x0ff)
```

<a id="sym-1931445"></a>

## llvm::object::Elf_Rel_Impl::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 346 · function

```
void llvm::object::Elf_Rel_Impl::setSymbol(uint32_t s,bool IsMips64EL)
```

AST · строки 346–348

```
347 Вызывает setSymbolAndType(s, getType(), IsMips64EL)
```

<a id="sym-1931446"></a>

## llvm::object::Elf_Rel_Impl::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 349 · function

```
void llvm::object::Elf_Rel_Impl::setType(unsigned char t,bool IsMips64EL)
```

AST · строки 349–351

```
350 Вызывает setSymbolAndType(getSymbol(), t, IsMips64EL)
```

<a id="sym-1931447"></a>

## llvm::object::Elf_Rel_Impl::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 352 · function

```
void llvm::object::Elf_Rel_Impl::setSymbolAndType(uint32_t s,unsigned char t,bool IsMips64EL)
```

AST · строки 352–354

```
353 Вызывает this->setRInfo((s << 8) + t, IsMips64EL)
```

<a id="sym-1931448"></a>

## llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 360 · prototype

```
llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931449"></a>

## llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 366 · prototype

```
llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931450"></a>

## llvm::object::Elf_Rel_Impl::getRInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 370 · function

```
uint64_t llvm::object::Elf_Rel_Impl::getRInfo(bool isMips64EL) const
```

AST · строки 370–379

```
371 Объявляет — uint64_t t = r_info;
372 Если (!isMips64EL)
373   Возвращает t
377 Возвращает (t << 32) | ((t >> 8) & 0xff000000) | ((t >> 24) & 0x00ff0000) | ((t >> 40) & 0x0000ff00) | ((t >> 56) & 0x000000ff)
```

<a id="sym-1931451"></a>

## llvm::object::Elf_Rel_Impl::setRInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 380 · function

```
void llvm::object::Elf_Rel_Impl::setRInfo(uint64_t R,bool IsMips64EL)
```

AST · строки 380–386

```
381 Если (IsMips64EL)
382   Записывает в r_info значение (R >> 32) | ((R & 0xff000000) << 8) | ((R & 0x00ff0000) << 24) | ((R & 0x0000ff00) << 40) | ((R & 0x000000ff) << 56)
384 Иначе
385   Записывает в r_info значение R
```

<a id="sym-1931452"></a>

## llvm::object::Elf_Rel_Impl::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 390 · function

```
uint32_t llvm::object::Elf_Rel_Impl::getSymbol(bool isMips64EL) const
```

AST · строки 390–392

```
391 Возвращает (uint32_t)(this->getRInfo(isMips64EL) >> 32)
```

<a id="sym-1931453"></a>

## llvm::object::Elf_Rel_Impl::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 393 · function

```
uint32_t llvm::object::Elf_Rel_Impl::getType(bool isMips64EL) const
```

AST · строки 393–395

```
394 Возвращает (uint32_t)(this->getRInfo(isMips64EL) & 0xffffffffL)
```

<a id="sym-1931454"></a>

## llvm::object::Elf_Rel_Impl::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 396 · function

```
void llvm::object::Elf_Rel_Impl::setSymbol(uint32_t s,bool IsMips64EL)
```

AST · строки 396–398

```
397 Вызывает setSymbolAndType(s, getType(), IsMips64EL)
```

<a id="sym-1931455"></a>

## llvm::object::Elf_Rel_Impl::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 399 · function

```
void llvm::object::Elf_Rel_Impl::setType(uint32_t t,bool IsMips64EL)
```

AST · строки 399–401

```
400 Вызывает setSymbolAndType(getSymbol(), t, IsMips64EL)
```

<a id="sym-1931456"></a>

## llvm::object::Elf_Rel_Impl::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 402 · function

```
void llvm::object::Elf_Rel_Impl::setSymbolAndType(uint32_t s,uint32_t t,bool IsMips64EL)
```

AST · строки 402–404

```
403 Вызывает this->setRInfo(((uint64_t)s << 32) + (t & 0xffffffffL), IsMips64EL)
```

<a id="sym-1931457"></a>

## llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 410 · prototype

```
llvm::object::Elf_Rel_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931458"></a>

## llvm::object::Elf_Ehdr_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 416 · prototype

```
llvm::object::Elf_Ehdr_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931459"></a>

## llvm::object::Elf_Ehdr_Impl::checkMagic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 432 · function

```
bool llvm::object::Elf_Ehdr_Impl::checkMagic() const
```

AST · строки 432–434

```
433 Возвращает (memcmp(e_ident, ELF::ElfMagic, strlen(ELF::ElfMagic))) == 0
```

<a id="sym-1931460"></a>

## llvm::object::Elf_Ehdr_Impl::getFileClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 435 · function

```
unsigned char llvm::object::Elf_Ehdr_Impl::getFileClass() const
```

Возвращает результат индексирования e_ident значением ELF::EI_CLASS. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 435–435

```
435 Возвращает e_ident[ELF::EI_CLASS]
```

<a id="sym-1931461"></a>

## llvm::object::Elf_Ehdr_Impl::getDataEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 436 · function

```
unsigned char llvm::object::Elf_Ehdr_Impl::getDataEncoding() const
```

Возвращает результат индексирования e_ident значением ELF::EI_DATA. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 436–436

```
436 Возвращает e_ident[ELF::EI_DATA]
```

<a id="sym-1931462"></a>

## llvm::object::Elf_Phdr_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 443 · prototype

```
llvm::object::Elf_Phdr_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931463"></a>

## llvm::object::Elf_Phdr_Impl::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 456 · prototype

```
llvm::object::Elf_Phdr_Impl::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931464"></a>

## llvm::object::Elf_Hash_Impl::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 470 · prototype

```
llvm::object::Elf_Hash_Impl::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

<a id="sym-1931465"></a>

## llvm::object::Elf_Hash_Impl::buckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 474 · function

```
ArrayRef<Elf_Word> llvm::object::Elf_Hash_Impl::buckets() const
```

AST · строки 474–476

```
475 Возвращает ArrayRef<Elf_Word>(&nbucket + 2, &nbucket + 2 + nbucket)
```

<a id="sym-1931466"></a>

## llvm::object::Elf_Hash_Impl::chains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 478 · function

```
ArrayRef<Elf_Word> llvm::object::Elf_Hash_Impl::chains() const
```

AST · строки 478–481

```
479 Возвращает ArrayRef<Elf_Word>(&nbucket + 2 + nbucket, &nbucket + 2 + nbucket + nchain)
```

<a id="sym-1931467"></a>

## llvm::object::Elf_Mips_RegInfo::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 490 · prototype

```
llvm::object::Elf_Mips_RegInfo::LLVM_ELF_IMPORT_TYPES(TargetEndianness,false)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931468"></a>

## llvm::object::Elf_Mips_RegInfo::LLVM_ELF_IMPORT_TYPES

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 498 · prototype

```
llvm::object::Elf_Mips_RegInfo::LLVM_ELF_IMPORT_TYPES(TargetEndianness,true)
```

[Одноимённые определения макроса](macros.md#macro-1526)

<a id="sym-1931469"></a>

## llvm::object::Elf_Mips_Options::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 507 · prototype

```
llvm::object::Elf_Mips_Options::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

Комментарий исходника

```
.MIPS.options section
```

<a id="sym-1931470"></a>

## llvm::object::Elf_Mips_Options::getRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 514 · function

```
const Elf_Mips_RegInfo<ELFT> & llvm::object::Elf_Mips_Options::getRegInfo() const
```

Границы Ctags · строки 514–518

```
515 Вызывает assert(kind == llvm::ELF::ODK_REGINFO)
516 Возвращает *reinterpret_cast<const Elf_Mips_RegInfo<ELFT> *>( (const uint8_t *)this + sizeof(Elf_Mips_Options))
```

<a id="sym-1931471"></a>

## llvm::object::Elf_Mips_ABIFlags::LLVM_ELF_IMPORT_TYPES_ELFT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFTypes.h, строка 523 · prototype

```
llvm::object::Elf_Mips_ABIFlags::LLVM_ELF_IMPORT_TYPES_ELFT(ELFT)
```

[Одноимённые определения макроса](macros.md#macro-1527)

Комментарий исходника

```
.MIPS.abiflags section content
```

<a id="sym-1931472"></a>

## llvm::ELFYAML::Section::Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 103 · function

```
llvm::ELFYAML::Section::Section(SectionKind Kind)
```

AST · строки 103–103

```
103 Инициализирует — : Kind(Kind)
103 Пустое тело функции.
```

<a id="sym-1931473"></a>

## llvm::ELFYAML::Section::~Section

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 104 · prototype

```
llvm::ELFYAML::Section::~Section()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931474"></a>

## llvm::ELFYAML::RawContentSection::RawContentSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 109 · function

```
llvm::ELFYAML::RawContentSection::RawContentSection()
```

AST · строки 109–109

```
109 Инициализирует — : Section(SectionKind::RawContent)
109 Пустое тело функции.
```

<a id="sym-1931475"></a>

## llvm::ELFYAML::RawContentSection::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 110 · function

```
bool llvm::ELFYAML::RawContentSection::classof(const Section * S)
```

Результат определяет оператор == для левого операнда S->Kind и правого операнда SectionKind::RawContent.

AST · строки 110–112

```
111 Возвращает S->Kind == SectionKind::RawContent
```

<a id="sym-1931476"></a>

## llvm::ELFYAML::NoBitsSection::NoBitsSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 117 · function

```
llvm::ELFYAML::NoBitsSection::NoBitsSection()
```

AST · строки 117–117

```
117 Инициализирует — : Section(SectionKind::NoBits)
117 Пустое тело функции.
```

<a id="sym-1931477"></a>

## llvm::ELFYAML::NoBitsSection::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 118 · function

```
bool llvm::ELFYAML::NoBitsSection::classof(const Section * S)
```

Результат определяет оператор == для левого операнда S->Kind и правого операнда SectionKind::NoBits.

AST · строки 118–120

```
119 Возвращает S->Kind == SectionKind::NoBits
```

<a id="sym-1931478"></a>

## llvm::ELFYAML::Group::Group

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 127 · function

```
llvm::ELFYAML::Group::Group()
```

AST · строки 127–127

```
127 Инициализирует — : Section(SectionKind::Group)
127 Пустое тело функции.
```

<a id="sym-1931479"></a>

## llvm::ELFYAML::Group::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 128 · function

```
bool llvm::ELFYAML::Group::classof(const Section * S)
```

Результат определяет оператор == для левого операнда S->Kind и правого операнда SectionKind::Group.

AST · строки 128–130

```
129 Возвращает S->Kind == SectionKind::Group
```

<a id="sym-1931480"></a>

## llvm::ELFYAML::RelocationSection::RelocationSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 141 · function

```
llvm::ELFYAML::RelocationSection::RelocationSection()
```

AST · строки 141–141

```
141 Инициализирует — : Section(SectionKind::Relocation)
141 Пустое тело функции.
```

<a id="sym-1931481"></a>

## llvm::ELFYAML::RelocationSection::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 142 · function

```
bool llvm::ELFYAML::RelocationSection::classof(const Section * S)
```

Результат определяет оператор == для левого операнда S->Kind и правого операнда SectionKind::Relocation.

AST · строки 142–144

```
143 Возвращает S->Kind == SectionKind::Relocation
```

<a id="sym-1931482"></a>

## llvm::ELFYAML::MipsABIFlags::MipsABIFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 160 · function

```
llvm::ELFYAML::MipsABIFlags::MipsABIFlags()
```

AST · строки 160–160

```
160 Инициализирует — : Section(SectionKind::MipsABIFlags)
160 Пустое тело функции.
```

<a id="sym-1931483"></a>

## llvm::ELFYAML::MipsABIFlags::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 161 · function

```
bool llvm::ELFYAML::MipsABIFlags::classof(const Section * S)
```

Результат определяет оператор == для левого операнда S->Kind и правого операнда SectionKind::MipsABIFlags.

AST · строки 161–163

```
162 Возвращает S->Kind == SectionKind::MipsABIFlags
```

<a id="sym-1931484"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 189 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_ET & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931485"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 194 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_EM & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931486"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 199 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_ELFCLASS & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931487"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 204 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_ELFDATA & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931488"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 209 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_ELFOSABI & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931489"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 214 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,ELFYAML::ELF_EF & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931490"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 219 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_SHT & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931491"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 224 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,ELFYAML::ELF_SHF & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931492"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 229 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_STT & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931493"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 234 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_STV & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931494"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 239 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,ELFYAML::ELF_STO & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931495"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 244 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_REL & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931496"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 249 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::ELF_RSS & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931497"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 254 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::MIPS_AFL_REG & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931498"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 259 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::MIPS_ABI_FP & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931499"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 264 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::MIPS_AFL_EXT & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931500"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 269 · prototype

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(IO & IO,ELFYAML::MIPS_ISA & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931501"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 274 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,ELFYAML::MIPS_AFL_ASE & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931502"></a>

## llvm::yaml::ScalarBitSetTraits::bitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 279 · prototype

```
void llvm::yaml::ScalarBitSetTraits::bitset(IO & IO,ELFYAML::MIPS_AFL_FLAGS1 & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931503"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 284 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::FileHeader & FileHdr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931504"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 289 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::Symbol & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931505"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 294 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::LocalGlobalWeakSymbols & Symbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931506"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 298 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::Relocation & Rel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931507"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 303 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,std::unique_ptr<ELFYAML::Section> & Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931508"></a>

## llvm::yaml::MappingTraits::validate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 304 · prototype

```
StringRef llvm::yaml::MappingTraits::validate(IO & io,std::unique_ptr<ELFYAML::Section> & Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931509"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 309 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::Object & Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931510"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ELFYAML.h, строка 313 · prototype

```
void llvm::yaml::MappingTraits::mapping(IO & IO,ELFYAML::SectionOrType & sectionOrType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931511"></a>

## llvm::object::object_category

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Error.h, строка 22 · prototype

```
const std::error_category & llvm::object::object_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931512"></a>

## llvm::object::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Error.h, строка 38 · function

```
std::error_code llvm::object::make_error_code(object_error e)
```

AST · строки 38–40

```
39 Возвращает std::error_code(static_cast<int>(e), object_category())
```

<a id="sym-1931513"></a>

## llvm::object::IRObjectFile::IRObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 33 · prototype

```
llvm::object::IRObjectFile::IRObjectFile(MemoryBufferRef Object,std::unique_ptr<Module> M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931514"></a>

## llvm::object::IRObjectFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 35 · prototype

```
void llvm::object::IRObjectFile::moveSymbolNext(DataRefImpl & Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931515"></a>

## llvm::object::IRObjectFile::printSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 36 · prototype

```
std::error_code llvm::object::IRObjectFile::printSymbolName(raw_ostream & OS,DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931516"></a>

## llvm::object::IRObjectFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 38 · prototype

```
uint32_t llvm::object::IRObjectFile::getSymbolFlags(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931517"></a>

## llvm::object::IRObjectFile::getSymbolGV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 39 · prototype

```
GlobalValue * llvm::object::IRObjectFile::getSymbolGV(DataRefImpl Symb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931518"></a>

## llvm::object::IRObjectFile::getSymbolGV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 40 · function

```
const GlobalValue * llvm::object::IRObjectFile::getSymbolGV(DataRefImpl Symb) const
```

AST · строки 40–42

```
41 Возвращает const_cast<IRObjectFile *>(this)->getSymbolGV(Symb)
```

<a id="sym-1931519"></a>

## llvm::object::IRObjectFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 43 · prototype

```
basic_symbol_iterator llvm::object::IRObjectFile::symbol_begin_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931520"></a>

## llvm::object::IRObjectFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 44 · prototype

```
basic_symbol_iterator llvm::object::IRObjectFile::symbol_end_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931521"></a>

## llvm::object::IRObjectFile::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 46 · function

```
const Module & llvm::object::IRObjectFile::getModule() const
```

Границы Ctags · строки 46–48

```
47 Возвращает const_cast<IRObjectFile*>(this)->getModule()
```

<a id="sym-1931522"></a>

## llvm::object::IRObjectFile::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 49 · function

```
Module & llvm::object::IRObjectFile::getModule()
```

Границы Ctags · строки 49–51

```
50 Возвращает *M
```

<a id="sym-1931523"></a>

## llvm::object::IRObjectFile::takeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 52 · prototype

```
std::unique_ptr<Module> llvm::object::IRObjectFile::takeModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931524"></a>

## llvm::object::IRObjectFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 54 · function

```
bool llvm::object::IRObjectFile::classof(const Binary * v)
```

Возвращает результат v->isIR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает v->isIR()
```

<a id="sym-1931525"></a>

## llvm::object::IRObjectFile::findBitcodeInObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 60 · prototype

```
ErrorOr<MemoryBufferRef> llvm::object::IRObjectFile::findBitcodeInObject(const ObjectFile & Obj)
```

Комментарий исходника

```
\brief Finds and returns bitcode embedded in the given object file, or an
error code if not found.
```

<a id="sym-1931526"></a>

## llvm::object::IRObjectFile::findBitcodeInMemBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 66 · prototype

```
ErrorOr<MemoryBufferRef> llvm::object::IRObjectFile::findBitcodeInMemBuffer(MemoryBufferRef Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931527"></a>

## llvm::object::IRObjectFile::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/IRObjectFile.h, строка 68 · prototype

```
ErrorOr<std::unique_ptr<IRObjectFile>> llvm::object::IRObjectFile::create(MemoryBufferRef Object,LLVMContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931528"></a>

## llvm::object::DiceRef::DiceRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 34 · function

```
llvm::object::DiceRef::DiceRef()
```

AST · строки 34–34

```
34 Инициализирует — : OwningObject(nullptr)
34 Пустое тело функции.
```

<a id="sym-1931529"></a>

## llvm::object::DiceRef::DiceRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 36 · prototype

```
llvm::object::DiceRef::DiceRef(DataRefImpl DiceP,const ObjectFile * Owner)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931706)

<a id="sym-1931530"></a>

## llvm::object::DiceRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 38 · prototype

```
bool llvm::object::DiceRef::operator ==(const DiceRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931707)

<a id="sym-1931531"></a>

## llvm::object::DiceRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 39 · prototype

```
bool llvm::object::DiceRef::operator <(const DiceRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931708)

<a id="sym-1931532"></a>

## llvm::object::DiceRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 41 · prototype

```
void llvm::object::DiceRef::moveNext()
```

[Разбор связанной реализации](symbols-1932.md#sym-1931709)

<a id="sym-1931533"></a>

## llvm::object::DiceRef::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 43 · prototype

```
std::error_code llvm::object::DiceRef::getOffset(uint32_t & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931710)

<a id="sym-1931534"></a>

## llvm::object::DiceRef::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 44 · prototype

```
std::error_code llvm::object::DiceRef::getLength(uint16_t & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931711)

<a id="sym-1931535"></a>

## llvm::object::DiceRef::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 45 · prototype

```
std::error_code llvm::object::DiceRef::getKind(uint16_t & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931712)

<a id="sym-1931536"></a>

## llvm::object::DiceRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 47 · prototype

```
DataRefImpl llvm::object::DiceRef::getRawDataRefImpl() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931713)

<a id="sym-1931537"></a>

## llvm::object::DiceRef::getObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 48 · prototype

```
const ObjectFile * llvm::object::DiceRef::getObjectFile() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931714)

<a id="sym-1931538"></a>

## llvm::object::ExportEntry::ExportEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 59 · prototype

```
llvm::object::ExportEntry::ExportEntry(ArrayRef<uint8_t> Trie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931539"></a>

## llvm::object::ExportEntry::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 61 · prototype

```
StringRef llvm::object::ExportEntry::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931540"></a>

## llvm::object::ExportEntry::flags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 62 · prototype

```
uint64_t llvm::object::ExportEntry::flags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931541"></a>

## llvm::object::ExportEntry::address

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 63 · prototype

```
uint64_t llvm::object::ExportEntry::address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931542"></a>

## llvm::object::ExportEntry::other

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 64 · prototype

```
uint64_t llvm::object::ExportEntry::other() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931543"></a>

## llvm::object::ExportEntry::otherName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 65 · prototype

```
StringRef llvm::object::ExportEntry::otherName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931544"></a>

## llvm::object::ExportEntry::nodeOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 66 · prototype

```
uint32_t llvm::object::ExportEntry::nodeOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931545"></a>

## llvm::object::ExportEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 68 · prototype

```
bool llvm::object::ExportEntry::operator ==(const ExportEntry &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931546"></a>

## llvm::object::ExportEntry::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 70 · prototype

```
void llvm::object::ExportEntry::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931547"></a>

## llvm::object::ExportEntry::moveToFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 74 · prototype

```
void llvm::object::ExportEntry::moveToFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931548"></a>

## llvm::object::ExportEntry::moveToEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 75 · prototype

```
void llvm::object::ExportEntry::moveToEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931549"></a>

## llvm::object::ExportEntry::readULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 76 · prototype

```
uint64_t llvm::object::ExportEntry::readULEB128(const uint8_t * & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931550"></a>

## llvm::object::ExportEntry::pushDownUntilBottom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 77 · prototype

```
void llvm::object::ExportEntry::pushDownUntilBottom()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931551"></a>

## llvm::object::ExportEntry::pushNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 78 · prototype

```
void llvm::object::ExportEntry::pushNode(uint64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931552"></a>

## llvm::object::ExportEntry::NodeState::NodeState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 82 · prototype

```
llvm::object::ExportEntry::NodeState::NodeState(const uint8_t * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931553"></a>

## llvm::object::MachORebaseEntry::MachORebaseEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 110 · prototype

```
llvm::object::MachORebaseEntry::MachORebaseEntry(ArrayRef<uint8_t> opcodes,bool is64Bit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931554"></a>

## llvm::object::MachORebaseEntry::segmentIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 112 · prototype

```
uint32_t llvm::object::MachORebaseEntry::segmentIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931555"></a>

## llvm::object::MachORebaseEntry::segmentOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 113 · prototype

```
uint64_t llvm::object::MachORebaseEntry::segmentOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931556"></a>

## llvm::object::MachORebaseEntry::typeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 114 · prototype

```
StringRef llvm::object::MachORebaseEntry::typeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931557"></a>

## llvm::object::MachORebaseEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 116 · prototype

```
bool llvm::object::MachORebaseEntry::operator ==(const MachORebaseEntry &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931558"></a>

## llvm::object::MachORebaseEntry::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 118 · prototype

```
void llvm::object::MachORebaseEntry::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931559"></a>

## llvm::object::MachORebaseEntry::moveToFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 122 · prototype

```
void llvm::object::MachORebaseEntry::moveToFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931560"></a>

## llvm::object::MachORebaseEntry::moveToEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 123 · prototype

```
void llvm::object::MachORebaseEntry::moveToEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931561"></a>

## llvm::object::MachORebaseEntry::readULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 124 · prototype

```
uint64_t llvm::object::MachORebaseEntry::readULEB128()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931562"></a>

## llvm::object::MachOBindEntry::MachOBindEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 148 · prototype

```
llvm::object::MachOBindEntry::MachOBindEntry(ArrayRef<uint8_t> Opcodes,bool is64Bit,MachOBindEntry::Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931563"></a>

## llvm::object::MachOBindEntry::segmentIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 150 · prototype

```
uint32_t llvm::object::MachOBindEntry::segmentIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931564"></a>

## llvm::object::MachOBindEntry::segmentOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 151 · prototype

```
uint64_t llvm::object::MachOBindEntry::segmentOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931565"></a>

## llvm::object::MachOBindEntry::typeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 152 · prototype

```
StringRef llvm::object::MachOBindEntry::typeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931566"></a>

## llvm::object::MachOBindEntry::symbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 153 · prototype

```
StringRef llvm::object::MachOBindEntry::symbolName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931567"></a>

## llvm::object::MachOBindEntry::flags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 154 · prototype

```
uint32_t llvm::object::MachOBindEntry::flags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931568"></a>

## llvm::object::MachOBindEntry::addend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 155 · prototype

```
int64_t llvm::object::MachOBindEntry::addend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931569"></a>

## llvm::object::MachOBindEntry::ordinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 156 · prototype

```
int llvm::object::MachOBindEntry::ordinal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931570"></a>

## llvm::object::MachOBindEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 158 · prototype

```
bool llvm::object::MachOBindEntry::operator ==(const MachOBindEntry &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931571"></a>

## llvm::object::MachOBindEntry::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 160 · prototype

```
void llvm::object::MachOBindEntry::moveNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931572"></a>

## llvm::object::MachOBindEntry::moveToFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 164 · prototype

```
void llvm::object::MachOBindEntry::moveToFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931573"></a>

## llvm::object::MachOBindEntry::moveToEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 165 · prototype

```
void llvm::object::MachOBindEntry::moveToEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931574"></a>

## llvm::object::MachOBindEntry::readULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 166 · prototype

```
uint64_t llvm::object::MachOBindEntry::readULEB128()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931575"></a>

## llvm::object::MachOBindEntry::readSLEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 167 · prototype

```
int64_t llvm::object::MachOBindEntry::readSLEB128()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931576"></a>

## llvm::object::MachOObjectFile::MachOObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 196 · prototype

```
llvm::object::MachOObjectFile::MachOObjectFile(MemoryBufferRef Object,bool IsLittleEndian,bool Is64Bits,std::error_code & EC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931577"></a>

## llvm::object::MachOObjectFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 199 · prototype

```
void llvm::object::MachOObjectFile::moveSymbolNext(DataRefImpl & Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931578"></a>

## llvm::object::MachOObjectFile::getNValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 201 · prototype

```
uint64_t llvm::object::MachOObjectFile::getNValue(DataRefImpl Sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931579"></a>

## llvm::object::MachOObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 202 · prototype

```
ErrorOr<StringRef> llvm::object::MachOObjectFile::getSymbolName(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931580"></a>

## llvm::object::MachOObjectFile::getIndirectName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 205 · prototype

```
std::error_code llvm::object::MachOObjectFile::getIndirectName(DataRefImpl Symb,StringRef & Res) const
```

Комментарий исходника

```
MachO specific.
```

<a id="sym-1931581"></a>

## llvm::object::MachOObjectFile::getSectionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 206 · prototype

```
unsigned llvm::object::MachOObjectFile::getSectionType(SectionRef Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931582"></a>

## llvm::object::MachOObjectFile::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 208 · prototype

```
ErrorOr<uint64_t> llvm::object::MachOObjectFile::getSymbolAddress(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931583"></a>

## llvm::object::MachOObjectFile::getSymbolAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 209 · prototype

```
uint32_t llvm::object::MachOObjectFile::getSymbolAlignment(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931584"></a>

## llvm::object::MachOObjectFile::getCommonSymbolSizeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 210 · prototype

```
uint64_t llvm::object::MachOObjectFile::getCommonSymbolSizeImpl(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931585"></a>

## llvm::object::MachOObjectFile::getSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 211 · prototype

```
SymbolRef::Type llvm::object::MachOObjectFile::getSymbolType(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931586"></a>

## llvm::object::MachOObjectFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 212 · prototype

```
uint32_t llvm::object::MachOObjectFile::getSymbolFlags(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931587"></a>

## llvm::object::MachOObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 213 · prototype

```
std::error_code llvm::object::MachOObjectFile::getSymbolSection(DataRefImpl Symb,section_iterator & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931588"></a>

## llvm::object::MachOObjectFile::getSymbolSectionID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 215 · prototype

```
unsigned llvm::object::MachOObjectFile::getSymbolSectionID(SymbolRef Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931589"></a>

## llvm::object::MachOObjectFile::getSectionID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 216 · prototype

```
unsigned llvm::object::MachOObjectFile::getSectionID(SectionRef Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931590"></a>

## llvm::object::MachOObjectFile::moveSectionNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 218 · prototype

```
void llvm::object::MachOObjectFile::moveSectionNext(DataRefImpl & Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931591"></a>

## llvm::object::MachOObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 219 · prototype

```
std::error_code llvm::object::MachOObjectFile::getSectionName(DataRefImpl Sec,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931592"></a>

## llvm::object::MachOObjectFile::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 221 · prototype

```
uint64_t llvm::object::MachOObjectFile::getSectionAddress(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931593"></a>

## llvm::object::MachOObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 222 · prototype

```
uint64_t llvm::object::MachOObjectFile::getSectionSize(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931594"></a>

## llvm::object::MachOObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 223 · prototype

```
std::error_code llvm::object::MachOObjectFile::getSectionContents(DataRefImpl Sec,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931595"></a>

## llvm::object::MachOObjectFile::getSectionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 225 · prototype

```
uint64_t llvm::object::MachOObjectFile::getSectionAlignment(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931596"></a>

## llvm::object::MachOObjectFile::isSectionText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 226 · prototype

```
bool llvm::object::MachOObjectFile::isSectionText(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931597"></a>

## llvm::object::MachOObjectFile::isSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 227 · prototype

```
bool llvm::object::MachOObjectFile::isSectionData(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931598"></a>

## llvm::object::MachOObjectFile::isSectionBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 228 · prototype

```
bool llvm::object::MachOObjectFile::isSectionBSS(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931599"></a>

## llvm::object::MachOObjectFile::isSectionVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 229 · prototype

```
bool llvm::object::MachOObjectFile::isSectionVirtual(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931600"></a>

## llvm::object::MachOObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 230 · prototype

```
relocation_iterator llvm::object::MachOObjectFile::section_rel_begin(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931601"></a>

## llvm::object::MachOObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 231 · prototype

```
relocation_iterator llvm::object::MachOObjectFile::section_rel_end(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931602"></a>

## llvm::object::MachOObjectFile::moveRelocationNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 233 · prototype

```
void llvm::object::MachOObjectFile::moveRelocationNext(DataRefImpl & Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931603"></a>

## llvm::object::MachOObjectFile::getRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 234 · prototype

```
uint64_t llvm::object::MachOObjectFile::getRelocationOffset(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931604"></a>

## llvm::object::MachOObjectFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 235 · prototype

```
symbol_iterator llvm::object::MachOObjectFile::getRelocationSymbol(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931605"></a>

## llvm::object::MachOObjectFile::getRelocationSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 236 · prototype

```
section_iterator llvm::object::MachOObjectFile::getRelocationSection(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931606"></a>

## llvm::object::MachOObjectFile::getRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 237 · prototype

```
uint64_t llvm::object::MachOObjectFile::getRelocationType(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931607"></a>

## llvm::object::MachOObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 238 · prototype

```
void llvm::object::MachOObjectFile::getRelocationTypeName(DataRefImpl Rel,SmallVectorImpl<char> & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931608"></a>

## llvm::object::MachOObjectFile::getRelocationLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 240 · prototype

```
uint8_t llvm::object::MachOObjectFile::getRelocationLength(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931609"></a>

## llvm::object::MachOObjectFile::getLibraryShortNameByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 243 · prototype

```
std::error_code llvm::object::MachOObjectFile::getLibraryShortNameByIndex(unsigned Index,StringRef &) const
```

Комментарий исходника

```
MachO specific.
```

<a id="sym-1931610"></a>

## llvm::object::MachOObjectFile::getRelocationRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 245 · prototype

```
section_iterator llvm::object::MachOObjectFile::getRelocationRelocatedSection(relocation_iterator Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931611"></a>

## llvm::object::MachOObjectFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 250 · prototype

```
basic_symbol_iterator llvm::object::MachOObjectFile::symbol_begin_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931612"></a>

## llvm::object::MachOObjectFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 251 · prototype

```
basic_symbol_iterator llvm::object::MachOObjectFile::symbol_end_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931613"></a>

## llvm::object::MachOObjectFile::getSymbolByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 254 · prototype

```
basic_symbol_iterator llvm::object::MachOObjectFile::getSymbolByIndex(unsigned Index) const
```

Комментарий исходника

```
MachO specific.
```

<a id="sym-1931614"></a>

## llvm::object::MachOObjectFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 256 · prototype

```
section_iterator llvm::object::MachOObjectFile::section_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931615"></a>

## llvm::object::MachOObjectFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 257 · prototype

```
section_iterator llvm::object::MachOObjectFile::section_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931616"></a>

## llvm::object::MachOObjectFile::getBytesInAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 259 · prototype

```
uint8_t llvm::object::MachOObjectFile::getBytesInAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931617"></a>

## llvm::object::MachOObjectFile::getFileFormatName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 261 · prototype

```
StringRef llvm::object::MachOObjectFile::getFileFormatName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931618"></a>

## llvm::object::MachOObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 262 · prototype

```
unsigned llvm::object::MachOObjectFile::getArch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931619"></a>

## llvm::object::MachOObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 263 · prototype

```
Triple llvm::object::MachOObjectFile::getArch(const char ** McpuDefault,Triple * ThumbTriple) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931620"></a>

## llvm::object::MachOObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 265 · prototype

```
relocation_iterator llvm::object::MachOObjectFile::section_rel_begin(unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931621"></a>

## llvm::object::MachOObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 266 · prototype

```
relocation_iterator llvm::object::MachOObjectFile::section_rel_end(unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931622"></a>

## llvm::object::MachOObjectFile::begin_dices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 268 · prototype

```
dice_iterator llvm::object::MachOObjectFile::begin_dices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931623"></a>

## llvm::object::MachOObjectFile::end_dices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 269 · prototype

```
dice_iterator llvm::object::MachOObjectFile::end_dices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931624"></a>

## llvm::object::MachOObjectFile::begin_load_commands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 271 · prototype

```
load_command_iterator llvm::object::MachOObjectFile::begin_load_commands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931625"></a>

## llvm::object::MachOObjectFile::end_load_commands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 272 · prototype

```
load_command_iterator llvm::object::MachOObjectFile::end_load_commands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931626"></a>

## llvm::object::MachOObjectFile::load_commands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 273 · prototype

```
iterator_range<load_command_iterator> llvm::object::MachOObjectFile::load_commands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931627"></a>

## llvm::object::MachOObjectFile::exports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 276 · prototype

```
iterator_range<export_iterator> llvm::object::MachOObjectFile::exports() const
```

Комментарий исходника

```
For use iterating over all exported symbols.
```

<a id="sym-1931628"></a>

## llvm::object::MachOObjectFile::exports

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 279 · prototype

```
iterator_range<export_iterator> llvm::object::MachOObjectFile::exports(ArrayRef<uint8_t> Trie)
```

Комментарий исходника

```
For use examining a trie not in a MachOObjectFile.
```

<a id="sym-1931629"></a>

## llvm::object::MachOObjectFile::rebaseTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 282 · prototype

```
iterator_range<rebase_iterator> llvm::object::MachOObjectFile::rebaseTable() const
```

Комментарий исходника

```
For use iterating over all rebase table entries.
```

<a id="sym-1931630"></a>

## llvm::object::MachOObjectFile::rebaseTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 285 · prototype

```
iterator_range<rebase_iterator> llvm::object::MachOObjectFile::rebaseTable(ArrayRef<uint8_t> Opcodes,bool is64)
```

Комментарий исходника

```
For use examining rebase opcodes not in a MachOObjectFile.
```

<a id="sym-1931631"></a>

## llvm::object::MachOObjectFile::bindTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 289 · prototype

```
iterator_range<bind_iterator> llvm::object::MachOObjectFile::bindTable() const
```

Комментарий исходника

```
For use iterating over all bind table entries.
```

<a id="sym-1931632"></a>

## llvm::object::MachOObjectFile::lazyBindTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 292 · prototype

```
iterator_range<bind_iterator> llvm::object::MachOObjectFile::lazyBindTable() const
```

Комментарий исходника

```
For use iterating over all lazy bind table entries.
```

<a id="sym-1931633"></a>

## llvm::object::MachOObjectFile::weakBindTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 295 · prototype

```
iterator_range<bind_iterator> llvm::object::MachOObjectFile::weakBindTable() const
```

Комментарий исходника

```
For use iterating over all lazy bind table entries.
```

<a id="sym-1931634"></a>

## llvm::object::MachOObjectFile::bindTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 298 · prototype

```
iterator_range<bind_iterator> llvm::object::MachOObjectFile::bindTable(ArrayRef<uint8_t> Opcodes,bool is64,MachOBindEntry::Kind)
```

Комментарий исходника

```
For use examining bind opcodes not in a MachOObjectFile.
```

<a id="sym-1931635"></a>

## llvm::object::MachOObjectFile::getSectionFinalSegmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 306 · prototype

```
StringRef llvm::object::MachOObjectFile::getSectionFinalSegmentName(DataRefImpl Sec) const
```

Комментарий исходника

```
In a MachO file, sections have a segment name. This is used in the .o
files. They have a single segment, but this field specifies which segment
a section should be put in in the final object.
```

<a id="sym-1931636"></a>

## llvm::object::MachOObjectFile::getSectionRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 310 · prototype

```
ArrayRef<char> llvm::object::MachOObjectFile::getSectionRawName(DataRefImpl Sec) const
```

Комментарий исходника

```
Names are stored as 16 bytes. These returns the raw 16 bytes without
interpreting them as a C string.
```

<a id="sym-1931637"></a>

## llvm::object::MachOObjectFile::getSectionRawFinalSegmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 311 · prototype

```
ArrayRef<char> llvm::object::MachOObjectFile::getSectionRawFinalSegmentName(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931638"></a>

## llvm::object::MachOObjectFile::isRelocationScattered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 314 · prototype

```
bool llvm::object::MachOObjectFile::isRelocationScattered(const MachO::any_relocation_info & RE) const
```

Комментарий исходника

```
MachO specific Info about relocations.
```

<a id="sym-1931639"></a>

## llvm::object::MachOObjectFile::getPlainRelocationSymbolNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 315 · prototype

```
unsigned llvm::object::MachOObjectFile::getPlainRelocationSymbolNum(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931640"></a>

## llvm::object::MachOObjectFile::getPlainRelocationExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 317 · prototype

```
bool llvm::object::MachOObjectFile::getPlainRelocationExternal(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931641"></a>

## llvm::object::MachOObjectFile::getScatteredRelocationScattered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 318 · prototype

```
bool llvm::object::MachOObjectFile::getScatteredRelocationScattered(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931642"></a>

## llvm::object::MachOObjectFile::getScatteredRelocationValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 320 · prototype

```
uint32_t llvm::object::MachOObjectFile::getScatteredRelocationValue(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931643"></a>

## llvm::object::MachOObjectFile::getScatteredRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 322 · prototype

```
uint32_t llvm::object::MachOObjectFile::getScatteredRelocationType(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931644"></a>

## llvm::object::MachOObjectFile::getAnyRelocationAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 324 · prototype

```
unsigned llvm::object::MachOObjectFile::getAnyRelocationAddress(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931645"></a>

## llvm::object::MachOObjectFile::getAnyRelocationPCRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 325 · prototype

```
unsigned llvm::object::MachOObjectFile::getAnyRelocationPCRel(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931646"></a>

## llvm::object::MachOObjectFile::getAnyRelocationLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 326 · prototype

```
unsigned llvm::object::MachOObjectFile::getAnyRelocationLength(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931647"></a>

## llvm::object::MachOObjectFile::getAnyRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 327 · prototype

```
unsigned llvm::object::MachOObjectFile::getAnyRelocationType(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931648"></a>

## llvm::object::MachOObjectFile::getAnyRelocationSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 328 · prototype

```
SectionRef llvm::object::MachOObjectFile::getAnyRelocationSection(const MachO::any_relocation_info & RE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931649"></a>

## llvm::object::MachOObjectFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 331 · prototype

```
MachO::section llvm::object::MachOObjectFile::getSection(DataRefImpl DRI) const
```

Комментарий исходника

```
MachO specific structures.
```

<a id="sym-1931650"></a>

## llvm::object::MachOObjectFile::getSection64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 332 · prototype

```
MachO::section_64 llvm::object::MachOObjectFile::getSection64(DataRefImpl DRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931651"></a>

## llvm::object::MachOObjectFile::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 333 · prototype

```
MachO::section llvm::object::MachOObjectFile::getSection(const LoadCommandInfo & L,unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931652"></a>

## llvm::object::MachOObjectFile::getSection64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 334 · prototype

```
MachO::section_64 llvm::object::MachOObjectFile::getSection64(const LoadCommandInfo & L,unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931653"></a>

## llvm::object::MachOObjectFile::getSymbolTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 335 · prototype

```
MachO::nlist llvm::object::MachOObjectFile::getSymbolTableEntry(DataRefImpl DRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931654"></a>

## llvm::object::MachOObjectFile::getSymbol64TableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 336 · prototype

```
MachO::nlist_64 llvm::object::MachOObjectFile::getSymbol64TableEntry(DataRefImpl DRI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931655"></a>

## llvm::object::MachOObjectFile::getLinkeditDataLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 339 · prototype

```
MachO::linkedit_data_command llvm::object::MachOObjectFile::getLinkeditDataLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931656"></a>

## llvm::object::MachOObjectFile::getSegmentLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 341 · prototype

```
MachO::segment_command llvm::object::MachOObjectFile::getSegmentLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931657"></a>

## llvm::object::MachOObjectFile::getSegment64LoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 343 · prototype

```
MachO::segment_command_64 llvm::object::MachOObjectFile::getSegment64LoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931658"></a>

## llvm::object::MachOObjectFile::getLinkerOptionLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 345 · prototype

```
MachO::linker_option_command llvm::object::MachOObjectFile::getLinkerOptionLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931659"></a>

## llvm::object::MachOObjectFile::getVersionMinLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 347 · prototype

```
MachO::version_min_command llvm::object::MachOObjectFile::getVersionMinLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931660"></a>

## llvm::object::MachOObjectFile::getDylibIDLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 349 · prototype

```
MachO::dylib_command llvm::object::MachOObjectFile::getDylibIDLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931661"></a>

## llvm::object::MachOObjectFile::getDyldInfoLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 351 · prototype

```
MachO::dyld_info_command llvm::object::MachOObjectFile::getDyldInfoLoadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931662"></a>

## llvm::object::MachOObjectFile::getDylinkerCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 353 · prototype

```
MachO::dylinker_command llvm::object::MachOObjectFile::getDylinkerCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931663"></a>

## llvm::object::MachOObjectFile::getUuidCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 355 · prototype

```
MachO::uuid_command llvm::object::MachOObjectFile::getUuidCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931664"></a>

## llvm::object::MachOObjectFile::getRpathCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 357 · prototype

```
MachO::rpath_command llvm::object::MachOObjectFile::getRpathCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931665"></a>

## llvm::object::MachOObjectFile::getSourceVersionCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 359 · prototype

```
MachO::source_version_command llvm::object::MachOObjectFile::getSourceVersionCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931666"></a>

## llvm::object::MachOObjectFile::getEntryPointCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 361 · prototype

```
MachO::entry_point_command llvm::object::MachOObjectFile::getEntryPointCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931667"></a>

## llvm::object::MachOObjectFile::getEncryptionInfoCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 363 · prototype

```
MachO::encryption_info_command llvm::object::MachOObjectFile::getEncryptionInfoCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931668"></a>

## llvm::object::MachOObjectFile::getEncryptionInfoCommand64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 365 · prototype

```
MachO::encryption_info_command_64 llvm::object::MachOObjectFile::getEncryptionInfoCommand64(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931669"></a>

## llvm::object::MachOObjectFile::getSubFrameworkCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 367 · prototype

```
MachO::sub_framework_command llvm::object::MachOObjectFile::getSubFrameworkCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931670"></a>

## llvm::object::MachOObjectFile::getSubUmbrellaCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 369 · prototype

```
MachO::sub_umbrella_command llvm::object::MachOObjectFile::getSubUmbrellaCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931671"></a>

## llvm::object::MachOObjectFile::getSubLibraryCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 371 · prototype

```
MachO::sub_library_command llvm::object::MachOObjectFile::getSubLibraryCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931672"></a>

## llvm::object::MachOObjectFile::getSubClientCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 373 · prototype

```
MachO::sub_client_command llvm::object::MachOObjectFile::getSubClientCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931673"></a>

## llvm::object::MachOObjectFile::getRoutinesCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 375 · prototype

```
MachO::routines_command llvm::object::MachOObjectFile::getRoutinesCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931674"></a>

## llvm::object::MachOObjectFile::getRoutinesCommand64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 377 · prototype

```
MachO::routines_command_64 llvm::object::MachOObjectFile::getRoutinesCommand64(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931675"></a>

## llvm::object::MachOObjectFile::getThreadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 379 · prototype

```
MachO::thread_command llvm::object::MachOObjectFile::getThreadCommand(const LoadCommandInfo & L) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931676"></a>

## llvm::object::MachOObjectFile::getRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 381 · prototype

```
MachO::any_relocation_info llvm::object::MachOObjectFile::getRelocation(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931677"></a>

## llvm::object::MachOObjectFile::getDice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 382 · prototype

```
MachO::data_in_code_entry llvm::object::MachOObjectFile::getDice(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931678"></a>

## llvm::object::MachOObjectFile::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 383 · prototype

```
const MachO::mach_header & llvm::object::MachOObjectFile::getHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931679"></a>

## llvm::object::MachOObjectFile::getHeader64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 384 · prototype

```
const MachO::mach_header_64 & llvm::object::MachOObjectFile::getHeader64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931680"></a>

## llvm::object::MachOObjectFile::getIndirectSymbolTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 386 · prototype

```
uint32_t llvm::object::MachOObjectFile::getIndirectSymbolTableEntry(const MachO::dysymtab_command & DLC,unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931681"></a>

## llvm::object::MachOObjectFile::getDataInCodeTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 388 · prototype

```
MachO::data_in_code_entry llvm::object::MachOObjectFile::getDataInCodeTableEntry(uint32_t DataOffset,unsigned Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931682"></a>

## llvm::object::MachOObjectFile::getSymtabLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 390 · prototype

```
MachO::symtab_command llvm::object::MachOObjectFile::getSymtabLoadCommand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931683"></a>

## llvm::object::MachOObjectFile::getDysymtabLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 391 · prototype

```
MachO::dysymtab_command llvm::object::MachOObjectFile::getDysymtabLoadCommand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931684"></a>

## llvm::object::MachOObjectFile::getDataInCodeLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 392 · prototype

```
MachO::linkedit_data_command llvm::object::MachOObjectFile::getDataInCodeLoadCommand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931685"></a>

## llvm::object::MachOObjectFile::getLinkOptHintsLoadCommand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 393 · prototype

```
MachO::linkedit_data_command llvm::object::MachOObjectFile::getLinkOptHintsLoadCommand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931686"></a>

## llvm::object::MachOObjectFile::getDyldInfoRebaseOpcodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 394 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getDyldInfoRebaseOpcodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931687"></a>

## llvm::object::MachOObjectFile::getDyldInfoBindOpcodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 395 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getDyldInfoBindOpcodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931688"></a>

## llvm::object::MachOObjectFile::getDyldInfoWeakBindOpcodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 396 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getDyldInfoWeakBindOpcodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931689"></a>

## llvm::object::MachOObjectFile::getDyldInfoLazyBindOpcodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 397 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getDyldInfoLazyBindOpcodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931690"></a>

## llvm::object::MachOObjectFile::getDyldInfoExportsTrie

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 398 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getDyldInfoExportsTrie() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931691"></a>

## llvm::object::MachOObjectFile::getUuid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 399 · prototype

```
ArrayRef<uint8_t> llvm::object::MachOObjectFile::getUuid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931692"></a>

## llvm::object::MachOObjectFile::getStringTableData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 401 · prototype

```
StringRef llvm::object::MachOObjectFile::getStringTableData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931693"></a>

## llvm::object::MachOObjectFile::is64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 402 · prototype

```
bool llvm::object::MachOObjectFile::is64Bit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931694"></a>

## llvm::object::MachOObjectFile::ReadULEB128s

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 403 · prototype

```
void llvm::object::MachOObjectFile::ReadULEB128s(uint64_t Index,SmallVectorImpl<uint64_t> & Out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931695"></a>

## llvm::object::MachOObjectFile::guessLibraryShortName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 405 · prototype

```
StringRef llvm::object::MachOObjectFile::guessLibraryShortName(StringRef Name,bool & isFramework,StringRef & Suffix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931696"></a>

## llvm::object::MachOObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 408 · prototype

```
Triple::ArchType llvm::object::MachOObjectFile::getArch(uint32_t CPUType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931697"></a>

## llvm::object::MachOObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 409 · prototype

```
Triple llvm::object::MachOObjectFile::getArch(uint32_t CPUType,uint32_t CPUSubType,const char ** McpuDefault=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931698"></a>

## llvm::object::MachOObjectFile::getThumbArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 411 · prototype

```
Triple llvm::object::MachOObjectFile::getThumbArch(uint32_t CPUType,uint32_t CPUSubType,const char ** McpuDefault=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931699"></a>

## llvm::object::MachOObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 413 · prototype

```
Triple llvm::object::MachOObjectFile::getArch(uint32_t CPUType,uint32_t CPUSubType,const char ** McpuDefault,Triple * ThumbTriple)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931700"></a>

## llvm::object::MachOObjectFile::isValidArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 415 · prototype

```
bool llvm::object::MachOObjectFile::isValidArch(StringRef ArchFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931701"></a>

## llvm::object::MachOObjectFile::getHostArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 416 · prototype

```
Triple llvm::object::MachOObjectFile::getHostArch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931702"></a>

## llvm::object::MachOObjectFile::isRelocatableObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 418 · prototype

```
bool llvm::object::MachOObjectFile::isRelocatableObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931703"></a>

## llvm::object::MachOObjectFile::hasPageZeroSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 420 · function

```
bool llvm::object::MachOObjectFile::hasPageZeroSegment() const
```

AST · строки 420–420

```
420 Возвращает HasPageZeroSegment
```

<a id="sym-1931704"></a>

## llvm::object::MachOObjectFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 422 · function

```
bool llvm::object::MachOObjectFile::classof(const Binary * v)
```

Возвращает результат v->isMachO без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–424

```
423 Возвращает v->isMachO()
```

<a id="sym-1931705"></a>

## llvm::object::MachOObjectFile::getSymbolValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 427 · prototype

```
uint64_t llvm::object::MachOObjectFile::getSymbolValueImpl(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931706"></a>

## llvm::object::DiceRef::DiceRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 450 · function

```
llvm::object::DiceRef::DiceRef(DataRefImpl DiceP,const ObjectFile * Owner)
```

AST · строки 450–451

```
451 Инициализирует — : DicePimpl(DiceP) , OwningObject(Owner)
451 Пустое тело функции.
```

<a id="sym-1931707"></a>

## llvm::object::DiceRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 453 · function

```
bool llvm::object::DiceRef::operator ==(const DiceRef & Other) const
```

Результат определяет оператор == для левого операнда DicePimpl и правого операнда Other.DicePimpl.

AST · строки 453–455

```
454 Возвращает DicePimpl == Other.DicePimpl
```

<a id="sym-1931708"></a>

## llvm::object::DiceRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 457 · function

```
bool llvm::object::DiceRef::operator <(const DiceRef & Other) const
```

Результат определяет оператор < для левого операнда DicePimpl и правого операнда Other.DicePimpl.

AST · строки 457–459

```
458 Возвращает DicePimpl < Other.DicePimpl
```

<a id="sym-1931709"></a>

## llvm::object::DiceRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 461 · function

```
void llvm::object::DiceRef::moveNext()
```

AST · строки 461–465

```
462 Объявляет — const MachO::data_in_code_entry *P = reinterpret_cast<const MachO::data_in_code_entry *>(DicePimpl.p);
464 Записывает в DicePimpl.p значение reinterpret_cast<uintptr_t>(P + 1)
```

<a id="sym-1931710"></a>

## llvm::object::DiceRef::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 471 · function

```
std::error_code llvm::object::DiceRef::getOffset(uint32_t & Result) const
```

AST · строки 471–477

```
472 Объявляет — const MachOObjectFile *MachOOF = static_cast<const MachOObjectFile *>(OwningObject);
474 Объявляет — MachO::data_in_code_entry Dice = MachOOF->getDice(DicePimpl);
475 Записывает в Result значение Dice.offset
476 Возвращает std::error_code()
```

<a id="sym-1931711"></a>

## llvm::object::DiceRef::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 479 · function

```
std::error_code llvm::object::DiceRef::getLength(uint16_t & Result) const
```

AST · строки 479–485

```
480 Объявляет — const MachOObjectFile *MachOOF = static_cast<const MachOObjectFile *>(OwningObject);
482 Объявляет — MachO::data_in_code_entry Dice = MachOOF->getDice(DicePimpl);
483 Записывает в Result значение Dice.length
484 Возвращает std::error_code()
```

<a id="sym-1931712"></a>

## llvm::object::DiceRef::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 487 · function

```
std::error_code llvm::object::DiceRef::getKind(uint16_t & Result) const
```

AST · строки 487–493

```
488 Объявляет — const MachOObjectFile *MachOOF = static_cast<const MachOObjectFile *>(OwningObject);
490 Объявляет — MachO::data_in_code_entry Dice = MachOOF->getDice(DicePimpl);
491 Записывает в Result значение Dice.kind
492 Возвращает std::error_code()
```

<a id="sym-1931713"></a>

## llvm::object::DiceRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 495 · function

```
DataRefImpl llvm::object::DiceRef::getRawDataRefImpl() const
```

AST · строки 495–497

```
496 Возвращает DicePimpl
```

<a id="sym-1931714"></a>

## llvm::object::DiceRef::getObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachO.h, строка 499 · function

```
const ObjectFile * llvm::object::DiceRef::getObjectFile() const
```

AST · строки 499–501

```
500 Возвращает OwningObject
```

<a id="sym-1931715"></a>

## llvm::object::MachOUniversalBinary::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 30 · prototype

```
void llvm::object::MachOUniversalBinary::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931716"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::ObjectForArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 42 · prototype

```
llvm::object::MachOUniversalBinary::ObjectForArch::ObjectForArch(const MachOUniversalBinary * Parent,uint32_t Index)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-1932.md#sym-1931719)

<a id="sym-1931717"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 44 · function

```
void llvm::object::MachOUniversalBinary::ObjectForArch::clear()
```

AST · строки 44–47

```
45 Записывает в Parent значение nullptr
46 Записывает в Index значение 0
```

<a id="sym-1931718"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 49 · function

```
bool llvm::object::MachOUniversalBinary::ObjectForArch::operator ==(const ObjectForArch & Other) const
```

AST · строки 49–51

```
50 Возвращает (Parent == Other.Parent) && (Index == Other.Index)
```

<a id="sym-1931719"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 53 · function

```
ObjectForArch llvm::object::MachOUniversalBinary::ObjectForArch::getNext() const
```

Возвращает результат ObjectForArch с аргументами Parent, Index + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает ObjectForArch(Parent, Index + 1)
```

<a id="sym-1931720"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getCPUType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 54 · function

```
uint32_t llvm::object::MachOUniversalBinary::ObjectForArch::getCPUType() const
```

AST · строки 54–54

```
54 Возвращает Header.cputype
```

<a id="sym-1931721"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getCPUSubType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 55 · function

```
uint32_t llvm::object::MachOUniversalBinary::ObjectForArch::getCPUSubType() const
```

AST · строки 55–55

```
55 Возвращает Header.cpusubtype
```

<a id="sym-1931722"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 56 · function

```
uint32_t llvm::object::MachOUniversalBinary::ObjectForArch::getOffset() const
```

AST · строки 56–56

```
56 Возвращает Header.offset
```

<a id="sym-1931723"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 57 · function

```
uint32_t llvm::object::MachOUniversalBinary::ObjectForArch::getSize() const
```

AST · строки 57–57

```
57 Возвращает Header.size
```

<a id="sym-1931724"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 58 · function

```
uint32_t llvm::object::MachOUniversalBinary::ObjectForArch::getAlign() const
```

AST · строки 58–58

```
58 Возвращает Header.align
```

<a id="sym-1931725"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getArchTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 59 · function

```
std::string llvm::object::MachOUniversalBinary::ObjectForArch::getArchTypeName() const
```

AST · строки 59–62

```
60 Объявляет — Triple T = MachOObjectFile::getArch(Header.cputype, Header.cpusubtype);
61 Возвращает T.getArchName()
```

<a id="sym-1931726"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getAsObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 64 · prototype

```
ErrorOr<std::unique_ptr<MachOObjectFile>> llvm::object::MachOUniversalBinary::ObjectForArch::getAsObjectFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931727"></a>

## llvm::object::MachOUniversalBinary::ObjectForArch::getAsArchive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 66 · prototype

```
ErrorOr<std::unique_ptr<Archive>> llvm::object::MachOUniversalBinary::ObjectForArch::getAsArchive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931728"></a>

## llvm::object::MachOUniversalBinary::object_iterator::object_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 72 · function

```
llvm::object::MachOUniversalBinary::object_iterator::object_iterator(const ObjectForArch & Obj)
```

AST · строки 72–72

```
72 Инициализирует — : Obj(Obj)
72 Пустое тело функции.
```

<a id="sym-1931729"></a>

## llvm::object::MachOUniversalBinary::object_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 73 · function

```
const ObjectForArch * llvm::object::MachOUniversalBinary::object_iterator::operator ->() const
```

Применяет унарный оператор & к Obj и возвращает результат.

AST · строки 73–73

```
73 Возвращает &Obj
```

<a id="sym-1931730"></a>

## llvm::object::MachOUniversalBinary::object_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 74 · function

```
const ObjectForArch & llvm::object::MachOUniversalBinary::object_iterator::operator *() const
```

Границы Ctags · строки 74–74

```
74 Возвращает Obj
```

<a id="sym-1931731"></a>

## llvm::object::MachOUniversalBinary::object_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 76 · function

```
bool llvm::object::MachOUniversalBinary::object_iterator::operator ==(const object_iterator & Other) const
```

Результат определяет оператор == для левого операнда Obj и правого операнда Other.Obj.

AST · строки 76–78

```
77 Возвращает Obj == Other.Obj
```

<a id="sym-1931732"></a>

## llvm::object::MachOUniversalBinary::object_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 79 · function

```
bool llvm::object::MachOUniversalBinary::object_iterator::operator !=(const object_iterator & Other) const
```

AST · строки 79–81

```
80 Возвращает !(*this == Other)
```

<a id="sym-1931733"></a>

## llvm::object::MachOUniversalBinary::object_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 83 · function

```
object_iterator & llvm::object::MachOUniversalBinary::object_iterator::operator ++()
```

Границы Ctags · строки 83–86

```
84 Записывает в Obj значение Obj.getNext()
85 Возвращает *this
```

<a id="sym-1931734"></a>

## llvm::object::MachOUniversalBinary::MachOUniversalBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 89 · prototype

```
llvm::object::MachOUniversalBinary::MachOUniversalBinary(MemoryBufferRef Souce,std::error_code & EC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931735"></a>

## llvm::object::MachOUniversalBinary::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 91 · prototype

```
ErrorOr<std::unique_ptr<MachOUniversalBinary>> llvm::object::MachOUniversalBinary::create(MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931736"></a>

## llvm::object::MachOUniversalBinary::begin_objects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 93 · function

```
object_iterator llvm::object::MachOUniversalBinary::begin_objects() const
```

Возвращает результат ObjectForArch с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает ObjectForArch(this, 0)
```

<a id="sym-1931737"></a>

## llvm::object::MachOUniversalBinary::end_objects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 96 · function

```
object_iterator llvm::object::MachOUniversalBinary::end_objects() const
```

Возвращает результат ObjectForArch с аргументами nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает ObjectForArch(nullptr, 0)
```

<a id="sym-1931738"></a>

## llvm::object::MachOUniversalBinary::objects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 100 · function

```
iterator_range<object_iterator> llvm::object::MachOUniversalBinary::objects() const
```

AST · строки 100–102

```
101 Возвращает make_range(begin_objects(), end_objects())
```

<a id="sym-1931739"></a>

## llvm::object::MachOUniversalBinary::getNumberOfObjects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 104 · function

```
uint32_t llvm::object::MachOUniversalBinary::getNumberOfObjects() const
```

AST · строки 104–104

```
104 Возвращает NumberOfObjects
```

<a id="sym-1931740"></a>

## llvm::object::MachOUniversalBinary::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 107 · function

```
bool llvm::object::MachOUniversalBinary::classof(Binary const * V)
```

Возвращает результат V->isMachOUniversalBinary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает V->isMachOUniversalBinary()
```

<a id="sym-1931741"></a>

## llvm::object::MachOUniversalBinary::getObjectForArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/MachOUniversal.h, строка 112 · prototype

```
ErrorOr<std::unique_ptr<MachOObjectFile>> llvm::object::MachOUniversalBinary::getObjectForArch(StringRef ArchName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931742"></a>

## llvm::object::RelocationRef::RelocationRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 45 · function

```
llvm::object::RelocationRef::RelocationRef()
```

AST · строки 45–45

```
45 Инициализирует — : OwningObject(nullptr)
45 Пустое тело функции.
```

<a id="sym-1931743"></a>

## llvm::object::RelocationRef::RelocationRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 47 · prototype

```
llvm::object::RelocationRef::RelocationRef(DataRefImpl RelocationP,const ObjectFile * Owner)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931866)

<a id="sym-1931744"></a>

## llvm::object::RelocationRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 49 · prototype

```
bool llvm::object::RelocationRef::operator ==(const RelocationRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931867)

<a id="sym-1931745"></a>

## llvm::object::RelocationRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 51 · prototype

```
void llvm::object::RelocationRef::moveNext()
```

[Разбор связанной реализации](symbols-1932.md#sym-1931868)

<a id="sym-1931746"></a>

## llvm::object::RelocationRef::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 53 · prototype

```
uint64_t llvm::object::RelocationRef::getOffset() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931869)

<a id="sym-1931747"></a>

## llvm::object::RelocationRef::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 54 · prototype

```
symbol_iterator llvm::object::RelocationRef::getSymbol() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931870)

<a id="sym-1931748"></a>

## llvm::object::RelocationRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 55 · prototype

```
uint64_t llvm::object::RelocationRef::getType() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931871)

<a id="sym-1931749"></a>

## llvm::object::RelocationRef::getTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 60 · prototype

```
void llvm::object::RelocationRef::getTypeName(SmallVectorImpl<char> & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931872)

Комментарий исходника

```
@brief Get a string that represents the type of this relocation.

This is for display purposes only.
```

<a id="sym-1931750"></a>

## llvm::object::RelocationRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 62 · prototype

```
DataRefImpl llvm::object::RelocationRef::getRawDataRefImpl() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931873)

<a id="sym-1931751"></a>

## llvm::object::RelocationRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 63 · prototype

```
const ObjectFile * llvm::object::RelocationRef::getObject() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931874)

<a id="sym-1931752"></a>

## llvm::object::SectionRef::SectionRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 75 · function

```
llvm::object::SectionRef::SectionRef()
```

AST · строки 75–75

```
75 Инициализирует — : OwningObject(nullptr)
75 Пустое тело функции.
```

<a id="sym-1931753"></a>

## llvm::object::SectionRef::SectionRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 77 · prototype

```
llvm::object::SectionRef::SectionRef(DataRefImpl SectionP,const ObjectFile * Owner)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931847)

<a id="sym-1931754"></a>

## llvm::object::SectionRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 79 · prototype

```
bool llvm::object::SectionRef::operator ==(const SectionRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931848)

<a id="sym-1931755"></a>

## llvm::object::SectionRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 80 · prototype

```
bool llvm::object::SectionRef::operator !=(const SectionRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931849)

<a id="sym-1931756"></a>

## llvm::object::SectionRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 81 · prototype

```
bool llvm::object::SectionRef::operator <(const SectionRef & Other) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931850)

<a id="sym-1931757"></a>

## llvm::object::SectionRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 83 · prototype

```
void llvm::object::SectionRef::moveNext()
```

[Разбор связанной реализации](symbols-1932.md#sym-1931851)

<a id="sym-1931758"></a>

## llvm::object::SectionRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 85 · prototype

```
std::error_code llvm::object::SectionRef::getName(StringRef & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931852)

<a id="sym-1931759"></a>

## llvm::object::SectionRef::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 86 · prototype

```
uint64_t llvm::object::SectionRef::getAddress() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931853)

<a id="sym-1931760"></a>

## llvm::object::SectionRef::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 87 · prototype

```
uint64_t llvm::object::SectionRef::getSize() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931854)

<a id="sym-1931761"></a>

## llvm::object::SectionRef::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 88 · prototype

```
std::error_code llvm::object::SectionRef::getContents(StringRef & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931855)

<a id="sym-1931762"></a>

## llvm::object::SectionRef::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 91 · prototype

```
uint64_t llvm::object::SectionRef::getAlignment() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931856)

Комментарий исходника

```
@brief Get the alignment of this section as the actual value (not log 2).
```

<a id="sym-1931763"></a>

## llvm::object::SectionRef::isText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 93 · prototype

```
bool llvm::object::SectionRef::isText() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931857)

<a id="sym-1931764"></a>

## llvm::object::SectionRef::isData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 94 · prototype

```
bool llvm::object::SectionRef::isData() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931858)

<a id="sym-1931765"></a>

## llvm::object::SectionRef::isBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 95 · prototype

```
bool llvm::object::SectionRef::isBSS() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931859)

<a id="sym-1931766"></a>

## llvm::object::SectionRef::isVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 96 · prototype

```
bool llvm::object::SectionRef::isVirtual() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931860)

<a id="sym-1931767"></a>

## llvm::object::SectionRef::containsSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 98 · prototype

```
bool llvm::object::SectionRef::containsSymbol(SymbolRef S) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931768"></a>

## llvm::object::SectionRef::relocation_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 100 · prototype

```
relocation_iterator llvm::object::SectionRef::relocation_begin() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931861)

<a id="sym-1931769"></a>

## llvm::object::SectionRef::relocation_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 101 · prototype

```
relocation_iterator llvm::object::SectionRef::relocation_end() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931862)

<a id="sym-1931770"></a>

## llvm::object::SectionRef::relocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 102 · function

```
iterator_range<relocation_iterator> llvm::object::SectionRef::relocations() const
```

AST · строки 102–105

```
103 Возвращает iterator_range<relocation_iterator>(relocation_begin(), relocation_end())
```

<a id="sym-1931771"></a>

## llvm::object::SectionRef::getRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 106 · prototype

```
section_iterator llvm::object::SectionRef::getRelocatedSection() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931863)

<a id="sym-1931772"></a>

## llvm::object::SectionRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 108 · prototype

```
DataRefImpl llvm::object::SectionRef::getRawDataRefImpl() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931864)

<a id="sym-1931773"></a>

## llvm::object::SectionRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 109 · prototype

```
const ObjectFile * llvm::object::SectionRef::getObject() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931865)

<a id="sym-1931774"></a>

## llvm::object::SymbolRef::SymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 118 · function

```
llvm::object::SymbolRef::SymbolRef()
```

AST · строки 118–118

```
118 Инициализирует — : BasicSymbolRef()
118 Пустое тело функции.
```

<a id="sym-1931775"></a>

## llvm::object::SymbolRef::SymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 129 · prototype

```
llvm::object::SymbolRef::SymbolRef(DataRefImpl SymbolP,const ObjectFile * Owner)
```

[Разбор связанной реализации](symbols-1932.md#sym-1931838)

<a id="sym-1931776"></a>

## llvm::object::SymbolRef::SymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 130 · function

```
llvm::object::SymbolRef::SymbolRef(const BasicSymbolRef & B)
```

AST · строки 130–132

```
130 Инициализирует — : BasicSymbolRef(B)
131 Вызывает assert(isa<ObjectFile>(BasicSymbolRef::getObject()))
```

<a id="sym-1931777"></a>

## llvm::object::SymbolRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 134 · prototype

```
ErrorOr<StringRef> llvm::object::SymbolRef::getName() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931839)

<a id="sym-1931778"></a>

## llvm::object::SymbolRef::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 137 · prototype

```
ErrorOr<uint64_t> llvm::object::SymbolRef::getAddress() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931840)

Комментарий исходника

```
Returns the symbol virtual address (i.e. address at which it will be
mapped).
```

<a id="sym-1931779"></a>

## llvm::object::SymbolRef::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 141 · prototype

```
uint64_t llvm::object::SymbolRef::getValue() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931841)

Комментарий исходника

```
Return the value of the symbol depending on the object this can be an
offset or a virtual address.
```

<a id="sym-1931780"></a>

## llvm::object::SymbolRef::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 144 · prototype

```
uint32_t llvm::object::SymbolRef::getAlignment() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931842)

Комментарий исходника

```
@brief Get the alignment of this symbol as the actual value (not log 2).
```

<a id="sym-1931781"></a>

## llvm::object::SymbolRef::getCommonSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 145 · prototype

```
uint64_t llvm::object::SymbolRef::getCommonSize() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931843)

<a id="sym-1931782"></a>

## llvm::object::SymbolRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 146 · prototype

```
SymbolRef::Type llvm::object::SymbolRef::getType() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931845)

<a id="sym-1931783"></a>

## llvm::object::SymbolRef::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 150 · prototype

```
std::error_code llvm::object::SymbolRef::getSection(section_iterator & Result) const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931844)

Комментарий исходника

```
@brief Get section this symbol is defined in reference to. Result is
end_sections() if it is undefined or is an absolute symbol.
```

<a id="sym-1931784"></a>

## llvm::object::SymbolRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 152 · prototype

```
const ObjectFile * llvm::object::SymbolRef::getObject() const
```

[Разбор связанной реализации](symbols-1932.md#sym-1931846)

<a id="sym-1931785"></a>

## llvm::object::symbol_iterator::symbol_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 157 · function

```
llvm::object::symbol_iterator::symbol_iterator(SymbolRef Sym)
```

AST · строки 157–157

```
157 Инициализирует — : basic_symbol_iterator(Sym)
157 Пустое тело функции.
```

<a id="sym-1931786"></a>

## llvm::object::symbol_iterator::symbol_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 158 · function

```
llvm::object::symbol_iterator::symbol_iterator(const basic_symbol_iterator & B)
```

AST · строки 158–160

```
159 Инициализирует — : basic_symbol_iterator(SymbolRef(B->getRawDataRefImpl(), cast<ObjectFile>(B->getObject())))
160 Пустое тело функции.
```

<a id="sym-1931787"></a>

## llvm::object::symbol_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 162 · function

```
const SymbolRef * llvm::object::symbol_iterator::operator ->() const
```

AST · строки 162–165

```
163 Объявляет — const BasicSymbolRef &P = basic_symbol_iterator::operator *();
164 Возвращает static_cast<const SymbolRef*>(&P)
```

<a id="sym-1931788"></a>

## llvm::object::symbol_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 167 · function

```
const SymbolRef & llvm::object::symbol_iterator::operator *() const
```

Границы Ctags · строки 167–170

```
168 Объявляет — const BasicSymbolRef &P = basic_symbol_iterator::operator *();
169 Возвращает static_cast<const SymbolRef&>(P)
```

<a id="sym-1931789"></a>

## llvm::object::ObjectFile::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 177 · prototype

```
void llvm::object::ObjectFile::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1931790"></a>

## llvm::object::ObjectFile::ObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 178 · prototype

```
llvm::object::ObjectFile::ObjectFile()
```

Явное объявление · строки 178–178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1931791"></a>

## llvm::object::ObjectFile::ObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 179 · prototype

```
llvm::object::ObjectFile::ObjectFile(const ObjectFile & other)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1931792"></a>

## llvm::object::ObjectFile::ObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 182 · prototype

```
llvm::object::ObjectFile::ObjectFile(unsigned int Type,MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931793"></a>

## llvm::object::ObjectFile::base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 184 · function

```
const uint8_t * llvm::object::ObjectFile::base() const
```

AST · строки 184–186

```
185 Возвращает reinterpret_cast<const uint8_t *>(Data.getBufferStart())
```

<a id="sym-1931794"></a>

## llvm::object::ObjectFile::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 197 · prototype

```
ErrorOr<StringRef> llvm::object::ObjectFile::getSymbolName(DataRefImpl Symb) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931795"></a>

## llvm::object::ObjectFile::printSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 198 · prototype

```
std::error_code llvm::object::ObjectFile::printSymbolName(raw_ostream & OS,DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931796"></a>

## llvm::object::ObjectFile::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 200 · prototype

```
ErrorOr<uint64_t> llvm::object::ObjectFile::getSymbolAddress(DataRefImpl Symb) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931797"></a>

## llvm::object::ObjectFile::getSymbolValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 201 · prototype

```
uint64_t llvm::object::ObjectFile::getSymbolValueImpl(DataRefImpl Symb) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931798"></a>

## llvm::object::ObjectFile::getSymbolAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 202 · prototype

```
uint32_t llvm::object::ObjectFile::getSymbolAlignment(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931799"></a>

## llvm::object::ObjectFile::getCommonSymbolSizeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 203 · prototype

```
uint64_t llvm::object::ObjectFile::getCommonSymbolSizeImpl(DataRefImpl Symb) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931800"></a>

## llvm::object::ObjectFile::getSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 204 · prototype

```
SymbolRef::Type llvm::object::ObjectFile::getSymbolType(DataRefImpl Symb) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931801"></a>

## llvm::object::ObjectFile::getSymbolSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 205 · prototype

```
std::error_code llvm::object::ObjectFile::getSymbolSection(DataRefImpl Symb,section_iterator & Res) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931802"></a>

## llvm::object::ObjectFile::moveSectionNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 210 · prototype

```
void llvm::object::ObjectFile::moveSectionNext(DataRefImpl & Sec) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931803"></a>

## llvm::object::ObjectFile::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 211 · prototype

```
std::error_code llvm::object::ObjectFile::getSectionName(DataRefImpl Sec,StringRef & Res) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931804"></a>

## llvm::object::ObjectFile::getSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 213 · prototype

```
uint64_t llvm::object::ObjectFile::getSectionAddress(DataRefImpl Sec) const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931805"></a>

## llvm::object::ObjectFile::getSectionSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 214 · prototype

```
uint64_t llvm::object::ObjectFile::getSectionSize(DataRefImpl Sec) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931806"></a>

## llvm::object::ObjectFile::getSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 215 · prototype

```
std::error_code llvm::object::ObjectFile::getSectionContents(DataRefImpl Sec,StringRef & Res) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931807"></a>

## llvm::object::ObjectFile::getSectionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 217 · prototype

```
uint64_t llvm::object::ObjectFile::getSectionAlignment(DataRefImpl Sec) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931808"></a>

## llvm::object::ObjectFile::isSectionText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 218 · prototype

```
bool llvm::object::ObjectFile::isSectionText(DataRefImpl Sec) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931809"></a>

## llvm::object::ObjectFile::isSectionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 219 · prototype

```
bool llvm::object::ObjectFile::isSectionData(DataRefImpl Sec) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931810"></a>

## llvm::object::ObjectFile::isSectionBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 220 · prototype

```
bool llvm::object::ObjectFile::isSectionBSS(DataRefImpl Sec) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931811"></a>

## llvm::object::ObjectFile::isSectionVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 222 · prototype

```
bool llvm::object::ObjectFile::isSectionVirtual(DataRefImpl Sec) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931812"></a>

## llvm::object::ObjectFile::section_rel_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 223 · prototype

```
relocation_iterator llvm::object::ObjectFile::section_rel_begin(DataRefImpl Sec) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931813"></a>

## llvm::object::ObjectFile::section_rel_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 224 · prototype

```
relocation_iterator llvm::object::ObjectFile::section_rel_end(DataRefImpl Sec) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931814"></a>

## llvm::object::ObjectFile::getRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 225 · prototype

```
section_iterator llvm::object::ObjectFile::getRelocatedSection(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931815"></a>

## llvm::object::ObjectFile::moveRelocationNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 229 · prototype

```
void llvm::object::ObjectFile::moveRelocationNext(DataRefImpl & Rel) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931816"></a>

## llvm::object::ObjectFile::getRelocationOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 230 · prototype

```
uint64_t llvm::object::ObjectFile::getRelocationOffset(DataRefImpl Rel) const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931817"></a>

## llvm::object::ObjectFile::getRelocationSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 231 · prototype

```
symbol_iterator llvm::object::ObjectFile::getRelocationSymbol(DataRefImpl Rel) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931818"></a>

## llvm::object::ObjectFile::getRelocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 232 · prototype

```
uint64_t llvm::object::ObjectFile::getRelocationType(DataRefImpl Rel) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931819"></a>

## llvm::object::ObjectFile::getRelocationTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 233 · prototype

```
void llvm::object::ObjectFile::getRelocationTypeName(DataRefImpl Rel,SmallVectorImpl<char> & Result) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931820"></a>

## llvm::object::ObjectFile::getSymbolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 236 · prototype

```
uint64_t llvm::object::ObjectFile::getSymbolValue(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1931821"></a>

## llvm::object::ObjectFile::getCommonSymbolSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 239 · function

```
uint64_t llvm::object::ObjectFile::getCommonSymbolSize(DataRefImpl Symb) const
```

AST · строки 239–242

```
240 Вызывает assert(getSymbolFlags(Symb) & SymbolRef::SF_Common)
241 Возвращает getCommonSymbolSizeImpl(Symb)
```

<a id="sym-1931822"></a>

## llvm::object::ObjectFile::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 245 · function

```
symbol_iterator_range llvm::object::ObjectFile::symbols() const
```

AST · строки 245–247

```
246 Возвращает symbol_iterator_range(symbol_begin(), symbol_end())
```

<a id="sym-1931823"></a>

## llvm::object::ObjectFile::section_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 249 · prototype

```
section_iterator llvm::object::ObjectFile::section_begin() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931824"></a>

## llvm::object::ObjectFile::section_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 250 · prototype

```
section_iterator llvm::object::ObjectFile::section_end() const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931825"></a>

## llvm::object::ObjectFile::sections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 253 · function

```
section_iterator_range llvm::object::ObjectFile::sections() const
```

AST · строки 253–255

```
254 Возвращает section_iterator_range(section_begin(), section_end())
```

<a id="sym-1931826"></a>

## llvm::object::ObjectFile::getBytesInAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 259 · prototype

```
uint8_t llvm::object::ObjectFile::getBytesInAddress() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931827"></a>

## llvm::object::ObjectFile::getFileFormatName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 261 · prototype

```
StringRef llvm::object::ObjectFile::getFileFormatName() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931828"></a>

## llvm::object::ObjectFile::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 262 · prototype

```
unsigned llvm::object::ObjectFile::getArch() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931829"></a>

## llvm::object::ObjectFile::getPlatformFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 265 · function

```
std::error_code llvm::object::ObjectFile::getPlatformFlags(unsigned & Result) const
```

AST · строки 265–268

```
266 Записывает в Result значение 0
267 Возвращает object_error::invalid_file_type
```

<a id="sym-1931830"></a>

## llvm::object::ObjectFile::isRelocatableObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 271 · prototype

```
bool llvm::object::ObjectFile::isRelocatableObject() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931831"></a>

## llvm::object::ObjectFile::createObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 278 · prototype

```
ErrorOr<OwningBinary<ObjectFile>> llvm::object::ObjectFile::createObjectFile(StringRef ObjectPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931832"></a>

## llvm::object::ObjectFile::createObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 281 · prototype

```
ErrorOr<std::unique_ptr<ObjectFile>> llvm::object::ObjectFile::createObjectFile(MemoryBufferRef Object,sys::fs::file_magic Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931833"></a>

## llvm::object::ObjectFile::createObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 283 · function

```
ErrorOr<std::unique_ptr<ObjectFile>> llvm::object::ObjectFile::createObjectFile(MemoryBufferRef Object)
```

Возвращает результат createObjectFile с аргументами Object, sys::fs::file_magic::unknown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–285

```
284 Возвращает createObjectFile(Object, sys::fs::file_magic::unknown)
```

<a id="sym-1931834"></a>

## llvm::object::ObjectFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 288 · function

```
bool llvm::object::ObjectFile::classof(const Binary * v)
```

Возвращает результат v->isObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–290

```
289 Возвращает v->isObject()
```

<a id="sym-1931835"></a>

## llvm::object::ObjectFile::createCOFFObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 293 · prototype

```
ErrorOr<std::unique_ptr<COFFObjectFile>> llvm::object::ObjectFile::createCOFFObjectFile(MemoryBufferRef Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931836"></a>

## llvm::object::ObjectFile::createELFObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 296 · prototype

```
ErrorOr<std::unique_ptr<ObjectFile>> llvm::object::ObjectFile::createELFObjectFile(MemoryBufferRef Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931837"></a>

## llvm::object::ObjectFile::createMachOObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 299 · prototype

```
ErrorOr<std::unique_ptr<MachOObjectFile>> llvm::object::ObjectFile::createMachOObjectFile(MemoryBufferRef Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931838"></a>

## llvm::object::SymbolRef::SymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 303 · function

```
llvm::object::SymbolRef::SymbolRef(DataRefImpl SymbolP,const ObjectFile * Owner)
```

AST · строки 303–304

```
304 Инициализирует — : BasicSymbolRef(SymbolP, Owner)
304 Пустое тело функции.
```

<a id="sym-1931839"></a>

## llvm::object::SymbolRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 306 · function

```
ErrorOr<StringRef> llvm::object::SymbolRef::getName() const
```

AST · строки 306–308

```
307 Возвращает getObject()->getSymbolName(getRawDataRefImpl())
```

<a id="sym-1931840"></a>

## llvm::object::SymbolRef::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 310 · function

```
ErrorOr<uint64_t> llvm::object::SymbolRef::getAddress() const
```

AST · строки 310–312

```
311 Возвращает getObject()->getSymbolAddress(getRawDataRefImpl())
```

<a id="sym-1931841"></a>

## llvm::object::SymbolRef::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 314 · function

```
uint64_t llvm::object::SymbolRef::getValue() const
```

AST · строки 314–316

```
315 Возвращает getObject()->getSymbolValue(getRawDataRefImpl())
```

<a id="sym-1931842"></a>

## llvm::object::SymbolRef::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 318 · function

```
uint32_t llvm::object::SymbolRef::getAlignment() const
```

AST · строки 318–320

```
319 Возвращает getObject()->getSymbolAlignment(getRawDataRefImpl())
```

<a id="sym-1931843"></a>

## llvm::object::SymbolRef::getCommonSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 322 · function

```
uint64_t llvm::object::SymbolRef::getCommonSize() const
```

AST · строки 322–324

```
323 Возвращает getObject()->getCommonSymbolSize(getRawDataRefImpl())
```

<a id="sym-1931844"></a>

## llvm::object::SymbolRef::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 326 · function

```
std::error_code llvm::object::SymbolRef::getSection(section_iterator & Result) const
```

AST · строки 326–328

```
327 Возвращает getObject()->getSymbolSection(getRawDataRefImpl(), Result)
```

<a id="sym-1931845"></a>

## llvm::object::SymbolRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 330 · function

```
SymbolRef::Type llvm::object::SymbolRef::getType() const
```

AST · строки 330–332

```
331 Возвращает getObject()->getSymbolType(getRawDataRefImpl())
```

<a id="sym-1931846"></a>

## llvm::object::SymbolRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 334 · function

```
const ObjectFile * llvm::object::SymbolRef::getObject() const
```

AST · строки 334–337

```
335 Объявляет — const SymbolicFile *O = BasicSymbolRef::getObject();
336 Возвращает cast<ObjectFile>(O)
```

<a id="sym-1931847"></a>

## llvm::object::SectionRef::SectionRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 341 · function

```
llvm::object::SectionRef::SectionRef(DataRefImpl SectionP,const ObjectFile * Owner)
```

AST · строки 341–344

```
343 Инициализирует — : SectionPimpl(SectionP) , OwningObject(Owner)
344 Пустое тело функции.
```

<a id="sym-1931848"></a>

## llvm::object::SectionRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 346 · function

```
bool llvm::object::SectionRef::operator ==(const SectionRef & Other) const
```

Результат определяет оператор == для левого операнда SectionPimpl и правого операнда Other.SectionPimpl.

AST · строки 346–348

```
347 Возвращает SectionPimpl == Other.SectionPimpl
```

<a id="sym-1931849"></a>

## llvm::object::SectionRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 350 · function

```
bool llvm::object::SectionRef::operator !=(const SectionRef & Other) const
```

Результат определяет оператор != для левого операнда SectionPimpl и правого операнда Other.SectionPimpl.

AST · строки 350–352

```
351 Возвращает SectionPimpl != Other.SectionPimpl
```

<a id="sym-1931850"></a>

## llvm::object::SectionRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 354 · function

```
bool llvm::object::SectionRef::operator <(const SectionRef & Other) const
```

Результат определяет оператор < для левого операнда SectionPimpl и правого операнда Other.SectionPimpl.

AST · строки 354–356

```
355 Возвращает SectionPimpl < Other.SectionPimpl
```

<a id="sym-1931851"></a>

## llvm::object::SectionRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 358 · function

```
void llvm::object::SectionRef::moveNext()
```

Возвращает результат OwningObject->moveSectionNext с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–360

```
359 Возвращает OwningObject->moveSectionNext(SectionPimpl)
```

<a id="sym-1931852"></a>

## llvm::object::SectionRef::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 362 · function

```
std::error_code llvm::object::SectionRef::getName(StringRef & Result) const
```

Возвращает результат OwningObject->getSectionName с аргументами SectionPimpl, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–364

```
363 Возвращает OwningObject->getSectionName(SectionPimpl, Result)
```

<a id="sym-1931853"></a>

## llvm::object::SectionRef::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 366 · function

```
uint64_t llvm::object::SectionRef::getAddress() const
```

Возвращает результат OwningObject->getSectionAddress с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–368

```
367 Возвращает OwningObject->getSectionAddress(SectionPimpl)
```

<a id="sym-1931854"></a>

## llvm::object::SectionRef::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 370 · function

```
uint64_t llvm::object::SectionRef::getSize() const
```

Возвращает результат OwningObject->getSectionSize с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–372

```
371 Возвращает OwningObject->getSectionSize(SectionPimpl)
```

<a id="sym-1931855"></a>

## llvm::object::SectionRef::getContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 374 · function

```
std::error_code llvm::object::SectionRef::getContents(StringRef & Result) const
```

Возвращает результат OwningObject->getSectionContents с аргументами SectionPimpl, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–376

```
375 Возвращает OwningObject->getSectionContents(SectionPimpl, Result)
```

<a id="sym-1931856"></a>

## llvm::object::SectionRef::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 378 · function

```
uint64_t llvm::object::SectionRef::getAlignment() const
```

Возвращает результат OwningObject->getSectionAlignment с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–380

```
379 Возвращает OwningObject->getSectionAlignment(SectionPimpl)
```

<a id="sym-1931857"></a>

## llvm::object::SectionRef::isText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 382 · function

```
bool llvm::object::SectionRef::isText() const
```

Возвращает результат OwningObject->isSectionText с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–384

```
383 Возвращает OwningObject->isSectionText(SectionPimpl)
```

<a id="sym-1931858"></a>

## llvm::object::SectionRef::isData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 386 · function

```
bool llvm::object::SectionRef::isData() const
```

Возвращает результат OwningObject->isSectionData с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–388

```
387 Возвращает OwningObject->isSectionData(SectionPimpl)
```

<a id="sym-1931859"></a>

## llvm::object::SectionRef::isBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 390 · function

```
bool llvm::object::SectionRef::isBSS() const
```

Возвращает результат OwningObject->isSectionBSS с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–392

```
391 Возвращает OwningObject->isSectionBSS(SectionPimpl)
```

<a id="sym-1931860"></a>

## llvm::object::SectionRef::isVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 394 · function

```
bool llvm::object::SectionRef::isVirtual() const
```

Возвращает результат OwningObject->isSectionVirtual с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–396

```
395 Возвращает OwningObject->isSectionVirtual(SectionPimpl)
```

<a id="sym-1931861"></a>

## llvm::object::SectionRef::relocation_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 398 · function

```
relocation_iterator llvm::object::SectionRef::relocation_begin() const
```

Возвращает результат OwningObject->section_rel_begin с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–400

```
399 Возвращает OwningObject->section_rel_begin(SectionPimpl)
```

<a id="sym-1931862"></a>

## llvm::object::SectionRef::relocation_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 402 · function

```
relocation_iterator llvm::object::SectionRef::relocation_end() const
```

Возвращает результат OwningObject->section_rel_end с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–404

```
403 Возвращает OwningObject->section_rel_end(SectionPimpl)
```

<a id="sym-1931863"></a>

## llvm::object::SectionRef::getRelocatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 406 · function

```
section_iterator llvm::object::SectionRef::getRelocatedSection() const
```

Возвращает результат OwningObject->getRelocatedSection с аргументами SectionPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–408

```
407 Возвращает OwningObject->getRelocatedSection(SectionPimpl)
```

<a id="sym-1931864"></a>

## llvm::object::SectionRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 410 · function

```
DataRefImpl llvm::object::SectionRef::getRawDataRefImpl() const
```

AST · строки 410–412

```
411 Возвращает SectionPimpl
```

<a id="sym-1931865"></a>

## llvm::object::SectionRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 414 · function

```
const ObjectFile * llvm::object::SectionRef::getObject() const
```

AST · строки 414–416

```
415 Возвращает OwningObject
```

<a id="sym-1931866"></a>

## llvm::object::RelocationRef::RelocationRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 419 · function

```
llvm::object::RelocationRef::RelocationRef(DataRefImpl RelocationP,const ObjectFile * Owner)
```

AST · строки 419–422

```
421 Инициализирует — : RelocationPimpl(RelocationP) , OwningObject(Owner)
422 Пустое тело функции.
```

<a id="sym-1931867"></a>

## llvm::object::RelocationRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 424 · function

```
bool llvm::object::RelocationRef::operator ==(const RelocationRef & Other) const
```

Результат определяет оператор == для левого операнда RelocationPimpl и правого операнда Other.RelocationPimpl.

AST · строки 424–426

```
425 Возвращает RelocationPimpl == Other.RelocationPimpl
```

<a id="sym-1931868"></a>

## llvm::object::RelocationRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 428 · function

```
void llvm::object::RelocationRef::moveNext()
```

Возвращает результат OwningObject->moveRelocationNext с аргументами RelocationPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–430

```
429 Возвращает OwningObject->moveRelocationNext(RelocationPimpl)
```

<a id="sym-1931869"></a>

## llvm::object::RelocationRef::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 432 · function

```
uint64_t llvm::object::RelocationRef::getOffset() const
```

Возвращает результат OwningObject->getRelocationOffset с аргументами RelocationPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–434

```
433 Возвращает OwningObject->getRelocationOffset(RelocationPimpl)
```

<a id="sym-1931870"></a>

## llvm::object::RelocationRef::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 436 · function

```
symbol_iterator llvm::object::RelocationRef::getSymbol() const
```

Возвращает результат OwningObject->getRelocationSymbol с аргументами RelocationPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–438

```
437 Возвращает OwningObject->getRelocationSymbol(RelocationPimpl)
```

<a id="sym-1931871"></a>

## llvm::object::RelocationRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 440 · function

```
uint64_t llvm::object::RelocationRef::getType() const
```

Возвращает результат OwningObject->getRelocationType с аргументами RelocationPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–442

```
441 Возвращает OwningObject->getRelocationType(RelocationPimpl)
```

<a id="sym-1931872"></a>

## llvm::object::RelocationRef::getTypeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 444 · function

```
void llvm::object::RelocationRef::getTypeName(SmallVectorImpl<char> & Result) const
```

Возвращает результат OwningObject->getRelocationTypeName с аргументами RelocationPimpl, Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–446

```
445 Возвращает OwningObject->getRelocationTypeName(RelocationPimpl, Result)
```

<a id="sym-1931873"></a>

## llvm::object::RelocationRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 448 · function

```
DataRefImpl llvm::object::RelocationRef::getRawDataRefImpl() const
```

AST · строки 448–450

```
449 Возвращает RelocationPimpl
```

<a id="sym-1931874"></a>

## llvm::object::RelocationRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ObjectFile.h, строка 452 · function

```
const ObjectFile * llvm::object::RelocationRef::getObject() const
```

AST · строки 452–454

```
453 Возвращает OwningObject
```

<a id="sym-1931875"></a>

## llvm::object::RelocToApply::RelocToApply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 39 · function

```
llvm::object::RelocToApply::RelocToApply(int64_t Value,char Width)
```

AST · строки 39–39

```
39 Инициализирует — : Value(Value), Width(Width)
39 Пустое тело функции.
```

<a id="sym-1931876"></a>

## llvm::object::RelocToApply::RelocToApply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 40 · function

```
llvm::object::RelocToApply::RelocToApply()
```

AST · строки 40–40

```
40 Инициализирует — : Value(0), Width(0)
40 Пустое тело функции.
```

<a id="sym-1931877"></a>

## llvm::object::RelocVisitor::RelocVisitor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 46 · function

```
llvm::object::RelocVisitor::RelocVisitor(const ObjectFile & Obj)
```

AST · строки 46–47

```
47 Инициализирует — : ObjToVisit(Obj), HasError(false)
47 Пустое тело функции.
```

<a id="sym-1931878"></a>

## llvm::object::RelocVisitor::visit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 52 · function

```
RelocToApply llvm::object::RelocVisitor::visit(uint32_t RelocType,RelocationRef R,uint64_t Value=0)
```

AST · строки 52–62

```
53 Если (isa<ELFObjectFileBase>(ObjToVisit))
54   Возвращает visitELF(RelocType, R, Value)
55 Если (isa<COFFObjectFile>(ObjToVisit))
56   Возвращает visitCOFF(RelocType, R, Value)
57 Если (isa<MachOObjectFile>(ObjToVisit))
58   Возвращает visitMachO(RelocType, R, Value)
60 Записывает в HasError значение true
61 Возвращает RelocToApply()
```

<a id="sym-1931879"></a>

## llvm::object::RelocVisitor::error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 64 · function

```
bool llvm::object::RelocVisitor::error()
```

AST · строки 64–64

```
64 Возвращает HasError
```

<a id="sym-1931880"></a>

## llvm::object::RelocVisitor::visitELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 70 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF(uint32_t RelocType,RelocationRef R,uint64_t Value)
```

AST · строки 70–203

```
71 Если (ObjToVisit.getBytesInAddress() == 8)
72   Выбор ветви — switch (ObjToVisit.getArch())
73     Ветка Triple::x86_64
74       Выбор ветви — switch (RelocType)
75         Ветка llvm::ELF::R_X86_64_NONE
76           Возвращает visitELF_X86_64_NONE(R)
77         Ветка llvm::ELF::R_X86_64_64
78           Возвращает visitELF_X86_64_64(R, Value)
79         Ветка llvm::ELF::R_X86_64_PC32
80           Возвращает visitELF_X86_64_PC32(R, Value)
81         Ветка llvm::ELF::R_X86_64_32
82           Возвращает visitELF_X86_64_32(R, Value)
83         Ветка llvm::ELF::R_X86_64_32S
84           Возвращает visitELF_X86_64_32S(R, Value)
85         Ветка default
86           Записывает в HasError значение true
87           Возвращает RelocToApply()
89     Ветка Triple::aarch64
90       Выбор ветви — switch (RelocType)
91         Ветка llvm::ELF::R_AARCH64_ABS32
92           Возвращает visitELF_AARCH64_ABS32(R, Value)
93         Ветка llvm::ELF::R_AARCH64_ABS64
94           Возвращает visitELF_AARCH64_ABS64(R, Value)
95         Ветка default
96           Записывает в HasError значение true
97           Возвращает RelocToApply()
99     Ветка Triple::mips64el
100     Ветка Triple::mips64
101       Выбор ветви — switch (RelocType)
102         Ветка llvm::ELF::R_MIPS_32
103           Возвращает visitELF_MIPS64_32(R, Value)
104         Ветка llvm::ELF::R_MIPS_64
105           Возвращает visitELF_MIPS64_64(R, Value)
106         Ветка default
107           Записывает в HasError значение true
108           Возвращает RelocToApply()
110     Ветка Triple::ppc64le
111     Ветка Triple::ppc64
112       Выбор ветви — switch (RelocType)
113         Ветка llvm::ELF::R_PPC64_ADDR32
114           Возвращает visitELF_PPC64_ADDR32(R, Value)
115         Ветка llvm::ELF::R_PPC64_ADDR64
116           Возвращает visitELF_PPC64_ADDR64(R, Value)
117         Ветка default
118           Записывает в HasError значение true
119           Возвращает RelocToApply()
121     Ветка Triple::systemz
122       Выбор ветви — switch (RelocType)
123         Ветка llvm::ELF::R_390_32
124           Возвращает visitELF_390_32(R, Value)
125         Ветка llvm::ELF::R_390_64
126           Возвращает visitELF_390_64(R, Value)
127         Ветка default
128           Записывает в HasError значение true
129           Возвращает RelocToApply()
131     Ветка Triple::sparcv9
132       Выбор ветви — switch (RelocType)
133         Ветка llvm::ELF::R_SPARC_32
134         Ветка llvm::ELF::R_SPARC_UA32
135           Возвращает visitELF_SPARCV9_32(R, Value)
136         Ветка llvm::ELF::R_SPARC_64
137         Ветка llvm::ELF::R_SPARC_UA64
138           Возвращает visitELF_SPARCV9_64(R, Value)
139         Ветка default
140           Записывает в HasError значение true
141           Возвращает RelocToApply()
143     Ветка default
144       Записывает в HasError значение true
145       Возвращает RelocToApply()
147 Иначе
147   Если (ObjToVisit.getBytesInAddress() == 4)
148     Выбор ветви — switch (ObjToVisit.getArch())
149       Ветка Triple::x86
150         Выбор ветви — switch (RelocType)
151           Ветка llvm::ELF::R_386_NONE
152             Возвращает visitELF_386_NONE(R)
153           Ветка llvm::ELF::R_386_32
154             Возвращает visitELF_386_32(R, Value)
155           Ветка llvm::ELF::R_386_PC32
156             Возвращает visitELF_386_PC32(R, Value)
157           Ветка default
158             Записывает в HasError значение true
159             Возвращает RelocToApply()
161       Ветка Triple::ppc
162         Выбор ветви — switch (RelocType)
163           Ветка llvm::ELF::R_PPC_ADDR32
164             Возвращает visitELF_PPC_ADDR32(R, Value)
165           Ветка default
166             Записывает в HasError значение true
167             Возвращает RelocToApply()
169       Ветка Triple::arm
170       Ветка Triple::armeb
171         Выбор ветви — switch (RelocType)
172           Ветка default
173             Записывает в HasError значение true
174             Возвращает RelocToApply()
175           Ветка llvm::ELF::R_ARM_ABS32
176             Возвращает visitELF_ARM_ABS32(R, Value)
178       Ветка Triple::mipsel
179       Ветка Triple::mips
180         Выбор ветви — switch (RelocType)
181           Ветка llvm::ELF::R_MIPS_32
182             Возвращает visitELF_MIPS_32(R, Value)
183           Ветка default
184             Записывает в HasError значение true
185             Возвращает RelocToApply()
187       Ветка Triple::sparc
188         Выбор ветви — switch (RelocType)
189           Ветка llvm::ELF::R_SPARC_32
190           Ветка llvm::ELF::R_SPARC_UA32
191             Возвращает visitELF_SPARC_32(R, Value)
192           Ветка default
193             Записывает в HasError значение true
194             Возвращает RelocToApply()
196       Ветка default
197         Записывает в HasError значение true
198         Возвращает RelocToApply()
200   Иначе
201     Вызывает report_fatal_error("Invalid word size in object file")
```

<a id="sym-1931881"></a>

## llvm::object::RelocVisitor::visitCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 205 · function

```
RelocToApply llvm::object::RelocVisitor::visitCOFF(uint32_t RelocType,RelocationRef R,uint64_t Value)
```

AST · строки 205–226

```
206 Выбор ветви — switch (ObjToVisit.getArch())
207   Ветка Triple::x86
208     Выбор ветви — switch (RelocType)
209       Ветка COFF::IMAGE_REL_I386_SECREL
210         Возвращает visitCOFF_I386_SECREL(R, Value)
211       Ветка COFF::IMAGE_REL_I386_DIR32
212         Возвращает visitCOFF_I386_DIR32(R, Value)
214     Выходит из ближайшего цикла или switch — break;
215   Ветка Triple::x86_64
216     Выбор ветви — switch (RelocType)
217       Ветка COFF::IMAGE_REL_AMD64_SECREL
218         Возвращает visitCOFF_AMD64_SECREL(R, Value)
219       Ветка COFF::IMAGE_REL_AMD64_ADDR64
220         Возвращает visitCOFF_AMD64_ADDR64(R, Value)
222     Выходит из ближайшего цикла или switch — break;
224 Записывает в HasError значение true
225 Возвращает RelocToApply()
```

<a id="sym-1931882"></a>

## llvm::object::RelocVisitor::visitMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 228 · function

```
RelocToApply llvm::object::RelocVisitor::visitMachO(uint32_t RelocType,RelocationRef R,uint64_t Value)
```

AST · строки 228–240

```
229 Выбор ветви — switch (ObjToVisit.getArch())
230   Ветка default
230     Выходит из ближайшего цикла или switch — break;
231   Ветка Triple::x86_64
232     Выбор ветви — switch (RelocType)
233       Ветка default
233         Выходит из ближайшего цикла или switch — break;
234       Ветка MachO::X86_64_RELOC_UNSIGNED
235         Возвращает visitMACHO_X86_64_UNSIGNED(R, Value)
238 Записывает в HasError значение true
239 Возвращает RelocToApply()
```

<a id="sym-1931883"></a>

## llvm::object::RelocVisitor::getELFAddend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 242 · function

```
int64_t llvm::object::RelocVisitor::getELFAddend(RelocationRef R)
```

AST · строки 242–247

```
243 Объявляет — ErrorOr<int64_t> AddendOrErr = ELFRelocationRef(R).getAddend();
244 Если (std::error_code EC = AddendOrErr.getError())
245   Вызывает report_fatal_error(EC.message())
246 Возвращает *AddendOrErr
```

<a id="sym-1931884"></a>

## llvm::object::RelocVisitor::getLengthMachO64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 249 · function

```
uint8_t llvm::object::RelocVisitor::getLengthMachO64(RelocationRef R)
```

AST · строки 249–252

```
250 Объявляет — const MachOObjectFile *Obj = cast<MachOObjectFile>(R.getObject());
251 Возвращает Obj->getRelocationLength(R.getRawDataRefImpl())
```

<a id="sym-1931885"></a>

## llvm::object::RelocVisitor::visitELF_386_NONE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 257 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_386_NONE(RelocationRef R)
```

Возвращает результат RelocToApply с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает RelocToApply(0, 0)
```

<a id="sym-1931886"></a>

## llvm::object::RelocVisitor::visitELF_386_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 263 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_386_32(RelocationRef R,uint64_t Value)
```

Возвращает результат RelocToApply с аргументами Value, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает RelocToApply(Value, 4)
```

<a id="sym-1931887"></a>

## llvm::object::RelocVisitor::visitELF_386_PC32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 267 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_386_PC32(RelocationRef R,uint64_t Value)
```

AST · строки 267–270

```
268 Объявляет — uint64_t Address = R.getOffset();
269 Возвращает RelocToApply(Value - Address, 4)
```

<a id="sym-1931888"></a>

## llvm::object::RelocVisitor::visitELF_X86_64_NONE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 273 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_X86_64_NONE(RelocationRef R)
```

Возвращает результат RelocToApply с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–275

```
274 Возвращает RelocToApply(0, 0)
```

<a id="sym-1931889"></a>

## llvm::object::RelocVisitor::visitELF_X86_64_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 276 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_X86_64_64(RelocationRef R,uint64_t Value)
```

AST · строки 276–279

```
277 Объявляет — int64_t Addend = getELFAddend(R);
278 Возвращает RelocToApply(Value + Addend, 8)
```

<a id="sym-1931890"></a>

## llvm::object::RelocVisitor::visitELF_X86_64_PC32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 280 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_X86_64_PC32(RelocationRef R,uint64_t Value)
```

AST · строки 280–284

```
281 Объявляет — int64_t Addend = getELFAddend(R);
282 Объявляет — uint64_t Address = R.getOffset();
283 Возвращает RelocToApply(Value + Addend - Address, 4)
```

<a id="sym-1931891"></a>

## llvm::object::RelocVisitor::visitELF_X86_64_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 285 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_X86_64_32(RelocationRef R,uint64_t Value)
```

AST · строки 285–289

```
286 Объявляет — int64_t Addend = getELFAddend(R);
287 Объявляет — uint32_t Res = (Value + Addend) & 0xFFFFFFFF;
288 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931892"></a>

## llvm::object::RelocVisitor::visitELF_X86_64_32S

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 290 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_X86_64_32S(RelocationRef R,uint64_t Value)
```

AST · строки 290–294

```
291 Объявляет — int64_t Addend = getELFAddend(R);
292 Объявляет — int32_t Res = (Value + Addend) & 0xFFFFFFFF;
293 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931893"></a>

## llvm::object::RelocVisitor::visitELF_PPC64_ADDR32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 297 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_PPC64_ADDR32(RelocationRef R,uint64_t Value)
```

AST · строки 297–301

```
298 Объявляет — int64_t Addend = getELFAddend(R);
299 Объявляет — uint32_t Res = (Value + Addend) & 0xFFFFFFFF;
300 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931894"></a>

## llvm::object::RelocVisitor::visitELF_PPC64_ADDR64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 302 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_PPC64_ADDR64(RelocationRef R,uint64_t Value)
```

AST · строки 302–305

```
303 Объявляет — int64_t Addend = getELFAddend(R);
304 Возвращает RelocToApply(Value + Addend, 8)
```

<a id="sym-1931895"></a>

## llvm::object::RelocVisitor::visitELF_PPC_ADDR32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 308 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_PPC_ADDR32(RelocationRef R,uint64_t Value)
```

AST · строки 308–312

```
309 Объявляет — int64_t Addend = getELFAddend(R);
310 Объявляет — uint32_t Res = (Value + Addend) & 0xFFFFFFFF;
311 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931896"></a>

## llvm::object::RelocVisitor::visitELF_MIPS_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 315 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_MIPS_32(RelocationRef R,uint64_t Value)
```

AST · строки 315–318

```
316 Объявляет — uint32_t Res = Value & 0xFFFFFFFF;
317 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931897"></a>

## llvm::object::RelocVisitor::visitELF_MIPS64_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 321 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_MIPS64_32(RelocationRef R,uint64_t Value)
```

AST · строки 321–325

```
322 Объявляет — int64_t Addend = getELFAddend(R);
323 Объявляет — uint32_t Res = (Value + Addend) & 0xFFFFFFFF;
324 Возвращает RelocToApply(Res, 4)
```

<a id="sym-1931898"></a>

## llvm::object::RelocVisitor::visitELF_MIPS64_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 327 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_MIPS64_64(RelocationRef R,uint64_t Value)
```

AST · строки 327–331

```
328 Объявляет — int64_t Addend = getELFAddend(R);
329 Объявляет — uint64_t Res = (Value + Addend);
330 Возвращает RelocToApply(Res, 8)
```

<a id="sym-1931899"></a>

## llvm::object::RelocVisitor::visitELF_AARCH64_ABS32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 334 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_AARCH64_ABS32(RelocationRef R,uint64_t Value)
```

AST · строки 334–343

```
335 Объявляет — int64_t Addend = getELFAddend(R);
336 Объявляет — int64_t Res = Value + Addend;
339 Если (Res < INT32_MIN || Res > UINT32_MAX)
340   Записывает в HasError значение true
342 Возвращает RelocToApply(static_cast<uint32_t>(Res), 4)
```

<a id="sym-1931900"></a>

## llvm::object::RelocVisitor::visitELF_AARCH64_ABS64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 345 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_AARCH64_ABS64(RelocationRef R,uint64_t Value)
```

AST · строки 345–348

```
346 Объявляет — int64_t Addend = getELFAddend(R);
347 Возвращает RelocToApply(Value + Addend, 8)
```

<a id="sym-1931901"></a>

## llvm::object::RelocVisitor::visitELF_390_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 351 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_390_32(RelocationRef R,uint64_t Value)
```

AST · строки 351–360

```
352 Объявляет — int64_t Addend = getELFAddend(R);
353 Объявляет — int64_t Res = Value + Addend;
356 Если (Res < INT32_MIN || Res > UINT32_MAX)
357   Записывает в HasError значение true
359 Возвращает RelocToApply(static_cast<uint32_t>(Res), 4)
```

<a id="sym-1931902"></a>

## llvm::object::RelocVisitor::visitELF_390_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 362 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_390_64(RelocationRef R,uint64_t Value)
```

AST · строки 362–365

```
363 Объявляет — int64_t Addend = getELFAddend(R);
364 Возвращает RelocToApply(Value + Addend, 8)
```

<a id="sym-1931903"></a>

## llvm::object::RelocVisitor::visitELF_SPARC_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 367 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_SPARC_32(RelocationRef R,uint32_t Value)
```

AST · строки 367–370

```
368 Объявляет — int32_t Addend = getELFAddend(R);
369 Возвращает RelocToApply(Value + Addend, 4)
```

<a id="sym-1931904"></a>

## llvm::object::RelocVisitor::visitELF_SPARCV9_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 372 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_SPARCV9_32(RelocationRef R,uint64_t Value)
```

AST · строки 372–375

```
373 Объявляет — int32_t Addend = getELFAddend(R);
374 Возвращает RelocToApply(Value + Addend, 4)
```

<a id="sym-1931905"></a>

## llvm::object::RelocVisitor::visitELF_SPARCV9_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 377 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_SPARCV9_64(RelocationRef R,uint64_t Value)
```

AST · строки 377–380

```
378 Объявляет — int64_t Addend = getELFAddend(R);
379 Возвращает RelocToApply(Value + Addend, 8)
```

<a id="sym-1931906"></a>

## llvm::object::RelocVisitor::visitELF_ARM_ABS32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 382 · function

```
RelocToApply llvm::object::RelocVisitor::visitELF_ARM_ABS32(RelocationRef R,uint64_t Value)
```

AST · строки 382–390

```
383 Объявляет — int64_t Res = Value;
386 Если (Res < INT32_MIN || Res > UINT32_MAX)
387   Записывает в HasError значение true
389 Возвращает RelocToApply(static_cast<uint32_t>(Res), 4)
```

<a id="sym-1931907"></a>

## llvm::object::RelocVisitor::visitCOFF_I386_SECREL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 393 · function

```
RelocToApply llvm::object::RelocVisitor::visitCOFF_I386_SECREL(RelocationRef R,uint64_t Value)
```

AST · строки 393–395

```
394 Возвращает RelocToApply(static_cast<uint32_t>(Value), /*Width=*/4)
```

<a id="sym-1931908"></a>

## llvm::object::RelocVisitor::visitCOFF_I386_DIR32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 397 · function

```
RelocToApply llvm::object::RelocVisitor::visitCOFF_I386_DIR32(RelocationRef R,uint64_t Value)
```

AST · строки 397–399

```
398 Возвращает RelocToApply(static_cast<uint32_t>(Value), /*Width=*/4)
```

<a id="sym-1931909"></a>

## llvm::object::RelocVisitor::visitCOFF_AMD64_SECREL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 402 · function

```
RelocToApply llvm::object::RelocVisitor::visitCOFF_AMD64_SECREL(RelocationRef R,uint64_t Value)
```

AST · строки 402–404

```
403 Возвращает RelocToApply(static_cast<uint32_t>(Value), /*Width=*/4)
```

<a id="sym-1931910"></a>

## llvm::object::RelocVisitor::visitCOFF_AMD64_ADDR64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 406 · function

```
RelocToApply llvm::object::RelocVisitor::visitCOFF_AMD64_ADDR64(RelocationRef R,uint64_t Value)
```

Возвращает результат RelocToApply с аргументами Value, /*Width=*/8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–408

```
407 Возвращает RelocToApply(Value, /*Width=*/8)
```

<a id="sym-1931911"></a>

## llvm::object::RelocVisitor::visitMACHO_X86_64_UNSIGNED

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/RelocVisitor.h, строка 411 · function

```
RelocToApply llvm::object::RelocVisitor::visitMACHO_X86_64_UNSIGNED(RelocationRef R,uint64_t Value)
```

AST · строки 411–415

```
412 Объявляет — uint8_t Length = getLengthMachO64(R);
413 Записывает в Length значение 1<<Length
414 Возвращает RelocToApply(Value, Length)
```

<a id="sym-1931912"></a>

## llvm::StackMapV1Parser::AccessorIterator::AccessorIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 28 · function

```
llvm::StackMapV1Parser::AccessorIterator::AccessorIterator(AccessorT A)
```

AST · строки 28–28

```
28 Инициализирует — : A(A)
28 Пустое тело функции.
```

<a id="sym-1931913"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 29 · function

```
AccessorIterator & llvm::StackMapV1Parser::AccessorIterator::operator ++()
```

Границы Ctags · строки 29–29

```
29 Записывает в A значение A.next()
29 Возвращает *this
```

<a id="sym-1931914"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 30 · function

```
AccessorIterator llvm::StackMapV1Parser::AccessorIterator::operator ++(int)
```

AST · строки 30–34

```
31 Объявляет — auto tmp = *this;
32 Операция — ++*this
33 Возвращает tmp
```

<a id="sym-1931915"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 36 · function

```
bool llvm::StackMapV1Parser::AccessorIterator::operator ==(const AccessorIterator & Other)
```

Результат определяет оператор == для левого операнда A.P и правого операнда Other.A.P.

AST · строки 36–38

```
37 Возвращает A.P == Other.A.P
```

<a id="sym-1931916"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 40 · function

```
bool llvm::StackMapV1Parser::AccessorIterator::operator !=(const AccessorIterator & Other)
```

AST · строки 40–40

```
40 Возвращает !(*this == Other)
```

<a id="sym-1931917"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 42 · function

```
AccessorT & llvm::StackMapV1Parser::AccessorIterator::operator *()
```

Границы Ctags · строки 42–42

```
42 Возвращает A
```

<a id="sym-1931918"></a>

## llvm::StackMapV1Parser::AccessorIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 43 · function

```
AccessorT * llvm::StackMapV1Parser::AccessorIterator::operator ->()
```

Применяет унарный оператор & к A и возвращает результат.

AST · строки 43–43

```
43 Возвращает &A
```

<a id="sym-1931919"></a>

## llvm::StackMapV1Parser::FunctionAccessor::getFunctionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 55 · function

```
uint64_t llvm::StackMapV1Parser::FunctionAccessor::getFunctionAddress() const
```

AST · строки 55–57

```
56 Возвращает read<uint64_t>(P)
```

<a id="sym-1931920"></a>

## llvm::StackMapV1Parser::FunctionAccessor::getStackSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 60 · function

```
uint32_t llvm::StackMapV1Parser::FunctionAccessor::getStackSize() const
```

AST · строки 60–62

```
61 Возвращает read<uint64_t>(P + sizeof(uint64_t))
```

<a id="sym-1931921"></a>

## llvm::StackMapV1Parser::FunctionAccessor::FunctionAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 65 · function

```
llvm::StackMapV1Parser::FunctionAccessor::FunctionAccessor(const uint8_t * P)
```

AST · строки 65–65

```
65 Инициализирует — : P(P)
65 Пустое тело функции.
```

<a id="sym-1931922"></a>

## llvm::StackMapV1Parser::FunctionAccessor::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 69 · function

```
FunctionAccessor llvm::StackMapV1Parser::FunctionAccessor::next() const
```

Возвращает результат FunctionAccessor с аргументами P + FunctionAccessorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает FunctionAccessor(P + FunctionAccessorSize)
```

<a id="sym-1931923"></a>

## llvm::StackMapV1Parser::ConstantAccessor::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 82 · function

```
uint64_t llvm::StackMapV1Parser::ConstantAccessor::getValue() const
```

AST · строки 82–82

```
82 Возвращает read<uint64_t>(P)
```

<a id="sym-1931924"></a>

## llvm::StackMapV1Parser::ConstantAccessor::ConstantAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 86 · function

```
llvm::StackMapV1Parser::ConstantAccessor::ConstantAccessor(const uint8_t * P)
```

AST · строки 86–86

```
86 Инициализирует — : P(P)
86 Пустое тело функции.
```

<a id="sym-1931925"></a>

## llvm::StackMapV1Parser::ConstantAccessor::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 90 · function

```
ConstantAccessor llvm::StackMapV1Parser::ConstantAccessor::next() const
```

Возвращает результат ConstantAccessor с аргументами P + ConstantAccessorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает ConstantAccessor(P + ConstantAccessorSize)
```

<a id="sym-1931926"></a>

## llvm::StackMapV1Parser::LocationAccessor::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 112 · function

```
LocationKind llvm::StackMapV1Parser::LocationAccessor::getKind() const
```

Возвращает результат LocationKind с аргументами P[KindOffset]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает LocationKind(P[KindOffset])
```

<a id="sym-1931927"></a>

## llvm::StackMapV1Parser::LocationAccessor::getDwarfRegNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 117 · function

```
uint16_t llvm::StackMapV1Parser::LocationAccessor::getDwarfRegNum() const
```

AST · строки 117–119

```
118 Возвращает read<uint16_t>(P + DwarfRegNumOffset)
```

<a id="sym-1931928"></a>

## llvm::StackMapV1Parser::LocationAccessor::getSmallConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 122 · function

```
uint32_t llvm::StackMapV1Parser::LocationAccessor::getSmallConstant() const
```

AST · строки 122–125

```
123 Вызывает assert(getKind() == LocationKind::Constant && "Not a small constant.")
124 Возвращает read<uint32_t>(P + SmallConstantOffset)
```

<a id="sym-1931929"></a>

## llvm::StackMapV1Parser::LocationAccessor::getConstantIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 128 · function

```
uint32_t llvm::StackMapV1Parser::LocationAccessor::getConstantIndex() const
```

AST · строки 128–132

```
129 Вызывает assert(getKind() == LocationKind::ConstantIndex && "Not a constant-index.")
131 Возвращает read<uint32_t>(P + SmallConstantOffset)
```

<a id="sym-1931930"></a>

## llvm::StackMapV1Parser::LocationAccessor::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 135 · function

```
int32_t llvm::StackMapV1Parser::LocationAccessor::getOffset() const
```

AST · строки 135–140

```
136 Вызывает assert((getKind() == LocationKind::Direct || getKind() == LocationKind::Indirect) && "Not direct or indirect.")
139 Возвращает read<int32_t>(P + SmallConstantOffset)
```

<a id="sym-1931931"></a>

## llvm::StackMapV1Parser::LocationAccessor::LocationAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 144 · function

```
llvm::StackMapV1Parser::LocationAccessor::LocationAccessor(const uint8_t * P)
```

AST · строки 144–144

```
144 Инициализирует — : P(P)
144 Пустое тело функции.
```

<a id="sym-1931932"></a>

## llvm::StackMapV1Parser::LocationAccessor::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 146 · function

```
LocationAccessor llvm::StackMapV1Parser::LocationAccessor::next() const
```

Возвращает результат LocationAccessor с аргументами P + LocationAccessorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает LocationAccessor(P + LocationAccessorSize)
```

<a id="sym-1931933"></a>

## llvm::StackMapV1Parser::LiveOutAccessor::getDwarfRegNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 165 · function

```
uint16_t llvm::StackMapV1Parser::LiveOutAccessor::getDwarfRegNum() const
```

AST · строки 165–167

```
166 Возвращает read<uint16_t>(P + DwarfRegNumOffset)
```

<a id="sym-1931934"></a>

## llvm::StackMapV1Parser::LiveOutAccessor::getSizeInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 170 · function

```
unsigned llvm::StackMapV1Parser::LiveOutAccessor::getSizeInBytes() const
```

AST · строки 170–172

```
171 Возвращает read<uint8_t>(P + SizeOffset)
```

<a id="sym-1931935"></a>

## llvm::StackMapV1Parser::LiveOutAccessor::LiveOutAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 176 · function

```
llvm::StackMapV1Parser::LiveOutAccessor::LiveOutAccessor(const uint8_t * P)
```

AST · строки 176–176

```
176 Инициализирует — : P(P)
176 Пустое тело функции.
```

<a id="sym-1931936"></a>

## llvm::StackMapV1Parser::LiveOutAccessor::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 178 · function

```
LiveOutAccessor llvm::StackMapV1Parser::LiveOutAccessor::next() const
```

Возвращает результат LiveOutAccessor с аргументами P + LiveOutAccessorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает LiveOutAccessor(P + LiveOutAccessorSize)
```

<a id="sym-1931937"></a>

## llvm::StackMapV1Parser::RecordAccessor::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 199 · function

```
uint64_t llvm::StackMapV1Parser::RecordAccessor::getID() const
```

AST · строки 199–201

```
200 Возвращает read<uint64_t>(P + PatchpointIDOffset)
```

<a id="sym-1931938"></a>

## llvm::StackMapV1Parser::RecordAccessor::getInstructionOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 205 · function

```
uint32_t llvm::StackMapV1Parser::RecordAccessor::getInstructionOffset() const
```

AST · строки 205–207

```
206 Возвращает read<uint32_t>(P + InstructionOffsetOffset)
```

<a id="sym-1931939"></a>

## llvm::StackMapV1Parser::RecordAccessor::getNumLocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 210 · function

```
uint16_t llvm::StackMapV1Parser::RecordAccessor::getNumLocations() const
```

AST · строки 210–212

```
211 Возвращает read<uint16_t>(P + NumLocationsOffset)
```

<a id="sym-1931940"></a>

## llvm::StackMapV1Parser::RecordAccessor::getLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 215 · function

```
LocationAccessor llvm::StackMapV1Parser::RecordAccessor::getLocation(unsigned LocationIndex) const
```

AST · строки 215–219

```
216 Объявляет — unsigned LocationOffset = LocationListOffset + LocationIndex * LocationSize;
218 Возвращает LocationAccessor(P + LocationOffset)
```

<a id="sym-1931941"></a>

## llvm::StackMapV1Parser::RecordAccessor::location_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 222 · function

```
location_iterator llvm::StackMapV1Parser::RecordAccessor::location_begin() const
```

AST · строки 222–224

```
223 Возвращает location_iterator(getLocation(0))
```

<a id="sym-1931942"></a>

## llvm::StackMapV1Parser::RecordAccessor::location_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 227 · function

```
location_iterator llvm::StackMapV1Parser::RecordAccessor::location_end() const
```

AST · строки 227–229

```
228 Возвращает location_iterator(getLocation(getNumLocations()))
```

<a id="sym-1931943"></a>

## llvm::StackMapV1Parser::RecordAccessor::locations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 232 · function

```
iterator_range<location_iterator> llvm::StackMapV1Parser::RecordAccessor::locations() const
```

AST · строки 232–234

```
233 Возвращает make_range(location_begin(), location_end())
```

<a id="sym-1931944"></a>

## llvm::StackMapV1Parser::RecordAccessor::getNumLiveOuts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 237 · function

```
uint16_t llvm::StackMapV1Parser::RecordAccessor::getNumLiveOuts() const
```

AST · строки 237–239

```
238 Возвращает read<uint16_t>(P + getNumLiveOutsOffset())
```

<a id="sym-1931945"></a>

## llvm::StackMapV1Parser::RecordAccessor::getLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 242 · function

```
LiveOutAccessor llvm::StackMapV1Parser::RecordAccessor::getLiveOut(unsigned LiveOutIndex) const
```

AST · строки 242–246

```
243 Объявляет — unsigned LiveOutOffset = getNumLiveOutsOffset() + sizeof(uint16_t) + LiveOutIndex * LiveOutSize;
245 Возвращает LiveOutAccessor(P + LiveOutOffset)
```

<a id="sym-1931946"></a>

## llvm::StackMapV1Parser::RecordAccessor::liveouts_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 249 · function

```
liveout_iterator llvm::StackMapV1Parser::RecordAccessor::liveouts_begin() const
```

AST · строки 249–251

```
250 Возвращает liveout_iterator(getLiveOut(0))
```

<a id="sym-1931947"></a>

## llvm::StackMapV1Parser::RecordAccessor::liveouts_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 255 · function

```
liveout_iterator llvm::StackMapV1Parser::RecordAccessor::liveouts_end() const
```

AST · строки 255–257

```
256 Возвращает liveout_iterator(getLiveOut(getNumLiveOuts()))
```

<a id="sym-1931948"></a>

## llvm::StackMapV1Parser::RecordAccessor::liveouts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 260 · function

```
iterator_range<liveout_iterator> llvm::StackMapV1Parser::RecordAccessor::liveouts() const
```

AST · строки 260–262

```
261 Возвращает make_range(liveouts_begin(), liveouts_end())
```

<a id="sym-1931949"></a>

## llvm::StackMapV1Parser::RecordAccessor::RecordAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 266 · function

```
llvm::StackMapV1Parser::RecordAccessor::RecordAccessor(const uint8_t * P)
```

AST · строки 266–266

```
266 Инициализирует — : P(P)
266 Пустое тело функции.
```

<a id="sym-1931950"></a>

## llvm::StackMapV1Parser::RecordAccessor::getNumLiveOutsOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 268 · function

```
unsigned llvm::StackMapV1Parser::RecordAccessor::getNumLiveOutsOffset() const
```

AST · строки 268–271

```
269 Возвращает LocationListOffset + LocationSize * getNumLocations() + sizeof(uint16_t)
```

<a id="sym-1931951"></a>

## llvm::StackMapV1Parser::RecordAccessor::getSizeInBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 273 · function

```
unsigned llvm::StackMapV1Parser::RecordAccessor::getSizeInBytes() const
```

AST · строки 273–277

```
274 Объявляет — unsigned RecordSize = getNumLiveOutsOffset() + sizeof(uint16_t) + getNumLiveOuts() * LiveOutSize;
276 Возвращает (RecordSize + 7) & ~0x7
```

<a id="sym-1931952"></a>

## llvm::StackMapV1Parser::RecordAccessor::next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 279 · function

```
RecordAccessor llvm::StackMapV1Parser::RecordAccessor::next() const
```

AST · строки 279–281

```
280 Возвращает RecordAccessor(P + getSizeInBytes())
```

<a id="sym-1931953"></a>

## llvm::StackMapV1Parser::StackMapV1Parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 298 · function

```
llvm::StackMapV1Parser::StackMapV1Parser(ArrayRef<uint8_t> StackMapSection)
```

AST · строки 298–313

```
299 Инициализирует — : StackMapSection(StackMapSection)
300 Записывает в ConstantsListOffset значение FunctionListOffset + getNumFunctions() * FunctionSize
302 Вызывает assert(StackMapSection[0] == 1 && "StackMapV1Parser can only parse version 1 stackmaps")
305 Объявляет — unsigned CurrentRecordOffset = ConstantsListOffset + getNumConstants() * ConstantSize;
308 Цикл — for (unsigned I = 0, E = getNumRecords(); I != E; ++I)
309   Вызывает StackMapRecordOffsets.push_back(CurrentRecordOffset)
310   Обновляет CurrentRecordOffset операцией += с RecordAccessor(&StackMapSection[CurrentRecordOffset]).getSizeInBytes()
```

<a id="sym-1931954"></a>

## llvm::StackMapV1Parser::getVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 320 · function

```
unsigned llvm::StackMapV1Parser::getVersion() const
```

AST · строки 320–320

```
320 Возвращает 1
```

<a id="sym-1931955"></a>

## llvm::StackMapV1Parser::getNumFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 323 · function

```
uint32_t llvm::StackMapV1Parser::getNumFunctions() const
```

AST · строки 323–325

```
324 Возвращает read<uint32_t>(&StackMapSection[NumFunctionsOffset])
```

<a id="sym-1931956"></a>

## llvm::StackMapV1Parser::getNumConstants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 328 · function

```
uint32_t llvm::StackMapV1Parser::getNumConstants() const
```

AST · строки 328–330

```
329 Возвращает read<uint32_t>(&StackMapSection[NumConstantsOffset])
```

<a id="sym-1931957"></a>

## llvm::StackMapV1Parser::getNumRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 333 · function

```
uint32_t llvm::StackMapV1Parser::getNumRecords() const
```

AST · строки 333–335

```
334 Возвращает read<uint32_t>(&StackMapSection[NumRecordsOffset])
```

<a id="sym-1931958"></a>

## llvm::StackMapV1Parser::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 338 · function

```
FunctionAccessor llvm::StackMapV1Parser::getFunction(unsigned FunctionIndex) const
```

AST · строки 338–341

```
339 Возвращает FunctionAccessor(StackMapSection.data() + getFunctionOffset(FunctionIndex))
```

<a id="sym-1931959"></a>

## llvm::StackMapV1Parser::functions_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 344 · function

```
function_iterator llvm::StackMapV1Parser::functions_begin() const
```

AST · строки 344–346

```
345 Возвращает function_iterator(getFunction(0))
```

<a id="sym-1931960"></a>

## llvm::StackMapV1Parser::functions_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 349 · function

```
function_iterator llvm::StackMapV1Parser::functions_end() const
```

AST · строки 349–353

```
350 Возвращает function_iterator( FunctionAccessor(StackMapSection.data() + getFunctionOffset(getNumFunctions())))
```

<a id="sym-1931961"></a>

## llvm::StackMapV1Parser::functions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 356 · function

```
iterator_range<function_iterator> llvm::StackMapV1Parser::functions() const
```

AST · строки 356–358

```
357 Возвращает make_range(functions_begin(), functions_end())
```

<a id="sym-1931962"></a>

## llvm::StackMapV1Parser::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 361 · function

```
ConstantAccessor llvm::StackMapV1Parser::getConstant(unsigned ConstantIndex) const
```

AST · строки 361–364

```
362 Возвращает ConstantAccessor(StackMapSection.data() + getConstantOffset(ConstantIndex))
```

<a id="sym-1931963"></a>

## llvm::StackMapV1Parser::constants_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 367 · function

```
constant_iterator llvm::StackMapV1Parser::constants_begin() const
```

AST · строки 367–369

```
368 Возвращает constant_iterator(getConstant(0))
```

<a id="sym-1931964"></a>

## llvm::StackMapV1Parser::constants_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 372 · function

```
constant_iterator llvm::StackMapV1Parser::constants_end() const
```

AST · строки 372–376

```
373 Возвращает constant_iterator( ConstantAccessor(StackMapSection.data() + getConstantOffset(getNumConstants())))
```

<a id="sym-1931965"></a>

## llvm::StackMapV1Parser::constants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 379 · function

```
iterator_range<constant_iterator> llvm::StackMapV1Parser::constants() const
```

AST · строки 379–381

```
380 Возвращает make_range(constants_begin(), constants_end())
```

<a id="sym-1931966"></a>

## llvm::StackMapV1Parser::getRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 384 · function

```
RecordAccessor llvm::StackMapV1Parser::getRecord(unsigned RecordIndex) const
```

AST · строки 384–387

```
385 Объявляет — std::size_t RecordOffset = StackMapRecordOffsets[RecordIndex];
386 Возвращает RecordAccessor(StackMapSection.data() + RecordOffset)
```

<a id="sym-1931967"></a>

## llvm::StackMapV1Parser::records_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 390 · function

```
record_iterator llvm::StackMapV1Parser::records_begin() const
```

AST · строки 390–394

```
391 Если (getNumRecords() == 0)
392   Возвращает record_iterator(RecordAccessor(nullptr))
393 Возвращает record_iterator(getRecord(0))
```

<a id="sym-1931968"></a>

## llvm::StackMapV1Parser::records_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 397 · function

```
record_iterator llvm::StackMapV1Parser::records_end() const
```

AST · строки 397–404

```
401 Если (getNumRecords() == 0)
402   Возвращает record_iterator(RecordAccessor(nullptr))
403 Возвращает record_iterator(getRecord(getNumRecords() - 1).next())
```

<a id="sym-1931969"></a>

## llvm::StackMapV1Parser::records

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 407 · function

```
iterator_range<record_iterator> llvm::StackMapV1Parser::records() const
```

AST · строки 407–409

```
408 Возвращает make_range(records_begin(), records_end())
```

<a id="sym-1931970"></a>

## llvm::StackMapV1Parser::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 414 · function

```
T llvm::StackMapV1Parser::read(const uint8_t * P)
```

AST · строки 414–416

```
415 Возвращает support::endian::read<T, Endianness, 1>(P)
```

<a id="sym-1931971"></a>

## llvm::StackMapV1Parser::getFunctionOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 427 · function

```
std::size_t llvm::StackMapV1Parser::getFunctionOffset(unsigned FunctionIndex) const
```

AST · строки 427–429

```
428 Возвращает FunctionListOffset + FunctionIndex * FunctionSize
```

<a id="sym-1931972"></a>

## llvm::StackMapV1Parser::getConstantOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/StackMapParser.h, строка 431 · function

```
std::size_t llvm::StackMapV1Parser::getConstantOffset(unsigned ConstantIndex) const
```

AST · строки 431–433

```
432 Возвращает ConstantsListOffset + ConstantIndex * ConstantSize
```

<a id="sym-1931973"></a>

## llvm::object::computeSymbolSizes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolSize.h, строка 19 · prototype

```
std::vector<std::pair<SymbolRef,uint64_t>> llvm::object::computeSymbolSizes(const ObjectFile & O)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931974"></a>

## llvm::object::DataRefImpl::DataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 29 · function

```
llvm::object::DataRefImpl::DataRefImpl()
```

AST · строки 29–29

```
29 Вызывает std::memset(this, 0, sizeof(DataRefImpl))
```

<a id="sym-1931975"></a>

## llvm::object::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 32 · function

```
bool llvm::object::operator ==(const DataRefImpl & a,const DataRefImpl & b)
```

AST · строки 32–36

```
35 Возвращает std::memcmp(&a, &b, sizeof(DataRefImpl)) == 0
```

<a id="sym-1931976"></a>

## llvm::object::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 38 · function

```
bool llvm::object::operator !=(const DataRefImpl & a,const DataRefImpl & b)
```

AST · строки 38–40

```
39 Возвращает !operator==(a, b)
```

<a id="sym-1931977"></a>

## llvm::object::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 42 · function

```
bool llvm::object::operator <(const DataRefImpl & a,const DataRefImpl & b)
```

AST · строки 42–46

```
45 Возвращает std::memcmp(&a, &b, sizeof(DataRefImpl)) < 0
```

<a id="sym-1931978"></a>

## llvm::object::content_iterator::content_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 59 · function

```
llvm::object::content_iterator::content_iterator(content_type symb)
```

AST · строки 59–59

```
59 Инициализирует — : Current(symb)
59 Пустое тело функции.
```

<a id="sym-1931979"></a>

## llvm::object::content_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 61 · function

```
const content_type * llvm::object::content_iterator::operator ->() const
```

Применяет унарный оператор & к Current и возвращает результат.

AST · строки 61–61

```
61 Возвращает &Current
```

<a id="sym-1931980"></a>

## llvm::object::content_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 63 · function

```
const content_type & llvm::object::content_iterator::operator *() const
```

Границы Ctags · строки 63–63

```
63 Возвращает Current
```

<a id="sym-1931981"></a>

## llvm::object::content_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 65 · function

```
bool llvm::object::content_iterator::operator ==(const content_iterator & other) const
```

Результат определяет оператор == для левого операнда Current и правого операнда other.Current.

AST · строки 65–67

```
66 Возвращает Current == other.Current
```

<a id="sym-1931982"></a>

## llvm::object::content_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 69 · function

```
bool llvm::object::content_iterator::operator !=(const content_iterator & other) const
```

AST · строки 69–71

```
70 Возвращает !(*this == other)
```

<a id="sym-1931983"></a>

## llvm::object::content_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 73 · function

```
content_iterator & llvm::object::content_iterator::operator ++()
```

Границы Ctags · строки 73–76

```
74 Вызывает Current.moveNext()
75 Возвращает *this
```

<a id="sym-1931984"></a>

## llvm::object::BasicSymbolRef::BasicSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 104 · function

```
llvm::object::BasicSymbolRef::BasicSymbolRef()
```

AST · строки 104–104

```
104 Инициализирует — : OwningObject(nullptr)
104 Пустое тело функции.
```

<a id="sym-1931985"></a>

## llvm::object::BasicSymbolRef::BasicSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 105 · prototype

```
llvm::object::BasicSymbolRef::BasicSymbolRef(DataRefImpl SymbolP,const SymbolicFile * Owner)
```

[Разбор связанной реализации](symbols-1933.md#sym-1932006)

<a id="sym-1931986"></a>

## llvm::object::BasicSymbolRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 107 · prototype

```
bool llvm::object::BasicSymbolRef::operator ==(const BasicSymbolRef & Other) const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932007)

<a id="sym-1931987"></a>

## llvm::object::BasicSymbolRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 108 · prototype

```
bool llvm::object::BasicSymbolRef::operator <(const BasicSymbolRef & Other) const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932008)

<a id="sym-1931988"></a>

## llvm::object::BasicSymbolRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 110 · prototype

```
void llvm::object::BasicSymbolRef::moveNext()
```

[Разбор связанной реализации](symbols-1933.md#sym-1932009)

<a id="sym-1931989"></a>

## llvm::object::BasicSymbolRef::printName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 112 · prototype

```
std::error_code llvm::object::BasicSymbolRef::printName(raw_ostream & OS) const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932010)

<a id="sym-1931990"></a>

## llvm::object::BasicSymbolRef::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 115 · prototype

```
uint32_t llvm::object::BasicSymbolRef::getFlags() const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932011)

Комментарий исходника

```
Get symbol flags (bitwise OR of SymbolRef::Flags)
```

<a id="sym-1931991"></a>

## llvm::object::BasicSymbolRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 117 · prototype

```
DataRefImpl llvm::object::BasicSymbolRef::getRawDataRefImpl() const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932012)

<a id="sym-1931992"></a>

## llvm::object::BasicSymbolRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 118 · prototype

```
const SymbolicFile * llvm::object::BasicSymbolRef::getObject() const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932013)

<a id="sym-1931993"></a>

## llvm::object::SymbolicFile::SymbolicFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 126 · prototype

```
llvm::object::SymbolicFile::SymbolicFile(unsigned int Type,MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1931994"></a>

## llvm::object::SymbolicFile::moveSymbolNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 129 · prototype

```
void llvm::object::SymbolicFile::moveSymbolNext(DataRefImpl & Symb) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931995"></a>

## llvm::object::SymbolicFile::printSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 131 · prototype

```
std::error_code llvm::object::SymbolicFile::printSymbolName(raw_ostream & OS,DataRefImpl Symb) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931996"></a>

## llvm::object::SymbolicFile::getSymbolFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 134 · prototype

```
uint32_t llvm::object::SymbolicFile::getSymbolFlags(DataRefImpl Symb) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931997"></a>

## llvm::object::SymbolicFile::symbol_begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 136 · prototype

```
basic_symbol_iterator llvm::object::SymbolicFile::symbol_begin_impl() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931998"></a>

## llvm::object::SymbolicFile::symbol_end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 138 · prototype

```
basic_symbol_iterator llvm::object::SymbolicFile::symbol_end_impl() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1931999"></a>

## llvm::object::SymbolicFile::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 141 · function

```
basic_symbol_iterator llvm::object::SymbolicFile::symbol_begin() const
```

Возвращает результат symbol_begin_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает symbol_begin_impl()
```

<a id="sym-1932000"></a>

## llvm::object::SymbolicFile::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 144 · function

```
basic_symbol_iterator llvm::object::SymbolicFile::symbol_end() const
```

Возвращает результат symbol_end_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–146

```
145 Возвращает symbol_end_impl()
```

