# Записи 1923001–1924000

[По модулям](README.md) · [Предыдущий том](symbols-1923.md) · [Следующий том](symbols-1925.md)

<a id="sym-1923001"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 51 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeVTable & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923002"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 52 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeVTableShape & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923003"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 53 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolUnknown & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923004"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 54 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolUsingNamespace & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923005"></a>

## llvm::PDBSymbol::PDBSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 44 · prototype

```
llvm::PDBSymbol::PDBSymbol(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923006"></a>

## llvm::PDBSymbol::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 48 · prototype

```
std::unique_ptr<PDBSymbol> llvm::PDBSymbol::create(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923007"></a>

## llvm::PDBSymbol::~PDBSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 50 · prototype

```
llvm::PDBSymbol::~PDBSymbol()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923008"></a>

## llvm::PDBSymbol::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 56 · prototype

```
void llvm::PDBSymbol::dump(PDBSymDumper & Dumper) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923009"></a>

## llvm::PDBSymbol::defaultDump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 57 · prototype

```
void llvm::PDBSymbol::defaultDump(raw_ostream & OS,int Indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923010"></a>

## llvm::PDBSymbol::getSymTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 59 · prototype

```
PDB_SymType llvm::PDBSymbol::getSymTag() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923011"></a>

## llvm::PDBSymbol::findOneChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 61 · function

```
std::unique_ptr<T> llvm::PDBSymbol::findOneChild() const
```

AST · строки 61–64

```
62 Объявляет — auto Enumerator(findAllChildren<T>());
63 Возвращает Enumerator->getNext()
```

<a id="sym-1923012"></a>

## llvm::PDBSymbol::findAllChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 67 · function

```
std::unique_ptr<ConcreteSymbolEnumerator<T>> llvm::PDBSymbol::findAllChildren() const
```

AST · строки 67–70

```
68 Объявляет — auto BaseIter = RawSymbol->findChildren(T::Tag);
69 Возвращает llvm::make_unique<ConcreteSymbolEnumerator<T>>(std::move(BaseIter))
```

<a id="sym-1923013"></a>

## llvm::PDBSymbol::findAllChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 71 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::findAllChildren(PDB_SymType Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923014"></a>

## llvm::PDBSymbol::findAllChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 72 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::findAllChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923015"></a>

## llvm::PDBSymbol::findChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 75 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::findChildren(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923016"></a>

## llvm::PDBSymbol::findChildrenByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 77 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::findChildrenByRVA(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags,uint32_t RVA) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923017"></a>

## llvm::PDBSymbol::findInlineFramesByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 81 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::findInlineFramesByRVA(uint32_t RVA) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923018"></a>

## llvm::PDBSymbol::getRawSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 83 · function

```
const IPDBRawSymbol & llvm::PDBSymbol::getRawSymbol() const
```

Границы Ctags · строки 83–83

```
83 Возвращает *RawSymbol
```

<a id="sym-1923019"></a>

## llvm::PDBSymbol::getRawSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 84 · function

```
IPDBRawSymbol & llvm::PDBSymbol::getRawSymbol()
```

Границы Ctags · строки 84–84

```
84 Возвращает *RawSymbol
```

<a id="sym-1923020"></a>

## llvm::PDBSymbol::getSession

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 86 · function

```
const IPDBSession & llvm::PDBSymbol::getSession() const
```

Границы Ctags · строки 86–86

```
86 Возвращает Session
```

<a id="sym-1923021"></a>

## llvm::PDBSymbol::getChildStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbol.h, строка 88 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbol::getChildStats(TagStats & Stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923022"></a>

## llvm::PDBSymbolAnnotation::PDBSymbolAnnotation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolAnnotation.h, строка 22 · prototype

```
llvm::PDBSymbolAnnotation::PDBSymbolAnnotation(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923023"></a>

## llvm::PDBSymbolAnnotation::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolAnnotation.h, строка 25 · prototype

```
llvm::PDBSymbolAnnotation::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Annotation)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923024"></a>

## llvm::PDBSymbolBlock::PDBSymbolBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolBlock.h, строка 22 · prototype

```
llvm::PDBSymbolBlock::PDBSymbolBlock(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923025"></a>

## llvm::PDBSymbolBlock::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolBlock.h, строка 25 · prototype

```
llvm::PDBSymbolBlock::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Block)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923026"></a>

## llvm::PDBSymbolCompiland::PDBSymbolCompiland

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompiland.h, строка 22 · prototype

```
llvm::PDBSymbolCompiland::PDBSymbolCompiland(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> CompilandSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923027"></a>

## llvm::PDBSymbolCompiland::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompiland.h, строка 25 · prototype

```
llvm::PDBSymbolCompiland::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Compiland)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923028"></a>

## llvm::PDBSymbolCompilandDetails::PDBSymbolCompilandDetails

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandDetails.h, строка 22 · prototype

```
llvm::PDBSymbolCompilandDetails::PDBSymbolCompilandDetails(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923029"></a>

## llvm::PDBSymbolCompilandDetails::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandDetails.h, строка 25 · prototype

```
llvm::PDBSymbolCompilandDetails::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::CompilandDetails)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923030"></a>

## llvm::PDBSymbolCompilandDetails::getFrontEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandDetails.h, строка 29 · function

```
void llvm::PDBSymbolCompilandDetails::getFrontEndVersion(VersionInfo & Version) const
```

Передаёт управление RawSymbol->getFrontEndVersion с аргументами Version. Сам вызов записан как отдельная инструкция.

AST · строки 29–31

```
30 Вызывает RawSymbol->getFrontEndVersion(Version)
```

<a id="sym-1923031"></a>

## llvm::PDBSymbolCompilandDetails::getBackEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandDetails.h, строка 33 · function

```
void llvm::PDBSymbolCompilandDetails::getBackEndVersion(VersionInfo & Version) const
```

Передаёт управление RawSymbol->getBackEndVersion с аргументами Version. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает RawSymbol->getBackEndVersion(Version)
```

<a id="sym-1923032"></a>

## llvm::PDBSymbolCompilandEnv::PDBSymbolCompilandEnv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandEnv.h, строка 22 · prototype

```
llvm::PDBSymbolCompilandEnv::PDBSymbolCompilandEnv(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923033"></a>

## llvm::PDBSymbolCompilandEnv::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandEnv.h, строка 25 · prototype

```
llvm::PDBSymbolCompilandEnv::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::CompilandEnv)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923034"></a>

## llvm::PDBSymbolCompilandEnv::FORWARD_SYMBOL_METHOD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCompilandEnv.h, строка 30 · prototype

```
getLexicalParentId llvm::PDBSymbolCompilandEnv::FORWARD_SYMBOL_METHOD(getName)
```

[Одноимённые определения макроса](macros.md#macro-559)

<a id="sym-1923035"></a>

## llvm::PDBSymbolCustom::PDBSymbolCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCustom.h, строка 26 · prototype

```
llvm::PDBSymbolCustom::PDBSymbolCustom(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> CustomSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923036"></a>

## llvm::PDBSymbolCustom::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCustom.h, строка 29 · prototype

```
llvm::PDBSymbolCustom::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Custom)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923037"></a>

## llvm::PDBSymbolCustom::getDataBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolCustom.h, строка 33 · prototype

```
void llvm::PDBSymbolCustom::getDataBytes(llvm::SmallVector<uint8_t,32> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923038"></a>

## llvm::PDBSymbolData::PDBSymbolData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolData.h, строка 22 · prototype

```
llvm::PDBSymbolData::PDBSymbolData(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> DataSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923039"></a>

## llvm::PDBSymbolData::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolData.h, строка 25 · prototype

```
llvm::PDBSymbolData::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Data)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923040"></a>

## llvm::PDBSymbolData::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolData.h, строка 29 · prototype

```
void llvm::PDBSymbolData::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923041"></a>

## llvm::PDBSymbolExe::PDBSymbolExe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolExe.h, строка 23 · prototype

```
llvm::PDBSymbolExe::PDBSymbolExe(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> ExeSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923042"></a>

## llvm::PDBSymbolExe::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolExe.h, строка 26 · prototype

```
llvm::PDBSymbolExe::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Exe)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923043"></a>

## llvm::PDBSymbolExe::dumpChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolExe.h, строка 41 · prototype

```
void llvm::PDBSymbolExe::dumpChildren(raw_ostream & OS,StringRef Label,PDB_SymType ChildType,int Indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923044"></a>

## llvm::PDBSymbolFunc::PDBSymbolFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFunc.h, строка 22 · prototype

```
llvm::PDBSymbolFunc::PDBSymbolFunc(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> FuncSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923045"></a>

## llvm::PDBSymbolFunc::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFunc.h, строка 25 · prototype

```
void llvm::PDBSymbolFunc::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923046"></a>

## llvm::PDBSymbolFunc::getSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFunc.h, строка 27 · prototype

```
std::unique_ptr<PDBSymbolTypeFunctionSig> llvm::PDBSymbolFunc::getSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923047"></a>

## llvm::PDBSymbolFunc::getClassParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFunc.h, строка 28 · prototype

```
std::unique_ptr<PDBSymbolTypeUDT> llvm::PDBSymbolFunc::getClassParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923048"></a>

## llvm::PDBSymbolFunc::getArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFunc.h, строка 29 · prototype

```
std::unique_ptr<IPDBEnumChildren<PDBSymbolData>> llvm::PDBSymbolFunc::getArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923049"></a>

## llvm::PDBSymbolFuncDebugEnd::PDBSymbolFuncDebugEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFuncDebugEnd.h, строка 22 · prototype

```
llvm::PDBSymbolFuncDebugEnd::PDBSymbolFuncDebugEnd(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> FuncDebugEndSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923050"></a>

## llvm::PDBSymbolFuncDebugEnd::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFuncDebugEnd.h, строка 25 · prototype

```
llvm::PDBSymbolFuncDebugEnd::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::FuncDebugEnd)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923051"></a>

## llvm::PDBSymbolFuncDebugStart::PDBSymbolFuncDebugStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFuncDebugStart.h, строка 22 · prototype

```
llvm::PDBSymbolFuncDebugStart::PDBSymbolFuncDebugStart(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> FuncDebugStartSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923052"></a>

## llvm::PDBSymbolFuncDebugStart::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolFuncDebugStart.h, строка 25 · prototype

```
llvm::PDBSymbolFuncDebugStart::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::FuncDebugStart)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923053"></a>

## llvm::PDBSymbolLabel::PDBSymbolLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolLabel.h, строка 22 · prototype

```
llvm::PDBSymbolLabel::PDBSymbolLabel(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> LabelSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923054"></a>

## llvm::PDBSymbolLabel::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolLabel.h, строка 25 · prototype

```
llvm::PDBSymbolLabel::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Label)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923055"></a>

## llvm::PDBSymbolPublicSymbol::PDBSymbolPublicSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolPublicSymbol.h, строка 22 · prototype

```
llvm::PDBSymbolPublicSymbol::PDBSymbolPublicSymbol(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> PublicSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923056"></a>

## llvm::PDBSymbolPublicSymbol::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolPublicSymbol.h, строка 25 · prototype

```
llvm::PDBSymbolPublicSymbol::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::PublicSymbol)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923057"></a>

## llvm::PDBSymbolThunk::PDBSymbolThunk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolThunk.h, строка 23 · prototype

```
llvm::PDBSymbolThunk::PDBSymbolThunk(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> ThunkSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923058"></a>

## llvm::PDBSymbolThunk::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolThunk.h, строка 26 · prototype

```
llvm::PDBSymbolThunk::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Thunk)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923059"></a>

## llvm::PDBSymbolTypeArray::PDBSymbolTypeArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeArray.h, строка 22 · prototype

```
llvm::PDBSymbolTypeArray::PDBSymbolTypeArray(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> ArrayTypeSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923060"></a>

## llvm::PDBSymbolTypeArray::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeArray.h, строка 25 · prototype

```
llvm::PDBSymbolTypeArray::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::ArrayType)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923061"></a>

## llvm::PDBSymbolTypeArray::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeArray.h, строка 29 · prototype

```
void llvm::PDBSymbolTypeArray::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923062"></a>

## llvm::PDBSymbolTypeBaseClass::PDBSymbolTypeBaseClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeBaseClass.h, строка 22 · prototype

```
llvm::PDBSymbolTypeBaseClass::PDBSymbolTypeBaseClass(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923063"></a>

## llvm::PDBSymbolTypeBaseClass::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeBaseClass.h, строка 25 · prototype

```
llvm::PDBSymbolTypeBaseClass::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::BaseClass)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923064"></a>

## llvm::PDBSymbolTypeBuiltin::PDBSymbolTypeBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeBuiltin.h, строка 22 · prototype

```
llvm::PDBSymbolTypeBuiltin::PDBSymbolTypeBuiltin(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923065"></a>

## llvm::PDBSymbolTypeBuiltin::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeBuiltin.h, строка 25 · prototype

```
llvm::PDBSymbolTypeBuiltin::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::BuiltinType)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923066"></a>

## llvm::PDBSymbolTypeCustom::PDBSymbolTypeCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeCustom.h, строка 22 · prototype

```
llvm::PDBSymbolTypeCustom::PDBSymbolTypeCustom(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923067"></a>

## llvm::PDBSymbolTypeCustom::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeCustom.h, строка 25 · prototype

```
llvm::PDBSymbolTypeCustom::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::CustomType)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923068"></a>

## llvm::PDBSymbolTypeDimension::PDBSymbolTypeDimension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeDimension.h, строка 22 · prototype

```
llvm::PDBSymbolTypeDimension::PDBSymbolTypeDimension(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923069"></a>

## llvm::PDBSymbolTypeDimension::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeDimension.h, строка 25 · prototype

```
llvm::PDBSymbolTypeDimension::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Dimension)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923070"></a>

## llvm::PDBSymbolTypeEnum::PDBSymbolTypeEnum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeEnum.h, строка 22 · prototype

```
llvm::PDBSymbolTypeEnum::PDBSymbolTypeEnum(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> EnumTypeSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923071"></a>

## llvm::PDBSymbolTypeEnum::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeEnum.h, строка 25 · prototype

```
llvm::PDBSymbolTypeEnum::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Enum)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923072"></a>

## llvm::PDBSymbolTypeEnum::getClassParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeEnum.h, строка 29 · prototype

```
std::unique_ptr<PDBSymbolTypeUDT> llvm::PDBSymbolTypeEnum::getClassParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923073"></a>

## llvm::PDBSymbolTypeEnum::getUnderlyingType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeEnum.h, строка 30 · prototype

```
std::unique_ptr<PDBSymbolTypeBuiltin> llvm::PDBSymbolTypeEnum::getUnderlyingType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923074"></a>

## llvm::PDBSymbolTypeFriend::PDBSymbolTypeFriend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFriend.h, строка 22 · prototype

```
llvm::PDBSymbolTypeFriend::PDBSymbolTypeFriend(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923075"></a>

## llvm::PDBSymbolTypeFriend::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFriend.h, строка 25 · prototype

```
llvm::PDBSymbolTypeFriend::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Friend)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923076"></a>

## llvm::PDBSymbolTypeFunctionArg::PDBSymbolTypeFunctionArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionArg.h, строка 22 · prototype

```
llvm::PDBSymbolTypeFunctionArg::PDBSymbolTypeFunctionArg(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923077"></a>

## llvm::PDBSymbolTypeFunctionArg::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionArg.h, строка 25 · prototype

```
llvm::PDBSymbolTypeFunctionArg::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::FunctionArg)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923078"></a>

## llvm::PDBSymbolTypeFunctionSig::PDBSymbolTypeFunctionSig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 22 · prototype

```
llvm::PDBSymbolTypeFunctionSig::PDBSymbolTypeFunctionSig(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923079"></a>

## llvm::PDBSymbolTypeFunctionSig::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 25 · prototype

```
llvm::PDBSymbolTypeFunctionSig::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::FunctionSig)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923080"></a>

## llvm::PDBSymbolTypeFunctionSig::getArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 28 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::PDBSymbolTypeFunctionSig::getArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923081"></a>

## llvm::PDBSymbolTypeFunctionSig::getClassParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 29 · prototype

```
std::unique_ptr<PDBSymbol> llvm::PDBSymbolTypeFunctionSig::getClassParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923082"></a>

## llvm::PDBSymbolTypeFunctionSig::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 31 · prototype

```
void llvm::PDBSymbolTypeFunctionSig::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923083"></a>

## llvm::PDBSymbolTypeFunctionSig::dumpArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeFunctionSig.h, строка 32 · prototype

```
void llvm::PDBSymbolTypeFunctionSig::dumpArgList(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923084"></a>

## llvm::PDBSymbolTypeManaged::PDBSymbolTypeManaged

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeManaged.h, строка 22 · prototype

```
llvm::PDBSymbolTypeManaged::PDBSymbolTypeManaged(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923085"></a>

## llvm::PDBSymbolTypeManaged::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeManaged.h, строка 25 · prototype

```
llvm::PDBSymbolTypeManaged::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::ManagedType)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923086"></a>

## llvm::PDBSymbolTypePointer::PDBSymbolTypePointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypePointer.h, строка 22 · prototype

```
llvm::PDBSymbolTypePointer::PDBSymbolTypePointer(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923087"></a>

## llvm::PDBSymbolTypePointer::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypePointer.h, строка 25 · prototype

```
llvm::PDBSymbolTypePointer::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::PointerType)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923088"></a>

## llvm::PDBSymbolTypePointer::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypePointer.h, строка 29 · prototype

```
void llvm::PDBSymbolTypePointer::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923089"></a>

## llvm::PDBSymbolTypeTypedef::PDBSymbolTypeTypedef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeTypedef.h, строка 22 · prototype

```
llvm::PDBSymbolTypeTypedef::PDBSymbolTypeTypedef(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923090"></a>

## llvm::PDBSymbolTypeTypedef::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeTypedef.h, строка 25 · prototype

```
llvm::PDBSymbolTypeTypedef::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::Typedef)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923091"></a>

## llvm::PDBSymbolTypeUDT::PDBSymbolTypeUDT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeUDT.h, строка 22 · prototype

```
llvm::PDBSymbolTypeUDT::PDBSymbolTypeUDT(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> UDTSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923092"></a>

## llvm::PDBSymbolTypeUDT::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeUDT.h, строка 25 · prototype

```
llvm::PDBSymbolTypeUDT::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::UDT)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923093"></a>

## llvm::PDBSymbolTypeVTable::PDBSymbolTypeVTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeVTable.h, строка 22 · prototype

```
llvm::PDBSymbolTypeVTable::PDBSymbolTypeVTable(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> VtblSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923094"></a>

## llvm::PDBSymbolTypeVTable::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeVTable.h, строка 25 · prototype

```
llvm::PDBSymbolTypeVTable::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::VTable)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923095"></a>

## llvm::PDBSymbolTypeVTableShape::PDBSymbolTypeVTableShape

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeVTableShape.h, строка 22 · prototype

```
llvm::PDBSymbolTypeVTableShape::PDBSymbolTypeVTableShape(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> VtblShapeSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923096"></a>

## llvm::PDBSymbolTypeVTableShape::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolTypeVTableShape.h, строка 25 · prototype

```
llvm::PDBSymbolTypeVTableShape::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::VTableShape)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923097"></a>

## llvm::PDBSymbolUnknown::PDBSymbolUnknown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolUnknown.h, строка 21 · prototype

```
llvm::PDBSymbolUnknown::PDBSymbolUnknown(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> UnknownSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923098"></a>

## llvm::PDBSymbolUnknown::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolUnknown.h, строка 24 · prototype

```
void llvm::PDBSymbolUnknown::dump(PDBSymDumper & Dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923099"></a>

## llvm::PDBSymbolUnknown::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolUnknown.h, строка 26 · function

```
bool llvm::PDBSymbolUnknown::classof(const PDBSymbol * S)
```

AST · строки 26–29

```
27 Возвращает (S->getSymTag() == PDB_SymType::None || S->getSymTag() >= PDB_SymType::Max)
```

<a id="sym-1923100"></a>

## llvm::PDBSymbolUsingNamespace::PDBSymbolUsingNamespace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolUsingNamespace.h, строка 22 · prototype

```
llvm::PDBSymbolUsingNamespace::PDBSymbolUsingNamespace(const IPDBSession & PDBSession,std::unique_ptr<IPDBRawSymbol> Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923101"></a>

## llvm::PDBSymbolUsingNamespace::DECLARE_PDB_SYMBOL_CONCRETE_TYPE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymbolUsingNamespace.h, строка 25 · prototype

```
llvm::PDBSymbolUsingNamespace::DECLARE_PDB_SYMBOL_CONCRETE_TYPE(PDB_SymType::UsingNamespace)
```

[Одноимённые определения макроса](macros.md#macro-349)

<a id="sym-1923102"></a>

## llvm::Variant::Variant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBTypes.h, строка 465 · function

```
llvm::Variant::Variant()
```

AST · строки 465–467

```
466 Инициализирует — : Type(PDB_VariantType::Empty)
466 Пустое тело функции.
```

<a id="sym-1923103"></a>

## llvm::Variant::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBTypes.h, строка 486 · function

```
bool llvm::Variant::operator ==(const Variant & Other) const
```

AST с фрагментами · строки 486–504

```
487 Если (Type != Other.Type)
488   Возвращает false
489 Выбор ветви — switch (Type)
490   Вызывает VARIANT_EQUAL_CASE(Bool)
491   Вызывает VARIANT_EQUAL_CASE(Int8)
492   Вызывает VARIANT_EQUAL_CASE(Int16)
493   Вызывает VARIANT_EQUAL_CASE(Int32)
494   Вызывает VARIANT_EQUAL_CASE(Int64)
495   Вызывает VARIANT_EQUAL_CASE(Single)
496   Вызывает VARIANT_EQUAL_CASE(Double)
497   Вызывает VARIANT_EQUAL_CASE(UInt8)
498   Вызывает VARIANT_EQUAL_CASE(UInt16)
499   Вызывает VARIANT_EQUAL_CASE(UInt32)
500   Вызывает VARIANT_EQUAL_CASE(UInt64)
501   Ветка default
502     Возвращает true
```

<a id="sym-1923104"></a>

## llvm::Variant::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBTypes.h, строка 506 · function

```
bool llvm::Variant::operator !=(const Variant & Other) const
```

AST · строки 506–506

```
506 Возвращает !(*this == Other)
```

<a id="sym-1923105"></a>

## std::hash::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBTypes.h, строка 516 · function

```
result_type std::hash::operator ()(const argument_type & Arg) const
```

AST · строки 516–518

```
517 Возвращает std::hash<int>()(static_cast<int>(Arg))
```

<a id="sym-1923106"></a>

## llvm::ExecutionEngineState::getGlobalAddressMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 79 · function

```
GlobalAddressMapTy & llvm::ExecutionEngineState::getGlobalAddressMap()
```

Границы Ctags · строки 79–81

```
80 Возвращает GlobalAddressMap
```

<a id="sym-1923107"></a>

## llvm::ExecutionEngineState::getGlobalAddressReverseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 83 · function

```
std::map<uint64_t,std::string> & llvm::ExecutionEngineState::getGlobalAddressReverseMap()
```

Границы Ctags · строки 83–85

```
84 Возвращает GlobalAddressReverseMap
```

<a id="sym-1923108"></a>

## llvm::ExecutionEngineState::RemoveMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 90 · prototype

```
uint64_t llvm::ExecutionEngineState::RemoveMapping(StringRef Name)
```

Комментарий исходника

```
\brief Erase an entry from the mapping table.

\returns The address that \p ToUnmap was happed to.
```

<a id="sym-1923109"></a>

## llvm::ExecutionEngine::setDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 129 · function

```
void llvm::ExecutionEngine::setDataLayout(const DataLayout * Val)
```

Выполняет присваивание DL из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в DL значение Val
```

<a id="sym-1923110"></a>

## llvm::ExecutionEngine::getMemoryForGV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 132 · prototype

```
char * llvm::ExecutionEngine::getMemoryForGV(const GlobalVariable * GV)
```

Комментарий исходника

```
getMemoryforGV - Allocate memory for a global variable.
```

<a id="sym-1923111"></a>

## llvm::ExecutionEngine::getMangledName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 156 · prototype

```
std::string llvm::ExecutionEngine::getMangledName(const GlobalValue * GV)
```

Комментарий исходника

```
getMangledName - Get mangled name.
```

<a id="sym-1923112"></a>

## llvm::ExecutionEngine::~ExecutionEngine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 167 · prototype

```
llvm::ExecutionEngine::~ExecutionEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923113"></a>

## llvm::ExecutionEngine::addModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 170 · function

```
void llvm::ExecutionEngine::addModule(std::unique_ptr<Module> M)
```

AST · строки 170–172

```
171 Вызывает Modules.push_back(std::move(M))
```

<a id="sym-1923114"></a>

## llvm::ExecutionEngine::addObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 184 · prototype

```
void llvm::ExecutionEngine::addObjectFile(std::unique_ptr<object::ObjectFile> O)
```

Комментарий исходника

```
addObjectFile - Add an ObjectFile to the execution engine.

This method is only supported by MCJIT.  MCJIT will immediately load the
object into memory and adds its symbols to the list used to resolve
external symbols while preparing other objects for execution.

Objects added using this function will not be made executable until
needed by another object.

MCJIT will take ownership of the ObjectFile.
```

<a id="sym-1923115"></a>

## llvm::ExecutionEngine::addObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 185 · prototype

```
void llvm::ExecutionEngine::addObjectFile(object::OwningBinary<object::ObjectFile> O)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923116"></a>

## llvm::ExecutionEngine::addArchive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 193 · prototype

```
void llvm::ExecutionEngine::addArchive(object::OwningBinary<object::Archive> A)
```

Комментарий исходника

```
addArchive - Add an Archive to the execution engine.

This method is only supported by MCJIT.  MCJIT will use the archive to
resolve external symbols in objects it is loading.  If a symbol is found
in the Archive the contained object file will be extracted (in memory)
and loaded for possible execution.
```

<a id="sym-1923117"></a>

## llvm::ExecutionEngine::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 197 · function

```
const DataLayout * llvm::ExecutionEngine::getDataLayout() const
```

AST · строки 197–197

```
197 Возвращает DL
```

<a id="sym-1923118"></a>

## llvm::ExecutionEngine::removeModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 201 · prototype

```
bool llvm::ExecutionEngine::removeModule(Module * M)
```

Комментарий исходника

```
removeModule - Remove a Module from the list of modules.  Returns true if
M is found.
```

<a id="sym-1923119"></a>

## llvm::ExecutionEngine::FindFunctionNamed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 206 · prototype

```
Function * llvm::ExecutionEngine::FindFunctionNamed(const char * FnName)
```

Комментарий исходника

```
FindFunctionNamed - Search all of the active modules to find the function that
defines FnName.  This is very slow operation and shouldn't be used for
general code.
```

<a id="sym-1923120"></a>

## llvm::ExecutionEngine::FindGlobalVariableNamed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 211 · prototype

```
GlobalVariable * llvm::ExecutionEngine::FindGlobalVariableNamed(const char * Name,bool AllowInternal=false)
```

Комментарий исходника

```
FindGlobalVariableNamed - Search all of the active modules to find the global variable
that defines Name.  This is very slow operation and shouldn't be used for
general code.
```

<a id="sym-1923121"></a>

## llvm::ExecutionEngine::runFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 215 · prototype

```
GenericValue llvm::ExecutionEngine::runFunction(Function * F,ArrayRef<GenericValue> ArgValues)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923122"></a>

## llvm::ExecutionEngine::getPointerToNamedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 227 · prototype

```
void * llvm::ExecutionEngine::getPointerToNamedFunction(StringRef Name,bool AbortOnFailure=true)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923123"></a>

## llvm::ExecutionEngine::mapSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 234 · function

```
void llvm::ExecutionEngine::mapSectionAddress(const void * LocalAddress,uint64_t TargetAddress)
```

Передаёт управление llvm_unreachable с аргументами "Re-mapping of section addresses not supported with this " "EE!". Сам вызов записан как отдельная инструкция.

AST · строки 234–238

```
236 Вызывает llvm_unreachable("Re-mapping of section addresses not supported with this " "EE!")
```

<a id="sym-1923124"></a>

## llvm::ExecutionEngine::generateCodeForModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 255 · function

```
void llvm::ExecutionEngine::generateCodeForModule(Module * M)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1923125"></a>

## llvm::ExecutionEngine::finalizeObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 264 · function

```
void llvm::ExecutionEngine::finalizeObject()
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1923126"></a>

## llvm::ExecutionEngine::runStaticConstructorsDestructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 270 · prototype

```
void llvm::ExecutionEngine::runStaticConstructorsDestructors(bool isDtors)
```

Комментарий исходника

```
runStaticConstructorsDestructors - This method is used to execute all of
the static constructors or destructors for a program.

\param isDtors - Run the destructors instead of constructors.
```

<a id="sym-1923127"></a>

## llvm::ExecutionEngine::runStaticConstructorsDestructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 276 · prototype

```
void llvm::ExecutionEngine::runStaticConstructorsDestructors(Module & mod,bool isDtors)
```

Комментарий исходника

```
This method is used to execute all of the static constructors or
destructors for a particular module.

\param isDtors - Run the destructors instead of constructors.
```

<a id="sym-1923128"></a>

## llvm::ExecutionEngine::runFunctionAsMain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 282 · prototype

```
int llvm::ExecutionEngine::runFunctionAsMain(Function * Fn,const std::vector<std::string> & argv,const char * const * envp)
```

Комментарий исходника

```
runFunctionAsMain - This is a helper function which wraps runFunction to
handle the common task of starting up main with the specified argc, argv,
and envp parameters.
```

<a id="sym-1923129"></a>

## llvm::ExecutionEngine::addGlobalMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 292 · prototype

```
void llvm::ExecutionEngine::addGlobalMapping(const GlobalValue * GV,void * Addr)
```

Комментарий исходника

```
addGlobalMapping - Tell the execution engine that the specified global is
at the specified location.  This is used internally as functions are JIT'd
and as global variables are laid out in memory.  It can and should also be
used by clients of the EE that want to have an LLVM global overlay
existing data in memory.  Mappings are automatically removed when their
GlobalValue is destroyed.
```

<a id="sym-1923130"></a>

## llvm::ExecutionEngine::addGlobalMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 293 · prototype

```
void llvm::ExecutionEngine::addGlobalMapping(StringRef Name,uint64_t Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923131"></a>

## llvm::ExecutionEngine::clearAllGlobalMappings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 297 · prototype

```
void llvm::ExecutionEngine::clearAllGlobalMappings()
```

Комментарий исходника

```
clearAllGlobalMappings - Clear all global mappings and start over again,
for use in dynamic compilation scenarios to move globals.
```

<a id="sym-1923132"></a>

## llvm::ExecutionEngine::clearGlobalMappingsFromModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 301 · prototype

```
void llvm::ExecutionEngine::clearGlobalMappingsFromModule(Module * M)
```

Комментарий исходника

```
clearGlobalMappingsFromModule - Clear all global mappings that came from a
particular module, because it has been removed from the JIT.
```

<a id="sym-1923133"></a>

## llvm::ExecutionEngine::updateGlobalMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 307 · prototype

```
uint64_t llvm::ExecutionEngine::updateGlobalMapping(const GlobalValue * GV,void * Addr)
```

Комментарий исходника

```
updateGlobalMapping - Replace an existing mapping for GV with a new
address.  This updates both maps as required.  If "Addr" is null, the
entry for the global is removed from the mappings.  This returns the old
value of the pointer, or null if it was not in the map.
```

<a id="sym-1923134"></a>

## llvm::ExecutionEngine::updateGlobalMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 308 · prototype

```
uint64_t llvm::ExecutionEngine::updateGlobalMapping(StringRef Name,uint64_t Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923135"></a>

## llvm::ExecutionEngine::getAddressToGlobalIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 312 · prototype

```
uint64_t llvm::ExecutionEngine::getAddressToGlobalIfAvailable(StringRef S)
```

Комментарий исходника

```
getAddressToGlobalIfAvailable - This returns the address of the specified
global symbol.
```

<a id="sym-1923136"></a>

## llvm::ExecutionEngine::getPointerToGlobalIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 317 · prototype

```
void * llvm::ExecutionEngine::getPointerToGlobalIfAvailable(StringRef S)
```

Комментарий исходника

```
getPointerToGlobalIfAvailable - This returns the address of the specified
global value if it is has already been codegen'd, otherwise it returns
null.
```

<a id="sym-1923137"></a>

## llvm::ExecutionEngine::getPointerToGlobalIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 318 · prototype

```
void * llvm::ExecutionEngine::getPointerToGlobalIfAvailable(const GlobalValue * GV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923138"></a>

## llvm::ExecutionEngine::getPointerToGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 325 · prototype

```
void * llvm::ExecutionEngine::getPointerToGlobal(const GlobalValue * GV)
```

Комментарий исходника

```
getPointerToGlobal - This returns the address of the specified global
value. This may involve code generation if it's a function.

This function is deprecated for the MCJIT execution engine.  Use
getGlobalValueAddress instead.
```

<a id="sym-1923139"></a>

## llvm::ExecutionEngine::getPointerToFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 335 · prototype

```
void * llvm::ExecutionEngine::getPointerToFunction(Function * F)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923140"></a>

## llvm::ExecutionEngine::getPointerToFunctionOrStub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 344 · function

```
void * llvm::ExecutionEngine::getPointerToFunctionOrStub(Function * F)
```

Возвращает результат getPointerToFunction с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает getPointerToFunction(F)
```

<a id="sym-1923141"></a>

## llvm::ExecutionEngine::getGlobalValueAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 353 · function

```
uint64_t llvm::ExecutionEngine::getGlobalValueAddress(const std::string & Name)
```

AST · строки 353–357

```
356 Возвращает 0
```

<a id="sym-1923142"></a>

## llvm::ExecutionEngine::getFunctionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 361 · function

```
uint64_t llvm::ExecutionEngine::getFunctionAddress(const std::string & Name)
```

AST · строки 361–365

```
364 Возвращает 0
```

<a id="sym-1923143"></a>

## llvm::ExecutionEngine::getGlobalValueAtAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 370 · prototype

```
const GlobalValue * llvm::ExecutionEngine::getGlobalValueAtAddress(void * Addr)
```

Комментарий исходника

```
getGlobalValueAtAddress - Return the LLVM global value object that starts
at the specified address.
```

<a id="sym-1923144"></a>

## llvm::ExecutionEngine::StoreValueToMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 376 · prototype

```
void llvm::ExecutionEngine::StoreValueToMemory(const GenericValue & Val,GenericValue * Ptr,Type * Ty)
```

Комментарий исходника

```
StoreValueToMemory - Stores the data in Val of type Ty at address Ptr.
Ptr is the address of the memory at which to store Val, cast to
GenericValue *.  It is not a pointer to a GenericValue containing the
address at which to store Val.
```

<a id="sym-1923145"></a>

## llvm::ExecutionEngine::InitializeMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 379 · prototype

```
void llvm::ExecutionEngine::InitializeMemory(const Constant * Init,void * Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923146"></a>

## llvm::ExecutionEngine::getOrEmitGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 387 · function

```
void * llvm::ExecutionEngine::getOrEmitGlobalVariable(const GlobalVariable * GV)
```

AST · строки 387–389

```
388 Возвращает getPointerToGlobal((const GlobalValue *)GV)
```

<a id="sym-1923147"></a>

## llvm::ExecutionEngine::RegisterJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 395 · function

```
void llvm::ExecutionEngine::RegisterJITEventListener(JITEventListener *)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1923148"></a>

## llvm::ExecutionEngine::UnregisterJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 396 · function

```
void llvm::ExecutionEngine::UnregisterJITEventListener(JITEventListener *)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-1923149"></a>

## llvm::ExecutionEngine::setObjectCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 400 · function

```
void llvm::ExecutionEngine::setObjectCache(ObjectCache *)
```

Передаёт управление llvm_unreachable с аргументами "No support for an object cache". Сам вызов записан как отдельная инструкция.

AST · строки 400–402

```
401 Вызывает llvm_unreachable("No support for an object cache")
```

<a id="sym-1923150"></a>

## llvm::ExecutionEngine::setProcessAllSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 415 · function

```
void llvm::ExecutionEngine::setProcessAllSections(bool ProcessAllSections)
```

Передаёт управление llvm_unreachable с аргументами "No support for ProcessAllSections option". Сам вызов записан как отдельная инструкция.

AST · строки 415–417

```
416 Вызывает llvm_unreachable("No support for ProcessAllSections option")
```

<a id="sym-1923151"></a>

## llvm::ExecutionEngine::getTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 420 · function

```
TargetMachine * llvm::ExecutionEngine::getTargetMachine()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 420–420

```
420 Возвращает nullptr
```

<a id="sym-1923152"></a>

## llvm::ExecutionEngine::DisableLazyCompilation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 435 · function

```
void llvm::ExecutionEngine::DisableLazyCompilation(bool Disabled=true)
```

AST · строки 435–437

```
436 Записывает в CompilingLazily значение !Disabled
```

<a id="sym-1923153"></a>

## llvm::ExecutionEngine::isCompilingLazily

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 438 · function

```
bool llvm::ExecutionEngine::isCompilingLazily() const
```

AST · строки 438–440

```
439 Возвращает CompilingLazily
```

<a id="sym-1923154"></a>

## llvm::ExecutionEngine::DisableGVCompilation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 445 · function

```
void llvm::ExecutionEngine::DisableGVCompilation(bool Disabled=true)
```

Выполняет присваивание GVCompilationDisabled из Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 445–447

```
446 Записывает в GVCompilationDisabled значение Disabled
```

<a id="sym-1923155"></a>

## llvm::ExecutionEngine::isGVCompilationDisabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 448 · function

```
bool llvm::ExecutionEngine::isGVCompilationDisabled() const
```

AST · строки 448–450

```
449 Возвращает GVCompilationDisabled
```

<a id="sym-1923156"></a>

## llvm::ExecutionEngine::DisableSymbolSearching

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 455 · function

```
void llvm::ExecutionEngine::DisableSymbolSearching(bool Disabled=true)
```

Выполняет присваивание SymbolSearchingDisabled из Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–457

```
456 Записывает в SymbolSearchingDisabled значение Disabled
```

<a id="sym-1923157"></a>

## llvm::ExecutionEngine::isSymbolSearchingDisabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 458 · function

```
bool llvm::ExecutionEngine::isSymbolSearchingDisabled() const
```

AST · строки 458–460

```
459 Возвращает SymbolSearchingDisabled
```

<a id="sym-1923158"></a>

## llvm::ExecutionEngine::setVerifyModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 466 · function

```
void llvm::ExecutionEngine::setVerifyModules(bool Verify)
```

Выполняет присваивание VerifyModules из Verify. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–468

```
467 Записывает в VerifyModules значение Verify
```

<a id="sym-1923159"></a>

## llvm::ExecutionEngine::getVerifyModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 469 · function

```
bool llvm::ExecutionEngine::getVerifyModules() const
```

AST · строки 469–471

```
470 Возвращает VerifyModules
```

<a id="sym-1923160"></a>

## llvm::ExecutionEngine::InstallLazyFunctionCreator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 476 · function

```
void llvm::ExecutionEngine::InstallLazyFunctionCreator(FunctionCreator C)
```

Выполняет присваивание LazyFunctionCreator из C. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 476–478

```
477 Записывает в LazyFunctionCreator значение C
```

<a id="sym-1923161"></a>

## llvm::ExecutionEngine::ExecutionEngine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 481 · function

```
llvm::ExecutionEngine::ExecutionEngine()
```

AST · строки 481–481

```
481 Пустое тело функции.
```

<a id="sym-1923162"></a>

## llvm::ExecutionEngine::ExecutionEngine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 482 · prototype

```
llvm::ExecutionEngine::ExecutionEngine(std::unique_ptr<Module> M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923163"></a>

## llvm::ExecutionEngine::emitGlobals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 484 · prototype

```
void llvm::ExecutionEngine::emitGlobals()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923164"></a>

## llvm::ExecutionEngine::EmitGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 486 · prototype

```
void llvm::ExecutionEngine::EmitGlobalVariable(const GlobalVariable * GV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923165"></a>

## llvm::ExecutionEngine::getConstantValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 488 · prototype

```
GenericValue llvm::ExecutionEngine::getConstantValue(const Constant * C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923166"></a>

## llvm::ExecutionEngine::LoadValueFromMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 489 · prototype

```
void llvm::ExecutionEngine::LoadValueFromMemory(GenericValue & Result,GenericValue * Ptr,Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923167"></a>

## llvm::EngineBuilder::EngineBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 524 · prototype

```
llvm::EngineBuilder::EngineBuilder()
```

Комментарий исходника

```
Default constructor for EngineBuilder.
```

<a id="sym-1923168"></a>

## llvm::EngineBuilder::EngineBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 527 · prototype

```
llvm::EngineBuilder::EngineBuilder(std::unique_ptr<Module> M)
```

Комментарий исходника

```
Constructor for EngineBuilder.
```

<a id="sym-1923169"></a>

## llvm::EngineBuilder::~EngineBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 530 · prototype

```
llvm::EngineBuilder::~EngineBuilder()
```

Комментарий исходника

```
Out-of-line since we don't have the def'n of RTDyldMemoryManager here.
```

<a id="sym-1923170"></a>

## llvm::EngineBuilder::setEngineKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 534 · function

```
EngineBuilder & llvm::EngineBuilder::setEngineKind(EngineKind::Kind w)
```

Границы Ctags · строки 534–537

```
535 Записывает в WhichEngine значение w
536 Возвращает *this
```

<a id="sym-1923171"></a>

## llvm::EngineBuilder::setMCJITMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 545 · prototype

```
EngineBuilder & llvm::EngineBuilder::setMCJITMemoryManager(std::unique_ptr<RTDyldMemoryManager> mcjmm)
```

Комментарий исходника

```
setMCJITMemoryManager - Sets the MCJIT memory manager to use. This allows
clients to customize their memory allocation policies for the MCJIT. This
is only appropriate for the MCJIT; setting this and configuring the builder
to create anything other than MCJIT will cause a runtime error. If create()
is called and is successful, the created engine takes ownership of the
memory manager. This option defaults to NULL.
```

<a id="sym-1923172"></a>

## llvm::EngineBuilder::setMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 548 · prototype

```
EngineBuilder & llvm::EngineBuilder::setMemoryManager(std::unique_ptr<MCJITMemoryManager> MM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923173"></a>

## llvm::EngineBuilder::setSymbolResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 551 · prototype

```
EngineBuilder & llvm::EngineBuilder::setSymbolResolver(std::unique_ptr<RuntimeDyld::SymbolResolver> SR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923174"></a>

## llvm::EngineBuilder::setErrorStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 555 · function

```
EngineBuilder & llvm::EngineBuilder::setErrorStr(std::string * e)
```

Границы Ctags · строки 555–558

```
556 Записывает в ErrorStr значение e
557 Возвращает *this
```

<a id="sym-1923175"></a>

## llvm::EngineBuilder::setOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 562 · function

```
EngineBuilder & llvm::EngineBuilder::setOptLevel(CodeGenOpt::Level l)
```

Границы Ctags · строки 562–565

```
563 Записывает в OptLevel значение l
564 Возвращает *this
```

<a id="sym-1923176"></a>

## llvm::EngineBuilder::setTargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 569 · function

```
EngineBuilder & llvm::EngineBuilder::setTargetOptions(const TargetOptions & Opts)
```

Границы Ctags · строки 569–572

```
570 Записывает в Options значение Opts
571 Возвращает *this
```

<a id="sym-1923177"></a>

## llvm::EngineBuilder::setRelocationModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 576 · function

```
EngineBuilder & llvm::EngineBuilder::setRelocationModel(Reloc::Model RM)
```

Границы Ctags · строки 576–579

```
577 Записывает в RelocModel значение RM
578 Возвращает *this
```

<a id="sym-1923178"></a>

## llvm::EngineBuilder::setCodeModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 584 · function

```
EngineBuilder & llvm::EngineBuilder::setCodeModel(CodeModel::Model M)
```

Границы Ctags · строки 584–587

```
585 Записывает в CMModel значение M
586 Возвращает *this
```

<a id="sym-1923179"></a>

## llvm::EngineBuilder::setMArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 590 · function

```
EngineBuilder & llvm::EngineBuilder::setMArch(StringRef march)
```

Границы Ctags · строки 590–593

```
591 Вызывает MArch.assign(march.begin(), march.end())
592 Возвращает *this
```

<a id="sym-1923180"></a>

## llvm::EngineBuilder::setMCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 596 · function

```
EngineBuilder & llvm::EngineBuilder::setMCPU(StringRef mcpu)
```

Границы Ctags · строки 596–599

```
597 Вызывает MCPU.assign(mcpu.begin(), mcpu.end())
598 Возвращает *this
```

<a id="sym-1923181"></a>

## llvm::EngineBuilder::setVerifyModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 603 · function

```
EngineBuilder & llvm::EngineBuilder::setVerifyModules(bool Verify)
```

Границы Ctags · строки 603–606

```
604 Записывает в VerifyModules значение Verify
605 Возвращает *this
```

<a id="sym-1923182"></a>

## llvm::EngineBuilder::setMAttrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 610 · function

```
EngineBuilder & llvm::EngineBuilder::setMAttrs(const StringSequence & mattrs)
```

Границы Ctags · строки 610–614

```
611 Вызывает MAttrs.clear()
612 Вызывает MAttrs.append(mattrs.begin(), mattrs.end())
613 Возвращает *this
```

<a id="sym-1923183"></a>

## llvm::EngineBuilder::setUseOrcMCJITReplacement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 617 · function

```
void llvm::EngineBuilder::setUseOrcMCJITReplacement(bool UseOrcMCJITReplacement)
```

Выполняет присваивание this->UseOrcMCJITReplacement из UseOrcMCJITReplacement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 617–619

```
618 Записывает в this->UseOrcMCJITReplacement значение UseOrcMCJITReplacement
```

<a id="sym-1923184"></a>

## llvm::EngineBuilder::selectTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 621 · prototype

```
TargetMachine * llvm::EngineBuilder::selectTarget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923185"></a>

## llvm::EngineBuilder::selectTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 625 · prototype

```
TargetMachine * llvm::EngineBuilder::selectTarget(const Triple & TargetTriple,StringRef MArch,StringRef MCPU,const SmallVectorImpl<std::string> & MAttrs)
```

Комментарий исходника

```
selectTarget - Pick a target either via -march or by guessing the native
arch.  Add any CPU features specified via -mcpu or -mattr.
```

<a id="sym-1923186"></a>

## llvm::EngineBuilder::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 630 · function

```
ExecutionEngine * llvm::EngineBuilder::create()
```

AST · строки 630–632

```
631 Возвращает create(selectTarget())
```

<a id="sym-1923187"></a>

## llvm::EngineBuilder::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ExecutionEngine.h, строка 634 · prototype

```
ExecutionEngine * llvm::EngineBuilder::create(TargetMachine * TM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923188"></a>

## llvm::GenericValue::GenericValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/GenericValue.h, строка 45 · function

```
llvm::GenericValue::GenericValue()
```

AST · строки 45–45

```
45 Инициализирует — : IntVal(1,0)
45 Записывает в UIntPairVal.first значение 0
45 Записывает в UIntPairVal.second значение 0
```

<a id="sym-1923189"></a>

## llvm::GenericValue::GenericValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/GenericValue.h, строка 46 · function

```
llvm::GenericValue::GenericValue(void * V)
```

AST · строки 46–46

```
46 Инициализирует — : PointerVal(V), IntVal(1,0)
46 Пустое тело функции.
```

<a id="sym-1923190"></a>

## llvm::PTOGV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/GenericValue.h, строка 49 · function

```
GenericValue llvm::PTOGV(void * P)
```

Возвращает результат GenericValue с аргументами P. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает GenericValue(P)
```

<a id="sym-1923191"></a>

## llvm::GVTOP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/GenericValue.h, строка 50 · function

```
void * llvm::GVTOP(const GenericValue & GV)
```

AST · строки 50–50

```
50 Возвращает GV.PointerVal
```

<a id="sym-1923192"></a>

## LLVMLinkInInterpreter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Interpreter.h, строка 21 · prototype

```
void LLVMLinkInInterpreter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923193"></a>

## __anon67629a130111::ForceInterpreterLinking::ForceInterpreterLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Interpreter.h, строка 25 · function

```
__anon67629a130111::ForceInterpreterLinking::ForceInterpreterLinking()
```

AST · строки 25–34

```
30 Если (std::getenv("bar") != (char*) -1)
31   Завершает вызов без значения
33 Вызывает LLVMLinkInInterpreter()
```

<a id="sym-1923194"></a>

## llvm::JITEventListener::JITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 63 · function

```
llvm::JITEventListener::JITEventListener()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1923195"></a>

## llvm::JITEventListener::~JITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 64 · function

```
llvm::JITEventListener::~JITEventListener()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1923196"></a>

## llvm::JITEventListener::NotifyObjectEmitted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 74 · function

```
void llvm::JITEventListener::NotifyObjectEmitted(const object::ObjectFile & Obj,const RuntimeDyld::LoadedObjectInfo & L)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1923197"></a>

## llvm::JITEventListener::NotifyFreeingObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 79 · function

```
void llvm::JITEventListener::NotifyFreeingObject(const object::ObjectFile & Obj)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1923198"></a>

## llvm::JITEventListener::createGDBRegistrationListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 82 · prototype

```
JITEventListener * llvm::JITEventListener::createGDBRegistrationListener()
```

Комментарий исходника

```
Get a pointe to the GDB debugger registration listener.
```

<a id="sym-1923199"></a>

## llvm::JITEventListener::createIntelJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 86 · prototype

```
JITEventListener * llvm::JITEventListener::createIntelJITEventListener()
```

[Разбор связанной реализации](symbols-1924.md#sym-1923201)

Комментарий исходника

```
Construct an IntelJITEventListener
```

<a id="sym-1923200"></a>

## llvm::JITEventListener::createIntelJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 89 · prototype

```
JITEventListener * llvm::JITEventListener::createIntelJITEventListener(IntelJITEventsWrapper * AlternativeImpl)
```

[Разбор связанной реализации](symbols-1924.md#sym-1923202)

Комментарий исходника

```
Construct an IntelJITEventListener with a test Intel JIT API implementation
```

<a id="sym-1923201"></a>

## llvm::JITEventListener::createIntelJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 92 · function

```
JITEventListener * llvm::JITEventListener::createIntelJITEventListener()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–92

```
92 Возвращает nullptr
```

<a id="sym-1923202"></a>

## llvm::JITEventListener::createIntelJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 94 · function

```
JITEventListener * llvm::JITEventListener::createIntelJITEventListener(IntelJITEventsWrapper * AlternativeImpl)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–97

```
96 Возвращает nullptr
```

<a id="sym-1923203"></a>

## llvm::JITEventListener::createOProfileJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 102 · prototype

```
JITEventListener * llvm::JITEventListener::createOProfileJITEventListener()
```

[Разбор связанной реализации](symbols-1924.md#sym-1923205)

Комментарий исходника

```
Construct an OProfileJITEventListener
```

<a id="sym-1923204"></a>

## llvm::JITEventListener::createOProfileJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 105 · prototype

```
JITEventListener * llvm::JITEventListener::createOProfileJITEventListener(OProfileWrapper * AlternativeImpl)
```

[Разбор связанной реализации](symbols-1924.md#sym-1923206)

Комментарий исходника

```
Construct an OProfileJITEventListener with a test opagent implementation
```

<a id="sym-1923205"></a>

## llvm::JITEventListener::createOProfileJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 109 · function

```
JITEventListener * llvm::JITEventListener::createOProfileJITEventListener()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–109

```
109 Возвращает nullptr
```

<a id="sym-1923206"></a>

## llvm::JITEventListener::createOProfileJITEventListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 111 · function

```
JITEventListener * llvm::JITEventListener::createOProfileJITEventListener(OProfileWrapper * AlternativeImpl)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–114

```
113 Возвращает nullptr
```

<a id="sym-1923207"></a>

## llvm::JITEventListener::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITEventListener.h, строка 117 · prototype

```
void llvm::JITEventListener::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923208"></a>

## llvm::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 28 · function

```
JITSymbolFlags llvm::operator |(JITSymbolFlags LHS,JITSymbolFlags RHS)
```

AST · строки 28–32

```
29 Операция — typedef std::underlying_type<JITSymbolFlags>::type UT;
30 Возвращает static_cast<JITSymbolFlags>( static_cast<UT>(LHS) | static_cast<UT>(RHS))
```

<a id="sym-1923209"></a>

## llvm::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 34 · function

```
JITSymbolFlags & llvm::operator |=(JITSymbolFlags & LHS,JITSymbolFlags RHS)
```

Границы Ctags · строки 34–37

```
35 Записывает в LHS значение LHS | RHS
36 Возвращает LHS
```

<a id="sym-1923210"></a>

## llvm::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 39 · function

```
JITSymbolFlags llvm::operator &(JITSymbolFlags LHS,JITSymbolFlags RHS)
```

AST · строки 39–43

```
40 Операция — typedef std::underlying_type<JITSymbolFlags>::type UT;
41 Возвращает static_cast<JITSymbolFlags>( static_cast<UT>(LHS) & static_cast<UT>(RHS))
```

<a id="sym-1923211"></a>

## llvm::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 45 · function

```
JITSymbolFlags & llvm::operator &=(JITSymbolFlags & LHS,JITSymbolFlags RHS)
```

Границы Ctags · строки 45–48

```
46 Записывает в LHS значение LHS & RHS
47 Возвращает LHS
```

<a id="sym-1923212"></a>

## llvm::JITSymbolBase::JITSymbolBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 53 · function

```
llvm::JITSymbolBase::JITSymbolBase(JITSymbolFlags Flags)
```

AST · строки 53–53

```
53 Инициализирует — : Flags(Flags)
53 Пустое тело функции.
```

<a id="sym-1923213"></a>

## llvm::JITSymbolBase::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 55 · function

```
JITSymbolFlags llvm::JITSymbolBase::getFlags() const
```

AST · строки 55–55

```
55 Возвращает Flags
```

<a id="sym-1923214"></a>

## llvm::JITSymbolBase::isWeak

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 57 · function

```
bool llvm::JITSymbolBase::isWeak() const
```

AST · строки 57–59

```
58 Возвращает (Flags & JITSymbolFlags::Weak) == JITSymbolFlags::Weak
```

<a id="sym-1923215"></a>

## llvm::JITSymbolBase::isExported

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 61 · function

```
bool llvm::JITSymbolBase::isExported() const
```

AST · строки 61–63

```
62 Возвращает (Flags & JITSymbolFlags::Exported) == JITSymbolFlags::Exported
```

<a id="sym-1923216"></a>

## llvm::JITSymbolBase::flagsFromGlobalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/JITSymbolFlags.h, строка 65 · function

```
JITSymbolFlags llvm::JITSymbolBase::flagsFromGlobalValue(const GlobalValue & GV)
```

AST · строки 65–73

```
66 Объявляет — JITSymbolFlags Flags = JITSymbolFlags::None;
67 Если (GV.hasWeakLinkage())
68   Обновляет Flags операцией |= с JITSymbolFlags::Weak
69 Если (!GV.hasLocalLinkage() && !GV.hasHiddenVisibility())
70   Обновляет Flags операцией |= с JITSymbolFlags::Exported
71 Возвращает Flags
```

<a id="sym-1923217"></a>

## LLVMLinkInMCJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/MCJIT.h, строка 21 · prototype

```
void LLVMLinkInMCJIT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923218"></a>

## __anona2fabcd60111::ForceMCJITLinking::ForceMCJITLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/MCJIT.h, строка 25 · function

```
__anona2fabcd60111::ForceMCJITLinking::ForceMCJITLinking()
```

AST · строки 25–34

```
30 Если (std::getenv("bar") != (char*) -1)
31   Завершает вызов без значения
33 Вызывает LLVMLinkInMCJIT()
```

<a id="sym-1923219"></a>

## llvm::OProfileWrapper::OProfileWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 63 · prototype

```
llvm::OProfileWrapper::OProfileWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923220"></a>

## llvm::OProfileWrapper::OProfileWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 67 · function

```
llvm::OProfileWrapper::OProfileWrapper(op_open_agent_ptr_t OpenAgentImpl,op_close_agent_ptr_t CloseAgentImpl,op_write_native_code_ptr_t WriteNativeCodeImpl,op_write_debug_line_info_ptr_t WriteDebugLineInfoImpl,op_unload_native_code_ptr_t UnloadNativeCodeImpl,op_major_version_ptr_t MajorVersionImpl,op_major_version_ptr_t MinorVersionImpl,IsOProfileRunningPtrT MockIsOProfileRunningImpl=0)
```

AST · строки 67–85

```
75 Инициализирует — : OpenAgentFunc(OpenAgentImpl), CloseAgentFunc(CloseAgentImpl), WriteNativeCodeFunc(WriteNativeCodeImpl), WriteDebugLineInfoFunc(WriteDebugLineInfoImpl), UnloadNativeCodeFunc(UnloadNativeCodeImpl), MajorVersionFunc(MajorVersionImpl), MinorVersionFunc(MinorVersionImpl), IsOProfileRunningFunc(MockIsOProfileRunningImpl), Initialized(true)
84 Пустое тело функции.
```

<a id="sym-1923221"></a>

## llvm::OProfileWrapper::op_open_agent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 91 · prototype

```
bool llvm::OProfileWrapper::op_open_agent()
```

Комментарий исходника

```
Calls op_open_agent in the oprofile JIT library and saves the returned
op_agent_t handle internally so it can be used when calling all the other
op_* functions. Callers of this class do not need to keep track of
op_agent_t objects.
```

<a id="sym-1923222"></a>

## llvm::OProfileWrapper::op_close_agent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 93 · prototype

```
int llvm::OProfileWrapper::op_close_agent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923223"></a>

## llvm::OProfileWrapper::op_write_native_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 94 · prototype

```
int llvm::OProfileWrapper::op_write_native_code(const char * name,uint64_t addr,void const * code,const unsigned int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923224"></a>

## llvm::OProfileWrapper::op_write_debug_line_info

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 98 · prototype

```
int llvm::OProfileWrapper::op_write_debug_line_info(void const * code,size_t num_entries,struct debug_line_info const * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923225"></a>

## llvm::OProfileWrapper::op_unload_native_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 101 · prototype

```
int llvm::OProfileWrapper::op_unload_native_code(uint64_t addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923226"></a>

## llvm::OProfileWrapper::op_major_version

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 102 · prototype

```
int llvm::OProfileWrapper::op_major_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923227"></a>

## llvm::OProfileWrapper::op_minor_version

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 103 · prototype

```
int llvm::OProfileWrapper::op_minor_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923228"></a>

## llvm::OProfileWrapper::isAgentAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 108 · prototype

```
bool llvm::OProfileWrapper::isAgentAvailable()
```

Комментарий исходника

```
Returns true if the oprofiled process is running, the opagent library is
loaded and a connection to the agent has been established, and false
otherwise.
```

<a id="sym-1923229"></a>

## llvm::OProfileWrapper::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 113 · prototype

```
bool llvm::OProfileWrapper::initialize()
```

Комментарий исходника

```
Loads the libopagent library and initializes this wrapper if the oprofile
daemon is running
```

<a id="sym-1923230"></a>

## llvm::OProfileWrapper::checkForOProfileProcEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 117 · prototype

```
bool llvm::OProfileWrapper::checkForOProfileProcEntry()
```

Комментарий исходника

```
Searches /proc for the oprofile daemon and returns true if the process if
found, or false otherwise.
```

<a id="sym-1923231"></a>

## llvm::OProfileWrapper::isOProfileRunning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OProfileWrapper.h, строка 119 · prototype

```
bool llvm::OProfileWrapper::isOProfileRunning()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923232"></a>

## llvm::ObjectCache::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectCache.h, строка 23 · prototype

```
void llvm::ObjectCache::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923233"></a>

## llvm::ObjectCache::ObjectCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectCache.h, строка 25 · function

```
llvm::ObjectCache::ObjectCache()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1923234"></a>

## llvm::ObjectCache::~ObjectCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectCache.h, строка 27 · function

```
llvm::ObjectCache::~ObjectCache()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1923235"></a>

## llvm::ObjectCache::notifyObjectCompiled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectCache.h, строка 30 · prototype

```
void llvm::ObjectCache::notifyObjectCompiled(const Module * M,MemoryBufferRef Obj)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923236"></a>

## llvm::ObjectCache::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectCache.h, строка 35 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::ObjectCache::getObject(const Module * M)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923237"></a>

## llvm::ObjectMemoryBuffer::ObjectMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectMemoryBuffer.h, строка 40 · function

```
llvm::ObjectMemoryBuffer::ObjectMemoryBuffer(SmallVectorImpl<char> && SV)
```

AST · строки 40–43

```
41 Инициализирует — : SV(std::move(SV)), BufferName("<in-memory object>")
42 Вызывает init(this->SV.begin(), this->SV.end(), false)
```

<a id="sym-1923238"></a>

## llvm::ObjectMemoryBuffer::ObjectMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectMemoryBuffer.h, строка 47 · function

```
llvm::ObjectMemoryBuffer::ObjectMemoryBuffer(SmallVectorImpl<char> && SV,StringRef Name)
```

AST · строки 47–50

```
48 Инициализирует — : SV(std::move(SV)), BufferName(Name)
49 Вызывает init(this->SV.begin(), this->SV.end(), false)
```

<a id="sym-1923239"></a>

## llvm::ObjectMemoryBuffer::getBufferIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectMemoryBuffer.h, строка 52 · function

```
const char * llvm::ObjectMemoryBuffer::getBufferIdentifier() const
```

Возвращает результат BufferName.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает BufferName.c_str()
```

<a id="sym-1923240"></a>

## llvm::ObjectMemoryBuffer::getBufferKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/ObjectMemoryBuffer.h, строка 54 · function

```
BufferKind llvm::ObjectMemoryBuffer::getBufferKind() const
```

AST · строки 54–54

```
54 Возвращает MemoryBuffer_Malloc
```

<a id="sym-1923241"></a>

## llvm::orc::CompileOnDemandLayer::GlobalDeclMaterializer::GlobalDeclMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 51 · function

```
llvm::orc::CompileOnDemandLayer::GlobalDeclMaterializer::GlobalDeclMaterializer(Module & Dst,const StubSet * StubsToClone=nullptr)
```

AST · строки 51–52

```
52 Инициализирует — : Dst(Dst), StubsToClone(StubsToClone)
52 Пустое тело функции.
```

<a id="sym-1923242"></a>

## llvm::orc::CompileOnDemandLayer::GlobalDeclMaterializer::materializeValueFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 54 · function

```
Value * llvm::orc::CompileOnDemandLayer::GlobalDeclMaterializer::materializeValueFor(Value * V)
```

AST · строки 54–71

```
55 Если (auto *GV = dyn_cast<GlobalVariable>(V))
56   Возвращает cloneGlobalVariableDecl(Dst, *GV)
57 Иначе
57   Если (auto *F = dyn_cast<Function>(V))
58     Объявляет — auto *ClonedF = cloneFunctionDecl(Dst, *F);
59     Если (StubsToClone && StubsToClone->count(F))
60       Объявляет — GlobalVariable *FnBodyPtr = createImplPointer(*ClonedF->getType(), *ClonedF->getParent(), ClonedF->getName() + "$orc_addr", nullptr);
63       Вызывает makeStub(*ClonedF, *FnBodyPtr)
64       Вызывает ClonedF->setLinkage(GlobalValue::AvailableExternallyLinkage)
65       Вызывает ClonedF->addFnAttr(Attribute::AlwaysInline)
67     Возвращает ClonedF
70 Возвращает nullptr
```

<a id="sym-1923243"></a>

## llvm::orc::CompileOnDemandLayer::CompileOnDemandLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 102 · function

```
llvm::orc::CompileOnDemandLayer::CompileOnDemandLayer(BaseLayerT & BaseLayer,CompileCallbackMgrT & CallbackMgr,bool CloneStubsIntoPartitions)
```

AST · строки 102–105

```
104 Инициализирует — : BaseLayer(BaseLayer), CompileCallbackMgr(CallbackMgr), CloneStubsIntoPartitions(CloneStubsIntoPartitions)
105 Пустое тело функции.
```

<a id="sym-1923244"></a>

## llvm::orc::CompileOnDemandLayer::addModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 110 · function

```
ModuleSetHandleT llvm::orc::CompileOnDemandLayer::addModuleSet(ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 110–138

```
114 Вызывает assert(MemMgr == nullptr && "User supplied memory managers not supported with COD yet.")
117 Вызывает LogicalDylibs.push_back(CODLogicalDylib(BaseLayer))
118 Объявляет — auto &LDResources = LogicalDylibs.back().getDylibResources();
120 Записывает в LDResources.ExternalSymbolResolver значение [Resolver](const std::string &Name) { return Resolver->findSymbol(Name); }
125 Записывает в LDResources.Partitioner значение [](Function &F) { std::set<Function*> Partition; Partition.insert(&F); return Partition; }
133 Перебор — for (auto &M : Ms)
134   Вызывает addLogicalModule(LogicalDylibs.back(), std::shared_ptr<Module>(std::move(M)))
137 Возвращает std::prev(LogicalDylibs.end())
```

<a id="sym-1923245"></a>

## llvm::orc::CompileOnDemandLayer::addModuleSet::__anon5ba8e59e0102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 121 · function

```
llvm::orc::CompileOnDemandLayer::addModuleSet::__anon5ba8e59e0102(const std::string &Name)
```

Лямбда AST · строки 121–123

```
121 Захват лямбды — [Resolver]
122 Возвращает Resolver->findSymbol(Name)
```

<a id="sym-1923246"></a>

## llvm::orc::CompileOnDemandLayer::addModuleSet::__anon5ba8e59e0202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 126 · function

```
llvm::orc::CompileOnDemandLayer::addModuleSet::__anon5ba8e59e0202(Function &F)
```

Лямбда AST · строки 126–130

```
126 Захват лямбды — []
127 Объявляет — std::set<Function*> Partition;
128 Вызывает Partition.insert(&F)
129 Возвращает Partition
```

<a id="sym-1923247"></a>

## llvm::orc::CompileOnDemandLayer::removeModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 144 · function

```
void llvm::orc::CompileOnDemandLayer::removeModuleSet(ModuleSetHandleT H)
```

Передаёт управление LogicalDylibs.erase с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 144–146

```
145 Вызывает LogicalDylibs.erase(H)
```

<a id="sym-1923248"></a>

## llvm::orc::CompileOnDemandLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 152 · function

```
JITSymbol llvm::orc::CompileOnDemandLayer::findSymbol(StringRef Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbol с аргументами Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–154

```
153 Возвращает BaseLayer.findSymbol(Name, ExportedSymbolsOnly)
```

<a id="sym-1923249"></a>

## llvm::orc::CompileOnDemandLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 158 · function

```
JITSymbol llvm::orc::CompileOnDemandLayer::findSymbolIn(ModuleSetHandleT H,const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат H->findSymbol с аргументами Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает H->findSymbol(Name, ExportedSymbolsOnly)
```

<a id="sym-1923250"></a>

## llvm::orc::CompileOnDemandLayer::addLogicalModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 165 · function

```
void llvm::orc::CompileOnDemandLayer::addLogicalModule(CODLogicalDylib & LD,std::shared_ptr<Module> SrcM)
```

AST · строки 165–241

```
169 Вызывает makeAllSymbolsExternallyAccessible(*SrcM)
172 Объявляет — auto LMH = LD.createLogicalModule();
173 Объявляет — auto &LMResources = LD.getLogicalModuleResources(LMH);
174 Записывает в LMResources.SourceModule значение SrcM
177 Объявляет — auto GVsAndStubsM = llvm::make_unique<Module>( (SrcM->getName() + ".globals_and_stubs").str(), SrcM->getContext());
180 Вызывает GVsAndStubsM->setDataLayout(SrcM->getDataLayout())
181 Объявляет — ValueToValueMapTy VMap;
187 Перебор — for (auto &F : *SrcM)
190   Если (F.isDeclaration())
191     Переходит к следующей итерации — continue;
194   Если (CloneStubsIntoPartitions)
195     Вызывает LMResources.StubsToClone.insert(&F)
200   Объявляет — auto CCInfo = CompileCallbackMgr.getCompileCallback(SrcM->getContext());
201   Объявляет — Function *StubF = cloneFunctionDecl(*GVsAndStubsM, F, &VMap);
202   Объявляет — GlobalVariable *FnBodyPtr = createImplPointer(*StubF->getType(), *StubF->getParent(), StubF->getName() + "$orc_addr", createIRTypedAddress(*StubF->getFunctionType(), CCInfo.getAddress()));
207   Вызывает makeStub(*StubF, *FnBodyPtr)
208   Вызывает CCInfo.setCompileAction( [this, &LD, LMH, &F]() { return this->extractAndCompile(LD, LMH, F); })
215 Объявляет — GlobalDeclMaterializer GDMat(*GVsAndStubsM);
216 Перебор — for (auto &GV : SrcM->globals())
217   Если (!GV.isDeclaration())
218     Вызывает cloneGlobalVariableDecl(*GVsAndStubsM, GV, &VMap)
221 Перебор — for (auto &GV : SrcM->globals())
222   Если (!GV.isDeclaration())
223     Вызывает moveGlobalVariableInitializer(GV, VMap, &GDMat)
226 Объявляет — auto GVsAndStubsResolver = createLambdaResolver( [&LD](const std::string &Name) { return LD.getDylibResources().ExternalSymbolResolver(Name); }, [](const std::string &Name) { return RuntimeDyld::SymbolInfo(nullptr); });
234 Объявляет — std::vector<std::unique_ptr<Module>> GVsAndStubsMSet;
235 Вызывает GVsAndStubsMSet.push_back(std::move(GVsAndStubsM))
236 Объявляет — auto GVsAndStubsH = BaseLayer.addModuleSet(std::move(GVsAndStubsMSet), llvm::make_unique<SectionMemoryManager>(), std::move(GVsAndStubsResolver));
240 Вызывает LD.addToLogicalModule(LMH, GVsAndStubsH)
```

<a id="sym-1923251"></a>

## llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0302

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 209 · function

```
llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0302()
```

Лямбда AST · строки 209–211

```
209 Захват лямбды — [this, &LD, LMH, &F]
210 Возвращает this->extractAndCompile(LD, LMH, F)
```

<a id="sym-1923252"></a>

## llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0402

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 227 · function

```
llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0402(const std::string &Name)
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — [&LD]
228 Возвращает LD.getDylibResources().ExternalSymbolResolver(Name)
```

<a id="sym-1923253"></a>

## llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0502

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 230 · function

```
llvm::orc::CompileOnDemandLayer::addLogicalModule::__anon5ba8e59e0502(const std::string &Name)
```

Лямбда AST · строки 230–232

```
230 Захват лямбды — []
231 Возвращает RuntimeDyld::SymbolInfo(nullptr)
```

<a id="sym-1923254"></a>

## llvm::orc::CompileOnDemandLayer::Mangle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 243 · function

```
std::string llvm::orc::CompileOnDemandLayer::Mangle(StringRef Name,const DataLayout & DL)
```

AST · строки 243–250

```
244 Объявляет — std::string MangledName;
246 Объявляет — raw_string_ostream MangledNameStream(MangledName);
247 Вызывает Mangler::getNameWithPrefix(MangledNameStream, Name, DL)
249 Возвращает MangledName
```

<a id="sym-1923255"></a>

## llvm::orc::CompileOnDemandLayer::extractAndCompile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 252 · function

```
TargetAddress llvm::orc::CompileOnDemandLayer::extractAndCompile(CODLogicalDylib & LD,LogicalModuleHandle LMH,Function & F)
```

AST · строки 252–294

```
255 Объявляет — Module &SrcM = *LD.getLogicalModuleResources(LMH).SourceModule;
258 Если (F.isDeclaration())
259   Возвращает 0
262 Объявляет — std::string CalledFnName = Mangle(F.getName(), SrcM.getDataLayout());
264 Объявляет — auto Partition = LD.getDylibResources().Partitioner(F);
265 Объявляет — auto PartitionH = emitPartition(LD, LMH, Partition);
267 Объявляет — TargetAddress CalledAddr = 0;
268 Перебор — for (auto *SubF : Partition)
269   Объявляет — std::string FName = SubF->getName();
270   Объявляет — auto FnBodySym = BaseLayer.findSymbolIn(PartitionH, Mangle(FName, SrcM.getDataLayout()), false);
273   Объявляет — auto FnPtrSym = BaseLayer.findSymbolIn(*LD.moduleHandlesBegin(LMH), Mangle(FName + "$orc_addr", SrcM.getDataLayout()), false);
278   Вызывает assert(FnBodySym && "Couldn't find function body.")
279   Вызывает assert(FnPtrSym && "Couldn't find function body pointer.")
281   Объявляет — TargetAddress FnBodyAddr = FnBodySym.getAddress();
282   Объявляет — void *FnPtrAddr = reinterpret_cast<void*>( static_cast<uintptr_t>(FnPtrSym.getAddress()));
287   Если (SubF == &F)
288     Записывает в CalledAddr значение FnBodyAddr
290   Вызывает memcpy(FnPtrAddr, &FnBodyAddr, sizeof(uintptr_t))
293 Возвращает CalledAddr
```

<a id="sym-1923256"></a>

## llvm::orc::CompileOnDemandLayer::emitPartition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 297 · function

```
BaseLayerModuleSetHandleT llvm::orc::CompileOnDemandLayer::emitPartition(CODLogicalDylib & LD,LogicalModuleHandle LMH,const PartitionT & Partition)
```

AST · строки 297–342

```
300 Объявляет — auto &LMResources = LD.getLogicalModuleResources(LMH);
301 Объявляет — Module &SrcM = *LMResources.SourceModule;
304 Объявляет — std::string NewName = SrcM.getName();
305 Перебор — for (auto *F : Partition)
306   Обновляет NewName операцией += с "."
307   Обновляет NewName операцией += с F->getName()
310 Объявляет — auto M = llvm::make_unique<Module>(NewName, SrcM.getContext());
311 Вызывает M->setDataLayout(SrcM.getDataLayout())
312 Объявляет — ValueToValueMapTy VMap;
313 Объявляет — GlobalDeclMaterializer GDM(*M, &LMResources.StubsToClone);
316 Перебор — for (auto *F : Partition)
317   Вызывает cloneFunctionDecl(*M, *F, &VMap)
320 Перебор — for (auto *F : Partition)
321   Вызывает moveFunctionBody(*F, VMap, &GDM)
324 Объявляет — auto MemMgr = llvm::make_unique<SectionMemoryManager>();
325 Объявляет — auto Resolver = createLambdaResolver( [this, &LD, LMH](const std::string &Name) { if (auto Symbol = LD.findSymbolInternally(LMH, Name)) return RuntimeDyld::SymbolInfo(Symbol.getAddress(), Symbol.getFlags()); return LD.getDylibResources().ExternalSymbolResolver(Name); }, [this, &LD, LMH](const std::string &Name) { if (auto Symbol = LD.findSymbolInternally(LMH, Name)) return RuntimeDyld::SymbolInfo(Symbol.getAddress(), Symbol.getFlags()); return RuntimeDyld::SymbolInfo(nullptr); });
338 Объявляет — std::vector<std::unique_ptr<Module>> PartMSet;
339 Вызывает PartMSet.push_back(std::move(M))
340 Возвращает BaseLayer.addModuleSet(std::move(PartMSet), std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923257"></a>

## llvm::orc::CompileOnDemandLayer::emitPartition::__anon5ba8e59e0602

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 326 · function

```
llvm::orc::CompileOnDemandLayer::emitPartition::__anon5ba8e59e0602(const std::string &Name)
```

Лямбда AST · строки 326–331

```
326 Захват лямбды — [this, &LD, LMH]
327 Если (auto Symbol = LD.findSymbolInternally(LMH, Name))
328   Возвращает RuntimeDyld::SymbolInfo(Symbol.getAddress(), Symbol.getFlags())
330 Возвращает LD.getDylibResources().ExternalSymbolResolver(Name)
```

<a id="sym-1923258"></a>

## llvm::orc::CompileOnDemandLayer::emitPartition::__anon5ba8e59e0702

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileOnDemandLayer.h, строка 332 · function

```
llvm::orc::CompileOnDemandLayer::emitPartition::__anon5ba8e59e0702(const std::string &Name)
```

Лямбда AST · строки 332–337

```
332 Захват лямбды — [this, &LD, LMH]
333 Если (auto Symbol = LD.findSymbolInternally(LMH, Name))
334   Возвращает RuntimeDyld::SymbolInfo(Symbol.getAddress(), Symbol.getFlags())
336 Возвращает RuntimeDyld::SymbolInfo(nullptr)
```

<a id="sym-1923259"></a>

## llvm::orc::SimpleCompiler::SimpleCompiler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileUtils.h, строка 31 · function

```
llvm::orc::SimpleCompiler::SimpleCompiler(TargetMachine & TM)
```

AST · строки 31–31

```
31 Инициализирует — : TM(TM)
31 Пустое тело функции.
```

<a id="sym-1923260"></a>

## llvm::orc::SimpleCompiler::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/CompileUtils.h, строка 34 · function

```
object::OwningBinary<object::ObjectFile> llvm::orc::SimpleCompiler::operator ()(Module & M) const
```

AST · строки 34–53

```
35 Объявляет — SmallVector<char, 0> ObjBufferSV;
36 Объявляет — raw_svector_ostream ObjStream(ObjBufferSV);
38 Объявляет — legacy::PassManager PM;
39 Объявляет — MCContext *Ctx;
40 Если (TM.addPassesToEmitMC(PM, Ctx, ObjStream))
41   Вызывает llvm_unreachable("Target does not support MC emission.")
42 Вызывает PM.run(M)
43 Вызывает ObjStream.flush()
44 Объявляет — std::unique_ptr<MemoryBuffer> ObjBuffer( new ObjectMemoryBuffer(std::move(ObjBufferSV)));
46 Объявляет — ErrorOr<std::unique_ptr<object::ObjectFile>> Obj = object::ObjectFile::createObjectFile(ObjBuffer->getMemBufferRef());
49 Операция — typedef object::OwningBinary<object::ObjectFile> OwningObj;
50 Если (Obj)
51   Возвращает OwningObj(std::move(*Obj), std::move(ObjBuffer))
52 Возвращает OwningObj(nullptr, nullptr)
```

<a id="sym-1923261"></a>

## llvm::orc::CtorDtorIterator::Element::Element

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 46 · function

```
llvm::orc::CtorDtorIterator::Element::Element(unsigned Priority,const Function * Func,const Value * Data)
```

AST · строки 46–47

```
47 Инициализирует — : Priority(Priority), Func(Func), Data(Data)
47 Пустое тело функции.
```

<a id="sym-1923262"></a>

## llvm::orc::CtorDtorIterator::CtorDtorIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 56 · prototype

```
llvm::orc::CtorDtorIterator::CtorDtorIterator(const GlobalVariable * GV,bool End)
```

Комментарий исходника

```
@brief Construct an iterator instance. If End is true then this iterator
acts as the end of the range, otherwise it is the beginning.
```

<a id="sym-1923263"></a>

## llvm::orc::CtorDtorIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 59 · prototype

```
bool llvm::orc::CtorDtorIterator::operator ==(const CtorDtorIterator & Other) const
```

Комментарий исходника

```
@brief Test iterators for equality.
```

<a id="sym-1923264"></a>

## llvm::orc::CtorDtorIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 62 · prototype

```
bool llvm::orc::CtorDtorIterator::operator !=(const CtorDtorIterator & Other) const
```

Комментарий исходника

```
@brief Test iterators for inequality.
```

<a id="sym-1923265"></a>

## llvm::orc::CtorDtorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 65 · prototype

```
CtorDtorIterator & llvm::orc::CtorDtorIterator::operator ++()
```

Комментарий исходника

```
@brief Pre-increment iterator.
```

<a id="sym-1923266"></a>

## llvm::orc::CtorDtorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 68 · prototype

```
CtorDtorIterator llvm::orc::CtorDtorIterator::operator ++(int)
```

Комментарий исходника

```
@brief Post-increment iterator.
```

<a id="sym-1923267"></a>

## llvm::orc::CtorDtorIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 72 · prototype

```
Element llvm::orc::CtorDtorIterator::operator *() const
```

Комментарий исходника

```
@brief Dereference iterator. The resulting value provides a read-only view
of this element of the global_ctors/global_dtors list.
```

<a id="sym-1923268"></a>

## llvm::orc::getConstructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 81 · prototype

```
iterator_range<CtorDtorIterator> llvm::orc::getConstructors(const Module & M)
```

Комментарий исходника

```
@brief Create an iterator range over the entries of the llvm.global_ctors
array.
```

<a id="sym-1923269"></a>

## llvm::orc::getDestructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 85 · prototype

```
iterator_range<CtorDtorIterator> llvm::orc::getDestructors(const Module & M)
```

Комментарий исходника

```
@brief Create an iterator range over the entries of the llvm.global_ctors
array.
```

<a id="sym-1923270"></a>

## llvm::orc::CtorDtorRunner::CtorDtorRunner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 95 · function

```
llvm::orc::CtorDtorRunner::CtorDtorRunner(std::vector<std::string> CtorDtorNames,typename JITLayerT::ModuleSetHandleT H)
```

AST · строки 95–97

```
97 Инициализирует — : CtorDtorNames(std::move(CtorDtorNames)), H(H)
97 Пустое тело функции.
```

<a id="sym-1923271"></a>

## llvm::orc::CtorDtorRunner::runViaLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 101 · function

```
bool llvm::orc::CtorDtorRunner::runViaLayer(JITLayerT & JITLayer) const
```

AST · строки 101–114

```
102 Операция — typedef void (*CtorDtorTy)();
104 Объявляет — bool Error = false;
105 Перебор — for (const auto &CtorDtorName : CtorDtorNames)
106   Если (auto CtorDtorSym = JITLayer.findSymbolIn(H, CtorDtorName, false))
107     Объявляет — CtorDtorTy CtorDtor = reinterpret_cast<CtorDtorTy>( static_cast<uintptr_t>(CtorDtorSym.getAddress()));
110     Вызывает CtorDtor()
111   Иначе
112     Записывает в Error значение true
113 Возвращает !Error
```

<a id="sym-1923272"></a>

## llvm::orc::LocalCXXRuntimeOverrides::LocalCXXRuntimeOverrides

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 141 · function

```
llvm::orc::LocalCXXRuntimeOverrides::LocalCXXRuntimeOverrides(const MangleFtorT & Mangle)
```

AST · строки 141–144

```
142 Вызывает addOverride(Mangle("__dso_handle"), toTargetAddress(&DSOHandleOverride))
143 Вызывает addOverride(Mangle("__cxa_atexit"), toTargetAddress(&CXAAtExitOverride))
```

<a id="sym-1923273"></a>

## llvm::orc::LocalCXXRuntimeOverrides::searchOverrides

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 147 · function

```
RuntimeDyld::SymbolInfo llvm::orc::LocalCXXRuntimeOverrides::searchOverrides(const std::string & Name)
```

AST · строки 147–152

```
148 Объявляет — auto I = CXXRuntimeOverrides.find(Name);
149 Если (I != CXXRuntimeOverrides.end())
150   Возвращает RuntimeDyld::SymbolInfo(I->second, JITSymbolFlags::Exported)
151 Возвращает nullptr
```

<a id="sym-1923274"></a>

## llvm::orc::LocalCXXRuntimeOverrides::runDestructors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 156 · prototype

```
void llvm::orc::LocalCXXRuntimeOverrides::runDestructors()
```

Комментарий исходника

```
Run any destructors recorded by the overriden __cxa_atexit function
(CXAAtExitOverride).
```

<a id="sym-1923275"></a>

## llvm::orc::LocalCXXRuntimeOverrides::toTargetAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 161 · function

```
TargetAddress llvm::orc::LocalCXXRuntimeOverrides::toTargetAddress(PtrTy * P)
```

AST · строки 161–163

```
162 Возвращает static_cast<TargetAddress>(reinterpret_cast<uintptr_t>(P))
```

<a id="sym-1923276"></a>

## llvm::orc::LocalCXXRuntimeOverrides::addOverride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 165 · function

```
void llvm::orc::LocalCXXRuntimeOverrides::addOverride(const std::string & Name,TargetAddress Addr)
```

AST · строки 165–167

```
166 Вызывает CXXRuntimeOverrides.insert(std::make_pair(Name, Addr))
```

<a id="sym-1923277"></a>

## llvm::orc::LocalCXXRuntimeOverrides::CXAAtExitOverride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ExecutionUtils.h, строка 175 · prototype

```
int llvm::orc::LocalCXXRuntimeOverrides::CXAAtExitOverride(DestructorPtr Destructor,void * Arg,void * DSOHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923278"></a>

## llvm::orc::IRCompileLayer::IRCompileLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 49 · function

```
llvm::orc::IRCompileLayer::IRCompileLayer(BaseLayerT & BaseLayer,CompileFtor Compile)
```

AST · строки 49–50

```
50 Инициализирует — : BaseLayer(BaseLayer), Compile(std::move(Compile)), ObjCache(nullptr)
50 Пустое тело функции.
```

<a id="sym-1923279"></a>

## llvm::orc::IRCompileLayer::setObjectCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 53 · function

```
void llvm::orc::IRCompileLayer::setObjectCache(ObjectCache * NewCache)
```

Выполняет присваивание ObjCache из NewCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в ObjCache значение NewCache
```

<a id="sym-1923280"></a>

## llvm::orc::IRCompileLayer::addModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 62 · function

```
ModuleSetHandleT llvm::orc::IRCompileLayer::addModuleSet(ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 62–91

```
65 Объявляет — OwningObjectVec Objects;
66 Объявляет — OwningBufferVec Buffers;
68 Перебор — for (const auto &M : Ms)
69   Объявляет — std::unique_ptr<object::ObjectFile> Object;
70   Объявляет — std::unique_ptr<MemoryBuffer> Buffer;
72   Если (ObjCache)
73     Записывает в std::tie(Object, Buffer) значение tryToLoadFromObjectCache(*M).takeBinary()
75   Если (!Object)
76     Записывает в std::tie(Object, Buffer) значение Compile(*M).takeBinary()
77     Если (ObjCache)
78       Вызывает ObjCache->notifyObjectCompiled(&*M, Buffer->getMemBufferRef())
81   Вызывает Objects.push_back(std::move(Object))
82   Вызывает Buffers.push_back(std::move(Buffer))
85 Объявляет — ModuleSetHandleT H = BaseLayer.addObjectSet(Objects, std::move(MemMgr), std::move(Resolver));
88 Вызывает BaseLayer.takeOwnershipOfBuffers(H, std::move(Buffers))
90 Возвращает H
```

<a id="sym-1923281"></a>

## llvm::orc::IRCompileLayer::removeModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 94 · function

```
void llvm::orc::IRCompileLayer::removeModuleSet(ModuleSetHandleT H)
```

Передаёт управление BaseLayer.removeObjectSet с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает BaseLayer.removeObjectSet(H)
```

<a id="sym-1923282"></a>

## llvm::orc::IRCompileLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 100 · function

```
JITSymbol llvm::orc::IRCompileLayer::findSymbol(const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbol с аргументами Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает BaseLayer.findSymbol(Name, ExportedSymbolsOnly)
```

<a id="sym-1923283"></a>

## llvm::orc::IRCompileLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 112 · function

```
JITSymbol llvm::orc::IRCompileLayer::findSymbolIn(ModuleSetHandleT H,const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbolIn с аргументами H, Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает BaseLayer.findSymbolIn(H, Name, ExportedSymbolsOnly)
```

<a id="sym-1923284"></a>

## llvm::orc::IRCompileLayer::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 120 · function

```
void llvm::orc::IRCompileLayer::emitAndFinalize(ModuleSetHandleT H)
```

Передаёт управление BaseLayer.emitAndFinalize с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 120–122

```
121 Вызывает BaseLayer.emitAndFinalize(H)
```

<a id="sym-1923285"></a>

## llvm::orc::IRCompileLayer::tryToLoadFromObjectCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRCompileLayer.h, строка 126 · function

```
object::OwningBinary<object::ObjectFile> llvm::orc::IRCompileLayer::tryToLoadFromObjectCache(const Module & M)
```

AST · строки 126–138

```
127 Объявляет — std::unique_ptr<MemoryBuffer> ObjBuffer = ObjCache->getObject(&M);
128 Если (!ObjBuffer)
129   Возвращает object::OwningBinary<object::ObjectFile>()
131 Объявляет — ErrorOr<std::unique_ptr<object::ObjectFile>> Obj = object::ObjectFile::createObjectFile(ObjBuffer->getMemBufferRef());
133 Если (!Obj)
134   Возвращает object::OwningBinary<object::ObjectFile>()
136 Возвращает object::OwningBinary<object::ObjectFile>(std::move(*Obj), std::move(ObjBuffer))
```

<a id="sym-1923286"></a>

## llvm::orc::IRTransformLayer::IRTransformLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 34 · function

```
llvm::orc::IRTransformLayer::IRTransformLayer(BaseLayerT & BaseLayer,TransformFtor Transform=TransformFtor ())
```

AST · строки 34–36

```
36 Инициализирует — : BaseLayer(BaseLayer), Transform(std::move(Transform))
36 Пустое тело функции.
```

<a id="sym-1923287"></a>

## llvm::orc::IRTransformLayer::addModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 45 · function

```
ModuleSetHandleT llvm::orc::IRTransformLayer::addModuleSet(ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 45–54

```
49 Цикл — for (auto I = Ms.begin(), E = Ms.end(); I != E; ++I)
50   Записывает в *I значение Transform(std::move(*I))
52 Возвращает BaseLayer.addModuleSet(std::move(Ms), std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923288"></a>

## llvm::orc::IRTransformLayer::removeModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 57 · function

```
void llvm::orc::IRTransformLayer::removeModuleSet(ModuleSetHandleT H)
```

Передаёт управление BaseLayer.removeModuleSet с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает BaseLayer.removeModuleSet(H)
```

<a id="sym-1923289"></a>

## llvm::orc::IRTransformLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 63 · function

```
JITSymbol llvm::orc::IRTransformLayer::findSymbol(const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbol с аргументами Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает BaseLayer.findSymbol(Name, ExportedSymbolsOnly)
```

<a id="sym-1923290"></a>

## llvm::orc::IRTransformLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 75 · function

```
JITSymbol llvm::orc::IRTransformLayer::findSymbolIn(ModuleSetHandleT H,const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbolIn с аргументами H, Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает BaseLayer.findSymbolIn(H, Name, ExportedSymbolsOnly)
```

<a id="sym-1923291"></a>

## llvm::orc::IRTransformLayer::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 83 · function

```
void llvm::orc::IRTransformLayer::emitAndFinalize(ModuleSetHandleT H)
```

Передаёт управление BaseLayer.emitAndFinalize с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает BaseLayer.emitAndFinalize(H)
```

<a id="sym-1923292"></a>

## llvm::orc::IRTransformLayer::getTransform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 88 · function

```
TransformFtor & llvm::orc::IRTransformLayer::getTransform()
```

Границы Ctags · строки 88–88

```
88 Возвращает Transform
```

<a id="sym-1923293"></a>

## llvm::orc::IRTransformLayer::getTransform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IRTransformLayer.h, строка 91 · function

```
const TransformFtor & llvm::orc::IRTransformLayer::getTransform() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Transform
```

<a id="sym-1923294"></a>

## llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::CompileCallbackInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 42 · function

```
llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::CompileCallbackInfo(TargetAddress Addr,CompileFtor & Compile)
```

AST · строки 42–43

```
43 Инициализирует — : Addr(Addr), Compile(Compile)
43 Пустое тело функции.
```

<a id="sym-1923295"></a>

## llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 45 · function

```
TargetAddress llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::getAddress() const
```

AST · строки 45–45

```
45 Возвращает Addr
```

<a id="sym-1923296"></a>

## llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::setCompileAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 46 · function

```
void llvm::orc::JITCompileCallbackManagerBase::CompileCallbackInfo::setCompileAction(CompileFtor Compile)
```

AST · строки 46–48

```
47 Записывает в this->Compile значение std::move(Compile)
```

<a id="sym-1923297"></a>

## llvm::orc::JITCompileCallbackManagerBase::JITCompileCallbackManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 60 · function

```
llvm::orc::JITCompileCallbackManagerBase::JITCompileCallbackManagerBase(TargetAddress ErrorHandlerAddress,unsigned NumTrampolinesPerBlock)
```

AST · строки 60–63

```
62 Инициализирует — : ErrorHandlerAddress(ErrorHandlerAddress), NumTrampolinesPerBlock(NumTrampolinesPerBlock)
63 Пустое тело функции.
```

<a id="sym-1923298"></a>

## llvm::orc::JITCompileCallbackManagerBase::~JITCompileCallbackManagerBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 65 · function

```
llvm::orc::JITCompileCallbackManagerBase::~JITCompileCallbackManagerBase()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1923299"></a>

## llvm::orc::JITCompileCallbackManagerBase::executeCompileCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 69 · function

```
TargetAddress llvm::orc::JITCompileCallbackManagerBase::executeCompileCallback(TargetAddress TrampolineAddr)
```

AST · строки 69–90

```
70 Объявляет — auto I = ActiveTrampolines.find(TrampolineAddr);
73 Если (I == ActiveTrampolines.end())
74   Возвращает ErrorHandlerAddress
82 Объявляет — auto Compile = std::move(I->second);
83 Вызывает ActiveTrampolines.erase(I)
84 Вызывает AvailableTrampolines.push_back(TrampolineAddr)
86 Если (auto Addr = Compile())
87   Возвращает Addr
89 Возвращает ErrorHandlerAddress
```

<a id="sym-1923300"></a>

## llvm::orc::JITCompileCallbackManagerBase::getCompileCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 93 · prototype

```
CompileCallbackInfo llvm::orc::JITCompileCallbackManagerBase::getCompileCallback(LLVMContext & Context)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923301"></a>

## llvm::orc::JITCompileCallbackManagerBase::getCompileCallbackInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 96 · function

```
CompileCallbackInfo llvm::orc::JITCompileCallbackManagerBase::getCompileCallbackInfo(TargetAddress TrampolineAddr)
```

AST · строки 96–100

```
97 Объявляет — auto I = ActiveTrampolines.find(TrampolineAddr);
98 Вызывает assert(I != ActiveTrampolines.end() && "Not an active trampoline.")
99 Возвращает CompileCallbackInfo(I->first, I->second)
```

<a id="sym-1923302"></a>

## llvm::orc::JITCompileCallbackManagerBase::releaseCompileCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 107 · function

```
void llvm::orc::JITCompileCallbackManagerBase::releaseCompileCallback(TargetAddress TrampolineAddr)
```

AST · строки 107–112

```
108 Объявляет — auto I = ActiveTrampolines.find(TrampolineAddr);
109 Вызывает assert(I != ActiveTrampolines.end() && "Not an active trampoline.")
110 Вызывает ActiveTrampolines.erase(I)
111 Вызывает AvailableTrampolines.push_back(TrampolineAddr)
```

<a id="sym-1923303"></a>

## llvm::orc::JITCompileCallbackManager::JITCompileCallbackManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 137 · function

```
llvm::orc::JITCompileCallbackManager::JITCompileCallbackManager(JITLayerT & JIT,RuntimeDyld::MemoryManager & MemMgr,LLVMContext & Context,TargetAddress ErrorHandlerAddress,unsigned NumTrampolinesPerBlock)
```

AST · строки 137–145

```
141 Инициализирует — : JITCompileCallbackManagerBase(ErrorHandlerAddress, NumTrampolinesPerBlock), JIT(JIT), MemMgr(MemMgr)
144 Вызывает emitResolverBlock(Context)
```

<a id="sym-1923304"></a>

## llvm::orc::JITCompileCallbackManager::getCompileCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 148 · function

```
CompileCallbackInfo llvm::orc::JITCompileCallbackManager::getCompileCallback(LLVMContext & Context)
```

AST · строки 148–152

```
149 Объявляет — TargetAddress TrampolineAddr = getAvailableTrampolineAddr(Context);
150 Объявляет — auto &Compile = this->ActiveTrampolines[TrampolineAddr];
151 Возвращает CompileCallbackInfo(TrampolineAddr, Compile)
```

<a id="sym-1923305"></a>

## llvm::orc::JITCompileCallbackManager::SingletonSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 157 · function

```
std::vector<std::unique_ptr<Module>> llvm::orc::JITCompileCallbackManager::SingletonSet(std::unique_ptr<Module> M)
```

AST · строки 157–161

```
158 Объявляет — std::vector<std::unique_ptr<Module>> Ms;
159 Вызывает Ms.push_back(std::move(M))
160 Возвращает Ms
```

<a id="sym-1923306"></a>

## llvm::orc::JITCompileCallbackManager::emitResolverBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 163 · function

```
void llvm::orc::JITCompileCallbackManager::emitResolverBlock(LLVMContext & Context)
```

AST · строки 163–182

```
164 Объявляет — std::unique_ptr<Module> M(new Module("resolver_block_module", Context));
166 Вызывает TargetT::insertResolverBlock(*M, *this)
167 Объявляет — auto NonResolver = createLambdaResolver( [](const std::string &Name) -> RuntimeDyld::SymbolInfo { llvm_unreachable("External symbols in resolver block?"); }, [](const std::string &Name) -> RuntimeDyld::SymbolInfo { llvm_unreachable("Dylib symbols in resolver block?"); });
175 Объявляет — auto H = JIT.addModuleSet(SingletonSet(std::move(M)), &MemMgr, std::move(NonResolver));
177 Вызывает JIT.emitAndFinalize(H)
178 Объявляет — auto ResolverBlockSymbol = JIT.findSymbolIn(H, TargetT::ResolverBlockName, false);
180 Вызывает assert(ResolverBlockSymbol && "Failed to insert resolver block")
181 Записывает в ResolverBlockAddr значение ResolverBlockSymbol.getAddress()
```

<a id="sym-1923307"></a>

## llvm::orc::JITCompileCallbackManager::emitResolverBlock::__anon027683fb0102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 169 · function

```
RuntimeDyld::SymbolInfo llvm::orc::JITCompileCallbackManager::emitResolverBlock::__anon027683fb0102(const std::string &Name)
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — []
170 Вызывает llvm_unreachable("External symbols in resolver block?")
```

<a id="sym-1923308"></a>

## llvm::orc::JITCompileCallbackManager::emitResolverBlock::__anon027683fb0202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 172 · function

```
RuntimeDyld::SymbolInfo llvm::orc::JITCompileCallbackManager::emitResolverBlock::__anon027683fb0202(const std::string &Name)
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — []
173 Вызывает llvm_unreachable("Dylib symbols in resolver block?")
```

<a id="sym-1923309"></a>

## llvm::orc::JITCompileCallbackManager::getAvailableTrampolineAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 184 · function

```
TargetAddress llvm::orc::JITCompileCallbackManager::getAvailableTrampolineAddr(LLVMContext & Context)
```

AST · строки 184–192

```
185 Если (this->AvailableTrampolines.empty())
186   Вызывает grow(Context)
187 Вызывает assert(!this->AvailableTrampolines.empty() && "Failed to grow available trampolines.")
189 Объявляет — TargetAddress TrampolineAddr = this->AvailableTrampolines.back();
190 Вызывает this->AvailableTrampolines.pop_back()
191 Возвращает TrampolineAddr
```

<a id="sym-1923310"></a>

## llvm::orc::JITCompileCallbackManager::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 194 · function

```
void llvm::orc::JITCompileCallbackManager::grow(LLVMContext & Context)
```

AST · строки 194–218

```
195 Вызывает assert(this->AvailableTrampolines.empty() && "Growing prematurely?")
196 Объявляет — std::unique_ptr<Module> M(new Module("trampoline_block", Context));
197 Объявляет — auto GetLabelName = TargetT::insertCompileCallbackTrampolines(*M, ResolverBlockAddr, this->NumTrampolinesPerBlock, this->ActiveTrampolines.size());
201 Объявляет — auto NonResolver = createLambdaResolver( [](const std::string &Name) -> RuntimeDyld::SymbolInfo { llvm_unreachable("External symbols in trampoline block?"); }, [](const std::string &Name) -> RuntimeDyld::SymbolInfo { llvm_unreachable("Dylib symbols in trampoline block?"); });
209 Объявляет — auto H = JIT.addModuleSet(SingletonSet(std::move(M)), &MemMgr, std::move(NonResolver));
211 Вызывает JIT.emitAndFinalize(H)
212 Цикл — for (unsigned I = 0; I < this->NumTrampolinesPerBlock; ++I)
213   Объявляет — std::string Name = GetLabelName(I);
214   Объявляет — auto TrampolineSymbol = JIT.findSymbolIn(H, Name, false);
215   Вызывает assert(TrampolineSymbol && "Failed to emit trampoline.")
216   Вызывает this->AvailableTrampolines.push_back(TrampolineSymbol.getAddress())
```

<a id="sym-1923311"></a>

## llvm::orc::JITCompileCallbackManager::grow::__anon027683fb0302

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 203 · function

```
RuntimeDyld::SymbolInfo llvm::orc::JITCompileCallbackManager::grow::__anon027683fb0302(const std::string &Name)
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — []
204 Вызывает llvm_unreachable("External symbols in trampoline block?")
```

<a id="sym-1923312"></a>

## llvm::orc::JITCompileCallbackManager::grow::__anon027683fb0402

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 206 · function

```
RuntimeDyld::SymbolInfo llvm::orc::JITCompileCallbackManager::grow::__anon027683fb0402(const std::string &Name)
```

Лямбда AST · строки 206–208

```
206 Захват лямбды — []
207 Вызывает llvm_unreachable("Dylib symbols in trampoline block?")
```

<a id="sym-1923313"></a>

## llvm::orc::createIRTypedAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 230 · prototype

```
Constant * llvm::orc::createIRTypedAddress(FunctionType & FT,TargetAddress Addr)
```

Комментарий исходника

```
@brief Build a function pointer of FunctionType with the given constant
address.

Usage example: Turn a trampoline address into a function pointer constant
for use in a stub.
```

<a id="sym-1923314"></a>

## llvm::orc::createImplPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 234 · prototype

```
GlobalVariable * llvm::orc::createImplPointer(PointerType & PT,Module & M,const Twine & Name,Constant * Initializer)
```

Комментарий исходника

```
@brief Create a function pointer with the given type, name, and initializer
in the given Module.
```

<a id="sym-1923315"></a>

## llvm::orc::makeStub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 239 · prototype

```
void llvm::orc::makeStub(Function & F,GlobalVariable & ImplPointer)
```

Комментарий исходника

```
@brief Turn a function declaration into a stub function that makes an
indirect call using the given function pointer.
```

<a id="sym-1923316"></a>

## llvm::orc::makeAllSymbolsExternallyAccessible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 246 · prototype

```
void llvm::orc::makeAllSymbolsExternallyAccessible(Module & M)
```

Комментарий исходника

```
@brief Raise linkage types and rename as necessary to ensure that all
symbols are accessible for other modules.

This should be called before partitioning a module to ensure that the
partitions retain access to each other's symbols.
```

<a id="sym-1923317"></a>

## llvm::orc::cloneFunctionDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 260 · prototype

```
Function * llvm::orc::cloneFunctionDecl(Module & Dst,const Function & F,ValueToValueMapTy * VMap=nullptr)
```

Комментарий исходника

```
@brief Clone a function declaration into a new module.

This function can be used as the first step towards creating a callback
stub (see makeStub), or moving a function body (see moveFunctionBody).

If the VMap argument is non-null, a mapping will be added between F and
the new declaration, and between each of F's arguments and the new
declaration's arguments. This map can then be passed in to moveFunction to
move the function body if required. Note: When moving functions between
modules with these utilities, all decls should be cloned (and added to a
single VMap) before any bodies are moved. This will ensure that references
between functions all refer to the versions in the new module.
```

<a id="sym-1923318"></a>

## llvm::orc::moveFunctionBody

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 271 · prototype

```
void llvm::orc::moveFunctionBody(Function & OrigF,ValueToValueMapTy & VMap,ValueMaterializer * Materializer=nullptr,Function * NewF=nullptr)
```

Комментарий исходника

```
@brief Move the body of function 'F' to a cloned function declaration in a
different module (See related cloneFunctionDecl).

If the target function declaration is not supplied via the NewF parameter
then it will be looked up via the VMap.

This will delete the body of function 'F' from its original parent module,
but leave its declaration.
```

<a id="sym-1923319"></a>

## llvm::orc::cloneGlobalVariableDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 276 · prototype

```
GlobalVariable * llvm::orc::cloneGlobalVariableDecl(Module & Dst,const GlobalVariable & GV,ValueToValueMapTy * VMap=nullptr)
```

Комментарий исходника

```
@brief Clone a global variable declaration into a new module.
```

<a id="sym-1923320"></a>

## llvm::orc::moveGlobalVariableInitializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/IndirectionUtils.h, строка 287 · prototype

```
void llvm::orc::moveGlobalVariableInitializer(GlobalVariable & OrigGV,ValueToValueMapTy & VMap,ValueMaterializer * Materializer=nullptr,GlobalVariable * NewGV=nullptr)
```

Комментарий исходника

```
@brief Move global variable GV from its parent module to cloned global
declaration in a different module.

If the target global declaration is not supplied via the NewGV parameter
then it will be looked up via the VMap.

This will delete the initializer of GV from its original parent module,
but leave its declaration.
```

<a id="sym-1923321"></a>

## llvm::orc::JITSymbol::JITSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/JITSymbol.h, строка 36 · function

```
llvm::orc::JITSymbol::JITSymbol(std::nullptr_t)
```

AST · строки 36–37

```
37 Инициализирует — : JITSymbolBase(JITSymbolFlags::None), CachedAddr(0)
37 Пустое тело функции.
```

<a id="sym-1923322"></a>

## llvm::orc::JITSymbol::JITSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/JITSymbol.h, строка 40 · function

```
llvm::orc::JITSymbol::JITSymbol(TargetAddress Addr,JITSymbolFlags Flags)
```

AST · строки 40–41

```
41 Инициализирует — : JITSymbolBase(Flags), CachedAddr(Addr)
41 Пустое тело функции.
```

<a id="sym-1923323"></a>

## llvm::orc::JITSymbol::JITSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/JITSymbol.h, строка 52 · function

```
llvm::orc::JITSymbol::JITSymbol(GetAddressFtor GetAddress,JITSymbolFlags Flags)
```

AST · строки 52–53

```
53 Инициализирует — : JITSymbolBase(Flags), GetAddress(std::move(GetAddress)), CachedAddr(0)
53 Пустое тело функции.
```

<a id="sym-1923324"></a>

## llvm::orc::JITSymbol::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/JITSymbol.h, строка 56 · function

```
llvm::orc::JITSymbol::operator bool() const
```

Границы Ctags · строки 56–56

```
56 Возвращает CachedAddr || GetAddress
```

<a id="sym-1923325"></a>

## llvm::orc::JITSymbol::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/JITSymbol.h, строка 60 · function

```
TargetAddress llvm::orc::JITSymbol::getAddress()
```

AST · строки 60–67

```
61 Если (GetAddress)
62   Записывает в CachedAddr значение GetAddress()
63   Вызывает assert(CachedAddr && "Symbol could not be materialized.")
64   Записывает в GetAddress значение nullptr
66 Возвращает CachedAddr
```

<a id="sym-1923326"></a>

## llvm::orc::LambdaResolver::LambdaResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LambdaResolver.h, строка 30 · function

```
llvm::orc::LambdaResolver::LambdaResolver(ExternalLookupFtorT ExternalLookupFtor,DylibLookupFtorT DylibLookupFtor)
```

AST · строки 30–33

```
32 Инициализирует — : ExternalLookupFtor(ExternalLookupFtor), DylibLookupFtor(DylibLookupFtor)
33 Пустое тело функции.
```

<a id="sym-1923327"></a>

## llvm::orc::LambdaResolver::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LambdaResolver.h, строка 35 · function

```
RuntimeDyld::SymbolInfo llvm::orc::LambdaResolver::findSymbol(const std::string & Name)
```

Возвращает результат ExternalLookupFtor с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает ExternalLookupFtor(Name)
```

<a id="sym-1923328"></a>

## llvm::orc::LambdaResolver::findSymbolInLogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LambdaResolver.h, строка 40 · function

```
RuntimeDyld::SymbolInfo llvm::orc::LambdaResolver::findSymbolInLogicalDylib(const std::string & Name)
```

Возвращает результат DylibLookupFtor с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает DylibLookupFtor(Name)
```

<a id="sym-1923329"></a>

## llvm::orc::createLambdaResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LambdaResolver.h, строка 52 · function

```
std::unique_ptr<LambdaResolver<ExternalLookupFtorT,DylibLookupFtorT>> llvm::orc::createLambdaResolver(ExternalLookupFtorT ExternalLookupFtor,DylibLookupFtorT DylibLookupFtor)
```

AST · строки 52–57

```
54 Операция — typedef LambdaResolver<ExternalLookupFtorT, DylibLookupFtorT> LR;
55 Возвращает make_unique<LR>(std::move(ExternalLookupFtor), std::move(DylibLookupFtor))
```

<a id="sym-1923330"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::EmissionDeferredSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 42 · function

```
llvm::orc::LazyEmittingLayer::EmissionDeferredSet::EmissionDeferredSet()
```

AST · строки 42–42

```
42 Инициализирует — : EmitState(NotEmitted)
42 Пустое тело функции.
```

<a id="sym-1923331"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::~EmissionDeferredSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 43 · function

```
llvm::orc::LazyEmittingLayer::EmissionDeferredSet::~EmissionDeferredSet()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1923332"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 45 · function

```
JITSymbol llvm::orc::LazyEmittingLayer::EmissionDeferredSet::find(StringRef Name,bool ExportedSymbolsOnly,BaseLayerT & B)
```

AST · строки 45–79

```
46 Выбор ветви — switch (EmitState)
47   Ветка NotEmitted
48     Если (auto GV = searchGVs(Name, ExportedSymbolsOnly))
52       Объявляет — std::string PName = Name;
53       Объявляет — JITSymbolFlags Flags = JITSymbolBase::flagsFromGlobalValue(*GV);
54       Объявляет — auto GetAddress = [this, ExportedSymbolsOnly, PName, &B]() -> TargetAddress { if (this->EmitState == Emitting) return 0; else if (this->EmitState == NotEmitted) { this->EmitState = Emitting; Handle = this->emitToBaseLayer(B); this->EmitState = Emitted; } auto Sym = B.findSymbolIn(Handle, PName, ExportedSymbolsOnly); return Sym.getAddress(); };
66       Возвращает JITSymbol(std::move(GetAddress), Flags)
67     Иначе
68       Возвращает nullptr
69   Ветка Emitting
74     Возвращает nullptr
75   Ветка Emitted
76     Возвращает B.findSymbolIn(Handle, Name, ExportedSymbolsOnly)
78 Вызывает llvm_unreachable("Invalid emit-state.")
```

<a id="sym-1923333"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::find::__anond7ef42d00102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 55 · function

```
TargetAddress llvm::orc::LazyEmittingLayer::EmissionDeferredSet::find::__anond7ef42d00102()
```

Лямбда AST · строки 55–65

```
55 Захват лямбды — [this, ExportedSymbolsOnly, PName, &B]
56 Если (this->EmitState == Emitting)
57   Возвращает 0
58 Иначе
58   Если (this->EmitState == NotEmitted)
59     Записывает в this->EmitState значение Emitting
60     Записывает в Handle значение this->emitToBaseLayer(B)
61     Записывает в this->EmitState значение Emitted
63 Объявляет — auto Sym = B.findSymbolIn(Handle, PName, ExportedSymbolsOnly);
64 Возвращает Sym.getAddress()
```

<a id="sym-1923334"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::removeModulesFromBaseLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 81 · function

```
void llvm::orc::LazyEmittingLayer::EmissionDeferredSet::removeModulesFromBaseLayer(BaseLayerT & BaseLayer)
```

AST · строки 81–84

```
82 Если (EmitState != NotEmitted)
83   Вызывает BaseLayer.removeModuleSet(Handle)
```

<a id="sym-1923335"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 86 · function

```
void llvm::orc::LazyEmittingLayer::EmissionDeferredSet::emitAndFinalize(BaseLayerT & BaseLayer)
```

AST · строки 86–95

```
87 Вызывает assert(EmitState != Emitting && "Cannot emitAndFinalize while already emitting")
89 Если (EmitState == NotEmitted)
90   Записывает в EmitState значение Emitting
91   Записывает в Handle значение emitToBaseLayer(BaseLayer)
92   Записывает в EmitState значение Emitted
94 Вызывает BaseLayer.emitAndFinalize(Handle)
```

<a id="sym-1923336"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 100 · prototype

```
std::unique_ptr<EmissionDeferredSet> llvm::orc::LazyEmittingLayer::EmissionDeferredSet::create(BaseLayerT & B,ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923337"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::searchGVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 104 · prototype

```
const GlobalValue * llvm::orc::LazyEmittingLayer::EmissionDeferredSet::searchGVs(StringRef Name,bool ExportedSymbolsOnly) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923338"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::emitToBaseLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 106 · prototype

```
BaseLayerHandleT llvm::orc::LazyEmittingLayer::EmissionDeferredSet::emitToBaseLayer(BaseLayerT & BaseLayer)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923339"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::EmissionDeferredSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 117 · function

```
llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::EmissionDeferredSetImpl(ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 117–121

```
120 Инициализирует — : Ms(std::move(Ms)), MemMgr(std::move(MemMgr)), Resolver(std::move(Resolver))
121 Пустое тело функции.
```

<a id="sym-1923340"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::searchGVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 125 · function

```
const GlobalValue * llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::searchGVs(StringRef Name,bool ExportedSymbolsOnly) const
```

AST · строки 125–146

```
132 Если (MangledSymbols)
133   Объявляет — auto VI = MangledSymbols->find(Name);
134   Если (VI == MangledSymbols->end())
135     Возвращает nullptr
136   Объявляет — auto GV = VI->second;
137   Если (!ExportedSymbolsOnly || GV->hasDefaultVisibility())
138     Возвращает GV
139   Возвращает nullptr
145 Возвращает buildMangledSymbols(Name, ExportedSymbolsOnly)
```

<a id="sym-1923341"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::emitToBaseLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 148 · function

```
BaseLayerHandleT llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::emitToBaseLayer(BaseLayerT & BaseLayer)
```

AST · строки 148–154

```
151 Вызывает MangledSymbols.reset()
152 Возвращает BaseLayer.addModuleSet(std::move(Ms), std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923342"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::addGlobalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 161 · function

```
const GlobalValue * llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::addGlobalValue(StringMap<const GlobalValue * > & Names,const GlobalValue & GV,const Mangler & Mang,StringRef SearchName,bool ExportedSymbolsOnly) const
```

AST · строки 161–185

```
166 Если (GV.isDeclaration() || GV.hasCommonLinkage())
167   Возвращает nullptr
170 Объявляет — std::string MangledName;
172 Объявляет — raw_string_ostream MangledNameStream(MangledName);
173 Вызывает Mang.getNameWithPrefix(MangledNameStream, &GV, false)
178 Если (MangledName == SearchName)
179   Если (!ExportedSymbolsOnly || GV.hasDefaultVisibility())
180     Возвращает &GV
183 Записывает в Names[MangledName] значение &GV
184 Возвращает nullptr
```

<a id="sym-1923343"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::buildMangledSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 189 · function

```
const GlobalValue * llvm::orc::LazyEmittingLayer::EmissionDeferredSetImpl::buildMangledSymbols(StringRef SearchName,bool ExportedSymbolsOnly) const
```

AST · строки 189–211

```
191 Вызывает assert(!MangledSymbols && "Mangled symbols map already exists?")
193 Объявляет — auto Symbols = llvm::make_unique<StringMap<const GlobalValue*>>();
195 Перебор — for (const auto &M : Ms)
196   Объявляет — Mangler Mang;
198   Перебор — for (const auto &V : M->globals())
199     Если (auto GV = addGlobalValue(*Symbols, V, Mang, SearchName, ExportedSymbolsOnly))
201       Возвращает GV
203   Перебор — for (const auto &F : *M)
204     Если (auto GV = addGlobalValue(*Symbols, F, Mang, SearchName, ExportedSymbolsOnly))
206       Возвращает GV
209 Записывает в MangledSymbols значение std::move(Symbols)
210 Возвращает nullptr
```

<a id="sym-1923344"></a>

## llvm::orc::LazyEmittingLayer::LazyEmittingLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 229 · function

```
llvm::orc::LazyEmittingLayer::LazyEmittingLayer(BaseLayerT & BaseLayer)
```

AST · строки 229–229

```
229 Инициализирует — : BaseLayer(BaseLayer)
229 Пустое тело функции.
```

<a id="sym-1923345"></a>

## llvm::orc::LazyEmittingLayer::addModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 234 · function

```
ModuleSetHandleT llvm::orc::LazyEmittingLayer::addModuleSet(ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 234–241

```
237 Возвращает ModuleSetList.insert( ModuleSetList.end(), EmissionDeferredSet::create(BaseLayer, std::move(Ms), std::move(MemMgr), std::move(Resolver)))
```

<a id="sym-1923346"></a>

## llvm::orc::LazyEmittingLayer::removeModuleSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 247 · function

```
void llvm::orc::LazyEmittingLayer::removeModuleSet(ModuleSetHandleT H)
```

AST · строки 247–250

```
248 Вызывает (*H)->removeModulesFromBaseLayer(BaseLayer)
249 Вызывает ModuleSetList.erase(H)
```

<a id="sym-1923347"></a>

## llvm::orc::LazyEmittingLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 256 · function

```
JITSymbol llvm::orc::LazyEmittingLayer::findSymbol(const std::string & Name,bool ExportedSymbolsOnly)
```

AST · строки 256–270

```
258 Если (auto Symbol = BaseLayer.findSymbol(Name, ExportedSymbolsOnly))
259   Возвращает Symbol
264 Перебор — for (auto &DeferredSet : ModuleSetList)
265   Если (auto Symbol = DeferredSet->find(Name, ExportedSymbolsOnly, BaseLayer))
266     Возвращает Symbol
269 Возвращает nullptr
```

<a id="sym-1923348"></a>

## llvm::orc::LazyEmittingLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 274 · function

```
JITSymbol llvm::orc::LazyEmittingLayer::findSymbolIn(ModuleSetHandleT H,const std::string & Name,bool ExportedSymbolsOnly)
```

AST · строки 274–277

```
276 Возвращает (*H)->find(Name, ExportedSymbolsOnly, BaseLayer)
```

<a id="sym-1923349"></a>

## llvm::orc::LazyEmittingLayer::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 282 · function

```
void llvm::orc::LazyEmittingLayer::emitAndFinalize(ModuleSetHandleT H)
```

AST · строки 282–284

```
283 Вызывает (*H)->emitAndFinalize(BaseLayer)
```

<a id="sym-1923350"></a>

## llvm::orc::LazyEmittingLayer::EmissionDeferredSet::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LazyEmittingLayer.h, строка 292 · function

```
std::unique_ptr<typename LazyEmittingLayer<BaseLayerT>::EmissionDeferredSet> llvm::orc::LazyEmittingLayer::EmissionDeferredSet::create(BaseLayerT & B,ModuleSetT Ms,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

Границы Ctags · строки 292–299

```
295 Операция — typedef EmissionDeferredSetImpl<ModuleSetT, MemoryManagerPtrT, SymbolResolverPtrT> EDS;
297 Возвращает llvm::make_unique<EDS>(std::move(Ms), std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923351"></a>

## llvm::orc::LogicalDylib::LogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 41 · function

```
llvm::orc::LogicalDylib::LogicalDylib(BaseLayerT & BaseLayer)
```

AST · строки 41–41

```
41 Инициализирует — : BaseLayer(BaseLayer)
41 Пустое тело функции.
```

<a id="sym-1923352"></a>

## llvm::orc::LogicalDylib::~LogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 43 · function

```
llvm::orc::LogicalDylib::~LogicalDylib()
```

AST · строки 43–47

```
44 Перебор — for (auto &LM : LogicalModules)
45   Перебор — for (auto BLH : LM.BaseLayerHandles)
46     Вызывает BaseLayer.removeModuleSet(BLH)
```

<a id="sym-1923353"></a>

## llvm::orc::LogicalDylib::createLogicalModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 49 · function

```
LogicalModuleHandle llvm::orc::LogicalDylib::createLogicalModule()
```

AST · строки 49–52

```
50 Вызывает LogicalModules.push_back(LogicalModule())
51 Возвращает std::prev(LogicalModules.end())
```

<a id="sym-1923354"></a>

## llvm::orc::LogicalDylib::addToLogicalModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 54 · function

```
void llvm::orc::LogicalDylib::addToLogicalModule(LogicalModuleHandle LMH,BaseLayerModuleSetHandleT BaseLayerHandle)
```

Передаёт управление LMH->BaseLayerHandles.push_back с аргументами BaseLayerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает LMH->BaseLayerHandles.push_back(BaseLayerHandle)
```

<a id="sym-1923355"></a>

## llvm::orc::LogicalDylib::getLogicalModuleResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 59 · function

```
LogicalModuleResources & llvm::orc::LogicalDylib::getLogicalModuleResources(LogicalModuleHandle LMH)
```

Границы Ctags · строки 59–61

```
60 Возвращает LMH->Resources
```

<a id="sym-1923356"></a>

## llvm::orc::LogicalDylib::moduleHandlesBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 63 · function

```
BaseLayerHandleIterator llvm::orc::LogicalDylib::moduleHandlesBegin(LogicalModuleHandle LMH)
```

Возвращает результат LMH->BaseLayerHandles.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает LMH->BaseLayerHandles.begin()
```

<a id="sym-1923357"></a>

## llvm::orc::LogicalDylib::moduleHandlesEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 67 · function

```
BaseLayerHandleIterator llvm::orc::LogicalDylib::moduleHandlesEnd(LogicalModuleHandle LMH)
```

Возвращает результат LMH->BaseLayerHandles.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает LMH->BaseLayerHandles.end()
```

<a id="sym-1923358"></a>

## llvm::orc::LogicalDylib::findSymbolInLogicalModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 71 · function

```
JITSymbol llvm::orc::LogicalDylib::findSymbolInLogicalModule(LogicalModuleHandle LMH,const std::string & Name)
```

AST · строки 71–77

```
73 Перебор — for (auto BLH : LMH->BaseLayerHandles)
74   Если (auto Symbol = BaseLayer.findSymbolIn(BLH, Name, false))
75     Возвращает Symbol
76 Возвращает nullptr
```

<a id="sym-1923359"></a>

## llvm::orc::LogicalDylib::findSymbolInternally

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 79 · function

```
JITSymbol llvm::orc::LogicalDylib::findSymbolInternally(LogicalModuleHandle LMH,const std::string & Name)
```

AST · строки 79–92

```
81 Если (auto Symbol = findSymbolInLogicalModule(LMH, Name))
82   Возвращает Symbol
84 Цикл — for (auto LMI = LogicalModules.begin(), LME = LogicalModules.end(); LMI != LME; ++LMI)
86   Если (LMI != LMH)
87     Если (auto Symbol = findSymbolInLogicalModule(LMI, Name))
88       Возвращает Symbol
91 Возвращает nullptr
```

<a id="sym-1923360"></a>

## llvm::orc::LogicalDylib::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 94 · function

```
JITSymbol llvm::orc::LogicalDylib::findSymbol(const std::string & Name,bool ExportedSymbolsOnly)
```

AST · строки 94–101

```
95 Перебор — for (auto &LM : LogicalModules)
96   Перебор — for (auto BLH : LM.BaseLayerHandles)
97     Если (auto Symbol = BaseLayer.findSymbolIn(BLH, Name, ExportedSymbolsOnly))
99       Возвращает Symbol
100 Возвращает nullptr
```

<a id="sym-1923361"></a>

## llvm::orc::LogicalDylib::getDylibResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/LogicalDylib.h, строка 103 · function

```
LogicalDylibResources & llvm::orc::LogicalDylib::getDylibResources()
```

Границы Ctags · строки 103–103

```
103 Возвращает DylibResources
```

<a id="sym-1923362"></a>

## llvm::orc::NullResolver::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/NullResolver.h, строка 27 · prototype

```
RuntimeDyld::SymbolInfo llvm::orc::NullResolver::findSymbol(const std::string & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923363"></a>

## llvm::orc::NullResolver::findSymbolInLogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/NullResolver.h, строка 30 · prototype

```
RuntimeDyld::SymbolInfo llvm::orc::NullResolver::findSymbolInLogicalDylib(const std::string & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923364"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::LinkedObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 38 · prototype

```
llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::LinkedObjectSet(const LinkedObjectSet &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923365"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 39 · prototype

```
void llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::operator =(const LinkedObjectSet &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923366"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::LinkedObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 41 · function

```
llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::LinkedObjectSet(RuntimeDyld::MemoryManager & MemMgr,RuntimeDyld::SymbolResolver & Resolver)
```

AST · строки 41–44

```
43 Инициализирует — : RTDyld(llvm::make_unique<RuntimeDyld>(MemMgr, Resolver)), State(Raw)
44 Пустое тело функции.
```

<a id="sym-1923367"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::~LinkedObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 46 · function

```
llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::~LinkedObjectSet()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1923368"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::addObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 49 · function

```
std::unique_ptr<RuntimeDyld::LoadedObjectInfo> llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::addObject(const object::ObjectFile & Obj)
```

Возвращает результат RTDyld->loadObject с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает RTDyld->loadObject(Obj)
```

<a id="sym-1923369"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 53 · function

```
RuntimeDyld::SymbolInfo llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::getSymbol(StringRef Name) const
```

Возвращает результат RTDyld->getSymbol с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает RTDyld->getSymbol(Name)
```

<a id="sym-1923370"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::NeedsFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 57 · function

```
bool llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::NeedsFinalization() const
```

AST · строки 57–57

```
57 Возвращает (State == Raw)
```

<a id="sym-1923371"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::Finalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 59 · prototype

```
void llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::Finalize()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923372"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::mapSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 61 · function

```
void llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::mapSectionAddress(const void * LocalAddress,TargetAddress TargetAddr)
```

AST · строки 61–65

```
62 Вызывает assert((State != Finalized) && "Attempting to remap sections for finalized objects.")
64 Вызывает RTDyld->mapSectionAddress(LocalAddress, TargetAddr)
```

<a id="sym-1923373"></a>

## llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::takeOwnershipOfBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 67 · function

```
void llvm::orc::ObjectLinkingLayerBase::LinkedObjectSet::takeOwnershipOfBuffer(std::unique_ptr<MemoryBuffer> B)
```

AST · строки 67–69

```
68 Вызывает OwnedBuffers.push_back(std::move(B))
```

<a id="sym-1923374"></a>

## llvm::orc::ObjectLinkingLayerBase::takeOwnershipOfBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 91 · function

```
void llvm::orc::ObjectLinkingLayerBase::takeOwnershipOfBuffers(ObjSetHandleT H,OwningMBSet MBs)
```

AST · строки 91–94

```
92 Перебор — for (auto &MB : MBs)
93   Вызывает (*H)->takeOwnershipOfBuffer(std::move(MB))
```

<a id="sym-1923375"></a>

## llvm::orc::DoNothingOnNotifyLoaded::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 102 · function

```
void llvm::orc::DoNothingOnNotifyLoaded::operator ()(ObjectLinkingLayerBase::ObjSetHandleT,const ObjSetT &,const LoadResult &)
```

AST · строки 102–103

```
103 Пустое тело функции.
```

<a id="sym-1923376"></a>

## llvm::orc::ObjectLinkingLayer::ConcreteLinkedObjectSet::ConcreteLinkedObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 119 · function

```
llvm::orc::ObjectLinkingLayer::ConcreteLinkedObjectSet::ConcreteLinkedObjectSet(MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 119–122

```
121 Инициализирует — : LinkedObjectSet(*MemMgr, *Resolver), MemMgr(std::move(MemMgr)), Resolver(std::move(Resolver))
122 Пустое тело функции.
```

<a id="sym-1923377"></a>

## llvm::orc::ObjectLinkingLayer::ConcreteLinkedObjectSet::Finalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 124 · function

```
void llvm::orc::ObjectLinkingLayer::ConcreteLinkedObjectSet::Finalize()
```

AST · строки 124–131

```
125 Записывает в State значение Finalizing
126 Вызывает RTDyld->resolveRelocations()
127 Вызывает RTDyld->registerEHFrames()
128 Вызывает MemMgr->finalizeMemory()
129 Вызывает OwnedBuffers.clear()
130 Записывает в State значение Finalized
```

<a id="sym-1923378"></a>

## llvm::orc::ObjectLinkingLayer::createLinkedObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 140 · function

```
std::unique_ptr<LinkedObjectSet> llvm::orc::ObjectLinkingLayer::createLinkedObjectSet(MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 140–143

```
141 Операция — typedef ConcreteLinkedObjectSet<MemoryManagerPtrT, SymbolResolverPtrT> LOS;
142 Возвращает llvm::make_unique<LOS>(std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923379"></a>

## llvm::orc::ObjectLinkingLayer::ObjectLinkingLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 157 · function

```
llvm::orc::ObjectLinkingLayer::ObjectLinkingLayer(NotifyLoadedFtor NotifyLoaded=NotifyLoadedFtor (),NotifyFinalizedFtor NotifyFinalized=NotifyFinalizedFtor ())
```

AST · строки 157–161

```
160 Инициализирует — : NotifyLoaded(std::move(NotifyLoaded)), NotifyFinalized(std::move(NotifyFinalized))
161 Пустое тело функции.
```

<a id="sym-1923380"></a>

## llvm::orc::ObjectLinkingLayer::addObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 177 · function

```
ObjSetHandleT llvm::orc::ObjectLinkingLayer::addObjectSet(const ObjSetT & Objects,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 177–194

```
180 Объявляет — ObjSetHandleT Handle = LinkedObjSetList.insert( LinkedObjSetList.end(), createLinkedObjectSet(std::move(MemMgr), std::move(Resolver)));
185 Объявляет — LinkedObjectSet &LOS = **Handle;
186 Объявляет — LoadedObjInfoList LoadedObjInfos;
188 Перебор — for (auto &Obj : Objects)
189   Вызывает LoadedObjInfos.push_back(LOS.addObject(*Obj))
191 Вызывает NotifyLoaded(Handle, Objects, LoadedObjInfos)
193 Возвращает Handle
```

<a id="sym-1923381"></a>

## llvm::orc::ObjectLinkingLayer::removeObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 204 · function

```
void llvm::orc::ObjectLinkingLayer::removeObjectSet(ObjSetHandleT H)
```

Передаёт управление LinkedObjSetList.erase с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает LinkedObjSetList.erase(H)
```

<a id="sym-1923382"></a>

## llvm::orc::ObjectLinkingLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 213 · function

```
JITSymbol llvm::orc::ObjectLinkingLayer::findSymbol(StringRef Name,bool ExportedSymbolsOnly)
```

AST · строки 213–220

```
214 Цикл — for (auto I = LinkedObjSetList.begin(), E = LinkedObjSetList.end(); I != E; ++I)
216   Если (auto Symbol = findSymbolIn(I, Name, ExportedSymbolsOnly))
217     Возвращает Symbol
219 Возвращает nullptr
```

<a id="sym-1923383"></a>

## llvm::orc::ObjectLinkingLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 229 · function

```
JITSymbol llvm::orc::ObjectLinkingLayer::findSymbolIn(ObjSetHandleT H,StringRef Name,bool ExportedSymbolsOnly)
```

AST · строки 229–258

```
231 Если (auto Sym = (*H)->getSymbol(Name))
232   Если (Sym.isExported() || !ExportedSymbolsOnly)
233     Объявляет — auto Addr = Sym.getAddress();
234     Объявляет — auto Flags = Sym.getFlags();
235     Если (!(*H)->NeedsFinalization())
238       Возвращает JITSymbol(Addr, Flags)
239     Иначе
244       Объявляет — auto GetAddress = [this, Addr, H]() { if ((*H)->NeedsFinalization()) { (*H)->Finalize(); if (NotifyFinalized) NotifyFinalized(H); } return Addr; };
253       Возвращает JITSymbol(std::move(GetAddress), Flags)
257 Возвращает nullptr
```

<a id="sym-1923384"></a>

## llvm::orc::ObjectLinkingLayer::findSymbolIn::__anonba9c4cb20202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 245 · function

```
llvm::orc::ObjectLinkingLayer::findSymbolIn::__anonba9c4cb20202()
```

Лямбда AST · строки 245–252

```
245 Захват лямбды — [this, Addr, H]
246 Если ((*H)->NeedsFinalization())
247   Вызывает (*H)->Finalize()
248   Если (NotifyFinalized)
249     Вызывает NotifyFinalized(H)
251 Возвращает Addr
```

<a id="sym-1923385"></a>

## llvm::orc::ObjectLinkingLayer::mapSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 261 · function

```
void llvm::orc::ObjectLinkingLayer::mapSectionAddress(ObjSetHandleT H,const void * LocalAddress,TargetAddress TargetAddr)
```

AST · строки 261–264

```
263 Вызывает (*H)->mapSectionAddress(LocalAddress, TargetAddr)
```

<a id="sym-1923386"></a>

## llvm::orc::ObjectLinkingLayer::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectLinkingLayer.h, строка 269 · function

```
void llvm::orc::ObjectLinkingLayer::emitAndFinalize(ObjSetHandleT H)
```

AST · строки 269–273

```
270 Вызывает (*H)->Finalize()
271 Если (NotifyFinalized)
272   Вызывает NotifyFinalized(H)
```

<a id="sym-1923387"></a>

## llvm::orc::ObjectTransformLayer::ObjectTransformLayer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 34 · function

```
llvm::orc::ObjectTransformLayer::ObjectTransformLayer(BaseLayerT & BaseLayer,TransformFtor Transform=TransformFtor ())
```

AST · строки 34–36

```
36 Инициализирует — : BaseLayer(BaseLayer), Transform(std::move(Transform))
36 Пустое тело функции.
```

<a id="sym-1923388"></a>

## llvm::orc::ObjectTransformLayer::addObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 45 · function

```
ObjSetHandleT llvm::orc::ObjectTransformLayer::addObjectSet(ObjSetT & Objects,MemoryManagerPtrT MemMgr,SymbolResolverPtrT Resolver)
```

AST · строки 45–53

```
48 Цикл — for (auto I = Objects.begin(), E = Objects.end(); I != E; ++I)
49   Записывает в *I значение Transform(std::move(*I))
51 Возвращает BaseLayer.addObjectSet(Objects, std::move(MemMgr), std::move(Resolver))
```

<a id="sym-1923389"></a>

## llvm::orc::ObjectTransformLayer::removeObjectSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 56 · function

```
void llvm::orc::ObjectTransformLayer::removeObjectSet(ObjSetHandleT H)
```

Передаёт управление BaseLayer.removeObjectSet с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает BaseLayer.removeObjectSet(H)
```

<a id="sym-1923390"></a>

## llvm::orc::ObjectTransformLayer::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 62 · function

```
JITSymbol llvm::orc::ObjectTransformLayer::findSymbol(const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbol с аргументами Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает BaseLayer.findSymbol(Name, ExportedSymbolsOnly)
```

<a id="sym-1923391"></a>

## llvm::orc::ObjectTransformLayer::findSymbolIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 74 · function

```
JITSymbol llvm::orc::ObjectTransformLayer::findSymbolIn(ObjSetHandleT H,const std::string & Name,bool ExportedSymbolsOnly)
```

Возвращает результат BaseLayer.findSymbolIn с аргументами H, Name, ExportedSymbolsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает BaseLayer.findSymbolIn(H, Name, ExportedSymbolsOnly)
```

<a id="sym-1923392"></a>

## llvm::orc::ObjectTransformLayer::emitAndFinalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 82 · function

```
void llvm::orc::ObjectTransformLayer::emitAndFinalize(ObjSetHandleT H)
```

Передаёт управление BaseLayer.emitAndFinalize с аргументами H. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает BaseLayer.emitAndFinalize(H)
```

<a id="sym-1923393"></a>

## llvm::orc::ObjectTransformLayer::mapSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 85 · function

```
void llvm::orc::ObjectTransformLayer::mapSectionAddress(ObjSetHandleT H,const void * LocalAddress,TargetAddress TargetAddr)
```

Передаёт управление BaseLayer.mapSectionAddress с аргументами H, LocalAddress, TargetAddr. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает BaseLayer.mapSectionAddress(H, LocalAddress, TargetAddr)
```

<a id="sym-1923394"></a>

## llvm::orc::ObjectTransformLayer::takeOwnershipOfBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 94 · function

```
void llvm::orc::ObjectTransformLayer::takeOwnershipOfBuffers(ObjSetHandleT H,OwningMBSet MBs)
```

AST · строки 94–96

```
95 Вызывает BaseLayer.takeOwnershipOfBuffers(H, std::move(MBs))
```

<a id="sym-1923395"></a>

## llvm::orc::ObjectTransformLayer::getTransform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 99 · function

```
TransformFtor & llvm::orc::ObjectTransformLayer::getTransform()
```

Границы Ctags · строки 99–99

```
99 Возвращает Transform
```

<a id="sym-1923396"></a>

## llvm::orc::ObjectTransformLayer::getTransform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/ObjectTransformLayer.h, строка 102 · function

```
const TransformFtor & llvm::orc::ObjectTransformLayer::getTransform() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Transform
```

<a id="sym-1923397"></a>

## llvm::orc::OrcX86_64::insertResolverBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/OrcTargetSupport.h, строка 28 · prototype

```
void llvm::orc::OrcX86_64::insertResolverBlock(Module & M,JITCompileCallbackManagerBase & JCBM)
```

Комментарий исходника

```
@brief Insert module-level inline callback asm into module M for the
symbols managed by JITResolveCallbackHandler J.
```

<a id="sym-1923398"></a>

## llvm::orc::OrcX86_64::insertCompileCallbackTrampolines

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/Orc/OrcTargetSupport.h, строка 42 · prototype

```
LabelNameFtor llvm::orc::OrcX86_64::insertCompileCallbackTrampolines(Module & M,TargetAddress TrampolineAddr,unsigned NumCalls,unsigned StartIndex=0)
```

Комментарий исходника

```
@brief Insert the requested number of trampolines into the given module.
@param M Module to insert the call block into.
@param NumCalls Number of calls to create in the call block.
@param StartIndex Optional argument specifying the index suffix to start
with.
@return A functor that provides the symbol name for each entry in the call
block.
```

<a id="sym-1923399"></a>

## LLVMLinkInOrcMCJITReplacement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OrcMCJITReplacement.h, строка 21 · prototype

```
void LLVMLinkInOrcMCJITReplacement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923400"></a>

## __anon4cf9fc6a0111::ForceOrcMCJITReplacementLinking::ForceOrcMCJITReplacementLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/OrcMCJITReplacement.h, строка 25 · function

```
__anon4cf9fc6a0111::ForceOrcMCJITReplacementLinking::ForceOrcMCJITReplacementLinking()
```

AST · строки 25–34

```
30 Если (std::getenv("bar") != (char*) -1)
31   Завершает вызов без значения
33 Вызывает LLVMLinkInOrcMCJITReplacement()
```

<a id="sym-1923401"></a>

## llvm::MCJITMemoryManager::notifyObjectLoaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 43 · function

```
void llvm::MCJITMemoryManager::notifyObjectLoaded(ExecutionEngine * EE,const object::ObjectFile &)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-1923402"></a>

## llvm::RTDyldMemoryManager::RTDyldMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 55 · prototype

```
llvm::RTDyldMemoryManager::RTDyldMemoryManager(const RTDyldMemoryManager &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923403"></a>

## llvm::RTDyldMemoryManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 56 · prototype

```
void llvm::RTDyldMemoryManager::operator =(const RTDyldMemoryManager &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923404"></a>

## llvm::RTDyldMemoryManager::RTDyldMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 58 · function

```
llvm::RTDyldMemoryManager::RTDyldMemoryManager()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1923405"></a>

## llvm::RTDyldMemoryManager::registerEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 61 · prototype

```
void llvm::RTDyldMemoryManager::registerEHFrames(uint8_t * Addr,uint64_t LoadAddr,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923406"></a>

## llvm::RTDyldMemoryManager::deregisterEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 62 · prototype

```
void llvm::RTDyldMemoryManager::deregisterEHFrames(uint8_t * Addr,uint64_t LoadAddr,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923407"></a>

## llvm::RTDyldMemoryManager::getSymbolAddressInProcess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 66 · prototype

```
uint64_t llvm::RTDyldMemoryManager::getSymbolAddressInProcess(const std::string & Name)
```

Комментарий исходника

```
This method returns the address of the specified function or variable in
the current process.
```

<a id="sym-1923408"></a>

## llvm::RTDyldMemoryManager::getSymbolAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 72 · function

```
uint64_t llvm::RTDyldMemoryManager::getSymbolAddress(const std::string & Name)
```

Возвращает результат getSymbolAddressInProcess с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает getSymbolAddressInProcess(Name)
```

<a id="sym-1923409"></a>

## llvm::RTDyldMemoryManager::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 87 · function

```
RuntimeDyld::SymbolInfo llvm::RTDyldMemoryManager::findSymbol(const std::string & Name)
```

AST · строки 87–90

```
88 Возвращает RuntimeDyld::SymbolInfo(getSymbolAddress(Name), JITSymbolFlags::Exported)
```

<a id="sym-1923410"></a>

## llvm::RTDyldMemoryManager::getSymbolAddressInLogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 96 · function

```
uint64_t llvm::RTDyldMemoryManager::getSymbolAddressInLogicalDylib(const std::string & Name)
```

AST · строки 96–98

```
97 Возвращает 0
```

<a id="sym-1923411"></a>

## llvm::RTDyldMemoryManager::findSymbolInLogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 111 · function

```
RuntimeDyld::SymbolInfo llvm::RTDyldMemoryManager::findSymbolInLogicalDylib(const std::string & Name)
```

AST · строки 111–114

```
112 Возвращает RuntimeDyld::SymbolInfo(getSymbolAddressInLogicalDylib(Name), JITSymbolFlags::Exported)
```

<a id="sym-1923412"></a>

## llvm::RTDyldMemoryManager::getPointerToNamedFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RTDyldMemoryManager.h, строка 125 · prototype

```
void * llvm::RTDyldMemoryManager::getPointerToNamedFunction(const std::string & Name,bool AbortOnFailure=true)
```

Комментарий исходника

```
This method returns the address of the specified function. As such it is
only useful for resolving library symbols, not code generated symbols.

If \p AbortOnFailure is false and no function with the given name is
found, this function returns a null pointer. Otherwise, it prints a
message to stderr and aborts.

This function is deprecated for memory managers to be used with
MCJIT or RuntimeDyld.  Use getSymbolAddress instead.
```

<a id="sym-1923413"></a>

## llvm::RuntimeDyld::RuntimeDyld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 37 · prototype

```
llvm::RuntimeDyld::RuntimeDyld(const RuntimeDyld &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923414"></a>

## llvm::RuntimeDyld::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 38 · prototype

```
void llvm::RuntimeDyld::operator =(const RuntimeDyld &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923415"></a>

## llvm::RuntimeDyld::reassignSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 43 · prototype

```
void llvm::RuntimeDyld::reassignSectionAddress(unsigned SectionID,uint64_t Addr)
```

Комментарий исходника

```
Change the address associated with a section when resolving relocations.
Any relocations already associated with the symbol will be re-resolved.
```

<a id="sym-1923416"></a>

## llvm::RuntimeDyld::SymbolInfo::SymbolInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 49 · function

```
llvm::RuntimeDyld::SymbolInfo::SymbolInfo(std::nullptr_t)
```

AST · строки 49–49

```
49 Инициализирует — : JITSymbolBase(JITSymbolFlags::None), Address(0)
49 Пустое тело функции.
```

<a id="sym-1923417"></a>

## llvm::RuntimeDyld::SymbolInfo::SymbolInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 50 · function

```
llvm::RuntimeDyld::SymbolInfo::SymbolInfo(uint64_t Address,JITSymbolFlags Flags)
```

AST · строки 50–51

```
51 Инициализирует — : JITSymbolBase(Flags), Address(Address)
51 Пустое тело функции.
```

<a id="sym-1923418"></a>

## llvm::RuntimeDyld::SymbolInfo::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 52 · function

```
llvm::RuntimeDyld::SymbolInfo::operator bool() const
```

Результат определяет оператор != для левого операнда Address и правого операнда 0.

Границы Ctags · строки 52–52

```
52 Возвращает Address != 0
```

<a id="sym-1923419"></a>

## llvm::RuntimeDyld::SymbolInfo::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 53 · function

```
uint64_t llvm::RuntimeDyld::SymbolInfo::getAddress() const
```

AST · строки 53–53

```
53 Возвращает Address
```

<a id="sym-1923420"></a>

## llvm::RuntimeDyld::LoadedObjectInfo::LoadedObjectInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 62 · function

```
llvm::RuntimeDyld::LoadedObjectInfo::LoadedObjectInfo(RuntimeDyldImpl & RTDyld,unsigned BeginIdx,unsigned EndIdx)
```

AST · строки 62–64

```
64 Инициализирует — : RTDyld(RTDyld), BeginIdx(BeginIdx), EndIdx(EndIdx)
64 Пустое тело функции.
```

<a id="sym-1923421"></a>

## llvm::RuntimeDyld::LoadedObjectInfo::getObjectForDebug

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 67 · prototype

```
object::OwningBinary<object::ObjectFile> llvm::RuntimeDyld::LoadedObjectInfo::getObjectForDebug(const object::ObjectFile & Obj) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923422"></a>

## llvm::RuntimeDyld::LoadedObjectInfo::getSectionLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 69 · prototype

```
uint64_t llvm::RuntimeDyld::LoadedObjectInfo::getSectionLoadAddress(StringRef Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923423"></a>

## llvm::RuntimeDyld::LoadedObjectInfo::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 72 · prototype

```
void llvm::RuntimeDyld::LoadedObjectInfo::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923424"></a>

## llvm::RuntimeDyld::LoadedObjectInfoHelper::LoadedObjectInfoHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 79 · function

```
llvm::RuntimeDyld::LoadedObjectInfoHelper::LoadedObjectInfoHelper(RuntimeDyldImpl & RTDyld,unsigned BeginIdx,unsigned EndIdx)
```

AST · строки 79–81

```
81 Инициализирует — : LoadedObjectInfo(RTDyld, BeginIdx, EndIdx)
81 Пустое тело функции.
```

<a id="sym-1923425"></a>

## llvm::RuntimeDyld::LoadedObjectInfoHelper::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 82 · function

```
std::unique_ptr<llvm::LoadedObjectInfo> llvm::RuntimeDyld::LoadedObjectInfoHelper::clone() const
```

AST · строки 82–84

```
83 Возвращает llvm::make_unique<Derived>(static_cast<const Derived &>(*this))
```

<a id="sym-1923426"></a>

## llvm::RuntimeDyld::MemoryManager::~MemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 90 · function

```
llvm::RuntimeDyld::MemoryManager::~MemoryManager()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1923427"></a>

## llvm::RuntimeDyld::MemoryManager::allocateCodeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 96 · prototype

```
uint8_t * llvm::RuntimeDyld::MemoryManager::allocateCodeSection(uintptr_t Size,unsigned Alignment,unsigned SectionID,StringRef SectionName)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923428"></a>

## llvm::RuntimeDyld::MemoryManager::allocateDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 103 · prototype

```
uint8_t * llvm::RuntimeDyld::MemoryManager::allocateDataSection(uintptr_t Size,unsigned Alignment,unsigned SectionID,StringRef SectionName,bool IsReadOnly)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923429"></a>

## llvm::RuntimeDyld::MemoryManager::reserveAllocationSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 116 · function

```
void llvm::RuntimeDyld::MemoryManager::reserveAllocationSpace(uintptr_t CodeSize,uintptr_t DataSizeRO,uintptr_t DataSizeRW)
```

AST · строки 116–118

```
118 Пустое тело функции.
```

<a id="sym-1923430"></a>

## llvm::RuntimeDyld::MemoryManager::needsToReserveAllocationSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 121 · function

```
bool llvm::RuntimeDyld::MemoryManager::needsToReserveAllocationSpace()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1923431"></a>

## llvm::RuntimeDyld::MemoryManager::registerEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 129 · prototype

```
void llvm::RuntimeDyld::MemoryManager::registerEHFrames(uint8_t * Addr,uint64_t LoadAddr,size_t Size)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923432"></a>

## llvm::RuntimeDyld::MemoryManager::deregisterEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 131 · prototype

```
void llvm::RuntimeDyld::MemoryManager::deregisterEHFrames(uint8_t * addr,uint64_t LoadAddr,size_t Size)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923433"></a>

## llvm::RuntimeDyld::MemoryManager::finalizeMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 143 · prototype

```
bool llvm::RuntimeDyld::MemoryManager::finalizeMemory(std::string * ErrMsg=nullptr)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923434"></a>

## llvm::RuntimeDyld::MemoryManager::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 146 · prototype

```
void llvm::RuntimeDyld::MemoryManager::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923435"></a>

## llvm::RuntimeDyld::SymbolResolver::~SymbolResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 152 · function

```
llvm::RuntimeDyld::SymbolResolver::~SymbolResolver()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1923436"></a>

## llvm::RuntimeDyld::SymbolResolver::findSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 160 · prototype

```
SymbolInfo llvm::RuntimeDyld::SymbolResolver::findSymbol(const std::string & Name)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923437"></a>

## llvm::RuntimeDyld::SymbolResolver::findSymbolInLogicalDylib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 179 · prototype

```
SymbolInfo llvm::RuntimeDyld::SymbolResolver::findSymbolInLogicalDylib(const std::string & Name)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1923438"></a>

## llvm::RuntimeDyld::SymbolResolver::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 181 · prototype

```
void llvm::RuntimeDyld::SymbolResolver::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923439"></a>

## llvm::RuntimeDyld::RuntimeDyld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 185 · prototype

```
llvm::RuntimeDyld::RuntimeDyld(MemoryManager & MemMgr,SymbolResolver & Resolver)
```

Комментарий исходника

```
\brief Construct a RuntimeDyld instance.
```

<a id="sym-1923440"></a>

## llvm::RuntimeDyld::~RuntimeDyld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 186 · prototype

```
llvm::RuntimeDyld::~RuntimeDyld()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923441"></a>

## llvm::RuntimeDyld::loadObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 190 · prototype

```
std::unique_ptr<LoadedObjectInfo> llvm::RuntimeDyld::loadObject(const object::ObjectFile & O)
```

Комментарий исходника

```
Add the referenced object file to the list of objects to be loaded and
relocated.
```

<a id="sym-1923442"></a>

## llvm::RuntimeDyld::getSymbolLocalAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 195 · prototype

```
void * llvm::RuntimeDyld::getSymbolLocalAddress(StringRef Name) const
```

Комментарий исходника

```
Get the address of our local copy of the symbol. This may or may not
be the address used for relocation (clients can copy the data around
and resolve relocatons based on where they put it).
```

<a id="sym-1923443"></a>

## llvm::RuntimeDyld::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 199 · prototype

```
SymbolInfo llvm::RuntimeDyld::getSymbol(StringRef Name) const
```

Комментарий исходника

```
Get the target address and flags for the named symbol.
This address is the one used for relocation.
```

<a id="sym-1923444"></a>

## llvm::RuntimeDyld::resolveRelocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 202 · prototype

```
void llvm::RuntimeDyld::resolveRelocations()
```

Комментарий исходника

```
Resolve the relocations for all symbols we currently know about.
```

<a id="sym-1923445"></a>

## llvm::RuntimeDyld::mapSectionAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 208 · prototype

```
void llvm::RuntimeDyld::mapSectionAddress(const void * LocalAddress,uint64_t TargetAddress)
```

Комментарий исходника

```
Map a section to its target address space value.
Map the address of a JIT section as returned from the memory manager
to the address in the target process as the running code will see it.
This is the address which will be used for relocation resolution.
```

<a id="sym-1923446"></a>

## llvm::RuntimeDyld::registerEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 215 · prototype

```
void llvm::RuntimeDyld::registerEHFrames()
```

Комментарий исходника

```
Register any EH frame sections that have been loaded but not previously
registered with the memory manager.  Note, RuntimeDyld is responsible
for identifying the EH frame and calling the memory manager with the
EH frame section data.  However, the memory manager itself will handle
the actual target-specific EH frame registration.
```

<a id="sym-1923447"></a>

## llvm::RuntimeDyld::deregisterEHFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 217 · prototype

```
void llvm::RuntimeDyld::deregisterEHFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923448"></a>

## llvm::RuntimeDyld::hasError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 219 · prototype

```
bool llvm::RuntimeDyld::hasError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923449"></a>

## llvm::RuntimeDyld::getErrorString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 220 · prototype

```
StringRef llvm::RuntimeDyld::getErrorString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923450"></a>

## llvm::RuntimeDyld::setProcessAllSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyld.h, строка 230 · function

```
void llvm::RuntimeDyld::setProcessAllSections(bool ProcessAllSections)
```

AST · строки 230–233

```
231 Вызывает assert(!Dyld && "setProcessAllSections must be called before loadObject.")
232 Записывает в this->ProcessAllSections значение ProcessAllSections
```

<a id="sym-1923451"></a>

## llvm::RuntimeDyldChecker::RuntimeDyldChecker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 67 · prototype

```
llvm::RuntimeDyldChecker::RuntimeDyldChecker(RuntimeDyld & RTDyld,MCDisassembler * Disassembler,MCInstPrinter * InstPrinter,raw_ostream & ErrStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923452"></a>

## llvm::RuntimeDyldChecker::~RuntimeDyldChecker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 69 · prototype

```
llvm::RuntimeDyldChecker::~RuntimeDyldChecker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923453"></a>

## llvm::RuntimeDyldChecker::getRTDyld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 72 · prototype

```
RuntimeDyld & llvm::RuntimeDyldChecker::getRTDyld()
```

Комментарий исходника

```
\brief Get the associated RTDyld instance.
```

<a id="sym-1923454"></a>

## llvm::RuntimeDyldChecker::getRTDyld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 75 · prototype

```
const RuntimeDyld & llvm::RuntimeDyldChecker::getRTDyld() const
```

Комментарий исходника

```
\brief Get the associated RTDyld instance.
```

<a id="sym-1923455"></a>

## llvm::RuntimeDyldChecker::check

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 79 · prototype

```
bool llvm::RuntimeDyldChecker::check(StringRef CheckExpr) const
```

Комментарий исходника

```
\brief Check a single expression against the attached RuntimeDyld
instance.
```

<a id="sym-1923456"></a>

## llvm::RuntimeDyldChecker::checkAllRulesInBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 84 · prototype

```
bool llvm::RuntimeDyldChecker::checkAllRulesInBuffer(StringRef RulePrefix,MemoryBuffer * MemBuf) const
```

Комментарий исходника

```
\brief Scan the given memory buffer for lines beginning with the string
in RulePrefix. The remainder of the line is passed to the check
method to be evaluated as an expression.
```

<a id="sym-1923457"></a>

## llvm::RuntimeDyldChecker::getSectionAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/RuntimeDyldChecker.h, строка 92 · prototype

```
std::pair<uint64_t,std::string> llvm::RuntimeDyldChecker::getSectionAddr(StringRef FileName,StringRef SectionName,bool LocalAddress)
```

Комментарий исходника

```
\brief Returns the address of the requested section (or an error message
in the second element of the pair if the address cannot be found).

if 'LocalAddress' is true, this returns the address of the section
within the linker's memory. If 'LocalAddress' is false it returns the
address within the target process (i.e. the load address).
```

<a id="sym-1923458"></a>

## llvm::SectionMemoryManager::SectionMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 38 · prototype

```
llvm::SectionMemoryManager::SectionMemoryManager(const SectionMemoryManager &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923459"></a>

## llvm::SectionMemoryManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 39 · prototype

```
void llvm::SectionMemoryManager::operator =(const SectionMemoryManager &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923460"></a>

## llvm::SectionMemoryManager::SectionMemoryManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 42 · function

```
llvm::SectionMemoryManager::SectionMemoryManager()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1923461"></a>

## llvm::SectionMemoryManager::allocateCodeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 50 · prototype

```
uint8_t * llvm::SectionMemoryManager::allocateCodeSection(uintptr_t Size,unsigned Alignment,unsigned SectionID,StringRef SectionName)
```

Комментарий исходника

```
\brief Allocates a memory block of (at least) the given size suitable for
executable code.

The value of \p Alignment must be a power of two.  If \p Alignment is zero
a default alignment of 16 will be used.
```

<a id="sym-1923462"></a>

## llvm::SectionMemoryManager::allocateDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 59 · prototype

```
uint8_t * llvm::SectionMemoryManager::allocateDataSection(uintptr_t Size,unsigned Alignment,unsigned SectionID,StringRef SectionName,bool isReadOnly)
```

Комментарий исходника

```
\brief Allocates a memory block of (at least) the given size suitable for
executable code.

The value of \p Alignment must be a power of two.  If \p Alignment is zero
a default alignment of 16 will be used.
```

<a id="sym-1923463"></a>

## llvm::SectionMemoryManager::finalizeMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 74 · prototype

```
bool llvm::SectionMemoryManager::finalizeMemory(std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
\brief Update section-specific memory permissions and other attributes.

This method is called when object loading is complete and section page
permissions can be applied.  It is up to the memory manager implementation
to decide whether or not to act on this method.  The memory manager will
typically allocate all sections as read-write and then apply specific
permissions when this method is called.  Code sections cannot be executed
until this function has been called.  In addition, any cache coherency
operations needed to reliably use the memory are also performed.

\returns true if an error occurred, false otherwise.
```

<a id="sym-1923464"></a>

## llvm::SectionMemoryManager::invalidateInstructionCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 83 · prototype

```
void llvm::SectionMemoryManager::invalidateInstructionCache()
```

Комментарий исходника

```
\brief Invalidate instruction cache for code sections.

Some platforms with separate data cache and instruction cache require
explicit cache flush, otherwise JIT code manipulations (like resolved
relocations) will get to the data cache but not to the instruction cache.

This method is called from finalizeMemory.
```

<a id="sym-1923465"></a>

## llvm::SectionMemoryManager::allocateSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 92 · prototype

```
uint8_t * llvm::SectionMemoryManager::allocateSection(MemoryGroup & MemGroup,uintptr_t Size,unsigned Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923466"></a>

## llvm::SectionMemoryManager::applyMemoryGroupPermissions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ExecutionEngine/SectionMemoryManager.h, строка 95 · prototype

```
std::error_code llvm::SectionMemoryManager::applyMemoryGroupPermissions(MemoryGroup & MemGroup,unsigned Permissions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923467"></a>

## llvm::Argument::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 36 · prototype

```
void llvm::Argument::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923468"></a>

## llvm::Argument::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 40 · prototype

```
void llvm::Argument::setParent(Function * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923469"></a>

## llvm::Argument::Argument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 47 · prototype

```
llvm::Argument::Argument(Type * Ty,const Twine & Name="",Function * F=nullptr)
```

Комментарий исходника

```
\brief Constructor.

If \p F is specified, the argument is inserted at the end of the argument
list for \p F.
```

<a id="sym-1923470"></a>

## llvm::Argument::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 49 · function

```
const Function * llvm::Argument::getParent() const
```

AST · строки 49–49

```
49 Возвращает Parent
```

<a id="sym-1923471"></a>

## llvm::Argument::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 50 · function

```
Function * llvm::Argument::getParent()
```

AST · строки 50–50

```
50 Возвращает Parent
```

<a id="sym-1923472"></a>

## llvm::Argument::getArgNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 56 · prototype

```
unsigned llvm::Argument::getArgNo() const
```

Комментарий исходника

```
\brief Return the index of this formal argument in its containing
function.

For example in "void foo(int a, float b)" a is 0 and b is 1.
```

<a id="sym-1923473"></a>

## llvm::Argument::hasNonNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 61 · prototype

```
bool llvm::Argument::hasNonNullAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the nonnull attribute on it in
its containing function. Also returns true if at least one byte is known
to be dereferenceable and the pointer is in addrspace(0).
```

<a id="sym-1923474"></a>

## llvm::Argument::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 66 · prototype

```
uint64_t llvm::Argument::getDereferenceableBytes() const
```

Комментарий исходника

```
\brief If this argument has the dereferenceable attribute on it in its
containing function, return the number of bytes known to be
dereferenceable. Otherwise, zero is returned.
```

<a id="sym-1923475"></a>

## llvm::Argument::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 71 · prototype

```
uint64_t llvm::Argument::getDereferenceableOrNullBytes() const
```

Комментарий исходника

```
\brief If this argument has the dereferenceable_or_null attribute on
it in its containing function, return the number of bytes known to be
dereferenceable. Otherwise, zero is returned.
```

<a id="sym-1923476"></a>

## llvm::Argument::hasByValAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 75 · prototype

```
bool llvm::Argument::hasByValAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the byval attribute on it in its
containing function.
```

<a id="sym-1923477"></a>

## llvm::Argument::hasByValOrInAllocaAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 80 · prototype

```
bool llvm::Argument::hasByValOrInAllocaAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the byval attribute or inalloca
attribute on it in its containing function.  These attributes both
represent arguments being passed by value.
```

<a id="sym-1923478"></a>

## llvm::Argument::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 83 · prototype

```
unsigned llvm::Argument::getParamAlignment() const
```

Комментарий исходника

```
\brief If this is a byval or inalloca argument, return its alignment.
```

<a id="sym-1923479"></a>

## llvm::Argument::hasNestAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 87 · prototype

```
bool llvm::Argument::hasNestAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the nest attribute on it in its
containing function.
```

<a id="sym-1923480"></a>

## llvm::Argument::hasNoAliasAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 91 · prototype

```
bool llvm::Argument::hasNoAliasAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the noalias attribute on it in its
containing function.
```

<a id="sym-1923481"></a>

## llvm::Argument::hasNoCaptureAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 95 · prototype

```
bool llvm::Argument::hasNoCaptureAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the nocapture attribute on it in
its containing function.
```

<a id="sym-1923482"></a>

## llvm::Argument::hasStructRetAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 99 · prototype

```
bool llvm::Argument::hasStructRetAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the sret attribute on it in its
containing function.
```

<a id="sym-1923483"></a>

## llvm::Argument::hasReturnedAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 103 · prototype

```
bool llvm::Argument::hasReturnedAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the returned attribute on it in
its containing function.
```

<a id="sym-1923484"></a>

## llvm::Argument::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 107 · prototype

```
bool llvm::Argument::onlyReadsMemory() const
```

Комментарий исходника

```
\brief Return true if this argument has the readonly or readnone attribute
on it in its containing function.
```

<a id="sym-1923485"></a>

## llvm::Argument::hasInAllocaAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 111 · prototype

```
bool llvm::Argument::hasInAllocaAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the inalloca attribute on it in
its containing function.
```

<a id="sym-1923486"></a>

## llvm::Argument::hasZExtAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 115 · prototype

```
bool llvm::Argument::hasZExtAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the zext attribute on it in its
containing function.
```

<a id="sym-1923487"></a>

## llvm::Argument::hasSExtAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 119 · prototype

```
bool llvm::Argument::hasSExtAttr() const
```

Комментарий исходника

```
\brief Return true if this argument has the sext attribute on it in its
containing function.
```

<a id="sym-1923488"></a>

## llvm::Argument::addAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 122 · prototype

```
void llvm::Argument::addAttr(AttributeSet AS)
```

Комментарий исходника

```
\brief Add a Attribute to an argument.
```

<a id="sym-1923489"></a>

## llvm::Argument::removeAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 125 · prototype

```
void llvm::Argument::removeAttr(AttributeSet AS)
```

Комментарий исходника

```
\brief Remove a Attribute from an argument.
```

<a id="sym-1923490"></a>

## llvm::Argument::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Argument.h, строка 129 · function

```
bool llvm::Argument::classof(const Value * V)
```

AST · строки 129–131

```
130 Возвращает V->getValueID() == ArgumentVal
```

<a id="sym-1923491"></a>

## llvm::AssemblyAnnotationWriter::~AssemblyAnnotationWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 31 · prototype

```
llvm::AssemblyAnnotationWriter::~AssemblyAnnotationWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923492"></a>

## llvm::AssemblyAnnotationWriter::emitFunctionAnnot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 35 · function

```
void llvm::AssemblyAnnotationWriter::emitFunctionAnnot(const Function *,formatted_raw_ostream &)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1923493"></a>

## llvm::AssemblyAnnotationWriter::emitBasicBlockStartAnnot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 41 · function

```
void llvm::AssemblyAnnotationWriter::emitBasicBlockStartAnnot(const BasicBlock *,formatted_raw_ostream &)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1923494"></a>

## llvm::AssemblyAnnotationWriter::emitBasicBlockEndAnnot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 47 · function

```
void llvm::AssemblyAnnotationWriter::emitBasicBlockEndAnnot(const BasicBlock *,formatted_raw_ostream &)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1923495"></a>

## llvm::AssemblyAnnotationWriter::emitInstructionAnnot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 53 · function

```
void llvm::AssemblyAnnotationWriter::emitInstructionAnnot(const Instruction *,formatted_raw_ostream &)
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-1923496"></a>

## llvm::AssemblyAnnotationWriter::printInfoComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AssemblyAnnotationWriter.h, строка 58 · function

```
void llvm::AssemblyAnnotationWriter::printInfoComment(const Value &,formatted_raw_ostream &)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1923497"></a>

## llvm::Attribute::Attribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 125 · function

```
llvm::Attribute::Attribute(AttributeImpl * A)
```

AST · строки 125–125

```
125 Инициализирует — : pImpl(A)
125 Пустое тело функции.
```

<a id="sym-1923498"></a>

## llvm::Attribute::Attribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 127 · function

```
llvm::Attribute::Attribute()
```

AST · строки 127–127

```
127 Инициализирует — : pImpl(nullptr)
127 Пустое тело функции.
```

<a id="sym-1923499"></a>

## llvm::Attribute::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 134 · prototype

```
Attribute llvm::Attribute::get(LLVMContext & Context,AttrKind Kind,uint64_t Val=0)
```

Комментарий исходника

```
\brief Return a uniquified Attribute object.
```

<a id="sym-1923500"></a>

## llvm::Attribute::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 135 · prototype

```
Attribute llvm::Attribute::get(LLVMContext & Context,StringRef Kind,StringRef Val=StringRef ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1923501"></a>

## llvm::Attribute::getWithAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 140 · prototype

```
Attribute llvm::Attribute::getWithAlignment(LLVMContext & Context,uint64_t Align)
```

Комментарий исходника

```
\brief Return a uniquified Attribute object that has the specific
alignment set.
```

<a id="sym-1923502"></a>

## llvm::Attribute::getWithStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 141 · prototype

```
Attribute llvm::Attribute::getWithStackAlignment(LLVMContext & Context,uint64_t Align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923503"></a>

## llvm::Attribute::getWithDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 142 · prototype

```
Attribute llvm::Attribute::getWithDereferenceableBytes(LLVMContext & Context,uint64_t Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923504"></a>

## llvm::Attribute::getWithDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 144 · prototype

```
Attribute llvm::Attribute::getWithDereferenceableOrNullBytes(LLVMContext & Context,uint64_t Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923505"></a>

## llvm::Attribute::isEnumAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 152 · prototype

```
bool llvm::Attribute::isEnumAttribute() const
```

Комментарий исходника

```
\brief Return true if the attribute is an Attribute::AttrKind type.
```

<a id="sym-1923506"></a>

## llvm::Attribute::isIntAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 155 · prototype

```
bool llvm::Attribute::isIntAttribute() const
```

Комментарий исходника

```
\brief Return true if the attribute is an integer attribute.
```

<a id="sym-1923507"></a>

## llvm::Attribute::isStringAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 159 · prototype

```
bool llvm::Attribute::isStringAttribute() const
```

Комментарий исходника

```
\brief Return true if the attribute is a string (target-dependent)
attribute.
```

<a id="sym-1923508"></a>

## llvm::Attribute::hasAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 162 · prototype

```
bool llvm::Attribute::hasAttribute(AttrKind Val) const
```

Комментарий исходника

```
\brief Return true if the attribute is present.
```

<a id="sym-1923509"></a>

## llvm::Attribute::hasAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 165 · prototype

```
bool llvm::Attribute::hasAttribute(StringRef Val) const
```

Комментарий исходника

```
\brief Return true if the target-dependent attribute is present.
```

<a id="sym-1923510"></a>

## llvm::Attribute::getKindAsEnum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 169 · prototype

```
Attribute::AttrKind llvm::Attribute::getKindAsEnum() const
```

Комментарий исходника

```
\brief Return the attribute's kind as an enum (Attribute::AttrKind). This
requires the attribute to be an enum or alignment attribute.
```

<a id="sym-1923511"></a>

## llvm::Attribute::getValueAsInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 173 · prototype

```
uint64_t llvm::Attribute::getValueAsInt() const
```

Комментарий исходника

```
\brief Return the attribute's value as an integer. This requires that the
attribute be an alignment attribute.
```

<a id="sym-1923512"></a>

## llvm::Attribute::getKindAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 177 · prototype

```
StringRef llvm::Attribute::getKindAsString() const
```

Комментарий исходника

```
\brief Return the attribute's kind as a string. This requires the
attribute to be a string attribute.
```

<a id="sym-1923513"></a>

## llvm::Attribute::getValueAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 181 · prototype

```
StringRef llvm::Attribute::getValueAsString() const
```

Комментарий исходника

```
\brief Return the attribute's value as a string. This requires the
attribute to be a string attribute.
```

<a id="sym-1923514"></a>

## llvm::Attribute::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 185 · prototype

```
unsigned llvm::Attribute::getAlignment() const
```

Комментарий исходника

```
\brief Returns the alignment field of an attribute as a byte alignment
value.
```

<a id="sym-1923515"></a>

## llvm::Attribute::getStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 189 · prototype

```
unsigned llvm::Attribute::getStackAlignment() const
```

Комментарий исходника

```
\brief Returns the stack alignment field of an attribute as a byte
alignment value.
```

<a id="sym-1923516"></a>

## llvm::Attribute::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 193 · prototype

```
uint64_t llvm::Attribute::getDereferenceableBytes() const
```

Комментарий исходника

```
\brief Returns the number of dereferenceable bytes from the
dereferenceable attribute (or zero if unknown).
```

<a id="sym-1923517"></a>

## llvm::Attribute::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 197 · prototype

```
uint64_t llvm::Attribute::getDereferenceableOrNullBytes() const
```

Комментарий исходника

```
\brief Returns the number of dereferenceable_or_null bytes from the
dereferenceable_or_null attribute (or zero if unknown).
```

<a id="sym-1923518"></a>

## llvm::Attribute::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 201 · prototype

```
std::string llvm::Attribute::getAsString(bool InAttrGrp=false) const
```

Комментарий исходника

```
\brief The Attribute is converted to a string of equivalent mnemonic. This
is, presumably, for writing out the mnemonics for the assembly writer.
```

<a id="sym-1923519"></a>

## llvm::Attribute::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 204 · function

```
bool llvm::Attribute::operator ==(Attribute A) const
```

Результат определяет оператор == для левого операнда pImpl и правого операнда A.pImpl.

AST · строки 204–204

```
204 Возвращает pImpl == A.pImpl
```

<a id="sym-1923520"></a>

## llvm::Attribute::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 205 · function

```
bool llvm::Attribute::operator !=(Attribute A) const
```

Результат определяет оператор != для левого операнда pImpl и правого операнда A.pImpl.

AST · строки 205–205

```
205 Возвращает pImpl != A.pImpl
```

<a id="sym-1923521"></a>

## llvm::Attribute::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 208 · prototype

```
bool llvm::Attribute::operator <(Attribute A) const
```

Комментарий исходника

```
\brief Less-than operator. Useful for sorting the attributes list.
```

<a id="sym-1923522"></a>

## llvm::Attribute::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 210 · function

```
void llvm::Attribute::Profile(FoldingSetNodeID & ID) const
```

Передаёт управление ID.AddPointer с аргументами pImpl. Сам вызов записан как отдельная инструкция.

AST · строки 210–212

```
211 Вызывает ID.AddPointer(pImpl)
```

<a id="sym-1923523"></a>

## llvm::AttributeSet::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 239 · prototype

```
AttributeSetNode * llvm::AttributeSet::getAttributes(unsigned Index) const
```

Комментарий исходника

```
\brief The attributes for the specified index are returned.
```

<a id="sym-1923524"></a>

## llvm::AttributeSet::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 242 · prototype

```
AttributeSet llvm::AttributeSet::get(LLVMContext & C,ArrayRef<std::pair<unsigned,Attribute>> Attrs)
```

Комментарий исходника

```
\brief Create an AttributeSet with the specified parameters in it.
```

<a id="sym-1923525"></a>

## llvm::AttributeSet::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 244 · prototype

```
AttributeSet llvm::AttributeSet::get(LLVMContext & C,ArrayRef<std::pair<unsigned,AttributeSetNode * >> Attrs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923526"></a>

## llvm::AttributeSet::getImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 248 · prototype

```
AttributeSet llvm::AttributeSet::getImpl(LLVMContext & C,ArrayRef<std::pair<unsigned,AttributeSetNode * >> Attrs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923527"></a>

## llvm::AttributeSet::AttributeSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 253 · function

```
llvm::AttributeSet::AttributeSet(AttributeSetImpl * LI)
```

AST · строки 253–253

```
253 Инициализирует — : pImpl(LI)
253 Пустое тело функции.
```

<a id="sym-1923528"></a>

## llvm::AttributeSet::AttributeSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 255 · function

```
llvm::AttributeSet::AttributeSet()
```

AST · строки 255–255

```
255 Инициализирует — : pImpl(nullptr)
255 Пустое тело функции.
```

<a id="sym-1923529"></a>

## llvm::AttributeSet::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 262 · prototype

```
AttributeSet llvm::AttributeSet::get(LLVMContext & C,ArrayRef<AttributeSet> Attrs)
```

Комментарий исходника

```
\brief Return an AttributeSet with the specified parameters in it.
```

<a id="sym-1923530"></a>

## llvm::AttributeSet::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 263 · prototype

```
AttributeSet llvm::AttributeSet::get(LLVMContext & C,unsigned Index,ArrayRef<Attribute::AttrKind> Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923531"></a>

## llvm::AttributeSet::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 265 · prototype

```
AttributeSet llvm::AttributeSet::get(LLVMContext & C,unsigned Index,const AttrBuilder & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923532"></a>

## llvm::AttributeSet::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 269 · prototype

```
AttributeSet llvm::AttributeSet::addAttribute(LLVMContext & C,unsigned Index,Attribute::AttrKind Attr) const
```

Комментарий исходника

```
\brief Add an attribute to the attribute set at the given index. Because
attribute sets are immutable, this returns a new set.
```

<a id="sym-1923533"></a>

## llvm::AttributeSet::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 274 · prototype

```
AttributeSet llvm::AttributeSet::addAttribute(LLVMContext & C,unsigned Index,StringRef Kind) const
```

Комментарий исходника

```
\brief Add an attribute to the attribute set at the given index. Because
attribute sets are immutable, this returns a new set.
```

<a id="sym-1923534"></a>

## llvm::AttributeSet::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 276 · prototype

```
AttributeSet llvm::AttributeSet::addAttribute(LLVMContext & C,unsigned Index,StringRef Kind,StringRef Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923535"></a>

## llvm::AttributeSet::addAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 281 · prototype

```
AttributeSet llvm::AttributeSet::addAttributes(LLVMContext & C,unsigned Index,AttributeSet Attrs) const
```

Комментарий исходника

```
\brief Add attributes to the attribute set at the given index. Because
attribute sets are immutable, this returns a new set.
```

<a id="sym-1923536"></a>

## llvm::AttributeSet::removeAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 287 · prototype

```
AttributeSet llvm::AttributeSet::removeAttribute(LLVMContext & C,unsigned Index,Attribute::AttrKind Attr) const
```

Комментарий исходника

```
\brief Remove the specified attribute at the specified index from this
attribute list. Because attribute lists are immutable, this returns the
new list.
```

<a id="sym-1923537"></a>

## llvm::AttributeSet::removeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 293 · prototype

```
AttributeSet llvm::AttributeSet::removeAttributes(LLVMContext & C,unsigned Index,AttributeSet Attrs) const
```

Комментарий исходника

```
\brief Remove the specified attributes at the specified index from this
attribute list. Because attribute lists are immutable, this returns the
new list.
```

<a id="sym-1923538"></a>

## llvm::AttributeSet::removeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 299 · prototype

```
AttributeSet llvm::AttributeSet::removeAttributes(LLVMContext & C,unsigned Index,const AttrBuilder & Attrs) const
```

Комментарий исходника

```
\brief Remove the specified attributes at the specified index from this
attribute list. Because attribute lists are immutable, this returns the
new list.
```

<a id="sym-1923539"></a>

## llvm::AttributeSet::addDereferenceableAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 304 · prototype

```
AttributeSet llvm::AttributeSet::addDereferenceableAttr(LLVMContext & C,unsigned Index,uint64_t Bytes) const
```

Комментарий исходника

```
\brief Add the dereferenceable attribute to the attribute set at the given
index. Because attribute sets are immutable, this returns a new set.
```

<a id="sym-1923540"></a>

## llvm::AttributeSet::addDereferenceableOrNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 310 · prototype

```
AttributeSet llvm::AttributeSet::addDereferenceableOrNullAttr(LLVMContext & C,unsigned Index,uint64_t Bytes) const
```

Комментарий исходника

```
\brief Add the dereferenceable_or_null attribute to the attribute set at
the given index. Because attribute sets are immutable, this returns a new
set.
```

<a id="sym-1923541"></a>

## llvm::AttributeSet::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 318 · prototype

```
LLVMContext & llvm::AttributeSet::getContext() const
```

Комментарий исходника

```
\brief Retrieve the LLVM context.
```

<a id="sym-1923542"></a>

## llvm::AttributeSet::getParamAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 321 · prototype

```
AttributeSet llvm::AttributeSet::getParamAttributes(unsigned Index) const
```

Комментарий исходника

```
\brief The attributes for the specified index are returned.
```

<a id="sym-1923543"></a>

## llvm::AttributeSet::getRetAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 324 · prototype

```
AttributeSet llvm::AttributeSet::getRetAttributes() const
```

Комментарий исходника

```
\brief The attributes for the ret value are returned.
```

<a id="sym-1923544"></a>

## llvm::AttributeSet::getFnAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 327 · prototype

```
AttributeSet llvm::AttributeSet::getFnAttributes() const
```

Комментарий исходника

```
\brief The function attributes are returned.
```

<a id="sym-1923545"></a>

## llvm::AttributeSet::hasAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 330 · prototype

```
bool llvm::AttributeSet::hasAttribute(unsigned Index,Attribute::AttrKind Kind) const
```

Комментарий исходника

```
\brief Return true if the attribute exists at the given index.
```

<a id="sym-1923546"></a>

## llvm::AttributeSet::hasAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 333 · prototype

```
bool llvm::AttributeSet::hasAttribute(unsigned Index,StringRef Kind) const
```

Комментарий исходника

```
\brief Return true if the attribute exists at the given index.
```

<a id="sym-1923547"></a>

## llvm::AttributeSet::hasAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 336 · prototype

```
bool llvm::AttributeSet::hasAttributes(unsigned Index) const
```

Комментарий исходника

```
\brief Return true if attribute exists at the given index.
```

<a id="sym-1923548"></a>

## llvm::AttributeSet::hasAttrSomewhere

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 340 · prototype

```
bool llvm::AttributeSet::hasAttrSomewhere(Attribute::AttrKind Attr) const
```

Комментарий исходника

```
\brief Return true if the specified attribute is set for at least one
parameter or for the return value.
```

<a id="sym-1923549"></a>

## llvm::AttributeSet::getAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 343 · prototype

```
Attribute llvm::AttributeSet::getAttribute(unsigned Index,Attribute::AttrKind Kind) const
```

Комментарий исходника

```
\brief Return the attribute object that exists at the given index.
```

<a id="sym-1923550"></a>

## llvm::AttributeSet::getAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 346 · prototype

```
Attribute llvm::AttributeSet::getAttribute(unsigned Index,StringRef Kind) const
```

Комментарий исходника

```
\brief Return the attribute object that exists at the given index.
```

<a id="sym-1923551"></a>

## llvm::AttributeSet::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 349 · prototype

```
unsigned llvm::AttributeSet::getParamAlignment(unsigned Index) const
```

Комментарий исходника

```
\brief Return the alignment for the specified function parameter.
```

<a id="sym-1923552"></a>

## llvm::AttributeSet::getStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 352 · prototype

```
unsigned llvm::AttributeSet::getStackAlignment(unsigned Index) const
```

Комментарий исходника

```
\brief Get the stack alignment.
```

<a id="sym-1923553"></a>

## llvm::AttributeSet::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 355 · prototype

```
uint64_t llvm::AttributeSet::getDereferenceableBytes(unsigned Index) const
```

Комментарий исходника

```
\brief Get the number of dereferenceable bytes (or zero if unknown).
```

<a id="sym-1923554"></a>

## llvm::AttributeSet::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 359 · prototype

```
uint64_t llvm::AttributeSet::getDereferenceableOrNullBytes(unsigned Index) const
```

Комментарий исходника

```
\brief Get the number of dereferenceable_or_null bytes (or zero if
unknown).
```

<a id="sym-1923555"></a>

## llvm::AttributeSet::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 362 · prototype

```
std::string llvm::AttributeSet::getAsString(unsigned Index,bool InAttrGrp=false) const
```

Комментарий исходника

```
\brief Return the attributes at the index as a string.
```

<a id="sym-1923556"></a>

## llvm::AttributeSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 366 · prototype

```
iterator llvm::AttributeSet::begin(unsigned Slot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923557"></a>

## llvm::AttributeSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 367 · prototype

```
iterator llvm::AttributeSet::end(unsigned Slot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923558"></a>

## llvm::AttributeSet::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 370 · function

```
bool llvm::AttributeSet::operator ==(const AttributeSet & RHS) const
```

Результат определяет оператор == для левого операнда pImpl и правого операнда RHS.pImpl.

AST · строки 370–372

```
371 Возвращает pImpl == RHS.pImpl
```

<a id="sym-1923559"></a>

## llvm::AttributeSet::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 373 · function

```
bool llvm::AttributeSet::operator !=(const AttributeSet & RHS) const
```

Результат определяет оператор != для левого операнда pImpl и правого операнда RHS.pImpl.

AST · строки 373–375

```
374 Возвращает pImpl != RHS.pImpl
```

<a id="sym-1923560"></a>

## llvm::AttributeSet::Raw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 382 · prototype

```
uint64_t llvm::AttributeSet::Raw(unsigned Index) const
```

Комментарий исходника

```
FIXME: Remove this.
```

<a id="sym-1923561"></a>

## llvm::AttributeSet::getRawPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 385 · function

```
void * llvm::AttributeSet::getRawPointer() const
```

AST · строки 385–387

```
386 Возвращает pImpl
```

<a id="sym-1923562"></a>

## llvm::AttributeSet::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 390 · function

```
bool llvm::AttributeSet::isEmpty() const
```

AST · строки 390–392

```
391 Возвращает getNumSlots() == 0
```

<a id="sym-1923563"></a>

## llvm::AttributeSet::getNumSlots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 397 · prototype

```
unsigned llvm::AttributeSet::getNumSlots() const
```

Комментарий исходника

```
\brief Return the number of slots used in this attribute list.  This is
the number of arguments that have an attribute set on them (including the
function itself).
```

<a id="sym-1923564"></a>

## llvm::AttributeSet::getSlotIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 400 · prototype

```
unsigned llvm::AttributeSet::getSlotIndex(unsigned Slot) const
```

Комментарий исходника

```
\brief Return the index for the given slot.
```

<a id="sym-1923565"></a>

## llvm::AttributeSet::getSlotAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 403 · prototype

```
AttributeSet llvm::AttributeSet::getSlotAttributes(unsigned Slot) const
```

Комментарий исходника

```
\brief Return the attributes at the given slot.
```

<a id="sym-1923566"></a>

## llvm::AttributeSet::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 405 · prototype

```
void llvm::AttributeSet::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923567"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 412 · function

```
AttributeSet llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 412–416

```
413 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-1);
414 Обновляет Val операцией <<= с PointerLikeTypeTraits<void*>::NumLowBitsAvailable
415 Возвращает AttributeSet(reinterpret_cast<AttributeSetImpl*>(Val))
```

<a id="sym-1923568"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 417 · function

```
AttributeSet llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 417–421

```
418 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-2);
419 Обновляет Val операцией <<= с PointerLikeTypeTraits<void*>::NumLowBitsAvailable
420 Возвращает AttributeSet(reinterpret_cast<AttributeSetImpl*>(Val))
```

<a id="sym-1923569"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 422 · function

```
unsigned llvm::DenseMapInfo::getHashValue(AttributeSet AS)
```

AST с фрагментами · строки 422–425

```
423 Возвращает (unsigned((uintptr_t)AS.pImpl) >> 4) ^ (unsigned((uintptr_t)AS.pImpl) >> 9)
```

<a id="sym-1923570"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 426 · function

```
bool llvm::DenseMapInfo::isEqual(AttributeSet LHS,AttributeSet RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 426–426

```
426 Возвращает LHS == RHS
```

<a id="sym-1923571"></a>

## llvm::AttrBuilder::AttrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 443 · function

```
llvm::AttrBuilder::AttrBuilder()
```

AST · строки 443–445

```
444 Инициализирует — : Attrs(0), Alignment(0), StackAlignment(0), DerefBytes(0), DerefOrNullBytes(0)
445 Пустое тело функции.
```

<a id="sym-1923572"></a>

## llvm::AttrBuilder::AttrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 446 · function

```
llvm::AttrBuilder::AttrBuilder(uint64_t Val)
```

AST · строки 446–450

```
447 Инициализирует — : Attrs(0), Alignment(0), StackAlignment(0), DerefBytes(0), DerefOrNullBytes(0)
449 Вызывает addRawValue(Val)
```

<a id="sym-1923573"></a>

## llvm::AttrBuilder::AttrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 451 · function

```
llvm::AttrBuilder::AttrBuilder(const Attribute & A)
```

AST · строки 451–455

```
452 Инициализирует — : Attrs(0), Alignment(0), StackAlignment(0), DerefBytes(0), DerefOrNullBytes(0)
454 Вызывает addAttribute(A)
```

<a id="sym-1923574"></a>

## llvm::AttrBuilder::AttrBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 456 · prototype

```
llvm::AttrBuilder::AttrBuilder(AttributeSet AS,unsigned Idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923575"></a>

## llvm::AttrBuilder::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 458 · prototype

```
void llvm::AttrBuilder::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923576"></a>

## llvm::AttrBuilder::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 461 · prototype

```
AttrBuilder & llvm::AttrBuilder::addAttribute(Attribute::AttrKind Val)
```

Комментарий исходника

```
\brief Add an attribute to the builder.
```

<a id="sym-1923577"></a>

## llvm::AttrBuilder::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 464 · prototype

```
AttrBuilder & llvm::AttrBuilder::addAttribute(Attribute A)
```

Комментарий исходника

```
\brief Add the Attribute object to the builder.
```

<a id="sym-1923578"></a>

## llvm::AttrBuilder::addAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 467 · prototype

```
AttrBuilder & llvm::AttrBuilder::addAttribute(StringRef A,StringRef V=StringRef ())
```

Комментарий исходника

```
\brief Add the target-dependent attribute to the builder.
```

<a id="sym-1923579"></a>

## llvm::AttrBuilder::removeAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 470 · prototype

```
AttrBuilder & llvm::AttrBuilder::removeAttribute(Attribute::AttrKind Val)
```

Комментарий исходника

```
\brief Remove an attribute from the builder.
```

<a id="sym-1923580"></a>

## llvm::AttrBuilder::removeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 473 · prototype

```
AttrBuilder & llvm::AttrBuilder::removeAttributes(AttributeSet A,uint64_t Index)
```

Комментарий исходника

```
\brief Remove the attributes from the builder.
```

<a id="sym-1923581"></a>

## llvm::AttrBuilder::removeAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 476 · prototype

```
AttrBuilder & llvm::AttrBuilder::removeAttribute(StringRef A)
```

Комментарий исходника

```
\brief Remove the target-dependent attribute to the builder.
```

<a id="sym-1923582"></a>

## llvm::AttrBuilder::merge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 479 · prototype

```
AttrBuilder & llvm::AttrBuilder::merge(const AttrBuilder & B)
```

Комментарий исходника

```
\brief Add the attributes from the builder.
```

<a id="sym-1923583"></a>

## llvm::AttrBuilder::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 482 · prototype

```
AttrBuilder & llvm::AttrBuilder::remove(const AttrBuilder & B)
```

Комментарий исходника

```
\brief Remove the attributes from the builder.
```

<a id="sym-1923584"></a>

## llvm::AttrBuilder::overlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 486 · prototype

```
bool llvm::AttrBuilder::overlaps(const AttrBuilder & B) const
```

Комментарий исходника

```
\brief Return true if the builder has any attribute that's in the
specified builder.
```

<a id="sym-1923585"></a>

## llvm::AttrBuilder::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 489 · function

```
bool llvm::AttrBuilder::contains(Attribute::AttrKind A) const
```

AST · строки 489–492

```
490 Вызывает assert((unsigned)A < Attribute::EndAttrKinds && "Attribute out of range!")
491 Возвращает Attrs[A]
```

<a id="sym-1923586"></a>

## llvm::AttrBuilder::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 496 · prototype

```
bool llvm::AttrBuilder::contains(StringRef A) const
```

Комментарий исходника

```
\brief Return true if the builder has the specified target-dependent
attribute.
```

<a id="sym-1923587"></a>

## llvm::AttrBuilder::hasAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 499 · prototype

```
bool llvm::AttrBuilder::hasAttributes() const
```

Комментарий исходника

```
\brief Return true if the builder has IR-level attributes.
```

<a id="sym-1923588"></a>

## llvm::AttrBuilder::hasAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 503 · prototype

```
bool llvm::AttrBuilder::hasAttributes(AttributeSet A,uint64_t Index) const
```

Комментарий исходника

```
\brief Return true if the builder has any attribute that's in the
specified attribute.
```

<a id="sym-1923589"></a>

## llvm::AttrBuilder::hasAlignmentAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 506 · prototype

```
bool llvm::AttrBuilder::hasAlignmentAttr() const
```

Комментарий исходника

```
\brief Return true if the builder has an alignment attribute.
```

<a id="sym-1923590"></a>

## llvm::AttrBuilder::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 509 · function

```
uint64_t llvm::AttrBuilder::getAlignment() const
```

AST · строки 509–509

```
509 Возвращает Alignment
```

<a id="sym-1923591"></a>

## llvm::AttrBuilder::getStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 512 · function

```
uint64_t llvm::AttrBuilder::getStackAlignment() const
```

AST · строки 512–512

```
512 Возвращает StackAlignment
```

<a id="sym-1923592"></a>

## llvm::AttrBuilder::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 516 · function

```
uint64_t llvm::AttrBuilder::getDereferenceableBytes() const
```

AST · строки 516–516

```
516 Возвращает DerefBytes
```

<a id="sym-1923593"></a>

## llvm::AttrBuilder::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 520 · function

```
uint64_t llvm::AttrBuilder::getDereferenceableOrNullBytes() const
```

AST · строки 520–520

```
520 Возвращает DerefOrNullBytes
```

<a id="sym-1923594"></a>

## llvm::AttrBuilder::addAlignmentAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 524 · prototype

```
AttrBuilder & llvm::AttrBuilder::addAlignmentAttr(unsigned Align)
```

Комментарий исходника

```
\brief This turns an int alignment (which must be a power of 2) into the
form used internally in Attribute.
```

<a id="sym-1923595"></a>

## llvm::AttrBuilder::addStackAlignmentAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 528 · prototype

```
AttrBuilder & llvm::AttrBuilder::addStackAlignmentAttr(unsigned Align)
```

Комментарий исходника

```
\brief This turns an int stack alignment (which must be a power of 2) into
the form used internally in Attribute.
```

<a id="sym-1923596"></a>

## llvm::AttrBuilder::addDereferenceableAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 532 · prototype

```
AttrBuilder & llvm::AttrBuilder::addDereferenceableAttr(uint64_t Bytes)
```

Комментарий исходника

```
\brief This turns the number of dereferenceable bytes into the form used
internally in Attribute.
```

<a id="sym-1923597"></a>

## llvm::AttrBuilder::addDereferenceableOrNullAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 536 · prototype

```
AttrBuilder & llvm::AttrBuilder::addDereferenceableOrNullAttr(uint64_t Bytes)
```

Комментарий исходника

```
\brief This turns the number of dereferenceable_or_null bytes into the
form used internally in Attribute.
```

<a id="sym-1923598"></a>

## llvm::AttrBuilder::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 540 · function

```
bool llvm::AttrBuilder::empty() const
```

Возвращает результат Attrs.none без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает Attrs.none()
```

<a id="sym-1923599"></a>

## llvm::AttrBuilder::td_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 549 · function

```
td_iterator llvm::AttrBuilder::td_begin()
```

Возвращает результат TargetDepAttrs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает TargetDepAttrs.begin()
```

<a id="sym-1923600"></a>

## llvm::AttrBuilder::td_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 550 · function

```
td_iterator llvm::AttrBuilder::td_end()
```

Возвращает результат TargetDepAttrs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает TargetDepAttrs.end()
```

<a id="sym-1923601"></a>

## llvm::AttrBuilder::td_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 552 · function

```
td_const_iterator llvm::AttrBuilder::td_begin() const
```

Возвращает результат TargetDepAttrs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает TargetDepAttrs.begin()
```

<a id="sym-1923602"></a>

## llvm::AttrBuilder::td_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 553 · function

```
td_const_iterator llvm::AttrBuilder::td_end() const
```

Возвращает результат TargetDepAttrs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–553

```
553 Возвращает TargetDepAttrs.end()
```

<a id="sym-1923603"></a>

## llvm::AttrBuilder::td_attrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 555 · function

```
td_range llvm::AttrBuilder::td_attrs()
```

AST · строки 555–555

```
555 Возвращает td_range(td_begin(), td_end())
```

<a id="sym-1923604"></a>

## llvm::AttrBuilder::td_attrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 556 · function

```
td_const_range llvm::AttrBuilder::td_attrs() const
```

AST · строки 556–558

```
557 Возвращает td_const_range(td_begin(), td_end())
```

<a id="sym-1923605"></a>

## llvm::AttrBuilder::td_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 560 · function

```
bool llvm::AttrBuilder::td_empty() const
```

Возвращает результат TargetDepAttrs.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает TargetDepAttrs.empty()
```

<a id="sym-1923606"></a>

## llvm::AttrBuilder::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 562 · prototype

```
bool llvm::AttrBuilder::operator ==(const AttrBuilder & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923607"></a>

## llvm::AttrBuilder::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 563 · function

```
bool llvm::AttrBuilder::operator !=(const AttrBuilder & B)
```

AST · строки 563–565

```
564 Возвращает !(*this == B)
```

<a id="sym-1923608"></a>

## llvm::AttrBuilder::addRawValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 570 · prototype

```
AttrBuilder & llvm::AttrBuilder::addRawValue(uint64_t Val)
```

Комментарий исходника

```
\brief Add the raw value to the internal representation.
```

<a id="sym-1923609"></a>

## llvm::AttributeFuncs::typeIncompatible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Attributes.h, строка 576 · prototype

```
AttrBuilder llvm::AttributeFuncs::typeIncompatible(const Type * Ty)
```

Комментарий исходника

```
\brief Which attributes cannot be applied to a type.
```

<a id="sym-1923610"></a>

## llvm::UpgradeIntrinsicFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 33 · prototype

```
bool llvm::UpgradeIntrinsicFunction(Function * F,Function * & NewFn)
```

Комментарий исходника

```
This is a more granular function that simply checks an intrinsic function
for upgrading, and returns true if it requires upgrading. It may return
null in NewFn if the all calls to the original intrinsic function
should be transformed to non-function-call instructions.
```

<a id="sym-1923611"></a>

## llvm::UpgradeIntrinsicCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 37 · prototype

```
void llvm::UpgradeIntrinsicCall(CallInst * CI,Function * NewFn)
```

Комментарий исходника

```
This is the complement to the above, replacing a specific call to an
intrinsic function with a call to the specified new function.
```

<a id="sym-1923612"></a>

## llvm::UpgradeCallsToIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 43 · prototype

```
void llvm::UpgradeCallsToIntrinsic(Function * F)
```

Комментарий исходника

```
This is an auto-upgrade hook for any old intrinsic function syntaxes
which need to have both the function updated as well as all calls updated
to the new function. This should only be run in a post-processing fashion
so that it can update all calls to the old function.
```

<a id="sym-1923613"></a>

## llvm::UpgradeGlobalVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 47 · prototype

```
bool llvm::UpgradeGlobalVariable(GlobalVariable * GV)
```

Комментарий исходника

```
This checks for global variables which should be upgraded. It returns true
if it requires upgrading.
```

<a id="sym-1923614"></a>

## llvm::UpgradeInstWithTBAATag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 51 · prototype

```
void llvm::UpgradeInstWithTBAATag(Instruction * I)
```

Комментарий исходника

```
If the TBAA tag for the given instruction uses the scalar TBAA format,
we upgrade it to the struct-path aware TBAA format.
```

<a id="sym-1923615"></a>

## llvm::UpgradeBitCastInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 55 · prototype

```
Instruction * llvm::UpgradeBitCastInst(unsigned Opc,Value * V,Type * DestTy,Instruction * & Temp)
```

Комментарий исходника

```
This is an auto-upgrade for bitcast between pointers with different
address spaces: the instruction is replaced by a pair ptrtoint+inttoptr.
```

<a id="sym-1923616"></a>

## llvm::UpgradeBitCastExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 61 · prototype

```
Value * llvm::UpgradeBitCastExpr(unsigned Opc,Constant * C,Type * DestTy)
```

Комментарий исходника

```
This is an auto-upgrade for bitcast constant expression between pointers
with different address spaces: the instruction is replaced by a pair
ptrtoint+inttoptr.
```

<a id="sym-1923617"></a>

## llvm::UpgradeDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 65 · prototype

```
bool llvm::UpgradeDebugInfo(Module & M)
```

Комментарий исходника

```
Check the debug info version number, if it is out-dated, drop the debug
info. Return true if module is modified.
```

<a id="sym-1923618"></a>

## llvm::UpgradeMDStringConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/AutoUpgrade.h, строка 68 · prototype

```
void llvm::UpgradeMDStringConstant(std::string & String)
```

Комментарий исходника

```
Upgrade a metadata string constant in place.
```

<a id="sym-1923619"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 37 · prototype

```
BasicBlock * llvm::ilist_traits::createSentinel() const
```

[Разбор связанной реализации](symbols-1924.md#sym-1923690)

<a id="sym-1923620"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 38 · function

```
void llvm::ilist_traits::destroySentinel(BasicBlock *)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1923621"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 40 · function

```
BasicBlock * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает createSentinel()
```

<a id="sym-1923622"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 41 · function

```
BasicBlock * llvm::ilist_traits::ensureHead(BasicBlock *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает createSentinel()
```

<a id="sym-1923623"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 42 · function

```
void llvm::ilist_traits::noteHead(BasicBlock *,BasicBlock *)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1923624"></a>

## llvm::ilist_traits::getSymTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 44 · prototype

```
ValueSymbolTable * llvm::ilist_traits::getSymTab(Function * ItemParent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1926.md#sym-1925344) · [вариант 2](symbols-1926.md#sym-1925345)

<a id="sym-1923625"></a>

## llvm::BasicBlock::setParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 74 · prototype

```
void llvm::BasicBlock::setParent(Function * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923626"></a>

## llvm::BasicBlock::BasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 77 · prototype

```
llvm::BasicBlock::BasicBlock(const BasicBlock &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923627"></a>

## llvm::BasicBlock::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 78 · prototype

```
void llvm::BasicBlock::operator =(const BasicBlock &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923628"></a>

## llvm::BasicBlock::BasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 85 · prototype

```
llvm::BasicBlock::BasicBlock(LLVMContext & C,const Twine & Name="",Function * Parent=nullptr,BasicBlock * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Constructor.

If the function parameter is specified, the basic block is automatically
inserted at either the end of the function (if InsertBefore is null), or
before the specified basic block.
```

<a id="sym-1923629"></a>

## llvm::BasicBlock::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 90 · prototype

```
LLVMContext & llvm::BasicBlock::getContext() const
```

Комментарий исходника

```
\brief Get the context in which this basic block lives.
```

<a id="sym-1923630"></a>

## llvm::BasicBlock::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 103 · function

```
BasicBlock * llvm::BasicBlock::Create(LLVMContext & Context,const Twine & Name="",Function * Parent=nullptr,BasicBlock * InsertBefore=nullptr)
```

AST · строки 103–107

```
106 Возвращает new BasicBlock(Context, Name, Parent, InsertBefore)
```

<a id="sym-1923631"></a>

## llvm::BasicBlock::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 111 · function

```
const Function * llvm::BasicBlock::getParent() const
```

AST · строки 111–111

```
111 Возвращает Parent
```

<a id="sym-1923632"></a>

## llvm::BasicBlock::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 112 · function

```
Function * llvm::BasicBlock::getParent()
```

AST · строки 112–112

```
112 Возвращает Parent
```

<a id="sym-1923633"></a>

## llvm::BasicBlock::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 118 · prototype

```
const Module * llvm::BasicBlock::getModule() const
```

Комментарий исходника

```
\brief Return the module owning the function this basic block belongs to,
or nullptr it the function does not have a module.

Note: this is undefined behavior if the block does not have a parent.
```

<a id="sym-1923634"></a>

## llvm::BasicBlock::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 119 · prototype

```
Module * llvm::BasicBlock::getModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923635"></a>

## llvm::BasicBlock::getTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 123 · prototype

```
TerminatorInst * llvm::BasicBlock::getTerminator()
```

Комментарий исходника

```
\brief Returns the terminator instruction if the block is well formed or
null if the block is not well formed.
```

<a id="sym-1923636"></a>

## llvm::BasicBlock::getTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 124 · prototype

```
const TerminatorInst * llvm::BasicBlock::getTerminator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923637"></a>

## llvm::BasicBlock::getTerminatingMustTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 129 · prototype

```
CallInst * llvm::BasicBlock::getTerminatingMustTailCall()
```

Комментарий исходника

```
\brief Returns the call instruction marked 'musttail' prior to the
terminating return instruction of this basic block, if such a call is
present.  Otherwise, returns null.
```

<a id="sym-1923638"></a>

## llvm::BasicBlock::getTerminatingMustTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 130 · function

```
const CallInst * llvm::BasicBlock::getTerminatingMustTailCall() const
```

AST · строки 130–132

```
131 Возвращает const_cast<BasicBlock *>(this)->getTerminatingMustTailCall()
```

<a id="sym-1923639"></a>

## llvm::BasicBlock::getFirstNonPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 140 · prototype

```
Instruction * llvm::BasicBlock::getFirstNonPHI()
```

Комментарий исходника

```
\brief Returns a pointer to the first instruction in this block that is
not a PHINode instruction.

When adding instructions to the beginning of the basic block, they should
be added before the returned value, not before the first instruction,
which might be PHI. Returns 0 is there's no non-PHI instruction.
```

<a id="sym-1923640"></a>

## llvm::BasicBlock::getFirstNonPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 141 · function

```
const Instruction * llvm::BasicBlock::getFirstNonPHI() const
```

AST · строки 141–143

```
142 Возвращает const_cast<BasicBlock*>(this)->getFirstNonPHI()
```

<a id="sym-1923641"></a>

## llvm::BasicBlock::getFirstNonPHIOrDbg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 147 · prototype

```
Instruction * llvm::BasicBlock::getFirstNonPHIOrDbg()
```

Комментарий исходника

```
\brief Returns a pointer to the first instruction in this block that is not
a PHINode or a debug intrinsic.
```

<a id="sym-1923642"></a>

## llvm::BasicBlock::getFirstNonPHIOrDbg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 148 · function

```
const Instruction * llvm::BasicBlock::getFirstNonPHIOrDbg() const
```

AST · строки 148–150

```
149 Возвращает const_cast<BasicBlock*>(this)->getFirstNonPHIOrDbg()
```

<a id="sym-1923643"></a>

## llvm::BasicBlock::getFirstNonPHIOrDbgOrLifetime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 154 · prototype

```
Instruction * llvm::BasicBlock::getFirstNonPHIOrDbgOrLifetime()
```

Комментарий исходника

```
\brief Returns a pointer to the first instruction in this block that is not
a PHINode, a debug intrinsic, or a lifetime intrinsic.
```

<a id="sym-1923644"></a>

## llvm::BasicBlock::getFirstNonPHIOrDbgOrLifetime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 155 · function

```
const Instruction * llvm::BasicBlock::getFirstNonPHIOrDbgOrLifetime() const
```

AST · строки 155–157

```
156 Возвращает const_cast<BasicBlock*>(this)->getFirstNonPHIOrDbgOrLifetime()
```

<a id="sym-1923645"></a>

## llvm::BasicBlock::getFirstInsertionPt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 163 · prototype

```
iterator llvm::BasicBlock::getFirstInsertionPt()
```

Комментарий исходника

```
\brief Returns an iterator to the first instruction in this block that is
suitable for inserting a non-PHI instruction.

In particular, it skips all PHIs and LandingPad instructions.
```

<a id="sym-1923646"></a>

## llvm::BasicBlock::getFirstInsertionPt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 164 · function

```
const_iterator llvm::BasicBlock::getFirstInsertionPt() const
```

AST · строки 164–166

```
165 Возвращает const_cast<BasicBlock*>(this)->getFirstInsertionPt()
```

<a id="sym-1923647"></a>

## llvm::BasicBlock::removeFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 169 · prototype

```
void llvm::BasicBlock::removeFromParent()
```

Комментарий исходника

```
\brief Unlink 'this' from the containing function, but do not delete it.
```

<a id="sym-1923648"></a>

## llvm::BasicBlock::eraseFromParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 174 · prototype

```
iplist<BasicBlock>::iterator llvm::BasicBlock::eraseFromParent()
```

Комментарий исходника

```
\brief Unlink 'this' from the containing function and delete it.

\returns an iterator pointing to the element after the erased one.
```

<a id="sym-1923649"></a>

## llvm::BasicBlock::moveBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 178 · prototype

```
void llvm::BasicBlock::moveBefore(BasicBlock * MovePos)
```

Комментарий исходника

```
\brief Unlink this basic block from its current function and insert it
into the function that \p MovePos lives in, right before \p MovePos.
```

<a id="sym-1923650"></a>

## llvm::BasicBlock::moveAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 182 · prototype

```
void llvm::BasicBlock::moveAfter(BasicBlock * MovePos)
```

Комментарий исходника

```
\brief Unlink this basic block from its current function and insert it
right after \p MovePos in the function \p MovePos lives in.
```

<a id="sym-1923651"></a>

## llvm::BasicBlock::insertInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 190 · prototype

```
void llvm::BasicBlock::insertInto(Function * Parent,BasicBlock * InsertBefore=nullptr)
```

Комментарий исходника

```
\brief Insert unlinked basic block into a function.

Inserts an unlinked basic block into \c Parent.  If \c InsertBefore is
provided, inserts before that basic block, otherwise inserts at the end.

\pre \a getParent() is \c nullptr.
```

<a id="sym-1923652"></a>

## llvm::BasicBlock::getSinglePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 194 · prototype

```
BasicBlock * llvm::BasicBlock::getSinglePredecessor()
```

Комментарий исходника

```
\brief Return the predecessor of this block if it has a single predecessor
block. Otherwise return a null pointer.
```

<a id="sym-1923653"></a>

## llvm::BasicBlock::getSinglePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 195 · function

```
const BasicBlock * llvm::BasicBlock::getSinglePredecessor() const
```

AST · строки 195–197

```
196 Возвращает const_cast<BasicBlock*>(this)->getSinglePredecessor()
```

<a id="sym-1923654"></a>

## llvm::BasicBlock::getUniquePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 205 · prototype

```
BasicBlock * llvm::BasicBlock::getUniquePredecessor()
```

Комментарий исходника

```
\brief Return the predecessor of this block if it has a unique predecessor
block. Otherwise return a null pointer.

Note that unique predecessor doesn't mean single edge, there can be
multiple edges from the unique predecessor to this block (for example a
switch statement with multiple cases having the same destination).
```

<a id="sym-1923655"></a>

## llvm::BasicBlock::getUniquePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 206 · function

```
const BasicBlock * llvm::BasicBlock::getUniquePredecessor() const
```

AST · строки 206–208

```
207 Возвращает const_cast<BasicBlock*>(this)->getUniquePredecessor()
```

<a id="sym-1923656"></a>

## llvm::BasicBlock::getSingleSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 214 · prototype

```
BasicBlock * llvm::BasicBlock::getSingleSuccessor()
```

Комментарий исходника

```
\brief Return the successor of this block if it has a single successor.
Otherwise return a null pointer.

This method is analogous to getSinglePredecessor above.
```

<a id="sym-1923657"></a>

## llvm::BasicBlock::getSingleSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 215 · function

```
const BasicBlock * llvm::BasicBlock::getSingleSuccessor() const
```

AST · строки 215–217

```
216 Возвращает const_cast<BasicBlock*>(this)->getSingleSuccessor()
```

<a id="sym-1923658"></a>

## llvm::BasicBlock::getUniqueSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 223 · prototype

```
BasicBlock * llvm::BasicBlock::getUniqueSuccessor()
```

Комментарий исходника

```
\brief Return the successor of this block if it has a unique successor.
Otherwise return a null pointer.

This method is analogous to getUniquePredecessor above.
```

<a id="sym-1923659"></a>

## llvm::BasicBlock::getUniqueSuccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 224 · function

```
const BasicBlock * llvm::BasicBlock::getUniqueSuccessor() const
```

AST · строки 224–226

```
225 Возвращает const_cast<BasicBlock*>(this)->getUniqueSuccessor()
```

<a id="sym-1923660"></a>

## llvm::BasicBlock::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 231 · function

```
iterator llvm::BasicBlock::begin()
```

Возвращает результат InstList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает InstList.begin()
```

<a id="sym-1923661"></a>

## llvm::BasicBlock::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 232 · function

```
const_iterator llvm::BasicBlock::begin() const
```

Возвращает результат InstList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает InstList.begin()
```

<a id="sym-1923662"></a>

## llvm::BasicBlock::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 233 · function

```
iterator llvm::BasicBlock::end()
```

Возвращает результат InstList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает InstList.end()
```

<a id="sym-1923663"></a>

## llvm::BasicBlock::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 234 · function

```
const_iterator llvm::BasicBlock::end() const
```

Возвращает результат InstList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает InstList.end()
```

<a id="sym-1923664"></a>

## llvm::BasicBlock::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 236 · function

```
reverse_iterator llvm::BasicBlock::rbegin()
```

Возвращает результат InstList.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает InstList.rbegin()
```

<a id="sym-1923665"></a>

## llvm::BasicBlock::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 237 · function

```
const_reverse_iterator llvm::BasicBlock::rbegin() const
```

Возвращает результат InstList.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает InstList.rbegin()
```

<a id="sym-1923666"></a>

## llvm::BasicBlock::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 238 · function

```
reverse_iterator llvm::BasicBlock::rend()
```

Возвращает результат InstList.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает InstList.rend()
```

<a id="sym-1923667"></a>

## llvm::BasicBlock::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 239 · function

```
const_reverse_iterator llvm::BasicBlock::rend() const
```

Возвращает результат InstList.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает InstList.rend()
```

<a id="sym-1923668"></a>

## llvm::BasicBlock::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 241 · function

```
size_t llvm::BasicBlock::size() const
```

Возвращает результат InstList.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает InstList.size()
```

<a id="sym-1923669"></a>

## llvm::BasicBlock::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 242 · function

```
bool llvm::BasicBlock::empty() const
```

Возвращает результат InstList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает InstList.empty()
```

<a id="sym-1923670"></a>

## llvm::BasicBlock::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 243 · function

```
const Instruction & llvm::BasicBlock::front() const
```

Возвращает результат InstList.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–243

```
243 Возвращает InstList.front()
```

<a id="sym-1923671"></a>

## llvm::BasicBlock::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 244 · function

```
Instruction & llvm::BasicBlock::front()
```

Возвращает результат InstList.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–244

```
244 Возвращает InstList.front()
```

<a id="sym-1923672"></a>

## llvm::BasicBlock::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 245 · function

```
const Instruction & llvm::BasicBlock::back() const
```

Возвращает результат InstList.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–245

```
245 Возвращает InstList.back()
```

<a id="sym-1923673"></a>

## llvm::BasicBlock::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 246 · function

```
Instruction & llvm::BasicBlock::back()
```

Возвращает результат InstList.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–246

```
246 Возвращает InstList.back()
```

<a id="sym-1923674"></a>

## llvm::BasicBlock::compute_size_no_dbg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 248 · prototype

```
size_t llvm::BasicBlock::compute_size_no_dbg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923675"></a>

## llvm::BasicBlock::getInstList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 254 · function

```
const InstListType & llvm::BasicBlock::getInstList() const
```

Границы Ctags · строки 254–254

```
254 Возвращает InstList
```

<a id="sym-1923676"></a>

## llvm::BasicBlock::getInstList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 255 · function

```
InstListType & llvm::BasicBlock::getInstList()
```

Границы Ctags · строки 255–255

```
255 Возвращает InstList
```

<a id="sym-1923677"></a>

## llvm::BasicBlock::getSublistAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 258 · function

```
iplist<Instruction> BasicBlock::* llvm::BasicBlock::getSublistAccess(Instruction *)
```

Применяет унарный оператор & к BasicBlock::InstList и возвращает результат.

Границы Ctags · строки 258–260

```
259 Возвращает &BasicBlock::InstList
```

<a id="sym-1923678"></a>

## llvm::BasicBlock::getValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 263 · prototype

```
ValueSymbolTable * llvm::BasicBlock::getValueSymbolTable()
```

Комментарий исходника

```
\brief Returns a pointer to the symbol table if one exists.
```

<a id="sym-1923679"></a>

## llvm::BasicBlock::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 266 · function

```
bool llvm::BasicBlock::classof(const Value * V)
```

AST · строки 266–268

```
267 Возвращает V->getValueID() == Value::BasicBlockVal
```

<a id="sym-1923680"></a>

## llvm::BasicBlock::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 278 · prototype

```
void llvm::BasicBlock::dropAllReferences()
```

Комментарий исходника

```
\brief Cause all subinstructions to "let go" of all the references that
said subinstructions are maintaining.

This allows one to 'delete' a whole class at a time, even though there may
be circular references... first all references are dropped, and all use
counts go to zero.  Then everything is delete'd for real.  Note that no
operations are valid on an object that has "dropped all references",
except operator delete.
```

<a id="sym-1923681"></a>

## llvm::BasicBlock::removePredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 286 · prototype

```
void llvm::BasicBlock::removePredecessor(BasicBlock * Pred,bool DontDeleteUselessPHIs=false)
```

Комментарий исходника

```
\brief Notify the BasicBlock that the predecessor \p Pred is no longer
able to reach it.

This is actually not used to update the Predecessor list, but is actually
used to update the PHI nodes that reside in the block.  Note that this
should be called while the predecessor still refers to this block.
```

<a id="sym-1923682"></a>

## llvm::BasicBlock::splitBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 304 · prototype

```
BasicBlock * llvm::BasicBlock::splitBasicBlock(iterator I,const Twine & BBName="")
```

Комментарий исходника

```
\brief Split the basic block into two basic blocks at the specified
instruction.

Note that all instructions BEFORE the specified iterator stay as part of
the original basic block, an unconditional branch is added to the original
BB, and the rest of the instructions in the BB are moved to the new BB,
including the old terminator.  The newly formed BasicBlock is returned.
This function invalidates the specified iterator.

Note that this only works on well formed basic blocks (must have a
terminator), and 'I' must not be the end of instruction list (which would
cause a degenerate basic block to be formed, having a terminator inside of
the basic block).

Also note that this doesn't preserve any passes. To split blocks while
keeping loop information consistent, use the SplitBlock utility function.
```

<a id="sym-1923683"></a>

## llvm::BasicBlock::hasAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 308 · function

```
bool llvm::BasicBlock::hasAddressTaken() const
```

AST · строки 308–308

```
308 Возвращает getSubclassDataFromValue() != 0
```

<a id="sym-1923684"></a>

## llvm::BasicBlock::replaceSuccessorsPhiUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 312 · prototype

```
void llvm::BasicBlock::replaceSuccessorsPhiUsesWith(BasicBlock * New)
```

Комментарий исходника

```
\brief Update all phi nodes in this basic block's successors to refer to
basic block \p New instead of to it.
```

<a id="sym-1923685"></a>

## llvm::BasicBlock::isLandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 318 · prototype

```
bool llvm::BasicBlock::isLandingPad() const
```

Комментарий исходника

```
\brief Return true if this basic block is a landing pad.

Being a ``landing pad'' means that the basic block is the destination of
the 'unwind' edge of an invoke instruction.
```

<a id="sym-1923686"></a>

## llvm::BasicBlock::getLandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 321 · prototype

```
LandingPadInst * llvm::BasicBlock::getLandingPadInst()
```

Комментарий исходника

```
\brief Return the landingpad instruction associated with the landing pad.
```

<a id="sym-1923687"></a>

## llvm::BasicBlock::getLandingPadInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 322 · prototype

```
const LandingPadInst * llvm::BasicBlock::getLandingPadInst() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923688"></a>

## llvm::BasicBlock::AdjustBlockAddressRefCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 330 · function

```
void llvm::BasicBlock::AdjustBlockAddressRefCount(int Amt)
```

AST · строки 330–334

```
331 Вызывает setValueSubclassData(getSubclassDataFromValue()+Amt)
332 Вызывает assert((int)(signed char)getSubclassDataFromValue() >= 0 && "Refcount wrap-around")
```

<a id="sym-1923689"></a>

## llvm::BasicBlock::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 337 · function

```
void llvm::BasicBlock::setValueSubclassData(unsigned short D)
```

Передаёт управление Value::setValueSubclassData с аргументами D. Сам вызов записан как отдельная инструкция.

AST · строки 337–339

```
338 Вызывает Value::setValueSubclassData(D)
```

<a id="sym-1923690"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/BasicBlock.h, строка 344 · function

```
BasicBlock * llvm::ilist_traits::createSentinel() const
```

AST · строки 344–346

```
345 Возвращает static_cast<BasicBlock*>(&Sentinel)
```

<a id="sym-1923691"></a>

## llvm::PredIterator::advancePastNonTerminators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 42 · function

```
void llvm::PredIterator::advancePastNonTerminators()
```

AST · строки 42–46

```
44 Цикл с условием — while (!It.atEnd() && !isa<TerminatorInst>(*It))
45   Операция — ++It
```

<a id="sym-1923692"></a>

## llvm::PredIterator::PredIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 50 · function

```
llvm::PredIterator::PredIterator()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1923693"></a>

## llvm::PredIterator::PredIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 51 · function

```
llvm::PredIterator::PredIterator(Ptr * bb)
```

AST · строки 51–53

```
51 Инициализирует — : It(bb->user_begin())
52 Вызывает advancePastNonTerminators()
```

<a id="sym-1923694"></a>

## llvm::PredIterator::PredIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 54 · function

```
llvm::PredIterator::PredIterator(Ptr * bb,bool)
```

AST · строки 54–54

```
54 Инициализирует — : It(bb->user_end())
54 Пустое тело функции.
```

<a id="sym-1923695"></a>

## llvm::PredIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 56 · function

```
bool llvm::PredIterator::operator ==(const Self & x) const
```

Результат определяет оператор == для левого операнда It и правого операнда x.It.

AST · строки 56–56

```
56 Возвращает It == x.It
```

<a id="sym-1923696"></a>

## llvm::PredIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 57 · function

```
bool llvm::PredIterator::operator !=(const Self & x) const
```

AST · строки 57–57

```
57 Возвращает !operator==(x)
```

<a id="sym-1923697"></a>

## llvm::PredIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 59 · function

```
reference llvm::PredIterator::operator *() const
```

AST · строки 59–62

```
60 Вызывает assert(!It.atEnd() && "pred_iterator out of range!")
61 Возвращает cast<TerminatorInst>(*It)->getParent()
```

<a id="sym-1923698"></a>

## llvm::PredIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 63 · function

```
pointer * llvm::PredIterator::operator ->() const
```

AST с фрагментами · строки 63–63

```
63 Возвращает &operator*()
```

<a id="sym-1923699"></a>

## llvm::PredIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 65 · function

```
Self & llvm::PredIterator::operator ++()
```

Границы Ctags · строки 65–69

```
66 Вызывает assert(!It.atEnd() && "pred_iterator out of range!")
67 Операция — ++It
67 Вызывает advancePastNonTerminators()
68 Возвращает *this
```

<a id="sym-1923700"></a>

## llvm::PredIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 71 · function

```
Self llvm::PredIterator::operator ++(int)
```

AST · строки 71–73

```
72 Объявляет — Self tmp = *this;
72 Операция — ++*this
72 Возвращает tmp
```

<a id="sym-1923701"></a>

## llvm::PredIterator::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 77 · function

```
unsigned llvm::PredIterator::getOperandNo() const
```

Возвращает результат It.getOperandNo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает It.getOperandNo()
```

<a id="sym-1923702"></a>

## llvm::PredIterator::getUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 83 · function

```
Use & llvm::PredIterator::getUse() const
```

Возвращает результат It.getUse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–85

```
84 Возвращает It.getUse()
```

<a id="sym-1923703"></a>

## llvm::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 94 · function

```
pred_iterator llvm::pred_begin(BasicBlock * BB)
```

Возвращает результат pred_iterator с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает pred_iterator(BB)
```

<a id="sym-1923704"></a>

## llvm::pred_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 95 · function

```
const_pred_iterator llvm::pred_begin(const BasicBlock * BB)
```

Возвращает результат const_pred_iterator с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает const_pred_iterator(BB)
```

<a id="sym-1923705"></a>

## llvm::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 98 · function

```
pred_iterator llvm::pred_end(BasicBlock * BB)
```

Возвращает результат pred_iterator с аргументами BB, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает pred_iterator(BB, true)
```

<a id="sym-1923706"></a>

## llvm::pred_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 99 · function

```
const_pred_iterator llvm::pred_end(const BasicBlock * BB)
```

Возвращает результат const_pred_iterator с аргументами BB, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает const_pred_iterator(BB, true)
```

<a id="sym-1923707"></a>

## llvm::pred_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 102 · function

```
bool llvm::pred_empty(const BasicBlock * BB)
```

AST · строки 102–104

```
103 Возвращает pred_begin(BB) == pred_end(BB)
```

<a id="sym-1923708"></a>

## llvm::predecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 105 · function

```
pred_range llvm::predecessors(BasicBlock * BB)
```

AST · строки 105–107

```
106 Возвращает pred_range(pred_begin(BB), pred_end(BB))
```

<a id="sym-1923709"></a>

## llvm::predecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 108 · function

```
pred_const_range llvm::predecessors(const BasicBlock * BB)
```

AST · строки 108–110

```
109 Возвращает pred_const_range(pred_begin(BB), pred_end(BB))
```

<a id="sym-1923710"></a>

## llvm::SuccIterator::index_is_valid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 132 · function

```
bool llvm::SuccIterator::index_is_valid(int idx)
```

AST · строки 132–134

```
133 Возвращает idx >= 0 && (unsigned) idx < Term->getNumSuccessors()
```

<a id="sym-1923711"></a>

## llvm::SuccIterator::SuccessorProxy::SuccessorProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 141 · function

```
llvm::SuccIterator::SuccessorProxy::SuccessorProxy(const Self & it)
```

AST · строки 141–141

```
141 Инициализирует — : it(it)
141 Пустое тело функции.
```

<a id="sym-1923712"></a>

## llvm::SuccIterator::SuccessorProxy::SuccessorProxy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 143 · prototype

```
llvm::SuccIterator::SuccessorProxy::SuccessorProxy(const SuccessorProxy &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1923713"></a>

## llvm::SuccIterator::SuccessorProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 145 · function

```
SuccessorProxy & llvm::SuccIterator::SuccessorProxy::operator =(SuccessorProxy r)
```

Границы Ctags · строки 145–148

```
146 Записывает в *this значение reference(r)
147 Возвращает *this
```

<a id="sym-1923714"></a>

## llvm::SuccIterator::SuccessorProxy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 150 · function

```
SuccessorProxy & llvm::SuccIterator::SuccessorProxy::operator =(reference r)
```

Границы Ctags · строки 150–153

```
151 Вызывает it.Term->setSuccessor(it.idx, r)
152 Возвращает *this
```

<a id="sym-1923715"></a>

## llvm::SuccIterator::SuccessorProxy::operator reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 155 · function

```
llvm::SuccIterator::SuccessorProxy::operator reference() const
```

Границы Ctags · строки 155–155

```
155 Возвращает *it
```

<a id="sym-1923716"></a>

## llvm::SuccIterator::SuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 159 · function

```
llvm::SuccIterator::SuccIterator(Term_ T)
```

AST · строки 159–160

```
159 Инициализирует — : Term(T), idx(0)
159 Пустое тело функции.
```

<a id="sym-1923717"></a>

## llvm::SuccIterator::SuccIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 161 · function

```
llvm::SuccIterator::SuccIterator(Term_ T,bool)
```

AST · строки 161–172

```
162 Инициализирует — : Term(T)
163 Если (Term)
164   Записывает в idx значение Term->getNumSuccessors()
165 Иначе
171   Записывает в idx значение 0
```

<a id="sym-1923718"></a>

## llvm::SuccIterator::getSuccessorIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 176 · function

```
unsigned llvm::SuccIterator::getSuccessorIndex() const
```

AST · строки 176–176

```
176 Возвращает idx
```

<a id="sym-1923719"></a>

## llvm::SuccIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 178 · function

```
bool llvm::SuccIterator::operator ==(const Self & x) const
```

Результат определяет оператор == для левого операнда idx и правого операнда x.idx.

AST · строки 178–178

```
178 Возвращает idx == x.idx
```

<a id="sym-1923720"></a>

## llvm::SuccIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 179 · function

```
bool llvm::SuccIterator::operator !=(const Self & x) const
```

AST · строки 179–179

```
179 Возвращает !operator==(x)
```

<a id="sym-1923721"></a>

## llvm::SuccIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 181 · function

```
reference llvm::SuccIterator::operator *() const
```

Возвращает результат Term->getSuccessor с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Term->getSuccessor(idx)
```

<a id="sym-1923722"></a>

## llvm::SuccIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 182 · function

```
pointer llvm::SuccIterator::operator ->() const
```

AST с фрагментами · строки 182–182

```
182 Возвращает operator*()
```

<a id="sym-1923723"></a>

## llvm::SuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 184 · function

```
Self & llvm::SuccIterator::operator ++()
```

Границы Ctags · строки 184–184

```
184 Операция — ++idx
184 Возвращает *this
```

<a id="sym-1923724"></a>

## llvm::SuccIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 186 · function

```
Self llvm::SuccIterator::operator ++(int)
```

AST · строки 186–188

```
187 Объявляет — Self tmp = *this;
187 Операция — ++*this
187 Возвращает tmp
```

<a id="sym-1923725"></a>

## llvm::SuccIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 190 · function

```
Self & llvm::SuccIterator::operator --()
```

Границы Ctags · строки 190–190

```
190 Операция — --idx
190 Возвращает *this
```

<a id="sym-1923726"></a>

## llvm::SuccIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 191 · function

```
Self llvm::SuccIterator::operator --(int)
```

AST · строки 191–193

```
192 Объявляет — Self tmp = *this;
192 Операция — --*this
192 Возвращает tmp
```

<a id="sym-1923727"></a>

## llvm::SuccIterator::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 195 · function

```
bool llvm::SuccIterator::operator <(const Self & x) const
```

AST · строки 195–198

```
196 Вызывает assert(Term == x.Term && "Cannot compare iterators of different blocks!")
197 Возвращает idx < x.idx
```

<a id="sym-1923728"></a>

## llvm::SuccIterator::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 200 · function

```
bool llvm::SuccIterator::operator <=(const Self & x) const
```

AST · строки 200–203

```
201 Вызывает assert(Term == x.Term && "Cannot compare iterators of different blocks!")
202 Возвращает idx <= x.idx
```

<a id="sym-1923729"></a>

## llvm::SuccIterator::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 204 · function

```
bool llvm::SuccIterator::operator >=(const Self & x) const
```

AST · строки 204–207

```
205 Вызывает assert(Term == x.Term && "Cannot compare iterators of different blocks!")
206 Возвращает idx >= x.idx
```

<a id="sym-1923730"></a>

## llvm::SuccIterator::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 209 · function

```
bool llvm::SuccIterator::operator >(const Self & x) const
```

AST · строки 209–212

```
210 Вызывает assert(Term == x.Term && "Cannot compare iterators of different blocks!")
211 Возвращает idx > x.idx
```

<a id="sym-1923731"></a>

## llvm::SuccIterator::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 214 · function

```
Self & llvm::SuccIterator::operator +=(int Right)
```

Границы Ctags · строки 214–219

```
215 Объявляет — unsigned new_idx = idx + Right;
216 Вызывает assert(index_is_valid(new_idx) && "Iterator index out of bound")
217 Записывает в idx значение new_idx
218 Возвращает *this
```

<a id="sym-1923732"></a>

## llvm::SuccIterator::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 221 · function

```
Self llvm::SuccIterator::operator +(int Right) const
```

AST · строки 221–225

```
222 Объявляет — Self tmp = *this;
223 Обновляет tmp операцией += с Right
224 Возвращает tmp
```

<a id="sym-1923733"></a>

## llvm::SuccIterator::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 227 · function

```
Self & llvm::SuccIterator::operator -=(int Right)
```

Границы Ctags · строки 227–229

```
228 Возвращает operator+=(-Right)
```

<a id="sym-1923734"></a>

## llvm::SuccIterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 231 · function

```
Self llvm::SuccIterator::operator -(int Right) const
```

AST · строки 231–233

```
232 Возвращает operator+(-Right)
```

<a id="sym-1923735"></a>

## llvm::SuccIterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 235 · function

```
int llvm::SuccIterator::operator -(const Self & x) const
```

AST · строки 235–239

```
236 Вызывает assert(Term == x.Term && "Cannot work on iterators of different blocks!")
237 Объявляет — int distance = idx - x.idx;
238 Возвращает distance
```

<a id="sym-1923736"></a>

## llvm::SuccIterator::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 241 · function

```
SuccessorProxy llvm::SuccIterator::operator [](int offset)
```

AST · строки 241–245

```
242 Объявляет — Self tmp = *this;
243 Обновляет tmp операцией += с offset
244 Возвращает SuccessorProxy(tmp)
```

<a id="sym-1923737"></a>

## llvm::SuccIterator::getSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 248 · function

```
BB_ * llvm::SuccIterator::getSource()
```

AST · строки 248–251

```
249 Вызывает assert(Term && "Source not available, if basic block was malformed")
250 Возвращает Term->getParent()
```

<a id="sym-1923738"></a>

## llvm::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 260 · function

```
succ_iterator llvm::succ_begin(BasicBlock * BB)
```

AST · строки 260–262

```
261 Возвращает succ_iterator(BB->getTerminator())
```

<a id="sym-1923739"></a>

## llvm::succ_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 263 · function

```
succ_const_iterator llvm::succ_begin(const BasicBlock * BB)
```

AST · строки 263–265

```
264 Возвращает succ_const_iterator(BB->getTerminator())
```

<a id="sym-1923740"></a>

## llvm::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 266 · function

```
succ_iterator llvm::succ_end(BasicBlock * BB)
```

AST · строки 266–268

```
267 Возвращает succ_iterator(BB->getTerminator(), true)
```

<a id="sym-1923741"></a>

## llvm::succ_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 269 · function

```
succ_const_iterator llvm::succ_end(const BasicBlock * BB)
```

AST · строки 269–271

```
270 Возвращает succ_const_iterator(BB->getTerminator(), true)
```

<a id="sym-1923742"></a>

## llvm::succ_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 272 · function

```
bool llvm::succ_empty(const BasicBlock * BB)
```

AST · строки 272–274

```
273 Возвращает succ_begin(BB) == succ_end(BB)
```

<a id="sym-1923743"></a>

## llvm::successors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 275 · function

```
succ_range llvm::successors(BasicBlock * BB)
```

AST · строки 275–277

```
276 Возвращает succ_range(succ_begin(BB), succ_end(BB))
```

<a id="sym-1923744"></a>

## llvm::successors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 278 · function

```
succ_const_range llvm::successors(const BasicBlock * BB)
```

AST · строки 278–280

```
279 Возвращает succ_const_range(succ_begin(BB), succ_end(BB))
```

<a id="sym-1923745"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 300 · function

```
NodeType * llvm::GraphTraits::getEntryNode(BasicBlock * BB)
```

AST · строки 300–300

```
300 Возвращает BB
```

<a id="sym-1923746"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 301 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат succ_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–303

```
302 Возвращает succ_begin(N)
```

<a id="sym-1923747"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 304 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат succ_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–306

```
305 Возвращает succ_end(N)
```

<a id="sym-1923748"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 313 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const BasicBlock * BB)
```

AST · строки 313–313

```
313 Возвращает BB
```

<a id="sym-1923749"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 315 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат succ_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–317

```
316 Возвращает succ_begin(N)
```

<a id="sym-1923750"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 318 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат succ_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–320

```
319 Возвращает succ_end(N)
```

<a id="sym-1923751"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 331 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<BasicBlock * > G)
```

AST · строки 331–331

```
331 Возвращает G.Graph
```

<a id="sym-1923752"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 332 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат pred_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–334

```
333 Возвращает pred_begin(N)
```

<a id="sym-1923753"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 335 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат pred_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–337

```
336 Возвращает pred_end(N)
```

<a id="sym-1923754"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 343 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<const BasicBlock * > G)
```

AST · строки 343–345

```
344 Возвращает G.Graph
```

<a id="sym-1923755"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 346 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат pred_begin с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–348

```
347 Возвращает pred_begin(N)
```

<a id="sym-1923756"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 349 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат pred_end с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–351

```
350 Возвращает pred_end(N)
```

<a id="sym-1923757"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 365 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Function * F)
```

AST · строки 365–365

```
365 Возвращает &F->getEntryBlock()
```

<a id="sym-1923758"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 369 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(Function * F)
```

Возвращает результат F->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает F->begin()
```

<a id="sym-1923759"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 370 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(Function * F)
```

Возвращает результат F->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает F->end()
```

<a id="sym-1923760"></a>

## llvm::GraphTraits::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 371 · function

```
size_t llvm::GraphTraits::size(Function * F)
```

Возвращает результат F->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает F->size()
```

<a id="sym-1923761"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 375 · function

```
NodeType * llvm::GraphTraits::getEntryNode(const Function * F)
```

AST · строки 375–375

```
375 Возвращает &F->getEntryBlock()
```

<a id="sym-1923762"></a>

## llvm::GraphTraits::nodes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 379 · function

```
nodes_iterator llvm::GraphTraits::nodes_begin(const Function * F)
```

Возвращает результат F->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает F->begin()
```

<a id="sym-1923763"></a>

## llvm::GraphTraits::nodes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 380 · function

```
nodes_iterator llvm::GraphTraits::nodes_end(const Function * F)
```

Возвращает результат F->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает F->end()
```

<a id="sym-1923764"></a>

## llvm::GraphTraits::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 381 · function

```
size_t llvm::GraphTraits::size(const Function * F)
```

Возвращает результат F->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает F->size()
```

<a id="sym-1923765"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 392 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<Function * > G)
```

AST · строки 392–394

```
393 Возвращает &G.Graph->getEntryBlock()
```

<a id="sym-1923766"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CFG.h, строка 398 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<const Function * > G)
```

AST · строки 398–400

```
399 Возвращает &G.Graph->getEntryBlock()
```

<a id="sym-1923767"></a>

## llvm::CallSiteBase::CallSiteBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 52 · function

```
llvm::CallSiteBase::CallSiteBase()
```

AST · строки 52–52

```
52 Инициализирует — : I(nullptr, false)
52 Пустое тело функции.
```

<a id="sym-1923768"></a>

## llvm::CallSiteBase::CallSiteBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 53 · function

```
llvm::CallSiteBase::CallSiteBase(CallTy * CI)
```

AST · строки 53–53

```
53 Инициализирует — : I(CI, true)
53 Вызывает assert(CI)
```

<a id="sym-1923769"></a>

## llvm::CallSiteBase::CallSiteBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 54 · function

```
llvm::CallSiteBase::CallSiteBase(InvokeTy * II)
```

AST · строки 54–54

```
54 Инициализирует — : I(II, false)
54 Вызывает assert(II)
```

<a id="sym-1923770"></a>

## llvm::CallSiteBase::CallSiteBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 55 · function

```
llvm::CallSiteBase::CallSiteBase(ValTy * II)
```

AST · строки 55–55

```
55 Записывает в *this значение get(II)
```

<a id="sym-1923771"></a>

## llvm::CallSiteBase::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 63 · function

```
CallSiteBase llvm::CallSiteBase::get(ValTy * V)
```

AST · строки 63–71

```
64 Если (InstrTy *II = dyn_cast<InstrTy>(V))
65   Если (II->getOpcode() == Instruction::Call)
66     Возвращает CallSiteBase(static_cast<CallTy*>(II))
67   Иначе
67     Если (II->getOpcode() == Instruction::Invoke)
68       Возвращает CallSiteBase(static_cast<InvokeTy*>(II))
70 Возвращает CallSiteBase()
```

<a id="sym-1923772"></a>

## llvm::CallSiteBase::isCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 76 · function

```
bool llvm::CallSiteBase::isCall() const
```

Возвращает результат I.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает I.getInt()
```

<a id="sym-1923773"></a>

## llvm::CallSiteBase::isInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 80 · function

```
bool llvm::CallSiteBase::isInvoke() const
```

AST · строки 80–80

```
80 Возвращает getInstruction() && !I.getInt()
```

<a id="sym-1923774"></a>

## llvm::CallSiteBase::getInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 82 · function

```
InstrTy * llvm::CallSiteBase::getInstruction() const
```

Возвращает результат I.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает I.getPointer()
```

<a id="sym-1923775"></a>

## llvm::CallSiteBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 83 · function

```
InstrTy * llvm::CallSiteBase::operator ->() const
```

Возвращает результат I.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает I.getPointer()
```

<a id="sym-1923776"></a>

## llvm::CallSiteBase::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 84 · function

```
llvm::CallSiteBase::operator bool() const
```

Возвращает результат I.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–84

```
84 Возвращает I.getPointer()
```

<a id="sym-1923777"></a>

## llvm::CallSiteBase::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 87 · function

```
BBTy * llvm::CallSiteBase::getParent() const
```

AST · строки 87–87

```
87 Возвращает getInstruction()->getParent()
```

<a id="sym-1923778"></a>

## llvm::CallSiteBase::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 91 · function

```
ValTy * llvm::CallSiteBase::getCalledValue() const
```

AST · строки 91–94

```
92 Вызывает assert(getInstruction() && "Not a call or invoke instruction!")
93 Возвращает *getCallee()
```

<a id="sym-1923779"></a>

## llvm::CallSiteBase::getCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 99 · function

```
FunTy * llvm::CallSiteBase::getCalledFunction() const
```

AST · строки 99–101

```
100 Возвращает dyn_cast<FunTy>(getCalledValue())
```

<a id="sym-1923780"></a>

## llvm::CallSiteBase::setCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 105 · function

```
void llvm::CallSiteBase::setCalledFunction(Value * V)
```

AST · строки 105–108

```
106 Вызывает assert(getInstruction() && "Not a call or invoke instruction!")
107 Записывает в *getCallee() значение V
```

<a id="sym-1923781"></a>

## llvm::CallSiteBase::isCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 112 · function

```
bool llvm::CallSiteBase::isCallee(Value::const_user_iterator UI) const
```

AST · строки 112–114

```
113 Возвращает isCallee(&UI.getUse())
```

<a id="sym-1923782"></a>

## llvm::CallSiteBase::isCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 117 · function

```
bool llvm::CallSiteBase::isCallee(const Use * U) const
```

AST · строки 117–117

```
117 Возвращает getCallee() == U
```

<a id="sym-1923783"></a>

## llvm::CallSiteBase::getArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 119 · function

```
ValTy * llvm::CallSiteBase::getArgument(unsigned ArgNo) const
```

AST · строки 119–122

```
120 Вызывает assert(arg_begin() + ArgNo < arg_end() && "Argument # out of range!")
121 Возвращает *(arg_begin() + ArgNo)
```

<a id="sym-1923784"></a>

## llvm::CallSiteBase::setArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 124 · function

```
void llvm::CallSiteBase::setArgument(unsigned ArgNo,Value * newVal)
```

AST · строки 124–128

```
125 Вызывает assert(getInstruction() && "Not a call or invoke instruction!")
126 Вызывает assert(arg_begin() + ArgNo < arg_end() && "Argument # out of range!")
127 Вызывает getInstruction()->setOperand(ArgNo, newVal)
```

<a id="sym-1923785"></a>

## llvm::CallSiteBase::getArgumentNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 132 · function

```
unsigned llvm::CallSiteBase::getArgumentNo(Value::const_user_iterator I) const
```

AST · строки 132–134

```
133 Возвращает getArgumentNo(&I.getUse())
```

<a id="sym-1923786"></a>

## llvm::CallSiteBase::getArgumentNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 138 · function

```
unsigned llvm::CallSiteBase::getArgumentNo(const Use * U) const
```

AST · строки 138–143

```
139 Вызывает assert(getInstruction() && "Not a call or invoke instruction!")
140 Вызывает assert(arg_begin() <= U && U < arg_end() && "Argument # out of range!")
142 Возвращает U - arg_begin()
```

<a id="sym-1923787"></a>

## llvm::CallSiteBase::arg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 151 · function

```
IterTy llvm::CallSiteBase::arg_begin() const
```

AST · строки 151–155

```
152 Вызывает assert(getInstruction() && "Not a call or invoke instruction!")
154 Возвращает (*this)->op_begin()
```

<a id="sym-1923788"></a>

## llvm::CallSiteBase::arg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 157 · function

```
IterTy llvm::CallSiteBase::arg_end() const
```

AST · строки 157–157

```
157 Возвращает (*this)->op_end() - getArgumentEndOffset()
```

<a id="sym-1923789"></a>

## llvm::CallSiteBase::args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 158 · function

```
iterator_range<IterTy> llvm::CallSiteBase::args() const
```

AST · строки 158–160

```
159 Возвращает iterator_range<IterTy>(arg_begin(), arg_end())
```

<a id="sym-1923790"></a>

## llvm::CallSiteBase::arg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 161 · function

```
bool llvm::CallSiteBase::arg_empty() const
```

AST · строки 161–161

```
161 Возвращает arg_end() == arg_begin()
```

<a id="sym-1923791"></a>

## llvm::CallSiteBase::arg_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 162 · function

```
unsigned llvm::CallSiteBase::arg_size() const
```

AST · строки 162–162

```
162 Возвращает unsigned(arg_end() - arg_begin())
```

<a id="sym-1923792"></a>

## llvm::CallSiteBase::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 166 · function

```
Type * llvm::CallSiteBase::getType() const
```

AST · строки 166–166

```
166 Возвращает (*this)->getType()
```

<a id="sym-1923793"></a>

## llvm::CallSiteBase::getCaller

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 170 · function

```
FunTy * llvm::CallSiteBase::getCaller() const
```

AST · строки 170–170

```
170 Возвращает (*this)->getParent()->getParent()
```

<a id="sym-1923794"></a>

## llvm::CallSiteBase::isMustTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 174 · function

```
bool llvm::CallSiteBase::isMustTailCall() const
```

AST · строки 174–176

```
175 Возвращает isCall() && cast<CallInst>(getInstruction())->isMustTailCall()
```

<a id="sym-1923795"></a>

## llvm::CallSiteBase::isTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 179 · function

```
bool llvm::CallSiteBase::isTailCall() const
```

AST · строки 179–181

```
180 Возвращает isCall() && cast<CallInst>(getInstruction())->isTailCall()
```

<a id="sym-1923796"></a>

## llvm::CallSiteBase::getNumArgOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 196 · function

```
unsigned llvm::CallSiteBase::getNumArgOperands() const
```

AST · строки 196–198

```
197 Вызывает CALLSITE_DELEGATE_GETTER(getNumArgOperands())
```

<a id="sym-1923797"></a>

## llvm::CallSiteBase::getArgOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 200 · function

```
ValTy * llvm::CallSiteBase::getArgOperand(unsigned i) const
```

AST · строки 200–202

```
201 Вызывает CALLSITE_DELEGATE_GETTER(getArgOperand(i))
```

<a id="sym-1923798"></a>

## llvm::CallSiteBase::isInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 204 · function

```
bool llvm::CallSiteBase::isInlineAsm() const
```

AST · строки 204–208

```
205 Если (isCall())
206   Возвращает cast<CallInst>(getInstruction())->isInlineAsm()
207 Возвращает false
```

<a id="sym-1923799"></a>

## llvm::CallSiteBase::getCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 212 · function

```
CallingConv::ID llvm::CallSiteBase::getCallingConv() const
```

AST · строки 212–214

```
213 Вызывает CALLSITE_DELEGATE_GETTER(getCallingConv())
```

<a id="sym-1923800"></a>

## llvm::CallSiteBase::setCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 215 · function

```
void llvm::CallSiteBase::setCallingConv(CallingConv::ID CC)
```

AST · строки 215–217

```
216 Вызывает CALLSITE_DELEGATE_SETTER(setCallingConv(CC))
```

<a id="sym-1923801"></a>

## llvm::CallSiteBase::getFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 219 · function

```
FunctionType * llvm::CallSiteBase::getFunctionType() const
```

AST · строки 219–221

```
220 Вызывает CALLSITE_DELEGATE_GETTER(getFunctionType())
```

<a id="sym-1923802"></a>

## llvm::CallSiteBase::mutateFunctionType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 223 · function

```
void llvm::CallSiteBase::mutateFunctionType(FunctionType * Ty) const
```

AST · строки 223–225

```
224 Вызывает CALLSITE_DELEGATE_SETTER(mutateFunctionType(Ty))
```

<a id="sym-1923803"></a>

## llvm::CallSiteBase::getAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 229 · function

```
const AttributeSet & llvm::CallSiteBase::getAttributes() const
```

Границы Ctags · строки 229–231

```
230 Вызывает CALLSITE_DELEGATE_GETTER(getAttributes())
```

<a id="sym-1923804"></a>

## llvm::CallSiteBase::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 232 · function

```
void llvm::CallSiteBase::setAttributes(const AttributeSet & PAL)
```

AST · строки 232–234

```
233 Вызывает CALLSITE_DELEGATE_SETTER(setAttributes(PAL))
```

<a id="sym-1923805"></a>

## llvm::CallSiteBase::hasFnAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 237 · function

```
bool llvm::CallSiteBase::hasFnAttr(Attribute::AttrKind A) const
```

AST · строки 237–239

```
238 Вызывает CALLSITE_DELEGATE_GETTER(hasFnAttr(A))
```

<a id="sym-1923806"></a>

## llvm::CallSiteBase::paramHasAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 242 · function

```
bool llvm::CallSiteBase::paramHasAttr(unsigned i,Attribute::AttrKind A) const
```

AST · строки 242–244

```
243 Вызывает CALLSITE_DELEGATE_GETTER(paramHasAttr(i, A))
```

<a id="sym-1923807"></a>

## llvm::CallSiteBase::getParamAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 247 · function

```
uint16_t llvm::CallSiteBase::getParamAlignment(uint16_t i) const
```

AST · строки 247–249

```
248 Вызывает CALLSITE_DELEGATE_GETTER(getParamAlignment(i))
```

<a id="sym-1923808"></a>

## llvm::CallSiteBase::getDereferenceableBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 253 · function

```
uint64_t llvm::CallSiteBase::getDereferenceableBytes(uint16_t i) const
```

AST · строки 253–255

```
254 Вызывает CALLSITE_DELEGATE_GETTER(getDereferenceableBytes(i))
```

<a id="sym-1923809"></a>

## llvm::CallSiteBase::getDereferenceableOrNullBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 259 · function

```
uint64_t llvm::CallSiteBase::getDereferenceableOrNullBytes(uint16_t i) const
```

AST · строки 259–261

```
260 Вызывает CALLSITE_DELEGATE_GETTER(getDereferenceableOrNullBytes(i))
```

<a id="sym-1923810"></a>

## llvm::CallSiteBase::isNoBuiltin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 265 · function

```
bool llvm::CallSiteBase::isNoBuiltin() const
```

AST · строки 265–267

```
266 Вызывает CALLSITE_DELEGATE_GETTER(isNoBuiltin())
```

<a id="sym-1923811"></a>

## llvm::CallSiteBase::isNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 270 · function

```
bool llvm::CallSiteBase::isNoInline() const
```

AST · строки 270–272

```
271 Вызывает CALLSITE_DELEGATE_GETTER(isNoInline())
```

<a id="sym-1923812"></a>

## llvm::CallSiteBase::setIsNoInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 273 · function

```
void llvm::CallSiteBase::setIsNoInline(bool Value=true)
```

AST · строки 273–275

```
274 Вызывает CALLSITE_DELEGATE_SETTER(setIsNoInline(Value))
```

<a id="sym-1923813"></a>

## llvm::CallSiteBase::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 278 · function

```
bool llvm::CallSiteBase::doesNotAccessMemory() const
```

AST · строки 278–280

```
279 Вызывает CALLSITE_DELEGATE_GETTER(doesNotAccessMemory())
```

<a id="sym-1923814"></a>

## llvm::CallSiteBase::setDoesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 281 · function

```
void llvm::CallSiteBase::setDoesNotAccessMemory()
```

AST · строки 281–283

```
282 Вызывает CALLSITE_DELEGATE_SETTER(setDoesNotAccessMemory())
```

<a id="sym-1923815"></a>

## llvm::CallSiteBase::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 286 · function

```
bool llvm::CallSiteBase::onlyReadsMemory() const
```

AST · строки 286–288

```
287 Вызывает CALLSITE_DELEGATE_GETTER(onlyReadsMemory())
```

<a id="sym-1923816"></a>

## llvm::CallSiteBase::setOnlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 289 · function

```
void llvm::CallSiteBase::setOnlyReadsMemory()
```

AST · строки 289–291

```
290 Вызывает CALLSITE_DELEGATE_SETTER(setOnlyReadsMemory())
```

<a id="sym-1923817"></a>

## llvm::CallSiteBase::onlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 295 · function

```
bool llvm::CallSiteBase::onlyAccessesArgMemory() const
```

AST · строки 295–297

```
296 Вызывает CALLSITE_DELEGATE_GETTER(onlyAccessesArgMemory())
```

<a id="sym-1923818"></a>

## llvm::CallSiteBase::setOnlyAccessesArgMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 298 · function

```
void llvm::CallSiteBase::setOnlyAccessesArgMemory()
```

AST · строки 298–300

```
299 Вызывает CALLSITE_DELEGATE_SETTER(setOnlyAccessesArgMemory())
```

<a id="sym-1923819"></a>

## llvm::CallSiteBase::doesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 303 · function

```
bool llvm::CallSiteBase::doesNotReturn() const
```

AST · строки 303–305

```
304 Вызывает CALLSITE_DELEGATE_GETTER(doesNotReturn())
```

<a id="sym-1923820"></a>

## llvm::CallSiteBase::setDoesNotReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 306 · function

```
void llvm::CallSiteBase::setDoesNotReturn()
```

AST · строки 306–308

```
307 Вызывает CALLSITE_DELEGATE_SETTER(setDoesNotReturn())
```

<a id="sym-1923821"></a>

## llvm::CallSiteBase::doesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 311 · function

```
bool llvm::CallSiteBase::doesNotThrow() const
```

AST · строки 311–313

```
312 Вызывает CALLSITE_DELEGATE_GETTER(doesNotThrow())
```

<a id="sym-1923822"></a>

## llvm::CallSiteBase::setDoesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 314 · function

```
void llvm::CallSiteBase::setDoesNotThrow()
```

AST · строки 314–316

```
315 Вызывает CALLSITE_DELEGATE_SETTER(setDoesNotThrow())
```

<a id="sym-1923823"></a>

## llvm::CallSiteBase::doesNotCapture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 322 · function

```
bool llvm::CallSiteBase::doesNotCapture(unsigned ArgNo) const
```

Возвращает результат paramHasAttr с аргументами ArgNo + 1, Attribute::NoCapture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–324

```
323 Возвращает paramHasAttr(ArgNo + 1, Attribute::NoCapture)
```

<a id="sym-1923824"></a>

## llvm::CallSiteBase::isByValArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 327 · function

```
bool llvm::CallSiteBase::isByValArgument(unsigned ArgNo) const
```

Возвращает результат paramHasAttr с аргументами ArgNo + 1, Attribute::ByVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–329

```
328 Возвращает paramHasAttr(ArgNo + 1, Attribute::ByVal)
```

<a id="sym-1923825"></a>

## llvm::CallSiteBase::isInAllocaArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 332 · function

```
bool llvm::CallSiteBase::isInAllocaArgument(unsigned ArgNo) const
```

Возвращает результат paramHasAttr с аргументами ArgNo + 1, Attribute::InAlloca. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–334

```
333 Возвращает paramHasAttr(ArgNo + 1, Attribute::InAlloca)
```

<a id="sym-1923826"></a>

## llvm::CallSiteBase::isByValOrInAllocaArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 337 · function

```
bool llvm::CallSiteBase::isByValOrInAllocaArgument(unsigned ArgNo) const
```

AST · строки 337–340

```
338 Возвращает paramHasAttr(ArgNo + 1, Attribute::ByVal) || paramHasAttr(ArgNo + 1, Attribute::InAlloca)
```

<a id="sym-1923827"></a>

## llvm::CallSiteBase::hasInAllocaArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 344 · function

```
bool llvm::CallSiteBase::hasInAllocaArgument() const
```

AST · строки 344–346

```
345 Возвращает paramHasAttr(arg_size(), Attribute::InAlloca)
```

<a id="sym-1923828"></a>

## llvm::CallSiteBase::doesNotAccessMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 348 · function

```
bool llvm::CallSiteBase::doesNotAccessMemory(unsigned ArgNo) const
```

Возвращает результат paramHasAttr с аргументами ArgNo + 1, Attribute::ReadNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–350

```
349 Возвращает paramHasAttr(ArgNo + 1, Attribute::ReadNone)
```

<a id="sym-1923829"></a>

## llvm::CallSiteBase::onlyReadsMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 352 · function

```
bool llvm::CallSiteBase::onlyReadsMemory(unsigned ArgNo) const
```

AST · строки 352–355

```
353 Возвращает paramHasAttr(ArgNo + 1, Attribute::ReadOnly) || paramHasAttr(ArgNo + 1, Attribute::ReadNone)
```

<a id="sym-1923830"></a>

## llvm::CallSiteBase::isReturnNonNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 360 · function

```
bool llvm::CallSiteBase::isReturnNonNull() const
```

AST · строки 360–368

```
361 Если (paramHasAttr(0, Attribute::NonNull))
362   Возвращает true
363 Иначе
363   Если (getDereferenceableBytes(0) > 0 && getType()->getPointerAddressSpace() == 0)
365     Возвращает true
367 Возвращает false
```

<a id="sym-1923831"></a>

## llvm::CallSiteBase::hasArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 372 · function

```
bool llvm::CallSiteBase::hasArgument(const Value * Arg) const
```

AST · строки 372–378

```
373 Цикл — for (arg_iterator AI = this->arg_begin(), E = this->arg_end(); AI != E; ++AI)
375   Если (AI->get() == Arg)
376     Возвращает true
377 Возвращает false
```

<a id="sym-1923832"></a>

## llvm::CallSiteBase::getArgumentEndOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 381 · function

```
unsigned llvm::CallSiteBase::getArgumentEndOffset() const
```

AST · строки 381–386

```
382 Если (isCall())
383   Возвращает 1
384 Иначе
385   Возвращает 3
```

<a id="sym-1923833"></a>

## llvm::CallSiteBase::getCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 388 · function

```
IterTy llvm::CallSiteBase::getCallee() const
```

AST · строки 388–393

```
389 Если (isCall())
390   Возвращает cast<CallInst>(getInstruction())->op_end() - 1
391 Иначе
392   Возвращает cast<InvokeInst>(getInstruction())->op_end() - 3
```

<a id="sym-1923834"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 400 · function

```
llvm::CallSite::CallSite()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1923835"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 401 · function

```
llvm::CallSite::CallSite(CallSiteBase B)
```

AST · строки 401–401

```
401 Инициализирует — : CallSiteBase(B)
401 Пустое тело функции.
```

<a id="sym-1923836"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 402 · function

```
llvm::CallSite::CallSite(CallInst * CI)
```

AST · строки 402–402

```
402 Инициализирует — : CallSiteBase(CI)
402 Пустое тело функции.
```

<a id="sym-1923837"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 403 · function

```
llvm::CallSite::CallSite(InvokeInst * II)
```

AST · строки 403–403

```
403 Инициализирует — : CallSiteBase(II)
403 Пустое тело функции.
```

<a id="sym-1923838"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 404 · function

```
llvm::CallSite::CallSite(Instruction * II)
```

AST · строки 404–404

```
404 Инициализирует — : CallSiteBase(II)
404 Пустое тело функции.
```

<a id="sym-1923839"></a>

## llvm::CallSite::CallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 405 · function

```
llvm::CallSite::CallSite(Value * V)
```

AST · строки 405–405

```
405 Инициализирует — : CallSiteBase(V)
405 Пустое тело функции.
```

<a id="sym-1923840"></a>

## llvm::CallSite::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 407 · function

```
bool llvm::CallSite::operator ==(const CallSite & CS) const
```

Результат определяет оператор == для левого операнда I и правого операнда CS.I.

AST · строки 407–407

```
407 Возвращает I == CS.I
```

<a id="sym-1923841"></a>

## llvm::CallSite::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 408 · function

```
bool llvm::CallSite::operator !=(const CallSite & CS) const
```

Результат определяет оператор != для левого операнда I и правого операнда CS.I.

AST · строки 408–408

```
408 Возвращает I != CS.I
```

<a id="sym-1923842"></a>

## llvm::CallSite::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 409 · function

```
bool llvm::CallSite::operator <(const CallSite & CS) const
```

AST · строки 409–411

```
410 Возвращает getInstruction() < CS.getInstruction()
```

<a id="sym-1923843"></a>

## llvm::CallSite::getCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 414 · prototype

```
User::op_iterator llvm::CallSite::getCallee() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923844"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 420 · function

```
llvm::ImmutableCallSite::ImmutableCallSite()
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-1923845"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 421 · function

```
llvm::ImmutableCallSite::ImmutableCallSite(const CallInst * CI)
```

AST · строки 421–421

```
421 Инициализирует — : CallSiteBase(CI)
421 Пустое тело функции.
```

<a id="sym-1923846"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 422 · function

```
llvm::ImmutableCallSite::ImmutableCallSite(const InvokeInst * II)
```

AST · строки 422–422

```
422 Инициализирует — : CallSiteBase(II)
422 Пустое тело функции.
```

<a id="sym-1923847"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 423 · function

```
llvm::ImmutableCallSite::ImmutableCallSite(const Instruction * II)
```

AST · строки 423–423

```
423 Инициализирует — : CallSiteBase(II)
423 Пустое тело функции.
```

<a id="sym-1923848"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 424 · function

```
llvm::ImmutableCallSite::ImmutableCallSite(const Value * V)
```

AST · строки 424–424

```
424 Инициализирует — : CallSiteBase(V)
424 Пустое тело функции.
```

<a id="sym-1923849"></a>

## llvm::ImmutableCallSite::ImmutableCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/CallSite.h, строка 425 · function

```
llvm::ImmutableCallSite::ImmutableCallSite(CallSite CS)
```

AST · строки 425–425

```
425 Инициализирует — : CallSiteBase(CS.getInstruction())
425 Пустое тело функции.
```

<a id="sym-1923850"></a>

## llvm::Comdat::Comdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 41 · prototype

```
llvm::Comdat::Comdat(Comdat && C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923851"></a>

## llvm::Comdat::getSelectionKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 42 · function

```
SelectionKind llvm::Comdat::getSelectionKind() const
```

AST · строки 42–42

```
42 Возвращает SK
```

<a id="sym-1923852"></a>

## llvm::Comdat::setSelectionKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 43 · function

```
void llvm::Comdat::setSelectionKind(SelectionKind Val)
```

Выполняет присваивание SK из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в SK значение Val
```

<a id="sym-1923853"></a>

## llvm::Comdat::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 44 · prototype

```
StringRef llvm::Comdat::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923854"></a>

## llvm::Comdat::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 45 · prototype

```
void llvm::Comdat::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923855"></a>

## llvm::Comdat::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 46 · prototype

```
void llvm::Comdat::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923856"></a>

## llvm::Comdat::Comdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 50 · prototype

```
llvm::Comdat::Comdat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923857"></a>

## llvm::Comdat::Comdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 51 · prototype

```
llvm::Comdat::Comdat(SelectionKind SK,StringMapEntry<Comdat> * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923858"></a>

## llvm::Comdat::Comdat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 52 · prototype

```
llvm::Comdat::Comdat(const Comdat &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923859"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Comdat.h, строка 59 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Comdat & C)
```

Границы Ctags · строки 59–62

```
60 Вызывает C.print(OS)
61 Возвращает OS
```

<a id="sym-1923860"></a>

## llvm::Constant::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 42 · prototype

```
void llvm::Constant::operator =(const Constant &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1923861"></a>

## llvm::Constant::Constant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 43 · prototype

```
llvm::Constant::Constant(const Constant &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923862"></a>

## llvm::Constant::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 44 · prototype

```
void llvm::Constant::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923863"></a>

## llvm::Constant::Constant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 47 · function

```
llvm::Constant::Constant(Type * ty,ValueTy vty,Use * Ops,unsigned NumOps)
```

AST · строки 47–48

```
48 Инициализирует — : User(ty, vty, Ops, NumOps)
48 Пустое тело функции.
```

<a id="sym-1923864"></a>

## llvm::Constant::isNullValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 53 · prototype

```
bool llvm::Constant::isNullValue() const
```

Комментарий исходника

```
isNullValue - Return true if this is the value that would be returned by
getNullValue.
```

<a id="sym-1923865"></a>

## llvm::Constant::isOneValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 56 · prototype

```
bool llvm::Constant::isOneValue() const
```

Комментарий исходника

```
\brief Returns true if the value is one.
```

<a id="sym-1923866"></a>

## llvm::Constant::isAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 60 · prototype

```
bool llvm::Constant::isAllOnesValue() const
```

Комментарий исходника

```
isAllOnesValue - Return true if this is the value that would be returned by
getAllOnesValue.
```

<a id="sym-1923867"></a>

## llvm::Constant::isNegativeZeroValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 64 · prototype

```
bool llvm::Constant::isNegativeZeroValue() const
```

Комментарий исходника

```
isNegativeZeroValue - Return true if the value is what would be returned
by getZeroValueForNegation.
```

<a id="sym-1923868"></a>

## llvm::Constant::isZeroValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 67 · prototype

```
bool llvm::Constant::isZeroValue() const
```

Комментарий исходника

```
Return true if the value is negative zero or null value.
```

<a id="sym-1923869"></a>

## llvm::Constant::isNotMinSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 70 · prototype

```
bool llvm::Constant::isNotMinSignedValue() const
```

Комментарий исходника

```
\brief Return true if the value is not the smallest signed value.
```

<a id="sym-1923870"></a>

## llvm::Constant::isMinSignedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 73 · prototype

```
bool llvm::Constant::isMinSignedValue() const
```

Комментарий исходника

```
\brief Return true if the value is the smallest signed value.
```

<a id="sym-1923871"></a>

## llvm::Constant::canTrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 77 · prototype

```
bool llvm::Constant::canTrap() const
```

Комментарий исходника

```
canTrap - Return true if evaluation of this constant could trap.  This is
true for things like constant expressions that could divide by zero.
```

<a id="sym-1923872"></a>

## llvm::Constant::isThreadDependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 80 · prototype

```
bool llvm::Constant::isThreadDependent() const
```

Комментарий исходника

```
isThreadDependent - Return true if the value can vary between threads.
```

<a id="sym-1923873"></a>

## llvm::Constant::isDLLImportDependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 83 · prototype

```
bool llvm::Constant::isDLLImportDependent() const
```

Комментарий исходника

```
Return true if the value is dependent on a dllimport variable.
```

<a id="sym-1923874"></a>

## llvm::Constant::isConstantUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 87 · prototype

```
bool llvm::Constant::isConstantUsed() const
```

Комментарий исходника

```
isConstantUsed - Return true if the constant has users other than constant
exprs and other dangling things.
```

<a id="sym-1923875"></a>

## llvm::Constant::getRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 109 · prototype

```
PossibleRelocationsTy llvm::Constant::getRelocationInfo() const
```

Комментарий исходника

```
getRelocationInfo - This method classifies the entry according to
whether or not it may generate a relocation entry.  This must be
conservative, so if it might codegen to a relocatable entry, it should say
so.  The return values are:

NoRelocation: This constant pool entry is guaranteed to never have a
relocation applied to it (because it holds a simple constant like
'4').
LocalRelocation: This entry has relocations, but the entries are
guaranteed to be resolvable by the static linker, so the dynamic
linker will never see them.
GlobalRelocations: This entry may have arbitrary relocations.

FIXME: This really should not be in VMCore.
```

<a id="sym-1923876"></a>

## llvm::Constant::getAggregateElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 115 · prototype

```
Constant * llvm::Constant::getAggregateElement(unsigned Elt) const
```

Комментарий исходника

```
getAggregateElement - For aggregates (struct/array/vector) return the
constant that corresponds to the specified element if possible, or null if
not.  This can return null if the element index is a ConstantExpr, or if
'this' is a constant expr.
```

<a id="sym-1923877"></a>

## llvm::Constant::getAggregateElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 116 · prototype

```
Constant * llvm::Constant::getAggregateElement(Constant * Elt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1923878"></a>

## llvm::Constant::getSplatValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 120 · prototype

```
Constant * llvm::Constant::getSplatValue() const
```

Комментарий исходника

```
getSplatValue - If this is a splat vector constant, meaning that all of
the elements have the same value, return that value. Otherwise return 0.
```

<a id="sym-1923879"></a>

## llvm::Constant::getUniqueInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 124 · prototype

```
const APInt & llvm::Constant::getUniqueInteger() const
```

Комментарий исходника

```
If C is a constant integer then return its value, otherwise C must be a
vector of constant integers, all equal, and the common value is returned.
```

<a id="sym-1923880"></a>

## llvm::Constant::destroyConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 133 · prototype

```
void llvm::Constant::destroyConstant()
```

Комментарий исходника

```
Called if some element of this constant is no longer valid.
At this point only other constants may be on the use_list for this
constant.  Any constants on our Use list must also be destroy'd.  The
implementation must be sure to remove the constant from the list of
available cached constants.  Implementations should implement
destroyConstantImpl to remove constants from any pools/maps they are
contained it.
```

<a id="sym-1923881"></a>

## llvm::Constant::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 136 · function

```
bool llvm::Constant::classof(const Value * V)
```

AST · строки 136–139

```
137 Возвращает V->getValueID() >= ConstantFirstVal && V->getValueID() <= ConstantLastVal
```

<a id="sym-1923882"></a>

## llvm::Constant::handleOperandChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 151 · prototype

```
void llvm::Constant::handleOperandChange(Value *,Value *,Use *)
```

Комментарий исходника

```
This method is a special form of User::replaceUsesOfWith
(which does not work on constants) that does work
on constants.  Basically this method goes through the trouble of building
a new constant that is equivalent to the current one, with all uses of
From replaced with uses of To.  After this construction is completed, all
of the users of 'this' are replaced to use the new constant, and then
'this' is deleted.  In general, you should not call this method, instead,
use Value::replaceAllUsesWith, which automatically dispatches to this
method as needed.
```

<a id="sym-1923883"></a>

## llvm::Constant::getNullValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 153 · prototype

```
Constant * llvm::Constant::getNullValue(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923884"></a>

## llvm::Constant::getAllOnesValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 158 · prototype

```
Constant * llvm::Constant::getAllOnesValue(Type * Ty)
```

Комментарий исходника

```
@returns the value for an integer or vector of integer constant of the
given type that has all its bits set to true.
@brief Get the all ones value
```

<a id="sym-1923885"></a>

## llvm::Constant::getIntegerValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 162 · prototype

```
Constant * llvm::Constant::getIntegerValue(Type * Ty,const APInt & V)
```

Комментарий исходника

```
getIntegerValue - Return the value for an integer or pointer constant,
or a vector thereof, with the given scalar value.
```

<a id="sym-1923886"></a>

## llvm::Constant::removeDeadConstantUsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 168 · prototype

```
void llvm::Constant::removeDeadConstantUsers() const
```

Комментарий исходника

```
removeDeadConstantUsers - If there are any dead constant users dangling
off of this constant, remove them.  This method is useful for clients
that want to check to see if a global is unused, but don't want to deal
with potentially dead constants hanging off of the globals.
```

<a id="sym-1923887"></a>

## llvm::Constant::stripPointerCasts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 170 · function

```
Constant * llvm::Constant::stripPointerCasts()
```

AST · строки 170–172

```
171 Возвращает cast<Constant>(Value::stripPointerCasts())
```

<a id="sym-1923888"></a>

## llvm::Constant::stripPointerCasts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constant.h, строка 174 · function

```
const Constant * llvm::Constant::stripPointerCasts() const
```

AST · строки 174–176

```
175 Возвращает const_cast<Constant*>(this)->stripPointerCasts()
```

<a id="sym-1923889"></a>

## llvm::ConstantFolder::ConstantFolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 28 · function

```
llvm::ConstantFolder::ConstantFolder()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1923890"></a>

## llvm::ConstantFolder::CreateAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 34 · function

```
Constant * llvm::ConstantFolder::CreateAdd(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

Возвращает результат ConstantExpr::getAdd с аргументами LHS, RHS, HasNUW, HasNSW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает ConstantExpr::getAdd(LHS, RHS, HasNUW, HasNSW)
```

<a id="sym-1923891"></a>

## llvm::ConstantFolder::CreateFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 38 · function

```
Constant * llvm::ConstantFolder::CreateFAdd(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getFAdd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает ConstantExpr::getFAdd(LHS, RHS)
```

<a id="sym-1923892"></a>

## llvm::ConstantFolder::CreateSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 41 · function

```
Constant * llvm::ConstantFolder::CreateSub(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

Возвращает результат ConstantExpr::getSub с аргументами LHS, RHS, HasNUW, HasNSW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ConstantExpr::getSub(LHS, RHS, HasNUW, HasNSW)
```

<a id="sym-1923893"></a>

## llvm::ConstantFolder::CreateFSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 45 · function

```
Constant * llvm::ConstantFolder::CreateFSub(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getFSub с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает ConstantExpr::getFSub(LHS, RHS)
```

<a id="sym-1923894"></a>

## llvm::ConstantFolder::CreateMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 48 · function

```
Constant * llvm::ConstantFolder::CreateMul(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

Возвращает результат ConstantExpr::getMul с аргументами LHS, RHS, HasNUW, HasNSW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает ConstantExpr::getMul(LHS, RHS, HasNUW, HasNSW)
```

<a id="sym-1923895"></a>

## llvm::ConstantFolder::CreateFMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 52 · function

```
Constant * llvm::ConstantFolder::CreateFMul(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getFMul с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает ConstantExpr::getFMul(LHS, RHS)
```

<a id="sym-1923896"></a>

## llvm::ConstantFolder::CreateUDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 55 · function

```
Constant * llvm::ConstantFolder::CreateUDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

Возвращает результат ConstantExpr::getUDiv с аргументами LHS, RHS, isExact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ConstantExpr::getUDiv(LHS, RHS, isExact)
```

<a id="sym-1923897"></a>

## llvm::ConstantFolder::CreateSDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 59 · function

```
Constant * llvm::ConstantFolder::CreateSDiv(Constant * LHS,Constant * RHS,bool isExact=false) const
```

Возвращает результат ConstantExpr::getSDiv с аргументами LHS, RHS, isExact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает ConstantExpr::getSDiv(LHS, RHS, isExact)
```

<a id="sym-1923898"></a>

## llvm::ConstantFolder::CreateFDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 63 · function

```
Constant * llvm::ConstantFolder::CreateFDiv(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getFDiv с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает ConstantExpr::getFDiv(LHS, RHS)
```

<a id="sym-1923899"></a>

## llvm::ConstantFolder::CreateURem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 66 · function

```
Constant * llvm::ConstantFolder::CreateURem(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getURem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает ConstantExpr::getURem(LHS, RHS)
```

<a id="sym-1923900"></a>

## llvm::ConstantFolder::CreateSRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 69 · function

```
Constant * llvm::ConstantFolder::CreateSRem(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getSRem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает ConstantExpr::getSRem(LHS, RHS)
```

<a id="sym-1923901"></a>

## llvm::ConstantFolder::CreateFRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 72 · function

```
Constant * llvm::ConstantFolder::CreateFRem(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getFRem с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает ConstantExpr::getFRem(LHS, RHS)
```

<a id="sym-1923902"></a>

## llvm::ConstantFolder::CreateShl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 75 · function

```
Constant * llvm::ConstantFolder::CreateShl(Constant * LHS,Constant * RHS,bool HasNUW=false,bool HasNSW=false) const
```

Возвращает результат ConstantExpr::getShl с аргументами LHS, RHS, HasNUW, HasNSW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ConstantExpr::getShl(LHS, RHS, HasNUW, HasNSW)
```

<a id="sym-1923903"></a>

## llvm::ConstantFolder::CreateLShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 79 · function

```
Constant * llvm::ConstantFolder::CreateLShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

Возвращает результат ConstantExpr::getLShr с аргументами LHS, RHS, isExact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ConstantExpr::getLShr(LHS, RHS, isExact)
```

<a id="sym-1923904"></a>

## llvm::ConstantFolder::CreateAShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 83 · function

```
Constant * llvm::ConstantFolder::CreateAShr(Constant * LHS,Constant * RHS,bool isExact=false) const
```

Возвращает результат ConstantExpr::getAShr с аргументами LHS, RHS, isExact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает ConstantExpr::getAShr(LHS, RHS, isExact)
```

<a id="sym-1923905"></a>

## llvm::ConstantFolder::CreateAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 87 · function

```
Constant * llvm::ConstantFolder::CreateAnd(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getAnd с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает ConstantExpr::getAnd(LHS, RHS)
```

<a id="sym-1923906"></a>

## llvm::ConstantFolder::CreateOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 90 · function

```
Constant * llvm::ConstantFolder::CreateOr(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getOr с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает ConstantExpr::getOr(LHS, RHS)
```

<a id="sym-1923907"></a>

## llvm::ConstantFolder::CreateXor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 93 · function

```
Constant * llvm::ConstantFolder::CreateXor(Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getXor с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает ConstantExpr::getXor(LHS, RHS)
```

<a id="sym-1923908"></a>

## llvm::ConstantFolder::CreateBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 97 · function

```
Constant * llvm::ConstantFolder::CreateBinOp(Instruction::BinaryOps Opc,Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::get с аргументами Opc, LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает ConstantExpr::get(Opc, LHS, RHS)
```

<a id="sym-1923909"></a>

## llvm::ConstantFolder::CreateNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 106 · function

```
Constant * llvm::ConstantFolder::CreateNeg(Constant * C,bool HasNUW=false,bool HasNSW=false) const
```

Возвращает результат ConstantExpr::getNeg с аргументами C, HasNUW, HasNSW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает ConstantExpr::getNeg(C, HasNUW, HasNSW)
```

<a id="sym-1923910"></a>

## llvm::ConstantFolder::CreateFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 110 · function

```
Constant * llvm::ConstantFolder::CreateFNeg(Constant * C) const
```

Возвращает результат ConstantExpr::getFNeg с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает ConstantExpr::getFNeg(C)
```

<a id="sym-1923911"></a>

## llvm::ConstantFolder::CreateNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 113 · function

```
Constant * llvm::ConstantFolder::CreateNot(Constant * C) const
```

Возвращает результат ConstantExpr::getNot с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает ConstantExpr::getNot(C)
```

<a id="sym-1923912"></a>

## llvm::ConstantFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 121 · function

```
Constant * llvm::ConstantFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

Возвращает результат ConstantExpr::getGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает ConstantExpr::getGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1923913"></a>

## llvm::ConstantFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 125 · function

```
Constant * llvm::ConstantFolder::CreateGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

Возвращает результат ConstantExpr::getGetElementPtr с аргументами Ty, C, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–130

```
129 Возвращает ConstantExpr::getGetElementPtr(Ty, C, Idx)
```

<a id="sym-1923914"></a>

## llvm::ConstantFolder::CreateGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 131 · function

```
Constant * llvm::ConstantFolder::CreateGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

Возвращает результат ConstantExpr::getGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ConstantExpr::getGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1923915"></a>

## llvm::ConstantFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 136 · function

```
Constant * llvm::ConstantFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Constant * > IdxList) const
```

Возвращает результат ConstantExpr::getInBoundsGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает ConstantExpr::getInBoundsGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1923916"></a>

## llvm::ConstantFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 140 · function

```
Constant * llvm::ConstantFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,Constant * Idx) const
```

Возвращает результат ConstantExpr::getInBoundsGetElementPtr с аргументами Ty, C, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–146

```
145 Возвращает ConstantExpr::getInBoundsGetElementPtr(Ty, C, Idx)
```

<a id="sym-1923917"></a>

## llvm::ConstantFolder::CreateInBoundsGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 147 · function

```
Constant * llvm::ConstantFolder::CreateInBoundsGetElementPtr(Type * Ty,Constant * C,ArrayRef<Value * > IdxList) const
```

Возвращает результат ConstantExpr::getInBoundsGetElementPtr с аргументами Ty, C, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает ConstantExpr::getInBoundsGetElementPtr(Ty, C, IdxList)
```

<a id="sym-1923918"></a>

## llvm::ConstantFolder::CreateCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 156 · function

```
Constant * llvm::ConstantFolder::CreateCast(Instruction::CastOps Op,Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getCast с аргументами Op, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает ConstantExpr::getCast(Op, C, DestTy)
```

<a id="sym-1923919"></a>

## llvm::ConstantFolder::CreatePointerCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 160 · function

```
Constant * llvm::ConstantFolder::CreatePointerCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getPointerCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает ConstantExpr::getPointerCast(C, DestTy)
```

<a id="sym-1923920"></a>

## llvm::ConstantFolder::CreatePointerBitCastOrAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 164 · function

```
Constant * llvm::ConstantFolder::CreatePointerBitCastOrAddrSpaceCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getPointerBitCastOrAddrSpaceCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает ConstantExpr::getPointerBitCastOrAddrSpaceCast(C, DestTy)
```

<a id="sym-1923921"></a>

## llvm::ConstantFolder::CreateIntCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 169 · function

```
Constant * llvm::ConstantFolder::CreateIntCast(Constant * C,Type * DestTy,bool isSigned) const
```

Возвращает результат ConstantExpr::getIntegerCast с аргументами C, DestTy, isSigned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает ConstantExpr::getIntegerCast(C, DestTy, isSigned)
```

<a id="sym-1923922"></a>

## llvm::ConstantFolder::CreateFPCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 173 · function

```
Constant * llvm::ConstantFolder::CreateFPCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getFPCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–175

```
174 Возвращает ConstantExpr::getFPCast(C, DestTy)
```

<a id="sym-1923923"></a>

## llvm::ConstantFolder::CreateBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 177 · function

```
Constant * llvm::ConstantFolder::CreateBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::BitCast, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает CreateCast(Instruction::BitCast, C, DestTy)
```

<a id="sym-1923924"></a>

## llvm::ConstantFolder::CreateIntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 180 · function

```
Constant * llvm::ConstantFolder::CreateIntToPtr(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::IntToPtr, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает CreateCast(Instruction::IntToPtr, C, DestTy)
```

<a id="sym-1923925"></a>

## llvm::ConstantFolder::CreatePtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 183 · function

```
Constant * llvm::ConstantFolder::CreatePtrToInt(Constant * C,Type * DestTy) const
```

Возвращает результат CreateCast с аргументами Instruction::PtrToInt, C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает CreateCast(Instruction::PtrToInt, C, DestTy)
```

<a id="sym-1923926"></a>

## llvm::ConstantFolder::CreateZExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 186 · function

```
Constant * llvm::ConstantFolder::CreateZExtOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getZExtOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает ConstantExpr::getZExtOrBitCast(C, DestTy)
```

<a id="sym-1923927"></a>

## llvm::ConstantFolder::CreateSExtOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 189 · function

```
Constant * llvm::ConstantFolder::CreateSExtOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getSExtOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает ConstantExpr::getSExtOrBitCast(C, DestTy)
```

<a id="sym-1923928"></a>

## llvm::ConstantFolder::CreateTruncOrBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 193 · function

```
Constant * llvm::ConstantFolder::CreateTruncOrBitCast(Constant * C,Type * DestTy) const
```

Возвращает результат ConstantExpr::getTruncOrBitCast с аргументами C, DestTy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает ConstantExpr::getTruncOrBitCast(C, DestTy)
```

<a id="sym-1923929"></a>

## llvm::ConstantFolder::CreateICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 201 · function

```
Constant * llvm::ConstantFolder::CreateICmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getCompare с аргументами P, LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает ConstantExpr::getCompare(P, LHS, RHS)
```

<a id="sym-1923930"></a>

## llvm::ConstantFolder::CreateFCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 205 · function

```
Constant * llvm::ConstantFolder::CreateFCmp(CmpInst::Predicate P,Constant * LHS,Constant * RHS) const
```

Возвращает результат ConstantExpr::getCompare с аргументами P, LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ConstantExpr::getCompare(P, LHS, RHS)
```

<a id="sym-1923931"></a>

## llvm::ConstantFolder::CreateSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 214 · function

```
Constant * llvm::ConstantFolder::CreateSelect(Constant * C,Constant * True,Constant * False) const
```

Возвращает результат ConstantExpr::getSelect с аргументами C, True, False. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает ConstantExpr::getSelect(C, True, False)
```

<a id="sym-1923932"></a>

## llvm::ConstantFolder::CreateExtractElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 218 · function

```
Constant * llvm::ConstantFolder::CreateExtractElement(Constant * Vec,Constant * Idx) const
```

Возвращает результат ConstantExpr::getExtractElement с аргументами Vec, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–220

```
219 Возвращает ConstantExpr::getExtractElement(Vec, Idx)
```

<a id="sym-1923933"></a>

## llvm::ConstantFolder::CreateInsertElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 222 · function

```
Constant * llvm::ConstantFolder::CreateInsertElement(Constant * Vec,Constant * NewElt,Constant * Idx) const
```

Возвращает результат ConstantExpr::getInsertElement с аргументами Vec, NewElt, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ConstantExpr::getInsertElement(Vec, NewElt, Idx)
```

<a id="sym-1923934"></a>

## llvm::ConstantFolder::CreateShuffleVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 227 · function

```
Constant * llvm::ConstantFolder::CreateShuffleVector(Constant * V1,Constant * V2,Constant * Mask) const
```

Возвращает результат ConstantExpr::getShuffleVector с аргументами V1, V2, Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает ConstantExpr::getShuffleVector(V1, V2, Mask)
```

<a id="sym-1923935"></a>

## llvm::ConstantFolder::CreateExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 232 · function

```
Constant * llvm::ConstantFolder::CreateExtractValue(Constant * Agg,ArrayRef<unsigned> IdxList) const
```

Возвращает результат ConstantExpr::getExtractValue с аргументами Agg, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает ConstantExpr::getExtractValue(Agg, IdxList)
```

<a id="sym-1923936"></a>

## llvm::ConstantFolder::CreateInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantFolder.h, строка 237 · function

```
Constant * llvm::ConstantFolder::CreateInsertValue(Constant * Agg,Constant * Val,ArrayRef<unsigned> IdxList) const
```

Возвращает результат ConstantExpr::getInsertValue с аргументами Agg, Val, IdxList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ConstantExpr::getInsertValue(Agg, Val, IdxList)
```

<a id="sym-1923937"></a>

## llvm::ConstantRange::ConstantRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 52 · prototype

```
llvm::ConstantRange::ConstantRange(uint32_t BitWidth,bool isFullSet=true)
```

Комментарий исходника

```
Initialize a full (the default) or empty set for the specified bit width.
```

<a id="sym-1923938"></a>

## llvm::ConstantRange::ConstantRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 56 · prototype

```
llvm::ConstantRange::ConstantRange(APIntMoveTy Value)
```

Комментарий исходника

```
Initialize a range to hold the single specified value.
```

<a id="sym-1923939"></a>

## llvm::ConstantRange::ConstantRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 61 · prototype

```
llvm::ConstantRange::ConstantRange(APIntMoveTy Lower,APIntMoveTy Upper)
```

Комментарий исходника

```
@brief Initialize a range of values explicitly. This will assert out if
Lower==Upper and Lower != Min or Max value for its type. It will also
assert out if the two APInt's are not the same bit width.
```

<a id="sym-1923940"></a>

## llvm::ConstantRange::makeAllowedICmpRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 71 · prototype

```
ConstantRange llvm::ConstantRange::makeAllowedICmpRegion(CmpInst::Predicate Pred,const ConstantRange & Other)
```

Комментарий исходника

```
Produce the smallest range such that all values that may satisfy the given
predicate with any value contained within Other is contained in the
returned range.  Formally, this returns a superset of
'union over all y in Other . { x : icmp op x y is true }'.  If the exact
answer is not representable as a ConstantRange, the return value will be a
proper superset of the above.

Example: Pred = ult and Other = i8 [2, 5) returns Result = [0, 4)
```

<a id="sym-1923941"></a>

## llvm::ConstantRange::makeSatisfyingICmpRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 82 · prototype

```
ConstantRange llvm::ConstantRange::makeSatisfyingICmpRegion(CmpInst::Predicate Pred,const ConstantRange & Other)
```

Комментарий исходника

```
Produce the largest range such that all values in the returned range
satisfy the given predicate with all values contained within Other.
Formally, this returns a subset of
'intersection over all y in Other . { x : icmp op x y is true }'.  If the
exact answer is not representable as a ConstantRange, the return value
will be a proper subset of the above.

Example: Pred = ult and Other = i8 [2, 5) returns [0, 2)
```

<a id="sym-1923942"></a>

## llvm::ConstantRange::getLower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 87 · function

```
const APInt & llvm::ConstantRange::getLower() const
```

Границы Ctags · строки 87–87

```
87 Возвращает Lower
```

<a id="sym-1923943"></a>

## llvm::ConstantRange::getUpper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 91 · function

```
const APInt & llvm::ConstantRange::getUpper() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Upper
```

<a id="sym-1923944"></a>

## llvm::ConstantRange::getBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 95 · function

```
uint32_t llvm::ConstantRange::getBitWidth() const
```

Возвращает результат Lower.getBitWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Lower.getBitWidth()
```

<a id="sym-1923945"></a>

## llvm::ConstantRange::isFullSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 100 · prototype

```
bool llvm::ConstantRange::isFullSet() const
```

Комментарий исходника

```
Return true if this set contains all of the elements possible
for this data-type.
```

<a id="sym-1923946"></a>

## llvm::ConstantRange::isEmptySet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 104 · prototype

```
bool llvm::ConstantRange::isEmptySet() const
```

Комментарий исходника

```
Return true if this set contains no members.
```

<a id="sym-1923947"></a>

## llvm::ConstantRange::isWrappedSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 109 · prototype

```
bool llvm::ConstantRange::isWrappedSet() const
```

Комментарий исходника

```
Return true if this set wraps around the top of the range.
For example: [100, 8).
```

<a id="sym-1923948"></a>

## llvm::ConstantRange::isSignWrappedSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 114 · prototype

```
bool llvm::ConstantRange::isSignWrappedSet() const
```

Комментарий исходника

```
Return true if this set wraps around the INT_MIN of
its bitwidth. For example: i8 [120, 140).
```

<a id="sym-1923949"></a>

## llvm::ConstantRange::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 118 · prototype

```
bool llvm::ConstantRange::contains(const APInt & Val) const
```

Комментарий исходника

```
Return true if the specified value is in the set.
```

<a id="sym-1923950"></a>

## llvm::ConstantRange::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 122 · prototype

```
bool llvm::ConstantRange::contains(const ConstantRange & CR) const
```

Комментарий исходника

```
Return true if the other range is a subset of this one.
```

<a id="sym-1923951"></a>

## llvm::ConstantRange::getSingleElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 126 · function

```
const APInt * llvm::ConstantRange::getSingleElement() const
```

AST · строки 126–130

```
127 Если (Upper == Lower + 1)
128   Возвращает &Lower
129 Возвращает nullptr
```

<a id="sym-1923952"></a>

## llvm::ConstantRange::isSingleElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 134 · function

```
bool llvm::ConstantRange::isSingleElement() const
```

AST · строки 134–134

```
134 Возвращает getSingleElement() != nullptr
```

<a id="sym-1923953"></a>

## llvm::ConstantRange::getSetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 138 · prototype

```
APInt llvm::ConstantRange::getSetSize() const
```

Комментарий исходника

```
Return the number of elements in this set.
```

<a id="sym-1923954"></a>

## llvm::ConstantRange::getUnsignedMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 142 · prototype

```
APInt llvm::ConstantRange::getUnsignedMax() const
```

Комментарий исходника

```
Return the largest unsigned value contained in the ConstantRange.
```

<a id="sym-1923955"></a>

## llvm::ConstantRange::getUnsignedMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 146 · prototype

```
APInt llvm::ConstantRange::getUnsignedMin() const
```

Комментарий исходника

```
Return the smallest unsigned value contained in the ConstantRange.
```

<a id="sym-1923956"></a>

## llvm::ConstantRange::getSignedMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 150 · prototype

```
APInt llvm::ConstantRange::getSignedMax() const
```

Комментарий исходника

```
Return the largest signed value contained in the ConstantRange.
```

<a id="sym-1923957"></a>

## llvm::ConstantRange::getSignedMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 154 · prototype

```
APInt llvm::ConstantRange::getSignedMin() const
```

Комментарий исходника

```
Return the smallest signed value contained in the ConstantRange.
```

<a id="sym-1923958"></a>

## llvm::ConstantRange::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 158 · function

```
bool llvm::ConstantRange::operator ==(const ConstantRange & CR) const
```

AST · строки 158–160

```
159 Возвращает Lower == CR.Lower && Upper == CR.Upper
```

<a id="sym-1923959"></a>

## llvm::ConstantRange::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 161 · function

```
bool llvm::ConstantRange::operator !=(const ConstantRange & CR) const
```

AST · строки 161–163

```
162 Возвращает !operator==(CR)
```

<a id="sym-1923960"></a>

## llvm::ConstantRange::subtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 166 · prototype

```
ConstantRange llvm::ConstantRange::subtract(const APInt & CI) const
```

Комментарий исходника

```
Subtract the specified constant from the endpoints of this constant range.
```

<a id="sym-1923961"></a>

## llvm::ConstantRange::difference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 170 · prototype

```
ConstantRange llvm::ConstantRange::difference(const ConstantRange & CR) const
```

Комментарий исходника

```
\brief Subtract the specified range from this range (aka relative
complement of the sets).
```

<a id="sym-1923962"></a>

## llvm::ConstantRange::intersectWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 179 · prototype

```
ConstantRange llvm::ConstantRange::intersectWith(const ConstantRange & CR) const
```

Комментарий исходника

```
Return the range that results from the intersection of
this range with another range.  The resultant range is guaranteed to
include all elements contained in both input ranges, and to have the
smallest possible set size that does so.  Because there may be two
intersections with the same set size, A.intersectWith(B) might not
be equal to B.intersectWith(A).
```

<a id="sym-1923963"></a>

## llvm::ConstantRange::unionWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 187 · prototype

```
ConstantRange llvm::ConstantRange::unionWith(const ConstantRange & CR) const
```

Комментарий исходника

```
Return the range that results from the union of this range
with another range.  The resultant range is guaranteed to include the
elements of both sets, but may contain more.  For example, [3, 9) union
[12,15) is [3, 15), which includes 9, 10, and 11, which were not included
in either set before.
```

<a id="sym-1923964"></a>

## llvm::ConstantRange::zeroExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 193 · prototype

```
ConstantRange llvm::ConstantRange::zeroExtend(uint32_t BitWidth) const
```

Комментарий исходника

```
Return a new range in the specified integer type, which must
be strictly larger than the current type.  The returned range will
correspond to the possible range of values if the source range had been
zero extended to BitWidth.
```

<a id="sym-1923965"></a>

## llvm::ConstantRange::signExtend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 199 · prototype

```
ConstantRange llvm::ConstantRange::signExtend(uint32_t BitWidth) const
```

Комментарий исходника

```
Return a new range in the specified integer type, which must
be strictly larger than the current type.  The returned range will
correspond to the possible range of values if the source range had been
sign extended to BitWidth.
```

<a id="sym-1923966"></a>

## llvm::ConstantRange::truncate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 205 · prototype

```
ConstantRange llvm::ConstantRange::truncate(uint32_t BitWidth) const
```

Комментарий исходника

```
Return a new range in the specified integer type, which must be
strictly smaller than the current type.  The returned range will
correspond to the possible range of values if the source range had been
truncated to the specified type.
```

<a id="sym-1923967"></a>

## llvm::ConstantRange::zextOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 209 · prototype

```
ConstantRange llvm::ConstantRange::zextOrTrunc(uint32_t BitWidth) const
```

Комментарий исходника

```
Make this range have the bit width given by \p BitWidth. The
value is zero extended, truncated, or left alone to make it that width.
```

<a id="sym-1923968"></a>

## llvm::ConstantRange::sextOrTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 213 · prototype

```
ConstantRange llvm::ConstantRange::sextOrTrunc(uint32_t BitWidth) const
```

Комментарий исходника

```
Make this range have the bit width given by \p BitWidth. The
value is sign extended, truncated, or left alone to make it that width.
```

<a id="sym-1923969"></a>

## llvm::ConstantRange::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 217 · prototype

```
ConstantRange llvm::ConstantRange::add(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from an addition of a value in this range and a value in \p Other.
```

<a id="sym-1923970"></a>

## llvm::ConstantRange::sub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 221 · prototype

```
ConstantRange llvm::ConstantRange::sub(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a subtraction of a value in this range and a value in \p Other.
```

<a id="sym-1923971"></a>

## llvm::ConstantRange::multiply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 226 · prototype

```
ConstantRange llvm::ConstantRange::multiply(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a multiplication of a value in this range and a value in \p Other,
treating both this and \p Other as unsigned ranges.
```

<a id="sym-1923972"></a>

## llvm::ConstantRange::smax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 230 · prototype

```
ConstantRange llvm::ConstantRange::smax(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a signed maximum of a value in this range and a value in \p Other.
```

<a id="sym-1923973"></a>

## llvm::ConstantRange::umax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 234 · prototype

```
ConstantRange llvm::ConstantRange::umax(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from an unsigned maximum of a value in this range and a value in \p Other.
```

<a id="sym-1923974"></a>

## llvm::ConstantRange::udiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 239 · prototype

```
ConstantRange llvm::ConstantRange::udiv(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from an unsigned division of a value in this range and a value in
\p Other.
```

<a id="sym-1923975"></a>

## llvm::ConstantRange::binaryAnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 243 · prototype

```
ConstantRange llvm::ConstantRange::binaryAnd(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a binary-and of a value in this range by a value in \p Other.
```

<a id="sym-1923976"></a>

## llvm::ConstantRange::binaryOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 247 · prototype

```
ConstantRange llvm::ConstantRange::binaryOr(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a binary-or of a value in this range by a value in \p Other.
```

<a id="sym-1923977"></a>

## llvm::ConstantRange::shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 252 · prototype

```
ConstantRange llvm::ConstantRange::shl(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting
from a left shift of a value in this range by a value in \p Other.
TODO: This isn't fully implemented yet.
```

<a id="sym-1923978"></a>

## llvm::ConstantRange::lshr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 256 · prototype

```
ConstantRange llvm::ConstantRange::lshr(const ConstantRange & Other) const
```

Комментарий исходника

```
Return a new range representing the possible values resulting from a
logical right shift of a value in this range and a value in \p Other.
```

<a id="sym-1923979"></a>

## llvm::ConstantRange::inverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 260 · prototype

```
ConstantRange llvm::ConstantRange::inverse() const
```

Комментарий исходника

```
Return a new range that is the logical not of the current set.
```

<a id="sym-1923980"></a>

## llvm::ConstantRange::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 264 · prototype

```
void llvm::ConstantRange::print(raw_ostream & OS) const
```

Комментарий исходника

```
Print out the bounds to a stream.
```

<a id="sym-1923981"></a>

## llvm::ConstantRange::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 268 · prototype

```
void llvm::ConstantRange::dump() const
```

Комментарий исходника

```
Allow printing from a debugger easily.
```

<a id="sym-1923982"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ConstantRange.h, строка 271 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const ConstantRange & CR)
```

Границы Ctags · строки 271–274

```
272 Вызывает CR.print(OS)
273 Возвращает OS
```

<a id="sym-1923983"></a>

## llvm::ConstantInt::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 48 · prototype

```
void llvm::ConstantInt::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923984"></a>

## llvm::ConstantInt::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 49 · prototype

```
void * llvm::ConstantInt::operator new(size_t,unsigned)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923985"></a>

## llvm::ConstantInt::ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 50 · prototype

```
llvm::ConstantInt::ConstantInt(const ConstantInt &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1923986"></a>

## llvm::ConstantInt::ConstantInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 51 · prototype

```
llvm::ConstantInt::ConstantInt(IntegerType * Ty,const APInt & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923987"></a>

## llvm::ConstantInt::destroyConstantImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 55 · prototype

```
void llvm::ConstantInt::destroyConstantImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1923988"></a>

## llvm::ConstantInt::handleOperandChangeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 56 · prototype

```
Value * llvm::ConstantInt::handleOperandChangeImpl(Value * From,Value * To,Use * U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923989"></a>

## llvm::ConstantInt::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 60 · function

```
void * llvm::ConstantInt::operator new(size_t s)
```

AST · строки 60–62

```
61 Возвращает User::operator new(s, 0)
```

<a id="sym-1923990"></a>

## llvm::ConstantInt::getTrue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 64 · prototype

```
ConstantInt * llvm::ConstantInt::getTrue(LLVMContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923991"></a>

## llvm::ConstantInt::getFalse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 65 · prototype

```
ConstantInt * llvm::ConstantInt::getFalse(LLVMContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923992"></a>

## llvm::ConstantInt::getTrue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 66 · prototype

```
Constant * llvm::ConstantInt::getTrue(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923993"></a>

## llvm::ConstantInt::getFalse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 67 · prototype

```
Constant * llvm::ConstantInt::getFalse(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923994"></a>

## llvm::ConstantInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 71 · prototype

```
Constant * llvm::ConstantInt::get(Type * Ty,uint64_t V,bool isSigned=false)
```

Комментарий исходника

```
If Ty is a vector type, return a Constant with a splat of the given
value. Otherwise return a ConstantInt for the given value.
```

<a id="sym-1923995"></a>

## llvm::ConstantInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 79 · prototype

```
ConstantInt * llvm::ConstantInt::get(IntegerType * Ty,uint64_t V,bool isSigned=false)
```

Комментарий исходника

```
Return a ConstantInt with the specified integer value for the specified
type. If the type is wider than 64 bits, the value will be zero-extended
to fit the type, unless isSigned is true, in which case the value will
be interpreted as a 64-bit signed integer and sign-extended to fit
the type.
@brief Get a ConstantInt for a specific value.
```

<a id="sym-1923996"></a>

## llvm::ConstantInt::getSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 87 · prototype

```
ConstantInt * llvm::ConstantInt::getSigned(IntegerType * Ty,int64_t V)
```

Комментарий исходника

```
Return a ConstantInt with the specified value for the specified type. The
value V will be canonicalized to a an unsigned APInt. Accessing it with
either getSExtValue() or getZExtValue() will yield a correctly sized and
signed value for the type Ty.
@brief Get a ConstantInt for a specific signed value.
```

<a id="sym-1923997"></a>

## llvm::ConstantInt::getSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 88 · prototype

```
Constant * llvm::ConstantInt::getSigned(Type * Ty,int64_t V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923998"></a>

## llvm::ConstantInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 92 · prototype

```
ConstantInt * llvm::ConstantInt::get(LLVMContext & Context,const APInt & V)
```

Комментарий исходника

```
Return a ConstantInt with the specified value and an implied Type. The
type is the integer type that corresponds to the bit width of the value.
```

<a id="sym-1923999"></a>

## llvm::ConstantInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 96 · prototype

```
ConstantInt * llvm::ConstantInt::get(IntegerType * Ty,StringRef Str,uint8_t radix)
```

Комментарий исходника

```
Return a ConstantInt constructed from the string strStart with the given
radix.
```

<a id="sym-1924000"></a>

## llvm::ConstantInt::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Constants.h, строка 101 · prototype

```
Constant * llvm::ConstantInt::get(Type * Ty,const APInt & V)
```

Комментарий исходника

```
If Ty is a vector type, return a Constant with a splat of the given
value. Otherwise return a ConstantInt for the given value.
```

