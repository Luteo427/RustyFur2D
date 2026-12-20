# Записи 730001–731000

[По модулям](README.md) · [Предыдущий том](symbols-0730.md) · [Следующий том](symbols-0732.md)

<a id="sym-730001"></a>

## FRigVMByteCode::GetCallstackHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1678 · prototype

```
UE_API uint32 FRigVMByteCode::GetCallstackHash(const TArray<TWeakObjectPtr<UObject>> & InCallstack)
```

[Разбор связанной реализации](symbols-0728.md#sym-727625)

Комментарий исходника

```
computes a hash for a given callstack
```

<a id="sym-730002"></a>

## FRigVMByteCode::GetCallstackHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1679 · prototype

```
UE_API uint32 FRigVMByteCode::GetCallstackHash(const TArrayView<TWeakObjectPtr<UObject> const> & InCallstack)
```

[Разбор связанной реализации](symbols-0728.md#sym-727626)

<a id="sym-730003"></a>

## FRigVMByteCode::GetInputOperands

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1682 · function

```
FRigVMOperandArray FRigVMByteCode::GetInputOperands(int32 InInstructionIndex) const
```

AST · строки 1682–1692

```
1684 Если (InputOperandsPerInstruction.IsValidIndex(InInstructionIndex))
1686   Если (InputOperandsPerInstruction[InInstructionIndex].Num() > 0)
1688     Возвращает FRigVMOperandArray(const_cast<FRigVMOperand*>(InputOperandsPerInstruction[InInstructionIndex].GetData()), InputOperandsPerInstruction[InInstructionIndex].Num())
1691 Возвращает FRigVMOperandArray()
```

<a id="sym-730004"></a>

## FRigVMByteCode::GetOutputOperands

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1695 · function

```
FRigVMOperandArray FRigVMByteCode::GetOutputOperands(int32 InInstructionIndex) const
```

AST · строки 1695–1705

```
1697 Если (OutputOperandsPerInstruction.IsValidIndex(InInstructionIndex))
1699   Если (OutputOperandsPerInstruction[InInstructionIndex].Num() > 0)
1701     Возвращает FRigVMOperandArray(const_cast<FRigVMOperand*>(OutputOperandsPerInstruction[InInstructionIndex].GetData()), OutputOperandsPerInstruction[InInstructionIndex].Num())
1704 Возвращает FRigVMOperandArray()
```

<a id="sym-730005"></a>

## FRigVMByteCode::SetOperandsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1707 · prototype

```
UE_API void FRigVMByteCode::SetOperandsForInstruction(const FRigVMInstruction & InInstruction,const FRigVMOperandArray & InputOperands,const FRigVMOperandArray & OutputOperands)
```

[Разбор связанной реализации](symbols-0728.md#sym-727627)

<a id="sym-730006"></a>

## FRigVMByteCode::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1712 · prototype

```
UE_API TMap<int32,TArray<FRigVMTraitScope>> FRigVMByteCode::GetTraits(FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,const UScriptStruct * InScriptStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727628)

Комментарий исходника

```
returns the traits for the provided memory
```

<a id="sym-730007"></a>

## FRigVMByteCode::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1715 · prototype

```
UE_API TMap<int32,TArray<FRigVMTraitScope>> FRigVMByteCode::GetTraits(FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles,const UScriptStruct * InScriptStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727629)

Комментарий исходника

```
returns the traits for the provided memory and any additional memory handles
```

<a id="sym-730008"></a>

## FRigVMByteCode::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1719 · function

```
TMap<int32,TArray<FRigVMTraitScope>> FRigVMByteCode::GetTraits(FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory) const
```

AST · строки 1719–1722

```
1721 Возвращает GetTraits(InLiteralMemory, InWorkMemory, T::StaticStruct())
```

<a id="sym-730009"></a>

## FRigVMByteCode::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1726 · function

```
TMap<int32,TArray<FRigVMTraitScope>> FRigVMByteCode::GetTraits(FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles) const
```

AST · строки 1726–1729

```
1728 Возвращает GetTraits(InLiteralMemory, InWorkMemory, OutAdditionalMemoryHandles, T::StaticStruct())
```

<a id="sym-730010"></a>

## FRigVMByteCode::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1732 · prototype

```
UE_API TArray<FRigVMTraitScope> FRigVMByteCode::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,const UScriptStruct * InScriptStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727630)

Комментарий исходника

```
returns the traits for the provided memory for a single instruction
```

<a id="sym-730011"></a>

## FRigVMByteCode::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1735 · prototype

```
UE_API TArray<FRigVMTraitScope> FRigVMByteCode::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles,const UScriptStruct * InScriptStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727631)

Комментарий исходника

```
returns the traits for the provided memory for a single instruction and any additional memory handles
```

<a id="sym-730012"></a>

## FRigVMByteCode::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1739 · function

```
TArray<FRigVMTraitScope> FRigVMByteCode::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory) const
```

AST · строки 1739–1742

```
1741 Возвращает GetTraitsForInstruction(InInstruction, InLiteralMemory, InWorkMemory, T::StaticStruct())
```

<a id="sym-730013"></a>

## FRigVMByteCode::GetTraitsForInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1746 · function

```
TArray<FRigVMTraitScope> FRigVMByteCode::GetTraitsForInstruction(const FRigVMInstruction & InInstruction,FRigVMMemoryStorageStruct & InLiteralMemory,FRigVMMemoryStorageStruct & InWorkMemory,TArray<FRigVMMemoryHandle> & OutAdditionalMemoryHandles) const
```

AST · строки 1746–1749

```
1748 Возвращает GetTraitsForInstruction(InInstruction, InLiteralMemory, InWorkMemory, T::StaticStruct(), OutAdditionalMemoryHandles)
```

<a id="sym-730014"></a>

## FRigVMByteCode::AddOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1754 · function

```
int32 FRigVMByteCode::AddOp(const OpType & InOp)
```

AST · строки 1754–1768

```
1756 Вызывает check( (InOp.OpCode > ERigVMOpCode::Execute_64_Operands) && //!(InOp.OpCode >= ERigVMOpCode::ArrayReset && InOp.OpCode <= ERigVMOpCode::ArrayReverse) && (InOp.OpCode < ERigVMOpCode::Invalid) )
1762 Объявляет — const int32 ByteIndex = ByteCode.AddZeroed(sizeof(OpType));
1763 Объявляет — uint8* Pointer = &ByteCode[ByteIndex];
1764 Вызывает FMemory::Memcpy(Pointer, &InOp, sizeof(OpType))
1765 Вызывает InOp.ZeroPaddedMemoryIfNeeded(reinterpret_cast<OpType*>(Pointer))
1766 Операция — NumInstructions++
1767 Возвращает ByteIndex
```

<a id="sym-730015"></a>

## FRigVMByteCode::AlignByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1770 · prototype

```
UE_API void FRigVMByteCode::AlignByteCode()
```

[Разбор связанной реализации](symbols-0728.md#sym-727612)

<a id="sym-730016"></a>

## FRigVMByteCode::SetSubject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1796 · prototype

```
UE_API void FRigVMByteCode::SetSubject(int32 InInstructionIndex,const FString & InCallPath,const TArray<TWeakObjectPtr<UObject>> & InCallstack)
```

[Разбор связанной реализации](symbols-0728.md#sym-727621)

<a id="sym-730017"></a>

## FRigVMByteCode::AddInstructionForSubject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1797 · prototype

```
UE_API void FRigVMByteCode::AddInstructionForSubject(UObject * InSubject,int32 InInstructionIndex)
```

[Разбор связанной реализации](symbols-0728.md#sym-727622)

<a id="sym-730018"></a>

## FRigVMByteCode::GetBranchInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMByteCode.h, строка 1820 · prototype

```
UE_API const FRigVMBranchInfo * FRigVMByteCode::GetBranchInfo(const FRigVMBranchInfoKey & InBranchInfoKey) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727632)

<a id="sym-730019"></a>

## FRigVMStepCondition::FRigVMStepCondition

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 51 · function

```
FRigVMStepCondition::FRigVMStepCondition()
```

AST · строки 51–57

```
52 Инициализирует — : Mode(ERigVMStepMode::None) , OriginInstruction(INDEX_NONE) , TargetInstruction(INDEX_NONE) , bHasPassedOrigin(false)
56 Пустое тело функции.
```

<a id="sym-730020"></a>

## FRigVMStepCondition::ToString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 70 · function

```
FString FRigVMStepCondition::ToString() const
```

AST · строки 70–104

```
72 Объявляет — static const TCHAR* ModeNames[] = { TEXT("None"), TEXT("Stopped"), TEXT("Forward"), TEXT("Into"), TEXT("Out"), TEXT("RunTo") };
81 Объявляет — FString CallstackPathStr = TEXT("[");
82 Цикл — for (int32 i = 0; i < OriginCallstackPath.Num(); i++)
84   Если (i > 0)
84     Обновляет CallstackPathStr операцией += с TEXT(", ")
85   Обновляет CallstackPathStr операцией += с FString::Printf(TEXT("%d"), OriginCallstackPath[i])
87 Обновляет CallstackPathStr операцией += с TEXT("]")
89 Объявляет — FString IterationPathStr = TEXT("[");
90 Цикл — for (int32 i = 0; i < OriginIterationPath.Num(); i++)
92   Если (i > 0)
92     Обновляет IterationPathStr операцией += с TEXT(", ")
93   Обновляет IterationPathStr операцией += с FString::Printf(TEXT("%d"), OriginIterationPath[i])
95 Обновляет IterationPathStr операцией += с TEXT("]")
97 Возвращает FString::Printf(TEXT("Mode=%s, OriginInstr=%d, TargetInstr=%d, PassedOrigin=%d, Callstack=%s, IterPath=%s"), ModeNames[static_cast<uint8>(Mode)], OriginInstruction, TargetInstruction, bHasPassedOrigin ? 1 : 0, *CallstackPathStr, *IterationPathStr)
```

<a id="sym-730021"></a>

## FRigVMDebugInfo::FRigVMDebugInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 112 · function

```
FRigVMDebugInfo::FRigVMDebugInfo()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-730022"></a>

## FRigVMDebugInfo::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 116 · function

```
void FRigVMDebugInfo::Reset()
```

AST · строки 116–119

```
118 Записывает в StepCondition значение FRigVMStepCondition()
```

<a id="sym-730023"></a>

## FRigVMDebugInfo::IsActive

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 121 · function

```
bool FRigVMDebugInfo::IsActive() const
```

Результат определяет оператор != для левого операнда StepCondition.Mode и правого операнда ERigVMStepMode::None.

AST · строки 121–124

```
123 Возвращает StepCondition.Mode != ERigVMStepMode::None
```

<a id="sym-730024"></a>

## FRigVMDebugInfo::ShouldStop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 126 · prototype

```
UE_API bool FRigVMDebugInfo::ShouldStop(const FRigVMExtendedExecuteContext & Context,int32 CurrentInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727633)

<a id="sym-730025"></a>

## FRigVMDebugInfo::StepForward

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 128 · function

```
void FRigVMDebugInfo::StepForward()
```

Выполняет присваивание StepCondition.Mode из ERigVMStepMode::Forward. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в StepCondition.Mode значение ERigVMStepMode::Forward
```

<a id="sym-730026"></a>

## FRigVMDebugInfo::StepInto

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 133 · function

```
void FRigVMDebugInfo::StepInto()
```

Выполняет присваивание StepCondition.Mode из ERigVMStepMode::Into. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в StepCondition.Mode значение ERigVMStepMode::Into
```

<a id="sym-730027"></a>

## FRigVMDebugInfo::StepOut

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 138 · function

```
void FRigVMDebugInfo::StepOut()
```

Выполняет присваивание StepCondition.Mode из ERigVMStepMode::Out. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в StepCondition.Mode значение ERigVMStepMode::Out
```

<a id="sym-730028"></a>

## FRigVMDebugInfo::RunToInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 143 · function

```
void FRigVMDebugInfo::RunToInstruction(int32 Instruction)
```

AST · строки 143–147

```
145 Записывает в StepCondition.Mode значение ERigVMStepMode::RunTo
146 Записывает в StepCondition.TargetInstruction значение Instruction
```

<a id="sym-730029"></a>

## FRigVMDebugInfo::BeginExecution

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 149 · function

```
void FRigVMDebugInfo::BeginExecution()
```

Выполняет присваивание StepCondition.bHasPassedOrigin из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в StepCondition.bHasPassedOrigin значение false
```

<a id="sym-730030"></a>

## FRigVMDebugInfo::GetStepCondition

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 154 · function

```
const FRigVMStepCondition & FRigVMDebugInfo::GetStepCondition() const
```

Границы Ctags · строки 154–157

```
156 Возвращает StepCondition
```

<a id="sym-730031"></a>

## FRigVMDebugInfo::SetStepCondition

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 159 · function

```
void FRigVMDebugInfo::SetStepCondition(const FRigVMStepCondition & InStepCondition)
```

Выполняет присваивание StepCondition из InStepCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в StepCondition значение InStepCondition
```

<a id="sym-730032"></a>

## FRigVMDebugInfo::DECLARE_EVENT_ThreeParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 164 · prototype

```
FRigVMDebugInfo::DECLARE_EVENT_ThreeParams(URigVM,FExecutionHaltedEvent,int32,UObject *,const FName &)
```

Явное объявление · строки 164–164

```
Объявляет событие. Аргументы объявления — (URigVM,FExecutionHaltedEvent,int32,UObject *,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-730033"></a>

## FRigVMDebugInfo::ExecutionHalted

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 165 · function

```
FExecutionHaltedEvent & FRigVMDebugInfo::ExecutionHalted()
```

Границы Ctags · строки 165–168

```
167 Возвращает OnExecutionHalted
```

<a id="sym-730034"></a>

## FRigVMDebugInfo::TransitionToStopped

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 171 · prototype

```
UE_API void FRigVMDebugInfo::TransitionToStopped(const FRigVMExtendedExecuteContext & Context,int32 CurrentInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727634)

<a id="sym-730035"></a>

## FRigVMDebugInfo::CaptureCallstackPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 172 · prototype

```
UE_API void FRigVMDebugInfo::CaptureCallstackPath(const FRigVMExtendedExecuteContext & Context,TArray<int32,TInlineAllocator<16>> & OutPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727635)

<a id="sym-730036"></a>

## FRigVMDebugInfo::CompareCallstackPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 173 · prototype

```
UE_API int32 FRigVMDebugInfo::CompareCallstackPath(const FRigVMExtendedExecuteContext & Context,const TArray<int32,TInlineAllocator<16>> & InPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727636)

<a id="sym-730037"></a>

## FRigVMDebugInfo::CaptureIterationPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 174 · prototype

```
UE_API void FRigVMDebugInfo::CaptureIterationPath(const FRigVMExtendedExecuteContext & Context,TArray<int32,TInlineAllocator<16>> & OutPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727637)

<a id="sym-730038"></a>

## FRigVMDebugInfo::CompareIterationPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDebugInfo.h, строка 175 · prototype

```
UE_API int32 FRigVMDebugInfo::CompareIterationPath(const FRigVMExtendedExecuteContext & Context,const TArray<int32,TInlineAllocator<16>> & InPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727638)

<a id="sym-730039"></a>

## FRigVMDispatchContext::FRigVMDispatchContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 34 · function

```
FRigVMDispatchContext::FRigVMDispatchContext()
```

AST · строки 34–39

```
35 Инициализирует — : Instance() , Subject(nullptr) , StringRepresentation()
38 Пустое тело функции.
```

<a id="sym-730040"></a>

## FRigVMDispatchFactory::FRigVMDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 56 · function

```
FRigVMDispatchFactory::FRigVMDispatchFactory()
```

AST · строки 56–64

```
57 Инициализирует — : FactoryIndex(INDEX_NONE) , FactoryName(NAME_None) , FactoryScriptStruct(nullptr) , CachedTemplate(nullptr) , OwnerRegistry(nullptr)
63 Записывает в ArgumentNamesMutex значение new FCriticalSection()
```

<a id="sym-730041"></a>

## FRigVMDispatchFactory::~FRigVMDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 66 · function

```
FRigVMDispatchFactory::~FRigVMDispatchFactory()
```

AST · строки 66–69

```
68 Операция — delete ArgumentNamesMutex
```

<a id="sym-730042"></a>

## FRigVMDispatchFactory::GetFactoryIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 72 · function

```
int32 FRigVMDispatchFactory::GetFactoryIndex() const
```

AST · строки 72–72

```
72 Возвращает FactoryIndex
```

<a id="sym-730043"></a>

## FRigVMDispatchFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 75 · prototype

```
FName FRigVMDispatchFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727646)

Комментарий исходника

```
returns the name of this factory
```

<a id="sym-730044"></a>

## FRigVMDispatchFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 78 · prototype

```
FName FRigVMDispatchFactory::GetFactoryName(const UScriptStruct * InFactoryStruct)
```

[Разбор связанной реализации](symbols-0728.md#sym-727647)

Комментарий исходника

```
returns the name of the factory given the factory's struct
```

<a id="sym-730045"></a>

## FRigVMDispatchFactory::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 81 · function

```
UScriptStruct * FRigVMDispatchFactory::GetScriptStruct() const
```

AST · строки 81–81

```
81 Возвращает FactoryScriptStruct
```

<a id="sym-730046"></a>

## FRigVMDispatchFactory::GetOwnerRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 84 · function

```
const FRigVMRegistry_NoLock * FRigVMDispatchFactory::GetOwnerRegistry() const
```

AST · строки 84–84

```
84 Возвращает OwnerRegistry
```

<a id="sym-730047"></a>

## FRigVMDispatchFactory::SupportsRenaming

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 87 · function

```
bool FRigVMDispatchFactory::SupportsRenaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-730048"></a>

## FRigVMDispatchFactory::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 92 · function

```
FString FRigVMDispatchFactory::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

AST · строки 92–92

```
92 Возвращает GetScriptStruct()->GetDisplayNameText().ToString()
```

<a id="sym-730049"></a>

## FRigVMDispatchFactory::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 95 · prototype

```
FLinearColor FRigVMDispatchFactory::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727651)

Комментарий исходника

```
returns the color of the node for a given type set.
```

<a id="sym-730050"></a>

## FRigVMDispatchFactory::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 98 · prototype

```
FText FRigVMDispatchFactory::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727652)

Комментарий исходника

```
returns the tooltip for the node
```

<a id="sym-730051"></a>

## FRigVMDispatchFactory::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 101 · prototype

```
FString FRigVMDispatchFactory::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727653)

Комментарий исходника

```
returns the default value for an argument
```

<a id="sym-730052"></a>

## FRigVMDispatchFactory::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 104 · function

```
FText FRigVMDispatchFactory::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FText()
```

<a id="sym-730053"></a>

## FRigVMDispatchFactory::GetAggregateInputArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 107 · function

```
TArray<FName> FRigVMDispatchFactory::GetAggregateInputArguments() const
```

AST · строки 107–107

```
107 Возвращает TArray<FName>()
```

<a id="sym-730054"></a>

## FRigVMDispatchFactory::GetAggregateOutputArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 110 · function

```
TArray<FName> FRigVMDispatchFactory::GetAggregateOutputArguments() const
```

AST · строки 110–110

```
110 Возвращает TArray<FName>()
```

<a id="sym-730055"></a>

## FRigVMDispatchFactory::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 113 · prototype

```
FName FRigVMDispatchFactory::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727648)

Комментарий исходника

```
returns the next name to be used for an aggregate pin
```

<a id="sym-730056"></a>

## FRigVMDispatchFactory::GetDisplayNameForArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 116 · prototype

```
FName FRigVMDispatchFactory::GetDisplayNameForArgument(const FName & InArgumentName,const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727649)

Комментарий исходника

```
Returns the display name text for an argument
```

<a id="sym-730057"></a>

## FRigVMDispatchFactory::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 119 · prototype

```
FString FRigVMDispatchFactory::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727650)

Комментарий исходника

```
Returns meta data on the property of the permutations
```

<a id="sym-730058"></a>

## FRigVMDispatchFactory::HasArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 122 · function

```
bool FRigVMDispatchFactory::HasArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 122–125

```
124 Возвращает !GetArgumentMetaData(InArgumentName, InMetaDataKey).IsEmpty()
```

<a id="sym-730059"></a>

## FRigVMDispatchFactory::GetCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 128 · prototype

```
FString FRigVMDispatchFactory::GetCategory() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727654)

Комментарий исходника

```
Returns the category this factory is under
```

<a id="sym-730060"></a>

## FRigVMDispatchFactory::GetKeywords

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 131 · prototype

```
FString FRigVMDispatchFactory::GetKeywords() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727655)

Комментарий исходника

```
Returns the keywords used for looking up this factory
```

<a id="sym-730061"></a>

## FRigVMDispatchFactory::IsLazyInputArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 134 · prototype

```
bool FRigVMDispatchFactory::IsLazyInputArgument(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727656)

Комментарий исходника

```
Returns true if the argument is lazy
```

<a id="sym-730062"></a>

## FRigVMDispatchFactory::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 141 · prototype

```
FName FRigVMDispatchFactory::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727657)

Комментарий исходника

```
Returns the name to use for the branch info / argument based on the operand index.
operand index count may be different than the number of arguments, since fixed size array
arguments get unrolled.
```

<a id="sym-730063"></a>

## FRigVMDispatchFactory::IsControlFlowDispatch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 145 · function

```
bool FRigVMDispatchFactory::IsControlFlowDispatch(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

AST · строки 145–145

```
145 Возвращает !GetControlFlowBlocks(InContext, InTypeMap).IsEmpty()
```

<a id="sym-730064"></a>

## FRigVMDispatchFactory::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 148 · prototype

```
const TArray<FName> & FRigVMDispatchFactory::GetControlFlowBlocks(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727658)

Комментарий исходника

```
returns the control flow blocks of this dispatch
```

<a id="sym-730065"></a>

## FRigVMDispatchFactory::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 152 · function

```
const bool FRigVMDispatchFactory::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-730066"></a>

## FRigVMDispatchFactory::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 155 · function

```
UScriptStruct * FRigVMDispatchFactory::GetExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-730067"></a>

## FRigVMDispatchFactory::SupportsExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 158 · prototype

```
bool FRigVMDispatchFactory::SupportsExecuteContextStruct(const UScriptStruct * InExecuteContextStruct) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727659)

Комментарий исходника

```
Returns truf if this factory supports a given executecontext struct
```

<a id="sym-730068"></a>

## FRigVMDispatchFactory::RegisterDependencyTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 163 · function

```
void FRigVMDispatchFactory::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-730069"></a>

## FRigVMDispatchFactory::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 166 · prototype

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatchFactory::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727663)

Комментарий исходника

```
returns the arguments of the template
```

<a id="sym-730070"></a>

## FRigVMDispatchFactory::GetExecuteArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 169 · prototype

```
TArray<FRigVMExecuteArgument> FRigVMDispatchFactory::GetExecuteArguments_NoLock(const FRigVMDispatchContext & InContext,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727664)

Комментарий исходника

```
returns the execute arguments of the template
```

<a id="sym-730071"></a>

## FRigVMDispatchFactory::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 174 · function

```
FRigVMTemplateTypeMap FRigVMDispatchFactory::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

Возвращает результат FRigVMTemplateTypeMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает FRigVMTemplateTypeMap()
```

<a id="sym-730072"></a>

## FRigVMDispatchFactory::GetPermutationsFromArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 177 · function

```
bool FRigVMDispatchFactory::GetPermutationsFromArgumentType(const FName & InArgumentName,const TRigVMTypeIndex & InTypeIndex,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & OutPermutations,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 177–186

```
179 Объявляет — FRigVMTemplateTypeMap Permutation = OnNewArgumentType(InArgumentName, InTypeIndex, InRegistry);
180 Если (!Permutation.IsEmpty())
182   Вызывает OutPermutations.Add(Permutation)
183   Возвращает true
185 Возвращает false
```

<a id="sym-730073"></a>

## FRigVMDispatchFactory::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 189 · function

```
FRigVMStructUpgradeInfo FRigVMDispatchFactory::GetUpgradeInfo(const FRigVMTemplateTypeMap & InTypes,const FRigVMDispatchContext & InContext) const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-730074"></a>

## FRigVMDispatchFactory::GetOrCreateDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 192 · prototype

```
FRigVMFunctionPtr FRigVMDispatchFactory::GetOrCreateDispatchFunction(const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727666)

Комментарий исходника

```
returns the dispatch function for a given type set
```

<a id="sym-730075"></a>

## FRigVMDispatchFactory::GetTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 195 · prototype

```
const FRigVMTemplate * FRigVMDispatchFactory::GetTemplate() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727679)

Комментарий исходника

```
builds and returns the template
```

<a id="sym-730076"></a>

## FRigVMDispatchFactory::GetTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 198 · prototype

```
const FRigVMTemplate * FRigVMDispatchFactory::GetTemplate_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727680)

Комментарий исходника

```
builds and returns the template
```

<a id="sym-730077"></a>

## FRigVMDispatchFactory::GetTemplateNotation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 201 · prototype

```
FName FRigVMDispatchFactory::GetTemplateNotation() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727683)

Комментарий исходника

```
returns the name of the factory template
```

<a id="sym-730078"></a>

## FRigVMDispatchFactory::GetTemplateNotation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 202 · prototype

```
FName FRigVMDispatchFactory::GetTemplateNotation_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727684)

<a id="sym-730079"></a>

## FRigVMDispatchFactory::GetPermutationName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 205 · prototype

```
FString FRigVMDispatchFactory::GetPermutationName(const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727672)

Комментарий исходника

```
returns the name of the permutation for a given set of types
```

<a id="sym-730080"></a>

## FRigVMDispatchFactory::GetPermutationName_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 206 · prototype

```
FString FRigVMDispatchFactory::GetPermutationName_NoLock(const FRigVMTemplateTypeMap & InTypes,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727673)

<a id="sym-730081"></a>

## FRigVMDispatchFactory::IsSingleton

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 209 · function

```
bool FRigVMDispatchFactory::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-730082"></a>

## FRigVMDispatchFactory::CreateTemplateForArgumentInfos_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 214 · prototype

```
const FRigVMTemplate * FRigVMDispatchFactory::CreateTemplateForArgumentInfos_NoLock(const TArray<FRigVMTemplateArgumentInfo> & InArguments,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0728.md#sym-727667)

Комментарий исходника

```
creates the template based on existing argument infos
```

<a id="sym-730083"></a>

## FRigVMDispatchFactory::GetOrCreateDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 217 · prototype

```
FRigVMFunctionPtr FRigVMDispatchFactory::GetOrCreateDispatchFunction_NoLock(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727669)

Комментарий исходника

```
returns the dispatch function for a given type set
```

<a id="sym-730084"></a>

## FRigVMDispatchFactory::BuildArgumentListFromPrimaryArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 220 · prototype

```
TArray<FRigVMTemplateArgumentInfo> FRigVMDispatchFactory::BuildArgumentListFromPrimaryArgument(const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FName & InPrimaryArgumentName,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727674)

Комментарий исходника

```
for each type defined in the primary argument, this function will call GetPermutationsFromArgumentType to construct an array of arguments with the appropiate permutations
```

<a id="sym-730085"></a>

## FRigVMDispatchFactory::GetPermutationNameImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 223 · prototype

```
FString FRigVMDispatchFactory::GetPermutationNameImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727677)

Комментарий исходника

```
returns the name of the permutation for a given set of types
```

<a id="sym-730086"></a>

## FRigVMDispatchFactory::CreateDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 225 · prototype

```
FRigVMFunctionPtr FRigVMDispatchFactory::CreateDispatchFunction_NoLock(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727670)

<a id="sym-730087"></a>

## FRigVMDispatchFactory::GetDispatchFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 227 · function

```
FRigVMFunctionPtr FRigVMDispatchFactory::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 227–227

```
227 Возвращает nullptr
```

<a id="sym-730088"></a>

## FRigVMDispatchFactory::CreateDispatchPredicates_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 229 · prototype

```
TArray<FRigVMFunction> FRigVMDispatchFactory::CreateDispatchPredicates_NoLock(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727671)

<a id="sym-730089"></a>

## FRigVMDispatchFactory::GetDispatchPredicatesImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 231 · function

```
TArray<FRigVMFunction> FRigVMDispatchFactory::GetDispatchPredicatesImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 231–231

```
231 Возвращает TArray<FRigVMFunction>()
```

<a id="sym-730090"></a>

## FRigVMDispatchFactory::GetExecuteArguments_Impl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 233 · prototype

```
const TArray<FRigVMExecuteArgument> & FRigVMDispatchFactory::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727665)

<a id="sym-730091"></a>

## FRigVMDispatchFactory::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 235 · prototype

```
bool FRigVMDispatchFactory::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FProperty * InSourceProperty,const uint8 * InSourcePtr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727678)

<a id="sym-730092"></a>

## FRigVMDispatchFactory::GetDefaultValueForStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 245 · function

```
FString FRigVMDispatchFactory::GetDefaultValueForStruct(const T & InValue)
```

AST · строки 245–253

```
247 Объявляет — static FString ValueString;
248 Если (ValueString.IsEmpty())
250   Вызывает TBaseStructure<T>::Get()->ExportText(ValueString, &InValue, &InValue, nullptr, PPF_None, nullptr)
252 Возвращает ValueString
```

<a id="sym-730093"></a>

## FRigVMDispatchFactory::GetDefaultValueForStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 259 · function

```
FString FRigVMDispatchFactory::GetDefaultValueForStruct(const T & InValue)
```

AST · строки 259–267

```
261 Объявляет — static FString ValueString;
262 Если (ValueString.IsEmpty())
264   Вызывает T::StaticStruct()->ExportText(ValueString, &InValue, &InValue, nullptr, PPF_None, nullptr)
266 Возвращает ValueString
```

<a id="sym-730094"></a>

## FRigVMDispatchFactory::CheckArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 270 · function

```
bool FRigVMDispatchFactory::CheckArgumentType(bool bCondition,const FName & InArgumentName) const
```

AST с фрагментами · строки 270–277

```
272 Если (!bCondition)
274   Вызывает UE_LOGF(LogRigVM, Error, "Fatal: '%ls' Argument '%ls' has incorrect type.", *GetFactoryName().ToString(), *InArgumentName.ToString())
276 Возвращает bCondition
```

<a id="sym-730095"></a>

## FRigVMDispatchFactory::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 281 · prototype

```
const TArray<FName> & FRigVMDispatchFactory::GetControlFlowBlocks_Impl(const FRigVMDispatchContext & InContext,const FRigVMTemplateTypeMap & InTypeMap) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727660)

<a id="sym-730096"></a>

## FRigVMDispatchFactory::UpdateArgumentNameCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 287 · prototype

```
const TArray<FName> * FRigVMDispatchFactory::UpdateArgumentNameCache(int32 InNumberOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727661)

<a id="sym-730097"></a>

## FRigVMDispatchFactory::UpdateArgumentNameCache_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDispatchFactory.h, строка 288 · prototype

```
const TArray<FName> * FRigVMDispatchFactory::UpdateArgumentNameCache_NoLock(int32 InNumberOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727662)

<a id="sym-730098"></a>

## FRigVMDrawContainer::~FRigVMDrawContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 13 · prototype

```
FRigVMDrawContainer::~FRigVMDrawContainer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730099"></a>

## FRigVMDrawContainer::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 15 · function

```
int32 FRigVMDrawContainer::Num() const
```

Возвращает результат Instructions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает Instructions.Num()
```

<a id="sym-730100"></a>

## FRigVMDrawContainer::GetIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 16 · prototype

```
int32 FRigVMDrawContainer::GetIndex(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727685)

<a id="sym-730101"></a>

## FRigVMDrawContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 17 · function

```
const FRigVMDrawInstruction & FRigVMDrawContainer::operator [](int32 InIndex) const
```

Возвращает результат индексирования Instructions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Instructions.

Границы Ctags · строки 17–17

```
17 Возвращает Instructions[InIndex]
```

<a id="sym-730102"></a>

## FRigVMDrawContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 18 · function

```
FRigVMDrawInstruction & FRigVMDrawContainer::operator [](int32 InIndex)
```

Возвращает результат индексирования Instructions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Instructions.

Границы Ctags · строки 18–18

```
18 Возвращает Instructions[InIndex]
```

<a id="sym-730103"></a>

## FRigVMDrawContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 19 · function

```
const FRigVMDrawInstruction & FRigVMDrawContainer::operator [](const FName & InName) const
```

Границы Ctags · строки 19–19

```
19 Возвращает Instructions[GetIndex(InName)]
```

<a id="sym-730104"></a>

## FRigVMDrawContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 20 · function

```
FRigVMDrawInstruction & FRigVMDrawContainer::operator [](const FName & InName)
```

Границы Ctags · строки 20–20

```
20 Возвращает Instructions[GetIndex(InName)]
```

<a id="sym-730105"></a>

## FRigVMDrawContainer::begin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 22 · function

```
TArray<FRigVMDrawInstruction>::RangedForIteratorType FRigVMDrawContainer::begin()
```

Возвращает результат Instructions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Instructions.begin()
```

<a id="sym-730106"></a>

## FRigVMDrawContainer::begin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 23 · function

```
TArray<FRigVMDrawInstruction>::RangedForConstIteratorType FRigVMDrawContainer::begin() const
```

Возвращает результат Instructions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Instructions.begin()
```

<a id="sym-730107"></a>

## FRigVMDrawContainer::end

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 24 · function

```
TArray<FRigVMDrawInstruction>::RangedForIteratorType FRigVMDrawContainer::end()
```

Возвращает результат Instructions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Instructions.end()
```

<a id="sym-730108"></a>

## FRigVMDrawContainer::end

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 25 · function

```
TArray<FRigVMDrawInstruction>::RangedForConstIteratorType FRigVMDrawContainer::end() const
```

Возвращает результат Instructions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Instructions.end()
```

<a id="sym-730109"></a>

## FRigVMDrawContainer::GetAllocatedSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 27 · function

```
uint32 FRigVMDrawContainer::GetAllocatedSize() const
```

AST · строки 27–27

```
27 Возвращает static_cast<uint32>(Instructions.GetAllocatedSize())
```

<a id="sym-730110"></a>

## FRigVMDrawContainer::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawContainer.h, строка 29 · prototype

```
void FRigVMDrawContainer::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727686)

<a id="sym-730111"></a>

## FRigVMDrawInstruction::FRigVMDrawInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInstruction.h, строка 68 · prototype

```
FRigVMDrawInstruction::FRigVMDrawInstruction()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730112"></a>

## FRigVMDrawInstruction::FRigVMDrawInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInstruction.h, строка 70 · function

```
FRigVMDrawInstruction::FRigVMDrawInstruction(ERigVMDrawSettings::Primitive InPrimitiveType,const FLinearColor & InColor,float InThickness=0.f,FTransform InTransform=FTransform::Identity,ESceneDepthPriorityGroup InDepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float InLifetime=-1.f)
```

AST · строки 70–77

```
71 Инициализирует — : PrimitiveType(InPrimitiveType) , Color(InColor) , Thickness(InThickness) , Transform(InTransform) , DepthPriority(InDepthPriority) , Lifetime(InLifetime)
77 Пустое тело функции.
```

<a id="sym-730113"></a>

## FRigVMDrawInstruction::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInstruction.h, строка 79 · function

```
bool FRigVMDrawInstruction::IsValid() const
```

AST · строки 79–94

```
83 Если (PrimitiveType == ERigVMDrawSettings::DynamicMesh)
85   Возвращает MeshVerts.Num() != 0 && MeshIndices.Num() != 0 && MaterialRenderProxy != nullptr
88 Если (PrimitiveType == ERigVMDrawSettings::Text)
90   Возвращает Positions.Num() != 0 && !Text.IsEmpty()
93 Возвращает Positions.Num() != 0
```

<a id="sym-730114"></a>

## FRigVMDrawInterface::DrawInstruction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 18 · prototype

```
UE_API void FRigVMDrawInterface::DrawInstruction(const FRigVMDrawInstruction & InInstruction)
```

[Разбор связанной реализации](symbols-0728.md#sym-727687)

<a id="sym-730115"></a>

## FRigVMDrawInterface::DrawPoint

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 19 · prototype

```
UE_API void FRigVMDrawInterface::DrawPoint(const FTransform & WorldOffset,const FVector & Position,float Size,const FLinearColor & Color,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727689)

<a id="sym-730116"></a>

## FRigVMDrawInterface::DrawPoints

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 20 · prototype

```
UE_API void FRigVMDrawInterface::DrawPoints(const FTransform & WorldOffset,const TArrayView<const FVector> & Points,float Size,const FLinearColor & Color,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727690)

<a id="sym-730117"></a>

## FRigVMDrawInterface::DrawLine

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 21 · prototype

```
UE_API void FRigVMDrawInterface::DrawLine(const FTransform & WorldOffset,const FVector & LineStart,const FVector & LineEnd,const FLinearColor & Color,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727691)

<a id="sym-730118"></a>

## FRigVMDrawInterface::DrawLines

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 22 · prototype

```
UE_API void FRigVMDrawInterface::DrawLines(const FTransform & WorldOffset,const TArrayView<const FVector> & Positions,const FLinearColor & Color,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727692)

<a id="sym-730119"></a>

## FRigVMDrawInterface::DrawLineStrip

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 23 · prototype

```
UE_API void FRigVMDrawInterface::DrawLineStrip(const FTransform & WorldOffset,const TArrayView<const FVector> & Positions,const FLinearColor & Color,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727693)

<a id="sym-730120"></a>

## FRigVMDrawInterface::DrawBox

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 25 · prototype

```
UE_API void FRigVMDrawInterface::DrawBox(const FTransform & WorldOffset,const FTransform & Transform,const FLinearColor & Color,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727694)

Комментарий исходника

```
This draws a scaled unit cube, with the transforms applied. When drawing a box, put the position/orientation into WorldOffset and the extents into Transform.
```

<a id="sym-730121"></a>

## FRigVMDrawInterface::DrawSphere

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 26 · prototype

```
UE_API void FRigVMDrawInterface::DrawSphere(const FTransform & WorldOffset,const FTransform & Transform,float Radius,const FLinearColor & Color,float Thickness=0.f,int32 Detail=12,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727702)

<a id="sym-730122"></a>

## FRigVMDrawInterface::DrawHemisphere

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 28 · prototype

```
UE_API void FRigVMDrawInterface::DrawHemisphere(const FTransform & WorldOffset,const FTransform & Transform,float Radius,const FLinearColor & Color,float Thickness=0.f,int32 Detail=12,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727703)

Комментарий исходника

```
Hemispheres are drawn so that they extend up along +ve Z
```

<a id="sym-730123"></a>

## FRigVMDrawInterface::DrawCapsule

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 30 · prototype

```
UE_API void FRigVMDrawInterface::DrawCapsule(const FTransform & WorldOffset,const FTransform & Transform,float Radius,float Length,const FLinearColor & Color,float Thickness=0.f,int32 Detail=12,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727704)

Комментарий исходника

```
Capsules are drawn so that they extend along Z
```

<a id="sym-730124"></a>

## FRigVMDrawInterface::DrawAxes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 31 · prototype

```
UE_API void FRigVMDrawInterface::DrawAxes(const FTransform & WorldOffset,const FTransform & Transform,float Size,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727695)

<a id="sym-730125"></a>

## FRigVMDrawInterface::DrawAxes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 32 · prototype

```
UE_API void FRigVMDrawInterface::DrawAxes(const FTransform & WorldOffset,const TArrayView<const FTransform> & Transforms,float Size,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727696)

<a id="sym-730126"></a>

## FRigVMDrawInterface::DrawAxes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 33 · prototype

```
UE_API void FRigVMDrawInterface::DrawAxes(const FTransform & WorldOffset,const FTransform & Transform,const FLinearColor & InColor,float Size,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727697)

<a id="sym-730127"></a>

## FRigVMDrawInterface::DrawAxes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 34 · prototype

```
UE_API void FRigVMDrawInterface::DrawAxes(const FTransform & WorldOffset,const TArrayView<const FTransform> & Transforms,const FLinearColor & InColor,float Size,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727698)

<a id="sym-730128"></a>

## FRigVMDrawInterface::DrawRectangle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 35 · prototype

```
UE_API void FRigVMDrawInterface::DrawRectangle(const FTransform & WorldOffset,const FTransform & Transform,float Size,const FLinearColor & Color,float Thickness,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727699)

<a id="sym-730129"></a>

## FRigVMDrawInterface::DrawArc

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 36 · prototype

```
UE_API void FRigVMDrawInterface::DrawArc(const FTransform & WorldOffset,const FTransform & Transform,float Radius,float MinimumAngle,float MaximumAngle,const FLinearColor & Color,float Thickness,int32 Detail,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727700)

<a id="sym-730130"></a>

## FRigVMDrawInterface::DrawCircle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 38 · prototype

```
UE_API void FRigVMDrawInterface::DrawCircle(const FTransform & WorldOffset,const FTransform & Transform,float Radius,const FLinearColor & Color,float Thickness,int32 Detail,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727701)

Комментарий исходника

```
Circles are drawn in the XY plane
```

<a id="sym-730131"></a>

## FRigVMDrawInterface::DrawCone

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 39 · prototype

```
UE_API void FRigVMDrawInterface::DrawCone(const FTransform & WorldOffset,const FTransform & ConeOffset,float Angle1,float Angle2,uint32 NumSides,bool bDrawSideLines,const FLinearColor & SideLineColor,FMaterialRenderProxy * const MaterialRenderProxy,float SideLineThickness=1.0f,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727705)

<a id="sym-730132"></a>

## FRigVMDrawInterface::DrawArrow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 40 · prototype

```
UE_API void FRigVMDrawInterface::DrawArrow(const FTransform & WorldOffset,const FVector & Direction,const FVector & Side,const FLinearColor & InColor,float Thickness,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727706)

<a id="sym-730133"></a>

## FRigVMDrawInterface::DrawPlane

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 41 · prototype

```
UE_API void FRigVMDrawInterface::DrawPlane(const FTransform & WorldOffset,const FVector2D & Scale,const FLinearColor & MeshColor,bool bDrawLines,const FLinearColor & LineColor,FMaterialRenderProxy * const MaterialRenderProxy,ESceneDepthPriorityGroup DepthPriority=ESceneDepthPriorityGroup::SDPG_Foreground,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727707)

<a id="sym-730134"></a>

## FRigVMDrawInterface::DrawText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 42 · prototype

```
UE_API void FRigVMDrawInterface::DrawText(const FTransform & WorldOffset,const FVector & Position,const FString & Text,const FLinearColor & Color,float FontScale=1.f,float Lifetime=-1.f)
```

[Разбор связанной реализации](symbols-0728.md#sym-727688)

<a id="sym-730135"></a>

## FRigVMDrawInterface::IsEnabled

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMDrawInterface.h, строка 44 · prototype

```
UE_API bool FRigVMDrawInterface::IsEnabled() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727708)

<a id="sym-730136"></a>

## FRigVMSlice::FRigVMSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 61 · function

```
FRigVMSlice::FRigVMSlice()
```

AST · строки 61–70

```
62 Инициализирует — : SliceType(ERigVMSliceType::Invalid) , LowerBound(0) , UpperBound(0) , Index(INDEX_NONE) , Offset(0) , InstructionOrCallableIndex(INDEX_NONE)
69 Вызывает Reset()
```

<a id="sym-730137"></a>

## FRigVMSlice::MakeForLoop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 72 · function

```
FRigVMSlice FRigVMSlice::MakeForLoop(int32 InCount)
```

AST · строки 72–79

```
74 Объявляет — FRigVMSlice Slice;
75 Записывает в Slice.SliceType значение ERigVMSliceType::Loop
76 Записывает в Slice.UpperBound значение InCount - 1
77 Вызывает Slice.Reset()
78 Возвращает Slice
```

<a id="sym-730138"></a>

## FRigVMSlice::MakeForCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 81 · function

```
FRigVMSlice FRigVMSlice::MakeForCallable()
```

AST · строки 81–88

```
83 Объявляет — FRigVMSlice Slice;
84 Записывает в Slice.SliceType значение ERigVMSliceType::Callable
86 Вызывает Slice.Reset()
87 Возвращает Slice
```

<a id="sym-730139"></a>

## FRigVMSlice::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 90 · function

```
bool FRigVMSlice::IsValid() const
```

AST · строки 90–93

```
92 Возвращает Index != INDEX_NONE && SliceType != ERigVMSliceType::Invalid
```

<a id="sym-730140"></a>

## FRigVMSlice::GetType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 95 · function

```
ERigVMSliceType FRigVMSlice::GetType() const
```

AST · строки 95–98

```
97 Возвращает SliceType
```

<a id="sym-730141"></a>

## FRigVMSlice::IsLoop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 100 · function

```
bool FRigVMSlice::IsLoop() const
```

Результат определяет оператор == для левого операнда SliceType и правого операнда ERigVMSliceType::Loop.

AST · строки 100–103

```
102 Возвращает SliceType == ERigVMSliceType::Loop
```

<a id="sym-730142"></a>

## FRigVMSlice::IsCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 105 · function

```
bool FRigVMSlice::IsCallable() const
```

Результат определяет оператор == для левого операнда SliceType и правого операнда ERigVMSliceType::Callable.

AST · строки 105–108

```
107 Возвращает SliceType == ERigVMSliceType::Callable
```

<a id="sym-730143"></a>

## FRigVMSlice::IsComplete

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 110 · function

```
bool FRigVMSlice::IsComplete() const
```

Результат определяет оператор > для левого операнда Index и правого операнда UpperBound.

AST · строки 110–113

```
112 Возвращает Index > UpperBound
```

<a id="sym-730144"></a>

## FRigVMSlice::GetIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 115 · function

```
int32 FRigVMSlice::GetIndex() const
```

AST · строки 115–118

```
117 Возвращает Index + Offset
```

<a id="sym-730145"></a>

## FRigVMSlice::GetRelativeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 120 · function

```
int32 FRigVMSlice::GetRelativeIndex() const
```

AST · строки 120–123

```
122 Возвращает Index - LowerBound
```

<a id="sym-730146"></a>

## FRigVMSlice::SetRelativeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 125 · function

```
void FRigVMSlice::SetRelativeIndex(int32 InIndex)
```

AST · строки 125–128

```
127 Записывает в Index значение InIndex + LowerBound
```

<a id="sym-730147"></a>

## FRigVMSlice::GetRelativeRatio

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 130 · function

```
float FRigVMSlice::GetRelativeRatio() const
```

AST · строки 130–133

```
132 Возвращает float(GetRelativeIndex()) / float(FMath::Max<int32>(1, Num() - 1))
```

<a id="sym-730148"></a>

## FRigVMSlice::GetOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 135 · function

```
int32 FRigVMSlice::GetOffset() const
```

AST · строки 135–138

```
137 Возвращает Offset
```

<a id="sym-730149"></a>

## FRigVMSlice::SetOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 140 · function

```
void FRigVMSlice::SetOffset(int32 InSliceOffset)
```

Выполняет присваивание Offset из InSliceOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в Offset значение InSliceOffset
```

<a id="sym-730150"></a>

## FRigVMSlice::GetInstructionOrCallableIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 145 · function

```
int32 FRigVMSlice::GetInstructionOrCallableIndex() const
```

AST · строки 145–148

```
147 Возвращает InstructionOrCallableIndex
```

<a id="sym-730151"></a>

## FRigVMSlice::SetInstructionOrCallableIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 150 · function

```
void FRigVMSlice::SetInstructionOrCallableIndex(int32 InInstructionOrCallableIndex)
```

Выполняет присваивание InstructionOrCallableIndex из InInstructionOrCallableIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в InstructionOrCallableIndex значение InInstructionOrCallableIndex
```

<a id="sym-730152"></a>

## FRigVMSlice::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 155 · function

```
int32 FRigVMSlice::Num() const
```

AST · строки 155–158

```
157 Возвращает 1 + UpperBound - LowerBound
```

<a id="sym-730153"></a>

## FRigVMSlice::TotalNum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 160 · function

```
int32 FRigVMSlice::TotalNum() const
```

AST · строки 160–163

```
162 Возвращает UpperBound + 1 + Offset
```

<a id="sym-730154"></a>

## FRigVMSlice::operator bool

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 165 · function

```
FRigVMSlice::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–168

```
167 Возвращает IsValid()
```

<a id="sym-730155"></a>

## FRigVMSlice::operator !

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 170 · function

```
bool FRigVMSlice::operator !() const
```

AST · строки 170–173

```
172 Возвращает !IsValid()
```

<a id="sym-730156"></a>

## FRigVMSlice::operator int32

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 175 · function

```
FRigVMSlice::operator int32() const
```

Границы Ctags · строки 175–178

```
177 Возвращает Index
```

<a id="sym-730157"></a>

## FRigVMSlice::operator ++

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 180 · function

```
FRigVMSlice & FRigVMSlice::operator ++()
```

Границы Ctags · строки 180–184

```
182 Операция — Index++
183 Возвращает *this
```

<a id="sym-730158"></a>

## FRigVMSlice::operator ++

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 186 · function

```
FRigVMSlice FRigVMSlice::operator ++(int32)
```

AST · строки 186–191

```
188 Объявляет — FRigVMSlice TemporaryCopy = *this;
189 Операция — ++*this
190 Возвращает TemporaryCopy
```

<a id="sym-730159"></a>

## FRigVMSlice::Next

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 193 · function

```
bool FRigVMSlice::Next()
```

AST · строки 193–207

```
195 Если (!IsValid())
197   Возвращает false
200 Если (IsComplete())
202   Возвращает false
205 Операция — Index++
206 Возвращает true
```

<a id="sym-730160"></a>

## FRigVMSlice::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 209 · function

```
void FRigVMSlice::Reset()
```

AST · строки 209–219

```
211 Если (UpperBound >= LowerBound)
213   Записывает в Index значение LowerBound
215 Иначе
217   Записывает в Index значение INDEX_NONE
```

<a id="sym-730161"></a>

## FRigVMSlice::GetHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 221 · function

```
uint32 FRigVMSlice::GetHash() const
```

AST · строки 221–224

```
223 Возвращает HashCombine(GetTypeHash(SliceType), GetTypeHash(LowerBound), GetTypeHash(Index))
```

<a id="sym-730162"></a>

## FRigVMRuntimeSettings::SetLogFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 267 · function

```
void FRigVMRuntimeSettings::SetLogFunction(LogFunctionType InLogFunction)
```

AST · строки 267–270

```
269 Записывает в LogFunction значение MakeShared<LogFunctionType>(InLogFunction)
```

<a id="sym-730163"></a>

## FRigVMRuntimeSettings::Validate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 275 · function

```
void FRigVMRuntimeSettings::Validate()
```

AST · строки 275–278

```
277 Записывает в MaximumArraySize значение FMath::Clamp(MaximumArraySize, 1, INT32_MAX)
```

<a id="sym-730164"></a>

## FRigVMExecuteContextFixLayout::~FRigVMExecuteContextFixLayout

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 284 · prototype

```
FRigVMExecuteContextFixLayout::~FRigVMExecuteContextFixLayout()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730165"></a>

## FRigVMExecuteContext::FRigVMExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 312 · function

```
FRigVMExecuteContext::FRigVMExecuteContext()
```

AST · строки 312–339

```
313 Инициализирует — : InstructionIndex(0) , EventName(NAME_None) , FunctionName(NAME_None) , NumExecutions(0) , DeltaTime(0.0) , AbsoluteTime(0.0) , FramesPerSecond(1.0 / 60.0) #if WITH_EDITOR , bHostBeingDebugged(false) #endif #if RIGVM_TRACE_ENABLED , bHostPlayingRewindDebugTrace(false) #endif , RuntimeSettings() , NameCache(nullptr) #if WITH_EDITOR , LogPtr(nullptr) #endif , DrawInterfacePtr(nullptr) , DrawContainerPtr(nullptr) , ToWorldSpaceTransform(FTransform::Identity) , OwningObject(nullptr) , OwningActor(nullptr) , World(nullptr) , Traits()
338 Пустое тело функции.
```

<a id="sym-730166"></a>

## FRigVMExecuteContext::~FRigVMExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 341 · prototype

```
FRigVMExecuteContext::~FRigVMExecuteContext()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730167"></a>

## FRigVMExecuteContext::Log

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 343 · function

```
void FRigVMExecuteContext::Log(const FRigVMLogSettings & InLogSettings,const FString & InMessage) const
```

AST · строки 343–364

```
345 Если (RuntimeSettings.LogFunction.IsValid())
347   Вызывает (*RuntimeSettings.LogFunction)(InLogSettings, this, InMessage)
349 Иначе
351   Если (InLogSettings.Severity == EMessageSeverity::Error)
353     Вызывает UE_LOGF(LogRigVM, Error, "Instruction %d: %ls", InstructionIndex, *InMessage)
355   Иначе
355     Если (InLogSettings.Severity == EMessageSeverity::Warning)
357       Вызывает UE_LOGF(LogRigVM, Warning, "Instruction %d: %ls", InstructionIndex, *InMessage)
359     Иначе
361       Вызывает UE_LOGF(LogRigVM, Display, "Instruction %d: %ls", InstructionIndex, *InMessage)
```

<a id="sym-730168"></a>

## FRigVMExecuteContext::Logf

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 367 · function

```
void FRigVMExecuteContext::Logf(const FRigVMLogSettings & InLogSettings,::UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 367–370

```
369 Вызывает Log(InLogSettings, FString::Printf(Fmt, Args...))
```

<a id="sym-730169"></a>

## FRigVMExecuteContext::GetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 372 · function

```
int32 FRigVMExecuteContext::GetInstructionIndex() const
```

AST · строки 372–372

```
372 Возвращает InstructionIndex
```

<a id="sym-730170"></a>

## FRigVMExecuteContext::GetNumExecutions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 374 · function

```
uint32 FRigVMExecuteContext::GetNumExecutions() const
```

AST · строки 374–374

```
374 Возвращает NumExecutions
```

<a id="sym-730171"></a>

## FRigVMExecuteContext::GetFunctionName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 376 · function

```
FName FRigVMExecuteContext::GetFunctionName() const
```

AST · строки 376–376

```
376 Возвращает FunctionName
```

<a id="sym-730172"></a>

## FRigVMExecuteContext::GetEventName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 378 · function

```
FName FRigVMExecuteContext::GetEventName() const
```

AST · строки 378–378

```
378 Возвращает EventName
```

<a id="sym-730173"></a>

## FRigVMExecuteContext::SetEventName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 379 · function

```
void FRigVMExecuteContext::SetEventName(const FName & InName)
```

Выполняет присваивание EventName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 379–379

```
379 Записывает в EventName значение InName
```

<a id="sym-730174"></a>

## FRigVMExecuteContext::GetDeltaTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 382 · function

```
requires std::is_floating_point_v<T> T FRigVMExecuteContext::GetDeltaTime() const
```

AST · строки 382–382

```
382 Возвращает static_cast<T>(DeltaTime)
```

<a id="sym-730175"></a>

## FRigVMExecuteContext::SetDeltaTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 383 · function

```
void FRigVMExecuteContext::SetDeltaTime(double InDeltaTime)
```

Выполняет присваивание DeltaTime из InDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–383

```
383 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-730176"></a>

## FRigVMExecuteContext::GetAbsoluteTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 386 · function

```
requires std::is_floating_point_v<T> T FRigVMExecuteContext::GetAbsoluteTime() const
```

AST · строки 386–386

```
386 Возвращает static_cast<T>(AbsoluteTime)
```

<a id="sym-730177"></a>

## FRigVMExecuteContext::SetAbsoluteTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 387 · function

```
void FRigVMExecuteContext::SetAbsoluteTime(double InAbsoluteTime)
```

Выполняет присваивание AbsoluteTime из InAbsoluteTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–387

```
387 Записывает в AbsoluteTime значение InAbsoluteTime
```

<a id="sym-730178"></a>

## FRigVMExecuteContext::GetFramesPerSecond

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 390 · function

```
requires std::is_floating_point_v<T> T FRigVMExecuteContext::GetFramesPerSecond() const
```

AST · строки 390–390

```
390 Возвращает static_cast<T>(FramesPerSecond)
```

<a id="sym-730179"></a>

## FRigVMExecuteContext::SetFramesPerSecond

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 391 · function

```
void FRigVMExecuteContext::SetFramesPerSecond(double InFramesPerSecond)
```

Выполняет присваивание FramesPerSecond из InFramesPerSecond. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–391

```
391 Записывает в FramesPerSecond значение InFramesPerSecond
```

<a id="sym-730180"></a>

## FRigVMExecuteContext::IsHostBeingDebugged

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 394 · function

```
bool FRigVMExecuteContext::IsHostBeingDebugged() const
```

AST · строки 394–394

```
394 Возвращает bHostBeingDebugged
```

<a id="sym-730181"></a>

## FRigVMExecuteContext::SetHostBeingDebugged

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 395 · function

```
void FRigVMExecuteContext::SetHostBeingDebugged(bool InIsHostBeingDebugged)
```

Выполняет присваивание bHostBeingDebugged из InIsHostBeingDebugged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–395

```
395 Записывает в bHostBeingDebugged значение InIsHostBeingDebugged
```

<a id="sym-730182"></a>

## FRigVMExecuteContext::IsHostPlayingRewindDebugTrace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 399 · function

```
bool FRigVMExecuteContext::IsHostPlayingRewindDebugTrace() const
```

AST · строки 399–399

```
399 Возвращает bHostPlayingRewindDebugTrace
```

<a id="sym-730183"></a>

## FRigVMExecuteContext::SetHostPlayingRewindDebugTrace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 400 · function

```
void FRigVMExecuteContext::SetHostPlayingRewindDebugTrace(bool InIsHostPlayingRewindDebugTrace)
```

Выполняет присваивание bHostPlayingRewindDebugTrace из InIsHostPlayingRewindDebugTrace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–400

```
400 Записывает в bHostPlayingRewindDebugTrace значение InIsHostPlayingRewindDebugTrace
```

<a id="sym-730184"></a>

## FRigVMExecuteContext::GetToWorldSpaceTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 404 · function

```
const FTransform & FRigVMExecuteContext::GetToWorldSpaceTransform() const
```

Границы Ctags · строки 404–404

```
404 Возвращает ToWorldSpaceTransform
```

<a id="sym-730185"></a>

## FRigVMExecuteContext::GetOwningObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 407 · function

```
const UObject * FRigVMExecuteContext::GetOwningObject() const
```

AST · строки 407–407

```
407 Возвращает OwningObject
```

<a id="sym-730186"></a>

## FRigVMExecuteContext::GetOwningComponent

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 410 · function

```
const USceneComponent * FRigVMExecuteContext::GetOwningComponent() const
```

AST · строки 410–410

```
410 Возвращает Cast<USceneComponent>(OwningObject)
```

<a id="sym-730187"></a>

## FRigVMExecuteContext::GetMutableOwningComponent

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 413 · function

```
USceneComponent * FRigVMExecuteContext::GetMutableOwningComponent() const
```

AST · строки 413–413

```
413 Возвращает const_cast<USceneComponent*>(Cast<USceneComponent>(OwningObject))
```

<a id="sym-730188"></a>

## FRigVMExecuteContext::GetOwningActor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 416 · function

```
const AActor * FRigVMExecuteContext::GetOwningActor() const
```

AST · строки 416–416

```
416 Возвращает OwningActor
```

<a id="sym-730189"></a>

## FRigVMExecuteContext::GetWorld

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 419 · function

```
const UWorld * FRigVMExecuteContext::GetWorld() const
```

AST · строки 419–419

```
419 Возвращает World
```

<a id="sym-730190"></a>

## FRigVMExecuteContext::SetOwningObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 421 · prototype

```
UE_API void FRigVMExecuteContext::SetOwningObject(const UObject * InOwningObject)
```

[Разбор связанной реализации](symbols-0728.md#sym-727709)

<a id="sym-730191"></a>

## FRigVMExecuteContext::SetOwningComponent

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 423 · prototype

```
UE_API void FRigVMExecuteContext::SetOwningComponent(const USceneComponent * InOwningComponent)
```

[Разбор связанной реализации](symbols-0728.md#sym-727710)

<a id="sym-730192"></a>

## FRigVMExecuteContext::SetOwningActor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 425 · prototype

```
UE_API void FRigVMExecuteContext::SetOwningActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0728.md#sym-727711)

<a id="sym-730193"></a>

## FRigVMExecuteContext::SetWorld

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 427 · prototype

```
UE_API void FRigVMExecuteContext::SetWorld(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0728.md#sym-727712)

<a id="sym-730194"></a>

## FRigVMExecuteContext::SetToWorldSpaceTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 429 · function

```
void FRigVMExecuteContext::SetToWorldSpaceTransform(const FTransform & InToWorldSpaceTransform)
```

Выполняет присваивание ToWorldSpaceTransform из InToWorldSpaceTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–429

```
429 Записывает в ToWorldSpaceTransform значение InToWorldSpaceTransform
```

<a id="sym-730195"></a>

## FRigVMExecuteContext::ToWorldSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 434 · function

```
FTransform FRigVMExecuteContext::ToWorldSpace(const FTransform & InTransform) const
```

AST · строки 434–437

```
436 Возвращает InTransform * ToWorldSpaceTransform
```

<a id="sym-730196"></a>

## FRigVMExecuteContext::ToVMSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 442 · function

```
FTransform FRigVMExecuteContext::ToVMSpace(const FTransform & InTransform) const
```

Возвращает результат InTransform.GetRelativeTransform с аргументами ToWorldSpaceTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает InTransform.GetRelativeTransform(ToWorldSpaceTransform)
```

<a id="sym-730197"></a>

## FRigVMExecuteContext::ToWorldSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 450 · function

```
FVector FRigVMExecuteContext::ToWorldSpace(const FVector & InLocation) const
```

Возвращает результат ToWorldSpaceTransform.TransformPosition с аргументами InLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает ToWorldSpaceTransform.TransformPosition(InLocation)
```

<a id="sym-730198"></a>

## FRigVMExecuteContext::ToVMSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 458 · function

```
FVector FRigVMExecuteContext::ToVMSpace(const FVector & InLocation) const
```

Возвращает результат ToWorldSpaceTransform.InverseTransformPosition с аргументами InLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает ToWorldSpaceTransform.InverseTransformPosition(InLocation)
```

<a id="sym-730199"></a>

## FRigVMExecuteContext::ToWorldSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 466 · function

```
FQuat FRigVMExecuteContext::ToWorldSpace(const FQuat & InRotation) const
```

Возвращает результат ToWorldSpaceTransform.TransformRotation с аргументами InRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает ToWorldSpaceTransform.TransformRotation(InRotation)
```

<a id="sym-730200"></a>

## FRigVMExecuteContext::ToVMSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 474 · function

```
FQuat FRigVMExecuteContext::ToVMSpace(const FQuat & InRotation) const
```

Возвращает результат ToWorldSpaceTransform.InverseTransformRotation с аргументами InRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает ToWorldSpaceTransform.InverseTransformRotation(InRotation)
```

<a id="sym-730201"></a>

## FRigVMExecuteContext::GetNameCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 479 · function

```
FRigVMNameCache * FRigVMExecuteContext::GetNameCache() const
```

AST · строки 479–479

```
479 Возвращает NameCache
```

<a id="sym-730202"></a>

## FRigVMExecuteContext::GetLog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 482 · function

```
FRigVMLog * FRigVMExecuteContext::GetLog() const
```

AST · строки 482–482

```
482 Возвращает LogPtr
```

<a id="sym-730203"></a>

## FRigVMExecuteContext::SetLog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 483 · function

```
void FRigVMExecuteContext::SetLog(FRigVMLog * InLog)
```

Выполняет присваивание LogPtr из InLog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 483–483

```
483 Записывает в LogPtr значение InLog
```

<a id="sym-730204"></a>

## FRigVMExecuteContext::Report

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 484 · function

```
void FRigVMExecuteContext::Report(const FRigVMLogSettings & InLogSettings,const FName & InFunctionName,int32 InInstructionIndex,const FString & InMessage) const
```

AST · строки 484–494

```
486 Если (FRigVMLog* Log = GetLog())
488   Вызывает Log->Report(InLogSettings, InFunctionName, InInstructionIndex, InMessage)
490 Иначе
490   Если (CVarRigVMReportAllMessages.GetValueOnAnyThread())
492     Вызывает Logf(InLogSettings, TEXT("Instruction[%d] '%s': '%s'"), InstructionIndex, *InFunctionName.ToString(), *InMessage)
```

<a id="sym-730205"></a>

## FRigVMExecuteContext::GetDrawInterface

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 497 · function

```
FRigVMDrawInterface * FRigVMExecuteContext::GetDrawInterface() const
```

AST · строки 497–497

```
497 Возвращает DrawInterfacePtr
```

<a id="sym-730206"></a>

## FRigVMExecuteContext::SetDrawInterface

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 498 · function

```
void FRigVMExecuteContext::SetDrawInterface(FRigVMDrawInterface * InDrawInterface)
```

Выполняет присваивание DrawInterfacePtr из InDrawInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–498

```
498 Записывает в DrawInterfacePtr значение InDrawInterface
```

<a id="sym-730207"></a>

## FRigVMExecuteContext::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 500 · function

```
const FRigVMDrawContainer * FRigVMExecuteContext::GetDrawContainer() const
```

AST · строки 500–500

```
500 Возвращает DrawContainerPtr
```

<a id="sym-730208"></a>

## FRigVMExecuteContext::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 501 · function

```
FRigVMDrawContainer * FRigVMExecuteContext::GetDrawContainer()
```

AST · строки 501–501

```
501 Возвращает DrawContainerPtr
```

<a id="sym-730209"></a>

## FRigVMExecuteContext::SetDrawContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 502 · function

```
void FRigVMExecuteContext::SetDrawContainer(FRigVMDrawContainer * InDrawContainer)
```

Выполняет присваивание DrawContainerPtr из InDrawContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–502

```
502 Записывает в DrawContainerPtr значение InDrawContainer
```

<a id="sym-730210"></a>

## FRigVMExecuteContext::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 504 · function

```
TArrayView<const FRigVMTraitScope> FRigVMExecuteContext::GetTraits() const
```

AST · строки 504–511

```
506 Если (Traits.IsEmpty())
508   Возвращает TArrayView<const FRigVMTraitScope>()
510 Возвращает TArrayView<const FRigVMTraitScope>(Traits.GetData(), Traits.Num())
```

<a id="sym-730211"></a>

## FRigVMExecuteContext::GetTraits

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 513 · function

```
TArrayView<FRigVMTraitScope> FRigVMExecuteContext::GetTraits()
```

AST · строки 513–516

```
515 Возвращает TArrayView<FRigVMTraitScope>(Traits.GetData(), Traits.Num())
```

<a id="sym-730212"></a>

## FRigVMExecuteContext::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 518 · function

```
void FRigVMExecuteContext::Initialize()
```

AST · строки 518–525

```
520 Если (NameCache == nullptr)
522   Объявляет — static FRigVMNameCache StaticNameCache;
523   Записывает в NameCache значение &StaticNameCache
```

<a id="sym-730213"></a>

## FRigVMExecuteContext::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 527 · function

```
void FRigVMExecuteContext::Copy(const FRigVMExecuteContext * InOtherContext)
```

AST · строки 527–535

```
529 Записывает в EventName значение InOtherContext->EventName
530 Записывает в FunctionName значение InOtherContext->FunctionName
531 Записывает в InstructionIndex значение InOtherContext->InstructionIndex
532 Записывает в NumExecutions значение InOtherContext->NumExecutions
533 Записывает в RuntimeSettings значение InOtherContext->RuntimeSettings
534 Записывает в NameCache значение InOtherContext->NameCache
```

<a id="sym-730214"></a>

## FRigVMExecuteContext::SerializeFromMismatchedTag

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 540 · prototype

```
UE_API bool FRigVMExecuteContext::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0728.md#sym-727713)

Комментарий исходника

```
Serialize this type from another
```

<a id="sym-730215"></a>

## FRigVMExecuteContext::MarkExecutionCompleted

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 545 · function

```
void FRigVMExecuteContext::MarkExecutionCompleted()
```

AST · строки 545–548

```
547 Операция — NumExecutions++
```

<a id="sym-730216"></a>

## FRigVMExecuteContext::ResetNumExecutions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 553 · function

```
void FRigVMExecuteContext::ResetNumExecutions()
```

Выполняет присваивание NumExecutions из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–556

```
555 Записывает в NumExecutions значение 0
```

<a id="sym-730217"></a>

## FRigVMExecuteContext::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 562 · function

```
void FRigVMExecuteContext::Reset()
```

Выполняет присваивание InstructionIndex из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 562–565

```
564 Записывает в InstructionIndex значение 0
```

<a id="sym-730218"></a>

## FRigVMExecuteContext::GetExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 626 · function

```
const FRigVMExtendedExecuteContext * FRigVMExecuteContext::GetExtendedExecuteContext() const
```

AST · строки 626–626

```
626 Возвращает ExtendedExecuteContext
```

<a id="sym-730219"></a>

## FRigVMExecuteContext::GetExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 627 · function

```
FRigVMExtendedExecuteContext * FRigVMExecuteContext::GetExtendedExecuteContext()
```

AST · строки 627–627

```
627 Возвращает ExtendedExecuteContext
```

<a id="sym-730220"></a>

## FRigVMExecuteContext::FindDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 628 · prototype

```
UE_API const FRigVMFunction * FRigVMExecuteContext::FindDispatchFunction(const FName & InDispatchFunctionName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727714)

<a id="sym-730221"></a>

## FRigVMExternalVariableRuntimeData::FRigVMExternalVariableRuntimeData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 653 · function

```
FRigVMExternalVariableRuntimeData::FRigVMExternalVariableRuntimeData(uint8 * InMemory)
```

AST · строки 653–656

```
654 Инициализирует — : Memory(InMemory)
655 Пустое тело функции.
```

<a id="sym-730222"></a>

## FRigVMExecuteCallstackEntry::FRigVMExecuteCallstackEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 667 · prototype

```
FRigVMExecuteCallstackEntry::FRigVMExecuteCallstackEntry()
```

Явное объявление · строки 667–667

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730223"></a>

## FRigVMExecuteCallstackEntry::FRigVMExecuteCallstackEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 669 · function

```
FRigVMExecuteCallstackEntry::FRigVMExecuteCallstackEntry(int32 InInstructionIndex,const FRigVMCallableInfo * InCallable)
```

AST · строки 669–673

```
670 Инициализирует — : InstructionIndex(InInstructionIndex) , Callable(InCallable)
672 Пустое тело функции.
```

<a id="sym-730224"></a>

## FRigVMExecuteCallstack::FRigVMExecuteCallstack

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 681 · prototype

```
FRigVMExecuteCallstack::FRigVMExecuteCallstack()
```

Явное объявление · строки 681–681

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730225"></a>

## FRigVMExecuteCallstack::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 683 · function

```
void FRigVMExecuteCallstack::Reset()
```

Передаёт управление Entries.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 683–686

```
685 Вызывает Entries.Reset()
```

<a id="sym-730226"></a>

## FRigVMExecuteCallstack::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 688 · function

```
bool FRigVMExecuteCallstack::IsValidIndex(int32 InIndex) const
```

Возвращает результат Entries.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает Entries.IsValidIndex(InIndex)
```

<a id="sym-730227"></a>

## FRigVMExecuteCallstack::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 693 · function

```
int32 FRigVMExecuteCallstack::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает Entries.Num()
```

<a id="sym-730228"></a>

## FRigVMExecuteCallstack::IsEmpty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 698 · function

```
bool FRigVMExecuteCallstack::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает Entries.IsEmpty()
```

<a id="sym-730229"></a>

## FRigVMExecuteCallstack::Last

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 703 · function

```
const FRigVMExecuteCallstackEntry & FRigVMExecuteCallstack::Last() const
```

Возвращает результат Entries.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 703–706

```
705 Возвращает Entries.Last()
```

<a id="sym-730230"></a>

## FRigVMExecuteCallstack::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 708 · function

```
const FRigVMExecuteCallstackEntry & FRigVMExecuteCallstack::operator [](int32 InIndex) const
```

Возвращает результат индексирования Entries значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 708–711

```
710 Возвращает Entries[InIndex]
```

<a id="sym-730231"></a>

## FRigVMExecuteCallstack::Push

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 713 · function

```
int32 FRigVMExecuteCallstack::Push(const FRigVMExecuteCallstackEntry & InEntry)
```

Возвращает результат Entries.Add с аргументами InEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает Entries.Add(InEntry)
```

<a id="sym-730232"></a>

## FRigVMExecuteCallstack::Pop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 718 · function

```
FRigVMExecuteCallstackEntry FRigVMExecuteCallstack::Pop()
```

Возвращает результат Entries.Pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает Entries.Pop()
```

<a id="sym-730233"></a>

## FRigVMExecuteCallFrame::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 735 · function

```
void FRigVMExecuteCallFrame::Reset()
```

AST · строки 735–741

```
737 Вызывает Slices.Reset()
738 Вызывает Slices.Add(FRigVMSlice::MakeForCallable())
739 Вызывает SliceOffsetsPerInstruction.Reset()
740 Вызывает SliceOffsetsPerCallable.Reset()
```

<a id="sym-730234"></a>

## FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 769 · function

```
FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext()
```

AST · строки 769–774

```
770 Инициализирует — : PublicDataScope(FRigVMExecuteContext::StaticStruct())
772 Вызывает Reset()
773 Вызывает SetDefaultNameCache()
```

<a id="sym-730235"></a>

## FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 776 · function

```
FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext(const UScriptStruct * InExecuteContextStruct)
```

AST · строки 776–785

```
777 Инициализирует — : PublicDataScope(InExecuteContextStruct)
779 Если (InExecuteContextStruct)
781   Вызывает check(InExecuteContextStruct->IsChildOf(FRigVMExecuteContext::StaticStruct()))
782   Вызывает Reset()
783   Вызывает SetDefaultNameCache()
```

<a id="sym-730236"></a>

## FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 787 · function

```
FRigVMExtendedExecuteContext::FRigVMExtendedExecuteContext(const FRigVMExtendedExecuteContext & InOther)
```

AST · строки 787–790

```
789 Записывает в *this значение InOther
```

<a id="sym-730237"></a>

## FRigVMExtendedExecuteContext::~FRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 792 · prototype

```
UE_API FRigVMExtendedExecuteContext::~FRigVMExtendedExecuteContext()
```

[Разбор связанной реализации](symbols-0728.md#sym-727715)

<a id="sym-730238"></a>

## FRigVMExtendedExecuteContext::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 795 · prototype

```
UE_API void FRigVMExtendedExecuteContext::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727716)

Комментарий исходника

```
/** Full context reset */
```

<a id="sym-730239"></a>

## FRigVMExtendedExecuteContext::ResetExecutionState

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 798 · prototype

```
UE_API void FRigVMExtendedExecuteContext::ResetExecutionState()
```

[Разбор связанной реализации](symbols-0728.md#sym-727717)

Комментарий исходника

```
Resets VM execution state
```

<a id="sym-730240"></a>

## FRigVMExtendedExecuteContext::CopyMemoryStorage

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 800 · prototype

```
UE_API void FRigVMExtendedExecuteContext::CopyMemoryStorage(const FRigVMExtendedExecuteContext & Other)
```

[Разбор связанной реализации](symbols-0728.md#sym-727718)

<a id="sym-730241"></a>

## FRigVMExtendedExecuteContext::operator =

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 802 · prototype

```
UE_API FRigVMExtendedExecuteContext & FRigVMExtendedExecuteContext::operator =(const FRigVMExtendedExecuteContext & Other)
```

[Разбор связанной реализации](symbols-0728.md#sym-727719)

<a id="sym-730242"></a>

## FRigVMExtendedExecuteContext::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 804 · prototype

```
UE_API void FRigVMExtendedExecuteContext::Initialize(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0728.md#sym-727720)

<a id="sym-730243"></a>

## FRigVMExtendedExecuteContext::GetContextPublicDataStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 806 · function

```
const UScriptStruct * FRigVMExtendedExecuteContext::GetContextPublicDataStruct() const
```

AST · строки 806–809

```
808 Возвращает Cast<UScriptStruct>(PublicDataScope.GetStruct())
```

<a id="sym-730244"></a>

## FRigVMExtendedExecuteContext::SetContextPublicDataStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 811 · function

```
void FRigVMExtendedExecuteContext::SetContextPublicDataStruct(const UScriptStruct * InScriptStruct)
```

AST · строки 811–818

```
813 Если (GetContextPublicDataStruct() == InScriptStruct)
815   Завершает вызов без значения
817 Вызывает Initialize(InScriptStruct)
```

<a id="sym-730245"></a>

## FRigVMExtendedExecuteContext::GetPublicData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 821 · function

```
const ExecuteContextType & FRigVMExtendedExecuteContext::GetPublicData() const
```

Границы Ctags · строки 821–825

```
823 Вызывает check(PublicDataScope.GetStruct()->IsChildOf(ExecuteContextType::StaticStruct()))
824 Возвращает *(const ExecuteContextType*)PublicDataScope.GetStructMemory()
```

<a id="sym-730246"></a>

## FRigVMExtendedExecuteContext::GetPublicData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 828 · function

```
ExecuteContextType & FRigVMExtendedExecuteContext::GetPublicData()
```

Границы Ctags · строки 828–833

```
830 Объявляет — const UStruct* PublicDataStruct = PublicDataScope.GetStruct();
831 Вызывает check(PublicDataStruct == ExecuteContextType::StaticStruct() || PublicDataStruct->IsChildOf(ExecuteContextType::StaticStruct()))
832 Возвращает *(ExecuteContextType*)PublicDataScope.GetStructMemory()
```

<a id="sym-730247"></a>

## FRigVMExtendedExecuteContext::GetPublicDataSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 836 · function

```
ExecuteContextType & FRigVMExtendedExecuteContext::GetPublicDataSafe()
```

Границы Ctags · строки 836–843

```
838 Если (!PublicDataScope.GetStruct()->IsChildOf(ExecuteContextType::StaticStruct()))
840   Вызывает Initialize(ExecuteContextType::StaticStruct())
842 Возвращает *(ExecuteContextType*)PublicDataScope.GetStructMemory()
```

<a id="sym-730248"></a>

## FRigVMExtendedExecuteContext::GetSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 845 · function

```
const FRigVMSlice & FRigVMExtendedExecuteContext::GetSlice() const
```

Возвращает результат Frame->Slices.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 845–848

```
847 Возвращает Frame->Slices.Last()
```

<a id="sym-730249"></a>

## FRigVMExtendedExecuteContext::GetSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 850 · function

```
FRigVMSlice & FRigVMExtendedExecuteContext::GetSlice()
```

Возвращает результат Frame->Slices.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 850–853

```
852 Возвращает Frame->Slices.Last()
```

<a id="sym-730250"></a>

## FRigVMExtendedExecuteContext::BeginLoopSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 855 · function

```
void FRigVMExtendedExecuteContext::BeginLoopSlice(int32 InCount,int32 InRelativeIndex=0)
```

AST · строки 855–862

```
857 Вызывает ensure(!IsSliceComplete())
858 Вызывает Frame->Slices.Add(FRigVMSlice::MakeForLoop(InCount))
859 Вызывает Frame->Slices.Last().SetRelativeIndex(InRelativeIndex)
860 Вызывает Frame->Slices.Last().SetInstructionOrCallableIndex(GetPublicData<>().InstructionIndex)
861 Вызывает Frame->Slices.Last().SetOffset(Frame->SliceOffsetsPerInstruction[GetPublicData<>().InstructionIndex])
```

<a id="sym-730251"></a>

## FRigVMExtendedExecuteContext::EndLoopSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 864 · function

```
void FRigVMExtendedExecuteContext::EndLoopSlice()
```

AST · строки 864–882

```
866 Вызывает ensure(Frame->Slices.Num() > 1)
867 Вызывает ensure(Frame->Slices.Last().IsLoop())
874 Объявляет — const FRigVMSlice PoppedSlice = Frame->Slices.Pop();
875 Если (PoppedSlice.GetRelativeIndex() == PoppedSlice.Num() - 1)
877   Если (Frame->SliceOffsetsPerInstruction.IsValidIndex(PoppedSlice.GetInstructionOrCallableIndex()))
879     Обновляет Frame->SliceOffsetsPerInstruction[PoppedSlice.GetInstructionOrCallableIndex()] операцией += с static_cast<uint16>(PoppedSlice.Num())
```

<a id="sym-730252"></a>

## FRigVMExtendedExecuteContext::BeginCallableSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 884 · function

```
void FRigVMExtendedExecuteContext::BeginCallableSlice(int32 InCallableIndex)
```

AST · строки 884–890

```
886 Вызывает ensure(!IsSliceComplete())
887 Вызывает Frame->Slices.Add(FRigVMSlice::MakeForCallable())
888 Вызывает Frame->Slices.Last().SetInstructionOrCallableIndex(InCallableIndex)
889 Вызывает Frame->Slices.Last().SetOffset(Frame->SliceOffsetsPerCallable[InCallableIndex])
```

<a id="sym-730253"></a>

## FRigVMExtendedExecuteContext::EndCallableSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 892 · function

```
void FRigVMExtendedExecuteContext::EndCallableSlice()
```

AST · строки 892–902

```
894 Вызывает ensure(Frame->Slices.Num() > 0)
895 Вызывает ensure(Frame->Slices.Last().IsCallable())
897 Объявляет — const FRigVMSlice PoppedSlice = Frame->Slices.Pop();
898 Если (Frame->SliceOffsetsPerCallable.IsValidIndex(PoppedSlice.GetInstructionOrCallableIndex()))
900   Операция — Frame->SliceOffsetsPerCallable[PoppedSlice.GetInstructionOrCallableIndex()]++
```

<a id="sym-730254"></a>

## FRigVMExtendedExecuteContext::IsSliceComplete

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 905 · function

```
bool FRigVMExtendedExecuteContext::IsSliceComplete() const
```

AST · строки 905–908

```
907 Возвращает GetSlice().IsComplete()
```

<a id="sym-730255"></a>

## FRigVMExtendedExecuteContext::GetSliceHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 910 · function

```
uint32 FRigVMExtendedExecuteContext::GetSliceHash() const
```

AST · строки 910–918

```
912 Объявляет — uint32 Hash = 0;
913 Перебор — for(const FRigVMSlice& Slice : Frame->Slices)
915   Записывает в Hash значение HashCombine(Hash, Slice.GetHash())
917 Возвращает Hash
```

<a id="sym-730256"></a>

## FRigVMExtendedExecuteContext::GetCallstack

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 920 · function

```
const FRigVMExecuteCallstack & FRigVMExtendedExecuteContext::GetCallstack() const
```

Границы Ctags · строки 920–923

```
922 Возвращает Callstack
```

<a id="sym-730257"></a>

## FRigVMExtendedExecuteContext::GetCallstackHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 925 · function

```
uint32 FRigVMExtendedExecuteContext::GetCallstackHash() const
```

AST · строки 925–928

```
927 Возвращает CallstackHash
```

<a id="sym-730258"></a>

## FRigVMExtendedExecuteContext::GetHashForLazyBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 930 · function

```
uint32 FRigVMExtendedExecuteContext::GetHashForLazyBranch() const
```

AST · строки 930–933

```
932 Возвращает HashCombine(GetTypeHash(GetNumExecutions()), GetCallstackHash())
```

<a id="sym-730259"></a>

## FRigVMExtendedExecuteContext::StepForward

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 935 · prototype

```
UE_API bool FRigVMExtendedExecuteContext::StepForward()
```

[Разбор связанной реализации](symbols-0728.md#sym-727721)

<a id="sym-730260"></a>

## FRigVMExtendedExecuteContext::StepInto

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 936 · prototype

```
UE_API bool FRigVMExtendedExecuteContext::StepInto()
```

[Разбор связанной реализации](symbols-0728.md#sym-727722)

<a id="sym-730261"></a>

## FRigVMExtendedExecuteContext::StepOut

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 937 · prototype

```
UE_API bool FRigVMExtendedExecuteContext::StepOut()
```

[Разбор связанной реализации](symbols-0728.md#sym-727723)

<a id="sym-730262"></a>

## FRigVMExtendedExecuteContext::IsValidArrayIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 939 · function

```
bool FRigVMExtendedExecuteContext::IsValidArrayIndex(int32 & InOutIndex,const FScriptArrayHelper & InArrayHelper) const
```

AST · строки 939–942

```
941 Возвращает IsValidArrayIndex(InOutIndex, InArrayHelper.Num())
```

<a id="sym-730263"></a>

## FRigVMExtendedExecuteContext::IsValidArrayIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 944 · function

```
bool FRigVMExtendedExecuteContext::IsValidArrayIndex(int32 & InOutIndex,int32 InArraySize) const
```

AST · строки 944–962

```
946 Объявляет — const int32 InOriginalIndex = InOutIndex;
949 Если (InOutIndex < 0)
951   Записывает в InOutIndex значение InArraySize + InOutIndex
954 Если (InOutIndex < 0 || InOutIndex >= InArraySize)
956   Объявляет — const int32 InstructionIndex = GetInstructionIndex();
957   Объявляет — const FString ObjectPath = GetVMPathName();
958   Вызывает GetPublicData<>().Logf(EMessageSeverity::Error, TEXT("Array Index (%d) out of bounds (count %d).\n('%s', instruction %d)"), InOriginalIndex, InArraySize, *ObjectPath, InstructionIndex)
959   Возвращает false
961 Возвращает true
```

<a id="sym-730264"></a>

## FRigVMExtendedExecuteContext::IsValidArraySize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 964 · function

```
bool FRigVMExtendedExecuteContext::IsValidArraySize(int32 InSize) const
```

AST · строки 964–979

```
966 Если (InSize < 0 || InSize > GetPublicData<>().RuntimeSettings.MaximumArraySize)
968   Объявляет — const int32 InstructionIndex = GetInstructionIndex();
969   Объявляет — const FString ObjectPath = GetVMPathName();
970   Вызывает GetPublicData<>().Logf(EMessageSeverity::Error, TEXT("Array Size (%d) larger than allowed maximum (%d).\nCheck VMRuntimeSettings in class settings.\n('%s', Instruction %d)."), InSize, GetPublicData<>().RuntimeSettings.MaximumArraySize, *ObjectPath, InstructionIndex)
976   Возвращает false
978 Возвращает true
```

<a id="sym-730265"></a>

## FRigVMExtendedExecuteContext::SetRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 981 · function

```
void FRigVMExtendedExecuteContext::SetRuntimeSettings(FRigVMRuntimeSettings InRuntimeSettings)
```

AST · строки 981–985

```
983 Записывает в GetPublicData<>().RuntimeSettings значение InRuntimeSettings
984 Вызывает check(GetPublicData<>().RuntimeSettings.MaximumArraySize > 0)
```

<a id="sym-730266"></a>

## FRigVMExtendedExecuteContext::SetDefaultNameCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 987 · function

```
void FRigVMExtendedExecuteContext::SetDefaultNameCache()
```

Передаёт управление SetNameCache с аргументами &NameCache. Сам вызов записан как отдельная инструкция.

AST · строки 987–990

```
989 Вызывает SetNameCache(&NameCache)
```

<a id="sym-730267"></a>

## FRigVMExtendedExecuteContext::SetNameCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 992 · function

```
void FRigVMExtendedExecuteContext::SetNameCache(FRigVMNameCache * InNameCache)
```

AST · строки 992–995

```
994 Записывает в GetPublicData<>().NameCache значение InNameCache
```

<a id="sym-730268"></a>

## FRigVMExtendedExecuteContext::InvalidateCachedMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 997 · function

```
void FRigVMExtendedExecuteContext::InvalidateCachedMemory()
```

Передаёт управление Frame->LazyBranchExecuteState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 997–1000

```
999 Вызывает Frame->LazyBranchExecuteState.Reset()
```

<a id="sym-730269"></a>

## FRigVMExtendedExecuteContext::UpdateInstanceMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1002 · function

```
void FRigVMExtendedExecuteContext::UpdateInstanceMemory(FRigVMMemoryStorageStruct * InLiteralMemory)
```

AST · строки 1002–1011

```
1004 Если (CurrentVMMemory.IsEmpty())
1006   Вызывает CurrentVMMemory.SetNumUninitialized(3)
1008 Записывает в CurrentVMMemory[0] значение &WorkMemoryStorage
1009 Записывает в CurrentVMMemory[1] значение InLiteralMemory
1010 Записывает в CurrentVMMemory[2] значение &DebugMemoryStorage
```

<a id="sym-730270"></a>

## FRigVMExtendedExecuteContext::GetNumExecutions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1013 · function

```
uint32 FRigVMExtendedExecuteContext::GetNumExecutions() const
```

AST · строки 1013–1020

```
1015 Если (PublicDataScope.IsValid())
1017   Возвращает GetPublicData<>().GetNumExecutions()
1019 Возвращает 0
```

<a id="sym-730271"></a>

## FRigVMExtendedExecuteContext::ResetNumExecutions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1022 · function

```
void FRigVMExtendedExecuteContext::ResetNumExecutions()
```

AST · строки 1022–1028

```
1024 Если (PublicDataScope.IsValid())
1026   Вызывает GetPublicData<>().ResetNumExecutions()
```

<a id="sym-730272"></a>

## FRigVMExtendedExecuteContext::GetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1030 · prototype

```
UE_API int32 FRigVMExtendedExecuteContext::GetInstructionIndex() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727724)

<a id="sym-730273"></a>

## FRigVMExtendedExecuteContext::GetVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1031 · prototype

```
UE_API const URigVM * FRigVMExtendedExecuteContext::GetVM() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727725)

<a id="sym-730274"></a>

## FRigVMExtendedExecuteContext::GetVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1032 · prototype

```
UE_API URigVM * FRigVMExtendedExecuteContext::GetVM()
```

[Разбор связанной реализации](symbols-0728.md#sym-727726)

<a id="sym-730275"></a>

## FRigVMExtendedExecuteContext::GetVMPathName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1033 · prototype

```
UE_API FString FRigVMExtendedExecuteContext::GetVMPathName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727727)

<a id="sym-730276"></a>

## FRigVMExtendedExecuteContext::SetVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1034 · prototype

```
UE_API void FRigVMExtendedExecuteContext::SetVM(URigVM * InVM)
```

[Разбор связанной реализации](symbols-0728.md#sym-727728)

<a id="sym-730277"></a>

## FRigVMExtendedExecuteContext::FindDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1036 · prototype

```
UE_API const FRigVMFunction * FRigVMExtendedExecuteContext::FindDispatchFunction(const FName & InDispatchFunctionName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727729)

<a id="sym-730278"></a>

## FRigVMExtendedExecuteContext::GetDebugOperandForOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1094 · prototype

```
UE_API const FRigVMOperand * FRigVMExtendedExecuteContext::GetDebugOperandForOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727730)

<a id="sym-730279"></a>

## FRigVMExtendedExecuteContext::MarkOperandForDebugging

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1095 · prototype

```
UE_API void FRigVMExtendedExecuteContext::MarkOperandForDebugging(const FRigVMOperand & InOperand,bool bEnableDebugging=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727731)

<a id="sym-730280"></a>

## FRigVMExtendedExecuteContext::UnmarkOperandForDebugging

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1096 · prototype

```
UE_API void FRigVMExtendedExecuteContext::UnmarkOperandForDebugging(const FRigVMOperand & InOperand)
```

[Разбор связанной реализации](symbols-0728.md#sym-727732)

<a id="sym-730281"></a>

## FRigVMExtendedExecuteContext::MarkAllOperandsForDebugging

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1097 · prototype

```
UE_API void FRigVMExtendedExecuteContext::MarkAllOperandsForDebugging(bool bEnableDebugging=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727733)

<a id="sym-730282"></a>

## FRigVMExtendedExecuteContext::UnmarkAllOperandsForDebugging

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1098 · prototype

```
UE_API void FRigVMExtendedExecuteContext::UnmarkAllOperandsForDebugging()
```

[Разбор связанной реализации](symbols-0728.md#sym-727734)

<a id="sym-730283"></a>

## FRigVMExtendedExecuteContext::SetInstructionVisitInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1116 · function

```
void FRigVMExtendedExecuteContext::SetInstructionVisitInfo(FRigVMInstructionVisitInfo * InInstructionVisitInfo)
```

Выполняет присваивание InstructionVisitInfo из InInstructionVisitInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1116–1119

```
1118 Записывает в InstructionVisitInfo значение InInstructionVisitInfo
```

<a id="sym-730284"></a>

## FRigVMExtendedExecuteContext::GetRigVMInstructionVisitInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1121 · function

```
FRigVMInstructionVisitInfo * FRigVMExtendedExecuteContext::GetRigVMInstructionVisitInfo() const
```

AST · строки 1121–1124

```
1123 Возвращает InstructionVisitInfo
```

<a id="sym-730285"></a>

## FRigVMExtendedExecuteContext::SetDebugInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1126 · function

```
void FRigVMExtendedExecuteContext::SetDebugInfo(const TSharedPtr<FRigVMDebugInfo> & InSharedDebugInfo,bool bForce)
```

AST · строки 1126–1143

```
1128 Если (!bForce)
1130   Если (DebugInfoWeak.IsValid())
1132     Если (const TSharedPtr<FRigVMDebugInfo>& DebugInfoShared = DebugInfoWeak.Pin())
1135       Если (DebugInfoShared->IsActive())
1137         Завершает вызов без значения
1142 Записывает в DebugInfoWeak значение InSharedDebugInfo.ToWeakPtr()
```

<a id="sym-730286"></a>

## FRigVMExtendedExecuteContext::SetDebugInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1146 · function

```
void FRigVMExtendedExecuteContext::SetDebugInfo(FRigVMDebugInfo * InDebugInfo)
```

AST · строки 1146–1146

```
1146 Пустое тело функции.
```

<a id="sym-730287"></a>

## FRigVMExtendedExecuteContext::GetRigVMDebugInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1149 · function

```
FRigVMDebugInfo * FRigVMExtendedExecuteContext::GetRigVMDebugInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1149–1149

```
1149 Возвращает nullptr
```

<a id="sym-730288"></a>

## FRigVMExtendedExecuteContext::GetRigVMDebugInfoWeak

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1151 · function

```
const TWeakPtr<FRigVMDebugInfo> & FRigVMExtendedExecuteContext::GetRigVMDebugInfoWeak() const
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает DebugInfoWeak
```

<a id="sym-730289"></a>

## FRigVMExtendedExecuteContext::SetProfilingInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1158 · function

```
void FRigVMExtendedExecuteContext::SetProfilingInfo(FRigVMProfilingInfo * InProfilingInfo)
```

Выполняет присваивание ProfilingInfo из InProfilingInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1158–1161

```
1160 Записывает в ProfilingInfo значение InProfilingInfo
```

<a id="sym-730290"></a>

## FRigVMExtendedExecuteContext::GetRigVMProfilingInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExecuteContext.h, строка 1163 · function

```
FRigVMProfilingInfo * FRigVMExtendedExecuteContext::GetRigVMProfilingInfo() const
```

AST · строки 1163–1166

```
1165 Возвращает ProfilingInfo
```

<a id="sym-730291"></a>

## FRigVMExternalVariableDef::FRigVMExternalVariableDef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 28 · prototype

```
FRigVMExternalVariableDef::FRigVMExternalVariableDef()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730292"></a>

## FRigVMExternalVariableDef::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 30 · function

```
bool FRigVMExternalVariableDef::operator ==(const FRigVMExternalVariableDef & Other) const
```

AST · строки 30–40

```
32 Возвращает Guid == Other.Guid && Name == Other.Name && Property == Other.Property && BaseCPPType == Other.BaseCPPType && CPPTypeObject == Other.CPPTypeObject && bIsArray == Other.bIsArray && bIsPublic == Other.bIsPublic && bIsReadOnly == Other.bIsReadOnly
```

<a id="sym-730293"></a>

## FRigVMExternalVariableDef::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 42 · function

```
bool FRigVMExternalVariableDef::IsValid() const
```

AST · строки 42–48

```
44 Возвращает Name.IsValid() && !Name.IsNone() && BaseCPPType.IsValid() && !BaseCPPType.IsNone()
```

<a id="sym-730294"></a>

## FRigVMExternalVariableDef::GetGuid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 50 · function

```
const FGuid & FRigVMExternalVariableDef::GetGuid() const
```

Границы Ctags · строки 50–53

```
52 Возвращает Guid
```

<a id="sym-730295"></a>

## FRigVMExternalVariableDef::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 60 · function

```
const FName & FRigVMExternalVariableDef::GetName() const
```

Границы Ctags · строки 60–63

```
62 Возвращает Name
```

<a id="sym-730296"></a>

## FRigVMExternalVariableDef::SetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 65 · function

```
void FRigVMExternalVariableDef::SetName(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в Name значение InName
```

<a id="sym-730297"></a>

## FRigVMExternalVariableDef::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 70 · function

```
const FProperty * FRigVMExternalVariableDef::GetProperty() const
```

AST · строки 70–73

```
72 Возвращает Property
```

<a id="sym-730298"></a>

## FRigVMExternalVariableDef::SetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 75 · function

```
void FRigVMExternalVariableDef::SetProperty(const FProperty * InProperty)
```

Выполняет присваивание Property из InProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в Property значение InProperty
```

<a id="sym-730299"></a>

## FRigVMExternalVariableDef::GetBaseCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 80 · function

```
const FName & FRigVMExternalVariableDef::GetBaseCPPType() const
```

Границы Ctags · строки 80–83

```
82 Возвращает BaseCPPType
```

<a id="sym-730300"></a>

## FRigVMExternalVariableDef::GetExtendedCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 85 · function

```
const FName & FRigVMExternalVariableDef::GetExtendedCPPType() const
```

Границы Ctags · строки 85–96

```
87 Если (bIsArray)
89   Если (!ExtendedCPPType.IsSet())
91     Записывает в ExtendedCPPType значение *RigVMTypeUtils::ArrayTypeFromBaseType(BaseCPPType.ToString())
93   Возвращает ExtendedCPPType.GetValue()
95 Возвращает BaseCPPType
```

<a id="sym-730301"></a>

## FRigVMExternalVariableDef::IsSameType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 98 · function

```
bool FRigVMExternalVariableDef::IsSameType(const FRigVMExternalVariableDef & InOther) const
```

AST · строки 98–103

```
100 Возвращает GetBaseCPPType() == InOther.GetBaseCPPType() && IsArray() == InOther.IsArray() && GetCPPTypeObject() == InOther.GetCPPTypeObject()
```

<a id="sym-730302"></a>

## FRigVMExternalVariableDef::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 105 · function

```
const UObject * FRigVMExternalVariableDef::GetCPPTypeObject() const
```

AST · строки 105–108

```
107 Возвращает CPPTypeObject
```

<a id="sym-730303"></a>

## FRigVMExternalVariableDef::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 110 · function

```
UObject * FRigVMExternalVariableDef::GetCPPTypeObject()
```

AST · строки 110–113

```
112 Возвращает CPPTypeObject
```

<a id="sym-730304"></a>

## FRigVMExternalVariableDef::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 115 · function

```
bool FRigVMExternalVariableDef::IsArray() const
```

AST · строки 115–118

```
117 Возвращает bIsArray
```

<a id="sym-730305"></a>

## FRigVMExternalVariableDef::IsPublic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 120 · function

```
bool FRigVMExternalVariableDef::IsPublic() const
```

AST · строки 120–123

```
122 Возвращает bIsPublic
```

<a id="sym-730306"></a>

## FRigVMExternalVariableDef::SetIsPublic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 125 · function

```
void FRigVMExternalVariableDef::SetIsPublic(bool InIsPublic)
```

Выполняет присваивание bIsPublic из InIsPublic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в bIsPublic значение InIsPublic
```

<a id="sym-730307"></a>

## FRigVMExternalVariableDef::IsReadOnly

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 130 · function

```
bool FRigVMExternalVariableDef::IsReadOnly() const
```

AST · строки 130–133

```
132 Возвращает bIsReadOnly
```

<a id="sym-730308"></a>

## FRigVMExternalVariableDef::SetIsReadOnly

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 135 · function

```
void FRigVMExternalVariableDef::SetIsReadOnly(bool InIsReadOnly)
```

Выполняет присваивание bIsReadOnly из InIsReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в bIsReadOnly значение InIsReadOnly
```

<a id="sym-730309"></a>

## FRigVMExternalVariableDef::CheckCPPTypeIntegrity

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 144 · prototype

```
void FRigVMExternalVariableDef::CheckCPPTypeIntegrity() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727746)

<a id="sym-730310"></a>

## FRigVMExternalVariable::FRigVMExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 165 · function

```
FRigVMExternalVariable::FRigVMExternalVariable()
```

AST · строки 165–168

```
166 Инициализирует — : FRigVMExternalVariableDef()
167 Пустое тело функции.
```

<a id="sym-730311"></a>

## FRigVMExternalVariable::FRigVMExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 170 · function

```
FRigVMExternalVariable::FRigVMExternalVariable(const FRigVMExternalVariableDef & Other)
```

AST · строки 170–175

```
171 Инициализирует — : FRigVMExternalVariableDef(Other) , Memory(nullptr)
174 Вызывает CheckCPPTypeIntegrity()
```

<a id="sym-730312"></a>

## FRigVMExternalVariable::FRigVMExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 177 · function

```
FRigVMExternalVariable::FRigVMExternalVariable(const FRigVMExternalVariableDef & Other,uint8 * InMemory)
```

AST · строки 177–182

```
178 Инициализирует — : FRigVMExternalVariableDef(Other) , Memory(InMemory)
181 Вызывает CheckCPPTypeIntegrity()
```

<a id="sym-730313"></a>

## FRigVMExternalVariable::FRigVMExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 184 · function

```
FRigVMExternalVariable::FRigVMExternalVariable(const FRigVMExternalVariable & Other)
```

AST · строки 184–188

```
185 Инициализирует — : FRigVMExternalVariableDef(Other) , Memory(Other.Memory)
187 Пустое тело функции.
```

<a id="sym-730314"></a>

## FRigVMExternalVariable::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 190 · function

```
uint32 FRigVMExternalVariable::GetTypeHash() const
```

Возвращает результат RigVMPropertyUtils::GetPropertyHashStable с аргументами Property, Memory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает RigVMPropertyUtils::GetPropertyHashStable(Property, Memory)
```

<a id="sym-730315"></a>

## FRigVMExternalVariable::GetMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 195 · function

```
const uint8 * FRigVMExternalVariable::GetMemory() const
```

AST · строки 195–198

```
197 Возвращает Memory
```

<a id="sym-730316"></a>

## FRigVMExternalVariable::GetMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 200 · function

```
uint8 * FRigVMExternalVariable::GetMemory()
```

AST · строки 200–203

```
202 Возвращает Memory
```

<a id="sym-730317"></a>

## FRigVMExternalVariable::SetMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 205 · function

```
void FRigVMExternalVariable::SetMemory(uint8 * InMemory)
```

Выполняет присваивание Memory из InMemory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в Memory значение InMemory
```

<a id="sym-730318"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 210 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMExternalVariable & Variable)
```

Границы Ctags · строки 210–216

```
212 Объявляет — FRigVMExternalVariableDef& RigVMExternalVariableDef = static_cast<FRigVMExternalVariableDef&>(Variable);
213 Операция — Ar << RigVMExternalVariableDef
215 Возвращает Ar
```

<a id="sym-730319"></a>

## FRigVMExternalVariable::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 218 · function

```
bool FRigVMExternalVariable::operator ==(const FRigVMExternalVariableDef & Other) const
```

AST · строки 218–221

```
220 Возвращает ((FRigVMExternalVariableDef)*this) == ((FRigVMExternalVariableDef)Other)
```

<a id="sym-730320"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 223 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FProperty * InProperty,void * InContainer,const FName & InOptionalName=NAME_None)
```

AST · строки 223–251

```
225 Вызывает check(InProperty)
227 Объявляет — const FProperty* Property = InProperty;
229 Объявляет — FRigVMExternalVariable ExternalVariable;
230 Записывает в ExternalVariable.Guid значение InGuid
231 Записывает в ExternalVariable.Name значение InOptionalName.IsNone() ? InProperty->GetFName() : InOptionalName
232 Записывает в ExternalVariable.Property значение Property
233 Записывает в ExternalVariable.bIsPublic значение !InProperty->HasAllPropertyFlags(CPF_DisableEditOnInstance)
234 Записывает в ExternalVariable.bIsReadOnly значение InProperty->HasAllPropertyFlags(CPF_BlueprintReadOnly)
236 Если (InContainer)
238   Записывает в ExternalVariable.Memory значение (uint8*)Property->ContainerPtrToValuePtr<uint8>(InContainer)
241 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
243   Записывает в ExternalVariable.bIsArray значение true
244   Записывает в Property значение ArrayProperty->Inner
247 Вызывает RigVMPropertyUtils::GetTypeFromProperty(Property, ExternalVariable.BaseCPPType, ExternalVariable.CPPTypeObject)
249 Вызывает ExternalVariable.CheckCPPTypeIntegrity()
250 Возвращает ExternalVariable
```

<a id="sym-730321"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 253 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,bool & InValue)
```

AST · строки 253–264

```
255 Объявляет — FRigVMExternalVariable Variable;
256 Записывает в Variable.Guid значение InGuid
257 Записывает в Variable.Name значение InName
258 Записывает в Variable.BaseCPPType значение TEXT("bool")
259 Записывает в Variable.CPPTypeObject значение nullptr
260 Записывает в Variable.bIsArray значение false
261 Записывает в Variable.Memory значение (uint8*)&InValue
262 Вызывает Variable.CheckCPPTypeIntegrity()
263 Возвращает Variable
```

<a id="sym-730322"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 266 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<bool> & InValue)
```

AST · строки 266–277

```
268 Объявляет — FRigVMExternalVariable Variable;
269 Записывает в Variable.Guid значение InGuid
270 Записывает в Variable.Name значение InName
271 Записывает в Variable.BaseCPPType значение TEXT("bool")
272 Записывает в Variable.CPPTypeObject значение nullptr
273 Записывает в Variable.bIsArray значение true
274 Записывает в Variable.Memory значение (uint8*)&InValue
275 Вызывает Variable.CheckCPPTypeIntegrity()
276 Возвращает Variable
```

<a id="sym-730323"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 279 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,int32 & InValue)
```

AST · строки 279–290

```
281 Объявляет — FRigVMExternalVariable Variable;
282 Записывает в Variable.Guid значение InGuid
283 Записывает в Variable.Name значение InName
284 Записывает в Variable.BaseCPPType значение TEXT("int32")
285 Записывает в Variable.CPPTypeObject значение nullptr
286 Записывает в Variable.bIsArray значение false
287 Записывает в Variable.Memory значение (uint8*)&InValue
288 Вызывает Variable.CheckCPPTypeIntegrity()
289 Возвращает Variable
```

<a id="sym-730324"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 292 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<int32> & InValue)
```

AST · строки 292–303

```
294 Объявляет — FRigVMExternalVariable Variable;
295 Записывает в Variable.Guid значение InGuid
296 Записывает в Variable.Name значение InName
297 Записывает в Variable.BaseCPPType значение TEXT("int32")
298 Записывает в Variable.CPPTypeObject значение nullptr
299 Записывает в Variable.bIsArray значение true
300 Записывает в Variable.Memory значение (uint8*)&InValue
301 Вызывает Variable.CheckCPPTypeIntegrity()
302 Возвращает Variable
```

<a id="sym-730325"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 305 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,uint8 & InValue)
```

AST · строки 305–316

```
307 Объявляет — FRigVMExternalVariable Variable;
308 Записывает в Variable.Guid значение InGuid
309 Записывает в Variable.Name значение InName
310 Записывает в Variable.BaseCPPType значение TEXT("uint8")
311 Записывает в Variable.CPPTypeObject значение nullptr
312 Записывает в Variable.bIsArray значение false
313 Записывает в Variable.Memory значение (uint8*)&InValue
314 Вызывает Variable.CheckCPPTypeIntegrity()
315 Возвращает Variable
```

<a id="sym-730326"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 318 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<uint8> & InValue)
```

AST · строки 318–329

```
320 Объявляет — FRigVMExternalVariable Variable;
321 Записывает в Variable.Guid значение InGuid
322 Записывает в Variable.Name значение InName
323 Записывает в Variable.BaseCPPType значение TEXT("uint8")
324 Записывает в Variable.CPPTypeObject значение nullptr
325 Записывает в Variable.bIsArray значение true
326 Записывает в Variable.Memory значение (uint8*)&InValue
327 Вызывает Variable.CheckCPPTypeIntegrity()
328 Возвращает Variable
```

<a id="sym-730327"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 331 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,float & InValue)
```

AST · строки 331–342

```
333 Объявляет — FRigVMExternalVariable Variable;
334 Записывает в Variable.Guid значение InGuid
335 Записывает в Variable.Name значение InName
336 Записывает в Variable.BaseCPPType значение TEXT("float")
337 Записывает в Variable.CPPTypeObject значение nullptr
338 Записывает в Variable.bIsArray значение false
339 Записывает в Variable.Memory значение (uint8*)&InValue
340 Вызывает Variable.CheckCPPTypeIntegrity()
341 Возвращает Variable
```

<a id="sym-730328"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 344 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<float> & InValue)
```

AST · строки 344–355

```
346 Объявляет — FRigVMExternalVariable Variable;
347 Записывает в Variable.Guid значение InGuid
348 Записывает в Variable.Name значение InName
349 Записывает в Variable.BaseCPPType значение TEXT("float")
350 Записывает в Variable.CPPTypeObject значение nullptr
351 Записывает в Variable.bIsArray значение true
352 Записывает в Variable.Memory значение (uint8*)&InValue
353 Вызывает Variable.CheckCPPTypeIntegrity()
354 Возвращает Variable
```

<a id="sym-730329"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 357 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,double & InValue)
```

AST · строки 357–368

```
359 Объявляет — FRigVMExternalVariable Variable;
360 Записывает в Variable.Guid значение InGuid
361 Записывает в Variable.Name значение InName
362 Записывает в Variable.BaseCPPType значение TEXT("double")
363 Записывает в Variable.CPPTypeObject значение nullptr
364 Записывает в Variable.bIsArray значение false
365 Записывает в Variable.Memory значение (uint8*)&InValue
366 Вызывает Variable.CheckCPPTypeIntegrity()
367 Возвращает Variable
```

<a id="sym-730330"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 370 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<double> & InValue)
```

AST · строки 370–381

```
372 Объявляет — FRigVMExternalVariable Variable;
373 Записывает в Variable.Guid значение InGuid
374 Записывает в Variable.Name значение InName
375 Записывает в Variable.BaseCPPType значение TEXT("double")
376 Записывает в Variable.CPPTypeObject значение nullptr
377 Записывает в Variable.bIsArray значение true
378 Записывает в Variable.Memory значение (uint8*)&InValue
379 Вызывает Variable.CheckCPPTypeIntegrity()
380 Возвращает Variable
```

<a id="sym-730331"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 383 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,FString & InValue)
```

AST · строки 383–394

```
385 Объявляет — FRigVMExternalVariable Variable;
386 Записывает в Variable.Guid значение InGuid
387 Записывает в Variable.Name значение InName
388 Записывает в Variable.BaseCPPType значение TEXT("FString")
389 Записывает в Variable.CPPTypeObject значение nullptr
390 Записывает в Variable.bIsArray значение false
391 Записывает в Variable.Memory значение (uint8*)&InValue
392 Вызывает Variable.CheckCPPTypeIntegrity()
393 Возвращает Variable
```

<a id="sym-730332"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 396 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<FString> & InValue)
```

AST · строки 396–407

```
398 Объявляет — FRigVMExternalVariable Variable;
399 Записывает в Variable.Guid значение InGuid
400 Записывает в Variable.Name значение InName
401 Записывает в Variable.BaseCPPType значение TEXT("FString")
402 Записывает в Variable.CPPTypeObject значение nullptr
403 Записывает в Variable.bIsArray значение true
404 Записывает в Variable.Memory значение (uint8*)&InValue
405 Вызывает Variable.CheckCPPTypeIntegrity()
406 Возвращает Variable
```

<a id="sym-730333"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 409 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,FName & InValue)
```

AST · строки 409–420

```
411 Объявляет — FRigVMExternalVariable Variable;
412 Записывает в Variable.Guid значение InGuid
413 Записывает в Variable.Name значение InName
414 Записывает в Variable.BaseCPPType значение TEXT("FName")
415 Записывает в Variable.CPPTypeObject значение nullptr
416 Записывает в Variable.bIsArray значение false
417 Записывает в Variable.Memory значение (uint8*)&InValue
418 Вызывает Variable.CheckCPPTypeIntegrity()
419 Возвращает Variable
```

<a id="sym-730334"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 422 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<FName> & InValue)
```

AST · строки 422–433

```
424 Объявляет — FRigVMExternalVariable Variable;
425 Записывает в Variable.Guid значение InGuid
426 Записывает в Variable.Name значение InName
427 Записывает в Variable.BaseCPPType значение TEXT("FName")
428 Записывает в Variable.CPPTypeObject значение nullptr
429 Записывает в Variable.bIsArray значение true
430 Записывает в Variable.Memory значение (uint8*)&InValue
431 Вызывает Variable.CheckCPPTypeIntegrity()
432 Возвращает Variable
```

<a id="sym-730335"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 439 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,T & InValue)
```

AST · строки 439–450

```
441 Объявляет — FRigVMExternalVariable Variable;
442 Записывает в Variable.Guid значение InGuid
443 Записывает в Variable.Name значение InName
444 Записывает в Variable.BaseCPPType значение StaticEnum<T>()->GetFName()
445 Записывает в Variable.CPPTypeObject значение StaticEnum<T>()
446 Записывает в Variable.bIsArray значение false
447 Записывает в Variable.Memory значение (uint8*)&InValue
448 Вызывает Variable.CheckCPPTypeIntegrity()
449 Возвращает Variable
```

<a id="sym-730336"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 456 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<T> & InValue)
```

AST · строки 456–467

```
458 Объявляет — FRigVMExternalVariable Variable;
459 Записывает в Variable.Guid значение InGuid
460 Записывает в Variable.Name значение InName
461 Записывает в Variable.BaseCPPType значение StaticEnum<T>()->GetFName()
462 Записывает в Variable.CPPTypeObject значение StaticEnum<T>()
463 Записывает в Variable.bIsArray значение true
464 Записывает в Variable.Memory значение (uint8*)&InValue
465 Вызывает Variable.CheckCPPTypeIntegrity()
466 Возвращает Variable
```

<a id="sym-730337"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 473 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,T & InValue)
```

AST · строки 473–484

```
475 Объявляет — FRigVMExternalVariable Variable;
476 Записывает в Variable.Guid значение InGuid
477 Записывает в Variable.Name значение InName
478 Записывает в Variable.BaseCPPType значение *RigVMTypeUtils::GetUniqueStructTypeName(TBaseStructure<T>::Get())
479 Записывает в Variable.CPPTypeObject значение TBaseStructure<T>::Get()
480 Записывает в Variable.bIsArray значение false
481 Записывает в Variable.Memory значение (uint8*)&InValue
482 Вызывает Variable.CheckCPPTypeIntegrity()
483 Возвращает Variable
```

<a id="sym-730338"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 490 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<T> & InValue)
```

AST · строки 490–501

```
492 Объявляет — FRigVMExternalVariable Variable;
493 Записывает в Variable.Guid значение InGuid
494 Записывает в Variable.Name значение InName
495 Записывает в Variable.BaseCPPType значение *RigVMTypeUtils::GetUniqueStructTypeName(TBaseStructure<T>::Get())
496 Записывает в Variable.CPPTypeObject значение TBaseStructure<T>::Get()
497 Записывает в Variable.bIsArray значение true
498 Записывает в Variable.Memory значение (uint8*)&InValue
499 Вызывает Variable.CheckCPPTypeIntegrity()
500 Возвращает Variable
```

<a id="sym-730339"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 507 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,T & InValue)
```

AST · строки 507–518

```
509 Объявляет — FRigVMExternalVariable Variable;
510 Записывает в Variable.Guid значение InGuid
511 Записывает в Variable.Name значение InName
512 Записывает в Variable.BaseCPPType значение *RigVMTypeUtils::GetUniqueStructTypeName(T::StaticStruct())
513 Записывает в Variable.CPPTypeObject значение T::StaticStruct()
514 Записывает в Variable.bIsArray значение false
515 Записывает в Variable.Memory значение (uint8*)&InValue
516 Вызывает Variable.CheckCPPTypeIntegrity()
517 Возвращает Variable
```

<a id="sym-730340"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 524 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<T> & InValue)
```

AST · строки 524–535

```
526 Объявляет — FRigVMExternalVariable Variable;
527 Записывает в Variable.Guid значение InGuid
528 Записывает в Variable.Name значение InName
529 Записывает в Variable.BaseCPPType значение *RigVMTypeUtils::GetUniqueStructTypeName(T::StaticStruct())
530 Записывает в Variable.CPPTypeObject значение T::StaticStruct()
531 Записывает в Variable.bIsArray значение true
532 Записывает в Variable.Memory значение (uint8*)&InValue
533 Вызывает Variable.CheckCPPTypeIntegrity()
534 Возвращает Variable
```

<a id="sym-730341"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 541 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,T & InValue)
```

AST · строки 541–552

```
543 Объявляет — FRigVMExternalVariable Variable;
544 Записывает в Variable.Guid значение InGuid
545 Записывает в Variable.Name значение InName
546 Записывает в Variable.BaseCPPType значение *T::StaticClass()->GetStructCPPName()
547 Записывает в Variable.CPPTypeObject значение T::StaticClass()
548 Записывает в Variable.bIsArray значение false
549 Записывает в Variable.Memory значение (uint8*)&InValue
550 Вызывает Variable.CheckCPPTypeIntegrity()
551 Возвращает Variable
```

<a id="sym-730342"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 558 · function

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,TArray<T> & InValue)
```

AST · строки 558–569

```
560 Объявляет — FRigVMExternalVariable Variable;
561 Записывает в Variable.Guid значение InGuid
562 Записывает в Variable.Name значение InName
563 Записывает в Variable.BaseCPPType значение *T::StaticClass()->GetStructCPPName()
564 Записывает в Variable.CPPTypeObject значение T::StaticClass()
565 Записывает в Variable.bIsArray значение true
566 Записывает в Variable.Memory значение (uint8*)&InValue
567 Вызывает Variable.CheckCPPTypeIntegrity()
568 Возвращает Variable
```

<a id="sym-730343"></a>

## FRigVMExternalVariable::GetValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 572 · function

```
T FRigVMExternalVariable::GetValue() const
```

AST · строки 572–576

```
574 Вызывает ensure(IsValid() && !bIsArray)
575 Возвращает *(T*)Memory
```

<a id="sym-730344"></a>

## FRigVMExternalVariable::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 579 · function

```
T & FRigVMExternalVariable::GetRef()
```

Границы Ctags · строки 579–583

```
581 Вызывает ensure(IsValid() && !bIsArray)
582 Возвращает *(T*)Memory
```

<a id="sym-730345"></a>

## FRigVMExternalVariable::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 586 · function

```
const T & FRigVMExternalVariable::GetRef() const
```

Границы Ctags · строки 586–590

```
588 Вызывает ensure(IsValid() && !bIsArray)
589 Возвращает *(T*)Memory
```

<a id="sym-730346"></a>

## FRigVMExternalVariable::SetValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 593 · function

```
void FRigVMExternalVariable::SetValue(const T & InValue)
```

AST · строки 593–597

```
595 Вызывает ensure(IsValid() && !bIsArray)
596 Записывает в (*(T*)Memory) значение InValue
```

<a id="sym-730347"></a>

## FRigVMExternalVariable::GetArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 600 · function

```
TArray<T> FRigVMExternalVariable::GetArray()
```

AST · строки 600–604

```
602 Вызывает ensure(IsValid() && bIsArray)
603 Возвращает *(TArray<T>*)Memory
```

<a id="sym-730348"></a>

## FRigVMExternalVariable::SetArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 607 · function

```
void FRigVMExternalVariable::SetArray(const TArray<T> & InValue)
```

AST · строки 607–611

```
609 Вызывает ensure(IsValid() && bIsArray)
610 Записывает в (*(TArray<T>*)Memory) значение InValue
```

<a id="sym-730349"></a>

## FRigVMExternalVariable::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 613 · function

```
bool FRigVMExternalVariable::IsValid(bool bAllowNullPtr=false) const
```

AST · строки 613–617

```
615 Возвращает Super::IsValid() && (bAllowNullPtr || Memory != nullptr)
```

<a id="sym-730350"></a>

## FRigVMExternalVariable::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 619 · prototype

```
TRigVMTypeIndex FRigVMExternalVariable::GetTypeIndex() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727743)

<a id="sym-730351"></a>

## FRigVMExternalVariable::GetCPPTypeObjectPathName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 621 · function

```
FString FRigVMExternalVariable::GetCPPTypeObjectPathName() const
```

AST · строки 621–628

```
623 Если (CPPTypeObject)
625   Возвращает CPPTypeObject->GetPathName()
627 Возвращает FString()
```

<a id="sym-730352"></a>

## FRigVMExternalVariable::MergeExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 631 · function

```
void FRigVMExternalVariable::MergeExternalVariable(TArray<VarType> & OutVariables,const VarType & InVariable)
```

AST · строки 631–647

```
633 Если (!InVariable.IsValid(true))
635   Завершает вызов без значения
638 Перебор — for(const VarType& ExistingVariable : OutVariables)
640   Если (ExistingVariable.Name == InVariable.Name)
642     Завершает вызов без значения
646 Вызывает OutVariables.Add(InVariable)
```

<a id="sym-730353"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 651 · prototype

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,const FEdGraphPinType & InPinType,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727735)

<a id="sym-730354"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 655 · prototype

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,const FString & InCPPTypePath,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727736)

<a id="sym-730355"></a>

## FRigVMExternalVariable::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 657 · prototype

```
FRigVMExternalVariable FRigVMExternalVariable::Make(const FGuid InGuid,const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727737)

<a id="sym-730356"></a>

## RigVMTypeUtils::ExternalVariableFromBPVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 669 · prototype

```
FRigVMExternalVariable RigVMTypeUtils::ExternalVariableFromBPVariableDescription(const FBPVariableDescription & InVariableDescription)
```

[Разбор связанной реализации](symbols-0728.md#sym-727738)

<a id="sym-730357"></a>

## RigVMTypeUtils::ExternalVariableFromBPVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 671 · prototype

```
FRigVMExternalVariable RigVMTypeUtils::ExternalVariableFromBPVariableDescription(const FBPVariableDescription & InVariableDescription,const UStruct * VariablesStruct,void * Container)
```

[Разбор связанной реализации](symbols-0728.md#sym-727739)

<a id="sym-730358"></a>

## RigVMTypeUtils::ExternalVariableFromPinType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 673 · prototype

```
FRigVMExternalVariable RigVMTypeUtils::ExternalVariableFromPinType(const FGuid InGuid,const FName & InName,const FEdGraphPinType & InPinType,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727740)

<a id="sym-730359"></a>

## RigVMTypeUtils::ExternalVariableFromCPPTypePath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 675 · prototype

```
FRigVMExternalVariable RigVMTypeUtils::ExternalVariableFromCPPTypePath(const FGuid InGuid,const FName & InName,const FString & InCPPTypePath,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727741)

<a id="sym-730360"></a>

## RigVMTypeUtils::ExternalVariableFromCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 677 · prototype

```
FRigVMExternalVariable RigVMTypeUtils::ExternalVariableFromCPPType(const FGuid InGuid,const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,bool bInPublic=false,bool bInReadonly=false)
```

[Разбор связанной реализации](symbols-0728.md#sym-727742)

<a id="sym-730361"></a>

## RigVMTypeUtils::GetExternalVariableDefs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMExternalVariable.h, строка 680 · prototype

```
TArray<FRigVMExternalVariableDef> RigVMTypeUtils::GetExternalVariableDefs(const TArray<FRigVMExternalVariable> & ExternalVariables)
```

[Разбор связанной реализации](symbols-0728.md#sym-727744)

<a id="sym-730362"></a>

## FRigVMFunctionArgument::FRigVMFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 85 · function

```
FRigVMFunctionArgument::FRigVMFunctionArgument()
```

AST · строки 85–88

```
86 Инициализирует — : FRigVMCompiledInFunctionArgument{ .Direction = ERigVMFunctionArgumentDirection::Invalid }
87 Пустое тело функции.
```

<a id="sym-730363"></a>

## FRigVMFunctionArgument::FRigVMFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 90 · function

```
FRigVMFunctionArgument::FRigVMFunctionArgument(FRigVMCompiledInFunctionArgument InBase)
```

AST · строки 90–93

```
91 Инициализирует — : FRigVMCompiledInFunctionArgument(InBase)
92 Пустое тело функции.
```

<a id="sym-730364"></a>

## FRigVMFunctionArgument::FRigVMFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 95 · function

```
FRigVMFunctionArgument::FRigVMFunctionArgument(const TCHAR * InName,const TCHAR * InType,const ERigVMFunctionArgumentDirection InDirection=ERigVMFunctionArgumentDirection::Input)
```

AST · строки 95–98

```
96 Инициализирует — : FRigVMCompiledInFunctionArgument{ .Name = InName, .Type = InType, .Direction = InDirection }
97 Пустое тело функции.
```

<a id="sym-730365"></a>

## FRigVMFunctionArgument::FRigVMFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 100 · function

```
FRigVMFunctionArgument::FRigVMFunctionArgument(const FString & InName,const FString & InType,const ERigVMFunctionArgumentDirection InDirection=ERigVMFunctionArgumentDirection::Input)
```

AST с фрагментами · строки 100–107

```
101 Инициализирует — : FRigVMCompiledInFunctionArgument{ .Direction = InDirection }
103 Записывает в NameString значение MakeShareable(new FString(InName))
104 Записывает в TypeString значение MakeShareable(new FString(InType))
105 Записывает в Name значение NameString->operator*()
106 Записывает в Type значение TypeString->operator*()
```

<a id="sym-730366"></a>

## FRigVMFunctionArgument::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 109 · prototype

```
void FRigVMFunctionArgument::Serialize_NoLock(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727747)

<a id="sym-730367"></a>

## FRigVMFunctionArgument::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 111 · prototype

```
bool FRigVMFunctionArgument::operator ==(const FRigVMFunctionArgument & InOther) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727748)

<a id="sym-730368"></a>

## FRigVMExecuteArgument::FRigVMExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 125 · function

```
FRigVMExecuteArgument::FRigVMExecuteArgument()
```

AST · строки 125–130

```
126 Инициализирует — : Name(NAME_None) , Direction(ERigVMPinDirection::Invalid) , TypeIndex(INDEX_NONE)
129 Пустое тело функции.
```

<a id="sym-730369"></a>

## FRigVMExecuteArgument::FRigVMExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 132 · function

```
FRigVMExecuteArgument::FRigVMExecuteArgument(const FName & InName,const ERigVMPinDirection & InDirection,const TRigVMTypeIndex & InTypeIndex=INDEX_NONE)
```

AST · строки 132–137

```
133 Инициализирует — : Name(InName) , Direction(InDirection) , TypeIndex(InTypeIndex)
136 Пустое тело функции.
```

<a id="sym-730370"></a>

## FRigVMFunction::FRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 158 · function

```
FRigVMFunction::FRigVMFunction()
```

AST · строки 158–171

```
159 Инициализирует — : Name() , Struct(nullptr) , Factory(nullptr) , OwnerRegistry(nullptr) , FunctionPtr(nullptr) , Index(INDEX_NONE) , TemplateIndex(INDEX_NONE) , PermutationIndex(INDEX_NONE) , Arguments() , ArgumentTypeIndices() , ArgumentNames()
170 Пустое тело функции.
```

<a id="sym-730371"></a>

## FRigVMFunction::FRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 173 · prototype

```
FRigVMFunction::FRigVMFunction(const TCHAR * InName,FRigVMFunctionPtr InFunctionPtr,UScriptStruct * InStruct=nullptr,int32 InIndex=INDEX_NONE,const TArray<FRigVMFunctionArgument> & InArguments=TArray<FRigVMFunctionArgument> ())
```

[Разбор связанной реализации](symbols-0728.md#sym-727749)

<a id="sym-730372"></a>

## FRigVMFunction::FRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 175 · function

```
FRigVMFunction::FRigVMFunction(const FString & InName,FRigVMFunctionPtr InFunctionPtr,FRigVMDispatchFactory * InFactory,int32 InIndex=INDEX_NONE,const TArray<FRigVMFunctionArgument> & InArguments=TArray<FRigVMFunctionArgument> ())
```

AST · строки 175–187

```
176 Инициализирует — : Name(InName) , Struct(nullptr) , Factory(InFactory) , OwnerRegistry(nullptr) , FunctionPtr(InFunctionPtr) , Index(InIndex) , TemplateIndex(INDEX_NONE) , PermutationIndex(INDEX_NONE) , Arguments(InArguments) , ArgumentNames()
186 Пустое тело функции.
```

<a id="sym-730373"></a>

## FRigVMFunction::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 189 · function

```
bool FRigVMFunction::IsValid() const
```

AST · строки 189–189

```
189 Возвращает !Name.IsEmpty() && FunctionPtr != nullptr
```

<a id="sym-730374"></a>

## FRigVMFunction::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 190 · prototype

```
FString FRigVMFunction::GetName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727750)

<a id="sym-730375"></a>

## FRigVMFunction::GetMethodName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 191 · prototype

```
FName FRigVMFunction::GetMethodName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727751)

<a id="sym-730376"></a>

## FRigVMFunction::GetModuleName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 192 · prototype

```
FString FRigVMFunction::GetModuleName() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727752)

<a id="sym-730377"></a>

## FRigVMFunction::GetModuleRelativeHeaderPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 193 · prototype

```
FString FRigVMFunction::GetModuleRelativeHeaderPath() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727753)

<a id="sym-730378"></a>

## FRigVMFunction::GetArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 194 · function

```
const TArray<FRigVMFunctionArgument> & FRigVMFunction::GetArguments() const
```

Границы Ctags · строки 194–194

```
194 Возвращает Arguments
```

<a id="sym-730379"></a>

## FRigVMFunction::GetArgumentIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 195 · prototype

```
int32 FRigVMFunction::GetArgumentIndex(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727754)

<a id="sym-730380"></a>

## FRigVMFunction::GetArgumentTypeIndices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 196 · prototype

```
const TArray<TRigVMTypeIndex> & FRigVMFunction::GetArgumentTypeIndices() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727755)

<a id="sym-730381"></a>

## FRigVMFunction::GetArgumentTypeIndices_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 197 · prototype

```
const TArray<TRigVMTypeIndex> & FRigVMFunction::GetArgumentTypeIndices_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727756)

<a id="sym-730382"></a>

## FRigVMFunction::GetArgumentTypeIndices_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 198 · prototype

```
void FRigVMFunction::GetArgumentTypeIndices_NoLock(FRigVMRegistryHandle & InRegistry,TArray<TRigVMTypeIndex> & OutTypeIndices) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727757)

<a id="sym-730383"></a>

## FRigVMFunction::GetTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 199 · prototype

```
const FRigVMTemplate * FRigVMFunction::GetTemplate() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727758)

<a id="sym-730384"></a>

## FRigVMFunction::GetTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 200 · prototype

```
const FRigVMTemplate * FRigVMFunction::GetTemplate_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727759)

<a id="sym-730385"></a>

## FRigVMFunction::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 201 · prototype

```
const UScriptStruct * FRigVMFunction::GetExecuteContextStruct() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727760)

<a id="sym-730386"></a>

## FRigVMFunction::GetExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 202 · prototype

```
const UScriptStruct * FRigVMFunction::GetExecuteContextStruct_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727761)

<a id="sym-730387"></a>

## FRigVMFunction::SupportsExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 203 · prototype

```
bool FRigVMFunction::SupportsExecuteContextStruct(const UScriptStruct * InExecuteContextStruct) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727762)

<a id="sym-730388"></a>

## FRigVMFunction::SupportsExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 204 · prototype

```
bool FRigVMFunction::SupportsExecuteContextStruct_NoLock(const UScriptStruct * InExecuteContextStruct,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727763)

<a id="sym-730389"></a>

## FRigVMFunction::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 205 · prototype

```
const FName & FRigVMFunction::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727764)

<a id="sym-730390"></a>

## FRigVMFunction::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 206 · prototype

```
void FRigVMFunction::Serialize_NoLock(FArchive & Ar,FRigVMRegistryHandle & InRegistry,const UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727765)

<a id="sym-730391"></a>

## FRigVMFunction::IsFixedSizeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 209 · prototype

```
bool FRigVMFunction::IsFixedSizeArray(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727767)

<a id="sym-730392"></a>

## FRigVMFunction::IsLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMFunction.h, строка 210 · prototype

```
bool FRigVMFunction::IsLazyValue(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727768)

<a id="sym-730393"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 47 · function

```
uint32 GetTypeHash(const FRigVMFunctionCompilationPropertyDescription & Description)
```

AST · строки 47–55

```
49 Объявляет — uint32 Hash = GetTypeHash(Description.Name.ToString());
50 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.CPPType))
53 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.DefaultValue))
54 Возвращает Hash
```

<a id="sym-730394"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMFunctionCompilationPropertyDescription & Data)
```

Границы Ctags · строки 57–64

```
59 Операция — Ar << Data.Name
60 Операция — Ar << Data.CPPType
61 Операция — Ar << Data.CPPTypeObject
62 Операция — Ar << Data.DefaultValue
63 Возвращает Ar
```

<a id="sym-730395"></a>

## FRigVMFunctionCompilationPropertyDescription::ToPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 66 · prototype

```
UE_API FRigVMPropertyDescription FRigVMFunctionCompilationPropertyDescription::ToPropertyDescription() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727769)

<a id="sym-730396"></a>

## FRigVMFunctionCompilationPropertyDescription::ToPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 67 · prototype

```
UE_API TArray<FRigVMPropertyDescription> FRigVMFunctionCompilationPropertyDescription::ToPropertyDescription(const TArray<FRigVMFunctionCompilationPropertyDescription> & InDescriptions)
```

[Разбор связанной реализации](symbols-0728.md#sym-727770)

<a id="sym-730397"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 84 · function

```
uint32 GetTypeHash(const FRigVMFunctionCompilationPropertyPath & Path)
```

AST · строки 84–90

```
86 Объявляет — uint32 Hash = GetTypeHash(Path.PropertyIndex);
87 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Path.HeadCPPType))
88 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Path.SegmentPath))
89 Возвращает Hash
```

<a id="sym-730398"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 92 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMFunctionCompilationPropertyPath & Data)
```

Границы Ctags · строки 92–98

```
94 Операция — Ar << Data.PropertyIndex
95 Операция — Ar << Data.HeadCPPType
96 Операция — Ar << Data.SegmentPath
97 Возвращает Ar
```

<a id="sym-730399"></a>

## FRigVMFunctionCompilationData::FRigVMFunctionCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 106 · function

```
FRigVMFunctionCompilationData::FRigVMFunctionCompilationData()
```

AST · строки 106–109

```
107 Инициализирует — : Hash(0) , bEncounteredSurpressedErrors(false)
109 Пустое тело функции.
```

<a id="sym-730400"></a>

## FRigVMFunctionCompilationData::FRigVMFunctionCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 111 · function

```
FRigVMFunctionCompilationData::FRigVMFunctionCompilationData(const FRigVMFunctionCompilationData & InOther)
```

AST · строки 111–114

```
113 Записывает в *this значение InOther
```

<a id="sym-730401"></a>

## FRigVMFunctionCompilationData::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 161 · function

```
bool FRigVMFunctionCompilationData::IsValid() const
```

Результат определяет оператор != для левого операнда Hash и правого операнда 0.

AST · строки 161–164

```
163 Возвращает Hash != 0
```

<a id="sym-730402"></a>

## FRigVMFunctionCompilationData::RequiresRecompilation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 166 · function

```
bool FRigVMFunctionCompilationData::RequiresRecompilation() const
```

AST · строки 166–169

```
168 Возвращает bEncounteredSurpressedErrors
```

<a id="sym-730403"></a>

## FRigVMFunctionCompilationData::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 171 · prototype

```
void FRigVMFunctionCompilationData::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727771)

<a id="sym-730404"></a>

## FRigVMFunctionCompilationData::operator =

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 173 · prototype

```
FRigVMFunctionCompilationData & FRigVMFunctionCompilationData::operator =(const FRigVMFunctionCompilationData & InOther)
```

[Разбор связанной реализации](symbols-0728.md#sym-727772)

<a id="sym-730405"></a>

## FRigVMFunctionCompilationData::SupportsCallable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 182 · prototype

```
bool FRigVMFunctionCompilationData::SupportsCallable() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727773)

Комментарий исходника

```
If this function can be turned into a callable.
Exceptions include:
   Array parameters passed in.
   External variables passed in.
   Any use of traits.
```

<a id="sym-730406"></a>

## FRigVMFunctionCompilationData::GetPropertyDescriptions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 184 · prototype

```
const TArray<FRigVMFunctionCompilationPropertyDescription> & FRigVMFunctionCompilationData::GetPropertyDescriptions(ERigVMMemoryType InMemoryType) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727775)

<a id="sym-730407"></a>

## FRigVMFunctionCompilationData::GetPropertyPathDescriptions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 185 · prototype

```
const TArray<FRigVMFunctionCompilationPropertyPath> & FRigVMFunctionCompilationData::GetPropertyPathDescriptions(ERigVMMemoryType InMemoryType) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727776)

<a id="sym-730408"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 187 · function

```
uint32 GetTypeHash(const FRigVMFunctionCompilationData & Data)
```

AST · строки 187–262

```
189 Объявляет — uint32 DataHash = Data.ByteCode.GetByteCodeHash();
190 Перебор — for (const FName& Name : Data.FunctionNames)
192   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Name.ToString()))
195 Перебор — for (const FRigVMFunctionCompilationPropertyDescription& Description : Data.WorkPropertyDescriptions)
197   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Description))
199 Перебор — for (const FRigVMFunctionCompilationPropertyPath& Path : Data.WorkPropertyPathDescriptions)
201   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Path))
204 Перебор — for (const FRigVMFunctionCompilationPropertyDescription& Description : Data.LiteralPropertyDescriptions)
206   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Description))
208 Перебор — for (const FRigVMFunctionCompilationPropertyPath& Path : Data.LiteralPropertyPathDescriptions)
210   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Path))
213 Перебор — for (const FRigVMFunctionCompilationPropertyDescription& Description : Data.DebugPropertyDescriptions)
215   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Description))
217 Перебор — for (const FRigVMFunctionCompilationPropertyPath& Path : Data.DebugPropertyPathDescriptions)
219   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Path))
222 Перебор — for (const FRigVMFunctionCompilationPropertyDescription& Description : Data.ExternalPropertyDescriptions)
224   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Description))
226 Перебор — for (const FRigVMFunctionCompilationPropertyPath& Path : Data.ExternalPropertyPathDescriptions)
228   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Path))
231 Перебор — for (const TPair<int32,FName>& Pair : Data.ExternalRegisterIndexToVariable)
233   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Key))
234   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Value.ToString()))
237 Перебор — for (const TPair<FString, FRigVMOperand>& Pair : Data.Operands)
239   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Key))
240   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Value))
244 Объявляет — TArray<TPair<FString, FRigVMOperand>> SortedInterfaceOperands;
245 Вызывает SortedInterfaceOperands.Reserve(Data.InterfaceOperands.Num())
246 Перебор — for (const TPair<FName, FRigVMOperand>& Pair : Data.InterfaceOperands)
248   Вызывает SortedInterfaceOperands.Emplace(Pair.Key.ToString(), Pair.Value)
250 Вызывает SortedInterfaceOperands.Sort([](const TPair<FString, FRigVMOperand>& A, const TPair<FString, FRigVMOperand>& B) { return A.Key < B.Key; })
254 Перебор — for (const TPair<FString, FRigVMOperand>& Pair : SortedInterfaceOperands)
256   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Key))
257   Записывает в DataHash значение HashCombine(DataHash, GetTypeHash(Pair.Value))
261 Возвращает DataHash
```

<a id="sym-730409"></a>

## FRigVMFunctionCompilationData::GetTypeHash::__anon94b460380102

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 251 · function

```
FRigVMFunctionCompilationData::GetTypeHash::__anon94b460380102(const TPair<FString, FRigVMOperand>& A, const TPair<FString, FRigVMOperand>& B)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — []
252 Возвращает A.Key < B.Key
```

<a id="sym-730410"></a>

## FRigVMGraphFunctionArgument::FRigVMGraphFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 275 · function

```
FRigVMGraphFunctionArgument::FRigVMGraphFunctionArgument()
```

AST · строки 275–284

```
276 Инициализирует — : Name(NAME_None) , DisplayName(NAME_None) , CPPType(NAME_None) , CPPTypeObject(nullptr) , bIsArray(false) , Direction(ERigVMPinDirection::Input) , bIsConst(false) , bIsInputVariable(false)
284 Пустое тело функции.
```

<a id="sym-730411"></a>

## FRigVMGraphFunctionArgument::FRigVMGraphFunctionArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 286 · prototype

```
UE_API FRigVMGraphFunctionArgument::FRigVMGraphFunctionArgument(const FRigVMExternalVariable & InExternalVariable)
```

[Разбор связанной реализации](symbols-0728.md#sym-727777)

<a id="sym-730412"></a>

## FRigVMGraphFunctionArgument::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 319 · prototype

```
UE_API bool FRigVMGraphFunctionArgument::IsValid() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727778)

Комментарий исходника

```
True if CPP Type or obj type is valid. May potentially load the CPP Type Object
```

<a id="sym-730413"></a>

## FRigVMGraphFunctionArgument::IsCPPTypeObjectValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 322 · prototype

```
UE_API bool FRigVMGraphFunctionArgument::IsCPPTypeObjectValid() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727779)

Комментарий исходника

```
validates and potentially loads the CPP Type Object
```

<a id="sym-730414"></a>

## FRigVMGraphFunctionArgument::IsExecuteContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 325 · prototype

```
UE_API bool FRigVMGraphFunctionArgument::IsExecuteContext() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727780)

Комментарий исходника

```
returns true if this argument is an execute context
```

<a id="sym-730415"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 327 · function

```
uint32 GetTypeHash(const FRigVMGraphFunctionArgument & Argument)
```

AST · строки 327–343

```
329 Объявляет — uint32 Hash = HashCombine(GetTypeHash(Argument.Name.ToString()), GetTypeHash(Argument.DisplayName.ToString()));
330 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.CPPType.ToString()))
331 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.CPPTypeObject))
332 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.bIsArray))
333 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.Direction))
334 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.DefaultValue))
335 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.bIsConst))
336 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Argument.bIsInputVariable))
337 Перебор — for (const TPair<FString, FText>& Pair : Argument.PathToTooltip)
339   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Pair.Key))
340   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Pair.Value.ToString()))
342 Возвращает Hash
```

<a id="sym-730416"></a>

## FRigVMGraphFunctionArgument::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 345 · function

```
bool FRigVMGraphFunctionArgument::operator ==(const FRigVMGraphFunctionArgument & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 345–348

```
347 Возвращает true
```

<a id="sym-730417"></a>

## FRigVMGraphFunctionArgument::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 350 · prototype

```
UE_API void FRigVMGraphFunctionArgument::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727781)

<a id="sym-730418"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 352 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMGraphFunctionArgument & Data)
```

Границы Ctags · строки 352–356

```
354 Вызывает Data.Serialize(Ar)
355 Возвращает Ar
```

<a id="sym-730419"></a>

## FRigVMGraphFunctionArgument::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 358 · prototype

```
UE_API FRigVMExternalVariable FRigVMGraphFunctionArgument::ToExternalVariable() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727782)

<a id="sym-730420"></a>

## FRigVMGraphFunctionHeader::FRigVMGraphFunctionHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 366 · function

```
FRigVMGraphFunctionHeader::FRigVMGraphFunctionHeader()
```

AST · строки 366–369

```
367 Инициализирует — : LibraryPointer(nullptr, FString()) , Name(NAME_None)
369 Пустое тело функции.
```

<a id="sym-730421"></a>

## FRigVMGraphFunctionHeader::IsMutable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 410 · prototype

```
UE_API bool FRigVMGraphFunctionHeader::IsMutable() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727791)

<a id="sym-730422"></a>

## FRigVMGraphFunctionHeader::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 412 · function

```
bool FRigVMGraphFunctionHeader::IsValid() const
```

Возвращает результат LibraryPointer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает LibraryPointer.IsValid()
```

<a id="sym-730423"></a>

## FRigVMGraphFunctionHeader::GetHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 414 · function

```
FString FRigVMGraphFunctionHeader::GetHash() const
```

AST · строки 414–417

```
416 Возвращает RigVMStringUtils::JoinStrings(LibraryPointer.HostObject.ToString(), Name.ToString(), TEXT(":"))
```

<a id="sym-730424"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 419 · function

```
uint32 GetTypeHash(const FRigVMGraphFunctionHeader & Header)
```

Возвращает результат GetTypeHash с аргументами Header.LibraryPointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает GetTypeHash(Header.LibraryPointer)
```

<a id="sym-730425"></a>

## FRigVMGraphFunctionHeader::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 424 · function

```
bool FRigVMGraphFunctionHeader::operator ==(const FRigVMGraphFunctionHeader & Other) const
```

Результат определяет оператор == для левого операнда LibraryPointer и правого операнда Other.LibraryPointer.

AST · строки 424–427

```
426 Возвращает LibraryPointer == Other.LibraryPointer
```

<a id="sym-730426"></a>

## FRigVMGraphFunctionHeader::GetFunctionHost

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 430 · prototype

```
UE_API IRigVMGraphFunctionHost * FRigVMGraphFunctionHeader::GetFunctionHost(bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727792)

<a id="sym-730427"></a>

## FRigVMGraphFunctionHeader::GetFunctionHostObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 431 · prototype

```
UE_API TScriptInterface<IRigVMGraphFunctionHost> FRigVMGraphFunctionHeader::GetFunctionHostObject(bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727793)

<a id="sym-730428"></a>

## FRigVMGraphFunctionHeader::GetFunctionData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 433 · prototype

```
UE_API FRigVMGraphFunctionData * FRigVMGraphFunctionHeader::GetFunctionData(bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727794)

<a id="sym-730429"></a>

## FRigVMGraphFunctionHeader::GetTooltip

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 435 · function

```
FText FRigVMGraphFunctionHeader::GetTooltip() const
```

AST · строки 435–442

```
437 Объявляет — FString TooltipStr = FString::Printf(TEXT("%s (%s)\n%s"), *Name.ToString(), *LibraryPointer.GetNodeSoftPath().GetAssetPathString(), *Description);
441 Возвращает FText::FromString(TooltipStr)
```

<a id="sym-730430"></a>

## FRigVMGraphFunctionHeader::FindGraphFunctionHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 446 · prototype

```
UE_API FRigVMGraphFunctionHeader FRigVMGraphFunctionHeader::FindGraphFunctionHeader(const FSoftObjectPath & InFunctionObjectPath,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727798)

<a id="sym-730431"></a>

## FRigVMGraphFunctionHeader::FindGraphFunctionHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 448 · prototype

```
UE_API FRigVMGraphFunctionHeader FRigVMGraphFunctionHeader::FindGraphFunctionHeader(const FSoftObjectPath & InHostObjectPath,const FName & InFunctionName,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727799)

<a id="sym-730432"></a>

## FRigVMGraphFunctionHeader::FindGraphFunctionHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 450 · prototype

```
UE_API FRigVMGraphFunctionHeader FRigVMGraphFunctionHeader::FindGraphFunctionHeader(const FRigVMGraphFunctionIdentifier & InIdentifier,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727800)

<a id="sym-730433"></a>

## FRigVMGraphFunctionHeader::FindGraphFunctionHeaderFromHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 452 · prototype

```
UE_API FRigVMGraphFunctionHeader FRigVMGraphFunctionHeader::FindGraphFunctionHeaderFromHash(const FString & InFunctionHash,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727801)

<a id="sym-730434"></a>

## FRigVMGraphFunctionHeader::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 454 · prototype

```
TArray<FRigVMExternalVariable> FRigVMGraphFunctionHeader::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727802)

<a id="sym-730435"></a>

## FRigVMGraphFunctionHeader::GetFunctionNameFromObjectPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 458 · prototype

```
UE_API FName FRigVMGraphFunctionHeader::GetFunctionNameFromObjectPath(const FString & InObjectPath,const FName & InOptionalFunctionName=NAME_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727803)

<a id="sym-730436"></a>

## FRigVMGraphFunctionData::FRigVMGraphFunctionData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 480 · function

```
FRigVMGraphFunctionData::FRigVMGraphFunctionData()
```

AST · строки 480–480

```
480 Пустое тело функции.
```

<a id="sym-730437"></a>

## FRigVMGraphFunctionData::FRigVMGraphFunctionData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 482 · function

```
FRigVMGraphFunctionData::FRigVMGraphFunctionData(const FRigVMGraphFunctionHeader & InHeader)
```

AST · строки 482–483

```
483 Инициализирует — : Header(InHeader)
483 Пустое тело функции.
```

<a id="sym-730438"></a>

## FRigVMGraphFunctionData::IsMutable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 497 · prototype

```
bool FRigVMGraphFunctionData::IsMutable() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727804)

<a id="sym-730439"></a>

## FRigVMGraphFunctionData::IsPublic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 499 · prototype

```
bool FRigVMGraphFunctionData::IsPublic() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727805)

<a id="sym-730440"></a>

## FRigVMGraphFunctionData::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 501 · function

```
bool FRigVMGraphFunctionData::operator ==(const FRigVMGraphFunctionData & Other) const
```

Результат определяет оператор == для левого операнда Header и правого операнда Other.Header.

AST · строки 501–504

```
503 Возвращает Header == Other.Header
```

<a id="sym-730441"></a>

## FRigVMGraphFunctionData::ClearCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 506 · function

```
void FRigVMGraphFunctionData::ClearCompilationData()
```

Передаёт управление CompilationData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 506–506

```
506 Вызывает CompilationData.Reset()
```

<a id="sym-730442"></a>

## FRigVMGraphFunctionData::FindFunctionData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 510 · prototype

```
FRigVMGraphFunctionData * FRigVMGraphFunctionData::FindFunctionData(const FSoftObjectPath & InHostObjectPath,const FName & InFunctionName,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727806)

<a id="sym-730443"></a>

## FRigVMGraphFunctionData::FindFunctionData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 512 · prototype

```
FRigVMGraphFunctionData * FRigVMGraphFunctionData::FindFunctionData(const FRigVMGraphFunctionIdentifier & InIdentifier,bool * bOutIsPublic=nullptr,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727807)

<a id="sym-730444"></a>

## FRigVMGraphFunctionData::GetArgumentNameFromPinHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 514 · prototype

```
FString FRigVMGraphFunctionData::GetArgumentNameFromPinHash(const FString & InPinHash)
```

[Разбор связанной реализации](symbols-0728.md#sym-727808)

<a id="sym-730445"></a>

## FRigVMGraphFunctionData::GetOperandForArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 516 · prototype

```
FRigVMOperand FRigVMGraphFunctionData::GetOperandForArgument(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727809)

<a id="sym-730446"></a>

## FRigVMGraphFunctionData::IsAnyOperandSharedAcrossArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 518 · prototype

```
bool FRigVMGraphFunctionData::IsAnyOperandSharedAcrossArguments() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727810)

<a id="sym-730447"></a>

## FRigVMGraphFunctionData::PatchSharedArgumentOperandsIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 520 · prototype

```
bool FRigVMGraphFunctionData::PatchSharedArgumentOperandsIfRequired()
```

[Разбор связанной реализации](symbols-0728.md#sym-727811)

<a id="sym-730448"></a>

## FRigVMGraphFunctionData::PatchExternalVariablesToArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 521 · prototype

```
bool FRigVMGraphFunctionData::PatchExternalVariablesToArguments()
```

[Разбор связанной реализации](symbols-0728.md#sym-727813)

<a id="sym-730449"></a>

## FRigVMReferenceNodeData::FRigVMReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionDefinition.h, строка 537 · function

```
FRigVMReferenceNodeData::FRigVMReferenceNodeData()
```

AST · строки 537–539

```
538 Инициализирует — :ReferenceNodePath(), ReferencedFunctionIdentifier()
539 Пустое тело функции.
```

<a id="sym-730450"></a>

## IRigVMGraphFunctionHost::GetRigVMGraphFunctionStore

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 26 · prototype

```
FRigVMGraphFunctionStore * IRigVMGraphFunctionHost::GetRigVMGraphFunctionStore()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-730451"></a>

## IRigVMGraphFunctionHost::GetRigVMGraphFunctionStore

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 27 · prototype

```
const FRigVMGraphFunctionStore * IRigVMGraphFunctionHost::GetRigVMGraphFunctionStore() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-730452"></a>

## FRigVMGraphFunctionStore::FindFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 45 · prototype

```
UE_API const FRigVMGraphFunctionData * FRigVMGraphFunctionStore::FindFunction(const FRigVMGraphFunctionIdentifier & InLibraryPointer,bool * bOutIsPublic=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727818)

<a id="sym-730453"></a>

## FRigVMGraphFunctionStore::FindFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 47 · prototype

```
UE_API FRigVMGraphFunctionData * FRigVMGraphFunctionStore::FindFunction(const FRigVMGraphFunctionIdentifier & InLibraryPointer,bool * bOutIsPublic=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727819)

<a id="sym-730454"></a>

## FRigVMGraphFunctionStore::FindFunctionByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 49 · prototype

```
UE_API FRigVMGraphFunctionData * FRigVMGraphFunctionStore::FindFunctionByName(const FName & Name,bool * bOutIsPublic=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727820)

<a id="sym-730455"></a>

## FRigVMGraphFunctionStore::ContainsFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 51 · prototype

```
UE_API bool FRigVMGraphFunctionStore::ContainsFunction(const FRigVMGraphFunctionIdentifier & InLibraryPointer) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727823)

<a id="sym-730456"></a>

## FRigVMGraphFunctionStore::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 53 · prototype

```
UE_API bool FRigVMGraphFunctionStore::IsFunctionPublic(const FRigVMGraphFunctionIdentifier & InLibraryPointer) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727824)

<a id="sym-730457"></a>

## FRigVMGraphFunctionStore::AddFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 55 · prototype

```
UE_API FRigVMGraphFunctionData * FRigVMGraphFunctionStore::AddFunction(const FRigVMGraphFunctionHeader & FunctionHeader,bool bIsPublic)
```

[Разбор связанной реализации](symbols-0728.md#sym-727825)

<a id="sym-730458"></a>

## FRigVMGraphFunctionStore::RemoveFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 57 · prototype

```
UE_API bool FRigVMGraphFunctionStore::RemoveFunction(const FRigVMGraphFunctionIdentifier & InLibraryPointer,bool * bIsPublic=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727826)

<a id="sym-730459"></a>

## FRigVMGraphFunctionStore::MarkFunctionAsPublic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 59 · prototype

```
UE_API bool FRigVMGraphFunctionStore::MarkFunctionAsPublic(const FRigVMGraphFunctionIdentifier & InLibraryPointer,bool bIsPublic)
```

[Разбор связанной реализации](symbols-0728.md#sym-727829)

<a id="sym-730460"></a>

## FRigVMGraphFunctionStore::UpdateFunctionInterface

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 61 · prototype

```
UE_API FRigVMGraphFunctionData * FRigVMGraphFunctionStore::UpdateFunctionInterface(const FRigVMGraphFunctionHeader & Header)
```

[Разбор связанной реализации](symbols-0728.md#sym-727831)

<a id="sym-730461"></a>

## FRigVMGraphFunctionStore::UpdateDependencies

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 63 · prototype

```
UE_API bool FRigVMGraphFunctionStore::UpdateDependencies(const FRigVMGraphFunctionIdentifier & InLibraryPointer,TMap<FRigVMGraphFunctionIdentifier,uint32> & Dependencies)
```

[Разбор связанной реализации](symbols-0728.md#sym-727832)

<a id="sym-730462"></a>

## FRigVMGraphFunctionStore::UpdateExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 65 · prototype

```
UE_API bool FRigVMGraphFunctionStore::UpdateExternalVariables(const FRigVMGraphFunctionIdentifier & InLibraryPointer,TArray<FRigVMExternalVariable> InExternalVariables)
```

[Разбор связанной реализации](symbols-0728.md#sym-727833)

<a id="sym-730463"></a>

## FRigVMGraphFunctionStore::UpdateFunctionCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 67 · prototype

```
UE_API bool FRigVMGraphFunctionStore::UpdateFunctionCompilationData(const FRigVMGraphFunctionIdentifier & InLibraryPointer,const FRigVMFunctionCompilationData & CompilationData)
```

[Разбор связанной реализации](symbols-0728.md#sym-727840)

<a id="sym-730464"></a>

## FRigVMGraphFunctionStore::RemoveFunctionCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 69 · prototype

```
UE_API bool FRigVMGraphFunctionStore::RemoveFunctionCompilationData(const FRigVMGraphFunctionIdentifier & InLibraryPointer)
```

[Разбор связанной реализации](symbols-0728.md#sym-727841)

<a id="sym-730465"></a>

## FRigVMGraphFunctionStore::RemoveAllCompilationData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 71 · prototype

```
UE_API bool FRigVMGraphFunctionStore::RemoveAllCompilationData()
```

[Разбор связанной реализации](symbols-0728.md#sym-727842)

<a id="sym-730466"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 73 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMGraphFunctionStore & Host)
```

Границы Ctags · строки 73–89

```
75 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, TEXT("FRigVMGraphFunctionStore"))
77 Операция — Ar << Host.PublicFunctions
78 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("PublicFunctions"))
82 Если (Ar.IsObjectReferenceCollector())
84   Операция — Ar << Host.PrivateFunctions
85   Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("PrivateFunctions"))
88 Возвращает Ar
```

<a id="sym-730467"></a>

## FRigVMGraphFunctionStore::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 91 · function

```
void FRigVMGraphFunctionStore::PostLoad()
```

AST · строки 91–98

```
93 Перебор — for(FRigVMGraphFunctionData& Function: PublicFunctions)
95   Вызывает Function.PatchSharedArgumentOperandsIfRequired()
96   Вызывает Function.PatchExternalVariablesToArguments()
```

<a id="sym-730468"></a>

## FRigVMGraphFunctionStore::FindFunctionImpl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionHost.h, строка 102 · prototype

```
UE_API const FRigVMGraphFunctionData * FRigVMGraphFunctionStore::FindFunctionImpl(const FRigVMGraphFunctionIdentifier & InLibraryPointer,bool * bOutIsPublic=nullptr) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727815)

<a id="sym-730469"></a>

## FRigVMGraphFunctionIdentifier::FRigVMGraphFunctionIdentifier

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 30 · function

```
FRigVMGraphFunctionIdentifier::FRigVMGraphFunctionIdentifier()
```

AST · строки 30–31

```
31 Инициализирует — : LibraryNodePath(FString()), HostObject(nullptr)
31 Пустое тело функции.
```

<a id="sym-730470"></a>

## FRigVMGraphFunctionIdentifier::FRigVMGraphFunctionIdentifier

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 33 · function

```
FRigVMGraphFunctionIdentifier::FRigVMGraphFunctionIdentifier(FSoftObjectPath InHostObject,FString InLibraryNodePath)
```

AST · строки 33–34

```
34 Инициализирует — : LibraryNodePath(InLibraryNodePath), HostObject(InHostObject)
34 Пустое тело функции.
```

<a id="sym-730471"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 36 · function

```
uint32 GetTypeHash(const FRigVMGraphFunctionIdentifier & Pointer)
```

AST · строки 36–39

```
38 Возвращает HashCombine(GetTypeHash(Pointer.GetLibraryNodePath()), GetTypeHash(Pointer.HostObject.ToString()))
```

<a id="sym-730472"></a>

## FRigVMGraphFunctionIdentifier::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 41 · function

```
bool FRigVMGraphFunctionIdentifier::operator ==(const FRigVMGraphFunctionIdentifier & Other) const
```

AST · строки 41–44

```
43 Возвращает HostObject == Other.HostObject && GetNodeSoftPath().GetSubPathString() == Other.GetNodeSoftPath().GetSubPathString()
```

<a id="sym-730473"></a>

## FRigVMGraphFunctionIdentifier::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 46 · function

```
bool FRigVMGraphFunctionIdentifier::IsValid() const
```

AST · строки 46–49

```
48 Возвращает !HostObject.IsNull() && (!GetLibraryNodePath().IsEmpty())
```

<a id="sym-730474"></a>

## FRigVMGraphFunctionIdentifier::GetFunctionName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 51 · function

```
FString FRigVMGraphFunctionIdentifier::GetFunctionName() const
```

AST · строки 51–63

```
53 Если (IsValid())
55   Объявляет — const FString Path = GetLibraryNodePath();
56   Объявляет — FString NodeName;
57   Если (Path.Split(TEXT("."), nullptr, &NodeName, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
59     Возвращает NodeName
62 Возвращает FString()
```

<a id="sym-730475"></a>

## FRigVMGraphFunctionIdentifier::GetFunctionFName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 65 · function

```
FName FRigVMGraphFunctionIdentifier::GetFunctionFName() const
```

AST · строки 65–72

```
67 Если (!IsValid())
69   Возвращает NAME_None
71 Возвращает *GetFunctionName()
```

<a id="sym-730476"></a>

## FRigVMGraphFunctionIdentifier::GetLibraryNodePath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 74 · function

```
FString & FRigVMGraphFunctionIdentifier::GetLibraryNodePath() const
```

Границы Ctags · строки 74–81

```
76 Если (LibraryNodePath.IsEmpty() && LibraryNode_DEPRECATED.IsValid())
78   Записывает в LibraryNodePath значение LibraryNode_DEPRECATED.ToString()
80 Возвращает LibraryNodePath
```

<a id="sym-730477"></a>

## FRigVMGraphFunctionIdentifier::SetLibraryNodePath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 83 · function

```
void FRigVMGraphFunctionIdentifier::SetLibraryNodePath(const FString & InPath)
```

Выполняет присваивание LibraryNodePath из InPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в LibraryNodePath значение InPath
```

<a id="sym-730478"></a>

## FRigVMGraphFunctionIdentifier::GetNodeSoftPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 88 · function

```
FSoftObjectPath FRigVMGraphFunctionIdentifier::GetNodeSoftPath() const
```

Возвращает результат GetLibraryNodePath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetLibraryNodePath()
```

<a id="sym-730479"></a>

## FRigVMGraphFunctionIdentifier::GetAssetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 94 · prototype

```
UE_API FAssetData FRigVMGraphFunctionIdentifier::GetAssetData() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727785)

<a id="sym-730480"></a>

## FRigVMGraphFunctionIdentifier::IsVariant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 99 · prototype

```
UE_API bool FRigVMGraphFunctionIdentifier::IsVariant() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727786)

<a id="sym-730481"></a>

## FRigVMGraphFunctionIdentifier::GetVariants

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 100 · prototype

```
UE_API TArray<FRigVMVariantRef> FRigVMGraphFunctionIdentifier::GetVariants(bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727787)

<a id="sym-730482"></a>

## FRigVMGraphFunctionIdentifier::GetVariantIdentifiers

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 101 · prototype

```
UE_API TArray<FRigVMGraphFunctionIdentifier> FRigVMGraphFunctionIdentifier::GetVariantIdentifiers(bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727789)

<a id="sym-730483"></a>

## FRigVMGraphFunctionIdentifier::IsVariantOf

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMGraphFunctionIdentifier.h, строка 102 · prototype

```
UE_API bool FRigVMGraphFunctionIdentifier::IsVariantOf(const FRigVMGraphFunctionIdentifier & InOther) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727790)

<a id="sym-730484"></a>

## FRigVMLogSettings::FRigVMLogSettings

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 12 · function

```
FRigVMLogSettings::FRigVMLogSettings(EMessageSeverity::Type InSeverity,bool InLogOnce=true)
```

AST · строки 12–15

```
13 Инициализирует — : Severity(InSeverity) , bLogOnce(InLogOnce)
15 Пустое тело функции.
```

<a id="sym-730485"></a>

## FRigVMLog::FRigVMLog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 25 · function

```
FRigVMLog::FRigVMLog()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-730486"></a>

## FRigVMLog::~FRigVMLog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 26 · prototype

```
FRigVMLog::~FRigVMLog()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-730487"></a>

## FRigVMLog::FLogEntry::FLogEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 31 · function

```
FRigVMLog::FLogEntry::FLogEntry(EMessageSeverity::Type InSeverity,const FName & InFunctionName,int32 InInstructionIndex,const FString & InMessage)
```

AST · строки 31–36

```
32 Инициализирует — : Severity(InSeverity) , FunctionName(InFunctionName) , InstructionIndex(InInstructionIndex) , Message(InMessage)
36 Пустое тело функции.
```

<a id="sym-730488"></a>

## FRigVMLog::GetEntries

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 46 · prototype

```
UE_API TArray<FLogEntry> FRigVMLog::GetEntries(EMessageSeverity::Type InSeverity=EMessageSeverity::Info,bool bIncludeHigherSeverity=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-730489"></a>

## FRigVMLog::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 49 · prototype

```
UE_API void FRigVMLog::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727845)

<a id="sym-730490"></a>

## FRigVMLog::Report

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 50 · prototype

```
UE_API void FRigVMLog::Report(const FRigVMLogSettings & InLogSettings,const FName & InFunctionName,int32 InInstructionIndex,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0728.md#sym-727846)

<a id="sym-730491"></a>

## FRigVMLog::RemoveRedundantEntries

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMLog.h, строка 53 · prototype

```
UE_API void FRigVMLog::RemoveRedundantEntries()
```

[Разбор связанной реализации](symbols-0728.md#sym-727847)

<a id="sym-730492"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigVMMemory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-730493"></a>

## RigVM::ZeroPaddedMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 53 · function

```
void RigVM::ZeroPaddedMemory(void * InFirstMember,const void * InSecondMember)
```

AST · строки 53–62

```
55 Объявляет — char* FirstMember = static_cast<char*>(InFirstMember);
56 Объявляет — const char* SecondMember = static_cast<const char*>(InSecondMember);
57 Обновляет FirstMember операцией += с sizeof(T)
58 Если (FirstMember < InSecondMember)
60   Вызывает FPlatformMemory::Memzero(FirstMember, SecondMember - FirstMember)
```

<a id="sym-730494"></a>

## FRigVMInstructionSetExecuteState::FRigVMInstructionSetExecuteState

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 72 · function

```
FRigVMInstructionSetExecuteState::FRigVMInstructionSetExecuteState()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-730495"></a>

## FRigVMInstructionSetExecuteState::RequiresExecute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 76 · prototype

```
bool FRigVMInstructionSetExecuteState::RequiresExecute(const uint32 & InSliceHash,const uint32 & InHashForLazyBranch)
```

[Разбор связанной реализации](symbols-0728.md#sym-727849)

<a id="sym-730496"></a>

## FRigVMOperand::FRigVMOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 99 · function

```
FRigVMOperand::FRigVMOperand()
```

AST · строки 99–104

```
100 Инициализирует — : MemoryType(ERigVMMemoryType::Work) , RegisterIndex(UINT16_MAX) , RegisterOffset(UINT16_MAX)
103 Пустое тело функции.
```

<a id="sym-730497"></a>

## FRigVMOperand::FRigVMOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 106 · function

```
FRigVMOperand::FRigVMOperand(ERigVMMemoryType InMemoryType,int32 InRegisterIndex,int32 InRegisterOffset=INDEX_NONE)
```

AST · строки 106–111

```
107 Инициализирует — : MemoryType(InMemoryType) , RegisterIndex(InRegisterIndex < 0 ? UINT16_MAX : (uint16)InRegisterIndex) , RegisterOffset(InRegisterOffset < 0 ? UINT16_MAX : (uint16)InRegisterOffset)
110 Пустое тело функции.
```

<a id="sym-730498"></a>

## FRigVMOperand::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 113 · function

```
bool FRigVMOperand::operator ==(const FRigVMOperand & InOther) const
```

AST · строки 113–118

```
115 Возвращает MemoryType == InOther.MemoryType && RegisterIndex == InOther.RegisterIndex && RegisterOffset == InOther.RegisterOffset
```

<a id="sym-730499"></a>

## FRigVMOperand::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 120 · function

```
bool FRigVMOperand::operator !=(const FRigVMOperand & InOther) const
```

AST · строки 120–123

```
122 Возвращает !(*this == InOther)
```

<a id="sym-730500"></a>

## FRigVMOperand::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 126 · function

```
bool FRigVMOperand::IsValid() const
```

Результат определяет оператор != для левого операнда RegisterIndex и правого операнда UINT16_MAX.

AST · строки 126–126

```
126 Возвращает RegisterIndex != UINT16_MAX
```

<a id="sym-730501"></a>

## FRigVMOperand::GetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 129 · function

```
ERigVMMemoryType FRigVMOperand::GetMemoryType() const
```

AST · строки 129–129

```
129 Возвращает MemoryType
```

<a id="sym-730502"></a>

## FRigVMOperand::GetContainerIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 133 · function

```
int32 FRigVMOperand::GetContainerIndex() const
```

AST · строки 133–145

```
135 Если (MemoryType == ERigVMMemoryType::External)
137   Возвращает (int32)ERigVMMemoryType::Work
140 Если (MemoryType == ERigVMMemoryType::Debug)
142   Возвращает 2
144 Возвращает (int32)MemoryType
```

<a id="sym-730503"></a>

## FRigVMOperand::GetRegisterIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 148 · function

```
int32 FRigVMOperand::GetRegisterIndex() const
```

AST · строки 148–148

```
148 Возвращает RegisterIndex == UINT16_MAX ? INDEX_NONE : (int32)RegisterIndex
```

<a id="sym-730504"></a>

## FRigVMOperand::GetRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 151 · function

```
int32 FRigVMOperand::GetRegisterOffset() const
```

AST · строки 151–151

```
151 Возвращает RegisterOffset == UINT16_MAX ? INDEX_NONE : (int32)RegisterOffset
```

<a id="sym-730505"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 153 · function

```
uint32 GetTypeHash(const FRigVMOperand & Operand)
```

AST · строки 153–156

```
155 Возвращает HashCombine(HashCombine((uint32)Operand.MemoryType, (uint32)Operand.RegisterIndex), (uint32)Operand.RegisterOffset)
```

<a id="sym-730506"></a>

## FRigVMOperand::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 158 · prototype

```
void FRigVMOperand::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727850)

<a id="sym-730507"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 159 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMOperand & P)
```

Границы Ctags · строки 159–163

```
161 Вызывает P.Serialize(Ar)
162 Возвращает Ar
```

<a id="sym-730508"></a>

## FRigVMOperand::ZeroPaddedMemoryIfNeeded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 165 · function

```
void FRigVMOperand::ZeroPaddedMemoryIfNeeded(FRigVMOperand * InOperand)
```

Передаёт управление RigVM::ZeroPaddedMemory с аргументами &InOperand->MemoryType, &InOperand->RegisterIndex. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает RigVM::ZeroPaddedMemory(&InOperand->MemoryType, &InOperand->RegisterIndex)
```

<a id="sym-730509"></a>

## FRigVMOperand::ToString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 170 · prototype

```
FString FRigVMOperand::ToString() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727851)

<a id="sym-730510"></a>

## FRigVMMemoryStorageImportErrorContext::FRigVMMemoryStorageImportErrorContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 204 · function

```
FRigVMMemoryStorageImportErrorContext::FRigVMMemoryStorageImportErrorContext(bool InLogErrors=true)
```

AST · строки 204–209

```
205 Инициализирует — : FOutputDevice() , bLogErrors(InLogErrors) , NumErrors(0)
208 Пустое тело функции.
```

<a id="sym-730511"></a>

## FRigVMMemoryStorageImportErrorContext::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryCommon.h, строка 211 · prototype

```
void FRigVMMemoryStorageImportErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0728.md#sym-727852)

<a id="sym-730512"></a>

## FRigVMRegister::FRigVMRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 58 · function

```
FRigVMRegister::FRigVMRegister()
```

AST · строки 58–75

```
59 Инициализирует — : Type(ERigVMRegisterType::Invalid) , ByteIndex(INDEX_NONE) , ElementSize(0) , ElementCount(0) , SliceCount(1) , AlignmentBytes(0) , TrailingBytes(0) , Name(NAME_None) , ScriptStructIndex(INDEX_NONE) , bIsArray(false) , bIsDynamic(false) #if WITH_EDITORONLY_DATA , BaseCPPType(NAME_None) , BaseCPPTypeObject(nullptr)
74 Пустое тело функции.
```

<a id="sym-730513"></a>

## FRigVMRegister::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 143 · prototype

```
UE_API void FRigVMRegister::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727853)

<a id="sym-730514"></a>

## FRigVMRegister::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 144 · prototype

```
UE_API void FRigVMRegister::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727854)

<a id="sym-730515"></a>

## FRigVMRegister::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 145 · prototype

```
UE_API void FRigVMRegister::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727855)

<a id="sym-730516"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 146 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMRegister & P)
```

Границы Ctags · строки 146–150

```
148 Вызывает P.Serialize(Ar)
149 Возвращает Ar
```

<a id="sym-730517"></a>

## FRigVMRegister::IsDynamic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 153 · function

```
bool FRigVMRegister::IsDynamic() const
```

AST · строки 153–153

```
153 Возвращает bIsDynamic
```

<a id="sym-730518"></a>

## FRigVMRegister::IsNestedDynamic

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 156 · function

```
bool FRigVMRegister::IsNestedDynamic() const
```

AST · строки 156–156

```
156 Возвращает bIsDynamic && bIsArray
```

<a id="sym-730519"></a>

## FRigVMRegister::GetWorkByteIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 161 · function

```
uint64 FRigVMRegister::GetWorkByteIndex(int32 InSliceIndex=0) const
```

AST · строки 161–165

```
163 Вызывает ensure(InSliceIndex >= 0)
164 Возвращает ByteIndex + ((uint64)InSliceIndex * GetNumBytesPerSlice())
```

<a id="sym-730520"></a>

## FRigVMRegister::GetFirstAllocatedByte

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 168 · function

```
uint64 FRigVMRegister::GetFirstAllocatedByte() const
```

AST · строки 168–171

```
170 Возвращает ByteIndex - (uint64)AlignmentBytes
```

<a id="sym-730521"></a>

## FRigVMRegister::GetAlignmentBytes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 174 · function

```
uint8 FRigVMRegister::GetAlignmentBytes() const
```

AST · строки 174–174

```
174 Возвращает AlignmentBytes
```

<a id="sym-730522"></a>

## FRigVMRegister::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 177 · function

```
bool FRigVMRegister::IsArray() const
```

AST · строки 177–177

```
177 Возвращает bIsArray || (ElementCount > 1)
```

<a id="sym-730523"></a>

## FRigVMRegister::GetAllocatedBytes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 180 · function

```
uint16 FRigVMRegister::GetAllocatedBytes() const
```

AST · строки 180–180

```
180 Возвращает ElementCount * ElementSize * SliceCount + (uint16)AlignmentBytes + TrailingBytes
```

<a id="sym-730524"></a>

## FRigVMRegister::GetNumBytesPerSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 183 · function

```
uint16 FRigVMRegister::GetNumBytesPerSlice() const
```

AST · строки 183–183

```
183 Возвращает ElementCount * ElementSize
```

<a id="sym-730525"></a>

## FRigVMRegister::GetNumBytesAllSlices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 186 · function

```
uint16 FRigVMRegister::GetNumBytesAllSlices() const
```

AST · строки 186–186

```
186 Возвращает ElementCount * ElementSize * SliceCount
```

<a id="sym-730526"></a>

## FRigVMRegister::GetTotalElementCount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 189 · function

```
uint32 FRigVMRegister::GetTotalElementCount() const
```

AST · строки 189–189

```
189 Возвращает (uint32)ElementCount * (uint32)SliceCount
```

<a id="sym-730527"></a>

## FRigVMRegisterOffset::FRigVMRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 205 · function

```
FRigVMRegisterOffset::FRigVMRegisterOffset()
```

AST · строки 205–215

```
206 Инициализирует — : Segments() , Type(ERigVMRegisterType::Invalid) , CPPType(NAME_None) , ScriptStruct(nullptr) , ParentScriptStruct(nullptr) , ArrayIndex(0) , ElementSize(0) , CachedSegmentPath()
214 Пустое тело функции.
```

<a id="sym-730528"></a>

## FRigVMRegisterOffset::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 217 · prototype

```
UE_API void FRigVMRegisterOffset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727856)

<a id="sym-730529"></a>

## FRigVMRegisterOffset::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 218 · prototype

```
UE_API void FRigVMRegisterOffset::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727857)

<a id="sym-730530"></a>

## FRigVMRegisterOffset::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 219 · prototype

```
UE_API void FRigVMRegisterOffset::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727858)

<a id="sym-730531"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 220 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMRegisterOffset & P)
```

Границы Ctags · строки 220–224

```
222 Вызывает P.Serialize(Ar)
223 Возвращает Ar
```

<a id="sym-730532"></a>

## FRigVMRegisterOffset::FRigVMRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 227 · prototype

```
UE_API FRigVMRegisterOffset::FRigVMRegisterOffset(UScriptStruct * InScriptStruct,const FString & InSegmentPath,int32 InInitialOffset=0,uint16 InElementSize=0,const FName & InCPPType=NAME_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727859)

Комментарий исходника

```
constructs a path given a struct and a segment path
```

<a id="sym-730533"></a>

## FRigVMRegisterOffset::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 230 · prototype

```
UE_API uint8 * FRigVMRegisterOffset::GetData(uint8 * InContainer) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727862)

Комментарий исходника

```
returns the data pointer within a container
```

<a id="sym-730534"></a>

## FRigVMRegisterOffset::GetSegments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 233 · function

```
const TArray<int32> & FRigVMRegisterOffset::GetSegments() const
```

Границы Ctags · строки 233–233

```
233 Возвращает Segments
```

<a id="sym-730535"></a>

## FRigVMRegisterOffset::ContainsArraySegment

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 238 · prototype

```
UE_API bool FRigVMRegisterOffset::ContainsArraySegment() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727863)

Комментарий исходника

```
returns true if this register offset contains an array segment.
this means the register offset has to traverse a pointer and
cannot be cached / collapsed easily
```

<a id="sym-730536"></a>

## FRigVMRegisterOffset::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 240 · prototype

```
UE_API bool FRigVMRegisterOffset::operator ==(const FRigVMRegisterOffset & InOther) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727864)

<a id="sym-730537"></a>

## FRigVMRegisterOffset::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 242 · function

```
bool FRigVMRegisterOffset::IsValid() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ERigVMRegisterType::Invalid.

AST · строки 242–242

```
242 Возвращает Type != ERigVMRegisterType::Invalid
```

<a id="sym-730538"></a>

## FRigVMRegisterOffset::GetType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 243 · function

```
ERigVMRegisterType FRigVMRegisterOffset::GetType() const
```

AST · строки 243–243

```
243 Возвращает Type
```

<a id="sym-730539"></a>

## FRigVMRegisterOffset::GetCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 244 · function

```
FName FRigVMRegisterOffset::GetCPPType() const
```

AST · строки 244–244

```
244 Возвращает CPPType
```

<a id="sym-730540"></a>

## FRigVMRegisterOffset::GetCachedSegmentPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 245 · function

```
FString FRigVMRegisterOffset::GetCachedSegmentPath() const
```

AST · строки 245–245

```
245 Возвращает CachedSegmentPath
```

<a id="sym-730541"></a>

## FRigVMRegisterOffset::GetArrayIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 246 · function

```
int32 FRigVMRegisterOffset::GetArrayIndex() const
```

AST · строки 246–246

```
246 Возвращает ArrayIndex
```

<a id="sym-730542"></a>

## FRigVMRegisterOffset::GetElementSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 247 · prototype

```
UE_API uint16 FRigVMRegisterOffset::GetElementSize() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727866)

<a id="sym-730543"></a>

## FRigVMRegisterOffset::SetElementSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 248 · function

```
void FRigVMRegisterOffset::SetElementSize(uint16 InElementSize)
```

Выполняет присваивание ElementSize из InElementSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в ElementSize значение InElementSize
```

<a id="sym-730544"></a>

## FRigVMRegisterOffset::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 249 · prototype

```
UE_API UScriptStruct * FRigVMRegisterOffset::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727865)

<a id="sym-730545"></a>

## FRigVMMemoryContainer::FRigVMMemoryContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 324 · prototype

```
UE_API FRigVMMemoryContainer::FRigVMMemoryContainer(bool bInUseNames=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727869)

<a id="sym-730546"></a>

## FRigVMMemoryContainer::FRigVMMemoryContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 326 · prototype

```
UE_API FRigVMMemoryContainer::FRigVMMemoryContainer(const FRigVMMemoryContainer & Other)
```

[Разбор связанной реализации](symbols-0728.md#sym-727870)

<a id="sym-730547"></a>

## FRigVMMemoryContainer::~FRigVMMemoryContainer

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 327 · prototype

```
UE_API FRigVMMemoryContainer::~FRigVMMemoryContainer()
```

[Разбор связанной реализации](symbols-0728.md#sym-727871)

<a id="sym-730548"></a>

## FRigVMMemoryContainer::CopyRegisters

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 329 · prototype

```
UE_API bool FRigVMMemoryContainer::CopyRegisters(const FRigVMMemoryContainer & InOther)
```

[Разбор связанной реализации](symbols-0728.md#sym-727872)

<a id="sym-730549"></a>

## FRigVMMemoryContainer::operator =

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 330 · prototype

```
UE_API FRigVMMemoryContainer & FRigVMMemoryContainer::operator =(const FRigVMMemoryContainer & InOther)
```

[Разбор связанной реализации](symbols-0728.md#sym-727873)

<a id="sym-730550"></a>

## FRigVMMemoryContainer::GetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 333 · function

```
ERigVMMemoryType FRigVMMemoryContainer::GetMemoryType() const
```

AST · строки 333–333

```
333 Возвращает MemoryType
```

<a id="sym-730551"></a>

## FRigVMMemoryContainer::SetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 336 · function

```
void FRigVMMemoryContainer::SetMemoryType(ERigVMMemoryType InMemoryType)
```

Выполняет присваивание MemoryType из InMemoryType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–336

```
336 Записывает в MemoryType значение InMemoryType
```

<a id="sym-730552"></a>

## FRigVMMemoryContainer::SupportsNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 339 · function

```
bool FRigVMMemoryContainer::SupportsNames() const
```

AST · строки 339–339

```
339 Возвращает bUseNameMap
```

<a id="sym-730553"></a>

## FRigVMMemoryContainer::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 342 · function

```
int32 FRigVMMemoryContainer::Num() const
```

Возвращает результат Registers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает Registers.Num()
```

<a id="sym-730554"></a>

## FRigVMMemoryContainer::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 345 · prototype

```
UE_API void FRigVMMemoryContainer::Reset()
```

[Разбор связанной реализации](symbols-0728.md#sym-727877)

Комментарий исходника

```
resets the container but maintains storage.
```

<a id="sym-730555"></a>

## FRigVMMemoryContainer::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 348 · prototype

```
UE_API void FRigVMMemoryContainer::Empty()
```

[Разбор связанной реализации](symbols-0728.md#sym-727878)

Комментарий исходника

```
resets the container and removes all storage.
```

<a id="sym-730556"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 351 · function

```
const FRigVMRegister & FRigVMMemoryContainer::operator [](int32 InIndex) const
```

Возвращает результат GetRegister с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–351

```
351 Возвращает GetRegister(InIndex)
```

<a id="sym-730557"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 354 · function

```
FRigVMRegister & FRigVMMemoryContainer::operator [](int32 InIndex)
```

Возвращает результат GetRegister с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 354–354

```
354 Возвращает GetRegister(InIndex)
```

<a id="sym-730558"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 357 · function

```
const FRigVMRegister & FRigVMMemoryContainer::operator [](const FRigVMOperand & InArg) const
```

Возвращает результат GetRegister с аргументами InArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–357

```
357 Возвращает GetRegister(InArg)
```

<a id="sym-730559"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 360 · function

```
FRigVMRegister & FRigVMMemoryContainer::operator [](const FRigVMOperand & InArg)
```

Возвращает результат GetRegister с аргументами InArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 360–360

```
360 Возвращает GetRegister(InArg)
```

<a id="sym-730560"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 363 · function

```
const FRigVMRegister & FRigVMMemoryContainer::operator [](const FName & InName) const
```

Возвращает результат GetRegister с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 363–363

```
363 Возвращает GetRegister(InName)
```

<a id="sym-730561"></a>

## FRigVMMemoryContainer::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 366 · function

```
FRigVMRegister & FRigVMMemoryContainer::operator [](const FName & InName)
```

Возвращает результат GetRegister с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–366

```
366 Возвращает GetRegister(InName)
```

<a id="sym-730562"></a>

## FRigVMMemoryContainer::begin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 368 · function

```
TArray<FRigVMRegister>::RangedForIteratorType FRigVMMemoryContainer::begin()
```

Возвращает результат Registers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает Registers.begin()
```

<a id="sym-730563"></a>

## FRigVMMemoryContainer::begin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 369 · function

```
TArray<FRigVMRegister>::RangedForConstIteratorType FRigVMMemoryContainer::begin() const
```

Возвращает результат Registers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает Registers.begin()
```

<a id="sym-730564"></a>

## FRigVMMemoryContainer::end

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 370 · function

```
TArray<FRigVMRegister>::RangedForIteratorType FRigVMMemoryContainer::end()
```

Возвращает результат Registers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает Registers.end()
```

<a id="sym-730565"></a>

## FRigVMMemoryContainer::end

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 371 · function

```
TArray<FRigVMRegister>::RangedForConstIteratorType FRigVMMemoryContainer::end() const
```

Возвращает результат Registers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает Registers.end()
```

<a id="sym-730566"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 374 · function

```
const FRigVMRegister & FRigVMMemoryContainer::GetRegister(int32 InIndex) const
```

Возвращает результат индексирования Registers значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Registers.

Границы Ctags · строки 374–374

```
374 Возвращает Registers[InIndex]
```

<a id="sym-730567"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 377 · function

```
FRigVMRegister & FRigVMMemoryContainer::GetRegister(int32 InIndex)
```

Возвращает результат индексирования Registers значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Registers.

Границы Ctags · строки 377–377

```
377 Возвращает Registers[InIndex]
```

<a id="sym-730568"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 380 · function

```
const FRigVMRegister & FRigVMMemoryContainer::GetRegister(const FRigVMOperand & InArg) const
```

Границы Ctags · строки 380–380

```
380 Возвращает Registers[InArg.GetRegisterIndex()]
```

<a id="sym-730569"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 383 · function

```
FRigVMRegister & FRigVMMemoryContainer::GetRegister(const FRigVMOperand & InArg)
```

Границы Ctags · строки 383–383

```
383 Возвращает Registers[InArg.GetRegisterIndex()]
```

<a id="sym-730570"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 386 · function

```
const FRigVMRegister & FRigVMMemoryContainer::GetRegister(const FName & InName) const
```

Границы Ctags · строки 386–386

```
386 Возвращает Registers[GetIndex(InName)]
```

<a id="sym-730571"></a>

## FRigVMMemoryContainer::GetRegister

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 389 · function

```
FRigVMRegister & FRigVMMemoryContainer::GetRegister(const FName & InName)
```

Границы Ctags · строки 389–389

```
389 Возвращает Registers[GetIndex(InName)]
```

<a id="sym-730572"></a>

## FRigVMMemoryContainer::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 391 · prototype

```
UE_API void FRigVMMemoryContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727874)

<a id="sym-730573"></a>

## FRigVMMemoryContainer::Save

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 392 · prototype

```
UE_API void FRigVMMemoryContainer::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727875)

<a id="sym-730574"></a>

## FRigVMMemoryContainer::Load

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 393 · prototype

```
UE_API void FRigVMMemoryContainer::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727876)

<a id="sym-730575"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 394 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMMemoryContainer & P)
```

Границы Ctags · строки 394–398

```
396 Вызывает P.Serialize(Ar)
397 Возвращает Ar
```

<a id="sym-730576"></a>

## FRigVMMemoryContainer::GetOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 402 · function

```
FRigVMOperand FRigVMMemoryContainer::GetOperand(int32 InRegisterIndex,int32 InRegisterOffset)
```

AST · строки 402–406

```
404 Вызывает ensure(Registers.IsValidIndex(InRegisterIndex))
405 Возвращает FRigVMOperand(MemoryType, InRegisterIndex, InRegisterOffset)
```

<a id="sym-730577"></a>

## FRigVMMemoryContainer::GetOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 410 · function

```
FRigVMOperand FRigVMMemoryContainer::GetOperand(int32 InRegisterIndex,const FString & InSegmentPath=FString (),int32 InArrayElement=INDEX_NONE)
```

AST · строки 410–425

```
412 Вызывает ensure(Registers.IsValidIndex(InRegisterIndex))
414 Объявляет — UScriptStruct* ScriptStruct = GetScriptStruct(InRegisterIndex);
416 Объявляет — int32 InitialOffset = 0;
417 Объявляет — int32 ElementSize = 0;
418 Если (InArrayElement != INDEX_NONE)
420   Записывает в InitialOffset значение InArrayElement * Registers[InRegisterIndex].ElementSize
421   Записывает в ElementSize значение Registers[InRegisterIndex].ElementSize
424 Возвращает GetOperand(InRegisterIndex, GetOrAddRegisterOffset(InRegisterIndex, ScriptStruct, InSegmentPath, InitialOffset, ElementSize))
```

<a id="sym-730578"></a>

## FRigVMMemoryContainer::GetDataPtr

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 429 · function

```
uint8 * FRigVMMemoryContainer::GetDataPtr(const FRigVMRegister & Register,int32 InRegisterOffset=INDEX_NONE,int32 InSliceIndex=0,bool bArrayContent=false) const
```

AST · строки 429–476

```
431 Если (Register.ElementCount == 0 && !Register.IsNestedDynamic())
433   Возвращает nullptr
436 Объявляет — uint8* Ptr = nullptr;
437 Если (Register.IsDynamic())
439   Записывает в Ptr значение (uint8*)&Data[static_cast<int32>(Register.GetWorkByteIndex())]
441   Если (Register.IsNestedDynamic())
443     Объявляет — FRigVMNestedByteArray* ArrayStorage = (FRigVMNestedByteArray*)Ptr;
444     Записывает в Ptr значение (uint8*)ArrayStorage->GetData()
446     Если (Ptr)
448       Записывает в Ptr значение Ptr + InSliceIndex * sizeof(FRigVMByteArray)
449       Если (Ptr && bArrayContent)
451         Записывает в Ptr значение ((FRigVMByteArray*)Ptr)->GetData()
455   Иначе
455     Если (bArrayContent)
457       Объявляет — FRigVMByteArray* ArrayStorage = (FRigVMByteArray*)Ptr;
458       Записывает в Ptr значение (uint8*)ArrayStorage->GetData()
460       Если (Ptr)
462         Записывает в Ptr значение Ptr + InSliceIndex * Register.GetNumBytesPerSlice()
466 Иначе
468   Записывает в Ptr значение (uint8*)&Data[static_cast<int32>(Register.GetWorkByteIndex(InSliceIndex))]
471 Если (InRegisterOffset != INDEX_NONE && Ptr != nullptr)
473   Записывает в Ptr значение RegisterOffsets[InRegisterOffset].GetData(Ptr)
475 Возвращает Ptr
```

<a id="sym-730579"></a>

## FRigVMMemoryContainer::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 481 · function

```
UScriptStruct * FRigVMMemoryContainer::GetScriptStruct(const FRigVMRegister & Register) const
```

AST · строки 481–489

```
483 Если (Register.ScriptStructIndex != INDEX_NONE)
485   Вызывает ensure(ScriptStructs.IsValidIndex(Register.ScriptStructIndex))
486   Возвращает ScriptStructs[Register.ScriptStructIndex]
488 Возвращает nullptr
```

<a id="sym-730580"></a>

## FRigVMMemoryContainer::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 492 · function

```
UScriptStruct * FRigVMMemoryContainer::GetScriptStruct(int32 InRegisterIndex,int32 InRegisterOffset=INDEX_NONE) const
```

AST · строки 492–503

```
494 Если (InRegisterOffset == INDEX_NONE)
496   Вызывает ensure(Registers.IsValidIndex(InRegisterIndex))
497   Объявляет — const FRigVMRegister& Register = Registers[InRegisterIndex];
498   Возвращает GetScriptStruct(Register)
500 Вызывает ensure(RegisterOffsets.IsValidIndex(InRegisterOffset))
501 Объявляет — const FRigVMRegisterOffset& Path = RegisterOffsets[InRegisterOffset];
502 Возвращает Path.GetScriptStruct()
```

<a id="sym-730581"></a>

## FRigVMMemoryContainer::GetIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 507 · function

```
int32 FRigVMMemoryContainer::GetIndex(const FName & InName) const
```

AST · строки 507–534

```
509 Если (!bUseNameMap)
511   Возвращает INDEX_NONE
514 Если (NameMap.Num() != Registers.Num())
516   Цикл — for (int32 Index = 0; Index < Registers.Num(); Index++)
518     Если (Registers[Index].Name == InName)
520       Возвращает Index
524 Иначе
526   Объявляет — const int32* Index = NameMap.Find(InName);
527   Если (Index != nullptr)
529     Возвращает *Index
533 Возвращает INDEX_NONE
```

<a id="sym-730582"></a>

## FRigVMMemoryContainer::IsNameAvailable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 537 · function

```
bool FRigVMMemoryContainer::IsNameAvailable(const FName & InPotentialNewName) const
```

AST · строки 537–544

```
539 Если (!bUseNameMap)
541   Возвращает false
543 Возвращает GetIndex(InPotentialNewName) == INDEX_NONE
```

<a id="sym-730583"></a>

## FRigVMMemoryContainer::GetOrAddRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 547 · prototype

```
UE_API int32 FRigVMMemoryContainer::GetOrAddRegisterOffset(int32 InRegisterIndex,int32 InArrayElement=0)
```

[Разбор связанной реализации](symbols-0728.md#sym-727883)

Комментарий исходника

```
Adds a register path and returns its index
```

<a id="sym-730584"></a>

## FRigVMMemoryContainer::GetOrAddRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 550 · prototype

```
UE_API int32 FRigVMMemoryContainer::GetOrAddRegisterOffset(int32 InRegisterIndex,const FString & InSegmentPath,int32 InArrayElement=0)
```

[Разбор связанной реализации](symbols-0728.md#sym-727884)

Комментарий исходника

```
Adds a register path and returns its index
```

<a id="sym-730585"></a>

## FRigVMMemoryContainer::GetOrAddRegisterOffset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 553 · prototype

```
UE_API int32 FRigVMMemoryContainer::GetOrAddRegisterOffset(int32 InRegisterIndex,UScriptStruct * InScriptStruct,const FString & InSegmentPath,int32 InInitialOffset=0,int32 InElementSize=0)
```

[Разбор связанной реализации](symbols-0728.md#sym-727885)

Комментарий исходника

```
Adds a register path and returns its index
```

<a id="sym-730586"></a>

## FRigVMMemoryContainer::UpdateRegisters

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 556 · prototype

```
UE_API void FRigVMMemoryContainer::UpdateRegisters()
```

[Разбор связанной реализации](symbols-0728.md#sym-727886)

Комментарий исходника

```
Updates internal data for topological changes
```

<a id="sym-730587"></a>

## FRigVMMemoryContainer::Allocate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 559 · prototype

```
UE_API int32 FRigVMMemoryContainer::Allocate(const FName & InNewName,int32 InElementSize,int32 InElementCount,int32 InSliceCount,const uint8 * InDataPtr=nullptr,bool bUpdateRegisters=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727879)

Комментарий исходника

```
Allocates a new named register
```

<a id="sym-730588"></a>

## FRigVMMemoryContainer::Allocate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 562 · prototype

```
UE_API int32 FRigVMMemoryContainer::Allocate(int32 InElementSize,int32 InElementCount,int32 InSliceCount,const uint8 * InDataPtr=nullptr,bool bUpdateRegisters=true)
```

[Разбор связанной реализации](symbols-0728.md#sym-727880)

Комментарий исходника

```
Allocates a new unnamed register
```

<a id="sym-730589"></a>

## FRigVMMemoryContainer::Construct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 565 · prototype

```
UE_API bool FRigVMMemoryContainer::Construct(int32 InRegisterIndex,int32 InElementIndex=INDEX_NONE,int32 InSliceIndex=0)
```

[Разбор связанной реализации](symbols-0728.md#sym-727881)

Комментарий исходника

```
Performs optional construction of data within a struct register
```

<a id="sym-730590"></a>

## FRigVMMemoryContainer::Destroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 568 · prototype

```
UE_API bool FRigVMMemoryContainer::Destroy(int32 InRegisterIndex,int32 InElementIndex=INDEX_NONE,int32 InSliceIndex=0)
```

[Разбор связанной реализации](symbols-0728.md#sym-727882)

Комментарий исходника

```
Performs optional destruction of data within a struct register
```

<a id="sym-730591"></a>

## FRigVMMemoryContainer::FindOrAddScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryDeprecated.h, строка 571 · prototype

```
UE_API int32 FRigVMMemoryContainer::FindOrAddScriptStruct(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0728.md#sym-727887)

Комментарий исходника

```
Ensures to add a script struct to the internal map if needed
```

<a id="sym-730592"></a>

## FRigVMBranchInfo::FRigVMBranchInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 64 · function

```
GENERATED_USTRUCT_BODY () FRigVMBranchInfo::FRigVMBranchInfo()
```

AST · строки 64–71

```
65 Инициализирует — : Index(INDEX_NONE) , Label(NAME_None) , InstructionIndex(INDEX_NONE) , ArgumentIndex(INDEX_NONE) , FirstInstruction(INDEX_NONE) , LastInstruction(INDEX_NONE)
71 Пустое тело функции.
```

<a id="sym-730593"></a>

## FRigVMBranchInfo::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 73 · function

```
bool FRigVMBranchInfo::IsValid() const
```

Результат определяет оператор != для левого операнда InstructionIndex и правого операнда INDEX_NONE.

AST · строки 73–76

```
75 Возвращает InstructionIndex != INDEX_NONE
```

<a id="sym-730594"></a>

## FRigVMBranchInfo::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 78 · prototype

```
void FRigVMBranchInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727889)

<a id="sym-730595"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 79 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMBranchInfo & P)
```

Границы Ctags · строки 79–83

```
81 Вызывает P.Serialize(Ar)
82 Возвращает Ar
```

<a id="sym-730596"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 85 · function

```
uint32 GetTypeHash(const FRigVMBranchInfo & InBranchInfo)
```

AST · строки 85–93

```
87 Объявляет — uint32 Hash = GetTypeHash(InBranchInfo.Label.ToString());
88 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InBranchInfo.InstructionIndex))
89 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InBranchInfo.ArgumentIndex))
90 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InBranchInfo.FirstInstruction))
91 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InBranchInfo.LastInstruction))
92 Возвращает Hash
```

<a id="sym-730597"></a>

## FRigVMBranchInfo::GetFixedArrayLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 95 · function

```
FString FRigVMBranchInfo::GetFixedArrayLabel(const FString & InArrayName,const FString & InElementName)
```

AST · строки 95–98

```
97 Возвращает RigVMStringUtils::JoinStrings(InArrayName, InElementName.Replace(TEXT("_"), TEXT("")), TEXT("_"))
```

<a id="sym-730598"></a>

## FRigVMBranchInfo::GetFixedArrayLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 100 · function

```
FName FRigVMBranchInfo::GetFixedArrayLabel(const FName & InArrayName,const FName & InElementName)
```

AST · строки 100–103

```
102 Возвращает *GetFixedArrayLabel(InArrayName.ToString(), InElementName.ToString())
```

<a id="sym-730599"></a>

## FRigVMLazyBranch::FRigVMLazyBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 132 · function

```
FRigVMLazyBranch::FRigVMLazyBranch()
```

AST · строки 132–136

```
133 Инициализирует — : VM(nullptr) , BranchInfo() , FunctionPtr(nullptr)
136 Пустое тело функции.
```

<a id="sym-730600"></a>

## FRigVMLazyBranch::FRigVMLazyBranch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 138 · function

```
FRigVMLazyBranch::FRigVMLazyBranch(int32 InBranchIndex,const TFunction<ERigVMExecuteResult ()> & InFunctionPtr)
```

AST · строки 138–144

```
139 Инициализирует — : VM(nullptr) , BranchInfo() , FunctionPtr(InFunctionPtr)
143 Записывает в BranchInfo.Index значение InBranchIndex
```

<a id="sym-730601"></a>

## FRigVMLazyBranch::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 146 · prototype

```
ERigVMExecuteResult FRigVMLazyBranch::Execute(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727890)

<a id="sym-730602"></a>

## FRigVMLazyBranch::ExecuteIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 147 · prototype

```
ERigVMExecuteResult FRigVMLazyBranch::ExecuteIfRequired(FRigVMExtendedExecuteContext & Context,uint32 InSliceHash)
```

[Разбор связанной реализации](symbols-0728.md#sym-727891)

<a id="sym-730603"></a>

## TRigVMLazyValueBase::TRigVMLazyValueBase

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 166 · function

```
TRigVMLazyValueBase::TRigVMLazyValueBase()
```

AST · строки 166–171

```
167 Инициализирует — : bFollowPropertyPath(false) , SliceHash(UINT32_MAX) , MemoryHandle(nullptr)
170 Пустое тело функции.
```

<a id="sym-730604"></a>

## TRigVMLazyValueBase::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 173 · prototype

```
const uint8 * TRigVMLazyValueBase::GetData(const FRigVMExecuteContext & Context) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727892)

<a id="sym-730605"></a>

## TRigVMLazyValueBase::GetMemoryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 174 · function

```
const FRigVMMemoryHandle & TRigVMLazyValueBase::GetMemoryHandle() const
```

Границы Ctags · строки 174–174

```
174 Возвращает *MemoryHandle
```

<a id="sym-730606"></a>

## TRigVMLazyValue::TRigVMLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 194 · function

```
TRigVMLazyValue::TRigVMLazyValue(ComputedType InConstValue)
```

AST · строки 194–197

```
195 Инициализирует — : TRigVMLazyValueBase() , ConstValue(InConstValue)
197 Пустое тело функции.
```

<a id="sym-730607"></a>

## TRigVMLazyValue::~TRigVMLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 199 · function

```
TRigVMLazyValue::~TRigVMLazyValue()
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-730608"></a>

## TRigVMLazyValue::Get

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 203 · function

```
const ComputedType & TRigVMLazyValue::Get(const FRigVMExecuteContext & ExecuteContext) const
```

Границы Ctags · строки 203–210

```
205 Если (MemoryHandle)
207   Возвращает *(const ComputedType*)GetData(ExecuteContext)
209 Возвращает ConstValue
```

<a id="sym-730609"></a>

## TRigVMLazyValue::TRigVMLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 214 · prototype

```
TRigVMLazyValue::TRigVMLazyValue(const TRigVMLazyValue<ComputedType> & InOther)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-730610"></a>

## TRigVMLazyValue::TRigVMLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 216 · function

```
TRigVMLazyValue::TRigVMLazyValue(const TRigVMLazyValueBase & InOther)
```

AST · строки 216–218

```
217 Инициализирует — : TRigVMLazyValueBase(InOther)
218 Пустое тело функции.
```

<a id="sym-730611"></a>

## FRigVMForwardedMemoryHandle::GENERATED_USTRUCT_BODY

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 238 · prototype

```
FRigVMForwardedMemoryHandle::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-730612"></a>

## FRigVMForwardedMemoryHandle::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 243 · function

```
void FRigVMForwardedMemoryHandle::Reset()
```

AST · строки 243–247

```
245 Записывает в Property значение nullptr
246 Записывает в Memory значение nullptr
```

<a id="sym-730613"></a>

## FRigVMMemoryHandle::FRigVMMemoryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 271 · function

```
FRigVMMemoryHandle::FRigVMMemoryHandle()
```

AST · строки 271–277

```
272 Инициализирует — : Ptr(nullptr) , Property(nullptr) , PropertyPath(nullptr) , LazyBranch(nullptr) , bIsForwarded(false)
277 Пустое тело функции.
```

<a id="sym-730614"></a>

## FRigVMMemoryHandle::FRigVMMemoryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 280 · function

```
FRigVMMemoryHandle::FRigVMMemoryHandle(uint8 * InPtr,const FProperty * InProperty,const FRigVMPropertyPath * InPropertyPath,FRigVMLazyBranch * InLazyBranch=nullptr)
```

AST · строки 280–291

```
281 Инициализирует — : Ptr(InPtr) , Property(InProperty) , PropertyPath(InPropertyPath) , LazyBranch(InLazyBranch) , bIsForwarded(false)
287 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
289   Записывает в bIsForwarded значение StructProperty->Struct == FRigVMForwardedMemoryHandle::StaticStruct()
```

<a id="sym-730615"></a>

## FRigVMMemoryHandle::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 300 · function

```
uint8 * FRigVMMemoryHandle::GetData(bool bFollowPropertyPath,int32 InSliceIndex)
```

Возвращает результат GetData_Internal с аргументами bFollowPropertyPath, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает GetData_Internal(bFollowPropertyPath, InSliceIndex)
```

<a id="sym-730616"></a>

## FRigVMMemoryHandle::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 312 · function

```
const uint8 * FRigVMMemoryHandle::GetData(bool bFollowPropertyPath,int32 InSliceIndex) const
```

Возвращает результат GetData_Internal с аргументами bFollowPropertyPath, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает GetData_Internal(bFollowPropertyPath, InSliceIndex)
```

<a id="sym-730617"></a>

## FRigVMMemoryHandle::GetInputData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 322 · function

```
const uint8 * FRigVMMemoryHandle::GetInputData(int32 InSliceIndex=INDEX_NONE) const
```

Возвращает результат GetData_Internal с аргументами true, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает GetData_Internal(true, InSliceIndex)
```

<a id="sym-730618"></a>

## FRigVMMemoryHandle::GetOutputData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 332 · function

```
uint8 * FRigVMMemoryHandle::GetOutputData(int32 InSliceIndex=INDEX_NONE)
```

Возвращает результат GetData_Internal с аргументами false, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает GetData_Internal(false, InSliceIndex)
```

<a id="sym-730619"></a>

## FRigVMMemoryHandle::GetPrivateData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 342 · function

```
uint8 * FRigVMMemoryHandle::GetPrivateData(int32 InSliceIndex)
```

Возвращает результат GetData_Internal с аргументами false, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает GetData_Internal(false, InSliceIndex)
```

<a id="sym-730620"></a>

## FRigVMMemoryHandle::GetDataLazily

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 353 · function

```
TRigVMLazyValue<ComputedType> FRigVMMemoryHandle::GetDataLazily(int32 InSliceIndex=INDEX_NONE) const
```

Возвращает результат GetDataLazily_Internal с аргументами false, InSliceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает GetDataLazily_Internal(false, InSliceIndex)
```

<a id="sym-730621"></a>

## FRigVMMemoryHandle::IsLazy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 362 · function

```
bool FRigVMMemoryHandle::IsLazy() const
```

Результат определяет оператор != для левого операнда LazyBranch и правого операнда nullptr.

AST · строки 362–365

```
364 Возвращает LazyBranch != nullptr
```

<a id="sym-730622"></a>

## FRigVMMemoryHandle::ComputeLazyValueIfNecessary

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 371 · prototype

```
bool FRigVMMemoryHandle::ComputeLazyValueIfNecessary(FRigVMExtendedExecuteContext & Context,uint32 InSliceHash)
```

[Разбор связанной реализации](symbols-0728.md#sym-727893)

Комментарий исходника

```
Computes the data if necessary and returns true if the value is valid
@return True if the value of the handle is valid after the compute
```

<a id="sym-730623"></a>

## FRigVMMemoryHandle::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 374 · function

```
const FProperty * FRigVMMemoryHandle::GetProperty() const
```

AST · строки 374–383

```
376 Если (bIsForwarded)
378   Объявляет — const FRigVMForwardedMemoryHandle* ForwardedHandle = (const FRigVMForwardedMemoryHandle*)Ptr;
379   Вызывает checkf(ForwardedHandle->Property, TEXT("If this is null the handle is being interacted with outside of a Invoke Callable instruction."))
380   Возвращает ForwardedHandle->Property
382 Возвращает Property
```

<a id="sym-730624"></a>

## FRigVMMemoryHandle::GetPropertyPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 386 · function

```
const FRigVMPropertyPath * FRigVMMemoryHandle::GetPropertyPath() const
```

AST · строки 386–389

```
388 Возвращает PropertyPath
```

<a id="sym-730625"></a>

## FRigVMMemoryHandle::GetPropertyPathRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 392 · function

```
const FRigVMPropertyPath & FRigVMMemoryHandle::GetPropertyPathRef() const
```

Границы Ctags · строки 392–399

```
394 Если (PropertyPath)
396   Возвращает *PropertyPath
398 Возвращает FRigVMPropertyPath::Empty
```

<a id="sym-730626"></a>

## FRigVMMemoryHandle::GetResolvedProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 402 · function

```
const FProperty * FRigVMMemoryHandle::GetResolvedProperty(bool bIsHiddenArgument=false) const
```

AST · строки 402–414

```
404 Если (bIsHiddenArgument)
406   Вызывает check(PropertyPath == nullptr)
407   Возвращает GetArrayElementPropertyChecked(GetProperty())
409 Иначе
409   Если (PropertyPath)
411     Возвращает PropertyPath->GetTailProperty()
413 Возвращает GetProperty()
```

<a id="sym-730627"></a>

## FRigVMMemoryHandle::IsPropertyType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 418 · function

```
bool FRigVMMemoryHandle::IsPropertyType(bool bIsHiddenArgument=false) const
```

AST · строки 418–422

```
420 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty(bIsHiddenArgument);
421 Возвращает ResolvedProperty->IsA<PropertyType>()
```

<a id="sym-730628"></a>

## FRigVMMemoryHandle::IsPropertyArrayType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 426 · function

```
bool FRigVMMemoryHandle::IsPropertyArrayType(bool bIsHiddenArgument=false) const
```

AST · строки 426–434

```
428 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty(bIsHiddenArgument);
429 Если (const FProperty* ElementProperty = GetArrayElementProperty(ResolvedProperty))
431   Возвращает ElementProperty->IsA<PropertyType>()
433 Возвращает false
```

<a id="sym-730629"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 441 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

AST · строки 441–445

```
443 Операция — typedef typename T::ElementType ElementType;
444 Возвращает IsTypeArray<ElementType>(bIsHiddenArgument)
```

<a id="sym-730630"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 452 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsBool с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает IsBool(bIsHiddenArgument)
```

<a id="sym-730631"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 462 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsBoolArray с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает IsBoolArray(bIsHiddenArgument)
```

<a id="sym-730632"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 472 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsFloat с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает IsFloat(bIsHiddenArgument)
```

<a id="sym-730633"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 482 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsFloatArray с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает IsFloatArray(bIsHiddenArgument)
```

<a id="sym-730634"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 492 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsDouble с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает IsDouble(bIsHiddenArgument)
```

<a id="sym-730635"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 502 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsDoubleArray с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает IsDoubleArray(bIsHiddenArgument)
```

<a id="sym-730636"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 512 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsInt32 с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает IsInt32(bIsHiddenArgument)
```

<a id="sym-730637"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 522 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsInt32Array с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает IsInt32Array(bIsHiddenArgument)
```

<a id="sym-730638"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 531 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsName с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает IsName(bIsHiddenArgument)
```

<a id="sym-730639"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 541 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsNameArray с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает IsNameArray(bIsHiddenArgument)
```

<a id="sym-730640"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 551 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

Возвращает результат IsString с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает IsString(bIsHiddenArgument)
```

<a id="sym-730641"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 561 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

Возвращает результат IsStringArray с аргументами bIsHiddenArgument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает IsStringArray(bIsHiddenArgument)
```

<a id="sym-730642"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 571 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

AST · строки 571–574

```
573 Возвращает IsStruct<T>(bIsHiddenArgument)
```

<a id="sym-730643"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 581 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

AST · строки 581–584

```
583 Возвращает IsStructArray<T>(bIsHiddenArgument)
```

<a id="sym-730644"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 591 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

AST · строки 591–594

```
593 Возвращает IsStruct<T>(bIsHiddenArgument)
```

<a id="sym-730645"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 601 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

AST · строки 601–604

```
603 Возвращает IsStructArray<T>(bIsHiddenArgument)
```

<a id="sym-730646"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 611 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

AST · строки 611–614

```
613 Возвращает IsEnum<T>(bIsHiddenArgument)
```

<a id="sym-730647"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 621 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

AST · строки 621–624

```
623 Возвращает IsEnumArray<T>(bIsHiddenArgument)
```

<a id="sym-730648"></a>

## FRigVMMemoryHandle::IsType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 631 · function

```
bool FRigVMMemoryHandle::IsType(bool bIsHiddenArgument=false) const
```

AST · строки 631–634

```
633 Возвращает IsObject<T>(bIsHiddenArgument)
```

<a id="sym-730649"></a>

## FRigVMMemoryHandle::IsTypeArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 641 · function

```
bool FRigVMMemoryHandle::IsTypeArray(bool bIsHiddenArgument=false) const
```

AST · строки 641–644

```
643 Возвращает IsObjectArray<T>(bIsHiddenArgument)
```

<a id="sym-730650"></a>

## FRigVMMemoryHandle::IsBool

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 647 · function

```
bool FRigVMMemoryHandle::IsBool(bool bIsHiddenArgument=false) const
```

AST · строки 647–650

```
649 Возвращает IsPropertyType<FBoolProperty>(bIsHiddenArgument)
```

<a id="sym-730651"></a>

## FRigVMMemoryHandle::IsBoolArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 653 · function

```
bool FRigVMMemoryHandle::IsBoolArray(bool bIsHiddenArgument=false) const
```

AST · строки 653–656

```
655 Возвращает IsPropertyArrayType<FBoolProperty>(bIsHiddenArgument)
```

<a id="sym-730652"></a>

## FRigVMMemoryHandle::IsFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 659 · function

```
bool FRigVMMemoryHandle::IsFloat(bool bIsHiddenArgument=false) const
```

AST · строки 659–662

```
661 Возвращает IsPropertyType<FFloatProperty>(bIsHiddenArgument)
```

<a id="sym-730653"></a>

## FRigVMMemoryHandle::IsFloatArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 665 · function

```
bool FRigVMMemoryHandle::IsFloatArray(bool bIsHiddenArgument=false) const
```

AST · строки 665–668

```
667 Возвращает IsPropertyArrayType<FFloatProperty>(bIsHiddenArgument)
```

<a id="sym-730654"></a>

## FRigVMMemoryHandle::IsDouble

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 671 · function

```
bool FRigVMMemoryHandle::IsDouble(bool bIsHiddenArgument=false) const
```

AST · строки 671–674

```
673 Возвращает IsPropertyType<FDoubleProperty>(bIsHiddenArgument)
```

<a id="sym-730655"></a>

## FRigVMMemoryHandle::IsDoubleArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 677 · function

```
bool FRigVMMemoryHandle::IsDoubleArray(bool bIsHiddenArgument=false) const
```

AST · строки 677–680

```
679 Возвращает IsPropertyArrayType<FDoubleProperty>(bIsHiddenArgument)
```

<a id="sym-730656"></a>

## FRigVMMemoryHandle::IsInt32

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 683 · function

```
bool FRigVMMemoryHandle::IsInt32(bool bIsHiddenArgument=false) const
```

AST · строки 683–686

```
685 Возвращает IsPropertyType<FIntProperty>(bIsHiddenArgument)
```

<a id="sym-730657"></a>

## FRigVMMemoryHandle::IsInt32Array

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 689 · function

```
bool FRigVMMemoryHandle::IsInt32Array(bool bIsHiddenArgument=false) const
```

AST · строки 689–692

```
691 Возвращает IsPropertyArrayType<FIntProperty>(bIsHiddenArgument)
```

<a id="sym-730658"></a>

## FRigVMMemoryHandle::IsName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 695 · function

```
bool FRigVMMemoryHandle::IsName(bool bIsHiddenArgument=false) const
```

AST · строки 695–698

```
697 Возвращает IsPropertyType<FNameProperty>(bIsHiddenArgument)
```

<a id="sym-730659"></a>

## FRigVMMemoryHandle::IsNameArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 701 · function

```
bool FRigVMMemoryHandle::IsNameArray(bool bIsHiddenArgument=false) const
```

AST · строки 701–704

```
703 Возвращает IsPropertyArrayType<FNameProperty>(bIsHiddenArgument)
```

<a id="sym-730660"></a>

## FRigVMMemoryHandle::IsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 707 · function

```
bool FRigVMMemoryHandle::IsString(bool bIsHiddenArgument=false) const
```

AST · строки 707–710

```
709 Возвращает IsPropertyType<FStrProperty>(bIsHiddenArgument)
```

<a id="sym-730661"></a>

## FRigVMMemoryHandle::IsStringArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 713 · function

```
bool FRigVMMemoryHandle::IsStringArray(bool bIsHiddenArgument=false) const
```

AST · строки 713–716

```
715 Возвращает IsPropertyArrayType<FStrProperty>(bIsHiddenArgument)
```

<a id="sym-730662"></a>

## FRigVMMemoryHandle::IsEnum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 719 · function

```
bool FRigVMMemoryHandle::IsEnum(const UEnum * InEnum,bool bIsHiddenArgument=false) const
```

AST · строки 719–723

```
721 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
722 Возвращает IsEnum(ResolvedProperty, InEnum, bIsHiddenArgument)
```

<a id="sym-730663"></a>

## FRigVMMemoryHandle::IsEnumArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 726 · function

```
bool FRigVMMemoryHandle::IsEnumArray(const UEnum * InEnum,bool bIsHiddenArgument=false) const
```

AST · строки 726–738

```
728 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
729 Если (bIsHiddenArgument)
731   Записывает в ResolvedProperty значение GetArrayElementPropertyChecked(ResolvedProperty)
733 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedProperty))
735   Возвращает IsEnum(ArrayProperty->Inner, InEnum, false)
737 Возвращает false
```

<a id="sym-730664"></a>

## FRigVMMemoryHandle::IsEnum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 742 · function

```
bool FRigVMMemoryHandle::IsEnum(bool bIsHiddenArgument=false) const
```

AST · строки 742–745

```
744 Возвращает IsEnum(StaticEnum<T>(), bIsHiddenArgument)
```

<a id="sym-730665"></a>

## FRigVMMemoryHandle::IsEnumArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 749 · function

```
bool FRigVMMemoryHandle::IsEnumArray(bool bIsHiddenArgument=false) const
```

AST · строки 749–752

```
751 Возвращает IsEnumArray(StaticEnum<T>(), bIsHiddenArgument)
```

<a id="sym-730666"></a>

## FRigVMMemoryHandle::IsStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 755 · function

```
bool FRigVMMemoryHandle::IsStruct(const UScriptStruct * InStruct,bool bIsHiddenArgument=false) const
```

AST · строки 755–759

```
757 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
758 Возвращает IsStruct(ResolvedProperty, InStruct, bIsHiddenArgument)
```

<a id="sym-730667"></a>

## FRigVMMemoryHandle::IsStructArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 762 · function

```
bool FRigVMMemoryHandle::IsStructArray(const UScriptStruct * InStruct,bool bIsHiddenArgument=false) const
```

AST · строки 762–774

```
764 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
765 Если (bIsHiddenArgument)
767   Записывает в ResolvedProperty значение GetArrayElementPropertyChecked(ResolvedProperty)
769 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedProperty))
771   Возвращает IsStruct(ArrayProperty->Inner, InStruct, false)
773 Возвращает false
```

<a id="sym-730668"></a>

## FRigVMMemoryHandle::IsStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 781 · function

```
bool FRigVMMemoryHandle::IsStruct(bool bIsHiddenArgument=false) const
```

AST · строки 781–784

```
783 Возвращает IsStruct(TBaseStructure<T>::Get(), bIsHiddenArgument)
```

<a id="sym-730669"></a>

## FRigVMMemoryHandle::IsStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 791 · function

```
bool FRigVMMemoryHandle::IsStruct(bool bIsHiddenArgument=false) const
```

AST · строки 791–794

```
793 Возвращает IsStruct(T::StaticStruct(), bIsHiddenArgument)
```

<a id="sym-730670"></a>

## FRigVMMemoryHandle::IsStructArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 801 · function

```
bool FRigVMMemoryHandle::IsStructArray(bool bIsHiddenArgument=false) const
```

AST · строки 801–804

```
803 Возвращает IsStructArray(TBaseStructure<T>::Get(), bIsHiddenArgument)
```

<a id="sym-730671"></a>

## FRigVMMemoryHandle::IsStructArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 811 · function

```
bool FRigVMMemoryHandle::IsStructArray(bool bIsHiddenArgument=false) const
```

AST · строки 811–814

```
813 Возвращает IsStructArray(T::StaticStruct(), bIsHiddenArgument)
```

<a id="sym-730672"></a>

## FRigVMMemoryHandle::IsObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 817 · function

```
bool FRigVMMemoryHandle::IsObject(const UClass * InClass,bool bIsHiddenArgument=false) const
```

AST · строки 817–821

```
819 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
820 Возвращает IsObject(ResolvedProperty, InClass, bIsHiddenArgument)
```

<a id="sym-730673"></a>

## FRigVMMemoryHandle::IsObjectArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 824 · function

```
bool FRigVMMemoryHandle::IsObjectArray(const UClass * InClass,bool bIsHiddenArgument=false) const
```

AST · строки 824–836

```
826 Объявляет — const FProperty* ResolvedProperty = GetResolvedProperty();
827 Если (bIsHiddenArgument)
829   Записывает в ResolvedProperty значение GetArrayElementPropertyChecked(ResolvedProperty)
831 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedProperty))
833   Возвращает IsObject(ArrayProperty->Inner, InClass, false)
835 Возвращает false
```

<a id="sym-730674"></a>

## FRigVMMemoryHandle::IsObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 843 · function

```
bool FRigVMMemoryHandle::IsObject(bool bIsHiddenArgument=false) const
```

AST · строки 843–846

```
845 Возвращает IsObject(T::StaticClass(), bIsHiddenArgument)
```

<a id="sym-730675"></a>

## FRigVMMemoryHandle::IsObjectArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 853 · function

```
bool FRigVMMemoryHandle::IsObjectArray(bool bIsHiddenArgument=false) const
```

AST · строки 853–856

```
855 Возвращает IsObjectArray(T::StaticClass(), bIsHiddenArgument)
```

<a id="sym-730676"></a>

## FRigVMMemoryHandle::GetData_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 860 · function

```
uint8 * FRigVMMemoryHandle::GetData_Internal(bool bFollowPropertyPath,int32 InSliceIndex) const
```

AST · строки 860–948

```
862 Объявляет — uint8* Memory = Ptr;
863 Если (bIsForwarded)
865   Объявляет — FRigVMForwardedMemoryHandle* ForwardedHandle = (FRigVMForwardedMemoryHandle*)Memory;
866   Вызывает checkf(ForwardedHandle->Memory, TEXT("If this is null the handle is being interacted with outside of a Invoke Callable instruction."))
867   Записывает в Memory значение ForwardedHandle->Memory
870 Если (InSliceIndex != INDEX_NONE)
874   Вызывает check(PropertyPath == nullptr)
875   Вызывает check(!bFollowPropertyPath)
877   Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(GetProperty());
878   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Memory);
880   Если (InSliceIndex >= ArrayHelper.Num() - 1)
884     Объявляет — const int32 NumValuesToAdd = FMath::Max(InSliceIndex + 1 - FMath::Max(ArrayHelper.Num() - 1, 0), 0);
885     Если (NumValuesToAdd > 0)
887       Объявляет — const int32 FirstAddedIndex = ArrayHelper.AddValues(NumValuesToAdd);
888       Если (FirstAddedIndex > 0)
890         Если (const uint8* SourceElementMemory = ArrayHelper.GetRawPtr(FirstAddedIndex - 1))
892           Объявляет — const FProperty* ElementProperty = ArrayProperty->Inner;
893           Цикл — for (int32 i = FirstAddedIndex; i < ArrayHelper.Num(); ++i)
895             Ветка препроцессора — #if UE_RIGVM_DEBUG_EXECUTION
896               Объявляет — FString DefaultValue;
897               Вызывает ElementProperty->ExportText_Direct( DefaultValue, SourceElementMemory, SourceElementMemory, nullptr, PPF_None, nullptr)
905               Вызывает UE_LOGF(LogRigVM, Display, "Adding slice %d for Property '%ls', defaulting to '%ls'.", InSliceIndex, *ArrayProperty->GetName(), *DefaultValue )
911             Объявляет — uint8* DestMemory = ArrayHelper.GetRawPtr(i);
912             Вызывает ElementProperty->CopyCompleteValue(DestMemory, SourceElementMemory)
919   Ветка препроцессора — #if UE_RIGVM_DEBUG_EXECUTION
938   Возвращает ArrayHelper.GetRawPtr(InSliceIndex)
943 Если (bFollowPropertyPath && PropertyPath != nullptr)
945   Возвращает PropertyPath->GetData<uint8>(Memory, GetProperty())
947 Возвращает Memory
```

<a id="sym-730677"></a>

## FRigVMMemoryHandle::GetDataLazily_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 950 · function

```
TRigVMLazyValueBase FRigVMMemoryHandle::GetDataLazily_Internal(bool bFollowPropertyPath,uint32 InSliceHash) const
```

AST · строки 950–958

```
953 Объявляет — TRigVMLazyValueBase LazyValue;
954 Записывает в LazyValue.MemoryHandle значение (FRigVMMemoryHandle*)this
955 Записывает в LazyValue.bFollowPropertyPath значение bFollowPropertyPath
956 Записывает в LazyValue.SliceHash значение InSliceHash
957 Возвращает LazyValue
```

<a id="sym-730678"></a>

## FRigVMMemoryHandle::GetArrayElementProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 960 · function

```
const FProperty * FRigVMMemoryHandle::GetArrayElementProperty(const FProperty * InProperty)
```

AST · строки 960–967

```
962 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
964   Возвращает ArrayProperty->Inner
966 Возвращает nullptr
```

<a id="sym-730679"></a>

## FRigVMMemoryHandle::GetArrayElementPropertyChecked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 969 · function

```
const FProperty * FRigVMMemoryHandle::GetArrayElementPropertyChecked(const FProperty * InProperty)
```

AST · строки 969–973

```
971 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(InProperty);
972 Возвращает ArrayProperty->Inner
```

<a id="sym-730680"></a>

## FRigVMMemoryHandle::IsEnum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 975 · function

```
bool FRigVMMemoryHandle::IsEnum(const FProperty * InProperty,const UEnum * InEnum,bool bUseArrayElement)
```

AST · строки 975–997

```
977 Объявляет — const FProperty* Property = InProperty;
978 Если (bUseArrayElement)
980   Записывает в Property значение GetArrayElementPropertyChecked(Property)
982 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
984   Если (EnumProperty->GetEnum() == InEnum)
986     Возвращает true
989 Если (const FByteProperty* EnumProperty = CastField<FByteProperty>(Property))
991   Если (EnumProperty->Enum == InEnum)
993     Возвращает true
996 Возвращает false
```

<a id="sym-730681"></a>

## FRigVMMemoryHandle::IsStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 999 · function

```
bool FRigVMMemoryHandle::IsStruct(const FProperty * InProperty,const UScriptStruct * InScriptStruct,bool bUseArrayElement)
```

AST · строки 999–1014

```
1001 Объявляет — const FProperty* Property = InProperty;
1002 Если (bUseArrayElement)
1004   Записывает в Property значение GetArrayElementPropertyChecked(Property)
1006 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1008   Если (StructProperty->Struct == InScriptStruct)
1010     Возвращает true
1013 Возвращает false
```

<a id="sym-730682"></a>

## FRigVMMemoryHandle::IsObject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1016 · function

```
bool FRigVMMemoryHandle::IsObject(const FProperty * InProperty,const UClass * InClass,bool bUseArrayElement)
```

AST · строки 1016–1031

```
1018 Объявляет — const FProperty* Property = InProperty;
1019 Если (bUseArrayElement)
1021   Записывает в Property значение GetArrayElementPropertyChecked(Property)
1023 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
1025   Если (ObjectProperty->PropertyClass == InClass)
1027     Возвращает true
1030 Возвращает false
```

<a id="sym-730683"></a>

## URigVMMemoryStorageGeneratorClass::URigVMMemoryStorageGeneratorClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1079 · function

```
URigVMMemoryStorageGeneratorClass::URigVMMemoryStorageGeneratorClass()
```

AST · строки 1079–1083

```
1080 Инициализирует — : Super() , MemoryType(ERigVMMemoryType::Literal) , CachedMemoryHash(0)
1083 Пустое тело функции.
```

<a id="sym-730684"></a>

## URigVMMemoryStorageGeneratorClass::PurgeClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1086 · prototype

```
void URigVMMemoryStorageGeneratorClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-0728.md#sym-727894)

Комментарий исходника

```
UClass overrides
```

<a id="sym-730685"></a>

## URigVMMemoryStorageGeneratorClass::Link

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1087 · prototype

```
void URigVMMemoryStorageGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0728.md#sym-727895)

<a id="sym-730686"></a>

## URigVMMemoryStorageGeneratorClass::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1088 · prototype

```
void URigVMMemoryStorageGeneratorClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727896)

<a id="sym-730687"></a>

## URigVMMemoryStorageGeneratorClass::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1089 · prototype

```
void URigVMMemoryStorageGeneratorClass::PostLoad()
```

[Разбор связанной реализации](symbols-0728.md#sym-727897)

<a id="sym-730688"></a>

## URigVMMemoryStorageGeneratorClass::GetClassName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1092 · prototype

```
const FString & URigVMMemoryStorageGeneratorClass::GetClassName(ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727898)

Комментарий исходника

```
Returns the name of a storage class for a given memory type. The name is unique within the package.
```

<a id="sym-730689"></a>

## URigVMMemoryStorageGeneratorClass::GetStorageClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1095 · prototype

```
URigVMMemoryStorageGeneratorClass * URigVMMemoryStorageGeneratorClass::GetStorageClass(UObject * InOuter,ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727899)

Комментарий исходника

```
Returns an existing class for a memory type within the package (or nullptr)
```

<a id="sym-730690"></a>

## URigVMMemoryStorageGeneratorClass::CreateStorageClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1104 · prototype

```
URigVMMemoryStorageGeneratorClass * URigVMMemoryStorageGeneratorClass::CreateStorageClass(UObject * InOuter,ERigVMMemoryType InMemoryType,const TArray<FRigVMPropertyDescription> & InProperties,const TArray<FRigVMPropertyPathDescription> & InPropertyPaths=TArray<FRigVMPropertyPathDescription> ())
```

[Разбор связанной реализации](symbols-0728.md#sym-727900)

Комментарий исходника

```
Creates a new class provided a list of properties and property paths
@param InOuter The package or the outer object of this class
@param InMemoryType The memory type to use for this class (affects class name)
@param InProperties The descriptions for the properties to create
@param InPropertyPaths The descriptions for the property paths to create
```

<a id="sym-730691"></a>

## URigVMMemoryStorageGeneratorClass::RemoveStorageClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1115 · prototype

```
bool URigVMMemoryStorageGeneratorClass::RemoveStorageClass(UObject * InOuter,ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727903)

Комментарий исходника

```
Removes an existing storage class
@param InOuter The package or the outer object of this class
@param InMemoryType The memory type to use for this class (affects class name)
```

<a id="sym-730692"></a>

## URigVMMemoryStorageGeneratorClass::GetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1120 · function

```
ERigVMMemoryType URigVMMemoryStorageGeneratorClass::GetMemoryType() const
```

AST · строки 1120–1120

```
1120 Возвращает MemoryType
```

<a id="sym-730693"></a>

## URigVMMemoryStorageGeneratorClass::GetMemoryHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1123 · prototype

```
uint32 URigVMMemoryStorageGeneratorClass::GetMemoryHash() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727904)

Комментарий исходника

```
Returns a hash of unique to the configuration of the memory
```

<a id="sym-730694"></a>

## URigVMMemoryStorageGeneratorClass::GetProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1126 · function

```
const TArray<const FProperty * > & URigVMMemoryStorageGeneratorClass::GetProperties() const
```

Границы Ctags · строки 1126–1126

```
1126 Возвращает LinkedProperties
```

<a id="sym-730695"></a>

## URigVMMemoryStorageGeneratorClass::GetPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1129 · function

```
const TArray<FRigVMPropertyPath> & URigVMMemoryStorageGeneratorClass::GetPropertyPaths() const
```

Границы Ctags · строки 1129–1129

```
1129 Возвращает PropertyPaths
```

<a id="sym-730696"></a>

## URigVMMemoryStorageGeneratorClass::GetStatistics

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1132 · prototype

```
FRigVMMemoryStatistics URigVMMemoryStorageGeneratorClass::GetStatistics() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727905)

Комментарий исходника

```
returns the statistics information
```

<a id="sym-730697"></a>

## URigVMMemoryStorageGeneratorClass::AddProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1137 · prototype

```
FProperty * URigVMMemoryStorageGeneratorClass::AddProperty(URigVMMemoryStorageGeneratorClass * InClass,const FRigVMPropertyDescription & InProperty,FField::FLinkedListBuilder & PropertyListBuilder)
```

[Разбор связанной реализации](symbols-0728.md#sym-727906)

Комментарий исходника

```
Adds a single property to a class.
```

<a id="sym-730698"></a>

## URigVMMemoryStorageGeneratorClass::RefreshLinkedProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1141 · prototype

```
void URigVMMemoryStorageGeneratorClass::RefreshLinkedProperties()
```

[Разбор связанной реализации](symbols-0728.md#sym-727907)

<a id="sym-730699"></a>

## URigVMMemoryStorageGeneratorClass::RefreshPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1142 · prototype

```
void URigVMMemoryStorageGeneratorClass::RefreshPropertyPaths()
```

[Разбор связанной реализации](symbols-0728.md#sym-727908)

<a id="sym-730700"></a>

## URigVMMemoryStorageGeneratorClass::IsValidPropertyPathDescriptionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1144 · function

```
bool URigVMMemoryStorageGeneratorClass::IsValidPropertyPathDescriptionIndex(int32 Index) const
```

Возвращает результат PropertyPathDescriptions.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1147

```
1146 Возвращает PropertyPathDescriptions.IsValidIndex(Index)
```

<a id="sym-730701"></a>

## URigVMMemoryStorageGeneratorClass::GetPropertyPathDescriptionByIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1149 · function

```
const FRigVMPropertyPathDescription * URigVMMemoryStorageGeneratorClass::GetPropertyPathDescriptionByIndex(int32 Index) const
```

AST · строки 1149–1152

```
1151 Возвращает &PropertyPathDescriptions[Index]
```

<a id="sym-730702"></a>

## URigVMMemoryStorage::GetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1194 · function

```
ERigVMMemoryType URigVMMemoryStorage::GetMemoryType() const
```

AST · строки 1194–1202

```
1196 Если (URigVMMemoryStorageGeneratorClass* Class = Cast<URigVMMemoryStorageGeneratorClass>(GetClass()))
1198   Возвращает Class->GetMemoryType()
1201 Возвращает ERigVMMemoryType::Debug
```

<a id="sym-730703"></a>

## URigVMMemoryStorage::GetMemoryHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1205 · function

```
uint32 URigVMMemoryStorage::GetMemoryHash() const
```

AST · строки 1205–1213

```
1207 Если (URigVMMemoryStorageGeneratorClass* Class = Cast<URigVMMemoryStorageGeneratorClass>(GetClass()))
1209   Возвращает Class->GetMemoryHash()
1212 Возвращает 0
```

<a id="sym-730704"></a>

## URigVMMemoryStorage::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1216 · function

```
int32 URigVMMemoryStorage::Num() const
```

AST · строки 1216–1219

```
1218 Возвращает GetProperties().Num()
```

<a id="sym-730705"></a>

## URigVMMemoryStorage::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1222 · function

```
bool URigVMMemoryStorage::IsValidIndex(int32 InIndex) const
```

AST · строки 1222–1225

```
1224 Возвращает GetProperties().IsValidIndex(InIndex)
```

<a id="sym-730706"></a>

## URigVMMemoryStorage::GetProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1228 · prototype

```
const TArray<const FProperty * > & URigVMMemoryStorage::GetProperties() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727921)

Комментарий исходника

```
Returns the properties provided by this instance
```

<a id="sym-730707"></a>

## URigVMMemoryStorage::GetPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1231 · prototype

```
const TArray<FRigVMPropertyPath> & URigVMMemoryStorage::GetPropertyPaths() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727922)

Комментарий исходника

```
Returns the property paths provided by this instance
```

<a id="sym-730708"></a>

## URigVMMemoryStorage::GetPropertyIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1234 · prototype

```
int32 URigVMMemoryStorage::GetPropertyIndex(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727923)

Комментарий исходника

```
Returns the index of a property given the property itself
```

<a id="sym-730709"></a>

## URigVMMemoryStorage::GetPropertyIndexByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1237 · prototype

```
int32 URigVMMemoryStorage::GetPropertyIndexByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727924)

Комментарий исходника

```
Returns the index of a property given its name
```

<a id="sym-730710"></a>

## URigVMMemoryStorage::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1240 · function

```
const FProperty * URigVMMemoryStorage::GetProperty(int32 InPropertyIndex) const
```

AST · строки 1240–1243

```
1242 Возвращает GetProperties()[InPropertyIndex]
```

<a id="sym-730711"></a>

## URigVMMemoryStorage::FindPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1246 · prototype

```
FProperty * URigVMMemoryStorage::FindPropertyByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727925)

Комментарий исходника

```
Returns a property given its name (or nullptr if the name wasn't found)
```

<a id="sym-730712"></a>

## URigVMMemoryStorage::GetOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1249 · prototype

```
FRigVMOperand URigVMMemoryStorage::GetOperand(int32 InPropertyIndex,int32 InPropertyPathIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727926)

Комментарий исходника

```
Creates and returns a new operand for a property (and optionally a property path)
```

<a id="sym-730713"></a>

## URigVMMemoryStorage::GetOperandByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1252 · prototype

```
FRigVMOperand URigVMMemoryStorage::GetOperandByName(const FName & InName,int32 InPropertyPathIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727927)

Комментарий исходника

```
Creates and returns a new operand for a property (and optionally a property path)
```

<a id="sym-730714"></a>

## URigVMMemoryStorage::GetStatistics

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1255 · function

```
FRigVMMemoryStatistics URigVMMemoryStorage::GetStatistics() const
```

AST · строки 1255–1267

```
1257 Если (URigVMMemoryStorageGeneratorClass* Class = Cast<URigVMMemoryStorageGeneratorClass>(GetClass()))
1259   Возвращает Class->GetStatistics()
1262 Объявляет — FRigVMMemoryStatistics Statistics;
1263 Записывает в Statistics.RegisterCount значение 0
1264 Записывает в Statistics.DataBytes значение URigVMMemoryStorage::StaticClass()->GetStructureSize()
1265 Записывает в Statistics.TotalBytes значение Statistics.DataBytes
1266 Возвращает Statistics
```

<a id="sym-730715"></a>

## URigVMMemoryStorage::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1270 · function

```
bool URigVMMemoryStorage::IsArray(int32 InPropertyIndex) const
```

AST · строки 1270–1273

```
1272 Возвращает GetProperty(InPropertyIndex)->IsA<FArrayProperty>()
```

<a id="sym-730716"></a>

## URigVMMemoryStorage::IsMap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1276 · function

```
bool URigVMMemoryStorage::IsMap(int32 InPropertyIndex) const
```

AST · строки 1276–1279

```
1278 Возвращает GetProperty(InPropertyIndex)->IsA<FMapProperty>()
```

<a id="sym-730717"></a>

## URigVMMemoryStorage::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1283 · function

```
T * URigVMMemoryStorage::GetData(int32 InPropertyIndex)
```

AST · строки 1283–1288

```
1285 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
1286 Вызывает check(Properties.IsValidIndex(InPropertyIndex))
1287 Возвращает Properties[InPropertyIndex]->ContainerPtrToValuePtr<T>(this)
```

<a id="sym-730718"></a>

## URigVMMemoryStorage::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1292 · function

```
T * URigVMMemoryStorage::GetDataByName(const FName & InName)
```

AST · строки 1292–1300

```
1294 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1295 Если (PropertyIndex == INDEX_NONE)
1297   Возвращает nullptr
1299 Возвращает GetData<T>(PropertyIndex)
```

<a id="sym-730719"></a>

## URigVMMemoryStorage::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1304 · function

```
T * URigVMMemoryStorage::GetData(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 1304–1308

```
1306 Объявляет — const FProperty* Property = GetProperty(InPropertyIndex);
1307 Возвращает InPropertyPath.GetData<T>(GetData<uint8>(InPropertyIndex), Property)
```

<a id="sym-730720"></a>

## URigVMMemoryStorage::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1312 · function

```
T * URigVMMemoryStorage::GetDataByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 1312–1320

```
1314 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1315 Если (PropertyIndex == INDEX_NONE)
1317   Возвращает nullptr
1319 Возвращает GetData<T>(PropertyIndex, InPropertyPath)
```

<a id="sym-730721"></a>

## URigVMMemoryStorage::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1324 · function

```
T * URigVMMemoryStorage::GetData(const FRigVMOperand & InOperand)
```

AST · строки 1324–1338

```
1326 Объявляет — const int32 PropertyIndex = InOperand.GetRegisterIndex();
1327 Объявляет — const int32 PropertyPathIndex = InOperand.GetRegisterOffset();
1329 Вызывает check(GetProperties().IsValidIndex(PropertyIndex))
1331 Если (PropertyPathIndex == INDEX_NONE)
1333   Возвращает GetData<T>(PropertyIndex)
1336 Вызывает check(GetPropertyPaths().IsValidIndex(PropertyPathIndex))
1337 Возвращает GetData<T>(PropertyIndex, GetPropertyPaths()[PropertyPathIndex])
```

<a id="sym-730722"></a>

## URigVMMemoryStorage::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1342 · function

```
T & URigVMMemoryStorage::GetRef(int32 InPropertyIndex)
```

Границы Ctags · строки 1342–1345

```
1344 Возвращает *GetData<T>(InPropertyIndex)
```

<a id="sym-730723"></a>

## URigVMMemoryStorage::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1349 · function

```
T & URigVMMemoryStorage::GetRefByName(const FName & InName)
```

Границы Ctags · строки 1349–1352

```
1351 Возвращает *GetDataByName<T>(InName)
```

<a id="sym-730724"></a>

## URigVMMemoryStorage::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1356 · function

```
T & URigVMMemoryStorage::GetRef(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 1356–1359

```
1358 Возвращает *GetData<T>(InPropertyIndex, InPropertyPath)
```

<a id="sym-730725"></a>

## URigVMMemoryStorage::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1363 · function

```
T & URigVMMemoryStorage::GetRefByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 1363–1366

```
1365 Возвращает *GetDataByName<T>(InName, InPropertyPath)
```

<a id="sym-730726"></a>

## URigVMMemoryStorage::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1370 · function

```
T & URigVMMemoryStorage::GetRef(const FRigVMOperand & InOperand)
```

Границы Ctags · строки 1370–1373

```
1372 Возвращает *GetData<T>(InOperand)
```

<a id="sym-730727"></a>

## URigVMMemoryStorage::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1376 · prototype

```
FString URigVMMemoryStorage::GetDataAsString(int32 InPropertyIndex,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727909)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-730728"></a>

## URigVMMemoryStorage::GetDataAsStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1379 · function

```
FString URigVMMemoryStorage::GetDataAsStringByName(const FName & InName,int32 PortFlags=PPF_None)
```

AST · строки 1379–1383

```
1381 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1382 Возвращает GetDataAsString(PropertyIndex, PortFlags)
```

<a id="sym-730729"></a>

## URigVMMemoryStorage::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1386 · prototype

```
FString URigVMMemoryStorage::GetDataAsString(const FRigVMOperand & InOperand,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727910)

Комментарий исходника

```
Returns the exported text for a given operand
```

<a id="sym-730730"></a>

## URigVMMemoryStorage::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1389 · prototype

```
FString URigVMMemoryStorage::GetDataAsStringSafe(int32 InPropertyIndex,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727911)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-730731"></a>

## URigVMMemoryStorage::GetDataAsStringByNameSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1392 · function

```
FString URigVMMemoryStorage::GetDataAsStringByNameSafe(const FName & InName,int32 PortFlags=PPF_None)
```

AST · строки 1392–1396

```
1394 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1395 Возвращает GetDataAsStringSafe(PropertyIndex, PortFlags)
```

<a id="sym-730732"></a>

## URigVMMemoryStorage::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1399 · prototype

```
FString URigVMMemoryStorage::GetDataAsStringSafe(const FRigVMOperand & InOperand,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727912)

Комментарий исходника

```
Returns the exported text for a given operand
```

<a id="sym-730733"></a>

## URigVMMemoryStorage::SetDataFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1402 · prototype

```
bool URigVMMemoryStorage::SetDataFromString(int32 InPropertyIndex,const FString & InValue)
```

[Разбор связанной реализации](symbols-0728.md#sym-727913)

Комментарий исходника

```
Sets the content of a property by index given an exported string. Returns true if succeeded
```

<a id="sym-730734"></a>

## URigVMMemoryStorage::SetDataFromStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1405 · function

```
bool URigVMMemoryStorage::SetDataFromStringByName(const FName & InName,const FString & InValue)
```

AST · строки 1405–1409

```
1407 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1408 Возвращает SetDataFromString(PropertyIndex, InValue)
```

<a id="sym-730735"></a>

## URigVMMemoryStorage::GetHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1412 · prototype

```
FRigVMMemoryHandle URigVMMemoryStorage::GetHandle(int32 InPropertyIndex,const FRigVMPropertyPath * InPropertyPath=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727914)

Комментарий исходника

```
Returns the handle for a given property by index (and optionally property path)
```

<a id="sym-730736"></a>

## URigVMMemoryStorage::GetHandleByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1415 · function

```
FRigVMMemoryHandle URigVMMemoryStorage::GetHandleByName(const FName & InName,const FRigVMPropertyPath * InPropertyPath=nullptr)
```

AST · строки 1415–1419

```
1417 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
1418 Возвращает GetHandle(PropertyIndex, InPropertyPath)
```

<a id="sym-730737"></a>

## URigVMMemoryStorage::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1429 · prototype

```
bool URigVMMemoryStorage::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FProperty * InSourceProperty,const uint8 * InSourcePtr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727915)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property
@param InTargetProperty The target property to copy into
@param InTargetPtr The memory of the target value to copy into
@param InSourceProperty The source property to copy from
@param InSourcePtr The memory of the source value to copy from
@return true if the copy operations was successful
```

<a id="sym-730738"></a>

## URigVMMemoryStorage::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1446 · prototype

```
bool URigVMMemoryStorage::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FRigVMPropertyPath & InTargetPropertyPath,const FProperty * InSourceProperty,const uint8 * InSourcePtr,const FRigVMPropertyPath & InSourcePropertyPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727916)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant supports property paths for both target and source.
@param InTargetProperty The target property to copy into
@param InTargetPtr The memory of the target value to copy into
@param InTargetPropertyPath The property path to use when traversing the target memory.
@param InSourceProperty The source property to copy from
@param InSourcePtr The memory of the source value to copy from
@param InSourcePropertyPath The property path to use when traversing the source memory.
@return true if the copy operations was successful
```

<a id="sym-730739"></a>

## URigVMMemoryStorage::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1465 · prototype

```
bool URigVMMemoryStorage::CopyProperty(URigVMMemoryStorage * InTargetStorage,int32 InTargetPropertyIndex,const FRigVMPropertyPath & InTargetPropertyPath,URigVMMemoryStorage * InSourceStorage,int32 InSourcePropertyIndex,const FRigVMPropertyPath & InSourcePropertyPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727918)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant retrieves the memory pointers given target and source storage objects.
@param InTargetStorage The target property to copy into
@param InTargetPropertyIndex The index of the value to use on the InTargetStorage
@param InTargetPropertyPath The property path to use when traversing the target memory.
@param InSourceStorage The source property to copy from
@param InSourcePropertyIndex The index of the value to use on the InSourceStorage
@param InSourcePropertyPath The property path to use when traversing the source memory.
@return true if the copy operations was successful
```

<a id="sym-730740"></a>

## URigVMMemoryStorage::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1480 · prototype

```
bool URigVMMemoryStorage::CopyProperty(FRigVMMemoryHandle & InTargetHandle,FRigVMMemoryHandle & InSourceHandle)
```

[Разбор связанной реализации](symbols-0728.md#sym-727919)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant retrieves the memory pointers given target and source storage objects.
@param InTargetHandle The handle of the target memory to copy into
@param InSourceHandle The handle of the source memory to copy from
@return true if the copy operations was successful
```

<a id="sym-730741"></a>

## URigVMMemoryStorage::CopyFrom

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorage.h, строка 1484 · prototype

```
void URigVMMemoryStorage::CopyFrom(URigVMMemoryStorage * InSourceMemory)
```

[Разбор связанной реализации](symbols-0728.md#sym-727920)

<a id="sym-730742"></a>

## FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 18 · prototype

```
UE_API FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct()
```

[Разбор связанной реализации](symbols-0728.md#sym-727928)

<a id="sym-730743"></a>

## FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 19 · prototype

```
UE_API FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct(ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-727929)

<a id="sym-730744"></a>

## FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 20 · prototype

```
UE_API FRigVMMemoryStorageStruct::FRigVMMemoryStorageStruct(ERigVMMemoryType InMemoryType,const TArray<FRigVMPropertyDescription> & InPropertyDescriptions,const TArray<FRigVMPropertyPathDescription> & InPropertyPaths=TArray<FRigVMPropertyPathDescription> ())
```

[Разбор связанной реализации](symbols-0728.md#sym-727930)

<a id="sym-730745"></a>

## FRigVMMemoryStorageStruct::~FRigVMMemoryStorageStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 21 · prototype

```
UE_API FRigVMMemoryStorageStruct::~FRigVMMemoryStorageStruct()
```

[Разбор связанной реализации](symbols-0728.md#sym-727931)

<a id="sym-730746"></a>

## FRigVMMemoryStorageStruct::InitializeFromNativeStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 23 · prototype

```
UE_API void FRigVMMemoryStorageStruct::InitializeFromNativeStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0728.md#sym-727932)

<a id="sym-730747"></a>

## FRigVMMemoryStorageStruct::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 25 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727933)

<a id="sym-730748"></a>

## FRigVMMemoryStorageStruct::AddStructReferencedObjects

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 26 · prototype

```
UE_API void FRigVMMemoryStorageStruct::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0728.md#sym-727934)

<a id="sym-730749"></a>

## FRigVMMemoryStorageStruct::GetUserDefinedDependencies

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 27 · prototype

```
UE_API void FRigVMMemoryStorageStruct::GetUserDefinedDependencies(TArray<const UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727935)

<a id="sym-730750"></a>

## FRigVMMemoryStorageStruct::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 28 · prototype

```
UE_API void FRigVMMemoryStorageStruct::GetRequiredPlugins(TArray<FString> & OutPlugins) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727937)

<a id="sym-730751"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 30 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMMemoryStorageStruct & P)
```

Границы Ctags · строки 30–34

```
32 Вызывает P.Serialize(Ar)
33 Возвращает Ar
```

<a id="sym-730752"></a>

## FRigVMMemoryStorageStruct::IsClassOf

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 36 · function

```
bool FRigVMMemoryStorageStruct::IsClassOf(const FRigVMMemoryStorageStruct * InElement)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-730753"></a>

## FRigVMMemoryStorageStruct::SetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 43 · function

```
void FRigVMMemoryStorageStruct::SetMemoryType(ERigVMMemoryType InMemoryType)
```

Выполняет присваивание MemoryType из InMemoryType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в MemoryType значение InMemoryType
```

<a id="sym-730754"></a>

## FRigVMMemoryStorageStruct::GetMemoryType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 47 · function

```
ERigVMMemoryType FRigVMMemoryStorageStruct::GetMemoryType() const
```

AST · строки 47–50

```
49 Возвращает MemoryType
```

<a id="sym-730755"></a>

## FRigVMMemoryStorageStruct::AddProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 59 · prototype

```
UE_API void FRigVMMemoryStorageStruct::AddProperties(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions,const TArray<FRigVMPropertyPathDescription> & InPropertyPathDescriptions=TArray<FRigVMPropertyPathDescription> ())
```

[Разбор связанной реализации](symbols-0728.md#sym-727940)

Комментарий исходника

```
Adds properties to the storage. If property of same name already exists, it will be replaced with the new type.
Numeric property values will be converted if possible, when a property's type changes.
@param Descriptors : Descriptors of new properties to add.
```

<a id="sym-730756"></a>

## FRigVMMemoryStorageStruct::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 63 · function

```
int32 FRigVMMemoryStorageStruct::Num() const
```

AST · строки 63–67

```
65 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
66 Возвращает Properties.Num()
```

<a id="sym-730757"></a>

## FRigVMMemoryStorageStruct::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 70 · function

```
bool FRigVMMemoryStorageStruct::IsValidIndex(int32 InIndex) const
```

AST · строки 70–74

```
72 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
73 Возвращает Properties.IsValidIndex(InIndex)
```

<a id="sym-730758"></a>

## FRigVMMemoryStorageStruct::GetProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 78 · function

```
const TArray<const FProperty * > & FRigVMMemoryStorageStruct::GetProperties() const
```

Границы Ctags · строки 78–81

```
80 Возвращает LinkedProperties
```

<a id="sym-730759"></a>

## FRigVMMemoryStorageStruct::GetPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 84 · function

```
const TArray<FRigVMPropertyPath> & FRigVMMemoryStorageStruct::GetPropertyPaths() const
```

Границы Ctags · строки 84–87

```
86 Возвращает PropertyPaths
```

<a id="sym-730760"></a>

## FRigVMMemoryStorageStruct::GetPropertyIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 90 · prototype

```
UE_API int32 FRigVMMemoryStorageStruct::GetPropertyIndex(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727942)

Комментарий исходника

```
Returns the index of a property given the property itself
```

<a id="sym-730761"></a>

## FRigVMMemoryStorageStruct::GetPropertyIndexByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 93 · prototype

```
UE_API int32 FRigVMMemoryStorageStruct::GetPropertyIndexByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727943)

Комментарий исходника

```
Returns the index of a property given its name
```

<a id="sym-730762"></a>

## FRigVMMemoryStorageStruct::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 96 · function

```
const FProperty * FRigVMMemoryStorageStruct::GetProperty(int32 InPropertyIndex) const
```

AST · строки 96–100

```
98 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
99 Возвращает Properties[InPropertyIndex]
```

<a id="sym-730763"></a>

## FRigVMMemoryStorageStruct::FindPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 103 · prototype

```
UE_API FProperty * FRigVMMemoryStorageStruct::FindPropertyByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727944)

Комментарий исходника

```
Returns a property given its name (or nullptr if the name wasn't found)
```

<a id="sym-730764"></a>

## FRigVMMemoryStorageStruct::GetOperand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 106 · prototype

```
UE_API FRigVMOperand FRigVMMemoryStorageStruct::GetOperand(int32 InPropertyIndex,int32 InPropertyPathIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727945)

Комментарий исходника

```
Creates and returns a new operand for a property (and optionally a property path)
```

<a id="sym-730765"></a>

## FRigVMMemoryStorageStruct::GetOperandByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 109 · prototype

```
UE_API FRigVMOperand FRigVMMemoryStorageStruct::GetOperandByName(const FName & InName,int32 InPropertyPathIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727946)

Комментарий исходника

```
Creates and returns a new operand for a property (and optionally a property path)
```

<a id="sym-730766"></a>

## FRigVMMemoryStorageStruct::GetContainerPtr

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 112 · prototype

```
UE_API void * FRigVMMemoryStorageStruct::GetContainerPtr() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727947)

Комментарий исходника

```
Returns the raw memory storage pointer
```

<a id="sym-730767"></a>

## FRigVMMemoryStorageStruct::GetMemoryHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 114 · prototype

```
UE_API uint32 FRigVMMemoryStorageStruct::GetMemoryHash() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727948)

<a id="sym-730768"></a>

## FRigVMMemoryStorageStruct::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 117 · function

```
bool FRigVMMemoryStorageStruct::IsArray(int32 InPropertyIndex) const
```

AST · строки 117–120

```
119 Возвращает GetProperty(InPropertyIndex)->IsA<FArrayProperty>()
```

<a id="sym-730769"></a>

## FRigVMMemoryStorageStruct::IsMap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 123 · function

```
bool FRigVMMemoryStorageStruct::IsMap(int32 InPropertyIndex) const
```

AST · строки 123–126

```
125 Возвращает GetProperty(InPropertyIndex)->IsA<FMapProperty>()
```

<a id="sym-730770"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 132 · function

```
T * FRigVMMemoryStorageStruct::GetData(int32 InPropertyIndex)
```

AST · строки 132–137

```
134 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
135 Вызывает check(Properties.IsValidIndex(InPropertyIndex))
136 Возвращает Properties[InPropertyIndex]->ContainerPtrToValuePtr<T>(GetMutableValue().GetMemory())
```

<a id="sym-730771"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 139 · function

```
const T * FRigVMMemoryStorageStruct::GetData(int32 InPropertyIndex) const
```

AST · строки 139–144

```
141 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
142 Вызывает check(Properties.IsValidIndex(InPropertyIndex))
143 Возвращает Properties[InPropertyIndex]->ContainerPtrToValuePtr<T>(GetValue().GetMemory())
```

<a id="sym-730772"></a>

## FRigVMMemoryStorageStruct::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 148 · function

```
T * FRigVMMemoryStorageStruct::GetDataByName(const FName & InName)
```

AST · строки 148–156

```
150 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
151 Если (PropertyIndex == INDEX_NONE)
153   Возвращает nullptr
155 Возвращает GetData<T>(PropertyIndex)
```

<a id="sym-730773"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 160 · function

```
T * FRigVMMemoryStorageStruct::GetData(const FProperty * Property)
```

AST · строки 160–168

```
162 Если (const int32 PropertyIndex = GetPropertyIndex(Property); PropertyIndex != INDEX_NONE)
164   Возвращает GetData<T>(PropertyIndex)
167 Возвращает nullptr
```

<a id="sym-730774"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 170 · function

```
const T * FRigVMMemoryStorageStruct::GetData(const FProperty * Property) const
```

AST · строки 170–178

```
172 Если (const int32 PropertyIndex = GetPropertyIndex(Property); PropertyIndex != INDEX_NONE)
174   Возвращает GetData<T>(PropertyIndex)
177 Возвращает nullptr
```

<a id="sym-730775"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 182 · function

```
T * FRigVMMemoryStorageStruct::GetData(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 182–186

```
184 Объявляет — const FProperty* Property = GetProperty(InPropertyIndex);
185 Возвращает InPropertyPath.GetData<T>(GetData<uint8>(InPropertyIndex), Property)
```

<a id="sym-730776"></a>

## FRigVMMemoryStorageStruct::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 190 · function

```
T * FRigVMMemoryStorageStruct::GetDataByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 190–198

```
192 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
193 Если (PropertyIndex == INDEX_NONE)
195   Возвращает nullptr
197 Возвращает GetData<T>(PropertyIndex, InPropertyPath)
```

<a id="sym-730777"></a>

## FRigVMMemoryStorageStruct::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 202 · function

```
T * FRigVMMemoryStorageStruct::GetData(const FRigVMOperand & InOperand)
```

AST · строки 202–216

```
204 Объявляет — const int32 PropertyIndex = InOperand.GetRegisterIndex();
205 Объявляет — const int32 PropertyPathIndex = InOperand.GetRegisterOffset();
207 Вызывает check(GetProperties().IsValidIndex(PropertyIndex))
209 Если (PropertyPathIndex == INDEX_NONE)
211   Возвращает GetData<T>(PropertyIndex)
214 Вызывает check(GetPropertyPaths().IsValidIndex(PropertyPathIndex))
215 Возвращает GetData<T>(PropertyIndex, GetPropertyPaths()[PropertyPathIndex])
```

<a id="sym-730778"></a>

## FRigVMMemoryStorageStruct::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 220 · function

```
T & FRigVMMemoryStorageStruct::GetRef(int32 InPropertyIndex)
```

Границы Ctags · строки 220–223

```
222 Возвращает *GetData<T>(InPropertyIndex)
```

<a id="sym-730779"></a>

## FRigVMMemoryStorageStruct::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 227 · function

```
T & FRigVMMemoryStorageStruct::GetRefByName(const FName & InName)
```

Границы Ctags · строки 227–230

```
229 Возвращает *GetDataByName<T>(InName)
```

<a id="sym-730780"></a>

## FRigVMMemoryStorageStruct::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 234 · function

```
T & FRigVMMemoryStorageStruct::GetRef(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 234–237

```
236 Возвращает *GetData<T>(InPropertyIndex, InPropertyPath)
```

<a id="sym-730781"></a>

## FRigVMMemoryStorageStruct::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 241 · function

```
T & FRigVMMemoryStorageStruct::GetRefByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 241–244

```
243 Возвращает *GetDataByName<T>(InName, InPropertyPath)
```

<a id="sym-730782"></a>

## FRigVMMemoryStorageStruct::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 248 · function

```
T & FRigVMMemoryStorageStruct::GetRef(const FRigVMOperand & InOperand)
```

Границы Ctags · строки 248–251

```
250 Возвращает *GetData<T>(InOperand)
```

<a id="sym-730783"></a>

## FRigVMMemoryStorageStruct::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 256 · prototype

```
UE_API FString FRigVMMemoryStorageStruct::GetDataAsString(int32 InPropertyIndex,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727949)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-730784"></a>

## FRigVMMemoryStorageStruct::GetDataAsStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 259 · function

```
FString FRigVMMemoryStorageStruct::GetDataAsStringByName(const FName & InName,int32 PortFlags=PPF_None) const
```

AST · строки 259–263

```
261 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
262 Возвращает GetDataAsString(PropertyIndex, PortFlags)
```

<a id="sym-730785"></a>

## FRigVMMemoryStorageStruct::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 266 · prototype

```
UE_API FString FRigVMMemoryStorageStruct::GetDataAsString(const FRigVMOperand & InOperand,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727950)

Комментарий исходника

```
Returns the exported text for a given operand
```

<a id="sym-730786"></a>

## FRigVMMemoryStorageStruct::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 269 · prototype

```
UE_API FString FRigVMMemoryStorageStruct::GetDataAsStringSafe(int32 InPropertyIndex,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727951)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-730787"></a>

## FRigVMMemoryStorageStruct::GetDataAsStringByNameSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 272 · function

```
FString FRigVMMemoryStorageStruct::GetDataAsStringByNameSafe(const FName & InName,int32 PortFlags=PPF_None) const
```

AST · строки 272–276

```
274 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
275 Возвращает GetDataAsStringSafe(PropertyIndex, PortFlags)
```

<a id="sym-730788"></a>

## FRigVMMemoryStorageStruct::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 279 · prototype

```
UE_API FString FRigVMMemoryStorageStruct::GetDataAsStringSafe(const FRigVMOperand & InOperand,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727952)

Комментарий исходника

```
Returns the exported text for a given operand
```

<a id="sym-730789"></a>

## FRigVMMemoryStorageStruct::SetDataFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 282 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::SetDataFromString(int32 InPropertyIndex,const FString & InValue)
```

[Разбор связанной реализации](symbols-0728.md#sym-727953)

Комментарий исходника

```
Sets the content of a property by index given an exported string. Returns true if succeeded
```

<a id="sym-730790"></a>

## FRigVMMemoryStorageStruct::SetDataFromStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 285 · function

```
bool FRigVMMemoryStorageStruct::SetDataFromStringByName(const FName & InName,const FString & InValue)
```

AST · строки 285–289

```
287 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
288 Возвращает SetDataFromString(PropertyIndex, InValue)
```

<a id="sym-730791"></a>

## FRigVMMemoryStorageStruct::GetHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 294 · prototype

```
UE_API FRigVMMemoryHandle FRigVMMemoryStorageStruct::GetHandle(int32 InPropertyIndex,const FRigVMPropertyPath * InPropertyPath=nullptr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727954)

Комментарий исходника

```
Returns the handle for a given property by index (and optionally property path)
```

<a id="sym-730792"></a>

## FRigVMMemoryStorageStruct::GetHandleByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 297 · function

```
FRigVMMemoryHandle FRigVMMemoryStorageStruct::GetHandleByName(const FName & InName,const FRigVMPropertyPath * InPropertyPath=nullptr)
```

AST · строки 297–301

```
299 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
300 Возвращает GetHandle(PropertyIndex, InPropertyPath)
```

<a id="sym-730793"></a>

## FRigVMMemoryStorageStruct::SetPropertyPathDescriptions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 305 · function

```
void FRigVMMemoryStorageStruct::SetPropertyPathDescriptions(const TArray<FRigVMPropertyPathDescription> & InPropertyPathDescriptions)
```

Выполняет присваивание PropertyPathDescriptions из InPropertyPathDescriptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в PropertyPathDescriptions значение InPropertyPathDescriptions
```

<a id="sym-730794"></a>

## FRigVMMemoryStorageStruct::ResetPropertyPathDescriptions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 310 · function

```
void FRigVMMemoryStorageStruct::ResetPropertyPathDescriptions()
```

Передаёт управление PropertyPathDescriptions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает PropertyPathDescriptions.Reset()
```

<a id="sym-730795"></a>

## FRigVMMemoryStorageStruct::Refresh

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 315 · prototype

```
UE_API void FRigVMMemoryStorageStruct::Refresh()
```

[Разбор связанной реализации](symbols-0728.md#sym-727962)

<a id="sym-730796"></a>

## FRigVMMemoryStorageStruct::RefreshPropertyPaths

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 316 · prototype

```
UE_API void FRigVMMemoryStorageStruct::RefreshPropertyPaths()
```

[Разбор связанной реализации](symbols-0728.md#sym-727963)

<a id="sym-730797"></a>

## FRigVMMemoryStorageStruct::IsValidPropertyPathDescriptionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 318 · function

```
bool FRigVMMemoryStorageStruct::IsValidPropertyPathDescriptionIndex(int32 Index) const
```

Возвращает результат PropertyPathDescriptions.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает PropertyPathDescriptions.IsValidIndex(Index)
```

<a id="sym-730798"></a>

## FRigVMMemoryStorageStruct::GetPropertyPathDescriptionByIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 323 · function

```
const FRigVMPropertyPathDescription * FRigVMMemoryStorageStruct::GetPropertyPathDescriptionByIndex(int32 Index) const
```

AST · строки 323–326

```
325 Возвращает &PropertyPathDescriptions[Index]
```

<a id="sym-730799"></a>

## FRigVMMemoryStorageStruct::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 336 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FProperty * InSourceProperty,const uint8 * InSourcePtr)
```

[Разбор связанной реализации](symbols-0728.md#sym-727955)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property
@param InTargetProperty The target property to copy into
@param InTargetPtr The memory of the target value to copy into
@param InSourceProperty The source property to copy from
@param InSourcePtr The memory of the source value to copy from
@return true if the copy operations was successful
```

<a id="sym-730800"></a>

## FRigVMMemoryStorageStruct::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 353 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FRigVMPropertyPath & InTargetPropertyPath,const FProperty * InSourceProperty,const uint8 * InSourcePtr,const FRigVMPropertyPath & InSourcePropertyPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727956)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant supports property paths for both target and source.
@param InTargetProperty The target property to copy into
@param InTargetPtr The memory of the target value to copy into
@param InTargetPropertyPath The property path to use when traversing the target memory.
@param InSourceProperty The source property to copy from
@param InSourcePtr The memory of the source value to copy from
@param InSourcePropertyPath The property path to use when traversing the source memory.
@return true if the copy operations was successful
```

<a id="sym-730801"></a>

## FRigVMMemoryStorageStruct::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 372 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::CopyProperty(FRigVMMemoryStorageStruct * InTargetStorage,int32 InTargetPropertyIndex,const FRigVMPropertyPath & InTargetPropertyPath,FRigVMMemoryStorageStruct * InSourceStorage,int32 InSourcePropertyIndex,const FRigVMPropertyPath & InSourcePropertyPath)
```

[Разбор связанной реализации](symbols-0728.md#sym-727958)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant retrieves the memory pointers given target and source storage objects.
@param InTargetStorage The target property to copy into
@param InTargetPropertyIndex The index of the value to use on the InTargetStorage
@param InTargetPropertyPath The property path to use when traversing the target memory.
@param InSourceStorage The source property to copy from
@param InSourcePropertyIndex The index of the value to use on the InSourceStorage
@param InSourcePropertyPath The property path to use when traversing the source memory.
@return true if the copy operations was successful
```

<a id="sym-730802"></a>

## FRigVMMemoryStorageStruct::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 387 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::CopyProperty(FRigVMMemoryHandle & InTargetHandle,FRigVMMemoryHandle & InSourceHandle)
```

[Разбор связанной реализации](symbols-0728.md#sym-727959)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property.
This variant retrieves the memory pointers given target and source storage objects.
@param InTargetHandle The handle of the target memory to copy into
@param InSourceHandle The handle of the source memory to copy from
@return true if the copy operations was successful
```

<a id="sym-730803"></a>

## FRigVMMemoryStorageStruct::GetStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 394 · prototype

```
UE_API const UStruct * FRigVMMemoryStorageStruct::GetStruct() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727960)

Комментарий исходника

```
Returns the PropertyBag struct using a standard function signature, so it can be used at IStructureDataProvider
```

<a id="sym-730804"></a>

## FRigVMMemoryStorageStruct::GeneratePropertyBagDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 397 · prototype

```
UE_API FPropertyBagPropertyDesc FRigVMMemoryStorageStruct::GeneratePropertyBagDescriptor(const FRigVMPropertyDescription & RigVMDescriptor)
```

[Разбор связанной реализации](symbols-0728.md#sym-727965)

Комментарий исходника

```
Helper function to generate a property bag desc from a FRigVMPropertyDescription
```

<a id="sym-730805"></a>

## FRigVMMemoryStorageStruct::ForEachObjectDependency

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 417 · prototype

```
void FRigVMMemoryStorageStruct::ForEachObjectDependency(const TFunction<void (const UObject *)> & InCallBack) const
```

[Разбор связанной реализации](symbols-0728.md#sym-727939)

<a id="sym-730806"></a>

## FRigVMMemoryStorageStruct::RefreshLinkedProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 419 · prototype

```
UE_API void FRigVMMemoryStorageStruct::RefreshLinkedProperties()
```

[Разбор связанной реализации](symbols-0728.md#sym-727961)

<a id="sym-730807"></a>

## FRigVMMemoryStorageStruct::SetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 421 · prototype

```
UE_API void FRigVMMemoryStorageStruct::SetDefaultValues(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

[Разбор связанной реализации](symbols-0728.md#sym-727964)

<a id="sym-730808"></a>

## FRigVMMemoryStorageStruct::GetPropertyTypeDataFromVMDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMMemoryStorageStruct.h, строка 423 · prototype

```
UE_API bool FRigVMMemoryStorageStruct::GetPropertyTypeDataFromVMDescriptor(const FRigVMPropertyDescription & RigVMDescriptor,EPropertyBagPropertyType & OutBagPropertyType,FPropertyBagContainerTypes & OutBagContainerTypes)
```

[Разбор связанной реализации](symbols-0728.md#sym-727966)

<a id="sym-730809"></a>

## FRigVMNameOp::FRigVMNameOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 29 · function

```
FRigVMNameOp::FRigVMNameOp()
```

AST · строки 29–34

```
30 Инициализирует — : A(INDEX_NONE) , B(INDEX_NONE) , C(INDEX_NONE) , Type(ERigVMNameOp::None)
34 Пустое тело функции.
```

<a id="sym-730810"></a>

## FRigVMNameOp::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 36 · function

```
uint32 FRigVMNameOp::GetTypeHash(const FName & InName)
```

AST · строки 36–39

```
38 Возвращает HashCombine(InName.GetComparisonIndex().ToUnstableInt(), uint32(InName.GetNumber()))
```

<a id="sym-730811"></a>

## FRigVMNameOp::Concat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 41 · prototype

```
FRigVMNameOp FRigVMNameOp::Concat(const FName & InA,const FName & InB)
```

[Разбор связанной реализации](symbols-0728.md#sym-727967)

<a id="sym-730812"></a>

## FRigVMNameOp::Left

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 42 · prototype

```
FRigVMNameOp FRigVMNameOp::Left(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727968)

<a id="sym-730813"></a>

## FRigVMNameOp::Right

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 43 · prototype

```
FRigVMNameOp FRigVMNameOp::Right(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727969)

<a id="sym-730814"></a>

## FRigVMNameOp::LeftChop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 44 · prototype

```
FRigVMNameOp FRigVMNameOp::LeftChop(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727970)

<a id="sym-730815"></a>

## FRigVMNameOp::RightChop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 45 · prototype

```
FRigVMNameOp FRigVMNameOp::RightChop(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727971)

<a id="sym-730816"></a>

## FRigVMNameOp::Replace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 46 · prototype

```
FRigVMNameOp FRigVMNameOp::Replace(const FName & InA,const FName & InB,const FName & InC,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727972)

<a id="sym-730817"></a>

## FRigVMNameOp::EndsWith

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 47 · prototype

```
FRigVMNameOp FRigVMNameOp::EndsWith(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727973)

<a id="sym-730818"></a>

## FRigVMNameOp::StartsWith

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 48 · prototype

```
FRigVMNameOp FRigVMNameOp::StartsWith(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727974)

<a id="sym-730819"></a>

## FRigVMNameOp::Contains

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 49 · prototype

```
FRigVMNameOp FRigVMNameOp::Contains(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727975)

<a id="sym-730820"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 51 · function

```
uint32 GetTypeHash(const FRigVMNameOp & Op)
```

AST · строки 51–54

```
53 Возвращает HashCombine(Op.A, HashCombine(Op.B, HashCombine(Op.C, (uint32)Op.Type)))
```

<a id="sym-730821"></a>

## FRigVMNameOp::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 56 · function

```
bool FRigVMNameOp::operator ==(const FRigVMNameOp & Other) const
```

AST · строки 56–59

```
58 Возвращает Type == Other.Type && A == Other.A && B == Other.B && C == Other.C
```

<a id="sym-730822"></a>

## FRigVMNameOp::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 61 · function

```
bool FRigVMNameOp::operator !=(const FRigVMNameOp & Other) const
```

AST · строки 61–64

```
63 Возвращает Type != Other.Type || A != Other.A || B != Other.B || C != Other.C
```

<a id="sym-730823"></a>

## FRigVMNameOp::operator <

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 66 · function

```
bool FRigVMNameOp::operator <(const FRigVMNameOp & Other) const
```

AST · строки 66–81

```
68 Если (Type < Other.Type)
70   Возвращает true
72 Если (A < Other.A)
74   Возвращает true
76 Если (B < Other.B)
78   Возвращает true
80 Возвращает C < Other.C
```

<a id="sym-730824"></a>

## FRigVMNameOp::operator >

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 83 · function

```
bool FRigVMNameOp::operator >(const FRigVMNameOp & Other) const
```

AST · строки 83–98

```
85 Если (Type > Other.Type)
87   Возвращает true
89 Если (A > Other.A)
91   Возвращает true
93 Если (B > Other.B)
95   Возвращает true
97 Возвращает C > Other.C
```

<a id="sym-730825"></a>

## FRigVMNameCache::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 113 · function

```
void FRigVMNameCache::Reset()
```

AST · строки 113–117

```
115 Вызывает NameCache.Reset()
116 Вызывает BoolCache.Reset()
```

<a id="sym-730826"></a>

## FRigVMNameCache::Concat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 119 · prototype

```
FName FRigVMNameCache::Concat(const FName & InA,const FName & InB)
```

[Разбор связанной реализации](symbols-0728.md#sym-727976)

<a id="sym-730827"></a>

## FRigVMNameCache::Left

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 120 · prototype

```
FName FRigVMNameCache::Left(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727977)

<a id="sym-730828"></a>

## FRigVMNameCache::Right

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 121 · prototype

```
FName FRigVMNameCache::Right(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727978)

<a id="sym-730829"></a>

## FRigVMNameCache::LeftChop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 122 · prototype

```
FName FRigVMNameCache::LeftChop(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727979)

<a id="sym-730830"></a>

## FRigVMNameCache::RightChop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 123 · prototype

```
FName FRigVMNameCache::RightChop(const FName & InA,const uint32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727980)

<a id="sym-730831"></a>

## FRigVMNameCache::Replace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 124 · prototype

```
FName FRigVMNameCache::Replace(const FName & InA,const FName & InB,const FName & InC,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727981)

<a id="sym-730832"></a>

## FRigVMNameCache::EndsWith

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 125 · prototype

```
bool FRigVMNameCache::EndsWith(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727982)

<a id="sym-730833"></a>

## FRigVMNameCache::StartsWith

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 126 · prototype

```
bool FRigVMNameCache::StartsWith(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727983)

<a id="sym-730834"></a>

## FRigVMNameCache::Contains

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 127 · prototype

```
bool FRigVMNameCache::Contains(const FName & InA,const FName & InB,const ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0728.md#sym-727984)

<a id="sym-730835"></a>

## FRigVMNameCache::GetNameCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 129 · function

```
const TMap<FRigVMNameOp,FName> & FRigVMNameCache::GetNameCache() const
```

Границы Ctags · строки 129–129

```
129 Возвращает NameCache
```

<a id="sym-730836"></a>

## FRigVMNameCache::GetBoolCache

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 130 · function

```
const TMap<FRigVMNameOp,bool> & FRigVMNameCache::GetBoolCache() const
```

Границы Ctags · строки 130–130

```
130 Возвращает BoolCache
```

<a id="sym-730837"></a>

## FRigVMNameCache::GetNameOps

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 131 · prototype

```
TArray<FRigVMNameOp> FRigVMNameCache::GetNameOps() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727985)

<a id="sym-730838"></a>

## FRigVMNameCache::GetNameValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 132 · prototype

```
TArray<FName> FRigVMNameCache::GetNameValues() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727986)

<a id="sym-730839"></a>

## FRigVMNameCache::GetBoolOps

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 133 · prototype

```
TArray<FRigVMNameOp> FRigVMNameCache::GetBoolOps() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727987)

<a id="sym-730840"></a>

## FRigVMNameCache::GetBoolValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 134 · prototype

```
TArray<bool> FRigVMNameCache::GetBoolValues() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727988)

<a id="sym-730841"></a>

## FRigVMNameCache::CheckCacheSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNameCache.h, строка 139 · prototype

```
bool FRigVMNameCache::CheckCacheSize() const
```

[Разбор связанной реализации](symbols-0728.md#sym-727989)

<a id="sym-730842"></a>

## FRigVMNativizedContext::FRigVMNativizedContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 61 · prototype

```
UE_API FRigVMNativizedContext::FRigVMNativizedContext(FRigVMExtendedExecuteContext & InExecuteContext,FRigVMExecuteContext & InPublicContext)
```

[Разбор связанной реализации](symbols-0728.md#sym-727990)

<a id="sym-730843"></a>

## TRigVMNativizedLazyValue::TRigVMNativizedLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 70 · function

```
TRigVMNativizedLazyValue::TRigVMNativizedLazyValue(const ComputedType & Value,const FProperty * Property)
```

AST · строки 70–75

```
71 Инициализирует — : TRigVMLazyValue<ComputedType>(Value) , NativizedMemoryHandle((uint8*)&Value, Property, nullptr, nullptr)
74 Записывает в TRigVMLazyValueBase::MemoryHandle значение &NativizedMemoryHandle
```

<a id="sym-730844"></a>

## TRigVMNativizedLazyValue::TRigVMNativizedLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 77 · function

```
TRigVMNativizedLazyValue::TRigVMNativizedLazyValue(const ComputedType & Value,const FProperty * Property,int32 InBranchIndex,const TFunction<ERigVMExecuteResult ()> & ComputeCallback)
```

AST · строки 77–83

```
78 Инициализирует — : TRigVMLazyValue<ComputedType>(Value) , LazyBranch(InBranchIndex, ComputeCallback) , NativizedMemoryHandle((uint8*)&Value, Property, nullptr, &LazyBranch)
82 Записывает в TRigVMLazyValueBase::MemoryHandle значение &NativizedMemoryHandle
```

<a id="sym-730845"></a>

## TRigVMNativizedLazyValue::TRigVMNativizedLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 85 · function

```
TRigVMNativizedLazyValue::TRigVMNativizedLazyValue(const ComputedType & Value,const FProperty * Property,const TFunction<ERigVMExecuteResult ()> & ComputeCallback)
```

AST · строки 85–88

```
86 Инициализирует — : TRigVMNativizedLazyValue(Value, Property, INDEX_NONE, ComputeCallback)
87 Пустое тело функции.
```

<a id="sym-730846"></a>

## TRigVMNativizedLazyValue::~TRigVMNativizedLazyValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 90 · function

```
TRigVMNativizedLazyValue::~TRigVMNativizedLazyValue()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-730847"></a>

## TRigVMNativizedLazyValue::operator const ComputedType&

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 94 · function

```
TRigVMNativizedLazyValue::operator const ComputedType&() const
```

Границы Ctags · строки 94–97

```
96 Возвращает NativizedMemoryHandle.GetDataLazily<ComputedType>()
```

<a id="sym-730848"></a>

## TRigVMNativizedLazyValue::operator ComputedType&

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 99 · function

```
TRigVMNativizedLazyValue::operator ComputedType&()
```

Границы Ctags · строки 99–102

```
101 Возвращает NativizedMemoryHandle.GetDataLazily<ComputedType>()
```

<a id="sym-730849"></a>

## URigVMNativized::URigVMNativized

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 117 · prototype

```
UE_API URigVMNativized::URigVMNativized()
```

[Разбор связанной реализации](symbols-0728.md#sym-727991)

<a id="sym-730850"></a>

## URigVMNativized::~URigVMNativized

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 118 · prototype

```
UE_API URigVMNativized::~URigVMNativized()
```

[Разбор связанной реализации](symbols-0728.md#sym-727992)

<a id="sym-730851"></a>

## URigVMNativized::FindClassForHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 120 · prototype

```
UE_API UClass * URigVMNativized::FindClassForHash(uint32 InVMHash)
```

[Разбор связанной реализации](symbols-0728.md#sym-727993)

<a id="sym-730852"></a>

## URigVMNativized::RegisterClassForHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 121 · prototype

```
UE_API void URigVMNativized::RegisterClassForHash(uint32 InVMHash,UClass * InClass)
```

[Разбор связанной реализации](symbols-0728.md#sym-727994)

<a id="sym-730853"></a>

## URigVMNativized::GetNativizedClassMap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 122 · prototype

```
UE_API TMap<uint32,UClass * > & URigVMNativized::GetNativizedClassMap()
```

[Разбор связанной реализации](symbols-0728.md#sym-727995)

<a id="sym-730854"></a>

## URigVMNativized::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 125 · prototype

```
UE_API void URigVMNativized::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0728.md#sym-727996)

Комментарий исходника

```
URigVM interface
```

<a id="sym-730855"></a>

## URigVMNativized::PostLoad

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 126 · function

```
void URigVMNativized::PostLoad()
```

AST · строки 126–126

```
126 Завершает вызов без значения
```

<a id="sym-730856"></a>

## URigVMNativized::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 127 · prototype

```
UE_API void URigVMNativized::Reset(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727997)

<a id="sym-730857"></a>

## URigVMNativized::IsNativized

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 128 · function

```
bool URigVMNativized::IsNativized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-730858"></a>

## URigVMNativized::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 129 · function

```
void URigVMNativized::Empty(FRigVMExtendedExecuteContext & Context)
```

AST · строки 129–129

```
129 Завершает вызов без значения
```

<a id="sym-730859"></a>

## URigVMNativized::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 130 · prototype

```
UE_API bool URigVMNativized::Initialize(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0728.md#sym-727998)

<a id="sym-730860"></a>

## URigVMNativized::ExecuteVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 131 · prototype

```
UE_API ERigVMExecuteResult URigVMNativized::ExecuteVM(FRigVMExtendedExecuteContext & Context,const FName & InEntryName=NAME_None)
```

[Разбор связанной реализации](symbols-0728.md#sym-727999)

<a id="sym-730861"></a>

## URigVMNativized::AddRigVMFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 132 · function

```
int32 URigVMNativized::AddRigVMFunction(UScriptStruct * InRigVMStruct,const FName & InMethodName)
```

AST · строки 132–132

```
132 Возвращает INDEX_NONE
```

<a id="sym-730862"></a>

## URigVMNativized::GetRigVMFunctionName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 133 · function

```
FString URigVMNativized::GetRigVMFunctionName(int32 InFunctionIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FString()
```

<a id="sym-730863"></a>

## URigVMNativized::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 134 · prototype

```
UE_API FRigVMMemoryStorageStruct * URigVMNativized::GetMemoryByType(FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType)
```

[Разбор связанной реализации](symbols-0728.md#sym-728000)

<a id="sym-730864"></a>

## URigVMNativized::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 135 · prototype

```
UE_API const FRigVMMemoryStorageStruct * URigVMNativized::GetMemoryByType(const FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728001)

<a id="sym-730865"></a>

## URigVMNativized::ClearMemory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 136 · function

```
void URigVMNativized::ClearMemory(FRigVMExtendedExecuteContext & Context)
```

AST · строки 136–136

```
136 Завершает вызов без значения
```

<a id="sym-730866"></a>

## URigVMNativized::GetInstructions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 137 · prototype

```
UE_API const FRigVMInstructionArray & URigVMNativized::GetInstructions()
```

[Разбор связанной реализации](symbols-0729.md#sym-728002)

<a id="sym-730867"></a>

## URigVMNativized::GetByteCode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 138 · prototype

```
UE_API const FRigVMByteCode & URigVMNativized::GetByteCode() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728003)

<a id="sym-730868"></a>

## URigVMNativized::GetFunctions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 139 · prototype

```
UE_API const TArray<const FRigVMFunction * > & URigVMNativized::GetFunctions() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728004)

<a id="sym-730869"></a>

## URigVMNativized::GetFunctionNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 140 · prototype

```
UE_API const TArray<FName> & URigVMNativized::GetFunctionNames() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728005)

<a id="sym-730870"></a>

## URigVMNativized::GetFactories

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 141 · prototype

```
UE_API const TArray<const FRigVMDispatchFactory * > & URigVMNativized::GetFactories() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728006)

<a id="sym-730871"></a>

## URigVMNativized::ContainsEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 142 · function

```
bool URigVMNativized::ContainsEntry(const FName & InEntryName) const
```

AST · строки 142–142

```
142 Возвращает GetEntryNames().Contains(InEntryName)
```

<a id="sym-730872"></a>

## URigVMNativized::FindEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 143 · function

```
int32 URigVMNativized::FindEntry(const FName & InEntryName) const
```

AST · строки 143–143

```
143 Возвращает GetEntryNames().Find(InEntryName)
```

<a id="sym-730873"></a>

## URigVMNativized::GetEntryNames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 144 · function

```
const TArray<FName> & URigVMNativized::GetEntryNames() const
```

Границы Ctags · строки 144–144

```
144 Объявляет — static const TArray<FName> EmptyEntries;
144 Возвращает EmptyEntries
```

<a id="sym-730874"></a>

## URigVMNativized::SetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 147 · function

```
bool URigVMNativized::SetInstructionIndex(FRigVMExtendedExecuteContext & Context,FRigVMExecuteContext & PublicData,int32 InInstructionIndex) const
```

AST · строки 147–162

```
149 Если (!Super::SetInstructionIndex(Context, PublicData, InInstructionIndex))
151   Возвращает false
153 Ветка препроцессора — #if WITH_EDITOR
155   Если (FRigVMInstructionVisitInfo* InstructionVisitInfo = Context.GetRigVMInstructionVisitInfo())
157     Вызывает InstructionVisitInfo->SetInstructionVisitedDuringLastRun(InInstructionIndex)
158     Вызывает InstructionVisitInfo->AddInstructionIndexToVisitOrder(InInstructionIndex)
161 Возвращает true
```

<a id="sym-730875"></a>

## URigVMNativized::SetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 164 · function

```
bool URigVMNativized::SetInstructionIndex(FRigVMNativizedContext & Context,int32 InInstructionIndex) const
```

AST · строки 164–178

```
166 Если (!Super::SetInstructionIndex(Context.ExecuteContext, Context.PublicContextBase, InInstructionIndex))
168   Возвращает false
170 Ветка препроцессора — #if WITH_EDITOR
171   Если (FRigVMInstructionVisitInfo* InstructionVisitInfo = Context.ExecuteContext.GetRigVMInstructionVisitInfo())
173     Вызывает InstructionVisitInfo->SetInstructionVisitedDuringLastRun(InInstructionIndex)
174     Вызывает InstructionVisitInfo->AddInstructionIndexToVisitOrder(InInstructionIndex)
177 Возвращает true
```

<a id="sym-730876"></a>

## URigVMNativized::GetSourceVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 180 · prototype

```
UE_API URigVM * URigVMNativized::GetSourceVM() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728008)

<a id="sym-730877"></a>

## URigVMNativized::SetSourceVM

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 182 · prototype

```
UE_API void URigVMNativized::SetSourceVM(URigVM * InSourceVM)
```

[Разбор связанной реализации](symbols-0729.md#sym-728009)

<a id="sym-730878"></a>

## URigVMNativized::SetupNativizedVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 186 · function

```
T * URigVMNativized::SetupNativizedVariables(FRigVMExtendedExecuteContext & Context)
```

AST · строки 186–190

```
188 Записывает в Context.NativizedVMVariables значение MakeShared<T>()
189 Возвращает (T*)Context.NativizedVMVariables.Get()
```

<a id="sym-730879"></a>

## URigVMNativized::GetNativizedVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 192 · function

```
T * URigVMNativized::GetNativizedVariables(FRigVMExtendedExecuteContext & Context)
```

AST · строки 192–196

```
194 Вызывает check(Context.NativizedVMVariables.IsValid())
195 Возвращает (T*)Context.NativizedVMVariables.Get()
```

<a id="sym-730880"></a>

## URigVMNativized::SetExternalVariablesInstanceData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 198 · function

```
void URigVMNativized::SetExternalVariablesInstanceData(FRigVMExtendedExecuteContext & Context,const TArray<FRigVMExternalVariable> & InExternalVariables,bool bAllowNullMemory=false)
```

Границы Ctags · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-730881"></a>

## URigVMNativized::GetPublicContext

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 203 · function

```
ExecuteContextType & URigVMNativized::GetPublicContext(FRigVMExtendedExecuteContext & Context,int32 InNumberInstructions,int32 InNumberCallables,const FName & InEntryName)
```

Границы Ctags · строки 203–212

```
205 Вызывает Context.ResetExecutionState()
206 Вызывает Context.SetVM(this)
207 Вызывает Context.Frame->SliceOffsetsPerInstruction.SetNumZeroed(InNumberInstructions)
208 Вызывает Context.Frame->SliceOffsetsPerCallable.SetNumZeroed(InNumberCallables)
209 Записывает в Context.GetPublicData<ExecuteContextType>().EventName значение InEntryName
210 Вызывает SetupInstructionTracking(Context, InNumberInstructions, InNumberCallables, InEntryName)
211 Возвращает Context.GetPublicData<ExecuteContextType>()
```

<a id="sym-730882"></a>

## URigVMNativized::FindDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 214 · prototype

```
UE_API const FRigVMFunction * URigVMNativized::FindDispatchFunction(const FString & InIdentifier) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728007)

<a id="sym-730883"></a>

## URigVMNativized::FErrorPipe::FErrorPipe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 226 · function

```
URigVMNativized::FErrorPipe::FErrorPipe()
```

AST · строки 226–230

```
227 Инициализирует — : FOutputDevice() , NumErrors(0)
229 Пустое тело функции.
```

<a id="sym-730884"></a>

## URigVMNativized::FErrorPipe::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 232 · function

```
void URigVMNativized::FErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 232–235

```
234 Операция — NumErrors++
```

<a id="sym-730885"></a>

## URigVMNativized::BeginLoopSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 238 · function

```
void URigVMNativized::BeginLoopSlice(FRigVMNativizedContext & Context,int32 InCount,int32 InRelativeIndex=0)
```

Передаёт управление Context.ExecuteContext.BeginLoopSlice с аргументами InCount, InRelativeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Context.ExecuteContext.BeginLoopSlice(InCount, InRelativeIndex)
```

<a id="sym-730886"></a>

## URigVMNativized::EndLoopSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 243 · function

```
void URigVMNativized::EndLoopSlice(FRigVMNativizedContext & Context)
```

Передаёт управление Context.ExecuteContext.EndLoopSlice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Context.ExecuteContext.EndLoopSlice()
```

<a id="sym-730887"></a>

## URigVMNativized::BeginCallableSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 248 · function

```
void URigVMNativized::BeginCallableSlice(FRigVMNativizedContext & Context,int32 InCallableIndex)
```

Передаёт управление Context.ExecuteContext.BeginCallableSlice с аргументами InCallableIndex. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Context.ExecuteContext.BeginCallableSlice(InCallableIndex)
```

<a id="sym-730888"></a>

## URigVMNativized::EndCallableSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 253 · function

```
void URigVMNativized::EndCallableSlice(FRigVMNativizedContext & Context)
```

Передаёт управление Context.ExecuteContext.EndCallableSlice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Context.ExecuteContext.EndCallableSlice()
```

<a id="sym-730889"></a>

## URigVMNativized::IsValidArraySize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 258 · function

```
bool URigVMNativized::IsValidArraySize(const FRigVMNativizedContext & Context,int32 InArraySize) const
```

Возвращает результат Context.ExecuteContext.IsValidArraySize с аргументами InArraySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает Context.ExecuteContext.IsValidArraySize(InArraySize)
```

<a id="sym-730890"></a>

## URigVMNativized::IsValidArrayIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 264 · function

```
bool URigVMNativized::IsValidArrayIndex(const FRigVMNativizedContext & Context,int32 & InOutIndex,const TArray<T> & InArray) const
```

AST · строки 264–267

```
266 Возвращает Context.ExecuteContext.IsValidArrayIndex(InOutIndex, InArray.Num())
```

<a id="sym-730891"></a>

## URigVMNativized::GetArrayElementSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 270 · function

```
const T & URigVMNativized::GetArrayElementSafe(const TArray<T> & InArray,const int32 InIndex)
```

Границы Ctags · строки 270–278

```
272 Если (InArray.IsValidIndex(InIndex))
274   Возвращает InArray[InIndex]
276 Объявляет — static const T EmptyElement;
277 Возвращает EmptyElement
```

<a id="sym-730892"></a>

## URigVMNativized::GetArrayElementSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 281 · function

```
T & URigVMNativized::GetArrayElementSafe(TArray<T> & InArray,const int32 InIndex)
```

Границы Ctags · строки 281–289

```
283 Если (InArray.IsValidIndex(InIndex))
285   Возвращает InArray[InIndex]
287 Объявляет — static T EmptyElement;
288 Возвращает EmptyElement
```

<a id="sym-730893"></a>

## URigVMNativized::CopyUnrelatedArrays

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 292 · function

```
void URigVMNativized::CopyUnrelatedArrays(TArray<A> & Target,const TArray<B> & Source)
```

AST · строки 292–300

```
294 Объявляет — const int32 Num = Source.Num();
295 Вызывает Target.SetNum(Num)
296 Цикл — for(int32 Index = 0; Index < Num; Index++)
298   Записывает в Target[Index] значение (A)Source[Index]
```

<a id="sym-730894"></a>

## URigVMNativized::BroadcastExecutionReachedExit

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 302 · function

```
void URigVMNativized::BroadcastExecutionReachedExit(FRigVMExtendedExecuteContext & Context)
```

AST · строки 302–312

```
304 Если (Context.EntriesBeingExecuted.Num() == 1)
306   Если (Context.OnExecutionReachedExitCallback)
308     Вызывает Context.OnExecutionReachedExitCallback(Context.GetPublicData<>().GetEventName())
311 Операция — Context.GetPublicDataSafe<>().NumExecutions++
```

<a id="sym-730895"></a>

## URigVMNativized::GetExternalVariableRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 315 · function

```
T & URigVMNativized::GetExternalVariableRef(const FName & InExternalVariableName,const FName & InExpectedType,const TArray<FRigVMExternalVariable> & InExternalVariables,TMap<FName,int32> & InLookup) const
```

Границы Ctags · строки 315–339

```
317 Если (InLookup.IsEmpty())
319   Цикл — for(int32 Index = 0; Index < InExternalVariables.Num(); Index++)
321     Вызывает InLookup.Add(InExternalVariables[Index].GetName(), Index)
325 Объявляет — const int32* Index = InLookup.Find(InExternalVariableName);
326 Если (InExternalVariables.IsValidIndex(*Index))
328   Объявляет — const FRigVMExternalVariable& ExternalVariable = InExternalVariables[*Index];
329   Если (ExternalVariable.GetExtendedCPPType() == InExpectedType)
331     Если (ExternalVariable.IsValid(false))
333       Возвращает *(T*)ExternalVariable.GetMemory()
337 Объявляет — static T EmptyValue;
338 Возвращает EmptyValue
```

<a id="sym-730896"></a>

## URigVMNativized::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 344 · function

```
void URigVMNativized::Copy(const SourceT & InSource,TargetT & InTarget)
```

Выполняет присваивание InTarget из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в InTarget значение InSource
```

<a id="sym-730897"></a>

## URigVMNativized::GetOperandSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 350 · function

```
ArrayType::ElementType & URigVMNativized::GetOperandSlice(FRigVMNativizedContext & Context,ArrayType & InOutArray,const typename ArrayType::ElementType * InDefaultValue=nullptr)
```

Возвращает результат GetOperandSlice с аргументами Context.ExecuteContext, InOutArray, InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–353

```
352 Возвращает GetOperandSlice(Context.ExecuteContext, InOutArray, InDefaultValue)
```

<a id="sym-730898"></a>

## URigVMNativized::GetOperandSlice

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 356 · function

```
ArrayType::ElementType & URigVMNativized::GetOperandSlice(FRigVMExtendedExecuteContext & Context,ArrayType & InOutArray,const typename ArrayType::ElementType * InDefaultValue=nullptr)
```

Границы Ctags · строки 356–371

```
358 Объявляет — const int32 SliceIndex = Context.GetSlice().GetIndex();
359 Если (InOutArray.Num() <= SliceIndex)
361   Объявляет — const int32 FirstInsertedItem = InOutArray.AddDefaulted(1 + SliceIndex - InOutArray.Num());
362   Если (InDefaultValue)
364     Цикл — for (int32 i=FirstInsertedItem; i<InOutArray.Num();++i)
366       Записывает в InOutArray[i] значение *InDefaultValue
370 Возвращает InOutArray[SliceIndex]
```

<a id="sym-730899"></a>

## URigVMNativized::GetStructConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 377 · function

```
T URigVMNativized::GetStructConstant(const FString & InDefaultValue)
```

AST · строки 377–386

```
379 Объявляет — T Value;
380 Если (!InDefaultValue.IsEmpty())
382   Объявляет — FErrorPipe ErrorPipe;
383   Вызывает TBaseStructure<T>::Get()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
385 Возвращает Value
```

<a id="sym-730900"></a>

## URigVMNativized::GetStructConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 392 · function

```
T URigVMNativized::GetStructConstant(const FString & InDefaultValue)
```

AST · строки 392–401

```
394 Объявляет — T Value;
395 Если (!InDefaultValue.IsEmpty())
397   Объявляет — FErrorPipe ErrorPipe;
398   Вызывает T::StaticStruct()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
400 Возвращает Value
```

<a id="sym-730901"></a>

## URigVMNativized::GetStructArrayConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 407 · function

```
TArray<T> URigVMNativized::GetStructArrayConstant(const FString & InDefaultValue)
```

AST · строки 407–416

```
409 Объявляет — TArray<T> Value;
410 Если (!InDefaultValue.IsEmpty())
412   Объявляет — FErrorPipe ErrorPipe;
413   Вызывает TBaseStructure<T>::Get()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
415 Возвращает Value
```

<a id="sym-730902"></a>

## URigVMNativized::GetStructArrayConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 422 · function

```
TArray<T> URigVMNativized::GetStructArrayConstant(const FString & InDefaultValue)
```

AST · строки 422–431

```
424 Объявляет — TArray<T> Value;
425 Если (!InDefaultValue.IsEmpty())
427   Объявляет — FErrorPipe ErrorPipe;
428   Вызывает T::StaticStruct()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
430 Возвращает Value
```

<a id="sym-730903"></a>

## URigVMNativized::GetStructArrayArrayConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 437 · function

```
TArray<TArray<T>> URigVMNativized::GetStructArrayArrayConstant(const FString & InDefaultValue)
```

AST · строки 437–446

```
439 Объявляет — TArray<TArray<T>> Value;
440 Если (!InDefaultValue.IsEmpty())
442   Объявляет — FErrorPipe ErrorPipe;
443   Вызывает TBaseStructure<T>::Get()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
445 Возвращает Value
```

<a id="sym-730904"></a>

## URigVMNativized::GetStructArrayArrayConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 452 · function

```
TArray<TArray<T>> URigVMNativized::GetStructArrayArrayConstant(const FString & InDefaultValue)
```

AST · строки 452–461

```
454 Объявляет — TArray<TArray<T>> Value;
455 Если (!InDefaultValue.IsEmpty())
457   Объявляет — FErrorPipe ErrorPipe;
458   Вызывает T::StaticStruct()->ImportText(*InDefaultValue, &Value, nullptr, PPF_None, &ErrorPipe, FString())
460 Возвращает Value
```

<a id="sym-730905"></a>

## URigVMNativized::FDefaultValueImportErrorPipe::FDefaultValueImportErrorPipe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 472 · function

```
URigVMNativized::FDefaultValueImportErrorPipe::FDefaultValueImportErrorPipe(const FString & InOwner)
```

AST · строки 472–477

```
473 Инициализирует — : FOutputDevice() , Owner(InOwner) , NumErrors(0)
476 Пустое тело функции.
```

<a id="sym-730906"></a>

## URigVMNativized::FDefaultValueImportErrorPipe::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 479 · prototype

```
UE_API void URigVMNativized::FDefaultValueImportErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0729.md#sym-728010)

<a id="sym-730907"></a>

## URigVMNativized::FRigVMNativizedCallstackGuard::FRigVMNativizedCallstackGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 485 · function

```
URigVMNativized::FRigVMNativizedCallstackGuard::FRigVMNativizedCallstackGuard(FRigVMNativizedContext & InContext,const FRigVMCallableInfo * InCallable=nullptr)
```

AST · строки 485–509

```
486 Инициализирует — : Context(InContext.ExecuteContext) , PublicData(InContext.PublicContextBase) , PreviousInstructionIndex(INDEX_NONE) , PreviousNumSlices(InContext.ExecuteContext.Frame->Slices.Num()) , PreviousCallstackHash(Context.CallstackHash) , bIsCallable(false)
493 Записывает в bIsCallable значение InCallable != nullptr
494 Если (bIsCallable)
496   Записывает в PreviousInstructionIndex значение Context.GetInstructionIndex()
497   Записывает в PublicData.InstructionIndex значение InCallable->FirstInstruction
498   Вызывает Context.Callstack.Push({PreviousInstructionIndex, InCallable})
499   Записывает в Context.CallstackHash значение HashCombine(PreviousInstructionIndex, InCallable->Index, Context.CallstackHash)
500   Вызывает Context.BeginCallableSlice(InCallable->Index)
501   Ветка препроцессора — #if WITH_EDITOR
502     Если (FRigVMInstructionVisitInfo* RigVMInstructionVisitInfo = Context.GetRigVMInstructionVisitInfo())
504       Вызывает RigVMInstructionVisitInfo->SetCallableVisitedDuringLastRun(InCallable->Index)
505       Вызывает RigVMInstructionVisitInfo->AddCallableIndexToVisitOrder(InCallable->Index)
```

<a id="sym-730908"></a>

## URigVMNativized::FRigVMNativizedCallstackGuard::~FRigVMNativizedCallstackGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 511 · function

```
URigVMNativized::FRigVMNativizedCallstackGuard::~FRigVMNativizedCallstackGuard()
```

AST · строки 511–534

```
513 Если (bIsCallable)
515   Вызывает Context.EndCallableSlice()
516   Записывает в Context.CallstackHash значение PreviousCallstackHash
517   Вызывает Context.Callstack.Pop()
518   Записывает в PublicData.InstructionIndex значение PreviousInstructionIndex
520 Иначе
522   Цикл с условием — while (Context.Frame->Slices.Num() > PreviousNumSlices)
524     Если (Context.Frame->Slices.Last().IsLoop())
526       Вызывает Context.EndLoopSlice()
528     Иначе
528       Если (Context.Frame->Slices.Last().IsCallable())
530         Вызывает Context.EndCallableSlice()
```

<a id="sym-730909"></a>

## URigVMNativized::ImportDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 547 · function

```
bool URigVMNativized::ImportDefaultValue(T & OutValue,const FProperty * Property,const FString & InBuffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 547–550

```
549 Возвращает false
```

<a id="sym-730910"></a>

## URigVMNativized::ImportDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 554 · function

```
bool URigVMNativized::ImportDefaultValue(T & OutValue,const FProperty * Property,const FString & InBuffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 554–557

```
556 Возвращает false
```

<a id="sym-730911"></a>

## URigVMNativized::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 561 · function

```
void URigVMNativized::Copy(const double & InSource,float & InTarget)
```

AST · строки 561–564

```
563 Записывает в InTarget значение static_cast<float>(InSource)
```

<a id="sym-730912"></a>

## URigVMNativized::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 567 · function

```
void URigVMNativized::Copy(const float & InSource,double & InTarget)
```

AST · строки 567–570

```
569 Записывает в InTarget значение static_cast<double>(InSource)
```

<a id="sym-730913"></a>

## URigVMNativized::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 573 · function

```
void URigVMNativized::Copy(const TArray<double> & InSource,TArray<float> & InTarget)
```

AST · строки 573–581

```
575 Вызывает InTarget.Reset()
576 Вызывает InTarget.Reserve(InSource.Num())
577 Перебор — for (const double& SourceValue : InSource)
579   Вызывает InTarget.Add(static_cast<float>(SourceValue))
```

<a id="sym-730914"></a>

## URigVMNativized::Copy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 584 · function

```
void URigVMNativized::Copy(const TArray<float> & InSource,TArray<double> & InTarget)
```

AST · строки 584–592

```
586 Вызывает InTarget.Reset()
587 Вызывает InTarget.Reserve(InSource.Num())
588 Перебор — for (const float& SourceValue : InSource)
590   Вызывает InTarget.Add(static_cast<double>(SourceValue))
```

<a id="sym-730915"></a>

## FPlaneRef::FPlaneRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNativized.h, строка 597 · function

```
FPlaneRef::FPlaneRef(FMatrix & InMatrix,int32 InColumn)
```

AST · строки 597–605

```
598 Инициализирует — : Matrix(InMatrix) , Column(InColumn) , X(Matrix.M[0][InColumn]) , Y(Matrix.M[1][InColumn]) , Z(Matrix.M[2][InColumn]) , W(Matrix.M[3][InColumn])
604 Пустое тело функции.
```

<a id="sym-730916"></a>

## FRigVMPinCategory::FRigVMPinCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 15 · function

```
FRigVMPinCategory::FRigVMPinCategory()
```

AST · строки 15–19

```
16 Инициализирует — : Path() , Elements() , bExpandedByDefault(true)
19 Пустое тело функции.
```

<a id="sym-730917"></a>

## FRigVMPinCategory::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 30 · prototype

```
UE_API FString FRigVMPinCategory::GetName() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728011)

<a id="sym-730918"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 32 · function

```
uint32 GetTypeHash(const FRigVMPinCategory & Category)
```

AST · строки 32–41

```
34 Объявляет — uint32 Hash = GetTypeHash(Category.Path);
35 Перебор — for (const FString& Element : Category.Elements)
37   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Element))
39 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Category.bExpandedByDefault))
40 Возвращает Hash
```

<a id="sym-730919"></a>

## FRigVMPinCategory::operator <

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 43 · function

```
bool FRigVMPinCategory::operator <(const FRigVMPinCategory & Other) const
```

AST · строки 43–46

```
45 Возвращает FCString::Strcmp(*Path, *Other.Path) < 0
```

<a id="sym-730920"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMPinCategory & Category)
```

Границы Ctags · строки 48–68

```
50 Операция — Ar << Category.Path
51 Операция — Ar << Category.Elements
52 Если (Ar.IsLoading())
54   Если (Ar.CustomVer(FRigVMObjectVersion::GUID) < FRigVMObjectVersion::FunctionHeaderLayoutStoresCategoryExpansion)
56     Записывает в Category.bExpandedByDefault значение true
58   Иначе
60     Операция — Ar << Category.bExpandedByDefault
63 Иначе
65   Операция — Ar << Category.bExpandedByDefault
67 Возвращает Ar
```

<a id="sym-730921"></a>

## FRigVMPinCategory::IsDefaultCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 70 · prototype

```
UE_API bool FRigVMPinCategory::IsDefaultCategory() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728012)

<a id="sym-730922"></a>

## FRigVMPinCategory::GetDefaultCategoryName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 72 · prototype

```
UE_API const FString & FRigVMPinCategory::GetDefaultCategoryName()
```

[Разбор связанной реализации](symbols-0729.md#sym-728013)

<a id="sym-730923"></a>

## FRigVMNodeLayout::FRigVMNodeLayout

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 80 · function

```
FRigVMNodeLayout::FRigVMNodeLayout()
```

AST · строки 80–83

```
81 Инициализирует — : Categories() , DisplayNames()
83 Пустое тело функции.
```

<a id="sym-730924"></a>

## FRigVMNodeLayout::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 94 · function

```
void FRigVMNodeLayout::Reset()
```

AST · строки 94–99

```
96 Вызывает Categories.Reset()
97 Вызывает PinIndexInCategory.Reset()
98 Вызывает DisplayNames.Reset()
```

<a id="sym-730925"></a>

## FRigVMNodeLayout::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 101 · prototype

```
UE_API bool FRigVMNodeLayout::IsValid() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728014)

<a id="sym-730926"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 103 · function

```
uint32 GetTypeHash(const FRigVMNodeLayout & Layout)
```

AST · строки 103–119

```
105 Объявляет — uint32 Hash = 0;
105 Операция — ;
106 Перебор — for (const FRigVMPinCategory& Category : Layout.Categories)
108   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Category))
110 Перебор — for(const TPair<FString, int32>& Pair : Layout.PinIndexInCategory)
112   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Pair))
114 Перебор — for(const TPair<FString, FString>& Pair : Layout.DisplayNames)
116   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Pair))
118 Возвращает Hash
```

<a id="sym-730927"></a>

## FRigVMNodeLayout::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 121 · function

```
bool FRigVMNodeLayout::operator ==(const FRigVMNodeLayout & OtherLayout) const
```

AST · строки 121–124

```
123 Возвращает GetTypeHash(*this) == GetTypeHash(OtherLayout)
```

<a id="sym-730928"></a>

## FRigVMNodeLayout::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 126 · function

```
bool FRigVMNodeLayout::operator !=(const FRigVMNodeLayout & OtherLayout) const
```

AST · строки 126–129

```
128 Возвращает !(*this == OtherLayout)
```

<a id="sym-730929"></a>

## FRigVMNodeLayout::FindCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 133 · prototype

```
UE_API const FString * FRigVMNodeLayout::FindCategory(const FString & InElement) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728015)

<a id="sym-730930"></a>

## FRigVMNodeLayout::FindDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMNodeLayout.h, строка 134 · prototype

```
UE_API const FString * FRigVMNodeLayout::FindDisplayName(const FString & InElement) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728016)

<a id="sym-730931"></a>

## FRigVMObjectArchive::FRigVMObjectArchive

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 16 · function

```
FRigVMObjectArchive::FRigVMObjectArchive()
```

AST · строки 16–21

```
17 Инициализирует — : UncompressedSize(INDEX_NONE) , CompressedSize(INDEX_NONE) , bIsCompressed(false)
20 Пустое тело функции.
```

<a id="sym-730932"></a>

## FRigVMObjectArchive::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 23 · prototype

```
UE_API void FRigVMObjectArchive::Reset()
```

[Разбор связанной реализации](symbols-0729.md#sym-728017)

<a id="sym-730933"></a>

## FRigVMObjectArchive::Empty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 24 · prototype

```
UE_API void FRigVMObjectArchive::Empty()
```

[Разбор связанной реализации](symbols-0729.md#sym-728018)

<a id="sym-730934"></a>

## FRigVMObjectArchive::IsEmpty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 25 · prototype

```
UE_API bool FRigVMObjectArchive::IsEmpty() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728019)

<a id="sym-730935"></a>

## FRigVMObjectArchive::Compress

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 26 · prototype

```
UE_API void FRigVMObjectArchive::Compress()
```

[Разбор связанной реализации](symbols-0729.md#sym-728020)

<a id="sym-730936"></a>

## FRigVMObjectArchive::Decompress

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 27 · prototype

```
UE_API bool FRigVMObjectArchive::Decompress()
```

[Разбор связанной реализации](symbols-0729.md#sym-728021)

<a id="sym-730937"></a>

## FRigVMObjectArchive::IsCompressed

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 28 · function

```
bool FRigVMObjectArchive::IsCompressed() const
```

AST · строки 28–31

```
30 Возвращает bIsCompressed
```

<a id="sym-730938"></a>

## FRigVMObjectArchive::ToString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 33 · prototype

```
UE_API FString FRigVMObjectArchive::ToString()
```

[Разбор связанной реализации](symbols-0729.md#sym-728022)

<a id="sym-730939"></a>

## FRigVMObjectArchive::SetFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 34 · prototype

```
UE_API bool FRigVMObjectArchive::SetFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0729.md#sym-728023)

<a id="sym-730940"></a>

## FRigVMObjectArchive::SetVersionsFromArchive

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 38 · prototype

```
void FRigVMObjectArchive::SetVersionsFromArchive(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0729.md#sym-728024)

<a id="sym-730941"></a>

## FRigVMObjectArchiveWriter::FRigVMObjectArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 64 · prototype

```
UE_API FRigVMObjectArchiveWriter::FRigVMObjectArchiveWriter(FRigVMObjectArchive & InOutArchive,const UObject * InRoot)
```

[Разбор связанной реализации](symbols-0729.md#sym-728025)

<a id="sym-730942"></a>

## FRigVMObjectArchiveWriter::~FRigVMObjectArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 65 · prototype

```
UE_API FRigVMObjectArchiveWriter::~FRigVMObjectArchiveWriter()
```

[Разбор связанной реализации](symbols-0729.md#sym-728026)

<a id="sym-730943"></a>

## FRigVMObjectArchiveWriter::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 66 · prototype

```
UE_API void FRigVMObjectArchiveWriter::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-0729.md#sym-728027)

<a id="sym-730944"></a>

## FRigVMObjectArchiveWriter::Tell

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 67 · prototype

```
UE_API int64 FRigVMObjectArchiveWriter::Tell()
```

[Разбор связанной реализации](symbols-0729.md#sym-728028)

<a id="sym-730945"></a>

## FRigVMObjectArchiveWriter::TotalSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 68 · prototype

```
UE_API int64 FRigVMObjectArchiveWriter::TotalSize()
```

[Разбор связанной реализации](symbols-0729.md#sym-728029)

<a id="sym-730946"></a>

## FRigVMObjectArchiveWriter::Seek

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 69 · prototype

```
UE_API void FRigVMObjectArchiveWriter::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-0729.md#sym-728030)

<a id="sym-730947"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 71 · prototype

```
UE_API FArchive & FRigVMObjectArchiveWriter::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0729.md#sym-728031)

<a id="sym-730948"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 72 · prototype

```
UE_API FArchive & FRigVMObjectArchiveWriter::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0729.md#sym-728032)

<a id="sym-730949"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 73 · prototype

```
UE_API FArchive & FRigVMObjectArchiveWriter::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0729.md#sym-728033)

<a id="sym-730950"></a>

## FRigVMObjectArchiveReader::FRigVMObjectArchiveReader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 95 · prototype

```
UE_API FRigVMObjectArchiveReader::FRigVMObjectArchiveReader(FRigVMObjectArchive & InOutArchive,const UObject * InRoot)
```

[Разбор связанной реализации](symbols-0729.md#sym-728034)

<a id="sym-730951"></a>

## FRigVMObjectArchiveReader::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 96 · prototype

```
UE_API void FRigVMObjectArchiveReader::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-0729.md#sym-728035)

<a id="sym-730952"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 98 · prototype

```
UE_API FArchive & FRigVMObjectArchiveReader::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0729.md#sym-728036)

<a id="sym-730953"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 99 · prototype

```
UE_API FArchive & FRigVMObjectArchiveReader::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0729.md#sym-728037)

<a id="sym-730954"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 100 · prototype

```
UE_API FArchive & FRigVMObjectArchiveReader::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0729.md#sym-728039)

<a id="sym-730955"></a>

## FRigVMObjectArchiveReader::FObjectHeader::FObjectHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 104 · function

```
FRigVMObjectArchiveReader::FObjectHeader::FObjectHeader()
```

AST · строки 104–109

```
106 Записывает в Class значение nullptr
107 Записывает в Name значение OuterPathName = NAME_None
108 Записывает в Flags значение RF_NoFlags
```

<a id="sym-730956"></a>

## FRigVMObjectArchiveReader::FObjectHeader::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 111 · function

```
bool FRigVMObjectArchiveReader::FObjectHeader::IsValid() const
```

AST · строки 111–114

```
113 Возвращает Class != nullptr && !Name.IsNone()
```

<a id="sym-730957"></a>

## FRigVMObjectArchiveReader::ReadObjectHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 122 · prototype

```
UE_API FObjectHeader FRigVMObjectArchiveReader::ReadObjectHeader(int64 InPosition=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0729.md#sym-728040)

<a id="sym-730958"></a>

## FRigVMObjectArchiveReader::GetRootObjectHeader

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 123 · prototype

```
UE_API FObjectHeader FRigVMObjectArchiveReader::GetRootObjectHeader()
```

[Разбор связанной реализации](symbols-0729.md#sym-728041)

<a id="sym-730959"></a>

## FRigVMObjectArchiveReader::ReadVersions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMObjectArchive.h, строка 127 · prototype

```
void FRigVMObjectArchiveReader::ReadVersions()
```

[Разбор связанной реализации](symbols-0729.md#sym-728042)

<a id="sym-730960"></a>

## FRigVMInstructionVisitInfo::FRigVMInstructionVisitInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 19 · function

```
FRigVMInstructionVisitInfo::FRigVMInstructionVisitInfo()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-730961"></a>

## FRigVMInstructionVisitInfo::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 23 · function

```
void FRigVMInstructionVisitInfo::Reset()
```

AST · строки 23–30

```
25 Вызывает InstructionVisitedDuringLastRun.Reset()
26 Вызывает InstructionVisitOrder.Reset()
27 Вызывает CallableVisitedDuringLastRun.Reset()
28 Вызывает CallableVisitOrder.Reset()
29 Записывает в FirstEntryEventInQueue значение NAME_None
```

<a id="sym-730962"></a>

## FRigVMInstructionVisitInfo::ResetInstructionVisitedDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 32 · function

```
void FRigVMInstructionVisitInfo::ResetInstructionVisitedDuringLastRun(int32 NewSize=0)
```

Передаёт управление InstructionVisitedDuringLastRun.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает InstructionVisitedDuringLastRun.Reset(NewSize)
```

<a id="sym-730963"></a>

## FRigVMInstructionVisitInfo::SetNumInstructionVisitedDuringLastRunZeroed

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 33 · function

```
void FRigVMInstructionVisitInfo::SetNumInstructionVisitedDuringLastRunZeroed(int32 Num)
```

Передаёт управление InstructionVisitedDuringLastRun.SetNumZeroed с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает InstructionVisitedDuringLastRun.SetNumZeroed(Num)
```

<a id="sym-730964"></a>

## FRigVMInstructionVisitInfo::SetInstructionVisitedDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 34 · function

```
void FRigVMInstructionVisitInfo::SetInstructionVisitedDuringLastRun(int32 InstructionIndex)
```

AST · строки 34–40

```
36 Если (InstructionVisitedDuringLastRun.IsValidIndex(InstructionIndex))
38   Операция — InstructionVisitedDuringLastRun[InstructionIndex]++
```

<a id="sym-730965"></a>

## FRigVMInstructionVisitInfo::GetInstructionVisitedCountDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 41 · function

```
int32 FRigVMInstructionVisitInfo::GetInstructionVisitedCountDuringLastRun(int32 InstructionIndex) const
```

AST · строки 41–41

```
41 Возвращает InstructionVisitedDuringLastRun.IsValidIndex(InstructionIndex) ? InstructionVisitedDuringLastRun[InstructionIndex] : 0
```

<a id="sym-730966"></a>

## FRigVMInstructionVisitInfo::GetInstructionVisitedCountDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 42 · function

```
const TArray<int32> & FRigVMInstructionVisitInfo::GetInstructionVisitedCountDuringLastRun() const
```

Границы Ctags · строки 42–42

```
42 Возвращает InstructionVisitedDuringLastRun
```

<a id="sym-730967"></a>

## FRigVMInstructionVisitInfo::ResetInstructionVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 44 · function

```
void FRigVMInstructionVisitInfo::ResetInstructionVisitOrder(int32 NewSize=0)
```

Передаёт управление InstructionVisitOrder.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает InstructionVisitOrder.Reset(NewSize)
```

<a id="sym-730968"></a>

## FRigVMInstructionVisitInfo::AddInstructionIndexToVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 45 · function

```
void FRigVMInstructionVisitInfo::AddInstructionIndexToVisitOrder(int32 InstructionIndex)
```

Передаёт управление InstructionVisitOrder.Add с аргументами InstructionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает InstructionVisitOrder.Add(InstructionIndex)
```

<a id="sym-730969"></a>

## FRigVMInstructionVisitInfo::GetInstructionVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 46 · function

```
const TArray<int32> & FRigVMInstructionVisitInfo::GetInstructionVisitOrder() const
```

Границы Ctags · строки 46–46

```
46 Возвращает InstructionVisitOrder
```

<a id="sym-730970"></a>

## FRigVMInstructionVisitInfo::ResetCallableVisitedDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 48 · function

```
void FRigVMInstructionVisitInfo::ResetCallableVisitedDuringLastRun(int32 NewSize=0)
```

Передаёт управление CallableVisitedDuringLastRun.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает CallableVisitedDuringLastRun.Reset(NewSize)
```

<a id="sym-730971"></a>

## FRigVMInstructionVisitInfo::SetNumCallableVisitedDuringLastRunZeroed

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 49 · function

```
void FRigVMInstructionVisitInfo::SetNumCallableVisitedDuringLastRunZeroed(int32 Num)
```

Передаёт управление CallableVisitedDuringLastRun.SetNumZeroed с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает CallableVisitedDuringLastRun.SetNumZeroed(Num)
```

<a id="sym-730972"></a>

## FRigVMInstructionVisitInfo::SetCallableVisitedDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 50 · function

```
void FRigVMInstructionVisitInfo::SetCallableVisitedDuringLastRun(int32 CallableIndex)
```

AST · строки 50–56

```
52 Если (CallableVisitedDuringLastRun.IsValidIndex(CallableIndex))
54   Операция — CallableVisitedDuringLastRun[CallableIndex]++
```

<a id="sym-730973"></a>

## FRigVMInstructionVisitInfo::GetCallableVisitedCountDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 57 · function

```
int32 FRigVMInstructionVisitInfo::GetCallableVisitedCountDuringLastRun(int32 CallableIndex) const
```

AST · строки 57–57

```
57 Возвращает CallableVisitedDuringLastRun.IsValidIndex(CallableIndex) ? CallableVisitedDuringLastRun[CallableIndex] : 0
```

<a id="sym-730974"></a>

## FRigVMInstructionVisitInfo::GetCallableVisitedCountDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 58 · function

```
const TArray<int32> & FRigVMInstructionVisitInfo::GetCallableVisitedCountDuringLastRun() const
```

Границы Ctags · строки 58–58

```
58 Возвращает CallableVisitedDuringLastRun
```

<a id="sym-730975"></a>

## FRigVMInstructionVisitInfo::ResetCallableVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 60 · function

```
void FRigVMInstructionVisitInfo::ResetCallableVisitOrder(int32 NewSize=0)
```

Передаёт управление CallableVisitOrder.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает CallableVisitOrder.Reset(NewSize)
```

<a id="sym-730976"></a>

## FRigVMInstructionVisitInfo::AddCallableIndexToVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 61 · function

```
void FRigVMInstructionVisitInfo::AddCallableIndexToVisitOrder(int32 CallableIndex)
```

Передаёт управление CallableVisitOrder.Add с аргументами CallableIndex. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает CallableVisitOrder.Add(CallableIndex)
```

<a id="sym-730977"></a>

## FRigVMInstructionVisitInfo::GetCallableVisitOrder

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 62 · function

```
const TArray<int32> & FRigVMInstructionVisitInfo::GetCallableVisitOrder() const
```

Границы Ctags · строки 62–62

```
62 Возвращает CallableVisitOrder
```

<a id="sym-730978"></a>

## FRigVMInstructionVisitInfo::SetFirstEntryEventInEventQueue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 64 · function

```
const void FRigVMInstructionVisitInfo::SetFirstEntryEventInEventQueue(const FName & InFirstEventName)
```

Выполняет присваивание FirstEntryEventInQueue из InFirstEventName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в FirstEntryEventInQueue значение InFirstEventName
```

<a id="sym-730979"></a>

## FRigVMInstructionVisitInfo::GetFirstEntryEventInEventQueue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 65 · function

```
const FName & FRigVMInstructionVisitInfo::GetFirstEntryEventInEventQueue() const
```

Границы Ctags · строки 65–65

```
65 Возвращает FirstEntryEventInQueue
```

<a id="sym-730980"></a>

## FRigVMInstructionVisitInfo::SetupInstructionTracking

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 67 · prototype

```
UE_API void FRigVMInstructionVisitInfo::SetupInstructionTracking(int32 InInstructionCount,int32 InCallableCount)
```

[Разбор связанной реализации](symbols-0729.md#sym-728044)

<a id="sym-730981"></a>

## FFirstEntryEventGuard::FFirstEntryEventGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 91 · function

```
FFirstEntryEventGuard::FFirstEntryEventGuard(FRigVMInstructionVisitInfo * InVisitInfo,const FName & InFirstEvent)
```

AST · строки 91–96

```
92 Инициализирует — : VisitInfo(InVisitInfo)
94 Записывает в OldEntry значение VisitInfo->FirstEntryEventInQueue
95 Записывает в VisitInfo->FirstEntryEventInQueue значение InFirstEvent
```

<a id="sym-730982"></a>

## FFirstEntryEventGuard::~FFirstEntryEventGuard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 98 · function

```
FFirstEntryEventGuard::~FFirstEntryEventGuard()
```

Выполняет присваивание VisitInfo->FirstEntryEventInQueue из OldEntry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в VisitInfo->FirstEntryEventInQueue значение OldEntry
```

<a id="sym-730983"></a>

## FRigVMProfilingInfo::FRigVMProfilingInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 112 · function

```
FRigVMProfilingInfo::FRigVMProfilingInfo()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-730984"></a>

## FRigVMProfilingInfo::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 116 · function

```
void FRigVMProfilingInfo::Reset()
```

AST · строки 116–121

```
118 Вызывает InstructionCyclesDuringLastRun.Reset()
119 Записывает в StartCycles значение 0
120 Записывает в OverallCycles значение 0
```

<a id="sym-730985"></a>

## FRigVMProfilingInfo::GetStartCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 123 · function

```
uint64 FRigVMProfilingInfo::GetStartCycles() const
```

AST · строки 123–123

```
123 Возвращает StartCycles
```

<a id="sym-730986"></a>

## FRigVMProfilingInfo::SetStartCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 124 · function

```
void FRigVMProfilingInfo::SetStartCycles(uint64 InStartCycles)
```

Выполняет присваивание StartCycles из InStartCycles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в StartCycles значение InStartCycles
```

<a id="sym-730987"></a>

## FRigVMProfilingInfo::GetOverallCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 126 · function

```
uint64 FRigVMProfilingInfo::GetOverallCycles() const
```

AST · строки 126–126

```
126 Возвращает OverallCycles
```

<a id="sym-730988"></a>

## FRigVMProfilingInfo::SetOverallCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 127 · function

```
void FRigVMProfilingInfo::SetOverallCycles(uint64 Cycles)
```

Выполняет присваивание OverallCycles из Cycles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в OverallCycles значение Cycles
```

<a id="sym-730989"></a>

## FRigVMProfilingInfo::AddOverallCycles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 128 · function

```
void FRigVMProfilingInfo::AddOverallCycles(uint64 Cycles)
```

AST · строки 128–128

```
128 Обновляет OverallCycles операцией += с Cycles
```

<a id="sym-730990"></a>

## FRigVMProfilingInfo::ResetInstructionCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 130 · function

```
void FRigVMProfilingInfo::ResetInstructionCyclesDuringLastRun(int32 NewSize=0)
```

Передаёт управление InstructionCyclesDuringLastRun.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает InstructionCyclesDuringLastRun.Reset(NewSize)
```

<a id="sym-730991"></a>

## FRigVMProfilingInfo::GetInstructionCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 131 · function

```
uint64 FRigVMProfilingInfo::GetInstructionCyclesDuringLastRun(int32 InstructionIndex) const
```

AST · строки 131–134

```
133 Возвращает InstructionCyclesDuringLastRun.IsValidIndex(InstructionIndex) ? InstructionCyclesDuringLastRun[InstructionIndex] : UINT64_MAX
```

<a id="sym-730992"></a>

## FRigVMProfilingInfo::SetInstructionCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 135 · function

```
void FRigVMProfilingInfo::SetInstructionCyclesDuringLastRun(int32 InstructionIndex,uint64 CyclesDuringLastRun)
```

AST · строки 135–141

```
137 Если (InstructionCyclesDuringLastRun.IsValidIndex(InstructionIndex))
139   Записывает в InstructionCyclesDuringLastRun[InstructionIndex] значение CyclesDuringLastRun
```

<a id="sym-730993"></a>

## FRigVMProfilingInfo::AddInstructionCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 142 · function

```
void FRigVMProfilingInfo::AddInstructionCyclesDuringLastRun(int32 InstructionIndex,uint64 CyclesDuringLastRun)
```

AST · строки 142–148

```
144 Если (InstructionCyclesDuringLastRun.IsValidIndex(InstructionIndex))
146   Обновляет InstructionCyclesDuringLastRun[InstructionIndex] операцией += с CyclesDuringLastRun
```

<a id="sym-730994"></a>

## FRigVMProfilingInfo::InitInstructionCyclesDuringLastRunValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 149 · function

```
void FRigVMProfilingInfo::InitInstructionCyclesDuringLastRunValues(int32 NewSize,uint64 DefaultValue)
```

AST · строки 149–156

```
151 Вызывает InstructionCyclesDuringLastRun.SetNumUninitialized(NewSize)
152 Перебор — for (uint64& Value : InstructionCyclesDuringLastRun)
154   Записывает в Value значение DefaultValue
```

<a id="sym-730995"></a>

## FRigVMProfilingInfo::ResetCallableCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 158 · function

```
void FRigVMProfilingInfo::ResetCallableCyclesDuringLastRun(int32 NewSize=0)
```

Передаёт управление CallableCyclesDuringLastRun.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает CallableCyclesDuringLastRun.Reset(NewSize)
```

<a id="sym-730996"></a>

## FRigVMProfilingInfo::GetCallableCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 159 · function

```
uint64 FRigVMProfilingInfo::GetCallableCyclesDuringLastRun(int32 CallableIndex) const
```

AST · строки 159–162

```
161 Возвращает CallableCyclesDuringLastRun.IsValidIndex(CallableIndex) ? CallableCyclesDuringLastRun[CallableIndex] : UINT64_MAX
```

<a id="sym-730997"></a>

## FRigVMProfilingInfo::SetCallableCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 163 · function

```
void FRigVMProfilingInfo::SetCallableCyclesDuringLastRun(int32 CallableIndex,uint64 CyclesDuringLastRun)
```

AST · строки 163–169

```
165 Если (CallableCyclesDuringLastRun.IsValidIndex(CallableIndex))
167   Записывает в CallableCyclesDuringLastRun[CallableIndex] значение CyclesDuringLastRun
```

<a id="sym-730998"></a>

## FRigVMProfilingInfo::AddCallableCyclesDuringLastRun

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 170 · function

```
void FRigVMProfilingInfo::AddCallableCyclesDuringLastRun(int32 CallableIndex,uint64 CyclesDuringLastRun)
```

AST · строки 170–176

```
172 Если (CallableCyclesDuringLastRun.IsValidIndex(CallableIndex))
174   Обновляет CallableCyclesDuringLastRun[CallableIndex] операцией += с CyclesDuringLastRun
```

<a id="sym-730999"></a>

## FRigVMProfilingInfo::InitCallableCyclesDuringLastRunValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 177 · function

```
void FRigVMProfilingInfo::InitCallableCyclesDuringLastRunValues(int32 NewSize,uint64 DefaultValue)
```

AST · строки 177–184

```
179 Вызывает CallableCyclesDuringLastRun.SetNumUninitialized(NewSize)
180 Перебор — for (uint64& Value : CallableCyclesDuringLastRun)
182   Записывает в Value значение DefaultValue
```

<a id="sym-731000"></a>

## FRigVMProfilingInfo::SetupInstructionTracking

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 186 · prototype

```
UE_API void FRigVMProfilingInfo::SetupInstructionTracking(int32 InInstructionCount,int32 InCallableCount,bool bEnableProfiling)
```

[Разбор связанной реализации](symbols-0729.md#sym-728045)

