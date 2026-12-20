# Записи 1936001–1937000

[По модулям](README.md) · [Предыдущий том](symbols-1936.md) · [Следующий том](symbols-1938.md)

<a id="sym-1936001"></a>

## llvm::TargetLowering::getTargetNodeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2574 · prototype

```
const char * llvm::TargetLowering::getTargetNodeName(unsigned Opcode) const
```

Комментарий исходника

```
This method returns the name of a target specific DAG node.
```

<a id="sym-1936002"></a>

## llvm::TargetLowering::createFastISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2578 · function

```
FastISel * llvm::TargetLowering::createFastISel(FunctionLoweringInfo &,const TargetLibraryInfo *) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2578–2581

```
2580 Возвращает nullptr
```

<a id="sym-1936003"></a>

## llvm::TargetLowering::verifyReturnAddressArgumentIsConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2584 · prototype

```
bool llvm::TargetLowering::verifyReturnAddressArgumentIsConstant(SDValue Op,SelectionDAG & DAG) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936004"></a>

## llvm::TargetLowering::ExpandInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2595 · function

```
bool llvm::TargetLowering::ExpandInlineAsm(CallInst *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2595–2597

```
2596 Возвращает false
```

<a id="sym-1936005"></a>

## llvm::TargetLowering::AsmOperandInfo::isMatchingInputConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2644 · prototype

```
bool llvm::TargetLowering::AsmOperandInfo::isMatchingInputConstraint() const
```

Комментарий исходника

```
Return true of this is an input operand that is a matching constraint
like "4".
```

<a id="sym-1936006"></a>

## llvm::TargetLowering::AsmOperandInfo::getMatchedOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2648 · prototype

```
unsigned llvm::TargetLowering::AsmOperandInfo::getMatchedOperand() const
```

Комментарий исходника

```
If this is an input matching constraint, this method returns the output
operand it matches.
```

<a id="sym-1936007"></a>

## llvm::TargetLowering::AsmOperandInfo::AsmOperandInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2651 · function

```
llvm::TargetLowering::AsmOperandInfo::AsmOperandInfo(InlineAsm::ConstraintInfo Info)
```

AST · строки 2651–2654

```
2652 Инициализирует — : InlineAsm::ConstraintInfo(std::move(Info)), ConstraintType(TargetLowering::C_Unknown), CallOperandVal(nullptr), ConstraintVT(MVT::Other)
2654 Пустое тело функции.
```

<a id="sym-1936008"></a>

## llvm::TargetLowering::ParseConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2663 · prototype

```
AsmOperandInfoVector llvm::TargetLowering::ParseConstraints(const DataLayout & DL,const TargetRegisterInfo * TRI,ImmutableCallSite CS) const
```

Комментарий исходника

```
Split up the constraint string from the inline assembly value into the
specific constraints and their prefixes, and also tie in the associated
operand values.  If this returns an empty vector, and if the constraint
string itself isn't empty, there was an error parsing.
```

<a id="sym-1936009"></a>

## llvm::TargetLowering::getMultipleConstraintMatchWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2669 · prototype

```
ConstraintWeight llvm::TargetLowering::getMultipleConstraintMatchWeight(AsmOperandInfo & info,int maIndex) const
```

Комментарий исходника

```
Examine constraint type and operand type and determine a weight value.
The operand object must already have been set up with the operand type.
```

<a id="sym-1936010"></a>

## llvm::TargetLowering::getSingleConstraintMatchWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2674 · prototype

```
ConstraintWeight llvm::TargetLowering::getSingleConstraintMatchWeight(AsmOperandInfo & info,const char * constraint) const
```

Комментарий исходника

```
Examine constraint string and operand type and determine a weight value.
The operand object must already have been set up with the operand type.
```

<a id="sym-1936011"></a>

## llvm::TargetLowering::ComputeConstraintToUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2681 · prototype

```
void llvm::TargetLowering::ComputeConstraintToUse(AsmOperandInfo & OpInfo,SDValue Op,SelectionDAG * DAG=nullptr) const
```

Комментарий исходника

```
Determines the constraint code and constraint type to use for the specific
AsmOperandInfo, setting OpInfo.ConstraintCode and OpInfo.ConstraintType.
If the actual operand being passed in is available, it can be passed in as
Op, otherwise an empty SDValue can be passed.
```

<a id="sym-1936012"></a>

## llvm::TargetLowering::getConstraintType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2686 · prototype

```
ConstraintType llvm::TargetLowering::getConstraintType(StringRef Constraint) const
```

Комментарий исходника

```
Given a constraint, return the type of constraint it is for this target.
```

<a id="sym-1936013"></a>

## llvm::TargetLowering::getRegForInlineAsmConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2698 · prototype

```
std::pair<unsigned,const TargetRegisterClass * > llvm::TargetLowering::getRegForInlineAsmConstraint(const TargetRegisterInfo * TRI,StringRef Constraint,MVT VT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936014"></a>

## llvm::TargetLowering::getInlineAsmMemConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2701 · function

```
unsigned llvm::TargetLowering::getInlineAsmMemConstraint(StringRef ConstraintCode) const
```

AST · строки 2701–2707

```
2702 Если (ConstraintCode == "i")
2703   Возвращает InlineAsm::Constraint_i
2704 Иначе
2704   Если (ConstraintCode == "m")
2705     Возвращает InlineAsm::Constraint_m
2706 Возвращает InlineAsm::Constraint_Unknown
```

<a id="sym-1936015"></a>

## llvm::TargetLowering::LowerXConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2712 · prototype

```
const char * llvm::TargetLowering::LowerXConstraint(EVT ConstraintVT) const
```

Комментарий исходника

```
Try to replace an X constraint, which matches anything, with another that
has more specific requirements based on the type of the corresponding
operand.  This returns null if there is no replacement to make.
```

<a id="sym-1936016"></a>

## llvm::TargetLowering::LowerAsmOperandForConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2716 · prototype

```
void llvm::TargetLowering::LowerAsmOperandForConstraint(SDValue Op,std::string & Constraint,std::vector<SDValue> & Ops,SelectionDAG & DAG) const
```

Комментарий исходника

```
Lower the specified operand into the Ops vector.  If it is invalid, don't
add anything to Ops.
```

<a id="sym-1936017"></a>

## llvm::TargetLowering::BuildSDIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2723 · prototype

```
SDValue llvm::TargetLowering::BuildSDIV(SDNode * N,const APInt & Divisor,SelectionDAG & DAG,bool IsAfterLegalization,std::vector<SDNode * > * Created) const
```

Комментарий исходника

```
===--------------------------------------------------------------------===//
Div utility functions
```

<a id="sym-1936018"></a>

## llvm::TargetLowering::BuildUDIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2726 · prototype

```
SDValue llvm::TargetLowering::BuildUDIV(SDNode * N,const APInt & Divisor,SelectionDAG & DAG,bool IsAfterLegalization,std::vector<SDNode * > * Created) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936019"></a>

## llvm::TargetLowering::BuildSDIVPow2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2729 · function

```
SDValue llvm::TargetLowering::BuildSDIVPow2(SDNode * N,const APInt & Divisor,SelectionDAG & DAG,std::vector<SDNode * > * Created) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2729–2733

```
2732 Возвращает SDValue()
```

<a id="sym-1936020"></a>

## llvm::TargetLowering::combineRepeatedFPDivisors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2737 · function

```
bool llvm::TargetLowering::combineRepeatedFPDivisors(unsigned NumUsers) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2737–2739

```
2738 Возвращает false
```

<a id="sym-1936021"></a>

## llvm::TargetLowering::getRsqrtEstimate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2754 · function

```
SDValue llvm::TargetLowering::getRsqrtEstimate(SDValue Operand,DAGCombinerInfo & DCI,unsigned & RefinementSteps,bool & UseOneConstNR) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2754–2758

```
2757 Возвращает SDValue()
```

<a id="sym-1936022"></a>

## llvm::TargetLowering::getRecipEstimate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2768 · function

```
SDValue llvm::TargetLowering::getRecipEstimate(SDValue Operand,DAGCombinerInfo & DCI,unsigned & RefinementSteps) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2768–2771

```
2770 Возвращает SDValue()
```

<a id="sym-1936023"></a>

## llvm::TargetLowering::expandMUL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2786 · prototype

```
bool llvm::TargetLowering::expandMUL(SDNode * N,SDValue & Lo,SDValue & Hi,EVT HiLoVT,SelectionDAG & DAG,SDValue LL=SDValue (),SDValue LH=SDValue (),SDValue RL=SDValue (),SDValue RH=SDValue ()) const
```

Комментарий исходника

```
Expand a MUL into two nodes.  One that computes the high bits of
the result and one that computes the low bits.
\param HiLoVT The value type to use for the Lo and Hi nodes.
\param LL Low bits of the LHS of the MUL.  You can use this parameter
if you want to control how low bits are extracted from the LHS.
\param LH High bits of the LHS of the MUL.  See LL for meaning.
\param RL Low bits of the RHS of the MUL.  See LL for meaning
\param RH High bits of the RHS of the MUL.  See LL for meaning.
\returns true if the node has been expanded. false if it has not
```

<a id="sym-1936024"></a>

## llvm::TargetLowering::expandFP_TO_SINT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2795 · prototype

```
bool llvm::TargetLowering::expandFP_TO_SINT(SDNode * N,SDValue & Result,SelectionDAG & DAG) const
```

Комментарий исходника

```
Expand float(f32) to SINT(i64) conversion
\param N Node to expand
\param Result output after conversion
\returns True, if the expansion was successful, false otherwise
```

<a id="sym-1936025"></a>

## llvm::TargetLowering::EmitInstrWithCustomInserter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2810 · prototype

```
MachineBasicBlock * llvm::TargetLowering::EmitInstrWithCustomInserter(MachineInstr * MI,MachineBasicBlock * MBB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936026"></a>

## llvm::TargetLowering::AdjustInstrPostInstrSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2817 · prototype

```
void llvm::TargetLowering::AdjustInstrPostInstrSelection(MachineInstr * MI,SDNode * Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936027"></a>

## llvm::TargetLowering::useLoadStackGuardNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2821 · function

```
bool llvm::TargetLowering::useLoadStackGuardNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2821–2823

```
2822 Возвращает false
```

<a id="sym-1936028"></a>

## llvm::GetReturnInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2829 · prototype

```
void llvm::GetReturnInfo(Type * ReturnType,AttributeSet attr,SmallVectorImpl<ISD::OutputArg> & Outs,const TargetLowering & TLI,const DataLayout & DL)
```

Комментарий исходника

```
Given an LLVM IR type and return type attributes, compute the return value
EVTs and flags, and optionally also the offsets, if the return value is
being lowered to memory.
```

<a id="sym-1936029"></a>

## llvm::TargetLoweringObjectFile::TargetLoweringObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 40 · prototype

```
llvm::TargetLoweringObjectFile::TargetLoweringObjectFile(const TargetLoweringObjectFile &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936030"></a>

## llvm::TargetLoweringObjectFile::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 42 · prototype

```
void llvm::TargetLoweringObjectFile::operator =(const TargetLoweringObjectFile &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936031"></a>

## llvm::TargetLoweringObjectFile::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 50 · function

```
MCContext & llvm::TargetLoweringObjectFile::getContext() const
```

Границы Ctags · строки 50–50

```
50 Возвращает *Ctx
```

<a id="sym-1936032"></a>

## llvm::TargetLoweringObjectFile::TargetLoweringObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 52 · function

```
llvm::TargetLoweringObjectFile::TargetLoweringObjectFile()
```

AST · строки 52–54

```
52 Инициализирует — : MCObjectFileInfo(), Ctx(nullptr), DL(nullptr), SupportIndirectSymViaGOTPCRel(false), SupportGOTPCRelWithOffset(true)
54 Пустое тело функции.
```

<a id="sym-1936033"></a>

## llvm::TargetLoweringObjectFile::~TargetLoweringObjectFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 56 · prototype

```
llvm::TargetLoweringObjectFile::~TargetLoweringObjectFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936034"></a>

## llvm::TargetLoweringObjectFile::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 61 · prototype

```
void llvm::TargetLoweringObjectFile::Initialize(MCContext & ctx,const TargetMachine & TM)
```

Комментарий исходника

```
This method must be called before any actual lowering is done.  This
specifies the current context for codegen, and gives the lowering
implementations a chance to set up their default sections.
```

<a id="sym-1936035"></a>

## llvm::TargetLoweringObjectFile::emitPersonalityValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 63 · prototype

```
void llvm::TargetLoweringObjectFile::emitPersonalityValue(MCStreamer & Streamer,const TargetMachine & TM,const MCSymbol * Sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936036"></a>

## llvm::TargetLoweringObjectFile::emitModuleFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 68 · function

```
void llvm::TargetLoweringObjectFile::emitModuleFlags(MCStreamer & Streamer,ArrayRef<Module::ModuleFlagEntry> Flags,Mangler & Mang,const TargetMachine & TM) const
```

AST · строки 68–70

```
70 Пустое тело функции.
```

<a id="sym-1936037"></a>

## llvm::TargetLoweringObjectFile::getSectionForConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 74 · prototype

```
MCSection * llvm::TargetLoweringObjectFile::getSectionForConstant(SectionKind Kind,const Constant * C) const
```

Комментарий исходника

```
Given a constant with the SectionKind, return a section that it should be
placed in.
```

<a id="sym-1936038"></a>

## llvm::TargetLoweringObjectFile::getKindForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 79 · prototype

```
SectionKind llvm::TargetLoweringObjectFile::getKindForGlobal(const GlobalValue * GV,const TargetMachine & TM)
```

Комментарий исходника

```
Classify the specified global variable into a set of target independent
categories embodied in SectionKind.
```

<a id="sym-1936039"></a>

## llvm::TargetLoweringObjectFile::SectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 85 · prototype

```
MCSection * llvm::TargetLoweringObjectFile::SectionForGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Комментарий исходника

```
This method computes the appropriate section to emit the specified global
variable or function definition. This should not be passed external (or
available externally) globals.
```

<a id="sym-1936040"></a>

## llvm::TargetLoweringObjectFile::SectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 91 · function

```
MCSection * llvm::TargetLoweringObjectFile::SectionForGlobal(const GlobalValue * GV,Mangler & Mang,const TargetMachine & TM) const
```

AST · строки 91–94

```
93 Возвращает SectionForGlobal(GV, getKindForGlobal(GV, TM), Mang, TM)
```

<a id="sym-1936041"></a>

## llvm::TargetLoweringObjectFile::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 96 · prototype

```
void llvm::TargetLoweringObjectFile::getNameWithPrefix(SmallVectorImpl<char> & OutName,const GlobalValue * GV,bool CannotUsePrivateLabel,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936042"></a>

## llvm::TargetLoweringObjectFile::getSectionForJumpTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 101 · prototype

```
MCSection * llvm::TargetLoweringObjectFile::getSectionForJumpTable(const Function & F,Mangler & Mang,const TargetMachine & TM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936043"></a>

## llvm::TargetLoweringObjectFile::shouldPutJumpTableInFunctionSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 104 · prototype

```
bool llvm::TargetLoweringObjectFile::shouldPutJumpTableInFunctionSection(bool UsesLabelDifference,const Function & F) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936044"></a>

## llvm::TargetLoweringObjectFile::getExplicitSectionGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 111 · prototype

```
MCSection * llvm::TargetLoweringObjectFile::getExplicitSectionGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936045"></a>

## llvm::TargetLoweringObjectFile::getSpecialCasedSectionGlobals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 115 · function

```
const MCSection * llvm::TargetLoweringObjectFile::getSpecialCasedSectionGlobals(const GlobalValue * GV,SectionKind Kind,Mangler & Mang) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–119

```
118 Возвращает nullptr
```

<a id="sym-1936046"></a>

## llvm::TargetLoweringObjectFile::getTTypeGlobalReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 124 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFile::getTTypeGlobalReference(const GlobalValue * GV,unsigned Encoding,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936047"></a>

## llvm::TargetLoweringObjectFile::getSymbolWithGlobalValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 130 · prototype

```
MCSymbol * llvm::TargetLoweringObjectFile::getSymbolWithGlobalValueBase(const GlobalValue * GV,StringRef Suffix,Mangler & Mang,const TargetMachine & TM) const
```

Комментарий исходника

```
Return the MCSymbol for a private symbol with global value name as its
base, with the specified suffix.
```

<a id="sym-1936048"></a>

## llvm::TargetLoweringObjectFile::getCFIPersonalitySymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 135 · prototype

```
MCSymbol * llvm::TargetLoweringObjectFile::getCFIPersonalitySymbol(const GlobalValue * GV,Mangler & Mang,const TargetMachine & TM,MachineModuleInfo * MMI) const
```

Комментарий исходника

```
The symbol that gets passed to .cfi_personality.
```

<a id="sym-1936049"></a>

## llvm::TargetLoweringObjectFile::getTTypeReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 141 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFile::getTTypeReference(const MCSymbolRefExpr * Sym,unsigned Encoding,MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936050"></a>

## llvm::TargetLoweringObjectFile::getStaticCtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 144 · function

```
MCSection * llvm::TargetLoweringObjectFile::getStaticCtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

AST · строки 144–147

```
146 Возвращает StaticCtorSection
```

<a id="sym-1936051"></a>

## llvm::TargetLoweringObjectFile::getStaticDtorSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 149 · function

```
MCSection * llvm::TargetLoweringObjectFile::getStaticDtorSection(unsigned Priority,const MCSymbol * KeySym) const
```

AST · строки 149–152

```
151 Возвращает StaticDtorSection
```

<a id="sym-1936052"></a>

## llvm::TargetLoweringObjectFile::getDebugThreadLocalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 156 · prototype

```
const MCExpr * llvm::TargetLoweringObjectFile::getDebugThreadLocalSymbol(const MCSymbol * Sym) const
```

Комментарий исходника

```
\brief Create a symbol reference to describe the given TLS variable when
emitting the address in debug info.
```

<a id="sym-1936053"></a>

## llvm::TargetLoweringObjectFile::getExecutableRelativeSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 159 · function

```
const MCExpr * llvm::TargetLoweringObjectFile::getExecutableRelativeSymbol(const ConstantExpr * CE,Mangler & Mang,const TargetMachine & TM) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–162

```
161 Возвращает nullptr
```

<a id="sym-1936054"></a>

## llvm::TargetLoweringObjectFile::supportIndirectSymViaGOTPCRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 166 · function

```
bool llvm::TargetLoweringObjectFile::supportIndirectSymViaGOTPCRel() const
```

AST · строки 166–168

```
167 Возвращает SupportIndirectSymViaGOTPCRel
```

<a id="sym-1936055"></a>

## llvm::TargetLoweringObjectFile::supportGOTPCRelWithOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 172 · function

```
bool llvm::TargetLoweringObjectFile::supportGOTPCRelWithOffset() const
```

AST · строки 172–174

```
173 Возвращает SupportGOTPCRelWithOffset
```

<a id="sym-1936056"></a>

## llvm::TargetLoweringObjectFile::getIndirectSymViaGOTPCRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 177 · function

```
const MCExpr * llvm::TargetLoweringObjectFile::getIndirectSymViaGOTPCRel(const MCSymbol * Sym,const MCValue & MV,int64_t Offset,MachineModuleInfo * MMI,MCStreamer & Streamer) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 177–183

```
182 Возвращает nullptr
```

<a id="sym-1936057"></a>

## llvm::TargetLoweringObjectFile::emitLinkerFlagsForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 185 · function

```
void llvm::TargetLoweringObjectFile::emitLinkerFlagsForGlobal(raw_ostream & OS,const GlobalValue * GV,const Mangler & Mang) const
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-1936058"></a>

## llvm::TargetLoweringObjectFile::SelectSectionForGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLoweringObjectFile.h, строка 189 · prototype

```
MCSection * llvm::TargetLoweringObjectFile::SelectSectionForGlobal(const GlobalValue * GV,SectionKind Kind,Mangler & Mang,const TargetMachine & TM) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936059"></a>

## llvm::TargetMachine::TargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 69 · prototype

```
llvm::TargetMachine::TargetMachine(const TargetMachine &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936060"></a>

## llvm::TargetMachine::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 70 · prototype

```
void llvm::TargetMachine::operator =(const TargetMachine &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936061"></a>

## llvm::TargetMachine::TargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 72 · prototype

```
llvm::TargetMachine::TargetMachine(const Target & T,StringRef DataLayoutString,const Triple & TargetTriple,StringRef CPU,StringRef FS,const TargetOptions & Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936062"></a>

## llvm::TargetMachine::~TargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 104 · prototype

```
llvm::TargetMachine::~TargetMachine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936063"></a>

## llvm::TargetMachine::getTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 106 · function

```
const Target & llvm::TargetMachine::getTarget() const
```

Границы Ctags · строки 106–106

```
106 Возвращает TheTarget
```

<a id="sym-1936064"></a>

## llvm::TargetMachine::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 108 · function

```
const Triple & llvm::TargetMachine::getTargetTriple() const
```

Границы Ctags · строки 108–108

```
108 Возвращает TargetTriple
```

<a id="sym-1936065"></a>

## llvm::TargetMachine::getTargetCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 109 · function

```
StringRef llvm::TargetMachine::getTargetCPU() const
```

AST · строки 109–109

```
109 Возвращает TargetCPU
```

<a id="sym-1936066"></a>

## llvm::TargetMachine::getTargetFeatureString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 110 · function

```
StringRef llvm::TargetMachine::getTargetFeatureString() const
```

AST · строки 110–110

```
110 Возвращает TargetFS
```

<a id="sym-1936067"></a>

## llvm::TargetMachine::getSubtargetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 114 · function

```
const TargetSubtargetInfo * llvm::TargetMachine::getSubtargetImpl(const Function &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–116

```
115 Возвращает nullptr
```

<a id="sym-1936068"></a>

## llvm::TargetMachine::getObjFileLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 117 · function

```
TargetLoweringObjectFile * llvm::TargetMachine::getObjFileLowering() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–119

```
118 Возвращает nullptr
```

<a id="sym-1936069"></a>

## llvm::TargetMachine::getSubtarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 124 · function

```
const STC & llvm::TargetMachine::getSubtarget(const Function & F) const
```

Границы Ctags · строки 124–126

```
125 Возвращает *static_cast<const STC*>(getSubtargetImpl(F))
```

<a id="sym-1936070"></a>

## llvm::TargetMachine::getDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 132 · function

```
const DataLayout * llvm::TargetMachine::getDataLayout() const
```

Применяет унарный оператор & к DL и возвращает результат.

AST · строки 132–132

```
132 Возвращает &DL
```

<a id="sym-1936071"></a>

## llvm::TargetMachine::createDataLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 135 · function

```
const DataLayout llvm::TargetMachine::createDataLayout() const
```

AST · строки 135–135

```
135 Возвращает DL
```

<a id="sym-1936072"></a>

## llvm::TargetMachine::resetTargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 140 · prototype

```
void llvm::TargetMachine::resetTargetOptions(const Function & F) const
```

Комментарий исходника

```
\brief Reset the target options based on the function's attributes.
FIXME: Remove TargetOptions that affect per-function code generation
from TargetMachine.
```

<a id="sym-1936073"></a>

## llvm::TargetMachine::getMCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 143 · function

```
const MCAsmInfo * llvm::TargetMachine::getMCAsmInfo() const
```

AST · строки 143–143

```
143 Возвращает AsmInfo
```

<a id="sym-1936074"></a>

## llvm::TargetMachine::getMCRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 145 · function

```
const MCRegisterInfo * llvm::TargetMachine::getMCRegisterInfo() const
```

AST · строки 145–145

```
145 Возвращает MRI
```

<a id="sym-1936075"></a>

## llvm::TargetMachine::getMCInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 146 · function

```
const MCInstrInfo * llvm::TargetMachine::getMCInstrInfo() const
```

AST · строки 146–146

```
146 Возвращает MII
```

<a id="sym-1936076"></a>

## llvm::TargetMachine::getMCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 147 · function

```
const MCSubtargetInfo * llvm::TargetMachine::getMCSubtargetInfo() const
```

AST · строки 147–147

```
147 Возвращает STI
```

<a id="sym-1936077"></a>

## llvm::TargetMachine::getIntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 150 · function

```
const TargetIntrinsicInfo * llvm::TargetMachine::getIntrinsicInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 150–152

```
151 Возвращает nullptr
```

<a id="sym-1936078"></a>

## llvm::TargetMachine::requiresStructuredCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 154 · function

```
bool llvm::TargetMachine::requiresStructuredCFG() const
```

AST · строки 154–154

```
154 Возвращает RequireStructuredCFG
```

<a id="sym-1936079"></a>

## llvm::TargetMachine::setRequiresStructuredCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 155 · function

```
void llvm::TargetMachine::setRequiresStructuredCFG(bool Value)
```

Выполняет присваивание RequireStructuredCFG из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в RequireStructuredCFG значение Value
```

<a id="sym-1936080"></a>

## llvm::TargetMachine::getRelocationModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 159 · prototype

```
Reloc::Model llvm::TargetMachine::getRelocationModel() const
```

Комментарий исходника

```
Returns the code generation relocation model. The choices are static, PIC,
and dynamic-no-pic, and target default.
```

<a id="sym-1936081"></a>

## llvm::TargetMachine::getCodeModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 163 · prototype

```
CodeModel::Model llvm::TargetMachine::getCodeModel() const
```

Комментарий исходника

```
Returns the code model. The choices are small, kernel, medium, large, and
target default.
```

<a id="sym-1936082"></a>

## llvm::TargetMachine::getTLSModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 166 · prototype

```
TLSModel::Model llvm::TargetMachine::getTLSModel(const GlobalValue * GV) const
```

Комментарий исходника

```
Returns the TLS model which should be used for the given global variable.
```

<a id="sym-1936083"></a>

## llvm::TargetMachine::getOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 169 · prototype

```
CodeGenOpt::Level llvm::TargetMachine::getOptLevel() const
```

Комментарий исходника

```
Returns the optimization level: None, Less, Default, or Aggressive.
```

<a id="sym-1936084"></a>

## llvm::TargetMachine::setOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 172 · prototype

```
void llvm::TargetMachine::setOptLevel(CodeGenOpt::Level Level) const
```

Комментарий исходника

```
\brief Overrides the optimization level.
```

<a id="sym-1936085"></a>

## llvm::TargetMachine::setFastISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 174 · function

```
void llvm::TargetMachine::setFastISel(bool Enable)
```

Выполняет присваивание Options.EnableFastISel из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в Options.EnableFastISel значение Enable
```

<a id="sym-1936086"></a>

## llvm::TargetMachine::shouldPrintMachineCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 176 · function

```
bool llvm::TargetMachine::shouldPrintMachineCode() const
```

AST · строки 176–176

```
176 Возвращает Options.PrintMachineCode
```

<a id="sym-1936087"></a>

## llvm::TargetMachine::getAsmVerbosityDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 180 · function

```
bool llvm::TargetMachine::getAsmVerbosityDefault() const
```

AST · строки 180–182

```
181 Возвращает Options.MCOptions.AsmVerbose
```

<a id="sym-1936088"></a>

## llvm::TargetMachine::getUniqueSectionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 184 · function

```
bool llvm::TargetMachine::getUniqueSectionNames() const
```

AST · строки 184–184

```
184 Возвращает Options.UniqueSectionNames
```

<a id="sym-1936089"></a>

## llvm::TargetMachine::getDataSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 188 · function

```
bool llvm::TargetMachine::getDataSections() const
```

AST · строки 188–190

```
189 Возвращает Options.DataSections
```

<a id="sym-1936090"></a>

## llvm::TargetMachine::getFunctionSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 194 · function

```
bool llvm::TargetMachine::getFunctionSections() const
```

AST · строки 194–196

```
195 Возвращает Options.FunctionSections
```

<a id="sym-1936091"></a>

## llvm::TargetMachine::getTargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 203 · prototype

```
TargetIRAnalysis llvm::TargetMachine::getTargetIRAnalysis()
```

Комментарий исходника

```
\brief Get a \c TargetIRAnalysis appropriate for the target.

This is used to construct the new pass manager's target IR analysis pass,
set up appropriately for this target machine. Even the old pass manager
uses this to answer queries about the IR.
```

<a id="sym-1936092"></a>

## llvm::TargetMachine::addPassesToEmitFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 218 · function

```
bool llvm::TargetMachine::addPassesToEmitFile(PassManagerBase &,raw_pwrite_stream &,CodeGenFileType,bool=true,AnalysisID=nullptr,AnalysisID=nullptr,AnalysisID=nullptr,MachineFunctionInitializer * =nullptr)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–224

```
223 Возвращает true
```

<a id="sym-1936093"></a>

## llvm::TargetMachine::addPassesToEmitMC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 231 · function

```
bool llvm::TargetMachine::addPassesToEmitMC(PassManagerBase &,MCContext * &,raw_pwrite_stream &,bool=true)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–235

```
234 Возвращает true
```

<a id="sym-1936094"></a>

## llvm::TargetMachine::getNameWithPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 237 · prototype

```
void llvm::TargetMachine::getNameWithPrefix(SmallVectorImpl<char> & Name,const GlobalValue * GV,Mangler & Mang,bool MayAlwaysUsePrivate=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936095"></a>

## llvm::TargetMachine::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 239 · prototype

```
MCSymbol * llvm::TargetMachine::getSymbol(const GlobalValue * GV,Mangler & Mang) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936096"></a>

## llvm::LLVMTargetMachine::LLVMTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 247 · prototype

```
llvm::LLVMTargetMachine::LLVMTargetMachine(const Target & T,StringRef DataLayoutString,const Triple & TargetTriple,StringRef CPU,StringRef FS,TargetOptions Options,Reloc::Model RM,CodeModel::Model CM,CodeGenOpt::Level OL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936097"></a>

## llvm::LLVMTargetMachine::initAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 252 · prototype

```
void llvm::LLVMTargetMachine::initAsmInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936098"></a>

## llvm::LLVMTargetMachine::getTargetIRAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 258 · prototype

```
TargetIRAnalysis llvm::LLVMTargetMachine::getTargetIRAnalysis()
```

Комментарий исходника

```
\brief Get a TargetIRAnalysis implementation for the target.

This analysis will produce a TTI result which uses the common code
generator to answer queries about the IR.
```

<a id="sym-1936099"></a>

## llvm::LLVMTargetMachine::createPassConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 262 · prototype

```
TargetPassConfig * llvm::LLVMTargetMachine::createPassConfig(PassManagerBase & PM)
```

Комментарий исходника

```
Create a pass configuration object to be used by addPassToEmitX methods
for generating a pipeline of CodeGen passes.
```

<a id="sym-1936100"></a>

## llvm::LLVMTargetMachine::addPassesToEmitFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 266 · prototype

```
bool llvm::LLVMTargetMachine::addPassesToEmitFile(PassManagerBase & PM,raw_pwrite_stream & Out,CodeGenFileType FileType,bool DisableVerify=true,AnalysisID StartBefore=nullptr,AnalysisID StartAfter=nullptr,AnalysisID StopAfter=nullptr,MachineFunctionInitializer * MFInitializer=nullptr)
```

Комментарий исходника

```
Add passes to the specified pass manager to get the specified file
emitted.  Typically this will involve several steps of code generation.
```

<a id="sym-1936101"></a>

## llvm::LLVMTargetMachine::addPassesToEmitMC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetMachine.h, строка 276 · prototype

```
bool llvm::LLVMTargetMachine::addPassesToEmitMC(PassManagerBase & PM,MCContext * & Ctx,raw_pwrite_stream & OS,bool DisableVerify=true)
```

Комментарий исходника

```
Add passes to the specified pass manager to get machine code emitted with
the MCJIT. This method returns true if machine code is not supported. It
fills the MCContext Ctx pointer which can be used to build custom
MCStreamer.
```

<a id="sym-1936102"></a>

## llvm::TargetOptions::TargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 63 · function

```
llvm::TargetOptions::TargetOptions()
```

AST · строки 63–78

```
64 Инициализирует — : PrintMachineCode(false), LessPreciseFPMADOption(false), UnsafeFPMath(false), NoInfsFPMath(false), NoNaNsFPMath(false), HonorSignDependentRoundingFPMathOption(false), NoZerosInBSS(false), GuaranteedTailCallOpt(false), StackAlignmentOverride(0), EnableFastISel(false), PositionIndependentExecutable(false), UseInitArray(false), DisableIntegratedAS(false), CompressDebugSections(false), FunctionSections(false), DataSections(false), UniqueSectionNames(true), TrapUnreachable(false), FloatABIType(FloatABI::Default), AllowFPOpFusion(FPOpFusion::Standard), Reciprocals(TargetRecip()), JTType(JumpTable::Single), ThreadModel(ThreadModel::POSIX)
78 Пустое тело функции.
```

<a id="sym-1936103"></a>

## llvm::TargetOptions::DisableFramePointerElim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 87 · prototype

```
bool llvm::TargetOptions::DisableFramePointerElim(const MachineFunction & MF) const
```

Комментарий исходника

```
DisableFramePointerElim - This returns true if frame pointer elimination
optimization should be disabled for the given machine function.
```

<a id="sym-1936104"></a>

## llvm::TargetOptions::LessPreciseFPMAD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 95 · prototype

```
bool llvm::TargetOptions::LessPreciseFPMAD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936105"></a>

## llvm::TargetOptions::HonorSignDependentRoundingFPMath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 125 · prototype

```
bool llvm::TargetOptions::HonorSignDependentRoundingFPMath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936106"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 219 · function

```
bool llvm::operator ==(const TargetOptions & LHS,const TargetOptions & RHS)
```

AST · строки 219–241

```
221 Операция — #define ARE_EQUAL(X) LHS.X == RHS.X
222 Возвращает ARE_EQUAL(UnsafeFPMath) && ARE_EQUAL(NoInfsFPMath) && ARE_EQUAL(NoNaNsFPMath) && ARE_EQUAL(HonorSignDependentRoundingFPMathOption) && ARE_EQUAL(NoZerosInBSS) && ARE_EQUAL(GuaranteedTailCallOpt) && ARE_EQUAL(StackAlignmentOverride) && ARE_EQUAL(EnableFastISel) && ARE_EQUAL(PositionIndependentExecutable) && ARE_EQUAL(UseInitArray) && ARE_EQUAL(TrapUnreachable) && ARE_EQUAL(FloatABIType) && ARE_EQUAL(AllowFPOpFusion) && ARE_EQUAL(Reciprocals) && ARE_EQUAL(JTType) && ARE_EQUAL(ThreadModel) && ARE_EQUAL(MCOptions)
240 Операция — #undef ARE_EQUAL
```

<a id="sym-1936107"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetOptions.h, строка 243 · function

```
bool llvm::operator !=(const TargetOptions & LHS,const TargetOptions & RHS)
```

AST · строки 243–246

```
245 Возвращает !(LHS == RHS)
```

<a id="sym-1936108"></a>

## llvm::TargetRecip::TargetRecip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 29 · prototype

```
llvm::TargetRecip::TargetRecip()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936109"></a>

## llvm::TargetRecip::TargetRecip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 33 · prototype

```
llvm::TargetRecip::TargetRecip(const std::vector<std::string> & Args)
```

Комментарий исходника

```
Initialize all or part of the operations from command-line options or
a front end.
```

<a id="sym-1936110"></a>

## llvm::TargetRecip::setDefaults

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 38 · prototype

```
void llvm::TargetRecip::setDefaults(const StringRef & Key,bool Enable,unsigned RefSteps)
```

Комментарий исходника

```
Set whether a particular reciprocal operation is enabled and how many
refinement steps are needed when using it. Use "all" to set enablement
and refinement steps for all operations.
```

<a id="sym-1936111"></a>

## llvm::TargetRecip::isEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 43 · prototype

```
bool llvm::TargetRecip::isEnabled(const StringRef & Key) const
```

Комментарий исходника

```
Return true if the reciprocal operation has been enabled by default or
from the command-line. Return false if the operation has been disabled
by default or from the command-line.
```

<a id="sym-1936112"></a>

## llvm::TargetRecip::getRefinementSteps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 47 · prototype

```
unsigned llvm::TargetRecip::getRefinementSteps(const StringRef & Key) const
```

Комментарий исходника

```
Return the number of iterations necessary to refine the
the result of a machine instruction for the given reciprocal operation.
```

<a id="sym-1936113"></a>

## llvm::TargetRecip::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 49 · prototype

```
bool llvm::TargetRecip::operator ==(const TargetRecip & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936114"></a>

## llvm::TargetRecip::RecipParams::RecipParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 60 · function

```
llvm::TargetRecip::RecipParams::RecipParams()
```

AST · строки 60–60

```
60 Инициализирует — : Enabled(Uninitialized), RefinementSteps(Uninitialized)
60 Пустое тело функции.
```

<a id="sym-1936115"></a>

## llvm::TargetRecip::parseGlobalParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 67 · prototype

```
bool llvm::TargetRecip::parseGlobalParams(const std::string & Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936116"></a>

## llvm::TargetRecip::parseIndividualParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRecip.h, строка 68 · prototype

```
void llvm::TargetRecip::parseIndividualParams(const std::vector<std::string> & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936117"></a>

## llvm::TargetRegisterClass::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 59 · function

```
unsigned llvm::TargetRegisterClass::getID() const
```

Возвращает результат MC->getID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает MC->getID()
```

<a id="sym-1936118"></a>

## llvm::TargetRegisterClass::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 63 · function

```
iterator llvm::TargetRegisterClass::begin() const
```

Возвращает результат MC->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает MC->begin()
```

<a id="sym-1936119"></a>

## llvm::TargetRegisterClass::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 64 · function

```
iterator llvm::TargetRegisterClass::end() const
```

Возвращает результат MC->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает MC->end()
```

<a id="sym-1936120"></a>

## llvm::TargetRegisterClass::getNumRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 68 · function

```
unsigned llvm::TargetRegisterClass::getNumRegs() const
```

Возвращает результат MC->getNumRegs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает MC->getNumRegs()
```

<a id="sym-1936121"></a>

## llvm::TargetRegisterClass::getRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 72 · function

```
unsigned llvm::TargetRegisterClass::getRegister(unsigned i) const
```

Возвращает результат MC->getRegister с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает MC->getRegister(i)
```

<a id="sym-1936122"></a>

## llvm::TargetRegisterClass::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 78 · function

```
bool llvm::TargetRegisterClass::contains(unsigned Reg) const
```

Возвращает результат MC->contains с аргументами Reg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает MC->contains(Reg)
```

<a id="sym-1936123"></a>

## llvm::TargetRegisterClass::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 83 · function

```
bool llvm::TargetRegisterClass::contains(unsigned Reg1,unsigned Reg2) const
```

Возвращает результат MC->contains с аргументами Reg1, Reg2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает MC->contains(Reg1, Reg2)
```

<a id="sym-1936124"></a>

## llvm::TargetRegisterClass::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 89 · function

```
unsigned llvm::TargetRegisterClass::getSize() const
```

Возвращает результат MC->getSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает MC->getSize()
```

<a id="sym-1936125"></a>

## llvm::TargetRegisterClass::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 93 · function

```
unsigned llvm::TargetRegisterClass::getAlignment() const
```

Возвращает результат MC->getAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает MC->getAlignment()
```

<a id="sym-1936126"></a>

## llvm::TargetRegisterClass::getCopyCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 98 · function

```
int llvm::TargetRegisterClass::getCopyCost() const
```

Возвращает результат MC->getCopyCost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает MC->getCopyCost()
```

<a id="sym-1936127"></a>

## llvm::TargetRegisterClass::isAllocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 102 · function

```
bool llvm::TargetRegisterClass::isAllocatable() const
```

Возвращает результат MC->isAllocatable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает MC->isAllocatable()
```

<a id="sym-1936128"></a>

## llvm::TargetRegisterClass::hasType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 106 · function

```
bool llvm::TargetRegisterClass::hasType(MVT vt) const
```

AST · строки 106–111

```
107 Цикл — for(int i = 0; VTs[i] != MVT::Other; ++i)
108   Если (MVT(VTs[i]) == vt)
109     Возвращает true
110 Возвращает false
```

<a id="sym-1936129"></a>

## llvm::TargetRegisterClass::vt_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 115 · function

```
vt_iterator llvm::TargetRegisterClass::vt_begin() const
```

AST · строки 115–117

```
116 Возвращает VTs
```

<a id="sym-1936130"></a>

## llvm::TargetRegisterClass::vt_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 119 · function

```
vt_iterator llvm::TargetRegisterClass::vt_end() const
```

AST · строки 119–123

```
120 Объявляет — vt_iterator I = VTs;
121 Цикл с условием — while (*I != MVT::Other)
121   Операция — ++I
122 Возвращает I
```

<a id="sym-1936131"></a>

## llvm::TargetRegisterClass::hasSubClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 127 · function

```
bool llvm::TargetRegisterClass::hasSubClass(const TargetRegisterClass * RC) const
```

AST · строки 127–129

```
128 Возвращает RC != this && hasSubClassEq(RC)
```

<a id="sym-1936132"></a>

## llvm::TargetRegisterClass::hasSubClassEq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 133 · function

```
bool llvm::TargetRegisterClass::hasSubClassEq(const TargetRegisterClass * RC) const
```

AST · строки 133–136

```
134 Объявляет — unsigned ID = RC->getID();
135 Возвращает (SubClassMask[ID / 32] >> (ID % 32)) & 1
```

<a id="sym-1936133"></a>

## llvm::TargetRegisterClass::hasSuperClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 140 · function

```
bool llvm::TargetRegisterClass::hasSuperClass(const TargetRegisterClass * RC) const
```

Возвращает результат RC->hasSubClass с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает RC->hasSubClass(this)
```

<a id="sym-1936134"></a>

## llvm::TargetRegisterClass::hasSuperClassEq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 146 · function

```
bool llvm::TargetRegisterClass::hasSuperClassEq(const TargetRegisterClass * RC) const
```

Возвращает результат RC->hasSubClassEq с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает RC->hasSubClassEq(this)
```

<a id="sym-1936135"></a>

## llvm::TargetRegisterClass::getSubClassMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 153 · function

```
const uint32_t * llvm::TargetRegisterClass::getSubClassMask() const
```

AST · строки 153–155

```
154 Возвращает SubClassMask
```

<a id="sym-1936136"></a>

## llvm::TargetRegisterClass::getSuperRegIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 165 · function

```
const uint16_t * llvm::TargetRegisterClass::getSuperRegIndices() const
```

AST · строки 165–167

```
166 Возвращает SuperRegIndices
```

<a id="sym-1936137"></a>

## llvm::TargetRegisterClass::getSuperClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 172 · function

```
sc_iterator llvm::TargetRegisterClass::getSuperClasses() const
```

AST · строки 172–174

```
173 Возвращает SuperClasses
```

<a id="sym-1936138"></a>

## llvm::TargetRegisterClass::isASubClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 178 · function

```
bool llvm::TargetRegisterClass::isASubClass() const
```

AST · строки 178–180

```
179 Возвращает SuperClasses[0] != nullptr
```

<a id="sym-1936139"></a>

## llvm::TargetRegisterClass::getRawAllocationOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 196 · function

```
ArrayRef<MCPhysReg> llvm::TargetRegisterClass::getRawAllocationOrder(const MachineFunction & MF) const
```

AST · строки 196–198

```
197 Возвращает OrderFunc ? OrderFunc(MF) : makeArrayRef(begin(), getNumRegs())
```

<a id="sym-1936140"></a>

## llvm::TargetRegisterClass::getLaneMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 203 · function

```
unsigned llvm::TargetRegisterClass::getLaneMask() const
```

AST · строки 203–205

```
204 Возвращает LaneMask
```

<a id="sym-1936141"></a>

## llvm::TargetRegisterInfo::TargetRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 241 · prototype

```
llvm::TargetRegisterInfo::TargetRegisterInfo(const TargetRegisterInfoDesc * ID,regclass_iterator RegClassBegin,regclass_iterator RegClassEnd,const char * const * SRINames,const unsigned * SRILaneMasks,unsigned CoveringLanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936142"></a>

## llvm::TargetRegisterInfo::~TargetRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 247 · prototype

```
llvm::TargetRegisterInfo::~TargetRegisterInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936143"></a>

## llvm::TargetRegisterInfo::isStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 269 · function

```
bool llvm::TargetRegisterInfo::isStackSlot(unsigned Reg)
```

AST · строки 269–271

```
270 Возвращает int(Reg) >= (1 << 30)
```

<a id="sym-1936144"></a>

## llvm::TargetRegisterInfo::stackSlot2Index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 275 · function

```
int llvm::TargetRegisterInfo::stackSlot2Index(unsigned Reg)
```

AST · строки 275–278

```
276 Вызывает assert(isStackSlot(Reg) && "Not a stack slot")
277 Возвращает int(Reg - (1u << 30))
```

<a id="sym-1936145"></a>

## llvm::TargetRegisterInfo::index2StackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 282 · function

```
unsigned llvm::TargetRegisterInfo::index2StackSlot(int FI)
```

AST · строки 282–285

```
283 Вызывает assert(FI >= 0 && "Cannot hold a negative frame index.")
284 Возвращает FI + (1u << 30)
```

<a id="sym-1936146"></a>

## llvm::TargetRegisterInfo::isPhysicalRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 289 · function

```
bool llvm::TargetRegisterInfo::isPhysicalRegister(unsigned Reg)
```

AST · строки 289–292

```
290 Вызывает assert(!isStackSlot(Reg) && "Not a register! Check isStackSlot() first.")
291 Возвращает int(Reg) > 0
```

<a id="sym-1936147"></a>

## llvm::TargetRegisterInfo::isVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 296 · function

```
bool llvm::TargetRegisterInfo::isVirtualRegister(unsigned Reg)
```

AST · строки 296–299

```
297 Вызывает assert(!isStackSlot(Reg) && "Not a register! Check isStackSlot() first.")
298 Возвращает int(Reg) < 0
```

<a id="sym-1936148"></a>

## llvm::TargetRegisterInfo::virtReg2Index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 303 · function

```
unsigned llvm::TargetRegisterInfo::virtReg2Index(unsigned Reg)
```

AST · строки 303–306

```
304 Вызывает assert(isVirtualRegister(Reg) && "Not a virtual register")
305 Возвращает Reg & ~(1u << 31)
```

<a id="sym-1936149"></a>

## llvm::TargetRegisterInfo::index2VirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 310 · function

```
unsigned llvm::TargetRegisterInfo::index2VirtReg(unsigned Index)
```

AST · строки 310–312

```
311 Возвращает Index | (1u << 31)
```

<a id="sym-1936150"></a>

## llvm::TargetRegisterInfo::getMinimalPhysRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 318 · prototype

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getMinimalPhysRegClass(unsigned Reg,MVT VT=MVT::Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936151"></a>

## llvm::TargetRegisterInfo::getAllocatableClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 323 · prototype

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getAllocatableClass(const TargetRegisterClass * RC) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936152"></a>

## llvm::TargetRegisterInfo::getAllocatableSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 328 · prototype

```
BitVector llvm::TargetRegisterInfo::getAllocatableSet(const MachineFunction & MF,const TargetRegisterClass * RC=nullptr) const
```

Комментарий исходника

```
getAllocatableSet - Returns a bitset indexed by register number
indicating if a register is allocatable or not. If a register class is
specified, returns the subset for the class.
```

<a id="sym-1936153"></a>

## llvm::TargetRegisterInfo::getCostPerUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 333 · function

```
unsigned llvm::TargetRegisterInfo::getCostPerUse(unsigned RegNo) const
```

AST · строки 333–335

```
334 Возвращает InfoDesc[RegNo].CostPerUse
```

<a id="sym-1936154"></a>

## llvm::TargetRegisterInfo::isInAllocatableClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 339 · function

```
bool llvm::TargetRegisterInfo::isInAllocatableClass(unsigned RegNo) const
```

AST · строки 339–341

```
340 Возвращает InfoDesc[RegNo].inAllocatableClass
```

<a id="sym-1936155"></a>

## llvm::TargetRegisterInfo::getSubRegIndexName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 345 · function

```
const char * llvm::TargetRegisterInfo::getSubRegIndexName(unsigned SubIdx) const
```

AST · строки 345–349

```
346 Вызывает assert(SubIdx && SubIdx < getNumSubRegIndices() && "This is not a subregister index")
348 Возвращает SubRegIndexNames[SubIdx-1]
```

<a id="sym-1936156"></a>

## llvm::TargetRegisterInfo::getSubRegIndexLaneMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 371 · function

```
unsigned llvm::TargetRegisterInfo::getSubRegIndexLaneMask(unsigned SubIdx) const
```

AST · строки 371–374

```
372 Вызывает assert(SubIdx < getNumSubRegIndices() && "This is not a subregister index")
373 Возвращает SubRegIndexLaneMasks[SubIdx]
```

<a id="sym-1936157"></a>

## llvm::TargetRegisterInfo::isImpreciseLaneMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 385 · function

```
bool llvm::TargetRegisterInfo::isImpreciseLaneMask(unsigned LaneMask)
```

AST · строки 385–387

```
386 Возвращает LaneMask & 0x80000000u
```

<a id="sym-1936158"></a>

## llvm::TargetRegisterInfo::getCoveringLanes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 412 · function

```
unsigned llvm::TargetRegisterInfo::getCoveringLanes() const
```

AST · строки 412–412

```
412 Возвращает CoveringLanes
```

<a id="sym-1936159"></a>

## llvm::TargetRegisterInfo::regsOverlap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 416 · function

```
bool llvm::TargetRegisterInfo::regsOverlap(unsigned regA,unsigned regB) const
```

AST · строки 416–430

```
417 Если (regA == regB)
417   Возвращает true
418 Если (isVirtualRegister(regA) || isVirtualRegister(regB))
419   Возвращает false
422 Объявляет — MCRegUnitIterator RUA(regA, this);
423 Объявляет — MCRegUnitIterator RUB(regB, this);
424 Тело цикла — do
425   Если (*RUA == *RUB)
425     Возвращает true
426   Если (*RUA < *RUB)
426     Операция — ++RUA
427   Иначе
427     Операция — ++RUB
424 Условие продолжения — (RUA.isValid() && RUB.isValid())
429 Возвращает false
```

<a id="sym-1936160"></a>

## llvm::TargetRegisterInfo::hasRegUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 433 · function

```
bool llvm::TargetRegisterInfo::hasRegUnit(unsigned Reg,unsigned RegUnit) const
```

AST · строки 433–438

```
434 Цикл — for (MCRegUnitIterator Units(Reg, this); Units.isValid(); ++Units)
435   Если (*Units == RegUnit)
436     Возвращает true
437 Возвращает false
```

<a id="sym-1936161"></a>

## llvm::TargetRegisterInfo::getCalleeSavedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 446 · prototype

```
const MCPhysReg * llvm::TargetRegisterInfo::getCalleeSavedRegs(const MachineFunction * MF) const
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936162"></a>

## llvm::TargetRegisterInfo::getCallPreservedMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 466 · function

```
const uint32_t * llvm::TargetRegisterInfo::getCallPreservedMask(const MachineFunction & MF,CallingConv::ID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 466–470

```
469 Возвращает nullptr
```

<a id="sym-1936163"></a>

## llvm::TargetRegisterInfo::getRegMasks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 473 · prototype

```
ArrayRef<const uint32_t * > llvm::TargetRegisterInfo::getRegMasks() const
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936164"></a>

## llvm::TargetRegisterInfo::getRegMaskNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 474 · prototype

```
ArrayRef<const char * > llvm::TargetRegisterInfo::getRegMaskNames() const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936165"></a>

## llvm::TargetRegisterInfo::getReservedRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 480 · prototype

```
BitVector llvm::TargetRegisterInfo::getReservedRegs(const MachineFunction & MF) const
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936166"></a>

## llvm::TargetRegisterInfo::adjustStackMapLiveOutMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 485 · function

```
void llvm::TargetRegisterInfo::adjustStackMapLiveOutMask(uint32_t * Mask) const
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-1936167"></a>

## llvm::TargetRegisterInfo::getMatchingSuperReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 489 · function

```
unsigned llvm::TargetRegisterInfo::getMatchingSuperReg(unsigned Reg,unsigned SubIdx,const TargetRegisterClass * RC) const
```

Возвращает результат MCRegisterInfo::getMatchingSuperReg с аргументами Reg, SubIdx, RC->MC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает MCRegisterInfo::getMatchingSuperReg(Reg, SubIdx, RC->MC)
```

<a id="sym-1936168"></a>

## llvm::TargetRegisterInfo::getMatchingSuperRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 500 · prototype

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getMatchingSuperRegClass(const TargetRegisterClass * A,const TargetRegisterClass * B,unsigned Idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936169"></a>

## llvm::TargetRegisterInfo::getSubClassWithSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 516 · function

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getSubClassWithSubReg(const TargetRegisterClass * RC,unsigned Idx) const
```

AST · строки 516–519

```
517 Вызывает assert(Idx == 0 && "Target has no sub-registers")
518 Возвращает RC
```

<a id="sym-1936170"></a>

## llvm::TargetRegisterInfo::composeSubRegIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 535 · function

```
unsigned llvm::TargetRegisterInfo::composeSubRegIndices(unsigned a,unsigned b) const
```

AST · строки 535–539

```
536 Если (!a)
536   Возвращает b
537 Если (!b)
537   Возвращает a
538 Возвращает composeSubRegIndicesImpl(a, b)
```

<a id="sym-1936171"></a>

## llvm::TargetRegisterInfo::composeSubRegIndexLaneMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 544 · function

```
unsigned llvm::TargetRegisterInfo::composeSubRegIndexLaneMask(unsigned IdxA,unsigned LaneMask) const
```

AST · строки 544–548

```
545 Если (!IdxA)
546   Возвращает LaneMask
547 Возвращает composeSubRegIndexLaneMaskImpl(IdxA, LaneMask)
```

<a id="sym-1936172"></a>

## llvm::TargetRegisterInfo::dumpReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 551 · prototype

```
void llvm::TargetRegisterInfo::dumpReg(unsigned Reg,unsigned SubRegIndex=0,const TargetRegisterInfo * TRI=nullptr)
```

Комментарий исходника

```
Debugging helper: dump register in human readable form to dbgs() stream.
```

<a id="sym-1936173"></a>

## llvm::TargetRegisterInfo::composeSubRegIndicesImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 556 · function

```
unsigned llvm::TargetRegisterInfo::composeSubRegIndicesImpl(unsigned,unsigned) const
```

Передаёт управление llvm_unreachable с аргументами "Target has no sub-registers". Сам вызов записан как отдельная инструкция.

AST · строки 556–558

```
557 Вызывает llvm_unreachable("Target has no sub-registers")
```

<a id="sym-1936174"></a>

## llvm::TargetRegisterInfo::composeSubRegIndexLaneMaskImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 562 · function

```
unsigned llvm::TargetRegisterInfo::composeSubRegIndexLaneMaskImpl(unsigned,unsigned) const
```

Передаёт управление llvm_unreachable с аргументами "Target has no sub-registers". Сам вызов записан как отдельная инструкция.

AST · строки 562–564

```
563 Вызывает llvm_unreachable("Target has no sub-registers")
```

<a id="sym-1936175"></a>

## llvm::TargetRegisterInfo::getCommonSuperRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 591 · prototype

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getCommonSuperRegClass(const TargetRegisterClass * RCA,unsigned SubA,const TargetRegisterClass * RCB,unsigned SubB,unsigned & PreA,unsigned & PreB) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936176"></a>

## llvm::TargetRegisterInfo::regclass_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 601 · function

```
regclass_iterator llvm::TargetRegisterInfo::regclass_begin() const
```

AST · строки 601–601

```
601 Возвращает RegClassBegin
```

<a id="sym-1936177"></a>

## llvm::TargetRegisterInfo::regclass_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 602 · function

```
regclass_iterator llvm::TargetRegisterInfo::regclass_end() const
```

AST · строки 602–602

```
602 Возвращает RegClassEnd
```

<a id="sym-1936178"></a>

## llvm::TargetRegisterInfo::getNumRegClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 604 · function

```
unsigned llvm::TargetRegisterInfo::getNumRegClasses() const
```

AST · строки 604–606

```
605 Возвращает (unsigned)(regclass_end()-regclass_begin())
```

<a id="sym-1936179"></a>

## llvm::TargetRegisterInfo::getRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 610 · function

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getRegClass(unsigned i) const
```

AST · строки 610–613

```
611 Вызывает assert(i < getNumRegClasses() && "Register Class ID out of range")
612 Возвращает RegClassBegin[i]
```

<a id="sym-1936180"></a>

## llvm::TargetRegisterInfo::getRegClassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 616 · function

```
const char * llvm::TargetRegisterInfo::getRegClassName(const TargetRegisterClass * Class) const
```

Возвращает результат MCRegisterInfo::getRegClassName с аргументами Class->MC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–618

```
617 Возвращает MCRegisterInfo::getRegClassName(Class->MC)
```

<a id="sym-1936181"></a>

## llvm::TargetRegisterInfo::getCommonSubClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 623 · prototype

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getCommonSubClass(const TargetRegisterClass * A,const TargetRegisterClass * B) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936182"></a>

## llvm::TargetRegisterInfo::getPointerRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 630 · function

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getPointerRegClass(const MachineFunction & MF,unsigned Kind=0) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement getPointerRegClass!". Сам вызов записан как отдельная инструкция.

AST · строки 630–632

```
631 Вызывает llvm_unreachable("Target didn't implement getPointerRegClass!")
```

<a id="sym-1936183"></a>

## llvm::TargetRegisterInfo::getCrossCopyRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 640 · function

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getCrossCopyRegClass(const TargetRegisterClass * RC) const
```

AST · строки 640–642

```
641 Возвращает RC
```

<a id="sym-1936184"></a>

## llvm::TargetRegisterInfo::getLargestLegalSuperClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 649 · function

```
const TargetRegisterClass * llvm::TargetRegisterInfo::getLargestLegalSuperClass(const TargetRegisterClass * RC,const MachineFunction &) const
```

AST · строки 649–654

```
653 Возвращает RC
```

<a id="sym-1936185"></a>

## llvm::TargetRegisterInfo::getRegPressureLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 662 · function

```
unsigned llvm::TargetRegisterInfo::getRegPressureLimit(const TargetRegisterClass * RC,MachineFunction & MF) const
```

AST · строки 662–665

```
664 Возвращает 0
```

<a id="sym-1936186"></a>

## llvm::TargetRegisterInfo::getRegClassWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 668 · prototype

```
const RegClassWeight & llvm::TargetRegisterInfo::getRegClassWeight(const TargetRegisterClass * RC) const
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936187"></a>

## llvm::TargetRegisterInfo::getRegUnitWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 672 · prototype

```
unsigned llvm::TargetRegisterInfo::getRegUnitWeight(unsigned RegUnit) const
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936188"></a>

## llvm::TargetRegisterInfo::getNumRegPressureSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 675 · prototype

```
unsigned llvm::TargetRegisterInfo::getNumRegPressureSets() const
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936189"></a>

## llvm::TargetRegisterInfo::getRegPressureSetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 678 · prototype

```
const char * llvm::TargetRegisterInfo::getRegPressureSetName(unsigned Idx) const
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936190"></a>

## llvm::TargetRegisterInfo::getRegPressureSetLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 682 · prototype

```
unsigned llvm::TargetRegisterInfo::getRegPressureSetLimit(const MachineFunction & MF,unsigned Idx) const
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936191"></a>

## llvm::TargetRegisterInfo::getRegClassPressureSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 687 · prototype

```
const int * llvm::TargetRegisterInfo::getRegClassPressureSets(const TargetRegisterClass * RC) const
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936192"></a>

## llvm::TargetRegisterInfo::getRegUnitPressureSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 692 · prototype

```
const int * llvm::TargetRegisterInfo::getRegUnitPressureSets(unsigned RegUnit) const
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936193"></a>

## llvm::TargetRegisterInfo::getRegAllocationHints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 708 · prototype

```
void llvm::TargetRegisterInfo::getRegAllocationHints(unsigned VirtReg,ArrayRef<MCPhysReg> Order,SmallVectorImpl<MCPhysReg> & Hints,const MachineFunction & MF,const VirtRegMap * VRM=nullptr) const
```

Комментарий исходника

```
Get a list of 'hint' registers that the register allocator should try
first when allocating a physical register for the virtual register
VirtReg. These registers are effectively moved to the front of the
allocation order.

The Order argument is the allocation order for VirtReg's register class
as returned from RegisterClassInfo::getOrder(). The hint registers must
come from Order, and they must not be reserved.

The default implementation of this function can resolve
target-independent hints provided to MRI::setRegAllocationHint with
HintType == 0. Targets that override this function should defer to the
default implementation if they have no reason to change the allocation
order for VirtReg. There may be target-independent hints.
```

<a id="sym-1936194"></a>

## llvm::TargetRegisterInfo::updateRegAllocHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 720 · function

```
void llvm::TargetRegisterInfo::updateRegAllocHint(unsigned Reg,unsigned NewReg,MachineFunction & MF) const
```

AST · строки 720–723

```
721 Пустое тело функции.
```

<a id="sym-1936195"></a>

## llvm::TargetRegisterInfo::reverseLocalAssignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 734 · function

```
bool llvm::TargetRegisterInfo::reverseLocalAssignment() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 734–734

```
734 Возвращает false
```

<a id="sym-1936196"></a>

## llvm::TargetRegisterInfo::getCSRFirstUseCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 739 · function

```
unsigned llvm::TargetRegisterInfo::getCSRFirstUseCost() const
```

AST · строки 739–739

```
739 Возвращает 0
```

<a id="sym-1936197"></a>

## llvm::TargetRegisterInfo::requiresRegisterScavenging

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 743 · function

```
bool llvm::TargetRegisterInfo::requiresRegisterScavenging(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 743–745

```
744 Возвращает false
```

<a id="sym-1936198"></a>

## llvm::TargetRegisterInfo::useFPForScavengingIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 750 · function

```
bool llvm::TargetRegisterInfo::useFPForScavengingIndex(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 750–752

```
751 Возвращает true
```

<a id="sym-1936199"></a>

## llvm::TargetRegisterInfo::requiresFrameIndexScavenging

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 756 · function

```
bool llvm::TargetRegisterInfo::requiresFrameIndexScavenging(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 756–758

```
757 Возвращает false
```

<a id="sym-1936200"></a>

## llvm::TargetRegisterInfo::requiresVirtualBaseRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 763 · function

```
bool llvm::TargetRegisterInfo::requiresVirtualBaseRegisters(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 763–765

```
764 Возвращает false
```

<a id="sym-1936201"></a>

## llvm::TargetRegisterInfo::hasReservedSpillSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 773 · function

```
bool llvm::TargetRegisterInfo::hasReservedSpillSlot(const MachineFunction & MF,unsigned Reg,int & FrameIdx) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 773–776

```
775 Возвращает false
```

<a id="sym-1936202"></a>

## llvm::TargetRegisterInfo::trackLivenessAfterRegAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 780 · function

```
bool llvm::TargetRegisterInfo::trackLivenessAfterRegAlloc(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 780–782

```
781 Возвращает false
```

<a id="sym-1936203"></a>

## llvm::TargetRegisterInfo::needsStackRealignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 787 · function

```
bool llvm::TargetRegisterInfo::needsStackRealignment(const MachineFunction & MF) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 787–789

```
788 Возвращает false
```

<a id="sym-1936204"></a>

## llvm::TargetRegisterInfo::getFrameIndexInstrOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 793 · function

```
int64_t llvm::TargetRegisterInfo::getFrameIndexInstrOffset(const MachineInstr * MI,int Idx) const
```

AST · строки 793–796

```
795 Возвращает 0
```

<a id="sym-1936205"></a>

## llvm::TargetRegisterInfo::needsFrameBaseReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 802 · function

```
bool llvm::TargetRegisterInfo::needsFrameBaseReg(MachineInstr * MI,int64_t Offset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 802–804

```
803 Возвращает false
```

<a id="sym-1936206"></a>

## llvm::TargetRegisterInfo::materializeFrameBaseRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 808 · function

```
void llvm::TargetRegisterInfo::materializeFrameBaseRegister(MachineBasicBlock * MBB,unsigned BaseReg,int FrameIdx,int64_t Offset) const
```

Передаёт управление llvm_unreachable с аргументами "materializeFrameBaseRegister does not exist on this " "target". Сам вызов записан как отдельная инструкция.

AST · строки 808–813

```
811 Вызывает llvm_unreachable("materializeFrameBaseRegister does not exist on this " "target")
```

<a id="sym-1936207"></a>

## llvm::TargetRegisterInfo::resolveFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 817 · function

```
void llvm::TargetRegisterInfo::resolveFrameIndex(MachineInstr & MI,unsigned BaseReg,int64_t Offset) const
```

Передаёт управление llvm_unreachable с аргументами "resolveFrameIndex does not exist on this target". Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает llvm_unreachable("resolveFrameIndex does not exist on this target")
```

<a id="sym-1936208"></a>

## llvm::TargetRegisterInfo::isFrameOffsetLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 824 · function

```
bool llvm::TargetRegisterInfo::isFrameOffsetLegal(const MachineInstr * MI,unsigned BaseReg,int64_t Offset) const
```

Передаёт управление llvm_unreachable с аргументами "isFrameOffsetLegal does not exist on this target". Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает llvm_unreachable("isFrameOffsetLegal does not exist on this target")
```

<a id="sym-1936209"></a>

## llvm::TargetRegisterInfo::saveScavengerRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 835 · function

```
bool llvm::TargetRegisterInfo::saveScavengerRegister(MachineBasicBlock & MBB,MachineBasicBlock::iterator I,MachineBasicBlock::iterator & UseMI,const TargetRegisterClass * RC,unsigned Reg) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 835–841

```
840 Возвращает false
```

<a id="sym-1936210"></a>

## llvm::TargetRegisterInfo::eliminateFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 850 · prototype

```
void llvm::TargetRegisterInfo::eliminateFrameIndex(MachineBasicBlock::iterator MI,int SPAdj,unsigned FIOperandNum,RegScavenger * RS=nullptr) const
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936211"></a>

## llvm::TargetRegisterInfo::shouldCoalesce

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 858 · function

```
bool llvm::TargetRegisterInfo::shouldCoalesce(MachineInstr * MI,const TargetRegisterClass * SrcRC,unsigned SubReg,const TargetRegisterClass * DstRC,unsigned DstSubReg,const TargetRegisterClass * NewRC) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 858–864

```
864 Возвращает true
```

<a id="sym-1936212"></a>

## llvm::TargetRegisterInfo::getFrameRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 871 · prototype

```
unsigned llvm::TargetRegisterInfo::getFrameRegister(const MachineFunction & MF) const
```

Явное объявление · строки 871–871

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936213"></a>

## llvm::SuperRegClassIterator::SuperRegClassIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 901 · function

```
llvm::SuperRegClassIterator::SuperRegClassIterator(const TargetRegisterClass * RC,const TargetRegisterInfo * TRI,bool IncludeSelf=false)
```

AST · строки 901–910

```
904 Инициализирует — : RCMaskWords((TRI->getNumRegClasses() + 31) / 32), SubReg(0), Idx(RC->getSuperRegIndices()), Mask(RC->getSubClassMask())
908 Если (!IncludeSelf)
909   Операция — ++*this
```

<a id="sym-1936214"></a>

## llvm::SuperRegClassIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 913 · function

```
bool llvm::SuperRegClassIterator::isValid() const
```

AST · строки 913–913

```
913 Возвращает Idx
```

<a id="sym-1936215"></a>

## llvm::SuperRegClassIterator::getSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 916 · function

```
unsigned llvm::SuperRegClassIterator::getSubReg() const
```

AST · строки 916–916

```
916 Возвращает SubReg
```

<a id="sym-1936216"></a>

## llvm::SuperRegClassIterator::getMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 920 · function

```
const uint32_t * llvm::SuperRegClassIterator::getMask() const
```

AST · строки 920–920

```
920 Возвращает Mask
```

<a id="sym-1936217"></a>

## llvm::SuperRegClassIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 923 · function

```
void llvm::SuperRegClassIterator::operator ++()
```

AST · строки 923–929

```
924 Вызывает assert(isValid() && "Cannot move iterator past end.")
925 Обновляет Mask операцией += с RCMaskWords
926 Записывает в SubReg значение *Idx++
927 Если (!SubReg)
928   Записывает в Idx значение nullptr
```

<a id="sym-1936218"></a>

## llvm::VirtReg2IndexFunctor::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 934 · function

```
unsigned llvm::VirtReg2IndexFunctor::operator ()(unsigned Reg) const
```

Возвращает результат TargetRegisterInfo::virtReg2Index с аргументами Reg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–936

```
935 Возвращает TargetRegisterInfo::virtReg2Index(Reg)
```

<a id="sym-1936219"></a>

## llvm::PrintReg::PrintReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 956 · function

```
llvm::PrintReg::PrintReg(unsigned reg,const TargetRegisterInfo * tri=nullptr,unsigned subidx=0)
```

AST · строки 956–958

```
958 Инициализирует — : TRI(tri), Reg(reg), SubIdx(subidx)
958 Пустое тело функции.
```

<a id="sym-1936220"></a>

## llvm::PrintReg::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 959 · prototype

```
void llvm::PrintReg::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936221"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 962 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PrintReg & PR)
```

Границы Ctags · строки 962–965

```
963 Вызывает PR.print(OS)
964 Возвращает OS
```

<a id="sym-1936222"></a>

## llvm::PrintRegUnit::PrintRegUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 981 · function

```
llvm::PrintRegUnit::PrintRegUnit(unsigned unit,const TargetRegisterInfo * tri)
```

AST · строки 981–982

```
982 Инициализирует — : TRI(tri), Unit(unit)
982 Пустое тело функции.
```

<a id="sym-1936223"></a>

## llvm::PrintRegUnit::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 983 · prototype

```
void llvm::PrintRegUnit::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936224"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 986 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PrintRegUnit & PR)
```

Границы Ctags · строки 986–989

```
987 Вызывает PR.print(OS)
988 Возвращает OS
```

<a id="sym-1936225"></a>

## llvm::PrintVRegOrUnit::PrintVRegOrUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 995 · function

```
llvm::PrintVRegOrUnit::PrintVRegOrUnit(unsigned VRegOrUnit,const TargetRegisterInfo * tri)
```

AST · строки 995–996

```
996 Инициализирует — : PrintRegUnit(VRegOrUnit, tri)
996 Пустое тело функции.
```

<a id="sym-1936226"></a>

## llvm::PrintVRegOrUnit::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 997 · prototype

```
void llvm::PrintVRegOrUnit::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936227"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetRegisterInfo.h, строка 1000 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const PrintVRegOrUnit & PR)
```

Границы Ctags · строки 1000–1004

```
1002 Вызывает PR.print(OS)
1003 Возвращает OS
```

<a id="sym-1936228"></a>

## llvm::TargetSelectionDAGInfo::TargetSelectionDAGInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 28 · prototype

```
llvm::TargetSelectionDAGInfo::TargetSelectionDAGInfo(const TargetSelectionDAGInfo &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936229"></a>

## llvm::TargetSelectionDAGInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 29 · prototype

```
void llvm::TargetSelectionDAGInfo::operator =(const TargetSelectionDAGInfo &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936230"></a>

## llvm::TargetSelectionDAGInfo::TargetSelectionDAGInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 32 · prototype

```
llvm::TargetSelectionDAGInfo::TargetSelectionDAGInfo()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1936231"></a>

## llvm::TargetSelectionDAGInfo::~TargetSelectionDAGInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 33 · prototype

```
llvm::TargetSelectionDAGInfo::~TargetSelectionDAGInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936232"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemcpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 49 · function

```
SDValue llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemcpy(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Op1,SDValue Op2,SDValue Op3,unsigned Align,bool isVolatile,bool AlwaysInline,MachinePointerInfo DstPtrInfo,MachinePointerInfo SrcPtrInfo) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–57

```
56 Возвращает SDValue()
```

<a id="sym-1936233"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemmove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 66 · function

```
SDValue llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemmove(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Op1,SDValue Op2,SDValue Op3,unsigned Align,bool isVolatile,MachinePointerInfo DstPtrInfo,MachinePointerInfo SrcPtrInfo) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–73

```
72 Возвращает SDValue()
```

<a id="sym-1936234"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 82 · function

```
SDValue llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemset(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Op1,SDValue Op2,SDValue Op3,unsigned Align,bool isVolatile,MachinePointerInfo DstPtrInfo) const
```

Возвращает результат SDValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–88

```
87 Возвращает SDValue()
```

<a id="sym-1936235"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemcmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 96 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemcmp(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Op1,SDValue Op2,SDValue Op3,MachinePointerInfo Op1PtrInfo,MachinePointerInfo Op2PtrInfo) const
```

AST · строки 96–102

```
101 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936236"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemchr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 110 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForMemchr(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Src,SDValue Char,SDValue Length,MachinePointerInfo SrcPtrInfo) const
```

AST · строки 110–114

```
113 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936237"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrcpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 123 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrcpy(SelectionDAG & DAG,SDLoc DL,SDValue Chain,SDValue Dest,SDValue Src,MachinePointerInfo DestPtrInfo,MachinePointerInfo SrcPtrInfo,bool isStpcpy) const
```

AST · строки 123–129

```
128 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936238"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrcmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 137 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrcmp(SelectionDAG & DAG,SDLoc dl,SDValue Chain,SDValue Op1,SDValue Op2,MachinePointerInfo Op1PtrInfo,MachinePointerInfo Op2PtrInfo) const
```

AST · строки 137–143

```
142 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936239"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrlen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 146 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrlen(SelectionDAG & DAG,SDLoc DL,SDValue Chain,SDValue Src,MachinePointerInfo SrcPtrInfo) const
```

AST · строки 146–149

```
148 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936240"></a>

## llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrnlen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSelectionDAGInfo.h, строка 152 · function

```
std::pair<SDValue,SDValue> llvm::TargetSelectionDAGInfo::EmitTargetCodeForStrnlen(SelectionDAG & DAG,SDLoc DL,SDValue Chain,SDValue Src,SDValue MaxLength,MachinePointerInfo SrcPtrInfo) const
```

AST · строки 152–156

```
155 Возвращает std::make_pair(SDValue(), SDValue())
```

<a id="sym-1936241"></a>

## llvm::TargetSubtargetInfo::TargetSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 45 · prototype

```
llvm::TargetSubtargetInfo::TargetSubtargetInfo(const TargetSubtargetInfo &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936242"></a>

## llvm::TargetSubtargetInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 46 · prototype

```
void llvm::TargetSubtargetInfo::operator =(const TargetSubtargetInfo &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936243"></a>

## llvm::TargetSubtargetInfo::TargetSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 47 · prototype

```
llvm::TargetSubtargetInfo::TargetSubtargetInfo()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936244"></a>

## llvm::TargetSubtargetInfo::TargetSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 50 · prototype

```
llvm::TargetSubtargetInfo::TargetSubtargetInfo(const Triple & TT,StringRef CPU,StringRef FS,ArrayRef<SubtargetFeatureKV> PF,ArrayRef<SubtargetFeatureKV> PD,const SubtargetInfoKV * ProcSched,const MCWriteProcResEntry * WPR,const MCWriteLatencyEntry * WL,const MCReadAdvanceEntry * RA,const InstrStage * IS,const unsigned * OC,const unsigned * FP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936245"></a>

## llvm::TargetSubtargetInfo::~TargetSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 65 · prototype

```
llvm::TargetSubtargetInfo::~TargetSubtargetInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936246"></a>

## llvm::TargetSubtargetInfo::getInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 76 · function

```
const TargetInstrInfo * llvm::TargetSubtargetInfo::getInstrInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–76

```
76 Возвращает nullptr
```

<a id="sym-1936247"></a>

## llvm::TargetSubtargetInfo::getFrameLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 77 · function

```
const TargetFrameLowering * llvm::TargetSubtargetInfo::getFrameLowering() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–79

```
78 Возвращает nullptr
```

<a id="sym-1936248"></a>

## llvm::TargetSubtargetInfo::getTargetLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 80 · function

```
const TargetLowering * llvm::TargetSubtargetInfo::getTargetLowering() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-1936249"></a>

## llvm::TargetSubtargetInfo::getSelectionDAGInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 81 · function

```
const TargetSelectionDAGInfo * llvm::TargetSubtargetInfo::getSelectionDAGInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–83

```
82 Возвращает nullptr
```

<a id="sym-1936250"></a>

## llvm::TargetSubtargetInfo::getRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 89 · function

```
const TargetRegisterInfo * llvm::TargetSubtargetInfo::getRegisterInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 89–89

```
89 Возвращает nullptr
```

<a id="sym-1936251"></a>

## llvm::TargetSubtargetInfo::getInstrItineraryData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 94 · function

```
const InstrItineraryData * llvm::TargetSubtargetInfo::getInstrItineraryData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–96

```
95 Возвращает nullptr
```

<a id="sym-1936252"></a>

## llvm::TargetSubtargetInfo::resolveSchedClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 102 · function

```
unsigned llvm::TargetSubtargetInfo::resolveSchedClass(unsigned SchedClass,const MachineInstr * MI,const TargetSchedModel * SchedModel) const
```

AST · строки 102–106

```
105 Возвращает 0
```

<a id="sym-1936253"></a>

## llvm::TargetSubtargetInfo::enableMachineScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 114 · prototype

```
bool llvm::TargetSubtargetInfo::enableMachineScheduler() const
```

Комментарий исходника

```
\brief True if the subtarget should run MachineScheduler after aggressive
coalescing.

This currently replaces the SelectionDAG scheduler with the "source" order
scheduler (though see below for an option to turn this off and use the
TargetLowering preference). It does not yet disable the postRA scheduler.
```

<a id="sym-1936254"></a>

## llvm::TargetSubtargetInfo::enableMachineSchedDefaultSched

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 118 · function

```
bool llvm::TargetSubtargetInfo::enableMachineSchedDefaultSched() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-1936255"></a>

## llvm::TargetSubtargetInfo::enableJoinGlobalCopies

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 124 · prototype

```
bool llvm::TargetSubtargetInfo::enableJoinGlobalCopies() const
```

Комментарий исходника

```
\brief True if the subtarget should enable joining global copies.

By default this is enabled if the machine scheduler is enabled, but
can be overridden.
```

<a id="sym-1936256"></a>

## llvm::TargetSubtargetInfo::enablePostRAScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 130 · prototype

```
bool llvm::TargetSubtargetInfo::enablePostRAScheduler() const
```

Комментарий исходника

```
True if the subtarget should run a scheduler after register allocation.

By default this queries the PostRAScheduling bit in the scheduling model
which is the preferred way to influence this.
```

<a id="sym-1936257"></a>

## llvm::TargetSubtargetInfo::enableAtomicExpand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 133 · prototype

```
bool llvm::TargetSubtargetInfo::enableAtomicExpand() const
```

Комментарий исходника

```
\brief True if the subtarget should run the atomic expansion pass.
```

<a id="sym-1936258"></a>

## llvm::TargetSubtargetInfo::overrideSchedPolicy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 140 · function

```
void llvm::TargetSubtargetInfo::overrideSchedPolicy(MachineSchedPolicy & Policy,MachineInstr * begin,MachineInstr * end,unsigned NumRegionInstrs) const
```

AST · строки 140–142

```
142 Пустое тело функции.
```

<a id="sym-1936259"></a>

## llvm::TargetSubtargetInfo::adjustSchedDependency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 146 · function

```
void llvm::TargetSubtargetInfo::adjustSchedDependency(SUnit * def,SUnit * use,SDep & dep) const
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1936260"></a>

## llvm::TargetSubtargetInfo::getAntiDepBreakMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 150 · function

```
AntiDepBreakMode llvm::TargetSubtargetInfo::getAntiDepBreakMode() const
```

AST · строки 150–150

```
150 Возвращает ANTIDEP_NONE
```

<a id="sym-1936261"></a>

## llvm::TargetSubtargetInfo::getCriticalPathRCs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 155 · function

```
void llvm::TargetSubtargetInfo::getCriticalPathRCs(RegClassVector & CriticalPathRCs) const
```

Возвращает результат CriticalPathRCs.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает CriticalPathRCs.clear()
```

<a id="sym-1936262"></a>

## llvm::TargetSubtargetInfo::getOptLevelToEnablePostRAScheduler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 161 · function

```
CodeGenOpt::Level llvm::TargetSubtargetInfo::getOptLevelToEnablePostRAScheduler() const
```

AST · строки 161–163

```
162 Возвращает CodeGenOpt::Default
```

<a id="sym-1936263"></a>

## llvm::TargetSubtargetInfo::enableRALocalReassignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 169 · prototype

```
bool llvm::TargetSubtargetInfo::enableRALocalReassignment(CodeGenOpt::Level OptLevel) const
```

Комментарий исходника

```
\brief True if the subtarget should run the local reassignment
heuristic of the register allocator.
This heuristic may be compile time intensive, \p OptLevel provides
a finer grain to tune the register allocator.
```

<a id="sym-1936264"></a>

## llvm::TargetSubtargetInfo::useAA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 173 · prototype

```
bool llvm::TargetSubtargetInfo::useAA() const
```

Комментарий исходника

```
\brief Enable use of alias analysis during code generation (during MI
scheduling, DAGCombine, etc.).
```

<a id="sym-1936265"></a>

## llvm::TargetSubtargetInfo::enableEarlyIfConversion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 176 · function

```
bool llvm::TargetSubtargetInfo::enableEarlyIfConversion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-1936266"></a>

## llvm::TargetSubtargetInfo::getCustomPBQPConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 181 · function

```
std::unique_ptr<PBQPRAConstraint> llvm::TargetSubtargetInfo::getCustomPBQPConstraints() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 181–183

```
182 Возвращает nullptr
```

<a id="sym-1936267"></a>

## llvm::TargetSubtargetInfo::enableSubRegLiveness

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetSubtargetInfo.h, строка 186 · function

```
bool llvm::TargetSubtargetInfo::enableSubRegLiveness() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1936268"></a>

## llvm::createStripSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 33 · prototype

```
ModulePass * llvm::createStripSymbolsPass(bool OnlyDebugInfo=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

These functions removes symbols from functions and modules.  If OnlyDebugInfo
is true, only debugging information is removed from the module.
```

<a id="sym-1936269"></a>

## llvm::createStripNonDebugSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 40 · prototype

```
ModulePass * llvm::createStripNonDebugSymbolsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

These functions strips symbols from functions and modules.
Only debugging information is not stripped.
```

<a id="sym-1936270"></a>

## llvm::createStripDebugDeclarePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 45 · prototype

```
ModulePass * llvm::createStripDebugDeclarePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

These pass removes llvm.dbg.declare intrinsics.
```

<a id="sym-1936271"></a>

## llvm::createStripDeadDebugInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 50 · prototype

```
ModulePass * llvm::createStripDeadDebugInfoPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

These pass removes unused symbols' debug info.
```

<a id="sym-1936272"></a>

## llvm::createConstantMergePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 59 · prototype

```
ModulePass * llvm::createConstantMergePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createConstantMergePass - This function returns a new pass that merges
duplicate global constants together into a single constant that is shared.
This is useful because some passes (ie TraceValues) insert a lot of string
constants into the program, regardless of whether or not they duplicate an
existing string.
```

<a id="sym-1936273"></a>

## llvm::createGlobalOptimizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 65 · prototype

```
ModulePass * llvm::createGlobalOptimizerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createGlobalOptimizerPass - This function returns a new pass that optimizes
non-address taken internal globals.
```

<a id="sym-1936274"></a>

## llvm::createGlobalDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 71 · prototype

```
ModulePass * llvm::createGlobalDCEPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createGlobalDCEPass - This transform is designed to eliminate unreachable
internal globals (functions or global variables)
```

<a id="sym-1936275"></a>

## llvm::createEliminateAvailableExternallyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 77 · prototype

```
ModulePass * llvm::createEliminateAvailableExternallyPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
This transform is designed to eliminate available external globals
(functions or global variables)
```

<a id="sym-1936276"></a>

## llvm::createGVExtractionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 84 · prototype

```
ModulePass * llvm::createGVExtractionPass(std::vector<GlobalValue * > & GVs,bool deleteFn=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createGVExtractionPass - If deleteFn is true, this pass deletes
the specified global values. Otherwise, it deletes as much of the module as
possible, except for the global values specified.
```

<a id="sym-1936277"></a>

## llvm::createFunctionInliningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 96 · prototype

```
Pass * llvm::createFunctionInliningPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createFunctionInliningPass - Return a new pass object that uses a heuristic
to inline direct function calls to small functions.

The Threshold can be passed directly, or asked to be computed from the
given optimization and size optimization arguments.

The -inline-threshold command line option takes precedence over the
threshold given here.
```

<a id="sym-1936278"></a>

## llvm::createFunctionInliningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 97 · prototype

```
Pass * llvm::createFunctionInliningPass(int Threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936279"></a>

## llvm::createFunctionInliningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 98 · prototype

```
Pass * llvm::createFunctionInliningPass(unsigned OptLevel,unsigned SizeOptLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936280"></a>

## llvm::createAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 103 · prototype

```
Pass * llvm::createAlwaysInlinerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createAlwaysInlinerPass - Return a new pass object that inlines only
functions that are marked as "always_inline".
```

<a id="sym-1936281"></a>

## llvm::createAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 104 · prototype

```
Pass * llvm::createAlwaysInlinerPass(bool InsertLifetime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936282"></a>

## llvm::createOneShotAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 110 · prototype

```
Pass * llvm::createOneShotAlwaysInlinerPass(bool InsertLifetime)
```

Комментарий исходника

```
UE Change Begin: Reimplemented inliner scheduler with a one-shot approach
===----------------------------------------------------------------------===//
createOneShotAlwaysInlinerPass - Return a new pass object that inlines only
functions that are marked as "always_inline", using a one-shot approach.
```

<a id="sym-1936283"></a>

## llvm::createPruneEHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 117 · prototype

```
Pass * llvm::createPruneEHPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createPruneEHPass - Return a new pass object which transforms invoke
instructions into calls, if the callee can _not_ unwind the stack.
```

<a id="sym-1936284"></a>

## llvm::createInternalizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 130 · prototype

```
ModulePass * llvm::createInternalizePass(ArrayRef<const char * > ExportList)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createInternalizePass - This pass loops over all of the functions in the
input module, internalizing all globals (functions and variables) it can.

The symbols in \p ExportList are never internalized.

The symbol in DSOList are internalized if it is safe to drop them from
the symbol table.

Note that commandline options that are used with the above function are not
used now!
```

<a id="sym-1936285"></a>

## llvm::createInternalizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 132 · prototype

```
ModulePass * llvm::createInternalizePass()
```

Комментарий исходника

```
createInternalizePass - Same as above, but with an empty exportList.
```

<a id="sym-1936286"></a>

## llvm::createDeadArgEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 138 · prototype

```
ModulePass * llvm::createDeadArgEliminationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createDeadArgEliminationPass - This pass removes arguments from functions
which are not used by the body of the function.
```

<a id="sym-1936287"></a>

## llvm::createDeadArgHackingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 143 · prototype

```
ModulePass * llvm::createDeadArgHackingPass()
```

Комментарий исходника

```
DeadArgHacking pass - Same as DAE, but delete arguments of external
functions as well.  This is definitely not safe, and should only be used by
bugpoint.
```

<a id="sym-1936288"></a>

## llvm::createArgumentPromotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 150 · prototype

```
Pass * llvm::createArgumentPromotionPass(unsigned maxElements=3)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createArgumentPromotionPass - This pass promotes "by reference" arguments to
be passed by value if the number of elements passed is smaller or
equal to maxElements (maxElements == 0 means always promote).
```

<a id="sym-1936289"></a>

## llvm::createIPConstantPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 156 · prototype

```
ModulePass * llvm::createIPConstantPropagationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createIPConstantPropagationPass - This pass propagates constants from call
sites into the bodies of functions.
```

<a id="sym-1936290"></a>

## llvm::createIPSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 163 · prototype

```
ModulePass * llvm::createIPSCCPPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createIPSCCPPass - This pass propagates constants from call sites into the
bodies of functions, and keeps track of whether basic blocks are executable
in the process.
```

<a id="sym-1936291"></a>

## llvm::createLoopExtractorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 170 · prototype

```
Pass * llvm::createLoopExtractorPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

createLoopExtractorPass - This pass extracts all natural loops from the
program into a function if it can.
```

<a id="sym-1936292"></a>

## llvm::createSingleLoopExtractorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 175 · prototype

```
Pass * llvm::createSingleLoopExtractorPass()
```

Комментарий исходника

```
createSingleLoopExtractorPass - This pass extracts one natural loop from the
program into a function if it can.  This is used by bugpoint.
```

<a id="sym-1936293"></a>

## llvm::createBlockExtractorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 180 · prototype

```
ModulePass * llvm::createBlockExtractorPass()
```

Комментарий исходника

```
createBlockExtractorPass - This pass extracts all blocks (except those
specified in the argument list) from the functions in the module.
```

<a id="sym-1936294"></a>

## llvm::createStripDeadPrototypesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 184 · prototype

```
ModulePass * llvm::createStripDeadPrototypesPass()
```

Комментарий исходника

```
createStripDeadPrototypesPass - This pass removes any function declarations
(prototypes) that are not used.
```

<a id="sym-1936295"></a>

## llvm::createFunctionAttrsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 192 · prototype

```
Pass * llvm::createFunctionAttrsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createFunctionAttrsPass - This pass discovers functions that do not access
memory, or only read memory, and gives them the readnone/readonly attribute.
It also discovers function arguments that are not captured by the function
and marks them with the nocapture attribute.
```

<a id="sym-1936296"></a>

## llvm::createMergeFunctionsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 198 · prototype

```
ModulePass * llvm::createMergeFunctionsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createMergeFunctionsPass - This pass discovers identical functions and
collapses them.
```

<a id="sym-1936297"></a>

## llvm::createPartialInliningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 203 · prototype

```
ModulePass * llvm::createPartialInliningPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createPartialInliningPass - This pass inlines parts of functions.
```

<a id="sym-1936298"></a>

## llvm::createMetaRenamerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 208 · prototype

```
ModulePass * llvm::createMetaRenamerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
createMetaRenamerPass - Rename everything with metasyntatic names.
```

<a id="sym-1936299"></a>

## llvm::createBarrierNoopPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 213 · prototype

```
ModulePass * llvm::createBarrierNoopPass()
```

Комментарий исходника

```
//

createBarrierNoopPass - This pass is purely a module pass barrier in a pass
manager.
```

<a id="sym-1936300"></a>

## llvm::createLowerBitSetsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO.h, строка 217 · prototype

```
ModulePass * llvm::createLowerBitSetsPass()
```

Комментарий исходника

```
\brief This pass lowers bitset metadata and the llvm.bitset.test intrinsic
to bitsets.
```

<a id="sym-1936301"></a>

## llvm::Inliner::Inliner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 33 · prototype

```
llvm::Inliner::Inliner(char & ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936302"></a>

## llvm::Inliner::Inliner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 34 · prototype

```
llvm::Inliner::Inliner(char & ID,int Threshold,bool InsertLifetime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936303"></a>

## llvm::Inliner::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 39 · prototype

```
void llvm::Inliner::getAnalysisUsage(AnalysisUsage & Info) const
```

Комментарий исходника

```
getAnalysisUsage - For this class, we declare that we require and preserve
the call graph.  If the derived class implements this method, it should
always explicitly call the implementation here.
```

<a id="sym-1936304"></a>

## llvm::Inliner::runOnSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 43 · prototype

```
bool llvm::Inliner::runOnSCC(CallGraphSCC & SCC)
```

Комментарий исходника

```
Main run interface method, this implements the interface required by the
Pass class.
```

<a id="sym-1936305"></a>

## llvm::Inliner::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 48 · prototype

```
bool llvm::Inliner::doFinalization(CallGraph & CG)
```

Комментарий исходника

```
doFinalization - Remove now-dead linkonce functions at the end of
processing to avoid breaking the SCC traversal.
```

<a id="sym-1936306"></a>

## llvm::Inliner::getInlineThreshold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 53 · function

```
unsigned llvm::Inliner::getInlineThreshold() const
```

AST · строки 53–53

```
53 Возвращает InlineThreshold
```

<a id="sym-1936307"></a>

## llvm::Inliner::getInlineThreshold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 60 · prototype

```
unsigned llvm::Inliner::getInlineThreshold(CallSite CS) const
```

Комментарий исходника

```
Calculate the inline threshold for given Caller. This threshold is lower
if the caller is marked with OptimizeForSize and -inline-threshold is not
given on the comand line. It is higher if the callee is marked with the
inlinehint attribute.
```

<a id="sym-1936308"></a>

## llvm::Inliner::getInlineCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 67 · prototype

```
InlineCost llvm::Inliner::getInlineCost(CallSite CS)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936309"></a>

## llvm::Inliner::removeDeadFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 75 · prototype

```
bool llvm::Inliner::removeDeadFunctions(CallGraph & CG,bool AlwaysInlineOnly=false)
```

Комментарий исходника

```
removeDeadFunctions - Remove dead functions.

This also includes a hack in the form of the 'AlwaysInlineOnly' flag
which restricts it to deleting functions with an 'AlwaysInline'
attribute. This is useful for the InlineAlways pass that only wants to
deal with that subset of the functions.
```

<a id="sym-1936310"></a>

## llvm::Inliner::applyOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 78 · prototype

```
void llvm::Inliner::applyOptions(PassOptions O)
```

Комментарий исходника

```
HLSL Change Starts
```

<a id="sym-1936311"></a>

## llvm::Inliner::dumpConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 79 · prototype

```
void llvm::Inliner::dumpConfig(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936312"></a>

## llvm::Inliner::shouldInline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/InlinerPass.h, строка 91 · prototype

```
bool llvm::Inliner::shouldInline(CallSite CS)
```

Комментарий исходника

```
shouldInline - Return true if the inliner should attempt to
inline at the given CallSite.
```

<a id="sym-1936313"></a>

## llvm::BitSetInfo::isSingleOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 47 · function

```
bool llvm::BitSetInfo::isSingleOffset() const
```

AST · строки 47–49

```
48 Возвращает Bits.size() == 1
```

<a id="sym-1936314"></a>

## llvm::BitSetInfo::isAllOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 51 · function

```
bool llvm::BitSetInfo::isAllOnes() const
```

AST · строки 51–53

```
52 Возвращает Bits.size() == BitSize
```

<a id="sym-1936315"></a>

## llvm::BitSetInfo::containsGlobalOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 55 · prototype

```
bool llvm::BitSetInfo::containsGlobalOffset(uint64_t Offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936316"></a>

## llvm::BitSetInfo::containsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 57 · prototype

```
bool llvm::BitSetInfo::containsValue(const DataLayout & DL,const DenseMap<GlobalVariable *,uint64_t> & GlobalLayout,Value * V,uint64_t COffset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936317"></a>

## llvm::BitSetBuilder::BitSetBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 66 · function

```
llvm::BitSetBuilder::BitSetBuilder()
```

AST · строки 66–66

```
66 Инициализирует — : Min(std::numeric_limits<uint64_t>::max()), Max(0)
66 Пустое тело функции.
```

<a id="sym-1936318"></a>

## llvm::BitSetBuilder::addOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 68 · function

```
void llvm::BitSetBuilder::addOffset(uint64_t Offset)
```

AST · строки 68–75

```
69 Если (Min > Offset)
70   Записывает в Min значение Offset
71 Если (Max < Offset)
72   Записывает в Max значение Offset
74 Вызывает Offsets.push_back(Offset)
```

<a id="sym-1936319"></a>

## llvm::BitSetBuilder::build

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 77 · prototype

```
BitSetInfo llvm::BitSetBuilder::build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936320"></a>

## llvm::GlobalLayoutBuilder::GlobalLayoutBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 134 · function

```
llvm::GlobalLayoutBuilder::GlobalLayoutBuilder(uint64_t NumObjects)
```

AST · строки 134–135

```
135 Инициализирует — : Fragments(1), FragmentMap(NumObjects)
135 Пустое тело функции.
```

<a id="sym-1936321"></a>

## llvm::GlobalLayoutBuilder::addFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 140 · prototype

```
void llvm::GlobalLayoutBuilder::addFragment(const std::set<uint64_t> & F)
```

Комментарий исходника

```
Add F to the layout while trying to keep its indices contiguous.
If a previously seen fragment uses any of F's indices, that
fragment will be laid out inside F.
```

<a id="sym-1936322"></a>

## llvm::ByteArrayBuilder::ByteArrayBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 183 · function

```
llvm::ByteArrayBuilder::ByteArrayBuilder()
```

AST · строки 183–185

```
184 Вызывает memset(BitAllocs, 0, sizeof(BitAllocs))
```

<a id="sym-1936323"></a>

## llvm::ByteArrayBuilder::allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/LowerBitSets.h, строка 192 · prototype

```
void llvm::ByteArrayBuilder::allocate(const std::set<uint64_t> & Bits,uint64_t BitSize,uint64_t & AllocByteOffset,uint8_t & AllocMask)
```

Комментарий исходника

```
Allocate BitSize bits in the byte array where Bits contains the bits to
set. AllocByteOffset is set to the offset within the byte array and
AllocMask is set to the bitmask for those bits. This uses the LPT (Longest
Processing Time) multiprocessor scheduling algorithm to lay out the bits
efficiently; the pass allocates bit sets in decreasing size order.
```

<a id="sym-1936324"></a>

## llvm::PassManagerBuilder::addHLSLPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 142 · prototype

```
void llvm::PassManagerBuilder::addHLSLPasses(legacy::PassManagerBase & MPM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936325"></a>

## llvm::PassManagerBuilder::PassManagerBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 149 · prototype

```
llvm::PassManagerBuilder::PassManagerBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936326"></a>

## llvm::PassManagerBuilder::~PassManagerBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 150 · prototype

```
llvm::PassManagerBuilder::~PassManagerBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936327"></a>

## llvm::PassManagerBuilder::addGlobalExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 154 · prototype

```
void llvm::PassManagerBuilder::addGlobalExtension(ExtensionPointTy Ty,ExtensionFn Fn)
```

Комментарий исходника

```
Adds an extension that will be used by all PassManagerBuilder instances.
This is intended to be used by plugins, to register a set of
optimisations to run automatically.
```

<a id="sym-1936328"></a>

## llvm::PassManagerBuilder::addExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 155 · prototype

```
void llvm::PassManagerBuilder::addExtension(ExtensionPointTy Ty,ExtensionFn Fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936329"></a>

## llvm::PassManagerBuilder::addExtensionsToPM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 158 · prototype

```
void llvm::PassManagerBuilder::addExtensionsToPM(ExtensionPointTy ETy,legacy::PassManagerBase & PM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936330"></a>

## llvm::PassManagerBuilder::addInitialAliasAnalysisPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 160 · prototype

```
void llvm::PassManagerBuilder::addInitialAliasAnalysisPasses(legacy::PassManagerBase & PM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936331"></a>

## llvm::PassManagerBuilder::addLTOOptimizationPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 161 · prototype

```
void llvm::PassManagerBuilder::addLTOOptimizationPasses(legacy::PassManagerBase & PM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936332"></a>

## llvm::PassManagerBuilder::addLateLTOOptimizationPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 162 · prototype

```
void llvm::PassManagerBuilder::addLateLTOOptimizationPasses(legacy::PassManagerBase & PM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936333"></a>

## llvm::PassManagerBuilder::populateFunctionPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 168 · prototype

```
void llvm::PassManagerBuilder::populateFunctionPassManager(legacy::FunctionPassManager & FPM)
```

Комментарий исходника

```
populateFunctionPassManager - This fills in the function pass manager,
which is expected to be run on each function immediately as it is
generated.  The idea is to reduce the size of the IR in memory.
```

<a id="sym-1936334"></a>

## llvm::PassManagerBuilder::populateModulePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 171 · prototype

```
void llvm::PassManagerBuilder::populateModulePassManager(legacy::PassManagerBase & MPM)
```

Комментарий исходника

```
populateModulePassManager - This sets up the primary pass manager.
```

<a id="sym-1936335"></a>

## llvm::PassManagerBuilder::populateLTOPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 172 · prototype

```
void llvm::PassManagerBuilder::populateLTOPassManager(legacy::PassManagerBase & PM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936336"></a>

## llvm::RegisterStandardPasses::RegisterStandardPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/IPO/PassManagerBuilder.h, строка 180 · function

```
llvm::RegisterStandardPasses::RegisterStandardPasses(PassManagerBuilder::ExtensionPointTy Ty,PassManagerBuilder::ExtensionFn Fn)
```

Передаёт управление PassManagerBuilder::addGlobalExtension с аргументами Ty, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает PassManagerBuilder::addGlobalExtension(Ty, Fn)
```

<a id="sym-1936337"></a>

## llvm::InstCombinePass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombine.h, строка 31 · function

```
StringRef llvm::InstCombinePass::name()
```

AST · строки 31–31

```
31 Возвращает "InstCombinePass"
```

<a id="sym-1936338"></a>

## llvm::InstCombinePass::InstCombinePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombine.h, строка 34 · function

```
llvm::InstCombinePass::InstCombinePass()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1936339"></a>

## llvm::InstCombinePass::InstCombinePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombine.h, строка 35 · function

```
llvm::InstCombinePass::InstCombinePass(InstCombinePass && Arg)
```

AST · строки 35–35

```
35 Инициализирует — : Worklist(std::move(Arg.Worklist))
35 Пустое тело функции.
```

<a id="sym-1936340"></a>

## llvm::InstCombinePass::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombine.h, строка 36 · function

```
InstCombinePass & llvm::InstCombinePass::operator =(InstCombinePass && RHS)
```

Границы Ctags · строки 36–39

```
37 Записывает в Worklist значение std::move(RHS.Worklist)
38 Возвращает *this
```

<a id="sym-1936341"></a>

## llvm::InstCombinePass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombine.h, строка 41 · prototype

```
PreservedAnalyses llvm::InstCombinePass::run(Function & F,AnalysisManager<Function> * AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936342"></a>

## llvm::InstCombineWorklist::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 30 · prototype

```
void llvm::InstCombineWorklist::operator =(const InstCombineWorklist & RHS)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936343"></a>

## llvm::InstCombineWorklist::InstCombineWorklist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 31 · prototype

```
llvm::InstCombineWorklist::InstCombineWorklist(const InstCombineWorklist &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936344"></a>

## llvm::InstCombineWorklist::InstCombineWorklist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 33 · function

```
llvm::InstCombineWorklist::InstCombineWorklist()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1936345"></a>

## llvm::InstCombineWorklist::InstCombineWorklist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 35 · function

```
llvm::InstCombineWorklist::InstCombineWorklist(InstCombineWorklist && Arg)
```

AST · строки 35–37

```
36 Инициализирует — : Worklist(std::move(Arg.Worklist)), WorklistMap(std::move(Arg.WorklistMap))
37 Пустое тело функции.
```

<a id="sym-1936346"></a>

## llvm::InstCombineWorklist::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 38 · function

```
InstCombineWorklist & llvm::InstCombineWorklist::operator =(InstCombineWorklist && RHS)
```

Границы Ctags · строки 38–42

```
39 Записывает в Worklist значение std::move(RHS.Worklist)
40 Записывает в WorklistMap значение std::move(RHS.WorklistMap)
41 Возвращает *this
```

<a id="sym-1936347"></a>

## llvm::InstCombineWorklist::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 44 · function

```
bool llvm::InstCombineWorklist::isEmpty() const
```

Возвращает результат Worklist.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Worklist.empty()
```

<a id="sym-1936348"></a>

## llvm::InstCombineWorklist::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 48 · function

```
void llvm::InstCombineWorklist::Add(Instruction * I)
```

AST · строки 48–53

```
49 Если (WorklistMap.insert(std::make_pair(I, Worklist.size())).second)
50   Вызывает DEBUG(dbgs() << "IC: ADD: " << *I << '\n')
51   Вызывает Worklist.push_back(I)
```

<a id="sym-1936349"></a>

## llvm::InstCombineWorklist::AddValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 55 · function

```
void llvm::InstCombineWorklist::AddValue(Value * V)
```

AST · строки 55–58

```
56 Если (Instruction *I = dyn_cast<Instruction>(V))
57   Вызывает Add(I)
```

<a id="sym-1936350"></a>

## llvm::InstCombineWorklist::AddInitialGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 63 · function

```
void llvm::InstCombineWorklist::AddInitialGroup(Instruction * const * List,unsigned NumEntries)
```

AST · строки 63–73

```
64 Вызывает assert(Worklist.empty() && "Worklist must be empty to add initial group")
65 Вызывает Worklist.reserve(NumEntries+16)
66 Вызывает WorklistMap.resize(NumEntries)
67 Вызывает DEBUG(dbgs() << "IC: ADDING: " << NumEntries << " instrs to worklist\n")
68 Цикл — for (unsigned Idx = 0; NumEntries; --NumEntries)
69   Объявляет — Instruction *I = List[NumEntries-1];
70   Вызывает WorklistMap.insert(std::make_pair(I, Idx++))
71   Вызывает Worklist.push_back(I)
```

<a id="sym-1936351"></a>

## llvm::InstCombineWorklist::Remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 76 · function

```
void llvm::InstCombineWorklist::Remove(Instruction * I)
```

AST · строки 76–84

```
77 Объявляет — DenseMap<Instruction*, unsigned>::iterator It = WorklistMap.find(I);
78 Если (It == WorklistMap.end())
78   Завершает вызов без значения
81 Записывает в Worklist[It->second] значение nullptr
83 Вызывает WorklistMap.erase(It)
```

<a id="sym-1936352"></a>

## llvm::InstCombineWorklist::RemoveOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 86 · function

```
Instruction * llvm::InstCombineWorklist::RemoveOne()
```

AST · строки 86–90

```
87 Объявляет — Instruction *I = Worklist.pop_back_val();
88 Вызывает WorklistMap.erase(I)
89 Возвращает I
```

<a id="sym-1936353"></a>

## llvm::InstCombineWorklist::AddUsersToWorkList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 96 · function

```
void llvm::InstCombineWorklist::AddUsersToWorkList(Instruction & I)
```

AST · строки 96–99

```
97 Перебор — for (User *U : I.users())
98   Вызывает Add(cast<Instruction>(U))
```

<a id="sym-1936354"></a>

## llvm::InstCombineWorklist::Zap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/InstCombine/InstCombineWorklist.h, строка 104 · function

```
void llvm::InstCombineWorklist::Zap()
```

AST · строки 104–109

```
105 Вызывает assert(WorklistMap.empty() && "Worklist empty, but map not?")
108 Вызывает WorklistMap.clear()
```

<a id="sym-1936355"></a>

## getDFSanArgTLSPtrForJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 21 · function

```
void * getDFSanArgTLSPtrForJIT()
```

AST · строки 21–25

```
22 Объявляет — extern __thread __attribute__((tls_model("initial-exec"))) void *__dfsan_arg_tls;
24 Возвращает (void *)&__dfsan_arg_tls
```

<a id="sym-1936356"></a>

## getDFSanRetValTLSPtrForJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 27 · function

```
void * getDFSanRetValTLSPtrForJIT()
```

AST · строки 27–31

```
28 Объявляет — extern __thread __attribute__((tls_model("initial-exec"))) void *__dfsan_retval_tls;
30 Возвращает (void *)&__dfsan_retval_tls
```

<a id="sym-1936357"></a>

## llvm::GCOVOptions::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 41 · prototype

```
GCOVOptions llvm::GCOVOptions::getDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936358"></a>

## llvm::createGCOVProfilerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 68 · prototype

```
ModulePass * llvm::createGCOVProfilerPass(const GCOVOptions & Options=GCOVOptions::getDefault ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1936359"></a>

## llvm::InstrProfOptions::InstrProfOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 73 · function

```
llvm::InstrProfOptions::InstrProfOptions()
```

AST · строки 73–73

```
73 Инициализирует — : NoRedZone(false)
73 Пустое тело функции.
```

<a id="sym-1936360"></a>

## llvm::createInstrProfilingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 83 · prototype

```
ModulePass * llvm::createInstrProfilingPass(const InstrProfOptions & Options=InstrProfOptions ())
```

Комментарий исходника

```
Insert frontend instrumentation based profiling.
```

<a id="sym-1936361"></a>

## llvm::createAddressSanitizerFunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 87 · prototype

```
FunctionPass * llvm::createAddressSanitizerFunctionPass(bool CompileKernel=false)
```

Комментарий исходника

```
Insert AddressSanitizer (address sanity checking) instrumentation
```

<a id="sym-1936362"></a>

## llvm::createAddressSanitizerModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 88 · prototype

```
ModulePass * llvm::createAddressSanitizerModulePass(bool CompileKernel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936363"></a>

## llvm::createMemorySanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 91 · prototype

```
FunctionPass * llvm::createMemorySanitizerPass(int TrackOrigins=0)
```

Комментарий исходника

```
Insert MemorySanitizer instrumentation (detection of uninitialized reads)
```

<a id="sym-1936364"></a>

## llvm::createThreadSanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 94 · prototype

```
FunctionPass * llvm::createThreadSanitizerPass()
```

Комментарий исходника

```
Insert ThreadSanitizer (race detection) instrumentation
```

<a id="sym-1936365"></a>

## llvm::createDataFlowSanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 97 · prototype

```
ModulePass * llvm::createDataFlowSanitizerPass(const std::vector<std::string> & ABIListFiles=std::vector<std::string> (),void * (* getArgTLS)()=nullptr,void * (* getRetValTLS)()=nullptr)
```

Комментарий исходника

```
Insert DataFlowSanitizer (dynamic data flow analysis) instrumentation
```

<a id="sym-1936366"></a>

## llvm::SanitizerCoverageOptions::SanitizerCoverageOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 103 · function

```
llvm::SanitizerCoverageOptions::SanitizerCoverageOptions()
```

AST · строки 103–105

```
104 Инициализирует — : CoverageType(SCK_None), IndirectCalls(false), TraceBB(false), TraceCmp(false), Use8bitCounters(false)
105 Пустое тело функции.
```

<a id="sym-1936367"></a>

## llvm::createSanitizerCoverageModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 120 · prototype

```
ModulePass * llvm::createSanitizerCoverageModulePass(const SanitizerCoverageOptions & Options=SanitizerCoverageOptions ())
```

Комментарий исходника

```
Insert SanitizerCoverage instrumentation.
```

<a id="sym-1936368"></a>

## llvm::createDataFlowSanitizerPassForJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 124 · function

```
ModulePass * llvm::createDataFlowSanitizerPassForJIT(const std::vector<std::string> & ABIListFiles=std::vector<std::string> ())
```

Возвращает результат createDataFlowSanitizerPass с аргументами ABIListFiles, getDFSanArgTLSPtrForJIT, getDFSanRetValTLSPtrForJIT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–128

```
126 Возвращает createDataFlowSanitizerPass(ABIListFiles, getDFSanArgTLSPtrForJIT, getDFSanRetValTLSPtrForJIT)
```

<a id="sym-1936369"></a>

## llvm::createBoundsCheckingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 133 · prototype

```
FunctionPass * llvm::createBoundsCheckingPass()
```

Комментарий исходника

```
BoundsChecking - This pass instruments the code to perform run-time bounds
checking on loads, stores, and other memory intrinsics.
```

<a id="sym-1936370"></a>

## llvm::createSafeStackPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Instrumentation.h, строка 137 · prototype

```
FunctionPass * llvm::createSafeStackPass()
```

Комментарий исходника

```
\brief This pass splits the stack into a safe stack and an unsafe stack to
protect against stack-based overflow vulnerabilities.
```

<a id="sym-1936371"></a>

## llvm::createObjCARCAPElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/ObjCARC.h, строка 26 · prototype

```
Pass * llvm::createObjCARCAPElimPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ObjCARCAPElim - ObjC ARC autorelease pool elimination.
```

<a id="sym-1936372"></a>

## llvm::createObjCARCExpandPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/ObjCARC.h, строка 32 · prototype

```
Pass * llvm::createObjCARCExpandPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ObjCARCExpand - ObjC ARC preliminary simplifications.
```

<a id="sym-1936373"></a>

## llvm::createObjCARCContractPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/ObjCARC.h, строка 38 · prototype

```
Pass * llvm::createObjCARCContractPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ObjCARCContract - Late ObjC ARC cleanups.
```

<a id="sym-1936374"></a>

## llvm::createObjCARCOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/ObjCARC.h, строка 44 · prototype

```
Pass * llvm::createObjCARCOptPass()
```

Комментарий исходника

```
//


ObjCARCOpt - ObjC ARC optimization.
```

<a id="sym-1936375"></a>

## llvm::createConstantPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 39 · prototype

```
FunctionPass * llvm::createConstantPropagationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ConstantPropagation - A worklist driven constant propagation pass
```

<a id="sym-1936376"></a>

## llvm::createAlignmentFromAssumptionsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 46 · prototype

```
FunctionPass * llvm::createAlignmentFromAssumptionsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

AlignmentFromAssumptions - Use assume intrinsics to set load/store
alignments.
```

<a id="sym-1936377"></a>

## llvm::createSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 52 · prototype

```
FunctionPass * llvm::createSCCPPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

SCCP - Sparse conditional constant propagation.
```

<a id="sym-1936378"></a>

## llvm::createDeadInstEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 60 · prototype

```
Pass * llvm::createDeadInstEliminationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

DeadInstElimination - This pass quickly removes trivially dead instructions
without modifying the CFG of the function.  It is a BasicBlockPass, so it
runs efficiently when queued next to other BasicBlockPass's.
```

<a id="sym-1936379"></a>

## llvm::createDeadCodeEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 69 · prototype

```
FunctionPass * llvm::createDeadCodeEliminationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

DeadCodeElimination - This pass is more powerful than DeadInstElimination,
because it is worklist driven that can potentially revisit instructions when
their other instructions become dead, to eliminate chains of dead
computations.
```

<a id="sym-1936380"></a>

## llvm::createDeadStoreEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 76 · prototype

```
FunctionPass * llvm::createDeadStoreEliminationPass(unsigned ScanLimit=0)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

DeadStoreElimination - This pass deletes stores that are post-dominated by
must-aliased stores and are not loaded used between the stores.
```

<a id="sym-1936381"></a>

## llvm::createAggressiveDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 84 · prototype

```
FunctionPass * llvm::createAggressiveDCEPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

AggressiveDCE - This pass uses the SSA based Aggressive DCE algorithm.  This
algorithm assumes instructions are dead until proven otherwise, which makes
it more successful are removing non-obviously dead instructions.
```

<a id="sym-1936382"></a>

## llvm::createBitTrackingDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 91 · prototype

```
FunctionPass * llvm::createBitTrackingDCEPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

BitTrackingDCE - This pass uses a bit-tracking DCE algorithm in order to
remove computations of dead bits.
```

<a id="sym-1936383"></a>

## llvm::createSROAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 97 · prototype

```
FunctionPass * llvm::createSROAPass(bool RequiresDomTree=true,bool SkipHLSLMat=true)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

SROA - Replace aggregates or pieces of aggregates with scalar SSA values.
```

<a id="sym-1936384"></a>

## llvm::createScalarReplAggregatesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 105 · prototype

```
FunctionPass * llvm::createScalarReplAggregatesPass(signed Threshold=-1,bool UseDomTree=true,signed StructMemberThreshold=-1,signed ArrayElementThreshold=-1,signed ScalarLoadThreshold=-1)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ScalarReplAggregates - Break up alloca's of aggregates into multiple allocas
if possible.
```

<a id="sym-1936385"></a>

## llvm::createHLExpandStoreIntrinsicsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 111 · prototype

```
FunctionPass * llvm::createHLExpandStoreIntrinsicsPass()
```

Комментарий исходника

```
HLSL Change Begins
```

<a id="sym-1936386"></a>

## llvm::initializeHLExpandStoreIntrinsicsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 112 · prototype

```
void llvm::initializeHLExpandStoreIntrinsicsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936387"></a>

## llvm::createSROA_Parameter_HLSL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 119 · prototype

```
ModulePass * llvm::createSROA_Parameter_HLSL()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ScalarReplAggregatesHLSL - Break up argument's of aggregates into multiple arguments
for hlsl. Array will not change, all structures will be broken up.
```

<a id="sym-1936388"></a>

## llvm::initializeSROA_Parameter_HLSLPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 120 · prototype

```
void llvm::initializeSROA_Parameter_HLSLPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936389"></a>

## llvm::createDxilFixConstArrayInitializerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 126 · prototype

```
Pass * llvm::createDxilFixConstArrayInitializerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

Cleans up constant stores that didn't get a chance to be turned into initializers
```

<a id="sym-1936390"></a>

## llvm::initializeDxilFixConstArrayInitializerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 127 · prototype

```
void llvm::initializeDxilFixConstArrayInitializerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936391"></a>

## llvm::createDxilConditionalMem2RegPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 129 · prototype

```
Pass * llvm::createDxilConditionalMem2RegPass(bool NoOpt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936392"></a>

## llvm::initializeDxilConditionalMem2RegPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 130 · prototype

```
void llvm::initializeDxilConditionalMem2RegPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936393"></a>

## llvm::createDxilLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 132 · prototype

```
Pass * llvm::createDxilLoopUnrollPass(unsigned MaxIterationAttempt,bool OnlyWarnOnFail,bool StructurizeLoopExits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936394"></a>

## llvm::initializeDxilLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 133 · prototype

```
void llvm::initializeDxilLoopUnrollPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936395"></a>

## llvm::createDxilEraseDeadRegionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 135 · prototype

```
Pass * llvm::createDxilEraseDeadRegionPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936396"></a>

## llvm::initializeDxilEraseDeadRegionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 136 · prototype

```
void llvm::initializeDxilEraseDeadRegionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936397"></a>

## llvm::createDxilEliminateVectorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 138 · prototype

```
Pass * llvm::createDxilEliminateVectorPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936398"></a>

## llvm::initializeDxilEliminateVectorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 139 · prototype

```
void llvm::initializeDxilEliminateVectorPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936399"></a>

## llvm::createDxilInsertPreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 141 · prototype

```
Pass * llvm::createDxilInsertPreservesPass(bool AllowPreserves)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936400"></a>

## llvm::initializeDxilInsertPreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 142 · prototype

```
void llvm::initializeDxilInsertPreservesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936401"></a>

## llvm::createDxilFinalizePreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 144 · prototype

```
Pass * llvm::createDxilFinalizePreservesPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936402"></a>

## llvm::initializeDxilFinalizePreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 145 · prototype

```
void llvm::initializeDxilFinalizePreservesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936403"></a>

## llvm::createDxilReinsertNopsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 147 · prototype

```
Pass * llvm::createDxilReinsertNopsPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936404"></a>

## llvm::initializeDxilReinsertNopsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 148 · prototype

```
void llvm::initializeDxilReinsertNopsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936405"></a>

## llvm::createDxilPreserveToSelectPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 150 · prototype

```
Pass * llvm::createDxilPreserveToSelectPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936406"></a>

## llvm::initializeDxilPreserveToSelectPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 151 · prototype

```
void llvm::initializeDxilPreserveToSelectPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936407"></a>

## llvm::createDxilRemoveDeadBlocksPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 153 · prototype

```
Pass * llvm::createDxilRemoveDeadBlocksPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936408"></a>

## llvm::initializeDxilRemoveDeadBlocksPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 154 · prototype

```
void llvm::initializeDxilRemoveDeadBlocksPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936409"></a>

## llvm::initializeDxilRewriteOutputArgDebugInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 156 · prototype

```
void llvm::initializeDxilRewriteOutputArgDebugInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936410"></a>

## llvm::createDxilRewriteOutputArgDebugInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 157 · prototype

```
Pass * llvm::createDxilRewriteOutputArgDebugInfoPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936411"></a>

## llvm::createLowerStaticGlobalIntoAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 164 · prototype

```
ModulePass * llvm::createLowerStaticGlobalIntoAlloca()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LowerStaticGlobalIntoAlloca. Replace static globals with alloca if only used
in one function.
```

<a id="sym-1936412"></a>

## llvm::initializeLowerStaticGlobalIntoAllocaPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 165 · prototype

```
void llvm::initializeLowerStaticGlobalIntoAllocaPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936413"></a>

## llvm::createDynamicIndexingVectorToArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 172 · prototype

```
ModulePass * llvm::createDynamicIndexingVectorToArrayPass(bool ReplaceAllVector=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

DynamicIndexingVectorToArray
Replace vector with array if it has dynamic indexing.
```

<a id="sym-1936414"></a>

## llvm::initializeDynamicIndexingVectorToArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 173 · prototype

```
void llvm::initializeDynamicIndexingVectorToArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936415"></a>

## llvm::createMultiDimArrayToOneDimArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 177 · prototype

```
ModulePass * llvm::createMultiDimArrayToOneDimArrayPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
Flatten multi dim array into 1 dim.
```

<a id="sym-1936416"></a>

## llvm::initializeMultiDimArrayToOneDimArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 178 · prototype

```
void llvm::initializeMultiDimArrayToOneDimArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936417"></a>

## llvm::createResourceToHandlePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 182 · prototype

```
ModulePass * llvm::createResourceToHandlePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
Flatten resource into handle.
```

<a id="sym-1936418"></a>

## llvm::initializeResourceToHandlePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 183 · prototype

```
void llvm::initializeResourceToHandlePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936419"></a>

## llvm::createLowerWaveMatTypePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 187 · prototype

```
ModulePass * llvm::createLowerWaveMatTypePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
Flatten resource into handle.
```

<a id="sym-1936420"></a>

## llvm::initializeLowerWaveMatTypePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 188 · prototype

```
void llvm::initializeLowerWaveMatTypePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936421"></a>

## llvm::createHoistConstantArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 194 · prototype

```
ModulePass * llvm::createHoistConstantArrayPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
Hoist a local array initialized with constant values to a global array with
a constant initializer.
```

<a id="sym-1936422"></a>

## llvm::initializeHoistConstantArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 195 · prototype

```
void llvm::initializeHoistConstantArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936423"></a>

## llvm::createInductiveRangeCheckEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 203 · prototype

```
Pass * llvm::createInductiveRangeCheckEliminationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

InductiveRangeCheckElimination - Transform loops to elide range checks on
linear functions of the induction variable.
```

<a id="sym-1936424"></a>

## llvm::createIndVarSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 210 · prototype

```
Pass * llvm::createIndVarSimplifyPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

InductionVariableSimplify - Transform induction variables in a program to all
use a single canonical induction variable per loop.
```

<a id="sym-1936425"></a>

## llvm::createInstructionCombiningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 224 · prototype

```
FunctionPass * llvm::createInstructionCombiningPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

InstructionCombining - Combine instructions to form fewer, simple
instructions. This pass does not modify the CFG, and has a tendency to make
instructions dead, so a subsequent DCE pass is useful.

This pass combines things like:
%Y = add int 1, %X
%Z = add int 1, %Y
into:
%Z = add int 2, %X
```

<a id="sym-1936426"></a>

## llvm::createInstructionCombiningPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 225 · prototype

```
FunctionPass * llvm::createInstructionCombiningPass(bool HLSLSkipSinkSelect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936427"></a>

## llvm::createLICMPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 231 · prototype

```
Pass * llvm::createLICMPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LICM - This pass is a loop invariant code motion and memory promotion pass.
```

<a id="sym-1936428"></a>

## llvm::createLoopInterchangePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 238 · prototype

```
Pass * llvm::createLoopInterchangePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopInterchange - This pass interchanges loops to provide a more
cache-friendly memory access patterns.
```

<a id="sym-1936429"></a>

## llvm::createLoopStrengthReducePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 245 · prototype

```
Pass * llvm::createLoopStrengthReducePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopStrengthReduce - This pass is strength reduces GEP instructions that use
a loop's canonical induction variable as one of their indices.
```

<a id="sym-1936430"></a>

## llvm::createGlobalMergePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 253 · prototype

```
Pass * llvm::createGlobalMergePass(const TargetMachine * TM,unsigned MaximalOffset,bool OnlyOptimizeForSize=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

GlobalMerge - This pass merges internal (by default) globals into structs
to enable reuse of a base pointer by indexed addressing modes.
It can also be configured to focus on size optimizations only.
```

<a id="sym-1936431"></a>

## llvm::createLoopUnswitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 260 · prototype

```
Pass * llvm::createLoopUnswitchPass(bool OptimizeForSize=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopUnswitch - This pass is a simple loop unswitching pass.
```

<a id="sym-1936432"></a>

## llvm::createLoopInstSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 266 · prototype

```
Pass * llvm::createLoopInstSimplifyPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopInstSimplify - This pass simplifies instructions in a loop's body.
```

<a id="sym-1936433"></a>

## llvm::createLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 272 · prototype

```
Pass * llvm::createLoopUnrollPass(int Threshold=-1,int Count=-1,int AllowPartial=-1,int Runtime=-1,bool StructurizeLoopExits=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopUnroll - This pass is a simple loop unrolling pass.
```

<a id="sym-1936434"></a>

## llvm::createSimpleLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 277 · prototype

```
Pass * llvm::createSimpleLoopUnrollPass()
```

Комментарий исходника

```
Create an unrolling pass for full unrolling only.
```

<a id="sym-1936435"></a>

## llvm::createLoopRerollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 283 · prototype

```
Pass * llvm::createLoopRerollPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopReroll - This pass is a simple loop rerolling pass.
```

<a id="sym-1936436"></a>

## llvm::createLoopRotatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 289 · prototype

```
Pass * llvm::createLoopRotatePass(int MaxHeaderSize=-1)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopRotate - This pass is a simple loop rotating pass.
```

<a id="sym-1936437"></a>

## llvm::createLoopIdiomPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 295 · prototype

```
Pass * llvm::createLoopIdiomPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopIdiom - This pass recognizes and replaces idioms in loops.
```

<a id="sym-1936438"></a>

## llvm::createPromoteMemoryToRegisterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 309 · prototype

```
FunctionPass * llvm::createPromoteMemoryToRegisterPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

PromoteMemoryToRegister - This pass is used to promote memory references to
be register references. A simple example of the transformation performed by
this pass is:

FROM CODE                           TO CODE
%X = alloca i32, i32 1                 ret i32 42
store i32 42, i32 *%X
%Y = load i32* %X
ret i32 %Y
```

<a id="sym-1936439"></a>

## llvm::createDemoteRegisterToMemoryPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 317 · prototype

```
FunctionPass * llvm::createDemoteRegisterToMemoryPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

DemoteRegisterToMemoryPass - This pass is used to demote registers to memory
references. In basically undoes the PromoteMemoryToRegister pass to make cfg
hacking easier.
```

<a id="sym-1936440"></a>

## llvm::createDemoteRegisterToMemoryHlslPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 322 · prototype

```
FunctionPass * llvm::createDemoteRegisterToMemoryHlslPass()
```

Комментарий исходника

```
HLSL Change start
Relaxed version (for HLSL usage).
```

<a id="sym-1936441"></a>

## llvm::createReassociatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 333 · prototype

```
FunctionPass * llvm::createReassociatePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

Reassociate - This pass reassociates commutative expressions in an order that
is designed to promote better constant propagation, GCSE, LICM, PRE...

For example:  4 + (x + 5)  ->  x + (4 + 5)
```

<a id="sym-1936442"></a>

## llvm::createJumpThreadingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 341 · prototype

```
FunctionPass * llvm::createJumpThreadingPass(int Threshold=-1)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

JumpThreading - Thread control through mult-pred/multi-succ blocks where some
preds always go to some succ. Thresholds other than minus one override the
internal BB duplication default threshold.
```

<a id="sym-1936443"></a>

## llvm::createCFGSimplificationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 348 · prototype

```
FunctionPass * llvm::createCFGSimplificationPass(int Threshold=-1,std::function<bool (const Function &)> Ftor=nullptr)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

CFGSimplification - Merge basic blocks, eliminate unreachable blocks,
simplify terminator instructions, etc...
```

<a id="sym-1936444"></a>

## llvm::createFlattenCFGPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 356 · prototype

```
FunctionPass * llvm::createFlattenCFGPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

FlattenCFG - flatten CFG, reduce number of conditional branches by using
parallel-and and parallel-or mode, etc...
```

<a id="sym-1936445"></a>

## llvm::createStructurizeCFGPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 362 · prototype

```
Pass * llvm::createStructurizeCFGPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

CFG Structurization - Remove irreducible control flow
```

<a id="sym-1936446"></a>

## llvm::createBreakCriticalEdgesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 375 · prototype

```
FunctionPass * llvm::createBreakCriticalEdgesPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

BreakCriticalEdges - Break all of the critical edges in the CFG by inserting
a dummy basic block. This pass may be "required" by passes that cannot deal
with critical edges. For this usage, a pass must call:

AU.addRequiredID(BreakCriticalEdgesID);

This pass obviously invalidates the CFG, but can update forward dominator
(set, immediate dominators, tree, and frontier) information.
```

<a id="sym-1936447"></a>

## llvm::createLoopSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 386 · prototype

```
Pass * llvm::createLoopSimplifyPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopSimplify - Insert Pre-header blocks into the CFG for every function in
the module.  This pass updates dominator information, loop information, and
does not add critical edges to the CFG.

AU.addRequiredID(LoopSimplifyID);
```

<a id="sym-1936448"></a>

## llvm::createTailCallEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 394 · prototype

```
FunctionPass * llvm::createTailCallEliminationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

TailCallElimination - This pass eliminates call instructions to the current
function which occur immediately before return instructions.
```

<a id="sym-1936449"></a>

## llvm::createLowerSwitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 401 · prototype

```
FunctionPass * llvm::createLowerSwitchPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LowerSwitch - This pass converts SwitchInst instructions into a sequence of
chained binary branch instructions.
```

<a id="sym-1936450"></a>

## llvm::createLowerInvokePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 409 · prototype

```
FunctionPass * llvm::createLowerInvokePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LowerInvoke - This pass removes invoke instructions, converting them to call
instructions.
```

<a id="sym-1936451"></a>

## llvm::createLCSSAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 417 · prototype

```
Pass * llvm::createLCSSAPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LCSSA - This pass inserts phi nodes at loop boundaries to simplify other loop
optimizations.
```

<a id="sym-1936452"></a>

## llvm::createEarlyCSEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 425 · prototype

```
FunctionPass * llvm::createEarlyCSEPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

EarlyCSE - This pass performs a simple and fast CSE pass over the dominator
tree.
```

<a id="sym-1936453"></a>

## llvm::createMergedLoadStoreMotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 432 · prototype

```
FunctionPass * llvm::createMergedLoadStoreMotionPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

MergedLoadStoreMotion - This pass merges loads and stores in diamonds. Loads
are hoisted into the header, while stores sink into the footer.
```

<a id="sym-1936454"></a>

## llvm::createGVNPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 439 · prototype

```
FunctionPass * llvm::createGVNPass(bool NoLoads=false)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

GVN - This pass performs global value numbering and redundant load
elimination cotemporaneously.
```

<a id="sym-1936455"></a>

## llvm::createMemCpyOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 446 · prototype

```
FunctionPass * llvm::createMemCpyOptPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

MemCpyOpt - This pass performs optimizations related to eliminating memcpy
calls and/or combining multiple stores into memset's.
```

<a id="sym-1936456"></a>

## llvm::createLoopDeletionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 453 · prototype

```
Pass * llvm::createLoopDeletionPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopDeletion - This pass performs DCE of non-infinite loops that it
can prove are dead.
```

<a id="sym-1936457"></a>

## llvm::createConstantHoistingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 459 · prototype

```
FunctionPass * llvm::createConstantHoistingPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ConstantHoisting - This pass prepares a function for expensive constants.
```

<a id="sym-1936458"></a>

## llvm::createInstructionNamerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 465 · prototype

```
FunctionPass * llvm::createInstructionNamerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

InstructionNamer - Give any unnamed non-void instructions "tmp" names.
```

<a id="sym-1936459"></a>

## llvm::createSinkingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 472 · prototype

```
FunctionPass * llvm::createSinkingPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

Sink - Code Sinking
```

<a id="sym-1936460"></a>

## llvm::createLowerAtomicPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 478 · prototype

```
Pass * llvm::createLowerAtomicPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LowerAtomic - Lower atomic intrinsics to non-atomic form
```

<a id="sym-1936461"></a>

## llvm::createCorrelatedValuePropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 484 · prototype

```
Pass * llvm::createCorrelatedValuePropagationPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ValuePropagation - Propagate CFG-derived value information
```

<a id="sym-1936462"></a>

## llvm::createInstructionSimplifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 490 · prototype

```
FunctionPass * llvm::createInstructionSimplifierPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

InstructionSimplifier - Remove redundant instructions.
```

<a id="sym-1936463"></a>

## llvm::createLowerExpectIntrinsicPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 497 · prototype

```
FunctionPass * llvm::createLowerExpectIntrinsicPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LowerExpectIntrinsics - Removes llvm.expect intrinsics and creates
"block_weights" metadata.
```

<a id="sym-1936464"></a>

## llvm::createPartiallyInlineLibCallsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 504 · prototype

```
FunctionPass * llvm::createPartiallyInlineLibCallsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

PartiallyInlineLibCalls - Tries to inline the fast path of library
calls such as sqrt.
```

<a id="sym-1936465"></a>

## llvm::createSampleProfileLoaderPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 510 · prototype

```
FunctionPass * llvm::createSampleProfileLoaderPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

SampleProfilePass - Loads sample profile data from disk and generates
IR metadata to reflect the profile.
```

<a id="sym-1936466"></a>

## llvm::createSampleProfileLoaderPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 511 · prototype

```
FunctionPass * llvm::createSampleProfileLoaderPass(StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936467"></a>

## llvm::createScalarizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 517 · prototype

```
FunctionPass * llvm::createScalarizerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

ScalarizerPass - Converts vector operations into scalar operations
```

<a id="sym-1936468"></a>

## llvm::createScalarizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 518 · prototype

```
FunctionPass * llvm::createScalarizerPass(bool NoOpt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936469"></a>

## llvm::createAddDiscriminatorsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 523 · prototype

```
FunctionPass * llvm::createAddDiscriminatorsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

AddDiscriminators - Add DWARF path discriminators to the IR.
```

<a id="sym-1936470"></a>

## llvm::createSeparateConstOffsetFromGEPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 530 · prototype

```
FunctionPass * llvm::createSeparateConstOffsetFromGEPPass(const TargetMachine * TM=nullptr,bool LowerGEP=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936471"></a>

## llvm::createSpeculativeExecutionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 538 · prototype

```
FunctionPass * llvm::createSpeculativeExecutionPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

SpeculativeExecution - Aggressively hoist instructions to enable
speculative execution on targets where branches are expensive.
```

<a id="sym-1936472"></a>

## llvm::createLoadCombinePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 544 · prototype

```
BasicBlockPass * llvm::createLoadCombinePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoadCombine - Combine loads into bigger loads.
```

<a id="sym-1936473"></a>

## llvm::createStraightLineStrengthReducePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 551 · prototype

```
FunctionPass * llvm::createStraightLineStrengthReducePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

StraightLineStrengthReduce - This pass strength-reduces some certain
instruction patterns in straight-line code.
```

<a id="sym-1936474"></a>

## llvm::createPlaceSafepointsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 561 · prototype

```
FunctionPass * llvm::createPlaceSafepointsPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

PlaceSafepoints - Rewrite any IR calls to gc.statepoints and insert any
safepoint polls (method entry, backedge) that might be required.  This pass
does not generate explicit relocation sequences - that's handled by
RewriteStatepointsForGC which can be run at an arbitrary point in the pass
order following this pass.
```

<a id="sym-1936475"></a>

## llvm::createRewriteStatepointsForGCPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 568 · prototype

```
ModulePass * llvm::createRewriteStatepointsForGCPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

RewriteStatepointsForGC - Rewrite any gc.statepoints which do not yet have
explicit relocations to include explicit relocations.
```

<a id="sym-1936476"></a>

## llvm::createFloat2IntPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 574 · prototype

```
FunctionPass * llvm::createFloat2IntPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

Float2Int - Demote floats to ints where possible.
```

<a id="sym-1936477"></a>

## llvm::createNaryReassociatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 580 · prototype

```
FunctionPass * llvm::createNaryReassociatePass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

NaryReassociate - Simplify n-ary operations by reassociation.
```

<a id="sym-1936478"></a>

## llvm::createLoopDistributePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar.h, строка 586 · prototype

```
FunctionPass * llvm::createLoopDistributePass()
```

Комментарий исходника

```
//


LoopDistribute - Distribute loops.
```

<a id="sym-1936479"></a>

## llvm::EarlyCSEPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/EarlyCSE.h, строка 31 · function

```
StringRef llvm::EarlyCSEPass::name()
```

AST · строки 31–31

```
31 Возвращает "EarlyCSEPass"
```

<a id="sym-1936480"></a>

## llvm::EarlyCSEPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/EarlyCSE.h, строка 34 · prototype

```
PreservedAnalyses llvm::EarlyCSEPass::run(Function & F,AnalysisManager<Function> * AM)
```

Комментарий исходника

```
\brief Run the pass over the function.
```

<a id="sym-1936481"></a>

## llvm::LowerExpectIntrinsicPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/LowerExpectIntrinsic.h, строка 26 · function

```
StringRef llvm::LowerExpectIntrinsicPass::name()
```

AST · строки 26–26

```
26 Возвращает "LowerExpectIntrinsicPass"
```

<a id="sym-1936482"></a>

## llvm::LowerExpectIntrinsicPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/LowerExpectIntrinsic.h, строка 35 · prototype

```
PreservedAnalyses llvm::LowerExpectIntrinsicPass::run(Function & F)
```

Комментарий исходника

```
\brief Run the pass over the function.

This will lower all of th expect intrinsic calls in this function into
branch weight metadata. That metadata will subsequently feed the analysis
of the probabilities and frequencies of the CFG. After running this pass,
no more expect intrinsics remain, allowing the rest of the optimizer to
ignore them.
```

<a id="sym-1936483"></a>

## llvm::SimplifyCFGPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/SimplifyCFG.h, строка 32 · function

```
StringRef llvm::SimplifyCFGPass::name()
```

AST · строки 32–32

```
32 Возвращает "SimplifyCFGPass"
```

<a id="sym-1936484"></a>

## llvm::SimplifyCFGPass::SimplifyCFGPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/SimplifyCFG.h, строка 35 · prototype

```
llvm::SimplifyCFGPass::SimplifyCFGPass()
```

Комментарий исходника

```
\brief Construct a pass with the default thresholds.
```

<a id="sym-1936485"></a>

## llvm::SimplifyCFGPass::SimplifyCFGPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/SimplifyCFG.h, строка 38 · prototype

```
llvm::SimplifyCFGPass::SimplifyCFGPass(int BonusInstThreshold)
```

Комментарий исходника

```
\brief Construct a pass with a specific bonus threshold.
```

<a id="sym-1936486"></a>

## llvm::SimplifyCFGPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Scalar/SimplifyCFG.h, строка 41 · prototype

```
PreservedAnalyses llvm::SimplifyCFGPass::run(Function & F,AnalysisManager<Function> * AM)
```

Комментарий исходника

```
\brief Run the pass over the function.
```

<a id="sym-1936487"></a>

## llvm::ComputeASanStackFrameLayout

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ASanStackFrameLayout.h, строка 50 · prototype

```
void llvm::ComputeASanStackFrameLayout(SmallVectorImpl<ASanStackVariableDescription> & Vars,size_t Granularity,size_t MinHeaderSize,ASanStackFrameLayout * Layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936488"></a>

## llvm::DeleteDeadBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 37 · prototype

```
void llvm::DeleteDeadBlock(BasicBlock * BB)
```

Комментарий исходника

```
DeleteDeadBlock - Delete the specified block, which must have no
predecessors.
```

<a id="sym-1936489"></a>

## llvm::FoldSingleEntryPHINodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 43 · prototype

```
void llvm::FoldSingleEntryPHINodes(BasicBlock * BB,AliasAnalysis * AA=nullptr,MemoryDependenceAnalysis * MemDep=nullptr)
```

Комментарий исходника

```
FoldSingleEntryPHINodes - We know that BB has one predecessor.  If there are
any single-entry PHI nodes in it, fold them away.  This handles the case
when all entries to the PHI nodes in a block are guaranteed equal, such as
when the block has exactly one predecessor.
```

<a id="sym-1936490"></a>

## llvm::DeleteDeadPHIs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 51 · prototype

```
bool llvm::DeleteDeadPHIs(BasicBlock * BB,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
DeleteDeadPHIs - Examine each PHI in the given block and delete it if it
is dead. Also recursively delete any operands that become dead as
a result. This includes tracing the def-use list from the PHI to see if
it is ultimately unused or if it reaches an unused cycle. Return true
if any PHIs were deleted.
```

<a id="sym-1936491"></a>

## llvm::MergeBlockIntoPredecessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 55 · prototype

```
bool llvm::MergeBlockIntoPredecessor(BasicBlock * BB,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr,AliasAnalysis * AA=nullptr,MemoryDependenceAnalysis * MemDep=nullptr)
```

Комментарий исходника

```
MergeBlockIntoPredecessor - Attempts to merge a block into its predecessor,
if possible.  The return value indicates success or failure.
```

<a id="sym-1936492"></a>

## llvm::ReplaceInstWithValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 63 · prototype

```
void llvm::ReplaceInstWithValue(BasicBlock::InstListType & BIL,BasicBlock::iterator & BI,Value * V)
```

Комментарий исходника

```
ReplaceInstWithValue - Replace all uses of an instruction (specified by BI)
with a value, then remove and delete the original instruction.
```

<a id="sym-1936493"></a>

## llvm::ReplaceInstWithInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 71 · prototype

```
void llvm::ReplaceInstWithInst(BasicBlock::InstListType & BIL,BasicBlock::iterator & BI,Instruction * I)
```

Комментарий исходника

```
ReplaceInstWithInst - Replace the instruction specified by BI with the
instruction specified by I. Copies DebugLoc from BI to I, if I doesn't
already have a DebugLoc. The original instruction is deleted and BI is
updated to point to the new instruction.
```

<a id="sym-1936494"></a>

## llvm::ReplaceInstWithInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 78 · prototype

```
void llvm::ReplaceInstWithInst(Instruction * From,Instruction * To)
```

Комментарий исходника

```
ReplaceInstWithInst - Replace the instruction specified by From with the
instruction specified by To. Copies DebugLoc from BI to I, if I doesn't
already have a DebugLoc.
```

<a id="sym-1936495"></a>

## llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 92 · function

```
llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions()
```

AST · строки 92–94

```
93 Инициализирует — : AA(nullptr), DT(nullptr), LI(nullptr), MergeIdenticalEdges(false), DontDeleteUselessPHIs(false), PreserveLCSSA(false)
94 Пустое тело функции.
```

<a id="sym-1936496"></a>

## llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 97 · function

```
llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions(AliasAnalysis * AA,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr)
```

AST · строки 97–100

```
99 Инициализирует — : AA(AA), DT(DT), LI(LI), MergeIdenticalEdges(false), DontDeleteUselessPHIs(false), PreserveLCSSA(false)
100 Пустое тело функции.
```

<a id="sym-1936497"></a>

## llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 104 · function

```
llvm::CriticalEdgeSplittingOptions::CriticalEdgeSplittingOptions(DominatorTree * DT,LoopInfo * LI)
```

AST · строки 104–106

```
105 Инициализирует — : AA(nullptr), DT(DT), LI(LI), MergeIdenticalEdges(false), DontDeleteUselessPHIs(false), PreserveLCSSA(false)
106 Пустое тело функции.
```

<a id="sym-1936498"></a>

## llvm::CriticalEdgeSplittingOptions::setMergeIdenticalEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 108 · function

```
CriticalEdgeSplittingOptions & llvm::CriticalEdgeSplittingOptions::setMergeIdenticalEdges()
```

Границы Ctags · строки 108–111

```
109 Записывает в MergeIdenticalEdges значение true
110 Возвращает *this
```

<a id="sym-1936499"></a>

## llvm::CriticalEdgeSplittingOptions::setDontDeleteUselessPHIs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 113 · function

```
CriticalEdgeSplittingOptions & llvm::CriticalEdgeSplittingOptions::setDontDeleteUselessPHIs()
```

Границы Ctags · строки 113–116

```
114 Записывает в DontDeleteUselessPHIs значение true
115 Возвращает *this
```

<a id="sym-1936500"></a>

## llvm::CriticalEdgeSplittingOptions::setPreserveLCSSA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 118 · function

```
CriticalEdgeSplittingOptions & llvm::CriticalEdgeSplittingOptions::setPreserveLCSSA()
```

Границы Ctags · строки 118–121

```
119 Записывает в PreserveLCSSA значение true
120 Возвращает *this
```

<a id="sym-1936501"></a>

## llvm::SplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 142 · prototype

```
BasicBlock * llvm::SplitCriticalEdge(TerminatorInst * TI,unsigned SuccNum,const CriticalEdgeSplittingOptions & Options=CriticalEdgeSplittingOptions ())
```

Комментарий исходника

```
SplitCriticalEdge - If this edge is a critical edge, insert a new node to
split the critical edge.  This will update the analyses passed in through
the option struct. This returns the new block if the edge was split, null
otherwise.

If MergeIdenticalEdges in the options struct is true (not the default),
*all* edges from TI to the specified successor will be merged into the same
critical edge block. This is most commonly interesting with switch
instructions, which may have many edges to any one destination.  This
ensures that all edges to that dest go to one block instead of each going
to a different block, but isn't the standard definition of a "critical
edge".

It is invalid to call this function on a critical edge that starts at an
IndirectBrInst.  Splitting these edges will almost always create an invalid
program because the address of the new block won't be the one that is jumped
to.
```

<a id="sym-1936502"></a>

## llvm::SplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 147 · function

```
BasicBlock * llvm::SplitCriticalEdge(BasicBlock * BB,succ_iterator SI,const CriticalEdgeSplittingOptions & Options=CriticalEdgeSplittingOptions ())
```

AST · строки 147–152

```
150 Возвращает SplitCriticalEdge(BB->getTerminator(), SI.getSuccessorIndex(), Options)
```

<a id="sym-1936503"></a>

## llvm::SplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 159 · function

```
bool llvm::SplitCriticalEdge(BasicBlock * Succ,pred_iterator PI,const CriticalEdgeSplittingOptions & Options=CriticalEdgeSplittingOptions ())
```

AST · строки 159–168

```
162 Объявляет — bool MadeChange = false;
163 Объявляет — TerminatorInst *TI = (*PI)->getTerminator();
164 Цикл — for (unsigned i = 0, e = TI->getNumSuccessors(); i != e; ++i)
165   Если (TI->getSuccessor(i) == Succ)
166     Обновляет MadeChange операцией |= с !!SplitCriticalEdge(TI, i, Options)
167 Возвращает MadeChange
```

<a id="sym-1936504"></a>

## llvm::SplitCriticalEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 175 · function

```
BasicBlock * llvm::SplitCriticalEdge(BasicBlock * Src,BasicBlock * Dst,const CriticalEdgeSplittingOptions & Options=CriticalEdgeSplittingOptions ())
```

AST · строки 175–186

```
178 Объявляет — TerminatorInst *TI = Src->getTerminator();
179 Объявляет — unsigned i = 0;
180 Цикл с условием — while (1)
181   Вызывает assert(i != TI->getNumSuccessors() && "Edge doesn't exist!")
182   Если (TI->getSuccessor(i) == Dst)
183     Возвращает SplitCriticalEdge(TI, i, Options)
184   Операция — ++i
```

<a id="sym-1936505"></a>

## llvm::SplitAllCriticalEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 191 · prototype

```
unsigned llvm::SplitAllCriticalEdges(Function & F,const CriticalEdgeSplittingOptions & Options=CriticalEdgeSplittingOptions ())
```

Комментарий исходника

```
SplitAllCriticalEdges - Loop over all of the edges in the CFG,
breaking critical edges as they are found.
Returns the number of broken edges.
```

<a id="sym-1936506"></a>

## llvm::SplitEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 196 · prototype

```
BasicBlock * llvm::SplitEdge(BasicBlock * From,BasicBlock * To,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr)
```

Комментарий исходника

```
SplitEdge -  Split the edge connecting specified block.
```

<a id="sym-1936507"></a>

## llvm::SplitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 204 · prototype

```
BasicBlock * llvm::SplitBlock(BasicBlock * Old,Instruction * SplitPt,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr)
```

Комментарий исходника

```
SplitBlock - Split the specified block at the specified instruction - every
thing before SplitPt stays in Old and everything starting with SplitPt moves
to a new block.  The two blocks are joined by an unconditional branch and
the loop info is updated.
```

<a id="sym-1936508"></a>

## llvm::SplitBlockPredecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 223 · prototype

```
BasicBlock * llvm::SplitBlockPredecessors(BasicBlock * BB,ArrayRef<BasicBlock * > Preds,const char * Suffix,AliasAnalysis * AA=nullptr,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr,bool PreserveLCSSA=false)
```

Комментарий исходника

```
SplitBlockPredecessors - This method introduces at least one new basic block
into the function and moves some of the predecessors of BB to be
predecessors of the new block. The new predecessors are indicated by the
Preds array. The new block is given a suffix of 'Suffix'. Returns new basic
block to which predecessors from Preds are now pointing.

If BB is a landingpad block then additional basicblock might be introduced.
It will have Suffix+".split_lp". See SplitLandingPadPredecessors for more
details on this case.

This currently updates the LLVM IR, AliasAnalysis, DominatorTree,
DominanceFrontier, LoopInfo, and LCCSA but no other analyses.
In particular, it does not preserve LoopSimplify (because it's
complicated to handle the case where one of the edges being split
is an exit of a loop with other exits).
```

<a id="sym-1936509"></a>

## llvm::SplitLandingPadPredecessors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 243 · prototype

```
void llvm::SplitLandingPadPredecessors(BasicBlock * OrigBB,ArrayRef<BasicBlock * > Preds,const char * Suffix,const char * Suffix2,SmallVectorImpl<BasicBlock * > & NewBBs,AliasAnalysis * AA=nullptr,DominatorTree * DT=nullptr,LoopInfo * LI=nullptr,bool PreserveLCSSA=false)
```

Комментарий исходника

```
SplitLandingPadPredecessors - This method transforms the landing pad,
OrigBB, by introducing two new basic blocks into the function. One of those
new basic blocks gets the predecessors listed in Preds. The other basic
block gets the remaining predecessors of OrigBB. The landingpad instruction
OrigBB is clone into both of the new basic blocks. The new blocks are given
the suffixes 'Suffix1' and 'Suffix2', and are returned in the NewBBs vector.

This currently updates the LLVM IR, AliasAnalysis, DominatorTree,
DominanceFrontier, LoopInfo, and LCCSA but no other analyses. In particular,
it does not preserve LoopSimplify (because it's complicated to handle the
case where one of the edges being split is an exit of a loop with other
exits).
```

<a id="sym-1936510"></a>

## llvm::FoldReturnIntoUncondBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 257 · prototype

```
ReturnInst * llvm::FoldReturnIntoUncondBranch(ReturnInst * RI,BasicBlock * BB,BasicBlock * Pred)
```

Комментарий исходника

```
FoldReturnIntoUncondBranch - This method duplicates the specified return
instruction into a predecessor which ends in an unconditional branch. If
the return instruction returns a value defined by a PHI, propagate the
right value into the return. It returns the new return instruction in the
predecessor.
```

<a id="sym-1936511"></a>

## llvm::SplitBlockAndInsertIfThen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 281 · prototype

```
TerminatorInst * llvm::SplitBlockAndInsertIfThen(Value * Cond,Instruction * SplitBefore,bool Unreachable,MDNode * BranchWeights=nullptr,DominatorTree * DT=nullptr)
```

Комментарий исходника

```
SplitBlockAndInsertIfThen - Split the containing block at the
specified instruction - everything before and including SplitBefore stays
in the old basic block, and everything after SplitBefore is moved to a
new block. The two blocks are connected by a conditional branch
(with value of Cmp being the condition).
Before:
Head
SplitBefore
Tail
After:
Head
if (Cond)
ThenBlock
SplitBefore
Tail

If Unreachable is true, then ThenBlock ends with
UnreachableInst, otherwise it branches to Tail.
Returns the NewBasicBlock's terminator.

Updates DT if given.
```

<a id="sym-1936512"></a>

## llvm::SplitBlockAndInsertIfThenElse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 300 · prototype

```
void llvm::SplitBlockAndInsertIfThenElse(Value * Cond,Instruction * SplitBefore,TerminatorInst ** ThenTerm,TerminatorInst ** ElseTerm,MDNode * BranchWeights=nullptr)
```

Комментарий исходника

```
SplitBlockAndInsertIfThenElse is similar to SplitBlockAndInsertIfThen,
but also creates the ElseBlock.
Before:
Head
SplitBefore
Tail
After:
Head
if (Cond)
ThenBlock
else
ElseBlock
SplitBefore
Tail
```

<a id="sym-1936513"></a>

## llvm::GetIfCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BasicBlockUtils.h, строка 311 · prototype

```
Value * llvm::GetIfCondition(BasicBlock * BB,BasicBlock * & IfTrue,BasicBlock * & IfFalse)
```

Комментарий исходника

```

GetIfCondition - Check whether BB is the merge point of a if-region.
If so, return the boolean condition that determines which entry into
BB will be taken.  Also, return by references the block that will be
entered from if the condition is true, and the block that will be
entered if the condition is false.
```

<a id="sym-1936514"></a>

## llvm::CastToCStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 26 · prototype

```
Value * llvm::CastToCStr(Value * V,IRBuilder<> & B)
```

Комментарий исходника

```
CastToCStr - Return V if it is an i8*, otherwise cast it to i8*.
```

<a id="sym-1936515"></a>

## llvm::EmitStrLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 31 · prototype

```
Value * llvm::EmitStrLen(Value * Ptr,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitStrLen - Emit a call to the strlen function to the builder, for the
specified pointer.  Ptr is required to be some pointer type, and the
return value has 'intptr_t' type.
```

<a id="sym-1936516"></a>

## llvm::EmitStrNLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 37 · prototype

```
Value * llvm::EmitStrNLen(Value * Ptr,Value * MaxLen,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitStrNLen - Emit a call to the strnlen function to the builder, for the
specified pointer.  Ptr is required to be some pointer type, MaxLen must
be of size_t type, and the return value has 'intptr_t' type.
```

<a id="sym-1936517"></a>

## llvm::EmitStrChr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 43 · prototype

```
Value * llvm::EmitStrChr(Value * Ptr,char C,IRBuilder<> & B,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitStrChr - Emit a call to the strchr function to the builder, for the
specified pointer and character.  Ptr is required to be some pointer type,
and the return value has 'i8*' type.
```

<a id="sym-1936518"></a>

## llvm::EmitStrNCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 47 · prototype

```
Value * llvm::EmitStrNCmp(Value * Ptr1,Value * Ptr2,Value * Len,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitStrNCmp - Emit a call to the strncmp function to the builder.
```

<a id="sym-1936519"></a>

## llvm::EmitStrCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 52 · prototype

```
Value * llvm::EmitStrCpy(Value * Dst,Value * Src,IRBuilder<> & B,const TargetLibraryInfo * TLI,StringRef Name="strcpy")
```

Комментарий исходника

```
EmitStrCpy - Emit a call to the strcpy function to the builder, for the
specified pointer arguments.
```

<a id="sym-1936520"></a>

## llvm::EmitStrNCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 57 · prototype

```
Value * llvm::EmitStrNCpy(Value * Dst,Value * Src,Value * Len,IRBuilder<> & B,const TargetLibraryInfo * TLI,StringRef Name="strncpy")
```

Комментарий исходника

```
EmitStrNCpy - Emit a call to the strncpy function to the builder, for the
specified pointer arguments and length.
```

<a id="sym-1936521"></a>

## llvm::EmitMemCpyChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 63 · prototype

```
Value * llvm::EmitMemCpyChk(Value * Dst,Value * Src,Value * Len,Value * ObjSize,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitMemCpyChk - Emit a call to the __memcpy_chk function to the builder.
This expects that the Len and ObjSize have type 'intptr_t' and Dst/Src
are pointers.
```

<a id="sym-1936522"></a>

## llvm::EmitMemChr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 69 · prototype

```
Value * llvm::EmitMemChr(Value * Ptr,Value * Val,Value * Len,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitMemChr - Emit a call to the memchr function.  This assumes that Ptr is
a pointer, Val is an i32 value, and Len is an 'intptr_t' value.
```

<a id="sym-1936523"></a>

## llvm::EmitMemCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 73 · prototype

```
Value * llvm::EmitMemCmp(Value * Ptr1,Value * Ptr2,Value * Len,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitMemCmp - Emit a call to the memcmp function.
```

<a id="sym-1936524"></a>

## llvm::EmitUnaryFloatFnCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 81 · prototype

```
Value * llvm::EmitUnaryFloatFnCall(Value * Op,StringRef Name,IRBuilder<> & B,const AttributeSet & Attrs)
```

Комментарий исходника

```
EmitUnaryFloatFnCall - Emit a call to the unary function named 'Name'
(e.g.  'floor').  This function is known to take a single of type matching
'Op' and returns one value with the same type.  If 'Op' is a long double,
'l' is added as the suffix of name, if 'Op' is a float, we add a 'f'
suffix.
```

<a id="sym-1936525"></a>

## llvm::EmitBinaryFloatFnCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 89 · prototype

```
Value * llvm::EmitBinaryFloatFnCall(Value * Op1,Value * Op2,StringRef Name,IRBuilder<> & B,const AttributeSet & Attrs)
```

Комментарий исходника

```
EmitUnaryFloatFnCall - Emit a call to the binary function named 'Name'
(e.g. 'fmin').  This function is known to take type matching 'Op1' and
'Op2' and return one value with the same type.  If 'Op1/Op2' are long
double, 'l' is added as the suffix of name, if 'Op1/Op2' are float, we
add a 'f' suffix.
```

<a id="sym-1936526"></a>

## llvm::EmitPutChar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 94 · prototype

```
Value * llvm::EmitPutChar(Value * Char,IRBuilder<> & B,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitPutChar - Emit a call to the putchar function.  This assumes that Char
is an integer.
```

<a id="sym-1936527"></a>

## llvm::EmitPutS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 98 · prototype

```
Value * llvm::EmitPutS(Value * Str,IRBuilder<> & B,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitPutS - Emit a call to the puts function.  This assumes that Str is
some pointer.
```

<a id="sym-1936528"></a>

## llvm::EmitFPutC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 102 · prototype

```
Value * llvm::EmitFPutC(Value * Char,Value * File,IRBuilder<> & B,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitFPutC - Emit a call to the fputc function.  This assumes that Char is
an i32, and File is a pointer to FILE.
```

<a id="sym-1936529"></a>

## llvm::EmitFPutS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 107 · prototype

```
Value * llvm::EmitFPutS(Value * Str,Value * File,IRBuilder<> & B,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitFPutS - Emit a call to the puts function.  Str is required to be a
pointer and File is a pointer to FILE.
```

<a id="sym-1936530"></a>

## llvm::EmitFWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BuildLibCalls.h, строка 112 · prototype

```
Value * llvm::EmitFWrite(Value * Ptr,Value * Size,Value * File,IRBuilder<> & B,const DataLayout & DL,const TargetLibraryInfo * TLI)
```

Комментарий исходника

```
EmitFWrite - Emit a call to the fwrite function.  This assumes that Ptr is
a pointer, Size is an 'intptr_t', and File is a pointer to FILE.
```

<a id="sym-1936531"></a>

## llvm::bypassSlowDivision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/BypassSlowDivision.h, строка 28 · prototype

```
bool llvm::bypassSlowDivision(Function & F,Function::iterator & I,const DenseMap<unsigned int,unsigned int> & BypassWidth)
```

Комментарий исходника

```
This optimization identifies DIV instructions that can be
profitably bypassed and carried out with a shorter, faster divide.
```

<a id="sym-1936532"></a>

## llvm::CloneModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 52 · prototype

```
Module * llvm::CloneModule(const Module * M)
```

Комментарий исходника

```
CloneModule - Return an exact copy of the specified module
```

<a id="sym-1936533"></a>

## llvm::CloneModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 53 · prototype

```
Module * llvm::CloneModule(const Module * M,ValueToValueMapTy & VMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936534"></a>

## llvm::ClonedCodeInfo::ClonedCodeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 68 · function

```
llvm::ClonedCodeInfo::ClonedCodeInfo()
```

AST · строки 68–68

```
68 Инициализирует — : ContainsCalls(false), ContainsDynamicAllocas(false)
68 Пустое тело функции.
```

<a id="sym-1936535"></a>

## llvm::CloneBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 99 · prototype

```
BasicBlock * llvm::CloneBasicBlock(const BasicBlock * BB,ValueToValueMapTy & VMap,const Twine & NameSuffix="",Function * F=nullptr,ClonedCodeInfo * CodeInfo=nullptr)
```

Комментарий исходника

```
CloneBasicBlock - Return a copy of the specified basic block, but without
embedding the block into a particular function.  The block returned is an
exact copy of the specified basic block, without any remapping having been
performed.  Because of this, this is only suitable for applications where
the basic block will be inserted into the same function that it was cloned
from (loop unrolling would use this, for example).

Also, note that this function makes a direct copy of the basic block, and
can thus produce illegal LLVM code.  In particular, it will copy any PHI
nodes from the original block, even though there are no predecessors for the
newly cloned block (thus, phi nodes will have to be updated).  Also, this
block will branch to the old successors of the original block: these
successors will have to have any PHI nodes updated to account for the new
incoming edges.

The correlation between instructions in the source and result basic blocks
is recorded in the VMap map.

If you have a particular suffix you'd like to use to add to any cloned
names, specify it as the optional third parameter.

If you would like the basic block to be auto-inserted into the end of a
function, you can specify it as the optional fourth parameter.

If you would like to collect additional information about the cloned
function, you can specify a ClonedCodeInfo object with the optional fifth
parameter.
```

<a id="sym-1936536"></a>

## llvm::CloneFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 115 · prototype

```
Function * llvm::CloneFunction(const Function * F,ValueToValueMapTy & VMap,bool ModuleLevelChanges,ClonedCodeInfo * CodeInfo=nullptr)
```

Комментарий исходника

```
CloneFunction - Return a copy of the specified function, but without
embedding the function into another module.  Also, any references specified
in the VMap are changed to refer to their mapped value instead of the
original one.  If any of the arguments to the function are in the VMap,
the arguments are deleted from the resultant function.  The VMap is
updated to include mappings from all of the instructions and basicblocks in
the function from their old to new values.  The final argument captures
information about the cloned code if non-null.

If ModuleLevelChanges is false, VMap contains no non-identity GlobalValue
mappings, and debug info metadata will not be cloned.
```

<a id="sym-1936537"></a>

## llvm::CloneFunctionInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 128 · prototype

```
void llvm::CloneFunctionInto(Function * NewFunc,const Function * OldFunc,ValueToValueMapTy & VMap,bool ModuleLevelChanges,SmallVectorImpl<ReturnInst * > & Returns,const char * NameSuffix="",ClonedCodeInfo * CodeInfo=nullptr,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

Комментарий исходника

```
Clone OldFunc into NewFunc, transforming the old arguments into references
to VMap values.  Note that if NewFunc already has basic blocks, the ones
cloned into it will be added to the end of the function.  This function
fills in a list of return instructions, and can optionally remap types
and/or append the specified suffix to all values cloned.

If ModuleLevelChanges is false, VMap contains no non-identity GlobalValue
mappings.
```

<a id="sym-1936538"></a>

## llvm::CloningDirector::~CloningDirector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 153 · function

```
llvm::CloningDirector::~CloningDirector()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1936539"></a>

## llvm::CloningDirector::handleInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 156 · prototype

```
CloningAction llvm::CloningDirector::handleInstruction(ValueToValueMapTy & VMap,const Instruction * Inst,BasicBlock * NewBB)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936540"></a>

## llvm::CloningDirector::getTypeRemapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 160 · function

```
ValueMapTypeRemapper * llvm::CloningDirector::getTypeRemapper()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–160

```
160 Возвращает nullptr
```

<a id="sym-1936541"></a>

## llvm::CloningDirector::getValueMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 161 · function

```
ValueMaterializer * llvm::CloningDirector::getValueMaterializer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-1936542"></a>

## llvm::CloneAndPruneIntoFromInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 165 · prototype

```
void llvm::CloneAndPruneIntoFromInst(Function * NewFunc,Function * OldFunc,Instruction * StartingInst,ValueToValueMapTy & VMap,bool ModuleLevelChanges,SmallVectorImpl<ReturnInst * > & Returns,const char * NameSuffix="",ClonedCodeInfo * CodeInfo=nullptr,CloningDirector * Director=nullptr)
```

Комментарий исходника

```
UE Change Begin: Relinking over cloning for single-use users
```

<a id="sym-1936543"></a>

## llvm::CloneAndPruneFunctionInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 187 · prototype

```
void llvm::CloneAndPruneFunctionInto(Function * NewFunc,Function * OldFunc,ValueToValueMapTy & VMap,bool ModuleLevelChanges,SmallVectorImpl<ReturnInst * > & Returns,const char * NameSuffix="",ClonedCodeInfo * CodeInfo=nullptr,Instruction * TheCall=nullptr)
```

Комментарий исходника

```
CloneAndPruneFunctionInto - This works exactly like CloneFunctionInto,
except that it does some simple constant prop and DCE on the fly.  The
effect of this is to copy significantly less code in cases where (for
example) a function call with constant arguments is inlined, and those
constant arguments cause a significant amount of code in the callee to be
dead.  Since this doesn't produce an exactly copy of the input, it can't be
used for things like CloneFunction or CloneModule.

If ModuleLevelChanges is false, VMap contains no non-identity GlobalValue
mappings.

UE Change Begin: Relinking over cloning for single-use users
```

<a id="sym-1936544"></a>

## llvm::InlineFunctionInfo::InlineFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 199 · function

```
llvm::InlineFunctionInfo::InlineFunctionInfo(CallGraph * cg=nullptr,AliasAnalysis * AA=nullptr,AssumptionCacheTracker * ACT=nullptr)
```

AST · строки 199–202

```
202 Инициализирует — : CG(cg), AA(AA), ACT(ACT)
202 Пустое тело функции.
```

<a id="sym-1936545"></a>

## llvm::InlineFunctionInfo::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 218 · function

```
void llvm::InlineFunctionInfo::reset()
```

AST · строки 218–221

```
219 Вызывает StaticAllocas.clear()
220 Вызывает InlinedCalls.clear()
```

<a id="sym-1936546"></a>

## llvm::InlineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 234 · prototype

```
bool llvm::InlineFunction(CallInst * C,InlineFunctionInfo & IFI,bool InsertLifetime=true)
```

Комментарий исходника

```
InlineFunction - This function inlines the called function into the basic
block of the caller.  This returns false if it is not possible to inline
this call.  The program is still in a well defined state if this occurs
though.

Note that this only does one level of inlining.  For example, if the
instruction 'call B' is inlined, and 'B' calls 'C', then the call to 'C' now
exists in the instruction stream.  Similarly this will inline a recursive
function by one level.
```

<a id="sym-1936547"></a>

## llvm::InlineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 236 · prototype

```
bool llvm::InlineFunction(InvokeInst * II,InlineFunctionInfo & IFI,bool InsertLifetime=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936548"></a>

## llvm::InlineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 238 · prototype

```
bool llvm::InlineFunction(CallSite CS,InlineFunctionInfo & IFI,bool InsertLifetime=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936549"></a>

## llvm::cloneLoopWithPreheader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 246 · prototype

```
Loop * llvm::cloneLoopWithPreheader(BasicBlock * Before,BasicBlock * LoopDomBB,Loop * OrigLoop,ValueToValueMapTy & VMap,const Twine & NameSuffix,LoopInfo * LI,DominatorTree * DT,SmallVectorImpl<BasicBlock * > & Blocks)
```

Комментарий исходника

```
\brief Clones a loop \p OrigLoop.  Returns the loop and the blocks in \p
Blocks.

Updates LoopInfo and DominatorTree assuming the loop is dominated by block
\p LoopDomBB.  Insert the new blocks before block specified in \p Before.
```

<a id="sym-1936550"></a>

## llvm::remapInstructionsInBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Cloning.h, строка 253 · prototype

```
void llvm::remapInstructionsInBlocks(const SmallVectorImpl<BasicBlock * > & Blocks,ValueToValueMapTy & VMap)
```

Комментарий исходника

```
\brief Remaps instructions in \p Blocks using the mapping in \p VMap.
```

<a id="sym-1936551"></a>

## llvm::getICmpCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CmpInstAnalysis.h, строка 47 · prototype

```
unsigned llvm::getICmpCode(const ICmpInst * ICI,bool InvertPred=false)
```

Комментарий исходника

```
getICmpCode - Encode a icmp predicate into a three bit mask.  These bits
are carefully arranged to allow folding of expressions such as:

(A < B) | (A > B) --> (A != B)

Note that this is only valid if the first and second predicates have the
same sign. Is illegal to do: (A u< B) | (A s> B)

Three bits are used to represent the condition, as follows:
0  A > B
1  A == B
2  A < B

<=>  Value  Definition
000     0   Always false
001     1   A >  B
010     2   A == B
011     3   A >= B
100     4   A <  B
101     5   A != B
110     6   A <= B
111     7   Always true
```

<a id="sym-1936552"></a>

## llvm::getICmpValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CmpInstAnalysis.h, строка 56 · prototype

```
Value * llvm::getICmpValue(bool Sign,unsigned Code,Value * LHS,Value * RHS,CmpInst::Predicate & NewICmpPred)
```

Комментарий исходника

```
getICmpValue - This is the complement of getICmpCode, which turns an
opcode and two operands into either a constant true or false, or the
predicate for a new ICmp instruction. The sign is passed in to determine
which kind of predicate to use in the new icmp instruction.
Non-NULL return value will be a true or false constant.
NULL return means a new ICmp is needed.  The predicate for which is
output in NewICmpPred.
```

<a id="sym-1936553"></a>

## llvm::PredicatesFoldable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CmpInstAnalysis.h, строка 61 · prototype

```
bool llvm::PredicatesFoldable(CmpInst::Predicate p1,CmpInst::Predicate p2)
```

Комментарий исходника

```
PredicatesFoldable - Return true if both predicates match sign or if at
least one of them is an equality comparison (which is signless).
```

<a id="sym-1936554"></a>

## llvm::CodeExtractor::CodeExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 61 · prototype

```
llvm::CodeExtractor::CodeExtractor(BasicBlock * BB,bool AggregateArgs=false)
```

Комментарий исходника

```
\brief Create a code extractor for a single basic block.

In this formation, we don't require a dominator tree. The given basic
block is set up for extraction.
```

<a id="sym-1936555"></a>

## llvm::CodeExtractor::CodeExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 69 · prototype

```
llvm::CodeExtractor::CodeExtractor(ArrayRef<BasicBlock * > BBs,DominatorTree * DT=nullptr,bool AggregateArgs=false)
```

Комментарий исходника

```
\brief Create a code extractor for a sequence of blocks.

Given a sequence of basic blocks where the first block in the sequence
dominates the rest, prepare a code extractor object for pulling this
sequence out into its new function. When a DominatorTree is also given,
extra checking and transformations are enabled.
```

<a id="sym-1936556"></a>

## llvm::CodeExtractor::CodeExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 76 · prototype

```
llvm::CodeExtractor::CodeExtractor(DominatorTree & DT,Loop & L,bool AggregateArgs=false)
```

Комментарий исходника

```
\brief Create a code extractor for a loop body.

Behaves just like the generic code sequence constructor, but uses the
block sequence of the loop.
```

<a id="sym-1936557"></a>

## llvm::CodeExtractor::CodeExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 82 · prototype

```
llvm::CodeExtractor::CodeExtractor(DominatorTree & DT,const RegionNode & RN,bool AggregateArgs=false)
```

Комментарий исходника

```
\brief Create a code extractor for a region node.

Behaves just like the generic code sequence constructor, but uses the
block sequence of the region node passed in.
```

<a id="sym-1936558"></a>

## llvm::CodeExtractor::extractCodeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 89 · prototype

```
Function * llvm::CodeExtractor::extractCodeRegion()
```

Комментарий исходника

```
\brief Perform the extraction, returning the new function.

Returns zero when called on a CodeExtractor instance where isEligible
returns false.
```

<a id="sym-1936559"></a>

## llvm::CodeExtractor::isEligible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 95 · function

```
bool llvm::CodeExtractor::isEligible() const
```

AST · строки 95–95

```
95 Возвращает !Blocks.empty()
```

<a id="sym-1936560"></a>

## llvm::CodeExtractor::findInputsOutputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 105 · prototype

```
void llvm::CodeExtractor::findInputsOutputs(ValueSet & Inputs,ValueSet & Outputs) const
```

Комментарий исходника

```
\brief Compute the set of input values and output values for the code.

These can be used either when performing the extraction or to evaluate
the expected size of a call to the extracted function. Note that this
work cannot be cached between the two as once we decide to extract
a code sequence, that sequence is modified, including changing these
sets, before extraction occurs. These modifications won't have any
significant impact on the cost however.
```

<a id="sym-1936561"></a>

## llvm::CodeExtractor::severSplitPHINodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 108 · prototype

```
void llvm::CodeExtractor::severSplitPHINodes(BasicBlock * & Header)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936562"></a>

## llvm::CodeExtractor::splitReturnBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 109 · prototype

```
void llvm::CodeExtractor::splitReturnBlocks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936563"></a>

## llvm::CodeExtractor::constructFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 111 · prototype

```
Function * llvm::CodeExtractor::constructFunction(const ValueSet & inputs,const ValueSet & outputs,BasicBlock * header,BasicBlock * newRootNode,BasicBlock * newHeader,Function * oldFunction,Module * M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936564"></a>

## llvm::CodeExtractor::moveCodeToFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 117 · prototype

```
void llvm::CodeExtractor::moveCodeToFunction(Function * newFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936565"></a>

## llvm::CodeExtractor::emitCallAndSwitchStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CodeExtractor.h, строка 119 · prototype

```
void llvm::CodeExtractor::emitCallAndSwitchStatement(Function * newFunction,BasicBlock * newHeader,ValueSet & inputs,ValueSet & outputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936566"></a>

## llvm::optimizeGlobalCtorsList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/CtorUtils.h, строка 27 · prototype

```
bool llvm::optimizeGlobalCtorsList(Module & M,function_ref<bool (Function *)> ShouldRemove)
```

Комментарий исходника

```
Call "ShouldRemove" for every entry in M's global_ctor list and remove the
entries for which it returns true.  Return true if anything changed.
```

<a id="sym-1936567"></a>

## llvm::isSafeToDestroyConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/GlobalStatus.h, строка 23 · prototype

```
bool llvm::isSafeToDestroyConstant(const Constant * C)
```

Комментарий исходника

```
It is safe to destroy a constant iff it is only used by constants itself.
Note that constants cannot be cyclic, so this test is pretty easy to
implement recursively.
```

<a id="sym-1936568"></a>

## llvm::GlobalStatus::analyzeGlobal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/GlobalStatus.h, строка 76 · prototype

```
bool llvm::GlobalStatus::analyzeGlobal(const Value * V,GlobalStatus & GS)
```

Комментарий исходника

```
Look at all uses of the global and fill in the GlobalStatus structure.  If
the global has its address taken, return true to indicate we can't do
anything with it.
```

<a id="sym-1936569"></a>

## llvm::GlobalStatus::GlobalStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/GlobalStatus.h, строка 78 · prototype

```
llvm::GlobalStatus::GlobalStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936570"></a>

## llvm::expandRemainder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 33 · prototype

```
bool llvm::expandRemainder(BinaryOperator * Rem)
```

Комментарий исходника

```
Generate code to calculate the remainder of two integers, replacing Rem
with the generated code. This currently generates code using the udiv
expansion, but future work includes generating more specialized code,
e.g. when more information about the operands are known. Implements both
32bit and 64bit scalar division.

@brief Replace Rem with generated code.
```

<a id="sym-1936571"></a>

## llvm::expandDivision

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 42 · prototype

```
bool llvm::expandDivision(BinaryOperator * Div)
```

Комментарий исходника

```
Generate code to divide two integers, replacing Div with the generated
code. This currently generates code similarly to compiler-rt's
implementations, but future work includes generating more specialized code
when more information about the operands are known. Implements both
32bit and 64bit scalar division.

@brief Replace Div with generated code.
```

<a id="sym-1936572"></a>

## llvm::expandRemainderUpTo32Bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 50 · prototype

```
bool llvm::expandRemainderUpTo32Bits(BinaryOperator * Rem)
```

Комментарий исходника

```
Generate code to calculate the remainder of two integers, replacing Rem
with the generated code. Uses ExpandReminder with a 32bit Rem which
makes it useful for targets with little or no support for less than
32 bit arithmetic.

@brief Replace Rem with generated code.
```

<a id="sym-1936573"></a>

## llvm::expandRemainderUpTo64Bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 56 · prototype

```
bool llvm::expandRemainderUpTo64Bits(BinaryOperator * Rem)
```

Комментарий исходника

```
Generate code to calculate the remainder of two integers, replacing Rem
with the generated code. Uses ExpandReminder with a 64bit Rem.

@brief Replace Rem with generated code.
```

<a id="sym-1936574"></a>

## llvm::expandDivisionUpTo32Bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 63 · prototype

```
bool llvm::expandDivisionUpTo32Bits(BinaryOperator * Div)
```

Комментарий исходника

```
Generate code to divide two integers, replacing Div with the generated
code. Uses ExpandDivision with a 32bit Div which makes it useful for
targets with little or no support for less than 32 bit arithmetic.

@brief Replace Rem with generated code.
```

<a id="sym-1936575"></a>

## llvm::expandDivisionUpTo64Bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/IntegerDivision.h, строка 69 · prototype

```
bool llvm::expandDivisionUpTo64Bits(BinaryOperator * Div)
```

Комментарий исходника

```
Generate code to divide two integers, replacing Div with the generated
code. Uses ExpandDivision with a 64bit Div.

@brief Replace Rem with generated code.
```

<a id="sym-1936576"></a>

## llvm::ConstantFoldTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 59 · prototype

```
bool llvm::ConstantFoldTerminator(BasicBlock * BB,bool DeleteDeadConditions=false,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
ConstantFoldTerminator - If a terminator instruction is predicated on a
constant value, convert it into an unconditional branch to the constant
destination.  This is a nontrivial operation because the successors of this
basic block must have their PHI nodes updated.
Also calls RecursivelyDeleteTriviallyDeadInstructions() on any branch/switch
conditions and indirectbr addresses this might make dead if
DeleteDeadConditions is true.
```

<a id="sym-1936577"></a>

## llvm::isInstructionTriviallyDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 69 · prototype

```
bool llvm::isInstructionTriviallyDead(Instruction * I,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
isInstructionTriviallyDead - Return true if the result produced by the
instruction is not used, and the instruction has no side effects.
```

<a id="sym-1936578"></a>

## llvm::RecursivelyDeleteTriviallyDeadInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 76 · prototype

```
bool llvm::RecursivelyDeleteTriviallyDeadInstructions(Value * V,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
RecursivelyDeleteTriviallyDeadInstructions - If the specified value is a
trivially dead instruction, delete it.  If that makes any of its operands
trivially dead, delete them too, recursively.  Return true if any
instructions were deleted.
```

<a id="sym-1936579"></a>

## llvm::RecursivelyDeleteDeadPHINode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 84 · prototype

```
bool llvm::RecursivelyDeleteDeadPHINode(PHINode * PN,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
RecursivelyDeleteDeadPHINode - If the specified value is an effectively
dead PHI node, due to being a def-use chain of single-use nodes that
either forms a cycle or is terminated by a trivially dead instruction,
delete it.  If that makes any of its operands trivially dead, delete them
too, recursively.  Return true if a change was made.
```

<a id="sym-1936580"></a>

## llvm::SimplifyInstructionsInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 92 · prototype

```
bool llvm::SimplifyInstructionsInBlock(BasicBlock * BB,const TargetLibraryInfo * TLI=nullptr)
```

Комментарий исходника

```
SimplifyInstructionsInBlock - Scan the specified basic block and try to
simplify any instructions in it and recursively delete dead instructions.

This returns true if it changed the code, note that it can delete
instructions in other blocks as well in this block.
```

<a id="sym-1936581"></a>

## llvm::RemovePredecessorAndSimplify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 110 · prototype

```
void llvm::RemovePredecessorAndSimplify(BasicBlock * BB,BasicBlock * Pred)
```

Комментарий исходника

```
RemovePredecessorAndSimplify - Like BasicBlock::removePredecessor, this
method is called when we're about to delete Pred as a predecessor of BB.  If
BB contains any PHI nodes, this drops the entries in the PHI nodes for Pred.

Unlike the removePredecessor method, this attempts to simplify uses of PHI
nodes that collapse into identity values.  For example, if we have:
x = phi(1, 0, 0, 0)
y = and x, z

.. and delete the predecessor corresponding to the '1', this will attempt to
recursively fold the 'and' to 0.
```

<a id="sym-1936582"></a>

## llvm::MergeBasicBlockIntoOnlyPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 117 · prototype

```
void llvm::MergeBasicBlockIntoOnlyPred(BasicBlock * BB,DominatorTree * DT=nullptr)
```

Комментарий исходника

```
MergeBasicBlockIntoOnlyPred - BB is a block with one predecessor and its
predecessor is known to have one successor (BB!).  Eliminate the edge
between them, moving the instructions in the predecessor into BB.  This
deletes the predecessor block.
```

<a id="sym-1936583"></a>

## llvm::TryToSimplifyUncondBranchFromEmptyBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 124 · prototype

```
bool llvm::TryToSimplifyUncondBranchFromEmptyBlock(BasicBlock * BB)
```

Комментарий исходника

```
TryToSimplifyUncondBranchFromEmptyBlock - BB is known to contain an
unconditional branch, and contains no instructions other than PHI nodes,
potential debug intrinsics and the branch.  If possible, eliminate BB by
rewriting all the predecessors to branch to the successor block and return
true.  If we can't transform, return false.
```

<a id="sym-1936584"></a>

## llvm::EliminateDuplicatePHINodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 131 · prototype

```
bool llvm::EliminateDuplicatePHINodes(BasicBlock * BB)
```

Комментарий исходника

```
EliminateDuplicatePHINodes - Check for and eliminate duplicate PHI
nodes in this block. This doesn't try to be clever about PHI nodes
which differ only in the order of the incoming values, but instcombine
orders them so it usually won't matter.
```

<a id="sym-1936585"></a>

## llvm::SimplifyCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 139 · prototype

```
bool llvm::SimplifyCFG(BasicBlock * BB,const TargetTransformInfo & TTI,unsigned BonusInstThreshold,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
SimplifyCFG - This function is used to do simplification of a CFG.  For
example, it adjusts branches to branches to eliminate the extra hop, it
eliminates unreachable basic blocks, and does other "peephole" optimization
of the CFG.  It returns true if a modification was made, possibly deleting
the basic block that was pointed to.
```

<a id="sym-1936586"></a>

## llvm::FlattenCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 146 · prototype

```
bool llvm::FlattenCFG(BasicBlock * BB,AliasAnalysis * AA=nullptr)
```

Комментарий исходника

```
FlatternCFG - This function is used to flatten a CFG.  For
example, it uses parallel-and and parallel-or mode to collapse
if-conditions and merge if-regions with identical statements.
```

<a id="sym-1936587"></a>

## llvm::FoldBranchToCommonDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 152 · prototype

```
bool llvm::FoldBranchToCommonDest(BranchInst * BI,unsigned BonusInstThreshold=1)
```

Комментарий исходника

```
FoldBranchToCommonDest - If this basic block is ONLY a setcc and a branch,
and if a predecessor branches to us and one of our successors, fold the
setcc into the predecessor and use logical operations to pick the right
destination.
```

<a id="sym-1936588"></a>

## llvm::DemoteRegToStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 160 · prototype

```
AllocaInst * llvm::DemoteRegToStack(Instruction & X,bool VolatileLoads=false,Instruction * AllocaPoint=nullptr)
```

Комментарий исходника

```
DemoteRegToStack - This function takes a virtual register computed by an
Instruction and replaces it with a slot in the stack frame, allocated via
alloca.  This allows the CFG to be changed around without fear of
invalidating the SSA information for the value.  It returns the pointer to
the alloca inserted to create a stack slot for X.
```

<a id="sym-1936589"></a>

## llvm::DemotePHIToStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 167 · prototype

```
AllocaInst * llvm::DemotePHIToStack(PHINode * P,Instruction * AllocaPoint=nullptr)
```

Комментарий исходника

```
DemotePHIToStack - This function takes a virtual register computed by a phi
node and replaces it with a slot in the stack frame, allocated via alloca.
The phi node is deleted and it returns the pointer to the alloca inserted.
```

<a id="sym-1936590"></a>

## llvm::getOrEnforceKnownAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 173 · prototype

```
unsigned llvm::getOrEnforceKnownAlignment(Value * V,unsigned PrefAlign,const DataLayout & DL,const Instruction * CxtI=nullptr,AssumptionCache * AC=nullptr,const DominatorTree * DT=nullptr)
```

Комментарий исходника

```
getOrEnforceKnownAlignment - If the specified pointer has an alignment that
we can determine, return it, otherwise return 0.  If PrefAlign is specified,
and it is more than the alignment of the ultimate object, see if we can
increase the alignment of the ultimate object, making this check succeed.
```

<a id="sym-1936591"></a>

## llvm::getKnownAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 180 · function

```
unsigned llvm::getKnownAlignment(Value * V,const DataLayout & DL,const Instruction * CxtI=nullptr,AssumptionCache * AC=nullptr,const DominatorTree * DT=nullptr)
```

Возвращает результат getOrEnforceKnownAlignment с аргументами V, 0, DL, CxtI, AC, DT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–185

```
184 Возвращает getOrEnforceKnownAlignment(V, 0, DL, CxtI, AC, DT)
```

<a id="sym-1936592"></a>

## llvm::EmitGEPOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 193 · function

```
Value * llvm::EmitGEPOffset(IRBuilderTy * Builder,const DataLayout & DL,User * GEP,bool NoAssumptions=false)
```

AST · строки 193–250

```
195 Объявляет — GEPOperator *GEPOp = cast<GEPOperator>(GEP);
196 Объявляет — Type *IntPtrTy = DL.getIntPtrType(GEP->getType());
197 Объявляет — Value *Result = Constant::getNullValue(IntPtrTy);
201 Объявляет — bool isInBounds = GEPOp->isInBounds() && !NoAssumptions;
204 Объявляет — unsigned IntPtrWidth = IntPtrTy->getScalarType()->getIntegerBitWidth();
205 Объявляет — uint64_t PtrSizeMask = ~0ULL >> (64 - IntPtrWidth);
207 Объявляет — gep_type_iterator GTI = gep_type_begin(GEP);
208 Цикл — for (User::op_iterator i = GEP->op_begin() + 1, e = GEP->op_end(); i != e; ++i, ++GTI)
210   Объявляет — Value *Op = *i;
211   Объявляет — uint64_t Size = DL.getTypeAllocSize(GTI.getIndexedType()) & PtrSizeMask;
212   Если (Constant *OpC = dyn_cast<Constant>(Op))
213     Если (OpC->isZeroValue())
214       Переходит к следующей итерации — continue;
217     Если (StructType *STy = dyn_cast<StructType>(*GTI))
218       Если (OpC->getType()->isVectorTy())
219         Записывает в OpC значение OpC->getSplatValue()
221       Объявляет — uint64_t OpValue = cast<ConstantInt>(OpC)->getZExtValue();
222       Записывает в Size значение DL.getStructLayout(STy)->getElementOffset(OpValue)
224       Если (Size)
225         Записывает в Result значение Builder->CreateAdd(Result, ConstantInt::get(IntPtrTy, Size), GEP->getName()+".offs")
227       Переходит к следующей итерации — continue;
230     Объявляет — Constant *Scale = ConstantInt::get(IntPtrTy, Size);
231     Объявляет — Constant *OC = ConstantExpr::getIntegerCast(OpC, IntPtrTy, true /*SExt*/);
232     Записывает в Scale значение ConstantExpr::getMul(OC, Scale, isInBounds/*NUW*/)
234     Записывает в Result значение Builder->CreateAdd(Result, Scale, GEP->getName()+".offs")
235     Переходит к следующей итерации — continue;
238   Если (Op->getType() != IntPtrTy)
239     Записывает в Op значение Builder->CreateIntCast(Op, IntPtrTy, true, Op->getName()+".c")
240   Если (Size != 1)
242     Записывает в Op значение Builder->CreateMul(Op, ConstantInt::get(IntPtrTy, Size), GEP->getName()+".idx", isInBounds /*NUW*/)
247   Записывает в Result значение Builder->CreateAdd(Op, Result, GEP->getName()+".offs")
249 Возвращает Result
```

<a id="sym-1936593"></a>

## llvm::ConvertDebugDeclareToDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 258 · prototype

```
bool llvm::ConvertDebugDeclareToDebugValue(DbgDeclareInst * DDI,StoreInst * SI,DIBuilder & Builder)
```

Комментарий исходника

```
Inserts a llvm.dbg.value intrinsic before a store to an alloca'd value
that has an associated llvm.dbg.decl intrinsic.
```

<a id="sym-1936594"></a>

## llvm::ConvertDebugDeclareToDebugValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 263 · prototype

```
bool llvm::ConvertDebugDeclareToDebugValue(DbgDeclareInst * DDI,LoadInst * LI,DIBuilder & Builder)
```

Комментарий исходника

```
Inserts a llvm.dbg.value intrinsic before a load of an alloca'd value
that has an associated llvm.dbg.decl intrinsic.
```

<a id="sym-1936595"></a>

## llvm::LowerDbgDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 268 · prototype

```
bool llvm::LowerDbgDeclare(Function & F)
```

Комментарий исходника

```
LowerDbgDeclare - Lowers llvm.dbg.declare intrinsics into appropriate set
of llvm.dbg.value intrinsics.
```

<a id="sym-1936596"></a>

## llvm::FindAllocaDbgDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 272 · prototype

```
DbgDeclareInst * llvm::FindAllocaDbgDeclare(Value * V)
```

Комментарий исходника

```
FindAllocaDbgDeclare - Finds the llvm.dbg.declare intrinsic corresponding to
an alloca, if any.
```

<a id="sym-1936597"></a>

## llvm::FindAllocaDbgDeclare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 277 · prototype

```
void llvm::FindAllocaDbgDeclare(Value * V,SmallVectorImpl<DbgDeclareInst * > & Declares)
```

Комментарий исходника

```
HLSL Change - Begin
FindAllocaDbgDeclare - Finds the llvm.dbg.declare intrinsic corresponding to
an alloca, if any.
```

<a id="sym-1936598"></a>

## llvm::replaceDbgDeclareForAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 283 · prototype

```
bool llvm::replaceDbgDeclareForAlloca(AllocaInst * AI,Value * NewAllocaAddress,DIBuilder & Builder,bool Deref)
```

Комментарий исходника

```
\brief Replaces llvm.dbg.declare instruction when an alloca is replaced with
a new value.  If Deref is true, tan additional DW_OP_deref is prepended to
the expression.
```

<a id="sym-1936599"></a>

## llvm::removeUnreachableBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 289 · prototype

```
bool llvm::removeUnreachableBlocks(Function & F)
```

Комментарий исходника

```
\brief Remove all blocks that can not be reached from the function's entry.

Returns true if any basic block was removed.
```

<a id="sym-1936600"></a>

## llvm::combineMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 294 · prototype

```
void llvm::combineMetadata(Instruction * K,const Instruction * J,ArrayRef<unsigned> KnownIDs)
```

Комментарий исходника

```
\brief Combine the metadata of two instructions so that K can replace J

Metadata not listed as known via KnownIDs is removed
```

<a id="sym-1936601"></a>

## llvm::replaceDominatedUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/Local.h, строка 298 · prototype

```
unsigned llvm::replaceDominatedUsesWith(Value * From,Value * To,DominatorTree & DT,const BasicBlockEdge & Edge)
```

Комментарий исходника

```
\brief Replace each use of 'From' with 'To' if that use is dominated by
the given edge.  Returns the number of replacements made.
```

<a id="sym-1936602"></a>

## LoopSimplify::LoopSimplify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopSimplify.h, строка 19 · prototype

```
LoopSimplify::LoopSimplify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936603"></a>

## LoopSimplify::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopSimplify.h, строка 29 · prototype

```
bool LoopSimplify::runOnFunction(llvm::Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936604"></a>

## LoopSimplify::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopSimplify.h, строка 30 · prototype

```
void LoopSimplify::getAnalysisUsage(llvm::AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1936605"></a>

## LoopSimplify::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopSimplify.h, строка 33 · prototype

```
void LoopSimplify::verifyAnalysis() const
```

Комментарий исходника

```
verifyAnalysis() - Verify LoopSimplifyForm's guarantees.
```

<a id="sym-1936606"></a>

## llvm::LICMSafetyInfo::LICMSafetyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 42 · function

```
llvm::LICMSafetyInfo::LICMSafetyInfo()
```

AST · строки 42–43

```
42 Инициализирует — : MayThrow(false), HeaderMayThrow(false)
43 Пустое тело функции.
```

<a id="sym-1936607"></a>

## llvm::RecurrenceDescriptor::RecurrenceDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 86 · function

```
llvm::RecurrenceDescriptor::RecurrenceDescriptor()
```

AST · строки 86–88

```
87 Инициализирует — : StartValue(nullptr), LoopExitInstr(nullptr), Kind(RK_NoRecurrence), MinMaxKind(MRK_Invalid)
88 Пустое тело функции.
```

<a id="sym-1936608"></a>

## llvm::RecurrenceDescriptor::RecurrenceDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 90 · function

```
llvm::RecurrenceDescriptor::RecurrenceDescriptor(Value * Start,Instruction * Exit,RecurrenceKind K,MinMaxRecurrenceKind MK)
```

AST · строки 90–92

```
92 Инициализирует — : StartValue(Start), LoopExitInstr(Exit), Kind(K), MinMaxKind(MK)
92 Пустое тело функции.
```

<a id="sym-1936609"></a>

## llvm::RecurrenceDescriptor::InstDesc::InstDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 98 · function

```
llvm::RecurrenceDescriptor::InstDesc::InstDesc(bool IsRecur,Instruction * I)
```

AST · строки 98–99

```
99 Инициализирует — : IsRecurrence(IsRecur), PatternLastInst(I), MinMaxKind(MRK_Invalid)
99 Пустое тело функции.
```

<a id="sym-1936610"></a>

## llvm::RecurrenceDescriptor::InstDesc::InstDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 101 · function

```
llvm::RecurrenceDescriptor::InstDesc::InstDesc(Instruction * I,MinMaxRecurrenceKind K)
```

AST · строки 101–102

```
102 Инициализирует — : IsRecurrence(true), PatternLastInst(I), MinMaxKind(K)
102 Пустое тело функции.
```

<a id="sym-1936611"></a>

## llvm::RecurrenceDescriptor::InstDesc::isRecurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 104 · function

```
bool llvm::RecurrenceDescriptor::InstDesc::isRecurrence()
```

AST · строки 104–104

```
104 Возвращает IsRecurrence
```

<a id="sym-1936612"></a>

## llvm::RecurrenceDescriptor::InstDesc::getMinMaxKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 106 · function

```
MinMaxRecurrenceKind llvm::RecurrenceDescriptor::InstDesc::getMinMaxKind()
```

AST · строки 106–106

```
106 Возвращает MinMaxKind
```

<a id="sym-1936613"></a>

## llvm::RecurrenceDescriptor::InstDesc::getPatternInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 108 · function

```
Instruction * llvm::RecurrenceDescriptor::InstDesc::getPatternInst()
```

AST · строки 108–108

```
108 Возвращает PatternLastInst
```

<a id="sym-1936614"></a>

## llvm::RecurrenceDescriptor::isRecurrenceInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 125 · prototype

```
InstDesc llvm::RecurrenceDescriptor::isRecurrenceInstr(Instruction * I,RecurrenceKind Kind,InstDesc & Prev,bool HasFunNoNaNAttr)
```

Комментарий исходника

```
Returns a struct describing if the instruction 'I' can be a recurrence
variable of type 'Kind'. If the recurrence is a min/max pattern of
select(icmp()) this function advances the instruction pointer 'I' from the
compare instruction to the select instruction and stores this pointer in
'PatternLastInst' member of the returned struct.
```

<a id="sym-1936615"></a>

## llvm::RecurrenceDescriptor::hasMultipleUsesOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 129 · prototype

```
bool llvm::RecurrenceDescriptor::hasMultipleUsesOf(Instruction * I,SmallPtrSetImpl<Instruction * > & Insts)
```

Комментарий исходника

```
Returns true if instuction I has multiple uses in Insts
```

<a id="sym-1936616"></a>

## llvm::RecurrenceDescriptor::areAllUsesIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 133 · prototype

```
bool llvm::RecurrenceDescriptor::areAllUsesIn(Instruction * I,SmallPtrSetImpl<Instruction * > & Set)
```

Комментарий исходника

```
Returns true if all uses of the instruction I is within the Set.
```

<a id="sym-1936617"></a>

## llvm::RecurrenceDescriptor::isMinMaxSelectCmpPattern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 138 · prototype

```
InstDesc llvm::RecurrenceDescriptor::isMinMaxSelectCmpPattern(Instruction * I,InstDesc & Prev)
```

Комментарий исходника

```
Returns a struct describing if the instruction if the instruction is a
Select(ICmp(X, Y), X, Y) instruction pattern corresponding to a min(X, Y)
or max(X, Y).
```

<a id="sym-1936618"></a>

## llvm::RecurrenceDescriptor::getRecurrenceIdentity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 141 · prototype

```
Constant * llvm::RecurrenceDescriptor::getRecurrenceIdentity(RecurrenceKind K,Type * Tp)
```

Комментарий исходника

```
Returns identity corresponding to the RecurrenceKind.
```

<a id="sym-1936619"></a>

## llvm::RecurrenceDescriptor::getRecurrenceBinOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 145 · prototype

```
unsigned llvm::RecurrenceDescriptor::getRecurrenceBinOp(RecurrenceKind Kind)
```

Комментарий исходника

```
Returns the opcode of binary operation corresponding to the
RecurrenceKind.
```

<a id="sym-1936620"></a>

## llvm::RecurrenceDescriptor::createMinMaxOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 148 · prototype

```
Value * llvm::RecurrenceDescriptor::createMinMaxOp(IRBuilder<> & Builder,MinMaxRecurrenceKind RK,Value * Left,Value * Right)
```

Комментарий исходника

```
Returns a Min/Max operation corresponding to MinMaxRecurrenceKind.
```

<a id="sym-1936621"></a>

## llvm::RecurrenceDescriptor::AddReductionVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 153 · prototype

```
bool llvm::RecurrenceDescriptor::AddReductionVar(PHINode * Phi,RecurrenceKind Kind,Loop * TheLoop,bool HasFunNoNaNAttr,RecurrenceDescriptor & RedDes)
```

Комментарий исходника

```
Returns true if Phi is a reduction of type Kind and adds it to the
RecurrenceDescriptor.
```

<a id="sym-1936622"></a>

## llvm::RecurrenceDescriptor::isReductionPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 159 · prototype

```
bool llvm::RecurrenceDescriptor::isReductionPHI(PHINode * Phi,Loop * TheLoop,RecurrenceDescriptor & RedDes)
```

Комментарий исходника

```
Returns true if Phi is a reduction in TheLoop. The RecurrenceDescriptor is
returned in RedDes.
```

<a id="sym-1936623"></a>

## llvm::RecurrenceDescriptor::getRecurrenceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 162 · function

```
RecurrenceKind llvm::RecurrenceDescriptor::getRecurrenceKind()
```

AST · строки 162–162

```
162 Возвращает Kind
```

<a id="sym-1936624"></a>

## llvm::RecurrenceDescriptor::getMinMaxRecurrenceKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 164 · function

```
MinMaxRecurrenceKind llvm::RecurrenceDescriptor::getMinMaxRecurrenceKind()
```

AST · строки 164–164

```
164 Возвращает MinMaxKind
```

<a id="sym-1936625"></a>

## llvm::RecurrenceDescriptor::getRecurrenceStartValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 166 · function

```
TrackingVH<Value> llvm::RecurrenceDescriptor::getRecurrenceStartValue()
```

AST · строки 166–166

```
166 Возвращает StartValue
```

<a id="sym-1936626"></a>

## llvm::RecurrenceDescriptor::getLoopExitInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 168 · function

```
Instruction * llvm::RecurrenceDescriptor::getLoopExitInstr()
```

AST · строки 168–168

```
168 Возвращает LoopExitInstr
```

<a id="sym-1936627"></a>

## llvm::InsertPreheaderForLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 182 · prototype

```
BasicBlock * llvm::InsertPreheaderForLoop(Loop * L,Pass * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936628"></a>

## llvm::simplifyLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 190 · prototype

```
bool llvm::simplifyLoop(Loop * L,DominatorTree * DT,LoopInfo * LI,Pass * PP,AliasAnalysis * AA=nullptr,ScalarEvolution * SE=nullptr,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
\brief Simplify each loop in a loop nest recursively.

This takes a potentially un-simplified loop L (and its children) and turns
it into a simplified loop nest with preheaders and single backedges. It
will optionally update \c AliasAnalysis and \c ScalarEvolution analyses if
passed into it.
```

<a id="sym-1936629"></a>

## llvm::formLCSSA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 205 · prototype

```
bool llvm::formLCSSA(Loop & L,DominatorTree & DT,LoopInfo * LI,ScalarEvolution * SE=nullptr)
```

Комментарий исходника

```
\brief Put loop into LCSSA form.

Looks at all instructions in the loop which have uses outside of the
current loop. For each, an LCSSA PHI node is inserted and the uses outside
the loop are rewritten to use this node.

LoopInfo and DominatorTree are required and preserved.

If ScalarEvolution is passed in, it will be preserved.

Returns true if any modifications are made to the loop.
```

<a id="sym-1936630"></a>

## llvm::formLCSSARecursively

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 217 · prototype

```
bool llvm::formLCSSARecursively(Loop & L,DominatorTree & DT,LoopInfo * LI,ScalarEvolution * SE=nullptr)
```

Комментарий исходника

```
\brief Put a loop nest into LCSSA form.

This recursively forms LCSSA for a loop nest.

LoopInfo and DominatorTree are required and preserved.

If ScalarEvolution is passed in, it will be preserved.

Returns true if any modifications are made to the loop.
```

<a id="sym-1936631"></a>

## llvm::sinkRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 228 · prototype

```
bool llvm::sinkRegion(DomTreeNode *,AliasAnalysis *,LoopInfo *,DominatorTree *,TargetLibraryInfo *,Loop *,AliasSetTracker *,LICMSafetyInfo *)
```

Комментарий исходника

```
\brief Walk the specified region of the CFG (defined by all blocks
dominated by the specified block, and that are in the current loop) in
reverse depth first order w.r.t the DominatorTree. This allows us to visit
uses before definitions, allowing us to sink a loop body in one pass without
iteration. Takes DomTreeNode, AliasAnalysis, LoopInfo, DominatorTree,
DataLayout, TargetLibraryInfo, Loop, AliasSet information for all
instructions of the loop and loop safety information as arguments.
It returns changed status.
```

<a id="sym-1936632"></a>

## llvm::hoistRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 239 · prototype

```
bool llvm::hoistRegion(DomTreeNode *,AliasAnalysis *,LoopInfo *,DominatorTree *,TargetLibraryInfo *,Loop *,AliasSetTracker *,LICMSafetyInfo *)
```

Комментарий исходника

```
\brief Walk the specified region of the CFG (defined by all blocks
dominated by the specified block, and that are in the current loop) in depth
first order w.r.t the DominatorTree.  This allows us to visit definitions
before uses, allowing us to hoist a loop body in one pass without iteration.
Takes DomTreeNode, AliasAnalysis, LoopInfo, DominatorTree, DataLayout,
TargetLibraryInfo, Loop, AliasSet information for all instructions of the
loop and loop safety information as arguments. It returns changed status.
```

<a id="sym-1936633"></a>

## llvm::promoteLoopAccessesToScalars

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 250 · prototype

```
bool llvm::promoteLoopAccessesToScalars(AliasSet &,SmallVectorImpl<BasicBlock * > &,SmallVectorImpl<Instruction * > &,PredIteratorCache &,LoopInfo *,DominatorTree *,Loop *,AliasSetTracker *,LICMSafetyInfo *)
```

Комментарий исходника

```
\brief Try to promote memory values to scalars by sinking stores out of
the loop and moving loads to before the loop.  We do this by looping over
the stores in the loop, looking for stores to Must pointers which are
loop invariant. It takes AliasSet, Loop exit blocks vector, loop exit blocks
insertion point vector, PredIteratorCache, LoopInfo, DominatorTree, Loop,
AliasSet information for all instructions of the loop and loop safety
information as arguments. It returns changed status.
```

<a id="sym-1936634"></a>

## llvm::computeLICMSafetyInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 260 · prototype

```
void llvm::computeLICMSafetyInfo(LICMSafetyInfo *,Loop *)
```

Комментарий исходника

```
\brief Computes safety information for a loop
checks loop body & header for the possiblity of may throw
exception, it takes LICMSafetyInfo and loop as argument.
Updates safety information in LICMSafetyInfo argument.
```

<a id="sym-1936635"></a>

## llvm::isInductionPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopUtils.h, строка 265 · prototype

```
bool llvm::isInductionPHI(PHINode *,ScalarEvolution *,ConstantInt * &)
```

Комментарий исходника

```
\brief Checks if the given PHINode in a loop header is an induction
variable. Returns true if this is an induction PHI along with the step
value.
```

<a id="sym-1936636"></a>

## llvm::LoopVersioning::LoopVersioning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 34 · prototype

```
llvm::LoopVersioning::LoopVersioning(const LoopAccessInfo & LAI,Loop * L,LoopInfo * LI,DominatorTree * DT,const SmallVector<int,8> * PtrToPartition=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936637"></a>

## llvm::LoopVersioning::needsRuntimeChecks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 40 · prototype

```
bool llvm::LoopVersioning::needsRuntimeChecks() const
```

Комментарий исходника

```
\brief Returns true if we need memchecks to disambiguate may-aliasing
accesses.
```

<a id="sym-1936638"></a>

## llvm::LoopVersioning::versionLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 55 · prototype

```
void llvm::LoopVersioning::versionLoop(Pass * P)
```

Комментарий исходника

```
\brief Performs the CFG manipulation part of versioning the loop including
the DominatorTree and LoopInfo updates.

The loop that was used to construct the class will be the "versioned" loop
i.e. the loop that will receive control if all the memchecks pass.

This allows the loop transform pass to operate on the same loop regardless
of whether versioning was necessary or not:

for each loop L:
analyze L
if versioning is necessary version L
transform L
```

<a id="sym-1936639"></a>

## llvm::LoopVersioning::addPHINodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 63 · prototype

```
void llvm::LoopVersioning::addPHINodes(const SmallVectorImpl<Instruction * > & DefsUsedOutside)
```

Комментарий исходника

```
\brief Adds the necessary PHI nodes for the versioned loops based on the
loop-defined values used outside of the loop.

This needs to be called after versionLoop if there are defs in the loop
that are used outside the loop.  FIXME: this should be invoked internally
by versionLoop and made private.
```

<a id="sym-1936640"></a>

## llvm::LoopVersioning::getVersionedLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 68 · function

```
Loop * llvm::LoopVersioning::getVersionedLoop()
```

AST · строки 68–68

```
68 Возвращает VersionedLoop
```

<a id="sym-1936641"></a>

## llvm::LoopVersioning::getNonVersionedLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/LoopVersioning.h, строка 72 · function

```
Loop * llvm::LoopVersioning::getNonVersionedLoop()
```

AST · строки 72–72

```
72 Возвращает NonVersionedLoop
```

<a id="sym-1936642"></a>

## llvm::appendToGlobalCtors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ModuleUtils.h, строка 36 · prototype

```
void llvm::appendToGlobalCtors(Module & M,Function * F,int Priority)
```

Комментарий исходника

```
Append F to the list of global ctors of module M with the given Priority.
This wraps the function in the appropriate structure and stores it along
side other global constructors. For details see
http://llvm.org/docs/LangRef.html#intg_global_ctors
```

<a id="sym-1936643"></a>

## llvm::appendToGlobalDtors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ModuleUtils.h, строка 39 · prototype

```
void llvm::appendToGlobalDtors(Module & M,Function * F,int Priority)
```

Комментарий исходника

```
Same as appendToGlobalCtors(), but for global dtors.
```

<a id="sym-1936644"></a>

## llvm::collectUsedGlobalVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ModuleUtils.h, строка 43 · prototype

```
GlobalVariable * llvm::collectUsedGlobalVariables(Module & M,SmallPtrSetImpl<GlobalValue * > & Set,bool CompilerUsed)
```

Комментарий исходника

```
\brief Given "llvm.used" or "llvm.compiler.used" as a global name, collect
the initializer elements of that global in Set and return the global itself.
```

<a id="sym-1936645"></a>

## llvm::checkSanitizerInterfaceFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ModuleUtils.h, строка 51 · prototype

```
Function * llvm::checkSanitizerInterfaceFunction(Constant * FuncOrBitcast)
```

Комментарий исходника

```
Validate the result of Module::getOrInsertFunction called for an interface
function of given sanitizer. If the instrumented module defines a function
with the same name, their prototypes must match, otherwise
getOrInsertFunction returns a bitcast.
```

<a id="sym-1936646"></a>

## llvm::createSanitizerCtorAndInitFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ModuleUtils.h, строка 57 · prototype

```
std::pair<Function *,Function * > llvm::createSanitizerCtorAndInitFunctions(Module & M,StringRef CtorName,StringRef InitName,ArrayRef<Type * > InitArgTypes,ArrayRef<Value * > InitArgs)
```

Комментарий исходника

```
\brief Creates sanitizer constructor function, and calls sanitizer's init
function from it.
\return Returns pair of pointers to constructor, and init functions
respectively.
```

<a id="sym-1936647"></a>

## llvm::isAllocaPromotable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/PromoteMemToReg.h, строка 33 · prototype

```
bool llvm::isAllocaPromotable(const AllocaInst * AI)
```

Комментарий исходника

```
\brief Return true if this alloca is legal for promotion.

This is true if there are only loads, stores, and lifetime markers
(transitively) using this alloca. This also enforces that there is only
ever one layer of bitcasts or GEPs between the alloca and the lifetime
markers.
```

<a id="sym-1936648"></a>

## llvm::PromoteMemToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/PromoteMemToReg.h, строка 44 · prototype

```
void llvm::PromoteMemToReg(ArrayRef<AllocaInst * > Allocas,DominatorTree & DT,AliasSetTracker * AST=nullptr,AssumptionCache * AC=nullptr)
```

Комментарий исходника

```
\brief Promote the specified list of alloca instructions into scalar
registers, inserting PHI nodes as appropriate.

This function makes use of DominanceFrontier information.  This function
does not modify the CFG of the function at all.  All allocas must be from
the same function.

If AST is specified, the specified tracker is updated to reflect changes
made to the IR.
```

<a id="sym-1936649"></a>

## llvm::SSAUpdater::SSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 60 · prototype

```
llvm::SSAUpdater::SSAUpdater(SmallVectorImpl<PHINode * > * InsertedPHIs=nullptr)
```

Комментарий исходника

```
If InsertedPHIs is specified, it will be filled
in with all PHI Nodes created by rewriting.
```

<a id="sym-1936650"></a>

## llvm::SSAUpdater::~SSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 61 · prototype

```
llvm::SSAUpdater::~SSAUpdater()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936651"></a>

## llvm::SSAUpdater::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 67 · prototype

```
void llvm::SSAUpdater::Initialize(Type * Ty,StringRef Name)
```

Комментарий исходника

```
\brief Reset this object to get ready for a new set of SSA updates with
type 'Ty'.

PHI nodes get a name based on 'Name'.
```

<a id="sym-1936652"></a>

## llvm::SSAUpdater::AddAvailableValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 71 · prototype

```
void llvm::SSAUpdater::AddAvailableValue(BasicBlock * BB,Value * V)
```

Комментарий исходника

```
\brief Indicate that a rewritten value is available in the specified block
with the specified value.
```

<a id="sym-1936653"></a>

## llvm::SSAUpdater::HasValueForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 75 · prototype

```
bool llvm::SSAUpdater::HasValueForBlock(BasicBlock * BB) const
```

Комментарий исходника

```
\brief Return true if the SSAUpdater already has a value for the specified
block.
```

<a id="sym-1936654"></a>

## llvm::SSAUpdater::GetValueAtEndOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 79 · prototype

```
Value * llvm::SSAUpdater::GetValueAtEndOfBlock(BasicBlock * BB)
```

Комментарий исходника

```
\brief Construct SSA form, materializing a value that is live at the end
of the specified block.
```

<a id="sym-1936655"></a>

## llvm::SSAUpdater::GetValueInMiddleOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 101 · prototype

```
Value * llvm::SSAUpdater::GetValueInMiddleOfBlock(BasicBlock * BB)
```

Комментарий исходника

```
\brief Construct SSA form, materializing a value that is live in the
middle of the specified block.

\c GetValueInMiddleOfBlock is the same as \c GetValueAtEndOfBlock except
in one important case: if there is a definition of the rewritten value
after the 'use' in BB.  Consider code like this:

\code
X1 = ...
SomeBB:
use(X)
X2 = ...
br Cond, SomeBB, OutBB
\endcode

In this case, there are two values (X1 and X2) added to the AvailableVals
set by the client of the rewriter, and those values are both live out of
their respective blocks.  However, the use of X happens in the *middle* of
a block.  Because of this, we need to insert a new PHI node in SomeBB to
merge the appropriate values, and this value isn't live out of the block.
```

<a id="sym-1936656"></a>

## llvm::SSAUpdater::RewriteUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 110 · prototype

```
void llvm::SSAUpdater::RewriteUse(Use & U)
```

Комментарий исходника

```
\brief Rewrite a use of the symbolic value.

This handles PHI nodes, which use their value in the corresponding
predecessor. Note that this will not work if the use is supposed to be
rewritten to a value defined in the same block as the use, but above it.
Any 'AddAvailableValue's added for the use's block will be considered to
be below it.
```

<a id="sym-1936657"></a>

## llvm::SSAUpdater::RewriteUseAfterInsertions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 117 · prototype

```
void llvm::SSAUpdater::RewriteUseAfterInsertions(Use & U)
```

Комментарий исходника

```
\brief Rewrite a use like \c RewriteUse but handling in-block definitions.

This version of the method can rewrite uses in the same block as
a definition, because it assumes that all uses of a value are below any
inserted values.
```

<a id="sym-1936658"></a>

## llvm::SSAUpdater::GetValueAtEndOfBlockInternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 120 · prototype

```
Value * llvm::SSAUpdater::GetValueAtEndOfBlockInternal(BasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936659"></a>

## llvm::SSAUpdater::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 122 · prototype

```
void llvm::SSAUpdater::operator =(const SSAUpdater &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936660"></a>

## llvm::SSAUpdater::SSAUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 123 · prototype

```
llvm::SSAUpdater::SSAUpdater(const SSAUpdater &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936661"></a>

## llvm::LoadAndStorePromoter::LoadAndStorePromoter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 139 · prototype

```
llvm::LoadAndStorePromoter::LoadAndStorePromoter(ArrayRef<const Instruction * > Insts,SSAUpdater & S,StringRef Name=StringRef ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1936662"></a>

## llvm::LoadAndStorePromoter::~LoadAndStorePromoter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 141 · function

```
llvm::LoadAndStorePromoter::~LoadAndStorePromoter()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1936663"></a>

## llvm::LoadAndStorePromoter::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 148 · prototype

```
void llvm::LoadAndStorePromoter::run(const SmallVectorImpl<Instruction * > & Insts) const
```

Комментарий исходника

```
\brief This does the promotion.

Insts is a list of loads and stores to promote, and Name is the basename
for the PHIs to insert. After this is complete, the loads and stores are
removed from the code.
```

<a id="sym-1936664"></a>

## llvm::LoadAndStorePromoter::isInstInList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 154 · prototype

```
bool llvm::LoadAndStorePromoter::isInstInList(Instruction * I,const SmallVectorImpl<Instruction * > & Insts) const
```

Комментарий исходника

```
\brief Return true if the specified instruction is in the Inst list.

The Insts list is the one passed into the constructor. Clients should
implement this with a more efficient version if possible.
```

<a id="sym-1936665"></a>

## llvm::LoadAndStorePromoter::doExtraRewritesBeforeFinalDeletion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 159 · function

```
void llvm::LoadAndStorePromoter::doExtraRewritesBeforeFinalDeletion() const
```

AST · строки 159–160

```
159 Пустое тело функции.
```

<a id="sym-1936666"></a>

## llvm::LoadAndStorePromoter::replaceLoadWithValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 164 · function

```
void llvm::LoadAndStorePromoter::replaceLoadWithValue(LoadInst * LI,Value * V) const
```

AST · строки 164–165

```
164 Пустое тело функции.
```

<a id="sym-1936667"></a>

## llvm::LoadAndStorePromoter::instructionDeleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 168 · function

```
void llvm::LoadAndStorePromoter::instructionDeleted(Instruction * I) const
```

AST · строки 168–169

```
168 Пустое тело функции.
```

<a id="sym-1936668"></a>

## llvm::LoadAndStorePromoter::updateDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdater.h, строка 172 · function

```
void llvm::LoadAndStorePromoter::updateDebugInfo(Instruction * I) const
```

AST · строки 172–173

```
172 Пустое тело функции.
```

<a id="sym-1936669"></a>

## llvm::SSAUpdaterImpl::BBInfo::BBInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 56 · function

```
llvm::SSAUpdaterImpl::BBInfo::BBInfo(BlkT * ThisBB,ValT V)
```

AST · строки 56–58

```
57 Инициализирует — : BB(ThisBB), AvailableVal(V), DefBB(V ? this : nullptr), BlkNum(0), IDom(nullptr), NumPreds(0), Preds(nullptr), PHITag(nullptr)
58 Пустое тело функции.
```

<a id="sym-1936670"></a>

## llvm::SSAUpdaterImpl::SSAUpdaterImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 72 · function

```
llvm::SSAUpdaterImpl::SSAUpdaterImpl(UpdaterT * U,AvailableValsTy * A,SmallVectorImpl<PhiT * > * Ins)
```

AST · строки 72–74

```
73 Инициализирует — : Updater(U), AvailableVals(A), InsertedPHIs(Ins)
74 Пустое тело функции.
```

<a id="sym-1936671"></a>

## llvm::SSAUpdaterImpl::GetValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 80 · function

```
ValT llvm::SSAUpdaterImpl::GetValue(BlkT * BB)
```

AST · строки 80–96

```
81 Объявляет — SmallVector<BBInfo*, 100> BlockList;
82 Объявляет — BBInfo *PseudoEntry = BuildBlockList(BB, &BlockList);
85 Если (BlockList.size() == 0)
86   Объявляет — ValT V = Traits::GetUndefVal(BB, Updater);
87   Записывает в (*AvailableVals)[BB] значение V
88   Возвращает V
91 Вызывает FindDominators(&BlockList, PseudoEntry)
92 Вызывает FindPHIPlacement(&BlockList)
93 Вызывает FindAvailableVals(&BlockList)
95 Возвращает BBMap[BB]->DefBB->AvailableVal
```

<a id="sym-1936672"></a>

## llvm::SSAUpdaterImpl::BuildBlockList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 102 · function

```
BBInfo * llvm::SSAUpdaterImpl::BuildBlockList(BlkT * BB,BlockListTy * BlockList)
```

AST · строки 102–195

```
103 Объявляет — SmallVector<BBInfo*, 10> RootList;
104 Объявляет — SmallVector<BBInfo*, 64> WorkList;
106 Объявляет — BBInfo *Info = new (Allocator) BBInfo(BB, 0);
107 Записывает в BBMap[BB] значение Info
108 Вызывает WorkList.push_back(Info)
113 Объявляет — SmallVector<BlkT*, 10> Preds;
114 Цикл с условием — while (!WorkList.empty())
115   Записывает в Info значение WorkList.pop_back_val()
116   Вызывает Preds.clear()
117   Вызывает Traits::FindPredecessorBlocks(Info->BB, &Preds)
118   Записывает в Info->NumPreds значение Preds.size()
119   Если (Info->NumPreds == 0)
120     Записывает в Info->Preds значение nullptr
121   Иначе
122     Записывает в Info->Preds значение static_cast<BBInfo**> (Allocator.Allocate(Info->NumPreds * sizeof(BBInfo*), AlignOf<BBInfo*>::Alignment))
126   Цикл — for (unsigned p = 0; p != Info->NumPreds; ++p)
127     Объявляет — BlkT *Pred = Preds[p];
129     Объявляет — BBInfo*& BBMapBucket = BBMap[Pred];
130     Если (BBMapBucket)
131       Записывает в Info->Preds[p] значение BBMapBucket
132       Переходит к следующей итерации — continue;
136     Объявляет — ValT PredVal = AvailableVals->lookup(Pred);
137     Объявляет — BBInfo *PredInfo = new (Allocator) BBInfo(Pred, PredVal);
138     Записывает в BBMapBucket значение PredInfo
139     Записывает в Info->Preds[p] значение PredInfo
141     Если (PredInfo->AvailableVal)
142       Вызывает RootList.push_back(PredInfo)
143       Переходит к следующей итерации — continue;
145     Вызывает WorkList.push_back(PredInfo)
152 Объявляет — BBInfo *PseudoEntry = new (Allocator) BBInfo(nullptr, 0);
153 Объявляет — unsigned BlkNum = 1;
156 Цикл с условием — while (!RootList.empty())
157   Записывает в Info значение RootList.pop_back_val()
158   Записывает в Info->IDom значение PseudoEntry
159   Записывает в Info->BlkNum значение -1
160   Вызывает WorkList.push_back(Info)
163 Цикл с условием — while (!WorkList.empty())
164   Записывает в Info значение WorkList.back()
166   Если (Info->BlkNum == -2)
168     Записывает в Info->BlkNum значение BlkNum++
170     Если (!Info->AvailableVal)
171       Вызывает BlockList->push_back(Info)
172     Вызывает WorkList.pop_back()
173     Переходит к следующей итерации — continue;
180   Записывает в Info->BlkNum значение -2
183   Цикл — for (typename Traits::BlkSucc_iterator SI = Traits::BlkSucc_begin(Info->BB), E = Traits::BlkSucc_end(Info->BB); SI != E; ++SI)
186     Объявляет — BBInfo *SuccInfo = BBMap[*SI];
187     Если (!SuccInfo || SuccInfo->BlkNum)
188       Переходит к следующей итерации — continue;
189     Записывает в SuccInfo->BlkNum значение -1
190     Вызывает WorkList.push_back(SuccInfo)
193 Записывает в PseudoEntry->BlkNum значение BlkNum
194 Возвращает PseudoEntry
```

<a id="sym-1936673"></a>

## llvm::SSAUpdaterImpl::IntersectDominators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 201 · function

```
BBInfo * llvm::SSAUpdaterImpl::IntersectDominators(BBInfo * Blk1,BBInfo * Blk2)
```

AST · строки 201–215

```
202 Цикл с условием — while (Blk1 != Blk2)
203   Цикл с условием — while (Blk1->BlkNum < Blk2->BlkNum)
204     Записывает в Blk1 значение Blk1->IDom
205     Если (!Blk1)
206       Возвращает Blk2
208   Цикл с условием — while (Blk2->BlkNum < Blk1->BlkNum)
209     Записывает в Blk2 значение Blk2->IDom
210     Если (!Blk2)
211       Возвращает Blk1
214 Возвращает Blk1
```

<a id="sym-1936674"></a>

## llvm::SSAUpdaterImpl::FindDominators

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 227 · function

```
void llvm::SSAUpdaterImpl::FindDominators(BlockListTy * BlockList,BBInfo * PseudoEntry)
```

AST · строки 227–263

```
228 Объявляет — bool Changed;
229 Тело цикла — do
230   Записывает в Changed значение false
232   Цикл — for (typename BlockListTy::reverse_iterator I = BlockList->rbegin(), E = BlockList->rend(); I != E; ++I)
234     Объявляет — BBInfo *Info = *I;
235     Объявляет — BBInfo *NewIDom = nullptr;
238     Цикл — for (unsigned p = 0; p != Info->NumPreds; ++p)
239       Объявляет — BBInfo *Pred = Info->Preds[p];
242       Если (Pred->BlkNum == 0)
243         Записывает в Pred->AvailableVal значение Traits::GetUndefVal(Pred->BB, Updater)
244         Записывает в (*AvailableVals)[Pred->BB] значение Pred->AvailableVal
245         Записывает в Pred->DefBB значение Pred
246         Записывает в Pred->BlkNum значение PseudoEntry->BlkNum
247         Операция — PseudoEntry->BlkNum++
250       Если (!NewIDom)
251         Записывает в NewIDom значение Pred
252       Иначе
253         Записывает в NewIDom значение IntersectDominators(NewIDom, Pred)
257     Если (NewIDom && NewIDom != Info->IDom)
258       Записывает в Info->IDom значение NewIDom
259       Записывает в Changed значение true
229 Условие продолжения — (Changed)
```

<a id="sym-1936675"></a>

## llvm::SSAUpdaterImpl::IsDefInDomFrontier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 269 · function

```
bool llvm::SSAUpdaterImpl::IsDefInDomFrontier(const BBInfo * Pred,const BBInfo * IDom)
```

AST · строки 269–275

```
270 Цикл — for (; Pred != IDom; Pred = Pred->IDom)
271   Если (Pred->DefBB == Pred)
272     Возвращает true
274 Возвращает false
```

<a id="sym-1936676"></a>

## llvm::SSAUpdaterImpl::FindPHIPlacement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 281 · function

```
void llvm::SSAUpdaterImpl::FindPHIPlacement(BlockListTy * BlockList)
```

AST · строки 281–311

```
282 Объявляет — bool Changed;
283 Тело цикла — do
284   Записывает в Changed значение false
286   Цикл — for (typename BlockListTy::reverse_iterator I = BlockList->rbegin(), E = BlockList->rend(); I != E; ++I)
288     Объявляет — BBInfo *Info = *I;
291     Если (Info->DefBB == Info)
292       Переходит к следующей итерации — continue;
295     Объявляет — BBInfo *NewDefBB = Info->IDom->DefBB;
296     Цикл — for (unsigned p = 0; p != Info->NumPreds; ++p)
297       Если (IsDefInDomFrontier(Info->Preds[p], Info->IDom))
299         Записывает в NewDefBB значение Info
300         Выходит из ближайшего цикла или switch — break;
305     Если (NewDefBB != Info->DefBB)
306       Записывает в Info->DefBB значение NewDefBB
307       Записывает в Changed значение true
283 Условие продолжения — (Changed)
```

<a id="sym-1936677"></a>

## llvm::SSAUpdaterImpl::FindAvailableVals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 318 · function

```
void llvm::SSAUpdaterImpl::FindAvailableVals(BlockListTy * BlockList)
```

AST · строки 318–373

```
322 Цикл — for (typename BlockListTy::iterator I = BlockList->begin(), E = BlockList->end(); I != E; ++I)
324   Объявляет — BBInfo *Info = *I;
326   Если (Info->DefBB != Info)
327     Переходит к следующей итерации — continue;
330   Вызывает FindExistingPHI(Info->BB, BlockList)
331   Если (Info->AvailableVal)
332     Переходит к следующей итерации — continue;
334   Объявляет — ValT PHI = Traits::CreateEmptyPHI(Info->BB, Info->NumPreds, Updater);
335   Записывает в Info->AvailableVal значение PHI
336   Записывает в (*AvailableVals)[Info->BB] значение PHI
341 Цикл — for (typename BlockListTy::reverse_iterator I = BlockList->rbegin(), E = BlockList->rend(); I != E; ++I)
343   Объявляет — BBInfo *Info = *I;
345   Если (Info->DefBB != Info)
348     Если (Info->NumPreds > 1)
349       Записывает в (*AvailableVals)[Info->BB] значение Info->DefBB->AvailableVal
350     Переходит к следующей итерации — continue;
354   Объявляет — PhiT *PHI = Traits::ValueIsNewPHI(Info->AvailableVal, Updater);
355   Если (!PHI)
356     Переходит к следующей итерации — continue;
359   Цикл — for (unsigned p = 0; p != Info->NumPreds; ++p)
360     Объявляет — BBInfo *PredInfo = Info->Preds[p];
361     Объявляет — BlkT *Pred = PredInfo->BB;
363     Если (PredInfo->DefBB != PredInfo)
364       Записывает в PredInfo значение PredInfo->DefBB
365     Вызывает Traits::AddPHIOperand(PHI, PredInfo->AvailableVal, Pred)
368   Вызывает DEBUG(dbgs() << "  Inserted PHI: " << *PHI << "\n")
371   Если (InsertedPHIs)
371     Вызывает InsertedPHIs->push_back(PHI)
```

<a id="sym-1936678"></a>

## llvm::SSAUpdaterImpl::FindExistingPHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 377 · function

```
void llvm::SSAUpdaterImpl::FindExistingPHI(BlkT * BB,BlockListTy * BlockList)
```

AST · строки 377–392

```
378 Цикл — for (typename BlkT::iterator BBI = BB->begin(), BBE = BB->end(); BBI != BBE; ++BBI)
380   Объявляет — PhiT *SomePHI = Traits::InstrIsPHI(BBI);
381   Если (!SomePHI)
382     Выходит из ближайшего цикла или switch — break;
383   Если (CheckIfPHIMatches(SomePHI))
384     Вызывает RecordMatchingPHIs(BlockList)
385     Выходит из ближайшего цикла или switch — break;
388   Цикл — for (typename BlockListTy::iterator I = BlockList->begin(), E = BlockList->end(); I != E; ++I)
390     Записывает в (*I)->PHITag значение nullptr
```

<a id="sym-1936679"></a>

## llvm::SSAUpdaterImpl::CheckIfPHIMatches

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 396 · function

```
bool llvm::SSAUpdaterImpl::CheckIfPHIMatches(PhiT * PHI)
```

AST · строки 396–439

```
397 Объявляет — SmallVector<PhiT*, 20> WorkList;
398 Вызывает WorkList.push_back(PHI)
401 Записывает в BBMap[PHI->getParent()]->PHITag значение PHI
403 Цикл с условием — while (!WorkList.empty())
404   Записывает в PHI значение WorkList.pop_back_val()
407   Цикл — for (typename Traits::PHI_iterator I = Traits::PHI_begin(PHI), E = Traits::PHI_end(PHI); I != E; ++I)
409     Объявляет — ValT IncomingVal = I.getIncomingValue();
410     Объявляет — BBInfo *PredInfo = BBMap[I.getIncomingBlock()];
412     Если (PredInfo->DefBB != PredInfo)
413       Записывает в PredInfo значение PredInfo->DefBB
416     Если (PredInfo->AvailableVal)
417       Если (IncomingVal == PredInfo->AvailableVal)
418         Переходит к следующей итерации — continue;
419       Возвращает false
423     Объявляет — PhiT *IncomingPHIVal = Traits::ValueIsPHI(IncomingVal, Updater);
424     Если (!IncomingPHIVal || IncomingPHIVal->getParent() != PredInfo->BB)
425       Возвращает false
428     Если (PredInfo->PHITag)
429       Если (IncomingPHIVal == PredInfo->PHITag)
430         Переходит к следующей итерации — continue;
431       Возвращает false
433     Записывает в PredInfo->PHITag значение IncomingPHIVal
435     Вызывает WorkList.push_back(IncomingPHIVal)
438 Возвращает true
```

<a id="sym-1936680"></a>

## llvm::SSAUpdaterImpl::RecordMatchingPHIs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SSAUpdaterImpl.h, строка 443 · function

```
void llvm::SSAUpdaterImpl::RecordMatchingPHIs(BlockListTy * BlockList)
```

AST · строки 443–452

```
444 Цикл — for (typename BlockListTy::iterator I = BlockList->begin(), E = BlockList->end(); I != E; ++I)
446   Если (PhiT *PHI = (*I)->PHITag)
447     Объявляет — BlkT *BB = PHI->getParent();
448     Объявляет — ValT PHIVal = Traits::GetPHIValue(PHI);
449     Записывает в (*AvailableVals)[BB] значение PHIVal
450     Записывает в BBMap[BB]->AvailableVal значение PHIVal
```

<a id="sym-1936681"></a>

## llvm::IVVisitor::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 39 · prototype

```
void llvm::IVVisitor::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936682"></a>

## llvm::IVVisitor::IVVisitor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 42 · function

```
llvm::IVVisitor::IVVisitor()
```

AST · строки 42–42

```
42 Инициализирует — : DT(nullptr), ShouldSplitOverflowIntrinsics(false)
42 Пустое тело функции.
```

<a id="sym-1936683"></a>

## llvm::IVVisitor::~IVVisitor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 43 · function

```
llvm::IVVisitor::~IVVisitor()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1936684"></a>

## llvm::IVVisitor::getDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 45 · function

```
const DominatorTree * llvm::IVVisitor::getDomTree() const
```

AST · строки 45–45

```
45 Возвращает DT
```

<a id="sym-1936685"></a>

## llvm::IVVisitor::shouldSplitOverflowInstrinsics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 47 · function

```
bool llvm::IVVisitor::shouldSplitOverflowInstrinsics() const
```

AST · строки 47–49

```
48 Возвращает ShouldSplitOverflowIntrinsics
```

<a id="sym-1936686"></a>

## llvm::IVVisitor::setSplitOverflowIntrinsics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 50 · function

```
void llvm::IVVisitor::setSplitOverflowIntrinsics()
```

AST · строки 50–53

```
51 Записывает в ShouldSplitOverflowIntrinsics значение true
52 Вызывает assert(DT && "Splitting overflow intrinsics requires a DomTree.")
```

<a id="sym-1936687"></a>

## llvm::IVVisitor::visitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 55 · prototype

```
void llvm::IVVisitor::visitCast(CastInst * Cast)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936688"></a>

## llvm::simplifyUsersOfIV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 60 · prototype

```
bool llvm::simplifyUsersOfIV(PHINode * CurrIV,ScalarEvolution * SE,LPPassManager * LPM,SmallVectorImpl<WeakVH> & Dead,IVVisitor * V=nullptr)
```

Комментарий исходника

```
simplifyUsersOfIV - Simplify instructions that use this induction variable
by using ScalarEvolution to analyze the IV's recurrence.
```

<a id="sym-1936689"></a>

## llvm::simplifyLoopIVs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyIndVar.h, строка 65 · prototype

```
bool llvm::simplifyLoopIVs(Loop * L,ScalarEvolution * SE,LPPassManager * LPM,SmallVectorImpl<WeakVH> & Dead)
```

Комментарий исходника

```
SimplifyLoopIVs - Simplify users of induction variables within this
loop. This does not actually change or add IVs.
```

<a id="sym-1936690"></a>

## llvm::FortifiedLibCallSimplifier::FortifiedLibCallSimplifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 44 · prototype

```
llvm::FortifiedLibCallSimplifier::FortifiedLibCallSimplifier(const TargetLibraryInfo * TLI,bool OnlyLowerUnknownSize=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936691"></a>

## llvm::FortifiedLibCallSimplifier::optimizeCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 51 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeCall(CallInst * CI)
```

Комментарий исходника

```
\brief Take the given call instruction and return a more
optimal value to replace the instruction with or 0 if a more
optimal form can't be found.
The call must not be an indirect call.
```

<a id="sym-1936692"></a>

## llvm::FortifiedLibCallSimplifier::optimizeMemCpyChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 54 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeMemCpyChk(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936693"></a>

## llvm::FortifiedLibCallSimplifier::optimizeMemMoveChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 55 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeMemMoveChk(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936694"></a>

## llvm::FortifiedLibCallSimplifier::optimizeMemSetChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 56 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeMemSetChk(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936695"></a>

## llvm::FortifiedLibCallSimplifier::optimizeStrpCpyChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 59 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeStrpCpyChk(CallInst * CI,IRBuilder<> & B,LibFunc::Func Func)
```

Комментарий исходника

```
Str/Stp cpy are similar enough to be handled in the same functions.
```

<a id="sym-1936696"></a>

## llvm::FortifiedLibCallSimplifier::optimizeStrpNCpyChk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 60 · prototype

```
Value * llvm::FortifiedLibCallSimplifier::optimizeStrpNCpyChk(CallInst * CI,IRBuilder<> & B,LibFunc::Func Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936697"></a>

## llvm::FortifiedLibCallSimplifier::isFortifiedCallFoldable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 64 · prototype

```
bool llvm::FortifiedLibCallSimplifier::isFortifiedCallFoldable(CallInst * CI,unsigned ObjSizeOp,unsigned SizeOp,bool isString)
```

Комментарий исходника

```
\brief Checks whether the call \p CI to a fortified libcall is foldable
to the non-fortified version.
```

<a id="sym-1936698"></a>

## llvm::LibCallSimplifier::replaceAllUsesWithDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 83 · prototype

```
void llvm::LibCallSimplifier::replaceAllUsesWithDefault(Instruction * I,Value * With)
```

Комментарий исходника

```
\brief Internal wrapper for RAUW that is the default implementation.

Other users may provide an alternate function with this signature instead
of this one.
```

<a id="sym-1936699"></a>

## llvm::LibCallSimplifier::replaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 86 · prototype

```
void llvm::LibCallSimplifier::replaceAllUsesWith(Instruction * I,Value * With)
```

Комментарий исходника

```
\brief Replace an instruction's uses with a value using our replacer.
```

<a id="sym-1936700"></a>

## llvm::LibCallSimplifier::LibCallSimplifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 89 · prototype

```
llvm::LibCallSimplifier::LibCallSimplifier(const DataLayout & DL,const TargetLibraryInfo * TLI,function_ref<void (Instruction *,Value *)> Replacer=& replaceAllUsesWithDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936701"></a>

## llvm::LibCallSimplifier::optimizeCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 100 · prototype

```
Value * llvm::LibCallSimplifier::optimizeCall(CallInst * CI)
```

Комментарий исходника

```
optimizeCall - Take the given call instruction and return a more
optimal value to replace the instruction with or 0 if a more
optimal form can't be found.  Note that the returned value may
be equal to the instruction being optimized.  In this case all
other instructions that use the given instruction were modified
and the given instruction is dead.
The call must not be an indirect call.
```

<a id="sym-1936702"></a>

## llvm::LibCallSimplifier::optimizeStrCat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 104 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrCat(CallInst * CI,IRBuilder<> & B)
```

Комментарий исходника

```
String and Memory Library Call Optimizations
```

<a id="sym-1936703"></a>

## llvm::LibCallSimplifier::optimizeStrNCat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 105 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrNCat(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936704"></a>

## llvm::LibCallSimplifier::optimizeStrChr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 106 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrChr(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936705"></a>

## llvm::LibCallSimplifier::optimizeStrRChr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 107 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrRChr(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936706"></a>

## llvm::LibCallSimplifier::optimizeStrCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 108 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrCmp(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936707"></a>

## llvm::LibCallSimplifier::optimizeStrNCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 109 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrNCmp(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936708"></a>

## llvm::LibCallSimplifier::optimizeStrCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 110 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrCpy(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936709"></a>

## llvm::LibCallSimplifier::optimizeStpCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 111 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStpCpy(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936710"></a>

## llvm::LibCallSimplifier::optimizeStrNCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 112 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrNCpy(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936711"></a>

## llvm::LibCallSimplifier::optimizeStrLen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 113 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrLen(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936712"></a>

## llvm::LibCallSimplifier::optimizeStrPBrk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 114 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrPBrk(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936713"></a>

## llvm::LibCallSimplifier::optimizeStrTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 115 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrTo(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936714"></a>

## llvm::LibCallSimplifier::optimizeStrSpn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 116 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrSpn(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936715"></a>

## llvm::LibCallSimplifier::optimizeStrCSpn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 117 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrCSpn(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936716"></a>

## llvm::LibCallSimplifier::optimizeStrStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 118 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStrStr(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936717"></a>

## llvm::LibCallSimplifier::optimizeMemChr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 119 · prototype

```
Value * llvm::LibCallSimplifier::optimizeMemChr(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936718"></a>

## llvm::LibCallSimplifier::optimizeMemCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 120 · prototype

```
Value * llvm::LibCallSimplifier::optimizeMemCmp(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936719"></a>

## llvm::LibCallSimplifier::optimizeMemCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 121 · prototype

```
Value * llvm::LibCallSimplifier::optimizeMemCpy(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936720"></a>

## llvm::LibCallSimplifier::optimizeMemMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 122 · prototype

```
Value * llvm::LibCallSimplifier::optimizeMemMove(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936721"></a>

## llvm::LibCallSimplifier::optimizeMemSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 123 · prototype

```
Value * llvm::LibCallSimplifier::optimizeMemSet(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936722"></a>

## llvm::LibCallSimplifier::optimizeStringMemoryLibCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 125 · prototype

```
Value * llvm::LibCallSimplifier::optimizeStringMemoryLibCall(CallInst * CI,IRBuilder<> & B)
```

Комментарий исходника

```
Wrapper for all String/Memory Library Call Optimizations
```

<a id="sym-1936723"></a>

## llvm::LibCallSimplifier::optimizeUnaryDoubleFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 128 · prototype

```
Value * llvm::LibCallSimplifier::optimizeUnaryDoubleFP(CallInst * CI,IRBuilder<> & B,bool CheckRetType)
```

Комментарий исходника

```
Math Library Optimizations
```

<a id="sym-1936724"></a>

## llvm::LibCallSimplifier::optimizeBinaryDoubleFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 129 · prototype

```
Value * llvm::LibCallSimplifier::optimizeBinaryDoubleFP(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936725"></a>

## llvm::LibCallSimplifier::optimizeCos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 130 · prototype

```
Value * llvm::LibCallSimplifier::optimizeCos(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936726"></a>

## llvm::LibCallSimplifier::optimizePow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 131 · prototype

```
Value * llvm::LibCallSimplifier::optimizePow(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936727"></a>

## llvm::LibCallSimplifier::optimizeExp2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 132 · prototype

```
Value * llvm::LibCallSimplifier::optimizeExp2(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936728"></a>

## llvm::LibCallSimplifier::optimizeFabs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 133 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFabs(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936729"></a>

## llvm::LibCallSimplifier::optimizeSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 134 · prototype

```
Value * llvm::LibCallSimplifier::optimizeSqrt(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936730"></a>

## llvm::LibCallSimplifier::optimizeSinCosPi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 135 · prototype

```
Value * llvm::LibCallSimplifier::optimizeSinCosPi(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936731"></a>

## llvm::LibCallSimplifier::optimizeFFS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 138 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFFS(CallInst * CI,IRBuilder<> & B)
```

Комментарий исходника

```
Integer Library Call Optimizations
```

<a id="sym-1936732"></a>

## llvm::LibCallSimplifier::optimizeAbs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 139 · prototype

```
Value * llvm::LibCallSimplifier::optimizeAbs(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936733"></a>

## llvm::LibCallSimplifier::optimizeIsDigit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 140 · prototype

```
Value * llvm::LibCallSimplifier::optimizeIsDigit(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936734"></a>

## llvm::LibCallSimplifier::optimizeIsAscii

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 141 · prototype

```
Value * llvm::LibCallSimplifier::optimizeIsAscii(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936735"></a>

## llvm::LibCallSimplifier::optimizeToAscii

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 142 · prototype

```
Value * llvm::LibCallSimplifier::optimizeToAscii(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936736"></a>

## llvm::LibCallSimplifier::optimizeErrorReporting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 145 · prototype

```
Value * llvm::LibCallSimplifier::optimizeErrorReporting(CallInst * CI,IRBuilder<> & B,int StreamArg=-1)
```

Комментарий исходника

```
Formatting and IO Library Call Optimizations
```

<a id="sym-1936737"></a>

## llvm::LibCallSimplifier::optimizePrintF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 147 · prototype

```
Value * llvm::LibCallSimplifier::optimizePrintF(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936738"></a>

## llvm::LibCallSimplifier::optimizeSPrintF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 148 · prototype

```
Value * llvm::LibCallSimplifier::optimizeSPrintF(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936739"></a>

## llvm::LibCallSimplifier::optimizeFPrintF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 149 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFPrintF(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936740"></a>

## llvm::LibCallSimplifier::optimizeFWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 150 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFWrite(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936741"></a>

## llvm::LibCallSimplifier::optimizeFPuts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 151 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFPuts(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936742"></a>

## llvm::LibCallSimplifier::optimizePuts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 152 · prototype

```
Value * llvm::LibCallSimplifier::optimizePuts(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936743"></a>

## llvm::LibCallSimplifier::emitStrLenMemCpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 155 · prototype

```
Value * llvm::LibCallSimplifier::emitStrLenMemCpy(Value * Src,Value * Dst,uint64_t Len,IRBuilder<> & B)
```

Комментарий исходника

```
Helper methods
```

<a id="sym-1936744"></a>

## llvm::LibCallSimplifier::classifyArgUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 156 · prototype

```
void llvm::LibCallSimplifier::classifyArgUse(Value * Val,BasicBlock * BB,bool IsFloat,SmallVectorImpl<CallInst * > & SinCalls,SmallVectorImpl<CallInst * > & CosCalls,SmallVectorImpl<CallInst * > & SinCosCalls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936745"></a>

## llvm::LibCallSimplifier::replaceTrigInsts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 160 · prototype

```
void llvm::LibCallSimplifier::replaceTrigInsts(SmallVectorImpl<CallInst * > & Calls,Value * Res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936746"></a>

## llvm::LibCallSimplifier::optimizePrintFString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 161 · prototype

```
Value * llvm::LibCallSimplifier::optimizePrintFString(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936747"></a>

## llvm::LibCallSimplifier::optimizeSPrintFString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 162 · prototype

```
Value * llvm::LibCallSimplifier::optimizeSPrintFString(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936748"></a>

## llvm::LibCallSimplifier::optimizeFPrintFString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 163 · prototype

```
Value * llvm::LibCallSimplifier::optimizeFPrintFString(CallInst * CI,IRBuilder<> & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936749"></a>

## llvm::LibCallSimplifier::hasFloatVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SimplifyLibCalls.h, строка 167 · prototype

```
bool llvm::LibCallSimplifier::hasFloatVersion(StringRef FuncName)
```

Комментарий исходника

```
hasFloatVersion - Checks if there is a float version of the specified
function by checking for an existing function with name FuncName + f
```

<a id="sym-1936750"></a>

## llvm::SymbolRewriter::RewriteDescriptor::RewriteDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 63 · prototype

```
llvm::SymbolRewriter::RewriteDescriptor::RewriteDescriptor(const RewriteDescriptor &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1936751"></a>

## llvm::SymbolRewriter::RewriteDescriptor::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 66 · prototype

```
const RewriteDescriptor & llvm::SymbolRewriter::RewriteDescriptor::operator =(const RewriteDescriptor &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1936752"></a>

## llvm::SymbolRewriter::RewriteDescriptor::~RewriteDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 76 · function

```
llvm::SymbolRewriter::RewriteDescriptor::~RewriteDescriptor()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1936753"></a>

## llvm::SymbolRewriter::RewriteDescriptor::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 78 · function

```
Type llvm::SymbolRewriter::RewriteDescriptor::getType() const
```

AST · строки 78–78

```
78 Возвращает Kind
```

<a id="sym-1936754"></a>

## llvm::SymbolRewriter::RewriteDescriptor::performOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 80 · prototype

```
bool llvm::SymbolRewriter::RewriteDescriptor::performOnModule(Module & M)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936755"></a>

## llvm::SymbolRewriter::RewriteDescriptor::RewriteDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 83 · function

```
llvm::SymbolRewriter::RewriteDescriptor::RewriteDescriptor(Type T)
```

AST · строки 83–83

```
83 Инициализирует — : Kind(T)
83 Пустое тело функции.
```

<a id="sym-1936756"></a>

## llvm::SymbolRewriter::RewriteMapParser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 93 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parse(const std::string & MapFile,RewriteDescriptorList * Descriptors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936757"></a>

## llvm::SymbolRewriter::RewriteMapParser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 96 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parse(std::unique_ptr<MemoryBuffer> & MapFile,RewriteDescriptorList * DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936758"></a>

## llvm::SymbolRewriter::RewriteMapParser::parseEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 97 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parseEntry(yaml::Stream & Stream,yaml::KeyValueNode & Entry,RewriteDescriptorList * DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936759"></a>

## llvm::SymbolRewriter::RewriteMapParser::parseRewriteFunctionDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 99 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parseRewriteFunctionDescriptor(yaml::Stream & Stream,yaml::ScalarNode * Key,yaml::MappingNode * Value,RewriteDescriptorList * DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936760"></a>

## llvm::SymbolRewriter::RewriteMapParser::parseRewriteGlobalVariableDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 103 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parseRewriteGlobalVariableDescriptor(yaml::Stream & Stream,yaml::ScalarNode * Key,yaml::MappingNode * Value,RewriteDescriptorList * DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936761"></a>

## llvm::SymbolRewriter::RewriteMapParser::parseRewriteGlobalAliasDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 107 · prototype

```
bool llvm::SymbolRewriter::RewriteMapParser::parseRewriteGlobalAliasDescriptor(yaml::Stream & YS,yaml::ScalarNode * K,yaml::MappingNode * V,RewriteDescriptorList * DL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936762"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 122 · function

```
SymbolRewriter::RewriteDescriptor * llvm::ilist_traits::createSentinel() const
```

AST · строки 122–132

```
131 Возвращает static_cast<SymbolRewriter::RewriteDescriptor *>(&Sentinel)
```

<a id="sym-1936763"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 133 · function

```
void llvm::ilist_traits::destroySentinel(SymbolRewriter::RewriteDescriptor *)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1936764"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 135 · function

```
SymbolRewriter::RewriteDescriptor * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает createSentinel()
```

<a id="sym-1936765"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 140 · function

```
SymbolRewriter::RewriteDescriptor * llvm::ilist_traits::ensureHead(SymbolRewriter::RewriteDescriptor * &) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает createSentinel()
```

<a id="sym-1936766"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 144 · function

```
void llvm::ilist_traits::noteHead(SymbolRewriter::RewriteDescriptor *,SymbolRewriter::RewriteDescriptor *)
```

AST · строки 144–145

```
145 Пустое тело функции.
```

<a id="sym-1936767"></a>

## llvm::createRewriteSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 148 · prototype

```
ModulePass * llvm::createRewriteSymbolsPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936768"></a>

## llvm::createRewriteSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/SymbolRewriter.h, строка 149 · prototype

```
ModulePass * llvm::createRewriteSymbolsPass(SymbolRewriter::RewriteDescriptorList &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936769"></a>

## llvm::UnifyFunctionExitNodes::UnifyFunctionExitNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 30 · function

```
llvm::UnifyFunctionExitNodes::UnifyFunctionExitNodes()
```

AST · строки 30–33

```
30 Инициализирует — : FunctionPass(ID), ReturnBlock(nullptr), UnwindBlock(nullptr)
32 Вызывает initializeUnifyFunctionExitNodesPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1936770"></a>

## llvm::UnifyFunctionExitNodes::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 36 · prototype

```
void llvm::UnifyFunctionExitNodes::getAnalysisUsage(AnalysisUsage & AU) const
```

Комментарий исходника

```
We can preserve non-critical-edgeness when we unify function exit nodes
```

<a id="sym-1936771"></a>

## llvm::UnifyFunctionExitNodes::getReturnBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 41 · function

```
BasicBlock * llvm::UnifyFunctionExitNodes::getReturnBlock() const
```

AST · строки 41–41

```
41 Возвращает ReturnBlock
```

<a id="sym-1936772"></a>

## llvm::UnifyFunctionExitNodes::getUnwindBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 42 · function

```
BasicBlock * llvm::UnifyFunctionExitNodes::getUnwindBlock() const
```

AST · строки 42–42

```
42 Возвращает UnwindBlock
```

<a id="sym-1936773"></a>

## llvm::UnifyFunctionExitNodes::getUnreachableBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 43 · function

```
BasicBlock * llvm::UnifyFunctionExitNodes::getUnreachableBlock() const
```

AST · строки 43–43

```
43 Возвращает UnreachableBlock
```

<a id="sym-1936774"></a>

## llvm::UnifyFunctionExitNodes::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 45 · prototype

```
bool llvm::UnifyFunctionExitNodes::runOnFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936775"></a>

## llvm::createUnifyFunctionExitNodesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnifyFunctionExitNodes.h, строка 48 · prototype

```
Pass * llvm::createUnifyFunctionExitNodesPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936776"></a>

## llvm::UnrollLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnrollLoop.h, строка 30 · prototype

```
bool llvm::UnrollLoop(Loop * L,unsigned Count,unsigned TripCount,bool AllowRuntime,bool AllowExpensiveTripCount,unsigned TripMultiple,LoopInfo * LI,Pass * PP,LPPassManager * LPM,AssumptionCache * AC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936777"></a>

## llvm::UnrollRuntimeLoopProlog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnrollLoop.h, строка 35 · prototype

```
bool llvm::UnrollRuntimeLoopProlog(Loop * L,unsigned Count,bool AllowExpensiveTripCount,LoopInfo * LI,LPPassManager * LPM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936778"></a>

## llvm::GetUnrollMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/UnrollLoop.h, строка 39 · prototype

```
MDNode * llvm::GetUnrollMetadata(MDNode * LoopID,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936779"></a>

## llvm::ValueMapTypeRemapper::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 28 · prototype

```
void llvm::ValueMapTypeRemapper::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936780"></a>

## llvm::ValueMapTypeRemapper::~ValueMapTypeRemapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 30 · function

```
llvm::ValueMapTypeRemapper::~ValueMapTypeRemapper()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1936781"></a>

## llvm::ValueMapTypeRemapper::remapType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 34 · prototype

```
Type * llvm::ValueMapTypeRemapper::remapType(Type * SrcTy)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936782"></a>

## llvm::ValueMaterializer::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 40 · prototype

```
void llvm::ValueMaterializer::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1936783"></a>

## llvm::ValueMaterializer::~ValueMaterializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 42 · function

```
llvm::ValueMaterializer::~ValueMaterializer()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1936784"></a>

## llvm::ValueMaterializer::materializeValueFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 47 · prototype

```
Value * llvm::ValueMaterializer::materializeValueFor(Value * V)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1936785"></a>

## llvm::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 71 · function

```
RemapFlags llvm::operator |(RemapFlags LHS,RemapFlags RHS)
```

AST · строки 71–73

```
72 Возвращает RemapFlags(unsigned(LHS)|unsigned(RHS))
```

<a id="sym-1936786"></a>

## llvm::MapValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 75 · prototype

```
Value * llvm::MapValue(const Value * V,ValueToValueMapTy & VM,RemapFlags Flags=RF_None,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936787"></a>

## llvm::MapMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 80 · prototype

```
Metadata * llvm::MapMetadata(const Metadata * MD,ValueToValueMapTy & VM,RemapFlags Flags=RF_None,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936788"></a>

## llvm::MapMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 86 · prototype

```
MDNode * llvm::MapMetadata(const MDNode * MD,ValueToValueMapTy & VM,RemapFlags Flags=RF_None,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

Комментарий исходника

```
MapMetadata - provide versions that preserve type safety for MDNodes.
```

<a id="sym-1936789"></a>

## llvm::RemapInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 91 · prototype

```
void llvm::RemapInstruction(Instruction * I,ValueToValueMapTy & VM,RemapFlags Flags=RF_None,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936790"></a>

## llvm::MapValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Utils/ValueMapper.h, строка 97 · function

```
Constant * llvm::MapValue(const Constant * V,ValueToValueMapTy & VM,RemapFlags Flags=RF_None,ValueMapTypeRemapper * TypeMapper=nullptr,ValueMaterializer * Materializer=nullptr)
```

AST · строки 97–103

```
101 Возвращает cast<Constant>(MapValue((const Value*)V, VM, Flags, TypeMapper, Materializer))
```

<a id="sym-1936791"></a>

## llvm::VectorizeConfig::VectorizeConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Vectorize.h, строка 106 · prototype

```
llvm::VectorizeConfig::VectorizeConfig()
```

Комментарий исходника

```
@brief Initialize the VectorizeConfig from command line options.
```

<a id="sym-1936792"></a>

## llvm::createBBVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Vectorize.h, строка 114 · prototype

```
BasicBlockPass * llvm::createBBVectorizePass(const VectorizeConfig & C=VectorizeConfig ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1936793"></a>

## llvm::createLoopVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Vectorize.h, строка 120 · prototype

```
Pass * llvm::createLoopVectorizePass(bool NoUnrolling=false,bool AlwaysVectorize=true)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

LoopVectorize - Create a loop vectorization pass.
```

<a id="sym-1936794"></a>

## llvm::createSLPVectorizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Vectorize.h, строка 127 · prototype

```
Pass * llvm::createSLPVectorizerPass()
```

Комментарий исходника

```
===----------------------------------------------------------------------===//

SLPVectorizer - Create a bottom-up SLP vectorizer pass.
```

<a id="sym-1936795"></a>

## llvm::vectorizeBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Transforms/Vectorize.h, строка 139 · prototype

```
bool llvm::vectorizeBasicBlock(Pass * P,BasicBlock & BB,const VectorizeConfig & C=VectorizeConfig ())
```

Комментарий исходника

```
//

@brief Vectorize the BasicBlock.

@param BB The BasicBlock to be vectorized
@param P  The current running pass, should require AliasAnalysis and
ScalarEvolution. After the vectorization, AliasAnalysis,
ScalarEvolution and CFG are preserved.

@return True if the BB is changed, false otherwise.
```

<a id="sym-1936796"></a>

## llvm_assert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/llvm_assert/assert.h, строка 34 · prototype

```
void llvm_assert(const char * _Message,const char * _File,unsigned _Line,const char * _Function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936797"></a>

## mz_free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 247 · prototype

```
void mz_free(void * p)
```

Комментарий исходника

```
mz_free() internally uses the MZ_FREE() macro (which by default calls free()
unless you've modified the MZ_MALLOC macro) to release a block allocated from
the heap.
```

<a id="sym-1936798"></a>

## mz_adler32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 252 · prototype

```
mz_ulong mz_adler32(mz_ulong adler,const unsigned char * ptr,size_t buf_len)
```

Комментарий исходника

```
mz_adler32() returns the initial adler-32 value to use when called with
ptr==NULL.
```

<a id="sym-1936799"></a>

## mz_crc32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 257 · prototype

```
mz_ulong mz_crc32(mz_ulong crc,const unsigned char * ptr,size_t buf_len)
```

Комментарий исходника

```
mz_crc32() returns the initial CRC-32 value to use when called with
ptr==NULL.
```

<a id="sym-1936800"></a>

## mz_version

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 357 · prototype

```
const char * mz_version(void)
```

Комментарий исходника

```
Returns the version string of miniz.c.
```

<a id="sym-1936801"></a>

## mz_deflateInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 372 · prototype

```
int mz_deflateInit(mz_streamp pStream,int level)
```

Комментарий исходника

```
MZ_MEM_ERROR on out of memory.
```

<a id="sym-1936802"></a>

## mz_deflateInit2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 381 · prototype

```
int mz_deflateInit2(mz_streamp pStream,int level,int method,int window_bits,int mem_level,int strategy)
```

Комментарий исходника

```
mem_level must be between [1, 9] (it's checked but ignored by miniz.c)
```

<a id="sym-1936803"></a>

## mz_deflateReset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 386 · prototype

```
int mz_deflateReset(mz_streamp pStream)
```

Комментарий исходника

```
Quickly resets a compressor without having to reallocate anything. Same as
calling mz_deflateEnd() followed by mz_deflateInit()/mz_deflateInit2().
```

<a id="sym-1936804"></a>

## mz_deflate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 406 · prototype

```
int mz_deflate(mz_streamp pStream,int flush)
```

Комментарий исходника

```
MZ_BUF_ERROR if no forward progress is possible because the input and/or
output buffers are empty. (Fill up the input buffer or free up some output
space and try again.)
```

<a id="sym-1936805"></a>

## mz_deflateEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 412 · prototype

```
int mz_deflateEnd(mz_streamp pStream)
```

Комментарий исходника

```
MZ_STREAM_ERROR if the stream is bogus.
```

<a id="sym-1936806"></a>

## mz_deflateBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 417 · prototype

```
mz_ulong mz_deflateBound(mz_streamp pStream,mz_ulong source_len)
```

Комментарий исходника

```
mz_deflateBound() returns a (very) conservative upper bound on the amount of
data that could be generated by deflate(), assuming flush is set to only
MZ_NO_FLUSH or MZ_FINISH.
```

<a id="sym-1936807"></a>

## mz_compress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 422 · prototype

```
int mz_compress(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len)
```

Комментарий исходника

```
Returns MZ_OK on success, or one of the error codes from mz_deflate() on
failure.
```

<a id="sym-1936808"></a>

## mz_compress2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 424 · prototype

```
int mz_compress2(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936809"></a>

## mz_compressBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 429 · prototype

```
mz_ulong mz_compressBound(mz_ulong source_len)
```

Комментарий исходника

```
mz_compressBound() returns a (very) conservative upper bound on the amount of
data that could be generated by calling mz_compress().
```

<a id="sym-1936810"></a>

## mz_inflateInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 432 · prototype

```
int mz_inflateInit(mz_streamp pStream)
```

Комментарий исходника

```
Initializes a decompressor.
```

<a id="sym-1936811"></a>

## mz_inflateInit2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 439 · prototype

```
int mz_inflateInit2(mz_streamp pStream,int window_bits)
```

Комментарий исходника

```
window_bits must be MZ_DEFAULT_WINDOW_BITS (to parse zlib header/footer) or
-MZ_DEFAULT_WINDOW_BITS (raw deflate).
```

<a id="sym-1936812"></a>

## mz_inflateReset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 443 · prototype

```
int mz_inflateReset(mz_streamp pStream)
```

Комментарий исходника

```
Quickly resets a compressor without having to reallocate anything. Same as
calling mz_inflateEnd() followed by mz_inflateInit()/mz_inflateInit2().
```

<a id="sym-1936813"></a>

## mz_inflate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 471 · prototype

```
int mz_inflate(mz_streamp pStream,int flush)
```

Комментарий исходника

```
with more input data, or with more room in the output buffer (except when
using single call decompression, described above).
```

<a id="sym-1936814"></a>

## mz_inflateEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 474 · prototype

```
int mz_inflateEnd(mz_streamp pStream)
```

Комментарий исходника

```
Deinitializes a decompressor.
```

<a id="sym-1936815"></a>

## mz_uncompress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 479 · prototype

```
int mz_uncompress(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len)
```

Комментарий исходника

```
Returns MZ_OK on success, or one of the error codes from mz_inflate() on
failure.
```

<a id="sym-1936816"></a>

## mz_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 484 · prototype

```
const char * mz_error(int err)
```

Комментарий исходника

```
Returns a string description of the specified error code, or NULL if the
error code is invalid.
```

<a id="sym-1936817"></a>

## miniz_def_alloc_func

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 659 · prototype

```
void * miniz_def_alloc_func(void * opaque,size_t items,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936818"></a>

## miniz_def_free_func

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 660 · prototype

```
void miniz_def_free_func(void * opaque,void * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936819"></a>

## miniz_def_realloc_func

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 661 · prototype

```
void * miniz_def_realloc_func(void * opaque,void * address,size_t items,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936820"></a>

## tdefl_compress_mem_to_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 732 · prototype

```
void * tdefl_compress_mem_to_heap(const void * pSrc_buf,size_t src_buf_len,size_t * pOut_len,int flags)
```

Комментарий исходника

```
The caller must free() the returned block when it's no longer needed.
```

<a id="sym-1936821"></a>

## tdefl_compress_mem_to_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 738 · prototype

```
size_t tdefl_compress_mem_to_mem(void * pOut_buf,size_t out_buf_len,const void * pSrc_buf,size_t src_buf_len,int flags)
```

Комментарий исходника

```
Returns 0 on failure.
```

<a id="sym-1936822"></a>

## tdefl_write_image_to_png_file_in_memory_ex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 757 · prototype

```
void * tdefl_write_image_to_png_file_in_memory_ex(const void * pImage,int w,int h,int num_chans,size_t * pLen_out,mz_uint level,mz_bool flip)
```

Комментарий исходника

```
The caller must mz_free() the returned heap block (which will typically be
larger than *pLen_out) when it's no longer needed.
```

<a id="sym-1936823"></a>

## tdefl_write_image_to_png_file_in_memory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 761 · prototype

```
void * tdefl_write_image_to_png_file_in_memory(const void * pImage,int w,int h,int num_chans,size_t * pLen_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936824"></a>

## tdefl_compress_mem_to_output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 771 · prototype

```
mz_bool tdefl_compress_mem_to_output(const void * pBuf,size_t buf_len,tdefl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Комментарий исходника

```
tdefl_compress_mem_to_output() compresses a block to an output stream. The
above helpers use this function internally.
```

<a id="sym-1936825"></a>

## tdefl_init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 868 · prototype

```
tdefl_status tdefl_init(tdefl_compressor * d,tdefl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Комментарий исходника

```
flags: See the above enums (TDEFL_HUFFMAN_ONLY, TDEFL_WRITE_ZLIB_HEADER,
etc.)
```

<a id="sym-1936826"></a>

## tdefl_compress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 875 · prototype

```
tdefl_status tdefl_compress(tdefl_compressor * d,const void * pIn_buf,size_t * pIn_buf_size,void * pOut_buf,size_t * pOut_buf_size,tdefl_flush flush)
```

Комментарий исходника

```
Compresses a block of data, consuming as much of the specified input buffer
as possible, and writing as much compressed data to the specified output
buffer as possible.
```

<a id="sym-1936827"></a>

## tdefl_compress_buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 882 · prototype

```
tdefl_status tdefl_compress_buffer(tdefl_compressor * d,const void * pIn_buf,size_t in_buf_size,tdefl_flush flush)
```

Комментарий исходника

```
tdefl_compress_buffer() always consumes the entire input buffer.
```

<a id="sym-1936828"></a>

## tdefl_get_prev_return_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 885 · prototype

```
tdefl_status tdefl_get_prev_return_status(tdefl_compressor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936829"></a>

## tdefl_get_adler32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 886 · prototype

```
mz_uint32 tdefl_get_adler32(tdefl_compressor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936830"></a>

## tdefl_create_comp_flags_from_zip_params

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 894 · prototype

```
mz_uint tdefl_create_comp_flags_from_zip_params(int level,int window_bits,int strategy)
```

Комментарий исходника

```
strategy may be either MZ_DEFAULT_STRATEGY, MZ_FILTERED, MZ_HUFFMAN_ONLY,
MZ_RLE, or MZ_FIXED
```

<a id="sym-1936831"></a>

## tdefl_compressor_alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 901 · prototype

```
tdefl_compressor * tdefl_compressor_alloc(void)
```

Комментарий исходника

```
structure size and allocation mechanism.
```

<a id="sym-1936832"></a>

## tdefl_compressor_free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 902 · prototype

```
void tdefl_compressor_free(tdefl_compressor * pComp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936833"></a>

## tinfl_decompress_mem_to_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 946 · prototype

```
void * tinfl_decompress_mem_to_heap(const void * pSrc_buf,size_t src_buf_len,size_t * pOut_len,int flags)
```

Комментарий исходника

```
The caller must call mz_free() on the returned block when it's no longer
needed.
```

<a id="sym-1936834"></a>

## tinfl_decompress_mem_to_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 954 · prototype

```
size_t tinfl_decompress_mem_to_mem(void * pOut_buf,size_t out_buf_len,const void * pSrc_buf,size_t src_buf_len,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936835"></a>

## tinfl_decompress_mem_to_callback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 963 · prototype

```
int tinfl_decompress_mem_to_callback(const void * pIn_buf,size_t * pIn_buf_size,tinfl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936836"></a>

## tinfl_decompressor_alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 974 · prototype

```
tinfl_decompressor * tinfl_decompressor_alloc(void)
```

Комментарий исходника

```
structure size and allocation mechanism.
```

<a id="sym-1936837"></a>

## tinfl_decompressor_free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 975 · prototype

```
void tinfl_decompressor_free(tinfl_decompressor * pDecomp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936838"></a>

## tinfl_decompress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1054 · prototype

```
tinfl_status tinfl_decompress(tinfl_decompressor * r,const mz_uint8 * pIn_buf_next,size_t * pIn_buf_size,mz_uint8 * pOut_buf_start,mz_uint8 * pOut_buf_next,size_t * pOut_buf_size,const mz_uint32 decomp_flags)
```

Комментарий исходника

```
This is a universal API, i.e. it can be used as a building block to build any
desired higher level decompression API. In the limit case, it can be called
once per every byte input or output.
```

<a id="sym-1936839"></a>

## mz_zip_reader_init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1317 · prototype

```
mz_bool mz_zip_reader_init(mz_zip_archive * pZip,mz_uint64 size,mz_uint flags)
```

Комментарий исходника

```
These functions read and validate the archive's central directory.
```

<a id="sym-1936840"></a>

## mz_zip_reader_init_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1319 · prototype

```
mz_bool mz_zip_reader_init_mem(mz_zip_archive * pZip,const void * pMem,size_t size,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936841"></a>

## mz_zip_reader_init_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1328 · prototype

```
mz_bool mz_zip_reader_init_file(mz_zip_archive * pZip,const char * pFilename,mz_uint32 flags)
```

Комментарий исходника

```
actual_archive_size is the true total size of the archive, which may be
smaller than the file's actual size on disk. If zero the entire file is
treated as the archive.
```

<a id="sym-1936842"></a>

## mz_zip_reader_init_file_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1330 · prototype

```
mz_bool mz_zip_reader_init_file_v2(mz_zip_archive * pZip,const char * pFilename,mz_uint flags,mz_uint64 file_start_ofs,mz_uint64 archive_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936843"></a>

## mz_zip_reader_init_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1339 · prototype

```
mz_bool mz_zip_reader_init_cfile(mz_zip_archive * pZip,MZ_FILE * pFile,mz_uint64 archive_size,mz_uint flags)
```

Комментарий исходника

```
The FILE will NOT be closed when mz_zip_reader_end() is called.
```

<a id="sym-1936844"></a>

## mz_zip_reader_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1345 · prototype

```
mz_bool mz_zip_reader_end(mz_zip_archive * pZip)
```

Комментарий исходника

```
Ends archive reading, freeing all allocations, and closing the input archive
file if mz_zip_reader_init_file() was used.
```

<a id="sym-1936845"></a>

## mz_zip_zero_struct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1352 · prototype

```
void mz_zip_zero_struct(mz_zip_archive * pZip)
```

Комментарий исходника

```
Important: This must be done before passing the struct to any mz_zip
functions.
```

<a id="sym-1936846"></a>

## mz_zip_get_mode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1354 · prototype

```
mz_zip_mode mz_zip_get_mode(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936847"></a>

## mz_zip_get_type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1355 · prototype

```
mz_zip_type mz_zip_get_type(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936848"></a>

## mz_zip_reader_get_num_files

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1358 · prototype

```
mz_uint mz_zip_reader_get_num_files(mz_zip_archive * pZip)
```

Комментарий исходника

```
Returns the total number of files in the archive.
```

<a id="sym-1936849"></a>

## mz_zip_get_archive_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1360 · prototype

```
mz_uint64 mz_zip_get_archive_size(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936850"></a>

## mz_zip_get_archive_file_start_offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1361 · prototype

```
mz_uint64 mz_zip_get_archive_file_start_offset(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936851"></a>

## mz_zip_get_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1362 · prototype

```
MZ_FILE * mz_zip_get_cfile(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936852"></a>

## mz_zip_read_archive_data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1366 · prototype

```
size_t mz_zip_read_archive_data(mz_zip_archive * pZip,mz_uint64 file_ofs,void * pBuf,size_t n)
```

Комментарий исходника

```
Reads n bytes of raw archive data, starting at file offset file_ofs, to pBuf.
```

<a id="sym-1936853"></a>

## mz_zip_set_last_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1372 · prototype

```
mz_zip_error mz_zip_set_last_error(mz_zip_archive * pZip,mz_zip_error err_num)
```

Комментарий исходника

```
Note that the m_last_error functionality is not thread safe.
```

<a id="sym-1936854"></a>

## mz_zip_peek_last_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1373 · prototype

```
mz_zip_error mz_zip_peek_last_error(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936855"></a>

## mz_zip_clear_last_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1374 · prototype

```
mz_zip_error mz_zip_clear_last_error(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936856"></a>

## mz_zip_get_last_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1375 · prototype

```
mz_zip_error mz_zip_get_last_error(mz_zip_archive * pZip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936857"></a>

## mz_zip_get_error_string

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1376 · prototype

```
const char * mz_zip_get_error_string(mz_zip_error mz_err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936858"></a>

## mz_zip_reader_is_file_a_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1379 · prototype

```
mz_bool mz_zip_reader_is_file_a_directory(mz_zip_archive * pZip,mz_uint file_index)
```

Комментарий исходника

```
MZ_TRUE if the archive file entry is a directory entry.
```

<a id="sym-1936859"></a>

## mz_zip_reader_is_file_encrypted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1383 · prototype

```
mz_bool mz_zip_reader_is_file_encrypted(mz_zip_archive * pZip,mz_uint file_index)
```

Комментарий исходника

```
MZ_TRUE if the file is encrypted/strong encrypted.
```

<a id="sym-1936860"></a>

## mz_zip_reader_is_file_supported

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1388 · prototype

```
mz_bool mz_zip_reader_is_file_supported(mz_zip_archive * pZip,mz_uint file_index)
```

Комментарий исходника

```
MZ_TRUE if the compression method is supported, and the file is not
encrypted, and the file is not a compressed patch file.
```

<a id="sym-1936861"></a>

## mz_zip_reader_get_filename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1395 · prototype

```
mz_uint mz_zip_reader_get_filename(mz_zip_archive * pZip,mz_uint file_index,char * pFilename,mz_uint filename_buf_size)
```

Комментарий исходника

```
Returns the number of bytes written to pFilename, or if filename_buf_size is
0 this function returns the number of bytes needed to fully store the
filename.
```

<a id="sym-1936862"></a>

## mz_zip_reader_locate_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1401 · prototype

```
int mz_zip_reader_locate_file(mz_zip_archive * pZip,const char * pName,const char * pComment,mz_uint flags)
```

Комментарий исходника

```
Returns -1 if the file cannot be found.
```

<a id="sym-1936863"></a>

## mz_zip_reader_locate_file_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1403 · prototype

```
int mz_zip_reader_locate_file_v2(mz_zip_archive * pZip,const char * pName,const char * pComment,mz_uint flags,mz_uint32 * file_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936864"></a>

## mz_zip_reader_file_stat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1408 · prototype

```
mz_bool mz_zip_reader_file_stat(mz_zip_archive * pZip,mz_uint file_index,mz_zip_archive_file_stat * pStat)
```

Комментарий исходника

```
Returns detailed information about an archive file entry.
```

<a id="sym-1936865"></a>

## mz_zip_is_zip64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1415 · prototype

```
mz_bool mz_zip_is_zip64(mz_zip_archive * pZip)
```

Комментарий исходника

```
A file is considered zip64 if it contained a zip64 end of central directory
marker, or if it contained any zip64 extended file information fields in the
central directory.
```

<a id="sym-1936866"></a>

## mz_zip_get_central_dir_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1419 · prototype

```
size_t mz_zip_get_central_dir_size(mz_zip_archive * pZip)
```

Комментарий исходника

```
The current max supported size is <= MZ_UINT32_MAX.
```

<a id="sym-1936867"></a>

## mz_zip_reader_extract_to_mem_no_alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1424 · prototype

```
mz_bool mz_zip_reader_extract_to_mem_no_alloc(mz_zip_archive * pZip,mz_uint file_index,void * pBuf,size_t buf_size,mz_uint flags,void * pUser_read_buf,size_t user_read_buf_size)
```

Комментарий исходника

```
There must be at least enough room on the stack to store the inflator's state
(~34KB or so).
```

<a id="sym-1936868"></a>

## mz_zip_reader_extract_file_to_mem_no_alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1429 · prototype

```
mz_bool mz_zip_reader_extract_file_to_mem_no_alloc(mz_zip_archive * pZip,const char * pFilename,void * pBuf,size_t buf_size,mz_uint flags,void * pUser_read_buf,size_t user_read_buf_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936869"></a>

## mz_zip_reader_extract_to_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1434 · prototype

```
mz_bool mz_zip_reader_extract_to_mem(mz_zip_archive * pZip,mz_uint file_index,void * pBuf,size_t buf_size,mz_uint flags)
```

Комментарий исходника

```
Extracts a archive file to a memory buffer.
```

<a id="sym-1936870"></a>

## mz_zip_reader_extract_file_to_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1437 · prototype

```
mz_bool mz_zip_reader_extract_file_to_mem(mz_zip_archive * pZip,const char * pFilename,void * pBuf,size_t buf_size,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936871"></a>

## mz_zip_reader_extract_to_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1445 · prototype

```
void * mz_zip_reader_extract_to_heap(mz_zip_archive * pZip,mz_uint file_index,size_t * pSize,mz_uint flags)
```

Комментарий исходника

```
Returns NULL and sets the last error on failure.
```

<a id="sym-1936872"></a>

## mz_zip_reader_extract_file_to_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1447 · prototype

```
void * mz_zip_reader_extract_file_to_heap(mz_zip_archive * pZip,const char * pFilename,size_t * pSize,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936873"></a>

## mz_zip_reader_extract_to_callback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1453 · prototype

```
mz_bool mz_zip_reader_extract_to_callback(mz_zip_archive * pZip,mz_uint file_index,mz_file_write_func pCallback,void * pOpaque,mz_uint flags)
```

Комментарий исходника

```
Extracts a archive file using a callback function to output the file's data.
```

<a id="sym-1936874"></a>

## mz_zip_reader_extract_file_to_callback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1457 · prototype

```
mz_bool mz_zip_reader_extract_file_to_callback(mz_zip_archive * pZip,const char * pFilename,mz_file_write_func pCallback,void * pOpaque,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936875"></a>

## mz_zip_reader_extract_iter_new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1464 · prototype

```
mz_zip_reader_extract_iter_state * mz_zip_reader_extract_iter_new(mz_zip_archive * pZip,mz_uint file_index,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936876"></a>

## mz_zip_reader_extract_file_iter_new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1467 · prototype

```
mz_zip_reader_extract_iter_state * mz_zip_reader_extract_file_iter_new(mz_zip_archive * pZip,const char * pFilename,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936877"></a>

## mz_zip_reader_extract_iter_read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1469 · prototype

```
size_t mz_zip_reader_extract_iter_read(mz_zip_reader_extract_iter_state * pState,void * pvBuf,size_t buf_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936878"></a>

## mz_zip_reader_extract_iter_free

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1472 · prototype

```
mz_bool mz_zip_reader_extract_iter_free(mz_zip_reader_extract_iter_state * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936879"></a>

## mz_zip_reader_extract_to_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1478 · prototype

```
mz_bool mz_zip_reader_extract_to_file(mz_zip_archive * pZip,mz_uint file_index,const char * pDst_filename,mz_uint flags)
```

Комментарий исходника

```
This function only extracts files, not archive directory records.
```

<a id="sym-1936880"></a>

## mz_zip_reader_extract_file_to_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1480 · prototype

```
mz_bool mz_zip_reader_extract_file_to_file(mz_zip_archive * pZip,const char * pArchive_filename,const char * pDst_filename,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936881"></a>

## mz_zip_reader_extract_to_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1487 · prototype

```
mz_bool mz_zip_reader_extract_to_cfile(mz_zip_archive * pZip,mz_uint file_index,MZ_FILE * File,mz_uint flags)
```

Комментарий исходника

```
Extracts a archive file starting at the current position in the destination
FILE stream.
```

<a id="sym-1936882"></a>

## mz_zip_reader_extract_file_to_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1489 · prototype

```
mz_bool mz_zip_reader_extract_file_to_cfile(mz_zip_archive * pZip,const char * pArchive_filename,MZ_FILE * pFile,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936883"></a>

## mz_zip_validate_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1510 · prototype

```
mz_bool mz_zip_validate_file(mz_zip_archive * pZip,mz_uint file_index,mz_uint flags)
```

Комментарий исходника

```
It also validates that each file can be successfully uncompressed unless the
MZ_ZIP_FLAG_VALIDATE_HEADERS_ONLY is specified.
```

<a id="sym-1936884"></a>

## mz_zip_validate_archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1515 · prototype

```
mz_bool mz_zip_validate_archive(mz_zip_archive * pZip,mz_uint flags)
```

Комментарий исходника

```
Validates an entire archive by calling mz_zip_validate_file() on each file.
```

<a id="sym-1936885"></a>

## mz_zip_validate_mem_archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1518 · prototype

```
mz_bool mz_zip_validate_mem_archive(const void * pMem,size_t size,mz_uint flags,mz_zip_error * pErr)
```

Комментарий исходника

```
Misc utils/helpers, valid for ZIP reading or writing
```

<a id="sym-1936886"></a>

## mz_zip_validate_file_archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1520 · prototype

```
mz_bool mz_zip_validate_file_archive(const char * pFilename,mz_uint flags,mz_zip_error * pErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936887"></a>

## mz_zip_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1525 · prototype

```
mz_bool mz_zip_end(mz_zip_archive * pZip)
```

Комментарий исходника

```
Universal end function - calls either mz_zip_reader_end() or
mz_zip_writer_end().
```

<a id="sym-1936888"></a>

## mz_zip_writer_init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1536 · prototype

```
mz_bool mz_zip_writer_init(mz_zip_archive * pZip,mz_uint64 existing_size)
```

Комментарий исходника

```
The output is streamable, i.e. file_ofs in mz_file_write_func always increases
only by n
```

<a id="sym-1936889"></a>

## mz_zip_writer_init_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1537 · prototype

```
mz_bool mz_zip_writer_init_v2(mz_zip_archive * pZip,mz_uint64 existing_size,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936890"></a>

## mz_zip_writer_init_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1540 · prototype

```
mz_bool mz_zip_writer_init_heap(mz_zip_archive * pZip,size_t size_to_reserve_at_beginning,size_t initial_allocation_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936891"></a>

## mz_zip_writer_init_heap_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1543 · prototype

```
mz_bool mz_zip_writer_init_heap_v2(mz_zip_archive * pZip,size_t size_to_reserve_at_beginning,size_t initial_allocation_size,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936892"></a>

## mz_zip_writer_init_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1549 · prototype

```
mz_bool mz_zip_writer_init_file(mz_zip_archive * pZip,const char * pFilename,mz_uint64 size_to_reserve_at_beginning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936893"></a>

## mz_zip_writer_init_file_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1551 · prototype

```
mz_bool mz_zip_writer_init_file_v2(mz_zip_archive * pZip,const char * pFilename,mz_uint64 size_to_reserve_at_beginning,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936894"></a>

## mz_zip_writer_init_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1554 · prototype

```
mz_bool mz_zip_writer_init_cfile(mz_zip_archive * pZip,MZ_FILE * pFile,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936895"></a>

## mz_zip_writer_init_from_reader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1571 · prototype

```
mz_bool mz_zip_writer_init_from_reader(mz_zip_archive * pZip,const char * pFilename)
```

Комментарий исходника

```
the archive is finalized the file's central directory will be hosed.
```

<a id="sym-1936896"></a>

## mz_zip_writer_init_from_reader_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1573 · prototype

```
mz_bool mz_zip_writer_init_from_reader_v2(mz_zip_archive * pZip,const char * pFilename,mz_uint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936897"></a>

## mz_zip_writer_add_mem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1583 · prototype

```
mz_bool mz_zip_writer_add_mem(mz_zip_archive * pZip,const char * pArchive_name,const void * pBuf,size_t buf_size,mz_uint level_and_flags)
```

Комментарий исходника

```
level_and_flags - compression level (0-10, see MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc.) logically OR'd with zero or more mz_zip_flags, or
just set to MZ_DEFAULT_COMPRESSION.
```

<a id="sym-1936898"></a>

## mz_zip_writer_add_mem_ex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1591 · prototype

```
mz_bool mz_zip_writer_add_mem_ex(mz_zip_archive * pZip,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,mz_uint64 uncomp_size,mz_uint32 uncomp_crc32)
```

Комментарий исходника

```
uncomp_size/uncomp_crc32 are only used if the MZ_ZIP_FLAG_COMPRESSED_DATA
flag is specified.
```

<a id="sym-1936899"></a>

## mz_zip_writer_add_mem_ex_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1598 · prototype

```
mz_bool mz_zip_writer_add_mem_ex_v2(mz_zip_archive * pZip,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,mz_uint64 uncomp_size,mz_uint32 uncomp_crc32,MZ_TIME_T * last_modified,const char * user_extra_data_local,mz_uint user_extra_data_local_len,const char * user_extra_data_central,mz_uint user_extra_data_central_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936900"></a>

## mz_zip_writer_add_read_buf_callback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1610 · prototype

```
mz_bool mz_zip_writer_add_read_buf_callback(mz_zip_archive * pZip,const char * pArchive_name,mz_file_read_func read_callback,void * callback_opaque,mz_uint64 size_to_add,const MZ_TIME_T * pFile_time,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,const char * user_extra_data_local,mz_uint user_extra_data_local_len,const char * user_extra_data_central,mz_uint user_extra_data_central_len)
```

Комментарий исходника

```
File data is supplied via a read callback function. User
mz_zip_writer_add_(c)file to add a file directly.
```

<a id="sym-1936901"></a>

## mz_zip_writer_add_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1624 · prototype

```
mz_bool mz_zip_writer_add_file(mz_zip_archive * pZip,const char * pArchive_name,const char * pSrc_filename,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags)
```

Комментарий исходника

```
level_and_flags - compression level (0-10, see MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc.) logically OR'd with zero or more mz_zip_flags, or
just set to MZ_DEFAULT_COMPRESSION.
```

<a id="sym-1936902"></a>

## mz_zip_writer_add_cfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1630 · prototype

```
mz_bool mz_zip_writer_add_cfile(mz_zip_archive * pZip,const char * pArchive_name,MZ_FILE * pSrc_file,mz_uint64 size_to_add,const MZ_TIME_T * pFile_time,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,const char * user_extra_data_local,mz_uint user_extra_data_local_len,const char * user_extra_data_central,mz_uint user_extra_data_central_len)
```

Комментарий исходника

```
Like mz_zip_writer_add_file(), except the file data is read from the
specified FILE stream.
```

<a id="sym-1936903"></a>

## mz_zip_writer_add_from_zip_reader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1643 · prototype

```
mz_bool mz_zip_writer_add_from_zip_reader(mz_zip_archive * pZip,mz_zip_archive * pSource_zip,mz_uint src_file_index)
```

Комментарий исходника

```
This function fully clones the source file's compressed data (no
recompression), along with its full filename, extra data (it may add or
modify the zip64 local header extra data field), and the optional descriptor
following the compressed data.
```

<a id="sym-1936904"></a>

## mz_zip_writer_finalize_archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1653 · prototype

```
mz_bool mz_zip_writer_finalize_archive(mz_zip_archive * pZip)
```

Комментарий исходника

```
An archive must be manually finalized by calling this function for it to be
valid.
```

<a id="sym-1936905"></a>

## mz_zip_writer_finalize_heap_archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1659 · prototype

```
mz_bool mz_zip_writer_finalize_heap_archive(mz_zip_archive * pZip,void ** ppBuf,size_t * pSize)
```

Комментарий исходника

```
The heap block will be allocated using the mz_zip_archive's alloc/realloc
callbacks.
```

<a id="sym-1936906"></a>

## mz_zip_writer_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1666 · prototype

```
mz_bool mz_zip_writer_end(mz_zip_archive * pZip)
```

Комментарий исходника

```
Note for the archive to be valid, it *must* have been finalized before ending
(this function will not do it for you).
```

<a id="sym-1936907"></a>

## mz_zip_add_mem_to_archive_file_in_place

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1681 · prototype

```
mz_bool mz_zip_add_mem_to_archive_file_in_place(const char * pZip_filename,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags)
```

Комментарий исходника

```
TODO: Perhaps add an option to leave the existing central dir in place in
case the add dies? We could then truncate the file (so the old central dir
would be at the end) if something goes wrong.
```

<a id="sym-1936908"></a>

## mz_zip_add_mem_to_archive_file_in_place_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1685 · prototype

```
mz_bool mz_zip_add_mem_to_archive_file_in_place_v2(const char * pZip_filename,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,mz_zip_error * pErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936909"></a>

## mz_zip_extract_archive_file_to_heap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1694 · prototype

```
void * mz_zip_extract_archive_file_to_heap(const char * pZip_filename,const char * pArchive_name,size_t * pSize,mz_uint flags)
```

Комментарий исходника

```
Returns NULL on failure.
```

<a id="sym-1936910"></a>

## mz_zip_extract_archive_file_to_heap_v2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/miniz/miniz.h, строка 1697 · prototype

```
void * mz_zip_extract_archive_file_to_heap_v2(const char * pZip_filename,const char * pArchive_name,const char * pComment,size_t * pSize,mz_uint flags,mz_zip_error * pErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1936911"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 974 · function

```
ImageOperandsMask spv::operator |(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 974–974

```
974 Возвращает ImageOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936912"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 975 · function

```
FPFastMathModeMask spv::operator |(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 975–975

```
975 Возвращает FPFastMathModeMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936913"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 976 · function

```
SelectionControlMask spv::operator |(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 976–976

```
976 Возвращает SelectionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936914"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 977 · function

```
LoopControlMask spv::operator |(LoopControlMask a,LoopControlMask b)
```

AST · строки 977–977

```
977 Возвращает LoopControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936915"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 978 · function

```
FunctionControlMask spv::operator |(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 978–978

```
978 Возвращает FunctionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936916"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 979 · function

```
MemorySemanticsMask spv::operator |(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 979–979

```
979 Возвращает MemorySemanticsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936917"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 980 · function

```
MemoryAccessMask spv::operator |(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 980–980

```
980 Возвращает MemoryAccessMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936918"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.0/spirv.hpp, строка 981 · function

```
KernelProfilingInfoMask spv::operator |(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 981–981

```
981 Возвращает KernelProfilingInfoMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936919"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 996 · function

```
ImageOperandsMask spv::operator |(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 996–996

```
996 Возвращает ImageOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936920"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 997 · function

```
FPFastMathModeMask spv::operator |(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 997–997

```
997 Возвращает FPFastMathModeMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936921"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 998 · function

```
SelectionControlMask spv::operator |(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 998–998

```
998 Возвращает SelectionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936922"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 999 · function

```
LoopControlMask spv::operator |(LoopControlMask a,LoopControlMask b)
```

AST · строки 999–999

```
999 Возвращает LoopControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936923"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 1000 · function

```
FunctionControlMask spv::operator |(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 1000–1000

```
1000 Возвращает FunctionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936924"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 1001 · function

```
MemorySemanticsMask spv::operator |(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 1001–1001

```
1001 Возвращает MemorySemanticsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936925"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 1002 · function

```
MemoryAccessMask spv::operator |(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 1002–1002

```
1002 Возвращает MemoryAccessMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936926"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.1/spirv.hpp, строка 1003 · function

```
KernelProfilingInfoMask spv::operator |(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 1003–1003

```
1003 Возвращает KernelProfilingInfoMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936927"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1002 · function

```
ImageOperandsMask spv::operator |(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 1002–1002

```
1002 Возвращает ImageOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936928"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1003 · function

```
FPFastMathModeMask spv::operator |(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 1003–1003

```
1003 Возвращает FPFastMathModeMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936929"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1004 · function

```
SelectionControlMask spv::operator |(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 1004–1004

```
1004 Возвращает SelectionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936930"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1005 · function

```
LoopControlMask spv::operator |(LoopControlMask a,LoopControlMask b)
```

AST · строки 1005–1005

```
1005 Возвращает LoopControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936931"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1006 · function

```
FunctionControlMask spv::operator |(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 1006–1006

```
1006 Возвращает FunctionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936932"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1007 · function

```
MemorySemanticsMask spv::operator |(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 1007–1007

```
1007 Возвращает MemorySemanticsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936933"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1008 · function

```
MemoryAccessMask spv::operator |(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 1008–1008

```
1008 Возвращает MemoryAccessMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936934"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/1.2/spirv.hpp, строка 1009 · function

```
KernelProfilingInfoMask spv::operator |(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 1009–1009

```
1009 Возвращает KernelProfilingInfoMask(unsigned(a) | unsigned(b))
```

<a id="sym-1936935"></a>

## SpvHasResultAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 2430 · function

```
void SpvHasResultAndType(SpvOp opcode,bool * hasResult,bool * hasResultType)
```

AST · строки 2430–3243

```
2431 Записывает в *hasResult значение *hasResultType = false
2432 Выбор ветви — switch (opcode)
2433   Ветка default
2433     Выходит из ближайшего цикла или switch — break;
2434   Ветка SpvOpNop
2434     Записывает в *hasResult значение false
2434     Записывает в *hasResultType значение false
2434     Выходит из ближайшего цикла или switch — break;
2435   Ветка SpvOpUndef
2435     Записывает в *hasResult значение true
2435     Записывает в *hasResultType значение true
2435     Выходит из ближайшего цикла или switch — break;
2436   Ветка SpvOpSourceContinued
2436     Записывает в *hasResult значение false
2436     Записывает в *hasResultType значение false
2436     Выходит из ближайшего цикла или switch — break;
2437   Ветка SpvOpSource
2437     Записывает в *hasResult значение false
2437     Записывает в *hasResultType значение false
2437     Выходит из ближайшего цикла или switch — break;
2438   Ветка SpvOpSourceExtension
2438     Записывает в *hasResult значение false
2438     Записывает в *hasResultType значение false
2438     Выходит из ближайшего цикла или switch — break;
2439   Ветка SpvOpName
2439     Записывает в *hasResult значение false
2439     Записывает в *hasResultType значение false
2439     Выходит из ближайшего цикла или switch — break;
2440   Ветка SpvOpMemberName
2440     Записывает в *hasResult значение false
2440     Записывает в *hasResultType значение false
2440     Выходит из ближайшего цикла или switch — break;
2441   Ветка SpvOpString
2441     Записывает в *hasResult значение true
2441     Записывает в *hasResultType значение false
2441     Выходит из ближайшего цикла или switch — break;
2442   Ветка SpvOpLine
2442     Записывает в *hasResult значение false
2442     Записывает в *hasResultType значение false
2442     Выходит из ближайшего цикла или switch — break;
2443   Ветка SpvOpExtension
2443     Записывает в *hasResult значение false
2443     Записывает в *hasResultType значение false
2443     Выходит из ближайшего цикла или switch — break;
2444   Ветка SpvOpExtInstImport
2444     Записывает в *hasResult значение true
2444     Записывает в *hasResultType значение false
2444     Выходит из ближайшего цикла или switch — break;
2445   Ветка SpvOpExtInst
2445     Записывает в *hasResult значение true
2445     Записывает в *hasResultType значение true
2445     Выходит из ближайшего цикла или switch — break;
2446   Ветка SpvOpMemoryModel
2446     Записывает в *hasResult значение false
2446     Записывает в *hasResultType значение false
2446     Выходит из ближайшего цикла или switch — break;
2447   Ветка SpvOpEntryPoint
2447     Записывает в *hasResult значение false
2447     Записывает в *hasResultType значение false
2447     Выходит из ближайшего цикла или switch — break;
2448   Ветка SpvOpExecutionMode
2448     Записывает в *hasResult значение false
2448     Записывает в *hasResultType значение false
2448     Выходит из ближайшего цикла или switch — break;
2449   Ветка SpvOpCapability
2449     Записывает в *hasResult значение false
2449     Записывает в *hasResultType значение false
2449     Выходит из ближайшего цикла или switch — break;
2450   Ветка SpvOpTypeVoid
2450     Записывает в *hasResult значение true
2450     Записывает в *hasResultType значение false
2450     Выходит из ближайшего цикла или switch — break;
2451   Ветка SpvOpTypeBool
2451     Записывает в *hasResult значение true
2451     Записывает в *hasResultType значение false
2451     Выходит из ближайшего цикла или switch — break;
2452   Ветка SpvOpTypeInt
2452     Записывает в *hasResult значение true
2452     Записывает в *hasResultType значение false
2452     Выходит из ближайшего цикла или switch — break;
2453   Ветка SpvOpTypeFloat
2453     Записывает в *hasResult значение true
2453     Записывает в *hasResultType значение false
2453     Выходит из ближайшего цикла или switch — break;
2454   Ветка SpvOpTypeVector
2454     Записывает в *hasResult значение true
2454     Записывает в *hasResultType значение false
2454     Выходит из ближайшего цикла или switch — break;
2455   Ветка SpvOpTypeMatrix
2455     Записывает в *hasResult значение true
2455     Записывает в *hasResultType значение false
2455     Выходит из ближайшего цикла или switch — break;
2456   Ветка SpvOpTypeImage
2456     Записывает в *hasResult значение true
2456     Записывает в *hasResultType значение false
2456     Выходит из ближайшего цикла или switch — break;
2457   Ветка SpvOpTypeSampler
2457     Записывает в *hasResult значение true
2457     Записывает в *hasResultType значение false
2457     Выходит из ближайшего цикла или switch — break;
2458   Ветка SpvOpTypeSampledImage
2458     Записывает в *hasResult значение true
2458     Записывает в *hasResultType значение false
2458     Выходит из ближайшего цикла или switch — break;
2459   Ветка SpvOpTypeArray
2459     Записывает в *hasResult значение true
2459     Записывает в *hasResultType значение false
2459     Выходит из ближайшего цикла или switch — break;
2460   Ветка SpvOpTypeRuntimeArray
2460     Записывает в *hasResult значение true
2460     Записывает в *hasResultType значение false
2460     Выходит из ближайшего цикла или switch — break;
2461   Ветка SpvOpTypeStruct
2461     Записывает в *hasResult значение true
2461     Записывает в *hasResultType значение false
2461     Выходит из ближайшего цикла или switch — break;
2462   Ветка SpvOpTypeOpaque
2462     Записывает в *hasResult значение true
2462     Записывает в *hasResultType значение false
2462     Выходит из ближайшего цикла или switch — break;
2463   Ветка SpvOpTypePointer
2463     Записывает в *hasResult значение true
2463     Записывает в *hasResultType значение false
2463     Выходит из ближайшего цикла или switch — break;
2464   Ветка SpvOpTypeFunction
2464     Записывает в *hasResult значение true
2464     Записывает в *hasResultType значение false
2464     Выходит из ближайшего цикла или switch — break;
2465   Ветка SpvOpTypeEvent
2465     Записывает в *hasResult значение true
2465     Записывает в *hasResultType значение false
2465     Выходит из ближайшего цикла или switch — break;
2466   Ветка SpvOpTypeDeviceEvent
2466     Записывает в *hasResult значение true
2466     Записывает в *hasResultType значение false
2466     Выходит из ближайшего цикла или switch — break;
2467   Ветка SpvOpTypeReserveId
2467     Записывает в *hasResult значение true
2467     Записывает в *hasResultType значение false
2467     Выходит из ближайшего цикла или switch — break;
2468   Ветка SpvOpTypeQueue
2468     Записывает в *hasResult значение true
2468     Записывает в *hasResultType значение false
2468     Выходит из ближайшего цикла или switch — break;
2469   Ветка SpvOpTypePipe
2469     Записывает в *hasResult значение true
2469     Записывает в *hasResultType значение false
2469     Выходит из ближайшего цикла или switch — break;
2470   Ветка SpvOpTypeForwardPointer
2470     Записывает в *hasResult значение false
2470     Записывает в *hasResultType значение false
2470     Выходит из ближайшего цикла или switch — break;
2471   Ветка SpvOpConstantTrue
2471     Записывает в *hasResult значение true
2471     Записывает в *hasResultType значение true
2471     Выходит из ближайшего цикла или switch — break;
2472   Ветка SpvOpConstantFalse
2472     Записывает в *hasResult значение true
2472     Записывает в *hasResultType значение true
2472     Выходит из ближайшего цикла или switch — break;
2473   Ветка SpvOpConstant
2473     Записывает в *hasResult значение true
2473     Записывает в *hasResultType значение true
2473     Выходит из ближайшего цикла или switch — break;
2474   Ветка SpvOpConstantComposite
2474     Записывает в *hasResult значение true
2474     Записывает в *hasResultType значение true
2474     Выходит из ближайшего цикла или switch — break;
2475   Ветка SpvOpConstantSampler
2475     Записывает в *hasResult значение true
2475     Записывает в *hasResultType значение true
2475     Выходит из ближайшего цикла или switch — break;
2476   Ветка SpvOpConstantNull
2476     Записывает в *hasResult значение true
2476     Записывает в *hasResultType значение true
2476     Выходит из ближайшего цикла или switch — break;
2477   Ветка SpvOpSpecConstantTrue
2477     Записывает в *hasResult значение true
2477     Записывает в *hasResultType значение true
2477     Выходит из ближайшего цикла или switch — break;
2478   Ветка SpvOpSpecConstantFalse
2478     Записывает в *hasResult значение true
2478     Записывает в *hasResultType значение true
2478     Выходит из ближайшего цикла или switch — break;
2479   Ветка SpvOpSpecConstant
2479     Записывает в *hasResult значение true
2479     Записывает в *hasResultType значение true
2479     Выходит из ближайшего цикла или switch — break;
2480   Ветка SpvOpSpecConstantComposite
2480     Записывает в *hasResult значение true
2480     Записывает в *hasResultType значение true
2480     Выходит из ближайшего цикла или switch — break;
2481   Ветка SpvOpSpecConstantOp
2481     Записывает в *hasResult значение true
2481     Записывает в *hasResultType значение true
2481     Выходит из ближайшего цикла или switch — break;
2482   Ветка SpvOpFunction
2482     Записывает в *hasResult значение true
2482     Записывает в *hasResultType значение true
2482     Выходит из ближайшего цикла или switch — break;
2483   Ветка SpvOpFunctionParameter
2483     Записывает в *hasResult значение true
2483     Записывает в *hasResultType значение true
2483     Выходит из ближайшего цикла или switch — break;
2484   Ветка SpvOpFunctionEnd
2484     Записывает в *hasResult значение false
2484     Записывает в *hasResultType значение false
2484     Выходит из ближайшего цикла или switch — break;
2485   Ветка SpvOpFunctionCall
2485     Записывает в *hasResult значение true
2485     Записывает в *hasResultType значение true
2485     Выходит из ближайшего цикла или switch — break;
2486   Ветка SpvOpVariable
2486     Записывает в *hasResult значение true
2486     Записывает в *hasResultType значение true
2486     Выходит из ближайшего цикла или switch — break;
2487   Ветка SpvOpImageTexelPointer
2487     Записывает в *hasResult значение true
2487     Записывает в *hasResultType значение true
2487     Выходит из ближайшего цикла или switch — break;
2488   Ветка SpvOpLoad
2488     Записывает в *hasResult значение true
2488     Записывает в *hasResultType значение true
2488     Выходит из ближайшего цикла или switch — break;
2489   Ветка SpvOpStore
2489     Записывает в *hasResult значение false
2489     Записывает в *hasResultType значение false
2489     Выходит из ближайшего цикла или switch — break;
2490   Ветка SpvOpCopyMemory
2490     Записывает в *hasResult значение false
2490     Записывает в *hasResultType значение false
2490     Выходит из ближайшего цикла или switch — break;
2491   Ветка SpvOpCopyMemorySized
2491     Записывает в *hasResult значение false
2491     Записывает в *hasResultType значение false
2491     Выходит из ближайшего цикла или switch — break;
2492   Ветка SpvOpAccessChain
2492     Записывает в *hasResult значение true
2492     Записывает в *hasResultType значение true
2492     Выходит из ближайшего цикла или switch — break;
2493   Ветка SpvOpInBoundsAccessChain
2493     Записывает в *hasResult значение true
2493     Записывает в *hasResultType значение true
2493     Выходит из ближайшего цикла или switch — break;
2494   Ветка SpvOpPtrAccessChain
2494     Записывает в *hasResult значение true
2494     Записывает в *hasResultType значение true
2494     Выходит из ближайшего цикла или switch — break;
2495   Ветка SpvOpArrayLength
2495     Записывает в *hasResult значение true
2495     Записывает в *hasResultType значение true
2495     Выходит из ближайшего цикла или switch — break;
2496   Ветка SpvOpGenericPtrMemSemantics
2496     Записывает в *hasResult значение true
2496     Записывает в *hasResultType значение true
2496     Выходит из ближайшего цикла или switch — break;
2497   Ветка SpvOpInBoundsPtrAccessChain
2497     Записывает в *hasResult значение true
2497     Записывает в *hasResultType значение true
2497     Выходит из ближайшего цикла или switch — break;
2498   Ветка SpvOpDecorate
2498     Записывает в *hasResult значение false
2498     Записывает в *hasResultType значение false
2498     Выходит из ближайшего цикла или switch — break;
2499   Ветка SpvOpMemberDecorate
2499     Записывает в *hasResult значение false
2499     Записывает в *hasResultType значение false
2499     Выходит из ближайшего цикла или switch — break;
2500   Ветка SpvOpDecorationGroup
2500     Записывает в *hasResult значение true
2500     Записывает в *hasResultType значение false
2500     Выходит из ближайшего цикла или switch — break;
2501   Ветка SpvOpGroupDecorate
2501     Записывает в *hasResult значение false
2501     Записывает в *hasResultType значение false
2501     Выходит из ближайшего цикла или switch — break;
2502   Ветка SpvOpGroupMemberDecorate
2502     Записывает в *hasResult значение false
2502     Записывает в *hasResultType значение false
2502     Выходит из ближайшего цикла или switch — break;
2503   Ветка SpvOpVectorExtractDynamic
2503     Записывает в *hasResult значение true
2503     Записывает в *hasResultType значение true
2503     Выходит из ближайшего цикла или switch — break;
2504   Ветка SpvOpVectorInsertDynamic
2504     Записывает в *hasResult значение true
2504     Записывает в *hasResultType значение true
2504     Выходит из ближайшего цикла или switch — break;
2505   Ветка SpvOpVectorShuffle
2505     Записывает в *hasResult значение true
2505     Записывает в *hasResultType значение true
2505     Выходит из ближайшего цикла или switch — break;
2506   Ветка SpvOpCompositeConstruct
2506     Записывает в *hasResult значение true
2506     Записывает в *hasResultType значение true
2506     Выходит из ближайшего цикла или switch — break;
2507   Ветка SpvOpCompositeExtract
2507     Записывает в *hasResult значение true
2507     Записывает в *hasResultType значение true
2507     Выходит из ближайшего цикла или switch — break;
2508   Ветка SpvOpCompositeInsert
2508     Записывает в *hasResult значение true
2508     Записывает в *hasResultType значение true
2508     Выходит из ближайшего цикла или switch — break;
2509   Ветка SpvOpCopyObject
2509     Записывает в *hasResult значение true
2509     Записывает в *hasResultType значение true
2509     Выходит из ближайшего цикла или switch — break;
2510   Ветка SpvOpTranspose
2510     Записывает в *hasResult значение true
2510     Записывает в *hasResultType значение true
2510     Выходит из ближайшего цикла или switch — break;
2511   Ветка SpvOpSampledImage
2511     Записывает в *hasResult значение true
2511     Записывает в *hasResultType значение true
2511     Выходит из ближайшего цикла или switch — break;
2512   Ветка SpvOpImageSampleImplicitLod
2512     Записывает в *hasResult значение true
2512     Записывает в *hasResultType значение true
2512     Выходит из ближайшего цикла или switch — break;
2513   Ветка SpvOpImageSampleExplicitLod
2513     Записывает в *hasResult значение true
2513     Записывает в *hasResultType значение true
2513     Выходит из ближайшего цикла или switch — break;
2514   Ветка SpvOpImageSampleDrefImplicitLod
2514     Записывает в *hasResult значение true
2514     Записывает в *hasResultType значение true
2514     Выходит из ближайшего цикла или switch — break;
2515   Ветка SpvOpImageSampleDrefExplicitLod
2515     Записывает в *hasResult значение true
2515     Записывает в *hasResultType значение true
2515     Выходит из ближайшего цикла или switch — break;
2516   Ветка SpvOpImageSampleProjImplicitLod
2516     Записывает в *hasResult значение true
2516     Записывает в *hasResultType значение true
2516     Выходит из ближайшего цикла или switch — break;
2517   Ветка SpvOpImageSampleProjExplicitLod
2517     Записывает в *hasResult значение true
2517     Записывает в *hasResultType значение true
2517     Выходит из ближайшего цикла или switch — break;
2518   Ветка SpvOpImageSampleProjDrefImplicitLod
2518     Записывает в *hasResult значение true
2518     Записывает в *hasResultType значение true
2518     Выходит из ближайшего цикла или switch — break;
2519   Ветка SpvOpImageSampleProjDrefExplicitLod
2519     Записывает в *hasResult значение true
2519     Записывает в *hasResultType значение true
2519     Выходит из ближайшего цикла или switch — break;
2520   Ветка SpvOpImageFetch
2520     Записывает в *hasResult значение true
2520     Записывает в *hasResultType значение true
2520     Выходит из ближайшего цикла или switch — break;
2521   Ветка SpvOpImageGather
2521     Записывает в *hasResult значение true
2521     Записывает в *hasResultType значение true
2521     Выходит из ближайшего цикла или switch — break;
2522   Ветка SpvOpImageDrefGather
2522     Записывает в *hasResult значение true
2522     Записывает в *hasResultType значение true
2522     Выходит из ближайшего цикла или switch — break;
2523   Ветка SpvOpImageRead
2523     Записывает в *hasResult значение true
2523     Записывает в *hasResultType значение true
2523     Выходит из ближайшего цикла или switch — break;
2524   Ветка SpvOpImageWrite
2524     Записывает в *hasResult значение false
2524     Записывает в *hasResultType значение false
2524     Выходит из ближайшего цикла или switch — break;
2525   Ветка SpvOpImage
2525     Записывает в *hasResult значение true
2525     Записывает в *hasResultType значение true
2525     Выходит из ближайшего цикла или switch — break;
2526   Ветка SpvOpImageQueryFormat
2526     Записывает в *hasResult значение true
2526     Записывает в *hasResultType значение true
2526     Выходит из ближайшего цикла или switch — break;
2527   Ветка SpvOpImageQueryOrder
2527     Записывает в *hasResult значение true
2527     Записывает в *hasResultType значение true
2527     Выходит из ближайшего цикла или switch — break;
2528   Ветка SpvOpImageQuerySizeLod
2528     Записывает в *hasResult значение true
2528     Записывает в *hasResultType значение true
2528     Выходит из ближайшего цикла или switch — break;
2529   Ветка SpvOpImageQuerySize
2529     Записывает в *hasResult значение true
2529     Записывает в *hasResultType значение true
2529     Выходит из ближайшего цикла или switch — break;
2530   Ветка SpvOpImageQueryLod
2530     Записывает в *hasResult значение true
2530     Записывает в *hasResultType значение true
2530     Выходит из ближайшего цикла или switch — break;
2531   Ветка SpvOpImageQueryLevels
2531     Записывает в *hasResult значение true
2531     Записывает в *hasResultType значение true
2531     Выходит из ближайшего цикла или switch — break;
2532   Ветка SpvOpImageQuerySamples
2532     Записывает в *hasResult значение true
2532     Записывает в *hasResultType значение true
2532     Выходит из ближайшего цикла или switch — break;
2533   Ветка SpvOpConvertFToU
2533     Записывает в *hasResult значение true
2533     Записывает в *hasResultType значение true
2533     Выходит из ближайшего цикла или switch — break;
2534   Ветка SpvOpConvertFToS
2534     Записывает в *hasResult значение true
2534     Записывает в *hasResultType значение true
2534     Выходит из ближайшего цикла или switch — break;
2535   Ветка SpvOpConvertSToF
2535     Записывает в *hasResult значение true
2535     Записывает в *hasResultType значение true
2535     Выходит из ближайшего цикла или switch — break;
2536   Ветка SpvOpConvertUToF
2536     Записывает в *hasResult значение true
2536     Записывает в *hasResultType значение true
2536     Выходит из ближайшего цикла или switch — break;
2537   Ветка SpvOpUConvert
2537     Записывает в *hasResult значение true
2537     Записывает в *hasResultType значение true
2537     Выходит из ближайшего цикла или switch — break;
2538   Ветка SpvOpSConvert
2538     Записывает в *hasResult значение true
2538     Записывает в *hasResultType значение true
2538     Выходит из ближайшего цикла или switch — break;
2539   Ветка SpvOpFConvert
2539     Записывает в *hasResult значение true
2539     Записывает в *hasResultType значение true
2539     Выходит из ближайшего цикла или switch — break;
2540   Ветка SpvOpQuantizeToF16
2540     Записывает в *hasResult значение true
2540     Записывает в *hasResultType значение true
2540     Выходит из ближайшего цикла или switch — break;
2541   Ветка SpvOpConvertPtrToU
2541     Записывает в *hasResult значение true
2541     Записывает в *hasResultType значение true
2541     Выходит из ближайшего цикла или switch — break;
2542   Ветка SpvOpSatConvertSToU
2542     Записывает в *hasResult значение true
2542     Записывает в *hasResultType значение true
2542     Выходит из ближайшего цикла или switch — break;
2543   Ветка SpvOpSatConvertUToS
2543     Записывает в *hasResult значение true
2543     Записывает в *hasResultType значение true
2543     Выходит из ближайшего цикла или switch — break;
2544   Ветка SpvOpConvertUToPtr
2544     Записывает в *hasResult значение true
2544     Записывает в *hasResultType значение true
2544     Выходит из ближайшего цикла или switch — break;
2545   Ветка SpvOpPtrCastToGeneric
2545     Записывает в *hasResult значение true
2545     Записывает в *hasResultType значение true
2545     Выходит из ближайшего цикла или switch — break;
2546   Ветка SpvOpGenericCastToPtr
2546     Записывает в *hasResult значение true
2546     Записывает в *hasResultType значение true
2546     Выходит из ближайшего цикла или switch — break;
2547   Ветка SpvOpGenericCastToPtrExplicit
2547     Записывает в *hasResult значение true
2547     Записывает в *hasResultType значение true
2547     Выходит из ближайшего цикла или switch — break;
2548   Ветка SpvOpBitcast
2548     Записывает в *hasResult значение true
2548     Записывает в *hasResultType значение true
2548     Выходит из ближайшего цикла или switch — break;
2549   Ветка SpvOpSNegate
2549     Записывает в *hasResult значение true
2549     Записывает в *hasResultType значение true
2549     Выходит из ближайшего цикла или switch — break;
2550   Ветка SpvOpFNegate
2550     Записывает в *hasResult значение true
2550     Записывает в *hasResultType значение true
2550     Выходит из ближайшего цикла или switch — break;
2551   Ветка SpvOpIAdd
2551     Записывает в *hasResult значение true
2551     Записывает в *hasResultType значение true
2551     Выходит из ближайшего цикла или switch — break;
2552   Ветка SpvOpFAdd
2552     Записывает в *hasResult значение true
2552     Записывает в *hasResultType значение true
2552     Выходит из ближайшего цикла или switch — break;
2553   Ветка SpvOpISub
2553     Записывает в *hasResult значение true
2553     Записывает в *hasResultType значение true
2553     Выходит из ближайшего цикла или switch — break;
2554   Ветка SpvOpFSub
2554     Записывает в *hasResult значение true
2554     Записывает в *hasResultType значение true
2554     Выходит из ближайшего цикла или switch — break;
2555   Ветка SpvOpIMul
2555     Записывает в *hasResult значение true
2555     Записывает в *hasResultType значение true
2555     Выходит из ближайшего цикла или switch — break;
2556   Ветка SpvOpFMul
2556     Записывает в *hasResult значение true
2556     Записывает в *hasResultType значение true
2556     Выходит из ближайшего цикла или switch — break;
2557   Ветка SpvOpUDiv
2557     Записывает в *hasResult значение true
2557     Записывает в *hasResultType значение true
2557     Выходит из ближайшего цикла или switch — break;
2558   Ветка SpvOpSDiv
2558     Записывает в *hasResult значение true
2558     Записывает в *hasResultType значение true
2558     Выходит из ближайшего цикла или switch — break;
2559   Ветка SpvOpFDiv
2559     Записывает в *hasResult значение true
2559     Записывает в *hasResultType значение true
2559     Выходит из ближайшего цикла или switch — break;
2560   Ветка SpvOpUMod
2560     Записывает в *hasResult значение true
2560     Записывает в *hasResultType значение true
2560     Выходит из ближайшего цикла или switch — break;
2561   Ветка SpvOpSRem
2561     Записывает в *hasResult значение true
2561     Записывает в *hasResultType значение true
2561     Выходит из ближайшего цикла или switch — break;
2562   Ветка SpvOpSMod
2562     Записывает в *hasResult значение true
2562     Записывает в *hasResultType значение true
2562     Выходит из ближайшего цикла или switch — break;
2563   Ветка SpvOpFRem
2563     Записывает в *hasResult значение true
2563     Записывает в *hasResultType значение true
2563     Выходит из ближайшего цикла или switch — break;
2564   Ветка SpvOpFMod
2564     Записывает в *hasResult значение true
2564     Записывает в *hasResultType значение true
2564     Выходит из ближайшего цикла или switch — break;
2565   Ветка SpvOpVectorTimesScalar
2565     Записывает в *hasResult значение true
2565     Записывает в *hasResultType значение true
2565     Выходит из ближайшего цикла или switch — break;
2566   Ветка SpvOpMatrixTimesScalar
2566     Записывает в *hasResult значение true
2566     Записывает в *hasResultType значение true
2566     Выходит из ближайшего цикла или switch — break;
2567   Ветка SpvOpVectorTimesMatrix
2567     Записывает в *hasResult значение true
2567     Записывает в *hasResultType значение true
2567     Выходит из ближайшего цикла или switch — break;
2568   Ветка SpvOpMatrixTimesVector
2568     Записывает в *hasResult значение true
2568     Записывает в *hasResultType значение true
2568     Выходит из ближайшего цикла или switch — break;
2569   Ветка SpvOpMatrixTimesMatrix
2569     Записывает в *hasResult значение true
2569     Записывает в *hasResultType значение true
2569     Выходит из ближайшего цикла или switch — break;
2570   Ветка SpvOpOuterProduct
2570     Записывает в *hasResult значение true
2570     Записывает в *hasResultType значение true
2570     Выходит из ближайшего цикла или switch — break;
2571   Ветка SpvOpDot
2571     Записывает в *hasResult значение true
2571     Записывает в *hasResultType значение true
2571     Выходит из ближайшего цикла или switch — break;
2572   Ветка SpvOpIAddCarry
2572     Записывает в *hasResult значение true
2572     Записывает в *hasResultType значение true
2572     Выходит из ближайшего цикла или switch — break;
2573   Ветка SpvOpISubBorrow
2573     Записывает в *hasResult значение true
2573     Записывает в *hasResultType значение true
2573     Выходит из ближайшего цикла или switch — break;
2574   Ветка SpvOpUMulExtended
2574     Записывает в *hasResult значение true
2574     Записывает в *hasResultType значение true
2574     Выходит из ближайшего цикла или switch — break;
2575   Ветка SpvOpSMulExtended
2575     Записывает в *hasResult значение true
2575     Записывает в *hasResultType значение true
2575     Выходит из ближайшего цикла или switch — break;
2576   Ветка SpvOpAny
2576     Записывает в *hasResult значение true
2576     Записывает в *hasResultType значение true
2576     Выходит из ближайшего цикла или switch — break;
2577   Ветка SpvOpAll
2577     Записывает в *hasResult значение true
2577     Записывает в *hasResultType значение true
2577     Выходит из ближайшего цикла или switch — break;
2578   Ветка SpvOpIsNan
2578     Записывает в *hasResult значение true
2578     Записывает в *hasResultType значение true
2578     Выходит из ближайшего цикла или switch — break;
2579   Ветка SpvOpIsInf
2579     Записывает в *hasResult значение true
2579     Записывает в *hasResultType значение true
2579     Выходит из ближайшего цикла или switch — break;
2580   Ветка SpvOpIsFinite
2580     Записывает в *hasResult значение true
2580     Записывает в *hasResultType значение true
2580     Выходит из ближайшего цикла или switch — break;
2581   Ветка SpvOpIsNormal
2581     Записывает в *hasResult значение true
2581     Записывает в *hasResultType значение true
2581     Выходит из ближайшего цикла или switch — break;
2582   Ветка SpvOpSignBitSet
2582     Записывает в *hasResult значение true
2582     Записывает в *hasResultType значение true
2582     Выходит из ближайшего цикла или switch — break;
2583   Ветка SpvOpLessOrGreater
2583     Записывает в *hasResult значение true
2583     Записывает в *hasResultType значение true
2583     Выходит из ближайшего цикла или switch — break;
2584   Ветка SpvOpOrdered
2584     Записывает в *hasResult значение true
2584     Записывает в *hasResultType значение true
2584     Выходит из ближайшего цикла или switch — break;
2585   Ветка SpvOpUnordered
2585     Записывает в *hasResult значение true
2585     Записывает в *hasResultType значение true
2585     Выходит из ближайшего цикла или switch — break;
2586   Ветка SpvOpLogicalEqual
2586     Записывает в *hasResult значение true
2586     Записывает в *hasResultType значение true
2586     Выходит из ближайшего цикла или switch — break;
2587   Ветка SpvOpLogicalNotEqual
2587     Записывает в *hasResult значение true
2587     Записывает в *hasResultType значение true
2587     Выходит из ближайшего цикла или switch — break;
2588   Ветка SpvOpLogicalOr
2588     Записывает в *hasResult значение true
2588     Записывает в *hasResultType значение true
2588     Выходит из ближайшего цикла или switch — break;
2589   Ветка SpvOpLogicalAnd
2589     Записывает в *hasResult значение true
2589     Записывает в *hasResultType значение true
2589     Выходит из ближайшего цикла или switch — break;
2590   Ветка SpvOpLogicalNot
2590     Записывает в *hasResult значение true
2590     Записывает в *hasResultType значение true
2590     Выходит из ближайшего цикла или switch — break;
2591   Ветка SpvOpSelect
2591     Записывает в *hasResult значение true
2591     Записывает в *hasResultType значение true
2591     Выходит из ближайшего цикла или switch — break;
2592   Ветка SpvOpIEqual
2592     Записывает в *hasResult значение true
2592     Записывает в *hasResultType значение true
2592     Выходит из ближайшего цикла или switch — break;
2593   Ветка SpvOpINotEqual
2593     Записывает в *hasResult значение true
2593     Записывает в *hasResultType значение true
2593     Выходит из ближайшего цикла или switch — break;
2594   Ветка SpvOpUGreaterThan
2594     Записывает в *hasResult значение true
2594     Записывает в *hasResultType значение true
2594     Выходит из ближайшего цикла или switch — break;
2595   Ветка SpvOpSGreaterThan
2595     Записывает в *hasResult значение true
2595     Записывает в *hasResultType значение true
2595     Выходит из ближайшего цикла или switch — break;
2596   Ветка SpvOpUGreaterThanEqual
2596     Записывает в *hasResult значение true
2596     Записывает в *hasResultType значение true
2596     Выходит из ближайшего цикла или switch — break;
2597   Ветка SpvOpSGreaterThanEqual
2597     Записывает в *hasResult значение true
2597     Записывает в *hasResultType значение true
2597     Выходит из ближайшего цикла или switch — break;
2598   Ветка SpvOpULessThan
2598     Записывает в *hasResult значение true
2598     Записывает в *hasResultType значение true
2598     Выходит из ближайшего цикла или switch — break;
2599   Ветка SpvOpSLessThan
2599     Записывает в *hasResult значение true
2599     Записывает в *hasResultType значение true
2599     Выходит из ближайшего цикла или switch — break;
2600   Ветка SpvOpULessThanEqual
2600     Записывает в *hasResult значение true
2600     Записывает в *hasResultType значение true
2600     Выходит из ближайшего цикла или switch — break;
2601   Ветка SpvOpSLessThanEqual
2601     Записывает в *hasResult значение true
2601     Записывает в *hasResultType значение true
2601     Выходит из ближайшего цикла или switch — break;
2602   Ветка SpvOpFOrdEqual
2602     Записывает в *hasResult значение true
2602     Записывает в *hasResultType значение true
2602     Выходит из ближайшего цикла или switch — break;
2603   Ветка SpvOpFUnordEqual
2603     Записывает в *hasResult значение true
2603     Записывает в *hasResultType значение true
2603     Выходит из ближайшего цикла или switch — break;
2604   Ветка SpvOpFOrdNotEqual
2604     Записывает в *hasResult значение true
2604     Записывает в *hasResultType значение true
2604     Выходит из ближайшего цикла или switch — break;
2605   Ветка SpvOpFUnordNotEqual
2605     Записывает в *hasResult значение true
2605     Записывает в *hasResultType значение true
2605     Выходит из ближайшего цикла или switch — break;
2606   Ветка SpvOpFOrdLessThan
2606     Записывает в *hasResult значение true
2606     Записывает в *hasResultType значение true
2606     Выходит из ближайшего цикла или switch — break;
2607   Ветка SpvOpFUnordLessThan
2607     Записывает в *hasResult значение true
2607     Записывает в *hasResultType значение true
2607     Выходит из ближайшего цикла или switch — break;
2608   Ветка SpvOpFOrdGreaterThan
2608     Записывает в *hasResult значение true
2608     Записывает в *hasResultType значение true
2608     Выходит из ближайшего цикла или switch — break;
2609   Ветка SpvOpFUnordGreaterThan
2609     Записывает в *hasResult значение true
2609     Записывает в *hasResultType значение true
2609     Выходит из ближайшего цикла или switch — break;
2610   Ветка SpvOpFOrdLessThanEqual
2610     Записывает в *hasResult значение true
2610     Записывает в *hasResultType значение true
2610     Выходит из ближайшего цикла или switch — break;
2611   Ветка SpvOpFUnordLessThanEqual
2611     Записывает в *hasResult значение true
2611     Записывает в *hasResultType значение true
2611     Выходит из ближайшего цикла или switch — break;
2612   Ветка SpvOpFOrdGreaterThanEqual
2612     Записывает в *hasResult значение true
2612     Записывает в *hasResultType значение true
2612     Выходит из ближайшего цикла или switch — break;
2613   Ветка SpvOpFUnordGreaterThanEqual
2613     Записывает в *hasResult значение true
2613     Записывает в *hasResultType значение true
2613     Выходит из ближайшего цикла или switch — break;
2614   Ветка SpvOpShiftRightLogical
2614     Записывает в *hasResult значение true
2614     Записывает в *hasResultType значение true
2614     Выходит из ближайшего цикла или switch — break;
2615   Ветка SpvOpShiftRightArithmetic
2615     Записывает в *hasResult значение true
2615     Записывает в *hasResultType значение true
2615     Выходит из ближайшего цикла или switch — break;
2616   Ветка SpvOpShiftLeftLogical
2616     Записывает в *hasResult значение true
2616     Записывает в *hasResultType значение true
2616     Выходит из ближайшего цикла или switch — break;
2617   Ветка SpvOpBitwiseOr
2617     Записывает в *hasResult значение true
2617     Записывает в *hasResultType значение true
2617     Выходит из ближайшего цикла или switch — break;
2618   Ветка SpvOpBitwiseXor
2618     Записывает в *hasResult значение true
2618     Записывает в *hasResultType значение true
2618     Выходит из ближайшего цикла или switch — break;
2619   Ветка SpvOpBitwiseAnd
2619     Записывает в *hasResult значение true
2619     Записывает в *hasResultType значение true
2619     Выходит из ближайшего цикла или switch — break;
2620   Ветка SpvOpNot
2620     Записывает в *hasResult значение true
2620     Записывает в *hasResultType значение true
2620     Выходит из ближайшего цикла или switch — break;
2621   Ветка SpvOpBitFieldInsert
2621     Записывает в *hasResult значение true
2621     Записывает в *hasResultType значение true
2621     Выходит из ближайшего цикла или switch — break;
2622   Ветка SpvOpBitFieldSExtract
2622     Записывает в *hasResult значение true
2622     Записывает в *hasResultType значение true
2622     Выходит из ближайшего цикла или switch — break;
2623   Ветка SpvOpBitFieldUExtract
2623     Записывает в *hasResult значение true
2623     Записывает в *hasResultType значение true
2623     Выходит из ближайшего цикла или switch — break;
2624   Ветка SpvOpBitReverse
2624     Записывает в *hasResult значение true
2624     Записывает в *hasResultType значение true
2624     Выходит из ближайшего цикла или switch — break;
2625   Ветка SpvOpBitCount
2625     Записывает в *hasResult значение true
2625     Записывает в *hasResultType значение true
2625     Выходит из ближайшего цикла или switch — break;
2626   Ветка SpvOpDPdx
2626     Записывает в *hasResult значение true
2626     Записывает в *hasResultType значение true
2626     Выходит из ближайшего цикла или switch — break;
2627   Ветка SpvOpDPdy
2627     Записывает в *hasResult значение true
2627     Записывает в *hasResultType значение true
2627     Выходит из ближайшего цикла или switch — break;
2628   Ветка SpvOpFwidth
2628     Записывает в *hasResult значение true
2628     Записывает в *hasResultType значение true
2628     Выходит из ближайшего цикла или switch — break;
2629   Ветка SpvOpDPdxFine
2629     Записывает в *hasResult значение true
2629     Записывает в *hasResultType значение true
2629     Выходит из ближайшего цикла или switch — break;
2630   Ветка SpvOpDPdyFine
2630     Записывает в *hasResult значение true
2630     Записывает в *hasResultType значение true
2630     Выходит из ближайшего цикла или switch — break;
2631   Ветка SpvOpFwidthFine
2631     Записывает в *hasResult значение true
2631     Записывает в *hasResultType значение true
2631     Выходит из ближайшего цикла или switch — break;
2632   Ветка SpvOpDPdxCoarse
2632     Записывает в *hasResult значение true
2632     Записывает в *hasResultType значение true
2632     Выходит из ближайшего цикла или switch — break;
2633   Ветка SpvOpDPdyCoarse
2633     Записывает в *hasResult значение true
2633     Записывает в *hasResultType значение true
2633     Выходит из ближайшего цикла или switch — break;
2634   Ветка SpvOpFwidthCoarse
2634     Записывает в *hasResult значение true
2634     Записывает в *hasResultType значение true
2634     Выходит из ближайшего цикла или switch — break;
2635   Ветка SpvOpEmitVertex
2635     Записывает в *hasResult значение false
2635     Записывает в *hasResultType значение false
2635     Выходит из ближайшего цикла или switch — break;
2636   Ветка SpvOpEndPrimitive
2636     Записывает в *hasResult значение false
2636     Записывает в *hasResultType значение false
2636     Выходит из ближайшего цикла или switch — break;
2637   Ветка SpvOpEmitStreamVertex
2637     Записывает в *hasResult значение false
2637     Записывает в *hasResultType значение false
2637     Выходит из ближайшего цикла или switch — break;
2638   Ветка SpvOpEndStreamPrimitive
2638     Записывает в *hasResult значение false
2638     Записывает в *hasResultType значение false
2638     Выходит из ближайшего цикла или switch — break;
2639   Ветка SpvOpControlBarrier
2639     Записывает в *hasResult значение false
2639     Записывает в *hasResultType значение false
2639     Выходит из ближайшего цикла или switch — break;
2640   Ветка SpvOpMemoryBarrier
2640     Записывает в *hasResult значение false
2640     Записывает в *hasResultType значение false
2640     Выходит из ближайшего цикла или switch — break;
2641   Ветка SpvOpAtomicLoad
2641     Записывает в *hasResult значение true
2641     Записывает в *hasResultType значение true
2641     Выходит из ближайшего цикла или switch — break;
2642   Ветка SpvOpAtomicStore
2642     Записывает в *hasResult значение false
2642     Записывает в *hasResultType значение false
2642     Выходит из ближайшего цикла или switch — break;
2643   Ветка SpvOpAtomicExchange
2643     Записывает в *hasResult значение true
2643     Записывает в *hasResultType значение true
2643     Выходит из ближайшего цикла или switch — break;
2644   Ветка SpvOpAtomicCompareExchange
2644     Записывает в *hasResult значение true
2644     Записывает в *hasResultType значение true
2644     Выходит из ближайшего цикла или switch — break;
2645   Ветка SpvOpAtomicCompareExchangeWeak
2645     Записывает в *hasResult значение true
2645     Записывает в *hasResultType значение true
2645     Выходит из ближайшего цикла или switch — break;
2646   Ветка SpvOpAtomicIIncrement
2646     Записывает в *hasResult значение true
2646     Записывает в *hasResultType значение true
2646     Выходит из ближайшего цикла или switch — break;
2647   Ветка SpvOpAtomicIDecrement
2647     Записывает в *hasResult значение true
2647     Записывает в *hasResultType значение true
2647     Выходит из ближайшего цикла или switch — break;
2648   Ветка SpvOpAtomicIAdd
2648     Записывает в *hasResult значение true
2648     Записывает в *hasResultType значение true
2648     Выходит из ближайшего цикла или switch — break;
2649   Ветка SpvOpAtomicISub
2649     Записывает в *hasResult значение true
2649     Записывает в *hasResultType значение true
2649     Выходит из ближайшего цикла или switch — break;
2650   Ветка SpvOpAtomicSMin
2650     Записывает в *hasResult значение true
2650     Записывает в *hasResultType значение true
2650     Выходит из ближайшего цикла или switch — break;
2651   Ветка SpvOpAtomicUMin
2651     Записывает в *hasResult значение true
2651     Записывает в *hasResultType значение true
2651     Выходит из ближайшего цикла или switch — break;
2652   Ветка SpvOpAtomicSMax
2652     Записывает в *hasResult значение true
2652     Записывает в *hasResultType значение true
2652     Выходит из ближайшего цикла или switch — break;
2653   Ветка SpvOpAtomicUMax
2653     Записывает в *hasResult значение true
2653     Записывает в *hasResultType значение true
2653     Выходит из ближайшего цикла или switch — break;
2654   Ветка SpvOpAtomicAnd
2654     Записывает в *hasResult значение true
2654     Записывает в *hasResultType значение true
2654     Выходит из ближайшего цикла или switch — break;
2655   Ветка SpvOpAtomicOr
2655     Записывает в *hasResult значение true
2655     Записывает в *hasResultType значение true
2655     Выходит из ближайшего цикла или switch — break;
2656   Ветка SpvOpAtomicXor
2656     Записывает в *hasResult значение true
2656     Записывает в *hasResultType значение true
2656     Выходит из ближайшего цикла или switch — break;
2657   Ветка SpvOpPhi
2657     Записывает в *hasResult значение true
2657     Записывает в *hasResultType значение true
2657     Выходит из ближайшего цикла или switch — break;
2658   Ветка SpvOpLoopMerge
2658     Записывает в *hasResult значение false
2658     Записывает в *hasResultType значение false
2658     Выходит из ближайшего цикла или switch — break;
2659   Ветка SpvOpSelectionMerge
2659     Записывает в *hasResult значение false
2659     Записывает в *hasResultType значение false
2659     Выходит из ближайшего цикла или switch — break;
2660   Ветка SpvOpLabel
2660     Записывает в *hasResult значение true
2660     Записывает в *hasResultType значение false
2660     Выходит из ближайшего цикла или switch — break;
2661   Ветка SpvOpBranch
2661     Записывает в *hasResult значение false
2661     Записывает в *hasResultType значение false
2661     Выходит из ближайшего цикла или switch — break;
2662   Ветка SpvOpBranchConditional
2662     Записывает в *hasResult значение false
2662     Записывает в *hasResultType значение false
2662     Выходит из ближайшего цикла или switch — break;
2663   Ветка SpvOpSwitch
2663     Записывает в *hasResult значение false
2663     Записывает в *hasResultType значение false
2663     Выходит из ближайшего цикла или switch — break;
2664   Ветка SpvOpKill
2664     Записывает в *hasResult значение false
2664     Записывает в *hasResultType значение false
2664     Выходит из ближайшего цикла или switch — break;
2665   Ветка SpvOpReturn
2665     Записывает в *hasResult значение false
2665     Записывает в *hasResultType значение false
2665     Выходит из ближайшего цикла или switch — break;
2666   Ветка SpvOpReturnValue
2666     Записывает в *hasResult значение false
2666     Записывает в *hasResultType значение false
2666     Выходит из ближайшего цикла или switch — break;
2667   Ветка SpvOpUnreachable
2667     Записывает в *hasResult значение false
2667     Записывает в *hasResultType значение false
2667     Выходит из ближайшего цикла или switch — break;
2668   Ветка SpvOpLifetimeStart
2668     Записывает в *hasResult значение false
2668     Записывает в *hasResultType значение false
2668     Выходит из ближайшего цикла или switch — break;
2669   Ветка SpvOpLifetimeStop
2669     Записывает в *hasResult значение false
2669     Записывает в *hasResultType значение false
2669     Выходит из ближайшего цикла или switch — break;
2670   Ветка SpvOpGroupAsyncCopy
2670     Записывает в *hasResult значение true
2670     Записывает в *hasResultType значение true
2670     Выходит из ближайшего цикла или switch — break;
2671   Ветка SpvOpGroupWaitEvents
2671     Записывает в *hasResult значение false
2671     Записывает в *hasResultType значение false
2671     Выходит из ближайшего цикла или switch — break;
2672   Ветка SpvOpGroupAll
2672     Записывает в *hasResult значение true
2672     Записывает в *hasResultType значение true
2672     Выходит из ближайшего цикла или switch — break;
2673   Ветка SpvOpGroupAny
2673     Записывает в *hasResult значение true
2673     Записывает в *hasResultType значение true
2673     Выходит из ближайшего цикла или switch — break;
2674   Ветка SpvOpGroupBroadcast
2674     Записывает в *hasResult значение true
2674     Записывает в *hasResultType значение true
2674     Выходит из ближайшего цикла или switch — break;
2675   Ветка SpvOpGroupIAdd
2675     Записывает в *hasResult значение true
2675     Записывает в *hasResultType значение true
2675     Выходит из ближайшего цикла или switch — break;
2676   Ветка SpvOpGroupFAdd
2676     Записывает в *hasResult значение true
2676     Записывает в *hasResultType значение true
2676     Выходит из ближайшего цикла или switch — break;
2677   Ветка SpvOpGroupFMin
2677     Записывает в *hasResult значение true
2677     Записывает в *hasResultType значение true
2677     Выходит из ближайшего цикла или switch — break;
2678   Ветка SpvOpGroupUMin
2678     Записывает в *hasResult значение true
2678     Записывает в *hasResultType значение true
2678     Выходит из ближайшего цикла или switch — break;
2679   Ветка SpvOpGroupSMin
2679     Записывает в *hasResult значение true
2679     Записывает в *hasResultType значение true
2679     Выходит из ближайшего цикла или switch — break;
2680   Ветка SpvOpGroupFMax
2680     Записывает в *hasResult значение true
2680     Записывает в *hasResultType значение true
2680     Выходит из ближайшего цикла или switch — break;
2681   Ветка SpvOpGroupUMax
2681     Записывает в *hasResult значение true
2681     Записывает в *hasResultType значение true
2681     Выходит из ближайшего цикла или switch — break;
2682   Ветка SpvOpGroupSMax
2682     Записывает в *hasResult значение true
2682     Записывает в *hasResultType значение true
2682     Выходит из ближайшего цикла или switch — break;
2683   Ветка SpvOpReadPipe
2683     Записывает в *hasResult значение true
2683     Записывает в *hasResultType значение true
2683     Выходит из ближайшего цикла или switch — break;
2684   Ветка SpvOpWritePipe
2684     Записывает в *hasResult значение true
2684     Записывает в *hasResultType значение true
2684     Выходит из ближайшего цикла или switch — break;
2685   Ветка SpvOpReservedReadPipe
2685     Записывает в *hasResult значение true
2685     Записывает в *hasResultType значение true
2685     Выходит из ближайшего цикла или switch — break;
2686   Ветка SpvOpReservedWritePipe
2686     Записывает в *hasResult значение true
2686     Записывает в *hasResultType значение true
2686     Выходит из ближайшего цикла или switch — break;
2687   Ветка SpvOpReserveReadPipePackets
2687     Записывает в *hasResult значение true
2687     Записывает в *hasResultType значение true
2687     Выходит из ближайшего цикла или switch — break;
2688   Ветка SpvOpReserveWritePipePackets
2688     Записывает в *hasResult значение true
2688     Записывает в *hasResultType значение true
2688     Выходит из ближайшего цикла или switch — break;
2689   Ветка SpvOpCommitReadPipe
2689     Записывает в *hasResult значение false
2689     Записывает в *hasResultType значение false
2689     Выходит из ближайшего цикла или switch — break;
2690   Ветка SpvOpCommitWritePipe
2690     Записывает в *hasResult значение false
2690     Записывает в *hasResultType значение false
2690     Выходит из ближайшего цикла или switch — break;
2691   Ветка SpvOpIsValidReserveId
2691     Записывает в *hasResult значение true
2691     Записывает в *hasResultType значение true
2691     Выходит из ближайшего цикла или switch — break;
2692   Ветка SpvOpGetNumPipePackets
2692     Записывает в *hasResult значение true
2692     Записывает в *hasResultType значение true
2692     Выходит из ближайшего цикла или switch — break;
2693   Ветка SpvOpGetMaxPipePackets
2693     Записывает в *hasResult значение true
2693     Записывает в *hasResultType значение true
2693     Выходит из ближайшего цикла или switch — break;
2694   Ветка SpvOpGroupReserveReadPipePackets
2694     Записывает в *hasResult значение true
2694     Записывает в *hasResultType значение true
2694     Выходит из ближайшего цикла или switch — break;
2695   Ветка SpvOpGroupReserveWritePipePackets
2695     Записывает в *hasResult значение true
2695     Записывает в *hasResultType значение true
2695     Выходит из ближайшего цикла или switch — break;
2696   Ветка SpvOpGroupCommitReadPipe
2696     Записывает в *hasResult значение false
2696     Записывает в *hasResultType значение false
2696     Выходит из ближайшего цикла или switch — break;
2697   Ветка SpvOpGroupCommitWritePipe
2697     Записывает в *hasResult значение false
2697     Записывает в *hasResultType значение false
2697     Выходит из ближайшего цикла или switch — break;
2698   Ветка SpvOpEnqueueMarker
2698     Записывает в *hasResult значение true
2698     Записывает в *hasResultType значение true
2698     Выходит из ближайшего цикла или switch — break;
2699   Ветка SpvOpEnqueueKernel
2699     Записывает в *hasResult значение true
2699     Записывает в *hasResultType значение true
2699     Выходит из ближайшего цикла или switch — break;
2700   Ветка SpvOpGetKernelNDrangeSubGroupCount
2700     Записывает в *hasResult значение true
2700     Записывает в *hasResultType значение true
2700     Выходит из ближайшего цикла или switch — break;
2701   Ветка SpvOpGetKernelNDrangeMaxSubGroupSize
2701     Записывает в *hasResult значение true
2701     Записывает в *hasResultType значение true
2701     Выходит из ближайшего цикла или switch — break;
2702   Ветка SpvOpGetKernelWorkGroupSize
2702     Записывает в *hasResult значение true
2702     Записывает в *hasResultType значение true
2702     Выходит из ближайшего цикла или switch — break;
2703   Ветка SpvOpGetKernelPreferredWorkGroupSizeMultiple
2703     Записывает в *hasResult значение true
2703     Записывает в *hasResultType значение true
2703     Выходит из ближайшего цикла или switch — break;
2704   Ветка SpvOpRetainEvent
2704     Записывает в *hasResult значение false
2704     Записывает в *hasResultType значение false
2704     Выходит из ближайшего цикла или switch — break;
2705   Ветка SpvOpReleaseEvent
2705     Записывает в *hasResult значение false
2705     Записывает в *hasResultType значение false
2705     Выходит из ближайшего цикла или switch — break;
2706   Ветка SpvOpCreateUserEvent
2706     Записывает в *hasResult значение true
2706     Записывает в *hasResultType значение true
2706     Выходит из ближайшего цикла или switch — break;
2707   Ветка SpvOpIsValidEvent
2707     Записывает в *hasResult значение true
2707     Записывает в *hasResultType значение true
2707     Выходит из ближайшего цикла или switch — break;
2708   Ветка SpvOpSetUserEventStatus
2708     Записывает в *hasResult значение false
2708     Записывает в *hasResultType значение false
2708     Выходит из ближайшего цикла или switch — break;
2709   Ветка SpvOpCaptureEventProfilingInfo
2709     Записывает в *hasResult значение false
2709     Записывает в *hasResultType значение false
2709     Выходит из ближайшего цикла или switch — break;
2710   Ветка SpvOpGetDefaultQueue
2710     Записывает в *hasResult значение true
2710     Записывает в *hasResultType значение true
2710     Выходит из ближайшего цикла или switch — break;
2711   Ветка SpvOpBuildNDRange
2711     Записывает в *hasResult значение true
2711     Записывает в *hasResultType значение true
2711     Выходит из ближайшего цикла или switch — break;
2712   Ветка SpvOpImageSparseSampleImplicitLod
2712     Записывает в *hasResult значение true
2712     Записывает в *hasResultType значение true
2712     Выходит из ближайшего цикла или switch — break;
2713   Ветка SpvOpImageSparseSampleExplicitLod
2713     Записывает в *hasResult значение true
2713     Записывает в *hasResultType значение true
2713     Выходит из ближайшего цикла или switch — break;
2714   Ветка SpvOpImageSparseSampleDrefImplicitLod
2714     Записывает в *hasResult значение true
2714     Записывает в *hasResultType значение true
2714     Выходит из ближайшего цикла или switch — break;
2715   Ветка SpvOpImageSparseSampleDrefExplicitLod
2715     Записывает в *hasResult значение true
2715     Записывает в *hasResultType значение true
2715     Выходит из ближайшего цикла или switch — break;
2716   Ветка SpvOpImageSparseSampleProjImplicitLod
2716     Записывает в *hasResult значение true
2716     Записывает в *hasResultType значение true
2716     Выходит из ближайшего цикла или switch — break;
2717   Ветка SpvOpImageSparseSampleProjExplicitLod
2717     Записывает в *hasResult значение true
2717     Записывает в *hasResultType значение true
2717     Выходит из ближайшего цикла или switch — break;
2718   Ветка SpvOpImageSparseSampleProjDrefImplicitLod
2718     Записывает в *hasResult значение true
2718     Записывает в *hasResultType значение true
2718     Выходит из ближайшего цикла или switch — break;
2719   Ветка SpvOpImageSparseSampleProjDrefExplicitLod
2719     Записывает в *hasResult значение true
2719     Записывает в *hasResultType значение true
2719     Выходит из ближайшего цикла или switch — break;
2720   Ветка SpvOpImageSparseFetch
2720     Записывает в *hasResult значение true
2720     Записывает в *hasResultType значение true
2720     Выходит из ближайшего цикла или switch — break;
2721   Ветка SpvOpImageSparseGather
2721     Записывает в *hasResult значение true
2721     Записывает в *hasResultType значение true
2721     Выходит из ближайшего цикла или switch — break;
2722   Ветка SpvOpImageSparseDrefGather
2722     Записывает в *hasResult значение true
2722     Записывает в *hasResultType значение true
2722     Выходит из ближайшего цикла или switch — break;
2723   Ветка SpvOpImageSparseTexelsResident
2723     Записывает в *hasResult значение true
2723     Записывает в *hasResultType значение true
2723     Выходит из ближайшего цикла или switch — break;
2724   Ветка SpvOpNoLine
2724     Записывает в *hasResult значение false
2724     Записывает в *hasResultType значение false
2724     Выходит из ближайшего цикла или switch — break;
2725   Ветка SpvOpAtomicFlagTestAndSet
2725     Записывает в *hasResult значение true
2725     Записывает в *hasResultType значение true
2725     Выходит из ближайшего цикла или switch — break;
2726   Ветка SpvOpAtomicFlagClear
2726     Записывает в *hasResult значение false
2726     Записывает в *hasResultType значение false
2726     Выходит из ближайшего цикла или switch — break;
2727   Ветка SpvOpImageSparseRead
2727     Записывает в *hasResult значение true
2727     Записывает в *hasResultType значение true
2727     Выходит из ближайшего цикла или switch — break;
2728   Ветка SpvOpSizeOf
2728     Записывает в *hasResult значение true
2728     Записывает в *hasResultType значение true
2728     Выходит из ближайшего цикла или switch — break;
2729   Ветка SpvOpTypePipeStorage
2729     Записывает в *hasResult значение true
2729     Записывает в *hasResultType значение false
2729     Выходит из ближайшего цикла или switch — break;
2730   Ветка SpvOpConstantPipeStorage
2730     Записывает в *hasResult значение true
2730     Записывает в *hasResultType значение true
2730     Выходит из ближайшего цикла или switch — break;
2731   Ветка SpvOpCreatePipeFromPipeStorage
2731     Записывает в *hasResult значение true
2731     Записывает в *hasResultType значение true
2731     Выходит из ближайшего цикла или switch — break;
2732   Ветка SpvOpGetKernelLocalSizeForSubgroupCount
2732     Записывает в *hasResult значение true
2732     Записывает в *hasResultType значение true
2732     Выходит из ближайшего цикла или switch — break;
2733   Ветка SpvOpGetKernelMaxNumSubgroups
2733     Записывает в *hasResult значение true
2733     Записывает в *hasResultType значение true
2733     Выходит из ближайшего цикла или switch — break;
2734   Ветка SpvOpTypeNamedBarrier
2734     Записывает в *hasResult значение true
2734     Записывает в *hasResultType значение false
2734     Выходит из ближайшего цикла или switch — break;
2735   Ветка SpvOpNamedBarrierInitialize
2735     Записывает в *hasResult значение true
2735     Записывает в *hasResultType значение true
2735     Выходит из ближайшего цикла или switch — break;
2736   Ветка SpvOpMemoryNamedBarrier
2736     Записывает в *hasResult значение false
2736     Записывает в *hasResultType значение false
2736     Выходит из ближайшего цикла или switch — break;
2737   Ветка SpvOpModuleProcessed
2737     Записывает в *hasResult значение false
2737     Записывает в *hasResultType значение false
2737     Выходит из ближайшего цикла или switch — break;
2738   Ветка SpvOpExecutionModeId
2738     Записывает в *hasResult значение false
2738     Записывает в *hasResultType значение false
2738     Выходит из ближайшего цикла или switch — break;
2739   Ветка SpvOpDecorateId
2739     Записывает в *hasResult значение false
2739     Записывает в *hasResultType значение false
2739     Выходит из ближайшего цикла или switch — break;
2740   Ветка SpvOpGroupNonUniformElect
2740     Записывает в *hasResult значение true
2740     Записывает в *hasResultType значение true
2740     Выходит из ближайшего цикла или switch — break;
2741   Ветка SpvOpGroupNonUniformAll
2741     Записывает в *hasResult значение true
2741     Записывает в *hasResultType значение true
2741     Выходит из ближайшего цикла или switch — break;
2742   Ветка SpvOpGroupNonUniformAny
2742     Записывает в *hasResult значение true
2742     Записывает в *hasResultType значение true
2742     Выходит из ближайшего цикла или switch — break;
2743   Ветка SpvOpGroupNonUniformAllEqual
2743     Записывает в *hasResult значение true
2743     Записывает в *hasResultType значение true
2743     Выходит из ближайшего цикла или switch — break;
2744   Ветка SpvOpGroupNonUniformBroadcast
2744     Записывает в *hasResult значение true
2744     Записывает в *hasResultType значение true
2744     Выходит из ближайшего цикла или switch — break;
2745   Ветка SpvOpGroupNonUniformBroadcastFirst
2745     Записывает в *hasResult значение true
2745     Записывает в *hasResultType значение true
2745     Выходит из ближайшего цикла или switch — break;
2746   Ветка SpvOpGroupNonUniformBallot
2746     Записывает в *hasResult значение true
2746     Записывает в *hasResultType значение true
2746     Выходит из ближайшего цикла или switch — break;
2747   Ветка SpvOpGroupNonUniformInverseBallot
2747     Записывает в *hasResult значение true
2747     Записывает в *hasResultType значение true
2747     Выходит из ближайшего цикла или switch — break;
2748   Ветка SpvOpGroupNonUniformBallotBitExtract
2748     Записывает в *hasResult значение true
2748     Записывает в *hasResultType значение true
2748     Выходит из ближайшего цикла или switch — break;
2749   Ветка SpvOpGroupNonUniformBallotBitCount
2749     Записывает в *hasResult значение true
2749     Записывает в *hasResultType значение true
2749     Выходит из ближайшего цикла или switch — break;
2750   Ветка SpvOpGroupNonUniformBallotFindLSB
2750     Записывает в *hasResult значение true
2750     Записывает в *hasResultType значение true
2750     Выходит из ближайшего цикла или switch — break;
2751   Ветка SpvOpGroupNonUniformBallotFindMSB
2751     Записывает в *hasResult значение true
2751     Записывает в *hasResultType значение true
2751     Выходит из ближайшего цикла или switch — break;
2752   Ветка SpvOpGroupNonUniformShuffle
2752     Записывает в *hasResult значение true
2752     Записывает в *hasResultType значение true
2752     Выходит из ближайшего цикла или switch — break;
2753   Ветка SpvOpGroupNonUniformShuffleXor
2753     Записывает в *hasResult значение true
2753     Записывает в *hasResultType значение true
2753     Выходит из ближайшего цикла или switch — break;
2754   Ветка SpvOpGroupNonUniformShuffleUp
2754     Записывает в *hasResult значение true
2754     Записывает в *hasResultType значение true
2754     Выходит из ближайшего цикла или switch — break;
2755   Ветка SpvOpGroupNonUniformShuffleDown
2755     Записывает в *hasResult значение true
2755     Записывает в *hasResultType значение true
2755     Выходит из ближайшего цикла или switch — break;
2756   Ветка SpvOpGroupNonUniformIAdd
2756     Записывает в *hasResult значение true
2756     Записывает в *hasResultType значение true
2756     Выходит из ближайшего цикла или switch — break;
2757   Ветка SpvOpGroupNonUniformFAdd
2757     Записывает в *hasResult значение true
2757     Записывает в *hasResultType значение true
2757     Выходит из ближайшего цикла или switch — break;
2758   Ветка SpvOpGroupNonUniformIMul
2758     Записывает в *hasResult значение true
2758     Записывает в *hasResultType значение true
2758     Выходит из ближайшего цикла или switch — break;
2759   Ветка SpvOpGroupNonUniformFMul
2759     Записывает в *hasResult значение true
2759     Записывает в *hasResultType значение true
2759     Выходит из ближайшего цикла или switch — break;
2760   Ветка SpvOpGroupNonUniformSMin
2760     Записывает в *hasResult значение true
2760     Записывает в *hasResultType значение true
2760     Выходит из ближайшего цикла или switch — break;
2761   Ветка SpvOpGroupNonUniformUMin
2761     Записывает в *hasResult значение true
2761     Записывает в *hasResultType значение true
2761     Выходит из ближайшего цикла или switch — break;
2762   Ветка SpvOpGroupNonUniformFMin
2762     Записывает в *hasResult значение true
2762     Записывает в *hasResultType значение true
2762     Выходит из ближайшего цикла или switch — break;
2763   Ветка SpvOpGroupNonUniformSMax
2763     Записывает в *hasResult значение true
2763     Записывает в *hasResultType значение true
2763     Выходит из ближайшего цикла или switch — break;
2764   Ветка SpvOpGroupNonUniformUMax
2764     Записывает в *hasResult значение true
2764     Записывает в *hasResultType значение true
2764     Выходит из ближайшего цикла или switch — break;
2765   Ветка SpvOpGroupNonUniformFMax
2765     Записывает в *hasResult значение true
2765     Записывает в *hasResultType значение true
2765     Выходит из ближайшего цикла или switch — break;
2766   Ветка SpvOpGroupNonUniformBitwiseAnd
2766     Записывает в *hasResult значение true
2766     Записывает в *hasResultType значение true
2766     Выходит из ближайшего цикла или switch — break;
2767   Ветка SpvOpGroupNonUniformBitwiseOr
2767     Записывает в *hasResult значение true
2767     Записывает в *hasResultType значение true
2767     Выходит из ближайшего цикла или switch — break;
2768   Ветка SpvOpGroupNonUniformBitwiseXor
2768     Записывает в *hasResult значение true
2768     Записывает в *hasResultType значение true
2768     Выходит из ближайшего цикла или switch — break;
2769   Ветка SpvOpGroupNonUniformLogicalAnd
2769     Записывает в *hasResult значение true
2769     Записывает в *hasResultType значение true
2769     Выходит из ближайшего цикла или switch — break;
2770   Ветка SpvOpGroupNonUniformLogicalOr
2770     Записывает в *hasResult значение true
2770     Записывает в *hasResultType значение true
2770     Выходит из ближайшего цикла или switch — break;
2771   Ветка SpvOpGroupNonUniformLogicalXor
2771     Записывает в *hasResult значение true
2771     Записывает в *hasResultType значение true
2771     Выходит из ближайшего цикла или switch — break;
2772   Ветка SpvOpGroupNonUniformQuadBroadcast
2772     Записывает в *hasResult значение true
2772     Записывает в *hasResultType значение true
2772     Выходит из ближайшего цикла или switch — break;
2773   Ветка SpvOpGroupNonUniformQuadSwap
2773     Записывает в *hasResult значение true
2773     Записывает в *hasResultType значение true
2773     Выходит из ближайшего цикла или switch — break;
2774   Ветка SpvOpCopyLogical
2774     Записывает в *hasResult значение true
2774     Записывает в *hasResultType значение true
2774     Выходит из ближайшего цикла или switch — break;
2775   Ветка SpvOpPtrEqual
2775     Записывает в *hasResult значение true
2775     Записывает в *hasResultType значение true
2775     Выходит из ближайшего цикла или switch — break;
2776   Ветка SpvOpPtrNotEqual
2776     Записывает в *hasResult значение true
2776     Записывает в *hasResultType значение true
2776     Выходит из ближайшего цикла или switch — break;
2777   Ветка SpvOpPtrDiff
2777     Записывает в *hasResult значение true
2777     Записывает в *hasResultType значение true
2777     Выходит из ближайшего цикла или switch — break;
2778   Ветка SpvOpColorAttachmentReadEXT
2778     Записывает в *hasResult значение true
2778     Записывает в *hasResultType значение true
2778     Выходит из ближайшего цикла или switch — break;
2779   Ветка SpvOpDepthAttachmentReadEXT
2779     Записывает в *hasResult значение true
2779     Записывает в *hasResultType значение true
2779     Выходит из ближайшего цикла или switch — break;
2780   Ветка SpvOpStencilAttachmentReadEXT
2780     Записывает в *hasResult значение true
2780     Записывает в *hasResultType значение true
2780     Выходит из ближайшего цикла или switch — break;
2781   Ветка SpvOpTypeTensorARM
2781     Записывает в *hasResult значение true
2781     Записывает в *hasResultType значение false
2781     Выходит из ближайшего цикла или switch — break;
2782   Ветка SpvOpTensorReadARM
2782     Записывает в *hasResult значение true
2782     Записывает в *hasResultType значение true
2782     Выходит из ближайшего цикла или switch — break;
2783   Ветка SpvOpTensorWriteARM
2783     Записывает в *hasResult значение false
2783     Записывает в *hasResultType значение false
2783     Выходит из ближайшего цикла или switch — break;
2784   Ветка SpvOpTensorQuerySizeARM
2784     Записывает в *hasResult значение true
2784     Записывает в *hasResultType значение true
2784     Выходит из ближайшего цикла или switch — break;
2785   Ветка SpvOpGraphConstantARM
2785     Записывает в *hasResult значение true
2785     Записывает в *hasResultType значение true
2785     Выходит из ближайшего цикла или switch — break;
2786   Ветка SpvOpGraphEntryPointARM
2786     Записывает в *hasResult значение false
2786     Записывает в *hasResultType значение false
2786     Выходит из ближайшего цикла или switch — break;
2787   Ветка SpvOpGraphARM
2787     Записывает в *hasResult значение true
2787     Записывает в *hasResultType значение true
2787     Выходит из ближайшего цикла или switch — break;
2788   Ветка SpvOpGraphInputARM
2788     Записывает в *hasResult значение true
2788     Записывает в *hasResultType значение true
2788     Выходит из ближайшего цикла или switch — break;
2789   Ветка SpvOpGraphSetOutputARM
2789     Записывает в *hasResult значение false
2789     Записывает в *hasResultType значение false
2789     Выходит из ближайшего цикла или switch — break;
2790   Ветка SpvOpGraphEndARM
2790     Записывает в *hasResult значение false
2790     Записывает в *hasResultType значение false
2790     Выходит из ближайшего цикла или switch — break;
2791   Ветка SpvOpTypeGraphARM
2791     Записывает в *hasResult значение true
2791     Записывает в *hasResultType значение false
2791     Выходит из ближайшего цикла или switch — break;
2792   Ветка SpvOpTerminateInvocation
2792     Записывает в *hasResult значение false
2792     Записывает в *hasResultType значение false
2792     Выходит из ближайшего цикла или switch — break;
2793   Ветка SpvOpTypeUntypedPointerKHR
2793     Записывает в *hasResult значение true
2793     Записывает в *hasResultType значение false
2793     Выходит из ближайшего цикла или switch — break;
2794   Ветка SpvOpUntypedVariableKHR
2794     Записывает в *hasResult значение true
2794     Записывает в *hasResultType значение true
2794     Выходит из ближайшего цикла или switch — break;
2795   Ветка SpvOpUntypedAccessChainKHR
2795     Записывает в *hasResult значение true
2795     Записывает в *hasResultType значение true
2795     Выходит из ближайшего цикла или switch — break;
2796   Ветка SpvOpUntypedInBoundsAccessChainKHR
2796     Записывает в *hasResult значение true
2796     Записывает в *hasResultType значение true
2796     Выходит из ближайшего цикла или switch — break;
2797   Ветка SpvOpSubgroupBallotKHR
2797     Записывает в *hasResult значение true
2797     Записывает в *hasResultType значение true
2797     Выходит из ближайшего цикла или switch — break;
2798   Ветка SpvOpSubgroupFirstInvocationKHR
2798     Записывает в *hasResult значение true
2798     Записывает в *hasResultType значение true
2798     Выходит из ближайшего цикла или switch — break;
2799   Ветка SpvOpUntypedPtrAccessChainKHR
2799     Записывает в *hasResult значение true
2799     Записывает в *hasResultType значение true
2799     Выходит из ближайшего цикла или switch — break;
2800   Ветка SpvOpUntypedInBoundsPtrAccessChainKHR
2800     Записывает в *hasResult значение true
2800     Записывает в *hasResultType значение true
2800     Выходит из ближайшего цикла или switch — break;
2801   Ветка SpvOpUntypedArrayLengthKHR
2801     Записывает в *hasResult значение true
2801     Записывает в *hasResultType значение true
2801     Выходит из ближайшего цикла или switch — break;
2802   Ветка SpvOpUntypedPrefetchKHR
2802     Записывает в *hasResult значение false
2802     Записывает в *hasResultType значение false
2802     Выходит из ближайшего цикла или switch — break;
2803   Ветка SpvOpSubgroupAllKHR
2803     Записывает в *hasResult значение true
2803     Записывает в *hasResultType значение true
2803     Выходит из ближайшего цикла или switch — break;
2804   Ветка SpvOpSubgroupAnyKHR
2804     Записывает в *hasResult значение true
2804     Записывает в *hasResultType значение true
2804     Выходит из ближайшего цикла или switch — break;
2805   Ветка SpvOpSubgroupAllEqualKHR
2805     Записывает в *hasResult значение true
2805     Записывает в *hasResultType значение true
2805     Выходит из ближайшего цикла или switch — break;
2806   Ветка SpvOpGroupNonUniformRotateKHR
2806     Записывает в *hasResult значение true
2806     Записывает в *hasResultType значение true
2806     Выходит из ближайшего цикла или switch — break;
2807   Ветка SpvOpSubgroupReadInvocationKHR
2807     Записывает в *hasResult значение true
2807     Записывает в *hasResultType значение true
2807     Выходит из ближайшего цикла или switch — break;
2808   Ветка SpvOpExtInstWithForwardRefsKHR
2808     Записывает в *hasResult значение true
2808     Записывает в *hasResultType значение true
2808     Выходит из ближайшего цикла или switch — break;
2809   Ветка SpvOpTraceRayKHR
2809     Записывает в *hasResult значение false
2809     Записывает в *hasResultType значение false
2809     Выходит из ближайшего цикла или switch — break;
2810   Ветка SpvOpExecuteCallableKHR
2810     Записывает в *hasResult значение false
2810     Записывает в *hasResultType значение false
2810     Выходит из ближайшего цикла или switch — break;
2811   Ветка SpvOpConvertUToAccelerationStructureKHR
2811     Записывает в *hasResult значение true
2811     Записывает в *hasResultType значение true
2811     Выходит из ближайшего цикла или switch — break;
2812   Ветка SpvOpIgnoreIntersectionKHR
2812     Записывает в *hasResult значение false
2812     Записывает в *hasResultType значение false
2812     Выходит из ближайшего цикла или switch — break;
2813   Ветка SpvOpTerminateRayKHR
2813     Записывает в *hasResult значение false
2813     Записывает в *hasResultType значение false
2813     Выходит из ближайшего цикла или switch — break;
2814   Ветка SpvOpSDot
2814     Записывает в *hasResult значение true
2814     Записывает в *hasResultType значение true
2814     Выходит из ближайшего цикла или switch — break;
2815   Ветка SpvOpUDot
2815     Записывает в *hasResult значение true
2815     Записывает в *hasResultType значение true
2815     Выходит из ближайшего цикла или switch — break;
2816   Ветка SpvOpSUDot
2816     Записывает в *hasResult значение true
2816     Записывает в *hasResultType значение true
2816     Выходит из ближайшего цикла или switch — break;
2817   Ветка SpvOpSDotAccSat
2817     Записывает в *hasResult значение true
2817     Записывает в *hasResultType значение true
2817     Выходит из ближайшего цикла или switch — break;
2818   Ветка SpvOpUDotAccSat
2818     Записывает в *hasResult значение true
2818     Записывает в *hasResultType значение true
2818     Выходит из ближайшего цикла или switch — break;
2819   Ветка SpvOpSUDotAccSat
2819     Записывает в *hasResult значение true
2819     Записывает в *hasResultType значение true
2819     Выходит из ближайшего цикла или switch — break;
2820   Ветка SpvOpTypeCooperativeMatrixKHR
2820     Записывает в *hasResult значение true
2820     Записывает в *hasResultType значение false
2820     Выходит из ближайшего цикла или switch — break;
2821   Ветка SpvOpCooperativeMatrixLoadKHR
2821     Записывает в *hasResult значение true
2821     Записывает в *hasResultType значение true
2821     Выходит из ближайшего цикла или switch — break;
2822   Ветка SpvOpCooperativeMatrixStoreKHR
2822     Записывает в *hasResult значение false
2822     Записывает в *hasResultType значение false
2822     Выходит из ближайшего цикла или switch — break;
2823   Ветка SpvOpCooperativeMatrixMulAddKHR
2823     Записывает в *hasResult значение true
2823     Записывает в *hasResultType значение true
2823     Выходит из ближайшего цикла или switch — break;
2824   Ветка SpvOpCooperativeMatrixLengthKHR
2824     Записывает в *hasResult значение true
2824     Записывает в *hasResultType значение true
2824     Выходит из ближайшего цикла или switch — break;
2825   Ветка SpvOpConstantCompositeReplicateEXT
2825     Записывает в *hasResult значение true
2825     Записывает в *hasResultType значение true
2825     Выходит из ближайшего цикла или switch — break;
2826   Ветка SpvOpSpecConstantCompositeReplicateEXT
2826     Записывает в *hasResult значение true
2826     Записывает в *hasResultType значение true
2826     Выходит из ближайшего цикла или switch — break;
2827   Ветка SpvOpCompositeConstructReplicateEXT
2827     Записывает в *hasResult значение true
2827     Записывает в *hasResultType значение true
2827     Выходит из ближайшего цикла или switch — break;
2828   Ветка SpvOpTypeRayQueryKHR
2828     Записывает в *hasResult значение true
2828     Записывает в *hasResultType значение false
2828     Выходит из ближайшего цикла или switch — break;
2829   Ветка SpvOpRayQueryInitializeKHR
2829     Записывает в *hasResult значение false
2829     Записывает в *hasResultType значение false
2829     Выходит из ближайшего цикла или switch — break;
2830   Ветка SpvOpRayQueryTerminateKHR
2830     Записывает в *hasResult значение false
2830     Записывает в *hasResultType значение false
2830     Выходит из ближайшего цикла или switch — break;
2831   Ветка SpvOpRayQueryGenerateIntersectionKHR
2831     Записывает в *hasResult значение false
2831     Записывает в *hasResultType значение false
2831     Выходит из ближайшего цикла или switch — break;
2832   Ветка SpvOpRayQueryConfirmIntersectionKHR
2832     Записывает в *hasResult значение false
2832     Записывает в *hasResultType значение false
2832     Выходит из ближайшего цикла или switch — break;
2833   Ветка SpvOpRayQueryProceedKHR
2833     Записывает в *hasResult значение true
2833     Записывает в *hasResultType значение true
2833     Выходит из ближайшего цикла или switch — break;
2834   Ветка SpvOpRayQueryGetIntersectionTypeKHR
2834     Записывает в *hasResult значение true
2834     Записывает в *hasResultType значение true
2834     Выходит из ближайшего цикла или switch — break;
2835   Ветка SpvOpImageSampleWeightedQCOM
2835     Записывает в *hasResult значение true
2835     Записывает в *hasResultType значение true
2835     Выходит из ближайшего цикла или switch — break;
2836   Ветка SpvOpImageBoxFilterQCOM
2836     Записывает в *hasResult значение true
2836     Записывает в *hasResultType значение true
2836     Выходит из ближайшего цикла или switch — break;
2837   Ветка SpvOpImageBlockMatchSSDQCOM
2837     Записывает в *hasResult значение true
2837     Записывает в *hasResultType значение true
2837     Выходит из ближайшего цикла или switch — break;
2838   Ветка SpvOpImageBlockMatchSADQCOM
2838     Записывает в *hasResult значение true
2838     Записывает в *hasResultType значение true
2838     Выходит из ближайшего цикла или switch — break;
2839   Ветка SpvOpImageBlockMatchWindowSSDQCOM
2839     Записывает в *hasResult значение true
2839     Записывает в *hasResultType значение true
2839     Выходит из ближайшего цикла или switch — break;
2840   Ветка SpvOpImageBlockMatchWindowSADQCOM
2840     Записывает в *hasResult значение true
2840     Записывает в *hasResultType значение true
2840     Выходит из ближайшего цикла или switch — break;
2841   Ветка SpvOpImageBlockMatchGatherSSDQCOM
2841     Записывает в *hasResult значение true
2841     Записывает в *hasResultType значение true
2841     Выходит из ближайшего цикла или switch — break;
2842   Ветка SpvOpImageBlockMatchGatherSADQCOM
2842     Записывает в *hasResult значение true
2842     Записывает в *hasResultType значение true
2842     Выходит из ближайшего цикла или switch — break;
2843   Ветка SpvOpGroupIAddNonUniformAMD
2843     Записывает в *hasResult значение true
2843     Записывает в *hasResultType значение true
2843     Выходит из ближайшего цикла или switch — break;
2844   Ветка SpvOpGroupFAddNonUniformAMD
2844     Записывает в *hasResult значение true
2844     Записывает в *hasResultType значение true
2844     Выходит из ближайшего цикла или switch — break;
2845   Ветка SpvOpGroupFMinNonUniformAMD
2845     Записывает в *hasResult значение true
2845     Записывает в *hasResultType значение true
2845     Выходит из ближайшего цикла или switch — break;
2846   Ветка SpvOpGroupUMinNonUniformAMD
2846     Записывает в *hasResult значение true
2846     Записывает в *hasResultType значение true
2846     Выходит из ближайшего цикла или switch — break;
2847   Ветка SpvOpGroupSMinNonUniformAMD
2847     Записывает в *hasResult значение true
2847     Записывает в *hasResultType значение true
2847     Выходит из ближайшего цикла или switch — break;
2848   Ветка SpvOpGroupFMaxNonUniformAMD
2848     Записывает в *hasResult значение true
2848     Записывает в *hasResultType значение true
2848     Выходит из ближайшего цикла или switch — break;
2849   Ветка SpvOpGroupUMaxNonUniformAMD
2849     Записывает в *hasResult значение true
2849     Записывает в *hasResultType значение true
2849     Выходит из ближайшего цикла или switch — break;
2850   Ветка SpvOpGroupSMaxNonUniformAMD
2850     Записывает в *hasResult значение true
2850     Записывает в *hasResultType значение true
2850     Выходит из ближайшего цикла или switch — break;
2851   Ветка SpvOpFragmentMaskFetchAMD
2851     Записывает в *hasResult значение true
2851     Записывает в *hasResultType значение true
2851     Выходит из ближайшего цикла или switch — break;
2852   Ветка SpvOpFragmentFetchAMD
2852     Записывает в *hasResult значение true
2852     Записывает в *hasResultType значение true
2852     Выходит из ближайшего цикла или switch — break;
2853   Ветка SpvOpReadClockKHR
2853     Записывает в *hasResult значение true
2853     Записывает в *hasResultType значение true
2853     Выходит из ближайшего цикла или switch — break;
2854   Ветка SpvOpAllocateNodePayloadsAMDX
2854     Записывает в *hasResult значение true
2854     Записывает в *hasResultType значение true
2854     Выходит из ближайшего цикла или switch — break;
2855   Ветка SpvOpEnqueueNodePayloadsAMDX
2855     Записывает в *hasResult значение false
2855     Записывает в *hasResultType значение false
2855     Выходит из ближайшего цикла или switch — break;
2856   Ветка SpvOpTypeNodePayloadArrayAMDX
2856     Записывает в *hasResult значение true
2856     Записывает в *hasResultType значение false
2856     Выходит из ближайшего цикла или switch — break;
2857   Ветка SpvOpFinishWritingNodePayloadAMDX
2857     Записывает в *hasResult значение true
2857     Записывает в *hasResultType значение true
2857     Выходит из ближайшего цикла или switch — break;
2858   Ветка SpvOpNodePayloadArrayLengthAMDX
2858     Записывает в *hasResult значение true
2858     Записывает в *hasResultType значение true
2858     Выходит из ближайшего цикла или switch — break;
2859   Ветка SpvOpIsNodePayloadValidAMDX
2859     Записывает в *hasResult значение true
2859     Записывает в *hasResultType значение true
2859     Выходит из ближайшего цикла или switch — break;
2860   Ветка SpvOpConstantStringAMDX
2860     Записывает в *hasResult значение true
2860     Записывает в *hasResultType значение false
2860     Выходит из ближайшего цикла или switch — break;
2861   Ветка SpvOpSpecConstantStringAMDX
2861     Записывает в *hasResult значение true
2861     Записывает в *hasResultType значение false
2861     Выходит из ближайшего цикла или switch — break;
2862   Ветка SpvOpGroupNonUniformQuadAllKHR
2862     Записывает в *hasResult значение true
2862     Записывает в *hasResultType значение true
2862     Выходит из ближайшего цикла или switch — break;
2863   Ветка SpvOpGroupNonUniformQuadAnyKHR
2863     Записывает в *hasResult значение true
2863     Записывает в *hasResultType значение true
2863     Выходит из ближайшего цикла или switch — break;
2864   Ветка SpvOpHitObjectRecordHitMotionNV
2864     Записывает в *hasResult значение false
2864     Записывает в *hasResultType значение false
2864     Выходит из ближайшего цикла или switch — break;
2865   Ветка SpvOpHitObjectRecordHitWithIndexMotionNV
2865     Записывает в *hasResult значение false
2865     Записывает в *hasResultType значение false
2865     Выходит из ближайшего цикла или switch — break;
2866   Ветка SpvOpHitObjectRecordMissMotionNV
2866     Записывает в *hasResult значение false
2866     Записывает в *hasResultType значение false
2866     Выходит из ближайшего цикла или switch — break;
2867   Ветка SpvOpHitObjectGetWorldToObjectNV
2867     Записывает в *hasResult значение true
2867     Записывает в *hasResultType значение true
2867     Выходит из ближайшего цикла или switch — break;
2868   Ветка SpvOpHitObjectGetObjectToWorldNV
2868     Записывает в *hasResult значение true
2868     Записывает в *hasResultType значение true
2868     Выходит из ближайшего цикла или switch — break;
2869   Ветка SpvOpHitObjectGetObjectRayDirectionNV
2869     Записывает в *hasResult значение true
2869     Записывает в *hasResultType значение true
2869     Выходит из ближайшего цикла или switch — break;
2870   Ветка SpvOpHitObjectGetObjectRayOriginNV
2870     Записывает в *hasResult значение true
2870     Записывает в *hasResultType значение true
2870     Выходит из ближайшего цикла или switch — break;
2871   Ветка SpvOpHitObjectTraceRayMotionNV
2871     Записывает в *hasResult значение false
2871     Записывает в *hasResultType значение false
2871     Выходит из ближайшего цикла или switch — break;
2872   Ветка SpvOpHitObjectGetShaderRecordBufferHandleNV
2872     Записывает в *hasResult значение true
2872     Записывает в *hasResultType значение true
2872     Выходит из ближайшего цикла или switch — break;
2873   Ветка SpvOpHitObjectGetShaderBindingTableRecordIndexNV
2873     Записывает в *hasResult значение true
2873     Записывает в *hasResultType значение true
2873     Выходит из ближайшего цикла или switch — break;
2874   Ветка SpvOpHitObjectRecordEmptyNV
2874     Записывает в *hasResult значение false
2874     Записывает в *hasResultType значение false
2874     Выходит из ближайшего цикла или switch — break;
2875   Ветка SpvOpHitObjectTraceRayNV
2875     Записывает в *hasResult значение false
2875     Записывает в *hasResultType значение false
2875     Выходит из ближайшего цикла или switch — break;
2876   Ветка SpvOpHitObjectRecordHitNV
2876     Записывает в *hasResult значение false
2876     Записывает в *hasResultType значение false
2876     Выходит из ближайшего цикла или switch — break;
2877   Ветка SpvOpHitObjectRecordHitWithIndexNV
2877     Записывает в *hasResult значение false
2877     Записывает в *hasResultType значение false
2877     Выходит из ближайшего цикла или switch — break;
2878   Ветка SpvOpHitObjectRecordMissNV
2878     Записывает в *hasResult значение false
2878     Записывает в *hasResultType значение false
2878     Выходит из ближайшего цикла или switch — break;
2879   Ветка SpvOpHitObjectExecuteShaderNV
2879     Записывает в *hasResult значение false
2879     Записывает в *hasResultType значение false
2879     Выходит из ближайшего цикла или switch — break;
2880   Ветка SpvOpHitObjectGetCurrentTimeNV
2880     Записывает в *hasResult значение true
2880     Записывает в *hasResultType значение true
2880     Выходит из ближайшего цикла или switch — break;
2881   Ветка SpvOpHitObjectGetAttributesNV
2881     Записывает в *hasResult значение false
2881     Записывает в *hasResultType значение false
2881     Выходит из ближайшего цикла или switch — break;
2882   Ветка SpvOpHitObjectGetHitKindNV
2882     Записывает в *hasResult значение true
2882     Записывает в *hasResultType значение true
2882     Выходит из ближайшего цикла или switch — break;
2883   Ветка SpvOpHitObjectGetPrimitiveIndexNV
2883     Записывает в *hasResult значение true
2883     Записывает в *hasResultType значение true
2883     Выходит из ближайшего цикла или switch — break;
2884   Ветка SpvOpHitObjectGetGeometryIndexNV
2884     Записывает в *hasResult значение true
2884     Записывает в *hasResultType значение true
2884     Выходит из ближайшего цикла или switch — break;
2885   Ветка SpvOpHitObjectGetInstanceIdNV
2885     Записывает в *hasResult значение true
2885     Записывает в *hasResultType значение true
2885     Выходит из ближайшего цикла или switch — break;
2886   Ветка SpvOpHitObjectGetInstanceCustomIndexNV
2886     Записывает в *hasResult значение true
2886     Записывает в *hasResultType значение true
2886     Выходит из ближайшего цикла или switch — break;
2887   Ветка SpvOpHitObjectGetWorldRayDirectionNV
2887     Записывает в *hasResult значение true
2887     Записывает в *hasResultType значение true
2887     Выходит из ближайшего цикла или switch — break;
2888   Ветка SpvOpHitObjectGetWorldRayOriginNV
2888     Записывает в *hasResult значение true
2888     Записывает в *hasResultType значение true
2888     Выходит из ближайшего цикла или switch — break;
2889   Ветка SpvOpHitObjectGetRayTMaxNV
2889     Записывает в *hasResult значение true
2889     Записывает в *hasResultType значение true
2889     Выходит из ближайшего цикла или switch — break;
2890   Ветка SpvOpHitObjectGetRayTMinNV
2890     Записывает в *hasResult значение true
2890     Записывает в *hasResultType значение true
2890     Выходит из ближайшего цикла или switch — break;
2891   Ветка SpvOpHitObjectIsEmptyNV
2891     Записывает в *hasResult значение true
2891     Записывает в *hasResultType значение true
2891     Выходит из ближайшего цикла или switch — break;
2892   Ветка SpvOpHitObjectIsHitNV
2892     Записывает в *hasResult значение true
2892     Записывает в *hasResultType значение true
2892     Выходит из ближайшего цикла или switch — break;
2893   Ветка SpvOpHitObjectIsMissNV
2893     Записывает в *hasResult значение true
2893     Записывает в *hasResultType значение true
2893     Выходит из ближайшего цикла или switch — break;
2894   Ветка SpvOpReorderThreadWithHitObjectNV
2894     Записывает в *hasResult значение false
2894     Записывает в *hasResultType значение false
2894     Выходит из ближайшего цикла или switch — break;
2895   Ветка SpvOpReorderThreadWithHintNV
2895     Записывает в *hasResult значение false
2895     Записывает в *hasResultType значение false
2895     Выходит из ближайшего цикла или switch — break;
2896   Ветка SpvOpTypeHitObjectNV
2896     Записывает в *hasResult значение true
2896     Записывает в *hasResultType значение false
2896     Выходит из ближайшего цикла или switch — break;
2897   Ветка SpvOpImageSampleFootprintNV
2897     Записывает в *hasResult значение true
2897     Записывает в *hasResultType значение true
2897     Выходит из ближайшего цикла или switch — break;
2898   Ветка SpvOpTypeCooperativeVectorNV
2898     Записывает в *hasResult значение true
2898     Записывает в *hasResultType значение false
2898     Выходит из ближайшего цикла или switch — break;
2899   Ветка SpvOpCooperativeVectorMatrixMulNV
2899     Записывает в *hasResult значение true
2899     Записывает в *hasResultType значение true
2899     Выходит из ближайшего цикла или switch — break;
2900   Ветка SpvOpCooperativeVectorOuterProductAccumulateNV
2900     Записывает в *hasResult значение false
2900     Записывает в *hasResultType значение false
2900     Выходит из ближайшего цикла или switch — break;
2901   Ветка SpvOpCooperativeVectorReduceSumAccumulateNV
2901     Записывает в *hasResult значение false
2901     Записывает в *hasResultType значение false
2901     Выходит из ближайшего цикла или switch — break;
2902   Ветка SpvOpCooperativeVectorMatrixMulAddNV
2902     Записывает в *hasResult значение true
2902     Записывает в *hasResultType значение true
2902     Выходит из ближайшего цикла или switch — break;
2903   Ветка SpvOpCooperativeMatrixConvertNV
2903     Записывает в *hasResult значение true
2903     Записывает в *hasResultType значение true
2903     Выходит из ближайшего цикла или switch — break;
2904   Ветка SpvOpEmitMeshTasksEXT
2904     Записывает в *hasResult значение false
2904     Записывает в *hasResultType значение false
2904     Выходит из ближайшего цикла или switch — break;
2905   Ветка SpvOpSetMeshOutputsEXT
2905     Записывает в *hasResult значение false
2905     Записывает в *hasResultType значение false
2905     Выходит из ближайшего цикла или switch — break;
2906   Ветка SpvOpGroupNonUniformPartitionNV
2906     Записывает в *hasResult значение true
2906     Записывает в *hasResultType значение true
2906     Выходит из ближайшего цикла или switch — break;
2907   Ветка SpvOpWritePackedPrimitiveIndices4x8NV
2907     Записывает в *hasResult значение false
2907     Записывает в *hasResultType значение false
2907     Выходит из ближайшего цикла или switch — break;
2908   Ветка SpvOpFetchMicroTriangleVertexPositionNV
2908     Записывает в *hasResult значение true
2908     Записывает в *hasResultType значение true
2908     Выходит из ближайшего цикла или switch — break;
2909   Ветка SpvOpFetchMicroTriangleVertexBarycentricNV
2909     Записывает в *hasResult значение true
2909     Записывает в *hasResultType значение true
2909     Выходит из ближайшего цикла или switch — break;
2910   Ветка SpvOpCooperativeVectorLoadNV
2910     Записывает в *hasResult значение true
2910     Записывает в *hasResultType значение true
2910     Выходит из ближайшего цикла или switch — break;
2911   Ветка SpvOpCooperativeVectorStoreNV
2911     Записывает в *hasResult значение false
2911     Записывает в *hasResultType значение false
2911     Выходит из ближайшего цикла или switch — break;
2912   Ветка SpvOpReportIntersectionKHR
2912     Записывает в *hasResult значение true
2912     Записывает в *hasResultType значение true
2912     Выходит из ближайшего цикла или switch — break;
2913   Ветка SpvOpIgnoreIntersectionNV
2913     Записывает в *hasResult значение false
2913     Записывает в *hasResultType значение false
2913     Выходит из ближайшего цикла или switch — break;
2914   Ветка SpvOpTerminateRayNV
2914     Записывает в *hasResult значение false
2914     Записывает в *hasResultType значение false
2914     Выходит из ближайшего цикла или switch — break;
2915   Ветка SpvOpTraceNV
2915     Записывает в *hasResult значение false
2915     Записывает в *hasResultType значение false
2915     Выходит из ближайшего цикла или switch — break;
2916   Ветка SpvOpTraceMotionNV
2916     Записывает в *hasResult значение false
2916     Записывает в *hasResultType значение false
2916     Выходит из ближайшего цикла или switch — break;
2917   Ветка SpvOpTraceRayMotionNV
2917     Записывает в *hasResult значение false
2917     Записывает в *hasResultType значение false
2917     Выходит из ближайшего цикла или switch — break;
2918   Ветка SpvOpRayQueryGetIntersectionTriangleVertexPositionsKHR
2918     Записывает в *hasResult значение true
2918     Записывает в *hasResultType значение true
2918     Выходит из ближайшего цикла или switch — break;
2919   Ветка SpvOpTypeAccelerationStructureKHR
2919     Записывает в *hasResult значение true
2919     Записывает в *hasResultType значение false
2919     Выходит из ближайшего цикла или switch — break;
2920   Ветка SpvOpExecuteCallableNV
2920     Записывает в *hasResult значение false
2920     Записывает в *hasResultType значение false
2920     Выходит из ближайшего цикла или switch — break;
2921   Ветка SpvOpRayQueryGetClusterIdNV
2921     Записывает в *hasResult значение true
2921     Записывает в *hasResultType значение true
2921     Выходит из ближайшего цикла или switch — break;
2922   Ветка SpvOpHitObjectGetClusterIdNV
2922     Записывает в *hasResult значение true
2922     Записывает в *hasResultType значение true
2922     Выходит из ближайшего цикла или switch — break;
2923   Ветка SpvOpTypeCooperativeMatrixNV
2923     Записывает в *hasResult значение true
2923     Записывает в *hasResultType значение false
2923     Выходит из ближайшего цикла или switch — break;
2924   Ветка SpvOpCooperativeMatrixLoadNV
2924     Записывает в *hasResult значение true
2924     Записывает в *hasResultType значение true
2924     Выходит из ближайшего цикла или switch — break;
2925   Ветка SpvOpCooperativeMatrixStoreNV
2925     Записывает в *hasResult значение false
2925     Записывает в *hasResultType значение false
2925     Выходит из ближайшего цикла или switch — break;
2926   Ветка SpvOpCooperativeMatrixMulAddNV
2926     Записывает в *hasResult значение true
2926     Записывает в *hasResultType значение true
2926     Выходит из ближайшего цикла или switch — break;
2927   Ветка SpvOpCooperativeMatrixLengthNV
2927     Записывает в *hasResult значение true
2927     Записывает в *hasResultType значение true
2927     Выходит из ближайшего цикла или switch — break;
2928   Ветка SpvOpBeginInvocationInterlockEXT
2928     Записывает в *hasResult значение false
2928     Записывает в *hasResultType значение false
2928     Выходит из ближайшего цикла или switch — break;
2929   Ветка SpvOpEndInvocationInterlockEXT
2929     Записывает в *hasResult значение false
2929     Записывает в *hasResultType значение false
2929     Выходит из ближайшего цикла или switch — break;
2930   Ветка SpvOpCooperativeMatrixReduceNV
2930     Записывает в *hasResult значение true
2930     Записывает в *hasResultType значение true
2930     Выходит из ближайшего цикла или switch — break;
2931   Ветка SpvOpCooperativeMatrixLoadTensorNV
2931     Записывает в *hasResult значение true
2931     Записывает в *hasResultType значение true
2931     Выходит из ближайшего цикла или switch — break;
2932   Ветка SpvOpCooperativeMatrixStoreTensorNV
2932     Записывает в *hasResult значение false
2932     Записывает в *hasResultType значение false
2932     Выходит из ближайшего цикла или switch — break;
2933   Ветка SpvOpCooperativeMatrixPerElementOpNV
2933     Записывает в *hasResult значение true
2933     Записывает в *hasResultType значение true
2933     Выходит из ближайшего цикла или switch — break;
2934   Ветка SpvOpTypeTensorLayoutNV
2934     Записывает в *hasResult значение true
2934     Записывает в *hasResultType значение false
2934     Выходит из ближайшего цикла или switch — break;
2935   Ветка SpvOpTypeTensorViewNV
2935     Записывает в *hasResult значение true
2935     Записывает в *hasResultType значение false
2935     Выходит из ближайшего цикла или switch — break;
2936   Ветка SpvOpCreateTensorLayoutNV
2936     Записывает в *hasResult значение true
2936     Записывает в *hasResultType значение true
2936     Выходит из ближайшего цикла или switch — break;
2937   Ветка SpvOpTensorLayoutSetDimensionNV
2937     Записывает в *hasResult значение true
2937     Записывает в *hasResultType значение true
2937     Выходит из ближайшего цикла или switch — break;
2938   Ветка SpvOpTensorLayoutSetStrideNV
2938     Записывает в *hasResult значение true
2938     Записывает в *hasResultType значение true
2938     Выходит из ближайшего цикла или switch — break;
2939   Ветка SpvOpTensorLayoutSliceNV
2939     Записывает в *hasResult значение true
2939     Записывает в *hasResultType значение true
2939     Выходит из ближайшего цикла или switch — break;
2940   Ветка SpvOpTensorLayoutSetClampValueNV
2940     Записывает в *hasResult значение true
2940     Записывает в *hasResultType значение true
2940     Выходит из ближайшего цикла или switch — break;
2941   Ветка SpvOpCreateTensorViewNV
2941     Записывает в *hasResult значение true
2941     Записывает в *hasResultType значение true
2941     Выходит из ближайшего цикла или switch — break;
2942   Ветка SpvOpTensorViewSetDimensionNV
2942     Записывает в *hasResult значение true
2942     Записывает в *hasResultType значение true
2942     Выходит из ближайшего цикла или switch — break;
2943   Ветка SpvOpTensorViewSetStrideNV
2943     Записывает в *hasResult значение true
2943     Записывает в *hasResultType значение true
2943     Выходит из ближайшего цикла или switch — break;
2944   Ветка SpvOpDemoteToHelperInvocation
2944     Записывает в *hasResult значение false
2944     Записывает в *hasResultType значение false
2944     Выходит из ближайшего цикла или switch — break;
2945   Ветка SpvOpIsHelperInvocationEXT
2945     Записывает в *hasResult значение true
2945     Записывает в *hasResultType значение true
2945     Выходит из ближайшего цикла или switch — break;
2946   Ветка SpvOpTensorViewSetClipNV
2946     Записывает в *hasResult значение true
2946     Записывает в *hasResultType значение true
2946     Выходит из ближайшего цикла или switch — break;
2947   Ветка SpvOpTensorLayoutSetBlockSizeNV
2947     Записывает в *hasResult значение true
2947     Записывает в *hasResultType значение true
2947     Выходит из ближайшего цикла или switch — break;
2948   Ветка SpvOpCooperativeMatrixTransposeNV
2948     Записывает в *hasResult значение true
2948     Записывает в *hasResultType значение true
2948     Выходит из ближайшего цикла или switch — break;
2949   Ветка SpvOpConvertUToImageNV
2949     Записывает в *hasResult значение true
2949     Записывает в *hasResultType значение true
2949     Выходит из ближайшего цикла или switch — break;
2950   Ветка SpvOpConvertUToSamplerNV
2950     Записывает в *hasResult значение true
2950     Записывает в *hasResultType значение true
2950     Выходит из ближайшего цикла или switch — break;
2951   Ветка SpvOpConvertImageToUNV
2951     Записывает в *hasResult значение true
2951     Записывает в *hasResultType значение true
2951     Выходит из ближайшего цикла или switch — break;
2952   Ветка SpvOpConvertSamplerToUNV
2952     Записывает в *hasResult значение true
2952     Записывает в *hasResultType значение true
2952     Выходит из ближайшего цикла или switch — break;
2953   Ветка SpvOpConvertUToSampledImageNV
2953     Записывает в *hasResult значение true
2953     Записывает в *hasResultType значение true
2953     Выходит из ближайшего цикла или switch — break;
2954   Ветка SpvOpConvertSampledImageToUNV
2954     Записывает в *hasResult значение true
2954     Записывает в *hasResultType значение true
2954     Выходит из ближайшего цикла или switch — break;
2955   Ветка SpvOpSamplerImageAddressingModeNV
2955     Записывает в *hasResult значение false
2955     Записывает в *hasResultType значение false
2955     Выходит из ближайшего цикла или switch — break;
2956   Ветка SpvOpRawAccessChainNV
2956     Записывает в *hasResult значение true
2956     Записывает в *hasResultType значение true
2956     Выходит из ближайшего цикла или switch — break;
2957   Ветка SpvOpRayQueryGetIntersectionSpherePositionNV
2957     Записывает в *hasResult значение true
2957     Записывает в *hasResultType значение true
2957     Выходит из ближайшего цикла или switch — break;
2958   Ветка SpvOpRayQueryGetIntersectionSphereRadiusNV
2958     Записывает в *hasResult значение true
2958     Записывает в *hasResultType значение true
2958     Выходит из ближайшего цикла или switch — break;
2959   Ветка SpvOpRayQueryGetIntersectionLSSPositionsNV
2959     Записывает в *hasResult значение true
2959     Записывает в *hasResultType значение true
2959     Выходит из ближайшего цикла или switch — break;
2960   Ветка SpvOpRayQueryGetIntersectionLSSRadiiNV
2960     Записывает в *hasResult значение true
2960     Записывает в *hasResultType значение true
2960     Выходит из ближайшего цикла или switch — break;
2961   Ветка SpvOpRayQueryGetIntersectionLSSHitValueNV
2961     Записывает в *hasResult значение true
2961     Записывает в *hasResultType значение true
2961     Выходит из ближайшего цикла или switch — break;
2962   Ветка SpvOpHitObjectGetSpherePositionNV
2962     Записывает в *hasResult значение true
2962     Записывает в *hasResultType значение true
2962     Выходит из ближайшего цикла или switch — break;
2963   Ветка SpvOpHitObjectGetSphereRadiusNV
2963     Записывает в *hasResult значение true
2963     Записывает в *hasResultType значение true
2963     Выходит из ближайшего цикла или switch — break;
2964   Ветка SpvOpHitObjectGetLSSPositionsNV
2964     Записывает в *hasResult значение true
2964     Записывает в *hasResultType значение true
2964     Выходит из ближайшего цикла или switch — break;
2965   Ветка SpvOpHitObjectGetLSSRadiiNV
2965     Записывает в *hasResult значение true
2965     Записывает в *hasResultType значение true
2965     Выходит из ближайшего цикла или switch — break;
2966   Ветка SpvOpHitObjectIsSphereHitNV
2966     Записывает в *hasResult значение true
2966     Записывает в *hasResultType значение true
2966     Выходит из ближайшего цикла или switch — break;
2967   Ветка SpvOpHitObjectIsLSSHitNV
2967     Записывает в *hasResult значение true
2967     Записывает в *hasResultType значение true
2967     Выходит из ближайшего цикла или switch — break;
2968   Ветка SpvOpRayQueryIsSphereHitNV
2968     Записывает в *hasResult значение true
2968     Записывает в *hasResultType значение true
2968     Выходит из ближайшего цикла или switch — break;
2969   Ветка SpvOpRayQueryIsLSSHitNV
2969     Записывает в *hasResult значение true
2969     Записывает в *hasResultType значение true
2969     Выходит из ближайшего цикла или switch — break;
2970   Ветка SpvOpSubgroupShuffleINTEL
2970     Записывает в *hasResult значение true
2970     Записывает в *hasResultType значение true
2970     Выходит из ближайшего цикла или switch — break;
2971   Ветка SpvOpSubgroupShuffleDownINTEL
2971     Записывает в *hasResult значение true
2971     Записывает в *hasResultType значение true
2971     Выходит из ближайшего цикла или switch — break;
2972   Ветка SpvOpSubgroupShuffleUpINTEL
2972     Записывает в *hasResult значение true
2972     Записывает в *hasResultType значение true
2972     Выходит из ближайшего цикла или switch — break;
2973   Ветка SpvOpSubgroupShuffleXorINTEL
2973     Записывает в *hasResult значение true
2973     Записывает в *hasResultType значение true
2973     Выходит из ближайшего цикла или switch — break;
2974   Ветка SpvOpSubgroupBlockReadINTEL
2974     Записывает в *hasResult значение true
2974     Записывает в *hasResultType значение true
2974     Выходит из ближайшего цикла или switch — break;
2975   Ветка SpvOpSubgroupBlockWriteINTEL
2975     Записывает в *hasResult значение false
2975     Записывает в *hasResultType значение false
2975     Выходит из ближайшего цикла или switch — break;
2976   Ветка SpvOpSubgroupImageBlockReadINTEL
2976     Записывает в *hasResult значение true
2976     Записывает в *hasResultType значение true
2976     Выходит из ближайшего цикла или switch — break;
2977   Ветка SpvOpSubgroupImageBlockWriteINTEL
2977     Записывает в *hasResult значение false
2977     Записывает в *hasResultType значение false
2977     Выходит из ближайшего цикла или switch — break;
2978   Ветка SpvOpSubgroupImageMediaBlockReadINTEL
2978     Записывает в *hasResult значение true
2978     Записывает в *hasResultType значение true
2978     Выходит из ближайшего цикла или switch — break;
2979   Ветка SpvOpSubgroupImageMediaBlockWriteINTEL
2979     Записывает в *hasResult значение false
2979     Записывает в *hasResultType значение false
2979     Выходит из ближайшего цикла или switch — break;
2980   Ветка SpvOpUCountLeadingZerosINTEL
2980     Записывает в *hasResult значение true
2980     Записывает в *hasResultType значение true
2980     Выходит из ближайшего цикла или switch — break;
2981   Ветка SpvOpUCountTrailingZerosINTEL
2981     Записывает в *hasResult значение true
2981     Записывает в *hasResultType значение true
2981     Выходит из ближайшего цикла или switch — break;
2982   Ветка SpvOpAbsISubINTEL
2982     Записывает в *hasResult значение true
2982     Записывает в *hasResultType значение true
2982     Выходит из ближайшего цикла или switch — break;
2983   Ветка SpvOpAbsUSubINTEL
2983     Записывает в *hasResult значение true
2983     Записывает в *hasResultType значение true
2983     Выходит из ближайшего цикла или switch — break;
2984   Ветка SpvOpIAddSatINTEL
2984     Записывает в *hasResult значение true
2984     Записывает в *hasResultType значение true
2984     Выходит из ближайшего цикла или switch — break;
2985   Ветка SpvOpUAddSatINTEL
2985     Записывает в *hasResult значение true
2985     Записывает в *hasResultType значение true
2985     Выходит из ближайшего цикла или switch — break;
2986   Ветка SpvOpIAverageINTEL
2986     Записывает в *hasResult значение true
2986     Записывает в *hasResultType значение true
2986     Выходит из ближайшего цикла или switch — break;
2987   Ветка SpvOpUAverageINTEL
2987     Записывает в *hasResult значение true
2987     Записывает в *hasResultType значение true
2987     Выходит из ближайшего цикла или switch — break;
2988   Ветка SpvOpIAverageRoundedINTEL
2988     Записывает в *hasResult значение true
2988     Записывает в *hasResultType значение true
2988     Выходит из ближайшего цикла или switch — break;
2989   Ветка SpvOpUAverageRoundedINTEL
2989     Записывает в *hasResult значение true
2989     Записывает в *hasResultType значение true
2989     Выходит из ближайшего цикла или switch — break;
2990   Ветка SpvOpISubSatINTEL
2990     Записывает в *hasResult значение true
2990     Записывает в *hasResultType значение true
2990     Выходит из ближайшего цикла или switch — break;
2991   Ветка SpvOpUSubSatINTEL
2991     Записывает в *hasResult значение true
2991     Записывает в *hasResultType значение true
2991     Выходит из ближайшего цикла или switch — break;
2992   Ветка SpvOpIMul32x16INTEL
2992     Записывает в *hasResult значение true
2992     Записывает в *hasResultType значение true
2992     Выходит из ближайшего цикла или switch — break;
2993   Ветка SpvOpUMul32x16INTEL
2993     Записывает в *hasResult значение true
2993     Записывает в *hasResultType значение true
2993     Выходит из ближайшего цикла или switch — break;
2994   Ветка SpvOpConstantFunctionPointerINTEL
2994     Записывает в *hasResult значение true
2994     Записывает в *hasResultType значение true
2994     Выходит из ближайшего цикла или switch — break;
2995   Ветка SpvOpFunctionPointerCallINTEL
2995     Записывает в *hasResult значение true
2995     Записывает в *hasResultType значение true
2995     Выходит из ближайшего цикла или switch — break;
2996   Ветка SpvOpAsmTargetINTEL
2996     Записывает в *hasResult значение true
2996     Записывает в *hasResultType значение false
2996     Выходит из ближайшего цикла или switch — break;
2997   Ветка SpvOpAsmINTEL
2997     Записывает в *hasResult значение true
2997     Записывает в *hasResultType значение true
2997     Выходит из ближайшего цикла или switch — break;
2998   Ветка SpvOpAsmCallINTEL
2998     Записывает в *hasResult значение true
2998     Записывает в *hasResultType значение true
2998     Выходит из ближайшего цикла или switch — break;
2999   Ветка SpvOpAtomicFMinEXT
2999     Записывает в *hasResult значение true
2999     Записывает в *hasResultType значение true
2999     Выходит из ближайшего цикла или switch — break;
3000   Ветка SpvOpAtomicFMaxEXT
3000     Записывает в *hasResult значение true
3000     Записывает в *hasResultType значение true
3000     Выходит из ближайшего цикла или switch — break;
3001   Ветка SpvOpAssumeTrueKHR
3001     Записывает в *hasResult значение false
3001     Записывает в *hasResultType значение false
3001     Выходит из ближайшего цикла или switch — break;
3002   Ветка SpvOpExpectKHR
3002     Записывает в *hasResult значение true
3002     Записывает в *hasResultType значение true
3002     Выходит из ближайшего цикла или switch — break;
3003   Ветка SpvOpDecorateString
3003     Записывает в *hasResult значение false
3003     Записывает в *hasResultType значение false
3003     Выходит из ближайшего цикла или switch — break;
3004   Ветка SpvOpMemberDecorateString
3004     Записывает в *hasResult значение false
3004     Записывает в *hasResultType значение false
3004     Выходит из ближайшего цикла или switch — break;
3005   Ветка SpvOpVmeImageINTEL
3005     Записывает в *hasResult значение true
3005     Записывает в *hasResultType значение true
3005     Выходит из ближайшего цикла или switch — break;
3006   Ветка SpvOpTypeVmeImageINTEL
3006     Записывает в *hasResult значение true
3006     Записывает в *hasResultType значение false
3006     Выходит из ближайшего цикла или switch — break;
3007   Ветка SpvOpTypeAvcImePayloadINTEL
3007     Записывает в *hasResult значение true
3007     Записывает в *hasResultType значение false
3007     Выходит из ближайшего цикла или switch — break;
3008   Ветка SpvOpTypeAvcRefPayloadINTEL
3008     Записывает в *hasResult значение true
3008     Записывает в *hasResultType значение false
3008     Выходит из ближайшего цикла или switch — break;
3009   Ветка SpvOpTypeAvcSicPayloadINTEL
3009     Записывает в *hasResult значение true
3009     Записывает в *hasResultType значение false
3009     Выходит из ближайшего цикла или switch — break;
3010   Ветка SpvOpTypeAvcMcePayloadINTEL
3010     Записывает в *hasResult значение true
3010     Записывает в *hasResultType значение false
3010     Выходит из ближайшего цикла или switch — break;
3011   Ветка SpvOpTypeAvcMceResultINTEL
3011     Записывает в *hasResult значение true
3011     Записывает в *hasResultType значение false
3011     Выходит из ближайшего цикла или switch — break;
3012   Ветка SpvOpTypeAvcImeResultINTEL
3012     Записывает в *hasResult значение true
3012     Записывает в *hasResultType значение false
3012     Выходит из ближайшего цикла или switch — break;
3013   Ветка SpvOpTypeAvcImeResultSingleReferenceStreamoutINTEL
3013     Записывает в *hasResult значение true
3013     Записывает в *hasResultType значение false
3013     Выходит из ближайшего цикла или switch — break;
3014   Ветка SpvOpTypeAvcImeResultDualReferenceStreamoutINTEL
3014     Записывает в *hasResult значение true
3014     Записывает в *hasResultType значение false
3014     Выходит из ближайшего цикла или switch — break;
3015   Ветка SpvOpTypeAvcImeSingleReferenceStreaminINTEL
3015     Записывает в *hasResult значение true
3015     Записывает в *hasResultType значение false
3015     Выходит из ближайшего цикла или switch — break;
3016   Ветка SpvOpTypeAvcImeDualReferenceStreaminINTEL
3016     Записывает в *hasResult значение true
3016     Записывает в *hasResultType значение false
3016     Выходит из ближайшего цикла или switch — break;
3017   Ветка SpvOpTypeAvcRefResultINTEL
3017     Записывает в *hasResult значение true
3017     Записывает в *hasResultType значение false
3017     Выходит из ближайшего цикла или switch — break;
3018   Ветка SpvOpTypeAvcSicResultINTEL
3018     Записывает в *hasResult значение true
3018     Записывает в *hasResultType значение false
3018     Выходит из ближайшего цикла или switch — break;
3019   Ветка SpvOpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL
3019     Записывает в *hasResult значение true
3019     Записывает в *hasResultType значение true
3019     Выходит из ближайшего цикла или switch — break;
3020   Ветка SpvOpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL
3020     Записывает в *hasResult значение true
3020     Записывает в *hasResultType значение true
3020     Выходит из ближайшего цикла или switch — break;
3021   Ветка SpvOpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL
3021     Записывает в *hasResult значение true
3021     Записывает в *hasResultType значение true
3021     Выходит из ближайшего цикла или switch — break;
3022   Ветка SpvOpSubgroupAvcMceSetInterShapePenaltyINTEL
3022     Записывает в *hasResult значение true
3022     Записывает в *hasResultType значение true
3022     Выходит из ближайшего цикла или switch — break;
3023   Ветка SpvOpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL
3023     Записывает в *hasResult значение true
3023     Записывает в *hasResultType значение true
3023     Выходит из ближайшего цикла или switch — break;
3024   Ветка SpvOpSubgroupAvcMceSetInterDirectionPenaltyINTEL
3024     Записывает в *hasResult значение true
3024     Записывает в *hasResultType значение true
3024     Выходит из ближайшего цикла или switch — break;
3025   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL
3025     Записывает в *hasResult значение true
3025     Записывает в *hasResultType значение true
3025     Выходит из ближайшего цикла или switch — break;
3026   Ветка SpvOpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL
3026     Записывает в *hasResult значение true
3026     Записывает в *hasResultType значение true
3026     Выходит из ближайшего цикла или switch — break;
3027   Ветка SpvOpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL
3027     Записывает в *hasResult значение true
3027     Записывает в *hasResultType значение true
3027     Выходит из ближайшего цикла или switch — break;
3028   Ветка SpvOpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL
3028     Записывает в *hasResult значение true
3028     Записывает в *hasResultType значение true
3028     Выходит из ближайшего цикла или switch — break;
3029   Ветка SpvOpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL
3029     Записывает в *hasResult значение true
3029     Записывает в *hasResultType значение true
3029     Выходит из ближайшего цикла или switch — break;
3030   Ветка SpvOpSubgroupAvcMceSetMotionVectorCostFunctionINTEL
3030     Записывает в *hasResult значение true
3030     Записывает в *hasResultType значение true
3030     Выходит из ближайшего цикла или switch — break;
3031   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL
3031     Записывает в *hasResult значение true
3031     Записывает в *hasResultType значение true
3031     Выходит из ближайшего цикла или switch — break;
3032   Ветка SpvOpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL
3032     Записывает в *hasResult значение true
3032     Записывает в *hasResultType значение true
3032     Выходит из ближайшего цикла или switch — break;
3033   Ветка SpvOpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL
3033     Записывает в *hasResult значение true
3033     Записывает в *hasResultType значение true
3033     Выходит из ближайшего цикла или switch — break;
3034   Ветка SpvOpSubgroupAvcMceSetAcOnlyHaarINTEL
3034     Записывает в *hasResult значение true
3034     Записывает в *hasResultType значение true
3034     Выходит из ближайшего цикла или switch — break;
3035   Ветка SpvOpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL
3035     Записывает в *hasResult значение true
3035     Записывает в *hasResultType значение true
3035     Выходит из ближайшего цикла или switch — break;
3036   Ветка SpvOpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL
3036     Записывает в *hasResult значение true
3036     Записывает в *hasResultType значение true
3036     Выходит из ближайшего цикла или switch — break;
3037   Ветка SpvOpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL
3037     Записывает в *hasResult значение true
3037     Записывает в *hasResultType значение true
3037     Выходит из ближайшего цикла или switch — break;
3038   Ветка SpvOpSubgroupAvcMceConvertToImePayloadINTEL
3038     Записывает в *hasResult значение true
3038     Записывает в *hasResultType значение true
3038     Выходит из ближайшего цикла или switch — break;
3039   Ветка SpvOpSubgroupAvcMceConvertToImeResultINTEL
3039     Записывает в *hasResult значение true
3039     Записывает в *hasResultType значение true
3039     Выходит из ближайшего цикла или switch — break;
3040   Ветка SpvOpSubgroupAvcMceConvertToRefPayloadINTEL
3040     Записывает в *hasResult значение true
3040     Записывает в *hasResultType значение true
3040     Выходит из ближайшего цикла или switch — break;
3041   Ветка SpvOpSubgroupAvcMceConvertToRefResultINTEL
3041     Записывает в *hasResult значение true
3041     Записывает в *hasResultType значение true
3041     Выходит из ближайшего цикла или switch — break;
3042   Ветка SpvOpSubgroupAvcMceConvertToSicPayloadINTEL
3042     Записывает в *hasResult значение true
3042     Записывает в *hasResultType значение true
3042     Выходит из ближайшего цикла или switch — break;
3043   Ветка SpvOpSubgroupAvcMceConvertToSicResultINTEL
3043     Записывает в *hasResult значение true
3043     Записывает в *hasResultType значение true
3043     Выходит из ближайшего цикла или switch — break;
3044   Ветка SpvOpSubgroupAvcMceGetMotionVectorsINTEL
3044     Записывает в *hasResult значение true
3044     Записывает в *hasResultType значение true
3044     Выходит из ближайшего цикла или switch — break;
3045   Ветка SpvOpSubgroupAvcMceGetInterDistortionsINTEL
3045     Записывает в *hasResult значение true
3045     Записывает в *hasResultType значение true
3045     Выходит из ближайшего цикла или switch — break;
3046   Ветка SpvOpSubgroupAvcMceGetBestInterDistortionsINTEL
3046     Записывает в *hasResult значение true
3046     Записывает в *hasResultType значение true
3046     Выходит из ближайшего цикла или switch — break;
3047   Ветка SpvOpSubgroupAvcMceGetInterMajorShapeINTEL
3047     Записывает в *hasResult значение true
3047     Записывает в *hasResultType значение true
3047     Выходит из ближайшего цикла или switch — break;
3048   Ветка SpvOpSubgroupAvcMceGetInterMinorShapeINTEL
3048     Записывает в *hasResult значение true
3048     Записывает в *hasResultType значение true
3048     Выходит из ближайшего цикла или switch — break;
3049   Ветка SpvOpSubgroupAvcMceGetInterDirectionsINTEL
3049     Записывает в *hasResult значение true
3049     Записывает в *hasResultType значение true
3049     Выходит из ближайшего цикла или switch — break;
3050   Ветка SpvOpSubgroupAvcMceGetInterMotionVectorCountINTEL
3050     Записывает в *hasResult значение true
3050     Записывает в *hasResultType значение true
3050     Выходит из ближайшего цикла или switch — break;
3051   Ветка SpvOpSubgroupAvcMceGetInterReferenceIdsINTEL
3051     Записывает в *hasResult значение true
3051     Записывает в *hasResultType значение true
3051     Выходит из ближайшего цикла или switch — break;
3052   Ветка SpvOpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL
3052     Записывает в *hasResult значение true
3052     Записывает в *hasResultType значение true
3052     Выходит из ближайшего цикла или switch — break;
3053   Ветка SpvOpSubgroupAvcImeInitializeINTEL
3053     Записывает в *hasResult значение true
3053     Записывает в *hasResultType значение true
3053     Выходит из ближайшего цикла или switch — break;
3054   Ветка SpvOpSubgroupAvcImeSetSingleReferenceINTEL
3054     Записывает в *hasResult значение true
3054     Записывает в *hasResultType значение true
3054     Выходит из ближайшего цикла или switch — break;
3055   Ветка SpvOpSubgroupAvcImeSetDualReferenceINTEL
3055     Записывает в *hasResult значение true
3055     Записывает в *hasResultType значение true
3055     Выходит из ближайшего цикла или switch — break;
3056   Ветка SpvOpSubgroupAvcImeRefWindowSizeINTEL
3056     Записывает в *hasResult значение true
3056     Записывает в *hasResultType значение true
3056     Выходит из ближайшего цикла или switch — break;
3057   Ветка SpvOpSubgroupAvcImeAdjustRefOffsetINTEL
3057     Записывает в *hasResult значение true
3057     Записывает в *hasResultType значение true
3057     Выходит из ближайшего цикла или switch — break;
3058   Ветка SpvOpSubgroupAvcImeConvertToMcePayloadINTEL
3058     Записывает в *hasResult значение true
3058     Записывает в *hasResultType значение true
3058     Выходит из ближайшего цикла или switch — break;
3059   Ветка SpvOpSubgroupAvcImeSetMaxMotionVectorCountINTEL
3059     Записывает в *hasResult значение true
3059     Записывает в *hasResultType значение true
3059     Выходит из ближайшего цикла или switch — break;
3060   Ветка SpvOpSubgroupAvcImeSetUnidirectionalMixDisableINTEL
3060     Записывает в *hasResult значение true
3060     Записывает в *hasResultType значение true
3060     Выходит из ближайшего цикла или switch — break;
3061   Ветка SpvOpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL
3061     Записывает в *hasResult значение true
3061     Записывает в *hasResultType значение true
3061     Выходит из ближайшего цикла или switch — break;
3062   Ветка SpvOpSubgroupAvcImeSetWeightedSadINTEL
3062     Записывает в *hasResult значение true
3062     Записывает в *hasResultType значение true
3062     Выходит из ближайшего цикла или switch — break;
3063   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceINTEL
3063     Записывает в *hasResult значение true
3063     Записывает в *hasResultType значение true
3063     Выходит из ближайшего цикла или switch — break;
3064   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceINTEL
3064     Записывает в *hasResult значение true
3064     Записывает в *hasResultType значение true
3064     Выходит из ближайшего цикла или switch — break;
3065   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL
3065     Записывает в *hasResult значение true
3065     Записывает в *hasResultType значение true
3065     Выходит из ближайшего цикла или switch — break;
3066   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL
3066     Записывает в *hasResult значение true
3066     Записывает в *hasResultType значение true
3066     Выходит из ближайшего цикла или switch — break;
3067   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL
3067     Записывает в *hasResult значение true
3067     Записывает в *hasResultType значение true
3067     Выходит из ближайшего цикла или switch — break;
3068   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL
3068     Записывает в *hasResult значение true
3068     Записывает в *hasResultType значение true
3068     Выходит из ближайшего цикла или switch — break;
3069   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL
3069     Записывает в *hasResult значение true
3069     Записывает в *hasResultType значение true
3069     Выходит из ближайшего цикла или switch — break;
3070   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL
3070     Записывает в *hasResult значение true
3070     Записывает в *hasResultType значение true
3070     Выходит из ближайшего цикла или switch — break;
3071   Ветка SpvOpSubgroupAvcImeConvertToMceResultINTEL
3071     Записывает в *hasResult значение true
3071     Записывает в *hasResultType значение true
3071     Выходит из ближайшего цикла или switch — break;
3072   Ветка SpvOpSubgroupAvcImeGetSingleReferenceStreaminINTEL
3072     Записывает в *hasResult значение true
3072     Записывает в *hasResultType значение true
3072     Выходит из ближайшего цикла или switch — break;
3073   Ветка SpvOpSubgroupAvcImeGetDualReferenceStreaminINTEL
3073     Записывает в *hasResult значение true
3073     Записывает в *hasResultType значение true
3073     Выходит из ближайшего цикла или switch — break;
3074   Ветка SpvOpSubgroupAvcImeStripSingleReferenceStreamoutINTEL
3074     Записывает в *hasResult значение true
3074     Записывает в *hasResultType значение true
3074     Выходит из ближайшего цикла или switch — break;
3075   Ветка SpvOpSubgroupAvcImeStripDualReferenceStreamoutINTEL
3075     Записывает в *hasResult значение true
3075     Записывает в *hasResultType значение true
3075     Выходит из ближайшего цикла или switch — break;
3076   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL
3076     Записывает в *hasResult значение true
3076     Записывает в *hasResultType значение true
3076     Выходит из ближайшего цикла или switch — break;
3077   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL
3077     Записывает в *hasResult значение true
3077     Записывает в *hasResultType значение true
3077     Выходит из ближайшего цикла или switch — break;
3078   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL
3078     Записывает в *hasResult значение true
3078     Записывает в *hasResultType значение true
3078     Выходит из ближайшего цикла или switch — break;
3079   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL
3079     Записывает в *hasResult значение true
3079     Записывает в *hasResultType значение true
3079     Выходит из ближайшего цикла или switch — break;
3080   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL
3080     Записывает в *hasResult значение true
3080     Записывает в *hasResultType значение true
3080     Выходит из ближайшего цикла или switch — break;
3081   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL
3081     Записывает в *hasResult значение true
3081     Записывает в *hasResultType значение true
3081     Выходит из ближайшего цикла или switch — break;
3082   Ветка SpvOpSubgroupAvcImeGetBorderReachedINTEL
3082     Записывает в *hasResult значение true
3082     Записывает в *hasResultType значение true
3082     Выходит из ближайшего цикла или switch — break;
3083   Ветка SpvOpSubgroupAvcImeGetTruncatedSearchIndicationINTEL
3083     Записывает в *hasResult значение true
3083     Записывает в *hasResultType значение true
3083     Выходит из ближайшего цикла или switch — break;
3084   Ветка SpvOpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL
3084     Записывает в *hasResult значение true
3084     Записывает в *hasResultType значение true
3084     Выходит из ближайшего цикла или switch — break;
3085   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL
3085     Записывает в *hasResult значение true
3085     Записывает в *hasResultType значение true
3085     Выходит из ближайшего цикла или switch — break;
3086   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL
3086     Записывает в *hasResult значение true
3086     Записывает в *hasResultType значение true
3086     Выходит из ближайшего цикла или switch — break;
3087   Ветка SpvOpSubgroupAvcFmeInitializeINTEL
3087     Записывает в *hasResult значение true
3087     Записывает в *hasResultType значение true
3087     Выходит из ближайшего цикла или switch — break;
3088   Ветка SpvOpSubgroupAvcBmeInitializeINTEL
3088     Записывает в *hasResult значение true
3088     Записывает в *hasResultType значение true
3088     Выходит из ближайшего цикла или switch — break;
3089   Ветка SpvOpSubgroupAvcRefConvertToMcePayloadINTEL
3089     Записывает в *hasResult значение true
3089     Записывает в *hasResultType значение true
3089     Выходит из ближайшего цикла или switch — break;
3090   Ветка SpvOpSubgroupAvcRefSetBidirectionalMixDisableINTEL
3090     Записывает в *hasResult значение true
3090     Записывает в *hasResultType значение true
3090     Выходит из ближайшего цикла или switch — break;
3091   Ветка SpvOpSubgroupAvcRefSetBilinearFilterEnableINTEL
3091     Записывает в *hasResult значение true
3091     Записывает в *hasResultType значение true
3091     Выходит из ближайшего цикла или switch — break;
3092   Ветка SpvOpSubgroupAvcRefEvaluateWithSingleReferenceINTEL
3092     Записывает в *hasResult значение true
3092     Записывает в *hasResultType значение true
3092     Выходит из ближайшего цикла или switch — break;
3093   Ветка SpvOpSubgroupAvcRefEvaluateWithDualReferenceINTEL
3093     Записывает в *hasResult значение true
3093     Записывает в *hasResultType значение true
3093     Выходит из ближайшего цикла или switch — break;
3094   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceINTEL
3094     Записывает в *hasResult значение true
3094     Записывает в *hasResultType значение true
3094     Выходит из ближайшего цикла или switch — break;
3095   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL
3095     Записывает в *hasResult значение true
3095     Записывает в *hasResultType значение true
3095     Выходит из ближайшего цикла или switch — break;
3096   Ветка SpvOpSubgroupAvcRefConvertToMceResultINTEL
3096     Записывает в *hasResult значение true
3096     Записывает в *hasResultType значение true
3096     Выходит из ближайшего цикла или switch — break;
3097   Ветка SpvOpSubgroupAvcSicInitializeINTEL
3097     Записывает в *hasResult значение true
3097     Записывает в *hasResultType значение true
3097     Выходит из ближайшего цикла или switch — break;
3098   Ветка SpvOpSubgroupAvcSicConfigureSkcINTEL
3098     Записывает в *hasResult значение true
3098     Записывает в *hasResultType значение true
3098     Выходит из ближайшего цикла или switch — break;
3099   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaINTEL
3099     Записывает в *hasResult значение true
3099     Записывает в *hasResultType значение true
3099     Выходит из ближайшего цикла или switch — break;
3100   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaChromaINTEL
3100     Записывает в *hasResult значение true
3100     Записывает в *hasResultType значение true
3100     Выходит из ближайшего цикла или switch — break;
3101   Ветка SpvOpSubgroupAvcSicGetMotionVectorMaskINTEL
3101     Записывает в *hasResult значение true
3101     Записывает в *hasResultType значение true
3101     Выходит из ближайшего цикла или switch — break;
3102   Ветка SpvOpSubgroupAvcSicConvertToMcePayloadINTEL
3102     Записывает в *hasResult значение true
3102     Записывает в *hasResultType значение true
3102     Выходит из ближайшего цикла или switch — break;
3103   Ветка SpvOpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL
3103     Записывает в *hasResult значение true
3103     Записывает в *hasResultType значение true
3103     Выходит из ближайшего цикла или switch — break;
3104   Ветка SpvOpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL
3104     Записывает в *hasResult значение true
3104     Записывает в *hasResultType значение true
3104     Выходит из ближайшего цикла или switch — break;
3105   Ветка SpvOpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL
3105     Записывает в *hasResult значение true
3105     Записывает в *hasResultType значение true
3105     Выходит из ближайшего цикла или switch — break;
3106   Ветка SpvOpSubgroupAvcSicSetBilinearFilterEnableINTEL
3106     Записывает в *hasResult значение true
3106     Записывает в *hasResultType значение true
3106     Выходит из ближайшего цикла или switch — break;
3107   Ветка SpvOpSubgroupAvcSicSetSkcForwardTransformEnableINTEL
3107     Записывает в *hasResult значение true
3107     Записывает в *hasResultType значение true
3107     Выходит из ближайшего цикла или switch — break;
3108   Ветка SpvOpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL
3108     Записывает в *hasResult значение true
3108     Записывает в *hasResultType значение true
3108     Выходит из ближайшего цикла или switch — break;
3109   Ветка SpvOpSubgroupAvcSicEvaluateIpeINTEL
3109     Записывает в *hasResult значение true
3109     Записывает в *hasResultType значение true
3109     Выходит из ближайшего цикла или switch — break;
3110   Ветка SpvOpSubgroupAvcSicEvaluateWithSingleReferenceINTEL
3110     Записывает в *hasResult значение true
3110     Записывает в *hasResultType значение true
3110     Выходит из ближайшего цикла или switch — break;
3111   Ветка SpvOpSubgroupAvcSicEvaluateWithDualReferenceINTEL
3111     Записывает в *hasResult значение true
3111     Записывает в *hasResultType значение true
3111     Выходит из ближайшего цикла или switch — break;
3112   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceINTEL
3112     Записывает в *hasResult значение true
3112     Записывает в *hasResultType значение true
3112     Выходит из ближайшего цикла или switch — break;
3113   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL
3113     Записывает в *hasResult значение true
3113     Записывает в *hasResultType значение true
3113     Выходит из ближайшего цикла или switch — break;
3114   Ветка SpvOpSubgroupAvcSicConvertToMceResultINTEL
3114     Записывает в *hasResult значение true
3114     Записывает в *hasResultType значение true
3114     Выходит из ближайшего цикла или switch — break;
3115   Ветка SpvOpSubgroupAvcSicGetIpeLumaShapeINTEL
3115     Записывает в *hasResult значение true
3115     Записывает в *hasResultType значение true
3115     Выходит из ближайшего цикла или switch — break;
3116   Ветка SpvOpSubgroupAvcSicGetBestIpeLumaDistortionINTEL
3116     Записывает в *hasResult значение true
3116     Записывает в *hasResultType значение true
3116     Выходит из ближайшего цикла или switch — break;
3117   Ветка SpvOpSubgroupAvcSicGetBestIpeChromaDistortionINTEL
3117     Записывает в *hasResult значение true
3117     Записывает в *hasResultType значение true
3117     Выходит из ближайшего цикла или switch — break;
3118   Ветка SpvOpSubgroupAvcSicGetPackedIpeLumaModesINTEL
3118     Записывает в *hasResult значение true
3118     Записывает в *hasResultType значение true
3118     Выходит из ближайшего цикла или switch — break;
3119   Ветка SpvOpSubgroupAvcSicGetIpeChromaModeINTEL
3119     Записывает в *hasResult значение true
3119     Записывает в *hasResultType значение true
3119     Выходит из ближайшего цикла или switch — break;
3120   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL
3120     Записывает в *hasResult значение true
3120     Записывает в *hasResultType значение true
3120     Выходит из ближайшего цикла или switch — break;
3121   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL
3121     Записывает в *hasResult значение true
3121     Записывает в *hasResultType значение true
3121     Выходит из ближайшего цикла или switch — break;
3122   Ветка SpvOpSubgroupAvcSicGetInterRawSadsINTEL
3122     Записывает в *hasResult значение true
3122     Записывает в *hasResultType значение true
3122     Выходит из ближайшего цикла или switch — break;
3123   Ветка SpvOpVariableLengthArrayINTEL
3123     Записывает в *hasResult значение true
3123     Записывает в *hasResultType значение true
3123     Выходит из ближайшего цикла или switch — break;
3124   Ветка SpvOpSaveMemoryINTEL
3124     Записывает в *hasResult значение true
3124     Записывает в *hasResultType значение true
3124     Выходит из ближайшего цикла или switch — break;
3125   Ветка SpvOpRestoreMemoryINTEL
3125     Записывает в *hasResult значение false
3125     Записывает в *hasResultType значение false
3125     Выходит из ближайшего цикла или switch — break;
3126   Ветка SpvOpArbitraryFloatSinCosPiINTEL
3126     Записывает в *hasResult значение true
3126     Записывает в *hasResultType значение true
3126     Выходит из ближайшего цикла или switch — break;
3127   Ветка SpvOpArbitraryFloatCastINTEL
3127     Записывает в *hasResult значение true
3127     Записывает в *hasResultType значение true
3127     Выходит из ближайшего цикла или switch — break;
3128   Ветка SpvOpArbitraryFloatCastFromIntINTEL
3128     Записывает в *hasResult значение true
3128     Записывает в *hasResultType значение true
3128     Выходит из ближайшего цикла или switch — break;
3129   Ветка SpvOpArbitraryFloatCastToIntINTEL
3129     Записывает в *hasResult значение true
3129     Записывает в *hasResultType значение true
3129     Выходит из ближайшего цикла или switch — break;
3130   Ветка SpvOpArbitraryFloatAddINTEL
3130     Записывает в *hasResult значение true
3130     Записывает в *hasResultType значение true
3130     Выходит из ближайшего цикла или switch — break;
3131   Ветка SpvOpArbitraryFloatSubINTEL
3131     Записывает в *hasResult значение true
3131     Записывает в *hasResultType значение true
3131     Выходит из ближайшего цикла или switch — break;
3132   Ветка SpvOpArbitraryFloatMulINTEL
3132     Записывает в *hasResult значение true
3132     Записывает в *hasResultType значение true
3132     Выходит из ближайшего цикла или switch — break;
3133   Ветка SpvOpArbitraryFloatDivINTEL
3133     Записывает в *hasResult значение true
3133     Записывает в *hasResultType значение true
3133     Выходит из ближайшего цикла или switch — break;
3134   Ветка SpvOpArbitraryFloatGTINTEL
3134     Записывает в *hasResult значение true
3134     Записывает в *hasResultType значение true
3134     Выходит из ближайшего цикла или switch — break;
3135   Ветка SpvOpArbitraryFloatGEINTEL
3135     Записывает в *hasResult значение true
3135     Записывает в *hasResultType значение true
3135     Выходит из ближайшего цикла или switch — break;
3136   Ветка SpvOpArbitraryFloatLTINTEL
3136     Записывает в *hasResult значение true
3136     Записывает в *hasResultType значение true
3136     Выходит из ближайшего цикла или switch — break;
3137   Ветка SpvOpArbitraryFloatLEINTEL
3137     Записывает в *hasResult значение true
3137     Записывает в *hasResultType значение true
3137     Выходит из ближайшего цикла или switch — break;
3138   Ветка SpvOpArbitraryFloatEQINTEL
3138     Записывает в *hasResult значение true
3138     Записывает в *hasResultType значение true
3138     Выходит из ближайшего цикла или switch — break;
3139   Ветка SpvOpArbitraryFloatRecipINTEL
3139     Записывает в *hasResult значение true
3139     Записывает в *hasResultType значение true
3139     Выходит из ближайшего цикла или switch — break;
3140   Ветка SpvOpArbitraryFloatRSqrtINTEL
3140     Записывает в *hasResult значение true
3140     Записывает в *hasResultType значение true
3140     Выходит из ближайшего цикла или switch — break;
3141   Ветка SpvOpArbitraryFloatCbrtINTEL
3141     Записывает в *hasResult значение true
3141     Записывает в *hasResultType значение true
3141     Выходит из ближайшего цикла или switch — break;
3142   Ветка SpvOpArbitraryFloatHypotINTEL
3142     Записывает в *hasResult значение true
3142     Записывает в *hasResultType значение true
3142     Выходит из ближайшего цикла или switch — break;
3143   Ветка SpvOpArbitraryFloatSqrtINTEL
3143     Записывает в *hasResult значение true
3143     Записывает в *hasResultType значение true
3143     Выходит из ближайшего цикла или switch — break;
3144   Ветка SpvOpArbitraryFloatLogINTEL
3144     Записывает в *hasResult значение true
3144     Записывает в *hasResultType значение true
3144     Выходит из ближайшего цикла или switch — break;
3145   Ветка SpvOpArbitraryFloatLog2INTEL
3145     Записывает в *hasResult значение true
3145     Записывает в *hasResultType значение true
3145     Выходит из ближайшего цикла или switch — break;
3146   Ветка SpvOpArbitraryFloatLog10INTEL
3146     Записывает в *hasResult значение true
3146     Записывает в *hasResultType значение true
3146     Выходит из ближайшего цикла или switch — break;
3147   Ветка SpvOpArbitraryFloatLog1pINTEL
3147     Записывает в *hasResult значение true
3147     Записывает в *hasResultType значение true
3147     Выходит из ближайшего цикла или switch — break;
3148   Ветка SpvOpArbitraryFloatExpINTEL
3148     Записывает в *hasResult значение true
3148     Записывает в *hasResultType значение true
3148     Выходит из ближайшего цикла или switch — break;
3149   Ветка SpvOpArbitraryFloatExp2INTEL
3149     Записывает в *hasResult значение true
3149     Записывает в *hasResultType значение true
3149     Выходит из ближайшего цикла или switch — break;
3150   Ветка SpvOpArbitraryFloatExp10INTEL
3150     Записывает в *hasResult значение true
3150     Записывает в *hasResultType значение true
3150     Выходит из ближайшего цикла или switch — break;
3151   Ветка SpvOpArbitraryFloatExpm1INTEL
3151     Записывает в *hasResult значение true
3151     Записывает в *hasResultType значение true
3151     Выходит из ближайшего цикла или switch — break;
3152   Ветка SpvOpArbitraryFloatSinINTEL
3152     Записывает в *hasResult значение true
3152     Записывает в *hasResultType значение true
3152     Выходит из ближайшего цикла или switch — break;
3153   Ветка SpvOpArbitraryFloatCosINTEL
3153     Записывает в *hasResult значение true
3153     Записывает в *hasResultType значение true
3153     Выходит из ближайшего цикла или switch — break;
3154   Ветка SpvOpArbitraryFloatSinCosINTEL
3154     Записывает в *hasResult значение true
3154     Записывает в *hasResultType значение true
3154     Выходит из ближайшего цикла или switch — break;
3155   Ветка SpvOpArbitraryFloatSinPiINTEL
3155     Записывает в *hasResult значение true
3155     Записывает в *hasResultType значение true
3155     Выходит из ближайшего цикла или switch — break;
3156   Ветка SpvOpArbitraryFloatCosPiINTEL
3156     Записывает в *hasResult значение true
3156     Записывает в *hasResultType значение true
3156     Выходит из ближайшего цикла или switch — break;
3157   Ветка SpvOpArbitraryFloatASinINTEL
3157     Записывает в *hasResult значение true
3157     Записывает в *hasResultType значение true
3157     Выходит из ближайшего цикла или switch — break;
3158   Ветка SpvOpArbitraryFloatASinPiINTEL
3158     Записывает в *hasResult значение true
3158     Записывает в *hasResultType значение true
3158     Выходит из ближайшего цикла или switch — break;
3159   Ветка SpvOpArbitraryFloatACosINTEL
3159     Записывает в *hasResult значение true
3159     Записывает в *hasResultType значение true
3159     Выходит из ближайшего цикла или switch — break;
3160   Ветка SpvOpArbitraryFloatACosPiINTEL
3160     Записывает в *hasResult значение true
3160     Записывает в *hasResultType значение true
3160     Выходит из ближайшего цикла или switch — break;
3161   Ветка SpvOpArbitraryFloatATanINTEL
3161     Записывает в *hasResult значение true
3161     Записывает в *hasResultType значение true
3161     Выходит из ближайшего цикла или switch — break;
3162   Ветка SpvOpArbitraryFloatATanPiINTEL
3162     Записывает в *hasResult значение true
3162     Записывает в *hasResultType значение true
3162     Выходит из ближайшего цикла или switch — break;
3163   Ветка SpvOpArbitraryFloatATan2INTEL
3163     Записывает в *hasResult значение true
3163     Записывает в *hasResultType значение true
3163     Выходит из ближайшего цикла или switch — break;
3164   Ветка SpvOpArbitraryFloatPowINTEL
3164     Записывает в *hasResult значение true
3164     Записывает в *hasResultType значение true
3164     Выходит из ближайшего цикла или switch — break;
3165   Ветка SpvOpArbitraryFloatPowRINTEL
3165     Записывает в *hasResult значение true
3165     Записывает в *hasResultType значение true
3165     Выходит из ближайшего цикла или switch — break;
3166   Ветка SpvOpArbitraryFloatPowNINTEL
3166     Записывает в *hasResult значение true
3166     Записывает в *hasResultType значение true
3166     Выходит из ближайшего цикла или switch — break;
3167   Ветка SpvOpLoopControlINTEL
3167     Записывает в *hasResult значение false
3167     Записывает в *hasResultType значение false
3167     Выходит из ближайшего цикла или switch — break;
3168   Ветка SpvOpAliasDomainDeclINTEL
3168     Записывает в *hasResult значение true
3168     Записывает в *hasResultType значение false
3168     Выходит из ближайшего цикла или switch — break;
3169   Ветка SpvOpAliasScopeDeclINTEL
3169     Записывает в *hasResult значение true
3169     Записывает в *hasResultType значение false
3169     Выходит из ближайшего цикла или switch — break;
3170   Ветка SpvOpAliasScopeListDeclINTEL
3170     Записывает в *hasResult значение true
3170     Записывает в *hasResultType значение false
3170     Выходит из ближайшего цикла или switch — break;
3171   Ветка SpvOpFixedSqrtINTEL
3171     Записывает в *hasResult значение true
3171     Записывает в *hasResultType значение true
3171     Выходит из ближайшего цикла или switch — break;
3172   Ветка SpvOpFixedRecipINTEL
3172     Записывает в *hasResult значение true
3172     Записывает в *hasResultType значение true
3172     Выходит из ближайшего цикла или switch — break;
3173   Ветка SpvOpFixedRsqrtINTEL
3173     Записывает в *hasResult значение true
3173     Записывает в *hasResultType значение true
3173     Выходит из ближайшего цикла или switch — break;
3174   Ветка SpvOpFixedSinINTEL
3174     Записывает в *hasResult значение true
3174     Записывает в *hasResultType значение true
3174     Выходит из ближайшего цикла или switch — break;
3175   Ветка SpvOpFixedCosINTEL
3175     Записывает в *hasResult значение true
3175     Записывает в *hasResultType значение true
3175     Выходит из ближайшего цикла или switch — break;
3176   Ветка SpvOpFixedSinCosINTEL
3176     Записывает в *hasResult значение true
3176     Записывает в *hasResultType значение true
3176     Выходит из ближайшего цикла или switch — break;
3177   Ветка SpvOpFixedSinPiINTEL
3177     Записывает в *hasResult значение true
3177     Записывает в *hasResultType значение true
3177     Выходит из ближайшего цикла или switch — break;
3178   Ветка SpvOpFixedCosPiINTEL
3178     Записывает в *hasResult значение true
3178     Записывает в *hasResultType значение true
3178     Выходит из ближайшего цикла или switch — break;
3179   Ветка SpvOpFixedSinCosPiINTEL
3179     Записывает в *hasResult значение true
3179     Записывает в *hasResultType значение true
3179     Выходит из ближайшего цикла или switch — break;
3180   Ветка SpvOpFixedLogINTEL
3180     Записывает в *hasResult значение true
3180     Записывает в *hasResultType значение true
3180     Выходит из ближайшего цикла или switch — break;
3181   Ветка SpvOpFixedExpINTEL
3181     Записывает в *hasResult значение true
3181     Записывает в *hasResultType значение true
3181     Выходит из ближайшего цикла или switch — break;
3182   Ветка SpvOpPtrCastToCrossWorkgroupINTEL
3182     Записывает в *hasResult значение true
3182     Записывает в *hasResultType значение true
3182     Выходит из ближайшего цикла или switch — break;
3183   Ветка SpvOpCrossWorkgroupCastToPtrINTEL
3183     Записывает в *hasResult значение true
3183     Записывает в *hasResultType значение true
3183     Выходит из ближайшего цикла или switch — break;
3184   Ветка SpvOpReadPipeBlockingINTEL
3184     Записывает в *hasResult значение true
3184     Записывает в *hasResultType значение true
3184     Выходит из ближайшего цикла или switch — break;
3185   Ветка SpvOpWritePipeBlockingINTEL
3185     Записывает в *hasResult значение true
3185     Записывает в *hasResultType значение true
3185     Выходит из ближайшего цикла или switch — break;
3186   Ветка SpvOpFPGARegINTEL
3186     Записывает в *hasResult значение true
3186     Записывает в *hasResultType значение true
3186     Выходит из ближайшего цикла или switch — break;
3187   Ветка SpvOpRayQueryGetRayTMinKHR
3187     Записывает в *hasResult значение true
3187     Записывает в *hasResultType значение true
3187     Выходит из ближайшего цикла или switch — break;
3188   Ветка SpvOpRayQueryGetRayFlagsKHR
3188     Записывает в *hasResult значение true
3188     Записывает в *hasResultType значение true
3188     Выходит из ближайшего цикла или switch — break;
3189   Ветка SpvOpRayQueryGetIntersectionTKHR
3189     Записывает в *hasResult значение true
3189     Записывает в *hasResultType значение true
3189     Выходит из ближайшего цикла или switch — break;
3190   Ветка SpvOpRayQueryGetIntersectionInstanceCustomIndexKHR
3190     Записывает в *hasResult значение true
3190     Записывает в *hasResultType значение true
3190     Выходит из ближайшего цикла или switch — break;
3191   Ветка SpvOpRayQueryGetIntersectionInstanceIdKHR
3191     Записывает в *hasResult значение true
3191     Записывает в *hasResultType значение true
3191     Выходит из ближайшего цикла или switch — break;
3192   Ветка SpvOpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR
3192     Записывает в *hasResult значение true
3192     Записывает в *hasResultType значение true
3192     Выходит из ближайшего цикла или switch — break;
3193   Ветка SpvOpRayQueryGetIntersectionGeometryIndexKHR
3193     Записывает в *hasResult значение true
3193     Записывает в *hasResultType значение true
3193     Выходит из ближайшего цикла или switch — break;
3194   Ветка SpvOpRayQueryGetIntersectionPrimitiveIndexKHR
3194     Записывает в *hasResult значение true
3194     Записывает в *hasResultType значение true
3194     Выходит из ближайшего цикла или switch — break;
3195   Ветка SpvOpRayQueryGetIntersectionBarycentricsKHR
3195     Записывает в *hasResult значение true
3195     Записывает в *hasResultType значение true
3195     Выходит из ближайшего цикла или switch — break;
3196   Ветка SpvOpRayQueryGetIntersectionFrontFaceKHR
3196     Записывает в *hasResult значение true
3196     Записывает в *hasResultType значение true
3196     Выходит из ближайшего цикла или switch — break;
3197   Ветка SpvOpRayQueryGetIntersectionCandidateAABBOpaqueKHR
3197     Записывает в *hasResult значение true
3197     Записывает в *hasResultType значение true
3197     Выходит из ближайшего цикла или switch — break;
3198   Ветка SpvOpRayQueryGetIntersectionObjectRayDirectionKHR
3198     Записывает в *hasResult значение true
3198     Записывает в *hasResultType значение true
3198     Выходит из ближайшего цикла или switch — break;
3199   Ветка SpvOpRayQueryGetIntersectionObjectRayOriginKHR
3199     Записывает в *hasResult значение true
3199     Записывает в *hasResultType значение true
3199     Выходит из ближайшего цикла или switch — break;
3200   Ветка SpvOpRayQueryGetWorldRayDirectionKHR
3200     Записывает в *hasResult значение true
3200     Записывает в *hasResultType значение true
3200     Выходит из ближайшего цикла или switch — break;
3201   Ветка SpvOpRayQueryGetWorldRayOriginKHR
3201     Записывает в *hasResult значение true
3201     Записывает в *hasResultType значение true
3201     Выходит из ближайшего цикла или switch — break;
3202   Ветка SpvOpRayQueryGetIntersectionObjectToWorldKHR
3202     Записывает в *hasResult значение true
3202     Записывает в *hasResultType значение true
3202     Выходит из ближайшего цикла или switch — break;
3203   Ветка SpvOpRayQueryGetIntersectionWorldToObjectKHR
3203     Записывает в *hasResult значение true
3203     Записывает в *hasResultType значение true
3203     Выходит из ближайшего цикла или switch — break;
3204   Ветка SpvOpAtomicFAddEXT
3204     Записывает в *hasResult значение true
3204     Записывает в *hasResultType значение true
3204     Выходит из ближайшего цикла или switch — break;
3205   Ветка SpvOpTypeBufferSurfaceINTEL
3205     Записывает в *hasResult значение true
3205     Записывает в *hasResultType значение false
3205     Выходит из ближайшего цикла или switch — break;
3206   Ветка SpvOpTypeStructContinuedINTEL
3206     Записывает в *hasResult значение false
3206     Записывает в *hasResultType значение false
3206     Выходит из ближайшего цикла или switch — break;
3207   Ветка SpvOpConstantCompositeContinuedINTEL
3207     Записывает в *hasResult значение false
3207     Записывает в *hasResultType значение false
3207     Выходит из ближайшего цикла или switch — break;
3208   Ветка SpvOpSpecConstantCompositeContinuedINTEL
3208     Записывает в *hasResult значение false
3208     Записывает в *hasResultType значение false
3208     Выходит из ближайшего цикла или switch — break;
3209   Ветка SpvOpCompositeConstructContinuedINTEL
3209     Записывает в *hasResult значение true
3209     Записывает в *hasResultType значение true
3209     Выходит из ближайшего цикла или switch — break;
3210   Ветка SpvOpConvertFToBF16INTEL
3210     Записывает в *hasResult значение true
3210     Записывает в *hasResultType значение true
3210     Выходит из ближайшего цикла или switch — break;
3211   Ветка SpvOpConvertBF16ToFINTEL
3211     Записывает в *hasResult значение true
3211     Записывает в *hasResultType значение true
3211     Выходит из ближайшего цикла или switch — break;
3212   Ветка SpvOpControlBarrierArriveINTEL
3212     Записывает в *hasResult значение false
3212     Записывает в *hasResultType значение false
3212     Выходит из ближайшего цикла или switch — break;
3213   Ветка SpvOpControlBarrierWaitINTEL
3213     Записывает в *hasResult значение false
3213     Записывает в *hasResultType значение false
3213     Выходит из ближайшего цикла или switch — break;
3214   Ветка SpvOpArithmeticFenceEXT
3214     Записывает в *hasResult значение true
3214     Записывает в *hasResultType значение true
3214     Выходит из ближайшего цикла или switch — break;
3215   Ветка SpvOpTaskSequenceCreateINTEL
3215     Записывает в *hasResult значение true
3215     Записывает в *hasResultType значение true
3215     Выходит из ближайшего цикла или switch — break;
3216   Ветка SpvOpTaskSequenceAsyncINTEL
3216     Записывает в *hasResult значение false
3216     Записывает в *hasResultType значение false
3216     Выходит из ближайшего цикла или switch — break;
3217   Ветка SpvOpTaskSequenceGetINTEL
3217     Записывает в *hasResult значение true
3217     Записывает в *hasResultType значение true
3217     Выходит из ближайшего цикла или switch — break;
3218   Ветка SpvOpTaskSequenceReleaseINTEL
3218     Записывает в *hasResult значение false
3218     Записывает в *hasResultType значение false
3218     Выходит из ближайшего цикла или switch — break;
3219   Ветка SpvOpTypeTaskSequenceINTEL
3219     Записывает в *hasResult значение true
3219     Записывает в *hasResultType значение false
3219     Выходит из ближайшего цикла или switch — break;
3220   Ветка SpvOpSubgroupBlockPrefetchINTEL
3220     Записывает в *hasResult значение false
3220     Записывает в *hasResultType значение false
3220     Выходит из ближайшего цикла или switch — break;
3221   Ветка SpvOpSubgroup2DBlockLoadINTEL
3221     Записывает в *hasResult значение false
3221     Записывает в *hasResultType значение false
3221     Выходит из ближайшего цикла или switch — break;
3222   Ветка SpvOpSubgroup2DBlockLoadTransformINTEL
3222     Записывает в *hasResult значение false
3222     Записывает в *hasResultType значение false
3222     Выходит из ближайшего цикла или switch — break;
3223   Ветка SpvOpSubgroup2DBlockLoadTransposeINTEL
3223     Записывает в *hasResult значение false
3223     Записывает в *hasResultType значение false
3223     Выходит из ближайшего цикла или switch — break;
3224   Ветка SpvOpSubgroup2DBlockPrefetchINTEL
3224     Записывает в *hasResult значение false
3224     Записывает в *hasResultType значение false
3224     Выходит из ближайшего цикла или switch — break;
3225   Ветка SpvOpSubgroup2DBlockStoreINTEL
3225     Записывает в *hasResult значение false
3225     Записывает в *hasResultType значение false
3225     Выходит из ближайшего цикла или switch — break;
3226   Ветка SpvOpSubgroupMatrixMultiplyAccumulateINTEL
3226     Записывает в *hasResult значение true
3226     Записывает в *hasResultType значение true
3226     Выходит из ближайшего цикла или switch — break;
3227   Ветка SpvOpBitwiseFunctionINTEL
3227     Записывает в *hasResult значение true
3227     Записывает в *hasResultType значение true
3227     Выходит из ближайшего цикла или switch — break;
3228   Ветка SpvOpGroupIMulKHR
3228     Записывает в *hasResult значение true
3228     Записывает в *hasResultType значение true
3228     Выходит из ближайшего цикла или switch — break;
3229   Ветка SpvOpGroupFMulKHR
3229     Записывает в *hasResult значение true
3229     Записывает в *hasResultType значение true
3229     Выходит из ближайшего цикла или switch — break;
3230   Ветка SpvOpGroupBitwiseAndKHR
3230     Записывает в *hasResult значение true
3230     Записывает в *hasResultType значение true
3230     Выходит из ближайшего цикла или switch — break;
3231   Ветка SpvOpGroupBitwiseOrKHR
3231     Записывает в *hasResult значение true
3231     Записывает в *hasResultType значение true
3231     Выходит из ближайшего цикла или switch — break;
3232   Ветка SpvOpGroupBitwiseXorKHR
3232     Записывает в *hasResult значение true
3232     Записывает в *hasResultType значение true
3232     Выходит из ближайшего цикла или switch — break;
3233   Ветка SpvOpGroupLogicalAndKHR
3233     Записывает в *hasResult значение true
3233     Записывает в *hasResultType значение true
3233     Выходит из ближайшего цикла или switch — break;
3234   Ветка SpvOpGroupLogicalOrKHR
3234     Записывает в *hasResult значение true
3234     Записывает в *hasResultType значение true
3234     Выходит из ближайшего цикла или switch — break;
3235   Ветка SpvOpGroupLogicalXorKHR
3235     Записывает в *hasResult значение true
3235     Записывает в *hasResultType значение true
3235     Выходит из ближайшего цикла или switch — break;
3236   Ветка SpvOpRoundFToTF32INTEL
3236     Записывает в *hasResult значение true
3236     Записывает в *hasResultType значение true
3236     Выходит из ближайшего цикла или switch — break;
3237   Ветка SpvOpMaskedGatherINTEL
3237     Записывает в *hasResult значение true
3237     Записывает в *hasResultType значение true
3237     Выходит из ближайшего цикла или switch — break;
3238   Ветка SpvOpMaskedScatterINTEL
3238     Записывает в *hasResult значение false
3238     Записывает в *hasResultType значение false
3238     Выходит из ближайшего цикла или switch — break;
3239   Ветка SpvOpConvertHandleToImageINTEL
3239     Записывает в *hasResult значение true
3239     Записывает в *hasResultType значение true
3239     Выходит из ближайшего цикла или switch — break;
3240   Ветка SpvOpConvertHandleToSamplerINTEL
3240     Записывает в *hasResult значение true
3240     Записывает в *hasResultType значение true
3240     Выходит из ближайшего цикла или switch — break;
3241   Ветка SpvOpConvertHandleToSampledImageINTEL
3241     Записывает в *hasResult значение true
3241     Записывает в *hasResultType значение true
3241     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1936936"></a>

## SpvSourceLanguageToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3244 · function

```
const char * SpvSourceLanguageToString(SpvSourceLanguage value)
```

AST · строки 3244–3262

```
3245 Выбор ветви — switch (value)
3246   Ветка SpvSourceLanguageUnknown
3246     Возвращает "Unknown"
3247   Ветка SpvSourceLanguageESSL
3247     Возвращает "ESSL"
3248   Ветка SpvSourceLanguageGLSL
3248     Возвращает "GLSL"
3249   Ветка SpvSourceLanguageOpenCL_C
3249     Возвращает "OpenCL_C"
3250   Ветка SpvSourceLanguageOpenCL_CPP
3250     Возвращает "OpenCL_CPP"
3251   Ветка SpvSourceLanguageHLSL
3251     Возвращает "HLSL"
3252   Ветка SpvSourceLanguageCPP_for_OpenCL
3252     Возвращает "CPP_for_OpenCL"
3253   Ветка SpvSourceLanguageSYCL
3253     Возвращает "SYCL"
3254   Ветка SpvSourceLanguageHERO_C
3254     Возвращает "HERO_C"
3255   Ветка SpvSourceLanguageNZSL
3255     Возвращает "NZSL"
3256   Ветка SpvSourceLanguageWGSL
3256     Возвращает "WGSL"
3257   Ветка SpvSourceLanguageSlang
3257     Возвращает "Slang"
3258   Ветка SpvSourceLanguageZig
3258     Возвращает "Zig"
3259   Ветка SpvSourceLanguageRust
3259     Возвращает "Rust"
3260   Ветка default
3260     Возвращает "Unknown"
```

<a id="sym-1936937"></a>

## SpvExecutionModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3264 · function

```
const char * SpvExecutionModelToString(SpvExecutionModel value)
```

AST · строки 3264–3285

```
3265 Выбор ветви — switch (value)
3266   Ветка SpvExecutionModelVertex
3266     Возвращает "Vertex"
3267   Ветка SpvExecutionModelTessellationControl
3267     Возвращает "TessellationControl"
3268   Ветка SpvExecutionModelTessellationEvaluation
3268     Возвращает "TessellationEvaluation"
3269   Ветка SpvExecutionModelGeometry
3269     Возвращает "Geometry"
3270   Ветка SpvExecutionModelFragment
3270     Возвращает "Fragment"
3271   Ветка SpvExecutionModelGLCompute
3271     Возвращает "GLCompute"
3272   Ветка SpvExecutionModelKernel
3272     Возвращает "Kernel"
3273   Ветка SpvExecutionModelTaskNV
3273     Возвращает "TaskNV"
3274   Ветка SpvExecutionModelMeshNV
3274     Возвращает "MeshNV"
3275   Ветка SpvExecutionModelRayGenerationKHR
3275     Возвращает "RayGenerationKHR"
3276   Ветка SpvExecutionModelIntersectionKHR
3276     Возвращает "IntersectionKHR"
3277   Ветка SpvExecutionModelAnyHitKHR
3277     Возвращает "AnyHitKHR"
3278   Ветка SpvExecutionModelClosestHitKHR
3278     Возвращает "ClosestHitKHR"
3279   Ветка SpvExecutionModelMissKHR
3279     Возвращает "MissKHR"
3280   Ветка SpvExecutionModelCallableKHR
3280     Возвращает "CallableKHR"
3281   Ветка SpvExecutionModelTaskEXT
3281     Возвращает "TaskEXT"
3282   Ветка SpvExecutionModelMeshEXT
3282     Возвращает "MeshEXT"
3283   Ветка default
3283     Возвращает "Unknown"
```

<a id="sym-1936938"></a>

## SpvAddressingModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3287 · function

```
const char * SpvAddressingModelToString(SpvAddressingModel value)
```

AST · строки 3287–3295

```
3288 Выбор ветви — switch (value)
3289   Ветка SpvAddressingModelLogical
3289     Возвращает "Logical"
3290   Ветка SpvAddressingModelPhysical32
3290     Возвращает "Physical32"
3291   Ветка SpvAddressingModelPhysical64
3291     Возвращает "Physical64"
3292   Ветка SpvAddressingModelPhysicalStorageBuffer64
3292     Возвращает "PhysicalStorageBuffer64"
3293   Ветка default
3293     Возвращает "Unknown"
```

<a id="sym-1936939"></a>

## SpvMemoryModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3297 · function

```
const char * SpvMemoryModelToString(SpvMemoryModel value)
```

AST · строки 3297–3305

```
3298 Выбор ветви — switch (value)
3299   Ветка SpvMemoryModelSimple
3299     Возвращает "Simple"
3300   Ветка SpvMemoryModelGLSL450
3300     Возвращает "GLSL450"
3301   Ветка SpvMemoryModelOpenCL
3301     Возвращает "OpenCL"
3302   Ветка SpvMemoryModelVulkan
3302     Возвращает "Vulkan"
3303   Ветка default
3303     Возвращает "Unknown"
```

<a id="sym-1936940"></a>

## SpvExecutionModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3307 · function

```
const char * SpvExecutionModeToString(SpvExecutionMode value)
```

AST · строки 3307–3407

```
3308 Выбор ветви — switch (value)
3309   Ветка SpvExecutionModeInvocations
3309     Возвращает "Invocations"
3310   Ветка SpvExecutionModeSpacingEqual
3310     Возвращает "SpacingEqual"
3311   Ветка SpvExecutionModeSpacingFractionalEven
3311     Возвращает "SpacingFractionalEven"
3312   Ветка SpvExecutionModeSpacingFractionalOdd
3312     Возвращает "SpacingFractionalOdd"
3313   Ветка SpvExecutionModeVertexOrderCw
3313     Возвращает "VertexOrderCw"
3314   Ветка SpvExecutionModeVertexOrderCcw
3314     Возвращает "VertexOrderCcw"
3315   Ветка SpvExecutionModePixelCenterInteger
3315     Возвращает "PixelCenterInteger"
3316   Ветка SpvExecutionModeOriginUpperLeft
3316     Возвращает "OriginUpperLeft"
3317   Ветка SpvExecutionModeOriginLowerLeft
3317     Возвращает "OriginLowerLeft"
3318   Ветка SpvExecutionModeEarlyFragmentTests
3318     Возвращает "EarlyFragmentTests"
3319   Ветка SpvExecutionModePointMode
3319     Возвращает "PointMode"
3320   Ветка SpvExecutionModeXfb
3320     Возвращает "Xfb"
3321   Ветка SpvExecutionModeDepthReplacing
3321     Возвращает "DepthReplacing"
3322   Ветка SpvExecutionModeDepthGreater
3322     Возвращает "DepthGreater"
3323   Ветка SpvExecutionModeDepthLess
3323     Возвращает "DepthLess"
3324   Ветка SpvExecutionModeDepthUnchanged
3324     Возвращает "DepthUnchanged"
3325   Ветка SpvExecutionModeLocalSize
3325     Возвращает "LocalSize"
3326   Ветка SpvExecutionModeLocalSizeHint
3326     Возвращает "LocalSizeHint"
3327   Ветка SpvExecutionModeInputPoints
3327     Возвращает "InputPoints"
3328   Ветка SpvExecutionModeInputLines
3328     Возвращает "InputLines"
3329   Ветка SpvExecutionModeInputLinesAdjacency
3329     Возвращает "InputLinesAdjacency"
3330   Ветка SpvExecutionModeTriangles
3330     Возвращает "Triangles"
3331   Ветка SpvExecutionModeInputTrianglesAdjacency
3331     Возвращает "InputTrianglesAdjacency"
3332   Ветка SpvExecutionModeQuads
3332     Возвращает "Quads"
3333   Ветка SpvExecutionModeIsolines
3333     Возвращает "Isolines"
3334   Ветка SpvExecutionModeOutputVertices
3334     Возвращает "OutputVertices"
3335   Ветка SpvExecutionModeOutputPoints
3335     Возвращает "OutputPoints"
3336   Ветка SpvExecutionModeOutputLineStrip
3336     Возвращает "OutputLineStrip"
3337   Ветка SpvExecutionModeOutputTriangleStrip
3337     Возвращает "OutputTriangleStrip"
3338   Ветка SpvExecutionModeVecTypeHint
3338     Возвращает "VecTypeHint"
3339   Ветка SpvExecutionModeContractionOff
3339     Возвращает "ContractionOff"
3340   Ветка SpvExecutionModeInitializer
3340     Возвращает "Initializer"
3341   Ветка SpvExecutionModeFinalizer
3341     Возвращает "Finalizer"
3342   Ветка SpvExecutionModeSubgroupSize
3342     Возвращает "SubgroupSize"
3343   Ветка SpvExecutionModeSubgroupsPerWorkgroup
3343     Возвращает "SubgroupsPerWorkgroup"
3344   Ветка SpvExecutionModeSubgroupsPerWorkgroupId
3344     Возвращает "SubgroupsPerWorkgroupId"
3345   Ветка SpvExecutionModeLocalSizeId
3345     Возвращает "LocalSizeId"
3346   Ветка SpvExecutionModeLocalSizeHintId
3346     Возвращает "LocalSizeHintId"
3347   Ветка SpvExecutionModeNonCoherentColorAttachmentReadEXT
3347     Возвращает "NonCoherentColorAttachmentReadEXT"
3348   Ветка SpvExecutionModeNonCoherentDepthAttachmentReadEXT
3348     Возвращает "NonCoherentDepthAttachmentReadEXT"
3349   Ветка SpvExecutionModeNonCoherentStencilAttachmentReadEXT
3349     Возвращает "NonCoherentStencilAttachmentReadEXT"
3350   Ветка SpvExecutionModeSubgroupUniformControlFlowKHR
3350     Возвращает "SubgroupUniformControlFlowKHR"
3351   Ветка SpvExecutionModePostDepthCoverage
3351     Возвращает "PostDepthCoverage"
3352   Ветка SpvExecutionModeDenormPreserve
3352     Возвращает "DenormPreserve"
3353   Ветка SpvExecutionModeDenormFlushToZero
3353     Возвращает "DenormFlushToZero"
3354   Ветка SpvExecutionModeSignedZeroInfNanPreserve
3354     Возвращает "SignedZeroInfNanPreserve"
3355   Ветка SpvExecutionModeRoundingModeRTE
3355     Возвращает "RoundingModeRTE"
3356   Ветка SpvExecutionModeRoundingModeRTZ
3356     Возвращает "RoundingModeRTZ"
3357   Ветка SpvExecutionModeNonCoherentTileAttachmentReadQCOM
3357     Возвращает "NonCoherentTileAttachmentReadQCOM"
3358   Ветка SpvExecutionModeTileShadingRateQCOM
3358     Возвращает "TileShadingRateQCOM"
3359   Ветка SpvExecutionModeEarlyAndLateFragmentTestsAMD
3359     Возвращает "EarlyAndLateFragmentTestsAMD"
3360   Ветка SpvExecutionModeStencilRefReplacingEXT
3360     Возвращает "StencilRefReplacingEXT"
3361   Ветка SpvExecutionModeCoalescingAMDX
3361     Возвращает "CoalescingAMDX"
3362   Ветка SpvExecutionModeIsApiEntryAMDX
3362     Возвращает "IsApiEntryAMDX"
3363   Ветка SpvExecutionModeMaxNodeRecursionAMDX
3363     Возвращает "MaxNodeRecursionAMDX"
3364   Ветка SpvExecutionModeStaticNumWorkgroupsAMDX
3364     Возвращает "StaticNumWorkgroupsAMDX"
3365   Ветка SpvExecutionModeShaderIndexAMDX
3365     Возвращает "ShaderIndexAMDX"
3366   Ветка SpvExecutionModeMaxNumWorkgroupsAMDX
3366     Возвращает "MaxNumWorkgroupsAMDX"
3367   Ветка SpvExecutionModeStencilRefUnchangedFrontAMD
3367     Возвращает "StencilRefUnchangedFrontAMD"
3368   Ветка SpvExecutionModeStencilRefGreaterFrontAMD
3368     Возвращает "StencilRefGreaterFrontAMD"
3369   Ветка SpvExecutionModeStencilRefLessFrontAMD
3369     Возвращает "StencilRefLessFrontAMD"
3370   Ветка SpvExecutionModeStencilRefUnchangedBackAMD
3370     Возвращает "StencilRefUnchangedBackAMD"
3371   Ветка SpvExecutionModeStencilRefGreaterBackAMD
3371     Возвращает "StencilRefGreaterBackAMD"
3372   Ветка SpvExecutionModeStencilRefLessBackAMD
3372     Возвращает "StencilRefLessBackAMD"
3373   Ветка SpvExecutionModeQuadDerivativesKHR
3373     Возвращает "QuadDerivativesKHR"
3374   Ветка SpvExecutionModeRequireFullQuadsKHR
3374     Возвращает "RequireFullQuadsKHR"
3375   Ветка SpvExecutionModeSharesInputWithAMDX
3375     Возвращает "SharesInputWithAMDX"
3376   Ветка SpvExecutionModeOutputLinesEXT
3376     Возвращает "OutputLinesEXT"
3377   Ветка SpvExecutionModeOutputPrimitivesEXT
3377     Возвращает "OutputPrimitivesEXT"
3378   Ветка SpvExecutionModeDerivativeGroupQuadsKHR
3378     Возвращает "DerivativeGroupQuadsKHR"
3379   Ветка SpvExecutionModeDerivativeGroupLinearKHR
3379     Возвращает "DerivativeGroupLinearKHR"
3380   Ветка SpvExecutionModeOutputTrianglesEXT
3380     Возвращает "OutputTrianglesEXT"
3381   Ветка SpvExecutionModePixelInterlockOrderedEXT
3381     Возвращает "PixelInterlockOrderedEXT"
3382   Ветка SpvExecutionModePixelInterlockUnorderedEXT
3382     Возвращает "PixelInterlockUnorderedEXT"
3383   Ветка SpvExecutionModeSampleInterlockOrderedEXT
3383     Возвращает "SampleInterlockOrderedEXT"
3384   Ветка SpvExecutionModeSampleInterlockUnorderedEXT
3384     Возвращает "SampleInterlockUnorderedEXT"
3385   Ветка SpvExecutionModeShadingRateInterlockOrderedEXT
3385     Возвращает "ShadingRateInterlockOrderedEXT"
3386   Ветка SpvExecutionModeShadingRateInterlockUnorderedEXT
3386     Возвращает "ShadingRateInterlockUnorderedEXT"
3387   Ветка SpvExecutionModeSharedLocalMemorySizeINTEL
3387     Возвращает "SharedLocalMemorySizeINTEL"
3388   Ветка SpvExecutionModeRoundingModeRTPINTEL
3388     Возвращает "RoundingModeRTPINTEL"
3389   Ветка SpvExecutionModeRoundingModeRTNINTEL
3389     Возвращает "RoundingModeRTNINTEL"
3390   Ветка SpvExecutionModeFloatingPointModeALTINTEL
3390     Возвращает "FloatingPointModeALTINTEL"
3391   Ветка SpvExecutionModeFloatingPointModeIEEEINTEL
3391     Возвращает "FloatingPointModeIEEEINTEL"
3392   Ветка SpvExecutionModeMaxWorkgroupSizeINTEL
3392     Возвращает "MaxWorkgroupSizeINTEL"
3393   Ветка SpvExecutionModeMaxWorkDimINTEL
3393     Возвращает "MaxWorkDimINTEL"
3394   Ветка SpvExecutionModeNoGlobalOffsetINTEL
3394     Возвращает "NoGlobalOffsetINTEL"
3395   Ветка SpvExecutionModeNumSIMDWorkitemsINTEL
3395     Возвращает "NumSIMDWorkitemsINTEL"
3396   Ветка SpvExecutionModeSchedulerTargetFmaxMhzINTEL
3396     Возвращает "SchedulerTargetFmaxMhzINTEL"
3397   Ветка SpvExecutionModeMaximallyReconvergesKHR
3397     Возвращает "MaximallyReconvergesKHR"
3398   Ветка SpvExecutionModeFPFastMathDefault
3398     Возвращает "FPFastMathDefault"
3399   Ветка SpvExecutionModeStreamingInterfaceINTEL
3399     Возвращает "StreamingInterfaceINTEL"
3400   Ветка SpvExecutionModeRegisterMapInterfaceINTEL
3400     Возвращает "RegisterMapInterfaceINTEL"
3401   Ветка SpvExecutionModeNamedBarrierCountINTEL
3401     Возвращает "NamedBarrierCountINTEL"
3402   Ветка SpvExecutionModeMaximumRegistersINTEL
3402     Возвращает "MaximumRegistersINTEL"
3403   Ветка SpvExecutionModeMaximumRegistersIdINTEL
3403     Возвращает "MaximumRegistersIdINTEL"
3404   Ветка SpvExecutionModeNamedMaximumRegistersINTEL
3404     Возвращает "NamedMaximumRegistersINTEL"
3405   Ветка default
3405     Возвращает "Unknown"
```

<a id="sym-1936941"></a>

## SpvStorageClassToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3409 · function

```
const char * SpvStorageClassToString(SpvStorageClass value)
```

AST · строки 3409–3441

```
3410 Выбор ветви — switch (value)
3411   Ветка SpvStorageClassUniformConstant
3411     Возвращает "UniformConstant"
3412   Ветка SpvStorageClassInput
3412     Возвращает "Input"
3413   Ветка SpvStorageClassUniform
3413     Возвращает "Uniform"
3414   Ветка SpvStorageClassOutput
3414     Возвращает "Output"
3415   Ветка SpvStorageClassWorkgroup
3415     Возвращает "Workgroup"
3416   Ветка SpvStorageClassCrossWorkgroup
3416     Возвращает "CrossWorkgroup"
3417   Ветка SpvStorageClassPrivate
3417     Возвращает "Private"
3418   Ветка SpvStorageClassFunction
3418     Возвращает "Function"
3419   Ветка SpvStorageClassGeneric
3419     Возвращает "Generic"
3420   Ветка SpvStorageClassPushConstant
3420     Возвращает "PushConstant"
3421   Ветка SpvStorageClassAtomicCounter
3421     Возвращает "AtomicCounter"
3422   Ветка SpvStorageClassImage
3422     Возвращает "Image"
3423   Ветка SpvStorageClassStorageBuffer
3423     Возвращает "StorageBuffer"
3424   Ветка SpvStorageClassTileImageEXT
3424     Возвращает "TileImageEXT"
3425   Ветка SpvStorageClassTileAttachmentQCOM
3425     Возвращает "TileAttachmentQCOM"
3426   Ветка SpvStorageClassNodePayloadAMDX
3426     Возвращает "NodePayloadAMDX"
3427   Ветка SpvStorageClassCallableDataKHR
3427     Возвращает "CallableDataKHR"
3428   Ветка SpvStorageClassIncomingCallableDataKHR
3428     Возвращает "IncomingCallableDataKHR"
3429   Ветка SpvStorageClassRayPayloadKHR
3429     Возвращает "RayPayloadKHR"
3430   Ветка SpvStorageClassHitAttributeKHR
3430     Возвращает "HitAttributeKHR"
3431   Ветка SpvStorageClassIncomingRayPayloadKHR
3431     Возвращает "IncomingRayPayloadKHR"
3432   Ветка SpvStorageClassShaderRecordBufferKHR
3432     Возвращает "ShaderRecordBufferKHR"
3433   Ветка SpvStorageClassPhysicalStorageBuffer
3433     Возвращает "PhysicalStorageBuffer"
3434   Ветка SpvStorageClassHitObjectAttributeNV
3434     Возвращает "HitObjectAttributeNV"
3435   Ветка SpvStorageClassTaskPayloadWorkgroupEXT
3435     Возвращает "TaskPayloadWorkgroupEXT"
3436   Ветка SpvStorageClassCodeSectionINTEL
3436     Возвращает "CodeSectionINTEL"
3437   Ветка SpvStorageClassDeviceOnlyINTEL
3437     Возвращает "DeviceOnlyINTEL"
3438   Ветка SpvStorageClassHostOnlyINTEL
3438     Возвращает "HostOnlyINTEL"
3439   Ветка default
3439     Возвращает "Unknown"
```

<a id="sym-1936942"></a>

## SpvDimToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3443 · function

```
const char * SpvDimToString(SpvDim value)
```

AST · строки 3443–3455

```
3444 Выбор ветви — switch (value)
3445   Ветка SpvDim1D
3445     Возвращает "1D"
3446   Ветка SpvDim2D
3446     Возвращает "2D"
3447   Ветка SpvDim3D
3447     Возвращает "3D"
3448   Ветка SpvDimCube
3448     Возвращает "Cube"
3449   Ветка SpvDimRect
3449     Возвращает "Rect"
3450   Ветка SpvDimBuffer
3450     Возвращает "Buffer"
3451   Ветка SpvDimSubpassData
3451     Возвращает "SubpassData"
3452   Ветка SpvDimTileImageDataEXT
3452     Возвращает "TileImageDataEXT"
3453   Ветка default
3453     Возвращает "Unknown"
```

<a id="sym-1936943"></a>

## SpvSamplerAddressingModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3457 · function

```
const char * SpvSamplerAddressingModeToString(SpvSamplerAddressingMode value)
```

AST · строки 3457–3466

```
3458 Выбор ветви — switch (value)
3459   Ветка SpvSamplerAddressingModeNone
3459     Возвращает "None"
3460   Ветка SpvSamplerAddressingModeClampToEdge
3460     Возвращает "ClampToEdge"
3461   Ветка SpvSamplerAddressingModeClamp
3461     Возвращает "Clamp"
3462   Ветка SpvSamplerAddressingModeRepeat
3462     Возвращает "Repeat"
3463   Ветка SpvSamplerAddressingModeRepeatMirrored
3463     Возвращает "RepeatMirrored"
3464   Ветка default
3464     Возвращает "Unknown"
```

<a id="sym-1936944"></a>

## SpvSamplerFilterModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3468 · function

```
const char * SpvSamplerFilterModeToString(SpvSamplerFilterMode value)
```

AST · строки 3468–3474

```
3469 Выбор ветви — switch (value)
3470   Ветка SpvSamplerFilterModeNearest
3470     Возвращает "Nearest"
3471   Ветка SpvSamplerFilterModeLinear
3471     Возвращает "Linear"
3472   Ветка default
3472     Возвращает "Unknown"
```

<a id="sym-1936945"></a>

## SpvImageFormatToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3476 · function

```
const char * SpvImageFormatToString(SpvImageFormat value)
```

AST · строки 3476–3522

```
3477 Выбор ветви — switch (value)
3478   Ветка SpvImageFormatUnknown
3478     Возвращает "Unknown"
3479   Ветка SpvImageFormatRgba32f
3479     Возвращает "Rgba32f"
3480   Ветка SpvImageFormatRgba16f
3480     Возвращает "Rgba16f"
3481   Ветка SpvImageFormatR32f
3481     Возвращает "R32f"
3482   Ветка SpvImageFormatRgba8
3482     Возвращает "Rgba8"
3483   Ветка SpvImageFormatRgba8Snorm
3483     Возвращает "Rgba8Snorm"
3484   Ветка SpvImageFormatRg32f
3484     Возвращает "Rg32f"
3485   Ветка SpvImageFormatRg16f
3485     Возвращает "Rg16f"
3486   Ветка SpvImageFormatR11fG11fB10f
3486     Возвращает "R11fG11fB10f"
3487   Ветка SpvImageFormatR16f
3487     Возвращает "R16f"
3488   Ветка SpvImageFormatRgba16
3488     Возвращает "Rgba16"
3489   Ветка SpvImageFormatRgb10A2
3489     Возвращает "Rgb10A2"
3490   Ветка SpvImageFormatRg16
3490     Возвращает "Rg16"
3491   Ветка SpvImageFormatRg8
3491     Возвращает "Rg8"
3492   Ветка SpvImageFormatR16
3492     Возвращает "R16"
3493   Ветка SpvImageFormatR8
3493     Возвращает "R8"
3494   Ветка SpvImageFormatRgba16Snorm
3494     Возвращает "Rgba16Snorm"
3495   Ветка SpvImageFormatRg16Snorm
3495     Возвращает "Rg16Snorm"
3496   Ветка SpvImageFormatRg8Snorm
3496     Возвращает "Rg8Snorm"
3497   Ветка SpvImageFormatR16Snorm
3497     Возвращает "R16Snorm"
3498   Ветка SpvImageFormatR8Snorm
3498     Возвращает "R8Snorm"
3499   Ветка SpvImageFormatRgba32i
3499     Возвращает "Rgba32i"
3500   Ветка SpvImageFormatRgba16i
3500     Возвращает "Rgba16i"
3501   Ветка SpvImageFormatRgba8i
3501     Возвращает "Rgba8i"
3502   Ветка SpvImageFormatR32i
3502     Возвращает "R32i"
3503   Ветка SpvImageFormatRg32i
3503     Возвращает "Rg32i"
3504   Ветка SpvImageFormatRg16i
3504     Возвращает "Rg16i"
3505   Ветка SpvImageFormatRg8i
3505     Возвращает "Rg8i"
3506   Ветка SpvImageFormatR16i
3506     Возвращает "R16i"
3507   Ветка SpvImageFormatR8i
3507     Возвращает "R8i"
3508   Ветка SpvImageFormatRgba32ui
3508     Возвращает "Rgba32ui"
3509   Ветка SpvImageFormatRgba16ui
3509     Возвращает "Rgba16ui"
3510   Ветка SpvImageFormatRgba8ui
3510     Возвращает "Rgba8ui"
3511   Ветка SpvImageFormatR32ui
3511     Возвращает "R32ui"
3512   Ветка SpvImageFormatRgb10a2ui
3512     Возвращает "Rgb10a2ui"
3513   Ветка SpvImageFormatRg32ui
3513     Возвращает "Rg32ui"
3514   Ветка SpvImageFormatRg16ui
3514     Возвращает "Rg16ui"
3515   Ветка SpvImageFormatRg8ui
3515     Возвращает "Rg8ui"
3516   Ветка SpvImageFormatR16ui
3516     Возвращает "R16ui"
3517   Ветка SpvImageFormatR8ui
3517     Возвращает "R8ui"
3518   Ветка SpvImageFormatR64ui
3518     Возвращает "R64ui"
3519   Ветка SpvImageFormatR64i
3519     Возвращает "R64i"
3520   Ветка default
3520     Возвращает "Unknown"
```

<a id="sym-1936946"></a>

## SpvImageChannelOrderToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3524 · function

```
const char * SpvImageChannelOrderToString(SpvImageChannelOrder value)
```

AST · строки 3524–3548

```
3525 Выбор ветви — switch (value)
3526   Ветка SpvImageChannelOrderR
3526     Возвращает "R"
3527   Ветка SpvImageChannelOrderA
3527     Возвращает "A"
3528   Ветка SpvImageChannelOrderRG
3528     Возвращает "RG"
3529   Ветка SpvImageChannelOrderRA
3529     Возвращает "RA"
3530   Ветка SpvImageChannelOrderRGB
3530     Возвращает "RGB"
3531   Ветка SpvImageChannelOrderRGBA
3531     Возвращает "RGBA"
3532   Ветка SpvImageChannelOrderBGRA
3532     Возвращает "BGRA"
3533   Ветка SpvImageChannelOrderARGB
3533     Возвращает "ARGB"
3534   Ветка SpvImageChannelOrderIntensity
3534     Возвращает "Intensity"
3535   Ветка SpvImageChannelOrderLuminance
3535     Возвращает "Luminance"
3536   Ветка SpvImageChannelOrderRx
3536     Возвращает "Rx"
3537   Ветка SpvImageChannelOrderRGx
3537     Возвращает "RGx"
3538   Ветка SpvImageChannelOrderRGBx
3538     Возвращает "RGBx"
3539   Ветка SpvImageChannelOrderDepth
3539     Возвращает "Depth"
3540   Ветка SpvImageChannelOrderDepthStencil
3540     Возвращает "DepthStencil"
3541   Ветка SpvImageChannelOrdersRGB
3541     Возвращает "sRGB"
3542   Ветка SpvImageChannelOrdersRGBx
3542     Возвращает "sRGBx"
3543   Ветка SpvImageChannelOrdersRGBA
3543     Возвращает "sRGBA"
3544   Ветка SpvImageChannelOrdersBGRA
3544     Возвращает "sBGRA"
3545   Ветка SpvImageChannelOrderABGR
3545     Возвращает "ABGR"
3546   Ветка default
3546     Возвращает "Unknown"
```

<a id="sym-1936947"></a>

## SpvImageChannelDataTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3550 · function

```
const char * SpvImageChannelDataTypeToString(SpvImageChannelDataType value)
```

AST · строки 3550–3580

```
3551 Выбор ветви — switch (value)
3552   Ветка SpvImageChannelDataTypeSnormInt8
3552     Возвращает "SnormInt8"
3553   Ветка SpvImageChannelDataTypeSnormInt16
3553     Возвращает "SnormInt16"
3554   Ветка SpvImageChannelDataTypeUnormInt8
3554     Возвращает "UnormInt8"
3555   Ветка SpvImageChannelDataTypeUnormInt16
3555     Возвращает "UnormInt16"
3556   Ветка SpvImageChannelDataTypeUnormShort565
3556     Возвращает "UnormShort565"
3557   Ветка SpvImageChannelDataTypeUnormShort555
3557     Возвращает "UnormShort555"
3558   Ветка SpvImageChannelDataTypeUnormInt101010
3558     Возвращает "UnormInt101010"
3559   Ветка SpvImageChannelDataTypeSignedInt8
3559     Возвращает "SignedInt8"
3560   Ветка SpvImageChannelDataTypeSignedInt16
3560     Возвращает "SignedInt16"
3561   Ветка SpvImageChannelDataTypeSignedInt32
3561     Возвращает "SignedInt32"
3562   Ветка SpvImageChannelDataTypeUnsignedInt8
3562     Возвращает "UnsignedInt8"
3563   Ветка SpvImageChannelDataTypeUnsignedInt16
3563     Возвращает "UnsignedInt16"
3564   Ветка SpvImageChannelDataTypeUnsignedInt32
3564     Возвращает "UnsignedInt32"
3565   Ветка SpvImageChannelDataTypeHalfFloat
3565     Возвращает "HalfFloat"
3566   Ветка SpvImageChannelDataTypeFloat
3566     Возвращает "Float"
3567   Ветка SpvImageChannelDataTypeUnormInt24
3567     Возвращает "UnormInt24"
3568   Ветка SpvImageChannelDataTypeUnormInt101010_2
3568     Возвращает "UnormInt101010_2"
3569   Ветка SpvImageChannelDataTypeUnormInt10X6EXT
3569     Возвращает "UnormInt10X6EXT"
3570   Ветка SpvImageChannelDataTypeUnsignedIntRaw10EXT
3570     Возвращает "UnsignedIntRaw10EXT"
3571   Ветка SpvImageChannelDataTypeUnsignedIntRaw12EXT
3571     Возвращает "UnsignedIntRaw12EXT"
3572   Ветка SpvImageChannelDataTypeUnormInt2_101010EXT
3572     Возвращает "UnormInt2_101010EXT"
3573   Ветка SpvImageChannelDataTypeUnsignedInt10X6EXT
3573     Возвращает "UnsignedInt10X6EXT"
3574   Ветка SpvImageChannelDataTypeUnsignedInt12X4EXT
3574     Возвращает "UnsignedInt12X4EXT"
3575   Ветка SpvImageChannelDataTypeUnsignedInt14X2EXT
3575     Возвращает "UnsignedInt14X2EXT"
3576   Ветка SpvImageChannelDataTypeUnormInt12X4EXT
3576     Возвращает "UnormInt12X4EXT"
3577   Ветка SpvImageChannelDataTypeUnormInt14X2EXT
3577     Возвращает "UnormInt14X2EXT"
3578   Ветка default
3578     Возвращает "Unknown"
```

<a id="sym-1936948"></a>

## SpvFPRoundingModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3582 · function

```
const char * SpvFPRoundingModeToString(SpvFPRoundingMode value)
```

AST · строки 3582–3590

```
3583 Выбор ветви — switch (value)
3584   Ветка SpvFPRoundingModeRTE
3584     Возвращает "RTE"
3585   Ветка SpvFPRoundingModeRTZ
3585     Возвращает "RTZ"
3586   Ветка SpvFPRoundingModeRTP
3586     Возвращает "RTP"
3587   Ветка SpvFPRoundingModeRTN
3587     Возвращает "RTN"
3588   Ветка default
3588     Возвращает "Unknown"
```

<a id="sym-1936949"></a>

## SpvLinkageTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3592 · function

```
const char * SpvLinkageTypeToString(SpvLinkageType value)
```

AST · строки 3592–3599

```
3593 Выбор ветви — switch (value)
3594   Ветка SpvLinkageTypeExport
3594     Возвращает "Export"
3595   Ветка SpvLinkageTypeImport
3595     Возвращает "Import"
3596   Ветка SpvLinkageTypeLinkOnceODR
3596     Возвращает "LinkOnceODR"
3597   Ветка default
3597     Возвращает "Unknown"
```

<a id="sym-1936950"></a>

## SpvAccessQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3601 · function

```
const char * SpvAccessQualifierToString(SpvAccessQualifier value)
```

AST · строки 3601–3608

```
3602 Выбор ветви — switch (value)
3603   Ветка SpvAccessQualifierReadOnly
3603     Возвращает "ReadOnly"
3604   Ветка SpvAccessQualifierWriteOnly
3604     Возвращает "WriteOnly"
3605   Ветка SpvAccessQualifierReadWrite
3605     Возвращает "ReadWrite"
3606   Ветка default
3606     Возвращает "Unknown"
```

<a id="sym-1936951"></a>

## SpvFunctionParameterAttributeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3610 · function

```
const char * SpvFunctionParameterAttributeToString(SpvFunctionParameterAttribute value)
```

AST · строки 3610–3623

```
3611 Выбор ветви — switch (value)
3612   Ветка SpvFunctionParameterAttributeZext
3612     Возвращает "Zext"
3613   Ветка SpvFunctionParameterAttributeSext
3613     Возвращает "Sext"
3614   Ветка SpvFunctionParameterAttributeByVal
3614     Возвращает "ByVal"
3615   Ветка SpvFunctionParameterAttributeSret
3615     Возвращает "Sret"
3616   Ветка SpvFunctionParameterAttributeNoAlias
3616     Возвращает "NoAlias"
3617   Ветка SpvFunctionParameterAttributeNoCapture
3617     Возвращает "NoCapture"
3618   Ветка SpvFunctionParameterAttributeNoWrite
3618     Возвращает "NoWrite"
3619   Ветка SpvFunctionParameterAttributeNoReadWrite
3619     Возвращает "NoReadWrite"
3620   Ветка SpvFunctionParameterAttributeRuntimeAlignedINTEL
3620     Возвращает "RuntimeAlignedINTEL"
3621   Ветка default
3621     Возвращает "Unknown"
```

<a id="sym-1936952"></a>

## SpvDecorationToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3625 · function

```
const char * SpvDecorationToString(SpvDecoration value)
```

AST · строки 3625–3772

```
3626 Выбор ветви — switch (value)
3627   Ветка SpvDecorationRelaxedPrecision
3627     Возвращает "RelaxedPrecision"
3628   Ветка SpvDecorationSpecId
3628     Возвращает "SpecId"
3629   Ветка SpvDecorationBlock
3629     Возвращает "Block"
3630   Ветка SpvDecorationBufferBlock
3630     Возвращает "BufferBlock"
3631   Ветка SpvDecorationRowMajor
3631     Возвращает "RowMajor"
3632   Ветка SpvDecorationColMajor
3632     Возвращает "ColMajor"
3633   Ветка SpvDecorationArrayStride
3633     Возвращает "ArrayStride"
3634   Ветка SpvDecorationMatrixStride
3634     Возвращает "MatrixStride"
3635   Ветка SpvDecorationGLSLShared
3635     Возвращает "GLSLShared"
3636   Ветка SpvDecorationGLSLPacked
3636     Возвращает "GLSLPacked"
3637   Ветка SpvDecorationCPacked
3637     Возвращает "CPacked"
3638   Ветка SpvDecorationBuiltIn
3638     Возвращает "BuiltIn"
3639   Ветка SpvDecorationNoPerspective
3639     Возвращает "NoPerspective"
3640   Ветка SpvDecorationFlat
3640     Возвращает "Flat"
3641   Ветка SpvDecorationPatch
3641     Возвращает "Patch"
3642   Ветка SpvDecorationCentroid
3642     Возвращает "Centroid"
3643   Ветка SpvDecorationSample
3643     Возвращает "Sample"
3644   Ветка SpvDecorationInvariant
3644     Возвращает "Invariant"
3645   Ветка SpvDecorationRestrict
3645     Возвращает "Restrict"
3646   Ветка SpvDecorationAliased
3646     Возвращает "Aliased"
3647   Ветка SpvDecorationVolatile
3647     Возвращает "Volatile"
3648   Ветка SpvDecorationConstant
3648     Возвращает "Constant"
3649   Ветка SpvDecorationCoherent
3649     Возвращает "Coherent"
3650   Ветка SpvDecorationNonWritable
3650     Возвращает "NonWritable"
3651   Ветка SpvDecorationNonReadable
3651     Возвращает "NonReadable"
3652   Ветка SpvDecorationUniform
3652     Возвращает "Uniform"
3653   Ветка SpvDecorationUniformId
3653     Возвращает "UniformId"
3654   Ветка SpvDecorationSaturatedConversion
3654     Возвращает "SaturatedConversion"
3655   Ветка SpvDecorationStream
3655     Возвращает "Stream"
3656   Ветка SpvDecorationLocation
3656     Возвращает "Location"
3657   Ветка SpvDecorationComponent
3657     Возвращает "Component"
3658   Ветка SpvDecorationIndex
3658     Возвращает "Index"
3659   Ветка SpvDecorationBinding
3659     Возвращает "Binding"
3660   Ветка SpvDecorationDescriptorSet
3660     Возвращает "DescriptorSet"
3661   Ветка SpvDecorationOffset
3661     Возвращает "Offset"
3662   Ветка SpvDecorationXfbBuffer
3662     Возвращает "XfbBuffer"
3663   Ветка SpvDecorationXfbStride
3663     Возвращает "XfbStride"
3664   Ветка SpvDecorationFuncParamAttr
3664     Возвращает "FuncParamAttr"
3665   Ветка SpvDecorationFPRoundingMode
3665     Возвращает "FPRoundingMode"
3666   Ветка SpvDecorationFPFastMathMode
3666     Возвращает "FPFastMathMode"
3667   Ветка SpvDecorationLinkageAttributes
3667     Возвращает "LinkageAttributes"
3668   Ветка SpvDecorationNoContraction
3668     Возвращает "NoContraction"
3669   Ветка SpvDecorationInputAttachmentIndex
3669     Возвращает "InputAttachmentIndex"
3670   Ветка SpvDecorationAlignment
3670     Возвращает "Alignment"
3671   Ветка SpvDecorationMaxByteOffset
3671     Возвращает "MaxByteOffset"
3672   Ветка SpvDecorationAlignmentId
3672     Возвращает "AlignmentId"
3673   Ветка SpvDecorationMaxByteOffsetId
3673     Возвращает "MaxByteOffsetId"
3674   Ветка SpvDecorationSaturatedToLargestFloat8NormalConversionEXT
3674     Возвращает "SaturatedToLargestFloat8NormalConversionEXT"
3675   Ветка SpvDecorationNoSignedWrap
3675     Возвращает "NoSignedWrap"
3676   Ветка SpvDecorationNoUnsignedWrap
3676     Возвращает "NoUnsignedWrap"
3677   Ветка SpvDecorationWeightTextureQCOM
3677     Возвращает "WeightTextureQCOM"
3678   Ветка SpvDecorationBlockMatchTextureQCOM
3678     Возвращает "BlockMatchTextureQCOM"
3679   Ветка SpvDecorationBlockMatchSamplerQCOM
3679     Возвращает "BlockMatchSamplerQCOM"
3680   Ветка SpvDecorationExplicitInterpAMD
3680     Возвращает "ExplicitInterpAMD"
3681   Ветка SpvDecorationNodeSharesPayloadLimitsWithAMDX
3681     Возвращает "NodeSharesPayloadLimitsWithAMDX"
3682   Ветка SpvDecorationNodeMaxPayloadsAMDX
3682     Возвращает "NodeMaxPayloadsAMDX"
3683   Ветка SpvDecorationTrackFinishWritingAMDX
3683     Возвращает "TrackFinishWritingAMDX"
3684   Ветка SpvDecorationPayloadNodeNameAMDX
3684     Возвращает "PayloadNodeNameAMDX"
3685   Ветка SpvDecorationPayloadNodeBaseIndexAMDX
3685     Возвращает "PayloadNodeBaseIndexAMDX"
3686   Ветка SpvDecorationPayloadNodeSparseArrayAMDX
3686     Возвращает "PayloadNodeSparseArrayAMDX"
3687   Ветка SpvDecorationPayloadNodeArraySizeAMDX
3687     Возвращает "PayloadNodeArraySizeAMDX"
3688   Ветка SpvDecorationPayloadDispatchIndirectAMDX
3688     Возвращает "PayloadDispatchIndirectAMDX"
3689   Ветка SpvDecorationOverrideCoverageNV
3689     Возвращает "OverrideCoverageNV"
3690   Ветка SpvDecorationPassthroughNV
3690     Возвращает "PassthroughNV"
3691   Ветка SpvDecorationViewportRelativeNV
3691     Возвращает "ViewportRelativeNV"
3692   Ветка SpvDecorationSecondaryViewportRelativeNV
3692     Возвращает "SecondaryViewportRelativeNV"
3693   Ветка SpvDecorationPerPrimitiveEXT
3693     Возвращает "PerPrimitiveEXT"
3694   Ветка SpvDecorationPerViewNV
3694     Возвращает "PerViewNV"
3695   Ветка SpvDecorationPerTaskNV
3695     Возвращает "PerTaskNV"
3696   Ветка SpvDecorationPerVertexKHR
3696     Возвращает "PerVertexKHR"
3697   Ветка SpvDecorationNonUniform
3697     Возвращает "NonUniform"
3698   Ветка SpvDecorationRestrictPointer
3698     Возвращает "RestrictPointer"
3699   Ветка SpvDecorationAliasedPointer
3699     Возвращает "AliasedPointer"
3700   Ветка SpvDecorationHitObjectShaderRecordBufferNV
3700     Возвращает "HitObjectShaderRecordBufferNV"
3701   Ветка SpvDecorationBindlessSamplerNV
3701     Возвращает "BindlessSamplerNV"
3702   Ветка SpvDecorationBindlessImageNV
3702     Возвращает "BindlessImageNV"
3703   Ветка SpvDecorationBoundSamplerNV
3703     Возвращает "BoundSamplerNV"
3704   Ветка SpvDecorationBoundImageNV
3704     Возвращает "BoundImageNV"
3705   Ветка SpvDecorationSIMTCallINTEL
3705     Возвращает "SIMTCallINTEL"
3706   Ветка SpvDecorationReferencedIndirectlyINTEL
3706     Возвращает "ReferencedIndirectlyINTEL"
3707   Ветка SpvDecorationClobberINTEL
3707     Возвращает "ClobberINTEL"
3708   Ветка SpvDecorationSideEffectsINTEL
3708     Возвращает "SideEffectsINTEL"
3709   Ветка SpvDecorationVectorComputeVariableINTEL
3709     Возвращает "VectorComputeVariableINTEL"
3710   Ветка SpvDecorationFuncParamIOKindINTEL
3710     Возвращает "FuncParamIOKindINTEL"
3711   Ветка SpvDecorationVectorComputeFunctionINTEL
3711     Возвращает "VectorComputeFunctionINTEL"
3712   Ветка SpvDecorationStackCallINTEL
3712     Возвращает "StackCallINTEL"
3713   Ветка SpvDecorationGlobalVariableOffsetINTEL
3713     Возвращает "GlobalVariableOffsetINTEL"
3714   Ветка SpvDecorationCounterBuffer
3714     Возвращает "CounterBuffer"
3715   Ветка SpvDecorationHlslSemanticGOOGLE
3715     Возвращает "HlslSemanticGOOGLE"
3716   Ветка SpvDecorationUserTypeGOOGLE
3716     Возвращает "UserTypeGOOGLE"
3717   Ветка SpvDecorationFunctionRoundingModeINTEL
3717     Возвращает "FunctionRoundingModeINTEL"
3718   Ветка SpvDecorationFunctionDenormModeINTEL
3718     Возвращает "FunctionDenormModeINTEL"
3719   Ветка SpvDecorationRegisterINTEL
3719     Возвращает "RegisterINTEL"
3720   Ветка SpvDecorationMemoryINTEL
3720     Возвращает "MemoryINTEL"
3721   Ветка SpvDecorationNumbanksINTEL
3721     Возвращает "NumbanksINTEL"
3722   Ветка SpvDecorationBankwidthINTEL
3722     Возвращает "BankwidthINTEL"
3723   Ветка SpvDecorationMaxPrivateCopiesINTEL
3723     Возвращает "MaxPrivateCopiesINTEL"
3724   Ветка SpvDecorationSinglepumpINTEL
3724     Возвращает "SinglepumpINTEL"
3725   Ветка SpvDecorationDoublepumpINTEL
3725     Возвращает "DoublepumpINTEL"
3726   Ветка SpvDecorationMaxReplicatesINTEL
3726     Возвращает "MaxReplicatesINTEL"
3727   Ветка SpvDecorationSimpleDualPortINTEL
3727     Возвращает "SimpleDualPortINTEL"
3728   Ветка SpvDecorationMergeINTEL
3728     Возвращает "MergeINTEL"
3729   Ветка SpvDecorationBankBitsINTEL
3729     Возвращает "BankBitsINTEL"
3730   Ветка SpvDecorationForcePow2DepthINTEL
3730     Возвращает "ForcePow2DepthINTEL"
3731   Ветка SpvDecorationStridesizeINTEL
3731     Возвращает "StridesizeINTEL"
3732   Ветка SpvDecorationWordsizeINTEL
3732     Возвращает "WordsizeINTEL"
3733   Ветка SpvDecorationTrueDualPortINTEL
3733     Возвращает "TrueDualPortINTEL"
3734   Ветка SpvDecorationBurstCoalesceINTEL
3734     Возвращает "BurstCoalesceINTEL"
3735   Ветка SpvDecorationCacheSizeINTEL
3735     Возвращает "CacheSizeINTEL"
3736   Ветка SpvDecorationDontStaticallyCoalesceINTEL
3736     Возвращает "DontStaticallyCoalesceINTEL"
3737   Ветка SpvDecorationPrefetchINTEL
3737     Возвращает "PrefetchINTEL"
3738   Ветка SpvDecorationStallEnableINTEL
3738     Возвращает "StallEnableINTEL"
3739   Ветка SpvDecorationFuseLoopsInFunctionINTEL
3739     Возвращает "FuseLoopsInFunctionINTEL"
3740   Ветка SpvDecorationMathOpDSPModeINTEL
3740     Возвращает "MathOpDSPModeINTEL"
3741   Ветка SpvDecorationAliasScopeINTEL
3741     Возвращает "AliasScopeINTEL"
3742   Ветка SpvDecorationNoAliasINTEL
3742     Возвращает "NoAliasINTEL"
3743   Ветка SpvDecorationInitiationIntervalINTEL
3743     Возвращает "InitiationIntervalINTEL"
3744   Ветка SpvDecorationMaxConcurrencyINTEL
3744     Возвращает "MaxConcurrencyINTEL"
3745   Ветка SpvDecorationPipelineEnableINTEL
3745     Возвращает "PipelineEnableINTEL"
3746   Ветка SpvDecorationBufferLocationINTEL
3746     Возвращает "BufferLocationINTEL"
3747   Ветка SpvDecorationIOPipeStorageINTEL
3747     Возвращает "IOPipeStorageINTEL"
3748   Ветка SpvDecorationFunctionFloatingPointModeINTEL
3748     Возвращает "FunctionFloatingPointModeINTEL"
3749   Ветка SpvDecorationSingleElementVectorINTEL
3749     Возвращает "SingleElementVectorINTEL"
3750   Ветка SpvDecorationVectorComputeCallableFunctionINTEL
3750     Возвращает "VectorComputeCallableFunctionINTEL"
3751   Ветка SpvDecorationMediaBlockIOINTEL
3751     Возвращает "MediaBlockIOINTEL"
3752   Ветка SpvDecorationStallFreeINTEL
3752     Возвращает "StallFreeINTEL"
3753   Ветка SpvDecorationFPMaxErrorDecorationINTEL
3753     Возвращает "FPMaxErrorDecorationINTEL"
3754   Ветка SpvDecorationLatencyControlLabelINTEL
3754     Возвращает "LatencyControlLabelINTEL"
3755   Ветка SpvDecorationLatencyControlConstraintINTEL
3755     Возвращает "LatencyControlConstraintINTEL"
3756   Ветка SpvDecorationConduitKernelArgumentINTEL
3756     Возвращает "ConduitKernelArgumentINTEL"
3757   Ветка SpvDecorationRegisterMapKernelArgumentINTEL
3757     Возвращает "RegisterMapKernelArgumentINTEL"
3758   Ветка SpvDecorationMMHostInterfaceAddressWidthINTEL
3758     Возвращает "MMHostInterfaceAddressWidthINTEL"
3759   Ветка SpvDecorationMMHostInterfaceDataWidthINTEL
3759     Возвращает "MMHostInterfaceDataWidthINTEL"
3760   Ветка SpvDecorationMMHostInterfaceLatencyINTEL
3760     Возвращает "MMHostInterfaceLatencyINTEL"
3761   Ветка SpvDecorationMMHostInterfaceReadWriteModeINTEL
3761     Возвращает "MMHostInterfaceReadWriteModeINTEL"
3762   Ветка SpvDecorationMMHostInterfaceMaxBurstINTEL
3762     Возвращает "MMHostInterfaceMaxBurstINTEL"
3763   Ветка SpvDecorationMMHostInterfaceWaitRequestINTEL
3763     Возвращает "MMHostInterfaceWaitRequestINTEL"
3764   Ветка SpvDecorationStableKernelArgumentINTEL
3764     Возвращает "StableKernelArgumentINTEL"
3765   Ветка SpvDecorationHostAccessINTEL
3765     Возвращает "HostAccessINTEL"
3766   Ветка SpvDecorationInitModeINTEL
3766     Возвращает "InitModeINTEL"
3767   Ветка SpvDecorationImplementInRegisterMapINTEL
3767     Возвращает "ImplementInRegisterMapINTEL"
3768   Ветка SpvDecorationCacheControlLoadINTEL
3768     Возвращает "CacheControlLoadINTEL"
3769   Ветка SpvDecorationCacheControlStoreINTEL
3769     Возвращает "CacheControlStoreINTEL"
3770   Ветка default
3770     Возвращает "Unknown"
```

<a id="sym-1936953"></a>

## SpvBuiltInToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3774 · function

```
const char * SpvBuiltInToString(SpvBuiltIn value)
```

AST · строки 3774–3904

```
3775 Выбор ветви — switch (value)
3776   Ветка SpvBuiltInPosition
3776     Возвращает "Position"
3777   Ветка SpvBuiltInPointSize
3777     Возвращает "PointSize"
3778   Ветка SpvBuiltInClipDistance
3778     Возвращает "ClipDistance"
3779   Ветка SpvBuiltInCullDistance
3779     Возвращает "CullDistance"
3780   Ветка SpvBuiltInVertexId
3780     Возвращает "VertexId"
3781   Ветка SpvBuiltInInstanceId
3781     Возвращает "InstanceId"
3782   Ветка SpvBuiltInPrimitiveId
3782     Возвращает "PrimitiveId"
3783   Ветка SpvBuiltInInvocationId
3783     Возвращает "InvocationId"
3784   Ветка SpvBuiltInLayer
3784     Возвращает "Layer"
3785   Ветка SpvBuiltInViewportIndex
3785     Возвращает "ViewportIndex"
3786   Ветка SpvBuiltInTessLevelOuter
3786     Возвращает "TessLevelOuter"
3787   Ветка SpvBuiltInTessLevelInner
3787     Возвращает "TessLevelInner"
3788   Ветка SpvBuiltInTessCoord
3788     Возвращает "TessCoord"
3789   Ветка SpvBuiltInPatchVertices
3789     Возвращает "PatchVertices"
3790   Ветка SpvBuiltInFragCoord
3790     Возвращает "FragCoord"
3791   Ветка SpvBuiltInPointCoord
3791     Возвращает "PointCoord"
3792   Ветка SpvBuiltInFrontFacing
3792     Возвращает "FrontFacing"
3793   Ветка SpvBuiltInSampleId
3793     Возвращает "SampleId"
3794   Ветка SpvBuiltInSamplePosition
3794     Возвращает "SamplePosition"
3795   Ветка SpvBuiltInSampleMask
3795     Возвращает "SampleMask"
3796   Ветка SpvBuiltInFragDepth
3796     Возвращает "FragDepth"
3797   Ветка SpvBuiltInHelperInvocation
3797     Возвращает "HelperInvocation"
3798   Ветка SpvBuiltInNumWorkgroups
3798     Возвращает "NumWorkgroups"
3799   Ветка SpvBuiltInWorkgroupSize
3799     Возвращает "WorkgroupSize"
3800   Ветка SpvBuiltInWorkgroupId
3800     Возвращает "WorkgroupId"
3801   Ветка SpvBuiltInLocalInvocationId
3801     Возвращает "LocalInvocationId"
3802   Ветка SpvBuiltInGlobalInvocationId
3802     Возвращает "GlobalInvocationId"
3803   Ветка SpvBuiltInLocalInvocationIndex
3803     Возвращает "LocalInvocationIndex"
3804   Ветка SpvBuiltInWorkDim
3804     Возвращает "WorkDim"
3805   Ветка SpvBuiltInGlobalSize
3805     Возвращает "GlobalSize"
3806   Ветка SpvBuiltInEnqueuedWorkgroupSize
3806     Возвращает "EnqueuedWorkgroupSize"
3807   Ветка SpvBuiltInGlobalOffset
3807     Возвращает "GlobalOffset"
3808   Ветка SpvBuiltInGlobalLinearId
3808     Возвращает "GlobalLinearId"
3809   Ветка SpvBuiltInSubgroupSize
3809     Возвращает "SubgroupSize"
3810   Ветка SpvBuiltInSubgroupMaxSize
3810     Возвращает "SubgroupMaxSize"
3811   Ветка SpvBuiltInNumSubgroups
3811     Возвращает "NumSubgroups"
3812   Ветка SpvBuiltInNumEnqueuedSubgroups
3812     Возвращает "NumEnqueuedSubgroups"
3813   Ветка SpvBuiltInSubgroupId
3813     Возвращает "SubgroupId"
3814   Ветка SpvBuiltInSubgroupLocalInvocationId
3814     Возвращает "SubgroupLocalInvocationId"
3815   Ветка SpvBuiltInVertexIndex
3815     Возвращает "VertexIndex"
3816   Ветка SpvBuiltInInstanceIndex
3816     Возвращает "InstanceIndex"
3817   Ветка SpvBuiltInCoreIDARM
3817     Возвращает "CoreIDARM"
3818   Ветка SpvBuiltInCoreCountARM
3818     Возвращает "CoreCountARM"
3819   Ветка SpvBuiltInCoreMaxIDARM
3819     Возвращает "CoreMaxIDARM"
3820   Ветка SpvBuiltInWarpIDARM
3820     Возвращает "WarpIDARM"
3821   Ветка SpvBuiltInWarpMaxIDARM
3821     Возвращает "WarpMaxIDARM"
3822   Ветка SpvBuiltInSubgroupEqMask
3822     Возвращает "SubgroupEqMask"
3823   Ветка SpvBuiltInSubgroupGeMask
3823     Возвращает "SubgroupGeMask"
3824   Ветка SpvBuiltInSubgroupGtMask
3824     Возвращает "SubgroupGtMask"
3825   Ветка SpvBuiltInSubgroupLeMask
3825     Возвращает "SubgroupLeMask"
3826   Ветка SpvBuiltInSubgroupLtMask
3826     Возвращает "SubgroupLtMask"
3827   Ветка SpvBuiltInBaseVertex
3827     Возвращает "BaseVertex"
3828   Ветка SpvBuiltInBaseInstance
3828     Возвращает "BaseInstance"
3829   Ветка SpvBuiltInDrawIndex
3829     Возвращает "DrawIndex"
3830   Ветка SpvBuiltInPrimitiveShadingRateKHR
3830     Возвращает "PrimitiveShadingRateKHR"
3831   Ветка SpvBuiltInDeviceIndex
3831     Возвращает "DeviceIndex"
3832   Ветка SpvBuiltInViewIndex
3832     Возвращает "ViewIndex"
3833   Ветка SpvBuiltInShadingRateKHR
3833     Возвращает "ShadingRateKHR"
3834   Ветка SpvBuiltInTileOffsetQCOM
3834     Возвращает "TileOffsetQCOM"
3835   Ветка SpvBuiltInTileDimensionQCOM
3835     Возвращает "TileDimensionQCOM"
3836   Ветка SpvBuiltInTileApronSizeQCOM
3836     Возвращает "TileApronSizeQCOM"
3837   Ветка SpvBuiltInBaryCoordNoPerspAMD
3837     Возвращает "BaryCoordNoPerspAMD"
3838   Ветка SpvBuiltInBaryCoordNoPerspCentroidAMD
3838     Возвращает "BaryCoordNoPerspCentroidAMD"
3839   Ветка SpvBuiltInBaryCoordNoPerspSampleAMD
3839     Возвращает "BaryCoordNoPerspSampleAMD"
3840   Ветка SpvBuiltInBaryCoordSmoothAMD
3840     Возвращает "BaryCoordSmoothAMD"
3841   Ветка SpvBuiltInBaryCoordSmoothCentroidAMD
3841     Возвращает "BaryCoordSmoothCentroidAMD"
3842   Ветка SpvBuiltInBaryCoordSmoothSampleAMD
3842     Возвращает "BaryCoordSmoothSampleAMD"
3843   Ветка SpvBuiltInBaryCoordPullModelAMD
3843     Возвращает "BaryCoordPullModelAMD"
3844   Ветка SpvBuiltInFragStencilRefEXT
3844     Возвращает "FragStencilRefEXT"
3845   Ветка SpvBuiltInRemainingRecursionLevelsAMDX
3845     Возвращает "RemainingRecursionLevelsAMDX"
3846   Ветка SpvBuiltInShaderIndexAMDX
3846     Возвращает "ShaderIndexAMDX"
3847   Ветка SpvBuiltInViewportMaskNV
3847     Возвращает "ViewportMaskNV"
3848   Ветка SpvBuiltInSecondaryPositionNV
3848     Возвращает "SecondaryPositionNV"
3849   Ветка SpvBuiltInSecondaryViewportMaskNV
3849     Возвращает "SecondaryViewportMaskNV"
3850   Ветка SpvBuiltInPositionPerViewNV
3850     Возвращает "PositionPerViewNV"
3851   Ветка SpvBuiltInViewportMaskPerViewNV
3851     Возвращает "ViewportMaskPerViewNV"
3852   Ветка SpvBuiltInFullyCoveredEXT
3852     Возвращает "FullyCoveredEXT"
3853   Ветка SpvBuiltInTaskCountNV
3853     Возвращает "TaskCountNV"
3854   Ветка SpvBuiltInPrimitiveCountNV
3854     Возвращает "PrimitiveCountNV"
3855   Ветка SpvBuiltInPrimitiveIndicesNV
3855     Возвращает "PrimitiveIndicesNV"
3856   Ветка SpvBuiltInClipDistancePerViewNV
3856     Возвращает "ClipDistancePerViewNV"
3857   Ветка SpvBuiltInCullDistancePerViewNV
3857     Возвращает "CullDistancePerViewNV"
3858   Ветка SpvBuiltInLayerPerViewNV
3858     Возвращает "LayerPerViewNV"
3859   Ветка SpvBuiltInMeshViewCountNV
3859     Возвращает "MeshViewCountNV"
3860   Ветка SpvBuiltInMeshViewIndicesNV
3860     Возвращает "MeshViewIndicesNV"
3861   Ветка SpvBuiltInBaryCoordKHR
3861     Возвращает "BaryCoordKHR"
3862   Ветка SpvBuiltInBaryCoordNoPerspKHR
3862     Возвращает "BaryCoordNoPerspKHR"
3863   Ветка SpvBuiltInFragSizeEXT
3863     Возвращает "FragSizeEXT"
3864   Ветка SpvBuiltInFragInvocationCountEXT
3864     Возвращает "FragInvocationCountEXT"
3865   Ветка SpvBuiltInPrimitivePointIndicesEXT
3865     Возвращает "PrimitivePointIndicesEXT"
3866   Ветка SpvBuiltInPrimitiveLineIndicesEXT
3866     Возвращает "PrimitiveLineIndicesEXT"
3867   Ветка SpvBuiltInPrimitiveTriangleIndicesEXT
3867     Возвращает "PrimitiveTriangleIndicesEXT"
3868   Ветка SpvBuiltInCullPrimitiveEXT
3868     Возвращает "CullPrimitiveEXT"
3869   Ветка SpvBuiltInLaunchIdKHR
3869     Возвращает "LaunchIdKHR"
3870   Ветка SpvBuiltInLaunchSizeKHR
3870     Возвращает "LaunchSizeKHR"
3871   Ветка SpvBuiltInWorldRayOriginKHR
3871     Возвращает "WorldRayOriginKHR"
3872   Ветка SpvBuiltInWorldRayDirectionKHR
3872     Возвращает "WorldRayDirectionKHR"
3873   Ветка SpvBuiltInObjectRayOriginKHR
3873     Возвращает "ObjectRayOriginKHR"
3874   Ветка SpvBuiltInObjectRayDirectionKHR
3874     Возвращает "ObjectRayDirectionKHR"
3875   Ветка SpvBuiltInRayTminKHR
3875     Возвращает "RayTminKHR"
3876   Ветка SpvBuiltInRayTmaxKHR
3876     Возвращает "RayTmaxKHR"
3877   Ветка SpvBuiltInInstanceCustomIndexKHR
3877     Возвращает "InstanceCustomIndexKHR"
3878   Ветка SpvBuiltInObjectToWorldKHR
3878     Возвращает "ObjectToWorldKHR"
3879   Ветка SpvBuiltInWorldToObjectKHR
3879     Возвращает "WorldToObjectKHR"
3880   Ветка SpvBuiltInHitTNV
3880     Возвращает "HitTNV"
3881   Ветка SpvBuiltInHitKindKHR
3881     Возвращает "HitKindKHR"
3882   Ветка SpvBuiltInCurrentRayTimeNV
3882     Возвращает "CurrentRayTimeNV"
3883   Ветка SpvBuiltInHitTriangleVertexPositionsKHR
3883     Возвращает "HitTriangleVertexPositionsKHR"
3884   Ветка SpvBuiltInHitMicroTriangleVertexPositionsNV
3884     Возвращает "HitMicroTriangleVertexPositionsNV"
3885   Ветка SpvBuiltInHitMicroTriangleVertexBarycentricsNV
3885     Возвращает "HitMicroTriangleVertexBarycentricsNV"
3886   Ветка SpvBuiltInIncomingRayFlagsKHR
3886     Возвращает "IncomingRayFlagsKHR"
3887   Ветка SpvBuiltInRayGeometryIndexKHR
3887     Возвращает "RayGeometryIndexKHR"
3888   Ветка SpvBuiltInHitIsSphereNV
3888     Возвращает "HitIsSphereNV"
3889   Ветка SpvBuiltInHitIsLSSNV
3889     Возвращает "HitIsLSSNV"
3890   Ветка SpvBuiltInHitSpherePositionNV
3890     Возвращает "HitSpherePositionNV"
3891   Ветка SpvBuiltInWarpsPerSMNV
3891     Возвращает "WarpsPerSMNV"
3892   Ветка SpvBuiltInSMCountNV
3892     Возвращает "SMCountNV"
3893   Ветка SpvBuiltInWarpIDNV
3893     Возвращает "WarpIDNV"
3894   Ветка SpvBuiltInSMIDNV
3894     Возвращает "SMIDNV"
3895   Ветка SpvBuiltInHitLSSPositionsNV
3895     Возвращает "HitLSSPositionsNV"
3896   Ветка SpvBuiltInHitKindFrontFacingMicroTriangleNV
3896     Возвращает "HitKindFrontFacingMicroTriangleNV"
3897   Ветка SpvBuiltInHitKindBackFacingMicroTriangleNV
3897     Возвращает "HitKindBackFacingMicroTriangleNV"
3898   Ветка SpvBuiltInHitSphereRadiusNV
3898     Возвращает "HitSphereRadiusNV"
3899   Ветка SpvBuiltInHitLSSRadiiNV
3899     Возвращает "HitLSSRadiiNV"
3900   Ветка SpvBuiltInClusterIDNV
3900     Возвращает "ClusterIDNV"
3901   Ветка SpvBuiltInCullMaskKHR
3901     Возвращает "CullMaskKHR"
3902   Ветка default
3902     Возвращает "Unknown"
```

<a id="sym-1936954"></a>

## SpvScopeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3906 · function

```
const char * SpvScopeToString(SpvScope value)
```

AST · строки 3906–3917

```
3907 Выбор ветви — switch (value)
3908   Ветка SpvScopeCrossDevice
3908     Возвращает "CrossDevice"
3909   Ветка SpvScopeDevice
3909     Возвращает "Device"
3910   Ветка SpvScopeWorkgroup
3910     Возвращает "Workgroup"
3911   Ветка SpvScopeSubgroup
3911     Возвращает "Subgroup"
3912   Ветка SpvScopeInvocation
3912     Возвращает "Invocation"
3913   Ветка SpvScopeQueueFamily
3913     Возвращает "QueueFamily"
3914   Ветка SpvScopeShaderCallKHR
3914     Возвращает "ShaderCallKHR"
3915   Ветка default
3915     Возвращает "Unknown"
```

<a id="sym-1936955"></a>

## SpvGroupOperationToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3919 · function

```
const char * SpvGroupOperationToString(SpvGroupOperation value)
```

AST · строки 3919–3930

```
3920 Выбор ветви — switch (value)
3921   Ветка SpvGroupOperationReduce
3921     Возвращает "Reduce"
3922   Ветка SpvGroupOperationInclusiveScan
3922     Возвращает "InclusiveScan"
3923   Ветка SpvGroupOperationExclusiveScan
3923     Возвращает "ExclusiveScan"
3924   Ветка SpvGroupOperationClusteredReduce
3924     Возвращает "ClusteredReduce"
3925   Ветка SpvGroupOperationPartitionedReduceNV
3925     Возвращает "PartitionedReduceNV"
3926   Ветка SpvGroupOperationPartitionedInclusiveScanNV
3926     Возвращает "PartitionedInclusiveScanNV"
3927   Ветка SpvGroupOperationPartitionedExclusiveScanNV
3927     Возвращает "PartitionedExclusiveScanNV"
3928   Ветка default
3928     Возвращает "Unknown"
```

<a id="sym-1936956"></a>

## SpvKernelEnqueueFlagsToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3932 · function

```
const char * SpvKernelEnqueueFlagsToString(SpvKernelEnqueueFlags value)
```

AST · строки 3932–3939

```
3933 Выбор ветви — switch (value)
3934   Ветка SpvKernelEnqueueFlagsNoWait
3934     Возвращает "NoWait"
3935   Ветка SpvKernelEnqueueFlagsWaitKernel
3935     Возвращает "WaitKernel"
3936   Ветка SpvKernelEnqueueFlagsWaitWorkGroup
3936     Возвращает "WaitWorkGroup"
3937   Ветка default
3937     Возвращает "Unknown"
```

<a id="sym-1936957"></a>

## SpvCapabilityToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 3941 · function

```
const char * SpvCapabilityToString(SpvCapability value)
```

AST · строки 3941–4215

```
3942 Выбор ветви — switch (value)
3943   Ветка SpvCapabilityMatrix
3943     Возвращает "Matrix"
3944   Ветка SpvCapabilityShader
3944     Возвращает "Shader"
3945   Ветка SpvCapabilityGeometry
3945     Возвращает "Geometry"
3946   Ветка SpvCapabilityTessellation
3946     Возвращает "Tessellation"
3947   Ветка SpvCapabilityAddresses
3947     Возвращает "Addresses"
3948   Ветка SpvCapabilityLinkage
3948     Возвращает "Linkage"
3949   Ветка SpvCapabilityKernel
3949     Возвращает "Kernel"
3950   Ветка SpvCapabilityVector16
3950     Возвращает "Vector16"
3951   Ветка SpvCapabilityFloat16Buffer
3951     Возвращает "Float16Buffer"
3952   Ветка SpvCapabilityFloat16
3952     Возвращает "Float16"
3953   Ветка SpvCapabilityFloat64
3953     Возвращает "Float64"
3954   Ветка SpvCapabilityInt64
3954     Возвращает "Int64"
3955   Ветка SpvCapabilityInt64Atomics
3955     Возвращает "Int64Atomics"
3956   Ветка SpvCapabilityImageBasic
3956     Возвращает "ImageBasic"
3957   Ветка SpvCapabilityImageReadWrite
3957     Возвращает "ImageReadWrite"
3958   Ветка SpvCapabilityImageMipmap
3958     Возвращает "ImageMipmap"
3959   Ветка SpvCapabilityPipes
3959     Возвращает "Pipes"
3960   Ветка SpvCapabilityGroups
3960     Возвращает "Groups"
3961   Ветка SpvCapabilityDeviceEnqueue
3961     Возвращает "DeviceEnqueue"
3962   Ветка SpvCapabilityLiteralSampler
3962     Возвращает "LiteralSampler"
3963   Ветка SpvCapabilityAtomicStorage
3963     Возвращает "AtomicStorage"
3964   Ветка SpvCapabilityInt16
3964     Возвращает "Int16"
3965   Ветка SpvCapabilityTessellationPointSize
3965     Возвращает "TessellationPointSize"
3966   Ветка SpvCapabilityGeometryPointSize
3966     Возвращает "GeometryPointSize"
3967   Ветка SpvCapabilityImageGatherExtended
3967     Возвращает "ImageGatherExtended"
3968   Ветка SpvCapabilityStorageImageMultisample
3968     Возвращает "StorageImageMultisample"
3969   Ветка SpvCapabilityUniformBufferArrayDynamicIndexing
3969     Возвращает "UniformBufferArrayDynamicIndexing"
3970   Ветка SpvCapabilitySampledImageArrayDynamicIndexing
3970     Возвращает "SampledImageArrayDynamicIndexing"
3971   Ветка SpvCapabilityStorageBufferArrayDynamicIndexing
3971     Возвращает "StorageBufferArrayDynamicIndexing"
3972   Ветка SpvCapabilityStorageImageArrayDynamicIndexing
3972     Возвращает "StorageImageArrayDynamicIndexing"
3973   Ветка SpvCapabilityClipDistance
3973     Возвращает "ClipDistance"
3974   Ветка SpvCapabilityCullDistance
3974     Возвращает "CullDistance"
3975   Ветка SpvCapabilityImageCubeArray
3975     Возвращает "ImageCubeArray"
3976   Ветка SpvCapabilitySampleRateShading
3976     Возвращает "SampleRateShading"
3977   Ветка SpvCapabilityImageRect
3977     Возвращает "ImageRect"
3978   Ветка SpvCapabilitySampledRect
3978     Возвращает "SampledRect"
3979   Ветка SpvCapabilityGenericPointer
3979     Возвращает "GenericPointer"
3980   Ветка SpvCapabilityInt8
3980     Возвращает "Int8"
3981   Ветка SpvCapabilityInputAttachment
3981     Возвращает "InputAttachment"
3982   Ветка SpvCapabilitySparseResidency
3982     Возвращает "SparseResidency"
3983   Ветка SpvCapabilityMinLod
3983     Возвращает "MinLod"
3984   Ветка SpvCapabilitySampled1D
3984     Возвращает "Sampled1D"
3985   Ветка SpvCapabilityImage1D
3985     Возвращает "Image1D"
3986   Ветка SpvCapabilitySampledCubeArray
3986     Возвращает "SampledCubeArray"
3987   Ветка SpvCapabilitySampledBuffer
3987     Возвращает "SampledBuffer"
3988   Ветка SpvCapabilityImageBuffer
3988     Возвращает "ImageBuffer"
3989   Ветка SpvCapabilityImageMSArray
3989     Возвращает "ImageMSArray"
3990   Ветка SpvCapabilityStorageImageExtendedFormats
3990     Возвращает "StorageImageExtendedFormats"
3991   Ветка SpvCapabilityImageQuery
3991     Возвращает "ImageQuery"
3992   Ветка SpvCapabilityDerivativeControl
3992     Возвращает "DerivativeControl"
3993   Ветка SpvCapabilityInterpolationFunction
3993     Возвращает "InterpolationFunction"
3994   Ветка SpvCapabilityTransformFeedback
3994     Возвращает "TransformFeedback"
3995   Ветка SpvCapabilityGeometryStreams
3995     Возвращает "GeometryStreams"
3996   Ветка SpvCapabilityStorageImageReadWithoutFormat
3996     Возвращает "StorageImageReadWithoutFormat"
3997   Ветка SpvCapabilityStorageImageWriteWithoutFormat
3997     Возвращает "StorageImageWriteWithoutFormat"
3998   Ветка SpvCapabilityMultiViewport
3998     Возвращает "MultiViewport"
3999   Ветка SpvCapabilitySubgroupDispatch
3999     Возвращает "SubgroupDispatch"
4000   Ветка SpvCapabilityNamedBarrier
4000     Возвращает "NamedBarrier"
4001   Ветка SpvCapabilityPipeStorage
4001     Возвращает "PipeStorage"
4002   Ветка SpvCapabilityGroupNonUniform
4002     Возвращает "GroupNonUniform"
4003   Ветка SpvCapabilityGroupNonUniformVote
4003     Возвращает "GroupNonUniformVote"
4004   Ветка SpvCapabilityGroupNonUniformArithmetic
4004     Возвращает "GroupNonUniformArithmetic"
4005   Ветка SpvCapabilityGroupNonUniformBallot
4005     Возвращает "GroupNonUniformBallot"
4006   Ветка SpvCapabilityGroupNonUniformShuffle
4006     Возвращает "GroupNonUniformShuffle"
4007   Ветка SpvCapabilityGroupNonUniformShuffleRelative
4007     Возвращает "GroupNonUniformShuffleRelative"
4008   Ветка SpvCapabilityGroupNonUniformClustered
4008     Возвращает "GroupNonUniformClustered"
4009   Ветка SpvCapabilityGroupNonUniformQuad
4009     Возвращает "GroupNonUniformQuad"
4010   Ветка SpvCapabilityShaderLayer
4010     Возвращает "ShaderLayer"
4011   Ветка SpvCapabilityShaderViewportIndex
4011     Возвращает "ShaderViewportIndex"
4012   Ветка SpvCapabilityUniformDecoration
4012     Возвращает "UniformDecoration"
4013   Ветка SpvCapabilityCoreBuiltinsARM
4013     Возвращает "CoreBuiltinsARM"
4014   Ветка SpvCapabilityTileImageColorReadAccessEXT
4014     Возвращает "TileImageColorReadAccessEXT"
4015   Ветка SpvCapabilityTileImageDepthReadAccessEXT
4015     Возвращает "TileImageDepthReadAccessEXT"
4016   Ветка SpvCapabilityTileImageStencilReadAccessEXT
4016     Возвращает "TileImageStencilReadAccessEXT"
4017   Ветка SpvCapabilityTensorsARM
4017     Возвращает "TensorsARM"
4018   Ветка SpvCapabilityStorageTensorArrayDynamicIndexingARM
4018     Возвращает "StorageTensorArrayDynamicIndexingARM"
4019   Ветка SpvCapabilityStorageTensorArrayNonUniformIndexingARM
4019     Возвращает "StorageTensorArrayNonUniformIndexingARM"
4020   Ветка SpvCapabilityGraphARM
4020     Возвращает "GraphARM"
4021   Ветка SpvCapabilityCooperativeMatrixLayoutsARM
4021     Возвращает "CooperativeMatrixLayoutsARM"
4022   Ветка SpvCapabilityFloat8EXT
4022     Возвращает "Float8EXT"
4023   Ветка SpvCapabilityFloat8CooperativeMatrixEXT
4023     Возвращает "Float8CooperativeMatrixEXT"
4024   Ветка SpvCapabilityFragmentShadingRateKHR
4024     Возвращает "FragmentShadingRateKHR"
4025   Ветка SpvCapabilitySubgroupBallotKHR
4025     Возвращает "SubgroupBallotKHR"
4026   Ветка SpvCapabilityDrawParameters
4026     Возвращает "DrawParameters"
4027   Ветка SpvCapabilityWorkgroupMemoryExplicitLayoutKHR
4027     Возвращает "WorkgroupMemoryExplicitLayoutKHR"
4028   Ветка SpvCapabilityWorkgroupMemoryExplicitLayout8BitAccessKHR
4028     Возвращает "WorkgroupMemoryExplicitLayout8BitAccessKHR"
4029   Ветка SpvCapabilityWorkgroupMemoryExplicitLayout16BitAccessKHR
4029     Возвращает "WorkgroupMemoryExplicitLayout16BitAccessKHR"
4030   Ветка SpvCapabilitySubgroupVoteKHR
4030     Возвращает "SubgroupVoteKHR"
4031   Ветка SpvCapabilityStorageBuffer16BitAccess
4031     Возвращает "StorageBuffer16BitAccess"
4032   Ветка SpvCapabilityStorageUniform16
4032     Возвращает "StorageUniform16"
4033   Ветка SpvCapabilityStoragePushConstant16
4033     Возвращает "StoragePushConstant16"
4034   Ветка SpvCapabilityStorageInputOutput16
4034     Возвращает "StorageInputOutput16"
4035   Ветка SpvCapabilityDeviceGroup
4035     Возвращает "DeviceGroup"
4036   Ветка SpvCapabilityMultiView
4036     Возвращает "MultiView"
4037   Ветка SpvCapabilityVariablePointersStorageBuffer
4037     Возвращает "VariablePointersStorageBuffer"
4038   Ветка SpvCapabilityVariablePointers
4038     Возвращает "VariablePointers"
4039   Ветка SpvCapabilityAtomicStorageOps
4039     Возвращает "AtomicStorageOps"
4040   Ветка SpvCapabilitySampleMaskPostDepthCoverage
4040     Возвращает "SampleMaskPostDepthCoverage"
4041   Ветка SpvCapabilityStorageBuffer8BitAccess
4041     Возвращает "StorageBuffer8BitAccess"
4042   Ветка SpvCapabilityUniformAndStorageBuffer8BitAccess
4042     Возвращает "UniformAndStorageBuffer8BitAccess"
4043   Ветка SpvCapabilityStoragePushConstant8
4043     Возвращает "StoragePushConstant8"
4044   Ветка SpvCapabilityDenormPreserve
4044     Возвращает "DenormPreserve"
4045   Ветка SpvCapabilityDenormFlushToZero
4045     Возвращает "DenormFlushToZero"
4046   Ветка SpvCapabilitySignedZeroInfNanPreserve
4046     Возвращает "SignedZeroInfNanPreserve"
4047   Ветка SpvCapabilityRoundingModeRTE
4047     Возвращает "RoundingModeRTE"
4048   Ветка SpvCapabilityRoundingModeRTZ
4048     Возвращает "RoundingModeRTZ"
4049   Ветка SpvCapabilityRayQueryProvisionalKHR
4049     Возвращает "RayQueryProvisionalKHR"
4050   Ветка SpvCapabilityRayQueryKHR
4050     Возвращает "RayQueryKHR"
4051   Ветка SpvCapabilityUntypedPointersKHR
4051     Возвращает "UntypedPointersKHR"
4052   Ветка SpvCapabilityRayTraversalPrimitiveCullingKHR
4052     Возвращает "RayTraversalPrimitiveCullingKHR"
4053   Ветка SpvCapabilityRayTracingKHR
4053     Возвращает "RayTracingKHR"
4054   Ветка SpvCapabilityTextureSampleWeightedQCOM
4054     Возвращает "TextureSampleWeightedQCOM"
4055   Ветка SpvCapabilityTextureBoxFilterQCOM
4055     Возвращает "TextureBoxFilterQCOM"
4056   Ветка SpvCapabilityTextureBlockMatchQCOM
4056     Возвращает "TextureBlockMatchQCOM"
4057   Ветка SpvCapabilityTileShadingQCOM
4057     Возвращает "TileShadingQCOM"
4058   Ветка SpvCapabilityTextureBlockMatch2QCOM
4058     Возвращает "TextureBlockMatch2QCOM"
4059   Ветка SpvCapabilityFloat16ImageAMD
4059     Возвращает "Float16ImageAMD"
4060   Ветка SpvCapabilityImageGatherBiasLodAMD
4060     Возвращает "ImageGatherBiasLodAMD"
4061   Ветка SpvCapabilityFragmentMaskAMD
4061     Возвращает "FragmentMaskAMD"
4062   Ветка SpvCapabilityStencilExportEXT
4062     Возвращает "StencilExportEXT"
4063   Ветка SpvCapabilityImageReadWriteLodAMD
4063     Возвращает "ImageReadWriteLodAMD"
4064   Ветка SpvCapabilityInt64ImageEXT
4064     Возвращает "Int64ImageEXT"
4065   Ветка SpvCapabilityShaderClockKHR
4065     Возвращает "ShaderClockKHR"
4066   Ветка SpvCapabilityShaderEnqueueAMDX
4066     Возвращает "ShaderEnqueueAMDX"
4067   Ветка SpvCapabilityQuadControlKHR
4067     Возвращает "QuadControlKHR"
4068   Ветка SpvCapabilityInt4TypeINTEL
4068     Возвращает "Int4TypeINTEL"
4069   Ветка SpvCapabilityInt4CooperativeMatrixINTEL
4069     Возвращает "Int4CooperativeMatrixINTEL"
4070   Ветка SpvCapabilityBFloat16TypeKHR
4070     Возвращает "BFloat16TypeKHR"
4071   Ветка SpvCapabilityBFloat16DotProductKHR
4071     Возвращает "BFloat16DotProductKHR"
4072   Ветка SpvCapabilityBFloat16CooperativeMatrixKHR
4072     Возвращает "BFloat16CooperativeMatrixKHR"
4073   Ветка SpvCapabilitySampleMaskOverrideCoverageNV
4073     Возвращает "SampleMaskOverrideCoverageNV"
4074   Ветка SpvCapabilityGeometryShaderPassthroughNV
4074     Возвращает "GeometryShaderPassthroughNV"
4075   Ветка SpvCapabilityShaderViewportIndexLayerEXT
4075     Возвращает "ShaderViewportIndexLayerEXT"
4076   Ветка SpvCapabilityShaderViewportMaskNV
4076     Возвращает "ShaderViewportMaskNV"
4077   Ветка SpvCapabilityShaderStereoViewNV
4077     Возвращает "ShaderStereoViewNV"
4078   Ветка SpvCapabilityPerViewAttributesNV
4078     Возвращает "PerViewAttributesNV"
4079   Ветка SpvCapabilityFragmentFullyCoveredEXT
4079     Возвращает "FragmentFullyCoveredEXT"
4080   Ветка SpvCapabilityMeshShadingNV
4080     Возвращает "MeshShadingNV"
4081   Ветка SpvCapabilityImageFootprintNV
4081     Возвращает "ImageFootprintNV"
4082   Ветка SpvCapabilityMeshShadingEXT
4082     Возвращает "MeshShadingEXT"
4083   Ветка SpvCapabilityFragmentBarycentricKHR
4083     Возвращает "FragmentBarycentricKHR"
4084   Ветка SpvCapabilityComputeDerivativeGroupQuadsKHR
4084     Возвращает "ComputeDerivativeGroupQuadsKHR"
4085   Ветка SpvCapabilityFragmentDensityEXT
4085     Возвращает "FragmentDensityEXT"
4086   Ветка SpvCapabilityGroupNonUniformPartitionedNV
4086     Возвращает "GroupNonUniformPartitionedNV"
4087   Ветка SpvCapabilityShaderNonUniform
4087     Возвращает "ShaderNonUniform"
4088   Ветка SpvCapabilityRuntimeDescriptorArray
4088     Возвращает "RuntimeDescriptorArray"
4089   Ветка SpvCapabilityInputAttachmentArrayDynamicIndexing
4089     Возвращает "InputAttachmentArrayDynamicIndexing"
4090   Ветка SpvCapabilityUniformTexelBufferArrayDynamicIndexing
4090     Возвращает "UniformTexelBufferArrayDynamicIndexing"
4091   Ветка SpvCapabilityStorageTexelBufferArrayDynamicIndexing
4091     Возвращает "StorageTexelBufferArrayDynamicIndexing"
4092   Ветка SpvCapabilityUniformBufferArrayNonUniformIndexing
4092     Возвращает "UniformBufferArrayNonUniformIndexing"
4093   Ветка SpvCapabilitySampledImageArrayNonUniformIndexing
4093     Возвращает "SampledImageArrayNonUniformIndexing"
4094   Ветка SpvCapabilityStorageBufferArrayNonUniformIndexing
4094     Возвращает "StorageBufferArrayNonUniformIndexing"
4095   Ветка SpvCapabilityStorageImageArrayNonUniformIndexing
4095     Возвращает "StorageImageArrayNonUniformIndexing"
4096   Ветка SpvCapabilityInputAttachmentArrayNonUniformIndexing
4096     Возвращает "InputAttachmentArrayNonUniformIndexing"
4097   Ветка SpvCapabilityUniformTexelBufferArrayNonUniformIndexing
4097     Возвращает "UniformTexelBufferArrayNonUniformIndexing"
4098   Ветка SpvCapabilityStorageTexelBufferArrayNonUniformIndexing
4098     Возвращает "StorageTexelBufferArrayNonUniformIndexing"
4099   Ветка SpvCapabilityRayTracingPositionFetchKHR
4099     Возвращает "RayTracingPositionFetchKHR"
4100   Ветка SpvCapabilityRayTracingNV
4100     Возвращает "RayTracingNV"
4101   Ветка SpvCapabilityRayTracingMotionBlurNV
4101     Возвращает "RayTracingMotionBlurNV"
4102   Ветка SpvCapabilityVulkanMemoryModel
4102     Возвращает "VulkanMemoryModel"
4103   Ветка SpvCapabilityVulkanMemoryModelDeviceScope
4103     Возвращает "VulkanMemoryModelDeviceScope"
4104   Ветка SpvCapabilityPhysicalStorageBufferAddresses
4104     Возвращает "PhysicalStorageBufferAddresses"
4105   Ветка SpvCapabilityComputeDerivativeGroupLinearKHR
4105     Возвращает "ComputeDerivativeGroupLinearKHR"
4106   Ветка SpvCapabilityRayTracingProvisionalKHR
4106     Возвращает "RayTracingProvisionalKHR"
4107   Ветка SpvCapabilityCooperativeMatrixNV
4107     Возвращает "CooperativeMatrixNV"
4108   Ветка SpvCapabilityFragmentShaderSampleInterlockEXT
4108     Возвращает "FragmentShaderSampleInterlockEXT"
4109   Ветка SpvCapabilityFragmentShaderShadingRateInterlockEXT
4109     Возвращает "FragmentShaderShadingRateInterlockEXT"
4110   Ветка SpvCapabilityShaderSMBuiltinsNV
4110     Возвращает "ShaderSMBuiltinsNV"
4111   Ветка SpvCapabilityFragmentShaderPixelInterlockEXT
4111     Возвращает "FragmentShaderPixelInterlockEXT"
4112   Ветка SpvCapabilityDemoteToHelperInvocation
4112     Возвращает "DemoteToHelperInvocation"
4113   Ветка SpvCapabilityDisplacementMicromapNV
4113     Возвращает "DisplacementMicromapNV"
4114   Ветка SpvCapabilityRayTracingOpacityMicromapEXT
4114     Возвращает "RayTracingOpacityMicromapEXT"
4115   Ветка SpvCapabilityShaderInvocationReorderNV
4115     Возвращает "ShaderInvocationReorderNV"
4116   Ветка SpvCapabilityBindlessTextureNV
4116     Возвращает "BindlessTextureNV"
4117   Ветка SpvCapabilityRayQueryPositionFetchKHR
4117     Возвращает "RayQueryPositionFetchKHR"
4118   Ветка SpvCapabilityCooperativeVectorNV
4118     Возвращает "CooperativeVectorNV"
4119   Ветка SpvCapabilityAtomicFloat16VectorNV
4119     Возвращает "AtomicFloat16VectorNV"
4120   Ветка SpvCapabilityRayTracingDisplacementMicromapNV
4120     Возвращает "RayTracingDisplacementMicromapNV"
4121   Ветка SpvCapabilityRawAccessChainsNV
4121     Возвращает "RawAccessChainsNV"
4122   Ветка SpvCapabilityRayTracingSpheresGeometryNV
4122     Возвращает "RayTracingSpheresGeometryNV"
4123   Ветка SpvCapabilityRayTracingLinearSweptSpheresGeometryNV
4123     Возвращает "RayTracingLinearSweptSpheresGeometryNV"
4124   Ветка SpvCapabilityCooperativeMatrixReductionsNV
4124     Возвращает "CooperativeMatrixReductionsNV"
4125   Ветка SpvCapabilityCooperativeMatrixConversionsNV
4125     Возвращает "CooperativeMatrixConversionsNV"
4126   Ветка SpvCapabilityCooperativeMatrixPerElementOperationsNV
4126     Возвращает "CooperativeMatrixPerElementOperationsNV"
4127   Ветка SpvCapabilityCooperativeMatrixTensorAddressingNV
4127     Возвращает "CooperativeMatrixTensorAddressingNV"
4128   Ветка SpvCapabilityCooperativeMatrixBlockLoadsNV
4128     Возвращает "CooperativeMatrixBlockLoadsNV"
4129   Ветка SpvCapabilityCooperativeVectorTrainingNV
4129     Возвращает "CooperativeVectorTrainingNV"
4130   Ветка SpvCapabilityRayTracingClusterAccelerationStructureNV
4130     Возвращает "RayTracingClusterAccelerationStructureNV"
4131   Ветка SpvCapabilityTensorAddressingNV
4131     Возвращает "TensorAddressingNV"
4132   Ветка SpvCapabilitySubgroupShuffleINTEL
4132     Возвращает "SubgroupShuffleINTEL"
4133   Ветка SpvCapabilitySubgroupBufferBlockIOINTEL
4133     Возвращает "SubgroupBufferBlockIOINTEL"
4134   Ветка SpvCapabilitySubgroupImageBlockIOINTEL
4134     Возвращает "SubgroupImageBlockIOINTEL"
4135   Ветка SpvCapabilitySubgroupImageMediaBlockIOINTEL
4135     Возвращает "SubgroupImageMediaBlockIOINTEL"
4136   Ветка SpvCapabilityRoundToInfinityINTEL
4136     Возвращает "RoundToInfinityINTEL"
4137   Ветка SpvCapabilityFloatingPointModeINTEL
4137     Возвращает "FloatingPointModeINTEL"
4138   Ветка SpvCapabilityIntegerFunctions2INTEL
4138     Возвращает "IntegerFunctions2INTEL"
4139   Ветка SpvCapabilityFunctionPointersINTEL
4139     Возвращает "FunctionPointersINTEL"
4140   Ветка SpvCapabilityIndirectReferencesINTEL
4140     Возвращает "IndirectReferencesINTEL"
4141   Ветка SpvCapabilityAsmINTEL
4141     Возвращает "AsmINTEL"
4142   Ветка SpvCapabilityAtomicFloat32MinMaxEXT
4142     Возвращает "AtomicFloat32MinMaxEXT"
4143   Ветка SpvCapabilityAtomicFloat64MinMaxEXT
4143     Возвращает "AtomicFloat64MinMaxEXT"
4144   Ветка SpvCapabilityAtomicFloat16MinMaxEXT
4144     Возвращает "AtomicFloat16MinMaxEXT"
4145   Ветка SpvCapabilityVectorComputeINTEL
4145     Возвращает "VectorComputeINTEL"
4146   Ветка SpvCapabilityVectorAnyINTEL
4146     Возвращает "VectorAnyINTEL"
4147   Ветка SpvCapabilityExpectAssumeKHR
4147     Возвращает "ExpectAssumeKHR"
4148   Ветка SpvCapabilitySubgroupAvcMotionEstimationINTEL
4148     Возвращает "SubgroupAvcMotionEstimationINTEL"
4149   Ветка SpvCapabilitySubgroupAvcMotionEstimationIntraINTEL
4149     Возвращает "SubgroupAvcMotionEstimationIntraINTEL"
4150   Ветка SpvCapabilitySubgroupAvcMotionEstimationChromaINTEL
4150     Возвращает "SubgroupAvcMotionEstimationChromaINTEL"
4151   Ветка SpvCapabilityVariableLengthArrayINTEL
4151     Возвращает "VariableLengthArrayINTEL"
4152   Ветка SpvCapabilityFunctionFloatControlINTEL
4152     Возвращает "FunctionFloatControlINTEL"
4153   Ветка SpvCapabilityFPGAMemoryAttributesINTEL
4153     Возвращает "FPGAMemoryAttributesINTEL"
4154   Ветка SpvCapabilityFPFastMathModeINTEL
4154     Возвращает "FPFastMathModeINTEL"
4155   Ветка SpvCapabilityArbitraryPrecisionIntegersINTEL
4155     Возвращает "ArbitraryPrecisionIntegersINTEL"
4156   Ветка SpvCapabilityArbitraryPrecisionFloatingPointINTEL
4156     Возвращает "ArbitraryPrecisionFloatingPointINTEL"
4157   Ветка SpvCapabilityUnstructuredLoopControlsINTEL
4157     Возвращает "UnstructuredLoopControlsINTEL"
4158   Ветка SpvCapabilityFPGALoopControlsINTEL
4158     Возвращает "FPGALoopControlsINTEL"
4159   Ветка SpvCapabilityKernelAttributesINTEL
4159     Возвращает "KernelAttributesINTEL"
4160   Ветка SpvCapabilityFPGAKernelAttributesINTEL
4160     Возвращает "FPGAKernelAttributesINTEL"
4161   Ветка SpvCapabilityFPGAMemoryAccessesINTEL
4161     Возвращает "FPGAMemoryAccessesINTEL"
4162   Ветка SpvCapabilityFPGAClusterAttributesINTEL
4162     Возвращает "FPGAClusterAttributesINTEL"
4163   Ветка SpvCapabilityLoopFuseINTEL
4163     Возвращает "LoopFuseINTEL"
4164   Ветка SpvCapabilityFPGADSPControlINTEL
4164     Возвращает "FPGADSPControlINTEL"
4165   Ветка SpvCapabilityMemoryAccessAliasingINTEL
4165     Возвращает "MemoryAccessAliasingINTEL"
4166   Ветка SpvCapabilityFPGAInvocationPipeliningAttributesINTEL
4166     Возвращает "FPGAInvocationPipeliningAttributesINTEL"
4167   Ветка SpvCapabilityFPGABufferLocationINTEL
4167     Возвращает "FPGABufferLocationINTEL"
4168   Ветка SpvCapabilityArbitraryPrecisionFixedPointINTEL
4168     Возвращает "ArbitraryPrecisionFixedPointINTEL"
4169   Ветка SpvCapabilityUSMStorageClassesINTEL
4169     Возвращает "USMStorageClassesINTEL"
4170   Ветка SpvCapabilityRuntimeAlignedAttributeINTEL
4170     Возвращает "RuntimeAlignedAttributeINTEL"
4171   Ветка SpvCapabilityIOPipesINTEL
4171     Возвращает "IOPipesINTEL"
4172   Ветка SpvCapabilityBlockingPipesINTEL
4172     Возвращает "BlockingPipesINTEL"
4173   Ветка SpvCapabilityFPGARegINTEL
4173     Возвращает "FPGARegINTEL"
4174   Ветка SpvCapabilityDotProductInputAll
4174     Возвращает "DotProductInputAll"
4175   Ветка SpvCapabilityDotProductInput4x8Bit
4175     Возвращает "DotProductInput4x8Bit"
4176   Ветка SpvCapabilityDotProductInput4x8BitPacked
4176     Возвращает "DotProductInput4x8BitPacked"
4177   Ветка SpvCapabilityDotProduct
4177     Возвращает "DotProduct"
4178   Ветка SpvCapabilityRayCullMaskKHR
4178     Возвращает "RayCullMaskKHR"
4179   Ветка SpvCapabilityCooperativeMatrixKHR
4179     Возвращает "CooperativeMatrixKHR"
4180   Ветка SpvCapabilityReplicatedCompositesEXT
4180     Возвращает "ReplicatedCompositesEXT"
4181   Ветка SpvCapabilityBitInstructions
4181     Возвращает "BitInstructions"
4182   Ветка SpvCapabilityGroupNonUniformRotateKHR
4182     Возвращает "GroupNonUniformRotateKHR"
4183   Ветка SpvCapabilityFloatControls2
4183     Возвращает "FloatControls2"
4184   Ветка SpvCapabilityAtomicFloat32AddEXT
4184     Возвращает "AtomicFloat32AddEXT"
4185   Ветка SpvCapabilityAtomicFloat64AddEXT
4185     Возвращает "AtomicFloat64AddEXT"
4186   Ветка SpvCapabilityLongCompositesINTEL
4186     Возвращает "LongCompositesINTEL"
4187   Ветка SpvCapabilityOptNoneEXT
4187     Возвращает "OptNoneEXT"
4188   Ветка SpvCapabilityAtomicFloat16AddEXT
4188     Возвращает "AtomicFloat16AddEXT"
4189   Ветка SpvCapabilityDebugInfoModuleINTEL
4189     Возвращает "DebugInfoModuleINTEL"
4190   Ветка SpvCapabilityBFloat16ConversionINTEL
4190     Возвращает "BFloat16ConversionINTEL"
4191   Ветка SpvCapabilitySplitBarrierINTEL
4191     Возвращает "SplitBarrierINTEL"
4192   Ветка SpvCapabilityArithmeticFenceEXT
4192     Возвращает "ArithmeticFenceEXT"
4193   Ветка SpvCapabilityFPGAClusterAttributesV2INTEL
4193     Возвращает "FPGAClusterAttributesV2INTEL"
4194   Ветка SpvCapabilityFPGAKernelAttributesv2INTEL
4194     Возвращает "FPGAKernelAttributesv2INTEL"
4195   Ветка SpvCapabilityTaskSequenceINTEL
4195     Возвращает "TaskSequenceINTEL"
4196   Ветка SpvCapabilityFPMaxErrorINTEL
4196     Возвращает "FPMaxErrorINTEL"
4197   Ветка SpvCapabilityFPGALatencyControlINTEL
4197     Возвращает "FPGALatencyControlINTEL"
4198   Ветка SpvCapabilityFPGAArgumentInterfacesINTEL
4198     Возвращает "FPGAArgumentInterfacesINTEL"
4199   Ветка SpvCapabilityGlobalVariableHostAccessINTEL
4199     Возвращает "GlobalVariableHostAccessINTEL"
4200   Ветка SpvCapabilityGlobalVariableFPGADecorationsINTEL
4200     Возвращает "GlobalVariableFPGADecorationsINTEL"
4201   Ветка SpvCapabilitySubgroupBufferPrefetchINTEL
4201     Возвращает "SubgroupBufferPrefetchINTEL"
4202   Ветка SpvCapabilitySubgroup2DBlockIOINTEL
4202     Возвращает "Subgroup2DBlockIOINTEL"
4203   Ветка SpvCapabilitySubgroup2DBlockTransformINTEL
4203     Возвращает "Subgroup2DBlockTransformINTEL"
4204   Ветка SpvCapabilitySubgroup2DBlockTransposeINTEL
4204     Возвращает "Subgroup2DBlockTransposeINTEL"
4205   Ветка SpvCapabilitySubgroupMatrixMultiplyAccumulateINTEL
4205     Возвращает "SubgroupMatrixMultiplyAccumulateINTEL"
4206   Ветка SpvCapabilityTernaryBitwiseFunctionINTEL
4206     Возвращает "TernaryBitwiseFunctionINTEL"
4207   Ветка SpvCapabilityGroupUniformArithmeticKHR
4207     Возвращает "GroupUniformArithmeticKHR"
4208   Ветка SpvCapabilityTensorFloat32RoundingINTEL
4208     Возвращает "TensorFloat32RoundingINTEL"
4209   Ветка SpvCapabilityMaskedGatherScatterINTEL
4209     Возвращает "MaskedGatherScatterINTEL"
4210   Ветка SpvCapabilityCacheControlsINTEL
4210     Возвращает "CacheControlsINTEL"
4211   Ветка SpvCapabilityRegisterLimitsINTEL
4211     Возвращает "RegisterLimitsINTEL"
4212   Ветка SpvCapabilityBindlessImagesINTEL
4212     Возвращает "BindlessImagesINTEL"
4213   Ветка default
4213     Возвращает "Unknown"
```

<a id="sym-1936958"></a>

## SpvRayQueryIntersectionToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4217 · function

```
const char * SpvRayQueryIntersectionToString(SpvRayQueryIntersection value)
```

AST · строки 4217–4223

```
4218 Выбор ветви — switch (value)
4219   Ветка SpvRayQueryIntersectionRayQueryCandidateIntersectionKHR
4219     Возвращает "RayQueryCandidateIntersectionKHR"
4220   Ветка SpvRayQueryIntersectionRayQueryCommittedIntersectionKHR
4220     Возвращает "RayQueryCommittedIntersectionKHR"
4221   Ветка default
4221     Возвращает "Unknown"
```

<a id="sym-1936959"></a>

## SpvRayQueryCommittedIntersectionTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4225 · function

```
const char * SpvRayQueryCommittedIntersectionTypeToString(SpvRayQueryCommittedIntersectionType value)
```

AST · строки 4225–4232

```
4226 Выбор ветви — switch (value)
4227   Ветка SpvRayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionNoneKHR
4227     Возвращает "RayQueryCommittedIntersectionNoneKHR"
4228   Ветка SpvRayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionTriangleKHR
4228     Возвращает "RayQueryCommittedIntersectionTriangleKHR"
4229   Ветка SpvRayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionGeneratedKHR
4229     Возвращает "RayQueryCommittedIntersectionGeneratedKHR"
4230   Ветка default
4230     Возвращает "Unknown"
```

<a id="sym-1936960"></a>

## SpvRayQueryCandidateIntersectionTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4234 · function

```
const char * SpvRayQueryCandidateIntersectionTypeToString(SpvRayQueryCandidateIntersectionType value)
```

AST · строки 4234–4240

```
4235 Выбор ветви — switch (value)
4236   Ветка SpvRayQueryCandidateIntersectionTypeRayQueryCandidateIntersectionTriangleKHR
4236     Возвращает "RayQueryCandidateIntersectionTriangleKHR"
4237   Ветка SpvRayQueryCandidateIntersectionTypeRayQueryCandidateIntersectionAABBKHR
4237     Возвращает "RayQueryCandidateIntersectionAABBKHR"
4238   Ветка default
4238     Возвращает "Unknown"
```

<a id="sym-1936961"></a>

## SpvFPDenormModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4242 · function

```
const char * SpvFPDenormModeToString(SpvFPDenormMode value)
```

AST · строки 4242–4248

```
4243 Выбор ветви — switch (value)
4244   Ветка SpvFPDenormModePreserve
4244     Возвращает "Preserve"
4245   Ветка SpvFPDenormModeFlushToZero
4245     Возвращает "FlushToZero"
4246   Ветка default
4246     Возвращает "Unknown"
```

<a id="sym-1936962"></a>

## SpvFPOperationModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4250 · function

```
const char * SpvFPOperationModeToString(SpvFPOperationMode value)
```

AST · строки 4250–4256

```
4251 Выбор ветви — switch (value)
4252   Ветка SpvFPOperationModeIEEE
4252     Возвращает "IEEE"
4253   Ветка SpvFPOperationModeALT
4253     Возвращает "ALT"
4254   Ветка default
4254     Возвращает "Unknown"
```

<a id="sym-1936963"></a>

## SpvQuantizationModesToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4258 · function

```
const char * SpvQuantizationModesToString(SpvQuantizationModes value)
```

AST · строки 4258–4270

```
4259 Выбор ветви — switch (value)
4260   Ветка SpvQuantizationModesTRN
4260     Возвращает "TRN"
4261   Ветка SpvQuantizationModesTRN_ZERO
4261     Возвращает "TRN_ZERO"
4262   Ветка SpvQuantizationModesRND
4262     Возвращает "RND"
4263   Ветка SpvQuantizationModesRND_ZERO
4263     Возвращает "RND_ZERO"
4264   Ветка SpvQuantizationModesRND_INF
4264     Возвращает "RND_INF"
4265   Ветка SpvQuantizationModesRND_MIN_INF
4265     Возвращает "RND_MIN_INF"
4266   Ветка SpvQuantizationModesRND_CONV
4266     Возвращает "RND_CONV"
4267   Ветка SpvQuantizationModesRND_CONV_ODD
4267     Возвращает "RND_CONV_ODD"
4268   Ветка default
4268     Возвращает "Unknown"
```

<a id="sym-1936964"></a>

## SpvOverflowModesToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4272 · function

```
const char * SpvOverflowModesToString(SpvOverflowModes value)
```

AST · строки 4272–4280

```
4273 Выбор ветви — switch (value)
4274   Ветка SpvOverflowModesWRAP
4274     Возвращает "WRAP"
4275   Ветка SpvOverflowModesSAT
4275     Возвращает "SAT"
4276   Ветка SpvOverflowModesSAT_ZERO
4276     Возвращает "SAT_ZERO"
4277   Ветка SpvOverflowModesSAT_SYM
4277     Возвращает "SAT_SYM"
4278   Ветка default
4278     Возвращает "Unknown"
```

<a id="sym-1936965"></a>

## SpvPackedVectorFormatToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4282 · function

```
const char * SpvPackedVectorFormatToString(SpvPackedVectorFormat value)
```

AST · строки 4282–4287

```
4283 Выбор ветви — switch (value)
4284   Ветка SpvPackedVectorFormatPackedVectorFormat4x8Bit
4284     Возвращает "PackedVectorFormat4x8Bit"
4285   Ветка default
4285     Возвращает "Unknown"
```

<a id="sym-1936966"></a>

## SpvCooperativeMatrixLayoutToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4289 · function

```
const char * SpvCooperativeMatrixLayoutToString(SpvCooperativeMatrixLayout value)
```

AST · строки 4289–4297

```
4290 Выбор ветви — switch (value)
4291   Ветка SpvCooperativeMatrixLayoutRowMajorKHR
4291     Возвращает "RowMajorKHR"
4292   Ветка SpvCooperativeMatrixLayoutColumnMajorKHR
4292     Возвращает "ColumnMajorKHR"
4293   Ветка SpvCooperativeMatrixLayoutRowBlockedInterleavedARM
4293     Возвращает "RowBlockedInterleavedARM"
4294   Ветка SpvCooperativeMatrixLayoutColumnBlockedInterleavedARM
4294     Возвращает "ColumnBlockedInterleavedARM"
4295   Ветка default
4295     Возвращает "Unknown"
```

<a id="sym-1936967"></a>

## SpvCooperativeMatrixUseToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4299 · function

```
const char * SpvCooperativeMatrixUseToString(SpvCooperativeMatrixUse value)
```

AST · строки 4299–4306

```
4300 Выбор ветви — switch (value)
4301   Ветка SpvCooperativeMatrixUseMatrixAKHR
4301     Возвращает "MatrixAKHR"
4302   Ветка SpvCooperativeMatrixUseMatrixBKHR
4302     Возвращает "MatrixBKHR"
4303   Ветка SpvCooperativeMatrixUseMatrixAccumulatorKHR
4303     Возвращает "MatrixAccumulatorKHR"
4304   Ветка default
4304     Возвращает "Unknown"
```

<a id="sym-1936968"></a>

## SpvTensorClampModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4308 · function

```
const char * SpvTensorClampModeToString(SpvTensorClampMode value)
```

AST · строки 4308–4317

```
4309 Выбор ветви — switch (value)
4310   Ветка SpvTensorClampModeUndefined
4310     Возвращает "Undefined"
4311   Ветка SpvTensorClampModeConstant
4311     Возвращает "Constant"
4312   Ветка SpvTensorClampModeClampToEdge
4312     Возвращает "ClampToEdge"
4313   Ветка SpvTensorClampModeRepeat
4313     Возвращает "Repeat"
4314   Ветка SpvTensorClampModeRepeatMirrored
4314     Возвращает "RepeatMirrored"
4315   Ветка default
4315     Возвращает "Unknown"
```

<a id="sym-1936969"></a>

## SpvInitializationModeQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4319 · function

```
const char * SpvInitializationModeQualifierToString(SpvInitializationModeQualifier value)
```

AST · строки 4319–4325

```
4320 Выбор ветви — switch (value)
4321   Ветка SpvInitializationModeQualifierInitOnDeviceReprogramINTEL
4321     Возвращает "InitOnDeviceReprogramINTEL"
4322   Ветка SpvInitializationModeQualifierInitOnDeviceResetINTEL
4322     Возвращает "InitOnDeviceResetINTEL"
4323   Ветка default
4323     Возвращает "Unknown"
```

<a id="sym-1936970"></a>

## SpvHostAccessQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4327 · function

```
const char * SpvHostAccessQualifierToString(SpvHostAccessQualifier value)
```

AST · строки 4327–4335

```
4328 Выбор ветви — switch (value)
4329   Ветка SpvHostAccessQualifierNoneINTEL
4329     Возвращает "NoneINTEL"
4330   Ветка SpvHostAccessQualifierReadINTEL
4330     Возвращает "ReadINTEL"
4331   Ветка SpvHostAccessQualifierWriteINTEL
4331     Возвращает "WriteINTEL"
4332   Ветка SpvHostAccessQualifierReadWriteINTEL
4332     Возвращает "ReadWriteINTEL"
4333   Ветка default
4333     Возвращает "Unknown"
```

<a id="sym-1936971"></a>

## SpvLoadCacheControlToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4337 · function

```
const char * SpvLoadCacheControlToString(SpvLoadCacheControl value)
```

AST · строки 4337–4346

```
4338 Выбор ветви — switch (value)
4339   Ветка SpvLoadCacheControlUncachedINTEL
4339     Возвращает "UncachedINTEL"
4340   Ветка SpvLoadCacheControlCachedINTEL
4340     Возвращает "CachedINTEL"
4341   Ветка SpvLoadCacheControlStreamingINTEL
4341     Возвращает "StreamingINTEL"
4342   Ветка SpvLoadCacheControlInvalidateAfterReadINTEL
4342     Возвращает "InvalidateAfterReadINTEL"
4343   Ветка SpvLoadCacheControlConstCachedINTEL
4343     Возвращает "ConstCachedINTEL"
4344   Ветка default
4344     Возвращает "Unknown"
```

<a id="sym-1936972"></a>

## SpvStoreCacheControlToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4348 · function

```
const char * SpvStoreCacheControlToString(SpvStoreCacheControl value)
```

AST · строки 4348–4356

```
4349 Выбор ветви — switch (value)
4350   Ветка SpvStoreCacheControlUncachedINTEL
4350     Возвращает "UncachedINTEL"
4351   Ветка SpvStoreCacheControlWriteThroughINTEL
4351     Возвращает "WriteThroughINTEL"
4352   Ветка SpvStoreCacheControlWriteBackINTEL
4352     Возвращает "WriteBackINTEL"
4353   Ветка SpvStoreCacheControlStreamingINTEL
4353     Возвращает "StreamingINTEL"
4354   Ветка default
4354     Возвращает "Unknown"
```

<a id="sym-1936973"></a>

## SpvNamedMaximumNumberOfRegistersToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4358 · function

```
const char * SpvNamedMaximumNumberOfRegistersToString(SpvNamedMaximumNumberOfRegisters value)
```

AST · строки 4358–4363

```
4359 Выбор ветви — switch (value)
4360   Ветка SpvNamedMaximumNumberOfRegistersAutoINTEL
4360     Возвращает "AutoINTEL"
4361   Ветка default
4361     Возвращает "Unknown"
```

<a id="sym-1936974"></a>

## SpvFPEncodingToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4365 · function

```
const char * SpvFPEncodingToString(SpvFPEncoding value)
```

AST · строки 4365–4372

```
4366 Выбор ветви — switch (value)
4367   Ветка SpvFPEncodingBFloat16KHR
4367     Возвращает "BFloat16KHR"
4368   Ветка SpvFPEncodingFloat8E4M3EXT
4368     Возвращает "Float8E4M3EXT"
4369   Ветка SpvFPEncodingFloat8E5M2EXT
4369     Возвращает "Float8E5M2EXT"
4370   Ветка default
4370     Возвращает "Unknown"
```

<a id="sym-1936975"></a>

## SpvCooperativeVectorMatrixLayoutToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4374 · function

```
const char * SpvCooperativeVectorMatrixLayoutToString(SpvCooperativeVectorMatrixLayout value)
```

AST · строки 4374–4382

```
4375 Выбор ветви — switch (value)
4376   Ветка SpvCooperativeVectorMatrixLayoutRowMajorNV
4376     Возвращает "RowMajorNV"
4377   Ветка SpvCooperativeVectorMatrixLayoutColumnMajorNV
4377     Возвращает "ColumnMajorNV"
4378   Ветка SpvCooperativeVectorMatrixLayoutInferencingOptimalNV
4378     Возвращает "InferencingOptimalNV"
4379   Ветка SpvCooperativeVectorMatrixLayoutTrainingOptimalNV
4379     Возвращает "TrainingOptimalNV"
4380   Ветка default
4380     Возвращает "Unknown"
```

<a id="sym-1936976"></a>

## SpvComponentTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4384 · function

```
const char * SpvComponentTypeToString(SpvComponentType value)
```

AST · строки 4384–4403

```
4385 Выбор ветви — switch (value)
4386   Ветка SpvComponentTypeFloat16NV
4386     Возвращает "Float16NV"
4387   Ветка SpvComponentTypeFloat32NV
4387     Возвращает "Float32NV"
4388   Ветка SpvComponentTypeFloat64NV
4388     Возвращает "Float64NV"
4389   Ветка SpvComponentTypeSignedInt8NV
4389     Возвращает "SignedInt8NV"
4390   Ветка SpvComponentTypeSignedInt16NV
4390     Возвращает "SignedInt16NV"
4391   Ветка SpvComponentTypeSignedInt32NV
4391     Возвращает "SignedInt32NV"
4392   Ветка SpvComponentTypeSignedInt64NV
4392     Возвращает "SignedInt64NV"
4393   Ветка SpvComponentTypeUnsignedInt8NV
4393     Возвращает "UnsignedInt8NV"
4394   Ветка SpvComponentTypeUnsignedInt16NV
4394     Возвращает "UnsignedInt16NV"
4395   Ветка SpvComponentTypeUnsignedInt32NV
4395     Возвращает "UnsignedInt32NV"
4396   Ветка SpvComponentTypeUnsignedInt64NV
4396     Возвращает "UnsignedInt64NV"
4397   Ветка SpvComponentTypeSignedInt8PackedNV
4397     Возвращает "SignedInt8PackedNV"
4398   Ветка SpvComponentTypeUnsignedInt8PackedNV
4398     Возвращает "UnsignedInt8PackedNV"
4399   Ветка SpvComponentTypeFloatE4M3NV
4399     Возвращает "FloatE4M3NV"
4400   Ветка SpvComponentTypeFloatE5M2NV
4400     Возвращает "FloatE5M2NV"
4401   Ветка default
4401     Возвращает "Unknown"
```

<a id="sym-1936977"></a>

## SpvOpToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.h, строка 4405 · function

```
const char * SpvOpToString(SpvOp value)
```

AST · строки 4405–5217

```
4406 Выбор ветви — switch (value)
4407   Ветка SpvOpNop
4407     Возвращает "OpNop"
4408   Ветка SpvOpUndef
4408     Возвращает "OpUndef"
4409   Ветка SpvOpSourceContinued
4409     Возвращает "OpSourceContinued"
4410   Ветка SpvOpSource
4410     Возвращает "OpSource"
4411   Ветка SpvOpSourceExtension
4411     Возвращает "OpSourceExtension"
4412   Ветка SpvOpName
4412     Возвращает "OpName"
4413   Ветка SpvOpMemberName
4413     Возвращает "OpMemberName"
4414   Ветка SpvOpString
4414     Возвращает "OpString"
4415   Ветка SpvOpLine
4415     Возвращает "OpLine"
4416   Ветка SpvOpExtension
4416     Возвращает "OpExtension"
4417   Ветка SpvOpExtInstImport
4417     Возвращает "OpExtInstImport"
4418   Ветка SpvOpExtInst
4418     Возвращает "OpExtInst"
4419   Ветка SpvOpMemoryModel
4419     Возвращает "OpMemoryModel"
4420   Ветка SpvOpEntryPoint
4420     Возвращает "OpEntryPoint"
4421   Ветка SpvOpExecutionMode
4421     Возвращает "OpExecutionMode"
4422   Ветка SpvOpCapability
4422     Возвращает "OpCapability"
4423   Ветка SpvOpTypeVoid
4423     Возвращает "OpTypeVoid"
4424   Ветка SpvOpTypeBool
4424     Возвращает "OpTypeBool"
4425   Ветка SpvOpTypeInt
4425     Возвращает "OpTypeInt"
4426   Ветка SpvOpTypeFloat
4426     Возвращает "OpTypeFloat"
4427   Ветка SpvOpTypeVector
4427     Возвращает "OpTypeVector"
4428   Ветка SpvOpTypeMatrix
4428     Возвращает "OpTypeMatrix"
4429   Ветка SpvOpTypeImage
4429     Возвращает "OpTypeImage"
4430   Ветка SpvOpTypeSampler
4430     Возвращает "OpTypeSampler"
4431   Ветка SpvOpTypeSampledImage
4431     Возвращает "OpTypeSampledImage"
4432   Ветка SpvOpTypeArray
4432     Возвращает "OpTypeArray"
4433   Ветка SpvOpTypeRuntimeArray
4433     Возвращает "OpTypeRuntimeArray"
4434   Ветка SpvOpTypeStruct
4434     Возвращает "OpTypeStruct"
4435   Ветка SpvOpTypeOpaque
4435     Возвращает "OpTypeOpaque"
4436   Ветка SpvOpTypePointer
4436     Возвращает "OpTypePointer"
4437   Ветка SpvOpTypeFunction
4437     Возвращает "OpTypeFunction"
4438   Ветка SpvOpTypeEvent
4438     Возвращает "OpTypeEvent"
4439   Ветка SpvOpTypeDeviceEvent
4439     Возвращает "OpTypeDeviceEvent"
4440   Ветка SpvOpTypeReserveId
4440     Возвращает "OpTypeReserveId"
4441   Ветка SpvOpTypeQueue
4441     Возвращает "OpTypeQueue"
4442   Ветка SpvOpTypePipe
4442     Возвращает "OpTypePipe"
4443   Ветка SpvOpTypeForwardPointer
4443     Возвращает "OpTypeForwardPointer"
4444   Ветка SpvOpConstantTrue
4444     Возвращает "OpConstantTrue"
4445   Ветка SpvOpConstantFalse
4445     Возвращает "OpConstantFalse"
4446   Ветка SpvOpConstant
4446     Возвращает "OpConstant"
4447   Ветка SpvOpConstantComposite
4447     Возвращает "OpConstantComposite"
4448   Ветка SpvOpConstantSampler
4448     Возвращает "OpConstantSampler"
4449   Ветка SpvOpConstantNull
4449     Возвращает "OpConstantNull"
4450   Ветка SpvOpSpecConstantTrue
4450     Возвращает "OpSpecConstantTrue"
4451   Ветка SpvOpSpecConstantFalse
4451     Возвращает "OpSpecConstantFalse"
4452   Ветка SpvOpSpecConstant
4452     Возвращает "OpSpecConstant"
4453   Ветка SpvOpSpecConstantComposite
4453     Возвращает "OpSpecConstantComposite"
4454   Ветка SpvOpSpecConstantOp
4454     Возвращает "OpSpecConstantOp"
4455   Ветка SpvOpFunction
4455     Возвращает "OpFunction"
4456   Ветка SpvOpFunctionParameter
4456     Возвращает "OpFunctionParameter"
4457   Ветка SpvOpFunctionEnd
4457     Возвращает "OpFunctionEnd"
4458   Ветка SpvOpFunctionCall
4458     Возвращает "OpFunctionCall"
4459   Ветка SpvOpVariable
4459     Возвращает "OpVariable"
4460   Ветка SpvOpImageTexelPointer
4460     Возвращает "OpImageTexelPointer"
4461   Ветка SpvOpLoad
4461     Возвращает "OpLoad"
4462   Ветка SpvOpStore
4462     Возвращает "OpStore"
4463   Ветка SpvOpCopyMemory
4463     Возвращает "OpCopyMemory"
4464   Ветка SpvOpCopyMemorySized
4464     Возвращает "OpCopyMemorySized"
4465   Ветка SpvOpAccessChain
4465     Возвращает "OpAccessChain"
4466   Ветка SpvOpInBoundsAccessChain
4466     Возвращает "OpInBoundsAccessChain"
4467   Ветка SpvOpPtrAccessChain
4467     Возвращает "OpPtrAccessChain"
4468   Ветка SpvOpArrayLength
4468     Возвращает "OpArrayLength"
4469   Ветка SpvOpGenericPtrMemSemantics
4469     Возвращает "OpGenericPtrMemSemantics"
4470   Ветка SpvOpInBoundsPtrAccessChain
4470     Возвращает "OpInBoundsPtrAccessChain"
4471   Ветка SpvOpDecorate
4471     Возвращает "OpDecorate"
4472   Ветка SpvOpMemberDecorate
4472     Возвращает "OpMemberDecorate"
4473   Ветка SpvOpDecorationGroup
4473     Возвращает "OpDecorationGroup"
4474   Ветка SpvOpGroupDecorate
4474     Возвращает "OpGroupDecorate"
4475   Ветка SpvOpGroupMemberDecorate
4475     Возвращает "OpGroupMemberDecorate"
4476   Ветка SpvOpVectorExtractDynamic
4476     Возвращает "OpVectorExtractDynamic"
4477   Ветка SpvOpVectorInsertDynamic
4477     Возвращает "OpVectorInsertDynamic"
4478   Ветка SpvOpVectorShuffle
4478     Возвращает "OpVectorShuffle"
4479   Ветка SpvOpCompositeConstruct
4479     Возвращает "OpCompositeConstruct"
4480   Ветка SpvOpCompositeExtract
4480     Возвращает "OpCompositeExtract"
4481   Ветка SpvOpCompositeInsert
4481     Возвращает "OpCompositeInsert"
4482   Ветка SpvOpCopyObject
4482     Возвращает "OpCopyObject"
4483   Ветка SpvOpTranspose
4483     Возвращает "OpTranspose"
4484   Ветка SpvOpSampledImage
4484     Возвращает "OpSampledImage"
4485   Ветка SpvOpImageSampleImplicitLod
4485     Возвращает "OpImageSampleImplicitLod"
4486   Ветка SpvOpImageSampleExplicitLod
4486     Возвращает "OpImageSampleExplicitLod"
4487   Ветка SpvOpImageSampleDrefImplicitLod
4487     Возвращает "OpImageSampleDrefImplicitLod"
4488   Ветка SpvOpImageSampleDrefExplicitLod
4488     Возвращает "OpImageSampleDrefExplicitLod"
4489   Ветка SpvOpImageSampleProjImplicitLod
4489     Возвращает "OpImageSampleProjImplicitLod"
4490   Ветка SpvOpImageSampleProjExplicitLod
4490     Возвращает "OpImageSampleProjExplicitLod"
4491   Ветка SpvOpImageSampleProjDrefImplicitLod
4491     Возвращает "OpImageSampleProjDrefImplicitLod"
4492   Ветка SpvOpImageSampleProjDrefExplicitLod
4492     Возвращает "OpImageSampleProjDrefExplicitLod"
4493   Ветка SpvOpImageFetch
4493     Возвращает "OpImageFetch"
4494   Ветка SpvOpImageGather
4494     Возвращает "OpImageGather"
4495   Ветка SpvOpImageDrefGather
4495     Возвращает "OpImageDrefGather"
4496   Ветка SpvOpImageRead
4496     Возвращает "OpImageRead"
4497   Ветка SpvOpImageWrite
4497     Возвращает "OpImageWrite"
4498   Ветка SpvOpImage
4498     Возвращает "OpImage"
4499   Ветка SpvOpImageQueryFormat
4499     Возвращает "OpImageQueryFormat"
4500   Ветка SpvOpImageQueryOrder
4500     Возвращает "OpImageQueryOrder"
4501   Ветка SpvOpImageQuerySizeLod
4501     Возвращает "OpImageQuerySizeLod"
4502   Ветка SpvOpImageQuerySize
4502     Возвращает "OpImageQuerySize"
4503   Ветка SpvOpImageQueryLod
4503     Возвращает "OpImageQueryLod"
4504   Ветка SpvOpImageQueryLevels
4504     Возвращает "OpImageQueryLevels"
4505   Ветка SpvOpImageQuerySamples
4505     Возвращает "OpImageQuerySamples"
4506   Ветка SpvOpConvertFToU
4506     Возвращает "OpConvertFToU"
4507   Ветка SpvOpConvertFToS
4507     Возвращает "OpConvertFToS"
4508   Ветка SpvOpConvertSToF
4508     Возвращает "OpConvertSToF"
4509   Ветка SpvOpConvertUToF
4509     Возвращает "OpConvertUToF"
4510   Ветка SpvOpUConvert
4510     Возвращает "OpUConvert"
4511   Ветка SpvOpSConvert
4511     Возвращает "OpSConvert"
4512   Ветка SpvOpFConvert
4512     Возвращает "OpFConvert"
4513   Ветка SpvOpQuantizeToF16
4513     Возвращает "OpQuantizeToF16"
4514   Ветка SpvOpConvertPtrToU
4514     Возвращает "OpConvertPtrToU"
4515   Ветка SpvOpSatConvertSToU
4515     Возвращает "OpSatConvertSToU"
4516   Ветка SpvOpSatConvertUToS
4516     Возвращает "OpSatConvertUToS"
4517   Ветка SpvOpConvertUToPtr
4517     Возвращает "OpConvertUToPtr"
4518   Ветка SpvOpPtrCastToGeneric
4518     Возвращает "OpPtrCastToGeneric"
4519   Ветка SpvOpGenericCastToPtr
4519     Возвращает "OpGenericCastToPtr"
4520   Ветка SpvOpGenericCastToPtrExplicit
4520     Возвращает "OpGenericCastToPtrExplicit"
4521   Ветка SpvOpBitcast
4521     Возвращает "OpBitcast"
4522   Ветка SpvOpSNegate
4522     Возвращает "OpSNegate"
4523   Ветка SpvOpFNegate
4523     Возвращает "OpFNegate"
4524   Ветка SpvOpIAdd
4524     Возвращает "OpIAdd"
4525   Ветка SpvOpFAdd
4525     Возвращает "OpFAdd"
4526   Ветка SpvOpISub
4526     Возвращает "OpISub"
4527   Ветка SpvOpFSub
4527     Возвращает "OpFSub"
4528   Ветка SpvOpIMul
4528     Возвращает "OpIMul"
4529   Ветка SpvOpFMul
4529     Возвращает "OpFMul"
4530   Ветка SpvOpUDiv
4530     Возвращает "OpUDiv"
4531   Ветка SpvOpSDiv
4531     Возвращает "OpSDiv"
4532   Ветка SpvOpFDiv
4532     Возвращает "OpFDiv"
4533   Ветка SpvOpUMod
4533     Возвращает "OpUMod"
4534   Ветка SpvOpSRem
4534     Возвращает "OpSRem"
4535   Ветка SpvOpSMod
4535     Возвращает "OpSMod"
4536   Ветка SpvOpFRem
4536     Возвращает "OpFRem"
4537   Ветка SpvOpFMod
4537     Возвращает "OpFMod"
4538   Ветка SpvOpVectorTimesScalar
4538     Возвращает "OpVectorTimesScalar"
4539   Ветка SpvOpMatrixTimesScalar
4539     Возвращает "OpMatrixTimesScalar"
4540   Ветка SpvOpVectorTimesMatrix
4540     Возвращает "OpVectorTimesMatrix"
4541   Ветка SpvOpMatrixTimesVector
4541     Возвращает "OpMatrixTimesVector"
4542   Ветка SpvOpMatrixTimesMatrix
4542     Возвращает "OpMatrixTimesMatrix"
4543   Ветка SpvOpOuterProduct
4543     Возвращает "OpOuterProduct"
4544   Ветка SpvOpDot
4544     Возвращает "OpDot"
4545   Ветка SpvOpIAddCarry
4545     Возвращает "OpIAddCarry"
4546   Ветка SpvOpISubBorrow
4546     Возвращает "OpISubBorrow"
4547   Ветка SpvOpUMulExtended
4547     Возвращает "OpUMulExtended"
4548   Ветка SpvOpSMulExtended
4548     Возвращает "OpSMulExtended"
4549   Ветка SpvOpAny
4549     Возвращает "OpAny"
4550   Ветка SpvOpAll
4550     Возвращает "OpAll"
4551   Ветка SpvOpIsNan
4551     Возвращает "OpIsNan"
4552   Ветка SpvOpIsInf
4552     Возвращает "OpIsInf"
4553   Ветка SpvOpIsFinite
4553     Возвращает "OpIsFinite"
4554   Ветка SpvOpIsNormal
4554     Возвращает "OpIsNormal"
4555   Ветка SpvOpSignBitSet
4555     Возвращает "OpSignBitSet"
4556   Ветка SpvOpLessOrGreater
4556     Возвращает "OpLessOrGreater"
4557   Ветка SpvOpOrdered
4557     Возвращает "OpOrdered"
4558   Ветка SpvOpUnordered
4558     Возвращает "OpUnordered"
4559   Ветка SpvOpLogicalEqual
4559     Возвращает "OpLogicalEqual"
4560   Ветка SpvOpLogicalNotEqual
4560     Возвращает "OpLogicalNotEqual"
4561   Ветка SpvOpLogicalOr
4561     Возвращает "OpLogicalOr"
4562   Ветка SpvOpLogicalAnd
4562     Возвращает "OpLogicalAnd"
4563   Ветка SpvOpLogicalNot
4563     Возвращает "OpLogicalNot"
4564   Ветка SpvOpSelect
4564     Возвращает "OpSelect"
4565   Ветка SpvOpIEqual
4565     Возвращает "OpIEqual"
4566   Ветка SpvOpINotEqual
4566     Возвращает "OpINotEqual"
4567   Ветка SpvOpUGreaterThan
4567     Возвращает "OpUGreaterThan"
4568   Ветка SpvOpSGreaterThan
4568     Возвращает "OpSGreaterThan"
4569   Ветка SpvOpUGreaterThanEqual
4569     Возвращает "OpUGreaterThanEqual"
4570   Ветка SpvOpSGreaterThanEqual
4570     Возвращает "OpSGreaterThanEqual"
4571   Ветка SpvOpULessThan
4571     Возвращает "OpULessThan"
4572   Ветка SpvOpSLessThan
4572     Возвращает "OpSLessThan"
4573   Ветка SpvOpULessThanEqual
4573     Возвращает "OpULessThanEqual"
4574   Ветка SpvOpSLessThanEqual
4574     Возвращает "OpSLessThanEqual"
4575   Ветка SpvOpFOrdEqual
4575     Возвращает "OpFOrdEqual"
4576   Ветка SpvOpFUnordEqual
4576     Возвращает "OpFUnordEqual"
4577   Ветка SpvOpFOrdNotEqual
4577     Возвращает "OpFOrdNotEqual"
4578   Ветка SpvOpFUnordNotEqual
4578     Возвращает "OpFUnordNotEqual"
4579   Ветка SpvOpFOrdLessThan
4579     Возвращает "OpFOrdLessThan"
4580   Ветка SpvOpFUnordLessThan
4580     Возвращает "OpFUnordLessThan"
4581   Ветка SpvOpFOrdGreaterThan
4581     Возвращает "OpFOrdGreaterThan"
4582   Ветка SpvOpFUnordGreaterThan
4582     Возвращает "OpFUnordGreaterThan"
4583   Ветка SpvOpFOrdLessThanEqual
4583     Возвращает "OpFOrdLessThanEqual"
4584   Ветка SpvOpFUnordLessThanEqual
4584     Возвращает "OpFUnordLessThanEqual"
4585   Ветка SpvOpFOrdGreaterThanEqual
4585     Возвращает "OpFOrdGreaterThanEqual"
4586   Ветка SpvOpFUnordGreaterThanEqual
4586     Возвращает "OpFUnordGreaterThanEqual"
4587   Ветка SpvOpShiftRightLogical
4587     Возвращает "OpShiftRightLogical"
4588   Ветка SpvOpShiftRightArithmetic
4588     Возвращает "OpShiftRightArithmetic"
4589   Ветка SpvOpShiftLeftLogical
4589     Возвращает "OpShiftLeftLogical"
4590   Ветка SpvOpBitwiseOr
4590     Возвращает "OpBitwiseOr"
4591   Ветка SpvOpBitwiseXor
4591     Возвращает "OpBitwiseXor"
4592   Ветка SpvOpBitwiseAnd
4592     Возвращает "OpBitwiseAnd"
4593   Ветка SpvOpNot
4593     Возвращает "OpNot"
4594   Ветка SpvOpBitFieldInsert
4594     Возвращает "OpBitFieldInsert"
4595   Ветка SpvOpBitFieldSExtract
4595     Возвращает "OpBitFieldSExtract"
4596   Ветка SpvOpBitFieldUExtract
4596     Возвращает "OpBitFieldUExtract"
4597   Ветка SpvOpBitReverse
4597     Возвращает "OpBitReverse"
4598   Ветка SpvOpBitCount
4598     Возвращает "OpBitCount"
4599   Ветка SpvOpDPdx
4599     Возвращает "OpDPdx"
4600   Ветка SpvOpDPdy
4600     Возвращает "OpDPdy"
4601   Ветка SpvOpFwidth
4601     Возвращает "OpFwidth"
4602   Ветка SpvOpDPdxFine
4602     Возвращает "OpDPdxFine"
4603   Ветка SpvOpDPdyFine
4603     Возвращает "OpDPdyFine"
4604   Ветка SpvOpFwidthFine
4604     Возвращает "OpFwidthFine"
4605   Ветка SpvOpDPdxCoarse
4605     Возвращает "OpDPdxCoarse"
4606   Ветка SpvOpDPdyCoarse
4606     Возвращает "OpDPdyCoarse"
4607   Ветка SpvOpFwidthCoarse
4607     Возвращает "OpFwidthCoarse"
4608   Ветка SpvOpEmitVertex
4608     Возвращает "OpEmitVertex"
4609   Ветка SpvOpEndPrimitive
4609     Возвращает "OpEndPrimitive"
4610   Ветка SpvOpEmitStreamVertex
4610     Возвращает "OpEmitStreamVertex"
4611   Ветка SpvOpEndStreamPrimitive
4611     Возвращает "OpEndStreamPrimitive"
4612   Ветка SpvOpControlBarrier
4612     Возвращает "OpControlBarrier"
4613   Ветка SpvOpMemoryBarrier
4613     Возвращает "OpMemoryBarrier"
4614   Ветка SpvOpAtomicLoad
4614     Возвращает "OpAtomicLoad"
4615   Ветка SpvOpAtomicStore
4615     Возвращает "OpAtomicStore"
4616   Ветка SpvOpAtomicExchange
4616     Возвращает "OpAtomicExchange"
4617   Ветка SpvOpAtomicCompareExchange
4617     Возвращает "OpAtomicCompareExchange"
4618   Ветка SpvOpAtomicCompareExchangeWeak
4618     Возвращает "OpAtomicCompareExchangeWeak"
4619   Ветка SpvOpAtomicIIncrement
4619     Возвращает "OpAtomicIIncrement"
4620   Ветка SpvOpAtomicIDecrement
4620     Возвращает "OpAtomicIDecrement"
4621   Ветка SpvOpAtomicIAdd
4621     Возвращает "OpAtomicIAdd"
4622   Ветка SpvOpAtomicISub
4622     Возвращает "OpAtomicISub"
4623   Ветка SpvOpAtomicSMin
4623     Возвращает "OpAtomicSMin"
4624   Ветка SpvOpAtomicUMin
4624     Возвращает "OpAtomicUMin"
4625   Ветка SpvOpAtomicSMax
4625     Возвращает "OpAtomicSMax"
4626   Ветка SpvOpAtomicUMax
4626     Возвращает "OpAtomicUMax"
4627   Ветка SpvOpAtomicAnd
4627     Возвращает "OpAtomicAnd"
4628   Ветка SpvOpAtomicOr
4628     Возвращает "OpAtomicOr"
4629   Ветка SpvOpAtomicXor
4629     Возвращает "OpAtomicXor"
4630   Ветка SpvOpPhi
4630     Возвращает "OpPhi"
4631   Ветка SpvOpLoopMerge
4631     Возвращает "OpLoopMerge"
4632   Ветка SpvOpSelectionMerge
4632     Возвращает "OpSelectionMerge"
4633   Ветка SpvOpLabel
4633     Возвращает "OpLabel"
4634   Ветка SpvOpBranch
4634     Возвращает "OpBranch"
4635   Ветка SpvOpBranchConditional
4635     Возвращает "OpBranchConditional"
4636   Ветка SpvOpSwitch
4636     Возвращает "OpSwitch"
4637   Ветка SpvOpKill
4637     Возвращает "OpKill"
4638   Ветка SpvOpReturn
4638     Возвращает "OpReturn"
4639   Ветка SpvOpReturnValue
4639     Возвращает "OpReturnValue"
4640   Ветка SpvOpUnreachable
4640     Возвращает "OpUnreachable"
4641   Ветка SpvOpLifetimeStart
4641     Возвращает "OpLifetimeStart"
4642   Ветка SpvOpLifetimeStop
4642     Возвращает "OpLifetimeStop"
4643   Ветка SpvOpGroupAsyncCopy
4643     Возвращает "OpGroupAsyncCopy"
4644   Ветка SpvOpGroupWaitEvents
4644     Возвращает "OpGroupWaitEvents"
4645   Ветка SpvOpGroupAll
4645     Возвращает "OpGroupAll"
4646   Ветка SpvOpGroupAny
4646     Возвращает "OpGroupAny"
4647   Ветка SpvOpGroupBroadcast
4647     Возвращает "OpGroupBroadcast"
4648   Ветка SpvOpGroupIAdd
4648     Возвращает "OpGroupIAdd"
4649   Ветка SpvOpGroupFAdd
4649     Возвращает "OpGroupFAdd"
4650   Ветка SpvOpGroupFMin
4650     Возвращает "OpGroupFMin"
4651   Ветка SpvOpGroupUMin
4651     Возвращает "OpGroupUMin"
4652   Ветка SpvOpGroupSMin
4652     Возвращает "OpGroupSMin"
4653   Ветка SpvOpGroupFMax
4653     Возвращает "OpGroupFMax"
4654   Ветка SpvOpGroupUMax
4654     Возвращает "OpGroupUMax"
4655   Ветка SpvOpGroupSMax
4655     Возвращает "OpGroupSMax"
4656   Ветка SpvOpReadPipe
4656     Возвращает "OpReadPipe"
4657   Ветка SpvOpWritePipe
4657     Возвращает "OpWritePipe"
4658   Ветка SpvOpReservedReadPipe
4658     Возвращает "OpReservedReadPipe"
4659   Ветка SpvOpReservedWritePipe
4659     Возвращает "OpReservedWritePipe"
4660   Ветка SpvOpReserveReadPipePackets
4660     Возвращает "OpReserveReadPipePackets"
4661   Ветка SpvOpReserveWritePipePackets
4661     Возвращает "OpReserveWritePipePackets"
4662   Ветка SpvOpCommitReadPipe
4662     Возвращает "OpCommitReadPipe"
4663   Ветка SpvOpCommitWritePipe
4663     Возвращает "OpCommitWritePipe"
4664   Ветка SpvOpIsValidReserveId
4664     Возвращает "OpIsValidReserveId"
4665   Ветка SpvOpGetNumPipePackets
4665     Возвращает "OpGetNumPipePackets"
4666   Ветка SpvOpGetMaxPipePackets
4666     Возвращает "OpGetMaxPipePackets"
4667   Ветка SpvOpGroupReserveReadPipePackets
4667     Возвращает "OpGroupReserveReadPipePackets"
4668   Ветка SpvOpGroupReserveWritePipePackets
4668     Возвращает "OpGroupReserveWritePipePackets"
4669   Ветка SpvOpGroupCommitReadPipe
4669     Возвращает "OpGroupCommitReadPipe"
4670   Ветка SpvOpGroupCommitWritePipe
4670     Возвращает "OpGroupCommitWritePipe"
4671   Ветка SpvOpEnqueueMarker
4671     Возвращает "OpEnqueueMarker"
4672   Ветка SpvOpEnqueueKernel
4672     Возвращает "OpEnqueueKernel"
4673   Ветка SpvOpGetKernelNDrangeSubGroupCount
4673     Возвращает "OpGetKernelNDrangeSubGroupCount"
4674   Ветка SpvOpGetKernelNDrangeMaxSubGroupSize
4674     Возвращает "OpGetKernelNDrangeMaxSubGroupSize"
4675   Ветка SpvOpGetKernelWorkGroupSize
4675     Возвращает "OpGetKernelWorkGroupSize"
4676   Ветка SpvOpGetKernelPreferredWorkGroupSizeMultiple
4676     Возвращает "OpGetKernelPreferredWorkGroupSizeMultiple"
4677   Ветка SpvOpRetainEvent
4677     Возвращает "OpRetainEvent"
4678   Ветка SpvOpReleaseEvent
4678     Возвращает "OpReleaseEvent"
4679   Ветка SpvOpCreateUserEvent
4679     Возвращает "OpCreateUserEvent"
4680   Ветка SpvOpIsValidEvent
4680     Возвращает "OpIsValidEvent"
4681   Ветка SpvOpSetUserEventStatus
4681     Возвращает "OpSetUserEventStatus"
4682   Ветка SpvOpCaptureEventProfilingInfo
4682     Возвращает "OpCaptureEventProfilingInfo"
4683   Ветка SpvOpGetDefaultQueue
4683     Возвращает "OpGetDefaultQueue"
4684   Ветка SpvOpBuildNDRange
4684     Возвращает "OpBuildNDRange"
4685   Ветка SpvOpImageSparseSampleImplicitLod
4685     Возвращает "OpImageSparseSampleImplicitLod"
4686   Ветка SpvOpImageSparseSampleExplicitLod
4686     Возвращает "OpImageSparseSampleExplicitLod"
4687   Ветка SpvOpImageSparseSampleDrefImplicitLod
4687     Возвращает "OpImageSparseSampleDrefImplicitLod"
4688   Ветка SpvOpImageSparseSampleDrefExplicitLod
4688     Возвращает "OpImageSparseSampleDrefExplicitLod"
4689   Ветка SpvOpImageSparseSampleProjImplicitLod
4689     Возвращает "OpImageSparseSampleProjImplicitLod"
4690   Ветка SpvOpImageSparseSampleProjExplicitLod
4690     Возвращает "OpImageSparseSampleProjExplicitLod"
4691   Ветка SpvOpImageSparseSampleProjDrefImplicitLod
4691     Возвращает "OpImageSparseSampleProjDrefImplicitLod"
4692   Ветка SpvOpImageSparseSampleProjDrefExplicitLod
4692     Возвращает "OpImageSparseSampleProjDrefExplicitLod"
4693   Ветка SpvOpImageSparseFetch
4693     Возвращает "OpImageSparseFetch"
4694   Ветка SpvOpImageSparseGather
4694     Возвращает "OpImageSparseGather"
4695   Ветка SpvOpImageSparseDrefGather
4695     Возвращает "OpImageSparseDrefGather"
4696   Ветка SpvOpImageSparseTexelsResident
4696     Возвращает "OpImageSparseTexelsResident"
4697   Ветка SpvOpNoLine
4697     Возвращает "OpNoLine"
4698   Ветка SpvOpAtomicFlagTestAndSet
4698     Возвращает "OpAtomicFlagTestAndSet"
4699   Ветка SpvOpAtomicFlagClear
4699     Возвращает "OpAtomicFlagClear"
4700   Ветка SpvOpImageSparseRead
4700     Возвращает "OpImageSparseRead"
4701   Ветка SpvOpSizeOf
4701     Возвращает "OpSizeOf"
4702   Ветка SpvOpTypePipeStorage
4702     Возвращает "OpTypePipeStorage"
4703   Ветка SpvOpConstantPipeStorage
4703     Возвращает "OpConstantPipeStorage"
4704   Ветка SpvOpCreatePipeFromPipeStorage
4704     Возвращает "OpCreatePipeFromPipeStorage"
4705   Ветка SpvOpGetKernelLocalSizeForSubgroupCount
4705     Возвращает "OpGetKernelLocalSizeForSubgroupCount"
4706   Ветка SpvOpGetKernelMaxNumSubgroups
4706     Возвращает "OpGetKernelMaxNumSubgroups"
4707   Ветка SpvOpTypeNamedBarrier
4707     Возвращает "OpTypeNamedBarrier"
4708   Ветка SpvOpNamedBarrierInitialize
4708     Возвращает "OpNamedBarrierInitialize"
4709   Ветка SpvOpMemoryNamedBarrier
4709     Возвращает "OpMemoryNamedBarrier"
4710   Ветка SpvOpModuleProcessed
4710     Возвращает "OpModuleProcessed"
4711   Ветка SpvOpExecutionModeId
4711     Возвращает "OpExecutionModeId"
4712   Ветка SpvOpDecorateId
4712     Возвращает "OpDecorateId"
4713   Ветка SpvOpGroupNonUniformElect
4713     Возвращает "OpGroupNonUniformElect"
4714   Ветка SpvOpGroupNonUniformAll
4714     Возвращает "OpGroupNonUniformAll"
4715   Ветка SpvOpGroupNonUniformAny
4715     Возвращает "OpGroupNonUniformAny"
4716   Ветка SpvOpGroupNonUniformAllEqual
4716     Возвращает "OpGroupNonUniformAllEqual"
4717   Ветка SpvOpGroupNonUniformBroadcast
4717     Возвращает "OpGroupNonUniformBroadcast"
4718   Ветка SpvOpGroupNonUniformBroadcastFirst
4718     Возвращает "OpGroupNonUniformBroadcastFirst"
4719   Ветка SpvOpGroupNonUniformBallot
4719     Возвращает "OpGroupNonUniformBallot"
4720   Ветка SpvOpGroupNonUniformInverseBallot
4720     Возвращает "OpGroupNonUniformInverseBallot"
4721   Ветка SpvOpGroupNonUniformBallotBitExtract
4721     Возвращает "OpGroupNonUniformBallotBitExtract"
4722   Ветка SpvOpGroupNonUniformBallotBitCount
4722     Возвращает "OpGroupNonUniformBallotBitCount"
4723   Ветка SpvOpGroupNonUniformBallotFindLSB
4723     Возвращает "OpGroupNonUniformBallotFindLSB"
4724   Ветка SpvOpGroupNonUniformBallotFindMSB
4724     Возвращает "OpGroupNonUniformBallotFindMSB"
4725   Ветка SpvOpGroupNonUniformShuffle
4725     Возвращает "OpGroupNonUniformShuffle"
4726   Ветка SpvOpGroupNonUniformShuffleXor
4726     Возвращает "OpGroupNonUniformShuffleXor"
4727   Ветка SpvOpGroupNonUniformShuffleUp
4727     Возвращает "OpGroupNonUniformShuffleUp"
4728   Ветка SpvOpGroupNonUniformShuffleDown
4728     Возвращает "OpGroupNonUniformShuffleDown"
4729   Ветка SpvOpGroupNonUniformIAdd
4729     Возвращает "OpGroupNonUniformIAdd"
4730   Ветка SpvOpGroupNonUniformFAdd
4730     Возвращает "OpGroupNonUniformFAdd"
4731   Ветка SpvOpGroupNonUniformIMul
4731     Возвращает "OpGroupNonUniformIMul"
4732   Ветка SpvOpGroupNonUniformFMul
4732     Возвращает "OpGroupNonUniformFMul"
4733   Ветка SpvOpGroupNonUniformSMin
4733     Возвращает "OpGroupNonUniformSMin"
4734   Ветка SpvOpGroupNonUniformUMin
4734     Возвращает "OpGroupNonUniformUMin"
4735   Ветка SpvOpGroupNonUniformFMin
4735     Возвращает "OpGroupNonUniformFMin"
4736   Ветка SpvOpGroupNonUniformSMax
4736     Возвращает "OpGroupNonUniformSMax"
4737   Ветка SpvOpGroupNonUniformUMax
4737     Возвращает "OpGroupNonUniformUMax"
4738   Ветка SpvOpGroupNonUniformFMax
4738     Возвращает "OpGroupNonUniformFMax"
4739   Ветка SpvOpGroupNonUniformBitwiseAnd
4739     Возвращает "OpGroupNonUniformBitwiseAnd"
4740   Ветка SpvOpGroupNonUniformBitwiseOr
4740     Возвращает "OpGroupNonUniformBitwiseOr"
4741   Ветка SpvOpGroupNonUniformBitwiseXor
4741     Возвращает "OpGroupNonUniformBitwiseXor"
4742   Ветка SpvOpGroupNonUniformLogicalAnd
4742     Возвращает "OpGroupNonUniformLogicalAnd"
4743   Ветка SpvOpGroupNonUniformLogicalOr
4743     Возвращает "OpGroupNonUniformLogicalOr"
4744   Ветка SpvOpGroupNonUniformLogicalXor
4744     Возвращает "OpGroupNonUniformLogicalXor"
4745   Ветка SpvOpGroupNonUniformQuadBroadcast
4745     Возвращает "OpGroupNonUniformQuadBroadcast"
4746   Ветка SpvOpGroupNonUniformQuadSwap
4746     Возвращает "OpGroupNonUniformQuadSwap"
4747   Ветка SpvOpCopyLogical
4747     Возвращает "OpCopyLogical"
4748   Ветка SpvOpPtrEqual
4748     Возвращает "OpPtrEqual"
4749   Ветка SpvOpPtrNotEqual
4749     Возвращает "OpPtrNotEqual"
4750   Ветка SpvOpPtrDiff
4750     Возвращает "OpPtrDiff"
4751   Ветка SpvOpColorAttachmentReadEXT
4751     Возвращает "OpColorAttachmentReadEXT"
4752   Ветка SpvOpDepthAttachmentReadEXT
4752     Возвращает "OpDepthAttachmentReadEXT"
4753   Ветка SpvOpStencilAttachmentReadEXT
4753     Возвращает "OpStencilAttachmentReadEXT"
4754   Ветка SpvOpTypeTensorARM
4754     Возвращает "OpTypeTensorARM"
4755   Ветка SpvOpTensorReadARM
4755     Возвращает "OpTensorReadARM"
4756   Ветка SpvOpTensorWriteARM
4756     Возвращает "OpTensorWriteARM"
4757   Ветка SpvOpTensorQuerySizeARM
4757     Возвращает "OpTensorQuerySizeARM"
4758   Ветка SpvOpGraphConstantARM
4758     Возвращает "OpGraphConstantARM"
4759   Ветка SpvOpGraphEntryPointARM
4759     Возвращает "OpGraphEntryPointARM"
4760   Ветка SpvOpGraphARM
4760     Возвращает "OpGraphARM"
4761   Ветка SpvOpGraphInputARM
4761     Возвращает "OpGraphInputARM"
4762   Ветка SpvOpGraphSetOutputARM
4762     Возвращает "OpGraphSetOutputARM"
4763   Ветка SpvOpGraphEndARM
4763     Возвращает "OpGraphEndARM"
4764   Ветка SpvOpTypeGraphARM
4764     Возвращает "OpTypeGraphARM"
4765   Ветка SpvOpTerminateInvocation
4765     Возвращает "OpTerminateInvocation"
4766   Ветка SpvOpTypeUntypedPointerKHR
4766     Возвращает "OpTypeUntypedPointerKHR"
4767   Ветка SpvOpUntypedVariableKHR
4767     Возвращает "OpUntypedVariableKHR"
4768   Ветка SpvOpUntypedAccessChainKHR
4768     Возвращает "OpUntypedAccessChainKHR"
4769   Ветка SpvOpUntypedInBoundsAccessChainKHR
4769     Возвращает "OpUntypedInBoundsAccessChainKHR"
4770   Ветка SpvOpSubgroupBallotKHR
4770     Возвращает "OpSubgroupBallotKHR"
4771   Ветка SpvOpSubgroupFirstInvocationKHR
4771     Возвращает "OpSubgroupFirstInvocationKHR"
4772   Ветка SpvOpUntypedPtrAccessChainKHR
4772     Возвращает "OpUntypedPtrAccessChainKHR"
4773   Ветка SpvOpUntypedInBoundsPtrAccessChainKHR
4773     Возвращает "OpUntypedInBoundsPtrAccessChainKHR"
4774   Ветка SpvOpUntypedArrayLengthKHR
4774     Возвращает "OpUntypedArrayLengthKHR"
4775   Ветка SpvOpUntypedPrefetchKHR
4775     Возвращает "OpUntypedPrefetchKHR"
4776   Ветка SpvOpSubgroupAllKHR
4776     Возвращает "OpSubgroupAllKHR"
4777   Ветка SpvOpSubgroupAnyKHR
4777     Возвращает "OpSubgroupAnyKHR"
4778   Ветка SpvOpSubgroupAllEqualKHR
4778     Возвращает "OpSubgroupAllEqualKHR"
4779   Ветка SpvOpGroupNonUniformRotateKHR
4779     Возвращает "OpGroupNonUniformRotateKHR"
4780   Ветка SpvOpSubgroupReadInvocationKHR
4780     Возвращает "OpSubgroupReadInvocationKHR"
4781   Ветка SpvOpExtInstWithForwardRefsKHR
4781     Возвращает "OpExtInstWithForwardRefsKHR"
4782   Ветка SpvOpTraceRayKHR
4782     Возвращает "OpTraceRayKHR"
4783   Ветка SpvOpExecuteCallableKHR
4783     Возвращает "OpExecuteCallableKHR"
4784   Ветка SpvOpConvertUToAccelerationStructureKHR
4784     Возвращает "OpConvertUToAccelerationStructureKHR"
4785   Ветка SpvOpIgnoreIntersectionKHR
4785     Возвращает "OpIgnoreIntersectionKHR"
4786   Ветка SpvOpTerminateRayKHR
4786     Возвращает "OpTerminateRayKHR"
4787   Ветка SpvOpSDot
4787     Возвращает "OpSDot"
4788   Ветка SpvOpUDot
4788     Возвращает "OpUDot"
4789   Ветка SpvOpSUDot
4789     Возвращает "OpSUDot"
4790   Ветка SpvOpSDotAccSat
4790     Возвращает "OpSDotAccSat"
4791   Ветка SpvOpUDotAccSat
4791     Возвращает "OpUDotAccSat"
4792   Ветка SpvOpSUDotAccSat
4792     Возвращает "OpSUDotAccSat"
4793   Ветка SpvOpTypeCooperativeMatrixKHR
4793     Возвращает "OpTypeCooperativeMatrixKHR"
4794   Ветка SpvOpCooperativeMatrixLoadKHR
4794     Возвращает "OpCooperativeMatrixLoadKHR"
4795   Ветка SpvOpCooperativeMatrixStoreKHR
4795     Возвращает "OpCooperativeMatrixStoreKHR"
4796   Ветка SpvOpCooperativeMatrixMulAddKHR
4796     Возвращает "OpCooperativeMatrixMulAddKHR"
4797   Ветка SpvOpCooperativeMatrixLengthKHR
4797     Возвращает "OpCooperativeMatrixLengthKHR"
4798   Ветка SpvOpConstantCompositeReplicateEXT
4798     Возвращает "OpConstantCompositeReplicateEXT"
4799   Ветка SpvOpSpecConstantCompositeReplicateEXT
4799     Возвращает "OpSpecConstantCompositeReplicateEXT"
4800   Ветка SpvOpCompositeConstructReplicateEXT
4800     Возвращает "OpCompositeConstructReplicateEXT"
4801   Ветка SpvOpTypeRayQueryKHR
4801     Возвращает "OpTypeRayQueryKHR"
4802   Ветка SpvOpRayQueryInitializeKHR
4802     Возвращает "OpRayQueryInitializeKHR"
4803   Ветка SpvOpRayQueryTerminateKHR
4803     Возвращает "OpRayQueryTerminateKHR"
4804   Ветка SpvOpRayQueryGenerateIntersectionKHR
4804     Возвращает "OpRayQueryGenerateIntersectionKHR"
4805   Ветка SpvOpRayQueryConfirmIntersectionKHR
4805     Возвращает "OpRayQueryConfirmIntersectionKHR"
4806   Ветка SpvOpRayQueryProceedKHR
4806     Возвращает "OpRayQueryProceedKHR"
4807   Ветка SpvOpRayQueryGetIntersectionTypeKHR
4807     Возвращает "OpRayQueryGetIntersectionTypeKHR"
4808   Ветка SpvOpImageSampleWeightedQCOM
4808     Возвращает "OpImageSampleWeightedQCOM"
4809   Ветка SpvOpImageBoxFilterQCOM
4809     Возвращает "OpImageBoxFilterQCOM"
4810   Ветка SpvOpImageBlockMatchSSDQCOM
4810     Возвращает "OpImageBlockMatchSSDQCOM"
4811   Ветка SpvOpImageBlockMatchSADQCOM
4811     Возвращает "OpImageBlockMatchSADQCOM"
4812   Ветка SpvOpImageBlockMatchWindowSSDQCOM
4812     Возвращает "OpImageBlockMatchWindowSSDQCOM"
4813   Ветка SpvOpImageBlockMatchWindowSADQCOM
4813     Возвращает "OpImageBlockMatchWindowSADQCOM"
4814   Ветка SpvOpImageBlockMatchGatherSSDQCOM
4814     Возвращает "OpImageBlockMatchGatherSSDQCOM"
4815   Ветка SpvOpImageBlockMatchGatherSADQCOM
4815     Возвращает "OpImageBlockMatchGatherSADQCOM"
4816   Ветка SpvOpGroupIAddNonUniformAMD
4816     Возвращает "OpGroupIAddNonUniformAMD"
4817   Ветка SpvOpGroupFAddNonUniformAMD
4817     Возвращает "OpGroupFAddNonUniformAMD"
4818   Ветка SpvOpGroupFMinNonUniformAMD
4818     Возвращает "OpGroupFMinNonUniformAMD"
4819   Ветка SpvOpGroupUMinNonUniformAMD
4819     Возвращает "OpGroupUMinNonUniformAMD"
4820   Ветка SpvOpGroupSMinNonUniformAMD
4820     Возвращает "OpGroupSMinNonUniformAMD"
4821   Ветка SpvOpGroupFMaxNonUniformAMD
4821     Возвращает "OpGroupFMaxNonUniformAMD"
4822   Ветка SpvOpGroupUMaxNonUniformAMD
4822     Возвращает "OpGroupUMaxNonUniformAMD"
4823   Ветка SpvOpGroupSMaxNonUniformAMD
4823     Возвращает "OpGroupSMaxNonUniformAMD"
4824   Ветка SpvOpFragmentMaskFetchAMD
4824     Возвращает "OpFragmentMaskFetchAMD"
4825   Ветка SpvOpFragmentFetchAMD
4825     Возвращает "OpFragmentFetchAMD"
4826   Ветка SpvOpReadClockKHR
4826     Возвращает "OpReadClockKHR"
4827   Ветка SpvOpAllocateNodePayloadsAMDX
4827     Возвращает "OpAllocateNodePayloadsAMDX"
4828   Ветка SpvOpEnqueueNodePayloadsAMDX
4828     Возвращает "OpEnqueueNodePayloadsAMDX"
4829   Ветка SpvOpTypeNodePayloadArrayAMDX
4829     Возвращает "OpTypeNodePayloadArrayAMDX"
4830   Ветка SpvOpFinishWritingNodePayloadAMDX
4830     Возвращает "OpFinishWritingNodePayloadAMDX"
4831   Ветка SpvOpNodePayloadArrayLengthAMDX
4831     Возвращает "OpNodePayloadArrayLengthAMDX"
4832   Ветка SpvOpIsNodePayloadValidAMDX
4832     Возвращает "OpIsNodePayloadValidAMDX"
4833   Ветка SpvOpConstantStringAMDX
4833     Возвращает "OpConstantStringAMDX"
4834   Ветка SpvOpSpecConstantStringAMDX
4834     Возвращает "OpSpecConstantStringAMDX"
4835   Ветка SpvOpGroupNonUniformQuadAllKHR
4835     Возвращает "OpGroupNonUniformQuadAllKHR"
4836   Ветка SpvOpGroupNonUniformQuadAnyKHR
4836     Возвращает "OpGroupNonUniformQuadAnyKHR"
4837   Ветка SpvOpHitObjectRecordHitMotionNV
4837     Возвращает "OpHitObjectRecordHitMotionNV"
4838   Ветка SpvOpHitObjectRecordHitWithIndexMotionNV
4838     Возвращает "OpHitObjectRecordHitWithIndexMotionNV"
4839   Ветка SpvOpHitObjectRecordMissMotionNV
4839     Возвращает "OpHitObjectRecordMissMotionNV"
4840   Ветка SpvOpHitObjectGetWorldToObjectNV
4840     Возвращает "OpHitObjectGetWorldToObjectNV"
4841   Ветка SpvOpHitObjectGetObjectToWorldNV
4841     Возвращает "OpHitObjectGetObjectToWorldNV"
4842   Ветка SpvOpHitObjectGetObjectRayDirectionNV
4842     Возвращает "OpHitObjectGetObjectRayDirectionNV"
4843   Ветка SpvOpHitObjectGetObjectRayOriginNV
4843     Возвращает "OpHitObjectGetObjectRayOriginNV"
4844   Ветка SpvOpHitObjectTraceRayMotionNV
4844     Возвращает "OpHitObjectTraceRayMotionNV"
4845   Ветка SpvOpHitObjectGetShaderRecordBufferHandleNV
4845     Возвращает "OpHitObjectGetShaderRecordBufferHandleNV"
4846   Ветка SpvOpHitObjectGetShaderBindingTableRecordIndexNV
4846     Возвращает "OpHitObjectGetShaderBindingTableRecordIndexNV"
4847   Ветка SpvOpHitObjectRecordEmptyNV
4847     Возвращает "OpHitObjectRecordEmptyNV"
4848   Ветка SpvOpHitObjectTraceRayNV
4848     Возвращает "OpHitObjectTraceRayNV"
4849   Ветка SpvOpHitObjectRecordHitNV
4849     Возвращает "OpHitObjectRecordHitNV"
4850   Ветка SpvOpHitObjectRecordHitWithIndexNV
4850     Возвращает "OpHitObjectRecordHitWithIndexNV"
4851   Ветка SpvOpHitObjectRecordMissNV
4851     Возвращает "OpHitObjectRecordMissNV"
4852   Ветка SpvOpHitObjectExecuteShaderNV
4852     Возвращает "OpHitObjectExecuteShaderNV"
4853   Ветка SpvOpHitObjectGetCurrentTimeNV
4853     Возвращает "OpHitObjectGetCurrentTimeNV"
4854   Ветка SpvOpHitObjectGetAttributesNV
4854     Возвращает "OpHitObjectGetAttributesNV"
4855   Ветка SpvOpHitObjectGetHitKindNV
4855     Возвращает "OpHitObjectGetHitKindNV"
4856   Ветка SpvOpHitObjectGetPrimitiveIndexNV
4856     Возвращает "OpHitObjectGetPrimitiveIndexNV"
4857   Ветка SpvOpHitObjectGetGeometryIndexNV
4857     Возвращает "OpHitObjectGetGeometryIndexNV"
4858   Ветка SpvOpHitObjectGetInstanceIdNV
4858     Возвращает "OpHitObjectGetInstanceIdNV"
4859   Ветка SpvOpHitObjectGetInstanceCustomIndexNV
4859     Возвращает "OpHitObjectGetInstanceCustomIndexNV"
4860   Ветка SpvOpHitObjectGetWorldRayDirectionNV
4860     Возвращает "OpHitObjectGetWorldRayDirectionNV"
4861   Ветка SpvOpHitObjectGetWorldRayOriginNV
4861     Возвращает "OpHitObjectGetWorldRayOriginNV"
4862   Ветка SpvOpHitObjectGetRayTMaxNV
4862     Возвращает "OpHitObjectGetRayTMaxNV"
4863   Ветка SpvOpHitObjectGetRayTMinNV
4863     Возвращает "OpHitObjectGetRayTMinNV"
4864   Ветка SpvOpHitObjectIsEmptyNV
4864     Возвращает "OpHitObjectIsEmptyNV"
4865   Ветка SpvOpHitObjectIsHitNV
4865     Возвращает "OpHitObjectIsHitNV"
4866   Ветка SpvOpHitObjectIsMissNV
4866     Возвращает "OpHitObjectIsMissNV"
4867   Ветка SpvOpReorderThreadWithHitObjectNV
4867     Возвращает "OpReorderThreadWithHitObjectNV"
4868   Ветка SpvOpReorderThreadWithHintNV
4868     Возвращает "OpReorderThreadWithHintNV"
4869   Ветка SpvOpTypeHitObjectNV
4869     Возвращает "OpTypeHitObjectNV"
4870   Ветка SpvOpImageSampleFootprintNV
4870     Возвращает "OpImageSampleFootprintNV"
4871   Ветка SpvOpTypeCooperativeVectorNV
4871     Возвращает "OpTypeCooperativeVectorNV"
4872   Ветка SpvOpCooperativeVectorMatrixMulNV
4872     Возвращает "OpCooperativeVectorMatrixMulNV"
4873   Ветка SpvOpCooperativeVectorOuterProductAccumulateNV
4873     Возвращает "OpCooperativeVectorOuterProductAccumulateNV"
4874   Ветка SpvOpCooperativeVectorReduceSumAccumulateNV
4874     Возвращает "OpCooperativeVectorReduceSumAccumulateNV"
4875   Ветка SpvOpCooperativeVectorMatrixMulAddNV
4875     Возвращает "OpCooperativeVectorMatrixMulAddNV"
4876   Ветка SpvOpCooperativeMatrixConvertNV
4876     Возвращает "OpCooperativeMatrixConvertNV"
4877   Ветка SpvOpEmitMeshTasksEXT
4877     Возвращает "OpEmitMeshTasksEXT"
4878   Ветка SpvOpSetMeshOutputsEXT
4878     Возвращает "OpSetMeshOutputsEXT"
4879   Ветка SpvOpGroupNonUniformPartitionNV
4879     Возвращает "OpGroupNonUniformPartitionNV"
4880   Ветка SpvOpWritePackedPrimitiveIndices4x8NV
4880     Возвращает "OpWritePackedPrimitiveIndices4x8NV"
4881   Ветка SpvOpFetchMicroTriangleVertexPositionNV
4881     Возвращает "OpFetchMicroTriangleVertexPositionNV"
4882   Ветка SpvOpFetchMicroTriangleVertexBarycentricNV
4882     Возвращает "OpFetchMicroTriangleVertexBarycentricNV"
4883   Ветка SpvOpCooperativeVectorLoadNV
4883     Возвращает "OpCooperativeVectorLoadNV"
4884   Ветка SpvOpCooperativeVectorStoreNV
4884     Возвращает "OpCooperativeVectorStoreNV"
4885   Ветка SpvOpReportIntersectionKHR
4885     Возвращает "OpReportIntersectionKHR"
4886   Ветка SpvOpIgnoreIntersectionNV
4886     Возвращает "OpIgnoreIntersectionNV"
4887   Ветка SpvOpTerminateRayNV
4887     Возвращает "OpTerminateRayNV"
4888   Ветка SpvOpTraceNV
4888     Возвращает "OpTraceNV"
4889   Ветка SpvOpTraceMotionNV
4889     Возвращает "OpTraceMotionNV"
4890   Ветка SpvOpTraceRayMotionNV
4890     Возвращает "OpTraceRayMotionNV"
4891   Ветка SpvOpRayQueryGetIntersectionTriangleVertexPositionsKHR
4891     Возвращает "OpRayQueryGetIntersectionTriangleVertexPositionsKHR"
4892   Ветка SpvOpTypeAccelerationStructureKHR
4892     Возвращает "OpTypeAccelerationStructureKHR"
4893   Ветка SpvOpExecuteCallableNV
4893     Возвращает "OpExecuteCallableNV"
4894   Ветка SpvOpRayQueryGetClusterIdNV
4894     Возвращает "OpRayQueryGetClusterIdNV"
4895   Ветка SpvOpHitObjectGetClusterIdNV
4895     Возвращает "OpHitObjectGetClusterIdNV"
4896   Ветка SpvOpTypeCooperativeMatrixNV
4896     Возвращает "OpTypeCooperativeMatrixNV"
4897   Ветка SpvOpCooperativeMatrixLoadNV
4897     Возвращает "OpCooperativeMatrixLoadNV"
4898   Ветка SpvOpCooperativeMatrixStoreNV
4898     Возвращает "OpCooperativeMatrixStoreNV"
4899   Ветка SpvOpCooperativeMatrixMulAddNV
4899     Возвращает "OpCooperativeMatrixMulAddNV"
4900   Ветка SpvOpCooperativeMatrixLengthNV
4900     Возвращает "OpCooperativeMatrixLengthNV"
4901   Ветка SpvOpBeginInvocationInterlockEXT
4901     Возвращает "OpBeginInvocationInterlockEXT"
4902   Ветка SpvOpEndInvocationInterlockEXT
4902     Возвращает "OpEndInvocationInterlockEXT"
4903   Ветка SpvOpCooperativeMatrixReduceNV
4903     Возвращает "OpCooperativeMatrixReduceNV"
4904   Ветка SpvOpCooperativeMatrixLoadTensorNV
4904     Возвращает "OpCooperativeMatrixLoadTensorNV"
4905   Ветка SpvOpCooperativeMatrixStoreTensorNV
4905     Возвращает "OpCooperativeMatrixStoreTensorNV"
4906   Ветка SpvOpCooperativeMatrixPerElementOpNV
4906     Возвращает "OpCooperativeMatrixPerElementOpNV"
4907   Ветка SpvOpTypeTensorLayoutNV
4907     Возвращает "OpTypeTensorLayoutNV"
4908   Ветка SpvOpTypeTensorViewNV
4908     Возвращает "OpTypeTensorViewNV"
4909   Ветка SpvOpCreateTensorLayoutNV
4909     Возвращает "OpCreateTensorLayoutNV"
4910   Ветка SpvOpTensorLayoutSetDimensionNV
4910     Возвращает "OpTensorLayoutSetDimensionNV"
4911   Ветка SpvOpTensorLayoutSetStrideNV
4911     Возвращает "OpTensorLayoutSetStrideNV"
4912   Ветка SpvOpTensorLayoutSliceNV
4912     Возвращает "OpTensorLayoutSliceNV"
4913   Ветка SpvOpTensorLayoutSetClampValueNV
4913     Возвращает "OpTensorLayoutSetClampValueNV"
4914   Ветка SpvOpCreateTensorViewNV
4914     Возвращает "OpCreateTensorViewNV"
4915   Ветка SpvOpTensorViewSetDimensionNV
4915     Возвращает "OpTensorViewSetDimensionNV"
4916   Ветка SpvOpTensorViewSetStrideNV
4916     Возвращает "OpTensorViewSetStrideNV"
4917   Ветка SpvOpDemoteToHelperInvocation
4917     Возвращает "OpDemoteToHelperInvocation"
4918   Ветка SpvOpIsHelperInvocationEXT
4918     Возвращает "OpIsHelperInvocationEXT"
4919   Ветка SpvOpTensorViewSetClipNV
4919     Возвращает "OpTensorViewSetClipNV"
4920   Ветка SpvOpTensorLayoutSetBlockSizeNV
4920     Возвращает "OpTensorLayoutSetBlockSizeNV"
4921   Ветка SpvOpCooperativeMatrixTransposeNV
4921     Возвращает "OpCooperativeMatrixTransposeNV"
4922   Ветка SpvOpConvertUToImageNV
4922     Возвращает "OpConvertUToImageNV"
4923   Ветка SpvOpConvertUToSamplerNV
4923     Возвращает "OpConvertUToSamplerNV"
4924   Ветка SpvOpConvertImageToUNV
4924     Возвращает "OpConvertImageToUNV"
4925   Ветка SpvOpConvertSamplerToUNV
4925     Возвращает "OpConvertSamplerToUNV"
4926   Ветка SpvOpConvertUToSampledImageNV
4926     Возвращает "OpConvertUToSampledImageNV"
4927   Ветка SpvOpConvertSampledImageToUNV
4927     Возвращает "OpConvertSampledImageToUNV"
4928   Ветка SpvOpSamplerImageAddressingModeNV
4928     Возвращает "OpSamplerImageAddressingModeNV"
4929   Ветка SpvOpRawAccessChainNV
4929     Возвращает "OpRawAccessChainNV"
4930   Ветка SpvOpRayQueryGetIntersectionSpherePositionNV
4930     Возвращает "OpRayQueryGetIntersectionSpherePositionNV"
4931   Ветка SpvOpRayQueryGetIntersectionSphereRadiusNV
4931     Возвращает "OpRayQueryGetIntersectionSphereRadiusNV"
4932   Ветка SpvOpRayQueryGetIntersectionLSSPositionsNV
4932     Возвращает "OpRayQueryGetIntersectionLSSPositionsNV"
4933   Ветка SpvOpRayQueryGetIntersectionLSSRadiiNV
4933     Возвращает "OpRayQueryGetIntersectionLSSRadiiNV"
4934   Ветка SpvOpRayQueryGetIntersectionLSSHitValueNV
4934     Возвращает "OpRayQueryGetIntersectionLSSHitValueNV"
4935   Ветка SpvOpHitObjectGetSpherePositionNV
4935     Возвращает "OpHitObjectGetSpherePositionNV"
4936   Ветка SpvOpHitObjectGetSphereRadiusNV
4936     Возвращает "OpHitObjectGetSphereRadiusNV"
4937   Ветка SpvOpHitObjectGetLSSPositionsNV
4937     Возвращает "OpHitObjectGetLSSPositionsNV"
4938   Ветка SpvOpHitObjectGetLSSRadiiNV
4938     Возвращает "OpHitObjectGetLSSRadiiNV"
4939   Ветка SpvOpHitObjectIsSphereHitNV
4939     Возвращает "OpHitObjectIsSphereHitNV"
4940   Ветка SpvOpHitObjectIsLSSHitNV
4940     Возвращает "OpHitObjectIsLSSHitNV"
4941   Ветка SpvOpRayQueryIsSphereHitNV
4941     Возвращает "OpRayQueryIsSphereHitNV"
4942   Ветка SpvOpRayQueryIsLSSHitNV
4942     Возвращает "OpRayQueryIsLSSHitNV"
4943   Ветка SpvOpSubgroupShuffleINTEL
4943     Возвращает "OpSubgroupShuffleINTEL"
4944   Ветка SpvOpSubgroupShuffleDownINTEL
4944     Возвращает "OpSubgroupShuffleDownINTEL"
4945   Ветка SpvOpSubgroupShuffleUpINTEL
4945     Возвращает "OpSubgroupShuffleUpINTEL"
4946   Ветка SpvOpSubgroupShuffleXorINTEL
4946     Возвращает "OpSubgroupShuffleXorINTEL"
4947   Ветка SpvOpSubgroupBlockReadINTEL
4947     Возвращает "OpSubgroupBlockReadINTEL"
4948   Ветка SpvOpSubgroupBlockWriteINTEL
4948     Возвращает "OpSubgroupBlockWriteINTEL"
4949   Ветка SpvOpSubgroupImageBlockReadINTEL
4949     Возвращает "OpSubgroupImageBlockReadINTEL"
4950   Ветка SpvOpSubgroupImageBlockWriteINTEL
4950     Возвращает "OpSubgroupImageBlockWriteINTEL"
4951   Ветка SpvOpSubgroupImageMediaBlockReadINTEL
4951     Возвращает "OpSubgroupImageMediaBlockReadINTEL"
4952   Ветка SpvOpSubgroupImageMediaBlockWriteINTEL
4952     Возвращает "OpSubgroupImageMediaBlockWriteINTEL"
4953   Ветка SpvOpUCountLeadingZerosINTEL
4953     Возвращает "OpUCountLeadingZerosINTEL"
4954   Ветка SpvOpUCountTrailingZerosINTEL
4954     Возвращает "OpUCountTrailingZerosINTEL"
4955   Ветка SpvOpAbsISubINTEL
4955     Возвращает "OpAbsISubINTEL"
4956   Ветка SpvOpAbsUSubINTEL
4956     Возвращает "OpAbsUSubINTEL"
4957   Ветка SpvOpIAddSatINTEL
4957     Возвращает "OpIAddSatINTEL"
4958   Ветка SpvOpUAddSatINTEL
4958     Возвращает "OpUAddSatINTEL"
4959   Ветка SpvOpIAverageINTEL
4959     Возвращает "OpIAverageINTEL"
4960   Ветка SpvOpUAverageINTEL
4960     Возвращает "OpUAverageINTEL"
4961   Ветка SpvOpIAverageRoundedINTEL
4961     Возвращает "OpIAverageRoundedINTEL"
4962   Ветка SpvOpUAverageRoundedINTEL
4962     Возвращает "OpUAverageRoundedINTEL"
4963   Ветка SpvOpISubSatINTEL
4963     Возвращает "OpISubSatINTEL"
4964   Ветка SpvOpUSubSatINTEL
4964     Возвращает "OpUSubSatINTEL"
4965   Ветка SpvOpIMul32x16INTEL
4965     Возвращает "OpIMul32x16INTEL"
4966   Ветка SpvOpUMul32x16INTEL
4966     Возвращает "OpUMul32x16INTEL"
4967   Ветка SpvOpConstantFunctionPointerINTEL
4967     Возвращает "OpConstantFunctionPointerINTEL"
4968   Ветка SpvOpFunctionPointerCallINTEL
4968     Возвращает "OpFunctionPointerCallINTEL"
4969   Ветка SpvOpAsmTargetINTEL
4969     Возвращает "OpAsmTargetINTEL"
4970   Ветка SpvOpAsmINTEL
4970     Возвращает "OpAsmINTEL"
4971   Ветка SpvOpAsmCallINTEL
4971     Возвращает "OpAsmCallINTEL"
4972   Ветка SpvOpAtomicFMinEXT
4972     Возвращает "OpAtomicFMinEXT"
4973   Ветка SpvOpAtomicFMaxEXT
4973     Возвращает "OpAtomicFMaxEXT"
4974   Ветка SpvOpAssumeTrueKHR
4974     Возвращает "OpAssumeTrueKHR"
4975   Ветка SpvOpExpectKHR
4975     Возвращает "OpExpectKHR"
4976   Ветка SpvOpDecorateString
4976     Возвращает "OpDecorateString"
4977   Ветка SpvOpMemberDecorateString
4977     Возвращает "OpMemberDecorateString"
4978   Ветка SpvOpVmeImageINTEL
4978     Возвращает "OpVmeImageINTEL"
4979   Ветка SpvOpTypeVmeImageINTEL
4979     Возвращает "OpTypeVmeImageINTEL"
4980   Ветка SpvOpTypeAvcImePayloadINTEL
4980     Возвращает "OpTypeAvcImePayloadINTEL"
4981   Ветка SpvOpTypeAvcRefPayloadINTEL
4981     Возвращает "OpTypeAvcRefPayloadINTEL"
4982   Ветка SpvOpTypeAvcSicPayloadINTEL
4982     Возвращает "OpTypeAvcSicPayloadINTEL"
4983   Ветка SpvOpTypeAvcMcePayloadINTEL
4983     Возвращает "OpTypeAvcMcePayloadINTEL"
4984   Ветка SpvOpTypeAvcMceResultINTEL
4984     Возвращает "OpTypeAvcMceResultINTEL"
4985   Ветка SpvOpTypeAvcImeResultINTEL
4985     Возвращает "OpTypeAvcImeResultINTEL"
4986   Ветка SpvOpTypeAvcImeResultSingleReferenceStreamoutINTEL
4986     Возвращает "OpTypeAvcImeResultSingleReferenceStreamoutINTEL"
4987   Ветка SpvOpTypeAvcImeResultDualReferenceStreamoutINTEL
4987     Возвращает "OpTypeAvcImeResultDualReferenceStreamoutINTEL"
4988   Ветка SpvOpTypeAvcImeSingleReferenceStreaminINTEL
4988     Возвращает "OpTypeAvcImeSingleReferenceStreaminINTEL"
4989   Ветка SpvOpTypeAvcImeDualReferenceStreaminINTEL
4989     Возвращает "OpTypeAvcImeDualReferenceStreaminINTEL"
4990   Ветка SpvOpTypeAvcRefResultINTEL
4990     Возвращает "OpTypeAvcRefResultINTEL"
4991   Ветка SpvOpTypeAvcSicResultINTEL
4991     Возвращает "OpTypeAvcSicResultINTEL"
4992   Ветка SpvOpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL
4992     Возвращает "OpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL"
4993   Ветка SpvOpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL
4993     Возвращает "OpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL"
4994   Ветка SpvOpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL
4994     Возвращает "OpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL"
4995   Ветка SpvOpSubgroupAvcMceSetInterShapePenaltyINTEL
4995     Возвращает "OpSubgroupAvcMceSetInterShapePenaltyINTEL"
4996   Ветка SpvOpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL
4996     Возвращает "OpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL"
4997   Ветка SpvOpSubgroupAvcMceSetInterDirectionPenaltyINTEL
4997     Возвращает "OpSubgroupAvcMceSetInterDirectionPenaltyINTEL"
4998   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL
4998     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL"
4999   Ветка SpvOpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL
4999     Возвращает "OpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL"
5000   Ветка SpvOpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL
5000     Возвращает "OpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL"
5001   Ветка SpvOpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL
5001     Возвращает "OpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL"
5002   Ветка SpvOpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL
5002     Возвращает "OpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL"
5003   Ветка SpvOpSubgroupAvcMceSetMotionVectorCostFunctionINTEL
5003     Возвращает "OpSubgroupAvcMceSetMotionVectorCostFunctionINTEL"
5004   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL
5004     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL"
5005   Ветка SpvOpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL
5005     Возвращает "OpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL"
5006   Ветка SpvOpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL
5006     Возвращает "OpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL"
5007   Ветка SpvOpSubgroupAvcMceSetAcOnlyHaarINTEL
5007     Возвращает "OpSubgroupAvcMceSetAcOnlyHaarINTEL"
5008   Ветка SpvOpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL
5008     Возвращает "OpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL"
5009   Ветка SpvOpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL
5009     Возвращает "OpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL"
5010   Ветка SpvOpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL
5010     Возвращает "OpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL"
5011   Ветка SpvOpSubgroupAvcMceConvertToImePayloadINTEL
5011     Возвращает "OpSubgroupAvcMceConvertToImePayloadINTEL"
5012   Ветка SpvOpSubgroupAvcMceConvertToImeResultINTEL
5012     Возвращает "OpSubgroupAvcMceConvertToImeResultINTEL"
5013   Ветка SpvOpSubgroupAvcMceConvertToRefPayloadINTEL
5013     Возвращает "OpSubgroupAvcMceConvertToRefPayloadINTEL"
5014   Ветка SpvOpSubgroupAvcMceConvertToRefResultINTEL
5014     Возвращает "OpSubgroupAvcMceConvertToRefResultINTEL"
5015   Ветка SpvOpSubgroupAvcMceConvertToSicPayloadINTEL
5015     Возвращает "OpSubgroupAvcMceConvertToSicPayloadINTEL"
5016   Ветка SpvOpSubgroupAvcMceConvertToSicResultINTEL
5016     Возвращает "OpSubgroupAvcMceConvertToSicResultINTEL"
5017   Ветка SpvOpSubgroupAvcMceGetMotionVectorsINTEL
5017     Возвращает "OpSubgroupAvcMceGetMotionVectorsINTEL"
5018   Ветка SpvOpSubgroupAvcMceGetInterDistortionsINTEL
5018     Возвращает "OpSubgroupAvcMceGetInterDistortionsINTEL"
5019   Ветка SpvOpSubgroupAvcMceGetBestInterDistortionsINTEL
5019     Возвращает "OpSubgroupAvcMceGetBestInterDistortionsINTEL"
5020   Ветка SpvOpSubgroupAvcMceGetInterMajorShapeINTEL
5020     Возвращает "OpSubgroupAvcMceGetInterMajorShapeINTEL"
5021   Ветка SpvOpSubgroupAvcMceGetInterMinorShapeINTEL
5021     Возвращает "OpSubgroupAvcMceGetInterMinorShapeINTEL"
5022   Ветка SpvOpSubgroupAvcMceGetInterDirectionsINTEL
5022     Возвращает "OpSubgroupAvcMceGetInterDirectionsINTEL"
5023   Ветка SpvOpSubgroupAvcMceGetInterMotionVectorCountINTEL
5023     Возвращает "OpSubgroupAvcMceGetInterMotionVectorCountINTEL"
5024   Ветка SpvOpSubgroupAvcMceGetInterReferenceIdsINTEL
5024     Возвращает "OpSubgroupAvcMceGetInterReferenceIdsINTEL"
5025   Ветка SpvOpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL
5025     Возвращает "OpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL"
5026   Ветка SpvOpSubgroupAvcImeInitializeINTEL
5026     Возвращает "OpSubgroupAvcImeInitializeINTEL"
5027   Ветка SpvOpSubgroupAvcImeSetSingleReferenceINTEL
5027     Возвращает "OpSubgroupAvcImeSetSingleReferenceINTEL"
5028   Ветка SpvOpSubgroupAvcImeSetDualReferenceINTEL
5028     Возвращает "OpSubgroupAvcImeSetDualReferenceINTEL"
5029   Ветка SpvOpSubgroupAvcImeRefWindowSizeINTEL
5029     Возвращает "OpSubgroupAvcImeRefWindowSizeINTEL"
5030   Ветка SpvOpSubgroupAvcImeAdjustRefOffsetINTEL
5030     Возвращает "OpSubgroupAvcImeAdjustRefOffsetINTEL"
5031   Ветка SpvOpSubgroupAvcImeConvertToMcePayloadINTEL
5031     Возвращает "OpSubgroupAvcImeConvertToMcePayloadINTEL"
5032   Ветка SpvOpSubgroupAvcImeSetMaxMotionVectorCountINTEL
5032     Возвращает "OpSubgroupAvcImeSetMaxMotionVectorCountINTEL"
5033   Ветка SpvOpSubgroupAvcImeSetUnidirectionalMixDisableINTEL
5033     Возвращает "OpSubgroupAvcImeSetUnidirectionalMixDisableINTEL"
5034   Ветка SpvOpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL
5034     Возвращает "OpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL"
5035   Ветка SpvOpSubgroupAvcImeSetWeightedSadINTEL
5035     Возвращает "OpSubgroupAvcImeSetWeightedSadINTEL"
5036   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceINTEL
5036     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceINTEL"
5037   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceINTEL
5037     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceINTEL"
5038   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL
5038     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL"
5039   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL
5039     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL"
5040   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL
5040     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL"
5041   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL
5041     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL"
5042   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL
5042     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL"
5043   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL
5043     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL"
5044   Ветка SpvOpSubgroupAvcImeConvertToMceResultINTEL
5044     Возвращает "OpSubgroupAvcImeConvertToMceResultINTEL"
5045   Ветка SpvOpSubgroupAvcImeGetSingleReferenceStreaminINTEL
5045     Возвращает "OpSubgroupAvcImeGetSingleReferenceStreaminINTEL"
5046   Ветка SpvOpSubgroupAvcImeGetDualReferenceStreaminINTEL
5046     Возвращает "OpSubgroupAvcImeGetDualReferenceStreaminINTEL"
5047   Ветка SpvOpSubgroupAvcImeStripSingleReferenceStreamoutINTEL
5047     Возвращает "OpSubgroupAvcImeStripSingleReferenceStreamoutINTEL"
5048   Ветка SpvOpSubgroupAvcImeStripDualReferenceStreamoutINTEL
5048     Возвращает "OpSubgroupAvcImeStripDualReferenceStreamoutINTEL"
5049   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL
5049     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL"
5050   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL
5050     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL"
5051   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL
5051     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL"
5052   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL
5052     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL"
5053   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL
5053     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL"
5054   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL
5054     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL"
5055   Ветка SpvOpSubgroupAvcImeGetBorderReachedINTEL
5055     Возвращает "OpSubgroupAvcImeGetBorderReachedINTEL"
5056   Ветка SpvOpSubgroupAvcImeGetTruncatedSearchIndicationINTEL
5056     Возвращает "OpSubgroupAvcImeGetTruncatedSearchIndicationINTEL"
5057   Ветка SpvOpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL
5057     Возвращает "OpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL"
5058   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL
5058     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL"
5059   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL
5059     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL"
5060   Ветка SpvOpSubgroupAvcFmeInitializeINTEL
5060     Возвращает "OpSubgroupAvcFmeInitializeINTEL"
5061   Ветка SpvOpSubgroupAvcBmeInitializeINTEL
5061     Возвращает "OpSubgroupAvcBmeInitializeINTEL"
5062   Ветка SpvOpSubgroupAvcRefConvertToMcePayloadINTEL
5062     Возвращает "OpSubgroupAvcRefConvertToMcePayloadINTEL"
5063   Ветка SpvOpSubgroupAvcRefSetBidirectionalMixDisableINTEL
5063     Возвращает "OpSubgroupAvcRefSetBidirectionalMixDisableINTEL"
5064   Ветка SpvOpSubgroupAvcRefSetBilinearFilterEnableINTEL
5064     Возвращает "OpSubgroupAvcRefSetBilinearFilterEnableINTEL"
5065   Ветка SpvOpSubgroupAvcRefEvaluateWithSingleReferenceINTEL
5065     Возвращает "OpSubgroupAvcRefEvaluateWithSingleReferenceINTEL"
5066   Ветка SpvOpSubgroupAvcRefEvaluateWithDualReferenceINTEL
5066     Возвращает "OpSubgroupAvcRefEvaluateWithDualReferenceINTEL"
5067   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceINTEL
5067     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceINTEL"
5068   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL
5068     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL"
5069   Ветка SpvOpSubgroupAvcRefConvertToMceResultINTEL
5069     Возвращает "OpSubgroupAvcRefConvertToMceResultINTEL"
5070   Ветка SpvOpSubgroupAvcSicInitializeINTEL
5070     Возвращает "OpSubgroupAvcSicInitializeINTEL"
5071   Ветка SpvOpSubgroupAvcSicConfigureSkcINTEL
5071     Возвращает "OpSubgroupAvcSicConfigureSkcINTEL"
5072   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaINTEL
5072     Возвращает "OpSubgroupAvcSicConfigureIpeLumaINTEL"
5073   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaChromaINTEL
5073     Возвращает "OpSubgroupAvcSicConfigureIpeLumaChromaINTEL"
5074   Ветка SpvOpSubgroupAvcSicGetMotionVectorMaskINTEL
5074     Возвращает "OpSubgroupAvcSicGetMotionVectorMaskINTEL"
5075   Ветка SpvOpSubgroupAvcSicConvertToMcePayloadINTEL
5075     Возвращает "OpSubgroupAvcSicConvertToMcePayloadINTEL"
5076   Ветка SpvOpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL
5076     Возвращает "OpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL"
5077   Ветка SpvOpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL
5077     Возвращает "OpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL"
5078   Ветка SpvOpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL
5078     Возвращает "OpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL"
5079   Ветка SpvOpSubgroupAvcSicSetBilinearFilterEnableINTEL
5079     Возвращает "OpSubgroupAvcSicSetBilinearFilterEnableINTEL"
5080   Ветка SpvOpSubgroupAvcSicSetSkcForwardTransformEnableINTEL
5080     Возвращает "OpSubgroupAvcSicSetSkcForwardTransformEnableINTEL"
5081   Ветка SpvOpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL
5081     Возвращает "OpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL"
5082   Ветка SpvOpSubgroupAvcSicEvaluateIpeINTEL
5082     Возвращает "OpSubgroupAvcSicEvaluateIpeINTEL"
5083   Ветка SpvOpSubgroupAvcSicEvaluateWithSingleReferenceINTEL
5083     Возвращает "OpSubgroupAvcSicEvaluateWithSingleReferenceINTEL"
5084   Ветка SpvOpSubgroupAvcSicEvaluateWithDualReferenceINTEL
5084     Возвращает "OpSubgroupAvcSicEvaluateWithDualReferenceINTEL"
5085   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceINTEL
5085     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceINTEL"
5086   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL
5086     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL"
5087   Ветка SpvOpSubgroupAvcSicConvertToMceResultINTEL
5087     Возвращает "OpSubgroupAvcSicConvertToMceResultINTEL"
5088   Ветка SpvOpSubgroupAvcSicGetIpeLumaShapeINTEL
5088     Возвращает "OpSubgroupAvcSicGetIpeLumaShapeINTEL"
5089   Ветка SpvOpSubgroupAvcSicGetBestIpeLumaDistortionINTEL
5089     Возвращает "OpSubgroupAvcSicGetBestIpeLumaDistortionINTEL"
5090   Ветка SpvOpSubgroupAvcSicGetBestIpeChromaDistortionINTEL
5090     Возвращает "OpSubgroupAvcSicGetBestIpeChromaDistortionINTEL"
5091   Ветка SpvOpSubgroupAvcSicGetPackedIpeLumaModesINTEL
5091     Возвращает "OpSubgroupAvcSicGetPackedIpeLumaModesINTEL"
5092   Ветка SpvOpSubgroupAvcSicGetIpeChromaModeINTEL
5092     Возвращает "OpSubgroupAvcSicGetIpeChromaModeINTEL"
5093   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL
5093     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL"
5094   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL
5094     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL"
5095   Ветка SpvOpSubgroupAvcSicGetInterRawSadsINTEL
5095     Возвращает "OpSubgroupAvcSicGetInterRawSadsINTEL"
5096   Ветка SpvOpVariableLengthArrayINTEL
5096     Возвращает "OpVariableLengthArrayINTEL"
5097   Ветка SpvOpSaveMemoryINTEL
5097     Возвращает "OpSaveMemoryINTEL"
5098   Ветка SpvOpRestoreMemoryINTEL
5098     Возвращает "OpRestoreMemoryINTEL"
5099   Ветка SpvOpArbitraryFloatSinCosPiINTEL
5099     Возвращает "OpArbitraryFloatSinCosPiINTEL"
5100   Ветка SpvOpArbitraryFloatCastINTEL
5100     Возвращает "OpArbitraryFloatCastINTEL"
5101   Ветка SpvOpArbitraryFloatCastFromIntINTEL
5101     Возвращает "OpArbitraryFloatCastFromIntINTEL"
5102   Ветка SpvOpArbitraryFloatCastToIntINTEL
5102     Возвращает "OpArbitraryFloatCastToIntINTEL"
5103   Ветка SpvOpArbitraryFloatAddINTEL
5103     Возвращает "OpArbitraryFloatAddINTEL"
5104   Ветка SpvOpArbitraryFloatSubINTEL
5104     Возвращает "OpArbitraryFloatSubINTEL"
5105   Ветка SpvOpArbitraryFloatMulINTEL
5105     Возвращает "OpArbitraryFloatMulINTEL"
5106   Ветка SpvOpArbitraryFloatDivINTEL
5106     Возвращает "OpArbitraryFloatDivINTEL"
5107   Ветка SpvOpArbitraryFloatGTINTEL
5107     Возвращает "OpArbitraryFloatGTINTEL"
5108   Ветка SpvOpArbitraryFloatGEINTEL
5108     Возвращает "OpArbitraryFloatGEINTEL"
5109   Ветка SpvOpArbitraryFloatLTINTEL
5109     Возвращает "OpArbitraryFloatLTINTEL"
5110   Ветка SpvOpArbitraryFloatLEINTEL
5110     Возвращает "OpArbitraryFloatLEINTEL"
5111   Ветка SpvOpArbitraryFloatEQINTEL
5111     Возвращает "OpArbitraryFloatEQINTEL"
5112   Ветка SpvOpArbitraryFloatRecipINTEL
5112     Возвращает "OpArbitraryFloatRecipINTEL"
5113   Ветка SpvOpArbitraryFloatRSqrtINTEL
5113     Возвращает "OpArbitraryFloatRSqrtINTEL"
5114   Ветка SpvOpArbitraryFloatCbrtINTEL
5114     Возвращает "OpArbitraryFloatCbrtINTEL"
5115   Ветка SpvOpArbitraryFloatHypotINTEL
5115     Возвращает "OpArbitraryFloatHypotINTEL"
5116   Ветка SpvOpArbitraryFloatSqrtINTEL
5116     Возвращает "OpArbitraryFloatSqrtINTEL"
5117   Ветка SpvOpArbitraryFloatLogINTEL
5117     Возвращает "OpArbitraryFloatLogINTEL"
5118   Ветка SpvOpArbitraryFloatLog2INTEL
5118     Возвращает "OpArbitraryFloatLog2INTEL"
5119   Ветка SpvOpArbitraryFloatLog10INTEL
5119     Возвращает "OpArbitraryFloatLog10INTEL"
5120   Ветка SpvOpArbitraryFloatLog1pINTEL
5120     Возвращает "OpArbitraryFloatLog1pINTEL"
5121   Ветка SpvOpArbitraryFloatExpINTEL
5121     Возвращает "OpArbitraryFloatExpINTEL"
5122   Ветка SpvOpArbitraryFloatExp2INTEL
5122     Возвращает "OpArbitraryFloatExp2INTEL"
5123   Ветка SpvOpArbitraryFloatExp10INTEL
5123     Возвращает "OpArbitraryFloatExp10INTEL"
5124   Ветка SpvOpArbitraryFloatExpm1INTEL
5124     Возвращает "OpArbitraryFloatExpm1INTEL"
5125   Ветка SpvOpArbitraryFloatSinINTEL
5125     Возвращает "OpArbitraryFloatSinINTEL"
5126   Ветка SpvOpArbitraryFloatCosINTEL
5126     Возвращает "OpArbitraryFloatCosINTEL"
5127   Ветка SpvOpArbitraryFloatSinCosINTEL
5127     Возвращает "OpArbitraryFloatSinCosINTEL"
5128   Ветка SpvOpArbitraryFloatSinPiINTEL
5128     Возвращает "OpArbitraryFloatSinPiINTEL"
5129   Ветка SpvOpArbitraryFloatCosPiINTEL
5129     Возвращает "OpArbitraryFloatCosPiINTEL"
5130   Ветка SpvOpArbitraryFloatASinINTEL
5130     Возвращает "OpArbitraryFloatASinINTEL"
5131   Ветка SpvOpArbitraryFloatASinPiINTEL
5131     Возвращает "OpArbitraryFloatASinPiINTEL"
5132   Ветка SpvOpArbitraryFloatACosINTEL
5132     Возвращает "OpArbitraryFloatACosINTEL"
5133   Ветка SpvOpArbitraryFloatACosPiINTEL
5133     Возвращает "OpArbitraryFloatACosPiINTEL"
5134   Ветка SpvOpArbitraryFloatATanINTEL
5134     Возвращает "OpArbitraryFloatATanINTEL"
5135   Ветка SpvOpArbitraryFloatATanPiINTEL
5135     Возвращает "OpArbitraryFloatATanPiINTEL"
5136   Ветка SpvOpArbitraryFloatATan2INTEL
5136     Возвращает "OpArbitraryFloatATan2INTEL"
5137   Ветка SpvOpArbitraryFloatPowINTEL
5137     Возвращает "OpArbitraryFloatPowINTEL"
5138   Ветка SpvOpArbitraryFloatPowRINTEL
5138     Возвращает "OpArbitraryFloatPowRINTEL"
5139   Ветка SpvOpArbitraryFloatPowNINTEL
5139     Возвращает "OpArbitraryFloatPowNINTEL"
5140   Ветка SpvOpLoopControlINTEL
5140     Возвращает "OpLoopControlINTEL"
5141   Ветка SpvOpAliasDomainDeclINTEL
5141     Возвращает "OpAliasDomainDeclINTEL"
5142   Ветка SpvOpAliasScopeDeclINTEL
5142     Возвращает "OpAliasScopeDeclINTEL"
5143   Ветка SpvOpAliasScopeListDeclINTEL
5143     Возвращает "OpAliasScopeListDeclINTEL"
5144   Ветка SpvOpFixedSqrtINTEL
5144     Возвращает "OpFixedSqrtINTEL"
5145   Ветка SpvOpFixedRecipINTEL
5145     Возвращает "OpFixedRecipINTEL"
5146   Ветка SpvOpFixedRsqrtINTEL
5146     Возвращает "OpFixedRsqrtINTEL"
5147   Ветка SpvOpFixedSinINTEL
5147     Возвращает "OpFixedSinINTEL"
5148   Ветка SpvOpFixedCosINTEL
5148     Возвращает "OpFixedCosINTEL"
5149   Ветка SpvOpFixedSinCosINTEL
5149     Возвращает "OpFixedSinCosINTEL"
5150   Ветка SpvOpFixedSinPiINTEL
5150     Возвращает "OpFixedSinPiINTEL"
5151   Ветка SpvOpFixedCosPiINTEL
5151     Возвращает "OpFixedCosPiINTEL"
5152   Ветка SpvOpFixedSinCosPiINTEL
5152     Возвращает "OpFixedSinCosPiINTEL"
5153   Ветка SpvOpFixedLogINTEL
5153     Возвращает "OpFixedLogINTEL"
5154   Ветка SpvOpFixedExpINTEL
5154     Возвращает "OpFixedExpINTEL"
5155   Ветка SpvOpPtrCastToCrossWorkgroupINTEL
5155     Возвращает "OpPtrCastToCrossWorkgroupINTEL"
5156   Ветка SpvOpCrossWorkgroupCastToPtrINTEL
5156     Возвращает "OpCrossWorkgroupCastToPtrINTEL"
5157   Ветка SpvOpReadPipeBlockingINTEL
5157     Возвращает "OpReadPipeBlockingINTEL"
5158   Ветка SpvOpWritePipeBlockingINTEL
5158     Возвращает "OpWritePipeBlockingINTEL"
5159   Ветка SpvOpFPGARegINTEL
5159     Возвращает "OpFPGARegINTEL"
5160   Ветка SpvOpRayQueryGetRayTMinKHR
5160     Возвращает "OpRayQueryGetRayTMinKHR"
5161   Ветка SpvOpRayQueryGetRayFlagsKHR
5161     Возвращает "OpRayQueryGetRayFlagsKHR"
5162   Ветка SpvOpRayQueryGetIntersectionTKHR
5162     Возвращает "OpRayQueryGetIntersectionTKHR"
5163   Ветка SpvOpRayQueryGetIntersectionInstanceCustomIndexKHR
5163     Возвращает "OpRayQueryGetIntersectionInstanceCustomIndexKHR"
5164   Ветка SpvOpRayQueryGetIntersectionInstanceIdKHR
5164     Возвращает "OpRayQueryGetIntersectionInstanceIdKHR"
5165   Ветка SpvOpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR
5165     Возвращает "OpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR"
5166   Ветка SpvOpRayQueryGetIntersectionGeometryIndexKHR
5166     Возвращает "OpRayQueryGetIntersectionGeometryIndexKHR"
5167   Ветка SpvOpRayQueryGetIntersectionPrimitiveIndexKHR
5167     Возвращает "OpRayQueryGetIntersectionPrimitiveIndexKHR"
5168   Ветка SpvOpRayQueryGetIntersectionBarycentricsKHR
5168     Возвращает "OpRayQueryGetIntersectionBarycentricsKHR"
5169   Ветка SpvOpRayQueryGetIntersectionFrontFaceKHR
5169     Возвращает "OpRayQueryGetIntersectionFrontFaceKHR"
5170   Ветка SpvOpRayQueryGetIntersectionCandidateAABBOpaqueKHR
5170     Возвращает "OpRayQueryGetIntersectionCandidateAABBOpaqueKHR"
5171   Ветка SpvOpRayQueryGetIntersectionObjectRayDirectionKHR
5171     Возвращает "OpRayQueryGetIntersectionObjectRayDirectionKHR"
5172   Ветка SpvOpRayQueryGetIntersectionObjectRayOriginKHR
5172     Возвращает "OpRayQueryGetIntersectionObjectRayOriginKHR"
5173   Ветка SpvOpRayQueryGetWorldRayDirectionKHR
5173     Возвращает "OpRayQueryGetWorldRayDirectionKHR"
5174   Ветка SpvOpRayQueryGetWorldRayOriginKHR
5174     Возвращает "OpRayQueryGetWorldRayOriginKHR"
5175   Ветка SpvOpRayQueryGetIntersectionObjectToWorldKHR
5175     Возвращает "OpRayQueryGetIntersectionObjectToWorldKHR"
5176   Ветка SpvOpRayQueryGetIntersectionWorldToObjectKHR
5176     Возвращает "OpRayQueryGetIntersectionWorldToObjectKHR"
5177   Ветка SpvOpAtomicFAddEXT
5177     Возвращает "OpAtomicFAddEXT"
5178   Ветка SpvOpTypeBufferSurfaceINTEL
5178     Возвращает "OpTypeBufferSurfaceINTEL"
5179   Ветка SpvOpTypeStructContinuedINTEL
5179     Возвращает "OpTypeStructContinuedINTEL"
5180   Ветка SpvOpConstantCompositeContinuedINTEL
5180     Возвращает "OpConstantCompositeContinuedINTEL"
5181   Ветка SpvOpSpecConstantCompositeContinuedINTEL
5181     Возвращает "OpSpecConstantCompositeContinuedINTEL"
5182   Ветка SpvOpCompositeConstructContinuedINTEL
5182     Возвращает "OpCompositeConstructContinuedINTEL"
5183   Ветка SpvOpConvertFToBF16INTEL
5183     Возвращает "OpConvertFToBF16INTEL"
5184   Ветка SpvOpConvertBF16ToFINTEL
5184     Возвращает "OpConvertBF16ToFINTEL"
5185   Ветка SpvOpControlBarrierArriveINTEL
5185     Возвращает "OpControlBarrierArriveINTEL"
5186   Ветка SpvOpControlBarrierWaitINTEL
5186     Возвращает "OpControlBarrierWaitINTEL"
5187   Ветка SpvOpArithmeticFenceEXT
5187     Возвращает "OpArithmeticFenceEXT"
5188   Ветка SpvOpTaskSequenceCreateINTEL
5188     Возвращает "OpTaskSequenceCreateINTEL"
5189   Ветка SpvOpTaskSequenceAsyncINTEL
5189     Возвращает "OpTaskSequenceAsyncINTEL"
5190   Ветка SpvOpTaskSequenceGetINTEL
5190     Возвращает "OpTaskSequenceGetINTEL"
5191   Ветка SpvOpTaskSequenceReleaseINTEL
5191     Возвращает "OpTaskSequenceReleaseINTEL"
5192   Ветка SpvOpTypeTaskSequenceINTEL
5192     Возвращает "OpTypeTaskSequenceINTEL"
5193   Ветка SpvOpSubgroupBlockPrefetchINTEL
5193     Возвращает "OpSubgroupBlockPrefetchINTEL"
5194   Ветка SpvOpSubgroup2DBlockLoadINTEL
5194     Возвращает "OpSubgroup2DBlockLoadINTEL"
5195   Ветка SpvOpSubgroup2DBlockLoadTransformINTEL
5195     Возвращает "OpSubgroup2DBlockLoadTransformINTEL"
5196   Ветка SpvOpSubgroup2DBlockLoadTransposeINTEL
5196     Возвращает "OpSubgroup2DBlockLoadTransposeINTEL"
5197   Ветка SpvOpSubgroup2DBlockPrefetchINTEL
5197     Возвращает "OpSubgroup2DBlockPrefetchINTEL"
5198   Ветка SpvOpSubgroup2DBlockStoreINTEL
5198     Возвращает "OpSubgroup2DBlockStoreINTEL"
5199   Ветка SpvOpSubgroupMatrixMultiplyAccumulateINTEL
5199     Возвращает "OpSubgroupMatrixMultiplyAccumulateINTEL"
5200   Ветка SpvOpBitwiseFunctionINTEL
5200     Возвращает "OpBitwiseFunctionINTEL"
5201   Ветка SpvOpGroupIMulKHR
5201     Возвращает "OpGroupIMulKHR"
5202   Ветка SpvOpGroupFMulKHR
5202     Возвращает "OpGroupFMulKHR"
5203   Ветка SpvOpGroupBitwiseAndKHR
5203     Возвращает "OpGroupBitwiseAndKHR"
5204   Ветка SpvOpGroupBitwiseOrKHR
5204     Возвращает "OpGroupBitwiseOrKHR"
5205   Ветка SpvOpGroupBitwiseXorKHR
5205     Возвращает "OpGroupBitwiseXorKHR"
5206   Ветка SpvOpGroupLogicalAndKHR
5206     Возвращает "OpGroupLogicalAndKHR"
5207   Ветка SpvOpGroupLogicalOrKHR
5207     Возвращает "OpGroupLogicalOrKHR"
5208   Ветка SpvOpGroupLogicalXorKHR
5208     Возвращает "OpGroupLogicalXorKHR"
5209   Ветка SpvOpRoundFToTF32INTEL
5209     Возвращает "OpRoundFToTF32INTEL"
5210   Ветка SpvOpMaskedGatherINTEL
5210     Возвращает "OpMaskedGatherINTEL"
5211   Ветка SpvOpMaskedScatterINTEL
5211     Возвращает "OpMaskedScatterINTEL"
5212   Ветка SpvOpConvertHandleToImageINTEL
5212     Возвращает "OpConvertHandleToImageINTEL"
5213   Ветка SpvOpConvertHandleToSamplerINTEL
5213     Возвращает "OpConvertHandleToSamplerINTEL"
5214   Ветка SpvOpConvertHandleToSampledImageINTEL
5214     Возвращает "OpConvertHandleToSampledImageINTEL"
5215   Ветка default
5215     Возвращает "Unknown"
```

<a id="sym-1936978"></a>

## spv::HasResultAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 2426 · function

```
void spv::HasResultAndType(Op opcode,bool * hasResult,bool * hasResultType)
```

AST · строки 2426–3239

```
2427 Записывает в *hasResult значение *hasResultType = false
2428 Выбор ветви — switch (opcode)
2429   Ветка default
2429     Выходит из ближайшего цикла или switch — break;
2430   Ветка OpNop
2430     Записывает в *hasResult значение false
2430     Записывает в *hasResultType значение false
2430     Выходит из ближайшего цикла или switch — break;
2431   Ветка OpUndef
2431     Записывает в *hasResult значение true
2431     Записывает в *hasResultType значение true
2431     Выходит из ближайшего цикла или switch — break;
2432   Ветка OpSourceContinued
2432     Записывает в *hasResult значение false
2432     Записывает в *hasResultType значение false
2432     Выходит из ближайшего цикла или switch — break;
2433   Ветка OpSource
2433     Записывает в *hasResult значение false
2433     Записывает в *hasResultType значение false
2433     Выходит из ближайшего цикла или switch — break;
2434   Ветка OpSourceExtension
2434     Записывает в *hasResult значение false
2434     Записывает в *hasResultType значение false
2434     Выходит из ближайшего цикла или switch — break;
2435   Ветка OpName
2435     Записывает в *hasResult значение false
2435     Записывает в *hasResultType значение false
2435     Выходит из ближайшего цикла или switch — break;
2436   Ветка OpMemberName
2436     Записывает в *hasResult значение false
2436     Записывает в *hasResultType значение false
2436     Выходит из ближайшего цикла или switch — break;
2437   Ветка OpString
2437     Записывает в *hasResult значение true
2437     Записывает в *hasResultType значение false
2437     Выходит из ближайшего цикла или switch — break;
2438   Ветка OpLine
2438     Записывает в *hasResult значение false
2438     Записывает в *hasResultType значение false
2438     Выходит из ближайшего цикла или switch — break;
2439   Ветка OpExtension
2439     Записывает в *hasResult значение false
2439     Записывает в *hasResultType значение false
2439     Выходит из ближайшего цикла или switch — break;
2440   Ветка OpExtInstImport
2440     Записывает в *hasResult значение true
2440     Записывает в *hasResultType значение false
2440     Выходит из ближайшего цикла или switch — break;
2441   Ветка OpExtInst
2441     Записывает в *hasResult значение true
2441     Записывает в *hasResultType значение true
2441     Выходит из ближайшего цикла или switch — break;
2442   Ветка OpMemoryModel
2442     Записывает в *hasResult значение false
2442     Записывает в *hasResultType значение false
2442     Выходит из ближайшего цикла или switch — break;
2443   Ветка OpEntryPoint
2443     Записывает в *hasResult значение false
2443     Записывает в *hasResultType значение false
2443     Выходит из ближайшего цикла или switch — break;
2444   Ветка OpExecutionMode
2444     Записывает в *hasResult значение false
2444     Записывает в *hasResultType значение false
2444     Выходит из ближайшего цикла или switch — break;
2445   Ветка OpCapability
2445     Записывает в *hasResult значение false
2445     Записывает в *hasResultType значение false
2445     Выходит из ближайшего цикла или switch — break;
2446   Ветка OpTypeVoid
2446     Записывает в *hasResult значение true
2446     Записывает в *hasResultType значение false
2446     Выходит из ближайшего цикла или switch — break;
2447   Ветка OpTypeBool
2447     Записывает в *hasResult значение true
2447     Записывает в *hasResultType значение false
2447     Выходит из ближайшего цикла или switch — break;
2448   Ветка OpTypeInt
2448     Записывает в *hasResult значение true
2448     Записывает в *hasResultType значение false
2448     Выходит из ближайшего цикла или switch — break;
2449   Ветка OpTypeFloat
2449     Записывает в *hasResult значение true
2449     Записывает в *hasResultType значение false
2449     Выходит из ближайшего цикла или switch — break;
2450   Ветка OpTypeVector
2450     Записывает в *hasResult значение true
2450     Записывает в *hasResultType значение false
2450     Выходит из ближайшего цикла или switch — break;
2451   Ветка OpTypeMatrix
2451     Записывает в *hasResult значение true
2451     Записывает в *hasResultType значение false
2451     Выходит из ближайшего цикла или switch — break;
2452   Ветка OpTypeImage
2452     Записывает в *hasResult значение true
2452     Записывает в *hasResultType значение false
2452     Выходит из ближайшего цикла или switch — break;
2453   Ветка OpTypeSampler
2453     Записывает в *hasResult значение true
2453     Записывает в *hasResultType значение false
2453     Выходит из ближайшего цикла или switch — break;
2454   Ветка OpTypeSampledImage
2454     Записывает в *hasResult значение true
2454     Записывает в *hasResultType значение false
2454     Выходит из ближайшего цикла или switch — break;
2455   Ветка OpTypeArray
2455     Записывает в *hasResult значение true
2455     Записывает в *hasResultType значение false
2455     Выходит из ближайшего цикла или switch — break;
2456   Ветка OpTypeRuntimeArray
2456     Записывает в *hasResult значение true
2456     Записывает в *hasResultType значение false
2456     Выходит из ближайшего цикла или switch — break;
2457   Ветка OpTypeStruct
2457     Записывает в *hasResult значение true
2457     Записывает в *hasResultType значение false
2457     Выходит из ближайшего цикла или switch — break;
2458   Ветка OpTypeOpaque
2458     Записывает в *hasResult значение true
2458     Записывает в *hasResultType значение false
2458     Выходит из ближайшего цикла или switch — break;
2459   Ветка OpTypePointer
2459     Записывает в *hasResult значение true
2459     Записывает в *hasResultType значение false
2459     Выходит из ближайшего цикла или switch — break;
2460   Ветка OpTypeFunction
2460     Записывает в *hasResult значение true
2460     Записывает в *hasResultType значение false
2460     Выходит из ближайшего цикла или switch — break;
2461   Ветка OpTypeEvent
2461     Записывает в *hasResult значение true
2461     Записывает в *hasResultType значение false
2461     Выходит из ближайшего цикла или switch — break;
2462   Ветка OpTypeDeviceEvent
2462     Записывает в *hasResult значение true
2462     Записывает в *hasResultType значение false
2462     Выходит из ближайшего цикла или switch — break;
2463   Ветка OpTypeReserveId
2463     Записывает в *hasResult значение true
2463     Записывает в *hasResultType значение false
2463     Выходит из ближайшего цикла или switch — break;
2464   Ветка OpTypeQueue
2464     Записывает в *hasResult значение true
2464     Записывает в *hasResultType значение false
2464     Выходит из ближайшего цикла или switch — break;
2465   Ветка OpTypePipe
2465     Записывает в *hasResult значение true
2465     Записывает в *hasResultType значение false
2465     Выходит из ближайшего цикла или switch — break;
2466   Ветка OpTypeForwardPointer
2466     Записывает в *hasResult значение false
2466     Записывает в *hasResultType значение false
2466     Выходит из ближайшего цикла или switch — break;
2467   Ветка OpConstantTrue
2467     Записывает в *hasResult значение true
2467     Записывает в *hasResultType значение true
2467     Выходит из ближайшего цикла или switch — break;
2468   Ветка OpConstantFalse
2468     Записывает в *hasResult значение true
2468     Записывает в *hasResultType значение true
2468     Выходит из ближайшего цикла или switch — break;
2469   Ветка OpConstant
2469     Записывает в *hasResult значение true
2469     Записывает в *hasResultType значение true
2469     Выходит из ближайшего цикла или switch — break;
2470   Ветка OpConstantComposite
2470     Записывает в *hasResult значение true
2470     Записывает в *hasResultType значение true
2470     Выходит из ближайшего цикла или switch — break;
2471   Ветка OpConstantSampler
2471     Записывает в *hasResult значение true
2471     Записывает в *hasResultType значение true
2471     Выходит из ближайшего цикла или switch — break;
2472   Ветка OpConstantNull
2472     Записывает в *hasResult значение true
2472     Записывает в *hasResultType значение true
2472     Выходит из ближайшего цикла или switch — break;
2473   Ветка OpSpecConstantTrue
2473     Записывает в *hasResult значение true
2473     Записывает в *hasResultType значение true
2473     Выходит из ближайшего цикла или switch — break;
2474   Ветка OpSpecConstantFalse
2474     Записывает в *hasResult значение true
2474     Записывает в *hasResultType значение true
2474     Выходит из ближайшего цикла или switch — break;
2475   Ветка OpSpecConstant
2475     Записывает в *hasResult значение true
2475     Записывает в *hasResultType значение true
2475     Выходит из ближайшего цикла или switch — break;
2476   Ветка OpSpecConstantComposite
2476     Записывает в *hasResult значение true
2476     Записывает в *hasResultType значение true
2476     Выходит из ближайшего цикла или switch — break;
2477   Ветка OpSpecConstantOp
2477     Записывает в *hasResult значение true
2477     Записывает в *hasResultType значение true
2477     Выходит из ближайшего цикла или switch — break;
2478   Ветка OpFunction
2478     Записывает в *hasResult значение true
2478     Записывает в *hasResultType значение true
2478     Выходит из ближайшего цикла или switch — break;
2479   Ветка OpFunctionParameter
2479     Записывает в *hasResult значение true
2479     Записывает в *hasResultType значение true
2479     Выходит из ближайшего цикла или switch — break;
2480   Ветка OpFunctionEnd
2480     Записывает в *hasResult значение false
2480     Записывает в *hasResultType значение false
2480     Выходит из ближайшего цикла или switch — break;
2481   Ветка OpFunctionCall
2481     Записывает в *hasResult значение true
2481     Записывает в *hasResultType значение true
2481     Выходит из ближайшего цикла или switch — break;
2482   Ветка OpVariable
2482     Записывает в *hasResult значение true
2482     Записывает в *hasResultType значение true
2482     Выходит из ближайшего цикла или switch — break;
2483   Ветка OpImageTexelPointer
2483     Записывает в *hasResult значение true
2483     Записывает в *hasResultType значение true
2483     Выходит из ближайшего цикла или switch — break;
2484   Ветка OpLoad
2484     Записывает в *hasResult значение true
2484     Записывает в *hasResultType значение true
2484     Выходит из ближайшего цикла или switch — break;
2485   Ветка OpStore
2485     Записывает в *hasResult значение false
2485     Записывает в *hasResultType значение false
2485     Выходит из ближайшего цикла или switch — break;
2486   Ветка OpCopyMemory
2486     Записывает в *hasResult значение false
2486     Записывает в *hasResultType значение false
2486     Выходит из ближайшего цикла или switch — break;
2487   Ветка OpCopyMemorySized
2487     Записывает в *hasResult значение false
2487     Записывает в *hasResultType значение false
2487     Выходит из ближайшего цикла или switch — break;
2488   Ветка OpAccessChain
2488     Записывает в *hasResult значение true
2488     Записывает в *hasResultType значение true
2488     Выходит из ближайшего цикла или switch — break;
2489   Ветка OpInBoundsAccessChain
2489     Записывает в *hasResult значение true
2489     Записывает в *hasResultType значение true
2489     Выходит из ближайшего цикла или switch — break;
2490   Ветка OpPtrAccessChain
2490     Записывает в *hasResult значение true
2490     Записывает в *hasResultType значение true
2490     Выходит из ближайшего цикла или switch — break;
2491   Ветка OpArrayLength
2491     Записывает в *hasResult значение true
2491     Записывает в *hasResultType значение true
2491     Выходит из ближайшего цикла или switch — break;
2492   Ветка OpGenericPtrMemSemantics
2492     Записывает в *hasResult значение true
2492     Записывает в *hasResultType значение true
2492     Выходит из ближайшего цикла или switch — break;
2493   Ветка OpInBoundsPtrAccessChain
2493     Записывает в *hasResult значение true
2493     Записывает в *hasResultType значение true
2493     Выходит из ближайшего цикла или switch — break;
2494   Ветка OpDecorate
2494     Записывает в *hasResult значение false
2494     Записывает в *hasResultType значение false
2494     Выходит из ближайшего цикла или switch — break;
2495   Ветка OpMemberDecorate
2495     Записывает в *hasResult значение false
2495     Записывает в *hasResultType значение false
2495     Выходит из ближайшего цикла или switch — break;
2496   Ветка OpDecorationGroup
2496     Записывает в *hasResult значение true
2496     Записывает в *hasResultType значение false
2496     Выходит из ближайшего цикла или switch — break;
2497   Ветка OpGroupDecorate
2497     Записывает в *hasResult значение false
2497     Записывает в *hasResultType значение false
2497     Выходит из ближайшего цикла или switch — break;
2498   Ветка OpGroupMemberDecorate
2498     Записывает в *hasResult значение false
2498     Записывает в *hasResultType значение false
2498     Выходит из ближайшего цикла или switch — break;
2499   Ветка OpVectorExtractDynamic
2499     Записывает в *hasResult значение true
2499     Записывает в *hasResultType значение true
2499     Выходит из ближайшего цикла или switch — break;
2500   Ветка OpVectorInsertDynamic
2500     Записывает в *hasResult значение true
2500     Записывает в *hasResultType значение true
2500     Выходит из ближайшего цикла или switch — break;
2501   Ветка OpVectorShuffle
2501     Записывает в *hasResult значение true
2501     Записывает в *hasResultType значение true
2501     Выходит из ближайшего цикла или switch — break;
2502   Ветка OpCompositeConstruct
2502     Записывает в *hasResult значение true
2502     Записывает в *hasResultType значение true
2502     Выходит из ближайшего цикла или switch — break;
2503   Ветка OpCompositeExtract
2503     Записывает в *hasResult значение true
2503     Записывает в *hasResultType значение true
2503     Выходит из ближайшего цикла или switch — break;
2504   Ветка OpCompositeInsert
2504     Записывает в *hasResult значение true
2504     Записывает в *hasResultType значение true
2504     Выходит из ближайшего цикла или switch — break;
2505   Ветка OpCopyObject
2505     Записывает в *hasResult значение true
2505     Записывает в *hasResultType значение true
2505     Выходит из ближайшего цикла или switch — break;
2506   Ветка OpTranspose
2506     Записывает в *hasResult значение true
2506     Записывает в *hasResultType значение true
2506     Выходит из ближайшего цикла или switch — break;
2507   Ветка OpSampledImage
2507     Записывает в *hasResult значение true
2507     Записывает в *hasResultType значение true
2507     Выходит из ближайшего цикла или switch — break;
2508   Ветка OpImageSampleImplicitLod
2508     Записывает в *hasResult значение true
2508     Записывает в *hasResultType значение true
2508     Выходит из ближайшего цикла или switch — break;
2509   Ветка OpImageSampleExplicitLod
2509     Записывает в *hasResult значение true
2509     Записывает в *hasResultType значение true
2509     Выходит из ближайшего цикла или switch — break;
2510   Ветка OpImageSampleDrefImplicitLod
2510     Записывает в *hasResult значение true
2510     Записывает в *hasResultType значение true
2510     Выходит из ближайшего цикла или switch — break;
2511   Ветка OpImageSampleDrefExplicitLod
2511     Записывает в *hasResult значение true
2511     Записывает в *hasResultType значение true
2511     Выходит из ближайшего цикла или switch — break;
2512   Ветка OpImageSampleProjImplicitLod
2512     Записывает в *hasResult значение true
2512     Записывает в *hasResultType значение true
2512     Выходит из ближайшего цикла или switch — break;
2513   Ветка OpImageSampleProjExplicitLod
2513     Записывает в *hasResult значение true
2513     Записывает в *hasResultType значение true
2513     Выходит из ближайшего цикла или switch — break;
2514   Ветка OpImageSampleProjDrefImplicitLod
2514     Записывает в *hasResult значение true
2514     Записывает в *hasResultType значение true
2514     Выходит из ближайшего цикла или switch — break;
2515   Ветка OpImageSampleProjDrefExplicitLod
2515     Записывает в *hasResult значение true
2515     Записывает в *hasResultType значение true
2515     Выходит из ближайшего цикла или switch — break;
2516   Ветка OpImageFetch
2516     Записывает в *hasResult значение true
2516     Записывает в *hasResultType значение true
2516     Выходит из ближайшего цикла или switch — break;
2517   Ветка OpImageGather
2517     Записывает в *hasResult значение true
2517     Записывает в *hasResultType значение true
2517     Выходит из ближайшего цикла или switch — break;
2518   Ветка OpImageDrefGather
2518     Записывает в *hasResult значение true
2518     Записывает в *hasResultType значение true
2518     Выходит из ближайшего цикла или switch — break;
2519   Ветка OpImageRead
2519     Записывает в *hasResult значение true
2519     Записывает в *hasResultType значение true
2519     Выходит из ближайшего цикла или switch — break;
2520   Ветка OpImageWrite
2520     Записывает в *hasResult значение false
2520     Записывает в *hasResultType значение false
2520     Выходит из ближайшего цикла или switch — break;
2521   Ветка OpImage
2521     Записывает в *hasResult значение true
2521     Записывает в *hasResultType значение true
2521     Выходит из ближайшего цикла или switch — break;
2522   Ветка OpImageQueryFormat
2522     Записывает в *hasResult значение true
2522     Записывает в *hasResultType значение true
2522     Выходит из ближайшего цикла или switch — break;
2523   Ветка OpImageQueryOrder
2523     Записывает в *hasResult значение true
2523     Записывает в *hasResultType значение true
2523     Выходит из ближайшего цикла или switch — break;
2524   Ветка OpImageQuerySizeLod
2524     Записывает в *hasResult значение true
2524     Записывает в *hasResultType значение true
2524     Выходит из ближайшего цикла или switch — break;
2525   Ветка OpImageQuerySize
2525     Записывает в *hasResult значение true
2525     Записывает в *hasResultType значение true
2525     Выходит из ближайшего цикла или switch — break;
2526   Ветка OpImageQueryLod
2526     Записывает в *hasResult значение true
2526     Записывает в *hasResultType значение true
2526     Выходит из ближайшего цикла или switch — break;
2527   Ветка OpImageQueryLevels
2527     Записывает в *hasResult значение true
2527     Записывает в *hasResultType значение true
2527     Выходит из ближайшего цикла или switch — break;
2528   Ветка OpImageQuerySamples
2528     Записывает в *hasResult значение true
2528     Записывает в *hasResultType значение true
2528     Выходит из ближайшего цикла или switch — break;
2529   Ветка OpConvertFToU
2529     Записывает в *hasResult значение true
2529     Записывает в *hasResultType значение true
2529     Выходит из ближайшего цикла или switch — break;
2530   Ветка OpConvertFToS
2530     Записывает в *hasResult значение true
2530     Записывает в *hasResultType значение true
2530     Выходит из ближайшего цикла или switch — break;
2531   Ветка OpConvertSToF
2531     Записывает в *hasResult значение true
2531     Записывает в *hasResultType значение true
2531     Выходит из ближайшего цикла или switch — break;
2532   Ветка OpConvertUToF
2532     Записывает в *hasResult значение true
2532     Записывает в *hasResultType значение true
2532     Выходит из ближайшего цикла или switch — break;
2533   Ветка OpUConvert
2533     Записывает в *hasResult значение true
2533     Записывает в *hasResultType значение true
2533     Выходит из ближайшего цикла или switch — break;
2534   Ветка OpSConvert
2534     Записывает в *hasResult значение true
2534     Записывает в *hasResultType значение true
2534     Выходит из ближайшего цикла или switch — break;
2535   Ветка OpFConvert
2535     Записывает в *hasResult значение true
2535     Записывает в *hasResultType значение true
2535     Выходит из ближайшего цикла или switch — break;
2536   Ветка OpQuantizeToF16
2536     Записывает в *hasResult значение true
2536     Записывает в *hasResultType значение true
2536     Выходит из ближайшего цикла или switch — break;
2537   Ветка OpConvertPtrToU
2537     Записывает в *hasResult значение true
2537     Записывает в *hasResultType значение true
2537     Выходит из ближайшего цикла или switch — break;
2538   Ветка OpSatConvertSToU
2538     Записывает в *hasResult значение true
2538     Записывает в *hasResultType значение true
2538     Выходит из ближайшего цикла или switch — break;
2539   Ветка OpSatConvertUToS
2539     Записывает в *hasResult значение true
2539     Записывает в *hasResultType значение true
2539     Выходит из ближайшего цикла или switch — break;
2540   Ветка OpConvertUToPtr
2540     Записывает в *hasResult значение true
2540     Записывает в *hasResultType значение true
2540     Выходит из ближайшего цикла или switch — break;
2541   Ветка OpPtrCastToGeneric
2541     Записывает в *hasResult значение true
2541     Записывает в *hasResultType значение true
2541     Выходит из ближайшего цикла или switch — break;
2542   Ветка OpGenericCastToPtr
2542     Записывает в *hasResult значение true
2542     Записывает в *hasResultType значение true
2542     Выходит из ближайшего цикла или switch — break;
2543   Ветка OpGenericCastToPtrExplicit
2543     Записывает в *hasResult значение true
2543     Записывает в *hasResultType значение true
2543     Выходит из ближайшего цикла или switch — break;
2544   Ветка OpBitcast
2544     Записывает в *hasResult значение true
2544     Записывает в *hasResultType значение true
2544     Выходит из ближайшего цикла или switch — break;
2545   Ветка OpSNegate
2545     Записывает в *hasResult значение true
2545     Записывает в *hasResultType значение true
2545     Выходит из ближайшего цикла или switch — break;
2546   Ветка OpFNegate
2546     Записывает в *hasResult значение true
2546     Записывает в *hasResultType значение true
2546     Выходит из ближайшего цикла или switch — break;
2547   Ветка OpIAdd
2547     Записывает в *hasResult значение true
2547     Записывает в *hasResultType значение true
2547     Выходит из ближайшего цикла или switch — break;
2548   Ветка OpFAdd
2548     Записывает в *hasResult значение true
2548     Записывает в *hasResultType значение true
2548     Выходит из ближайшего цикла или switch — break;
2549   Ветка OpISub
2549     Записывает в *hasResult значение true
2549     Записывает в *hasResultType значение true
2549     Выходит из ближайшего цикла или switch — break;
2550   Ветка OpFSub
2550     Записывает в *hasResult значение true
2550     Записывает в *hasResultType значение true
2550     Выходит из ближайшего цикла или switch — break;
2551   Ветка OpIMul
2551     Записывает в *hasResult значение true
2551     Записывает в *hasResultType значение true
2551     Выходит из ближайшего цикла или switch — break;
2552   Ветка OpFMul
2552     Записывает в *hasResult значение true
2552     Записывает в *hasResultType значение true
2552     Выходит из ближайшего цикла или switch — break;
2553   Ветка OpUDiv
2553     Записывает в *hasResult значение true
2553     Записывает в *hasResultType значение true
2553     Выходит из ближайшего цикла или switch — break;
2554   Ветка OpSDiv
2554     Записывает в *hasResult значение true
2554     Записывает в *hasResultType значение true
2554     Выходит из ближайшего цикла или switch — break;
2555   Ветка OpFDiv
2555     Записывает в *hasResult значение true
2555     Записывает в *hasResultType значение true
2555     Выходит из ближайшего цикла или switch — break;
2556   Ветка OpUMod
2556     Записывает в *hasResult значение true
2556     Записывает в *hasResultType значение true
2556     Выходит из ближайшего цикла или switch — break;
2557   Ветка OpSRem
2557     Записывает в *hasResult значение true
2557     Записывает в *hasResultType значение true
2557     Выходит из ближайшего цикла или switch — break;
2558   Ветка OpSMod
2558     Записывает в *hasResult значение true
2558     Записывает в *hasResultType значение true
2558     Выходит из ближайшего цикла или switch — break;
2559   Ветка OpFRem
2559     Записывает в *hasResult значение true
2559     Записывает в *hasResultType значение true
2559     Выходит из ближайшего цикла или switch — break;
2560   Ветка OpFMod
2560     Записывает в *hasResult значение true
2560     Записывает в *hasResultType значение true
2560     Выходит из ближайшего цикла или switch — break;
2561   Ветка OpVectorTimesScalar
2561     Записывает в *hasResult значение true
2561     Записывает в *hasResultType значение true
2561     Выходит из ближайшего цикла или switch — break;
2562   Ветка OpMatrixTimesScalar
2562     Записывает в *hasResult значение true
2562     Записывает в *hasResultType значение true
2562     Выходит из ближайшего цикла или switch — break;
2563   Ветка OpVectorTimesMatrix
2563     Записывает в *hasResult значение true
2563     Записывает в *hasResultType значение true
2563     Выходит из ближайшего цикла или switch — break;
2564   Ветка OpMatrixTimesVector
2564     Записывает в *hasResult значение true
2564     Записывает в *hasResultType значение true
2564     Выходит из ближайшего цикла или switch — break;
2565   Ветка OpMatrixTimesMatrix
2565     Записывает в *hasResult значение true
2565     Записывает в *hasResultType значение true
2565     Выходит из ближайшего цикла или switch — break;
2566   Ветка OpOuterProduct
2566     Записывает в *hasResult значение true
2566     Записывает в *hasResultType значение true
2566     Выходит из ближайшего цикла или switch — break;
2567   Ветка OpDot
2567     Записывает в *hasResult значение true
2567     Записывает в *hasResultType значение true
2567     Выходит из ближайшего цикла или switch — break;
2568   Ветка OpIAddCarry
2568     Записывает в *hasResult значение true
2568     Записывает в *hasResultType значение true
2568     Выходит из ближайшего цикла или switch — break;
2569   Ветка OpISubBorrow
2569     Записывает в *hasResult значение true
2569     Записывает в *hasResultType значение true
2569     Выходит из ближайшего цикла или switch — break;
2570   Ветка OpUMulExtended
2570     Записывает в *hasResult значение true
2570     Записывает в *hasResultType значение true
2570     Выходит из ближайшего цикла или switch — break;
2571   Ветка OpSMulExtended
2571     Записывает в *hasResult значение true
2571     Записывает в *hasResultType значение true
2571     Выходит из ближайшего цикла или switch — break;
2572   Ветка OpAny
2572     Записывает в *hasResult значение true
2572     Записывает в *hasResultType значение true
2572     Выходит из ближайшего цикла или switch — break;
2573   Ветка OpAll
2573     Записывает в *hasResult значение true
2573     Записывает в *hasResultType значение true
2573     Выходит из ближайшего цикла или switch — break;
2574   Ветка OpIsNan
2574     Записывает в *hasResult значение true
2574     Записывает в *hasResultType значение true
2574     Выходит из ближайшего цикла или switch — break;
2575   Ветка OpIsInf
2575     Записывает в *hasResult значение true
2575     Записывает в *hasResultType значение true
2575     Выходит из ближайшего цикла или switch — break;
2576   Ветка OpIsFinite
2576     Записывает в *hasResult значение true
2576     Записывает в *hasResultType значение true
2576     Выходит из ближайшего цикла или switch — break;
2577   Ветка OpIsNormal
2577     Записывает в *hasResult значение true
2577     Записывает в *hasResultType значение true
2577     Выходит из ближайшего цикла или switch — break;
2578   Ветка OpSignBitSet
2578     Записывает в *hasResult значение true
2578     Записывает в *hasResultType значение true
2578     Выходит из ближайшего цикла или switch — break;
2579   Ветка OpLessOrGreater
2579     Записывает в *hasResult значение true
2579     Записывает в *hasResultType значение true
2579     Выходит из ближайшего цикла или switch — break;
2580   Ветка OpOrdered
2580     Записывает в *hasResult значение true
2580     Записывает в *hasResultType значение true
2580     Выходит из ближайшего цикла или switch — break;
2581   Ветка OpUnordered
2581     Записывает в *hasResult значение true
2581     Записывает в *hasResultType значение true
2581     Выходит из ближайшего цикла или switch — break;
2582   Ветка OpLogicalEqual
2582     Записывает в *hasResult значение true
2582     Записывает в *hasResultType значение true
2582     Выходит из ближайшего цикла или switch — break;
2583   Ветка OpLogicalNotEqual
2583     Записывает в *hasResult значение true
2583     Записывает в *hasResultType значение true
2583     Выходит из ближайшего цикла или switch — break;
2584   Ветка OpLogicalOr
2584     Записывает в *hasResult значение true
2584     Записывает в *hasResultType значение true
2584     Выходит из ближайшего цикла или switch — break;
2585   Ветка OpLogicalAnd
2585     Записывает в *hasResult значение true
2585     Записывает в *hasResultType значение true
2585     Выходит из ближайшего цикла или switch — break;
2586   Ветка OpLogicalNot
2586     Записывает в *hasResult значение true
2586     Записывает в *hasResultType значение true
2586     Выходит из ближайшего цикла или switch — break;
2587   Ветка OpSelect
2587     Записывает в *hasResult значение true
2587     Записывает в *hasResultType значение true
2587     Выходит из ближайшего цикла или switch — break;
2588   Ветка OpIEqual
2588     Записывает в *hasResult значение true
2588     Записывает в *hasResultType значение true
2588     Выходит из ближайшего цикла или switch — break;
2589   Ветка OpINotEqual
2589     Записывает в *hasResult значение true
2589     Записывает в *hasResultType значение true
2589     Выходит из ближайшего цикла или switch — break;
2590   Ветка OpUGreaterThan
2590     Записывает в *hasResult значение true
2590     Записывает в *hasResultType значение true
2590     Выходит из ближайшего цикла или switch — break;
2591   Ветка OpSGreaterThan
2591     Записывает в *hasResult значение true
2591     Записывает в *hasResultType значение true
2591     Выходит из ближайшего цикла или switch — break;
2592   Ветка OpUGreaterThanEqual
2592     Записывает в *hasResult значение true
2592     Записывает в *hasResultType значение true
2592     Выходит из ближайшего цикла или switch — break;
2593   Ветка OpSGreaterThanEqual
2593     Записывает в *hasResult значение true
2593     Записывает в *hasResultType значение true
2593     Выходит из ближайшего цикла или switch — break;
2594   Ветка OpULessThan
2594     Записывает в *hasResult значение true
2594     Записывает в *hasResultType значение true
2594     Выходит из ближайшего цикла или switch — break;
2595   Ветка OpSLessThan
2595     Записывает в *hasResult значение true
2595     Записывает в *hasResultType значение true
2595     Выходит из ближайшего цикла или switch — break;
2596   Ветка OpULessThanEqual
2596     Записывает в *hasResult значение true
2596     Записывает в *hasResultType значение true
2596     Выходит из ближайшего цикла или switch — break;
2597   Ветка OpSLessThanEqual
2597     Записывает в *hasResult значение true
2597     Записывает в *hasResultType значение true
2597     Выходит из ближайшего цикла или switch — break;
2598   Ветка OpFOrdEqual
2598     Записывает в *hasResult значение true
2598     Записывает в *hasResultType значение true
2598     Выходит из ближайшего цикла или switch — break;
2599   Ветка OpFUnordEqual
2599     Записывает в *hasResult значение true
2599     Записывает в *hasResultType значение true
2599     Выходит из ближайшего цикла или switch — break;
2600   Ветка OpFOrdNotEqual
2600     Записывает в *hasResult значение true
2600     Записывает в *hasResultType значение true
2600     Выходит из ближайшего цикла или switch — break;
2601   Ветка OpFUnordNotEqual
2601     Записывает в *hasResult значение true
2601     Записывает в *hasResultType значение true
2601     Выходит из ближайшего цикла или switch — break;
2602   Ветка OpFOrdLessThan
2602     Записывает в *hasResult значение true
2602     Записывает в *hasResultType значение true
2602     Выходит из ближайшего цикла или switch — break;
2603   Ветка OpFUnordLessThan
2603     Записывает в *hasResult значение true
2603     Записывает в *hasResultType значение true
2603     Выходит из ближайшего цикла или switch — break;
2604   Ветка OpFOrdGreaterThan
2604     Записывает в *hasResult значение true
2604     Записывает в *hasResultType значение true
2604     Выходит из ближайшего цикла или switch — break;
2605   Ветка OpFUnordGreaterThan
2605     Записывает в *hasResult значение true
2605     Записывает в *hasResultType значение true
2605     Выходит из ближайшего цикла или switch — break;
2606   Ветка OpFOrdLessThanEqual
2606     Записывает в *hasResult значение true
2606     Записывает в *hasResultType значение true
2606     Выходит из ближайшего цикла или switch — break;
2607   Ветка OpFUnordLessThanEqual
2607     Записывает в *hasResult значение true
2607     Записывает в *hasResultType значение true
2607     Выходит из ближайшего цикла или switch — break;
2608   Ветка OpFOrdGreaterThanEqual
2608     Записывает в *hasResult значение true
2608     Записывает в *hasResultType значение true
2608     Выходит из ближайшего цикла или switch — break;
2609   Ветка OpFUnordGreaterThanEqual
2609     Записывает в *hasResult значение true
2609     Записывает в *hasResultType значение true
2609     Выходит из ближайшего цикла или switch — break;
2610   Ветка OpShiftRightLogical
2610     Записывает в *hasResult значение true
2610     Записывает в *hasResultType значение true
2610     Выходит из ближайшего цикла или switch — break;
2611   Ветка OpShiftRightArithmetic
2611     Записывает в *hasResult значение true
2611     Записывает в *hasResultType значение true
2611     Выходит из ближайшего цикла или switch — break;
2612   Ветка OpShiftLeftLogical
2612     Записывает в *hasResult значение true
2612     Записывает в *hasResultType значение true
2612     Выходит из ближайшего цикла или switch — break;
2613   Ветка OpBitwiseOr
2613     Записывает в *hasResult значение true
2613     Записывает в *hasResultType значение true
2613     Выходит из ближайшего цикла или switch — break;
2614   Ветка OpBitwiseXor
2614     Записывает в *hasResult значение true
2614     Записывает в *hasResultType значение true
2614     Выходит из ближайшего цикла или switch — break;
2615   Ветка OpBitwiseAnd
2615     Записывает в *hasResult значение true
2615     Записывает в *hasResultType значение true
2615     Выходит из ближайшего цикла или switch — break;
2616   Ветка OpNot
2616     Записывает в *hasResult значение true
2616     Записывает в *hasResultType значение true
2616     Выходит из ближайшего цикла или switch — break;
2617   Ветка OpBitFieldInsert
2617     Записывает в *hasResult значение true
2617     Записывает в *hasResultType значение true
2617     Выходит из ближайшего цикла или switch — break;
2618   Ветка OpBitFieldSExtract
2618     Записывает в *hasResult значение true
2618     Записывает в *hasResultType значение true
2618     Выходит из ближайшего цикла или switch — break;
2619   Ветка OpBitFieldUExtract
2619     Записывает в *hasResult значение true
2619     Записывает в *hasResultType значение true
2619     Выходит из ближайшего цикла или switch — break;
2620   Ветка OpBitReverse
2620     Записывает в *hasResult значение true
2620     Записывает в *hasResultType значение true
2620     Выходит из ближайшего цикла или switch — break;
2621   Ветка OpBitCount
2621     Записывает в *hasResult значение true
2621     Записывает в *hasResultType значение true
2621     Выходит из ближайшего цикла или switch — break;
2622   Ветка OpDPdx
2622     Записывает в *hasResult значение true
2622     Записывает в *hasResultType значение true
2622     Выходит из ближайшего цикла или switch — break;
2623   Ветка OpDPdy
2623     Записывает в *hasResult значение true
2623     Записывает в *hasResultType значение true
2623     Выходит из ближайшего цикла или switch — break;
2624   Ветка OpFwidth
2624     Записывает в *hasResult значение true
2624     Записывает в *hasResultType значение true
2624     Выходит из ближайшего цикла или switch — break;
2625   Ветка OpDPdxFine
2625     Записывает в *hasResult значение true
2625     Записывает в *hasResultType значение true
2625     Выходит из ближайшего цикла или switch — break;
2626   Ветка OpDPdyFine
2626     Записывает в *hasResult значение true
2626     Записывает в *hasResultType значение true
2626     Выходит из ближайшего цикла или switch — break;
2627   Ветка OpFwidthFine
2627     Записывает в *hasResult значение true
2627     Записывает в *hasResultType значение true
2627     Выходит из ближайшего цикла или switch — break;
2628   Ветка OpDPdxCoarse
2628     Записывает в *hasResult значение true
2628     Записывает в *hasResultType значение true
2628     Выходит из ближайшего цикла или switch — break;
2629   Ветка OpDPdyCoarse
2629     Записывает в *hasResult значение true
2629     Записывает в *hasResultType значение true
2629     Выходит из ближайшего цикла или switch — break;
2630   Ветка OpFwidthCoarse
2630     Записывает в *hasResult значение true
2630     Записывает в *hasResultType значение true
2630     Выходит из ближайшего цикла или switch — break;
2631   Ветка OpEmitVertex
2631     Записывает в *hasResult значение false
2631     Записывает в *hasResultType значение false
2631     Выходит из ближайшего цикла или switch — break;
2632   Ветка OpEndPrimitive
2632     Записывает в *hasResult значение false
2632     Записывает в *hasResultType значение false
2632     Выходит из ближайшего цикла или switch — break;
2633   Ветка OpEmitStreamVertex
2633     Записывает в *hasResult значение false
2633     Записывает в *hasResultType значение false
2633     Выходит из ближайшего цикла или switch — break;
2634   Ветка OpEndStreamPrimitive
2634     Записывает в *hasResult значение false
2634     Записывает в *hasResultType значение false
2634     Выходит из ближайшего цикла или switch — break;
2635   Ветка OpControlBarrier
2635     Записывает в *hasResult значение false
2635     Записывает в *hasResultType значение false
2635     Выходит из ближайшего цикла или switch — break;
2636   Ветка OpMemoryBarrier
2636     Записывает в *hasResult значение false
2636     Записывает в *hasResultType значение false
2636     Выходит из ближайшего цикла или switch — break;
2637   Ветка OpAtomicLoad
2637     Записывает в *hasResult значение true
2637     Записывает в *hasResultType значение true
2637     Выходит из ближайшего цикла или switch — break;
2638   Ветка OpAtomicStore
2638     Записывает в *hasResult значение false
2638     Записывает в *hasResultType значение false
2638     Выходит из ближайшего цикла или switch — break;
2639   Ветка OpAtomicExchange
2639     Записывает в *hasResult значение true
2639     Записывает в *hasResultType значение true
2639     Выходит из ближайшего цикла или switch — break;
2640   Ветка OpAtomicCompareExchange
2640     Записывает в *hasResult значение true
2640     Записывает в *hasResultType значение true
2640     Выходит из ближайшего цикла или switch — break;
2641   Ветка OpAtomicCompareExchangeWeak
2641     Записывает в *hasResult значение true
2641     Записывает в *hasResultType значение true
2641     Выходит из ближайшего цикла или switch — break;
2642   Ветка OpAtomicIIncrement
2642     Записывает в *hasResult значение true
2642     Записывает в *hasResultType значение true
2642     Выходит из ближайшего цикла или switch — break;
2643   Ветка OpAtomicIDecrement
2643     Записывает в *hasResult значение true
2643     Записывает в *hasResultType значение true
2643     Выходит из ближайшего цикла или switch — break;
2644   Ветка OpAtomicIAdd
2644     Записывает в *hasResult значение true
2644     Записывает в *hasResultType значение true
2644     Выходит из ближайшего цикла или switch — break;
2645   Ветка OpAtomicISub
2645     Записывает в *hasResult значение true
2645     Записывает в *hasResultType значение true
2645     Выходит из ближайшего цикла или switch — break;
2646   Ветка OpAtomicSMin
2646     Записывает в *hasResult значение true
2646     Записывает в *hasResultType значение true
2646     Выходит из ближайшего цикла или switch — break;
2647   Ветка OpAtomicUMin
2647     Записывает в *hasResult значение true
2647     Записывает в *hasResultType значение true
2647     Выходит из ближайшего цикла или switch — break;
2648   Ветка OpAtomicSMax
2648     Записывает в *hasResult значение true
2648     Записывает в *hasResultType значение true
2648     Выходит из ближайшего цикла или switch — break;
2649   Ветка OpAtomicUMax
2649     Записывает в *hasResult значение true
2649     Записывает в *hasResultType значение true
2649     Выходит из ближайшего цикла или switch — break;
2650   Ветка OpAtomicAnd
2650     Записывает в *hasResult значение true
2650     Записывает в *hasResultType значение true
2650     Выходит из ближайшего цикла или switch — break;
2651   Ветка OpAtomicOr
2651     Записывает в *hasResult значение true
2651     Записывает в *hasResultType значение true
2651     Выходит из ближайшего цикла или switch — break;
2652   Ветка OpAtomicXor
2652     Записывает в *hasResult значение true
2652     Записывает в *hasResultType значение true
2652     Выходит из ближайшего цикла или switch — break;
2653   Ветка OpPhi
2653     Записывает в *hasResult значение true
2653     Записывает в *hasResultType значение true
2653     Выходит из ближайшего цикла или switch — break;
2654   Ветка OpLoopMerge
2654     Записывает в *hasResult значение false
2654     Записывает в *hasResultType значение false
2654     Выходит из ближайшего цикла или switch — break;
2655   Ветка OpSelectionMerge
2655     Записывает в *hasResult значение false
2655     Записывает в *hasResultType значение false
2655     Выходит из ближайшего цикла или switch — break;
2656   Ветка OpLabel
2656     Записывает в *hasResult значение true
2656     Записывает в *hasResultType значение false
2656     Выходит из ближайшего цикла или switch — break;
2657   Ветка OpBranch
2657     Записывает в *hasResult значение false
2657     Записывает в *hasResultType значение false
2657     Выходит из ближайшего цикла или switch — break;
2658   Ветка OpBranchConditional
2658     Записывает в *hasResult значение false
2658     Записывает в *hasResultType значение false
2658     Выходит из ближайшего цикла или switch — break;
2659   Ветка OpSwitch
2659     Записывает в *hasResult значение false
2659     Записывает в *hasResultType значение false
2659     Выходит из ближайшего цикла или switch — break;
2660   Ветка OpKill
2660     Записывает в *hasResult значение false
2660     Записывает в *hasResultType значение false
2660     Выходит из ближайшего цикла или switch — break;
2661   Ветка OpReturn
2661     Записывает в *hasResult значение false
2661     Записывает в *hasResultType значение false
2661     Выходит из ближайшего цикла или switch — break;
2662   Ветка OpReturnValue
2662     Записывает в *hasResult значение false
2662     Записывает в *hasResultType значение false
2662     Выходит из ближайшего цикла или switch — break;
2663   Ветка OpUnreachable
2663     Записывает в *hasResult значение false
2663     Записывает в *hasResultType значение false
2663     Выходит из ближайшего цикла или switch — break;
2664   Ветка OpLifetimeStart
2664     Записывает в *hasResult значение false
2664     Записывает в *hasResultType значение false
2664     Выходит из ближайшего цикла или switch — break;
2665   Ветка OpLifetimeStop
2665     Записывает в *hasResult значение false
2665     Записывает в *hasResultType значение false
2665     Выходит из ближайшего цикла или switch — break;
2666   Ветка OpGroupAsyncCopy
2666     Записывает в *hasResult значение true
2666     Записывает в *hasResultType значение true
2666     Выходит из ближайшего цикла или switch — break;
2667   Ветка OpGroupWaitEvents
2667     Записывает в *hasResult значение false
2667     Записывает в *hasResultType значение false
2667     Выходит из ближайшего цикла или switch — break;
2668   Ветка OpGroupAll
2668     Записывает в *hasResult значение true
2668     Записывает в *hasResultType значение true
2668     Выходит из ближайшего цикла или switch — break;
2669   Ветка OpGroupAny
2669     Записывает в *hasResult значение true
2669     Записывает в *hasResultType значение true
2669     Выходит из ближайшего цикла или switch — break;
2670   Ветка OpGroupBroadcast
2670     Записывает в *hasResult значение true
2670     Записывает в *hasResultType значение true
2670     Выходит из ближайшего цикла или switch — break;
2671   Ветка OpGroupIAdd
2671     Записывает в *hasResult значение true
2671     Записывает в *hasResultType значение true
2671     Выходит из ближайшего цикла или switch — break;
2672   Ветка OpGroupFAdd
2672     Записывает в *hasResult значение true
2672     Записывает в *hasResultType значение true
2672     Выходит из ближайшего цикла или switch — break;
2673   Ветка OpGroupFMin
2673     Записывает в *hasResult значение true
2673     Записывает в *hasResultType значение true
2673     Выходит из ближайшего цикла или switch — break;
2674   Ветка OpGroupUMin
2674     Записывает в *hasResult значение true
2674     Записывает в *hasResultType значение true
2674     Выходит из ближайшего цикла или switch — break;
2675   Ветка OpGroupSMin
2675     Записывает в *hasResult значение true
2675     Записывает в *hasResultType значение true
2675     Выходит из ближайшего цикла или switch — break;
2676   Ветка OpGroupFMax
2676     Записывает в *hasResult значение true
2676     Записывает в *hasResultType значение true
2676     Выходит из ближайшего цикла или switch — break;
2677   Ветка OpGroupUMax
2677     Записывает в *hasResult значение true
2677     Записывает в *hasResultType значение true
2677     Выходит из ближайшего цикла или switch — break;
2678   Ветка OpGroupSMax
2678     Записывает в *hasResult значение true
2678     Записывает в *hasResultType значение true
2678     Выходит из ближайшего цикла или switch — break;
2679   Ветка OpReadPipe
2679     Записывает в *hasResult значение true
2679     Записывает в *hasResultType значение true
2679     Выходит из ближайшего цикла или switch — break;
2680   Ветка OpWritePipe
2680     Записывает в *hasResult значение true
2680     Записывает в *hasResultType значение true
2680     Выходит из ближайшего цикла или switch — break;
2681   Ветка OpReservedReadPipe
2681     Записывает в *hasResult значение true
2681     Записывает в *hasResultType значение true
2681     Выходит из ближайшего цикла или switch — break;
2682   Ветка OpReservedWritePipe
2682     Записывает в *hasResult значение true
2682     Записывает в *hasResultType значение true
2682     Выходит из ближайшего цикла или switch — break;
2683   Ветка OpReserveReadPipePackets
2683     Записывает в *hasResult значение true
2683     Записывает в *hasResultType значение true
2683     Выходит из ближайшего цикла или switch — break;
2684   Ветка OpReserveWritePipePackets
2684     Записывает в *hasResult значение true
2684     Записывает в *hasResultType значение true
2684     Выходит из ближайшего цикла или switch — break;
2685   Ветка OpCommitReadPipe
2685     Записывает в *hasResult значение false
2685     Записывает в *hasResultType значение false
2685     Выходит из ближайшего цикла или switch — break;
2686   Ветка OpCommitWritePipe
2686     Записывает в *hasResult значение false
2686     Записывает в *hasResultType значение false
2686     Выходит из ближайшего цикла или switch — break;
2687   Ветка OpIsValidReserveId
2687     Записывает в *hasResult значение true
2687     Записывает в *hasResultType значение true
2687     Выходит из ближайшего цикла или switch — break;
2688   Ветка OpGetNumPipePackets
2688     Записывает в *hasResult значение true
2688     Записывает в *hasResultType значение true
2688     Выходит из ближайшего цикла или switch — break;
2689   Ветка OpGetMaxPipePackets
2689     Записывает в *hasResult значение true
2689     Записывает в *hasResultType значение true
2689     Выходит из ближайшего цикла или switch — break;
2690   Ветка OpGroupReserveReadPipePackets
2690     Записывает в *hasResult значение true
2690     Записывает в *hasResultType значение true
2690     Выходит из ближайшего цикла или switch — break;
2691   Ветка OpGroupReserveWritePipePackets
2691     Записывает в *hasResult значение true
2691     Записывает в *hasResultType значение true
2691     Выходит из ближайшего цикла или switch — break;
2692   Ветка OpGroupCommitReadPipe
2692     Записывает в *hasResult значение false
2692     Записывает в *hasResultType значение false
2692     Выходит из ближайшего цикла или switch — break;
2693   Ветка OpGroupCommitWritePipe
2693     Записывает в *hasResult значение false
2693     Записывает в *hasResultType значение false
2693     Выходит из ближайшего цикла или switch — break;
2694   Ветка OpEnqueueMarker
2694     Записывает в *hasResult значение true
2694     Записывает в *hasResultType значение true
2694     Выходит из ближайшего цикла или switch — break;
2695   Ветка OpEnqueueKernel
2695     Записывает в *hasResult значение true
2695     Записывает в *hasResultType значение true
2695     Выходит из ближайшего цикла или switch — break;
2696   Ветка OpGetKernelNDrangeSubGroupCount
2696     Записывает в *hasResult значение true
2696     Записывает в *hasResultType значение true
2696     Выходит из ближайшего цикла или switch — break;
2697   Ветка OpGetKernelNDrangeMaxSubGroupSize
2697     Записывает в *hasResult значение true
2697     Записывает в *hasResultType значение true
2697     Выходит из ближайшего цикла или switch — break;
2698   Ветка OpGetKernelWorkGroupSize
2698     Записывает в *hasResult значение true
2698     Записывает в *hasResultType значение true
2698     Выходит из ближайшего цикла или switch — break;
2699   Ветка OpGetKernelPreferredWorkGroupSizeMultiple
2699     Записывает в *hasResult значение true
2699     Записывает в *hasResultType значение true
2699     Выходит из ближайшего цикла или switch — break;
2700   Ветка OpRetainEvent
2700     Записывает в *hasResult значение false
2700     Записывает в *hasResultType значение false
2700     Выходит из ближайшего цикла или switch — break;
2701   Ветка OpReleaseEvent
2701     Записывает в *hasResult значение false
2701     Записывает в *hasResultType значение false
2701     Выходит из ближайшего цикла или switch — break;
2702   Ветка OpCreateUserEvent
2702     Записывает в *hasResult значение true
2702     Записывает в *hasResultType значение true
2702     Выходит из ближайшего цикла или switch — break;
2703   Ветка OpIsValidEvent
2703     Записывает в *hasResult значение true
2703     Записывает в *hasResultType значение true
2703     Выходит из ближайшего цикла или switch — break;
2704   Ветка OpSetUserEventStatus
2704     Записывает в *hasResult значение false
2704     Записывает в *hasResultType значение false
2704     Выходит из ближайшего цикла или switch — break;
2705   Ветка OpCaptureEventProfilingInfo
2705     Записывает в *hasResult значение false
2705     Записывает в *hasResultType значение false
2705     Выходит из ближайшего цикла или switch — break;
2706   Ветка OpGetDefaultQueue
2706     Записывает в *hasResult значение true
2706     Записывает в *hasResultType значение true
2706     Выходит из ближайшего цикла или switch — break;
2707   Ветка OpBuildNDRange
2707     Записывает в *hasResult значение true
2707     Записывает в *hasResultType значение true
2707     Выходит из ближайшего цикла или switch — break;
2708   Ветка OpImageSparseSampleImplicitLod
2708     Записывает в *hasResult значение true
2708     Записывает в *hasResultType значение true
2708     Выходит из ближайшего цикла или switch — break;
2709   Ветка OpImageSparseSampleExplicitLod
2709     Записывает в *hasResult значение true
2709     Записывает в *hasResultType значение true
2709     Выходит из ближайшего цикла или switch — break;
2710   Ветка OpImageSparseSampleDrefImplicitLod
2710     Записывает в *hasResult значение true
2710     Записывает в *hasResultType значение true
2710     Выходит из ближайшего цикла или switch — break;
2711   Ветка OpImageSparseSampleDrefExplicitLod
2711     Записывает в *hasResult значение true
2711     Записывает в *hasResultType значение true
2711     Выходит из ближайшего цикла или switch — break;
2712   Ветка OpImageSparseSampleProjImplicitLod
2712     Записывает в *hasResult значение true
2712     Записывает в *hasResultType значение true
2712     Выходит из ближайшего цикла или switch — break;
2713   Ветка OpImageSparseSampleProjExplicitLod
2713     Записывает в *hasResult значение true
2713     Записывает в *hasResultType значение true
2713     Выходит из ближайшего цикла или switch — break;
2714   Ветка OpImageSparseSampleProjDrefImplicitLod
2714     Записывает в *hasResult значение true
2714     Записывает в *hasResultType значение true
2714     Выходит из ближайшего цикла или switch — break;
2715   Ветка OpImageSparseSampleProjDrefExplicitLod
2715     Записывает в *hasResult значение true
2715     Записывает в *hasResultType значение true
2715     Выходит из ближайшего цикла или switch — break;
2716   Ветка OpImageSparseFetch
2716     Записывает в *hasResult значение true
2716     Записывает в *hasResultType значение true
2716     Выходит из ближайшего цикла или switch — break;
2717   Ветка OpImageSparseGather
2717     Записывает в *hasResult значение true
2717     Записывает в *hasResultType значение true
2717     Выходит из ближайшего цикла или switch — break;
2718   Ветка OpImageSparseDrefGather
2718     Записывает в *hasResult значение true
2718     Записывает в *hasResultType значение true
2718     Выходит из ближайшего цикла или switch — break;
2719   Ветка OpImageSparseTexelsResident
2719     Записывает в *hasResult значение true
2719     Записывает в *hasResultType значение true
2719     Выходит из ближайшего цикла или switch — break;
2720   Ветка OpNoLine
2720     Записывает в *hasResult значение false
2720     Записывает в *hasResultType значение false
2720     Выходит из ближайшего цикла или switch — break;
2721   Ветка OpAtomicFlagTestAndSet
2721     Записывает в *hasResult значение true
2721     Записывает в *hasResultType значение true
2721     Выходит из ближайшего цикла или switch — break;
2722   Ветка OpAtomicFlagClear
2722     Записывает в *hasResult значение false
2722     Записывает в *hasResultType значение false
2722     Выходит из ближайшего цикла или switch — break;
2723   Ветка OpImageSparseRead
2723     Записывает в *hasResult значение true
2723     Записывает в *hasResultType значение true
2723     Выходит из ближайшего цикла или switch — break;
2724   Ветка OpSizeOf
2724     Записывает в *hasResult значение true
2724     Записывает в *hasResultType значение true
2724     Выходит из ближайшего цикла или switch — break;
2725   Ветка OpTypePipeStorage
2725     Записывает в *hasResult значение true
2725     Записывает в *hasResultType значение false
2725     Выходит из ближайшего цикла или switch — break;
2726   Ветка OpConstantPipeStorage
2726     Записывает в *hasResult значение true
2726     Записывает в *hasResultType значение true
2726     Выходит из ближайшего цикла или switch — break;
2727   Ветка OpCreatePipeFromPipeStorage
2727     Записывает в *hasResult значение true
2727     Записывает в *hasResultType значение true
2727     Выходит из ближайшего цикла или switch — break;
2728   Ветка OpGetKernelLocalSizeForSubgroupCount
2728     Записывает в *hasResult значение true
2728     Записывает в *hasResultType значение true
2728     Выходит из ближайшего цикла или switch — break;
2729   Ветка OpGetKernelMaxNumSubgroups
2729     Записывает в *hasResult значение true
2729     Записывает в *hasResultType значение true
2729     Выходит из ближайшего цикла или switch — break;
2730   Ветка OpTypeNamedBarrier
2730     Записывает в *hasResult значение true
2730     Записывает в *hasResultType значение false
2730     Выходит из ближайшего цикла или switch — break;
2731   Ветка OpNamedBarrierInitialize
2731     Записывает в *hasResult значение true
2731     Записывает в *hasResultType значение true
2731     Выходит из ближайшего цикла или switch — break;
2732   Ветка OpMemoryNamedBarrier
2732     Записывает в *hasResult значение false
2732     Записывает в *hasResultType значение false
2732     Выходит из ближайшего цикла или switch — break;
2733   Ветка OpModuleProcessed
2733     Записывает в *hasResult значение false
2733     Записывает в *hasResultType значение false
2733     Выходит из ближайшего цикла или switch — break;
2734   Ветка OpExecutionModeId
2734     Записывает в *hasResult значение false
2734     Записывает в *hasResultType значение false
2734     Выходит из ближайшего цикла или switch — break;
2735   Ветка OpDecorateId
2735     Записывает в *hasResult значение false
2735     Записывает в *hasResultType значение false
2735     Выходит из ближайшего цикла или switch — break;
2736   Ветка OpGroupNonUniformElect
2736     Записывает в *hasResult значение true
2736     Записывает в *hasResultType значение true
2736     Выходит из ближайшего цикла или switch — break;
2737   Ветка OpGroupNonUniformAll
2737     Записывает в *hasResult значение true
2737     Записывает в *hasResultType значение true
2737     Выходит из ближайшего цикла или switch — break;
2738   Ветка OpGroupNonUniformAny
2738     Записывает в *hasResult значение true
2738     Записывает в *hasResultType значение true
2738     Выходит из ближайшего цикла или switch — break;
2739   Ветка OpGroupNonUniformAllEqual
2739     Записывает в *hasResult значение true
2739     Записывает в *hasResultType значение true
2739     Выходит из ближайшего цикла или switch — break;
2740   Ветка OpGroupNonUniformBroadcast
2740     Записывает в *hasResult значение true
2740     Записывает в *hasResultType значение true
2740     Выходит из ближайшего цикла или switch — break;
2741   Ветка OpGroupNonUniformBroadcastFirst
2741     Записывает в *hasResult значение true
2741     Записывает в *hasResultType значение true
2741     Выходит из ближайшего цикла или switch — break;
2742   Ветка OpGroupNonUniformBallot
2742     Записывает в *hasResult значение true
2742     Записывает в *hasResultType значение true
2742     Выходит из ближайшего цикла или switch — break;
2743   Ветка OpGroupNonUniformInverseBallot
2743     Записывает в *hasResult значение true
2743     Записывает в *hasResultType значение true
2743     Выходит из ближайшего цикла или switch — break;
2744   Ветка OpGroupNonUniformBallotBitExtract
2744     Записывает в *hasResult значение true
2744     Записывает в *hasResultType значение true
2744     Выходит из ближайшего цикла или switch — break;
2745   Ветка OpGroupNonUniformBallotBitCount
2745     Записывает в *hasResult значение true
2745     Записывает в *hasResultType значение true
2745     Выходит из ближайшего цикла или switch — break;
2746   Ветка OpGroupNonUniformBallotFindLSB
2746     Записывает в *hasResult значение true
2746     Записывает в *hasResultType значение true
2746     Выходит из ближайшего цикла или switch — break;
2747   Ветка OpGroupNonUniformBallotFindMSB
2747     Записывает в *hasResult значение true
2747     Записывает в *hasResultType значение true
2747     Выходит из ближайшего цикла или switch — break;
2748   Ветка OpGroupNonUniformShuffle
2748     Записывает в *hasResult значение true
2748     Записывает в *hasResultType значение true
2748     Выходит из ближайшего цикла или switch — break;
2749   Ветка OpGroupNonUniformShuffleXor
2749     Записывает в *hasResult значение true
2749     Записывает в *hasResultType значение true
2749     Выходит из ближайшего цикла или switch — break;
2750   Ветка OpGroupNonUniformShuffleUp
2750     Записывает в *hasResult значение true
2750     Записывает в *hasResultType значение true
2750     Выходит из ближайшего цикла или switch — break;
2751   Ветка OpGroupNonUniformShuffleDown
2751     Записывает в *hasResult значение true
2751     Записывает в *hasResultType значение true
2751     Выходит из ближайшего цикла или switch — break;
2752   Ветка OpGroupNonUniformIAdd
2752     Записывает в *hasResult значение true
2752     Записывает в *hasResultType значение true
2752     Выходит из ближайшего цикла или switch — break;
2753   Ветка OpGroupNonUniformFAdd
2753     Записывает в *hasResult значение true
2753     Записывает в *hasResultType значение true
2753     Выходит из ближайшего цикла или switch — break;
2754   Ветка OpGroupNonUniformIMul
2754     Записывает в *hasResult значение true
2754     Записывает в *hasResultType значение true
2754     Выходит из ближайшего цикла или switch — break;
2755   Ветка OpGroupNonUniformFMul
2755     Записывает в *hasResult значение true
2755     Записывает в *hasResultType значение true
2755     Выходит из ближайшего цикла или switch — break;
2756   Ветка OpGroupNonUniformSMin
2756     Записывает в *hasResult значение true
2756     Записывает в *hasResultType значение true
2756     Выходит из ближайшего цикла или switch — break;
2757   Ветка OpGroupNonUniformUMin
2757     Записывает в *hasResult значение true
2757     Записывает в *hasResultType значение true
2757     Выходит из ближайшего цикла или switch — break;
2758   Ветка OpGroupNonUniformFMin
2758     Записывает в *hasResult значение true
2758     Записывает в *hasResultType значение true
2758     Выходит из ближайшего цикла или switch — break;
2759   Ветка OpGroupNonUniformSMax
2759     Записывает в *hasResult значение true
2759     Записывает в *hasResultType значение true
2759     Выходит из ближайшего цикла или switch — break;
2760   Ветка OpGroupNonUniformUMax
2760     Записывает в *hasResult значение true
2760     Записывает в *hasResultType значение true
2760     Выходит из ближайшего цикла или switch — break;
2761   Ветка OpGroupNonUniformFMax
2761     Записывает в *hasResult значение true
2761     Записывает в *hasResultType значение true
2761     Выходит из ближайшего цикла или switch — break;
2762   Ветка OpGroupNonUniformBitwiseAnd
2762     Записывает в *hasResult значение true
2762     Записывает в *hasResultType значение true
2762     Выходит из ближайшего цикла или switch — break;
2763   Ветка OpGroupNonUniformBitwiseOr
2763     Записывает в *hasResult значение true
2763     Записывает в *hasResultType значение true
2763     Выходит из ближайшего цикла или switch — break;
2764   Ветка OpGroupNonUniformBitwiseXor
2764     Записывает в *hasResult значение true
2764     Записывает в *hasResultType значение true
2764     Выходит из ближайшего цикла или switch — break;
2765   Ветка OpGroupNonUniformLogicalAnd
2765     Записывает в *hasResult значение true
2765     Записывает в *hasResultType значение true
2765     Выходит из ближайшего цикла или switch — break;
2766   Ветка OpGroupNonUniformLogicalOr
2766     Записывает в *hasResult значение true
2766     Записывает в *hasResultType значение true
2766     Выходит из ближайшего цикла или switch — break;
2767   Ветка OpGroupNonUniformLogicalXor
2767     Записывает в *hasResult значение true
2767     Записывает в *hasResultType значение true
2767     Выходит из ближайшего цикла или switch — break;
2768   Ветка OpGroupNonUniformQuadBroadcast
2768     Записывает в *hasResult значение true
2768     Записывает в *hasResultType значение true
2768     Выходит из ближайшего цикла или switch — break;
2769   Ветка OpGroupNonUniformQuadSwap
2769     Записывает в *hasResult значение true
2769     Записывает в *hasResultType значение true
2769     Выходит из ближайшего цикла или switch — break;
2770   Ветка OpCopyLogical
2770     Записывает в *hasResult значение true
2770     Записывает в *hasResultType значение true
2770     Выходит из ближайшего цикла или switch — break;
2771   Ветка OpPtrEqual
2771     Записывает в *hasResult значение true
2771     Записывает в *hasResultType значение true
2771     Выходит из ближайшего цикла или switch — break;
2772   Ветка OpPtrNotEqual
2772     Записывает в *hasResult значение true
2772     Записывает в *hasResultType значение true
2772     Выходит из ближайшего цикла или switch — break;
2773   Ветка OpPtrDiff
2773     Записывает в *hasResult значение true
2773     Записывает в *hasResultType значение true
2773     Выходит из ближайшего цикла или switch — break;
2774   Ветка OpColorAttachmentReadEXT
2774     Записывает в *hasResult значение true
2774     Записывает в *hasResultType значение true
2774     Выходит из ближайшего цикла или switch — break;
2775   Ветка OpDepthAttachmentReadEXT
2775     Записывает в *hasResult значение true
2775     Записывает в *hasResultType значение true
2775     Выходит из ближайшего цикла или switch — break;
2776   Ветка OpStencilAttachmentReadEXT
2776     Записывает в *hasResult значение true
2776     Записывает в *hasResultType значение true
2776     Выходит из ближайшего цикла или switch — break;
2777   Ветка OpTypeTensorARM
2777     Записывает в *hasResult значение true
2777     Записывает в *hasResultType значение false
2777     Выходит из ближайшего цикла или switch — break;
2778   Ветка OpTensorReadARM
2778     Записывает в *hasResult значение true
2778     Записывает в *hasResultType значение true
2778     Выходит из ближайшего цикла или switch — break;
2779   Ветка OpTensorWriteARM
2779     Записывает в *hasResult значение false
2779     Записывает в *hasResultType значение false
2779     Выходит из ближайшего цикла или switch — break;
2780   Ветка OpTensorQuerySizeARM
2780     Записывает в *hasResult значение true
2780     Записывает в *hasResultType значение true
2780     Выходит из ближайшего цикла или switch — break;
2781   Ветка OpGraphConstantARM
2781     Записывает в *hasResult значение true
2781     Записывает в *hasResultType значение true
2781     Выходит из ближайшего цикла или switch — break;
2782   Ветка OpGraphEntryPointARM
2782     Записывает в *hasResult значение false
2782     Записывает в *hasResultType значение false
2782     Выходит из ближайшего цикла или switch — break;
2783   Ветка OpGraphARM
2783     Записывает в *hasResult значение true
2783     Записывает в *hasResultType значение true
2783     Выходит из ближайшего цикла или switch — break;
2784   Ветка OpGraphInputARM
2784     Записывает в *hasResult значение true
2784     Записывает в *hasResultType значение true
2784     Выходит из ближайшего цикла или switch — break;
2785   Ветка OpGraphSetOutputARM
2785     Записывает в *hasResult значение false
2785     Записывает в *hasResultType значение false
2785     Выходит из ближайшего цикла или switch — break;
2786   Ветка OpGraphEndARM
2786     Записывает в *hasResult значение false
2786     Записывает в *hasResultType значение false
2786     Выходит из ближайшего цикла или switch — break;
2787   Ветка OpTypeGraphARM
2787     Записывает в *hasResult значение true
2787     Записывает в *hasResultType значение false
2787     Выходит из ближайшего цикла или switch — break;
2788   Ветка OpTerminateInvocation
2788     Записывает в *hasResult значение false
2788     Записывает в *hasResultType значение false
2788     Выходит из ближайшего цикла или switch — break;
2789   Ветка OpTypeUntypedPointerKHR
2789     Записывает в *hasResult значение true
2789     Записывает в *hasResultType значение false
2789     Выходит из ближайшего цикла или switch — break;
2790   Ветка OpUntypedVariableKHR
2790     Записывает в *hasResult значение true
2790     Записывает в *hasResultType значение true
2790     Выходит из ближайшего цикла или switch — break;
2791   Ветка OpUntypedAccessChainKHR
2791     Записывает в *hasResult значение true
2791     Записывает в *hasResultType значение true
2791     Выходит из ближайшего цикла или switch — break;
2792   Ветка OpUntypedInBoundsAccessChainKHR
2792     Записывает в *hasResult значение true
2792     Записывает в *hasResultType значение true
2792     Выходит из ближайшего цикла или switch — break;
2793   Ветка OpSubgroupBallotKHR
2793     Записывает в *hasResult значение true
2793     Записывает в *hasResultType значение true
2793     Выходит из ближайшего цикла или switch — break;
2794   Ветка OpSubgroupFirstInvocationKHR
2794     Записывает в *hasResult значение true
2794     Записывает в *hasResultType значение true
2794     Выходит из ближайшего цикла или switch — break;
2795   Ветка OpUntypedPtrAccessChainKHR
2795     Записывает в *hasResult значение true
2795     Записывает в *hasResultType значение true
2795     Выходит из ближайшего цикла или switch — break;
2796   Ветка OpUntypedInBoundsPtrAccessChainKHR
2796     Записывает в *hasResult значение true
2796     Записывает в *hasResultType значение true
2796     Выходит из ближайшего цикла или switch — break;
2797   Ветка OpUntypedArrayLengthKHR
2797     Записывает в *hasResult значение true
2797     Записывает в *hasResultType значение true
2797     Выходит из ближайшего цикла или switch — break;
2798   Ветка OpUntypedPrefetchKHR
2798     Записывает в *hasResult значение false
2798     Записывает в *hasResultType значение false
2798     Выходит из ближайшего цикла или switch — break;
2799   Ветка OpSubgroupAllKHR
2799     Записывает в *hasResult значение true
2799     Записывает в *hasResultType значение true
2799     Выходит из ближайшего цикла или switch — break;
2800   Ветка OpSubgroupAnyKHR
2800     Записывает в *hasResult значение true
2800     Записывает в *hasResultType значение true
2800     Выходит из ближайшего цикла или switch — break;
2801   Ветка OpSubgroupAllEqualKHR
2801     Записывает в *hasResult значение true
2801     Записывает в *hasResultType значение true
2801     Выходит из ближайшего цикла или switch — break;
2802   Ветка OpGroupNonUniformRotateKHR
2802     Записывает в *hasResult значение true
2802     Записывает в *hasResultType значение true
2802     Выходит из ближайшего цикла или switch — break;
2803   Ветка OpSubgroupReadInvocationKHR
2803     Записывает в *hasResult значение true
2803     Записывает в *hasResultType значение true
2803     Выходит из ближайшего цикла или switch — break;
2804   Ветка OpExtInstWithForwardRefsKHR
2804     Записывает в *hasResult значение true
2804     Записывает в *hasResultType значение true
2804     Выходит из ближайшего цикла или switch — break;
2805   Ветка OpTraceRayKHR
2805     Записывает в *hasResult значение false
2805     Записывает в *hasResultType значение false
2805     Выходит из ближайшего цикла или switch — break;
2806   Ветка OpExecuteCallableKHR
2806     Записывает в *hasResult значение false
2806     Записывает в *hasResultType значение false
2806     Выходит из ближайшего цикла или switch — break;
2807   Ветка OpConvertUToAccelerationStructureKHR
2807     Записывает в *hasResult значение true
2807     Записывает в *hasResultType значение true
2807     Выходит из ближайшего цикла или switch — break;
2808   Ветка OpIgnoreIntersectionKHR
2808     Записывает в *hasResult значение false
2808     Записывает в *hasResultType значение false
2808     Выходит из ближайшего цикла или switch — break;
2809   Ветка OpTerminateRayKHR
2809     Записывает в *hasResult значение false
2809     Записывает в *hasResultType значение false
2809     Выходит из ближайшего цикла или switch — break;
2810   Ветка OpSDot
2810     Записывает в *hasResult значение true
2810     Записывает в *hasResultType значение true
2810     Выходит из ближайшего цикла или switch — break;
2811   Ветка OpUDot
2811     Записывает в *hasResult значение true
2811     Записывает в *hasResultType значение true
2811     Выходит из ближайшего цикла или switch — break;
2812   Ветка OpSUDot
2812     Записывает в *hasResult значение true
2812     Записывает в *hasResultType значение true
2812     Выходит из ближайшего цикла или switch — break;
2813   Ветка OpSDotAccSat
2813     Записывает в *hasResult значение true
2813     Записывает в *hasResultType значение true
2813     Выходит из ближайшего цикла или switch — break;
2814   Ветка OpUDotAccSat
2814     Записывает в *hasResult значение true
2814     Записывает в *hasResultType значение true
2814     Выходит из ближайшего цикла или switch — break;
2815   Ветка OpSUDotAccSat
2815     Записывает в *hasResult значение true
2815     Записывает в *hasResultType значение true
2815     Выходит из ближайшего цикла или switch — break;
2816   Ветка OpTypeCooperativeMatrixKHR
2816     Записывает в *hasResult значение true
2816     Записывает в *hasResultType значение false
2816     Выходит из ближайшего цикла или switch — break;
2817   Ветка OpCooperativeMatrixLoadKHR
2817     Записывает в *hasResult значение true
2817     Записывает в *hasResultType значение true
2817     Выходит из ближайшего цикла или switch — break;
2818   Ветка OpCooperativeMatrixStoreKHR
2818     Записывает в *hasResult значение false
2818     Записывает в *hasResultType значение false
2818     Выходит из ближайшего цикла или switch — break;
2819   Ветка OpCooperativeMatrixMulAddKHR
2819     Записывает в *hasResult значение true
2819     Записывает в *hasResultType значение true
2819     Выходит из ближайшего цикла или switch — break;
2820   Ветка OpCooperativeMatrixLengthKHR
2820     Записывает в *hasResult значение true
2820     Записывает в *hasResultType значение true
2820     Выходит из ближайшего цикла или switch — break;
2821   Ветка OpConstantCompositeReplicateEXT
2821     Записывает в *hasResult значение true
2821     Записывает в *hasResultType значение true
2821     Выходит из ближайшего цикла или switch — break;
2822   Ветка OpSpecConstantCompositeReplicateEXT
2822     Записывает в *hasResult значение true
2822     Записывает в *hasResultType значение true
2822     Выходит из ближайшего цикла или switch — break;
2823   Ветка OpCompositeConstructReplicateEXT
2823     Записывает в *hasResult значение true
2823     Записывает в *hasResultType значение true
2823     Выходит из ближайшего цикла или switch — break;
2824   Ветка OpTypeRayQueryKHR
2824     Записывает в *hasResult значение true
2824     Записывает в *hasResultType значение false
2824     Выходит из ближайшего цикла или switch — break;
2825   Ветка OpRayQueryInitializeKHR
2825     Записывает в *hasResult значение false
2825     Записывает в *hasResultType значение false
2825     Выходит из ближайшего цикла или switch — break;
2826   Ветка OpRayQueryTerminateKHR
2826     Записывает в *hasResult значение false
2826     Записывает в *hasResultType значение false
2826     Выходит из ближайшего цикла или switch — break;
2827   Ветка OpRayQueryGenerateIntersectionKHR
2827     Записывает в *hasResult значение false
2827     Записывает в *hasResultType значение false
2827     Выходит из ближайшего цикла или switch — break;
2828   Ветка OpRayQueryConfirmIntersectionKHR
2828     Записывает в *hasResult значение false
2828     Записывает в *hasResultType значение false
2828     Выходит из ближайшего цикла или switch — break;
2829   Ветка OpRayQueryProceedKHR
2829     Записывает в *hasResult значение true
2829     Записывает в *hasResultType значение true
2829     Выходит из ближайшего цикла или switch — break;
2830   Ветка OpRayQueryGetIntersectionTypeKHR
2830     Записывает в *hasResult значение true
2830     Записывает в *hasResultType значение true
2830     Выходит из ближайшего цикла или switch — break;
2831   Ветка OpImageSampleWeightedQCOM
2831     Записывает в *hasResult значение true
2831     Записывает в *hasResultType значение true
2831     Выходит из ближайшего цикла или switch — break;
2832   Ветка OpImageBoxFilterQCOM
2832     Записывает в *hasResult значение true
2832     Записывает в *hasResultType значение true
2832     Выходит из ближайшего цикла или switch — break;
2833   Ветка OpImageBlockMatchSSDQCOM
2833     Записывает в *hasResult значение true
2833     Записывает в *hasResultType значение true
2833     Выходит из ближайшего цикла или switch — break;
2834   Ветка OpImageBlockMatchSADQCOM
2834     Записывает в *hasResult значение true
2834     Записывает в *hasResultType значение true
2834     Выходит из ближайшего цикла или switch — break;
2835   Ветка OpImageBlockMatchWindowSSDQCOM
2835     Записывает в *hasResult значение true
2835     Записывает в *hasResultType значение true
2835     Выходит из ближайшего цикла или switch — break;
2836   Ветка OpImageBlockMatchWindowSADQCOM
2836     Записывает в *hasResult значение true
2836     Записывает в *hasResultType значение true
2836     Выходит из ближайшего цикла или switch — break;
2837   Ветка OpImageBlockMatchGatherSSDQCOM
2837     Записывает в *hasResult значение true
2837     Записывает в *hasResultType значение true
2837     Выходит из ближайшего цикла или switch — break;
2838   Ветка OpImageBlockMatchGatherSADQCOM
2838     Записывает в *hasResult значение true
2838     Записывает в *hasResultType значение true
2838     Выходит из ближайшего цикла или switch — break;
2839   Ветка OpGroupIAddNonUniformAMD
2839     Записывает в *hasResult значение true
2839     Записывает в *hasResultType значение true
2839     Выходит из ближайшего цикла или switch — break;
2840   Ветка OpGroupFAddNonUniformAMD
2840     Записывает в *hasResult значение true
2840     Записывает в *hasResultType значение true
2840     Выходит из ближайшего цикла или switch — break;
2841   Ветка OpGroupFMinNonUniformAMD
2841     Записывает в *hasResult значение true
2841     Записывает в *hasResultType значение true
2841     Выходит из ближайшего цикла или switch — break;
2842   Ветка OpGroupUMinNonUniformAMD
2842     Записывает в *hasResult значение true
2842     Записывает в *hasResultType значение true
2842     Выходит из ближайшего цикла или switch — break;
2843   Ветка OpGroupSMinNonUniformAMD
2843     Записывает в *hasResult значение true
2843     Записывает в *hasResultType значение true
2843     Выходит из ближайшего цикла или switch — break;
2844   Ветка OpGroupFMaxNonUniformAMD
2844     Записывает в *hasResult значение true
2844     Записывает в *hasResultType значение true
2844     Выходит из ближайшего цикла или switch — break;
2845   Ветка OpGroupUMaxNonUniformAMD
2845     Записывает в *hasResult значение true
2845     Записывает в *hasResultType значение true
2845     Выходит из ближайшего цикла или switch — break;
2846   Ветка OpGroupSMaxNonUniformAMD
2846     Записывает в *hasResult значение true
2846     Записывает в *hasResultType значение true
2846     Выходит из ближайшего цикла или switch — break;
2847   Ветка OpFragmentMaskFetchAMD
2847     Записывает в *hasResult значение true
2847     Записывает в *hasResultType значение true
2847     Выходит из ближайшего цикла или switch — break;
2848   Ветка OpFragmentFetchAMD
2848     Записывает в *hasResult значение true
2848     Записывает в *hasResultType значение true
2848     Выходит из ближайшего цикла или switch — break;
2849   Ветка OpReadClockKHR
2849     Записывает в *hasResult значение true
2849     Записывает в *hasResultType значение true
2849     Выходит из ближайшего цикла или switch — break;
2850   Ветка OpAllocateNodePayloadsAMDX
2850     Записывает в *hasResult значение true
2850     Записывает в *hasResultType значение true
2850     Выходит из ближайшего цикла или switch — break;
2851   Ветка OpEnqueueNodePayloadsAMDX
2851     Записывает в *hasResult значение false
2851     Записывает в *hasResultType значение false
2851     Выходит из ближайшего цикла или switch — break;
2852   Ветка OpTypeNodePayloadArrayAMDX
2852     Записывает в *hasResult значение true
2852     Записывает в *hasResultType значение false
2852     Выходит из ближайшего цикла или switch — break;
2853   Ветка OpFinishWritingNodePayloadAMDX
2853     Записывает в *hasResult значение true
2853     Записывает в *hasResultType значение true
2853     Выходит из ближайшего цикла или switch — break;
2854   Ветка OpNodePayloadArrayLengthAMDX
2854     Записывает в *hasResult значение true
2854     Записывает в *hasResultType значение true
2854     Выходит из ближайшего цикла или switch — break;
2855   Ветка OpIsNodePayloadValidAMDX
2855     Записывает в *hasResult значение true
2855     Записывает в *hasResultType значение true
2855     Выходит из ближайшего цикла или switch — break;
2856   Ветка OpConstantStringAMDX
2856     Записывает в *hasResult значение true
2856     Записывает в *hasResultType значение false
2856     Выходит из ближайшего цикла или switch — break;
2857   Ветка OpSpecConstantStringAMDX
2857     Записывает в *hasResult значение true
2857     Записывает в *hasResultType значение false
2857     Выходит из ближайшего цикла или switch — break;
2858   Ветка OpGroupNonUniformQuadAllKHR
2858     Записывает в *hasResult значение true
2858     Записывает в *hasResultType значение true
2858     Выходит из ближайшего цикла или switch — break;
2859   Ветка OpGroupNonUniformQuadAnyKHR
2859     Записывает в *hasResult значение true
2859     Записывает в *hasResultType значение true
2859     Выходит из ближайшего цикла или switch — break;
2860   Ветка OpHitObjectRecordHitMotionNV
2860     Записывает в *hasResult значение false
2860     Записывает в *hasResultType значение false
2860     Выходит из ближайшего цикла или switch — break;
2861   Ветка OpHitObjectRecordHitWithIndexMotionNV
2861     Записывает в *hasResult значение false
2861     Записывает в *hasResultType значение false
2861     Выходит из ближайшего цикла или switch — break;
2862   Ветка OpHitObjectRecordMissMotionNV
2862     Записывает в *hasResult значение false
2862     Записывает в *hasResultType значение false
2862     Выходит из ближайшего цикла или switch — break;
2863   Ветка OpHitObjectGetWorldToObjectNV
2863     Записывает в *hasResult значение true
2863     Записывает в *hasResultType значение true
2863     Выходит из ближайшего цикла или switch — break;
2864   Ветка OpHitObjectGetObjectToWorldNV
2864     Записывает в *hasResult значение true
2864     Записывает в *hasResultType значение true
2864     Выходит из ближайшего цикла или switch — break;
2865   Ветка OpHitObjectGetObjectRayDirectionNV
2865     Записывает в *hasResult значение true
2865     Записывает в *hasResultType значение true
2865     Выходит из ближайшего цикла или switch — break;
2866   Ветка OpHitObjectGetObjectRayOriginNV
2866     Записывает в *hasResult значение true
2866     Записывает в *hasResultType значение true
2866     Выходит из ближайшего цикла или switch — break;
2867   Ветка OpHitObjectTraceRayMotionNV
2867     Записывает в *hasResult значение false
2867     Записывает в *hasResultType значение false
2867     Выходит из ближайшего цикла или switch — break;
2868   Ветка OpHitObjectGetShaderRecordBufferHandleNV
2868     Записывает в *hasResult значение true
2868     Записывает в *hasResultType значение true
2868     Выходит из ближайшего цикла или switch — break;
2869   Ветка OpHitObjectGetShaderBindingTableRecordIndexNV
2869     Записывает в *hasResult значение true
2869     Записывает в *hasResultType значение true
2869     Выходит из ближайшего цикла или switch — break;
2870   Ветка OpHitObjectRecordEmptyNV
2870     Записывает в *hasResult значение false
2870     Записывает в *hasResultType значение false
2870     Выходит из ближайшего цикла или switch — break;
2871   Ветка OpHitObjectTraceRayNV
2871     Записывает в *hasResult значение false
2871     Записывает в *hasResultType значение false
2871     Выходит из ближайшего цикла или switch — break;
2872   Ветка OpHitObjectRecordHitNV
2872     Записывает в *hasResult значение false
2872     Записывает в *hasResultType значение false
2872     Выходит из ближайшего цикла или switch — break;
2873   Ветка OpHitObjectRecordHitWithIndexNV
2873     Записывает в *hasResult значение false
2873     Записывает в *hasResultType значение false
2873     Выходит из ближайшего цикла или switch — break;
2874   Ветка OpHitObjectRecordMissNV
2874     Записывает в *hasResult значение false
2874     Записывает в *hasResultType значение false
2874     Выходит из ближайшего цикла или switch — break;
2875   Ветка OpHitObjectExecuteShaderNV
2875     Записывает в *hasResult значение false
2875     Записывает в *hasResultType значение false
2875     Выходит из ближайшего цикла или switch — break;
2876   Ветка OpHitObjectGetCurrentTimeNV
2876     Записывает в *hasResult значение true
2876     Записывает в *hasResultType значение true
2876     Выходит из ближайшего цикла или switch — break;
2877   Ветка OpHitObjectGetAttributesNV
2877     Записывает в *hasResult значение false
2877     Записывает в *hasResultType значение false
2877     Выходит из ближайшего цикла или switch — break;
2878   Ветка OpHitObjectGetHitKindNV
2878     Записывает в *hasResult значение true
2878     Записывает в *hasResultType значение true
2878     Выходит из ближайшего цикла или switch — break;
2879   Ветка OpHitObjectGetPrimitiveIndexNV
2879     Записывает в *hasResult значение true
2879     Записывает в *hasResultType значение true
2879     Выходит из ближайшего цикла или switch — break;
2880   Ветка OpHitObjectGetGeometryIndexNV
2880     Записывает в *hasResult значение true
2880     Записывает в *hasResultType значение true
2880     Выходит из ближайшего цикла или switch — break;
2881   Ветка OpHitObjectGetInstanceIdNV
2881     Записывает в *hasResult значение true
2881     Записывает в *hasResultType значение true
2881     Выходит из ближайшего цикла или switch — break;
2882   Ветка OpHitObjectGetInstanceCustomIndexNV
2882     Записывает в *hasResult значение true
2882     Записывает в *hasResultType значение true
2882     Выходит из ближайшего цикла или switch — break;
2883   Ветка OpHitObjectGetWorldRayDirectionNV
2883     Записывает в *hasResult значение true
2883     Записывает в *hasResultType значение true
2883     Выходит из ближайшего цикла или switch — break;
2884   Ветка OpHitObjectGetWorldRayOriginNV
2884     Записывает в *hasResult значение true
2884     Записывает в *hasResultType значение true
2884     Выходит из ближайшего цикла или switch — break;
2885   Ветка OpHitObjectGetRayTMaxNV
2885     Записывает в *hasResult значение true
2885     Записывает в *hasResultType значение true
2885     Выходит из ближайшего цикла или switch — break;
2886   Ветка OpHitObjectGetRayTMinNV
2886     Записывает в *hasResult значение true
2886     Записывает в *hasResultType значение true
2886     Выходит из ближайшего цикла или switch — break;
2887   Ветка OpHitObjectIsEmptyNV
2887     Записывает в *hasResult значение true
2887     Записывает в *hasResultType значение true
2887     Выходит из ближайшего цикла или switch — break;
2888   Ветка OpHitObjectIsHitNV
2888     Записывает в *hasResult значение true
2888     Записывает в *hasResultType значение true
2888     Выходит из ближайшего цикла или switch — break;
2889   Ветка OpHitObjectIsMissNV
2889     Записывает в *hasResult значение true
2889     Записывает в *hasResultType значение true
2889     Выходит из ближайшего цикла или switch — break;
2890   Ветка OpReorderThreadWithHitObjectNV
2890     Записывает в *hasResult значение false
2890     Записывает в *hasResultType значение false
2890     Выходит из ближайшего цикла или switch — break;
2891   Ветка OpReorderThreadWithHintNV
2891     Записывает в *hasResult значение false
2891     Записывает в *hasResultType значение false
2891     Выходит из ближайшего цикла или switch — break;
2892   Ветка OpTypeHitObjectNV
2892     Записывает в *hasResult значение true
2892     Записывает в *hasResultType значение false
2892     Выходит из ближайшего цикла или switch — break;
2893   Ветка OpImageSampleFootprintNV
2893     Записывает в *hasResult значение true
2893     Записывает в *hasResultType значение true
2893     Выходит из ближайшего цикла или switch — break;
2894   Ветка OpTypeCooperativeVectorNV
2894     Записывает в *hasResult значение true
2894     Записывает в *hasResultType значение false
2894     Выходит из ближайшего цикла или switch — break;
2895   Ветка OpCooperativeVectorMatrixMulNV
2895     Записывает в *hasResult значение true
2895     Записывает в *hasResultType значение true
2895     Выходит из ближайшего цикла или switch — break;
2896   Ветка OpCooperativeVectorOuterProductAccumulateNV
2896     Записывает в *hasResult значение false
2896     Записывает в *hasResultType значение false
2896     Выходит из ближайшего цикла или switch — break;
2897   Ветка OpCooperativeVectorReduceSumAccumulateNV
2897     Записывает в *hasResult значение false
2897     Записывает в *hasResultType значение false
2897     Выходит из ближайшего цикла или switch — break;
2898   Ветка OpCooperativeVectorMatrixMulAddNV
2898     Записывает в *hasResult значение true
2898     Записывает в *hasResultType значение true
2898     Выходит из ближайшего цикла или switch — break;
2899   Ветка OpCooperativeMatrixConvertNV
2899     Записывает в *hasResult значение true
2899     Записывает в *hasResultType значение true
2899     Выходит из ближайшего цикла или switch — break;
2900   Ветка OpEmitMeshTasksEXT
2900     Записывает в *hasResult значение false
2900     Записывает в *hasResultType значение false
2900     Выходит из ближайшего цикла или switch — break;
2901   Ветка OpSetMeshOutputsEXT
2901     Записывает в *hasResult значение false
2901     Записывает в *hasResultType значение false
2901     Выходит из ближайшего цикла или switch — break;
2902   Ветка OpGroupNonUniformPartitionNV
2902     Записывает в *hasResult значение true
2902     Записывает в *hasResultType значение true
2902     Выходит из ближайшего цикла или switch — break;
2903   Ветка OpWritePackedPrimitiveIndices4x8NV
2903     Записывает в *hasResult значение false
2903     Записывает в *hasResultType значение false
2903     Выходит из ближайшего цикла или switch — break;
2904   Ветка OpFetchMicroTriangleVertexPositionNV
2904     Записывает в *hasResult значение true
2904     Записывает в *hasResultType значение true
2904     Выходит из ближайшего цикла или switch — break;
2905   Ветка OpFetchMicroTriangleVertexBarycentricNV
2905     Записывает в *hasResult значение true
2905     Записывает в *hasResultType значение true
2905     Выходит из ближайшего цикла или switch — break;
2906   Ветка OpCooperativeVectorLoadNV
2906     Записывает в *hasResult значение true
2906     Записывает в *hasResultType значение true
2906     Выходит из ближайшего цикла или switch — break;
2907   Ветка OpCooperativeVectorStoreNV
2907     Записывает в *hasResult значение false
2907     Записывает в *hasResultType значение false
2907     Выходит из ближайшего цикла или switch — break;
2908   Ветка OpReportIntersectionKHR
2908     Записывает в *hasResult значение true
2908     Записывает в *hasResultType значение true
2908     Выходит из ближайшего цикла или switch — break;
2909   Ветка OpIgnoreIntersectionNV
2909     Записывает в *hasResult значение false
2909     Записывает в *hasResultType значение false
2909     Выходит из ближайшего цикла или switch — break;
2910   Ветка OpTerminateRayNV
2910     Записывает в *hasResult значение false
2910     Записывает в *hasResultType значение false
2910     Выходит из ближайшего цикла или switch — break;
2911   Ветка OpTraceNV
2911     Записывает в *hasResult значение false
2911     Записывает в *hasResultType значение false
2911     Выходит из ближайшего цикла или switch — break;
2912   Ветка OpTraceMotionNV
2912     Записывает в *hasResult значение false
2912     Записывает в *hasResultType значение false
2912     Выходит из ближайшего цикла или switch — break;
2913   Ветка OpTraceRayMotionNV
2913     Записывает в *hasResult значение false
2913     Записывает в *hasResultType значение false
2913     Выходит из ближайшего цикла или switch — break;
2914   Ветка OpRayQueryGetIntersectionTriangleVertexPositionsKHR
2914     Записывает в *hasResult значение true
2914     Записывает в *hasResultType значение true
2914     Выходит из ближайшего цикла или switch — break;
2915   Ветка OpTypeAccelerationStructureKHR
2915     Записывает в *hasResult значение true
2915     Записывает в *hasResultType значение false
2915     Выходит из ближайшего цикла или switch — break;
2916   Ветка OpExecuteCallableNV
2916     Записывает в *hasResult значение false
2916     Записывает в *hasResultType значение false
2916     Выходит из ближайшего цикла или switch — break;
2917   Ветка OpRayQueryGetClusterIdNV
2917     Записывает в *hasResult значение true
2917     Записывает в *hasResultType значение true
2917     Выходит из ближайшего цикла или switch — break;
2918   Ветка OpHitObjectGetClusterIdNV
2918     Записывает в *hasResult значение true
2918     Записывает в *hasResultType значение true
2918     Выходит из ближайшего цикла или switch — break;
2919   Ветка OpTypeCooperativeMatrixNV
2919     Записывает в *hasResult значение true
2919     Записывает в *hasResultType значение false
2919     Выходит из ближайшего цикла или switch — break;
2920   Ветка OpCooperativeMatrixLoadNV
2920     Записывает в *hasResult значение true
2920     Записывает в *hasResultType значение true
2920     Выходит из ближайшего цикла или switch — break;
2921   Ветка OpCooperativeMatrixStoreNV
2921     Записывает в *hasResult значение false
2921     Записывает в *hasResultType значение false
2921     Выходит из ближайшего цикла или switch — break;
2922   Ветка OpCooperativeMatrixMulAddNV
2922     Записывает в *hasResult значение true
2922     Записывает в *hasResultType значение true
2922     Выходит из ближайшего цикла или switch — break;
2923   Ветка OpCooperativeMatrixLengthNV
2923     Записывает в *hasResult значение true
2923     Записывает в *hasResultType значение true
2923     Выходит из ближайшего цикла или switch — break;
2924   Ветка OpBeginInvocationInterlockEXT
2924     Записывает в *hasResult значение false
2924     Записывает в *hasResultType значение false
2924     Выходит из ближайшего цикла или switch — break;
2925   Ветка OpEndInvocationInterlockEXT
2925     Записывает в *hasResult значение false
2925     Записывает в *hasResultType значение false
2925     Выходит из ближайшего цикла или switch — break;
2926   Ветка OpCooperativeMatrixReduceNV
2926     Записывает в *hasResult значение true
2926     Записывает в *hasResultType значение true
2926     Выходит из ближайшего цикла или switch — break;
2927   Ветка OpCooperativeMatrixLoadTensorNV
2927     Записывает в *hasResult значение true
2927     Записывает в *hasResultType значение true
2927     Выходит из ближайшего цикла или switch — break;
2928   Ветка OpCooperativeMatrixStoreTensorNV
2928     Записывает в *hasResult значение false
2928     Записывает в *hasResultType значение false
2928     Выходит из ближайшего цикла или switch — break;
2929   Ветка OpCooperativeMatrixPerElementOpNV
2929     Записывает в *hasResult значение true
2929     Записывает в *hasResultType значение true
2929     Выходит из ближайшего цикла или switch — break;
2930   Ветка OpTypeTensorLayoutNV
2930     Записывает в *hasResult значение true
2930     Записывает в *hasResultType значение false
2930     Выходит из ближайшего цикла или switch — break;
2931   Ветка OpTypeTensorViewNV
2931     Записывает в *hasResult значение true
2931     Записывает в *hasResultType значение false
2931     Выходит из ближайшего цикла или switch — break;
2932   Ветка OpCreateTensorLayoutNV
2932     Записывает в *hasResult значение true
2932     Записывает в *hasResultType значение true
2932     Выходит из ближайшего цикла или switch — break;
2933   Ветка OpTensorLayoutSetDimensionNV
2933     Записывает в *hasResult значение true
2933     Записывает в *hasResultType значение true
2933     Выходит из ближайшего цикла или switch — break;
2934   Ветка OpTensorLayoutSetStrideNV
2934     Записывает в *hasResult значение true
2934     Записывает в *hasResultType значение true
2934     Выходит из ближайшего цикла или switch — break;
2935   Ветка OpTensorLayoutSliceNV
2935     Записывает в *hasResult значение true
2935     Записывает в *hasResultType значение true
2935     Выходит из ближайшего цикла или switch — break;
2936   Ветка OpTensorLayoutSetClampValueNV
2936     Записывает в *hasResult значение true
2936     Записывает в *hasResultType значение true
2936     Выходит из ближайшего цикла или switch — break;
2937   Ветка OpCreateTensorViewNV
2937     Записывает в *hasResult значение true
2937     Записывает в *hasResultType значение true
2937     Выходит из ближайшего цикла или switch — break;
2938   Ветка OpTensorViewSetDimensionNV
2938     Записывает в *hasResult значение true
2938     Записывает в *hasResultType значение true
2938     Выходит из ближайшего цикла или switch — break;
2939   Ветка OpTensorViewSetStrideNV
2939     Записывает в *hasResult значение true
2939     Записывает в *hasResultType значение true
2939     Выходит из ближайшего цикла или switch — break;
2940   Ветка OpDemoteToHelperInvocation
2940     Записывает в *hasResult значение false
2940     Записывает в *hasResultType значение false
2940     Выходит из ближайшего цикла или switch — break;
2941   Ветка OpIsHelperInvocationEXT
2941     Записывает в *hasResult значение true
2941     Записывает в *hasResultType значение true
2941     Выходит из ближайшего цикла или switch — break;
2942   Ветка OpTensorViewSetClipNV
2942     Записывает в *hasResult значение true
2942     Записывает в *hasResultType значение true
2942     Выходит из ближайшего цикла или switch — break;
2943   Ветка OpTensorLayoutSetBlockSizeNV
2943     Записывает в *hasResult значение true
2943     Записывает в *hasResultType значение true
2943     Выходит из ближайшего цикла или switch — break;
2944   Ветка OpCooperativeMatrixTransposeNV
2944     Записывает в *hasResult значение true
2944     Записывает в *hasResultType значение true
2944     Выходит из ближайшего цикла или switch — break;
2945   Ветка OpConvertUToImageNV
2945     Записывает в *hasResult значение true
2945     Записывает в *hasResultType значение true
2945     Выходит из ближайшего цикла или switch — break;
2946   Ветка OpConvertUToSamplerNV
2946     Записывает в *hasResult значение true
2946     Записывает в *hasResultType значение true
2946     Выходит из ближайшего цикла или switch — break;
2947   Ветка OpConvertImageToUNV
2947     Записывает в *hasResult значение true
2947     Записывает в *hasResultType значение true
2947     Выходит из ближайшего цикла или switch — break;
2948   Ветка OpConvertSamplerToUNV
2948     Записывает в *hasResult значение true
2948     Записывает в *hasResultType значение true
2948     Выходит из ближайшего цикла или switch — break;
2949   Ветка OpConvertUToSampledImageNV
2949     Записывает в *hasResult значение true
2949     Записывает в *hasResultType значение true
2949     Выходит из ближайшего цикла или switch — break;
2950   Ветка OpConvertSampledImageToUNV
2950     Записывает в *hasResult значение true
2950     Записывает в *hasResultType значение true
2950     Выходит из ближайшего цикла или switch — break;
2951   Ветка OpSamplerImageAddressingModeNV
2951     Записывает в *hasResult значение false
2951     Записывает в *hasResultType значение false
2951     Выходит из ближайшего цикла или switch — break;
2952   Ветка OpRawAccessChainNV
2952     Записывает в *hasResult значение true
2952     Записывает в *hasResultType значение true
2952     Выходит из ближайшего цикла или switch — break;
2953   Ветка OpRayQueryGetIntersectionSpherePositionNV
2953     Записывает в *hasResult значение true
2953     Записывает в *hasResultType значение true
2953     Выходит из ближайшего цикла или switch — break;
2954   Ветка OpRayQueryGetIntersectionSphereRadiusNV
2954     Записывает в *hasResult значение true
2954     Записывает в *hasResultType значение true
2954     Выходит из ближайшего цикла или switch — break;
2955   Ветка OpRayQueryGetIntersectionLSSPositionsNV
2955     Записывает в *hasResult значение true
2955     Записывает в *hasResultType значение true
2955     Выходит из ближайшего цикла или switch — break;
2956   Ветка OpRayQueryGetIntersectionLSSRadiiNV
2956     Записывает в *hasResult значение true
2956     Записывает в *hasResultType значение true
2956     Выходит из ближайшего цикла или switch — break;
2957   Ветка OpRayQueryGetIntersectionLSSHitValueNV
2957     Записывает в *hasResult значение true
2957     Записывает в *hasResultType значение true
2957     Выходит из ближайшего цикла или switch — break;
2958   Ветка OpHitObjectGetSpherePositionNV
2958     Записывает в *hasResult значение true
2958     Записывает в *hasResultType значение true
2958     Выходит из ближайшего цикла или switch — break;
2959   Ветка OpHitObjectGetSphereRadiusNV
2959     Записывает в *hasResult значение true
2959     Записывает в *hasResultType значение true
2959     Выходит из ближайшего цикла или switch — break;
2960   Ветка OpHitObjectGetLSSPositionsNV
2960     Записывает в *hasResult значение true
2960     Записывает в *hasResultType значение true
2960     Выходит из ближайшего цикла или switch — break;
2961   Ветка OpHitObjectGetLSSRadiiNV
2961     Записывает в *hasResult значение true
2961     Записывает в *hasResultType значение true
2961     Выходит из ближайшего цикла или switch — break;
2962   Ветка OpHitObjectIsSphereHitNV
2962     Записывает в *hasResult значение true
2962     Записывает в *hasResultType значение true
2962     Выходит из ближайшего цикла или switch — break;
2963   Ветка OpHitObjectIsLSSHitNV
2963     Записывает в *hasResult значение true
2963     Записывает в *hasResultType значение true
2963     Выходит из ближайшего цикла или switch — break;
2964   Ветка OpRayQueryIsSphereHitNV
2964     Записывает в *hasResult значение true
2964     Записывает в *hasResultType значение true
2964     Выходит из ближайшего цикла или switch — break;
2965   Ветка OpRayQueryIsLSSHitNV
2965     Записывает в *hasResult значение true
2965     Записывает в *hasResultType значение true
2965     Выходит из ближайшего цикла или switch — break;
2966   Ветка OpSubgroupShuffleINTEL
2966     Записывает в *hasResult значение true
2966     Записывает в *hasResultType значение true
2966     Выходит из ближайшего цикла или switch — break;
2967   Ветка OpSubgroupShuffleDownINTEL
2967     Записывает в *hasResult значение true
2967     Записывает в *hasResultType значение true
2967     Выходит из ближайшего цикла или switch — break;
2968   Ветка OpSubgroupShuffleUpINTEL
2968     Записывает в *hasResult значение true
2968     Записывает в *hasResultType значение true
2968     Выходит из ближайшего цикла или switch — break;
2969   Ветка OpSubgroupShuffleXorINTEL
2969     Записывает в *hasResult значение true
2969     Записывает в *hasResultType значение true
2969     Выходит из ближайшего цикла или switch — break;
2970   Ветка OpSubgroupBlockReadINTEL
2970     Записывает в *hasResult значение true
2970     Записывает в *hasResultType значение true
2970     Выходит из ближайшего цикла или switch — break;
2971   Ветка OpSubgroupBlockWriteINTEL
2971     Записывает в *hasResult значение false
2971     Записывает в *hasResultType значение false
2971     Выходит из ближайшего цикла или switch — break;
2972   Ветка OpSubgroupImageBlockReadINTEL
2972     Записывает в *hasResult значение true
2972     Записывает в *hasResultType значение true
2972     Выходит из ближайшего цикла или switch — break;
2973   Ветка OpSubgroupImageBlockWriteINTEL
2973     Записывает в *hasResult значение false
2973     Записывает в *hasResultType значение false
2973     Выходит из ближайшего цикла или switch — break;
2974   Ветка OpSubgroupImageMediaBlockReadINTEL
2974     Записывает в *hasResult значение true
2974     Записывает в *hasResultType значение true
2974     Выходит из ближайшего цикла или switch — break;
2975   Ветка OpSubgroupImageMediaBlockWriteINTEL
2975     Записывает в *hasResult значение false
2975     Записывает в *hasResultType значение false
2975     Выходит из ближайшего цикла или switch — break;
2976   Ветка OpUCountLeadingZerosINTEL
2976     Записывает в *hasResult значение true
2976     Записывает в *hasResultType значение true
2976     Выходит из ближайшего цикла или switch — break;
2977   Ветка OpUCountTrailingZerosINTEL
2977     Записывает в *hasResult значение true
2977     Записывает в *hasResultType значение true
2977     Выходит из ближайшего цикла или switch — break;
2978   Ветка OpAbsISubINTEL
2978     Записывает в *hasResult значение true
2978     Записывает в *hasResultType значение true
2978     Выходит из ближайшего цикла или switch — break;
2979   Ветка OpAbsUSubINTEL
2979     Записывает в *hasResult значение true
2979     Записывает в *hasResultType значение true
2979     Выходит из ближайшего цикла или switch — break;
2980   Ветка OpIAddSatINTEL
2980     Записывает в *hasResult значение true
2980     Записывает в *hasResultType значение true
2980     Выходит из ближайшего цикла или switch — break;
2981   Ветка OpUAddSatINTEL
2981     Записывает в *hasResult значение true
2981     Записывает в *hasResultType значение true
2981     Выходит из ближайшего цикла или switch — break;
2982   Ветка OpIAverageINTEL
2982     Записывает в *hasResult значение true
2982     Записывает в *hasResultType значение true
2982     Выходит из ближайшего цикла или switch — break;
2983   Ветка OpUAverageINTEL
2983     Записывает в *hasResult значение true
2983     Записывает в *hasResultType значение true
2983     Выходит из ближайшего цикла или switch — break;
2984   Ветка OpIAverageRoundedINTEL
2984     Записывает в *hasResult значение true
2984     Записывает в *hasResultType значение true
2984     Выходит из ближайшего цикла или switch — break;
2985   Ветка OpUAverageRoundedINTEL
2985     Записывает в *hasResult значение true
2985     Записывает в *hasResultType значение true
2985     Выходит из ближайшего цикла или switch — break;
2986   Ветка OpISubSatINTEL
2986     Записывает в *hasResult значение true
2986     Записывает в *hasResultType значение true
2986     Выходит из ближайшего цикла или switch — break;
2987   Ветка OpUSubSatINTEL
2987     Записывает в *hasResult значение true
2987     Записывает в *hasResultType значение true
2987     Выходит из ближайшего цикла или switch — break;
2988   Ветка OpIMul32x16INTEL
2988     Записывает в *hasResult значение true
2988     Записывает в *hasResultType значение true
2988     Выходит из ближайшего цикла или switch — break;
2989   Ветка OpUMul32x16INTEL
2989     Записывает в *hasResult значение true
2989     Записывает в *hasResultType значение true
2989     Выходит из ближайшего цикла или switch — break;
2990   Ветка OpConstantFunctionPointerINTEL
2990     Записывает в *hasResult значение true
2990     Записывает в *hasResultType значение true
2990     Выходит из ближайшего цикла или switch — break;
2991   Ветка OpFunctionPointerCallINTEL
2991     Записывает в *hasResult значение true
2991     Записывает в *hasResultType значение true
2991     Выходит из ближайшего цикла или switch — break;
2992   Ветка OpAsmTargetINTEL
2992     Записывает в *hasResult значение true
2992     Записывает в *hasResultType значение false
2992     Выходит из ближайшего цикла или switch — break;
2993   Ветка OpAsmINTEL
2993     Записывает в *hasResult значение true
2993     Записывает в *hasResultType значение true
2993     Выходит из ближайшего цикла или switch — break;
2994   Ветка OpAsmCallINTEL
2994     Записывает в *hasResult значение true
2994     Записывает в *hasResultType значение true
2994     Выходит из ближайшего цикла или switch — break;
2995   Ветка OpAtomicFMinEXT
2995     Записывает в *hasResult значение true
2995     Записывает в *hasResultType значение true
2995     Выходит из ближайшего цикла или switch — break;
2996   Ветка OpAtomicFMaxEXT
2996     Записывает в *hasResult значение true
2996     Записывает в *hasResultType значение true
2996     Выходит из ближайшего цикла или switch — break;
2997   Ветка OpAssumeTrueKHR
2997     Записывает в *hasResult значение false
2997     Записывает в *hasResultType значение false
2997     Выходит из ближайшего цикла или switch — break;
2998   Ветка OpExpectKHR
2998     Записывает в *hasResult значение true
2998     Записывает в *hasResultType значение true
2998     Выходит из ближайшего цикла или switch — break;
2999   Ветка OpDecorateString
2999     Записывает в *hasResult значение false
2999     Записывает в *hasResultType значение false
2999     Выходит из ближайшего цикла или switch — break;
3000   Ветка OpMemberDecorateString
3000     Записывает в *hasResult значение false
3000     Записывает в *hasResultType значение false
3000     Выходит из ближайшего цикла или switch — break;
3001   Ветка OpVmeImageINTEL
3001     Записывает в *hasResult значение true
3001     Записывает в *hasResultType значение true
3001     Выходит из ближайшего цикла или switch — break;
3002   Ветка OpTypeVmeImageINTEL
3002     Записывает в *hasResult значение true
3002     Записывает в *hasResultType значение false
3002     Выходит из ближайшего цикла или switch — break;
3003   Ветка OpTypeAvcImePayloadINTEL
3003     Записывает в *hasResult значение true
3003     Записывает в *hasResultType значение false
3003     Выходит из ближайшего цикла или switch — break;
3004   Ветка OpTypeAvcRefPayloadINTEL
3004     Записывает в *hasResult значение true
3004     Записывает в *hasResultType значение false
3004     Выходит из ближайшего цикла или switch — break;
3005   Ветка OpTypeAvcSicPayloadINTEL
3005     Записывает в *hasResult значение true
3005     Записывает в *hasResultType значение false
3005     Выходит из ближайшего цикла или switch — break;
3006   Ветка OpTypeAvcMcePayloadINTEL
3006     Записывает в *hasResult значение true
3006     Записывает в *hasResultType значение false
3006     Выходит из ближайшего цикла или switch — break;
3007   Ветка OpTypeAvcMceResultINTEL
3007     Записывает в *hasResult значение true
3007     Записывает в *hasResultType значение false
3007     Выходит из ближайшего цикла или switch — break;
3008   Ветка OpTypeAvcImeResultINTEL
3008     Записывает в *hasResult значение true
3008     Записывает в *hasResultType значение false
3008     Выходит из ближайшего цикла или switch — break;
3009   Ветка OpTypeAvcImeResultSingleReferenceStreamoutINTEL
3009     Записывает в *hasResult значение true
3009     Записывает в *hasResultType значение false
3009     Выходит из ближайшего цикла или switch — break;
3010   Ветка OpTypeAvcImeResultDualReferenceStreamoutINTEL
3010     Записывает в *hasResult значение true
3010     Записывает в *hasResultType значение false
3010     Выходит из ближайшего цикла или switch — break;
3011   Ветка OpTypeAvcImeSingleReferenceStreaminINTEL
3011     Записывает в *hasResult значение true
3011     Записывает в *hasResultType значение false
3011     Выходит из ближайшего цикла или switch — break;
3012   Ветка OpTypeAvcImeDualReferenceStreaminINTEL
3012     Записывает в *hasResult значение true
3012     Записывает в *hasResultType значение false
3012     Выходит из ближайшего цикла или switch — break;
3013   Ветка OpTypeAvcRefResultINTEL
3013     Записывает в *hasResult значение true
3013     Записывает в *hasResultType значение false
3013     Выходит из ближайшего цикла или switch — break;
3014   Ветка OpTypeAvcSicResultINTEL
3014     Записывает в *hasResult значение true
3014     Записывает в *hasResultType значение false
3014     Выходит из ближайшего цикла или switch — break;
3015   Ветка OpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL
3015     Записывает в *hasResult значение true
3015     Записывает в *hasResultType значение true
3015     Выходит из ближайшего цикла или switch — break;
3016   Ветка OpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL
3016     Записывает в *hasResult значение true
3016     Записывает в *hasResultType значение true
3016     Выходит из ближайшего цикла или switch — break;
3017   Ветка OpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL
3017     Записывает в *hasResult значение true
3017     Записывает в *hasResultType значение true
3017     Выходит из ближайшего цикла или switch — break;
3018   Ветка OpSubgroupAvcMceSetInterShapePenaltyINTEL
3018     Записывает в *hasResult значение true
3018     Записывает в *hasResultType значение true
3018     Выходит из ближайшего цикла или switch — break;
3019   Ветка OpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL
3019     Записывает в *hasResult значение true
3019     Записывает в *hasResultType значение true
3019     Выходит из ближайшего цикла или switch — break;
3020   Ветка OpSubgroupAvcMceSetInterDirectionPenaltyINTEL
3020     Записывает в *hasResult значение true
3020     Записывает в *hasResultType значение true
3020     Выходит из ближайшего цикла или switch — break;
3021   Ветка OpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL
3021     Записывает в *hasResult значение true
3021     Записывает в *hasResultType значение true
3021     Выходит из ближайшего цикла или switch — break;
3022   Ветка OpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL
3022     Записывает в *hasResult значение true
3022     Записывает в *hasResultType значение true
3022     Выходит из ближайшего цикла или switch — break;
3023   Ветка OpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL
3023     Записывает в *hasResult значение true
3023     Записывает в *hasResultType значение true
3023     Выходит из ближайшего цикла или switch — break;
3024   Ветка OpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL
3024     Записывает в *hasResult значение true
3024     Записывает в *hasResultType значение true
3024     Выходит из ближайшего цикла или switch — break;
3025   Ветка OpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL
3025     Записывает в *hasResult значение true
3025     Записывает в *hasResultType значение true
3025     Выходит из ближайшего цикла или switch — break;
3026   Ветка OpSubgroupAvcMceSetMotionVectorCostFunctionINTEL
3026     Записывает в *hasResult значение true
3026     Записывает в *hasResultType значение true
3026     Выходит из ближайшего цикла или switch — break;
3027   Ветка OpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL
3027     Записывает в *hasResult значение true
3027     Записывает в *hasResultType значение true
3027     Выходит из ближайшего цикла или switch — break;
3028   Ветка OpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL
3028     Записывает в *hasResult значение true
3028     Записывает в *hasResultType значение true
3028     Выходит из ближайшего цикла или switch — break;
3029   Ветка OpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL
3029     Записывает в *hasResult значение true
3029     Записывает в *hasResultType значение true
3029     Выходит из ближайшего цикла или switch — break;
3030   Ветка OpSubgroupAvcMceSetAcOnlyHaarINTEL
3030     Записывает в *hasResult значение true
3030     Записывает в *hasResultType значение true
3030     Выходит из ближайшего цикла или switch — break;
3031   Ветка OpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL
3031     Записывает в *hasResult значение true
3031     Записывает в *hasResultType значение true
3031     Выходит из ближайшего цикла или switch — break;
3032   Ветка OpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL
3032     Записывает в *hasResult значение true
3032     Записывает в *hasResultType значение true
3032     Выходит из ближайшего цикла или switch — break;
3033   Ветка OpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL
3033     Записывает в *hasResult значение true
3033     Записывает в *hasResultType значение true
3033     Выходит из ближайшего цикла или switch — break;
3034   Ветка OpSubgroupAvcMceConvertToImePayloadINTEL
3034     Записывает в *hasResult значение true
3034     Записывает в *hasResultType значение true
3034     Выходит из ближайшего цикла или switch — break;
3035   Ветка OpSubgroupAvcMceConvertToImeResultINTEL
3035     Записывает в *hasResult значение true
3035     Записывает в *hasResultType значение true
3035     Выходит из ближайшего цикла или switch — break;
3036   Ветка OpSubgroupAvcMceConvertToRefPayloadINTEL
3036     Записывает в *hasResult значение true
3036     Записывает в *hasResultType значение true
3036     Выходит из ближайшего цикла или switch — break;
3037   Ветка OpSubgroupAvcMceConvertToRefResultINTEL
3037     Записывает в *hasResult значение true
3037     Записывает в *hasResultType значение true
3037     Выходит из ближайшего цикла или switch — break;
3038   Ветка OpSubgroupAvcMceConvertToSicPayloadINTEL
3038     Записывает в *hasResult значение true
3038     Записывает в *hasResultType значение true
3038     Выходит из ближайшего цикла или switch — break;
3039   Ветка OpSubgroupAvcMceConvertToSicResultINTEL
3039     Записывает в *hasResult значение true
3039     Записывает в *hasResultType значение true
3039     Выходит из ближайшего цикла или switch — break;
3040   Ветка OpSubgroupAvcMceGetMotionVectorsINTEL
3040     Записывает в *hasResult значение true
3040     Записывает в *hasResultType значение true
3040     Выходит из ближайшего цикла или switch — break;
3041   Ветка OpSubgroupAvcMceGetInterDistortionsINTEL
3041     Записывает в *hasResult значение true
3041     Записывает в *hasResultType значение true
3041     Выходит из ближайшего цикла или switch — break;
3042   Ветка OpSubgroupAvcMceGetBestInterDistortionsINTEL
3042     Записывает в *hasResult значение true
3042     Записывает в *hasResultType значение true
3042     Выходит из ближайшего цикла или switch — break;
3043   Ветка OpSubgroupAvcMceGetInterMajorShapeINTEL
3043     Записывает в *hasResult значение true
3043     Записывает в *hasResultType значение true
3043     Выходит из ближайшего цикла или switch — break;
3044   Ветка OpSubgroupAvcMceGetInterMinorShapeINTEL
3044     Записывает в *hasResult значение true
3044     Записывает в *hasResultType значение true
3044     Выходит из ближайшего цикла или switch — break;
3045   Ветка OpSubgroupAvcMceGetInterDirectionsINTEL
3045     Записывает в *hasResult значение true
3045     Записывает в *hasResultType значение true
3045     Выходит из ближайшего цикла или switch — break;
3046   Ветка OpSubgroupAvcMceGetInterMotionVectorCountINTEL
3046     Записывает в *hasResult значение true
3046     Записывает в *hasResultType значение true
3046     Выходит из ближайшего цикла или switch — break;
3047   Ветка OpSubgroupAvcMceGetInterReferenceIdsINTEL
3047     Записывает в *hasResult значение true
3047     Записывает в *hasResultType значение true
3047     Выходит из ближайшего цикла или switch — break;
3048   Ветка OpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL
3048     Записывает в *hasResult значение true
3048     Записывает в *hasResultType значение true
3048     Выходит из ближайшего цикла или switch — break;
3049   Ветка OpSubgroupAvcImeInitializeINTEL
3049     Записывает в *hasResult значение true
3049     Записывает в *hasResultType значение true
3049     Выходит из ближайшего цикла или switch — break;
3050   Ветка OpSubgroupAvcImeSetSingleReferenceINTEL
3050     Записывает в *hasResult значение true
3050     Записывает в *hasResultType значение true
3050     Выходит из ближайшего цикла или switch — break;
3051   Ветка OpSubgroupAvcImeSetDualReferenceINTEL
3051     Записывает в *hasResult значение true
3051     Записывает в *hasResultType значение true
3051     Выходит из ближайшего цикла или switch — break;
3052   Ветка OpSubgroupAvcImeRefWindowSizeINTEL
3052     Записывает в *hasResult значение true
3052     Записывает в *hasResultType значение true
3052     Выходит из ближайшего цикла или switch — break;
3053   Ветка OpSubgroupAvcImeAdjustRefOffsetINTEL
3053     Записывает в *hasResult значение true
3053     Записывает в *hasResultType значение true
3053     Выходит из ближайшего цикла или switch — break;
3054   Ветка OpSubgroupAvcImeConvertToMcePayloadINTEL
3054     Записывает в *hasResult значение true
3054     Записывает в *hasResultType значение true
3054     Выходит из ближайшего цикла или switch — break;
3055   Ветка OpSubgroupAvcImeSetMaxMotionVectorCountINTEL
3055     Записывает в *hasResult значение true
3055     Записывает в *hasResultType значение true
3055     Выходит из ближайшего цикла или switch — break;
3056   Ветка OpSubgroupAvcImeSetUnidirectionalMixDisableINTEL
3056     Записывает в *hasResult значение true
3056     Записывает в *hasResultType значение true
3056     Выходит из ближайшего цикла или switch — break;
3057   Ветка OpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL
3057     Записывает в *hasResult значение true
3057     Записывает в *hasResultType значение true
3057     Выходит из ближайшего цикла или switch — break;
3058   Ветка OpSubgroupAvcImeSetWeightedSadINTEL
3058     Записывает в *hasResult значение true
3058     Записывает в *hasResultType значение true
3058     Выходит из ближайшего цикла или switch — break;
3059   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceINTEL
3059     Записывает в *hasResult значение true
3059     Записывает в *hasResultType значение true
3059     Выходит из ближайшего цикла или switch — break;
3060   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceINTEL
3060     Записывает в *hasResult значение true
3060     Записывает в *hasResultType значение true
3060     Выходит из ближайшего цикла или switch — break;
3061   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL
3061     Записывает в *hasResult значение true
3061     Записывает в *hasResultType значение true
3061     Выходит из ближайшего цикла или switch — break;
3062   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL
3062     Записывает в *hasResult значение true
3062     Записывает в *hasResultType значение true
3062     Выходит из ближайшего цикла или switch — break;
3063   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL
3063     Записывает в *hasResult значение true
3063     Записывает в *hasResultType значение true
3063     Выходит из ближайшего цикла или switch — break;
3064   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL
3064     Записывает в *hasResult значение true
3064     Записывает в *hasResultType значение true
3064     Выходит из ближайшего цикла или switch — break;
3065   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL
3065     Записывает в *hasResult значение true
3065     Записывает в *hasResultType значение true
3065     Выходит из ближайшего цикла или switch — break;
3066   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL
3066     Записывает в *hasResult значение true
3066     Записывает в *hasResultType значение true
3066     Выходит из ближайшего цикла или switch — break;
3067   Ветка OpSubgroupAvcImeConvertToMceResultINTEL
3067     Записывает в *hasResult значение true
3067     Записывает в *hasResultType значение true
3067     Выходит из ближайшего цикла или switch — break;
3068   Ветка OpSubgroupAvcImeGetSingleReferenceStreaminINTEL
3068     Записывает в *hasResult значение true
3068     Записывает в *hasResultType значение true
3068     Выходит из ближайшего цикла или switch — break;
3069   Ветка OpSubgroupAvcImeGetDualReferenceStreaminINTEL
3069     Записывает в *hasResult значение true
3069     Записывает в *hasResultType значение true
3069     Выходит из ближайшего цикла или switch — break;
3070   Ветка OpSubgroupAvcImeStripSingleReferenceStreamoutINTEL
3070     Записывает в *hasResult значение true
3070     Записывает в *hasResultType значение true
3070     Выходит из ближайшего цикла или switch — break;
3071   Ветка OpSubgroupAvcImeStripDualReferenceStreamoutINTEL
3071     Записывает в *hasResult значение true
3071     Записывает в *hasResultType значение true
3071     Выходит из ближайшего цикла или switch — break;
3072   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL
3072     Записывает в *hasResult значение true
3072     Записывает в *hasResultType значение true
3072     Выходит из ближайшего цикла или switch — break;
3073   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL
3073     Записывает в *hasResult значение true
3073     Записывает в *hasResultType значение true
3073     Выходит из ближайшего цикла или switch — break;
3074   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL
3074     Записывает в *hasResult значение true
3074     Записывает в *hasResultType значение true
3074     Выходит из ближайшего цикла или switch — break;
3075   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL
3075     Записывает в *hasResult значение true
3075     Записывает в *hasResultType значение true
3075     Выходит из ближайшего цикла или switch — break;
3076   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL
3076     Записывает в *hasResult значение true
3076     Записывает в *hasResultType значение true
3076     Выходит из ближайшего цикла или switch — break;
3077   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL
3077     Записывает в *hasResult значение true
3077     Записывает в *hasResultType значение true
3077     Выходит из ближайшего цикла или switch — break;
3078   Ветка OpSubgroupAvcImeGetBorderReachedINTEL
3078     Записывает в *hasResult значение true
3078     Записывает в *hasResultType значение true
3078     Выходит из ближайшего цикла или switch — break;
3079   Ветка OpSubgroupAvcImeGetTruncatedSearchIndicationINTEL
3079     Записывает в *hasResult значение true
3079     Записывает в *hasResultType значение true
3079     Выходит из ближайшего цикла или switch — break;
3080   Ветка OpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL
3080     Записывает в *hasResult значение true
3080     Записывает в *hasResultType значение true
3080     Выходит из ближайшего цикла или switch — break;
3081   Ветка OpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL
3081     Записывает в *hasResult значение true
3081     Записывает в *hasResultType значение true
3081     Выходит из ближайшего цикла или switch — break;
3082   Ветка OpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL
3082     Записывает в *hasResult значение true
3082     Записывает в *hasResultType значение true
3082     Выходит из ближайшего цикла или switch — break;
3083   Ветка OpSubgroupAvcFmeInitializeINTEL
3083     Записывает в *hasResult значение true
3083     Записывает в *hasResultType значение true
3083     Выходит из ближайшего цикла или switch — break;
3084   Ветка OpSubgroupAvcBmeInitializeINTEL
3084     Записывает в *hasResult значение true
3084     Записывает в *hasResultType значение true
3084     Выходит из ближайшего цикла или switch — break;
3085   Ветка OpSubgroupAvcRefConvertToMcePayloadINTEL
3085     Записывает в *hasResult значение true
3085     Записывает в *hasResultType значение true
3085     Выходит из ближайшего цикла или switch — break;
3086   Ветка OpSubgroupAvcRefSetBidirectionalMixDisableINTEL
3086     Записывает в *hasResult значение true
3086     Записывает в *hasResultType значение true
3086     Выходит из ближайшего цикла или switch — break;
3087   Ветка OpSubgroupAvcRefSetBilinearFilterEnableINTEL
3087     Записывает в *hasResult значение true
3087     Записывает в *hasResultType значение true
3087     Выходит из ближайшего цикла или switch — break;
3088   Ветка OpSubgroupAvcRefEvaluateWithSingleReferenceINTEL
3088     Записывает в *hasResult значение true
3088     Записывает в *hasResultType значение true
3088     Выходит из ближайшего цикла или switch — break;
3089   Ветка OpSubgroupAvcRefEvaluateWithDualReferenceINTEL
3089     Записывает в *hasResult значение true
3089     Записывает в *hasResultType значение true
3089     Выходит из ближайшего цикла или switch — break;
3090   Ветка OpSubgroupAvcRefEvaluateWithMultiReferenceINTEL
3090     Записывает в *hasResult значение true
3090     Записывает в *hasResultType значение true
3090     Выходит из ближайшего цикла или switch — break;
3091   Ветка OpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL
3091     Записывает в *hasResult значение true
3091     Записывает в *hasResultType значение true
3091     Выходит из ближайшего цикла или switch — break;
3092   Ветка OpSubgroupAvcRefConvertToMceResultINTEL
3092     Записывает в *hasResult значение true
3092     Записывает в *hasResultType значение true
3092     Выходит из ближайшего цикла или switch — break;
3093   Ветка OpSubgroupAvcSicInitializeINTEL
3093     Записывает в *hasResult значение true
3093     Записывает в *hasResultType значение true
3093     Выходит из ближайшего цикла или switch — break;
3094   Ветка OpSubgroupAvcSicConfigureSkcINTEL
3094     Записывает в *hasResult значение true
3094     Записывает в *hasResultType значение true
3094     Выходит из ближайшего цикла или switch — break;
3095   Ветка OpSubgroupAvcSicConfigureIpeLumaINTEL
3095     Записывает в *hasResult значение true
3095     Записывает в *hasResultType значение true
3095     Выходит из ближайшего цикла или switch — break;
3096   Ветка OpSubgroupAvcSicConfigureIpeLumaChromaINTEL
3096     Записывает в *hasResult значение true
3096     Записывает в *hasResultType значение true
3096     Выходит из ближайшего цикла или switch — break;
3097   Ветка OpSubgroupAvcSicGetMotionVectorMaskINTEL
3097     Записывает в *hasResult значение true
3097     Записывает в *hasResultType значение true
3097     Выходит из ближайшего цикла или switch — break;
3098   Ветка OpSubgroupAvcSicConvertToMcePayloadINTEL
3098     Записывает в *hasResult значение true
3098     Записывает в *hasResultType значение true
3098     Выходит из ближайшего цикла или switch — break;
3099   Ветка OpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL
3099     Записывает в *hasResult значение true
3099     Записывает в *hasResultType значение true
3099     Выходит из ближайшего цикла или switch — break;
3100   Ветка OpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL
3100     Записывает в *hasResult значение true
3100     Записывает в *hasResultType значение true
3100     Выходит из ближайшего цикла или switch — break;
3101   Ветка OpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL
3101     Записывает в *hasResult значение true
3101     Записывает в *hasResultType значение true
3101     Выходит из ближайшего цикла или switch — break;
3102   Ветка OpSubgroupAvcSicSetBilinearFilterEnableINTEL
3102     Записывает в *hasResult значение true
3102     Записывает в *hasResultType значение true
3102     Выходит из ближайшего цикла или switch — break;
3103   Ветка OpSubgroupAvcSicSetSkcForwardTransformEnableINTEL
3103     Записывает в *hasResult значение true
3103     Записывает в *hasResultType значение true
3103     Выходит из ближайшего цикла или switch — break;
3104   Ветка OpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL
3104     Записывает в *hasResult значение true
3104     Записывает в *hasResultType значение true
3104     Выходит из ближайшего цикла или switch — break;
3105   Ветка OpSubgroupAvcSicEvaluateIpeINTEL
3105     Записывает в *hasResult значение true
3105     Записывает в *hasResultType значение true
3105     Выходит из ближайшего цикла или switch — break;
3106   Ветка OpSubgroupAvcSicEvaluateWithSingleReferenceINTEL
3106     Записывает в *hasResult значение true
3106     Записывает в *hasResultType значение true
3106     Выходит из ближайшего цикла или switch — break;
3107   Ветка OpSubgroupAvcSicEvaluateWithDualReferenceINTEL
3107     Записывает в *hasResult значение true
3107     Записывает в *hasResultType значение true
3107     Выходит из ближайшего цикла или switch — break;
3108   Ветка OpSubgroupAvcSicEvaluateWithMultiReferenceINTEL
3108     Записывает в *hasResult значение true
3108     Записывает в *hasResultType значение true
3108     Выходит из ближайшего цикла или switch — break;
3109   Ветка OpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL
3109     Записывает в *hasResult значение true
3109     Записывает в *hasResultType значение true
3109     Выходит из ближайшего цикла или switch — break;
3110   Ветка OpSubgroupAvcSicConvertToMceResultINTEL
3110     Записывает в *hasResult значение true
3110     Записывает в *hasResultType значение true
3110     Выходит из ближайшего цикла или switch — break;
3111   Ветка OpSubgroupAvcSicGetIpeLumaShapeINTEL
3111     Записывает в *hasResult значение true
3111     Записывает в *hasResultType значение true
3111     Выходит из ближайшего цикла или switch — break;
3112   Ветка OpSubgroupAvcSicGetBestIpeLumaDistortionINTEL
3112     Записывает в *hasResult значение true
3112     Записывает в *hasResultType значение true
3112     Выходит из ближайшего цикла или switch — break;
3113   Ветка OpSubgroupAvcSicGetBestIpeChromaDistortionINTEL
3113     Записывает в *hasResult значение true
3113     Записывает в *hasResultType значение true
3113     Выходит из ближайшего цикла или switch — break;
3114   Ветка OpSubgroupAvcSicGetPackedIpeLumaModesINTEL
3114     Записывает в *hasResult значение true
3114     Записывает в *hasResultType значение true
3114     Выходит из ближайшего цикла или switch — break;
3115   Ветка OpSubgroupAvcSicGetIpeChromaModeINTEL
3115     Записывает в *hasResult значение true
3115     Записывает в *hasResultType значение true
3115     Выходит из ближайшего цикла или switch — break;
3116   Ветка OpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL
3116     Записывает в *hasResult значение true
3116     Записывает в *hasResultType значение true
3116     Выходит из ближайшего цикла или switch — break;
3117   Ветка OpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL
3117     Записывает в *hasResult значение true
3117     Записывает в *hasResultType значение true
3117     Выходит из ближайшего цикла или switch — break;
3118   Ветка OpSubgroupAvcSicGetInterRawSadsINTEL
3118     Записывает в *hasResult значение true
3118     Записывает в *hasResultType значение true
3118     Выходит из ближайшего цикла или switch — break;
3119   Ветка OpVariableLengthArrayINTEL
3119     Записывает в *hasResult значение true
3119     Записывает в *hasResultType значение true
3119     Выходит из ближайшего цикла или switch — break;
3120   Ветка OpSaveMemoryINTEL
3120     Записывает в *hasResult значение true
3120     Записывает в *hasResultType значение true
3120     Выходит из ближайшего цикла или switch — break;
3121   Ветка OpRestoreMemoryINTEL
3121     Записывает в *hasResult значение false
3121     Записывает в *hasResultType значение false
3121     Выходит из ближайшего цикла или switch — break;
3122   Ветка OpArbitraryFloatSinCosPiINTEL
3122     Записывает в *hasResult значение true
3122     Записывает в *hasResultType значение true
3122     Выходит из ближайшего цикла или switch — break;
3123   Ветка OpArbitraryFloatCastINTEL
3123     Записывает в *hasResult значение true
3123     Записывает в *hasResultType значение true
3123     Выходит из ближайшего цикла или switch — break;
3124   Ветка OpArbitraryFloatCastFromIntINTEL
3124     Записывает в *hasResult значение true
3124     Записывает в *hasResultType значение true
3124     Выходит из ближайшего цикла или switch — break;
3125   Ветка OpArbitraryFloatCastToIntINTEL
3125     Записывает в *hasResult значение true
3125     Записывает в *hasResultType значение true
3125     Выходит из ближайшего цикла или switch — break;
3126   Ветка OpArbitraryFloatAddINTEL
3126     Записывает в *hasResult значение true
3126     Записывает в *hasResultType значение true
3126     Выходит из ближайшего цикла или switch — break;
3127   Ветка OpArbitraryFloatSubINTEL
3127     Записывает в *hasResult значение true
3127     Записывает в *hasResultType значение true
3127     Выходит из ближайшего цикла или switch — break;
3128   Ветка OpArbitraryFloatMulINTEL
3128     Записывает в *hasResult значение true
3128     Записывает в *hasResultType значение true
3128     Выходит из ближайшего цикла или switch — break;
3129   Ветка OpArbitraryFloatDivINTEL
3129     Записывает в *hasResult значение true
3129     Записывает в *hasResultType значение true
3129     Выходит из ближайшего цикла или switch — break;
3130   Ветка OpArbitraryFloatGTINTEL
3130     Записывает в *hasResult значение true
3130     Записывает в *hasResultType значение true
3130     Выходит из ближайшего цикла или switch — break;
3131   Ветка OpArbitraryFloatGEINTEL
3131     Записывает в *hasResult значение true
3131     Записывает в *hasResultType значение true
3131     Выходит из ближайшего цикла или switch — break;
3132   Ветка OpArbitraryFloatLTINTEL
3132     Записывает в *hasResult значение true
3132     Записывает в *hasResultType значение true
3132     Выходит из ближайшего цикла или switch — break;
3133   Ветка OpArbitraryFloatLEINTEL
3133     Записывает в *hasResult значение true
3133     Записывает в *hasResultType значение true
3133     Выходит из ближайшего цикла или switch — break;
3134   Ветка OpArbitraryFloatEQINTEL
3134     Записывает в *hasResult значение true
3134     Записывает в *hasResultType значение true
3134     Выходит из ближайшего цикла или switch — break;
3135   Ветка OpArbitraryFloatRecipINTEL
3135     Записывает в *hasResult значение true
3135     Записывает в *hasResultType значение true
3135     Выходит из ближайшего цикла или switch — break;
3136   Ветка OpArbitraryFloatRSqrtINTEL
3136     Записывает в *hasResult значение true
3136     Записывает в *hasResultType значение true
3136     Выходит из ближайшего цикла или switch — break;
3137   Ветка OpArbitraryFloatCbrtINTEL
3137     Записывает в *hasResult значение true
3137     Записывает в *hasResultType значение true
3137     Выходит из ближайшего цикла или switch — break;
3138   Ветка OpArbitraryFloatHypotINTEL
3138     Записывает в *hasResult значение true
3138     Записывает в *hasResultType значение true
3138     Выходит из ближайшего цикла или switch — break;
3139   Ветка OpArbitraryFloatSqrtINTEL
3139     Записывает в *hasResult значение true
3139     Записывает в *hasResultType значение true
3139     Выходит из ближайшего цикла или switch — break;
3140   Ветка OpArbitraryFloatLogINTEL
3140     Записывает в *hasResult значение true
3140     Записывает в *hasResultType значение true
3140     Выходит из ближайшего цикла или switch — break;
3141   Ветка OpArbitraryFloatLog2INTEL
3141     Записывает в *hasResult значение true
3141     Записывает в *hasResultType значение true
3141     Выходит из ближайшего цикла или switch — break;
3142   Ветка OpArbitraryFloatLog10INTEL
3142     Записывает в *hasResult значение true
3142     Записывает в *hasResultType значение true
3142     Выходит из ближайшего цикла или switch — break;
3143   Ветка OpArbitraryFloatLog1pINTEL
3143     Записывает в *hasResult значение true
3143     Записывает в *hasResultType значение true
3143     Выходит из ближайшего цикла или switch — break;
3144   Ветка OpArbitraryFloatExpINTEL
3144     Записывает в *hasResult значение true
3144     Записывает в *hasResultType значение true
3144     Выходит из ближайшего цикла или switch — break;
3145   Ветка OpArbitraryFloatExp2INTEL
3145     Записывает в *hasResult значение true
3145     Записывает в *hasResultType значение true
3145     Выходит из ближайшего цикла или switch — break;
3146   Ветка OpArbitraryFloatExp10INTEL
3146     Записывает в *hasResult значение true
3146     Записывает в *hasResultType значение true
3146     Выходит из ближайшего цикла или switch — break;
3147   Ветка OpArbitraryFloatExpm1INTEL
3147     Записывает в *hasResult значение true
3147     Записывает в *hasResultType значение true
3147     Выходит из ближайшего цикла или switch — break;
3148   Ветка OpArbitraryFloatSinINTEL
3148     Записывает в *hasResult значение true
3148     Записывает в *hasResultType значение true
3148     Выходит из ближайшего цикла или switch — break;
3149   Ветка OpArbitraryFloatCosINTEL
3149     Записывает в *hasResult значение true
3149     Записывает в *hasResultType значение true
3149     Выходит из ближайшего цикла или switch — break;
3150   Ветка OpArbitraryFloatSinCosINTEL
3150     Записывает в *hasResult значение true
3150     Записывает в *hasResultType значение true
3150     Выходит из ближайшего цикла или switch — break;
3151   Ветка OpArbitraryFloatSinPiINTEL
3151     Записывает в *hasResult значение true
3151     Записывает в *hasResultType значение true
3151     Выходит из ближайшего цикла или switch — break;
3152   Ветка OpArbitraryFloatCosPiINTEL
3152     Записывает в *hasResult значение true
3152     Записывает в *hasResultType значение true
3152     Выходит из ближайшего цикла или switch — break;
3153   Ветка OpArbitraryFloatASinINTEL
3153     Записывает в *hasResult значение true
3153     Записывает в *hasResultType значение true
3153     Выходит из ближайшего цикла или switch — break;
3154   Ветка OpArbitraryFloatASinPiINTEL
3154     Записывает в *hasResult значение true
3154     Записывает в *hasResultType значение true
3154     Выходит из ближайшего цикла или switch — break;
3155   Ветка OpArbitraryFloatACosINTEL
3155     Записывает в *hasResult значение true
3155     Записывает в *hasResultType значение true
3155     Выходит из ближайшего цикла или switch — break;
3156   Ветка OpArbitraryFloatACosPiINTEL
3156     Записывает в *hasResult значение true
3156     Записывает в *hasResultType значение true
3156     Выходит из ближайшего цикла или switch — break;
3157   Ветка OpArbitraryFloatATanINTEL
3157     Записывает в *hasResult значение true
3157     Записывает в *hasResultType значение true
3157     Выходит из ближайшего цикла или switch — break;
3158   Ветка OpArbitraryFloatATanPiINTEL
3158     Записывает в *hasResult значение true
3158     Записывает в *hasResultType значение true
3158     Выходит из ближайшего цикла или switch — break;
3159   Ветка OpArbitraryFloatATan2INTEL
3159     Записывает в *hasResult значение true
3159     Записывает в *hasResultType значение true
3159     Выходит из ближайшего цикла или switch — break;
3160   Ветка OpArbitraryFloatPowINTEL
3160     Записывает в *hasResult значение true
3160     Записывает в *hasResultType значение true
3160     Выходит из ближайшего цикла или switch — break;
3161   Ветка OpArbitraryFloatPowRINTEL
3161     Записывает в *hasResult значение true
3161     Записывает в *hasResultType значение true
3161     Выходит из ближайшего цикла или switch — break;
3162   Ветка OpArbitraryFloatPowNINTEL
3162     Записывает в *hasResult значение true
3162     Записывает в *hasResultType значение true
3162     Выходит из ближайшего цикла или switch — break;
3163   Ветка OpLoopControlINTEL
3163     Записывает в *hasResult значение false
3163     Записывает в *hasResultType значение false
3163     Выходит из ближайшего цикла или switch — break;
3164   Ветка OpAliasDomainDeclINTEL
3164     Записывает в *hasResult значение true
3164     Записывает в *hasResultType значение false
3164     Выходит из ближайшего цикла или switch — break;
3165   Ветка OpAliasScopeDeclINTEL
3165     Записывает в *hasResult значение true
3165     Записывает в *hasResultType значение false
3165     Выходит из ближайшего цикла или switch — break;
3166   Ветка OpAliasScopeListDeclINTEL
3166     Записывает в *hasResult значение true
3166     Записывает в *hasResultType значение false
3166     Выходит из ближайшего цикла или switch — break;
3167   Ветка OpFixedSqrtINTEL
3167     Записывает в *hasResult значение true
3167     Записывает в *hasResultType значение true
3167     Выходит из ближайшего цикла или switch — break;
3168   Ветка OpFixedRecipINTEL
3168     Записывает в *hasResult значение true
3168     Записывает в *hasResultType значение true
3168     Выходит из ближайшего цикла или switch — break;
3169   Ветка OpFixedRsqrtINTEL
3169     Записывает в *hasResult значение true
3169     Записывает в *hasResultType значение true
3169     Выходит из ближайшего цикла или switch — break;
3170   Ветка OpFixedSinINTEL
3170     Записывает в *hasResult значение true
3170     Записывает в *hasResultType значение true
3170     Выходит из ближайшего цикла или switch — break;
3171   Ветка OpFixedCosINTEL
3171     Записывает в *hasResult значение true
3171     Записывает в *hasResultType значение true
3171     Выходит из ближайшего цикла или switch — break;
3172   Ветка OpFixedSinCosINTEL
3172     Записывает в *hasResult значение true
3172     Записывает в *hasResultType значение true
3172     Выходит из ближайшего цикла или switch — break;
3173   Ветка OpFixedSinPiINTEL
3173     Записывает в *hasResult значение true
3173     Записывает в *hasResultType значение true
3173     Выходит из ближайшего цикла или switch — break;
3174   Ветка OpFixedCosPiINTEL
3174     Записывает в *hasResult значение true
3174     Записывает в *hasResultType значение true
3174     Выходит из ближайшего цикла или switch — break;
3175   Ветка OpFixedSinCosPiINTEL
3175     Записывает в *hasResult значение true
3175     Записывает в *hasResultType значение true
3175     Выходит из ближайшего цикла или switch — break;
3176   Ветка OpFixedLogINTEL
3176     Записывает в *hasResult значение true
3176     Записывает в *hasResultType значение true
3176     Выходит из ближайшего цикла или switch — break;
3177   Ветка OpFixedExpINTEL
3177     Записывает в *hasResult значение true
3177     Записывает в *hasResultType значение true
3177     Выходит из ближайшего цикла или switch — break;
3178   Ветка OpPtrCastToCrossWorkgroupINTEL
3178     Записывает в *hasResult значение true
3178     Записывает в *hasResultType значение true
3178     Выходит из ближайшего цикла или switch — break;
3179   Ветка OpCrossWorkgroupCastToPtrINTEL
3179     Записывает в *hasResult значение true
3179     Записывает в *hasResultType значение true
3179     Выходит из ближайшего цикла или switch — break;
3180   Ветка OpReadPipeBlockingINTEL
3180     Записывает в *hasResult значение true
3180     Записывает в *hasResultType значение true
3180     Выходит из ближайшего цикла или switch — break;
3181   Ветка OpWritePipeBlockingINTEL
3181     Записывает в *hasResult значение true
3181     Записывает в *hasResultType значение true
3181     Выходит из ближайшего цикла или switch — break;
3182   Ветка OpFPGARegINTEL
3182     Записывает в *hasResult значение true
3182     Записывает в *hasResultType значение true
3182     Выходит из ближайшего цикла или switch — break;
3183   Ветка OpRayQueryGetRayTMinKHR
3183     Записывает в *hasResult значение true
3183     Записывает в *hasResultType значение true
3183     Выходит из ближайшего цикла или switch — break;
3184   Ветка OpRayQueryGetRayFlagsKHR
3184     Записывает в *hasResult значение true
3184     Записывает в *hasResultType значение true
3184     Выходит из ближайшего цикла или switch — break;
3185   Ветка OpRayQueryGetIntersectionTKHR
3185     Записывает в *hasResult значение true
3185     Записывает в *hasResultType значение true
3185     Выходит из ближайшего цикла или switch — break;
3186   Ветка OpRayQueryGetIntersectionInstanceCustomIndexKHR
3186     Записывает в *hasResult значение true
3186     Записывает в *hasResultType значение true
3186     Выходит из ближайшего цикла или switch — break;
3187   Ветка OpRayQueryGetIntersectionInstanceIdKHR
3187     Записывает в *hasResult значение true
3187     Записывает в *hasResultType значение true
3187     Выходит из ближайшего цикла или switch — break;
3188   Ветка OpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR
3188     Записывает в *hasResult значение true
3188     Записывает в *hasResultType значение true
3188     Выходит из ближайшего цикла или switch — break;
3189   Ветка OpRayQueryGetIntersectionGeometryIndexKHR
3189     Записывает в *hasResult значение true
3189     Записывает в *hasResultType значение true
3189     Выходит из ближайшего цикла или switch — break;
3190   Ветка OpRayQueryGetIntersectionPrimitiveIndexKHR
3190     Записывает в *hasResult значение true
3190     Записывает в *hasResultType значение true
3190     Выходит из ближайшего цикла или switch — break;
3191   Ветка OpRayQueryGetIntersectionBarycentricsKHR
3191     Записывает в *hasResult значение true
3191     Записывает в *hasResultType значение true
3191     Выходит из ближайшего цикла или switch — break;
3192   Ветка OpRayQueryGetIntersectionFrontFaceKHR
3192     Записывает в *hasResult значение true
3192     Записывает в *hasResultType значение true
3192     Выходит из ближайшего цикла или switch — break;
3193   Ветка OpRayQueryGetIntersectionCandidateAABBOpaqueKHR
3193     Записывает в *hasResult значение true
3193     Записывает в *hasResultType значение true
3193     Выходит из ближайшего цикла или switch — break;
3194   Ветка OpRayQueryGetIntersectionObjectRayDirectionKHR
3194     Записывает в *hasResult значение true
3194     Записывает в *hasResultType значение true
3194     Выходит из ближайшего цикла или switch — break;
3195   Ветка OpRayQueryGetIntersectionObjectRayOriginKHR
3195     Записывает в *hasResult значение true
3195     Записывает в *hasResultType значение true
3195     Выходит из ближайшего цикла или switch — break;
3196   Ветка OpRayQueryGetWorldRayDirectionKHR
3196     Записывает в *hasResult значение true
3196     Записывает в *hasResultType значение true
3196     Выходит из ближайшего цикла или switch — break;
3197   Ветка OpRayQueryGetWorldRayOriginKHR
3197     Записывает в *hasResult значение true
3197     Записывает в *hasResultType значение true
3197     Выходит из ближайшего цикла или switch — break;
3198   Ветка OpRayQueryGetIntersectionObjectToWorldKHR
3198     Записывает в *hasResult значение true
3198     Записывает в *hasResultType значение true
3198     Выходит из ближайшего цикла или switch — break;
3199   Ветка OpRayQueryGetIntersectionWorldToObjectKHR
3199     Записывает в *hasResult значение true
3199     Записывает в *hasResultType значение true
3199     Выходит из ближайшего цикла или switch — break;
3200   Ветка OpAtomicFAddEXT
3200     Записывает в *hasResult значение true
3200     Записывает в *hasResultType значение true
3200     Выходит из ближайшего цикла или switch — break;
3201   Ветка OpTypeBufferSurfaceINTEL
3201     Записывает в *hasResult значение true
3201     Записывает в *hasResultType значение false
3201     Выходит из ближайшего цикла или switch — break;
3202   Ветка OpTypeStructContinuedINTEL
3202     Записывает в *hasResult значение false
3202     Записывает в *hasResultType значение false
3202     Выходит из ближайшего цикла или switch — break;
3203   Ветка OpConstantCompositeContinuedINTEL
3203     Записывает в *hasResult значение false
3203     Записывает в *hasResultType значение false
3203     Выходит из ближайшего цикла или switch — break;
3204   Ветка OpSpecConstantCompositeContinuedINTEL
3204     Записывает в *hasResult значение false
3204     Записывает в *hasResultType значение false
3204     Выходит из ближайшего цикла или switch — break;
3205   Ветка OpCompositeConstructContinuedINTEL
3205     Записывает в *hasResult значение true
3205     Записывает в *hasResultType значение true
3205     Выходит из ближайшего цикла или switch — break;
3206   Ветка OpConvertFToBF16INTEL
3206     Записывает в *hasResult значение true
3206     Записывает в *hasResultType значение true
3206     Выходит из ближайшего цикла или switch — break;
3207   Ветка OpConvertBF16ToFINTEL
3207     Записывает в *hasResult значение true
3207     Записывает в *hasResultType значение true
3207     Выходит из ближайшего цикла или switch — break;
3208   Ветка OpControlBarrierArriveINTEL
3208     Записывает в *hasResult значение false
3208     Записывает в *hasResultType значение false
3208     Выходит из ближайшего цикла или switch — break;
3209   Ветка OpControlBarrierWaitINTEL
3209     Записывает в *hasResult значение false
3209     Записывает в *hasResultType значение false
3209     Выходит из ближайшего цикла или switch — break;
3210   Ветка OpArithmeticFenceEXT
3210     Записывает в *hasResult значение true
3210     Записывает в *hasResultType значение true
3210     Выходит из ближайшего цикла или switch — break;
3211   Ветка OpTaskSequenceCreateINTEL
3211     Записывает в *hasResult значение true
3211     Записывает в *hasResultType значение true
3211     Выходит из ближайшего цикла или switch — break;
3212   Ветка OpTaskSequenceAsyncINTEL
3212     Записывает в *hasResult значение false
3212     Записывает в *hasResultType значение false
3212     Выходит из ближайшего цикла или switch — break;
3213   Ветка OpTaskSequenceGetINTEL
3213     Записывает в *hasResult значение true
3213     Записывает в *hasResultType значение true
3213     Выходит из ближайшего цикла или switch — break;
3214   Ветка OpTaskSequenceReleaseINTEL
3214     Записывает в *hasResult значение false
3214     Записывает в *hasResultType значение false
3214     Выходит из ближайшего цикла или switch — break;
3215   Ветка OpTypeTaskSequenceINTEL
3215     Записывает в *hasResult значение true
3215     Записывает в *hasResultType значение false
3215     Выходит из ближайшего цикла или switch — break;
3216   Ветка OpSubgroupBlockPrefetchINTEL
3216     Записывает в *hasResult значение false
3216     Записывает в *hasResultType значение false
3216     Выходит из ближайшего цикла или switch — break;
3217   Ветка OpSubgroup2DBlockLoadINTEL
3217     Записывает в *hasResult значение false
3217     Записывает в *hasResultType значение false
3217     Выходит из ближайшего цикла или switch — break;
3218   Ветка OpSubgroup2DBlockLoadTransformINTEL
3218     Записывает в *hasResult значение false
3218     Записывает в *hasResultType значение false
3218     Выходит из ближайшего цикла или switch — break;
3219   Ветка OpSubgroup2DBlockLoadTransposeINTEL
3219     Записывает в *hasResult значение false
3219     Записывает в *hasResultType значение false
3219     Выходит из ближайшего цикла или switch — break;
3220   Ветка OpSubgroup2DBlockPrefetchINTEL
3220     Записывает в *hasResult значение false
3220     Записывает в *hasResultType значение false
3220     Выходит из ближайшего цикла или switch — break;
3221   Ветка OpSubgroup2DBlockStoreINTEL
3221     Записывает в *hasResult значение false
3221     Записывает в *hasResultType значение false
3221     Выходит из ближайшего цикла или switch — break;
3222   Ветка OpSubgroupMatrixMultiplyAccumulateINTEL
3222     Записывает в *hasResult значение true
3222     Записывает в *hasResultType значение true
3222     Выходит из ближайшего цикла или switch — break;
3223   Ветка OpBitwiseFunctionINTEL
3223     Записывает в *hasResult значение true
3223     Записывает в *hasResultType значение true
3223     Выходит из ближайшего цикла или switch — break;
3224   Ветка OpGroupIMulKHR
3224     Записывает в *hasResult значение true
3224     Записывает в *hasResultType значение true
3224     Выходит из ближайшего цикла или switch — break;
3225   Ветка OpGroupFMulKHR
3225     Записывает в *hasResult значение true
3225     Записывает в *hasResultType значение true
3225     Выходит из ближайшего цикла или switch — break;
3226   Ветка OpGroupBitwiseAndKHR
3226     Записывает в *hasResult значение true
3226     Записывает в *hasResultType значение true
3226     Выходит из ближайшего цикла или switch — break;
3227   Ветка OpGroupBitwiseOrKHR
3227     Записывает в *hasResult значение true
3227     Записывает в *hasResultType значение true
3227     Выходит из ближайшего цикла или switch — break;
3228   Ветка OpGroupBitwiseXorKHR
3228     Записывает в *hasResult значение true
3228     Записывает в *hasResultType значение true
3228     Выходит из ближайшего цикла или switch — break;
3229   Ветка OpGroupLogicalAndKHR
3229     Записывает в *hasResult значение true
3229     Записывает в *hasResultType значение true
3229     Выходит из ближайшего цикла или switch — break;
3230   Ветка OpGroupLogicalOrKHR
3230     Записывает в *hasResult значение true
3230     Записывает в *hasResultType значение true
3230     Выходит из ближайшего цикла или switch — break;
3231   Ветка OpGroupLogicalXorKHR
3231     Записывает в *hasResult значение true
3231     Записывает в *hasResultType значение true
3231     Выходит из ближайшего цикла или switch — break;
3232   Ветка OpRoundFToTF32INTEL
3232     Записывает в *hasResult значение true
3232     Записывает в *hasResultType значение true
3232     Выходит из ближайшего цикла или switch — break;
3233   Ветка OpMaskedGatherINTEL
3233     Записывает в *hasResult значение true
3233     Записывает в *hasResultType значение true
3233     Выходит из ближайшего цикла или switch — break;
3234   Ветка OpMaskedScatterINTEL
3234     Записывает в *hasResult значение false
3234     Записывает в *hasResultType значение false
3234     Выходит из ближайшего цикла или switch — break;
3235   Ветка OpConvertHandleToImageINTEL
3235     Записывает в *hasResult значение true
3235     Записывает в *hasResultType значение true
3235     Выходит из ближайшего цикла или switch — break;
3236   Ветка OpConvertHandleToSamplerINTEL
3236     Записывает в *hasResult значение true
3236     Записывает в *hasResultType значение true
3236     Выходит из ближайшего цикла или switch — break;
3237   Ветка OpConvertHandleToSampledImageINTEL
3237     Записывает в *hasResult значение true
3237     Записывает в *hasResultType значение true
3237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1936979"></a>

## spv::SourceLanguageToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3240 · function

```
const char * spv::SourceLanguageToString(SourceLanguage value)
```

AST · строки 3240–3258

```
3241 Выбор ветви — switch (value)
3242   Ветка SourceLanguageUnknown
3242     Возвращает "Unknown"
3243   Ветка SourceLanguageESSL
3243     Возвращает "ESSL"
3244   Ветка SourceLanguageGLSL
3244     Возвращает "GLSL"
3245   Ветка SourceLanguageOpenCL_C
3245     Возвращает "OpenCL_C"
3246   Ветка SourceLanguageOpenCL_CPP
3246     Возвращает "OpenCL_CPP"
3247   Ветка SourceLanguageHLSL
3247     Возвращает "HLSL"
3248   Ветка SourceLanguageCPP_for_OpenCL
3248     Возвращает "CPP_for_OpenCL"
3249   Ветка SourceLanguageSYCL
3249     Возвращает "SYCL"
3250   Ветка SourceLanguageHERO_C
3250     Возвращает "HERO_C"
3251   Ветка SourceLanguageNZSL
3251     Возвращает "NZSL"
3252   Ветка SourceLanguageWGSL
3252     Возвращает "WGSL"
3253   Ветка SourceLanguageSlang
3253     Возвращает "Slang"
3254   Ветка SourceLanguageZig
3254     Возвращает "Zig"
3255   Ветка SourceLanguageRust
3255     Возвращает "Rust"
3256   Ветка default
3256     Возвращает "Unknown"
```

<a id="sym-1936980"></a>

## spv::ExecutionModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3260 · function

```
const char * spv::ExecutionModelToString(ExecutionModel value)
```

AST · строки 3260–3281

```
3261 Выбор ветви — switch (value)
3262   Ветка ExecutionModelVertex
3262     Возвращает "Vertex"
3263   Ветка ExecutionModelTessellationControl
3263     Возвращает "TessellationControl"
3264   Ветка ExecutionModelTessellationEvaluation
3264     Возвращает "TessellationEvaluation"
3265   Ветка ExecutionModelGeometry
3265     Возвращает "Geometry"
3266   Ветка ExecutionModelFragment
3266     Возвращает "Fragment"
3267   Ветка ExecutionModelGLCompute
3267     Возвращает "GLCompute"
3268   Ветка ExecutionModelKernel
3268     Возвращает "Kernel"
3269   Ветка ExecutionModelTaskNV
3269     Возвращает "TaskNV"
3270   Ветка ExecutionModelMeshNV
3270     Возвращает "MeshNV"
3271   Ветка ExecutionModelRayGenerationKHR
3271     Возвращает "RayGenerationKHR"
3272   Ветка ExecutionModelIntersectionKHR
3272     Возвращает "IntersectionKHR"
3273   Ветка ExecutionModelAnyHitKHR
3273     Возвращает "AnyHitKHR"
3274   Ветка ExecutionModelClosestHitKHR
3274     Возвращает "ClosestHitKHR"
3275   Ветка ExecutionModelMissKHR
3275     Возвращает "MissKHR"
3276   Ветка ExecutionModelCallableKHR
3276     Возвращает "CallableKHR"
3277   Ветка ExecutionModelTaskEXT
3277     Возвращает "TaskEXT"
3278   Ветка ExecutionModelMeshEXT
3278     Возвращает "MeshEXT"
3279   Ветка default
3279     Возвращает "Unknown"
```

<a id="sym-1936981"></a>

## spv::AddressingModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3283 · function

```
const char * spv::AddressingModelToString(AddressingModel value)
```

AST · строки 3283–3291

```
3284 Выбор ветви — switch (value)
3285   Ветка AddressingModelLogical
3285     Возвращает "Logical"
3286   Ветка AddressingModelPhysical32
3286     Возвращает "Physical32"
3287   Ветка AddressingModelPhysical64
3287     Возвращает "Physical64"
3288   Ветка AddressingModelPhysicalStorageBuffer64
3288     Возвращает "PhysicalStorageBuffer64"
3289   Ветка default
3289     Возвращает "Unknown"
```

<a id="sym-1936982"></a>

## spv::MemoryModelToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3293 · function

```
const char * spv::MemoryModelToString(MemoryModel value)
```

AST · строки 3293–3301

```
3294 Выбор ветви — switch (value)
3295   Ветка MemoryModelSimple
3295     Возвращает "Simple"
3296   Ветка MemoryModelGLSL450
3296     Возвращает "GLSL450"
3297   Ветка MemoryModelOpenCL
3297     Возвращает "OpenCL"
3298   Ветка MemoryModelVulkan
3298     Возвращает "Vulkan"
3299   Ветка default
3299     Возвращает "Unknown"
```

<a id="sym-1936983"></a>

## spv::ExecutionModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3303 · function

```
const char * spv::ExecutionModeToString(ExecutionMode value)
```

AST · строки 3303–3403

```
3304 Выбор ветви — switch (value)
3305   Ветка ExecutionModeInvocations
3305     Возвращает "Invocations"
3306   Ветка ExecutionModeSpacingEqual
3306     Возвращает "SpacingEqual"
3307   Ветка ExecutionModeSpacingFractionalEven
3307     Возвращает "SpacingFractionalEven"
3308   Ветка ExecutionModeSpacingFractionalOdd
3308     Возвращает "SpacingFractionalOdd"
3309   Ветка ExecutionModeVertexOrderCw
3309     Возвращает "VertexOrderCw"
3310   Ветка ExecutionModeVertexOrderCcw
3310     Возвращает "VertexOrderCcw"
3311   Ветка ExecutionModePixelCenterInteger
3311     Возвращает "PixelCenterInteger"
3312   Ветка ExecutionModeOriginUpperLeft
3312     Возвращает "OriginUpperLeft"
3313   Ветка ExecutionModeOriginLowerLeft
3313     Возвращает "OriginLowerLeft"
3314   Ветка ExecutionModeEarlyFragmentTests
3314     Возвращает "EarlyFragmentTests"
3315   Ветка ExecutionModePointMode
3315     Возвращает "PointMode"
3316   Ветка ExecutionModeXfb
3316     Возвращает "Xfb"
3317   Ветка ExecutionModeDepthReplacing
3317     Возвращает "DepthReplacing"
3318   Ветка ExecutionModeDepthGreater
3318     Возвращает "DepthGreater"
3319   Ветка ExecutionModeDepthLess
3319     Возвращает "DepthLess"
3320   Ветка ExecutionModeDepthUnchanged
3320     Возвращает "DepthUnchanged"
3321   Ветка ExecutionModeLocalSize
3321     Возвращает "LocalSize"
3322   Ветка ExecutionModeLocalSizeHint
3322     Возвращает "LocalSizeHint"
3323   Ветка ExecutionModeInputPoints
3323     Возвращает "InputPoints"
3324   Ветка ExecutionModeInputLines
3324     Возвращает "InputLines"
3325   Ветка ExecutionModeInputLinesAdjacency
3325     Возвращает "InputLinesAdjacency"
3326   Ветка ExecutionModeTriangles
3326     Возвращает "Triangles"
3327   Ветка ExecutionModeInputTrianglesAdjacency
3327     Возвращает "InputTrianglesAdjacency"
3328   Ветка ExecutionModeQuads
3328     Возвращает "Quads"
3329   Ветка ExecutionModeIsolines
3329     Возвращает "Isolines"
3330   Ветка ExecutionModeOutputVertices
3330     Возвращает "OutputVertices"
3331   Ветка ExecutionModeOutputPoints
3331     Возвращает "OutputPoints"
3332   Ветка ExecutionModeOutputLineStrip
3332     Возвращает "OutputLineStrip"
3333   Ветка ExecutionModeOutputTriangleStrip
3333     Возвращает "OutputTriangleStrip"
3334   Ветка ExecutionModeVecTypeHint
3334     Возвращает "VecTypeHint"
3335   Ветка ExecutionModeContractionOff
3335     Возвращает "ContractionOff"
3336   Ветка ExecutionModeInitializer
3336     Возвращает "Initializer"
3337   Ветка ExecutionModeFinalizer
3337     Возвращает "Finalizer"
3338   Ветка ExecutionModeSubgroupSize
3338     Возвращает "SubgroupSize"
3339   Ветка ExecutionModeSubgroupsPerWorkgroup
3339     Возвращает "SubgroupsPerWorkgroup"
3340   Ветка ExecutionModeSubgroupsPerWorkgroupId
3340     Возвращает "SubgroupsPerWorkgroupId"
3341   Ветка ExecutionModeLocalSizeId
3341     Возвращает "LocalSizeId"
3342   Ветка ExecutionModeLocalSizeHintId
3342     Возвращает "LocalSizeHintId"
3343   Ветка ExecutionModeNonCoherentColorAttachmentReadEXT
3343     Возвращает "NonCoherentColorAttachmentReadEXT"
3344   Ветка ExecutionModeNonCoherentDepthAttachmentReadEXT
3344     Возвращает "NonCoherentDepthAttachmentReadEXT"
3345   Ветка ExecutionModeNonCoherentStencilAttachmentReadEXT
3345     Возвращает "NonCoherentStencilAttachmentReadEXT"
3346   Ветка ExecutionModeSubgroupUniformControlFlowKHR
3346     Возвращает "SubgroupUniformControlFlowKHR"
3347   Ветка ExecutionModePostDepthCoverage
3347     Возвращает "PostDepthCoverage"
3348   Ветка ExecutionModeDenormPreserve
3348     Возвращает "DenormPreserve"
3349   Ветка ExecutionModeDenormFlushToZero
3349     Возвращает "DenormFlushToZero"
3350   Ветка ExecutionModeSignedZeroInfNanPreserve
3350     Возвращает "SignedZeroInfNanPreserve"
3351   Ветка ExecutionModeRoundingModeRTE
3351     Возвращает "RoundingModeRTE"
3352   Ветка ExecutionModeRoundingModeRTZ
3352     Возвращает "RoundingModeRTZ"
3353   Ветка ExecutionModeNonCoherentTileAttachmentReadQCOM
3353     Возвращает "NonCoherentTileAttachmentReadQCOM"
3354   Ветка ExecutionModeTileShadingRateQCOM
3354     Возвращает "TileShadingRateQCOM"
3355   Ветка ExecutionModeEarlyAndLateFragmentTestsAMD
3355     Возвращает "EarlyAndLateFragmentTestsAMD"
3356   Ветка ExecutionModeStencilRefReplacingEXT
3356     Возвращает "StencilRefReplacingEXT"
3357   Ветка ExecutionModeCoalescingAMDX
3357     Возвращает "CoalescingAMDX"
3358   Ветка ExecutionModeIsApiEntryAMDX
3358     Возвращает "IsApiEntryAMDX"
3359   Ветка ExecutionModeMaxNodeRecursionAMDX
3359     Возвращает "MaxNodeRecursionAMDX"
3360   Ветка ExecutionModeStaticNumWorkgroupsAMDX
3360     Возвращает "StaticNumWorkgroupsAMDX"
3361   Ветка ExecutionModeShaderIndexAMDX
3361     Возвращает "ShaderIndexAMDX"
3362   Ветка ExecutionModeMaxNumWorkgroupsAMDX
3362     Возвращает "MaxNumWorkgroupsAMDX"
3363   Ветка ExecutionModeStencilRefUnchangedFrontAMD
3363     Возвращает "StencilRefUnchangedFrontAMD"
3364   Ветка ExecutionModeStencilRefGreaterFrontAMD
3364     Возвращает "StencilRefGreaterFrontAMD"
3365   Ветка ExecutionModeStencilRefLessFrontAMD
3365     Возвращает "StencilRefLessFrontAMD"
3366   Ветка ExecutionModeStencilRefUnchangedBackAMD
3366     Возвращает "StencilRefUnchangedBackAMD"
3367   Ветка ExecutionModeStencilRefGreaterBackAMD
3367     Возвращает "StencilRefGreaterBackAMD"
3368   Ветка ExecutionModeStencilRefLessBackAMD
3368     Возвращает "StencilRefLessBackAMD"
3369   Ветка ExecutionModeQuadDerivativesKHR
3369     Возвращает "QuadDerivativesKHR"
3370   Ветка ExecutionModeRequireFullQuadsKHR
3370     Возвращает "RequireFullQuadsKHR"
3371   Ветка ExecutionModeSharesInputWithAMDX
3371     Возвращает "SharesInputWithAMDX"
3372   Ветка ExecutionModeOutputLinesEXT
3372     Возвращает "OutputLinesEXT"
3373   Ветка ExecutionModeOutputPrimitivesEXT
3373     Возвращает "OutputPrimitivesEXT"
3374   Ветка ExecutionModeDerivativeGroupQuadsKHR
3374     Возвращает "DerivativeGroupQuadsKHR"
3375   Ветка ExecutionModeDerivativeGroupLinearKHR
3375     Возвращает "DerivativeGroupLinearKHR"
3376   Ветка ExecutionModeOutputTrianglesEXT
3376     Возвращает "OutputTrianglesEXT"
3377   Ветка ExecutionModePixelInterlockOrderedEXT
3377     Возвращает "PixelInterlockOrderedEXT"
3378   Ветка ExecutionModePixelInterlockUnorderedEXT
3378     Возвращает "PixelInterlockUnorderedEXT"
3379   Ветка ExecutionModeSampleInterlockOrderedEXT
3379     Возвращает "SampleInterlockOrderedEXT"
3380   Ветка ExecutionModeSampleInterlockUnorderedEXT
3380     Возвращает "SampleInterlockUnorderedEXT"
3381   Ветка ExecutionModeShadingRateInterlockOrderedEXT
3381     Возвращает "ShadingRateInterlockOrderedEXT"
3382   Ветка ExecutionModeShadingRateInterlockUnorderedEXT
3382     Возвращает "ShadingRateInterlockUnorderedEXT"
3383   Ветка ExecutionModeSharedLocalMemorySizeINTEL
3383     Возвращает "SharedLocalMemorySizeINTEL"
3384   Ветка ExecutionModeRoundingModeRTPINTEL
3384     Возвращает "RoundingModeRTPINTEL"
3385   Ветка ExecutionModeRoundingModeRTNINTEL
3385     Возвращает "RoundingModeRTNINTEL"
3386   Ветка ExecutionModeFloatingPointModeALTINTEL
3386     Возвращает "FloatingPointModeALTINTEL"
3387   Ветка ExecutionModeFloatingPointModeIEEEINTEL
3387     Возвращает "FloatingPointModeIEEEINTEL"
3388   Ветка ExecutionModeMaxWorkgroupSizeINTEL
3388     Возвращает "MaxWorkgroupSizeINTEL"
3389   Ветка ExecutionModeMaxWorkDimINTEL
3389     Возвращает "MaxWorkDimINTEL"
3390   Ветка ExecutionModeNoGlobalOffsetINTEL
3390     Возвращает "NoGlobalOffsetINTEL"
3391   Ветка ExecutionModeNumSIMDWorkitemsINTEL
3391     Возвращает "NumSIMDWorkitemsINTEL"
3392   Ветка ExecutionModeSchedulerTargetFmaxMhzINTEL
3392     Возвращает "SchedulerTargetFmaxMhzINTEL"
3393   Ветка ExecutionModeMaximallyReconvergesKHR
3393     Возвращает "MaximallyReconvergesKHR"
3394   Ветка ExecutionModeFPFastMathDefault
3394     Возвращает "FPFastMathDefault"
3395   Ветка ExecutionModeStreamingInterfaceINTEL
3395     Возвращает "StreamingInterfaceINTEL"
3396   Ветка ExecutionModeRegisterMapInterfaceINTEL
3396     Возвращает "RegisterMapInterfaceINTEL"
3397   Ветка ExecutionModeNamedBarrierCountINTEL
3397     Возвращает "NamedBarrierCountINTEL"
3398   Ветка ExecutionModeMaximumRegistersINTEL
3398     Возвращает "MaximumRegistersINTEL"
3399   Ветка ExecutionModeMaximumRegistersIdINTEL
3399     Возвращает "MaximumRegistersIdINTEL"
3400   Ветка ExecutionModeNamedMaximumRegistersINTEL
3400     Возвращает "NamedMaximumRegistersINTEL"
3401   Ветка default
3401     Возвращает "Unknown"
```

<a id="sym-1936984"></a>

## spv::StorageClassToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3405 · function

```
const char * spv::StorageClassToString(StorageClass value)
```

AST · строки 3405–3437

```
3406 Выбор ветви — switch (value)
3407   Ветка StorageClassUniformConstant
3407     Возвращает "UniformConstant"
3408   Ветка StorageClassInput
3408     Возвращает "Input"
3409   Ветка StorageClassUniform
3409     Возвращает "Uniform"
3410   Ветка StorageClassOutput
3410     Возвращает "Output"
3411   Ветка StorageClassWorkgroup
3411     Возвращает "Workgroup"
3412   Ветка StorageClassCrossWorkgroup
3412     Возвращает "CrossWorkgroup"
3413   Ветка StorageClassPrivate
3413     Возвращает "Private"
3414   Ветка StorageClassFunction
3414     Возвращает "Function"
3415   Ветка StorageClassGeneric
3415     Возвращает "Generic"
3416   Ветка StorageClassPushConstant
3416     Возвращает "PushConstant"
3417   Ветка StorageClassAtomicCounter
3417     Возвращает "AtomicCounter"
3418   Ветка StorageClassImage
3418     Возвращает "Image"
3419   Ветка StorageClassStorageBuffer
3419     Возвращает "StorageBuffer"
3420   Ветка StorageClassTileImageEXT
3420     Возвращает "TileImageEXT"
3421   Ветка StorageClassTileAttachmentQCOM
3421     Возвращает "TileAttachmentQCOM"
3422   Ветка StorageClassNodePayloadAMDX
3422     Возвращает "NodePayloadAMDX"
3423   Ветка StorageClassCallableDataKHR
3423     Возвращает "CallableDataKHR"
3424   Ветка StorageClassIncomingCallableDataKHR
3424     Возвращает "IncomingCallableDataKHR"
3425   Ветка StorageClassRayPayloadKHR
3425     Возвращает "RayPayloadKHR"
3426   Ветка StorageClassHitAttributeKHR
3426     Возвращает "HitAttributeKHR"
3427   Ветка StorageClassIncomingRayPayloadKHR
3427     Возвращает "IncomingRayPayloadKHR"
3428   Ветка StorageClassShaderRecordBufferKHR
3428     Возвращает "ShaderRecordBufferKHR"
3429   Ветка StorageClassPhysicalStorageBuffer
3429     Возвращает "PhysicalStorageBuffer"
3430   Ветка StorageClassHitObjectAttributeNV
3430     Возвращает "HitObjectAttributeNV"
3431   Ветка StorageClassTaskPayloadWorkgroupEXT
3431     Возвращает "TaskPayloadWorkgroupEXT"
3432   Ветка StorageClassCodeSectionINTEL
3432     Возвращает "CodeSectionINTEL"
3433   Ветка StorageClassDeviceOnlyINTEL
3433     Возвращает "DeviceOnlyINTEL"
3434   Ветка StorageClassHostOnlyINTEL
3434     Возвращает "HostOnlyINTEL"
3435   Ветка default
3435     Возвращает "Unknown"
```

<a id="sym-1936985"></a>

## spv::DimToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3439 · function

```
const char * spv::DimToString(Dim value)
```

AST · строки 3439–3451

```
3440 Выбор ветви — switch (value)
3441   Ветка Dim1D
3441     Возвращает "1D"
3442   Ветка Dim2D
3442     Возвращает "2D"
3443   Ветка Dim3D
3443     Возвращает "3D"
3444   Ветка DimCube
3444     Возвращает "Cube"
3445   Ветка DimRect
3445     Возвращает "Rect"
3446   Ветка DimBuffer
3446     Возвращает "Buffer"
3447   Ветка DimSubpassData
3447     Возвращает "SubpassData"
3448   Ветка DimTileImageDataEXT
3448     Возвращает "TileImageDataEXT"
3449   Ветка default
3449     Возвращает "Unknown"
```

<a id="sym-1936986"></a>

## spv::SamplerAddressingModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3453 · function

```
const char * spv::SamplerAddressingModeToString(SamplerAddressingMode value)
```

AST · строки 3453–3462

```
3454 Выбор ветви — switch (value)
3455   Ветка SamplerAddressingModeNone
3455     Возвращает "None"
3456   Ветка SamplerAddressingModeClampToEdge
3456     Возвращает "ClampToEdge"
3457   Ветка SamplerAddressingModeClamp
3457     Возвращает "Clamp"
3458   Ветка SamplerAddressingModeRepeat
3458     Возвращает "Repeat"
3459   Ветка SamplerAddressingModeRepeatMirrored
3459     Возвращает "RepeatMirrored"
3460   Ветка default
3460     Возвращает "Unknown"
```

<a id="sym-1936987"></a>

## spv::SamplerFilterModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3464 · function

```
const char * spv::SamplerFilterModeToString(SamplerFilterMode value)
```

AST · строки 3464–3470

```
3465 Выбор ветви — switch (value)
3466   Ветка SamplerFilterModeNearest
3466     Возвращает "Nearest"
3467   Ветка SamplerFilterModeLinear
3467     Возвращает "Linear"
3468   Ветка default
3468     Возвращает "Unknown"
```

<a id="sym-1936988"></a>

## spv::ImageFormatToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3472 · function

```
const char * spv::ImageFormatToString(ImageFormat value)
```

AST · строки 3472–3518

```
3473 Выбор ветви — switch (value)
3474   Ветка ImageFormatUnknown
3474     Возвращает "Unknown"
3475   Ветка ImageFormatRgba32f
3475     Возвращает "Rgba32f"
3476   Ветка ImageFormatRgba16f
3476     Возвращает "Rgba16f"
3477   Ветка ImageFormatR32f
3477     Возвращает "R32f"
3478   Ветка ImageFormatRgba8
3478     Возвращает "Rgba8"
3479   Ветка ImageFormatRgba8Snorm
3479     Возвращает "Rgba8Snorm"
3480   Ветка ImageFormatRg32f
3480     Возвращает "Rg32f"
3481   Ветка ImageFormatRg16f
3481     Возвращает "Rg16f"
3482   Ветка ImageFormatR11fG11fB10f
3482     Возвращает "R11fG11fB10f"
3483   Ветка ImageFormatR16f
3483     Возвращает "R16f"
3484   Ветка ImageFormatRgba16
3484     Возвращает "Rgba16"
3485   Ветка ImageFormatRgb10A2
3485     Возвращает "Rgb10A2"
3486   Ветка ImageFormatRg16
3486     Возвращает "Rg16"
3487   Ветка ImageFormatRg8
3487     Возвращает "Rg8"
3488   Ветка ImageFormatR16
3488     Возвращает "R16"
3489   Ветка ImageFormatR8
3489     Возвращает "R8"
3490   Ветка ImageFormatRgba16Snorm
3490     Возвращает "Rgba16Snorm"
3491   Ветка ImageFormatRg16Snorm
3491     Возвращает "Rg16Snorm"
3492   Ветка ImageFormatRg8Snorm
3492     Возвращает "Rg8Snorm"
3493   Ветка ImageFormatR16Snorm
3493     Возвращает "R16Snorm"
3494   Ветка ImageFormatR8Snorm
3494     Возвращает "R8Snorm"
3495   Ветка ImageFormatRgba32i
3495     Возвращает "Rgba32i"
3496   Ветка ImageFormatRgba16i
3496     Возвращает "Rgba16i"
3497   Ветка ImageFormatRgba8i
3497     Возвращает "Rgba8i"
3498   Ветка ImageFormatR32i
3498     Возвращает "R32i"
3499   Ветка ImageFormatRg32i
3499     Возвращает "Rg32i"
3500   Ветка ImageFormatRg16i
3500     Возвращает "Rg16i"
3501   Ветка ImageFormatRg8i
3501     Возвращает "Rg8i"
3502   Ветка ImageFormatR16i
3502     Возвращает "R16i"
3503   Ветка ImageFormatR8i
3503     Возвращает "R8i"
3504   Ветка ImageFormatRgba32ui
3504     Возвращает "Rgba32ui"
3505   Ветка ImageFormatRgba16ui
3505     Возвращает "Rgba16ui"
3506   Ветка ImageFormatRgba8ui
3506     Возвращает "Rgba8ui"
3507   Ветка ImageFormatR32ui
3507     Возвращает "R32ui"
3508   Ветка ImageFormatRgb10a2ui
3508     Возвращает "Rgb10a2ui"
3509   Ветка ImageFormatRg32ui
3509     Возвращает "Rg32ui"
3510   Ветка ImageFormatRg16ui
3510     Возвращает "Rg16ui"
3511   Ветка ImageFormatRg8ui
3511     Возвращает "Rg8ui"
3512   Ветка ImageFormatR16ui
3512     Возвращает "R16ui"
3513   Ветка ImageFormatR8ui
3513     Возвращает "R8ui"
3514   Ветка ImageFormatR64ui
3514     Возвращает "R64ui"
3515   Ветка ImageFormatR64i
3515     Возвращает "R64i"
3516   Ветка default
3516     Возвращает "Unknown"
```

<a id="sym-1936989"></a>

## spv::ImageChannelOrderToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3520 · function

```
const char * spv::ImageChannelOrderToString(ImageChannelOrder value)
```

AST · строки 3520–3544

```
3521 Выбор ветви — switch (value)
3522   Ветка ImageChannelOrderR
3522     Возвращает "R"
3523   Ветка ImageChannelOrderA
3523     Возвращает "A"
3524   Ветка ImageChannelOrderRG
3524     Возвращает "RG"
3525   Ветка ImageChannelOrderRA
3525     Возвращает "RA"
3526   Ветка ImageChannelOrderRGB
3526     Возвращает "RGB"
3527   Ветка ImageChannelOrderRGBA
3527     Возвращает "RGBA"
3528   Ветка ImageChannelOrderBGRA
3528     Возвращает "BGRA"
3529   Ветка ImageChannelOrderARGB
3529     Возвращает "ARGB"
3530   Ветка ImageChannelOrderIntensity
3530     Возвращает "Intensity"
3531   Ветка ImageChannelOrderLuminance
3531     Возвращает "Luminance"
3532   Ветка ImageChannelOrderRx
3532     Возвращает "Rx"
3533   Ветка ImageChannelOrderRGx
3533     Возвращает "RGx"
3534   Ветка ImageChannelOrderRGBx
3534     Возвращает "RGBx"
3535   Ветка ImageChannelOrderDepth
3535     Возвращает "Depth"
3536   Ветка ImageChannelOrderDepthStencil
3536     Возвращает "DepthStencil"
3537   Ветка ImageChannelOrdersRGB
3537     Возвращает "sRGB"
3538   Ветка ImageChannelOrdersRGBx
3538     Возвращает "sRGBx"
3539   Ветка ImageChannelOrdersRGBA
3539     Возвращает "sRGBA"
3540   Ветка ImageChannelOrdersBGRA
3540     Возвращает "sBGRA"
3541   Ветка ImageChannelOrderABGR
3541     Возвращает "ABGR"
3542   Ветка default
3542     Возвращает "Unknown"
```

<a id="sym-1936990"></a>

## spv::ImageChannelDataTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3546 · function

```
const char * spv::ImageChannelDataTypeToString(ImageChannelDataType value)
```

AST · строки 3546–3576

```
3547 Выбор ветви — switch (value)
3548   Ветка ImageChannelDataTypeSnormInt8
3548     Возвращает "SnormInt8"
3549   Ветка ImageChannelDataTypeSnormInt16
3549     Возвращает "SnormInt16"
3550   Ветка ImageChannelDataTypeUnormInt8
3550     Возвращает "UnormInt8"
3551   Ветка ImageChannelDataTypeUnormInt16
3551     Возвращает "UnormInt16"
3552   Ветка ImageChannelDataTypeUnormShort565
3552     Возвращает "UnormShort565"
3553   Ветка ImageChannelDataTypeUnormShort555
3553     Возвращает "UnormShort555"
3554   Ветка ImageChannelDataTypeUnormInt101010
3554     Возвращает "UnormInt101010"
3555   Ветка ImageChannelDataTypeSignedInt8
3555     Возвращает "SignedInt8"
3556   Ветка ImageChannelDataTypeSignedInt16
3556     Возвращает "SignedInt16"
3557   Ветка ImageChannelDataTypeSignedInt32
3557     Возвращает "SignedInt32"
3558   Ветка ImageChannelDataTypeUnsignedInt8
3558     Возвращает "UnsignedInt8"
3559   Ветка ImageChannelDataTypeUnsignedInt16
3559     Возвращает "UnsignedInt16"
3560   Ветка ImageChannelDataTypeUnsignedInt32
3560     Возвращает "UnsignedInt32"
3561   Ветка ImageChannelDataTypeHalfFloat
3561     Возвращает "HalfFloat"
3562   Ветка ImageChannelDataTypeFloat
3562     Возвращает "Float"
3563   Ветка ImageChannelDataTypeUnormInt24
3563     Возвращает "UnormInt24"
3564   Ветка ImageChannelDataTypeUnormInt101010_2
3564     Возвращает "UnormInt101010_2"
3565   Ветка ImageChannelDataTypeUnormInt10X6EXT
3565     Возвращает "UnormInt10X6EXT"
3566   Ветка ImageChannelDataTypeUnsignedIntRaw10EXT
3566     Возвращает "UnsignedIntRaw10EXT"
3567   Ветка ImageChannelDataTypeUnsignedIntRaw12EXT
3567     Возвращает "UnsignedIntRaw12EXT"
3568   Ветка ImageChannelDataTypeUnormInt2_101010EXT
3568     Возвращает "UnormInt2_101010EXT"
3569   Ветка ImageChannelDataTypeUnsignedInt10X6EXT
3569     Возвращает "UnsignedInt10X6EXT"
3570   Ветка ImageChannelDataTypeUnsignedInt12X4EXT
3570     Возвращает "UnsignedInt12X4EXT"
3571   Ветка ImageChannelDataTypeUnsignedInt14X2EXT
3571     Возвращает "UnsignedInt14X2EXT"
3572   Ветка ImageChannelDataTypeUnormInt12X4EXT
3572     Возвращает "UnormInt12X4EXT"
3573   Ветка ImageChannelDataTypeUnormInt14X2EXT
3573     Возвращает "UnormInt14X2EXT"
3574   Ветка default
3574     Возвращает "Unknown"
```

<a id="sym-1936991"></a>

## spv::FPRoundingModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3578 · function

```
const char * spv::FPRoundingModeToString(FPRoundingMode value)
```

AST · строки 3578–3586

```
3579 Выбор ветви — switch (value)
3580   Ветка FPRoundingModeRTE
3580     Возвращает "RTE"
3581   Ветка FPRoundingModeRTZ
3581     Возвращает "RTZ"
3582   Ветка FPRoundingModeRTP
3582     Возвращает "RTP"
3583   Ветка FPRoundingModeRTN
3583     Возвращает "RTN"
3584   Ветка default
3584     Возвращает "Unknown"
```

<a id="sym-1936992"></a>

## spv::LinkageTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3588 · function

```
const char * spv::LinkageTypeToString(LinkageType value)
```

AST · строки 3588–3595

```
3589 Выбор ветви — switch (value)
3590   Ветка LinkageTypeExport
3590     Возвращает "Export"
3591   Ветка LinkageTypeImport
3591     Возвращает "Import"
3592   Ветка LinkageTypeLinkOnceODR
3592     Возвращает "LinkOnceODR"
3593   Ветка default
3593     Возвращает "Unknown"
```

<a id="sym-1936993"></a>

## spv::AccessQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3597 · function

```
const char * spv::AccessQualifierToString(AccessQualifier value)
```

AST · строки 3597–3604

```
3598 Выбор ветви — switch (value)
3599   Ветка AccessQualifierReadOnly
3599     Возвращает "ReadOnly"
3600   Ветка AccessQualifierWriteOnly
3600     Возвращает "WriteOnly"
3601   Ветка AccessQualifierReadWrite
3601     Возвращает "ReadWrite"
3602   Ветка default
3602     Возвращает "Unknown"
```

<a id="sym-1936994"></a>

## spv::FunctionParameterAttributeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3606 · function

```
const char * spv::FunctionParameterAttributeToString(FunctionParameterAttribute value)
```

AST · строки 3606–3619

```
3607 Выбор ветви — switch (value)
3608   Ветка FunctionParameterAttributeZext
3608     Возвращает "Zext"
3609   Ветка FunctionParameterAttributeSext
3609     Возвращает "Sext"
3610   Ветка FunctionParameterAttributeByVal
3610     Возвращает "ByVal"
3611   Ветка FunctionParameterAttributeSret
3611     Возвращает "Sret"
3612   Ветка FunctionParameterAttributeNoAlias
3612     Возвращает "NoAlias"
3613   Ветка FunctionParameterAttributeNoCapture
3613     Возвращает "NoCapture"
3614   Ветка FunctionParameterAttributeNoWrite
3614     Возвращает "NoWrite"
3615   Ветка FunctionParameterAttributeNoReadWrite
3615     Возвращает "NoReadWrite"
3616   Ветка FunctionParameterAttributeRuntimeAlignedINTEL
3616     Возвращает "RuntimeAlignedINTEL"
3617   Ветка default
3617     Возвращает "Unknown"
```

<a id="sym-1936995"></a>

## spv::DecorationToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3621 · function

```
const char * spv::DecorationToString(Decoration value)
```

AST · строки 3621–3768

```
3622 Выбор ветви — switch (value)
3623   Ветка DecorationRelaxedPrecision
3623     Возвращает "RelaxedPrecision"
3624   Ветка DecorationSpecId
3624     Возвращает "SpecId"
3625   Ветка DecorationBlock
3625     Возвращает "Block"
3626   Ветка DecorationBufferBlock
3626     Возвращает "BufferBlock"
3627   Ветка DecorationRowMajor
3627     Возвращает "RowMajor"
3628   Ветка DecorationColMajor
3628     Возвращает "ColMajor"
3629   Ветка DecorationArrayStride
3629     Возвращает "ArrayStride"
3630   Ветка DecorationMatrixStride
3630     Возвращает "MatrixStride"
3631   Ветка DecorationGLSLShared
3631     Возвращает "GLSLShared"
3632   Ветка DecorationGLSLPacked
3632     Возвращает "GLSLPacked"
3633   Ветка DecorationCPacked
3633     Возвращает "CPacked"
3634   Ветка DecorationBuiltIn
3634     Возвращает "BuiltIn"
3635   Ветка DecorationNoPerspective
3635     Возвращает "NoPerspective"
3636   Ветка DecorationFlat
3636     Возвращает "Flat"
3637   Ветка DecorationPatch
3637     Возвращает "Patch"
3638   Ветка DecorationCentroid
3638     Возвращает "Centroid"
3639   Ветка DecorationSample
3639     Возвращает "Sample"
3640   Ветка DecorationInvariant
3640     Возвращает "Invariant"
3641   Ветка DecorationRestrict
3641     Возвращает "Restrict"
3642   Ветка DecorationAliased
3642     Возвращает "Aliased"
3643   Ветка DecorationVolatile
3643     Возвращает "Volatile"
3644   Ветка DecorationConstant
3644     Возвращает "Constant"
3645   Ветка DecorationCoherent
3645     Возвращает "Coherent"
3646   Ветка DecorationNonWritable
3646     Возвращает "NonWritable"
3647   Ветка DecorationNonReadable
3647     Возвращает "NonReadable"
3648   Ветка DecorationUniform
3648     Возвращает "Uniform"
3649   Ветка DecorationUniformId
3649     Возвращает "UniformId"
3650   Ветка DecorationSaturatedConversion
3650     Возвращает "SaturatedConversion"
3651   Ветка DecorationStream
3651     Возвращает "Stream"
3652   Ветка DecorationLocation
3652     Возвращает "Location"
3653   Ветка DecorationComponent
3653     Возвращает "Component"
3654   Ветка DecorationIndex
3654     Возвращает "Index"
3655   Ветка DecorationBinding
3655     Возвращает "Binding"
3656   Ветка DecorationDescriptorSet
3656     Возвращает "DescriptorSet"
3657   Ветка DecorationOffset
3657     Возвращает "Offset"
3658   Ветка DecorationXfbBuffer
3658     Возвращает "XfbBuffer"
3659   Ветка DecorationXfbStride
3659     Возвращает "XfbStride"
3660   Ветка DecorationFuncParamAttr
3660     Возвращает "FuncParamAttr"
3661   Ветка DecorationFPRoundingMode
3661     Возвращает "FPRoundingMode"
3662   Ветка DecorationFPFastMathMode
3662     Возвращает "FPFastMathMode"
3663   Ветка DecorationLinkageAttributes
3663     Возвращает "LinkageAttributes"
3664   Ветка DecorationNoContraction
3664     Возвращает "NoContraction"
3665   Ветка DecorationInputAttachmentIndex
3665     Возвращает "InputAttachmentIndex"
3666   Ветка DecorationAlignment
3666     Возвращает "Alignment"
3667   Ветка DecorationMaxByteOffset
3667     Возвращает "MaxByteOffset"
3668   Ветка DecorationAlignmentId
3668     Возвращает "AlignmentId"
3669   Ветка DecorationMaxByteOffsetId
3669     Возвращает "MaxByteOffsetId"
3670   Ветка DecorationSaturatedToLargestFloat8NormalConversionEXT
3670     Возвращает "SaturatedToLargestFloat8NormalConversionEXT"
3671   Ветка DecorationNoSignedWrap
3671     Возвращает "NoSignedWrap"
3672   Ветка DecorationNoUnsignedWrap
3672     Возвращает "NoUnsignedWrap"
3673   Ветка DecorationWeightTextureQCOM
3673     Возвращает "WeightTextureQCOM"
3674   Ветка DecorationBlockMatchTextureQCOM
3674     Возвращает "BlockMatchTextureQCOM"
3675   Ветка DecorationBlockMatchSamplerQCOM
3675     Возвращает "BlockMatchSamplerQCOM"
3676   Ветка DecorationExplicitInterpAMD
3676     Возвращает "ExplicitInterpAMD"
3677   Ветка DecorationNodeSharesPayloadLimitsWithAMDX
3677     Возвращает "NodeSharesPayloadLimitsWithAMDX"
3678   Ветка DecorationNodeMaxPayloadsAMDX
3678     Возвращает "NodeMaxPayloadsAMDX"
3679   Ветка DecorationTrackFinishWritingAMDX
3679     Возвращает "TrackFinishWritingAMDX"
3680   Ветка DecorationPayloadNodeNameAMDX
3680     Возвращает "PayloadNodeNameAMDX"
3681   Ветка DecorationPayloadNodeBaseIndexAMDX
3681     Возвращает "PayloadNodeBaseIndexAMDX"
3682   Ветка DecorationPayloadNodeSparseArrayAMDX
3682     Возвращает "PayloadNodeSparseArrayAMDX"
3683   Ветка DecorationPayloadNodeArraySizeAMDX
3683     Возвращает "PayloadNodeArraySizeAMDX"
3684   Ветка DecorationPayloadDispatchIndirectAMDX
3684     Возвращает "PayloadDispatchIndirectAMDX"
3685   Ветка DecorationOverrideCoverageNV
3685     Возвращает "OverrideCoverageNV"
3686   Ветка DecorationPassthroughNV
3686     Возвращает "PassthroughNV"
3687   Ветка DecorationViewportRelativeNV
3687     Возвращает "ViewportRelativeNV"
3688   Ветка DecorationSecondaryViewportRelativeNV
3688     Возвращает "SecondaryViewportRelativeNV"
3689   Ветка DecorationPerPrimitiveEXT
3689     Возвращает "PerPrimitiveEXT"
3690   Ветка DecorationPerViewNV
3690     Возвращает "PerViewNV"
3691   Ветка DecorationPerTaskNV
3691     Возвращает "PerTaskNV"
3692   Ветка DecorationPerVertexKHR
3692     Возвращает "PerVertexKHR"
3693   Ветка DecorationNonUniform
3693     Возвращает "NonUniform"
3694   Ветка DecorationRestrictPointer
3694     Возвращает "RestrictPointer"
3695   Ветка DecorationAliasedPointer
3695     Возвращает "AliasedPointer"
3696   Ветка DecorationHitObjectShaderRecordBufferNV
3696     Возвращает "HitObjectShaderRecordBufferNV"
3697   Ветка DecorationBindlessSamplerNV
3697     Возвращает "BindlessSamplerNV"
3698   Ветка DecorationBindlessImageNV
3698     Возвращает "BindlessImageNV"
3699   Ветка DecorationBoundSamplerNV
3699     Возвращает "BoundSamplerNV"
3700   Ветка DecorationBoundImageNV
3700     Возвращает "BoundImageNV"
3701   Ветка DecorationSIMTCallINTEL
3701     Возвращает "SIMTCallINTEL"
3702   Ветка DecorationReferencedIndirectlyINTEL
3702     Возвращает "ReferencedIndirectlyINTEL"
3703   Ветка DecorationClobberINTEL
3703     Возвращает "ClobberINTEL"
3704   Ветка DecorationSideEffectsINTEL
3704     Возвращает "SideEffectsINTEL"
3705   Ветка DecorationVectorComputeVariableINTEL
3705     Возвращает "VectorComputeVariableINTEL"
3706   Ветка DecorationFuncParamIOKindINTEL
3706     Возвращает "FuncParamIOKindINTEL"
3707   Ветка DecorationVectorComputeFunctionINTEL
3707     Возвращает "VectorComputeFunctionINTEL"
3708   Ветка DecorationStackCallINTEL
3708     Возвращает "StackCallINTEL"
3709   Ветка DecorationGlobalVariableOffsetINTEL
3709     Возвращает "GlobalVariableOffsetINTEL"
3710   Ветка DecorationCounterBuffer
3710     Возвращает "CounterBuffer"
3711   Ветка DecorationHlslSemanticGOOGLE
3711     Возвращает "HlslSemanticGOOGLE"
3712   Ветка DecorationUserTypeGOOGLE
3712     Возвращает "UserTypeGOOGLE"
3713   Ветка DecorationFunctionRoundingModeINTEL
3713     Возвращает "FunctionRoundingModeINTEL"
3714   Ветка DecorationFunctionDenormModeINTEL
3714     Возвращает "FunctionDenormModeINTEL"
3715   Ветка DecorationRegisterINTEL
3715     Возвращает "RegisterINTEL"
3716   Ветка DecorationMemoryINTEL
3716     Возвращает "MemoryINTEL"
3717   Ветка DecorationNumbanksINTEL
3717     Возвращает "NumbanksINTEL"
3718   Ветка DecorationBankwidthINTEL
3718     Возвращает "BankwidthINTEL"
3719   Ветка DecorationMaxPrivateCopiesINTEL
3719     Возвращает "MaxPrivateCopiesINTEL"
3720   Ветка DecorationSinglepumpINTEL
3720     Возвращает "SinglepumpINTEL"
3721   Ветка DecorationDoublepumpINTEL
3721     Возвращает "DoublepumpINTEL"
3722   Ветка DecorationMaxReplicatesINTEL
3722     Возвращает "MaxReplicatesINTEL"
3723   Ветка DecorationSimpleDualPortINTEL
3723     Возвращает "SimpleDualPortINTEL"
3724   Ветка DecorationMergeINTEL
3724     Возвращает "MergeINTEL"
3725   Ветка DecorationBankBitsINTEL
3725     Возвращает "BankBitsINTEL"
3726   Ветка DecorationForcePow2DepthINTEL
3726     Возвращает "ForcePow2DepthINTEL"
3727   Ветка DecorationStridesizeINTEL
3727     Возвращает "StridesizeINTEL"
3728   Ветка DecorationWordsizeINTEL
3728     Возвращает "WordsizeINTEL"
3729   Ветка DecorationTrueDualPortINTEL
3729     Возвращает "TrueDualPortINTEL"
3730   Ветка DecorationBurstCoalesceINTEL
3730     Возвращает "BurstCoalesceINTEL"
3731   Ветка DecorationCacheSizeINTEL
3731     Возвращает "CacheSizeINTEL"
3732   Ветка DecorationDontStaticallyCoalesceINTEL
3732     Возвращает "DontStaticallyCoalesceINTEL"
3733   Ветка DecorationPrefetchINTEL
3733     Возвращает "PrefetchINTEL"
3734   Ветка DecorationStallEnableINTEL
3734     Возвращает "StallEnableINTEL"
3735   Ветка DecorationFuseLoopsInFunctionINTEL
3735     Возвращает "FuseLoopsInFunctionINTEL"
3736   Ветка DecorationMathOpDSPModeINTEL
3736     Возвращает "MathOpDSPModeINTEL"
3737   Ветка DecorationAliasScopeINTEL
3737     Возвращает "AliasScopeINTEL"
3738   Ветка DecorationNoAliasINTEL
3738     Возвращает "NoAliasINTEL"
3739   Ветка DecorationInitiationIntervalINTEL
3739     Возвращает "InitiationIntervalINTEL"
3740   Ветка DecorationMaxConcurrencyINTEL
3740     Возвращает "MaxConcurrencyINTEL"
3741   Ветка DecorationPipelineEnableINTEL
3741     Возвращает "PipelineEnableINTEL"
3742   Ветка DecorationBufferLocationINTEL
3742     Возвращает "BufferLocationINTEL"
3743   Ветка DecorationIOPipeStorageINTEL
3743     Возвращает "IOPipeStorageINTEL"
3744   Ветка DecorationFunctionFloatingPointModeINTEL
3744     Возвращает "FunctionFloatingPointModeINTEL"
3745   Ветка DecorationSingleElementVectorINTEL
3745     Возвращает "SingleElementVectorINTEL"
3746   Ветка DecorationVectorComputeCallableFunctionINTEL
3746     Возвращает "VectorComputeCallableFunctionINTEL"
3747   Ветка DecorationMediaBlockIOINTEL
3747     Возвращает "MediaBlockIOINTEL"
3748   Ветка DecorationStallFreeINTEL
3748     Возвращает "StallFreeINTEL"
3749   Ветка DecorationFPMaxErrorDecorationINTEL
3749     Возвращает "FPMaxErrorDecorationINTEL"
3750   Ветка DecorationLatencyControlLabelINTEL
3750     Возвращает "LatencyControlLabelINTEL"
3751   Ветка DecorationLatencyControlConstraintINTEL
3751     Возвращает "LatencyControlConstraintINTEL"
3752   Ветка DecorationConduitKernelArgumentINTEL
3752     Возвращает "ConduitKernelArgumentINTEL"
3753   Ветка DecorationRegisterMapKernelArgumentINTEL
3753     Возвращает "RegisterMapKernelArgumentINTEL"
3754   Ветка DecorationMMHostInterfaceAddressWidthINTEL
3754     Возвращает "MMHostInterfaceAddressWidthINTEL"
3755   Ветка DecorationMMHostInterfaceDataWidthINTEL
3755     Возвращает "MMHostInterfaceDataWidthINTEL"
3756   Ветка DecorationMMHostInterfaceLatencyINTEL
3756     Возвращает "MMHostInterfaceLatencyINTEL"
3757   Ветка DecorationMMHostInterfaceReadWriteModeINTEL
3757     Возвращает "MMHostInterfaceReadWriteModeINTEL"
3758   Ветка DecorationMMHostInterfaceMaxBurstINTEL
3758     Возвращает "MMHostInterfaceMaxBurstINTEL"
3759   Ветка DecorationMMHostInterfaceWaitRequestINTEL
3759     Возвращает "MMHostInterfaceWaitRequestINTEL"
3760   Ветка DecorationStableKernelArgumentINTEL
3760     Возвращает "StableKernelArgumentINTEL"
3761   Ветка DecorationHostAccessINTEL
3761     Возвращает "HostAccessINTEL"
3762   Ветка DecorationInitModeINTEL
3762     Возвращает "InitModeINTEL"
3763   Ветка DecorationImplementInRegisterMapINTEL
3763     Возвращает "ImplementInRegisterMapINTEL"
3764   Ветка DecorationCacheControlLoadINTEL
3764     Возвращает "CacheControlLoadINTEL"
3765   Ветка DecorationCacheControlStoreINTEL
3765     Возвращает "CacheControlStoreINTEL"
3766   Ветка default
3766     Возвращает "Unknown"
```

<a id="sym-1936996"></a>

## spv::BuiltInToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3770 · function

```
const char * spv::BuiltInToString(BuiltIn value)
```

AST · строки 3770–3900

```
3771 Выбор ветви — switch (value)
3772   Ветка BuiltInPosition
3772     Возвращает "Position"
3773   Ветка BuiltInPointSize
3773     Возвращает "PointSize"
3774   Ветка BuiltInClipDistance
3774     Возвращает "ClipDistance"
3775   Ветка BuiltInCullDistance
3775     Возвращает "CullDistance"
3776   Ветка BuiltInVertexId
3776     Возвращает "VertexId"
3777   Ветка BuiltInInstanceId
3777     Возвращает "InstanceId"
3778   Ветка BuiltInPrimitiveId
3778     Возвращает "PrimitiveId"
3779   Ветка BuiltInInvocationId
3779     Возвращает "InvocationId"
3780   Ветка BuiltInLayer
3780     Возвращает "Layer"
3781   Ветка BuiltInViewportIndex
3781     Возвращает "ViewportIndex"
3782   Ветка BuiltInTessLevelOuter
3782     Возвращает "TessLevelOuter"
3783   Ветка BuiltInTessLevelInner
3783     Возвращает "TessLevelInner"
3784   Ветка BuiltInTessCoord
3784     Возвращает "TessCoord"
3785   Ветка BuiltInPatchVertices
3785     Возвращает "PatchVertices"
3786   Ветка BuiltInFragCoord
3786     Возвращает "FragCoord"
3787   Ветка BuiltInPointCoord
3787     Возвращает "PointCoord"
3788   Ветка BuiltInFrontFacing
3788     Возвращает "FrontFacing"
3789   Ветка BuiltInSampleId
3789     Возвращает "SampleId"
3790   Ветка BuiltInSamplePosition
3790     Возвращает "SamplePosition"
3791   Ветка BuiltInSampleMask
3791     Возвращает "SampleMask"
3792   Ветка BuiltInFragDepth
3792     Возвращает "FragDepth"
3793   Ветка BuiltInHelperInvocation
3793     Возвращает "HelperInvocation"
3794   Ветка BuiltInNumWorkgroups
3794     Возвращает "NumWorkgroups"
3795   Ветка BuiltInWorkgroupSize
3795     Возвращает "WorkgroupSize"
3796   Ветка BuiltInWorkgroupId
3796     Возвращает "WorkgroupId"
3797   Ветка BuiltInLocalInvocationId
3797     Возвращает "LocalInvocationId"
3798   Ветка BuiltInGlobalInvocationId
3798     Возвращает "GlobalInvocationId"
3799   Ветка BuiltInLocalInvocationIndex
3799     Возвращает "LocalInvocationIndex"
3800   Ветка BuiltInWorkDim
3800     Возвращает "WorkDim"
3801   Ветка BuiltInGlobalSize
3801     Возвращает "GlobalSize"
3802   Ветка BuiltInEnqueuedWorkgroupSize
3802     Возвращает "EnqueuedWorkgroupSize"
3803   Ветка BuiltInGlobalOffset
3803     Возвращает "GlobalOffset"
3804   Ветка BuiltInGlobalLinearId
3804     Возвращает "GlobalLinearId"
3805   Ветка BuiltInSubgroupSize
3805     Возвращает "SubgroupSize"
3806   Ветка BuiltInSubgroupMaxSize
3806     Возвращает "SubgroupMaxSize"
3807   Ветка BuiltInNumSubgroups
3807     Возвращает "NumSubgroups"
3808   Ветка BuiltInNumEnqueuedSubgroups
3808     Возвращает "NumEnqueuedSubgroups"
3809   Ветка BuiltInSubgroupId
3809     Возвращает "SubgroupId"
3810   Ветка BuiltInSubgroupLocalInvocationId
3810     Возвращает "SubgroupLocalInvocationId"
3811   Ветка BuiltInVertexIndex
3811     Возвращает "VertexIndex"
3812   Ветка BuiltInInstanceIndex
3812     Возвращает "InstanceIndex"
3813   Ветка BuiltInCoreIDARM
3813     Возвращает "CoreIDARM"
3814   Ветка BuiltInCoreCountARM
3814     Возвращает "CoreCountARM"
3815   Ветка BuiltInCoreMaxIDARM
3815     Возвращает "CoreMaxIDARM"
3816   Ветка BuiltInWarpIDARM
3816     Возвращает "WarpIDARM"
3817   Ветка BuiltInWarpMaxIDARM
3817     Возвращает "WarpMaxIDARM"
3818   Ветка BuiltInSubgroupEqMask
3818     Возвращает "SubgroupEqMask"
3819   Ветка BuiltInSubgroupGeMask
3819     Возвращает "SubgroupGeMask"
3820   Ветка BuiltInSubgroupGtMask
3820     Возвращает "SubgroupGtMask"
3821   Ветка BuiltInSubgroupLeMask
3821     Возвращает "SubgroupLeMask"
3822   Ветка BuiltInSubgroupLtMask
3822     Возвращает "SubgroupLtMask"
3823   Ветка BuiltInBaseVertex
3823     Возвращает "BaseVertex"
3824   Ветка BuiltInBaseInstance
3824     Возвращает "BaseInstance"
3825   Ветка BuiltInDrawIndex
3825     Возвращает "DrawIndex"
3826   Ветка BuiltInPrimitiveShadingRateKHR
3826     Возвращает "PrimitiveShadingRateKHR"
3827   Ветка BuiltInDeviceIndex
3827     Возвращает "DeviceIndex"
3828   Ветка BuiltInViewIndex
3828     Возвращает "ViewIndex"
3829   Ветка BuiltInShadingRateKHR
3829     Возвращает "ShadingRateKHR"
3830   Ветка BuiltInTileOffsetQCOM
3830     Возвращает "TileOffsetQCOM"
3831   Ветка BuiltInTileDimensionQCOM
3831     Возвращает "TileDimensionQCOM"
3832   Ветка BuiltInTileApronSizeQCOM
3832     Возвращает "TileApronSizeQCOM"
3833   Ветка BuiltInBaryCoordNoPerspAMD
3833     Возвращает "BaryCoordNoPerspAMD"
3834   Ветка BuiltInBaryCoordNoPerspCentroidAMD
3834     Возвращает "BaryCoordNoPerspCentroidAMD"
3835   Ветка BuiltInBaryCoordNoPerspSampleAMD
3835     Возвращает "BaryCoordNoPerspSampleAMD"
3836   Ветка BuiltInBaryCoordSmoothAMD
3836     Возвращает "BaryCoordSmoothAMD"
3837   Ветка BuiltInBaryCoordSmoothCentroidAMD
3837     Возвращает "BaryCoordSmoothCentroidAMD"
3838   Ветка BuiltInBaryCoordSmoothSampleAMD
3838     Возвращает "BaryCoordSmoothSampleAMD"
3839   Ветка BuiltInBaryCoordPullModelAMD
3839     Возвращает "BaryCoordPullModelAMD"
3840   Ветка BuiltInFragStencilRefEXT
3840     Возвращает "FragStencilRefEXT"
3841   Ветка BuiltInRemainingRecursionLevelsAMDX
3841     Возвращает "RemainingRecursionLevelsAMDX"
3842   Ветка BuiltInShaderIndexAMDX
3842     Возвращает "ShaderIndexAMDX"
3843   Ветка BuiltInViewportMaskNV
3843     Возвращает "ViewportMaskNV"
3844   Ветка BuiltInSecondaryPositionNV
3844     Возвращает "SecondaryPositionNV"
3845   Ветка BuiltInSecondaryViewportMaskNV
3845     Возвращает "SecondaryViewportMaskNV"
3846   Ветка BuiltInPositionPerViewNV
3846     Возвращает "PositionPerViewNV"
3847   Ветка BuiltInViewportMaskPerViewNV
3847     Возвращает "ViewportMaskPerViewNV"
3848   Ветка BuiltInFullyCoveredEXT
3848     Возвращает "FullyCoveredEXT"
3849   Ветка BuiltInTaskCountNV
3849     Возвращает "TaskCountNV"
3850   Ветка BuiltInPrimitiveCountNV
3850     Возвращает "PrimitiveCountNV"
3851   Ветка BuiltInPrimitiveIndicesNV
3851     Возвращает "PrimitiveIndicesNV"
3852   Ветка BuiltInClipDistancePerViewNV
3852     Возвращает "ClipDistancePerViewNV"
3853   Ветка BuiltInCullDistancePerViewNV
3853     Возвращает "CullDistancePerViewNV"
3854   Ветка BuiltInLayerPerViewNV
3854     Возвращает "LayerPerViewNV"
3855   Ветка BuiltInMeshViewCountNV
3855     Возвращает "MeshViewCountNV"
3856   Ветка BuiltInMeshViewIndicesNV
3856     Возвращает "MeshViewIndicesNV"
3857   Ветка BuiltInBaryCoordKHR
3857     Возвращает "BaryCoordKHR"
3858   Ветка BuiltInBaryCoordNoPerspKHR
3858     Возвращает "BaryCoordNoPerspKHR"
3859   Ветка BuiltInFragSizeEXT
3859     Возвращает "FragSizeEXT"
3860   Ветка BuiltInFragInvocationCountEXT
3860     Возвращает "FragInvocationCountEXT"
3861   Ветка BuiltInPrimitivePointIndicesEXT
3861     Возвращает "PrimitivePointIndicesEXT"
3862   Ветка BuiltInPrimitiveLineIndicesEXT
3862     Возвращает "PrimitiveLineIndicesEXT"
3863   Ветка BuiltInPrimitiveTriangleIndicesEXT
3863     Возвращает "PrimitiveTriangleIndicesEXT"
3864   Ветка BuiltInCullPrimitiveEXT
3864     Возвращает "CullPrimitiveEXT"
3865   Ветка BuiltInLaunchIdKHR
3865     Возвращает "LaunchIdKHR"
3866   Ветка BuiltInLaunchSizeKHR
3866     Возвращает "LaunchSizeKHR"
3867   Ветка BuiltInWorldRayOriginKHR
3867     Возвращает "WorldRayOriginKHR"
3868   Ветка BuiltInWorldRayDirectionKHR
3868     Возвращает "WorldRayDirectionKHR"
3869   Ветка BuiltInObjectRayOriginKHR
3869     Возвращает "ObjectRayOriginKHR"
3870   Ветка BuiltInObjectRayDirectionKHR
3870     Возвращает "ObjectRayDirectionKHR"
3871   Ветка BuiltInRayTminKHR
3871     Возвращает "RayTminKHR"
3872   Ветка BuiltInRayTmaxKHR
3872     Возвращает "RayTmaxKHR"
3873   Ветка BuiltInInstanceCustomIndexKHR
3873     Возвращает "InstanceCustomIndexKHR"
3874   Ветка BuiltInObjectToWorldKHR
3874     Возвращает "ObjectToWorldKHR"
3875   Ветка BuiltInWorldToObjectKHR
3875     Возвращает "WorldToObjectKHR"
3876   Ветка BuiltInHitTNV
3876     Возвращает "HitTNV"
3877   Ветка BuiltInHitKindKHR
3877     Возвращает "HitKindKHR"
3878   Ветка BuiltInCurrentRayTimeNV
3878     Возвращает "CurrentRayTimeNV"
3879   Ветка BuiltInHitTriangleVertexPositionsKHR
3879     Возвращает "HitTriangleVertexPositionsKHR"
3880   Ветка BuiltInHitMicroTriangleVertexPositionsNV
3880     Возвращает "HitMicroTriangleVertexPositionsNV"
3881   Ветка BuiltInHitMicroTriangleVertexBarycentricsNV
3881     Возвращает "HitMicroTriangleVertexBarycentricsNV"
3882   Ветка BuiltInIncomingRayFlagsKHR
3882     Возвращает "IncomingRayFlagsKHR"
3883   Ветка BuiltInRayGeometryIndexKHR
3883     Возвращает "RayGeometryIndexKHR"
3884   Ветка BuiltInHitIsSphereNV
3884     Возвращает "HitIsSphereNV"
3885   Ветка BuiltInHitIsLSSNV
3885     Возвращает "HitIsLSSNV"
3886   Ветка BuiltInHitSpherePositionNV
3886     Возвращает "HitSpherePositionNV"
3887   Ветка BuiltInWarpsPerSMNV
3887     Возвращает "WarpsPerSMNV"
3888   Ветка BuiltInSMCountNV
3888     Возвращает "SMCountNV"
3889   Ветка BuiltInWarpIDNV
3889     Возвращает "WarpIDNV"
3890   Ветка BuiltInSMIDNV
3890     Возвращает "SMIDNV"
3891   Ветка BuiltInHitLSSPositionsNV
3891     Возвращает "HitLSSPositionsNV"
3892   Ветка BuiltInHitKindFrontFacingMicroTriangleNV
3892     Возвращает "HitKindFrontFacingMicroTriangleNV"
3893   Ветка BuiltInHitKindBackFacingMicroTriangleNV
3893     Возвращает "HitKindBackFacingMicroTriangleNV"
3894   Ветка BuiltInHitSphereRadiusNV
3894     Возвращает "HitSphereRadiusNV"
3895   Ветка BuiltInHitLSSRadiiNV
3895     Возвращает "HitLSSRadiiNV"
3896   Ветка BuiltInClusterIDNV
3896     Возвращает "ClusterIDNV"
3897   Ветка BuiltInCullMaskKHR
3897     Возвращает "CullMaskKHR"
3898   Ветка default
3898     Возвращает "Unknown"
```

<a id="sym-1936997"></a>

## spv::ScopeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3902 · function

```
const char * spv::ScopeToString(Scope value)
```

AST · строки 3902–3913

```
3903 Выбор ветви — switch (value)
3904   Ветка ScopeCrossDevice
3904     Возвращает "CrossDevice"
3905   Ветка ScopeDevice
3905     Возвращает "Device"
3906   Ветка ScopeWorkgroup
3906     Возвращает "Workgroup"
3907   Ветка ScopeSubgroup
3907     Возвращает "Subgroup"
3908   Ветка ScopeInvocation
3908     Возвращает "Invocation"
3909   Ветка ScopeQueueFamily
3909     Возвращает "QueueFamily"
3910   Ветка ScopeShaderCallKHR
3910     Возвращает "ShaderCallKHR"
3911   Ветка default
3911     Возвращает "Unknown"
```

<a id="sym-1936998"></a>

## spv::GroupOperationToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3915 · function

```
const char * spv::GroupOperationToString(GroupOperation value)
```

AST · строки 3915–3926

```
3916 Выбор ветви — switch (value)
3917   Ветка GroupOperationReduce
3917     Возвращает "Reduce"
3918   Ветка GroupOperationInclusiveScan
3918     Возвращает "InclusiveScan"
3919   Ветка GroupOperationExclusiveScan
3919     Возвращает "ExclusiveScan"
3920   Ветка GroupOperationClusteredReduce
3920     Возвращает "ClusteredReduce"
3921   Ветка GroupOperationPartitionedReduceNV
3921     Возвращает "PartitionedReduceNV"
3922   Ветка GroupOperationPartitionedInclusiveScanNV
3922     Возвращает "PartitionedInclusiveScanNV"
3923   Ветка GroupOperationPartitionedExclusiveScanNV
3923     Возвращает "PartitionedExclusiveScanNV"
3924   Ветка default
3924     Возвращает "Unknown"
```

<a id="sym-1936999"></a>

## spv::KernelEnqueueFlagsToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3928 · function

```
const char * spv::KernelEnqueueFlagsToString(KernelEnqueueFlags value)
```

AST · строки 3928–3935

```
3929 Выбор ветви — switch (value)
3930   Ветка KernelEnqueueFlagsNoWait
3930     Возвращает "NoWait"
3931   Ветка KernelEnqueueFlagsWaitKernel
3931     Возвращает "WaitKernel"
3932   Ветка KernelEnqueueFlagsWaitWorkGroup
3932     Возвращает "WaitWorkGroup"
3933   Ветка default
3933     Возвращает "Unknown"
```

<a id="sym-1937000"></a>

## spv::CapabilityToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 3937 · function

```
const char * spv::CapabilityToString(Capability value)
```

AST · строки 3937–4211

```
3938 Выбор ветви — switch (value)
3939   Ветка CapabilityMatrix
3939     Возвращает "Matrix"
3940   Ветка CapabilityShader
3940     Возвращает "Shader"
3941   Ветка CapabilityGeometry
3941     Возвращает "Geometry"
3942   Ветка CapabilityTessellation
3942     Возвращает "Tessellation"
3943   Ветка CapabilityAddresses
3943     Возвращает "Addresses"
3944   Ветка CapabilityLinkage
3944     Возвращает "Linkage"
3945   Ветка CapabilityKernel
3945     Возвращает "Kernel"
3946   Ветка CapabilityVector16
3946     Возвращает "Vector16"
3947   Ветка CapabilityFloat16Buffer
3947     Возвращает "Float16Buffer"
3948   Ветка CapabilityFloat16
3948     Возвращает "Float16"
3949   Ветка CapabilityFloat64
3949     Возвращает "Float64"
3950   Ветка CapabilityInt64
3950     Возвращает "Int64"
3951   Ветка CapabilityInt64Atomics
3951     Возвращает "Int64Atomics"
3952   Ветка CapabilityImageBasic
3952     Возвращает "ImageBasic"
3953   Ветка CapabilityImageReadWrite
3953     Возвращает "ImageReadWrite"
3954   Ветка CapabilityImageMipmap
3954     Возвращает "ImageMipmap"
3955   Ветка CapabilityPipes
3955     Возвращает "Pipes"
3956   Ветка CapabilityGroups
3956     Возвращает "Groups"
3957   Ветка CapabilityDeviceEnqueue
3957     Возвращает "DeviceEnqueue"
3958   Ветка CapabilityLiteralSampler
3958     Возвращает "LiteralSampler"
3959   Ветка CapabilityAtomicStorage
3959     Возвращает "AtomicStorage"
3960   Ветка CapabilityInt16
3960     Возвращает "Int16"
3961   Ветка CapabilityTessellationPointSize
3961     Возвращает "TessellationPointSize"
3962   Ветка CapabilityGeometryPointSize
3962     Возвращает "GeometryPointSize"
3963   Ветка CapabilityImageGatherExtended
3963     Возвращает "ImageGatherExtended"
3964   Ветка CapabilityStorageImageMultisample
3964     Возвращает "StorageImageMultisample"
3965   Ветка CapabilityUniformBufferArrayDynamicIndexing
3965     Возвращает "UniformBufferArrayDynamicIndexing"
3966   Ветка CapabilitySampledImageArrayDynamicIndexing
3966     Возвращает "SampledImageArrayDynamicIndexing"
3967   Ветка CapabilityStorageBufferArrayDynamicIndexing
3967     Возвращает "StorageBufferArrayDynamicIndexing"
3968   Ветка CapabilityStorageImageArrayDynamicIndexing
3968     Возвращает "StorageImageArrayDynamicIndexing"
3969   Ветка CapabilityClipDistance
3969     Возвращает "ClipDistance"
3970   Ветка CapabilityCullDistance
3970     Возвращает "CullDistance"
3971   Ветка CapabilityImageCubeArray
3971     Возвращает "ImageCubeArray"
3972   Ветка CapabilitySampleRateShading
3972     Возвращает "SampleRateShading"
3973   Ветка CapabilityImageRect
3973     Возвращает "ImageRect"
3974   Ветка CapabilitySampledRect
3974     Возвращает "SampledRect"
3975   Ветка CapabilityGenericPointer
3975     Возвращает "GenericPointer"
3976   Ветка CapabilityInt8
3976     Возвращает "Int8"
3977   Ветка CapabilityInputAttachment
3977     Возвращает "InputAttachment"
3978   Ветка CapabilitySparseResidency
3978     Возвращает "SparseResidency"
3979   Ветка CapabilityMinLod
3979     Возвращает "MinLod"
3980   Ветка CapabilitySampled1D
3980     Возвращает "Sampled1D"
3981   Ветка CapabilityImage1D
3981     Возвращает "Image1D"
3982   Ветка CapabilitySampledCubeArray
3982     Возвращает "SampledCubeArray"
3983   Ветка CapabilitySampledBuffer
3983     Возвращает "SampledBuffer"
3984   Ветка CapabilityImageBuffer
3984     Возвращает "ImageBuffer"
3985   Ветка CapabilityImageMSArray
3985     Возвращает "ImageMSArray"
3986   Ветка CapabilityStorageImageExtendedFormats
3986     Возвращает "StorageImageExtendedFormats"
3987   Ветка CapabilityImageQuery
3987     Возвращает "ImageQuery"
3988   Ветка CapabilityDerivativeControl
3988     Возвращает "DerivativeControl"
3989   Ветка CapabilityInterpolationFunction
3989     Возвращает "InterpolationFunction"
3990   Ветка CapabilityTransformFeedback
3990     Возвращает "TransformFeedback"
3991   Ветка CapabilityGeometryStreams
3991     Возвращает "GeometryStreams"
3992   Ветка CapabilityStorageImageReadWithoutFormat
3992     Возвращает "StorageImageReadWithoutFormat"
3993   Ветка CapabilityStorageImageWriteWithoutFormat
3993     Возвращает "StorageImageWriteWithoutFormat"
3994   Ветка CapabilityMultiViewport
3994     Возвращает "MultiViewport"
3995   Ветка CapabilitySubgroupDispatch
3995     Возвращает "SubgroupDispatch"
3996   Ветка CapabilityNamedBarrier
3996     Возвращает "NamedBarrier"
3997   Ветка CapabilityPipeStorage
3997     Возвращает "PipeStorage"
3998   Ветка CapabilityGroupNonUniform
3998     Возвращает "GroupNonUniform"
3999   Ветка CapabilityGroupNonUniformVote
3999     Возвращает "GroupNonUniformVote"
4000   Ветка CapabilityGroupNonUniformArithmetic
4000     Возвращает "GroupNonUniformArithmetic"
4001   Ветка CapabilityGroupNonUniformBallot
4001     Возвращает "GroupNonUniformBallot"
4002   Ветка CapabilityGroupNonUniformShuffle
4002     Возвращает "GroupNonUniformShuffle"
4003   Ветка CapabilityGroupNonUniformShuffleRelative
4003     Возвращает "GroupNonUniformShuffleRelative"
4004   Ветка CapabilityGroupNonUniformClustered
4004     Возвращает "GroupNonUniformClustered"
4005   Ветка CapabilityGroupNonUniformQuad
4005     Возвращает "GroupNonUniformQuad"
4006   Ветка CapabilityShaderLayer
4006     Возвращает "ShaderLayer"
4007   Ветка CapabilityShaderViewportIndex
4007     Возвращает "ShaderViewportIndex"
4008   Ветка CapabilityUniformDecoration
4008     Возвращает "UniformDecoration"
4009   Ветка CapabilityCoreBuiltinsARM
4009     Возвращает "CoreBuiltinsARM"
4010   Ветка CapabilityTileImageColorReadAccessEXT
4010     Возвращает "TileImageColorReadAccessEXT"
4011   Ветка CapabilityTileImageDepthReadAccessEXT
4011     Возвращает "TileImageDepthReadAccessEXT"
4012   Ветка CapabilityTileImageStencilReadAccessEXT
4012     Возвращает "TileImageStencilReadAccessEXT"
4013   Ветка CapabilityTensorsARM
4013     Возвращает "TensorsARM"
4014   Ветка CapabilityStorageTensorArrayDynamicIndexingARM
4014     Возвращает "StorageTensorArrayDynamicIndexingARM"
4015   Ветка CapabilityStorageTensorArrayNonUniformIndexingARM
4015     Возвращает "StorageTensorArrayNonUniformIndexingARM"
4016   Ветка CapabilityGraphARM
4016     Возвращает "GraphARM"
4017   Ветка CapabilityCooperativeMatrixLayoutsARM
4017     Возвращает "CooperativeMatrixLayoutsARM"
4018   Ветка CapabilityFloat8EXT
4018     Возвращает "Float8EXT"
4019   Ветка CapabilityFloat8CooperativeMatrixEXT
4019     Возвращает "Float8CooperativeMatrixEXT"
4020   Ветка CapabilityFragmentShadingRateKHR
4020     Возвращает "FragmentShadingRateKHR"
4021   Ветка CapabilitySubgroupBallotKHR
4021     Возвращает "SubgroupBallotKHR"
4022   Ветка CapabilityDrawParameters
4022     Возвращает "DrawParameters"
4023   Ветка CapabilityWorkgroupMemoryExplicitLayoutKHR
4023     Возвращает "WorkgroupMemoryExplicitLayoutKHR"
4024   Ветка CapabilityWorkgroupMemoryExplicitLayout8BitAccessKHR
4024     Возвращает "WorkgroupMemoryExplicitLayout8BitAccessKHR"
4025   Ветка CapabilityWorkgroupMemoryExplicitLayout16BitAccessKHR
4025     Возвращает "WorkgroupMemoryExplicitLayout16BitAccessKHR"
4026   Ветка CapabilitySubgroupVoteKHR
4026     Возвращает "SubgroupVoteKHR"
4027   Ветка CapabilityStorageBuffer16BitAccess
4027     Возвращает "StorageBuffer16BitAccess"
4028   Ветка CapabilityStorageUniform16
4028     Возвращает "StorageUniform16"
4029   Ветка CapabilityStoragePushConstant16
4029     Возвращает "StoragePushConstant16"
4030   Ветка CapabilityStorageInputOutput16
4030     Возвращает "StorageInputOutput16"
4031   Ветка CapabilityDeviceGroup
4031     Возвращает "DeviceGroup"
4032   Ветка CapabilityMultiView
4032     Возвращает "MultiView"
4033   Ветка CapabilityVariablePointersStorageBuffer
4033     Возвращает "VariablePointersStorageBuffer"
4034   Ветка CapabilityVariablePointers
4034     Возвращает "VariablePointers"
4035   Ветка CapabilityAtomicStorageOps
4035     Возвращает "AtomicStorageOps"
4036   Ветка CapabilitySampleMaskPostDepthCoverage
4036     Возвращает "SampleMaskPostDepthCoverage"
4037   Ветка CapabilityStorageBuffer8BitAccess
4037     Возвращает "StorageBuffer8BitAccess"
4038   Ветка CapabilityUniformAndStorageBuffer8BitAccess
4038     Возвращает "UniformAndStorageBuffer8BitAccess"
4039   Ветка CapabilityStoragePushConstant8
4039     Возвращает "StoragePushConstant8"
4040   Ветка CapabilityDenormPreserve
4040     Возвращает "DenormPreserve"
4041   Ветка CapabilityDenormFlushToZero
4041     Возвращает "DenormFlushToZero"
4042   Ветка CapabilitySignedZeroInfNanPreserve
4042     Возвращает "SignedZeroInfNanPreserve"
4043   Ветка CapabilityRoundingModeRTE
4043     Возвращает "RoundingModeRTE"
4044   Ветка CapabilityRoundingModeRTZ
4044     Возвращает "RoundingModeRTZ"
4045   Ветка CapabilityRayQueryProvisionalKHR
4045     Возвращает "RayQueryProvisionalKHR"
4046   Ветка CapabilityRayQueryKHR
4046     Возвращает "RayQueryKHR"
4047   Ветка CapabilityUntypedPointersKHR
4047     Возвращает "UntypedPointersKHR"
4048   Ветка CapabilityRayTraversalPrimitiveCullingKHR
4048     Возвращает "RayTraversalPrimitiveCullingKHR"
4049   Ветка CapabilityRayTracingKHR
4049     Возвращает "RayTracingKHR"
4050   Ветка CapabilityTextureSampleWeightedQCOM
4050     Возвращает "TextureSampleWeightedQCOM"
4051   Ветка CapabilityTextureBoxFilterQCOM
4051     Возвращает "TextureBoxFilterQCOM"
4052   Ветка CapabilityTextureBlockMatchQCOM
4052     Возвращает "TextureBlockMatchQCOM"
4053   Ветка CapabilityTileShadingQCOM
4053     Возвращает "TileShadingQCOM"
4054   Ветка CapabilityTextureBlockMatch2QCOM
4054     Возвращает "TextureBlockMatch2QCOM"
4055   Ветка CapabilityFloat16ImageAMD
4055     Возвращает "Float16ImageAMD"
4056   Ветка CapabilityImageGatherBiasLodAMD
4056     Возвращает "ImageGatherBiasLodAMD"
4057   Ветка CapabilityFragmentMaskAMD
4057     Возвращает "FragmentMaskAMD"
4058   Ветка CapabilityStencilExportEXT
4058     Возвращает "StencilExportEXT"
4059   Ветка CapabilityImageReadWriteLodAMD
4059     Возвращает "ImageReadWriteLodAMD"
4060   Ветка CapabilityInt64ImageEXT
4060     Возвращает "Int64ImageEXT"
4061   Ветка CapabilityShaderClockKHR
4061     Возвращает "ShaderClockKHR"
4062   Ветка CapabilityShaderEnqueueAMDX
4062     Возвращает "ShaderEnqueueAMDX"
4063   Ветка CapabilityQuadControlKHR
4063     Возвращает "QuadControlKHR"
4064   Ветка CapabilityInt4TypeINTEL
4064     Возвращает "Int4TypeINTEL"
4065   Ветка CapabilityInt4CooperativeMatrixINTEL
4065     Возвращает "Int4CooperativeMatrixINTEL"
4066   Ветка CapabilityBFloat16TypeKHR
4066     Возвращает "BFloat16TypeKHR"
4067   Ветка CapabilityBFloat16DotProductKHR
4067     Возвращает "BFloat16DotProductKHR"
4068   Ветка CapabilityBFloat16CooperativeMatrixKHR
4068     Возвращает "BFloat16CooperativeMatrixKHR"
4069   Ветка CapabilitySampleMaskOverrideCoverageNV
4069     Возвращает "SampleMaskOverrideCoverageNV"
4070   Ветка CapabilityGeometryShaderPassthroughNV
4070     Возвращает "GeometryShaderPassthroughNV"
4071   Ветка CapabilityShaderViewportIndexLayerEXT
4071     Возвращает "ShaderViewportIndexLayerEXT"
4072   Ветка CapabilityShaderViewportMaskNV
4072     Возвращает "ShaderViewportMaskNV"
4073   Ветка CapabilityShaderStereoViewNV
4073     Возвращает "ShaderStereoViewNV"
4074   Ветка CapabilityPerViewAttributesNV
4074     Возвращает "PerViewAttributesNV"
4075   Ветка CapabilityFragmentFullyCoveredEXT
4075     Возвращает "FragmentFullyCoveredEXT"
4076   Ветка CapabilityMeshShadingNV
4076     Возвращает "MeshShadingNV"
4077   Ветка CapabilityImageFootprintNV
4077     Возвращает "ImageFootprintNV"
4078   Ветка CapabilityMeshShadingEXT
4078     Возвращает "MeshShadingEXT"
4079   Ветка CapabilityFragmentBarycentricKHR
4079     Возвращает "FragmentBarycentricKHR"
4080   Ветка CapabilityComputeDerivativeGroupQuadsKHR
4080     Возвращает "ComputeDerivativeGroupQuadsKHR"
4081   Ветка CapabilityFragmentDensityEXT
4081     Возвращает "FragmentDensityEXT"
4082   Ветка CapabilityGroupNonUniformPartitionedNV
4082     Возвращает "GroupNonUniformPartitionedNV"
4083   Ветка CapabilityShaderNonUniform
4083     Возвращает "ShaderNonUniform"
4084   Ветка CapabilityRuntimeDescriptorArray
4084     Возвращает "RuntimeDescriptorArray"
4085   Ветка CapabilityInputAttachmentArrayDynamicIndexing
4085     Возвращает "InputAttachmentArrayDynamicIndexing"
4086   Ветка CapabilityUniformTexelBufferArrayDynamicIndexing
4086     Возвращает "UniformTexelBufferArrayDynamicIndexing"
4087   Ветка CapabilityStorageTexelBufferArrayDynamicIndexing
4087     Возвращает "StorageTexelBufferArrayDynamicIndexing"
4088   Ветка CapabilityUniformBufferArrayNonUniformIndexing
4088     Возвращает "UniformBufferArrayNonUniformIndexing"
4089   Ветка CapabilitySampledImageArrayNonUniformIndexing
4089     Возвращает "SampledImageArrayNonUniformIndexing"
4090   Ветка CapabilityStorageBufferArrayNonUniformIndexing
4090     Возвращает "StorageBufferArrayNonUniformIndexing"
4091   Ветка CapabilityStorageImageArrayNonUniformIndexing
4091     Возвращает "StorageImageArrayNonUniformIndexing"
4092   Ветка CapabilityInputAttachmentArrayNonUniformIndexing
4092     Возвращает "InputAttachmentArrayNonUniformIndexing"
4093   Ветка CapabilityUniformTexelBufferArrayNonUniformIndexing
4093     Возвращает "UniformTexelBufferArrayNonUniformIndexing"
4094   Ветка CapabilityStorageTexelBufferArrayNonUniformIndexing
4094     Возвращает "StorageTexelBufferArrayNonUniformIndexing"
4095   Ветка CapabilityRayTracingPositionFetchKHR
4095     Возвращает "RayTracingPositionFetchKHR"
4096   Ветка CapabilityRayTracingNV
4096     Возвращает "RayTracingNV"
4097   Ветка CapabilityRayTracingMotionBlurNV
4097     Возвращает "RayTracingMotionBlurNV"
4098   Ветка CapabilityVulkanMemoryModel
4098     Возвращает "VulkanMemoryModel"
4099   Ветка CapabilityVulkanMemoryModelDeviceScope
4099     Возвращает "VulkanMemoryModelDeviceScope"
4100   Ветка CapabilityPhysicalStorageBufferAddresses
4100     Возвращает "PhysicalStorageBufferAddresses"
4101   Ветка CapabilityComputeDerivativeGroupLinearKHR
4101     Возвращает "ComputeDerivativeGroupLinearKHR"
4102   Ветка CapabilityRayTracingProvisionalKHR
4102     Возвращает "RayTracingProvisionalKHR"
4103   Ветка CapabilityCooperativeMatrixNV
4103     Возвращает "CooperativeMatrixNV"
4104   Ветка CapabilityFragmentShaderSampleInterlockEXT
4104     Возвращает "FragmentShaderSampleInterlockEXT"
4105   Ветка CapabilityFragmentShaderShadingRateInterlockEXT
4105     Возвращает "FragmentShaderShadingRateInterlockEXT"
4106   Ветка CapabilityShaderSMBuiltinsNV
4106     Возвращает "ShaderSMBuiltinsNV"
4107   Ветка CapabilityFragmentShaderPixelInterlockEXT
4107     Возвращает "FragmentShaderPixelInterlockEXT"
4108   Ветка CapabilityDemoteToHelperInvocation
4108     Возвращает "DemoteToHelperInvocation"
4109   Ветка CapabilityDisplacementMicromapNV
4109     Возвращает "DisplacementMicromapNV"
4110   Ветка CapabilityRayTracingOpacityMicromapEXT
4110     Возвращает "RayTracingOpacityMicromapEXT"
4111   Ветка CapabilityShaderInvocationReorderNV
4111     Возвращает "ShaderInvocationReorderNV"
4112   Ветка CapabilityBindlessTextureNV
4112     Возвращает "BindlessTextureNV"
4113   Ветка CapabilityRayQueryPositionFetchKHR
4113     Возвращает "RayQueryPositionFetchKHR"
4114   Ветка CapabilityCooperativeVectorNV
4114     Возвращает "CooperativeVectorNV"
4115   Ветка CapabilityAtomicFloat16VectorNV
4115     Возвращает "AtomicFloat16VectorNV"
4116   Ветка CapabilityRayTracingDisplacementMicromapNV
4116     Возвращает "RayTracingDisplacementMicromapNV"
4117   Ветка CapabilityRawAccessChainsNV
4117     Возвращает "RawAccessChainsNV"
4118   Ветка CapabilityRayTracingSpheresGeometryNV
4118     Возвращает "RayTracingSpheresGeometryNV"
4119   Ветка CapabilityRayTracingLinearSweptSpheresGeometryNV
4119     Возвращает "RayTracingLinearSweptSpheresGeometryNV"
4120   Ветка CapabilityCooperativeMatrixReductionsNV
4120     Возвращает "CooperativeMatrixReductionsNV"
4121   Ветка CapabilityCooperativeMatrixConversionsNV
4121     Возвращает "CooperativeMatrixConversionsNV"
4122   Ветка CapabilityCooperativeMatrixPerElementOperationsNV
4122     Возвращает "CooperativeMatrixPerElementOperationsNV"
4123   Ветка CapabilityCooperativeMatrixTensorAddressingNV
4123     Возвращает "CooperativeMatrixTensorAddressingNV"
4124   Ветка CapabilityCooperativeMatrixBlockLoadsNV
4124     Возвращает "CooperativeMatrixBlockLoadsNV"
4125   Ветка CapabilityCooperativeVectorTrainingNV
4125     Возвращает "CooperativeVectorTrainingNV"
4126   Ветка CapabilityRayTracingClusterAccelerationStructureNV
4126     Возвращает "RayTracingClusterAccelerationStructureNV"
4127   Ветка CapabilityTensorAddressingNV
4127     Возвращает "TensorAddressingNV"
4128   Ветка CapabilitySubgroupShuffleINTEL
4128     Возвращает "SubgroupShuffleINTEL"
4129   Ветка CapabilitySubgroupBufferBlockIOINTEL
4129     Возвращает "SubgroupBufferBlockIOINTEL"
4130   Ветка CapabilitySubgroupImageBlockIOINTEL
4130     Возвращает "SubgroupImageBlockIOINTEL"
4131   Ветка CapabilitySubgroupImageMediaBlockIOINTEL
4131     Возвращает "SubgroupImageMediaBlockIOINTEL"
4132   Ветка CapabilityRoundToInfinityINTEL
4132     Возвращает "RoundToInfinityINTEL"
4133   Ветка CapabilityFloatingPointModeINTEL
4133     Возвращает "FloatingPointModeINTEL"
4134   Ветка CapabilityIntegerFunctions2INTEL
4134     Возвращает "IntegerFunctions2INTEL"
4135   Ветка CapabilityFunctionPointersINTEL
4135     Возвращает "FunctionPointersINTEL"
4136   Ветка CapabilityIndirectReferencesINTEL
4136     Возвращает "IndirectReferencesINTEL"
4137   Ветка CapabilityAsmINTEL
4137     Возвращает "AsmINTEL"
4138   Ветка CapabilityAtomicFloat32MinMaxEXT
4138     Возвращает "AtomicFloat32MinMaxEXT"
4139   Ветка CapabilityAtomicFloat64MinMaxEXT
4139     Возвращает "AtomicFloat64MinMaxEXT"
4140   Ветка CapabilityAtomicFloat16MinMaxEXT
4140     Возвращает "AtomicFloat16MinMaxEXT"
4141   Ветка CapabilityVectorComputeINTEL
4141     Возвращает "VectorComputeINTEL"
4142   Ветка CapabilityVectorAnyINTEL
4142     Возвращает "VectorAnyINTEL"
4143   Ветка CapabilityExpectAssumeKHR
4143     Возвращает "ExpectAssumeKHR"
4144   Ветка CapabilitySubgroupAvcMotionEstimationINTEL
4144     Возвращает "SubgroupAvcMotionEstimationINTEL"
4145   Ветка CapabilitySubgroupAvcMotionEstimationIntraINTEL
4145     Возвращает "SubgroupAvcMotionEstimationIntraINTEL"
4146   Ветка CapabilitySubgroupAvcMotionEstimationChromaINTEL
4146     Возвращает "SubgroupAvcMotionEstimationChromaINTEL"
4147   Ветка CapabilityVariableLengthArrayINTEL
4147     Возвращает "VariableLengthArrayINTEL"
4148   Ветка CapabilityFunctionFloatControlINTEL
4148     Возвращает "FunctionFloatControlINTEL"
4149   Ветка CapabilityFPGAMemoryAttributesINTEL
4149     Возвращает "FPGAMemoryAttributesINTEL"
4150   Ветка CapabilityFPFastMathModeINTEL
4150     Возвращает "FPFastMathModeINTEL"
4151   Ветка CapabilityArbitraryPrecisionIntegersINTEL
4151     Возвращает "ArbitraryPrecisionIntegersINTEL"
4152   Ветка CapabilityArbitraryPrecisionFloatingPointINTEL
4152     Возвращает "ArbitraryPrecisionFloatingPointINTEL"
4153   Ветка CapabilityUnstructuredLoopControlsINTEL
4153     Возвращает "UnstructuredLoopControlsINTEL"
4154   Ветка CapabilityFPGALoopControlsINTEL
4154     Возвращает "FPGALoopControlsINTEL"
4155   Ветка CapabilityKernelAttributesINTEL
4155     Возвращает "KernelAttributesINTEL"
4156   Ветка CapabilityFPGAKernelAttributesINTEL
4156     Возвращает "FPGAKernelAttributesINTEL"
4157   Ветка CapabilityFPGAMemoryAccessesINTEL
4157     Возвращает "FPGAMemoryAccessesINTEL"
4158   Ветка CapabilityFPGAClusterAttributesINTEL
4158     Возвращает "FPGAClusterAttributesINTEL"
4159   Ветка CapabilityLoopFuseINTEL
4159     Возвращает "LoopFuseINTEL"
4160   Ветка CapabilityFPGADSPControlINTEL
4160     Возвращает "FPGADSPControlINTEL"
4161   Ветка CapabilityMemoryAccessAliasingINTEL
4161     Возвращает "MemoryAccessAliasingINTEL"
4162   Ветка CapabilityFPGAInvocationPipeliningAttributesINTEL
4162     Возвращает "FPGAInvocationPipeliningAttributesINTEL"
4163   Ветка CapabilityFPGABufferLocationINTEL
4163     Возвращает "FPGABufferLocationINTEL"
4164   Ветка CapabilityArbitraryPrecisionFixedPointINTEL
4164     Возвращает "ArbitraryPrecisionFixedPointINTEL"
4165   Ветка CapabilityUSMStorageClassesINTEL
4165     Возвращает "USMStorageClassesINTEL"
4166   Ветка CapabilityRuntimeAlignedAttributeINTEL
4166     Возвращает "RuntimeAlignedAttributeINTEL"
4167   Ветка CapabilityIOPipesINTEL
4167     Возвращает "IOPipesINTEL"
4168   Ветка CapabilityBlockingPipesINTEL
4168     Возвращает "BlockingPipesINTEL"
4169   Ветка CapabilityFPGARegINTEL
4169     Возвращает "FPGARegINTEL"
4170   Ветка CapabilityDotProductInputAll
4170     Возвращает "DotProductInputAll"
4171   Ветка CapabilityDotProductInput4x8Bit
4171     Возвращает "DotProductInput4x8Bit"
4172   Ветка CapabilityDotProductInput4x8BitPacked
4172     Возвращает "DotProductInput4x8BitPacked"
4173   Ветка CapabilityDotProduct
4173     Возвращает "DotProduct"
4174   Ветка CapabilityRayCullMaskKHR
4174     Возвращает "RayCullMaskKHR"
4175   Ветка CapabilityCooperativeMatrixKHR
4175     Возвращает "CooperativeMatrixKHR"
4176   Ветка CapabilityReplicatedCompositesEXT
4176     Возвращает "ReplicatedCompositesEXT"
4177   Ветка CapabilityBitInstructions
4177     Возвращает "BitInstructions"
4178   Ветка CapabilityGroupNonUniformRotateKHR
4178     Возвращает "GroupNonUniformRotateKHR"
4179   Ветка CapabilityFloatControls2
4179     Возвращает "FloatControls2"
4180   Ветка CapabilityAtomicFloat32AddEXT
4180     Возвращает "AtomicFloat32AddEXT"
4181   Ветка CapabilityAtomicFloat64AddEXT
4181     Возвращает "AtomicFloat64AddEXT"
4182   Ветка CapabilityLongCompositesINTEL
4182     Возвращает "LongCompositesINTEL"
4183   Ветка CapabilityOptNoneEXT
4183     Возвращает "OptNoneEXT"
4184   Ветка CapabilityAtomicFloat16AddEXT
4184     Возвращает "AtomicFloat16AddEXT"
4185   Ветка CapabilityDebugInfoModuleINTEL
4185     Возвращает "DebugInfoModuleINTEL"
4186   Ветка CapabilityBFloat16ConversionINTEL
4186     Возвращает "BFloat16ConversionINTEL"
4187   Ветка CapabilitySplitBarrierINTEL
4187     Возвращает "SplitBarrierINTEL"
4188   Ветка CapabilityArithmeticFenceEXT
4188     Возвращает "ArithmeticFenceEXT"
4189   Ветка CapabilityFPGAClusterAttributesV2INTEL
4189     Возвращает "FPGAClusterAttributesV2INTEL"
4190   Ветка CapabilityFPGAKernelAttributesv2INTEL
4190     Возвращает "FPGAKernelAttributesv2INTEL"
4191   Ветка CapabilityTaskSequenceINTEL
4191     Возвращает "TaskSequenceINTEL"
4192   Ветка CapabilityFPMaxErrorINTEL
4192     Возвращает "FPMaxErrorINTEL"
4193   Ветка CapabilityFPGALatencyControlINTEL
4193     Возвращает "FPGALatencyControlINTEL"
4194   Ветка CapabilityFPGAArgumentInterfacesINTEL
4194     Возвращает "FPGAArgumentInterfacesINTEL"
4195   Ветка CapabilityGlobalVariableHostAccessINTEL
4195     Возвращает "GlobalVariableHostAccessINTEL"
4196   Ветка CapabilityGlobalVariableFPGADecorationsINTEL
4196     Возвращает "GlobalVariableFPGADecorationsINTEL"
4197   Ветка CapabilitySubgroupBufferPrefetchINTEL
4197     Возвращает "SubgroupBufferPrefetchINTEL"
4198   Ветка CapabilitySubgroup2DBlockIOINTEL
4198     Возвращает "Subgroup2DBlockIOINTEL"
4199   Ветка CapabilitySubgroup2DBlockTransformINTEL
4199     Возвращает "Subgroup2DBlockTransformINTEL"
4200   Ветка CapabilitySubgroup2DBlockTransposeINTEL
4200     Возвращает "Subgroup2DBlockTransposeINTEL"
4201   Ветка CapabilitySubgroupMatrixMultiplyAccumulateINTEL
4201     Возвращает "SubgroupMatrixMultiplyAccumulateINTEL"
4202   Ветка CapabilityTernaryBitwiseFunctionINTEL
4202     Возвращает "TernaryBitwiseFunctionINTEL"
4203   Ветка CapabilityGroupUniformArithmeticKHR
4203     Возвращает "GroupUniformArithmeticKHR"
4204   Ветка CapabilityTensorFloat32RoundingINTEL
4204     Возвращает "TensorFloat32RoundingINTEL"
4205   Ветка CapabilityMaskedGatherScatterINTEL
4205     Возвращает "MaskedGatherScatterINTEL"
4206   Ветка CapabilityCacheControlsINTEL
4206     Возвращает "CacheControlsINTEL"
4207   Ветка CapabilityRegisterLimitsINTEL
4207     Возвращает "RegisterLimitsINTEL"
4208   Ветка CapabilityBindlessImagesINTEL
4208     Возвращает "BindlessImagesINTEL"
4209   Ветка default
4209     Возвращает "Unknown"
```

