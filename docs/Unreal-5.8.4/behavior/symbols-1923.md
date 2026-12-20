# Записи 1922001–1923000

[По модулям](README.md) · [Предыдущий том](symbols-1922.md) · [Следующий том](symbols-1924.md)

<a id="sym-1922001"></a>

## llvm::StackProtector::StackProtector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 112 · function

```
llvm::StackProtector::StackProtector(const TargetMachine * TM)
```

AST · строки 112–116

```
113 Инициализирует — : FunctionPass(ID), TM(TM), TLI(nullptr), Trip(TM->getTargetTriple()), SSPBufferSize(8)
115 Вызывает initializeStackProtectorPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1922002"></a>

## llvm::StackProtector::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 118 · function

```
void llvm::StackProtector::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 118–120

```
119 Вызывает AU.addPreserved<DominatorTreeWrapperPass>()
```

<a id="sym-1922003"></a>

## llvm::StackProtector::getSSPLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 122 · prototype

```
SSPLayoutKind llvm::StackProtector::getSSPLayout(const AllocaInst * AI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922004"></a>

## llvm::StackProtector::adjustForColoring

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 123 · prototype

```
void llvm::StackProtector::adjustForColoring(const AllocaInst * From,const AllocaInst * To)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922005"></a>

## llvm::StackProtector::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/StackProtector.h, строка 125 · prototype

```
bool llvm::StackProtector::runOnFunction(Function & Fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922006"></a>

## llvm::TargetLoweringObjectFileELF::TargetLoweringObjectFileELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 40 · function

```
llvm::TargetLoweringObjectFileELF::TargetLoweringObjectFileELF()
```

AST · строки 40–40

```
40 Инициализирует — : UseInitArray(false)
40 Пустое тело функции.
```

<a id="sym-1922007"></a>

## llvm::TargetLoweringObjectFileELF::~TargetLoweringObjectFileELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 42 · function

```
llvm::TargetLoweringObjectFileELF::~TargetLoweringObjectFileELF()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1922008"></a>

## llvm::TargetLoweringObjectFileELF::emitPersonalityValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 44 · prototype

```
void llvm::TargetLoweringObjectFileELF::emitPersonalityValue(MCStreamer & Streamer,const TargetMachine & TM,const MCSymbol * Sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922009"></a>

## llvm::TargetLoweringObjectFileELF::getSectionForConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 49 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::getSectionForConstant(SectionKind Kind,const Constant * C) const
```

Комментарий исходника

```
Given a constant with the SectionKind, return a section that it should be
placed in.
```

<a id="sym-1922010"></a>

## llvm::TargetLoweringObjectFileELF::getExplicitSectionGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 52 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::getExplicitSectionGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922011"></a>

## llvm::TargetLoweringObjectFileELF::SelectSectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 56 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::SelectSectionForGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922012"></a>

## llvm::TargetLoweringObjectFileELF::getSectionForJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 60 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::getSectionForJumpTable(const Function & F,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922013"></a>

## llvm::TargetLoweringObjectFileELF::shouldPutJumpTableInFunctionSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 63 · prototype

```
bool llvm::TargetLoweringObjectFileELF::shouldPutJumpTableInFunctionSection(bool UsesLabelDifference,const Function & F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922014"></a>

## llvm::TargetLoweringObjectFileELF::getTTypeGlobalReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 69 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFileELF::getTTypeGlobalReference(const GlobalValue * GV,unsigned Encoding,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922015"></a>

## llvm::TargetLoweringObjectFileELF::getCFIPersonalitySymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 75 · prototype

```
MCSymbol * llvm::TargetLoweringObjectFileELF::getCFIPersonalitySymbol(const GlobalValue * GV,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI) const
```

Комментарий исходника

```
The symbol that gets passed to .cfi_personality.
```

<a id="sym-1922016"></a>

## llvm::TargetLoweringObjectFileELF::InitializeELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 79 · prototype

```
void llvm::TargetLoweringObjectFileELF::InitializeELF(bool UseInitArray_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922017"></a>

## llvm::TargetLoweringObjectFileELF::getStaticCtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 80 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::getStaticCtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922018"></a>

## llvm::TargetLoweringObjectFileELF::getStaticDtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 82 · prototype

```
MCSection * llvm::TargetLoweringObjectFileELF::getStaticDtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922019"></a>

## llvm::TargetLoweringObjectFileMachO::~TargetLoweringObjectFileMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 90 · function

```
llvm::TargetLoweringObjectFileMachO::~TargetLoweringObjectFileMachO()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1922020"></a>

## llvm::TargetLoweringObjectFileMachO::TargetLoweringObjectFileMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 91 · prototype

```
llvm::TargetLoweringObjectFileMachO::TargetLoweringObjectFileMachO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922021"></a>

## llvm::TargetLoweringObjectFileMachO::emitModuleFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 94 · prototype

```
void llvm::TargetLoweringObjectFileMachO::emitModuleFlags(MCStreamer & Streamer,ArrayRef<Module::ModuleFlagEntry> ModuleFlags,Mangler & Mang,const TargetMachine & TM) const
```

Комментарий исходника

```
Emit the module flags that specify the garbage collection information.
```

<a id="sym-1922022"></a>

## llvm::TargetLoweringObjectFileMachO::SelectSectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 98 · prototype

```
MCSection * llvm::TargetLoweringObjectFileMachO::SelectSectionForGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922023"></a>

## llvm::TargetLoweringObjectFileMachO::getExplicitSectionGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 102 · prototype

```
MCSection * llvm::TargetLoweringObjectFileMachO::getExplicitSectionGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922024"></a>

## llvm::TargetLoweringObjectFileMachO::getSectionForConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 106 · prototype

```
MCSection * llvm::TargetLoweringObjectFileMachO::getSectionForConstant(SectionKind Kind,const Constant * C) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922025"></a>

## llvm::TargetLoweringObjectFileMachO::getTTypeGlobalReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 111 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFileMachO::getTTypeGlobalReference(const GlobalValue * GV,unsigned Encoding,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922026"></a>

## llvm::TargetLoweringObjectFileMachO::getCFIPersonalitySymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 117 · prototype

```
MCSymbol * llvm::TargetLoweringObjectFileMachO::getCFIPersonalitySymbol(const GlobalValue * GV,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI) const
```

Комментарий исходника

```
The symbol that gets passed to .cfi_personality.
```

<a id="sym-1922027"></a>

## llvm::TargetLoweringObjectFileMachO::getIndirectSymViaGOTPCRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 122 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFileMachO::getIndirectSymViaGOTPCRel(const MCSymbol * Sym,const MCValue & MV,int64_t Offset,MachineModuleInfo * MMI,MCStreamer & Streamer) const
```

Комментарий исходника

```
Get MachO PC relative GOT entry relocation
```

<a id="sym-1922028"></a>

## llvm::TargetLoweringObjectFileCOFF::~TargetLoweringObjectFileCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 132 · function

```
llvm::TargetLoweringObjectFileCOFF::~TargetLoweringObjectFileCOFF()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1922029"></a>

## llvm::TargetLoweringObjectFileCOFF::getExplicitSectionGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 134 · prototype

```
MCSection * llvm::TargetLoweringObjectFileCOFF::getExplicitSectionGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922030"></a>

## llvm::TargetLoweringObjectFileCOFF::SelectSectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 138 · prototype

```
MCSection * llvm::TargetLoweringObjectFileCOFF::SelectSectionForGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922031"></a>

## llvm::TargetLoweringObjectFileCOFF::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 142 · prototype

```
void llvm::TargetLoweringObjectFileCOFF::getNameWithPrefix(SmallVectorImpl<char> & OutName,const GlobalValue * GV,bool CannotUsePrivateLabel,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922032"></a>

## llvm::TargetLoweringObjectFileCOFF::getSectionForJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 146 · prototype

```
MCSection * llvm::TargetLoweringObjectFileCOFF::getSectionForJumpTable(const Function & F,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922033"></a>

## llvm::TargetLoweringObjectFileCOFF::emitModuleFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 151 · prototype

```
void llvm::TargetLoweringObjectFileCOFF::emitModuleFlags(MCStreamer & Streamer,ArrayRef<Module::ModuleFlagEntry> ModuleFlags,Mangler & Mang,const TargetMachine & TM) const
```

Комментарий исходника

```
Emit Obj-C garbage collection and linker options. Only linker option
emission is implemented for COFF.
```

<a id="sym-1922034"></a>

## llvm::TargetLoweringObjectFileCOFF::getStaticCtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 155 · prototype

```
MCSection * llvm::TargetLoweringObjectFileCOFF::getStaticCtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922035"></a>

## llvm::TargetLoweringObjectFileCOFF::getStaticDtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 157 · prototype

```
MCSection * llvm::TargetLoweringObjectFileCOFF::getStaticDtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922036"></a>

## llvm::TargetLoweringObjectFileCOFF::emitLinkerFlagsForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetLoweringObjectFileImpl.h, строка 160 · prototype

```
void llvm::TargetLoweringObjectFileCOFF::emitLinkerFlagsForGlobal(raw_ostream & OS,const GlobalValue * GV,const Mangler & Mang) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922037"></a>

## llvm::TargetSchedModel::computeInstrLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 44 · prototype

```
unsigned llvm::TargetSchedModel::computeInstrLatency(const MCSchedClassDesc & SCDesc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922038"></a>

## llvm::TargetSchedModel::TargetSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 47 · function

```
llvm::TargetSchedModel::TargetSchedModel()
```

AST · строки 47–47

```
47 Инициализирует — : SchedModel(MCSchedModel::GetDefaultSchedModel()), STI(nullptr), TII(nullptr)
47 Пустое тело функции.
```

<a id="sym-1922039"></a>

## llvm::TargetSchedModel::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 54 · prototype

```
void llvm::TargetSchedModel::init(const MCSchedModel & sm,const TargetSubtargetInfo * sti,const TargetInstrInfo * tii)
```

Комментарий исходника

```
\brief Initialize the machine model for instruction scheduling.

The machine model API keeps a copy of the top-level MCSchedModel table
indices and may query TargetSubtargetInfo and TargetInstrInfo to resolve
dynamic properties.
```

<a id="sym-1922040"></a>

## llvm::TargetSchedModel::resolveSchedClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 58 · prototype

```
const MCSchedClassDesc * llvm::TargetSchedModel::resolveSchedClass(const MachineInstr * MI) const
```

Комментарий исходника

```
Return the MCSchedClassDesc for this instruction.
```

<a id="sym-1922041"></a>

## llvm::TargetSchedModel::getInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 61 · function

```
const TargetInstrInfo * llvm::TargetSchedModel::getInstrInfo() const
```

AST · строки 61–61

```
61 Возвращает TII
```

<a id="sym-1922042"></a>

## llvm::TargetSchedModel::hasInstrSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 68 · prototype

```
bool llvm::TargetSchedModel::hasInstrSchedModel() const
```

Комментарий исходника

```
\brief Return true if this machine model includes an instruction-level
scheduling model.

This is more detailed than the course grain IssueWidth and default
latency properties, but separate from the per-cycle itinerary data.
```

<a id="sym-1922043"></a>

## llvm::TargetSchedModel::getMCSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 70 · function

```
const MCSchedModel * llvm::TargetSchedModel::getMCSchedModel() const
```

Применяет унарный оператор & к SchedModel и возвращает результат.

AST · строки 70–70

```
70 Возвращает &SchedModel
```

<a id="sym-1922044"></a>

## llvm::TargetSchedModel::hasInstrItineraries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 76 · prototype

```
bool llvm::TargetSchedModel::hasInstrItineraries() const
```

Комментарий исходника

```
\brief Return true if this machine model includes cycle-to-cycle itinerary
data.

This models scheduling at each stage in the processor pipeline.
```

<a id="sym-1922045"></a>

## llvm::TargetSchedModel::getInstrItineraries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 78 · function

```
const InstrItineraryData * llvm::TargetSchedModel::getInstrItineraries() const
```

AST · строки 78–82

```
79 Если (hasInstrItineraries())
80   Возвращает &InstrItins
81 Возвращает nullptr
```

<a id="sym-1922046"></a>

## llvm::TargetSchedModel::getProcessorID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 85 · function

```
unsigned llvm::TargetSchedModel::getProcessorID() const
```

Возвращает результат SchedModel.getProcessorID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает SchedModel.getProcessorID()
```

<a id="sym-1922047"></a>

## llvm::TargetSchedModel::getIssueWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 88 · function

```
unsigned llvm::TargetSchedModel::getIssueWidth() const
```

AST · строки 88–88

```
88 Возвращает SchedModel.IssueWidth
```

<a id="sym-1922048"></a>

## llvm::TargetSchedModel::getNumMicroOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 91 · prototype

```
unsigned llvm::TargetSchedModel::getNumMicroOps(const MachineInstr * MI,const MCSchedClassDesc * SC=nullptr) const
```

Комментарий исходника

```
\brief Return the number of issue slots required for this MI.
```

<a id="sym-1922049"></a>

## llvm::TargetSchedModel::getNumProcResourceKinds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 95 · function

```
unsigned llvm::TargetSchedModel::getNumProcResourceKinds() const
```

Возвращает результат SchedModel.getNumProcResourceKinds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает SchedModel.getNumProcResourceKinds()
```

<a id="sym-1922050"></a>

## llvm::TargetSchedModel::getProcResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 100 · function

```
const MCProcResourceDesc * llvm::TargetSchedModel::getProcResource(unsigned PIdx) const
```

Возвращает результат SchedModel.getProcResource с аргументами PIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает SchedModel.getProcResource(PIdx)
```

<a id="sym-1922051"></a>

## llvm::TargetSchedModel::getResourceName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 105 · function

```
const char * llvm::TargetSchedModel::getResourceName(unsigned PIdx) const
```

AST · строки 105–109

```
106 Если (!PIdx)
107   Возвращает "MOps"
108 Возвращает SchedModel.getProcResource(PIdx)->Name
```

<a id="sym-1922052"></a>

## llvm::TargetSchedModel::getWriteProcResBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 116 · function

```
ProcResIter llvm::TargetSchedModel::getWriteProcResBegin(const MCSchedClassDesc * SC) const
```

Возвращает результат STI->getWriteProcResBegin с аргументами SC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает STI->getWriteProcResBegin(SC)
```

<a id="sym-1922053"></a>

## llvm::TargetSchedModel::getWriteProcResEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 120 · function

```
ProcResIter llvm::TargetSchedModel::getWriteProcResEnd(const MCSchedClassDesc * SC) const
```

Возвращает результат STI->getWriteProcResEnd с аргументами SC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–122

```
121 Возвращает STI->getWriteProcResEnd(SC)
```

<a id="sym-1922054"></a>

## llvm::TargetSchedModel::getResourceFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 126 · function

```
unsigned llvm::TargetSchedModel::getResourceFactor(unsigned ResIdx) const
```

Возвращает результат индексирования ResourceFactors значением ResIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ResourceFactors.

AST · строки 126–128

```
127 Возвращает ResourceFactors[ResIdx]
```

<a id="sym-1922055"></a>

## llvm::TargetSchedModel::getMicroOpFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 132 · function

```
unsigned llvm::TargetSchedModel::getMicroOpFactor() const
```

AST · строки 132–134

```
133 Возвращает MicroOpFactor
```

<a id="sym-1922056"></a>

## llvm::TargetSchedModel::getLatencyFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 138 · function

```
unsigned llvm::TargetSchedModel::getLatencyFactor() const
```

AST · строки 138–140

```
139 Возвращает ResourceLCM
```

<a id="sym-1922057"></a>

## llvm::TargetSchedModel::getMicroOpBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 143 · function

```
unsigned llvm::TargetSchedModel::getMicroOpBufferSize() const
```

AST · строки 143–143

```
143 Возвращает SchedModel.MicroOpBufferSize
```

<a id="sym-1922058"></a>

## llvm::TargetSchedModel::getResourceBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 147 · function

```
int llvm::TargetSchedModel::getResourceBufferSize(unsigned PIdx) const
```

AST · строки 147–149

```
148 Возвращает SchedModel.getProcResource(PIdx)->BufferSize
```

<a id="sym-1922059"></a>

## llvm::TargetSchedModel::computeOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 156 · prototype

```
unsigned llvm::TargetSchedModel::computeOperandLatency(const MachineInstr * DefMI,unsigned DefOperIdx,const MachineInstr * UseMI,unsigned UseOperIdx) const
```

Комментарий исходника

```
\brief Compute operand latency based on the available machine model.

Compute and return the latency of the given data dependent def and use
when the operand indices are already known. UseMI may be NULL for an
unknown user.
```

<a id="sym-1922060"></a>

## llvm::TargetSchedModel::computeInstrLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 171 · prototype

```
unsigned llvm::TargetSchedModel::computeInstrLatency(const MachineInstr * MI,bool UseDefaultDefLatency=true) const
```

Комментарий исходника

```
\brief Compute the instruction latency based on the available machine
model.

Compute and return the expected latency of this instruction independent of
a particular use. computeOperandLatency is the preferred API, but this is
occasionally useful to help estimate instruction cost.

If UseDefaultDefLatency is false and no new machine sched model is
present this method falls back to TII->getInstrLatency with an empty
instruction itinerary (this is so we preserve the previous behavior of the
if converter after moving it to TargetSchedModel).
```

<a id="sym-1922061"></a>

## llvm::TargetSchedModel::computeInstrLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 173 · prototype

```
unsigned llvm::TargetSchedModel::computeInstrLatency(unsigned Opcode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922062"></a>

## llvm::TargetSchedModel::computeOutputLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/TargetSchedule.h, строка 178 · prototype

```
unsigned llvm::TargetSchedModel::computeOutputLatency(const MachineInstr * DefMI,unsigned DefIdx,const MachineInstr * DepMI) const
```

Комментарий исходника

```
\brief Output dependency latency of a pair of defs of the same register.

This is typically one cycle.
```

<a id="sym-1922063"></a>

## llvm::EVT::EVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 37 · function

```
LLVM_CONSTEXPR llvm::EVT::EVT()
```

Границы Ctags · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1922064"></a>

## llvm::EVT::EVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 38 · function

```
LLVM_CONSTEXPR llvm::EVT::EVT(MVT::SimpleValueType SVT)
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1922065"></a>

## llvm::EVT::EVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 39 · function

```
LLVM_CONSTEXPR llvm::EVT::EVT(MVT S)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1922066"></a>

## llvm::EVT::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 41 · function

```
bool llvm::EVT::operator ==(EVT VT) const
```

AST · строки 41–43

```
42 Возвращает !(*this != VT)
```

<a id="sym-1922067"></a>

## llvm::EVT::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 44 · function

```
bool llvm::EVT::operator !=(EVT VT) const
```

AST · строки 44–50

```
45 Если (V.SimpleTy != VT.V.SimpleTy)
46   Возвращает true
47 Если (V.SimpleTy < 0)
48   Возвращает LLVMTy != VT.LLVMTy
49 Возвращает false
```

<a id="sym-1922068"></a>

## llvm::EVT::getFloatingPointVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 55 · function

```
EVT llvm::EVT::getFloatingPointVT(unsigned BitWidth)
```

Возвращает результат MVT::getFloatingPointVT с аргументами BitWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает MVT::getFloatingPointVT(BitWidth)
```

<a id="sym-1922069"></a>

## llvm::EVT::getIntegerVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 61 · function

```
EVT llvm::EVT::getIntegerVT(LLVMContext & Context,unsigned BitWidth)
```

AST · строки 61–66

```
62 Объявляет — MVT M = MVT::getIntegerVT(BitWidth);
63 Если (M.SimpleTy >= 0)
64   Возвращает M
65 Возвращает getExtendedIntegerVT(Context, BitWidth)
```

<a id="sym-1922070"></a>

## llvm::EVT::getVectorVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 70 · function

```
EVT llvm::EVT::getVectorVT(LLVMContext & Context,EVT VT,unsigned NumElements)
```

AST · строки 70–75

```
71 Объявляет — MVT M = MVT::getVectorVT(VT.V, NumElements);
72 Если (M.SimpleTy >= 0)
73   Возвращает M
74 Возвращает getExtendedVectorVT(Context, VT, NumElements)
```

<a id="sym-1922071"></a>

## llvm::EVT::changeVectorElementTypeToInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 80 · function

```
EVT llvm::EVT::changeVectorElementTypeToInteger() const
```

AST · строки 80–90

```
81 Если (!isSimple())
82   Возвращает changeExtendedVectorElementTypeToInteger()
83 Объявляет — MVT EltTy = getSimpleVT().getVectorElementType();
84 Объявляет — unsigned BitWidth = EltTy.getSizeInBits();
85 Объявляет — MVT IntTy = MVT::getIntegerVT(BitWidth);
86 Объявляет — MVT VecTy = MVT::getVectorVT(IntTy, getVectorNumElements());
87 Вызывает assert(VecTy.SimpleTy >= 0 && "Simple vector VT not representable by simple integer vector VT!")
89 Возвращает VecTy
```

<a id="sym-1922072"></a>

## llvm::EVT::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 94 · function

```
bool llvm::EVT::isSimple() const
```

Результат определяет оператор >= для левого операнда V.SimpleTy и правого операнда 0.

AST · строки 94–96

```
95 Возвращает V.SimpleTy >= 0
```

<a id="sym-1922073"></a>

## llvm::EVT::isExtended

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 100 · function

```
bool llvm::EVT::isExtended() const
```

AST · строки 100–102

```
101 Возвращает !isSimple()
```

<a id="sym-1922074"></a>

## llvm::EVT::isFloatingPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 105 · function

```
bool llvm::EVT::isFloatingPoint() const
```

AST · строки 105–107

```
106 Возвращает isSimple() ? V.isFloatingPoint() : isExtendedFloatingPoint()
```

<a id="sym-1922075"></a>

## llvm::EVT::isInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 110 · function

```
bool llvm::EVT::isInteger() const
```

AST · строки 110–112

```
111 Возвращает isSimple() ? V.isInteger() : isExtendedInteger()
```

<a id="sym-1922076"></a>

## llvm::EVT::isVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 115 · function

```
bool llvm::EVT::isVector() const
```

AST · строки 115–117

```
116 Возвращает isSimple() ? V.isVector() : isExtendedVector()
```

<a id="sym-1922077"></a>

## llvm::EVT::is16BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 120 · function

```
bool llvm::EVT::is16BitVector() const
```

AST · строки 120–122

```
121 Возвращает isSimple() ? V.is16BitVector() : isExtended16BitVector()
```

<a id="sym-1922078"></a>

## llvm::EVT::is32BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 125 · function

```
bool llvm::EVT::is32BitVector() const
```

AST · строки 125–127

```
126 Возвращает isSimple() ? V.is32BitVector() : isExtended32BitVector()
```

<a id="sym-1922079"></a>

## llvm::EVT::is64BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 130 · function

```
bool llvm::EVT::is64BitVector() const
```

AST · строки 130–132

```
131 Возвращает isSimple() ? V.is64BitVector() : isExtended64BitVector()
```

<a id="sym-1922080"></a>

## llvm::EVT::is128BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 135 · function

```
bool llvm::EVT::is128BitVector() const
```

AST · строки 135–137

```
136 Возвращает isSimple() ? V.is128BitVector() : isExtended128BitVector()
```

<a id="sym-1922081"></a>

## llvm::EVT::is256BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 140 · function

```
bool llvm::EVT::is256BitVector() const
```

AST · строки 140–142

```
141 Возвращает isSimple() ? V.is256BitVector() : isExtended256BitVector()
```

<a id="sym-1922082"></a>

## llvm::EVT::is512BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 145 · function

```
bool llvm::EVT::is512BitVector() const
```

AST · строки 145–147

```
146 Возвращает isSimple() ? V.is512BitVector() : isExtended512BitVector()
```

<a id="sym-1922083"></a>

## llvm::EVT::is1024BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 150 · function

```
bool llvm::EVT::is1024BitVector() const
```

AST · строки 150–152

```
151 Возвращает isSimple() ? V.is1024BitVector() : isExtended1024BitVector()
```

<a id="sym-1922084"></a>

## llvm::EVT::isOverloaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 155 · function

```
bool llvm::EVT::isOverloaded() const
```

AST · строки 155–157

```
156 Возвращает (V==MVT::iAny || V==MVT::fAny || V==MVT::vAny || V==MVT::iPTRAny)
```

<a id="sym-1922085"></a>

## llvm::EVT::isByteSized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 160 · function

```
bool llvm::EVT::isByteSized() const
```

AST · строки 160–162

```
161 Возвращает (getSizeInBits() & 7) == 0
```

<a id="sym-1922086"></a>

## llvm::EVT::isRound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 165 · function

```
bool llvm::EVT::isRound() const
```

AST · строки 165–168

```
166 Объявляет — unsigned BitSize = getSizeInBits();
167 Возвращает BitSize >= 8 && !(BitSize & (BitSize - 1))
```

<a id="sym-1922087"></a>

## llvm::EVT::bitsEq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 171 · function

```
bool llvm::EVT::bitsEq(EVT VT) const
```

AST · строки 171–174

```
172 Если (EVT::operator==(VT))
172   Возвращает true
173 Возвращает getSizeInBits() == VT.getSizeInBits()
```

<a id="sym-1922088"></a>

## llvm::EVT::bitsGT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 177 · function

```
bool llvm::EVT::bitsGT(EVT VT) const
```

AST · строки 177–180

```
178 Если (EVT::operator==(VT))
178   Возвращает false
179 Возвращает getSizeInBits() > VT.getSizeInBits()
```

<a id="sym-1922089"></a>

## llvm::EVT::bitsGE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 183 · function

```
bool llvm::EVT::bitsGE(EVT VT) const
```

AST · строки 183–186

```
184 Если (EVT::operator==(VT))
184   Возвращает true
185 Возвращает getSizeInBits() >= VT.getSizeInBits()
```

<a id="sym-1922090"></a>

## llvm::EVT::bitsLT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 189 · function

```
bool llvm::EVT::bitsLT(EVT VT) const
```

AST · строки 189–192

```
190 Если (EVT::operator==(VT))
190   Возвращает false
191 Возвращает getSizeInBits() < VT.getSizeInBits()
```

<a id="sym-1922091"></a>

## llvm::EVT::bitsLE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 195 · function

```
bool llvm::EVT::bitsLE(EVT VT) const
```

AST · строки 195–198

```
196 Если (EVT::operator==(VT))
196   Возвращает true
197 Возвращает getSizeInBits() <= VT.getSizeInBits()
```

<a id="sym-1922092"></a>

## llvm::EVT::getSimpleVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 203 · function

```
MVT llvm::EVT::getSimpleVT() const
```

AST · строки 203–206

```
204 Вызывает assert(isSimple() && "Expected a SimpleValueType!")
205 Возвращает V
```

<a id="sym-1922093"></a>

## llvm::EVT::getScalarType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 210 · function

```
EVT llvm::EVT::getScalarType() const
```

AST · строки 210–212

```
211 Возвращает isVector() ? getVectorElementType() : *this
```

<a id="sym-1922094"></a>

## llvm::EVT::getVectorElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 216 · function

```
EVT llvm::EVT::getVectorElementType() const
```

AST · строки 216–221

```
217 Вызывает assert(isVector() && "Invalid vector type!")
218 Если (isSimple())
219   Возвращает V.getVectorElementType()
220 Возвращает getExtendedVectorElementType()
```

<a id="sym-1922095"></a>

## llvm::EVT::getVectorNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 225 · function

```
unsigned llvm::EVT::getVectorNumElements() const
```

AST · строки 225–230

```
226 Вызывает assert(isVector() && "Invalid vector type!")
227 Если (isSimple())
228   Возвращает V.getVectorNumElements()
229 Возвращает getExtendedVectorNumElements()
```

<a id="sym-1922096"></a>

## llvm::EVT::getSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 233 · function

```
unsigned llvm::EVT::getSizeInBits() const
```

AST · строки 233–237

```
234 Если (isSimple())
235   Возвращает V.getSizeInBits()
236 Возвращает getExtendedSizeInBits()
```

<a id="sym-1922097"></a>

## llvm::EVT::getScalarSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 239 · function

```
unsigned llvm::EVT::getScalarSizeInBits() const
```

AST · строки 239–241

```
240 Возвращает getScalarType().getSizeInBits()
```

<a id="sym-1922098"></a>

## llvm::EVT::getStoreSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 245 · function

```
unsigned llvm::EVT::getStoreSize() const
```

AST · строки 245–247

```
246 Возвращает (getSizeInBits() + 7) / 8
```

<a id="sym-1922099"></a>

## llvm::EVT::getStoreSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 251 · function

```
unsigned llvm::EVT::getStoreSizeInBits() const
```

AST · строки 251–253

```
252 Возвращает getStoreSize() * 8
```

<a id="sym-1922100"></a>

## llvm::EVT::getRoundIntegerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 258 · function

```
EVT llvm::EVT::getRoundIntegerType(LLVMContext & Context) const
```

AST · строки 258–264

```
259 Вызывает assert(isInteger() && !isVector() && "Invalid integer type!")
260 Объявляет — unsigned BitWidth = getSizeInBits();
261 Если (BitWidth <= 8)
262   Возвращает EVT(MVT::i8)
263 Возвращает getIntegerVT(Context, 1 << Log2_32_Ceil(BitWidth))
```

<a id="sym-1922101"></a>

## llvm::EVT::getHalfSizedIntegerVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 270 · function

```
EVT llvm::EVT::getHalfSizedIntegerVT(LLVMContext & Context) const
```

AST · строки 270–280

```
271 Вызывает assert(isInteger() && !isVector() && "Invalid integer type!")
272 Объявляет — unsigned EVTSize = getSizeInBits();
273 Цикл — for (unsigned IntVT = MVT::FIRST_INTEGER_VALUETYPE; IntVT <= MVT::LAST_INTEGER_VALUETYPE; ++IntVT)
275   Объявляет — EVT HalfVT = EVT((MVT::SimpleValueType)IntVT);
276   Если (HalfVT.getSizeInBits() * 2 >= EVTSize)
277     Возвращает HalfVT
279 Возвращает getIntegerVT(Context, (EVTSize + 1) / 2)
```

<a id="sym-1922102"></a>

## llvm::EVT::widenIntegerVectorElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 284 · function

```
EVT llvm::EVT::widenIntegerVectorElementType(LLVMContext & Context) const
```

AST · строки 284–288

```
285 Объявляет — EVT EltVT = getVectorElementType();
286 Записывает в EltVT значение EVT::getIntegerVT(Context, 2 * EltVT.getSizeInBits())
287 Возвращает EVT::getVectorVT(Context, EltVT, getVectorNumElements())
```

<a id="sym-1922103"></a>

## llvm::EVT::isPow2VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 291 · function

```
bool llvm::EVT::isPow2VectorType() const
```

AST · строки 291–294

```
292 Объявляет — unsigned NElts = getVectorNumElements();
293 Возвращает !(NElts & (NElts - 1))
```

<a id="sym-1922104"></a>

## llvm::EVT::getPow2VectorType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 298 · function

```
EVT llvm::EVT::getPow2VectorType(LLVMContext & Context) const
```

AST · строки 298–307

```
299 Если (!isPow2VectorType())
300   Объявляет — unsigned NElts = getVectorNumElements();
301   Объявляет — unsigned Pow2NElts = 1 << Log2_32_Ceil(NElts);
302   Возвращает EVT::getVectorVT(Context, getVectorElementType(), Pow2NElts)
304 Иначе
305   Возвращает *this
```

<a id="sym-1922105"></a>

## llvm::EVT::getEVTString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 311 · prototype

```
std::string llvm::EVT::getEVTString() const
```

Комментарий исходника

```
getEVTString - This function returns value type as a string,
e.g. "i32".
```

<a id="sym-1922106"></a>

## llvm::EVT::getTypeForEVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 316 · prototype

```
Type * llvm::EVT::getTypeForEVT(LLVMContext & Context) const
```

Комментарий исходника

```
getTypeForEVT - This method returns an LLVM type corresponding to the
specified EVT.  For integer types, this returns an unsigned type.  Note
that this will abort for types that cannot be represented.
```

<a id="sym-1922107"></a>

## llvm::EVT::getEVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 321 · prototype

```
EVT llvm::EVT::getEVT(Type * Ty,bool HandleUnknown=false)
```

Комментарий исходника

```
getEVT - Return the value type corresponding to the specified type.
This returns all pointers as iPTR.  If HandleUnknown is true, unknown
types are returned as Other, otherwise they are invalid.
```

<a id="sym-1922108"></a>

## llvm::EVT::getRawBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 323 · function

```
intptr_t llvm::EVT::getRawBits() const
```

AST · строки 323–328

```
324 Если (isSimple())
325   Возвращает V.SimpleTy
326 Иначе
327   Возвращает (intptr_t)(LLVMTy)
```

<a id="sym-1922109"></a>

## llvm::EVT::compareRawBits::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 333 · function

```
bool llvm::EVT::compareRawBits::operator ()(EVT L,EVT R) const
```

AST · строки 333–338

```
334 Если (L.V.SimpleTy == R.V.SimpleTy)
335   Возвращает L.LLVMTy < R.LLVMTy
336 Иначе
337   Возвращает L.V.SimpleTy < R.V.SimpleTy
```

<a id="sym-1922110"></a>

## llvm::EVT::changeExtendedVectorElementTypeToInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 345 · prototype

```
EVT llvm::EVT::changeExtendedVectorElementTypeToInteger() const
```

Комментарий исходника

```
Methods for handling the Extended-type case in functions above.
These are all out-of-line to prevent users of this header file
from having a dependency on Type.h.
```

<a id="sym-1922111"></a>

## llvm::EVT::getExtendedIntegerVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 346 · prototype

```
EVT llvm::EVT::getExtendedIntegerVT(LLVMContext & C,unsigned BitWidth)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 65](symbols-1923.md#sym-1922069)

<a id="sym-1922112"></a>

## llvm::EVT::getExtendedVectorVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 347 · prototype

```
EVT llvm::EVT::getExtendedVectorVT(LLVMContext & C,EVT VT,unsigned NumElements)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-1923.md#sym-1922070)

<a id="sym-1922113"></a>

## llvm::EVT::isExtendedFloatingPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 349 · prototype

```
bool llvm::EVT::isExtendedFloatingPoint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922114"></a>

## llvm::EVT::isExtendedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 350 · prototype

```
bool llvm::EVT::isExtendedInteger() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922115"></a>

## llvm::EVT::isExtendedVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 351 · prototype

```
bool llvm::EVT::isExtendedVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922116"></a>

## llvm::EVT::isExtended16BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 352 · prototype

```
bool llvm::EVT::isExtended16BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922117"></a>

## llvm::EVT::isExtended32BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 353 · prototype

```
bool llvm::EVT::isExtended32BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922118"></a>

## llvm::EVT::isExtended64BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 354 · prototype

```
bool llvm::EVT::isExtended64BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922119"></a>

## llvm::EVT::isExtended128BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 355 · prototype

```
bool llvm::EVT::isExtended128BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922120"></a>

## llvm::EVT::isExtended256BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 356 · prototype

```
bool llvm::EVT::isExtended256BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922121"></a>

## llvm::EVT::isExtended512BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 357 · prototype

```
bool llvm::EVT::isExtended512BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922122"></a>

## llvm::EVT::isExtended1024BitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 358 · prototype

```
bool llvm::EVT::isExtended1024BitVector() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922123"></a>

## llvm::EVT::getExtendedVectorElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 359 · prototype

```
EVT llvm::EVT::getExtendedVectorElementType() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 220](symbols-1923.md#sym-1922094)

<a id="sym-1922124"></a>

## llvm::EVT::getExtendedVectorNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 360 · prototype

```
unsigned llvm::EVT::getExtendedVectorNumElements() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 229](symbols-1923.md#sym-1922095)

<a id="sym-1922125"></a>

## llvm::EVT::getExtendedSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ValueTypes.h, строка 361 · prototype

```
unsigned llvm::EVT::getExtendedSizeInBits() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 236](symbols-1923.md#sym-1922096)

<a id="sym-1922126"></a>

## llvm::VirtRegMap::createSpillSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 64 · prototype

```
unsigned llvm::VirtRegMap::createSpillSlot(const TargetRegisterClass * RC)
```

Комментарий исходника

```
createSpillSlot - Allocate a spill slot for RC from MFI.
```

<a id="sym-1922127"></a>

## llvm::VirtRegMap::VirtRegMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 66 · prototype

```
llvm::VirtRegMap::VirtRegMap(const VirtRegMap &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1922128"></a>

## llvm::VirtRegMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 67 · prototype

```
void llvm::VirtRegMap::operator =(const VirtRegMap &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1922129"></a>

## llvm::VirtRegMap::VirtRegMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 71 · function

```
llvm::VirtRegMap::VirtRegMap()
```

AST · строки 71–72

```
71 Инициализирует — : MachineFunctionPass(ID), Virt2PhysMap(NO_PHYS_REG), Virt2StackSlotMap(NO_STACK_SLOT), Virt2SplitMap(0)
72 Пустое тело функции.
```

<a id="sym-1922130"></a>

## llvm::VirtRegMap::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 73 · prototype

```
bool llvm::VirtRegMap::runOnMachineFunction(MachineFunction & MF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922131"></a>

## llvm::VirtRegMap::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 75 · function

```
void llvm::VirtRegMap::getAnalysisUsage(AnalysisUsage & AU) const
```

AST · строки 75–78

```
76 Вызывает AU.setPreservesAll()
77 Вызывает MachineFunctionPass::getAnalysisUsage(AU)
```

<a id="sym-1922132"></a>

## llvm::VirtRegMap::getMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 80 · function

```
MachineFunction & llvm::VirtRegMap::getMachineFunction() const
```

Границы Ctags · строки 80–83

```
81 Вызывает assert(MF && "getMachineFunction called before runOnMachineFunction")
82 Возвращает *MF
```

<a id="sym-1922133"></a>

## llvm::VirtRegMap::getRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 85 · function

```
MachineRegisterInfo & llvm::VirtRegMap::getRegInfo() const
```

Границы Ctags · строки 85–85

```
85 Возвращает *MRI
```

<a id="sym-1922134"></a>

## llvm::VirtRegMap::getTargetRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 86 · function

```
const TargetRegisterInfo & llvm::VirtRegMap::getTargetRegInfo() const
```

Границы Ctags · строки 86–86

```
86 Возвращает *TRI
```

<a id="sym-1922135"></a>

## llvm::VirtRegMap::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 88 · prototype

```
void llvm::VirtRegMap::grow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 126](symbols-1923.md#sym-1922140)

<a id="sym-1922136"></a>

## llvm::VirtRegMap::hasPhys

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 92 · function

```
bool llvm::VirtRegMap::hasPhys(unsigned virtReg) const
```

AST · строки 92–94

```
93 Возвращает getPhys(virtReg) != NO_PHYS_REG
```

<a id="sym-1922137"></a>

## llvm::VirtRegMap::getPhys

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 98 · function

```
unsigned llvm::VirtRegMap::getPhys(unsigned virtReg) const
```

AST · строки 98–101

```
99 Вызывает assert(TargetRegisterInfo::isVirtualRegister(virtReg))
100 Возвращает Virt2PhysMap[virtReg]
```

<a id="sym-1922138"></a>

## llvm::VirtRegMap::assignVirt2Phys

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 105 · function

```
void llvm::VirtRegMap::assignVirt2Phys(unsigned virtReg,unsigned physReg)
```

AST · строки 105–112

```
106 Вызывает assert(TargetRegisterInfo::isVirtualRegister(virtReg) && TargetRegisterInfo::isPhysicalRegister(physReg))
108 Вызывает assert(Virt2PhysMap[virtReg] == NO_PHYS_REG && "attempt to assign physical register to already mapped " "virtual register")
111 Записывает в Virt2PhysMap[virtReg] значение physReg
```

<a id="sym-1922139"></a>

## llvm::VirtRegMap::clearVirt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 116 · function

```
void llvm::VirtRegMap::clearVirt(unsigned virtReg)
```

AST · строки 116–121

```
117 Вызывает assert(TargetRegisterInfo::isVirtualRegister(virtReg))
118 Вызывает assert(Virt2PhysMap[virtReg] != NO_PHYS_REG && "attempt to clear a not assigned virtual register")
120 Записывает в Virt2PhysMap[virtReg] значение NO_PHYS_REG
```

<a id="sym-1922140"></a>

## llvm::VirtRegMap::clearAllVirt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 124 · function

```
void llvm::VirtRegMap::clearAllVirt()
```

AST · строки 124–127

```
125 Вызывает Virt2PhysMap.clear()
126 Вызывает grow()
```

<a id="sym-1922141"></a>

## llvm::VirtRegMap::hasPreferredPhys

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 130 · prototype

```
bool llvm::VirtRegMap::hasPreferredPhys(unsigned VirtReg)
```

Комментарий исходника

```
@brief returns true if VirtReg is assigned to its preferred physreg.
```

<a id="sym-1922142"></a>

## llvm::VirtRegMap::hasKnownPreference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 135 · prototype

```
bool llvm::VirtRegMap::hasKnownPreference(unsigned VirtReg)
```

Комментарий исходника

```
@brief returns true if VirtReg has a known preferred register.
This returns false if VirtReg has a preference that is a virtual
register that hasn't been assigned yet.
```

<a id="sym-1922143"></a>

## llvm::VirtRegMap::setIsSplitFromReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 138 · function

```
void llvm::VirtRegMap::setIsSplitFromReg(unsigned virtReg,unsigned SReg)
```

AST · строки 138–140

```
139 Записывает в Virt2SplitMap[virtReg] значение SReg
```

<a id="sym-1922144"></a>

## llvm::VirtRegMap::getPreSplitReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 143 · function

```
unsigned llvm::VirtRegMap::getPreSplitReg(unsigned virtReg) const
```

Возвращает результат индексирования Virt2SplitMap значением virtReg. Проверка допустимости индекса внутри оператора [] зависит от типа Virt2SplitMap.

AST · строки 143–145

```
144 Возвращает Virt2SplitMap[virtReg]
```

<a id="sym-1922145"></a>

## llvm::VirtRegMap::getOriginal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 151 · function

```
unsigned llvm::VirtRegMap::getOriginal(unsigned VirtReg) const
```

AST · строки 151–154

```
152 Объявляет — unsigned Orig = getPreSplitReg(VirtReg);
153 Возвращает Orig ? Orig : VirtReg
```

<a id="sym-1922146"></a>

## llvm::VirtRegMap::isAssignedReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 158 · function

```
bool llvm::VirtRegMap::isAssignedReg(unsigned virtReg) const
```

AST · строки 158–164

```
159 Если (getStackSlot(virtReg) == NO_STACK_SLOT)
160   Возвращает true
163 Возвращает (Virt2SplitMap[virtReg] && Virt2PhysMap[virtReg] != NO_PHYS_REG)
```

<a id="sym-1922147"></a>

## llvm::VirtRegMap::getStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 168 · function

```
int llvm::VirtRegMap::getStackSlot(unsigned virtReg) const
```

AST · строки 168–171

```
169 Вызывает assert(TargetRegisterInfo::isVirtualRegister(virtReg))
170 Возвращает Virt2StackSlotMap[virtReg]
```

<a id="sym-1922148"></a>

## llvm::VirtRegMap::assignVirt2StackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 175 · prototype

```
int llvm::VirtRegMap::assignVirt2StackSlot(unsigned virtReg)
```

Комментарий исходника

```
@brief create a mapping for the specifed virtual register to
the next available stack slot
```

<a id="sym-1922149"></a>

## llvm::VirtRegMap::assignVirt2StackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 178 · prototype

```
void llvm::VirtRegMap::assignVirt2StackSlot(unsigned virtReg,int frameIndex)
```

Комментарий исходника

```
@brief create a mapping for the specified virtual register to
the specified stack slot
```

<a id="sym-1922150"></a>

## llvm::VirtRegMap::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 180 · prototype

```
void llvm::VirtRegMap::print(raw_ostream & OS,const Module * M=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922151"></a>

## llvm::VirtRegMap::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 181 · prototype

```
void llvm::VirtRegMap::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922152"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/VirtRegMap.h, строка 184 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const VirtRegMap & VRM)
```

Границы Ctags · строки 184–187

```
185 Вызывает VRM.print(OS)
186 Возвращает OS
```

<a id="sym-1922153"></a>

## llvm::ActionHandler::ActionHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 36 · function

```
llvm::ActionHandler::ActionHandler(BasicBlock * BB,ActionType Type)
```

AST · строки 36–37

```
37 Инициализирует — : StartBB(BB), Type(Type), EHState(-1), HandlerBlockOrFunc(nullptr)
37 Пустое тело функции.
```

<a id="sym-1922154"></a>

## llvm::ActionHandler::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 39 · function

```
ActionType llvm::ActionHandler::getType() const
```

AST · строки 39–39

```
39 Возвращает Type
```

<a id="sym-1922155"></a>

## llvm::ActionHandler::getStartBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 40 · function

```
BasicBlock * llvm::ActionHandler::getStartBlock() const
```

AST · строки 40–40

```
40 Возвращает StartBB
```

<a id="sym-1922156"></a>

## llvm::ActionHandler::hasBeenProcessed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 42 · function

```
bool llvm::ActionHandler::hasBeenProcessed()
```

Результат определяет оператор != для левого операнда HandlerBlockOrFunc и правого операнда nullptr.

AST · строки 42–42

```
42 Возвращает HandlerBlockOrFunc != nullptr
```

<a id="sym-1922157"></a>

## llvm::ActionHandler::setHandlerBlockOrFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 44 · function

```
void llvm::ActionHandler::setHandlerBlockOrFunc(Constant * F)
```

Выполняет присваивание HandlerBlockOrFunc из F. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в HandlerBlockOrFunc значение F
```

<a id="sym-1922158"></a>

## llvm::ActionHandler::getHandlerBlockOrFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 45 · function

```
Constant * llvm::ActionHandler::getHandlerBlockOrFunc()
```

AST · строки 45–45

```
45 Возвращает HandlerBlockOrFunc
```

<a id="sym-1922159"></a>

## llvm::ActionHandler::setEHState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 47 · function

```
void llvm::ActionHandler::setEHState(int State)
```

Выполняет присваивание EHState из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в EHState значение State
```

<a id="sym-1922160"></a>

## llvm::ActionHandler::getEHState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 48 · function

```
int llvm::ActionHandler::getEHState() const
```

AST · строки 48–48

```
48 Возвращает EHState
```

<a id="sym-1922161"></a>

## llvm::CatchHandler::CatchHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 61 · function

```
llvm::CatchHandler::CatchHandler(BasicBlock * BB,Constant * Selector,BasicBlock * NextBB)
```

AST · строки 61–64

```
62 Инициализирует — : ActionHandler(BB, ActionType::Catch), Selector(Selector), NextBB(NextBB), ExceptionObjectVar(nullptr), ExceptionObjectIndex(-1)
64 Пустое тело функции.
```

<a id="sym-1922162"></a>

## llvm::CatchHandler::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 67 · function

```
bool llvm::CatchHandler::classof(const ActionHandler * H)
```

AST · строки 67–69

```
68 Возвращает H->getType() == ActionType::Catch
```

<a id="sym-1922163"></a>

## llvm::CatchHandler::getSelector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 71 · function

```
Constant * llvm::CatchHandler::getSelector() const
```

AST · строки 71–71

```
71 Возвращает Selector
```

<a id="sym-1922164"></a>

## llvm::CatchHandler::getNextBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 72 · function

```
BasicBlock * llvm::CatchHandler::getNextBB() const
```

AST · строки 72–72

```
72 Возвращает NextBB
```

<a id="sym-1922165"></a>

## llvm::CatchHandler::getExceptionVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 74 · function

```
const Value * llvm::CatchHandler::getExceptionVar()
```

AST · строки 74–74

```
74 Возвращает ExceptionObjectVar
```

<a id="sym-1922166"></a>

## llvm::CatchHandler::getReturnTargets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 75 · function

```
TinyPtrVector<BasicBlock * > & llvm::CatchHandler::getReturnTargets()
```

Границы Ctags · строки 75–75

```
75 Возвращает ReturnTargets
```

<a id="sym-1922167"></a>

## llvm::CatchHandler::setExceptionVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 77 · function

```
void llvm::CatchHandler::setExceptionVar(const Value * Val)
```

Выполняет присваивание ExceptionObjectVar из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в ExceptionObjectVar значение Val
```

<a id="sym-1922168"></a>

## llvm::CatchHandler::setExceptionVarIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 78 · function

```
void llvm::CatchHandler::setExceptionVarIndex(int Index)
```

Выполняет присваивание ExceptionObjectIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в ExceptionObjectIndex значение Index
```

<a id="sym-1922169"></a>

## llvm::CatchHandler::getExceptionVarIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 79 · function

```
int llvm::CatchHandler::getExceptionVarIndex() const
```

AST · строки 79–79

```
79 Возвращает ExceptionObjectIndex
```

<a id="sym-1922170"></a>

## llvm::CatchHandler::setReturnTargets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 80 · function

```
void llvm::CatchHandler::setReturnTargets(TinyPtrVector<BasicBlock * > & Targets)
```

Выполняет присваивание ReturnTargets из Targets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–82

```
81 Записывает в ReturnTargets значение Targets
```

<a id="sym-1922171"></a>

## llvm::CleanupHandler::CleanupHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 102 · function

```
llvm::CleanupHandler::CleanupHandler(BasicBlock * BB)
```

AST · строки 102–102

```
102 Инициализирует — : ActionHandler(BB, ActionType::Cleanup)
102 Пустое тело функции.
```

<a id="sym-1922172"></a>

## llvm::CleanupHandler::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 105 · function

```
bool llvm::CleanupHandler::classof(const ActionHandler * H)
```

AST · строки 105–107

```
106 Возвращает H->getType() == ActionType::Cleanup
```

<a id="sym-1922173"></a>

## llvm::parseEHActions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 110 · prototype

```
void llvm::parseEHActions(const IntrinsicInst * II,SmallVectorImpl<std::unique_ptr<ActionHandler>> & Actions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922174"></a>

## llvm::WinEHFuncInfo::WinEHFuncInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 155 · function

```
llvm::WinEHFuncInfo::WinEHFuncInfo()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1922175"></a>

## llvm::calculateWinCXXEHStateNumbers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/WinEHFuncInfo.h, строка 161 · prototype

```
void llvm::calculateWinCXXEHStateNumbers(const Function * ParentFn,WinEHFuncInfo & FuncInfo)
```

Комментарий исходника

```
Analyze the IR in ParentFn and it's handlers to build WinEHFuncInfo, which
describes the state numbers and tables used by __CxxFrameHandler3. This
analysis assumes that WinEHPrepare has already been run.
```

<a id="sym-1922176"></a>

## llvm::DILineInfo::DILineInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 37 · function

```
llvm::DILineInfo::DILineInfo()
```

AST · строки 37–38

```
38 Инициализирует — : FileName("<invalid>"), FunctionName("<invalid>"), Line(0), Column(0)
38 Пустое тело функции.
```

<a id="sym-1922177"></a>

## llvm::DILineInfo::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 40 · function

```
bool llvm::DILineInfo::operator ==(const DILineInfo & RHS) const
```

AST · строки 40–43

```
41 Возвращает Line == RHS.Line && Column == RHS.Column && FileName == RHS.FileName && FunctionName == RHS.FunctionName
```

<a id="sym-1922178"></a>

## llvm::DILineInfo::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 44 · function

```
bool llvm::DILineInfo::operator !=(const DILineInfo & RHS) const
```

AST · строки 44–46

```
45 Возвращает !(*this == RHS)
```

<a id="sym-1922179"></a>

## llvm::DIInliningInfo::DIInliningInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 55 · function

```
llvm::DIInliningInfo::DIInliningInfo()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1922180"></a>

## llvm::DIInliningInfo::getFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 56 · function

```
DILineInfo llvm::DIInliningInfo::getFrame(unsigned Index) const
```

AST · строки 56–59

```
57 Вызывает assert(Index < Frames.size())
58 Возвращает Frames[Index]
```

<a id="sym-1922181"></a>

## llvm::DIInliningInfo::getNumberOfFrames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 60 · function

```
uint32_t llvm::DIInliningInfo::getNumberOfFrames() const
```

Возвращает результат Frames.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает Frames.size()
```

<a id="sym-1922182"></a>

## llvm::DIInliningInfo::addFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 63 · function

```
void llvm::DIInliningInfo::addFrame(const DILineInfo & Frame)
```

Передаёт управление Frames.push_back с аргументами Frame. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает Frames.push_back(Frame)
```

<a id="sym-1922183"></a>

## llvm::DILineInfoSpecifier::DILineInfoSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 81 · function

```
llvm::DILineInfoSpecifier::DILineInfoSpecifier(FileLineInfoKind FLIKind=FileLineInfoKind::Default,FunctionNameKind FNKind=FunctionNameKind::None)
```

AST · строки 81–83

```
83 Инициализирует — : FLIKind(FLIKind), FNKind(FNKind)
83 Пустое тело функции.
```

<a id="sym-1922184"></a>

## llvm::DIContext::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 122 · function

```
DIContextKind llvm::DIContext::getKind() const
```

AST · строки 122–122

```
122 Возвращает Kind
```

<a id="sym-1922185"></a>

## llvm::DIContext::DIContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 124 · function

```
llvm::DIContext::DIContext(DIContextKind K)
```

AST · строки 124–124

```
124 Инициализирует — : Kind(K)
124 Пустое тело функции.
```

<a id="sym-1922186"></a>

## llvm::DIContext::~DIContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 125 · function

```
llvm::DIContext::~DIContext()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1922187"></a>

## llvm::DIContext::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 127 · prototype

```
void llvm::DIContext::dump(raw_ostream & OS,DIDumpType DumpType=DIDT_All)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922188"></a>

## llvm::DIContext::getLineInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 129 · prototype

```
DILineInfo llvm::DIContext::getLineInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922189"></a>

## llvm::DIContext::getLineInfoForAddressRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 131 · prototype

```
DILineInfoTable llvm::DIContext::getLineInfoForAddressRange(uint64_t Address,uint64_t Size,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922190"></a>

## llvm::DIContext::getInliningInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 133 · prototype

```
DIInliningInfo llvm::DIContext::getInliningInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922191"></a>

## llvm::LoadedObjectInfo::~LoadedObjectInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 144 · prototype

```
llvm::LoadedObjectInfo::~LoadedObjectInfo()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1922192"></a>

## llvm::LoadedObjectInfo::getSectionLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 153 · prototype

```
uint64_t llvm::LoadedObjectInfo::getSectionLoadAddress(StringRef Name) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922193"></a>

## llvm::LoadedObjectInfo::getLoadedSectionContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 165 · function

```
bool llvm::LoadedObjectInfo::getLoadedSectionContents(StringRef Name,StringRef & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–167

```
166 Возвращает false
```

<a id="sym-1922194"></a>

## llvm::LoadedObjectInfo::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DIContext.h, строка 172 · prototype

```
std::unique_ptr<LoadedObjectInfo> llvm::LoadedObjectInfo::clone() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922195"></a>

## llvm::DWARFAbbreviationDeclaration::AttributeSpec::AttributeSpec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 23 · function

```
llvm::DWARFAbbreviationDeclaration::AttributeSpec::AttributeSpec(uint16_t Attr,uint16_t Form)
```

AST · строки 23–23

```
23 Инициализирует — : Attr(Attr), Form(Form)
23 Пустое тело функции.
```

<a id="sym-1922196"></a>

## llvm::DWARFAbbreviationDeclaration::DWARFAbbreviationDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 29 · prototype

```
llvm::DWARFAbbreviationDeclaration::DWARFAbbreviationDeclaration()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922197"></a>

## llvm::DWARFAbbreviationDeclaration::getCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 31 · function

```
uint32_t llvm::DWARFAbbreviationDeclaration::getCode() const
```

AST · строки 31–31

```
31 Возвращает Code
```

<a id="sym-1922198"></a>

## llvm::DWARFAbbreviationDeclaration::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 32 · function

```
uint32_t llvm::DWARFAbbreviationDeclaration::getTag() const
```

AST · строки 32–32

```
32 Возвращает Tag
```

<a id="sym-1922199"></a>

## llvm::DWARFAbbreviationDeclaration::hasChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 33 · function

```
bool llvm::DWARFAbbreviationDeclaration::hasChildren() const
```

AST · строки 33–33

```
33 Возвращает HasChildren
```

<a id="sym-1922200"></a>

## llvm::DWARFAbbreviationDeclaration::attributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 38 · function

```
attr_iterator_range llvm::DWARFAbbreviationDeclaration::attributes() const
```

AST · строки 38–40

```
39 Возвращает attr_iterator_range(AttributeSpecs.begin(), AttributeSpecs.end())
```

<a id="sym-1922201"></a>

## llvm::DWARFAbbreviationDeclaration::getFormByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 42 · function

```
uint16_t llvm::DWARFAbbreviationDeclaration::getFormByIndex(uint32_t idx) const
```

AST · строки 42–44

```
43 Возвращает idx < AttributeSpecs.size() ? AttributeSpecs[idx].Form : 0
```

<a id="sym-1922202"></a>

## llvm::DWARFAbbreviationDeclaration::findAttributeIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 46 · prototype

```
uint32_t llvm::DWARFAbbreviationDeclaration::findAttributeIndex(uint16_t attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922203"></a>

## llvm::DWARFAbbreviationDeclaration::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 47 · prototype

```
bool llvm::DWARFAbbreviationDeclaration::extract(DataExtractor Data,uint32_t * OffsetPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922204"></a>

## llvm::DWARFAbbreviationDeclaration::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 48 · prototype

```
void llvm::DWARFAbbreviationDeclaration::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922205"></a>

## llvm::DWARFAbbreviationDeclaration::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAbbreviationDeclaration.h, строка 51 · prototype

```
void llvm::DWARFAbbreviationDeclaration::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922206"></a>

## llvm::DWARFAcceleratorTable::DWARFAcceleratorTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAcceleratorTable.h, строка 44 · function

```
llvm::DWARFAcceleratorTable::DWARFAcceleratorTable(DataExtractor AccelSection,DataExtractor StringSection,const RelocAddrMap & Relocs)
```

AST · строки 44–46

```
46 Инициализирует — : AccelSection(AccelSection), StringSection(StringSection), Relocs(Relocs)
46 Пустое тело функции.
```

<a id="sym-1922207"></a>

## llvm::DWARFAcceleratorTable::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAcceleratorTable.h, строка 48 · prototype

```
bool llvm::DWARFAcceleratorTable::extract()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922208"></a>

## llvm::DWARFAcceleratorTable::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFAcceleratorTable.h, строка 49 · prototype

```
void llvm::DWARFAcceleratorTable::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922209"></a>

## llvm::DWARFCompileUnit::DWARFCompileUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFCompileUnit.h, строка 19 · function

```
llvm::DWARFCompileUnit::DWARFCompileUnit(DWARFContext & Context,const DWARFSection & Section,const DWARFDebugAbbrev * DA,StringRef RS,StringRef SS,StringRef SOS,StringRef AOS,bool LE,const DWARFUnitSectionBase & UnitSection)
```

AST · строки 19–23

```
23 Инициализирует — : DWARFUnit(Context, Section, DA, RS, SS, SOS, AOS, LE, UnitSection)
23 Пустое тело функции.
```

<a id="sym-1922210"></a>

## llvm::DWARFCompileUnit::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFCompileUnit.h, строка 24 · prototype

```
void llvm::DWARFCompileUnit::dump(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922211"></a>

## llvm::DWARFContext::DWARFContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 54 · prototype

```
llvm::DWARFContext::DWARFContext(DWARFContext &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1922212"></a>

## llvm::DWARFContext::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 55 · prototype

```
DWARFContext & llvm::DWARFContext::operator =(DWARFContext &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1922213"></a>

## llvm::DWARFContext::parseCompileUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 59 · prototype

```
void llvm::DWARFContext::parseCompileUnits()
```

Комментарий исходника

```
Read compile units from the debug_info section (if necessary)
and store them in CUs.
```

<a id="sym-1922214"></a>

## llvm::DWARFContext::parseTypeUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 63 · prototype

```
void llvm::DWARFContext::parseTypeUnits()
```

Комментарий исходника

```
Read type units from the debug_types sections (if necessary)
and store them in TUs.
```

<a id="sym-1922215"></a>

## llvm::DWARFContext::parseDWOCompileUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 67 · prototype

```
void llvm::DWARFContext::parseDWOCompileUnits()
```

Комментарий исходника

```
Read compile units from the debug_info.dwo section (if necessary)
and store them in DWOCUs.
```

<a id="sym-1922216"></a>

## llvm::DWARFContext::parseDWOTypeUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 71 · prototype

```
void llvm::DWARFContext::parseDWOTypeUnits()
```

Комментарий исходника

```
Read type units from the debug_types.dwo section (if necessary)
and store them in DWOTUs.
```

<a id="sym-1922217"></a>

## llvm::DWARFContext::DWARFContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 74 · function

```
llvm::DWARFContext::DWARFContext()
```

AST · строки 74–74

```
74 Инициализирует — : DIContext(CK_DWARF)
74 Пустое тело функции.
```

<a id="sym-1922218"></a>

## llvm::DWARFContext::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 76 · function

```
bool llvm::DWARFContext::classof(const DIContext * DICtx)
```

AST · строки 76–78

```
77 Возвращает DICtx->getKind() == CK_DWARF
```

<a id="sym-1922219"></a>

## llvm::DWARFContext::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 80 · prototype

```
void llvm::DWARFContext::dump(raw_ostream & OS,DIDumpType DumpType=DIDT_All)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922220"></a>

## llvm::DWARFContext::compile_units

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 87 · function

```
cu_iterator_range llvm::DWARFContext::compile_units()
```

AST · строки 87–90

```
88 Вызывает parseCompileUnits()
89 Возвращает cu_iterator_range(CUs.begin(), CUs.end())
```

<a id="sym-1922221"></a>

## llvm::DWARFContext::type_unit_sections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 93 · function

```
tu_section_iterator_range llvm::DWARFContext::type_unit_sections()
```

AST · строки 93–96

```
94 Вызывает parseTypeUnits()
95 Возвращает tu_section_iterator_range(TUs.begin(), TUs.end())
```

<a id="sym-1922222"></a>

## llvm::DWARFContext::dwo_compile_units

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 99 · function

```
cu_iterator_range llvm::DWARFContext::dwo_compile_units()
```

AST · строки 99–102

```
100 Вызывает parseDWOCompileUnits()
101 Возвращает cu_iterator_range(DWOCUs.begin(), DWOCUs.end())
```

<a id="sym-1922223"></a>

## llvm::DWARFContext::dwo_type_unit_sections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 105 · function

```
tu_section_iterator_range llvm::DWARFContext::dwo_type_unit_sections()
```

AST · строки 105–108

```
106 Вызывает parseDWOTypeUnits()
107 Возвращает tu_section_iterator_range(DWOTUs.begin(), DWOTUs.end())
```

<a id="sym-1922224"></a>

## llvm::DWARFContext::getNumCompileUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 111 · function

```
unsigned llvm::DWARFContext::getNumCompileUnits()
```

AST · строки 111–114

```
112 Вызывает parseCompileUnits()
113 Возвращает CUs.size()
```

<a id="sym-1922225"></a>

## llvm::DWARFContext::getNumTypeUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 117 · function

```
unsigned llvm::DWARFContext::getNumTypeUnits()
```

AST · строки 117–120

```
118 Вызывает parseTypeUnits()
119 Возвращает TUs.size()
```

<a id="sym-1922226"></a>

## llvm::DWARFContext::getNumDWOCompileUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 123 · function

```
unsigned llvm::DWARFContext::getNumDWOCompileUnits()
```

AST · строки 123–126

```
124 Вызывает parseDWOCompileUnits()
125 Возвращает DWOCUs.size()
```

<a id="sym-1922227"></a>

## llvm::DWARFContext::getNumDWOTypeUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 129 · function

```
unsigned llvm::DWARFContext::getNumDWOTypeUnits()
```

AST · строки 129–132

```
130 Вызывает parseDWOTypeUnits()
131 Возвращает DWOTUs.size()
```

<a id="sym-1922228"></a>

## llvm::DWARFContext::getCompileUnitAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 135 · function

```
DWARFCompileUnit * llvm::DWARFContext::getCompileUnitAtIndex(unsigned index)
```

AST · строки 135–138

```
136 Вызывает parseCompileUnits()
137 Возвращает CUs[index].get()
```

<a id="sym-1922229"></a>

## llvm::DWARFContext::getDWOCompileUnitAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 141 · function

```
DWARFCompileUnit * llvm::DWARFContext::getDWOCompileUnitAtIndex(unsigned index)
```

AST · строки 141–144

```
142 Вызывает parseDWOCompileUnits()
143 Возвращает DWOCUs[index].get()
```

<a id="sym-1922230"></a>

## llvm::DWARFContext::getDebugAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 147 · prototype

```
const DWARFDebugAbbrev * llvm::DWARFContext::getDebugAbbrev()
```

Комментарий исходника

```
Get a pointer to the parsed DebugAbbrev object.
```

<a id="sym-1922231"></a>

## llvm::DWARFContext::getDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 150 · prototype

```
const DWARFDebugLoc * llvm::DWARFContext::getDebugLoc()
```

Комментарий исходника

```
Get a pointer to the parsed DebugLoc object.
```

<a id="sym-1922232"></a>

## llvm::DWARFContext::getDebugAbbrevDWO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 153 · prototype

```
const DWARFDebugAbbrev * llvm::DWARFContext::getDebugAbbrevDWO()
```

Комментарий исходника

```
Get a pointer to the parsed dwo abbreviations object.
```

<a id="sym-1922233"></a>

## llvm::DWARFContext::getDebugLocDWO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 156 · prototype

```
const DWARFDebugLocDWO * llvm::DWARFContext::getDebugLocDWO()
```

Комментарий исходника

```
Get a pointer to the parsed DebugLoc object.
```

<a id="sym-1922234"></a>

## llvm::DWARFContext::getDebugAranges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 159 · prototype

```
const DWARFDebugAranges * llvm::DWARFContext::getDebugAranges()
```

Комментарий исходника

```
Get a pointer to the parsed DebugAranges object.
```

<a id="sym-1922235"></a>

## llvm::DWARFContext::getDebugFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 162 · prototype

```
const DWARFDebugFrame * llvm::DWARFContext::getDebugFrame()
```

Комментарий исходника

```
Get a pointer to the parsed frame information object.
```

<a id="sym-1922236"></a>

## llvm::DWARFContext::getLineTableForUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 165 · prototype

```
const DWARFDebugLine::LineTable * llvm::DWARFContext::getLineTableForUnit(DWARFUnit * cu)
```

Комментарий исходника

```
Get a pointer to a parsed line table corresponding to a compile unit.
```

<a id="sym-1922237"></a>

## llvm::DWARFContext::getLineInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 167 · prototype

```
DILineInfo llvm::DWARFContext::getLineInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922238"></a>

## llvm::DWARFContext::getLineInfoForAddressRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 169 · prototype

```
DILineInfoTable llvm::DWARFContext::getLineInfoForAddressRange(uint64_t Address,uint64_t Size,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922239"></a>

## llvm::DWARFContext::getInliningInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 171 · prototype

```
DIInliningInfo llvm::DWARFContext::getInliningInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922240"></a>

## llvm::DWARFContext::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 174 · prototype

```
bool llvm::DWARFContext::isLittleEndian() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922241"></a>

## llvm::DWARFContext::getAddressSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 175 · prototype

```
uint8_t llvm::DWARFContext::getAddressSize() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922242"></a>

## llvm::DWARFContext::getInfoSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 176 · prototype

```
const DWARFSection & llvm::DWARFContext::getInfoSection()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922243"></a>

## llvm::DWARFContext::getTypesSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 179 · prototype

```
const TypeSectionMap & llvm::DWARFContext::getTypesSections()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922244"></a>

## llvm::DWARFContext::getAbbrevSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 180 · prototype

```
StringRef llvm::DWARFContext::getAbbrevSection()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922245"></a>

## llvm::DWARFContext::getLocSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 181 · prototype

```
const DWARFSection & llvm::DWARFContext::getLocSection()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922246"></a>

## llvm::DWARFContext::getARangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 182 · prototype

```
StringRef llvm::DWARFContext::getARangeSection()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922247"></a>

## llvm::DWARFContext::getDebugFrameSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 183 · prototype

```
StringRef llvm::DWARFContext::getDebugFrameSection()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922248"></a>

## llvm::DWARFContext::getLineSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 184 · prototype

```
const DWARFSection & llvm::DWARFContext::getLineSection()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922249"></a>

## llvm::DWARFContext::getStringSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 185 · prototype

```
StringRef llvm::DWARFContext::getStringSection()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922250"></a>

## llvm::DWARFContext::getRangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 186 · prototype

```
StringRef llvm::DWARFContext::getRangeSection()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922251"></a>

## llvm::DWARFContext::getPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 187 · prototype

```
StringRef llvm::DWARFContext::getPubNamesSection()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922252"></a>

## llvm::DWARFContext::getPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 188 · prototype

```
StringRef llvm::DWARFContext::getPubTypesSection()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922253"></a>

## llvm::DWARFContext::getGnuPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 189 · prototype

```
StringRef llvm::DWARFContext::getGnuPubNamesSection()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922254"></a>

## llvm::DWARFContext::getGnuPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 190 · prototype

```
StringRef llvm::DWARFContext::getGnuPubTypesSection()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922255"></a>

## llvm::DWARFContext::getInfoDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 193 · prototype

```
const DWARFSection & llvm::DWARFContext::getInfoDWOSection()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922256"></a>

## llvm::DWARFContext::getTypesDWOSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 194 · prototype

```
const TypeSectionMap & llvm::DWARFContext::getTypesDWOSections()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922257"></a>

## llvm::DWARFContext::getAbbrevDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 195 · prototype

```
StringRef llvm::DWARFContext::getAbbrevDWOSection()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922258"></a>

## llvm::DWARFContext::getLineDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 196 · prototype

```
const DWARFSection & llvm::DWARFContext::getLineDWOSection()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922259"></a>

## llvm::DWARFContext::getLocDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 197 · prototype

```
const DWARFSection & llvm::DWARFContext::getLocDWOSection()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922260"></a>

## llvm::DWARFContext::getStringDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 198 · prototype

```
StringRef llvm::DWARFContext::getStringDWOSection()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922261"></a>

## llvm::DWARFContext::getStringOffsetDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 199 · prototype

```
StringRef llvm::DWARFContext::getStringOffsetDWOSection()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922262"></a>

## llvm::DWARFContext::getRangeDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 200 · prototype

```
StringRef llvm::DWARFContext::getRangeDWOSection()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922263"></a>

## llvm::DWARFContext::getAddrSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 201 · prototype

```
StringRef llvm::DWARFContext::getAddrSection()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922264"></a>

## llvm::DWARFContext::getAppleNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 202 · prototype

```
const DWARFSection & llvm::DWARFContext::getAppleNamesSection()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922265"></a>

## llvm::DWARFContext::getAppleTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 203 · prototype

```
const DWARFSection & llvm::DWARFContext::getAppleTypesSection()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922266"></a>

## llvm::DWARFContext::getAppleNamespacesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 204 · prototype

```
const DWARFSection & llvm::DWARFContext::getAppleNamespacesSection()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922267"></a>

## llvm::DWARFContext::getAppleObjCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 205 · prototype

```
const DWARFSection & llvm::DWARFContext::getAppleObjCSection()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922268"></a>

## llvm::DWARFContext::isSupportedVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 207 · function

```
bool llvm::DWARFContext::isSupportedVersion(unsigned version)
```

AST · строки 207–209

```
208 Возвращает version == 2 || version == 3 || version == 4
```

<a id="sym-1922269"></a>

## llvm::DWARFContext::getCompileUnitForOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 212 · prototype

```
DWARFCompileUnit * llvm::DWARFContext::getCompileUnitForOffset(uint32_t Offset)
```

Комментарий исходника

```
Return the compile unit that includes an offset (relative to .debug_info).
```

<a id="sym-1922270"></a>

## llvm::DWARFContext::getCompileUnitForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 216 · prototype

```
DWARFCompileUnit * llvm::DWARFContext::getCompileUnitForAddress(uint64_t Address)
```

Комментарий исходника

```
Return the compile unit which contains instruction with provided
address.
```

<a id="sym-1922271"></a>

## llvm::DWARFContextInMemory::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 223 · prototype

```
void llvm::DWARFContextInMemory::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922272"></a>

## llvm::DWARFContextInMemory::DWARFContextInMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 258 · prototype

```
llvm::DWARFContextInMemory::DWARFContextInMemory(const object::ObjectFile & Obj,const LoadedObjectInfo * L=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922273"></a>

## llvm::DWARFContextInMemory::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 260 · function

```
bool llvm::DWARFContextInMemory::isLittleEndian() const
```

AST · строки 260–260

```
260 Возвращает IsLittleEndian
```

<a id="sym-1922274"></a>

## llvm::DWARFContextInMemory::getAddressSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 261 · function

```
uint8_t llvm::DWARFContextInMemory::getAddressSize() const
```

AST · строки 261–261

```
261 Возвращает AddressSize
```

<a id="sym-1922275"></a>

## llvm::DWARFContextInMemory::getInfoSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 262 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getInfoSection()
```

Границы Ctags · строки 262–262

```
262 Возвращает InfoSection
```

<a id="sym-1922276"></a>

## llvm::DWARFContextInMemory::getTypesSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 263 · function

```
const TypeSectionMap & llvm::DWARFContextInMemory::getTypesSections()
```

Границы Ctags · строки 263–263

```
263 Возвращает TypesSections
```

<a id="sym-1922277"></a>

## llvm::DWARFContextInMemory::getAbbrevSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 264 · function

```
StringRef llvm::DWARFContextInMemory::getAbbrevSection()
```

AST · строки 264–264

```
264 Возвращает AbbrevSection
```

<a id="sym-1922278"></a>

## llvm::DWARFContextInMemory::getLocSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 265 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getLocSection()
```

Границы Ctags · строки 265–265

```
265 Возвращает LocSection
```

<a id="sym-1922279"></a>

## llvm::DWARFContextInMemory::getARangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 266 · function

```
StringRef llvm::DWARFContextInMemory::getARangeSection()
```

AST · строки 266–266

```
266 Возвращает ARangeSection
```

<a id="sym-1922280"></a>

## llvm::DWARFContextInMemory::getDebugFrameSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 267 · function

```
StringRef llvm::DWARFContextInMemory::getDebugFrameSection()
```

AST · строки 267–267

```
267 Возвращает DebugFrameSection
```

<a id="sym-1922281"></a>

## llvm::DWARFContextInMemory::getLineSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 268 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getLineSection()
```

Границы Ctags · строки 268–268

```
268 Возвращает LineSection
```

<a id="sym-1922282"></a>

## llvm::DWARFContextInMemory::getStringSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 269 · function

```
StringRef llvm::DWARFContextInMemory::getStringSection()
```

AST · строки 269–269

```
269 Возвращает StringSection
```

<a id="sym-1922283"></a>

## llvm::DWARFContextInMemory::getRangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 270 · function

```
StringRef llvm::DWARFContextInMemory::getRangeSection()
```

AST · строки 270–270

```
270 Возвращает RangeSection
```

<a id="sym-1922284"></a>

## llvm::DWARFContextInMemory::getPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 271 · function

```
StringRef llvm::DWARFContextInMemory::getPubNamesSection()
```

AST · строки 271–271

```
271 Возвращает PubNamesSection
```

<a id="sym-1922285"></a>

## llvm::DWARFContextInMemory::getPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 272 · function

```
StringRef llvm::DWARFContextInMemory::getPubTypesSection()
```

AST · строки 272–272

```
272 Возвращает PubTypesSection
```

<a id="sym-1922286"></a>

## llvm::DWARFContextInMemory::getGnuPubNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 273 · function

```
StringRef llvm::DWARFContextInMemory::getGnuPubNamesSection()
```

AST · строки 273–273

```
273 Возвращает GnuPubNamesSection
```

<a id="sym-1922287"></a>

## llvm::DWARFContextInMemory::getGnuPubTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 274 · function

```
StringRef llvm::DWARFContextInMemory::getGnuPubTypesSection()
```

AST · строки 274–274

```
274 Возвращает GnuPubTypesSection
```

<a id="sym-1922288"></a>

## llvm::DWARFContextInMemory::getAppleNamesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 275 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getAppleNamesSection()
```

Границы Ctags · строки 275–275

```
275 Возвращает AppleNamesSection
```

<a id="sym-1922289"></a>

## llvm::DWARFContextInMemory::getAppleTypesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 276 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getAppleTypesSection()
```

Границы Ctags · строки 276–276

```
276 Возвращает AppleTypesSection
```

<a id="sym-1922290"></a>

## llvm::DWARFContextInMemory::getAppleNamespacesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 277 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getAppleNamespacesSection()
```

Границы Ctags · строки 277–277

```
277 Возвращает AppleNamespacesSection
```

<a id="sym-1922291"></a>

## llvm::DWARFContextInMemory::getAppleObjCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 278 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getAppleObjCSection()
```

Границы Ctags · строки 278–278

```
278 Возвращает AppleObjCSection
```

<a id="sym-1922292"></a>

## llvm::DWARFContextInMemory::getInfoDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 281 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getInfoDWOSection()
```

Границы Ctags · строки 281–281

```
281 Возвращает InfoDWOSection
```

<a id="sym-1922293"></a>

## llvm::DWARFContextInMemory::getTypesDWOSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 282 · function

```
const TypeSectionMap & llvm::DWARFContextInMemory::getTypesDWOSections()
```

Границы Ctags · строки 282–284

```
283 Возвращает TypesDWOSections
```

<a id="sym-1922294"></a>

## llvm::DWARFContextInMemory::getAbbrevDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 285 · function

```
StringRef llvm::DWARFContextInMemory::getAbbrevDWOSection()
```

AST · строки 285–285

```
285 Возвращает AbbrevDWOSection
```

<a id="sym-1922295"></a>

## llvm::DWARFContextInMemory::getLineDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 286 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getLineDWOSection()
```

Границы Ctags · строки 286–286

```
286 Возвращает LineDWOSection
```

<a id="sym-1922296"></a>

## llvm::DWARFContextInMemory::getLocDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 287 · function

```
const DWARFSection & llvm::DWARFContextInMemory::getLocDWOSection()
```

Границы Ctags · строки 287–287

```
287 Возвращает LocDWOSection
```

<a id="sym-1922297"></a>

## llvm::DWARFContextInMemory::getStringDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 288 · function

```
StringRef llvm::DWARFContextInMemory::getStringDWOSection()
```

AST · строки 288–288

```
288 Возвращает StringDWOSection
```

<a id="sym-1922298"></a>

## llvm::DWARFContextInMemory::getStringOffsetDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 289 · function

```
StringRef llvm::DWARFContextInMemory::getStringOffsetDWOSection()
```

AST · строки 289–291

```
290 Возвращает StringOffsetDWOSection
```

<a id="sym-1922299"></a>

## llvm::DWARFContextInMemory::getRangeDWOSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 292 · function

```
StringRef llvm::DWARFContextInMemory::getRangeDWOSection()
```

AST · строки 292–292

```
292 Возвращает RangeDWOSection
```

<a id="sym-1922300"></a>

## llvm::DWARFContextInMemory::getAddrSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFContext.h, строка 293 · function

```
StringRef llvm::DWARFContextInMemory::getAddrSection()
```

AST · строки 293–295

```
294 Возвращает AddrSection
```

<a id="sym-1922301"></a>

## llvm::DWARFAbbreviationDeclarationSet::DWARFAbbreviationDeclarationSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 28 · prototype

```
llvm::DWARFAbbreviationDeclarationSet::DWARFAbbreviationDeclarationSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922302"></a>

## llvm::DWARFAbbreviationDeclarationSet::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 30 · function

```
uint32_t llvm::DWARFAbbreviationDeclarationSet::getOffset() const
```

AST · строки 30–30

```
30 Возвращает Offset
```

<a id="sym-1922303"></a>

## llvm::DWARFAbbreviationDeclarationSet::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 31 · prototype

```
void llvm::DWARFAbbreviationDeclarationSet::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922304"></a>

## llvm::DWARFAbbreviationDeclarationSet::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 32 · prototype

```
bool llvm::DWARFAbbreviationDeclarationSet::extract(DataExtractor Data,uint32_t * OffsetPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922305"></a>

## llvm::DWARFAbbreviationDeclarationSet::getAbbreviationDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 35 · prototype

```
const DWARFAbbreviationDeclaration * llvm::DWARFAbbreviationDeclarationSet::getAbbreviationDeclaration(uint32_t AbbrCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922306"></a>

## llvm::DWARFAbbreviationDeclarationSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 38 · prototype

```
void llvm::DWARFAbbreviationDeclarationSet::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922307"></a>

## llvm::DWARFDebugAbbrev::DWARFDebugAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 49 · prototype

```
llvm::DWARFDebugAbbrev::DWARFDebugAbbrev()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922308"></a>

## llvm::DWARFDebugAbbrev::getAbbreviationDeclarationSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 52 · prototype

```
const DWARFAbbreviationDeclarationSet * llvm::DWARFDebugAbbrev::getAbbreviationDeclarationSet(uint64_t CUAbbrOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922309"></a>

## llvm::DWARFDebugAbbrev::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 54 · prototype

```
void llvm::DWARFDebugAbbrev::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922310"></a>

## llvm::DWARFDebugAbbrev::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 55 · prototype

```
void llvm::DWARFDebugAbbrev::extract(DataExtractor Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922311"></a>

## llvm::DWARFDebugAbbrev::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAbbrev.h, строка 58 · prototype

```
void llvm::DWARFDebugAbbrev::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922312"></a>

## llvm::DWARFDebugArangeSet::Descriptor::getEndAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 43 · function

```
uint64_t llvm::DWARFDebugArangeSet::Descriptor::getEndAddress() const
```

AST · строки 43–43

```
43 Возвращает Address + Length
```

<a id="sym-1922313"></a>

## llvm::DWARFDebugArangeSet::DWARFDebugArangeSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 55 · function

```
llvm::DWARFDebugArangeSet::DWARFDebugArangeSet()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает clear()
```

<a id="sym-1922314"></a>

## llvm::DWARFDebugArangeSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 56 · prototype

```
void llvm::DWARFDebugArangeSet::clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1923.md#sym-1922313)

<a id="sym-1922315"></a>

## llvm::DWARFDebugArangeSet::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 57 · prototype

```
bool llvm::DWARFDebugArangeSet::extract(DataExtractor data,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922316"></a>

## llvm::DWARFDebugArangeSet::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 58 · prototype

```
void llvm::DWARFDebugArangeSet::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922317"></a>

## llvm::DWARFDebugArangeSet::getCompileUnitDIEOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 60 · function

```
uint32_t llvm::DWARFDebugArangeSet::getCompileUnitDIEOffset() const
```

AST · строки 60–60

```
60 Возвращает HeaderData.CuOffset
```

<a id="sym-1922318"></a>

## llvm::DWARFDebugArangeSet::descriptors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugArangeSet.h, строка 62 · function

```
desc_iterator_range llvm::DWARFDebugArangeSet::descriptors() const
```

AST · строки 62–65

```
63 Возвращает desc_iterator_range(ArangeDescriptors.begin(), ArangeDescriptors.end())
```

<a id="sym-1922319"></a>

## llvm::DWARFDebugAranges::generate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 23 · prototype

```
void llvm::DWARFDebugAranges::generate(DWARFContext * CTX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922320"></a>

## llvm::DWARFDebugAranges::findAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 24 · prototype

```
uint32_t llvm::DWARFDebugAranges::findAddress(uint64_t Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922321"></a>

## llvm::DWARFDebugAranges::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 27 · prototype

```
void llvm::DWARFDebugAranges::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922322"></a>

## llvm::DWARFDebugAranges::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 28 · prototype

```
void llvm::DWARFDebugAranges::extract(DataExtractor DebugArangesData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922323"></a>

## llvm::DWARFDebugAranges::appendRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 31 · prototype

```
void llvm::DWARFDebugAranges::appendRange(uint32_t CUOffset,uint64_t LowPC,uint64_t HighPC)
```

Комментарий исходника

```
Call appendRange multiple times and then call construct.
```

<a id="sym-1922324"></a>

## llvm::DWARFDebugAranges::construct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 32 · prototype

```
void llvm::DWARFDebugAranges::construct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922325"></a>

## llvm::DWARFDebugAranges::Range::Range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 35 · function

```
llvm::DWARFDebugAranges::Range::Range(uint64_t LowPC=-1ULL,uint64_t HighPC=-1ULL,uint32_t CUOffset=-1U)
```

AST · строки 35–37

```
37 Инициализирует — : LowPC(LowPC), Length(HighPC - LowPC), CUOffset(CUOffset)
37 Пустое тело функции.
```

<a id="sym-1922326"></a>

## llvm::DWARFDebugAranges::Range::setHighPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 39 · function

```
void llvm::DWARFDebugAranges::Range::setHighPC(uint64_t HighPC)
```

AST · строки 39–44

```
40 Если (HighPC == -1ULL || HighPC <= LowPC)
41   Записывает в Length значение 0
42 Иначе
43   Записывает в Length значение HighPC - LowPC
```

<a id="sym-1922327"></a>

## llvm::DWARFDebugAranges::Range::HighPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 45 · function

```
uint64_t llvm::DWARFDebugAranges::Range::HighPC() const
```

AST · строки 45–49

```
46 Если (Length)
47   Возвращает LowPC + Length
48 Возвращает -1ULL
```

<a id="sym-1922328"></a>

## llvm::DWARFDebugAranges::Range::containsAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 51 · function

```
bool llvm::DWARFDebugAranges::Range::containsAddress(uint64_t Address) const
```

AST · строки 51–53

```
52 Возвращает LowPC <= Address && Address < HighPC()
```

<a id="sym-1922329"></a>

## llvm::DWARFDebugAranges::Range::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 54 · function

```
bool llvm::DWARFDebugAranges::Range::operator <(const Range & other) const
```

Результат определяет оператор < для левого операнда LowPC и правого операнда other.LowPC.

AST · строки 54–56

```
55 Возвращает LowPC < other.LowPC
```

<a id="sym-1922330"></a>

## llvm::DWARFDebugAranges::RangeEndpoint::RangeEndpoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 68 · function

```
llvm::DWARFDebugAranges::RangeEndpoint::RangeEndpoint(uint64_t Address,uint32_t CUOffset,bool IsRangeStart)
```

AST · строки 68–69

```
69 Инициализирует — : Address(Address), CUOffset(CUOffset), IsRangeStart(IsRangeStart)
69 Пустое тело функции.
```

<a id="sym-1922331"></a>

## llvm::DWARFDebugAranges::RangeEndpoint::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugAranges.h, строка 71 · function

```
bool llvm::DWARFDebugAranges::RangeEndpoint::operator <(const RangeEndpoint & Other) const
```

Результат определяет оператор < для левого операнда Address и правого операнда Other.Address.

AST · строки 71–73

```
72 Возвращает Address < Other.Address
```

<a id="sym-1922332"></a>

## llvm::DWARFDebugFrame::DWARFDebugFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugFrame.h, строка 26 · prototype

```
llvm::DWARFDebugFrame::DWARFDebugFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922333"></a>

## llvm::DWARFDebugFrame::~DWARFDebugFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugFrame.h, строка 27 · prototype

```
llvm::DWARFDebugFrame::~DWARFDebugFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922334"></a>

## llvm::DWARFDebugFrame::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugFrame.h, строка 30 · prototype

```
void llvm::DWARFDebugFrame::dump(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Dump the section data into the given stream.
```

<a id="sym-1922335"></a>

## llvm::DWARFDebugFrame::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugFrame.h, строка 34 · prototype

```
void llvm::DWARFDebugFrame::parse(DataExtractor Data)
```

Комментарий исходника

```
\brief Parse the section from raw data.
data is assumed to be pointing to the beginning of the section.
```

<a id="sym-1922336"></a>

## llvm::DWARFDebugInfoEntryMinimal::DWARFDebugInfoEntryMinimal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 38 · function

```
llvm::DWARFDebugInfoEntryMinimal::DWARFDebugInfoEntryMinimal()
```

AST · строки 38–39

```
39 Инициализирует — : Offset(0), SiblingIdx(0), AbbrevDecl(nullptr)
39 Пустое тело функции.
```

<a id="sym-1922337"></a>

## llvm::DWARFDebugInfoEntryMinimal::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 41 · prototype

```
void llvm::DWARFDebugInfoEntryMinimal::dump(raw_ostream & OS,DWARFUnit * u,unsigned recurseDepth,unsigned indent=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922338"></a>

## llvm::DWARFDebugInfoEntryMinimal::dumpAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 43 · prototype

```
void llvm::DWARFDebugInfoEntryMinimal::dumpAttribute(raw_ostream & OS,DWARFUnit * u,uint32_t * offset_ptr,uint16_t attr,uint16_t form,unsigned indent=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922339"></a>

## llvm::DWARFDebugInfoEntryMinimal::extractFast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 49 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::extractFast(const DWARFUnit * U,uint32_t * OffsetPtr)
```

Комментарий исходника

```
Extracts a debug info entry, which is a child of a given unit,
starting at a given offset. If DIE can't be extracted, returns false and
doesn't change OffsetPtr.
```

<a id="sym-1922340"></a>

## llvm::DWARFDebugInfoEntryMinimal::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 51 · function

```
uint32_t llvm::DWARFDebugInfoEntryMinimal::getTag() const
```

AST · строки 51–51

```
51 Возвращает AbbrevDecl ? AbbrevDecl->getTag() : 0
```

<a id="sym-1922341"></a>

## llvm::DWARFDebugInfoEntryMinimal::isNULL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 52 · function

```
bool llvm::DWARFDebugInfoEntryMinimal::isNULL() const
```

Результат определяет оператор == для левого операнда AbbrevDecl и правого операнда nullptr.

AST · строки 52–52

```
52 Возвращает AbbrevDecl == nullptr
```

<a id="sym-1922342"></a>

## llvm::DWARFDebugInfoEntryMinimal::isSubprogramDIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 55 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::isSubprogramDIE() const
```

Комментарий исходника

```
Returns true if DIE represents a subprogram (not inlined).
```

<a id="sym-1922343"></a>

## llvm::DWARFDebugInfoEntryMinimal::isSubroutineDIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 58 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::isSubroutineDIE() const
```

Комментарий исходника

```
Returns true if DIE represents a subprogram or an inlined
subroutine.
```

<a id="sym-1922344"></a>

## llvm::DWARFDebugInfoEntryMinimal::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 60 · function

```
uint32_t llvm::DWARFDebugInfoEntryMinimal::getOffset() const
```

AST · строки 60–60

```
60 Возвращает Offset
```

<a id="sym-1922345"></a>

## llvm::DWARFDebugInfoEntryMinimal::hasChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 61 · function

```
bool llvm::DWARFDebugInfoEntryMinimal::hasChildren() const
```

AST · строки 61–61

```
61 Возвращает !isNULL() && AbbrevDecl->hasChildren()
```

<a id="sym-1922346"></a>

## llvm::DWARFDebugInfoEntryMinimal::getSibling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 65 · function

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFDebugInfoEntryMinimal::getSibling() const
```

AST · строки 65–67

```
66 Возвращает SiblingIdx > 0 ? this + SiblingIdx : nullptr
```

<a id="sym-1922347"></a>

## llvm::DWARFDebugInfoEntryMinimal::getFirstChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 72 · function

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFDebugInfoEntryMinimal::getFirstChild() const
```

AST · строки 72–74

```
73 Возвращает hasChildren() ? this + 1 : nullptr
```

<a id="sym-1922348"></a>

## llvm::DWARFDebugInfoEntryMinimal::setSibling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 76 · function

```
void llvm::DWARFDebugInfoEntryMinimal::setSibling(const DWARFDebugInfoEntryMinimal * Sibling)
```

AST · строки 76–83

```
77 Если (Sibling)
80   Записывает в SiblingIdx значение Sibling - this
81 Иначе
82   Записывает в SiblingIdx значение 0
```

<a id="sym-1922349"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAbbreviationDeclarationPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 85 · function

```
const DWARFAbbreviationDeclaration * llvm::DWARFDebugInfoEntryMinimal::getAbbreviationDeclarationPtr() const
```

AST · строки 85–87

```
86 Возвращает AbbrevDecl
```

<a id="sym-1922350"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 89 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::getAttributeValue(const DWARFUnit * U,const uint16_t Attr,DWARFFormValue & FormValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922351"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 92 · prototype

```
const char * llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsString(const DWARFUnit * U,const uint16_t Attr,const char * FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922352"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 95 · prototype

```
uint64_t llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsAddress(const DWARFUnit * U,const uint16_t Attr,uint64_t FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922353"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsUnsignedConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 98 · prototype

```
uint64_t llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsUnsignedConstant(const DWARFUnit * U,const uint16_t Attr,uint64_t FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922354"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 102 · prototype

```
uint64_t llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsReference(const DWARFUnit * U,const uint16_t Attr,uint64_t FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922355"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsSectionOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 105 · prototype

```
uint64_t llvm::DWARFDebugInfoEntryMinimal::getAttributeValueAsSectionOffset(const DWARFUnit * U,const uint16_t Attr,uint64_t FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922356"></a>

## llvm::DWARFDebugInfoEntryMinimal::getRangesBaseAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 109 · prototype

```
uint64_t llvm::DWARFDebugInfoEntryMinimal::getRangesBaseAttribute(const DWARFUnit * U,uint64_t FailValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922357"></a>

## llvm::DWARFDebugInfoEntryMinimal::getLowAndHighPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 113 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::getLowAndHighPC(const DWARFUnit * U,uint64_t & LowPC,uint64_t & HighPC) const
```

Комментарий исходника

```
Retrieves DW_AT_low_pc and DW_AT_high_pc from CU.
Returns true if both attributes are present.
```

<a id="sym-1922358"></a>

## llvm::DWARFDebugInfoEntryMinimal::getAddressRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 116 · prototype

```
DWARFAddressRangesVector llvm::DWARFDebugInfoEntryMinimal::getAddressRanges(const DWARFUnit * U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922359"></a>

## llvm::DWARFDebugInfoEntryMinimal::collectChildrenAddressRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 118 · prototype

```
void llvm::DWARFDebugInfoEntryMinimal::collectChildrenAddressRanges(const DWARFUnit * U,DWARFAddressRangesVector & Ranges) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922360"></a>

## llvm::DWARFDebugInfoEntryMinimal::addressRangeContainsAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 121 · prototype

```
bool llvm::DWARFDebugInfoEntryMinimal::addressRangeContainsAddress(const DWARFUnit * U,const uint64_t Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922361"></a>

## llvm::DWARFDebugInfoEntryMinimal::getSubroutineName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 128 · prototype

```
const char * llvm::DWARFDebugInfoEntryMinimal::getSubroutineName(const DWARFUnit * U,DINameKind Kind) const
```

Комментарий исходника

```
If a DIE represents a subprogram (or inlined subroutine),
returns its mangled name (or short name, if mangled is missing).
This name may be fetched from specification or abstract origin
for this subprogram. Returns null if no name is found.
```

<a id="sym-1922362"></a>

## llvm::DWARFDebugInfoEntryMinimal::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 133 · prototype

```
const char * llvm::DWARFDebugInfoEntryMinimal::getName(const DWARFUnit * U,DINameKind Kind) const
```

Комментарий исходника

```
Return the DIE name resolving DW_AT_sepcification or
DW_AT_abstract_origin references if necessary.
Returns null if no name is found.
```

<a id="sym-1922363"></a>

## llvm::DWARFDebugInfoEntryMinimal::getCallerFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 137 · prototype

```
void llvm::DWARFDebugInfoEntryMinimal::getCallerFrame(const DWARFUnit * U,uint32_t & CallFile,uint32_t & CallLine,uint32_t & CallColumn) const
```

Комментарий исходника

```
Retrieves values of DW_AT_call_file, DW_AT_call_line and
DW_AT_call_column from DIE (or zeroes if they are missing).
```

<a id="sym-1922364"></a>

## llvm::DWARFDebugInfoEntryMinimal::getInlinedChainForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 144 · prototype

```
DWARFDebugInfoEntryInlinedChain llvm::DWARFDebugInfoEntryMinimal::getInlinedChainForAddress(const DWARFUnit * U,const uint64_t Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922365"></a>

## llvm::DWARFDebugInfoEntryInlinedChain::DWARFDebugInfoEntryInlinedChain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugInfoEntry.h, строка 153 · function

```
llvm::DWARFDebugInfoEntryInlinedChain::DWARFDebugInfoEntryInlinedChain()
```

AST · строки 153–153

```
153 Инициализирует — : U(nullptr)
153 Пустое тело функции.
```

<a id="sym-1922366"></a>

## llvm::DWARFDebugLine::DWARFDebugLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 26 · function

```
llvm::DWARFDebugLine::DWARFDebugLine(const RelocAddrMap * LineInfoRelocMap)
```

AST · строки 26–26

```
26 Инициализирует — : RelocMap(LineInfoRelocMap)
26 Пустое тело функции.
```

<a id="sym-1922367"></a>

## llvm::DWARFDebugLine::FileNameEntry::FileNameEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 28 · function

```
llvm::DWARFDebugLine::FileNameEntry::FileNameEntry()
```

AST · строки 28–28

```
28 Инициализирует — : Name(nullptr), DirIdx(0), ModTime(0), Length(0)
28 Пустое тело функции.
```

<a id="sym-1922368"></a>

## llvm::DWARFDebugLine::Prologue::Prologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 37 · prototype

```
llvm::DWARFDebugLine::Prologue::Prologue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922369"></a>

## llvm::DWARFDebugLine::Prologue::sizeofTotalLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 67 · function

```
uint32_t llvm::DWARFDebugLine::Prologue::sizeofTotalLength() const
```

Выбирает возвращаемое выражение по условию IsDWARF64. При истинном условии вычисляется 12, при ложном — 4.

AST · строки 67–69

```
68 Возвращает IsDWARF64 ? 12 : 4
```

<a id="sym-1922370"></a>

## llvm::DWARFDebugLine::Prologue::sizeofPrologueLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 70 · function

```
uint32_t llvm::DWARFDebugLine::Prologue::sizeofPrologueLength() const
```

Выбирает возвращаемое выражение по условию IsDWARF64. При истинном условии вычисляется 8, при ложном — 4.

AST · строки 70–72

```
71 Возвращает IsDWARF64 ? 8 : 4
```

<a id="sym-1922371"></a>

## llvm::DWARFDebugLine::Prologue::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 75 · function

```
uint32_t llvm::DWARFDebugLine::Prologue::getLength() const
```

AST · строки 75–78

```
76 Возвращает PrologueLength + sizeofTotalLength() + sizeof(Version) + sizeofPrologueLength()
```

<a id="sym-1922372"></a>

## llvm::DWARFDebugLine::Prologue::getStatementTableLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 80 · function

```
uint32_t llvm::DWARFDebugLine::Prologue::getStatementTableLength() const
```

AST · строки 80–82

```
81 Возвращает TotalLength + sizeofTotalLength() - getLength()
```

<a id="sym-1922373"></a>

## llvm::DWARFDebugLine::Prologue::getMaxLineIncrementForSpecialOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 83 · function

```
int32_t llvm::DWARFDebugLine::Prologue::getMaxLineIncrementForSpecialOpcode() const
```

AST · строки 83–85

```
84 Возвращает LineBase + (int8_t)LineRange - 1
```

<a id="sym-1922374"></a>

## llvm::DWARFDebugLine::Prologue::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 87 · prototype

```
void llvm::DWARFDebugLine::Prologue::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922375"></a>

## llvm::DWARFDebugLine::Prologue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 88 · prototype

```
void llvm::DWARFDebugLine::Prologue::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922376"></a>

## llvm::DWARFDebugLine::Prologue::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 89 · prototype

```
bool llvm::DWARFDebugLine::Prologue::parse(DataExtractor debug_line_data,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922377"></a>

## llvm::DWARFDebugLine::Row::Row

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 94 · prototype

```
llvm::DWARFDebugLine::Row::Row(bool default_is_stmt=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922378"></a>

## llvm::DWARFDebugLine::Row::postAppend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 97 · prototype

```
void llvm::DWARFDebugLine::Row::postAppend()
```

Комментарий исходника

```
Called after a row is appended to the matrix.
```

<a id="sym-1922379"></a>

## llvm::DWARFDebugLine::Row::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 98 · prototype

```
void llvm::DWARFDebugLine::Row::reset(bool default_is_stmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922380"></a>

## llvm::DWARFDebugLine::Row::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 99 · prototype

```
void llvm::DWARFDebugLine::Row::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922381"></a>

## llvm::DWARFDebugLine::Row::orderByAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 101 · function

```
bool llvm::DWARFDebugLine::Row::orderByAddress(const Row & LHS,const Row & RHS)
```

Результат определяет оператор < для левого операнда LHS.Address и правого операнда RHS.Address.

AST · строки 101–103

```
102 Возвращает LHS.Address < RHS.Address
```

<a id="sym-1922382"></a>

## llvm::DWARFDebugLine::Sequence::Sequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 157 · prototype

```
llvm::DWARFDebugLine::Sequence::Sequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922383"></a>

## llvm::DWARFDebugLine::Sequence::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 158 · prototype

```
void llvm::DWARFDebugLine::Sequence::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922384"></a>

## llvm::DWARFDebugLine::Sequence::orderByLowPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 160 · function

```
bool llvm::DWARFDebugLine::Sequence::orderByLowPC(const Sequence & LHS,const Sequence & RHS)
```

Результат определяет оператор < для левого операнда LHS.LowPC и правого операнда RHS.LowPC.

AST · строки 160–162

```
161 Возвращает LHS.LowPC < RHS.LowPC
```

<a id="sym-1922385"></a>

## llvm::DWARFDebugLine::Sequence::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 163 · function

```
bool llvm::DWARFDebugLine::Sequence::isValid() const
```

AST · строки 163–165

```
164 Возвращает !Empty && (LowPC < HighPC) && (FirstRowIndex < LastRowIndex)
```

<a id="sym-1922386"></a>

## llvm::DWARFDebugLine::Sequence::containsPC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 166 · function

```
bool llvm::DWARFDebugLine::Sequence::containsPC(uint64_t pc) const
```

AST · строки 166–168

```
167 Возвращает (LowPC <= pc && pc < HighPC)
```

<a id="sym-1922387"></a>

## llvm::DWARFDebugLine::LineTable::LineTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 172 · prototype

```
llvm::DWARFDebugLine::LineTable::LineTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922388"></a>

## llvm::DWARFDebugLine::LineTable::appendRow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 177 · function

```
void llvm::DWARFDebugLine::LineTable::appendRow(const DWARFDebugLine::Row & R)
```

Передаёт управление Rows.push_back с аргументами R. Сам вызов записан как отдельная инструкция.

AST · строки 177–179

```
178 Вызывает Rows.push_back(R)
```

<a id="sym-1922389"></a>

## llvm::DWARFDebugLine::LineTable::appendSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 180 · function

```
void llvm::DWARFDebugLine::LineTable::appendSequence(const DWARFDebugLine::Sequence & S)
```

Передаёт управление Sequences.push_back с аргументами S. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает Sequences.push_back(S)
```

<a id="sym-1922390"></a>

## llvm::DWARFDebugLine::LineTable::lookupAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 186 · prototype

```
uint32_t llvm::DWARFDebugLine::LineTable::lookupAddress(uint64_t address) const
```

Комментарий исходника

```
Returns the index of the row with file/line info for a given address,
or UnknownRowIndex if there is no such row.
```

<a id="sym-1922391"></a>

## llvm::DWARFDebugLine::LineTable::lookupAddressRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 188 · prototype

```
bool llvm::DWARFDebugLine::LineTable::lookupAddressRange(uint64_t address,uint64_t size,std::vector<uint32_t> & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922392"></a>

## llvm::DWARFDebugLine::LineTable::getFileNameByIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 193 · prototype

```
bool llvm::DWARFDebugLine::LineTable::getFileNameByIndex(uint64_t FileIndex,const char * CompDir,DILineInfoSpecifier::FileLineInfoKind Kind,std::string & Result) const
```

Комментарий исходника

```
Extracts filename by its index in filename table in prologue.
Returns true on success.
```

<a id="sym-1922393"></a>

## llvm::DWARFDebugLine::LineTable::getFileLineInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 199 · prototype

```
bool llvm::DWARFDebugLine::LineTable::getFileLineInfoForAddress(uint64_t Address,const char * CompDir,DILineInfoSpecifier::FileLineInfoKind Kind,DILineInfo & Result) const
```

Комментарий исходника

```
Fills the Result argument with the file and line information
corresponding to Address. Returns true on success.
```

<a id="sym-1922394"></a>

## llvm::DWARFDebugLine::LineTable::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 203 · prototype

```
void llvm::DWARFDebugLine::LineTable::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922395"></a>

## llvm::DWARFDebugLine::LineTable::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 204 · prototype

```
void llvm::DWARFDebugLine::LineTable::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922396"></a>

## llvm::DWARFDebugLine::LineTable::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 207 · prototype

```
bool llvm::DWARFDebugLine::LineTable::parse(DataExtractor debug_line_data,const RelocAddrMap * RMap,uint32_t * offset_ptr)
```

Комментарий исходника

```
Parse prologue and all rows.
```

<a id="sym-1922397"></a>

## llvm::DWARFDebugLine::LineTable::findRowInSeq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 219 · prototype

```
uint32_t llvm::DWARFDebugLine::LineTable::findRowInSeq(const DWARFDebugLine::Sequence & seq,uint64_t address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922398"></a>

## llvm::DWARFDebugLine::getLineTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 223 · prototype

```
const LineTable * llvm::DWARFDebugLine::getLineTable(uint32_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922399"></a>

## llvm::DWARFDebugLine::getOrParseLineTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 224 · prototype

```
const LineTable * llvm::DWARFDebugLine::getOrParseLineTable(DataExtractor debug_line_data,uint32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922400"></a>

## llvm::DWARFDebugLine::ParsingState::ParsingState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 229 · prototype

```
llvm::DWARFDebugLine::ParsingState::ParsingState(struct LineTable * LT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922401"></a>

## llvm::DWARFDebugLine::ParsingState::resetRowAndSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 231 · prototype

```
void llvm::DWARFDebugLine::ParsingState::resetRowAndSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922402"></a>

## llvm::DWARFDebugLine::ParsingState::appendRowToMatrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLine.h, строка 232 · prototype

```
void llvm::DWARFDebugLine::ParsingState::appendRowToMatrix(uint32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922403"></a>

## llvm::DWARFDebugLoc::DWARFDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLoc.h, строка 51 · function

```
llvm::DWARFDebugLoc::DWARFDebugLoc(const RelocAddrMap & LocRelocMap)
```

AST · строки 51–51

```
51 Инициализирует — : RelocMap(LocRelocMap)
51 Пустое тело функции.
```

<a id="sym-1922404"></a>

## llvm::DWARFDebugLoc::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLoc.h, строка 53 · prototype

```
void llvm::DWARFDebugLoc::dump(raw_ostream & OS) const
```

Комментарий исходника

```
Print the location lists found within the debug_loc section.
```

<a id="sym-1922405"></a>

## llvm::DWARFDebugLoc::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLoc.h, строка 56 · prototype

```
void llvm::DWARFDebugLoc::parse(DataExtractor data,unsigned AddressSize)
```

Комментарий исходника

```
Parse the debug_loc section accessible via the 'data' parameter using the
specified address size to interpret the address ranges.
```

<a id="sym-1922406"></a>

## llvm::DWARFDebugLocDWO::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLoc.h, строка 76 · prototype

```
void llvm::DWARFDebugLocDWO::parse(DataExtractor data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922407"></a>

## llvm::DWARFDebugLocDWO::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugLoc.h, строка 77 · prototype

```
void llvm::DWARFDebugLocDWO::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922408"></a>

## llvm::DWARFDebugRangeList::RangeListEntry::isEndOfListEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 40 · function

```
bool llvm::DWARFDebugRangeList::RangeListEntry::isEndOfListEntry() const
```

AST · строки 40–42

```
41 Возвращает (StartAddress == 0) && (EndAddress == 0)
```

<a id="sym-1922409"></a>

## llvm::DWARFDebugRangeList::RangeListEntry::isBaseAddressSelectionEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 49 · function

```
bool llvm::DWARFDebugRangeList::RangeListEntry::isBaseAddressSelectionEntry(uint8_t AddressSize) const
```

AST · строки 49–55

```
50 Вызывает assert(AddressSize == 4 || AddressSize == 8)
51 Если (AddressSize == 4)
52   Возвращает StartAddress == -1U
53 Иначе
54   Возвращает StartAddress == -1ULL
```

<a id="sym-1922410"></a>

## llvm::DWARFDebugRangeList::DWARFDebugRangeList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 65 · function

```
llvm::DWARFDebugRangeList::DWARFDebugRangeList()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает clear()
```

<a id="sym-1922411"></a>

## llvm::DWARFDebugRangeList::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 66 · prototype

```
void llvm::DWARFDebugRangeList::clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 65](symbols-1923.md#sym-1922410)

<a id="sym-1922412"></a>

## llvm::DWARFDebugRangeList::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 67 · prototype

```
void llvm::DWARFDebugRangeList::dump(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922413"></a>

## llvm::DWARFDebugRangeList::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 68 · prototype

```
bool llvm::DWARFDebugRangeList::extract(DataExtractor data,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922414"></a>

## llvm::DWARFDebugRangeList::getEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 69 · function

```
const std::vector<RangeListEntry> & llvm::DWARFDebugRangeList::getEntries()
```

Границы Ctags · строки 69–69

```
69 Возвращает Entries
```

<a id="sym-1922415"></a>

## llvm::DWARFDebugRangeList::getAbsoluteRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFDebugRangeList.h, строка 74 · prototype

```
DWARFAddressRangesVector llvm::DWARFDebugRangeList::getAbsoluteRanges(uint64_t BaseAddress) const
```

Комментарий исходника

```
getAbsoluteRanges - Returns absolute address ranges defined by this range
list. Has to be passed base address of the compile unit referencing this
range list.
```

<a id="sym-1922416"></a>

## llvm::DWARFFormValue::ValueType::ValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 39 · function

```
llvm::DWARFFormValue::ValueType::ValueType()
```

AST · строки 39–41

```
39 Инициализирует — : data(nullptr)
40 Записывает в uval значение 0
```

<a id="sym-1922417"></a>

## llvm::DWARFFormValue::DWARFFormValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 55 · function

```
llvm::DWARFFormValue::DWARFFormValue(uint16_t Form=0)
```

AST · строки 55–55

```
55 Инициализирует — : Form(Form)
55 Пустое тело функции.
```

<a id="sym-1922418"></a>

## llvm::DWARFFormValue::getForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 56 · function

```
uint16_t llvm::DWARFFormValue::getForm() const
```

AST · строки 56–56

```
56 Возвращает Form
```

<a id="sym-1922419"></a>

## llvm::DWARFFormValue::isFormClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 57 · prototype

```
bool llvm::DWARFFormValue::isFormClass(FormClass FC) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922420"></a>

## llvm::DWARFFormValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 59 · prototype

```
void llvm::DWARFFormValue::dump(raw_ostream & OS,const DWARFUnit * U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922421"></a>

## llvm::DWARFFormValue::extractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 67 · prototype

```
bool llvm::DWARFFormValue::extractValue(DataExtractor data,uint32_t * offset_ptr,const DWARFUnit * u)
```

Комментарий исходника

```
\brief extracts a value in data at offset *offset_ptr.

The passed DWARFUnit is allowed to be nullptr, in which
case no relocation processing will be performed and some
kind of forms that depend on Unit information are disallowed.
\returns whether the extraction succeeded.
```

<a id="sym-1922422"></a>

## llvm::DWARFFormValue::isInlinedCStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 69 · function

```
bool llvm::DWARFFormValue::isInlinedCStr() const
```

AST · строки 69–71

```
70 Возвращает Value.data != nullptr && Value.data == (const uint8_t*)Value.cstr
```

<a id="sym-1922423"></a>

## llvm::DWARFFormValue::getAsReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 75 · prototype

```
Optional<uint64_t> llvm::DWARFFormValue::getAsReference(const DWARFUnit * U) const
```

Комментарий исходника

```
getAsFoo functions below return the extracted value as Foo if only
DWARFFormValue has form class is suitable for representing Foo.
```

<a id="sym-1922424"></a>

## llvm::DWARFFormValue::getAsUnsignedConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 76 · prototype

```
Optional<uint64_t> llvm::DWARFFormValue::getAsUnsignedConstant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922425"></a>

## llvm::DWARFFormValue::getAsSignedConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 77 · prototype

```
Optional<int64_t> llvm::DWARFFormValue::getAsSignedConstant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922426"></a>

## llvm::DWARFFormValue::getAsCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 78 · prototype

```
Optional<const char * > llvm::DWARFFormValue::getAsCString(const DWARFUnit * U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922427"></a>

## llvm::DWARFFormValue::getAsAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 79 · prototype

```
Optional<uint64_t> llvm::DWARFFormValue::getAsAddress(const DWARFUnit * U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922428"></a>

## llvm::DWARFFormValue::getAsSectionOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 80 · prototype

```
Optional<uint64_t> llvm::DWARFFormValue::getAsSectionOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922429"></a>

## llvm::DWARFFormValue::getAsBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 81 · prototype

```
Optional<ArrayRef<uint8_t>> llvm::DWARFFormValue::getAsBlock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922430"></a>

## llvm::DWARFFormValue::skipValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 83 · prototype

```
bool llvm::DWARFFormValue::skipValue(DataExtractor debug_info_data,uint32_t * offset_ptr,const DWARFUnit * u) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922431"></a>

## llvm::DWARFFormValue::skipValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 85 · prototype

```
bool llvm::DWARFFormValue::skipValue(uint16_t form,DataExtractor debug_info_data,uint32_t * offset_ptr,const DWARFUnit * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922432"></a>

## llvm::DWARFFormValue::getFixedFormSizes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 88 · prototype

```
ArrayRef<uint8_t> llvm::DWARFFormValue::getFixedFormSizes(uint8_t AddrSize,uint16_t Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922433"></a>

## llvm::DWARFFormValue::dumpString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFFormValue.h, строка 91 · prototype

```
void llvm::DWARFFormValue::dumpString(raw_ostream & OS,const DWARFUnit * U) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922434"></a>

## llvm::DWARFTypeUnit::DWARFTypeUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFTypeUnit.h, строка 22 · function

```
llvm::DWARFTypeUnit::DWARFTypeUnit(DWARFContext & Context,const DWARFSection & Section,const DWARFDebugAbbrev * DA,StringRef RS,StringRef SS,StringRef SOS,StringRef AOS,bool LE,const DWARFUnitSectionBase & UnitSection)
```

AST · строки 22–26

```
26 Инициализирует — : DWARFUnit(Context, Section, DA, RS, SS, SOS, AOS, LE, UnitSection)
26 Пустое тело функции.
```

<a id="sym-1922435"></a>

## llvm::DWARFTypeUnit::getHeaderSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFTypeUnit.h, строка 27 · function

```
uint32_t llvm::DWARFTypeUnit::getHeaderSize() const
```

AST · строки 27–29

```
28 Возвращает DWARFUnit::getHeaderSize() + 12
```

<a id="sym-1922436"></a>

## llvm::DWARFTypeUnit::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFTypeUnit.h, строка 30 · prototype

```
void llvm::DWARFTypeUnit::dump(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922437"></a>

## llvm::DWARFTypeUnit::extractImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFTypeUnit.h, строка 32 · prototype

```
bool llvm::DWARFTypeUnit::extractImpl(DataExtractor debug_info,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922438"></a>

## llvm::DWARFUnitSectionBase::getUnitForOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 39 · prototype

```
DWARFUnit * llvm::DWARFUnitSectionBase::getUnitForOffset(uint32_t Offset) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922439"></a>

## llvm::DWARFUnitSectionBase::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 41 · prototype

```
void llvm::DWARFUnitSectionBase::parse(DWARFContext & C,const DWARFSection & Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922440"></a>

## llvm::DWARFUnitSectionBase::parseDWO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 42 · prototype

```
void llvm::DWARFUnitSectionBase::parseDWO(DWARFContext & C,const DWARFSection & DWOSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922441"></a>

## llvm::DWARFUnitSectionBase::parseImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 45 · prototype

```
void llvm::DWARFUnitSectionBase::parseImpl(DWARFContext & Context,const DWARFSection & Section,const DWARFDebugAbbrev * DA,StringRef RS,StringRef SS,StringRef SOS,StringRef AOS,bool isLittleEndian)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922442"></a>

## llvm::DWARFUnitSectionBase::~DWARFUnitSectionBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 49 · prototype

```
llvm::DWARFUnitSectionBase::~DWARFUnitSectionBase()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1922443"></a>

## llvm::DWARFUnitSection::UnitOffsetComparator::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 58 · function

```
bool llvm::DWARFUnitSection::UnitOffsetComparator::operator ()(uint32_t LHS,const std::unique_ptr<UnitType> & RHS) const
```

AST · строки 58–61

```
60 Возвращает LHS < RHS->getNextUnitOffset()
```

<a id="sym-1922444"></a>

## llvm::DWARFUnitSection::DWARFUnitSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 67 · function

```
llvm::DWARFUnitSection::DWARFUnitSection()
```

AST · строки 67–67

```
67 Инициализирует — : Parsed(false)
67 Пустое тело функции.
```

<a id="sym-1922445"></a>

## llvm::DWARFUnitSection::DWARFUnitSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 68 · function

```
llvm::DWARFUnitSection::DWARFUnitSection(DWARFUnitSection && DUS)
```

AST · строки 68–69

```
68 Инициализирует — : SmallVector<std::unique_ptr<UnitType>, 1>(std::move(DUS)), Parsed(DUS.Parsed)
69 Пустое тело функции.
```

<a id="sym-1922446"></a>

## llvm::DWARFUnitSection::getUnitForOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 75 · function

```
UnitType * llvm::DWARFUnitSection::getUnitForOffset(uint32_t Offset) const
```

AST · строки 75–81

```
76 Объявляет — auto *CU = std::upper_bound(this->begin(), this->end(), Offset, UnitOffsetComparator());
78 Если (CU != this->end())
79   Возвращает CU->get()
80 Возвращает nullptr
```

<a id="sym-1922447"></a>

## llvm::DWARFUnitSection::parseImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 84 · function

```
void llvm::DWARFUnitSection::parseImpl(DWARFContext & Context,const DWARFSection & Section,const DWARFDebugAbbrev * DA,StringRef RS,StringRef SS,StringRef SOS,StringRef AOS,bool LE)
```

AST · строки 84–100

```
87 Если (Parsed)
88   Завершает вызов без значения
89 Объявляет — DataExtractor Data(Section.Data, LE, 0);
90 Объявляет — uint32_t Offset = 0;
91 Цикл с условием — while (Data.isValidOffset(Offset))
92   Объявляет — auto U = llvm::make_unique<UnitType>(Context, Section, DA, RS, SS, SOS, AOS, LE, *this);
94   Если (!U->extract(Data, &Offset))
95     Выходит из ближайшего цикла или switch — break;
96   Вызывает this->push_back(std::move(U))
97   Записывает в Offset значение this->back()->getNextUnitOffset()
99 Записывает в Parsed значение true
```

<a id="sym-1922448"></a>

## llvm::DWARFUnit::DWOHolder::DWOHolder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 132 · prototype

```
llvm::DWARFUnit::DWOHolder::DWOHolder(StringRef DWOPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922449"></a>

## llvm::DWARFUnit::DWOHolder::getUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 133 · function

```
DWARFUnit * llvm::DWARFUnit::DWOHolder::getUnit() const
```

AST · строки 133–133

```
133 Возвращает DWOU
```

<a id="sym-1922450"></a>

## llvm::DWARFUnit::extractImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 138 · prototype

```
bool llvm::DWARFUnit::extractImpl(DataExtractor debug_info,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922451"></a>

## llvm::DWARFUnit::getHeaderSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 140 · function

```
uint32_t llvm::DWARFUnit::getHeaderSize() const
```

AST · строки 140–140

```
140 Возвращает 11
```

<a id="sym-1922452"></a>

## llvm::DWARFUnit::DWARFUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 143 · prototype

```
llvm::DWARFUnit::DWARFUnit(DWARFContext & Context,const DWARFSection & Section,const DWARFDebugAbbrev * DA,StringRef RS,StringRef SS,StringRef SOS,StringRef AOS,bool LE,const DWARFUnitSectionBase & UnitSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922453"></a>

## llvm::DWARFUnit::~DWARFUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 148 · prototype

```
llvm::DWARFUnit::~DWARFUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922454"></a>

## llvm::DWARFUnit::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 150 · function

```
DWARFContext & llvm::DWARFUnit::getContext() const
```

Границы Ctags · строки 150–150

```
150 Возвращает Context
```

<a id="sym-1922455"></a>

## llvm::DWARFUnit::getStringSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 152 · function

```
StringRef llvm::DWARFUnit::getStringSection() const
```

AST · строки 152–152

```
152 Возвращает StringSection
```

<a id="sym-1922456"></a>

## llvm::DWARFUnit::getStringOffsetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 153 · function

```
StringRef llvm::DWARFUnit::getStringOffsetSection() const
```

AST · строки 153–153

```
153 Возвращает StringOffsetSection
```

<a id="sym-1922457"></a>

## llvm::DWARFUnit::setAddrOffsetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 154 · function

```
void llvm::DWARFUnit::setAddrOffsetSection(StringRef AOS,uint32_t Base)
```

AST · строки 154–157

```
155 Записывает в AddrOffsetSection значение AOS
156 Записывает в AddrOffsetSectionBase значение Base
```

<a id="sym-1922458"></a>

## llvm::DWARFUnit::setRangesSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 158 · function

```
void llvm::DWARFUnit::setRangesSection(StringRef RS,uint32_t Base)
```

AST · строки 158–161

```
159 Записывает в RangeSection значение RS
160 Записывает в RangeSectionBase значение Base
```

<a id="sym-1922459"></a>

## llvm::DWARFUnit::getAddrOffsetSectionItem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 163 · prototype

```
bool llvm::DWARFUnit::getAddrOffsetSectionItem(uint32_t Index,uint64_t & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922460"></a>

## llvm::DWARFUnit::getStringOffsetSectionItem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 165 · prototype

```
bool llvm::DWARFUnit::getStringOffsetSectionItem(uint32_t Index,uint32_t & Result) const
```

Комментарий исходника

```
FIXME: Result should be uint64_t in DWARF64.
```

<a id="sym-1922461"></a>

## llvm::DWARFUnit::getDebugInfoExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 167 · function

```
DataExtractor llvm::DWARFUnit::getDebugInfoExtractor() const
```

Возвращает результат DataExtractor с аргументами InfoSection.Data, isLittleEndian, AddrSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает DataExtractor(InfoSection.Data, isLittleEndian, AddrSize)
```

<a id="sym-1922462"></a>

## llvm::DWARFUnit::getStringExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 170 · function

```
DataExtractor llvm::DWARFUnit::getStringExtractor() const
```

Возвращает результат DataExtractor с аргументами StringSection, false, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает DataExtractor(StringSection, false, 0)
```

<a id="sym-1922463"></a>

## llvm::DWARFUnit::getRelocMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 174 · function

```
const RelocAddrMap * llvm::DWARFUnit::getRelocMap() const
```

Применяет унарный оператор & к InfoSection.Relocs и возвращает результат.

AST · строки 174–174

```
174 Возвращает &InfoSection.Relocs
```

<a id="sym-1922464"></a>

## llvm::DWARFUnit::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 176 · prototype

```
bool llvm::DWARFUnit::extract(DataExtractor debug_info,uint32_t * offset_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922465"></a>

## llvm::DWARFUnit::extractRangeList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 181 · prototype

```
bool llvm::DWARFUnit::extractRangeList(uint32_t RangeListOffset,DWARFDebugRangeList & RangeList) const
```

Комментарий исходника

```
extractRangeList - extracts the range list referenced by this compile
unit from .debug_ranges section. Returns true on success.
Requires that compile unit is already extracted.
```

<a id="sym-1922466"></a>

## llvm::DWARFUnit::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 183 · prototype

```
void llvm::DWARFUnit::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922467"></a>

## llvm::DWARFUnit::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 184 · function

```
uint32_t llvm::DWARFUnit::getOffset() const
```

AST · строки 184–184

```
184 Возвращает Offset
```

<a id="sym-1922468"></a>

## llvm::DWARFUnit::getNextUnitOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 185 · function

```
uint32_t llvm::DWARFUnit::getNextUnitOffset() const
```

AST · строки 185–185

```
185 Возвращает Offset + Length + 4
```

<a id="sym-1922469"></a>

## llvm::DWARFUnit::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 186 · function

```
uint32_t llvm::DWARFUnit::getLength() const
```

AST · строки 186–186

```
186 Возвращает Length
```

<a id="sym-1922470"></a>

## llvm::DWARFUnit::getVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 187 · function

```
uint16_t llvm::DWARFUnit::getVersion() const
```

AST · строки 187–187

```
187 Возвращает Version
```

<a id="sym-1922471"></a>

## llvm::DWARFUnit::getAbbreviations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 188 · function

```
const DWARFAbbreviationDeclarationSet * llvm::DWARFUnit::getAbbreviations() const
```

AST · строки 188–190

```
189 Возвращает Abbrevs
```

<a id="sym-1922472"></a>

## llvm::DWARFUnit::getAddressByteSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 191 · function

```
uint8_t llvm::DWARFUnit::getAddressByteSize() const
```

AST · строки 191–191

```
191 Возвращает AddrSize
```

<a id="sym-1922473"></a>

## llvm::DWARFUnit::getBaseAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 192 · function

```
uint64_t llvm::DWARFUnit::getBaseAddress() const
```

AST · строки 192–192

```
192 Возвращает BaseAddr
```

<a id="sym-1922474"></a>

## llvm::DWARFUnit::setBaseAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 194 · function

```
void llvm::DWARFUnit::setBaseAddress(uint64_t base_addr)
```

Выполняет присваивание BaseAddr из base_addr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–196

```
195 Записывает в BaseAddr значение base_addr
```

<a id="sym-1922475"></a>

## llvm::DWARFUnit::getUnitDIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 198 · function

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFUnit::getUnitDIE(bool ExtractUnitDIEOnly=true)
```

AST · строки 198–201

```
199 Вызывает extractDIEsIfNeeded(ExtractUnitDIEOnly)
200 Возвращает DieArray.empty() ? nullptr : &DieArray[0]
```

<a id="sym-1922476"></a>

## llvm::DWARFUnit::getCompilationDir

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 203 · prototype

```
const char * llvm::DWARFUnit::getCompilationDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922477"></a>

## llvm::DWARFUnit::getDWOId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 204 · prototype

```
uint64_t llvm::DWARFUnit::getDWOId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922478"></a>

## llvm::DWARFUnit::collectAddressRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 206 · prototype

```
void llvm::DWARFUnit::collectAddressRanges(DWARFAddressRangesVector & CURanges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922479"></a>

## llvm::DWARFUnit::getInlinedChainForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 211 · prototype

```
DWARFDebugInfoEntryInlinedChain llvm::DWARFUnit::getInlinedChainForAddress(uint64_t Address)
```

Комментарий исходника

```
getInlinedChainForAddress - fetches inlined chain for a given address.
Returns empty chain if there is no subprogram containing address. The
chain is valid as long as parsed compile unit DIEs are not cleared.
```

<a id="sym-1922480"></a>

## llvm::DWARFUnit::getUnitSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 214 · function

```
const DWARFUnitSectionBase & llvm::DWARFUnit::getUnitSection() const
```

Границы Ctags · строки 214–214

```
214 Возвращает UnitSection
```

<a id="sym-1922481"></a>

## llvm::DWARFUnit::getNumDIEs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 218 · function

```
unsigned llvm::DWARFUnit::getNumDIEs()
```

AST · строки 218–221

```
219 Вызывает extractDIEsIfNeeded(false)
220 Возвращает DieArray.size()
```

<a id="sym-1922482"></a>

## llvm::DWARFUnit::getDIEIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 229 · function

```
uint32_t llvm::DWARFUnit::getDIEIndex(const DWARFDebugInfoEntryMinimal * DIE)
```

AST · строки 229–233

```
230 Вызывает assert(!DieArray.empty() && DIE >= &DieArray[0] && DIE < &DieArray[0] + DieArray.size())
232 Возвращает DIE - &DieArray[0]
```

<a id="sym-1922483"></a>

## llvm::DWARFUnit::getDIEAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 236 · function

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFUnit::getDIEAtIndex(unsigned Index) const
```

AST · строки 236–239

```
237 Вызывает assert(Index < DieArray.size())
238 Возвращает &DieArray[Index]
```

<a id="sym-1922484"></a>

## llvm::DWARFUnit::getDIEForOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 245 · function

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFUnit::getDIEForOffset(uint32_t Offset) const
```

AST · строки 245–253

```
246 Вызывает assert(!DieArray.empty())
247 Объявляет — auto it = std::lower_bound( DieArray.begin(), DieArray.end(), Offset, [=](const DWARFDebugInfoEntryMinimal &LHS, uint32_t Offset) { return LHS.getOffset() < Offset; });
252 Возвращает it == DieArray.end() ? nullptr : &*it
```

<a id="sym-1922485"></a>

## llvm::DWARFUnit::getDIEForOffset::__anond1d320ff0102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 249 · function

```
llvm::DWARFUnit::getDIEForOffset::__anond1d320ff0102(const DWARFDebugInfoEntryMinimal &LHS, uint32_t Offset)
```

Лямбда AST · строки 249–251

```
249 Захват лямбды — [=]
250 Возвращает LHS.getOffset() < Offset
```

<a id="sym-1922486"></a>

## llvm::DWARFUnit::getDebugInfoSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 257 · function

```
size_t llvm::DWARFUnit::getDebugInfoSize() const
```

AST · строки 257–257

```
257 Возвращает Length + 4 - getHeaderSize()
```

<a id="sym-1922487"></a>

## llvm::DWARFUnit::extractDIEsIfNeeded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 261 · prototype

```
size_t llvm::DWARFUnit::extractDIEsIfNeeded(bool CUDieOnly)
```

Комментарий исходника

```
extractDIEsIfNeeded - Parses a compile unit and indexes its DIEs if it
hasn't already been done. Returns the number of DIEs parsed at this call.
```

<a id="sym-1922488"></a>

## llvm::DWARFUnit::extractDIEsToVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 263 · prototype

```
void llvm::DWARFUnit::extractDIEsToVector(bool AppendCUDie,bool AppendNonCUDIEs,std::vector<DWARFDebugInfoEntryMinimal> & DIEs) const
```

Комментарий исходника

```
extractDIEsToVector - Appends all parsed DIEs to a vector.
```

<a id="sym-1922489"></a>

## llvm::DWARFUnit::setDIERelations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 268 · prototype

```
void llvm::DWARFUnit::setDIERelations()
```

Комментарий исходника

```
setDIERelations - We read in all of the DIE entries into our flat list
of DIE entries and now we need to go back through all of them and set the
parent, sibling and child pointers for quick DIE navigation.
```

<a id="sym-1922490"></a>

## llvm::DWARFUnit::clearDIEs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 270 · prototype

```
void llvm::DWARFUnit::clearDIEs(bool KeepCUDie)
```

Комментарий исходника

```
clearDIEs - Clear parsed DIEs to keep memory usage low.
```

<a id="sym-1922491"></a>

## llvm::DWARFUnit::parseDWO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 274 · prototype

```
bool llvm::DWARFUnit::parseDWO()
```

Комментарий исходника

```
parseDWO - Parses .dwo file for current compile unit. Returns true if
it was actually constructed.
```

<a id="sym-1922492"></a>

## llvm::DWARFUnit::getSubprogramForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/DWARF/DWARFUnit.h, строка 279 · prototype

```
const DWARFDebugInfoEntryMinimal * llvm::DWARFUnit::getSubprogramForAddress(uint64_t Address)
```

Комментарий исходника

```
getSubprogramForAddress - Returns subprogram DIE with address range
encompassing the provided address. The pointer is alive as long as parsed
compile unit DIEs are not cleared.
```

<a id="sym-1922493"></a>

## llvm::ConcreteSymbolEnumerator::ConcreteSymbolEnumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 22 · function

```
llvm::ConcreteSymbolEnumerator::ConcreteSymbolEnumerator(std::unique_ptr<IPDBEnumSymbols> SymbolEnumerator)
```

AST · строки 22–23

```
23 Инициализирует — : Enumerator(std::move(SymbolEnumerator))
23 Пустое тело функции.
```

<a id="sym-1922494"></a>

## llvm::ConcreteSymbolEnumerator::~ConcreteSymbolEnumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 25 · function

```
llvm::ConcreteSymbolEnumerator::~ConcreteSymbolEnumerator()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1922495"></a>

## llvm::ConcreteSymbolEnumerator::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 27 · function

```
uint32_t llvm::ConcreteSymbolEnumerator::getChildCount() const
```

Возвращает результат Enumerator->getChildCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает Enumerator->getChildCount()
```

<a id="sym-1922496"></a>

## llvm::ConcreteSymbolEnumerator::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 31 · function

```
std::unique_ptr<ChildType> llvm::ConcreteSymbolEnumerator::getChildAtIndex(uint32_t Index) const
```

AST · строки 31–34

```
32 Объявляет — std::unique_ptr<PDBSymbol> Child = Enumerator->getChildAtIndex(Index);
33 Возвращает make_concrete_child(std::move(Child))
```

<a id="sym-1922497"></a>

## llvm::ConcreteSymbolEnumerator::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 36 · function

```
std::unique_ptr<ChildType> llvm::ConcreteSymbolEnumerator::getNext()
```

AST · строки 36–39

```
37 Объявляет — std::unique_ptr<PDBSymbol> Child = Enumerator->getNext();
38 Возвращает make_concrete_child(std::move(Child))
```

<a id="sym-1922498"></a>

## llvm::ConcreteSymbolEnumerator::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 41 · function

```
void llvm::ConcreteSymbolEnumerator::reset()
```

Передаёт управление Enumerator->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает Enumerator->reset()
```

<a id="sym-1922499"></a>

## llvm::ConcreteSymbolEnumerator::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 43 · function

```
ConcreteSymbolEnumerator<ChildType> * llvm::ConcreteSymbolEnumerator::clone() const
```

AST · строки 43–46

```
44 Объявляет — std::unique_ptr<IPDBEnumSymbols> WrappedClone(Enumerator->clone());
45 Возвращает new ConcreteSymbolEnumerator<ChildType>(std::move(WrappedClone))
```

<a id="sym-1922500"></a>

## llvm::ConcreteSymbolEnumerator::make_concrete_child

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/ConcreteSymbolEnumerator.h, строка 50 · function

```
std::unique_ptr<ChildType> llvm::ConcreteSymbolEnumerator::make_concrete_child(std::unique_ptr<PDBSymbol> Child) const
```

AST · строки 50–53

```
51 Объявляет — ChildType *ConcreteChild = dyn_cast_or_null<ChildType>(Child.release());
52 Возвращает std::unique_ptr<ChildType>(ConcreteChild)
```

<a id="sym-1922501"></a>

## llvm::DIADataStream::DIADataStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 19 · prototype

```
llvm::DIADataStream::DIADataStream(CComPtr<IDiaEnumDebugStreamData> DiaStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922502"></a>

## llvm::DIADataStream::getRecordCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 21 · prototype

```
uint32_t llvm::DIADataStream::getRecordCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922503"></a>

## llvm::DIADataStream::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 22 · prototype

```
std::string llvm::DIADataStream::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922504"></a>

## llvm::DIADataStream::getItemAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 23 · prototype

```
llvm::Optional<RecordType> llvm::DIADataStream::getItemAtIndex(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922505"></a>

## llvm::DIADataStream::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 24 · prototype

```
bool llvm::DIADataStream::getNext(RecordType & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922506"></a>

## llvm::DIADataStream::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 25 · prototype

```
void llvm::DIADataStream::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922507"></a>

## llvm::DIADataStream::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIADataStream.h, строка 26 · prototype

```
DIADataStream * llvm::DIADataStream::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922508"></a>

## llvm::DIAEnumDebugStreams::DIAEnumDebugStreams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 22 · prototype

```
llvm::DIAEnumDebugStreams::DIAEnumDebugStreams(CComPtr<IDiaEnumDebugStreams> DiaEnumerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922509"></a>

## llvm::DIAEnumDebugStreams::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 24 · prototype

```
uint32_t llvm::DIAEnumDebugStreams::getChildCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922510"></a>

## llvm::DIAEnumDebugStreams::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 25 · prototype

```
ChildTypePtr llvm::DIAEnumDebugStreams::getChildAtIndex(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922511"></a>

## llvm::DIAEnumDebugStreams::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 26 · prototype

```
ChildTypePtr llvm::DIAEnumDebugStreams::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922512"></a>

## llvm::DIAEnumDebugStreams::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 27 · prototype

```
void llvm::DIAEnumDebugStreams::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922513"></a>

## llvm::DIAEnumDebugStreams::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumDebugStreams.h, строка 28 · prototype

```
DIAEnumDebugStreams * llvm::DIAEnumDebugStreams::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922514"></a>

## llvm::DIAEnumLineNumbers::DIAEnumLineNumbers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 22 · prototype

```
llvm::DIAEnumLineNumbers::DIAEnumLineNumbers(CComPtr<IDiaEnumLineNumbers> DiaEnumerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922515"></a>

## llvm::DIAEnumLineNumbers::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 24 · prototype

```
uint32_t llvm::DIAEnumLineNumbers::getChildCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922516"></a>

## llvm::DIAEnumLineNumbers::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 25 · prototype

```
ChildTypePtr llvm::DIAEnumLineNumbers::getChildAtIndex(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922517"></a>

## llvm::DIAEnumLineNumbers::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 26 · prototype

```
ChildTypePtr llvm::DIAEnumLineNumbers::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922518"></a>

## llvm::DIAEnumLineNumbers::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 27 · prototype

```
void llvm::DIAEnumLineNumbers::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922519"></a>

## llvm::DIAEnumLineNumbers::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumLineNumbers.h, строка 28 · prototype

```
DIAEnumLineNumbers * llvm::DIAEnumLineNumbers::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922520"></a>

## llvm::DIAEnumSourceFiles::DIAEnumSourceFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 22 · prototype

```
llvm::DIAEnumSourceFiles::DIAEnumSourceFiles(const DIASession & PDBSession,CComPtr<IDiaEnumSourceFiles> DiaEnumerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922521"></a>

## llvm::DIAEnumSourceFiles::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 25 · prototype

```
uint32_t llvm::DIAEnumSourceFiles::getChildCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922522"></a>

## llvm::DIAEnumSourceFiles::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 26 · prototype

```
ChildTypePtr llvm::DIAEnumSourceFiles::getChildAtIndex(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922523"></a>

## llvm::DIAEnumSourceFiles::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 27 · prototype

```
ChildTypePtr llvm::DIAEnumSourceFiles::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922524"></a>

## llvm::DIAEnumSourceFiles::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 28 · prototype

```
void llvm::DIAEnumSourceFiles::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922525"></a>

## llvm::DIAEnumSourceFiles::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSourceFiles.h, строка 29 · prototype

```
DIAEnumSourceFiles * llvm::DIAEnumSourceFiles::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922526"></a>

## llvm::DIAEnumSymbols::DIAEnumSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 22 · prototype

```
llvm::DIAEnumSymbols::DIAEnumSymbols(const DIASession & Session,CComPtr<IDiaEnumSymbols> DiaEnumerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922527"></a>

## llvm::DIAEnumSymbols::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 25 · prototype

```
uint32_t llvm::DIAEnumSymbols::getChildCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922528"></a>

## llvm::DIAEnumSymbols::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 26 · prototype

```
std::unique_ptr<PDBSymbol> llvm::DIAEnumSymbols::getChildAtIndex(uint32_t Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922529"></a>

## llvm::DIAEnumSymbols::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 27 · prototype

```
std::unique_ptr<PDBSymbol> llvm::DIAEnumSymbols::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922530"></a>

## llvm::DIAEnumSymbols::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 28 · prototype

```
void llvm::DIAEnumSymbols::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922531"></a>

## llvm::DIAEnumSymbols::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIAEnumSymbols.h, строка 29 · prototype

```
DIAEnumSymbols * llvm::DIAEnumSymbols::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922532"></a>

## llvm::DIALineNumber::DIALineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 19 · prototype

```
llvm::DIALineNumber::DIALineNumber(CComPtr<IDiaLineNumber> DiaLineNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922533"></a>

## llvm::DIALineNumber::getLineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 21 · prototype

```
uint32_t llvm::DIALineNumber::getLineNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922534"></a>

## llvm::DIALineNumber::getLineNumberEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 22 · prototype

```
uint32_t llvm::DIALineNumber::getLineNumberEnd() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922535"></a>

## llvm::DIALineNumber::getColumnNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 23 · prototype

```
uint32_t llvm::DIALineNumber::getColumnNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922536"></a>

## llvm::DIALineNumber::getColumnNumberEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 24 · prototype

```
uint32_t llvm::DIALineNumber::getColumnNumberEnd() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922537"></a>

## llvm::DIALineNumber::getAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 25 · prototype

```
uint32_t llvm::DIALineNumber::getAddressSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922538"></a>

## llvm::DIALineNumber::getAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 26 · prototype

```
uint32_t llvm::DIALineNumber::getAddressOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922539"></a>

## llvm::DIALineNumber::getRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 27 · prototype

```
uint32_t llvm::DIALineNumber::getRelativeVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922540"></a>

## llvm::DIALineNumber::getVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 28 · prototype

```
uint64_t llvm::DIALineNumber::getVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922541"></a>

## llvm::DIALineNumber::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 29 · prototype

```
uint32_t llvm::DIALineNumber::getLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922542"></a>

## llvm::DIALineNumber::getSourceFileId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 30 · prototype

```
uint32_t llvm::DIALineNumber::getSourceFileId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922543"></a>

## llvm::DIALineNumber::getCompilandId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 31 · prototype

```
uint32_t llvm::DIALineNumber::getCompilandId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922544"></a>

## llvm::DIALineNumber::isStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIALineNumber.h, строка 32 · prototype

```
bool llvm::DIALineNumber::isStatement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922545"></a>

## llvm::DIARawSymbol::DIARawSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 20 · prototype

```
llvm::DIARawSymbol::DIARawSymbol(const DIASession & PDBSession,CComPtr<IDiaSymbol> DiaSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922546"></a>

## llvm::DIARawSymbol::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 22 · prototype

```
void llvm::DIARawSymbol::dump(raw_ostream & OS,int Indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922547"></a>

## llvm::DIARawSymbol::getDiaSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 24 · function

```
CComPtr<IDiaSymbol> llvm::DIARawSymbol::getDiaSymbol() const
```

AST · строки 24–24

```
24 Возвращает Symbol
```

<a id="sym-1922548"></a>

## llvm::DIARawSymbol::findChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 27 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::DIARawSymbol::findChildren(PDB_SymType Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922549"></a>

## llvm::DIARawSymbol::findChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 29 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::DIARawSymbol::findChildren(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922550"></a>

## llvm::DIARawSymbol::findChildrenByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 32 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::DIARawSymbol::findChildrenByRVA(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags,uint32_t RVA) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922551"></a>

## llvm::DIARawSymbol::findInlineFramesByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 35 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::DIARawSymbol::findInlineFramesByRVA(uint32_t RVA) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922552"></a>

## llvm::DIARawSymbol::getDataBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 37 · prototype

```
void llvm::DIARawSymbol::getDataBytes(llvm::SmallVector<uint8_t,32> & bytes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922553"></a>

## llvm::DIARawSymbol::getFrontEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 38 · prototype

```
void llvm::DIARawSymbol::getFrontEndVersion(VersionInfo & Version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922554"></a>

## llvm::DIARawSymbol::getBackEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 39 · prototype

```
void llvm::DIARawSymbol::getBackEndVersion(VersionInfo & Version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922555"></a>

## llvm::DIARawSymbol::getAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 40 · prototype

```
PDB_MemberAccess llvm::DIARawSymbol::getAccess() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922556"></a>

## llvm::DIARawSymbol::getAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 41 · prototype

```
uint32_t llvm::DIARawSymbol::getAddressOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922557"></a>

## llvm::DIARawSymbol::getAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 42 · prototype

```
uint32_t llvm::DIARawSymbol::getAddressSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922558"></a>

## llvm::DIARawSymbol::getAge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 43 · prototype

```
uint32_t llvm::DIARawSymbol::getAge() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922559"></a>

## llvm::DIARawSymbol::getArrayIndexTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 44 · prototype

```
uint32_t llvm::DIARawSymbol::getArrayIndexTypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922560"></a>

## llvm::DIARawSymbol::getBaseDataOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 45 · prototype

```
uint32_t llvm::DIARawSymbol::getBaseDataOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922561"></a>

## llvm::DIARawSymbol::getBaseDataSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 46 · prototype

```
uint32_t llvm::DIARawSymbol::getBaseDataSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922562"></a>

## llvm::DIARawSymbol::getBaseSymbolId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 47 · prototype

```
uint32_t llvm::DIARawSymbol::getBaseSymbolId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922563"></a>

## llvm::DIARawSymbol::getBuiltinType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 48 · prototype

```
PDB_BuiltinType llvm::DIARawSymbol::getBuiltinType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922564"></a>

## llvm::DIARawSymbol::getBitPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 49 · prototype

```
uint32_t llvm::DIARawSymbol::getBitPosition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922565"></a>

## llvm::DIARawSymbol::getCallingConvention

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 50 · prototype

```
PDB_CallingConv llvm::DIARawSymbol::getCallingConvention() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922566"></a>

## llvm::DIARawSymbol::getClassParentId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 51 · prototype

```
uint32_t llvm::DIARawSymbol::getClassParentId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922567"></a>

## llvm::DIARawSymbol::getCompilerName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 52 · prototype

```
std::string llvm::DIARawSymbol::getCompilerName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922568"></a>

## llvm::DIARawSymbol::getCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 53 · prototype

```
uint32_t llvm::DIARawSymbol::getCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922569"></a>

## llvm::DIARawSymbol::getCountLiveRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 54 · prototype

```
uint32_t llvm::DIARawSymbol::getCountLiveRanges() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922570"></a>

## llvm::DIARawSymbol::getLanguage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 55 · prototype

```
PDB_Lang llvm::DIARawSymbol::getLanguage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922571"></a>

## llvm::DIARawSymbol::getLexicalParentId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 56 · prototype

```
uint32_t llvm::DIARawSymbol::getLexicalParentId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922572"></a>

## llvm::DIARawSymbol::getLibraryName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 57 · prototype

```
std::string llvm::DIARawSymbol::getLibraryName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922573"></a>

## llvm::DIARawSymbol::getLiveRangeStartAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 58 · prototype

```
uint32_t llvm::DIARawSymbol::getLiveRangeStartAddressOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922574"></a>

## llvm::DIARawSymbol::getLiveRangeStartAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 59 · prototype

```
uint32_t llvm::DIARawSymbol::getLiveRangeStartAddressSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922575"></a>

## llvm::DIARawSymbol::getLiveRangeStartRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 60 · prototype

```
uint32_t llvm::DIARawSymbol::getLiveRangeStartRelativeVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922576"></a>

## llvm::DIARawSymbol::getLocalBasePointerRegisterId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 61 · prototype

```
PDB_RegisterId llvm::DIARawSymbol::getLocalBasePointerRegisterId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922577"></a>

## llvm::DIARawSymbol::getLowerBoundId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 62 · prototype

```
uint32_t llvm::DIARawSymbol::getLowerBoundId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922578"></a>

## llvm::DIARawSymbol::getMemorySpaceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 63 · prototype

```
uint32_t llvm::DIARawSymbol::getMemorySpaceKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922579"></a>

## llvm::DIARawSymbol::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 64 · prototype

```
std::string llvm::DIARawSymbol::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922580"></a>

## llvm::DIARawSymbol::getNumberOfAcceleratorPointerTags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 65 · prototype

```
uint32_t llvm::DIARawSymbol::getNumberOfAcceleratorPointerTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922581"></a>

## llvm::DIARawSymbol::getNumberOfColumns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 66 · prototype

```
uint32_t llvm::DIARawSymbol::getNumberOfColumns() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922582"></a>

## llvm::DIARawSymbol::getNumberOfModifiers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 67 · prototype

```
uint32_t llvm::DIARawSymbol::getNumberOfModifiers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922583"></a>

## llvm::DIARawSymbol::getNumberOfRegisterIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 68 · prototype

```
uint32_t llvm::DIARawSymbol::getNumberOfRegisterIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922584"></a>

## llvm::DIARawSymbol::getNumberOfRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 69 · prototype

```
uint32_t llvm::DIARawSymbol::getNumberOfRows() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922585"></a>

## llvm::DIARawSymbol::getObjectFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 70 · prototype

```
std::string llvm::DIARawSymbol::getObjectFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922586"></a>

## llvm::DIARawSymbol::getOemId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 71 · prototype

```
uint32_t llvm::DIARawSymbol::getOemId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922587"></a>

## llvm::DIARawSymbol::getOemSymbolId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 72 · prototype

```
uint32_t llvm::DIARawSymbol::getOemSymbolId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922588"></a>

## llvm::DIARawSymbol::getOffsetInUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 73 · prototype

```
uint32_t llvm::DIARawSymbol::getOffsetInUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922589"></a>

## llvm::DIARawSymbol::getPlatform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 74 · prototype

```
PDB_Cpu llvm::DIARawSymbol::getPlatform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922590"></a>

## llvm::DIARawSymbol::getRank

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 75 · prototype

```
uint32_t llvm::DIARawSymbol::getRank() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922591"></a>

## llvm::DIARawSymbol::getRegisterId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 76 · prototype

```
PDB_RegisterId llvm::DIARawSymbol::getRegisterId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922592"></a>

## llvm::DIARawSymbol::getRegisterType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 77 · prototype

```
uint32_t llvm::DIARawSymbol::getRegisterType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922593"></a>

## llvm::DIARawSymbol::getRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 78 · prototype

```
uint32_t llvm::DIARawSymbol::getRelativeVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922594"></a>

## llvm::DIARawSymbol::getSamplerSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 79 · prototype

```
uint32_t llvm::DIARawSymbol::getSamplerSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922595"></a>

## llvm::DIARawSymbol::getSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 80 · prototype

```
uint32_t llvm::DIARawSymbol::getSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922596"></a>

## llvm::DIARawSymbol::getSizeInUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 81 · prototype

```
uint32_t llvm::DIARawSymbol::getSizeInUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922597"></a>

## llvm::DIARawSymbol::getSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 82 · prototype

```
uint32_t llvm::DIARawSymbol::getSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922598"></a>

## llvm::DIARawSymbol::getSourceFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 83 · prototype

```
std::string llvm::DIARawSymbol::getSourceFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922599"></a>

## llvm::DIARawSymbol::getStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 84 · prototype

```
uint32_t llvm::DIARawSymbol::getStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922600"></a>

## llvm::DIARawSymbol::getSubTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 85 · prototype

```
uint32_t llvm::DIARawSymbol::getSubTypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922601"></a>

## llvm::DIARawSymbol::getSymbolsFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 86 · prototype

```
std::string llvm::DIARawSymbol::getSymbolsFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922602"></a>

## llvm::DIARawSymbol::getSymIndexId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 87 · prototype

```
uint32_t llvm::DIARawSymbol::getSymIndexId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922603"></a>

## llvm::DIARawSymbol::getTargetOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 88 · prototype

```
uint32_t llvm::DIARawSymbol::getTargetOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922604"></a>

## llvm::DIARawSymbol::getTargetRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 89 · prototype

```
uint32_t llvm::DIARawSymbol::getTargetRelativeVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922605"></a>

## llvm::DIARawSymbol::getTargetVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 90 · prototype

```
uint64_t llvm::DIARawSymbol::getTargetVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922606"></a>

## llvm::DIARawSymbol::getTargetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 91 · prototype

```
uint32_t llvm::DIARawSymbol::getTargetSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922607"></a>

## llvm::DIARawSymbol::getTextureSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 92 · prototype

```
uint32_t llvm::DIARawSymbol::getTextureSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922608"></a>

## llvm::DIARawSymbol::getTimeStamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 93 · prototype

```
uint32_t llvm::DIARawSymbol::getTimeStamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922609"></a>

## llvm::DIARawSymbol::getToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 94 · prototype

```
uint32_t llvm::DIARawSymbol::getToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922610"></a>

## llvm::DIARawSymbol::getTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 95 · prototype

```
uint32_t llvm::DIARawSymbol::getTypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922611"></a>

## llvm::DIARawSymbol::getUavSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 96 · prototype

```
uint32_t llvm::DIARawSymbol::getUavSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922612"></a>

## llvm::DIARawSymbol::getUndecoratedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 97 · prototype

```
std::string llvm::DIARawSymbol::getUndecoratedName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922613"></a>

## llvm::DIARawSymbol::getUnmodifiedTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 98 · prototype

```
uint32_t llvm::DIARawSymbol::getUnmodifiedTypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922614"></a>

## llvm::DIARawSymbol::getUpperBoundId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 99 · prototype

```
uint32_t llvm::DIARawSymbol::getUpperBoundId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922615"></a>

## llvm::DIARawSymbol::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 100 · prototype

```
Variant llvm::DIARawSymbol::getValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922616"></a>

## llvm::DIARawSymbol::getVirtualBaseDispIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 101 · prototype

```
uint32_t llvm::DIARawSymbol::getVirtualBaseDispIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922617"></a>

## llvm::DIARawSymbol::getVirtualBaseOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 102 · prototype

```
uint32_t llvm::DIARawSymbol::getVirtualBaseOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922618"></a>

## llvm::DIARawSymbol::getVirtualTableShapeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 103 · prototype

```
uint32_t llvm::DIARawSymbol::getVirtualTableShapeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922619"></a>

## llvm::DIARawSymbol::getDataKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 104 · prototype

```
PDB_DataKind llvm::DIARawSymbol::getDataKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922620"></a>

## llvm::DIARawSymbol::getSymTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 105 · prototype

```
PDB_SymType llvm::DIARawSymbol::getSymTag() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922621"></a>

## llvm::DIARawSymbol::getGuid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 106 · prototype

```
PDB_UniqueId llvm::DIARawSymbol::getGuid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922622"></a>

## llvm::DIARawSymbol::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 107 · prototype

```
int32_t llvm::DIARawSymbol::getOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922623"></a>

## llvm::DIARawSymbol::getThisAdjust

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 108 · prototype

```
int32_t llvm::DIARawSymbol::getThisAdjust() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922624"></a>

## llvm::DIARawSymbol::getVirtualBasePointerOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 109 · prototype

```
int32_t llvm::DIARawSymbol::getVirtualBasePointerOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922625"></a>

## llvm::DIARawSymbol::getLocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 110 · prototype

```
PDB_LocType llvm::DIARawSymbol::getLocationType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922626"></a>

## llvm::DIARawSymbol::getMachineType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 111 · prototype

```
PDB_Machine llvm::DIARawSymbol::getMachineType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922627"></a>

## llvm::DIARawSymbol::getThunkOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 112 · prototype

```
PDB_ThunkOrdinal llvm::DIARawSymbol::getThunkOrdinal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922628"></a>

## llvm::DIARawSymbol::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 113 · prototype

```
uint64_t llvm::DIARawSymbol::getLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922629"></a>

## llvm::DIARawSymbol::getLiveRangeLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 114 · prototype

```
uint64_t llvm::DIARawSymbol::getLiveRangeLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922630"></a>

## llvm::DIARawSymbol::getVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 115 · prototype

```
uint64_t llvm::DIARawSymbol::getVirtualAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922631"></a>

## llvm::DIARawSymbol::getUdtKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 116 · prototype

```
PDB_UdtType llvm::DIARawSymbol::getUdtKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922632"></a>

## llvm::DIARawSymbol::hasConstructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 117 · prototype

```
bool llvm::DIARawSymbol::hasConstructor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922633"></a>

## llvm::DIARawSymbol::hasCustomCallingConvention

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 118 · prototype

```
bool llvm::DIARawSymbol::hasCustomCallingConvention() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922634"></a>

## llvm::DIARawSymbol::hasFarReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 119 · prototype

```
bool llvm::DIARawSymbol::hasFarReturn() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922635"></a>

## llvm::DIARawSymbol::isCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 120 · prototype

```
bool llvm::DIARawSymbol::isCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922636"></a>

## llvm::DIARawSymbol::isCompilerGenerated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 121 · prototype

```
bool llvm::DIARawSymbol::isCompilerGenerated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922637"></a>

## llvm::DIARawSymbol::isConstType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 122 · prototype

```
bool llvm::DIARawSymbol::isConstType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922638"></a>

## llvm::DIARawSymbol::isEditAndContinueEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 123 · prototype

```
bool llvm::DIARawSymbol::isEditAndContinueEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922639"></a>

## llvm::DIARawSymbol::isFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 124 · prototype

```
bool llvm::DIARawSymbol::isFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922640"></a>

## llvm::DIARawSymbol::getAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 125 · prototype

```
bool llvm::DIARawSymbol::getAddressTaken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922641"></a>

## llvm::DIARawSymbol::getNoStackOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 126 · prototype

```
bool llvm::DIARawSymbol::getNoStackOrdering() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922642"></a>

## llvm::DIARawSymbol::hasAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 127 · prototype

```
bool llvm::DIARawSymbol::hasAlloca() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922643"></a>

## llvm::DIARawSymbol::hasAssignmentOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 128 · prototype

```
bool llvm::DIARawSymbol::hasAssignmentOperator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922644"></a>

## llvm::DIARawSymbol::hasCTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 129 · prototype

```
bool llvm::DIARawSymbol::hasCTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922645"></a>

## llvm::DIARawSymbol::hasCastOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 130 · prototype

```
bool llvm::DIARawSymbol::hasCastOperator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922646"></a>

## llvm::DIARawSymbol::hasDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 131 · prototype

```
bool llvm::DIARawSymbol::hasDebugInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922647"></a>

## llvm::DIARawSymbol::hasEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 132 · prototype

```
bool llvm::DIARawSymbol::hasEH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922648"></a>

## llvm::DIARawSymbol::hasEHa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 133 · prototype

```
bool llvm::DIARawSymbol::hasEHa() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922649"></a>

## llvm::DIARawSymbol::hasInlAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 134 · prototype

```
bool llvm::DIARawSymbol::hasInlAsm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922650"></a>

## llvm::DIARawSymbol::hasInlineAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 135 · prototype

```
bool llvm::DIARawSymbol::hasInlineAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922651"></a>

## llvm::DIARawSymbol::hasInterruptReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 136 · prototype

```
bool llvm::DIARawSymbol::hasInterruptReturn() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922652"></a>

## llvm::DIARawSymbol::hasFramePointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 137 · prototype

```
bool llvm::DIARawSymbol::hasFramePointer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922653"></a>

## llvm::DIARawSymbol::hasLongJump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 138 · prototype

```
bool llvm::DIARawSymbol::hasLongJump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922654"></a>

## llvm::DIARawSymbol::hasManagedCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 139 · prototype

```
bool llvm::DIARawSymbol::hasManagedCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922655"></a>

## llvm::DIARawSymbol::hasNestedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 140 · prototype

```
bool llvm::DIARawSymbol::hasNestedTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922656"></a>

## llvm::DIARawSymbol::hasNoInlineAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 141 · prototype

```
bool llvm::DIARawSymbol::hasNoInlineAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922657"></a>

## llvm::DIARawSymbol::hasNoReturnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 142 · prototype

```
bool llvm::DIARawSymbol::hasNoReturnAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922658"></a>

## llvm::DIARawSymbol::hasOptimizedCodeDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 143 · prototype

```
bool llvm::DIARawSymbol::hasOptimizedCodeDebugInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922659"></a>

## llvm::DIARawSymbol::hasOverloadedOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 144 · prototype

```
bool llvm::DIARawSymbol::hasOverloadedOperator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922660"></a>

## llvm::DIARawSymbol::hasSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 145 · prototype

```
bool llvm::DIARawSymbol::hasSEH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922661"></a>

## llvm::DIARawSymbol::hasSecurityChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 146 · prototype

```
bool llvm::DIARawSymbol::hasSecurityChecks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922662"></a>

## llvm::DIARawSymbol::hasSetJump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 147 · prototype

```
bool llvm::DIARawSymbol::hasSetJump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922663"></a>

## llvm::DIARawSymbol::hasStrictGSCheck

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 148 · prototype

```
bool llvm::DIARawSymbol::hasStrictGSCheck() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922664"></a>

## llvm::DIARawSymbol::isAcceleratorGroupSharedLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 149 · prototype

```
bool llvm::DIARawSymbol::isAcceleratorGroupSharedLocal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922665"></a>

## llvm::DIARawSymbol::isAcceleratorPointerTagLiveRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 150 · prototype

```
bool llvm::DIARawSymbol::isAcceleratorPointerTagLiveRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922666"></a>

## llvm::DIARawSymbol::isAcceleratorStubFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 151 · prototype

```
bool llvm::DIARawSymbol::isAcceleratorStubFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922667"></a>

## llvm::DIARawSymbol::isAggregated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 152 · prototype

```
bool llvm::DIARawSymbol::isAggregated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922668"></a>

## llvm::DIARawSymbol::isIntroVirtualFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 153 · prototype

```
bool llvm::DIARawSymbol::isIntroVirtualFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922669"></a>

## llvm::DIARawSymbol::isCVTCIL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 154 · prototype

```
bool llvm::DIARawSymbol::isCVTCIL() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922670"></a>

## llvm::DIARawSymbol::isConstructorVirtualBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 155 · prototype

```
bool llvm::DIARawSymbol::isConstructorVirtualBase() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922671"></a>

## llvm::DIARawSymbol::isCxxReturnUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 156 · prototype

```
bool llvm::DIARawSymbol::isCxxReturnUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922672"></a>

## llvm::DIARawSymbol::isDataAligned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 157 · prototype

```
bool llvm::DIARawSymbol::isDataAligned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922673"></a>

## llvm::DIARawSymbol::isHLSLData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 158 · prototype

```
bool llvm::DIARawSymbol::isHLSLData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922674"></a>

## llvm::DIARawSymbol::isHotpatchable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 159 · prototype

```
bool llvm::DIARawSymbol::isHotpatchable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922675"></a>

## llvm::DIARawSymbol::isIndirectVirtualBaseClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 160 · prototype

```
bool llvm::DIARawSymbol::isIndirectVirtualBaseClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922676"></a>

## llvm::DIARawSymbol::isInterfaceUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 161 · prototype

```
bool llvm::DIARawSymbol::isInterfaceUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922677"></a>

## llvm::DIARawSymbol::isIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 162 · prototype

```
bool llvm::DIARawSymbol::isIntrinsic() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922678"></a>

## llvm::DIARawSymbol::isLTCG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 163 · prototype

```
bool llvm::DIARawSymbol::isLTCG() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922679"></a>

## llvm::DIARawSymbol::isLocationControlFlowDependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 164 · prototype

```
bool llvm::DIARawSymbol::isLocationControlFlowDependent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922680"></a>

## llvm::DIARawSymbol::isMSILNetmodule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 165 · prototype

```
bool llvm::DIARawSymbol::isMSILNetmodule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922681"></a>

## llvm::DIARawSymbol::isMatrixRowMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 166 · prototype

```
bool llvm::DIARawSymbol::isMatrixRowMajor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922682"></a>

## llvm::DIARawSymbol::isManagedCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 167 · prototype

```
bool llvm::DIARawSymbol::isManagedCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922683"></a>

## llvm::DIARawSymbol::isMSILCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 168 · prototype

```
bool llvm::DIARawSymbol::isMSILCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922684"></a>

## llvm::DIARawSymbol::isMultipleInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 169 · prototype

```
bool llvm::DIARawSymbol::isMultipleInheritance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922685"></a>

## llvm::DIARawSymbol::isNaked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 170 · prototype

```
bool llvm::DIARawSymbol::isNaked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922686"></a>

## llvm::DIARawSymbol::isNested

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 171 · prototype

```
bool llvm::DIARawSymbol::isNested() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922687"></a>

## llvm::DIARawSymbol::isOptimizedAway

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 172 · prototype

```
bool llvm::DIARawSymbol::isOptimizedAway() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922688"></a>

## llvm::DIARawSymbol::isPacked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 173 · prototype

```
bool llvm::DIARawSymbol::isPacked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922689"></a>

## llvm::DIARawSymbol::isPointerBasedOnSymbolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 174 · prototype

```
bool llvm::DIARawSymbol::isPointerBasedOnSymbolValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922690"></a>

## llvm::DIARawSymbol::isPointerToDataMember

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 175 · prototype

```
bool llvm::DIARawSymbol::isPointerToDataMember() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922691"></a>

## llvm::DIARawSymbol::isPointerToMemberFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 176 · prototype

```
bool llvm::DIARawSymbol::isPointerToMemberFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922692"></a>

## llvm::DIARawSymbol::isPureVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 177 · prototype

```
bool llvm::DIARawSymbol::isPureVirtual() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922693"></a>

## llvm::DIARawSymbol::isRValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 178 · prototype

```
bool llvm::DIARawSymbol::isRValueReference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922694"></a>

## llvm::DIARawSymbol::isRefUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 179 · prototype

```
bool llvm::DIARawSymbol::isRefUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922695"></a>

## llvm::DIARawSymbol::isReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 180 · prototype

```
bool llvm::DIARawSymbol::isReference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922696"></a>

## llvm::DIARawSymbol::isRestrictedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 181 · prototype

```
bool llvm::DIARawSymbol::isRestrictedType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922697"></a>

## llvm::DIARawSymbol::isReturnValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 182 · prototype

```
bool llvm::DIARawSymbol::isReturnValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922698"></a>

## llvm::DIARawSymbol::isSafeBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 183 · prototype

```
bool llvm::DIARawSymbol::isSafeBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922699"></a>

## llvm::DIARawSymbol::isScoped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 184 · prototype

```
bool llvm::DIARawSymbol::isScoped() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922700"></a>

## llvm::DIARawSymbol::isSdl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 185 · prototype

```
bool llvm::DIARawSymbol::isSdl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922701"></a>

## llvm::DIARawSymbol::isSingleInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 186 · prototype

```
bool llvm::DIARawSymbol::isSingleInheritance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922702"></a>

## llvm::DIARawSymbol::isSplitted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 187 · prototype

```
bool llvm::DIARawSymbol::isSplitted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922703"></a>

## llvm::DIARawSymbol::isStatic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 188 · prototype

```
bool llvm::DIARawSymbol::isStatic() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922704"></a>

## llvm::DIARawSymbol::hasPrivateSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 189 · prototype

```
bool llvm::DIARawSymbol::hasPrivateSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922705"></a>

## llvm::DIARawSymbol::isUnalignedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 190 · prototype

```
bool llvm::DIARawSymbol::isUnalignedType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922706"></a>

## llvm::DIARawSymbol::isUnreached

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 191 · prototype

```
bool llvm::DIARawSymbol::isUnreached() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922707"></a>

## llvm::DIARawSymbol::isValueUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 192 · prototype

```
bool llvm::DIARawSymbol::isValueUdt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922708"></a>

## llvm::DIARawSymbol::isVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 193 · prototype

```
bool llvm::DIARawSymbol::isVirtual() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922709"></a>

## llvm::DIARawSymbol::isVirtualBaseClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 194 · prototype

```
bool llvm::DIARawSymbol::isVirtualBaseClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922710"></a>

## llvm::DIARawSymbol::isVirtualInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 195 · prototype

```
bool llvm::DIARawSymbol::isVirtualInheritance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922711"></a>

## llvm::DIARawSymbol::isVolatileType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 196 · prototype

```
bool llvm::DIARawSymbol::isVolatileType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922712"></a>

## llvm::DIARawSymbol::wasInlined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 197 · prototype

```
bool llvm::DIARawSymbol::wasInlined() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922713"></a>

## llvm::DIARawSymbol::getUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIARawSymbol.h, строка 198 · prototype

```
std::string llvm::DIARawSymbol::getUnused() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922714"></a>

## llvm::DIASession::DIASession

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 20 · prototype

```
llvm::DIASession::DIASession(CComPtr<IDiaSession> DiaSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922715"></a>

## llvm::DIASession::createFromPdb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 22 · prototype

```
PDB_ErrorCode llvm::DIASession::createFromPdb(StringRef Path,std::unique_ptr<IPDBSession> & Session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922716"></a>

## llvm::DIASession::createFromExe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 24 · prototype

```
PDB_ErrorCode llvm::DIASession::createFromExe(StringRef Path,std::unique_ptr<IPDBSession> & Session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922717"></a>

## llvm::DIASession::getLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 27 · prototype

```
uint64_t llvm::DIASession::getLoadAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922718"></a>

## llvm::DIASession::setLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 28 · prototype

```
void llvm::DIASession::setLoadAddress(uint64_t Address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922719"></a>

## llvm::DIASession::getGlobalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 29 · prototype

```
std::unique_ptr<PDBSymbolExe> llvm::DIASession::getGlobalScope() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922720"></a>

## llvm::DIASession::getSymbolById

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 30 · prototype

```
std::unique_ptr<PDBSymbol> llvm::DIASession::getSymbolById(uint32_t SymbolId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922721"></a>

## llvm::DIASession::findSymbolByAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 33 · prototype

```
std::unique_ptr<PDBSymbol> llvm::DIASession::findSymbolByAddress(uint64_t Address,PDB_SymType Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922722"></a>

## llvm::DIASession::findLineNumbersByAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 36 · prototype

```
std::unique_ptr<IPDBEnumLineNumbers> llvm::DIASession::findLineNumbersByAddress(uint64_t Address,uint32_t Length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922723"></a>

## llvm::DIASession::getAllSourceFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 38 · prototype

```
std::unique_ptr<IPDBEnumSourceFiles> llvm::DIASession::getAllSourceFiles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922724"></a>

## llvm::DIASession::getSourceFilesForCompiland

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 39 · prototype

```
std::unique_ptr<IPDBEnumSourceFiles> llvm::DIASession::getSourceFilesForCompiland(const PDBSymbolCompiland & Compiland) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922725"></a>

## llvm::DIASession::getSourceFileById

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 42 · prototype

```
std::unique_ptr<IPDBSourceFile> llvm::DIASession::getSourceFileById(uint32_t FileId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922726"></a>

## llvm::DIASession::getDebugStreams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASession.h, строка 44 · prototype

```
std::unique_ptr<IPDBEnumDataStreams> llvm::DIASession::getDebugStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922727"></a>

## llvm::DIASourceFile::DIASourceFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 21 · prototype

```
llvm::DIASourceFile::DIASourceFile(const DIASession & Session,CComPtr<IDiaSourceFile> DiaSourceFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922728"></a>

## llvm::DIASourceFile::getFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 24 · prototype

```
std::string llvm::DIASourceFile::getFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922729"></a>

## llvm::DIASourceFile::getUniqueId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 25 · prototype

```
uint32_t llvm::DIASourceFile::getUniqueId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922730"></a>

## llvm::DIASourceFile::getChecksum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 26 · prototype

```
std::string llvm::DIASourceFile::getChecksum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922731"></a>

## llvm::DIASourceFile::getChecksumType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 27 · prototype

```
PDB_Checksum llvm::DIASourceFile::getChecksumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922732"></a>

## llvm::DIASourceFile::getCompilands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/DIA/DIASourceFile.h, строка 28 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::DIASourceFile::getCompilands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922733"></a>

## llvm::IPDBDataStream::~IPDBDataStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 26 · prototype

```
llvm::IPDBDataStream::~IPDBDataStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922734"></a>

## llvm::IPDBDataStream::getRecordCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 28 · prototype

```
uint32_t llvm::IPDBDataStream::getRecordCount() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922735"></a>

## llvm::IPDBDataStream::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 29 · prototype

```
std::string llvm::IPDBDataStream::getName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922736"></a>

## llvm::IPDBDataStream::getItemAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 30 · prototype

```
llvm::Optional<RecordType> llvm::IPDBDataStream::getItemAtIndex(uint32_t Index) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922737"></a>

## llvm::IPDBDataStream::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 31 · prototype

```
bool llvm::IPDBDataStream::getNext(RecordType & Record)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922738"></a>

## llvm::IPDBDataStream::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 32 · prototype

```
void llvm::IPDBDataStream::reset()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922739"></a>

## llvm::IPDBDataStream::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBDataStream.h, строка 33 · prototype

```
IPDBDataStream * llvm::IPDBDataStream::clone() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922740"></a>

## llvm::IPDBEnumChildren::~IPDBEnumChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 23 · function

```
llvm::IPDBEnumChildren::~IPDBEnumChildren()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1922741"></a>

## llvm::IPDBEnumChildren::getChildCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 25 · prototype

```
uint32_t llvm::IPDBEnumChildren::getChildCount() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922742"></a>

## llvm::IPDBEnumChildren::getChildAtIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 26 · prototype

```
ChildTypePtr llvm::IPDBEnumChildren::getChildAtIndex(uint32_t Index) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922743"></a>

## llvm::IPDBEnumChildren::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 27 · prototype

```
ChildTypePtr llvm::IPDBEnumChildren::getNext()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922744"></a>

## llvm::IPDBEnumChildren::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 28 · prototype

```
void llvm::IPDBEnumChildren::reset()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922745"></a>

## llvm::IPDBEnumChildren::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBEnumChildren.h, строка 29 · prototype

```
MyType * llvm::IPDBEnumChildren::clone() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922746"></a>

## llvm::IPDBLineNumber::~IPDBLineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 19 · prototype

```
llvm::IPDBLineNumber::~IPDBLineNumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922747"></a>

## llvm::IPDBLineNumber::getLineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 21 · prototype

```
uint32_t llvm::IPDBLineNumber::getLineNumber() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922748"></a>

## llvm::IPDBLineNumber::getLineNumberEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 22 · prototype

```
uint32_t llvm::IPDBLineNumber::getLineNumberEnd() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922749"></a>

## llvm::IPDBLineNumber::getColumnNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 23 · prototype

```
uint32_t llvm::IPDBLineNumber::getColumnNumber() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922750"></a>

## llvm::IPDBLineNumber::getColumnNumberEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 24 · prototype

```
uint32_t llvm::IPDBLineNumber::getColumnNumberEnd() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922751"></a>

## llvm::IPDBLineNumber::getAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 25 · prototype

```
uint32_t llvm::IPDBLineNumber::getAddressSection() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922752"></a>

## llvm::IPDBLineNumber::getAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 26 · prototype

```
uint32_t llvm::IPDBLineNumber::getAddressOffset() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922753"></a>

## llvm::IPDBLineNumber::getRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 27 · prototype

```
uint32_t llvm::IPDBLineNumber::getRelativeVirtualAddress() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922754"></a>

## llvm::IPDBLineNumber::getVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 28 · prototype

```
uint64_t llvm::IPDBLineNumber::getVirtualAddress() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922755"></a>

## llvm::IPDBLineNumber::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 29 · prototype

```
uint32_t llvm::IPDBLineNumber::getLength() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922756"></a>

## llvm::IPDBLineNumber::getSourceFileId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 30 · prototype

```
uint32_t llvm::IPDBLineNumber::getSourceFileId() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922757"></a>

## llvm::IPDBLineNumber::getCompilandId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 31 · prototype

```
uint32_t llvm::IPDBLineNumber::getCompilandId() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922758"></a>

## llvm::IPDBLineNumber::isStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBLineNumber.h, строка 32 · prototype

```
bool llvm::IPDBLineNumber::isStatement() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922759"></a>

## llvm::IPDBRawSymbol::~IPDBRawSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 29 · prototype

```
llvm::IPDBRawSymbol::~IPDBRawSymbol()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922760"></a>

## llvm::IPDBRawSymbol::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 31 · prototype

```
void llvm::IPDBRawSymbol::dump(raw_ostream & OS,int Indent) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922761"></a>

## llvm::IPDBRawSymbol::findChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 34 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::IPDBRawSymbol::findChildren(PDB_SymType Type) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922762"></a>

## llvm::IPDBRawSymbol::findChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 37 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::IPDBRawSymbol::findChildren(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922763"></a>

## llvm::IPDBRawSymbol::findChildrenByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 40 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::IPDBRawSymbol::findChildrenByRVA(PDB_SymType Type,StringRef Name,PDB_NameSearchFlags Flags,uint32_t RVA) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922764"></a>

## llvm::IPDBRawSymbol::findInlineFramesByRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 43 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::IPDBRawSymbol::findInlineFramesByRVA(uint32_t RVA) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922765"></a>

## llvm::IPDBRawSymbol::getDataBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 45 · prototype

```
void llvm::IPDBRawSymbol::getDataBytes(llvm::SmallVector<uint8_t,32> & bytes) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922766"></a>

## llvm::IPDBRawSymbol::getBackEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 46 · prototype

```
void llvm::IPDBRawSymbol::getBackEndVersion(VersionInfo & Version) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922767"></a>

## llvm::IPDBRawSymbol::getAccess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 47 · prototype

```
PDB_MemberAccess llvm::IPDBRawSymbol::getAccess() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922768"></a>

## llvm::IPDBRawSymbol::getAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 48 · prototype

```
uint32_t llvm::IPDBRawSymbol::getAddressOffset() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922769"></a>

## llvm::IPDBRawSymbol::getAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 49 · prototype

```
uint32_t llvm::IPDBRawSymbol::getAddressSection() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922770"></a>

## llvm::IPDBRawSymbol::getAge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 50 · prototype

```
uint32_t llvm::IPDBRawSymbol::getAge() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922771"></a>

## llvm::IPDBRawSymbol::getArrayIndexTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 51 · prototype

```
uint32_t llvm::IPDBRawSymbol::getArrayIndexTypeId() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922772"></a>

## llvm::IPDBRawSymbol::getBaseDataOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 52 · prototype

```
uint32_t llvm::IPDBRawSymbol::getBaseDataOffset() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922773"></a>

## llvm::IPDBRawSymbol::getBaseDataSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 53 · prototype

```
uint32_t llvm::IPDBRawSymbol::getBaseDataSlot() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922774"></a>

## llvm::IPDBRawSymbol::getBaseSymbolId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 54 · prototype

```
uint32_t llvm::IPDBRawSymbol::getBaseSymbolId() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922775"></a>

## llvm::IPDBRawSymbol::getBuiltinType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 55 · prototype

```
PDB_BuiltinType llvm::IPDBRawSymbol::getBuiltinType() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922776"></a>

## llvm::IPDBRawSymbol::getBitPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 56 · prototype

```
uint32_t llvm::IPDBRawSymbol::getBitPosition() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922777"></a>

## llvm::IPDBRawSymbol::getCallingConvention

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 57 · prototype

```
PDB_CallingConv llvm::IPDBRawSymbol::getCallingConvention() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922778"></a>

## llvm::IPDBRawSymbol::getClassParentId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 58 · prototype

```
uint32_t llvm::IPDBRawSymbol::getClassParentId() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922779"></a>

## llvm::IPDBRawSymbol::getCompilerName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 59 · prototype

```
std::string llvm::IPDBRawSymbol::getCompilerName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922780"></a>

## llvm::IPDBRawSymbol::getCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 60 · prototype

```
uint32_t llvm::IPDBRawSymbol::getCount() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922781"></a>

## llvm::IPDBRawSymbol::getCountLiveRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 61 · prototype

```
uint32_t llvm::IPDBRawSymbol::getCountLiveRanges() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922782"></a>

## llvm::IPDBRawSymbol::getFrontEndVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 62 · prototype

```
void llvm::IPDBRawSymbol::getFrontEndVersion(VersionInfo & Version) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922783"></a>

## llvm::IPDBRawSymbol::getLanguage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 63 · prototype

```
PDB_Lang llvm::IPDBRawSymbol::getLanguage() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922784"></a>

## llvm::IPDBRawSymbol::getLexicalParentId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 64 · prototype

```
uint32_t llvm::IPDBRawSymbol::getLexicalParentId() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922785"></a>

## llvm::IPDBRawSymbol::getLibraryName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 65 · prototype

```
std::string llvm::IPDBRawSymbol::getLibraryName() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922786"></a>

## llvm::IPDBRawSymbol::getLiveRangeStartAddressOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 66 · prototype

```
uint32_t llvm::IPDBRawSymbol::getLiveRangeStartAddressOffset() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922787"></a>

## llvm::IPDBRawSymbol::getLiveRangeStartAddressSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 67 · prototype

```
uint32_t llvm::IPDBRawSymbol::getLiveRangeStartAddressSection() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922788"></a>

## llvm::IPDBRawSymbol::getLiveRangeStartRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 68 · prototype

```
uint32_t llvm::IPDBRawSymbol::getLiveRangeStartRelativeVirtualAddress() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922789"></a>

## llvm::IPDBRawSymbol::getLocalBasePointerRegisterId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 69 · prototype

```
PDB_RegisterId llvm::IPDBRawSymbol::getLocalBasePointerRegisterId() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922790"></a>

## llvm::IPDBRawSymbol::getLowerBoundId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 70 · prototype

```
uint32_t llvm::IPDBRawSymbol::getLowerBoundId() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922791"></a>

## llvm::IPDBRawSymbol::getMemorySpaceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 71 · prototype

```
uint32_t llvm::IPDBRawSymbol::getMemorySpaceKind() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922792"></a>

## llvm::IPDBRawSymbol::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 72 · prototype

```
std::string llvm::IPDBRawSymbol::getName() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922793"></a>

## llvm::IPDBRawSymbol::getNumberOfAcceleratorPointerTags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 73 · prototype

```
uint32_t llvm::IPDBRawSymbol::getNumberOfAcceleratorPointerTags() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922794"></a>

## llvm::IPDBRawSymbol::getNumberOfColumns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 74 · prototype

```
uint32_t llvm::IPDBRawSymbol::getNumberOfColumns() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922795"></a>

## llvm::IPDBRawSymbol::getNumberOfModifiers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 75 · prototype

```
uint32_t llvm::IPDBRawSymbol::getNumberOfModifiers() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922796"></a>

## llvm::IPDBRawSymbol::getNumberOfRegisterIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 76 · prototype

```
uint32_t llvm::IPDBRawSymbol::getNumberOfRegisterIndices() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922797"></a>

## llvm::IPDBRawSymbol::getNumberOfRows

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 77 · prototype

```
uint32_t llvm::IPDBRawSymbol::getNumberOfRows() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922798"></a>

## llvm::IPDBRawSymbol::getObjectFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 78 · prototype

```
std::string llvm::IPDBRawSymbol::getObjectFileName() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922799"></a>

## llvm::IPDBRawSymbol::getOemId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 79 · prototype

```
uint32_t llvm::IPDBRawSymbol::getOemId() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922800"></a>

## llvm::IPDBRawSymbol::getOemSymbolId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 80 · prototype

```
uint32_t llvm::IPDBRawSymbol::getOemSymbolId() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922801"></a>

## llvm::IPDBRawSymbol::getOffsetInUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 81 · prototype

```
uint32_t llvm::IPDBRawSymbol::getOffsetInUdt() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922802"></a>

## llvm::IPDBRawSymbol::getPlatform

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 82 · prototype

```
PDB_Cpu llvm::IPDBRawSymbol::getPlatform() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922803"></a>

## llvm::IPDBRawSymbol::getRank

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 83 · prototype

```
uint32_t llvm::IPDBRawSymbol::getRank() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922804"></a>

## llvm::IPDBRawSymbol::getRegisterId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 84 · prototype

```
PDB_RegisterId llvm::IPDBRawSymbol::getRegisterId() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922805"></a>

## llvm::IPDBRawSymbol::getRegisterType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 85 · prototype

```
uint32_t llvm::IPDBRawSymbol::getRegisterType() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922806"></a>

## llvm::IPDBRawSymbol::getRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 86 · prototype

```
uint32_t llvm::IPDBRawSymbol::getRelativeVirtualAddress() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922807"></a>

## llvm::IPDBRawSymbol::getSamplerSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 87 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSamplerSlot() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922808"></a>

## llvm::IPDBRawSymbol::getSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 88 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSignature() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922809"></a>

## llvm::IPDBRawSymbol::getSizeInUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 89 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSizeInUdt() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922810"></a>

## llvm::IPDBRawSymbol::getSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 90 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSlot() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922811"></a>

## llvm::IPDBRawSymbol::getSourceFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 91 · prototype

```
std::string llvm::IPDBRawSymbol::getSourceFileName() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922812"></a>

## llvm::IPDBRawSymbol::getStride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 92 · prototype

```
uint32_t llvm::IPDBRawSymbol::getStride() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922813"></a>

## llvm::IPDBRawSymbol::getSubTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 93 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSubTypeId() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922814"></a>

## llvm::IPDBRawSymbol::getSymbolsFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 94 · prototype

```
std::string llvm::IPDBRawSymbol::getSymbolsFileName() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922815"></a>

## llvm::IPDBRawSymbol::getSymIndexId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 95 · prototype

```
uint32_t llvm::IPDBRawSymbol::getSymIndexId() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922816"></a>

## llvm::IPDBRawSymbol::getTargetOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 96 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTargetOffset() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922817"></a>

## llvm::IPDBRawSymbol::getTargetRelativeVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 97 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTargetRelativeVirtualAddress() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922818"></a>

## llvm::IPDBRawSymbol::getTargetVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 98 · prototype

```
uint64_t llvm::IPDBRawSymbol::getTargetVirtualAddress() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922819"></a>

## llvm::IPDBRawSymbol::getTargetSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 99 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTargetSection() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922820"></a>

## llvm::IPDBRawSymbol::getTextureSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 100 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTextureSlot() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922821"></a>

## llvm::IPDBRawSymbol::getTimeStamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 101 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTimeStamp() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922822"></a>

## llvm::IPDBRawSymbol::getToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 102 · prototype

```
uint32_t llvm::IPDBRawSymbol::getToken() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922823"></a>

## llvm::IPDBRawSymbol::getTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 103 · prototype

```
uint32_t llvm::IPDBRawSymbol::getTypeId() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922824"></a>

## llvm::IPDBRawSymbol::getUavSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 104 · prototype

```
uint32_t llvm::IPDBRawSymbol::getUavSlot() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922825"></a>

## llvm::IPDBRawSymbol::getUndecoratedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 105 · prototype

```
std::string llvm::IPDBRawSymbol::getUndecoratedName() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922826"></a>

## llvm::IPDBRawSymbol::getUnmodifiedTypeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 106 · prototype

```
uint32_t llvm::IPDBRawSymbol::getUnmodifiedTypeId() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922827"></a>

## llvm::IPDBRawSymbol::getUpperBoundId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 107 · prototype

```
uint32_t llvm::IPDBRawSymbol::getUpperBoundId() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922828"></a>

## llvm::IPDBRawSymbol::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 108 · prototype

```
Variant llvm::IPDBRawSymbol::getValue() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922829"></a>

## llvm::IPDBRawSymbol::getVirtualBaseDispIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 109 · prototype

```
uint32_t llvm::IPDBRawSymbol::getVirtualBaseDispIndex() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922830"></a>

## llvm::IPDBRawSymbol::getVirtualBaseOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 110 · prototype

```
uint32_t llvm::IPDBRawSymbol::getVirtualBaseOffset() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922831"></a>

## llvm::IPDBRawSymbol::getVirtualTableShapeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 111 · prototype

```
uint32_t llvm::IPDBRawSymbol::getVirtualTableShapeId() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922832"></a>

## llvm::IPDBRawSymbol::getDataKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 112 · prototype

```
PDB_DataKind llvm::IPDBRawSymbol::getDataKind() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922833"></a>

## llvm::IPDBRawSymbol::getSymTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 113 · prototype

```
PDB_SymType llvm::IPDBRawSymbol::getSymTag() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922834"></a>

## llvm::IPDBRawSymbol::getGuid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 114 · prototype

```
PDB_UniqueId llvm::IPDBRawSymbol::getGuid() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922835"></a>

## llvm::IPDBRawSymbol::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 115 · prototype

```
int32_t llvm::IPDBRawSymbol::getOffset() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922836"></a>

## llvm::IPDBRawSymbol::getThisAdjust

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 116 · prototype

```
int32_t llvm::IPDBRawSymbol::getThisAdjust() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922837"></a>

## llvm::IPDBRawSymbol::getVirtualBasePointerOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 117 · prototype

```
int32_t llvm::IPDBRawSymbol::getVirtualBasePointerOffset() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922838"></a>

## llvm::IPDBRawSymbol::getLocationType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 118 · prototype

```
PDB_LocType llvm::IPDBRawSymbol::getLocationType() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922839"></a>

## llvm::IPDBRawSymbol::getMachineType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 119 · prototype

```
PDB_Machine llvm::IPDBRawSymbol::getMachineType() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922840"></a>

## llvm::IPDBRawSymbol::getThunkOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 120 · prototype

```
PDB_ThunkOrdinal llvm::IPDBRawSymbol::getThunkOrdinal() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922841"></a>

## llvm::IPDBRawSymbol::getLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 121 · prototype

```
uint64_t llvm::IPDBRawSymbol::getLength() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922842"></a>

## llvm::IPDBRawSymbol::getLiveRangeLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 122 · prototype

```
uint64_t llvm::IPDBRawSymbol::getLiveRangeLength() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922843"></a>

## llvm::IPDBRawSymbol::getVirtualAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 123 · prototype

```
uint64_t llvm::IPDBRawSymbol::getVirtualAddress() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922844"></a>

## llvm::IPDBRawSymbol::getUdtKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 124 · prototype

```
PDB_UdtType llvm::IPDBRawSymbol::getUdtKind() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922845"></a>

## llvm::IPDBRawSymbol::hasConstructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 125 · prototype

```
bool llvm::IPDBRawSymbol::hasConstructor() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922846"></a>

## llvm::IPDBRawSymbol::hasCustomCallingConvention

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 126 · prototype

```
bool llvm::IPDBRawSymbol::hasCustomCallingConvention() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922847"></a>

## llvm::IPDBRawSymbol::hasFarReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 127 · prototype

```
bool llvm::IPDBRawSymbol::hasFarReturn() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922848"></a>

## llvm::IPDBRawSymbol::isCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 128 · prototype

```
bool llvm::IPDBRawSymbol::isCode() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922849"></a>

## llvm::IPDBRawSymbol::isCompilerGenerated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 129 · prototype

```
bool llvm::IPDBRawSymbol::isCompilerGenerated() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922850"></a>

## llvm::IPDBRawSymbol::isConstType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 130 · prototype

```
bool llvm::IPDBRawSymbol::isConstType() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922851"></a>

## llvm::IPDBRawSymbol::isEditAndContinueEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 131 · prototype

```
bool llvm::IPDBRawSymbol::isEditAndContinueEnabled() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922852"></a>

## llvm::IPDBRawSymbol::isFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 132 · prototype

```
bool llvm::IPDBRawSymbol::isFunction() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922853"></a>

## llvm::IPDBRawSymbol::getAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 133 · prototype

```
bool llvm::IPDBRawSymbol::getAddressTaken() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922854"></a>

## llvm::IPDBRawSymbol::getNoStackOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 134 · prototype

```
bool llvm::IPDBRawSymbol::getNoStackOrdering() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922855"></a>

## llvm::IPDBRawSymbol::hasAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 135 · prototype

```
bool llvm::IPDBRawSymbol::hasAlloca() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922856"></a>

## llvm::IPDBRawSymbol::hasAssignmentOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 136 · prototype

```
bool llvm::IPDBRawSymbol::hasAssignmentOperator() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922857"></a>

## llvm::IPDBRawSymbol::hasCTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 137 · prototype

```
bool llvm::IPDBRawSymbol::hasCTypes() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922858"></a>

## llvm::IPDBRawSymbol::hasCastOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 138 · prototype

```
bool llvm::IPDBRawSymbol::hasCastOperator() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922859"></a>

## llvm::IPDBRawSymbol::hasDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 139 · prototype

```
bool llvm::IPDBRawSymbol::hasDebugInfo() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922860"></a>

## llvm::IPDBRawSymbol::hasEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 140 · prototype

```
bool llvm::IPDBRawSymbol::hasEH() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922861"></a>

## llvm::IPDBRawSymbol::hasEHa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 141 · prototype

```
bool llvm::IPDBRawSymbol::hasEHa() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922862"></a>

## llvm::IPDBRawSymbol::hasFramePointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 142 · prototype

```
bool llvm::IPDBRawSymbol::hasFramePointer() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922863"></a>

## llvm::IPDBRawSymbol::hasInlAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 143 · prototype

```
bool llvm::IPDBRawSymbol::hasInlAsm() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922864"></a>

## llvm::IPDBRawSymbol::hasInlineAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 144 · prototype

```
bool llvm::IPDBRawSymbol::hasInlineAttribute() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922865"></a>

## llvm::IPDBRawSymbol::hasInterruptReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 145 · prototype

```
bool llvm::IPDBRawSymbol::hasInterruptReturn() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922866"></a>

## llvm::IPDBRawSymbol::hasLongJump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 146 · prototype

```
bool llvm::IPDBRawSymbol::hasLongJump() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922867"></a>

## llvm::IPDBRawSymbol::hasManagedCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 147 · prototype

```
bool llvm::IPDBRawSymbol::hasManagedCode() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922868"></a>

## llvm::IPDBRawSymbol::hasNestedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 148 · prototype

```
bool llvm::IPDBRawSymbol::hasNestedTypes() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922869"></a>

## llvm::IPDBRawSymbol::hasNoInlineAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 149 · prototype

```
bool llvm::IPDBRawSymbol::hasNoInlineAttribute() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922870"></a>

## llvm::IPDBRawSymbol::hasNoReturnAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 150 · prototype

```
bool llvm::IPDBRawSymbol::hasNoReturnAttribute() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922871"></a>

## llvm::IPDBRawSymbol::hasOptimizedCodeDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 151 · prototype

```
bool llvm::IPDBRawSymbol::hasOptimizedCodeDebugInfo() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922872"></a>

## llvm::IPDBRawSymbol::hasOverloadedOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 152 · prototype

```
bool llvm::IPDBRawSymbol::hasOverloadedOperator() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922873"></a>

## llvm::IPDBRawSymbol::hasSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 153 · prototype

```
bool llvm::IPDBRawSymbol::hasSEH() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922874"></a>

## llvm::IPDBRawSymbol::hasSecurityChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 154 · prototype

```
bool llvm::IPDBRawSymbol::hasSecurityChecks() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922875"></a>

## llvm::IPDBRawSymbol::hasSetJump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 155 · prototype

```
bool llvm::IPDBRawSymbol::hasSetJump() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922876"></a>

## llvm::IPDBRawSymbol::hasStrictGSCheck

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 156 · prototype

```
bool llvm::IPDBRawSymbol::hasStrictGSCheck() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922877"></a>

## llvm::IPDBRawSymbol::isAcceleratorGroupSharedLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 157 · prototype

```
bool llvm::IPDBRawSymbol::isAcceleratorGroupSharedLocal() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922878"></a>

## llvm::IPDBRawSymbol::isAcceleratorPointerTagLiveRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 158 · prototype

```
bool llvm::IPDBRawSymbol::isAcceleratorPointerTagLiveRange() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922879"></a>

## llvm::IPDBRawSymbol::isAcceleratorStubFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 159 · prototype

```
bool llvm::IPDBRawSymbol::isAcceleratorStubFunction() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922880"></a>

## llvm::IPDBRawSymbol::isAggregated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 160 · prototype

```
bool llvm::IPDBRawSymbol::isAggregated() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922881"></a>

## llvm::IPDBRawSymbol::isIntroVirtualFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 161 · prototype

```
bool llvm::IPDBRawSymbol::isIntroVirtualFunction() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922882"></a>

## llvm::IPDBRawSymbol::isCVTCIL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 162 · prototype

```
bool llvm::IPDBRawSymbol::isCVTCIL() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922883"></a>

## llvm::IPDBRawSymbol::isConstructorVirtualBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 163 · prototype

```
bool llvm::IPDBRawSymbol::isConstructorVirtualBase() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922884"></a>

## llvm::IPDBRawSymbol::isCxxReturnUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 164 · prototype

```
bool llvm::IPDBRawSymbol::isCxxReturnUdt() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922885"></a>

## llvm::IPDBRawSymbol::isDataAligned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 165 · prototype

```
bool llvm::IPDBRawSymbol::isDataAligned() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922886"></a>

## llvm::IPDBRawSymbol::isHLSLData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 166 · prototype

```
bool llvm::IPDBRawSymbol::isHLSLData() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922887"></a>

## llvm::IPDBRawSymbol::isHotpatchable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 167 · prototype

```
bool llvm::IPDBRawSymbol::isHotpatchable() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922888"></a>

## llvm::IPDBRawSymbol::isIndirectVirtualBaseClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 168 · prototype

```
bool llvm::IPDBRawSymbol::isIndirectVirtualBaseClass() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922889"></a>

## llvm::IPDBRawSymbol::isInterfaceUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 169 · prototype

```
bool llvm::IPDBRawSymbol::isInterfaceUdt() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922890"></a>

## llvm::IPDBRawSymbol::isIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 170 · prototype

```
bool llvm::IPDBRawSymbol::isIntrinsic() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922891"></a>

## llvm::IPDBRawSymbol::isLTCG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 171 · prototype

```
bool llvm::IPDBRawSymbol::isLTCG() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922892"></a>

## llvm::IPDBRawSymbol::isLocationControlFlowDependent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 172 · prototype

```
bool llvm::IPDBRawSymbol::isLocationControlFlowDependent() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922893"></a>

## llvm::IPDBRawSymbol::isMSILNetmodule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 173 · prototype

```
bool llvm::IPDBRawSymbol::isMSILNetmodule() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922894"></a>

## llvm::IPDBRawSymbol::isMatrixRowMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 174 · prototype

```
bool llvm::IPDBRawSymbol::isMatrixRowMajor() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922895"></a>

## llvm::IPDBRawSymbol::isManagedCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 175 · prototype

```
bool llvm::IPDBRawSymbol::isManagedCode() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922896"></a>

## llvm::IPDBRawSymbol::isMSILCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 176 · prototype

```
bool llvm::IPDBRawSymbol::isMSILCode() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922897"></a>

## llvm::IPDBRawSymbol::isMultipleInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 177 · prototype

```
bool llvm::IPDBRawSymbol::isMultipleInheritance() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922898"></a>

## llvm::IPDBRawSymbol::isNaked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 178 · prototype

```
bool llvm::IPDBRawSymbol::isNaked() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922899"></a>

## llvm::IPDBRawSymbol::isNested

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 179 · prototype

```
bool llvm::IPDBRawSymbol::isNested() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922900"></a>

## llvm::IPDBRawSymbol::isOptimizedAway

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 180 · prototype

```
bool llvm::IPDBRawSymbol::isOptimizedAway() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922901"></a>

## llvm::IPDBRawSymbol::isPacked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 181 · prototype

```
bool llvm::IPDBRawSymbol::isPacked() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922902"></a>

## llvm::IPDBRawSymbol::isPointerBasedOnSymbolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 182 · prototype

```
bool llvm::IPDBRawSymbol::isPointerBasedOnSymbolValue() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922903"></a>

## llvm::IPDBRawSymbol::isPointerToDataMember

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 183 · prototype

```
bool llvm::IPDBRawSymbol::isPointerToDataMember() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922904"></a>

## llvm::IPDBRawSymbol::isPointerToMemberFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 184 · prototype

```
bool llvm::IPDBRawSymbol::isPointerToMemberFunction() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922905"></a>

## llvm::IPDBRawSymbol::isPureVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 185 · prototype

```
bool llvm::IPDBRawSymbol::isPureVirtual() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922906"></a>

## llvm::IPDBRawSymbol::isRValueReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 186 · prototype

```
bool llvm::IPDBRawSymbol::isRValueReference() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922907"></a>

## llvm::IPDBRawSymbol::isRefUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 187 · prototype

```
bool llvm::IPDBRawSymbol::isRefUdt() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922908"></a>

## llvm::IPDBRawSymbol::isReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 188 · prototype

```
bool llvm::IPDBRawSymbol::isReference() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922909"></a>

## llvm::IPDBRawSymbol::isRestrictedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 189 · prototype

```
bool llvm::IPDBRawSymbol::isRestrictedType() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922910"></a>

## llvm::IPDBRawSymbol::isReturnValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 190 · prototype

```
bool llvm::IPDBRawSymbol::isReturnValue() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922911"></a>

## llvm::IPDBRawSymbol::isSafeBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 191 · prototype

```
bool llvm::IPDBRawSymbol::isSafeBuffers() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922912"></a>

## llvm::IPDBRawSymbol::isScoped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 192 · prototype

```
bool llvm::IPDBRawSymbol::isScoped() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922913"></a>

## llvm::IPDBRawSymbol::isSdl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 193 · prototype

```
bool llvm::IPDBRawSymbol::isSdl() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922914"></a>

## llvm::IPDBRawSymbol::isSingleInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 194 · prototype

```
bool llvm::IPDBRawSymbol::isSingleInheritance() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922915"></a>

## llvm::IPDBRawSymbol::isSplitted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 195 · prototype

```
bool llvm::IPDBRawSymbol::isSplitted() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922916"></a>

## llvm::IPDBRawSymbol::isStatic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 196 · prototype

```
bool llvm::IPDBRawSymbol::isStatic() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922917"></a>

## llvm::IPDBRawSymbol::hasPrivateSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 197 · prototype

```
bool llvm::IPDBRawSymbol::hasPrivateSymbols() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922918"></a>

## llvm::IPDBRawSymbol::isUnalignedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 198 · prototype

```
bool llvm::IPDBRawSymbol::isUnalignedType() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922919"></a>

## llvm::IPDBRawSymbol::isUnreached

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 199 · prototype

```
bool llvm::IPDBRawSymbol::isUnreached() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922920"></a>

## llvm::IPDBRawSymbol::isValueUdt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 200 · prototype

```
bool llvm::IPDBRawSymbol::isValueUdt() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922921"></a>

## llvm::IPDBRawSymbol::isVirtual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 201 · prototype

```
bool llvm::IPDBRawSymbol::isVirtual() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922922"></a>

## llvm::IPDBRawSymbol::isVirtualBaseClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 202 · prototype

```
bool llvm::IPDBRawSymbol::isVirtualBaseClass() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922923"></a>

## llvm::IPDBRawSymbol::isVirtualInheritance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 203 · prototype

```
bool llvm::IPDBRawSymbol::isVirtualInheritance() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922924"></a>

## llvm::IPDBRawSymbol::isVolatileType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 204 · prototype

```
bool llvm::IPDBRawSymbol::isVolatileType() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922925"></a>

## llvm::IPDBRawSymbol::wasInlined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 205 · prototype

```
bool llvm::IPDBRawSymbol::wasInlined() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922926"></a>

## llvm::IPDBRawSymbol::getUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBRawSymbol.h, строка 206 · prototype

```
std::string llvm::IPDBRawSymbol::getUnused() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922927"></a>

## llvm::IPDBSession::~IPDBSession

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 26 · prototype

```
llvm::IPDBSession::~IPDBSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922928"></a>

## llvm::IPDBSession::getLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 28 · prototype

```
uint64_t llvm::IPDBSession::getLoadAddress() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922929"></a>

## llvm::IPDBSession::setLoadAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 29 · prototype

```
void llvm::IPDBSession::setLoadAddress(uint64_t Address)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922930"></a>

## llvm::IPDBSession::getGlobalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 30 · prototype

```
std::unique_ptr<PDBSymbolExe> llvm::IPDBSession::getGlobalScope() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922931"></a>

## llvm::IPDBSession::getSymbolById

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 31 · prototype

```
std::unique_ptr<PDBSymbol> llvm::IPDBSession::getSymbolById(uint32_t SymbolId) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922932"></a>

## llvm::IPDBSession::getConcreteSymbolById

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 34 · function

```
std::unique_ptr<T> llvm::IPDBSession::getConcreteSymbolById(uint32_t SymbolId) const
```

AST · строки 34–44

```
35 Объявляет — auto Symbol(getSymbolById(SymbolId));
36 Если (!Symbol)
37   Возвращает nullptr
39 Объявляет — T *ConcreteSymbol = dyn_cast<T>(Symbol.get());
40 Если (!ConcreteSymbol)
41   Возвращает nullptr
42 Вызывает Symbol.release()
43 Возвращает std::unique_ptr<T>(ConcreteSymbol)
```

<a id="sym-1922933"></a>

## llvm::IPDBSession::findSymbolByAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 47 · prototype

```
std::unique_ptr<PDBSymbol> llvm::IPDBSession::findSymbolByAddress(uint64_t Address,PDB_SymType Type) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922934"></a>

## llvm::IPDBSession::findLineNumbersByAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 49 · prototype

```
std::unique_ptr<IPDBEnumLineNumbers> llvm::IPDBSession::findLineNumbersByAddress(uint64_t Address,uint32_t Length) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922935"></a>

## llvm::IPDBSession::getAllSourceFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 51 · prototype

```
std::unique_ptr<IPDBEnumSourceFiles> llvm::IPDBSession::getAllSourceFiles() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922936"></a>

## llvm::IPDBSession::getSourceFilesForCompiland

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 53 · prototype

```
std::unique_ptr<IPDBEnumSourceFiles> llvm::IPDBSession::getSourceFilesForCompiland(const PDBSymbolCompiland & Compiland) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922937"></a>

## llvm::IPDBSession::getSourceFileById

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 55 · prototype

```
std::unique_ptr<IPDBSourceFile> llvm::IPDBSession::getSourceFileById(uint32_t FileId) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922938"></a>

## llvm::IPDBSession::getDebugStreams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSession.h, строка 57 · prototype

```
std::unique_ptr<IPDBEnumDataStreams> llvm::IPDBSession::getDebugStreams() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922939"></a>

## llvm::IPDBSourceFile::~IPDBSourceFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 25 · prototype

```
llvm::IPDBSourceFile::~IPDBSourceFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922940"></a>

## llvm::IPDBSourceFile::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 27 · prototype

```
void llvm::IPDBSourceFile::dump(raw_ostream & OS,int Indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922941"></a>

## llvm::IPDBSourceFile::getFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 29 · prototype

```
std::string llvm::IPDBSourceFile::getFileName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922942"></a>

## llvm::IPDBSourceFile::getUniqueId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 30 · prototype

```
uint32_t llvm::IPDBSourceFile::getUniqueId() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922943"></a>

## llvm::IPDBSourceFile::getChecksum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 31 · prototype

```
std::string llvm::IPDBSourceFile::getChecksum() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922944"></a>

## llvm::IPDBSourceFile::getChecksumType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 32 · prototype

```
PDB_Checksum llvm::IPDBSourceFile::getChecksumType() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922945"></a>

## llvm::IPDBSourceFile::getCompilands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/IPDBSourceFile.h, строка 33 · prototype

```
std::unique_ptr<IPDBEnumSymbols> llvm::IPDBSourceFile::getCompilands() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1922946"></a>

## llvm::loadDataForPDB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDB.h, строка 19 · prototype

```
PDB_ErrorCode llvm::loadDataForPDB(PDB_ReaderType Type,StringRef Path,std::unique_ptr<IPDBSession> & Session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922947"></a>

## llvm::loadDataForEXE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDB.h, строка 22 · prototype

```
PDB_ErrorCode llvm::loadDataForEXE(PDB_ReaderType Type,StringRef Path,std::unique_ptr<IPDBSession> & Session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922948"></a>

## llvm::PDBContext::PDBContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 30 · prototype

```
llvm::PDBContext::PDBContext(PDBContext &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1922949"></a>

## llvm::PDBContext::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 31 · prototype

```
PDBContext & llvm::PDBContext::operator =(PDBContext &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1922950"></a>

## llvm::PDBContext::PDBContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 34 · prototype

```
llvm::PDBContext::PDBContext(const object::COFFObjectFile & Object,std::unique_ptr<IPDBSession> PDBSession,bool RelativeAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922951"></a>

## llvm::PDBContext::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 38 · function

```
bool llvm::PDBContext::classof(const DIContext * DICtx)
```

AST · строки 38–40

```
39 Возвращает DICtx->getKind() == CK_PDB
```

<a id="sym-1922952"></a>

## llvm::PDBContext::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 42 · prototype

```
void llvm::PDBContext::dump(raw_ostream & OS,DIDumpType DumpType=DIDT_All)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922953"></a>

## llvm::PDBContext::getLineInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 44 · prototype

```
DILineInfo llvm::PDBContext::getLineInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922954"></a>

## llvm::PDBContext::getLineInfoForAddressRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 47 · prototype

```
DILineInfoTable llvm::PDBContext::getLineInfoForAddressRange(uint64_t Address,uint64_t Size,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922955"></a>

## llvm::PDBContext::getInliningInfoForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 50 · prototype

```
DIInliningInfo llvm::PDBContext::getInliningInfoForAddress(uint64_t Address,DILineInfoSpecifier Specifier=DILineInfoSpecifier ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1922956"></a>

## llvm::PDBContext::getFunctionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBContext.h, строка 55 · prototype

```
std::string llvm::PDBContext::getFunctionName(uint64_t Address,DINameKind NameKind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1922957"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 20 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_VariantType & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922958"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 21 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_CallingConv & Conv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922959"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 22 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_DataKind & Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922960"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 23 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_RegisterId & Reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922961"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 24 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_LocType & Loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922962"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 25 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_ThunkOrdinal & Thunk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922963"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 26 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_Checksum & Checksum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922964"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 27 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_Lang & Lang)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922965"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 28 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_SymType & Tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922966"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 29 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_MemberAccess & Access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922967"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 30 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_UdtType & Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922968"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 31 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PDB_UniqueId & Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922969"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 33 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Variant & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922970"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 34 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const VersionInfo & Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922971"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBExtras.h, строка 35 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const TagStats & Stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922972"></a>

## llvm::PDBSymDumper::PDBSymDumper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 21 · prototype

```
llvm::PDBSymDumper::PDBSymDumper(bool ShouldRequireImpl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922973"></a>

## llvm::PDBSymDumper::~PDBSymDumper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 22 · prototype

```
llvm::PDBSymDumper::~PDBSymDumper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1922974"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 24 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolAnnotation & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922975"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 25 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolBlock & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922976"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 26 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolCompiland & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922977"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 27 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolCompilandDetails & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922978"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 28 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolCompilandEnv & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922979"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 29 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolCustom & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922980"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 30 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolData & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922981"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 31 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolExe & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922982"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 32 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolFunc & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922983"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 33 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolFuncDebugEnd & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922984"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 34 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolFuncDebugStart & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922985"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 35 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolLabel & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922986"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 36 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolPublicSymbol & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922987"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 37 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolThunk & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922988"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 38 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeArray & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922989"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 39 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeBaseClass & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922990"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 40 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeBuiltin & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922991"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 41 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeCustom & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922992"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 42 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeDimension & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922993"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 43 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeEnum & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922994"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 44 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeFriend & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922995"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 45 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeFunctionArg & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922996"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 46 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeFunctionSig & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922997"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 47 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeManaged & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922998"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 48 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypePointer & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1922999"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 49 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeTypedef & Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1923000"></a>

## llvm::PDBSymDumper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/DebugInfo/PDB/PDBSymDumper.h, строка 50 · prototype

```
void llvm::PDBSymDumper::dump(const PDBSymbolTypeUDT & Symbol)
```

Реализация для этой записи пока не установлена.

