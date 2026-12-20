# Записи 1009001–1010000

[По модулям](README.md) · [Предыдущий том](symbols-1009.md) · [Следующий том](symbols-1011.md)

<a id="sym-1009001"></a>

## UK2Node_SpawnActorFromClass::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 44 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012185)

<a id="sym-1009002"></a>

## UK2Node_SpawnActorFromClass::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 48 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012186)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1009003"></a>

## UK2Node_SpawnActorFromClass::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 49 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::PostLoad()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012187)

<a id="sym-1009004"></a>

## UK2Node_SpawnActorFromClass::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 53 · function

```
bool UK2Node_SpawnActorFromClass::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1009005"></a>

## UK2Node_SpawnActorFromClass::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 54 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012174)

<a id="sym-1009006"></a>

## UK2Node_SpawnActorFromClass::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 55 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012189)

<a id="sym-1009007"></a>

## UK2Node_SpawnActorFromClass::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 56 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_SpawnActorFromClass::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012190)

<a id="sym-1009008"></a>

## UK2Node_SpawnActorFromClass::GetClassPinBaseClass

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 60 · prototype

```
UE_API UClass * UK2Node_SpawnActorFromClass::GetClassPinBaseClass() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012169)

Комментарий исходника

```
~ Begin UK2Node_ConstructObjectFromClass Interface
```

<a id="sym-1009009"></a>

## UK2Node_SpawnActorFromClass::IsSpawnVarPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 61 · prototype

```
UE_API bool UK2Node_SpawnActorFromClass::IsSpawnVarPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012175)

<a id="sym-1009010"></a>

## UK2Node_SpawnActorFromClass::FixupScaleMethodPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 66 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::FixupScaleMethodPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012188)

<a id="sym-1009011"></a>

## UK2Node_SpawnActorFromClass::GetSpawnTransformPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 69 · prototype

```
UE_API UEdGraphPin * UK2Node_SpawnActorFromClass::GetSpawnTransformPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012178)

Комментарий исходника

```
Get the spawn transform input pin
```

<a id="sym-1009012"></a>

## UK2Node_SpawnActorFromClass::GetCollisionHandlingOverridePin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 71 · prototype

```
UE_API UEdGraphPin * UK2Node_SpawnActorFromClass::GetCollisionHandlingOverridePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012179)

Комментарий исходника

```
Get the collision handling method input pin
```

<a id="sym-1009013"></a>

## UK2Node_SpawnActorFromClass::GetScaleMethodPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 73 · prototype

```
UE_API UEdGraphPin * UK2Node_SpawnActorFromClass::GetScaleMethodPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012180)

Комментарий исходника

```
Get the collision handling method input pin
```

<a id="sym-1009014"></a>

## UK2Node_SpawnActorFromClass::TryGetScaleMethodPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 74 · prototype

```
UE_API UEdGraphPin * UK2Node_SpawnActorFromClass::TryGetScaleMethodPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012181)

<a id="sym-1009015"></a>

## UK2Node_SpawnActorFromClass::GetOwnerPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 76 · prototype

```
UE_API UEdGraphPin * UK2Node_SpawnActorFromClass::GetOwnerPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012182)

Комментарий исходника

```
Get the actor owner pin
```

<a id="sym-1009016"></a>

## UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 78 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012171)

<a id="sym-1009017"></a>

## UK2Node_StructMemberGet::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 33 · prototype

```
void UK2Node_StructMemberGet::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012194)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009018"></a>

## UK2Node_StructMemberGet::PreEditChange

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 34 · prototype

```
void UK2Node_StructMemberGet::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012193)

<a id="sym-1009019"></a>

## UK2Node_StructMemberGet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 38 · prototype

```
void UK2Node_StructMemberGet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012195)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009020"></a>

## UK2Node_StructMemberGet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 39 · prototype

```
FText UK2Node_StructMemberGet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012199)

<a id="sym-1009021"></a>

## UK2Node_StructMemberGet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 40 · prototype

```
FText UK2Node_StructMemberGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012200)

<a id="sym-1009022"></a>

## UK2Node_StructMemberGet::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 44 · function

```
bool UK2Node_StructMemberGet::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1009023"></a>

## UK2Node_StructMemberGet::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 45 · function

```
bool UK2Node_StructMemberGet::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1009024"></a>

## UK2Node_StructMemberGet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 46 · prototype

```
class:FNodeHandlingFunctor * UK2Node_StructMemberGet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012201)

<a id="sym-1009025"></a>

## UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberGet.h, строка 50 · prototype

```
void UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet(FName MemberName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012196)

Комментарий исходника

```
AllocateDefaultPins with just one member set
```

<a id="sym-1009026"></a>

## UK2Node_StructMemberSet::PreEditChange

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 35 · prototype

```
void UK2Node_StructMemberSet::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012203)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009027"></a>

## UK2Node_StructMemberSet::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 36 · prototype

```
void UK2Node_StructMemberSet::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012204)

<a id="sym-1009028"></a>

## UK2Node_StructMemberSet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 40 · prototype

```
void UK2Node_StructMemberSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012206)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009029"></a>

## UK2Node_StructMemberSet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 41 · prototype

```
FText UK2Node_StructMemberSet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012207)

<a id="sym-1009030"></a>

## UK2Node_StructMemberSet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 42 · prototype

```
FText UK2Node_StructMemberSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012208)

<a id="sym-1009031"></a>

## UK2Node_StructMemberSet::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 46 · function

```
bool UK2Node_StructMemberSet::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1009032"></a>

## UK2Node_StructMemberSet::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 47 · function

```
bool UK2Node_StructMemberSet::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1009033"></a>

## UK2Node_StructMemberSet::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 48 · prototype

```
ERedirectType UK2Node_StructMemberSet::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012209)

<a id="sym-1009034"></a>

## UK2Node_StructMemberSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 49 · prototype

```
class:FNodeHandlingFunctor * UK2Node_StructMemberSet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012210)

<a id="sym-1009035"></a>

## UK2Node_StructMemberSet::AllocateExecPins

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 53 · prototype

```
void UK2Node_StructMemberSet::AllocateExecPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012205)

Комментарий исходника

```
Helper for AllocateDefaultPins
```

<a id="sym-1009036"></a>

## UK2Node_StructMemberSet::GetOverrideConditionForProperty

Source/Editor/BlueprintGraph/Classes/K2Node_StructMemberSet.h, строка 56 · prototype

```
FBoolProperty * UK2Node_StructMemberSet::GetOverrideConditionForProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012211)

Комментарий исходника

```
Returns the override condition that's bound to the given property, if one exists. An override is a edit condition flag that is not exposed as an optional input pin.
```

<a id="sym-1009037"></a>

## UK2Node_StructOperation::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 38 · prototype

```
FString UK2Node_StructOperation::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012222)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009038"></a>

## UK2Node_StructOperation::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 39 · prototype

```
bool UK2Node_StructOperation::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput=nullptr) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012215)

<a id="sym-1009039"></a>

## UK2Node_StructOperation::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 44 · function

```
bool UK2Node_StructOperation::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1009040"></a>

## UK2Node_StructOperation::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 45 · prototype

```
void UK2Node_StructOperation::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012214)

<a id="sym-1009041"></a>

## UK2Node_StructOperation::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 46 · prototype

```
FString UK2Node_StructOperation::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012223)

<a id="sym-1009042"></a>

## UK2Node_StructOperation::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 47 · prototype

```
bool UK2Node_StructOperation::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1009043"></a>

## UK2Node_StructOperation::FStructOperationOptionalPinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 55 · function

```
void UK2Node_StructOperation::FStructOperationOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 55–70

```
57 Записывает в Record.bCanToggleVisibility значение true
58 Записывает в Record.bShowPin значение true
59 Если (TestProperty)
61   Записывает в Record.bShowPin значение !TestProperty->HasMetaData(TEXT("PinHiddenByDefault"))
62   Если (Record.bShowPin)
64     Если (UStruct* OwnerStruct = TestProperty->GetOwnerStruct())
66       Записывает в Record.bShowPin значение !OwnerStruct->HasMetaData(TEXT("HiddenByDefault"))
```

<a id="sym-1009044"></a>

## UK2Node_StructOperation::FStructOperationOptionalPinManager::CustomizePinData

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 72 · prototype

```
void UK2Node_StructOperation::FStructOperationOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012216)

<a id="sym-1009045"></a>

## UK2Node_StructOperation::DoRenamedPinsMatch

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 76 · prototype

```
bool UK2Node_StructOperation::DoRenamedPinsMatch(const UEdGraphPin * NewPin,const UEdGraphPin * OldPin,bool bStructInVariablesOut) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012217)

<a id="sym-1009046"></a>

## UK2Node_StructOperation::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 79 · prototype

```
UK2Node_StructOperation::DECLARE_DELEGATE_RetVal_TwoParams(bool,FMakeStructSpawnerAllowedDelegate,const UScriptStruct *,bool)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMakeStructSpawnerAllowedDelegate,const UScriptStruct *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1009047"></a>

## UK2Node_StructOperation::SetupMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_StructOperation.h, строка 80 · prototype

```
void UK2Node_StructOperation::SetupMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FMakeStructSpawnerAllowedDelegate & AllowedDelegate,EEdGraphPinDirection PinDirectionToPromote) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012218)

<a id="sym-1009048"></a>

## UK2Node_Switch::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 46 · prototype

```
UE_API void UK2Node_Switch::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012229)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009049"></a>

## UK2Node_Switch::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 50 · prototype

```
UE_API void UK2Node_Switch::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012231)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009050"></a>

## UK2Node_Switch::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 51 · prototype

```
UE_API FLinearColor UK2Node_Switch::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012233)

<a id="sym-1009051"></a>

## UK2Node_Switch::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 52 · prototype

```
UE_API FSlateIcon UK2Node_Switch::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012234)

<a id="sym-1009052"></a>

## UK2Node_Switch::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 56 · prototype

```
UE_API ERedirectType UK2Node_Switch::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012232)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1009053"></a>

## UK2Node_Switch::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 57 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_Switch::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012243)

<a id="sym-1009054"></a>

## UK2Node_Switch::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 58 · prototype

```
UE_API FText UK2Node_Switch::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012244)

<a id="sym-1009055"></a>

## UK2Node_Switch::CanEverRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 59 · function

```
bool UK2Node_Switch::CanEverRemoveExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1009056"></a>

## UK2Node_Switch::GetExportTextForPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 64 · prototype

```
UE_API FString UK2Node_Switch::GetExportTextForPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012245)

<a id="sym-1009057"></a>

## UK2Node_Switch::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 67 · function

```
FName UK2Node_Switch::GetUniquePinName()
```

AST · строки 67–67

```
67 Возвращает NAME_None
```

<a id="sym-1009058"></a>

## UK2Node_Switch::GetPinType

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 70 · prototype

```
FEdGraphPinType UK2Node_Switch::GetPinType() const
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1009059"></a>

## UK2Node_Switch::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 77 · prototype

```
UE_API void UK2Node_Switch::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012235)

Комментарий исходника

```
Adds a new execution pin to a switch node
```

<a id="sym-1009060"></a>

## UK2Node_Switch::RemovePinFromSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 84 · prototype

```
UE_API void UK2Node_Switch::RemovePinFromSwitchNode(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012236)

Комментарий исходника

```
Removes the specified execution pin from an switch node

@param	TargetPin	The pin to remove from the node
```

<a id="sym-1009061"></a>

## UK2Node_Switch::CanRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 87 · prototype

```
UE_API bool UK2Node_Switch::CanRemoveExecutionPin(UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012237)

Комментарий исходника

```
Whether an execution pin can be removed from the node or not
```

<a id="sym-1009062"></a>

## UK2Node_Switch::SupportsAddPinButton

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 90 · function

```
bool UK2Node_Switch::SupportsAddPinButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-1009063"></a>

## UK2Node_Switch::GetSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 93 · prototype

```
UE_API UEdGraphPin * UK2Node_Switch::GetSelectionPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012241)

Комментарий исходника

```
Getting pin access
```

<a id="sym-1009064"></a>

## UK2Node_Switch::GetDefaultPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 94 · prototype

```
UE_API UEdGraphPin * UK2Node_Switch::GetDefaultPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012242)

<a id="sym-1009065"></a>

## UK2Node_Switch::GetFunctionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 95 · prototype

```
UE_API UEdGraphPin * UK2Node_Switch::GetFunctionPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012240)

<a id="sym-1009066"></a>

## UK2Node_Switch::GetSelectionPinName

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 97 · prototype

```
UE_API FName UK2Node_Switch::GetSelectionPinName()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012230)

<a id="sym-1009067"></a>

## UK2Node_Switch::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 99 · prototype

```
UE_API FName UK2Node_Switch::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012238)

<a id="sym-1009068"></a>

## UK2Node_Switch::CreateSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 102 · function

```
void UK2Node_Switch::CreateSelectionPin()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1009069"></a>

## UK2Node_Switch::CreateCasePins

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 103 · function

```
void UK2Node_Switch::CreateCasePins()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1009070"></a>

## UK2Node_Switch::CreateFunctionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 104 · prototype

```
UE_API void UK2Node_Switch::CreateFunctionPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012239)

<a id="sym-1009071"></a>

## UK2Node_Switch::RemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_Switch.h, строка 105 · function

```
void UK2Node_Switch::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1009072"></a>

## UK2Node_SwitchEnum::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 46 · function

```
class:UEnum * UK2Node_SwitchEnum::GetEnum() const
```

AST · строки 46–46

```
46 Возвращает Enum
```

<a id="sym-1009073"></a>

## UK2Node_SwitchEnum::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 47 · prototype

```
void UK2Node_SwitchEnum::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012264)

<a id="sym-1009074"></a>

## UK2Node_SwitchEnum::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 48 · function

```
bool UK2Node_SwitchEnum::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1009075"></a>

## UK2Node_SwitchEnum::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 52 · prototype

```
FText UK2Node_SwitchEnum::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012251)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009076"></a>

## UK2Node_SwitchEnum::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 53 · prototype

```
FText UK2Node_SwitchEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012250)

<a id="sym-1009077"></a>

## UK2Node_SwitchEnum::AddPinSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 54 · prototype

```
void UK2Node_SwitchEnum::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012252)

<a id="sym-1009078"></a>

## UK2Node_SwitchEnum::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 55 · prototype

```
void UK2Node_SwitchEnum::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012253)

<a id="sym-1009079"></a>

## UK2Node_SwitchEnum::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 59 · prototype

```
bool UK2Node_SwitchEnum::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012254)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1009080"></a>

## UK2Node_SwitchEnum::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 60 · prototype

```
void UK2Node_SwitchEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012255)

<a id="sym-1009081"></a>

## UK2Node_SwitchEnum::CanEverRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 61 · function

```
bool UK2Node_SwitchEnum::CanEverRemoveExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1009082"></a>

## UK2Node_SwitchEnum::CanUserEditPinAdvancedViewFlag

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 62 · function

```
bool UK2Node_SwitchEnum::CanUserEditPinAdvancedViewFlag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1009083"></a>

## UK2Node_SwitchEnum::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 63 · prototype

```
void UK2Node_SwitchEnum::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012249)

<a id="sym-1009084"></a>

## UK2Node_SwitchEnum::GetPinType

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 67 · prototype

```
FEdGraphPinType UK2Node_SwitchEnum::GetPinType() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012259)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-1009085"></a>

## UK2Node_SwitchEnum::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 68 · prototype

```
void UK2Node_SwitchEnum::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012262)

<a id="sym-1009086"></a>

## UK2Node_SwitchEnum::RemovePinFromSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 69 · prototype

```
void UK2Node_SwitchEnum::RemovePinFromSwitchNode(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012263)

<a id="sym-1009087"></a>

## UK2Node_SwitchEnum::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 70 · prototype

```
ERedirectType UK2Node_SwitchEnum::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012261)

<a id="sym-1009088"></a>

## UK2Node_SwitchEnum::SupportsAddPinButton

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 71 · function

```
bool UK2Node_SwitchEnum::SupportsAddPinButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1009089"></a>

## UK2Node_SwitchEnum::SetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 75 · prototype

```
void UK2Node_SwitchEnum::SetEnum(UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012248)

Комментарий исходника

```
Bind the switch to a named enum
```

<a id="sym-1009090"></a>

## UK2Node_SwitchEnum::CreateCasePins

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 79 · prototype

```
void UK2Node_SwitchEnum::CreateCasePins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012260)

Комментарий исходника

```
Helper method to set-up pins
```

<a id="sym-1009091"></a>

## UK2Node_SwitchEnum::CreateSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 81 · prototype

```
void UK2Node_SwitchEnum::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012258)

Комментарий исходника

```
Helper method to set-up correct selection pin
```

<a id="sym-1009092"></a>

## UK2Node_SwitchEnum::RemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchEnum.h, строка 84 · function

```
void UK2Node_SwitchEnum::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1009093"></a>

## UK2Node_SwitchInteger::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 32 · prototype

```
void UK2Node_SwitchInteger::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012277)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009094"></a>

## UK2Node_SwitchInteger::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 36 · prototype

```
FText UK2Node_SwitchInteger::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012266)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009095"></a>

## UK2Node_SwitchInteger::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 37 · prototype

```
FText UK2Node_SwitchInteger::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012267)

<a id="sym-1009096"></a>

## UK2Node_SwitchInteger::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 38 · function

```
bool UK2Node_SwitchInteger::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1009097"></a>

## UK2Node_SwitchInteger::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 42 · prototype

```
void UK2Node_SwitchInteger::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012268)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1009098"></a>

## UK2Node_SwitchInteger::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 46 · prototype

```
FName UK2Node_SwitchInteger::GetUniquePinName()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012272)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-1009099"></a>

## UK2Node_SwitchInteger::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 47 · prototype

```
FName UK2Node_SwitchInteger::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012271)

<a id="sym-1009100"></a>

## UK2Node_SwitchInteger::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 48 · prototype

```
void UK2Node_SwitchInteger::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012274)

<a id="sym-1009101"></a>

## UK2Node_SwitchInteger::GetPinType

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 49 · prototype

```
FEdGraphPinType UK2Node_SwitchInteger::GetPinType() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012270)

<a id="sym-1009102"></a>

## UK2Node_SwitchInteger::CanRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 50 · prototype

```
bool UK2Node_SwitchInteger::CanRemoveExecutionPin(UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012275)

<a id="sym-1009103"></a>

## UK2Node_SwitchInteger::CreateCasePins

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 54 · prototype

```
void UK2Node_SwitchInteger::CreateCasePins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012273)

<a id="sym-1009104"></a>

## UK2Node_SwitchInteger::CreateSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 55 · prototype

```
void UK2Node_SwitchInteger::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012269)

<a id="sym-1009105"></a>

## UK2Node_SwitchInteger::RemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchInteger.h, строка 56 · prototype

```
void UK2Node_SwitchInteger::RemovePin(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012276)

<a id="sym-1009106"></a>

## UK2Node_SwitchName::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 31 · prototype

```
void UK2Node_SwitchName::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012279)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009107"></a>

## UK2Node_SwitchName::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 35 · prototype

```
FText UK2Node_SwitchName::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012281)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009108"></a>

## UK2Node_SwitchName::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 36 · prototype

```
FText UK2Node_SwitchName::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012280)

<a id="sym-1009109"></a>

## UK2Node_SwitchName::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 37 · function

```
bool UK2Node_SwitchName::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1009110"></a>

## UK2Node_SwitchName::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 41 · prototype

```
void UK2Node_SwitchName::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012282)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1009111"></a>

## UK2Node_SwitchName::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 45 · prototype

```
void UK2Node_SwitchName::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012288)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-1009112"></a>

## UK2Node_SwitchName::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 46 · prototype

```
FName UK2Node_SwitchName::GetUniquePinName()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012287)

<a id="sym-1009113"></a>

## UK2Node_SwitchName::GetPinType

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 47 · prototype

```
FEdGraphPinType UK2Node_SwitchName::GetPinType() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012284)

<a id="sym-1009114"></a>

## UK2Node_SwitchName::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 50 · prototype

```
FName UK2Node_SwitchName::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012285)

<a id="sym-1009115"></a>

## UK2Node_SwitchName::CreateSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 53 · prototype

```
void UK2Node_SwitchName::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012283)

<a id="sym-1009116"></a>

## UK2Node_SwitchName::CreateCasePins

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 54 · prototype

```
void UK2Node_SwitchName::CreateCasePins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012286)

<a id="sym-1009117"></a>

## UK2Node_SwitchName::RemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchName.h, строка 55 · prototype

```
void UK2Node_SwitchName::RemovePin(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012289)

<a id="sym-1009118"></a>

## UK2Node_SwitchString::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 34 · prototype

```
void UK2Node_SwitchString::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012291)

Комментарий исходника

```
UObject interface
```

<a id="sym-1009119"></a>

## UK2Node_SwitchString::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 38 · prototype

```
FText UK2Node_SwitchString::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012294)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1009120"></a>

## UK2Node_SwitchString::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 39 · prototype

```
FText UK2Node_SwitchString::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012293)

<a id="sym-1009121"></a>

## UK2Node_SwitchString::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 40 · function

```
bool UK2Node_SwitchString::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1009122"></a>

## UK2Node_SwitchString::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 41 · prototype

```
void UK2Node_SwitchString::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012303)

<a id="sym-1009123"></a>

## UK2Node_SwitchString::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 45 · prototype

```
void UK2Node_SwitchString::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012295)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1009124"></a>

## UK2Node_SwitchString::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 49 · prototype

```
void UK2Node_SwitchString::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012301)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-1009125"></a>

## UK2Node_SwitchString::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 50 · prototype

```
FName UK2Node_SwitchString::GetUniquePinName()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012300)

<a id="sym-1009126"></a>

## UK2Node_SwitchString::GetPinType

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 51 · prototype

```
FEdGraphPinType UK2Node_SwitchString::GetPinType() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012297)

<a id="sym-1009127"></a>

## UK2Node_SwitchString::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 54 · prototype

```
FName UK2Node_SwitchString::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012298)

<a id="sym-1009128"></a>

## UK2Node_SwitchString::CreateSelectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 57 · prototype

```
void UK2Node_SwitchString::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012296)

<a id="sym-1009129"></a>

## UK2Node_SwitchString::CreateCasePins

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 58 · prototype

```
void UK2Node_SwitchString::CreateCasePins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012299)

<a id="sym-1009130"></a>

## UK2Node_SwitchString::RemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 59 · prototype

```
void UK2Node_SwitchString::RemovePin(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012302)

<a id="sym-1009131"></a>

## UK2Node_SwitchString::SetupCaseSensitivityFunction

Source/Editor/BlueprintGraph/Classes/K2Node_SwitchString.h, строка 62 · prototype

```
void UK2Node_SwitchString::SetupCaseSensitivityFunction()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012292)

Комментарий исходника

```
Sets the nodes function to call based on case sensitivity
```

<a id="sym-1009132"></a>

## UK2Node_TemporaryVariable::GetVariablePin

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 37 · prototype

```
UEdGraphPin * UK2Node_TemporaryVariable::GetVariablePin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012316)

Комментарий исходника

```
get variable pin
```

<a id="sym-1009133"></a>

## UK2Node_TemporaryVariable::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 40 · prototype

```
void UK2Node_TemporaryVariable::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012307)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1009134"></a>

## UK2Node_TemporaryVariable::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 41 · prototype

```
FText UK2Node_TemporaryVariable::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012308)

<a id="sym-1009135"></a>

## UK2Node_TemporaryVariable::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 42 · prototype

```
FText UK2Node_TemporaryVariable::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012309)

<a id="sym-1009136"></a>

## UK2Node_TemporaryVariable::GetDescriptiveCompiledName

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 43 · prototype

```
FString UK2Node_TemporaryVariable::GetDescriptiveCompiledName() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012313)

<a id="sym-1009137"></a>

## UK2Node_TemporaryVariable::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 44 · prototype

```
bool UK2Node_TemporaryVariable::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012314)

<a id="sym-1009138"></a>

## UK2Node_TemporaryVariable::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 45 · prototype

```
bool UK2Node_TemporaryVariable::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012315)

<a id="sym-1009139"></a>

## UK2Node_TemporaryVariable::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 49 · prototype

```
bool UK2Node_TemporaryVariable::IsNodePure() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012310)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-1009140"></a>

## UK2Node_TemporaryVariable::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 50 · prototype

```
void UK2Node_TemporaryVariable::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012311)

<a id="sym-1009141"></a>

## UK2Node_TemporaryVariable::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 51 · prototype

```
void UK2Node_TemporaryVariable::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012312)

<a id="sym-1009142"></a>

## UK2Node_TemporaryVariable::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 52 · prototype

```
class:FNodeHandlingFunctor * UK2Node_TemporaryVariable::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012317)

<a id="sym-1009143"></a>

## UK2Node_TemporaryVariable::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 53 · prototype

```
void UK2Node_TemporaryVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012318)

<a id="sym-1009144"></a>

## UK2Node_TemporaryVariable::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 54 · prototype

```
FText UK2Node_TemporaryVariable::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012321)

<a id="sym-1009145"></a>

## UK2Node_TemporaryVariable::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_TemporaryVariable.h, строка 55 · prototype

```
FBlueprintNodeSignature UK2Node_TemporaryVariable::GetSignature() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012322)

<a id="sym-1009146"></a>

## UK2Node_Timeline::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 62 · prototype

```
void UK2Node_Timeline::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012327)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1009147"></a>

## UK2Node_Timeline::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 63 · prototype

```
void UK2Node_Timeline::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012328)

<a id="sym-1009148"></a>

## UK2Node_Timeline::DestroyNode

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 64 · prototype

```
void UK2Node_Timeline::DestroyNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012329)

<a id="sym-1009149"></a>

## UK2Node_Timeline::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 65 · prototype

```
void UK2Node_Timeline::PostPasteNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012330)

<a id="sym-1009150"></a>

## UK2Node_Timeline::PrepareForCopying

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 66 · prototype

```
void UK2Node_Timeline::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012345)

<a id="sym-1009151"></a>

## UK2Node_Timeline::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 67 · prototype

```
FLinearColor UK2Node_Timeline::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012332)

<a id="sym-1009152"></a>

## UK2Node_Timeline::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 68 · prototype

```
FText UK2Node_Timeline::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012333)

<a id="sym-1009153"></a>

## UK2Node_Timeline::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 69 · prototype

```
bool UK2Node_Timeline::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012331)

<a id="sym-1009154"></a>

## UK2Node_Timeline::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 70 · prototype

```
void UK2Node_Timeline::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012347)

<a id="sym-1009155"></a>

## UK2Node_Timeline::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 71 · prototype

```
void UK2Node_Timeline::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012348)

<a id="sym-1009156"></a>

## UK2Node_Timeline::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 72 · prototype

```
TSharedPtr<class INameValidatorInterface> UK2Node_Timeline::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012349)

<a id="sym-1009157"></a>

## UK2Node_Timeline::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 73 · prototype

```
FText UK2Node_Timeline::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012353)

<a id="sym-1009158"></a>

## UK2Node_Timeline::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 74 · prototype

```
FString UK2Node_Timeline::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012358)

<a id="sym-1009159"></a>

## UK2Node_Timeline::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 75 · prototype

```
FName UK2Node_Timeline::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012355)

<a id="sym-1009160"></a>

## UK2Node_Timeline::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 76 · prototype

```
FSlateIcon UK2Node_Timeline::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012356)

<a id="sym-1009161"></a>

## UK2Node_Timeline::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 77 · function

```
bool UK2Node_Timeline::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1009162"></a>

## UK2Node_Timeline::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 78 · prototype

```
UObject * UK2Node_Timeline::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012357)

<a id="sym-1009163"></a>

## UK2Node_Timeline::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 82 · function

```
bool UK2Node_Timeline::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1009164"></a>

## UK2Node_Timeline::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 83 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Timeline::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012350)

<a id="sym-1009165"></a>

## UK2Node_Timeline::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 84 · prototype

```
void UK2Node_Timeline::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012352)

<a id="sym-1009166"></a>

## UK2Node_Timeline::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 85 · prototype

```
void UK2Node_Timeline::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012359)

<a id="sym-1009167"></a>

## UK2Node_Timeline::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 86 · prototype

```
void UK2Node_Timeline::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012360)

<a id="sym-1009168"></a>

## UK2Node_Timeline::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 87 · prototype

```
FText UK2Node_Timeline::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012354)

<a id="sym-1009169"></a>

## UK2Node_Timeline::GetPlayPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 91 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetPlayPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012335)

Комментарий исходника

```
Get the 'play' input pin
```

<a id="sym-1009170"></a>

## UK2Node_Timeline::GetPlayFromStartPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 94 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetPlayFromStartPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012336)

Комментарий исходника

```
Get the 'play from start' input pin
```

<a id="sym-1009171"></a>

## UK2Node_Timeline::GetStopPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 97 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetStopPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012337)

Комментарий исходника

```
Get the 'stop' input pin
```

<a id="sym-1009172"></a>

## UK2Node_Timeline::GetUpdatePin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 100 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetUpdatePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012340)

Комментарий исходника

```
Get the 'update' output pin
```

<a id="sym-1009173"></a>

## UK2Node_Timeline::GetReversePin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 103 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetReversePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012338)

Комментарий исходника

```
Get the 'reverse' input pin
```

<a id="sym-1009174"></a>

## UK2Node_Timeline::GetReverseFromEndPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 106 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetReverseFromEndPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012339)

Комментарий исходника

```
Get the 'reverse from end' input pin
```

<a id="sym-1009175"></a>

## UK2Node_Timeline::GetFinishedPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 109 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetFinishedPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012341)

Комментарий исходника

```
Get the 'finished' output pin
```

<a id="sym-1009176"></a>

## UK2Node_Timeline::GetNewTimePin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 112 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetNewTimePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012342)

Комментарий исходника

```
Get the 'newtime' input pin
```

<a id="sym-1009177"></a>

## UK2Node_Timeline::GetSetNewTimePin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 115 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetSetNewTimePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012343)

Комментарий исходника

```
Get the 'setnewtime' input pin
```

<a id="sym-1009178"></a>

## UK2Node_Timeline::GetDirectionPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 118 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetDirectionPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012334)

Комментарий исходника

```
Get the 'Direction' output pin
```

<a id="sym-1009179"></a>

## UK2Node_Timeline::GetTrackPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 121 · prototype

```
UEdGraphPin * UK2Node_Timeline::GetTrackPin(const FName TrackName) const
```

Комментарий исходника

```
Get the 'Direction' output pin
```

<a id="sym-1009180"></a>

## UK2Node_Timeline::RenameTimeline

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 127 · prototype

```
bool UK2Node_Timeline::RenameTimeline(const FString & NewName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012344)

Комментарий исходника

```
Try to rename the timeline
@param NewName	The newname for the timeline
@return bool	true if node was successfully renamed, false otherwise
```

<a id="sym-1009181"></a>

## UK2Node_Timeline::ExpandForPin

Source/Editor/BlueprintGraph/Classes/K2Node_Timeline.h, строка 130 · prototype

```
void UK2Node_Timeline::ExpandForPin(UEdGraphPin * TimelinePin,const FName PropertyName,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012351)

<a id="sym-1009182"></a>

## UK2Node_Tunnel::DestroyNode

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 62 · prototype

```
UE_API void UK2Node_Tunnel::DestroyNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012363)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1009183"></a>

## UK2Node_Tunnel::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 63 · prototype

```
UE_API void UK2Node_Tunnel::PostPasteNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012364)

<a id="sym-1009184"></a>

## UK2Node_Tunnel::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 64 · prototype

```
UE_API FText UK2Node_Tunnel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012365)

<a id="sym-1009185"></a>

## UK2Node_Tunnel::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 65 · prototype

```
UE_API FText UK2Node_Tunnel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012366)

<a id="sym-1009186"></a>

## UK2Node_Tunnel::CanUserDeleteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 66 · prototype

```
UE_API bool UK2Node_Tunnel::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012368)

<a id="sym-1009187"></a>

## UK2Node_Tunnel::CanDuplicateNode

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 67 · prototype

```
UE_API bool UK2Node_Tunnel::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012369)

<a id="sym-1009188"></a>

## UK2Node_Tunnel::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 68 · prototype

```
UE_API UObject * UK2Node_Tunnel::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012384)

<a id="sym-1009189"></a>

## UK2Node_Tunnel::CreateUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 69 · prototype

```
UE_API FName UK2Node_Tunnel::CreateUniquePinName(FName SourcePinName) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012367)

<a id="sym-1009190"></a>

## UK2Node_Tunnel::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 70 · prototype

```
UE_API void UK2Node_Tunnel::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012386)

<a id="sym-1009191"></a>

## UK2Node_Tunnel::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 71 · prototype

```
UE_API bool UK2Node_Tunnel::IsCompatibleWithGraph(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012388)

<a id="sym-1009192"></a>

## UK2Node_Tunnel::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 75 · prototype

```
UE_API bool UK2Node_Tunnel::IsNodeSafeToIgnore() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012370)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-1009193"></a>

## UK2Node_Tunnel::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 76 · prototype

```
UE_API bool UK2Node_Tunnel::DrawNodeAsEntry() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012372)

<a id="sym-1009194"></a>

## UK2Node_Tunnel::DrawNodeAsExit

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 77 · prototype

```
UE_API bool UK2Node_Tunnel::DrawNodeAsExit() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012371)

<a id="sym-1009195"></a>

## UK2Node_Tunnel::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 78 · function

```
bool UK2Node_Tunnel::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1009196"></a>

## UK2Node_Tunnel::ClearCachedBlueprintData

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 79 · prototype

```
UE_API void UK2Node_Tunnel::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012376)

<a id="sym-1009197"></a>

## UK2Node_Tunnel::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 80 · prototype

```
UE_API void UK2Node_Tunnel::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012377)

<a id="sym-1009198"></a>

## UK2Node_Tunnel::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 81 · prototype

```
UE_API void UK2Node_Tunnel::FixupPinStringDataReferences(FArchive * SavingArchive)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012378)

<a id="sym-1009199"></a>

## UK2Node_Tunnel::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 85 · prototype

```
UE_API UEdGraphPin * UK2Node_Tunnel::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012379)

Комментарий исходника

```
~ Begin UK2Node_EditablePinBase Interface.
```

<a id="sym-1009200"></a>

## UK2Node_Tunnel::CanModifyExecutionWires

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 86 · prototype

```
UE_API bool UK2Node_Tunnel::CanModifyExecutionWires()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012382)

<a id="sym-1009201"></a>

## UK2Node_Tunnel::RenameUserDefinedPinImpl

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 87 · prototype

```
UE_API ERenamePinResult UK2Node_Tunnel::RenameUserDefinedPinImpl(const FName OldName,const FName NewName,bool bTest=false)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012383)

<a id="sym-1009202"></a>

## UK2Node_Tunnel::CanUseRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 88 · function

```
bool UK2Node_Tunnel::CanUseRefParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-1009203"></a>

## UK2Node_Tunnel::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 89 · prototype

```
UE_API bool UK2Node_Tunnel::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012375)

<a id="sym-1009204"></a>

## UK2Node_Tunnel::ModifyUserDefinedPinDefaultValue

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 90 · prototype

```
UE_API bool UK2Node_Tunnel::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012380)

<a id="sym-1009205"></a>

## UK2Node_Tunnel::PostFixupAllWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 99 · function

```
void UK2Node_Tunnel::PostFixupAllWildcardPins(bool bInAllWildcardPinsUnlinked)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1009206"></a>

## UK2Node_Tunnel::ShouldDoSmartWildcardInference

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 102 · prototype

```
UE_API bool UK2Node_Tunnel::ShouldDoSmartWildcardInference()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012381)

Комментарий исходника

```
Feature flag for 'smart' wildcard inference which allows for multiple
types to be inferred.
```

<a id="sym-1009207"></a>

## UK2Node_Tunnel::CacheWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 105 · prototype

```
UE_API void UK2Node_Tunnel::CacheWildcardPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012385)

Комментарий исходника

```
Utility function that subclasses must call after allocating their default pins
```

<a id="sym-1009208"></a>

## UK2Node_Tunnel::GetInputSink

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 112 · prototype

```
UE_API UK2Node_Tunnel * UK2Node_Tunnel::GetInputSink() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012373)

Комментарий исходника

```
The input pins of this tunnel go to the output pins of InputSinkNode (can be NULL).
```

<a id="sym-1009209"></a>

## UK2Node_Tunnel::GetOutputSource

Source/Editor/BlueprintGraph/Classes/K2Node_Tunnel.h, строка 115 · prototype

```
UE_API UK2Node_Tunnel * UK2Node_Tunnel::GetOutputSource() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012374)

Комментарий исходника

```
The output pins of this tunnel node came from the input pins of OutputSourceNode (can be NULL).
```

<a id="sym-1009210"></a>

## UK2Node_TunnelBoundary::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_TunnelBoundary.h, строка 48 · prototype

```
UE_API FText UK2Node_TunnelBoundary::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012392)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009211"></a>

## UK2Node_TunnelBoundary::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_TunnelBoundary.h, строка 52 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_TunnelBoundary::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012393)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-1009212"></a>

## UK2Node_TunnelBoundary::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_TunnelBoundary.h, строка 53 · function

```
int32 UK2Node_TunnelBoundary::GetNodeRefreshPriority() const
```

AST · строки 53–53

```
53 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1009213"></a>

## UK2Node_TunnelBoundary::GetTunnelBoundaryType

Source/Editor/BlueprintGraph/Classes/K2Node_TunnelBoundary.h, строка 57 · function

```
ETunnelBoundaryType UK2Node_TunnelBoundary::GetTunnelBoundaryType() const
```

AST · строки 57–57

```
57 Возвращает TunnelBoundaryType
```

<a id="sym-1009214"></a>

## UK2Node_TunnelBoundary::SetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_TunnelBoundary.h, строка 60 · prototype

```
UE_API void UK2Node_TunnelBoundary::SetNodeAttributes(const UK2Node_Tunnel * SourceNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012394)

Комментарий исходника

```
Set node attributes based on the tunnel source node
```

<a id="sym-1009215"></a>

## UK2Node_Variable::RemapRestrictedLinkReference

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 80 · prototype

```
UE_API bool UK2Node_Variable::RemapRestrictedLinkReference(FName OldVariableName,FName NewVariableName,const UClass * MatchInVariableClass,const UClass * RemapIfLinkedToClass,bool bLogWarning)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012422)

Комментарий исходника

```
Remap a reference from one variable to another, if this variable is of class type 'MatchInVariableClass', and if linked to anything that is a child of 'RemapIfLinkedToClass'.
Only intended for versioned fixup where redirects can't be applied.
```

<a id="sym-1009216"></a>

## UK2Node_Variable::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 84 · prototype

```
UE_API void UK2Node_Variable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012396)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1009217"></a>

## UK2Node_Variable::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 88 · prototype

```
UE_API FLinearColor UK2Node_Variable::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012401)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009218"></a>

## UK2Node_Variable::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 89 · prototype

```
UE_API FString UK2Node_Variable::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012402)

<a id="sym-1009219"></a>

## UK2Node_Variable::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 90 · prototype

```
UE_API void UK2Node_Variable::ReconstructNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012421)

<a id="sym-1009220"></a>

## UK2Node_Variable::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 91 · prototype

```
UE_API FString UK2Node_Variable::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012425)

<a id="sym-1009221"></a>

## UK2Node_Variable::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 92 · prototype

```
UE_API FString UK2Node_Variable::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012426)

<a id="sym-1009222"></a>

## UK2Node_Variable::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 93 · prototype

```
UE_API FName UK2Node_Variable::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012423)

<a id="sym-1009223"></a>

## UK2Node_Variable::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 94 · prototype

```
UE_API FSlateIcon UK2Node_Variable::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012412)

<a id="sym-1009224"></a>

## UK2Node_Variable::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 95 · prototype

```
UE_API void UK2Node_Variable::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012427)

<a id="sym-1009225"></a>

## UK2Node_Variable::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 96 · prototype

```
UE_API bool UK2Node_Variable::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012429)

<a id="sym-1009226"></a>

## UK2Node_Variable::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 97 · prototype

```
UE_API void UK2Node_Variable::PostPasteNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012430)

<a id="sym-1009227"></a>

## UK2Node_Variable::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 98 · prototype

```
UE_API bool UK2Node_Variable::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012431)

<a id="sym-1009228"></a>

## UK2Node_Variable::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 99 · prototype

```
UE_API FEdGraphNodeDeprecationResponse UK2Node_Variable::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012432)

<a id="sym-1009229"></a>

## UK2Node_Variable::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 100 · prototype

```
UE_API UObject * UK2Node_Variable::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012433)

<a id="sym-1009230"></a>

## UK2Node_Variable::CanJumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 101 · prototype

```
UE_API bool UK2Node_Variable::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012434)

<a id="sym-1009231"></a>

## UK2Node_Variable::JumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 102 · prototype

```
UE_API void UK2Node_Variable::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012435)

<a id="sym-1009232"></a>

## UK2Node_Variable::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 103 · prototype

```
UE_API void UK2Node_Variable::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012436)

<a id="sym-1009233"></a>

## UK2Node_Variable::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 104 · prototype

```
UE_API FString UK2Node_Variable::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012407)

<a id="sym-1009234"></a>

## UK2Node_Variable::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 105 · prototype

```
UE_API bool UK2Node_Variable::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012424)

<a id="sym-1009235"></a>

## UK2Node_Variable::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 109 · function

```
bool UK2Node_Variable::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1009236"></a>

## UK2Node_Variable::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 110 · prototype

```
UE_API ERedirectType UK2Node_Variable::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012403)

<a id="sym-1009237"></a>

## UK2Node_Variable::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 111 · prototype

```
UE_API void UK2Node_Variable::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012411)

<a id="sym-1009238"></a>

## UK2Node_Variable::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 112 · prototype

```
UE_API FText UK2Node_Variable::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012414)

<a id="sym-1009239"></a>

## UK2Node_Variable::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 113 · prototype

```
UE_API void UK2Node_Variable::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012415)

<a id="sym-1009240"></a>

## UK2Node_Variable::HandleVariableRenamed

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 114 · prototype

```
UE_API void UK2Node_Variable::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012416)

<a id="sym-1009241"></a>

## UK2Node_Variable::ReplaceReferences

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 115 · prototype

```
UE_API void UK2Node_Variable::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012417)

<a id="sym-1009242"></a>

## UK2Node_Variable::ReferencesVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 116 · prototype

```
UE_API bool UK2Node_Variable::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012418)

<a id="sym-1009243"></a>

## UK2Node_Variable::SetFromProperty

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 120 · prototype

```
UE_API void UK2Node_Variable::SetFromProperty(const FProperty * Property,bool bSelfContext,UClass * OwnerClass)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012397)

Комментарий исходника

```
Set up this variable node from the supplied FProperty
```

<a id="sym-1009244"></a>

## UK2Node_Variable::GetVarNameString

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 123 · function

```
FString UK2Node_Variable::GetVarNameString() const
```

AST · строки 123–126

```
125 Возвращает GetVarName().ToString()
```

<a id="sym-1009245"></a>

## UK2Node_Variable::GetVarNameText

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 128 · function

```
FText UK2Node_Variable::GetVarNameText() const
```

AST · строки 128–131

```
130 Возвращает FText::FromName( GetVarName() )
```

<a id="sym-1009246"></a>

## UK2Node_Variable::GetVarName

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 135 · function

```
FName UK2Node_Variable::GetVarName() const
```

Возвращает результат VariableReference.GetMemberName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает VariableReference.GetMemberName()
```

<a id="sym-1009247"></a>

## UK2Node_Variable::CreatePinForVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 148 · prototype

```
UE_API bool UK2Node_Variable::CreatePinForVariable(EEdGraphPinDirection Direction,FName InPinName=NAME_None)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012398)

Комментарий исходника

```
Creates a reader or writer pin for a variable.

@param	Direction	  	The direction of the variable access.
@param	InPinName		Optional pin name, will default to the variable name if not included.

@return	true if it succeeds, false if it fails.
```

<a id="sym-1009248"></a>

## UK2Node_Variable::CreatePinForSelf

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 151 · prototype

```
UE_API void UK2Node_Variable::CreatePinForSelf()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012399)

Комментарий исходника

```
Creates 'self' pin
```

<a id="sym-1009249"></a>

## UK2Node_Variable::RecreatePinForVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 162 · prototype

```
UE_API bool UK2Node_Variable::RecreatePinForVariable(EEdGraphPinDirection Direction,TArray<UEdGraphPin * > & OldPins,FName InPinName=NAME_None)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012400)

Комментарий исходника

```
Creates a reader or writer pin for a variable from an old pin.

@param	Direction	  	The direction of the variable access.
@param	OldPins			Old pins.
@param	InPinName		Optional pin name, will default to the variable name if not included.

@return	true if it succeeds, false if it fails.
```

<a id="sym-1009250"></a>

## UK2Node_Variable::GetVariableSourceClass

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 165 · prototype

```
UE_API UClass * UK2Node_Variable::GetVariableSourceClass() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012404)

Комментарий исходника

```
Get the class to look for this variable in
```

<a id="sym-1009251"></a>

## UK2Node_Variable::GetPropertyForVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 168 · prototype

```
UE_API FProperty * UK2Node_Variable::GetPropertyForVariable() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012406)

Комментарий исходника

```
Get the FProperty for this variable node
```

<a id="sym-1009252"></a>

## UK2Node_Variable::GetPropertyForVariableFromSkeleton

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 169 · prototype

```
UE_API FProperty * UK2Node_Variable::GetPropertyForVariableFromSkeleton() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012409)

<a id="sym-1009253"></a>

## UK2Node_Variable::DoesRenamedVariableMatch

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 172 · prototype

```
UE_API bool UK2Node_Variable::DoesRenamedVariableMatch(FName OldVariableName,FName NewVariableName,UStruct * StructType)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012408)

Комментарий исходника

```
Returns true if the variable names match, this looks for redirectors
```

<a id="sym-1009254"></a>

## UK2Node_Variable::GetPropertyForVariable_Internal

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 178 · prototype

```
UE_API FProperty * UK2Node_Variable::GetPropertyForVariable_Internal(UClass * OwningClass) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012405)

Комментарий исходника

```
Gets the property for the variable on the owning class or on the owning class's sparse class data structure.
```

<a id="sym-1009255"></a>

## UK2Node_Variable::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 183 · prototype

```
UE_API UEdGraphPin * UK2Node_Variable::GetValuePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012410)

Комментарий исходника

```
Accessor for the value output pin of the node
```

<a id="sym-1009256"></a>

## UK2Node_Variable::CheckForErrors

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 186 · prototype

```
UE_API void UK2Node_Variable::CheckForErrors(const class UEdGraphSchema_K2 * Schema,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012420)

Комментарий исходника

```
Validates there are no errors in the node
```

<a id="sym-1009257"></a>

## UK2Node_Variable::GetVariableIconAndColor

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 197 · prototype

```
UE_API FSlateIcon UK2Node_Variable::GetVariableIconAndColor(const UStruct * VarScope,FName VarName,FLinearColor & IconColorOut)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012419)

Комментарий исходника

```
Utility method intended to serve as a choke point for various slate 
widgets to grab an icon from (for a specified variable).

@param  VarScope		The scope that owns the variable in question.
@param  VarName		The name of the variable you're querying for.
@param  IconColorOut	A color out, further discerning the variable's type.
@return A icon representing the specified variable's type.
```

<a id="sym-1009258"></a>

## UK2Node_Variable::GetVarIconFromPinType

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 207 · prototype

```
UE_API FSlateIcon UK2Node_Variable::GetVarIconFromPinType(const FEdGraphPinType & InPinType,FLinearColor & IconColorOut)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012413)

Комментарий исходника

```
Utility method intended to serve as a choke point for various slate 
widgets to grab an icon from (for a specified variable pin type).

@param  InPinType	The pin type of the variable in question.
@param  IconColorOut	A color out, further discerning the variable's type.
@return A icon representing the specified variable's type.
```

<a id="sym-1009259"></a>

## UK2Node_Variable::GetBlueprintVarDescription

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 215 · prototype

```
UE_API FBPVariableDescription const * UK2Node_Variable::GetBlueprintVarDescription() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012428)

Комментарий исходника

```
@return
```

<a id="sym-1009260"></a>

## UK2Node_Variable::GetActorComponent

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 222 · prototype

```
UE_API const UActorComponent * UK2Node_Variable::GetActorComponent(const FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012438)

Комментарий исходника

```
Utility function to retrieve actor component for variable property.

@return Found UActorComponent for the FProperty, else nullptr
```

<a id="sym-1009261"></a>

## UK2Node_Variable::SuppressDeprecationWarning

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 225 · prototype

```
UE_API void UK2Node_Variable::SuppressDeprecationWarning() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012439)

Комментарий исходника

```
Adds the variable reference to the suppressed deprecation warnings list
```

<a id="sym-1009262"></a>

## UK2Node_Variable::FunctionParameterExists

Source/Editor/BlueprintGraph/Classes/K2Node_Variable.h, строка 228 · prototype

```
UE_API bool UK2Node_Variable::FunctionParameterExists(const UEdGraph * InFunctionGraph,const FName InParameterName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012437)

Комментарий исходника

```
Returns whether a Function Graph contains a parameter with the given name
```

<a id="sym-1009263"></a>

## UK2Node_VariableGet::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 46 · prototype

```
UE_API void UK2Node_VariableGet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012459)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1009264"></a>

## UK2Node_VariableGet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 50 · prototype

```
UE_API void UK2Node_VariableGet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012448)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009265"></a>

## UK2Node_VariableGet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 51 · prototype

```
UE_API FText UK2Node_VariableGet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012452)

<a id="sym-1009266"></a>

## UK2Node_VariableGet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 52 · prototype

```
UE_API FText UK2Node_VariableGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012453)

<a id="sym-1009267"></a>

## UK2Node_VariableGet::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 53 · prototype

```
UE_API void UK2Node_VariableGet::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012455)

<a id="sym-1009268"></a>

## UK2Node_VariableGet::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 54 · function

```
bool UK2Node_VariableGet::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1009269"></a>

## UK2Node_VariableGet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 55 · prototype

```
UE_API void UK2Node_VariableGet::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012457)

<a id="sym-1009270"></a>

## UK2Node_VariableGet::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 59 · function

```
bool UK2Node_VariableGet::IsNodePure() const
```

Результат определяет оператор == для левого операнда CurrentVariation и правого операнда EGetNodeVariation::Pure.

AST · строки 59–59

```
59 Возвращает CurrentVariation == EGetNodeVariation::Pure
```

<a id="sym-1009271"></a>

## UK2Node_VariableGet::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 60 · prototype

```
UE_API void UK2Node_VariableGet::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012449)

<a id="sym-1009272"></a>

## UK2Node_VariableGet::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 61 · function

```
bool UK2Node_VariableGet::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-1009273"></a>

## UK2Node_VariableGet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 62 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_VariableGet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012454)

<a id="sym-1009274"></a>

## UK2Node_VariableGet::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 63 · prototype

```
UE_API void UK2Node_VariableGet::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012458)

<a id="sym-1009275"></a>

## UK2Node_VariableGet::GetPropertyTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 66 · prototype

```
UE_API FText UK2Node_VariableGet::GetPropertyTooltip(const FProperty * VariableProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1009276"></a>

## UK2Node_VariableGet::GetBlueprintVarTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 67 · prototype

```
UE_API FText UK2Node_VariableGet::GetBlueprintVarTooltip(const FBPVariableDescription & VarDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1009277"></a>

## UK2Node_VariableGet::SetPurity

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 75 · prototype

```
void UK2Node_VariableGet::SetPurity(bool bNewPurity)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012446)

Комментарий исходника

```
Will change the node's purity, and reallocate pins accordingly (adding/
removing exec pins).

@param  bNewPurity  The new value for bNewPurity.
```

<a id="sym-1009278"></a>

## UK2Node_VariableGet::CreateImpurePins

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 80 · prototype

```
UE_API void UK2Node_VariableGet::CreateImpurePins(TArray<UEdGraphPin * > * InOldPinsPtr)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012447)

Комментарий исходника

```
Adds pins required for the node to function in a impure manner
```

<a id="sym-1009279"></a>

## UK2Node_VariableGet::TogglePurity

Source/Editor/BlueprintGraph/Classes/K2Node_VariableGet.h, строка 83 · prototype

```
UE_API void UK2Node_VariableGet::TogglePurity(EGetNodeVariation BoundVariation)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012456)

Комментарий исходника

```
Flips the node's purity (adding/removing exec pins as needed).
```

<a id="sym-1009280"></a>

## UK2Node_VariableSet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 33 · prototype

```
void UK2Node_VariableSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012465)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009281"></a>

## UK2Node_VariableSet::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 34 · prototype

```
void UK2Node_VariableSet::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012466)

<a id="sym-1009282"></a>

## UK2Node_VariableSet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 35 · prototype

```
FText UK2Node_VariableSet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012469)

<a id="sym-1009283"></a>

## UK2Node_VariableSet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 36 · prototype

```
FText UK2Node_VariableSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012470)

<a id="sym-1009284"></a>

## UK2Node_VariableSet::ShouldOverridePinNames

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 37 · function

```
bool UK2Node_VariableSet::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1009285"></a>

## UK2Node_VariableSet::GetPinNameOverride

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 38 · prototype

```
FText UK2Node_VariableSet::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012480)

<a id="sym-1009286"></a>

## UK2Node_VariableSet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 39 · prototype

```
void UK2Node_VariableSet::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012481)

<a id="sym-1009287"></a>

## UK2Node_VariableSet::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 43 · function

```
bool UK2Node_VariableSet::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1009288"></a>

## UK2Node_VariableSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 44 · prototype

```
class:FNodeHandlingFunctor * UK2Node_VariableSet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012477)

<a id="sym-1009289"></a>

## UK2Node_VariableSet::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 45 · prototype

```
void UK2Node_VariableSet::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012482)

<a id="sym-1009290"></a>

## UK2Node_VariableSet::GetVariableOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 49 · prototype

```
FName UK2Node_VariableSet::GetVariableOutputPinName() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012478)

Комментарий исходника

```
Retrieves the output pin name for the node
```

<a id="sym-1009291"></a>

## UK2Node_VariableSet::HasLocalRepNotify

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 51 · prototype

```
bool UK2Node_VariableSet::HasLocalRepNotify() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012471)

<a id="sym-1009292"></a>

## UK2Node_VariableSet::GetRepNotifyName

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 52 · prototype

```
FName UK2Node_VariableSet::GetRepNotifyName() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012474)

<a id="sym-1009293"></a>

## UK2Node_VariableSet::ShouldFlushDormancyOnSet

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 53 · prototype

```
bool UK2Node_VariableSet::ShouldFlushDormancyOnSet() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012472)

<a id="sym-1009294"></a>

## UK2Node_VariableSet::IsNetProperty

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 54 · prototype

```
bool UK2Node_VariableSet::IsNetProperty() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012473)

<a id="sym-1009295"></a>

## UK2Node_VariableSet::IsFieldNotifyProperty

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 55 · prototype

```
bool UK2Node_VariableSet::IsFieldNotifyProperty() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012475)

<a id="sym-1009296"></a>

## UK2Node_VariableSet::HasFieldNotificationBroadcast

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 56 · prototype

```
bool UK2Node_VariableSet::HasFieldNotificationBroadcast() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012476)

<a id="sym-1009297"></a>

## UK2Node_VariableSet::GetPropertyTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 58 · prototype

```
FText UK2Node_VariableSet::GetPropertyTooltip(FProperty const * VariableProperty)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012467)

<a id="sym-1009298"></a>

## UK2Node_VariableSet::GetBlueprintVarTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 59 · prototype

```
FText UK2Node_VariableSet::GetBlueprintVarTooltip(FBPVariableDescription const & VarDesc)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012468)

<a id="sym-1009299"></a>

## UK2Node_VariableSet::CreateOutputPinTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSet.h, строка 63 · prototype

```
void UK2Node_VariableSet::CreateOutputPinTooltip()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012479)

Комментарий исходника

```
Sets up the tooltip for the output pin
```

<a id="sym-1009300"></a>

## UK2Node_VariableSetRef::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 30 · prototype

```
void UK2Node_VariableSetRef::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012488)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1009301"></a>

## UK2Node_VariableSetRef::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 31 · prototype

```
void UK2Node_VariableSetRef::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012489)

<a id="sym-1009302"></a>

## UK2Node_VariableSetRef::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 32 · prototype

```
FText UK2Node_VariableSetRef::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012490)

<a id="sym-1009303"></a>

## UK2Node_VariableSetRef::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 33 · prototype

```
FText UK2Node_VariableSetRef::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012491)

<a id="sym-1009304"></a>

## UK2Node_VariableSetRef::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 37 · prototype

```
void UK2Node_VariableSetRef::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012493)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1009305"></a>

## UK2Node_VariableSetRef::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 38 · prototype

```
class:FNodeHandlingFunctor * UK2Node_VariableSetRef::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012498)

<a id="sym-1009306"></a>

## UK2Node_VariableSetRef::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 39 · prototype

```
void UK2Node_VariableSetRef::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012499)

<a id="sym-1009307"></a>

## UK2Node_VariableSetRef::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 40 · prototype

```
FText UK2Node_VariableSetRef::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012500)

<a id="sym-1009308"></a>

## UK2Node_VariableSetRef::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 41 · function

```
int32 UK2Node_VariableSetRef::GetNodeRefreshPriority() const
```

AST · строки 41–41

```
41 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1009309"></a>

## UK2Node_VariableSetRef::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 42 · prototype

```
bool UK2Node_VariableSetRef::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012492)

<a id="sym-1009310"></a>

## UK2Node_VariableSetRef::CoerceTypeFromPin

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 50 · prototype

```
void UK2Node_VariableSetRef::CoerceTypeFromPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012495)

Комментарий исходника

```
Changes the type of variable set by this node, based on the specified pin

@param Pin				The pin to gather type information from.
```

<a id="sym-1009311"></a>

## UK2Node_VariableSetRef::GetTargetPin

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 53 · prototype

```
UEdGraphPin * UK2Node_VariableSetRef::GetTargetPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012496)

Комментарий исходника

```
Returns the pin that specifies which by-ref variable to set
```

<a id="sym-1009312"></a>

## UK2Node_VariableSetRef::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_VariableSetRef.h, строка 56 · prototype

```
UEdGraphPin * UK2Node_VariableSetRef::GetValuePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012497)

Комментарий исходника

```
Returns the pin that specifies the value to set
```

<a id="sym-1009313"></a>

## INodeDependingOnEnumInterface::GENERATED_IINTERFACE_BODY

Source/Editor/BlueprintGraph/Classes/NodeDependingOnEnumInterface.h, строка 24 · prototype

```
INodeDependingOnEnumInterface::GENERATED_IINTERFACE_BODY()
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1009314"></a>

## INodeDependingOnEnumInterface::ReloadEnum

Source/Editor/BlueprintGraph/Classes/NodeDependingOnEnumInterface.h, строка 28 · prototype

```
void INodeDependingOnEnumInterface::ReloadEnum(class UEnum *)
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1009315"></a>

## INodeDependingOnEnumInterface::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/NodeDependingOnEnumInterface.h, строка 30 · function

```
bool INodeDependingOnEnumInterface::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1009316"></a>

## UAnimNotifyEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/AnimNotifyEventNodeSpawner.cpp, строка 12 · function

```
UAnimNotifyEventNodeSpawner * UAnimNotifyEventNodeSpawner::Create(const FSoftObjectPath & InSkeletonObjectPath,FName InNotifyName)
```

AST · строки 12–38

```
14 Вызывает check(InNotifyName != NAME_None)
16 Объявляет — FString Label = InNotifyName.ToString();
17 Объявляет — FString CustomEventName = FString::Printf(TEXT("AnimNotify_%s"), *Label);
19 Объявляет — UAnimNotifyEventNodeSpawner* NodeSpawner = NewObject<UAnimNotifyEventNodeSpawner>(GetTransientPackage());
20 Записывает в NodeSpawner->SkeletonObjectPath значение InSkeletonObjectPath
21 Записывает в NodeSpawner->NodeClass значение UK2Node_Event::StaticClass()
22 Записывает в NodeSpawner->CustomEventName значение *CustomEventName
24 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
25 Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("EventWithSignatureName", "Event {0}"), FText::FromName(NodeSpawner->CustomEventName))
26 Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
28 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool /*bIsTemplateNode*/) { UK2Node_Event* ActorRefNode = CastChecked<UK2Node_Event>(NewNode); ActorRefNode->EventReference.SetExternalMember(ActorRefNode->CustomFunctionName, UAnimInstance::StaticClass()); };
34 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(PostSpawnSetupLambda)
35 Записывает в NodeSpawner->DefaultMenuSignature.Category значение FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::AnimNotify)
37 Возвращает NodeSpawner
```

<a id="sym-1009317"></a>

## UAnimNotifyEventNodeSpawner::Create::__anon9b1d51120102

Source/Editor/BlueprintGraph/Private/AnimNotifyEventNodeSpawner.cpp, строка 29 · function

```
UAnimNotifyEventNodeSpawner::Create::__anon9b1d51120102(UEdGraphNode* NewNode, bool )
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — []
30 Объявляет — UK2Node_Event* ActorRefNode = CastChecked<UK2Node_Event>(NewNode);
31 Вызывает ActorRefNode->EventReference.SetExternalMember(ActorRefNode->CustomFunctionName, UAnimInstance::StaticClass())
```

<a id="sym-1009318"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTokenParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1009319"></a>

## FBasicToken::FBasicToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 24 · function

```
FBasicToken::FBasicToken()
```

Передаёт управление InitToken без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает InitToken()
```

<a id="sym-1009320"></a>

## FBasicToken::InitToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 30 · function

```
void FBasicToken::InitToken(EPropertyType InConstType)
```

AST · строки 30–39

```
32 Записывает в ConstantType значение InConstType
33 Записывает в TokenType значение FBasicToken::TOKEN_None
34 Записывает в TokenName значение NAME_None
35 Записывает в StartPos значение 0
36 Записывает в StartLine значение 0
37 Записывает в *Identifier значение 0
38 Вызывает FMemory::Memzero(String, sizeof(Identifier))
```

<a id="sym-1009321"></a>

## FBasicToken::Clone

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 42 · function

```
void FBasicToken::Clone(const FBasicToken & Other)
```

AST · строки 42–51

```
44 Записывает в TokenType значение Other.TokenType
45 Записывает в TokenName значение Other.TokenName
46 Записывает в StartPos значение Other.StartPos
47 Записывает в StartLine значение Other.StartLine
49 Вызывает FCString::Strncpy(Identifier, Other.Identifier, NAME_SIZE)
50 Вызывает FMemory::Memcpy(String, Other.String, sizeof(String))
```

<a id="sym-1009322"></a>

## FBasicToken::Matches

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 54 · function

```
bool FBasicToken::Matches(const TCHAR * Str,ESearchCase::Type SearchCase) const
```

AST · строки 54–57

```
56 Возвращает (TokenType==TOKEN_Identifier || TokenType==TOKEN_Symbol) && ((SearchCase == ESearchCase::CaseSensitive) ? !FCString::Strcmp(Identifier, Str) : !FCString::Stricmp(Identifier, Str))
```

<a id="sym-1009323"></a>

## FBasicToken::Matches

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 60 · function

```
bool FBasicToken::Matches(const FName & Name) const
```

AST · строки 60–63

```
62 Возвращает TokenType==TOKEN_Identifier && TokenName==Name
```

<a id="sym-1009324"></a>

## FBasicToken::StartsWith

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 66 · function

```
bool FBasicToken::StartsWith(const TCHAR * Str,bool bCaseSensitive) const
```

AST · строки 66–70

```
68 Объявляет — const int32 StrLength = FCString::Strlen(Str);
69 Возвращает (TokenType==TOKEN_Identifier || TokenType==TOKEN_Symbol) && (bCaseSensitive ? (!FCString::Strncmp(Identifier, Str, StrLength)) : (!FCString::Strnicmp(Identifier, Str, StrLength)))
```

<a id="sym-1009325"></a>

## FBasicToken::IsBool

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 73 · function

```
bool FBasicToken::IsBool() const
```

AST · строки 73–76

```
75 Возвращает ConstantType == CPT_Bool || ConstantType == CPT_Bool8 || ConstantType == CPT_Bool16 || ConstantType == CPT_Bool32 || ConstantType == CPT_Bool64
```

<a id="sym-1009326"></a>

## FBasicToken::SetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 79 · function

```
void FBasicToken::SetConstInt(int32 InInt)
```

AST · строки 79–84

```
81 Записывает в ConstantType значение CPT_Int
82 Записывает в Int значение InInt
83 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-1009327"></a>

## FBasicToken::SetConstBool

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 87 · function

```
void FBasicToken::SetConstBool(bool InBool)
```

AST · строки 87–92

```
89 Записывает в ConstantType значение CPT_Bool
90 Записывает в NativeBool значение InBool
91 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-1009328"></a>

## FBasicToken::SetConstDouble

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 95 · function

```
void FBasicToken::SetConstDouble(double InDouble)
```

AST · строки 95–100

```
97 Записывает в ConstantType значение CPT_Double
98 Записывает в Double значение InDouble
99 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-1009329"></a>

## FBasicToken::SetConstName

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 103 · function

```
void FBasicToken::SetConstName(FName InName)
```

AST · строки 103–108

```
105 Записывает в ConstantType значение CPT_Name
106 Записывает в *(FScriptName*)NameBytes значение NameToScriptName(InName)
107 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-1009330"></a>

## FBasicToken::SetConstString

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 111 · function

```
void FBasicToken::SetConstString(TCHAR * InString,int32 MaxLength)
```

AST · строки 111–120

```
113 Вызывает check(MaxLength>0)
114 Записывает в ConstantType значение CPT_String
115 Если ( InString != String )
117   Вызывает FCString::Strncpy(String, InString, MaxLength)
119 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-1009331"></a>

## FBasicToken::SetGuid

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 123 · function

```
void FBasicToken::SetGuid(TCHAR * InString,int32 MaxLength)
```

AST · строки 123–127

```
125 Вызывает SetConstString(InString, MaxLength)
126 Записывает в TokenType значение TOKEN_Guid
```

<a id="sym-1009332"></a>

## FBasicToken::GetConstantValue

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 129 · function

```
FString FBasicToken::GetConstantValue() const
```

AST · строки 129–159

```
131 Если (TokenType == TOKEN_Const)
133   Выбор ветви — switch (ConstantType)
135     Ветка CPT_Byte
136       Возвращает FString::Printf(TEXT("%u"), Byte)
137     Ветка CPT_Int
138       Возвращает FString::Printf(TEXT("%i"), Int)
139     Ветка CPT_Bool
141       Возвращает FString::Printf(TEXT("%s"), NativeBool ? *(FName::GetEntry(NAME_TRUE)->GetPlainNameString()) : *(FName::GetEntry(NAME_FALSE)->GetPlainNameString()))
142     Ветка CPT_Double
143       Возвращает FString::Printf(TEXT("%f"), Double)
144     Ветка CPT_Name
145       Возвращает FString::Printf(TEXT("%s"), *ScriptNameToName(*(FScriptName*)NameBytes).ToString())
146     Ветка CPT_String
147       Возвращает String
151     Ветка default
152       Возвращает TEXT("InvalidTypeForAToken")
155 Иначе
157   Возвращает TEXT("NotConstant")
```

<a id="sym-1009333"></a>

## FBasicToken::GetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 162 · function

```
bool FBasicToken::GetConstInt(int32 & ValOut) const
```

AST · строки 162–183

```
164 Если (TokenType==TOKEN_Const && ConstantType==CPT_Int)
166   Записывает в ValOut значение Int
167   Возвращает true
169 Иначе
169   Если (TokenType==TOKEN_Const && ConstantType==CPT_Byte)
171     Записывает в ValOut значение Byte
172     Возвращает true
174   Иначе
174     Если (TokenType==TOKEN_Const && ConstantType==CPT_Double && Double==FMath::TruncToInt(Double))
176       Записывает в ValOut значение static_cast<int32>(Double)
177       Возвращает true
179     Иначе
181       Возвращает false
```

<a id="sym-1009334"></a>

## FBasicTokenParser::FErrorState::Throw

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 190 · function

```
void FBasicTokenParser::FErrorState::Throw(bool bLogFatal) const
```

Границы Ctags · строки 190–221

```
192 Если (State != NoError)
194   Объявляет — FString ErrorCodeStr;
195   Выбор ветви — switch (State)
197     Ветка ParseError
198       Записывает в ErrorCodeStr значение TEXT("ParseError")
199       Выходит из ближайшего цикла или switch — break;
200     Ветка RequireError
201       Записывает в ErrorCodeStr значение TEXT("RequireError")
202       Выходит из ближайшего цикла или switch — break;
204     Ветка default
205       Вызывает ErrorCodeStr.AppendInt(State.GetValue())
208   Объявляет — FString ErrorString = FString::Printf(TEXT("FBasicTokenParser Error (%s): %s"), *ErrorCodeStr, *Description.ToString());
212   Если (bLogFatal)
214     Вызывает UE_LOGF(LogTokenParser, Fatal, "%ls", *ErrorString)
216   Иначе
218     Вызывает UE_LOGF(LogTokenParser, Error, "FErrorState::Throw: %ls", *ErrorString)
```

<a id="sym-1009335"></a>

## BasicTokenParserImpl::IsNumericChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 229 · function

```
bool BasicTokenParserImpl::IsNumericChar(TCHAR c)
```

AST · строки 229–232

```
231 Возвращает (c >= '0' && c <= '9')
```

<a id="sym-1009336"></a>

## BasicTokenParserImpl::IsWhitespace

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 235 · function

```
bool BasicTokenParserImpl::IsWhitespace(TCHAR c)
```

Возвращает результат FTextChar::IsWhitespace с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FTextChar::IsWhitespace(c)
```

<a id="sym-1009337"></a>

## BasicTokenParserImpl::IsEOL

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 241 · function

```
bool BasicTokenParserImpl::IsEOL(TCHAR c)
```

AST · строки 241–244

```
243 Возвращает c == TEXT('\n') || c == TEXT('\r') || c == 0
```

<a id="sym-1009338"></a>

## BasicTokenParserImpl::IsSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 247 · function

```
bool BasicTokenParserImpl::IsSymbol(TCHAR c)
```

AST · строки 247–287

```
249 Возвращает // should have been handled in different cases, but as a catchall: (c == '{') || (c == '}') || (c == '"') || // enumerated operators from logic in K2Node_MathExpression.cpp (c == '|') || (c == '&') || (c == '~') || (c == '^') || (c == '!') || (c == '<') || (c == '>') || (c == '=') || (c == '+') || (c == '-') || (c == '*') || (c == '/') || (c == '%') || (c == ':') || (c == '(') || (c == ')') || (c == ',') || // in terms of the current MathExpression node, these could all // technically be used as identifier names, but seeing as 1) this parser // is meant to be generic, and 2) we could leverage these symbols as // operators in the future, we want to make sure they're reserved
			(c == '`') ||
			(c == '[') ||
			(c == ']') ||
			(c == '\\') ||
			(c == ';') ||
			(c == '\'') || (c == '@') || (c == '#') || (c == '$') || (c == '.') || (c == '?')
```

<a id="sym-1009339"></a>

## BasicTokenParserImpl::IsIdentifierDelim

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 290 · function

```
bool BasicTokenParserImpl::IsIdentifierDelim(TCHAR c)
```

AST · строки 290–297

```
296 Возвращает IsSymbol(c) || IsWhitespace(c) || IsEOL(c)
```

<a id="sym-1009340"></a>

## FBasicTokenParser::ResetParser

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 301 · function

```
void FBasicTokenParser::ResetParser(const TCHAR * SourceBuffer,int32 StartingLineNumber)
```

AST · строки 301–312

```
303 Записывает в Input значение SourceBuffer
304 Записывает в InputLen значение FCString::Strlen(Input)
305 Записывает в InputPos значение 0
306 Записывает в PrevPos значение 0
307 Записывает в PrevLine значение 1
308 Записывает в InputLine значение StartingLineNumber
310 Вызывает ClearCachedComment()
311 Вызывает ClearErrorState()
```

<a id="sym-1009341"></a>

## FBasicTokenParser::ClearCachedComment

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 315 · function

```
void FBasicTokenParser::ClearCachedComment()
```

AST · строки 315–319

```
318 Вызывает PrevComment.Empty( PrevComment.Len() )
```

<a id="sym-1009342"></a>

## FBasicTokenParser::GetToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 322 · function

```
bool FBasicTokenParser::GetToken(FBasicToken & Token,bool bNoConsts)
```

AST · строки 322–580

```
324 Объявляет — using namespace BasicTokenParserImpl;
328 Если (!IsValid())
330   Возвращает false
333 Записывает в Token.TokenName значение NAME_None
334 Объявляет — TCHAR c = GetLeadingChar();
335 Объявляет — TCHAR p = PeekChar();
336 Если ( c == 0 )
338   Вызывает UngetChar()
339   Возвращает 0
341 Записывает в Token.StartPos значение PrevPos
342 Записывает в Token.StartLine значение PrevLine
343 Если ( c=='{' )
346   Объявляет — int32 Length=0;
347   Записывает в Token.Identifier[Length++] значение c
348   Тело цикла — do
350     Если ( Length >= NAME_SIZE )
352       Записывает в Length значение ((int32)NAME_SIZE) - 1
353       Записывает в Token.Identifier[Length] значение 0
355       Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("IdTooLong", "Identifer ({0}...) exceeds maximum length of {1}"), FText::FromString(Token.Identifier), FText::AsNumber((int32)NAME_SIZE));
356       Вызывает SetError(FErrorState::ParseError, ErrorDesc)
358       Выходит из ближайшего цикла или switch — break;
361     Записывает в c значение GetChar()
362     Если (c == 0)
364       Вызывает SetError(FErrorState::ParseError, LOCTEXT("MissingBracket", "Missing closing bracket: }"))
365       Выходит из ближайшего цикла или switch — break;
368     Записывает в Token.Identifier[Length++] значение c
348   Условие продолжения — ( c !='}' )
371   Записывает в Token.Identifier[Length] значение 0
372   Вызывает Token.SetGuid(Token.Identifier)
373   Возвращает IsValid()
376 Иначе
376   Если ( !bNoConsts && (IsNumericChar(c) || ((c=='+' || c=='-') && IsNumericChar(p))) )
379     Объявляет — bool bIsDouble = 0;
380     Объявляет — int32 Length = 0;
381     Объявляет — bool bIsHex = 0;
382     Тело цикла — do
384       Если ( c==TEXT('.') )
386         Записывает в bIsDouble значение true
388       Если ( c==TEXT('X') || c == TEXT('x') )
390         Записывает в bIsHex значение true
393       Записывает в Token.Identifier[Length++] значение c
394       Если ( Length >= NAME_SIZE )
396         Записывает в Length значение ((int32)NAME_SIZE) - 1
397         Записывает в Token.Identifier[Length] значение 0
399         Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("IdTooLong", "Identifer ({0}...) exceeds maximum length of {1}"), FText::FromString(Token.Identifier), FText::AsNumber((int32)NAME_SIZE));
400         Вызывает SetError(FErrorState::ParseError, ErrorDesc)
402         Выходит из ближайшего цикла или switch — break;
404       Записывает в c значение FChar::ToUpper(GetChar())
382     Условие продолжения — (IsNumericChar(c) || (!bIsDouble && c == TEXT('.')) || (!bIsHex && c == TEXT('X')) || (bIsHex && c >= TEXT('A') && c <= TEXT('F')))
407     Записывает в Token.Identifier[Length] значение 0
408     Если (!bIsDouble || c != 'F')
410       Вызывает UngetChar()
413     Если (bIsDouble)
415       Вызывает Token.SetConstDouble( FCString::Atod(Token.Identifier) )
417     Иначе
417       Если (bIsHex)
419         Объявляет — TCHAR* End = Token.Identifier + FCString::Strlen(Token.Identifier);
420         Вызывает Token.SetConstInt( FCString::Strtoi(Token.Identifier,&End,0) )
422       Иначе
424         Вызывает Token.SetConstInt( FCString::Atoi(Token.Identifier) )
426     Возвращает IsValid()
428   Иначе
428     Если ( c=='"' )
431       Объявляет — TCHAR Temp[MAX_STRING_CONST_SIZE];
432       Объявляет — int32 Length=0;
433       Записывает в c значение GetChar(1)
434       Цикл с условием — while( (c!='"') && !IsEOL(c) )
436         Если ( c=='\\' )
438           Записывает в c значение GetChar(1)
439           Если ( IsEOL(c) )
441             Выходит из ближайшего цикла или switch — break;
443           Иначе
443             Если (c == 'n')
446               Записывает в c значение '\n'
449         Записывает в Temp[Length++] значение c
450         Если ( Length >= MAX_STRING_CONST_SIZE )
452           Записывает в Length значение ((int32)MAX_STRING_CONST_SIZE) - 1
453           Записывает в Temp[Length] значение 0
455           Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("StringConstTooLong", "String constant ({0}...) exceeds maximum of {1} characters"), FText::FromString(Temp), FText::AsNumber((int32)MAX_STRING_CONST_SIZE));
456           Вызывает SetError(FErrorState::ParseError, ErrorDesc)
458           Записывает в c значение TEXT('\"')
459           Выходит из ближайшего цикла или switch — break;
461         Записывает в c значение GetChar(1)
463       Записывает в Temp[Length] значение 0
465       Если ( c != '"' )
467         Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("NoClosingQuote", "Unterminated quoted string ({0})"), FText::FromString(Temp));
468         Вызывает SetError(FErrorState::ParseError, ErrorDesc)
470         Вызывает UngetChar()
473       Вызывает Token.SetConstString(Temp)
474       Возвращает IsValid()
483     Иначе
483       Если (IsSymbol(c) || IsNumericChar(c) || IsWhitespace(c) || IsEOL(c))
486         Объявляет — int32 Length=0;
487         Записывает в Token.Identifier[Length++] значение c
490         Операция — #define PAIR(cc,dd) ((c==cc)&&(d==dd)) /* Comparison macro for convenience */
491         Объявляет — TCHAR d = GetChar();
492         Если ( PAIR('<','<') || PAIR('>','>') || PAIR('!','=') || PAIR('<','=') || PAIR('>','=') || PAIR('+','+') || PAIR('-','-') || PAIR('+','=') || PAIR('-','=') || PAIR('*','=') || PAIR('/','=') || PAIR('&','&') || PAIR('|','|') || PAIR('^','^') || PAIR('=','=') || PAIR('*','*') || PAIR('~','=') || PAIR(':',':') )
513           Записывает в Token.Identifier[Length++] значение d
514           Если ( c=='>' && d=='>' )
516             Если ( GetChar()=='>' )
517               Записывает в Token.Identifier[Length++] значение '>'
518             Иначе
519               Вызывает UngetChar()
522         Иначе
522           Вызывает UngetChar()
523         Операция — #undef PAIR
525         Записывает в Token.Identifier[Length] значение 0
526         Записывает в Token.TokenType значение FBasicToken::TOKEN_Symbol
529         Записывает в Token.TokenName значение FName(Token.Identifier, FNAME_Find)
531         Возвращает true
533       Иначе
536         Объявляет — int32 Length = 0;
537         Тело цикла — do
539           Записывает в Token.Identifier[Length++] значение c
540           Если (Length >= NAME_SIZE)
542             Записывает в Length значение ((int32)NAME_SIZE) - 1
543             Записывает в Token.Identifier[Length] значение 0
545             Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("IdTooLong", "Identifer ({0}...) exceeds maximum length of {1}"), FText::FromString(Token.Identifier), FText::AsNumber((int32)NAME_SIZE));
546             Вызывает SetError(FErrorState::ParseError, ErrorDesc)
548             Выходит из ближайшего цикла или switch — break;
550           Записывает в c значение GetChar()
537         Условие продолжения — (!IsIdentifierDelim(c))
552         Вызывает UngetChar()
553         Записывает в Token.Identifier[Length] значение 0
556         Записывает в Token.TokenType значение FBasicToken::TOKEN_Identifier
559         Записывает в Token.TokenName значение FName(Token.Identifier, FNAME_Find)
562         Если (!bNoConsts)
566           Если (Token.Matches(TEXT("true")))
568             Вызывает Token.SetConstBool(true)
569             Возвращает true
571           Иначе
571             Если (Token.Matches(TEXT("false")))
573               Вызывает Token.SetConstBool(false)
574               Возвращает true
578         Возвращает IsValid()
```

<a id="sym-1009343"></a>

## FBasicTokenParser::GetRawToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 583 · function

```
bool FBasicTokenParser::GetRawToken(FBasicToken & Token,TCHAR StopChar)
```

AST · строки 583–624

```
587 Если (!IsValid())
589   Возвращает false
593 Объявляет — TCHAR Temp[MAX_STRING_CONST_SIZE];
594 Объявляет — int32 Length=0;
595 Объявляет — TCHAR c = GetLeadingChar();
596 Цикл с условием — while( !BasicTokenParserImpl::IsEOL(c) && c != StopChar )
598   Если ( (c=='/' && PeekChar()=='/') || (c=='/' && PeekChar()=='*') )
600     Выходит из ближайшего цикла или switch — break;
602   Записывает в Temp[Length++] значение c
603   Если ( Length >= MAX_STRING_CONST_SIZE )
605     Записывает в Temp[Length] значение 0
607     Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("IdTooLong", "Identifer ({0}...) exceeds maximum length of {1}"), FText::FromString(Temp), FText::AsNumber((int32)MAX_STRING_CONST_SIZE));
608     Вызывает SetError(FErrorState::ParseError, ErrorDesc)
610   Записывает в c значение GetChar(true)
612 Вызывает UngetChar()
615 Цикл с условием — while( Length>0 && (Temp[Length-1]==' ' || Temp[Length-1]==9 ) )
617   Операция — Length--
619 Записывает в Temp[Length] значение 0
621 Вызывает Token.SetConstString(Temp)
623 Возвращает Length>0
```

<a id="sym-1009344"></a>

## FBasicTokenParser::GetRawTokenRespectingQuotes

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 627 · function

```
bool FBasicTokenParser::GetRawTokenRespectingQuotes(FBasicToken & Token,TCHAR StopChar)
```

AST · строки 627–686

```
631 Если (!IsValid())
633   Возвращает false
637 Объявляет — TCHAR Temp[MAX_STRING_CONST_SIZE];
638 Объявляет — int32 Length=0;
639 Объявляет — TCHAR c = GetLeadingChar();
641 Объявляет — bool bInQuote = false;
643 Цикл с условием — while( !BasicTokenParserImpl::IsEOL(c) && ((c != StopChar) || bInQuote) )
645   Если ( !bInQuote && ( (c=='/' && PeekChar()=='/') || (c=='/' && PeekChar()=='*') ) )
647     Выходит из ближайшего цикла или switch — break;
650   Если (c == '"')
652     Записывает в bInQuote значение !bInQuote
655   Записывает в Temp[Length++] значение c
656   Если ( Length >= MAX_STRING_CONST_SIZE )
658     Записывает в Length значение ((int32)MAX_STRING_CONST_SIZE) - 1
659     Записывает в Temp[Length] значение 0
661     Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("IdTooLong", "Identifer ({0}...) exceeds maximum length of {1}"), FText::FromString(Temp), FText::AsNumber((int32)MAX_STRING_CONST_SIZE));
662     Вызывает SetError(FErrorState::ParseError, ErrorDesc)
664     Записывает в c значение GetChar(true)
665     Выходит из ближайшего цикла или switch — break;
667   Записывает в c значение GetChar(true)
669 Вызывает UngetChar()
672 Цикл с условием — while( Length>0 && (Temp[Length-1]==' ' || Temp[Length-1]==9 ) )
674   Операция — Length--
676 Записывает в Temp[Length] значение 0
678 Если (bInQuote)
680   Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("NoClosingQuote", "Unterminated quoted string ({0})"), FText::FromString(Temp));
681   Вызывает SetError(FErrorState::ParseError, ErrorDesc)
683 Вызывает Token.SetConstString(Temp)
685 Возвращает Length>0 && IsValid()
```

<a id="sym-1009345"></a>

## FBasicTokenParser::GetIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 689 · function

```
bool FBasicTokenParser::GetIdentifier(FBasicToken & Token,bool bNoConsts)
```

AST · строки 689–703

```
691 Если (!GetToken(Token, bNoConsts))
693   Возвращает false
696 Если (Token.TokenType == FBasicToken::TOKEN_Identifier)
698   Возвращает true
701 Вызывает UngetToken(Token)
702 Возвращает false
```

<a id="sym-1009346"></a>

## FBasicTokenParser::GetSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 706 · function

```
bool FBasicTokenParser::GetSymbol(FBasicToken & Token)
```

AST · строки 706–720

```
708 Если (!GetToken(Token))
710   Возвращает false
713 Если (Token.TokenType == FBasicToken::TOKEN_Symbol)
715   Возвращает true
718 Вызывает UngetToken(Token)
719 Возвращает false
```

<a id="sym-1009347"></a>

## FBasicTokenParser::GetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 723 · function

```
bool FBasicTokenParser::GetConstInt(int32 & Result,const TCHAR * ErrorContext)
```

AST · строки 723–744

```
725 Объявляет — FBasicToken Token;
726 Если (GetToken(Token))
728   Если (Token.GetConstInt(Result))
730     Возвращает true
732   Иначе
734     Вызывает UngetToken(Token)
738 Если (ErrorContext != NULL)
740   Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("ContextualNoInt", "{0}: Missing expected integer constant"), FText::FromString(ErrorContext));
741   Вызывает SetError(FErrorState::ParseError, ErrorDesc)
743 Возвращает false
```

<a id="sym-1009348"></a>

## FBasicTokenParser::UngetToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 747 · function

```
void FBasicTokenParser::UngetToken(FBasicToken & Token)
```

AST · строки 747–751

```
749 Записывает в InputPos значение Token.StartPos
750 Записывает в InputLine значение Token.StartLine
```

<a id="sym-1009349"></a>

## FBasicTokenParser::PeekChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 754 · function

```
TCHAR FBasicTokenParser::PeekChar()
```

AST · строки 754–757

```
756 Возвращает (InputPos < InputLen) ? Input[InputPos] : 0
```

<a id="sym-1009350"></a>

## FBasicTokenParser::GetChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 760 · function

```
TCHAR FBasicTokenParser::GetChar(bool bLiteral)
```

AST · строки 760–830

```
764 Если (!IsValid())
766   Возвращает 0
769 Объявляет — int32 CommentCount = 0;
771 Записывает в PrevPos значение InputPos
772 Записывает в PrevLine значение InputLine
774 Операция — Loop: const TCHAR c = Input[InputPos++];
776 Если ( CommentCount > 0 )
779   Обновляет PrevComment операцией += с c
782 Если (c == TEXT('\n'))
784   Операция — InputLine++
786 Иначе
786   Если (!bLiteral)
788     Объявляет — const TCHAR NextChar = PeekChar();
789     Если ( c==TEXT('/') && NextChar==TEXT('*') )
791       Если ( CommentCount == 0 )
793         Вызывает ClearCachedComment()
795         Обновляет PrevComment операцией += с c
796         Обновляет PrevComment операцией += с NextChar
798       Операция — CommentCount++
799       Операция — InputPos++
800       Переходит к метке — goto Loop;
802     Иначе
802       Если ( c==TEXT('*') && NextChar==TEXT('/') )
804         Если (--CommentCount < 0)
806           Вызывает ClearCachedComment()
807           Вызывает SetError(FErrorState::ParseError, LOCTEXT("UnexpectedCommentClose", "Unexpected '*/' outside of comment"))
810         Обновляет PrevComment операцией += с Input[InputPos]
812         Операция — InputPos++
813         Переходит к метке — goto Loop;
817 Если (CommentCount > 0)
819   Если (c == 0)
821     Вызывает ClearCachedComment()
822     Вызывает SetError(FErrorState::ParseError, LOCTEXT("NoCommentClose", "No end to a comment by the end of the expression"))
824   Иначе
826     Переходит к метке — goto Loop;
829 Возвращает c
```

<a id="sym-1009351"></a>

## FBasicTokenParser::GetLeadingChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 833 · function

```
TCHAR FBasicTokenParser::GetLeadingChar()
```

AST · строки 833–899

```
837 Если (!IsValid())
839   Возвращает 0
842 Объявляет — TCHAR TrailingCommentNewline = 0;
843 Цикл — for (;;)
845   Объявляет — bool MultipleNewlines = false;
847   Объявляет — TCHAR c;
850   Тело цикла — do
852     Записывает в c значение GetChar()
855     Если (c == TrailingCommentNewline)
857       Записывает в MultipleNewlines значение true
850   Условие продолжения — (FTextChar::IsWhitespace(c))
861   Если (c != TEXT('/') || PeekChar() != TEXT('/'))
863     Возвращает c
867   Если (MultipleNewlines)
869     Вызывает ClearCachedComment()
873   Обновляет PrevComment операцией += с c
875   Тело цикла — do
877     Записывает в c значение GetChar(true)
878     Если (c == 0)
879       Возвращает c
880     Обновляет PrevComment операцией += с c
875   Условие продолжения — (!BasicTokenParserImpl::IsEOL(c))
883   Записывает в TrailingCommentNewline значение c
885   Цикл — for (;;)
887     Записывает в c значение GetChar()
888     Если (c == 0)
889       Возвращает c
890     Если (c == TrailingCommentNewline || !BasicTokenParserImpl::IsEOL(c))
892       Вызывает UngetChar()
893       Выходит из ближайшего цикла или switch — break;
896     Обновляет PrevComment операцией += с c
```

<a id="sym-1009352"></a>

## FBasicTokenParser::UngetChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 902 · function

```
void FBasicTokenParser::UngetChar()
```

AST · строки 902–906

```
904 Записывает в InputPos значение PrevPos
905 Записывает в InputLine значение PrevLine
```

<a id="sym-1009353"></a>

## FBasicTokenParser::MatchIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 909 · function

```
bool FBasicTokenParser::MatchIdentifier(FName Match)
```

AST · строки 909–924

```
911 Объявляет — FBasicToken Token;
912 Если (!GetToken(Token))
914   Возвращает false
917 Если ((Token.TokenType == FBasicToken::TOKEN_Identifier) && (Token.TokenName == Match))
919   Возвращает true
922 Вызывает UngetToken(Token)
923 Возвращает false
```

<a id="sym-1009354"></a>

## FBasicTokenParser::MatchIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 927 · function

```
bool FBasicTokenParser::MatchIdentifier(const TCHAR * Match)
```

AST · строки 927–943

```
929 Объявляет — FBasicToken Token;
930 Если (GetToken(Token))
932   Если (Token.TokenType == FBasicToken::TOKEN_Identifier && FCString::Stricmp(Token.Identifier, Match) == 0)
934     Возвращает true
936   Иначе
938     Вызывает UngetToken(Token)
942 Возвращает false
```

<a id="sym-1009355"></a>

## FBasicTokenParser::PeekIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 946 · function

```
bool FBasicTokenParser::PeekIdentifier(FName Match)
```

AST · строки 946–955

```
948 Объявляет — FBasicToken Token;
949 Если (!GetToken(Token, true))
951   Возвращает false
953 Вызывает UngetToken(Token)
954 Возвращает Token.TokenType == FBasicToken::TOKEN_Identifier && Token.TokenName == Match
```

<a id="sym-1009356"></a>

## FBasicTokenParser::PeekIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 958 · function

```
bool FBasicTokenParser::PeekIdentifier(const TCHAR * Match)
```

AST · строки 958–967

```
960 Объявляет — FBasicToken Token;
961 Если (!GetToken(Token, true))
963   Возвращает false
965 Вызывает UngetToken(Token)
966 Возвращает Token.TokenType == FBasicToken::TOKEN_Identifier && FCString::Stricmp(Token.Identifier, Match) == 0
```

<a id="sym-1009357"></a>

## FBasicTokenParser::MatchSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 970 · function

```
bool FBasicTokenParser::MatchSymbol(const TCHAR * Match)
```

AST · строки 970–987

```
972 Объявляет — FBasicToken Token;
974 Если (GetToken(Token, /*bNoConsts=*/ true))
976   Если (Token.TokenType == FBasicToken::TOKEN_Symbol && !FCString::Stricmp(Token.Identifier, Match))
978     Возвращает true
980   Иначе
982     Вызывает UngetToken(Token)
986 Возвращает false
```

<a id="sym-1009358"></a>

## FBasicTokenParser::PeekSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 990 · function

```
bool FBasicTokenParser::PeekSymbol(const TCHAR * Match)
```

AST · строки 990–1000

```
992 Объявляет — FBasicToken Token;
993 Если (!GetToken(Token, true))
995   Возвращает false
997 Вызывает UngetToken(Token)
999 Возвращает Token.TokenType == FBasicToken::TOKEN_Symbol && FCString::Stricmp(Token.Identifier, Match) == 0
```

<a id="sym-1009359"></a>

## FBasicTokenParser::RequireIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1003 · function

```
bool FBasicTokenParser::RequireIdentifier(FName Match,const TCHAR * ErrorContext)
```

AST · строки 1003–1011

```
1005 Если (!MatchIdentifier(Match))
1007   Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("MissingRequirement", "Missing '{0}' in {1}"), FText::FromName(Match), FText::FromString(ErrorContext));
1008   Вызывает SetError(FErrorState::RequireError, ErrorDesc)
1010 Возвращает IsValid()
```

<a id="sym-1009360"></a>

## FBasicTokenParser::RequireIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1014 · function

```
bool FBasicTokenParser::RequireIdentifier(const TCHAR * Match,const TCHAR * ErrorContext)
```

AST · строки 1014–1022

```
1016 Если (!MatchIdentifier(Match))
1018   Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("MissingRequirement", "Missing '{0}' in {1}"), FText::FromString(Match), FText::FromString(ErrorContext));
1019   Вызывает SetError(FErrorState::RequireError, ErrorDesc)
1021 Возвращает IsValid()
```

<a id="sym-1009361"></a>

## FBasicTokenParser::RequireSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1025 · function

```
bool FBasicTokenParser::RequireSymbol(const TCHAR * Match,const TCHAR * ErrorContext)
```

AST · строки 1025–1033

```
1027 Если (!MatchSymbol(Match))
1029   Объявляет — FText ErrorDesc = FText::Format(LOCTEXT("MissingRequirement", "Missing '{0}' in {1}"), FText::FromString(Match), FText::FromString(ErrorContext));
1030   Вызывает SetError(FErrorState::RequireError, ErrorDesc)
1032 Возвращает IsValid()
```

<a id="sym-1009362"></a>

## FBasicTokenParser::RequireSemi

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1036 · function

```
bool FBasicTokenParser::RequireSemi()
```

AST · строки 1036–1050

```
1038 Если ( !MatchSymbol(TEXT(";")) )
1040   Объявляет — FText ErrorDesc = LOCTEXT("MissingSemiColon", "Missing ';'");
1042   Объявляет — FBasicToken Token;
1043   Если ( GetToken(Token) )
1045     Записывает в ErrorDesc значение FText::Format(LOCTEXT("MissingSemiBefore", "Missing ';' before '{0}'"), FText::FromString(Token.Identifier))
1047   Вызывает SetError(FErrorState::RequireError, ErrorDesc)
1049 Возвращает IsValid()
```

<a id="sym-1009363"></a>

## FBasicTokenParser::SetError

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1053 · function

```
void FBasicTokenParser::SetError(TEnumAsByte<FErrorState::EErrorType> ErrorCode,FText Description,bool bLogFatal)
```

AST · строки 1053–1058

```
1055 Записывает в CurrentError.State значение ErrorCode
1056 Записывает в CurrentError.Description значение Description
1057 Вызывает CurrentError.Throw(bLogFatal)
```

<a id="sym-1009364"></a>

## FBasicTokenParser::GetErrorState

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1061 · function

```
const FBasicTokenParser::FErrorState & FBasicTokenParser::GetErrorState() const
```

Границы Ctags · строки 1061–1064

```
1063 Возвращает CurrentError
```

<a id="sym-1009365"></a>

## FBasicTokenParser::IsValid

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1067 · function

```
bool FBasicTokenParser::IsValid() const
```

AST · строки 1067–1070

```
1069 Возвращает (CurrentError.State == FErrorState::NoError)
```

<a id="sym-1009366"></a>

## FBasicTokenParser::ClearErrorState

Source/Editor/BlueprintGraph/Private/BasicTokenParser.cpp, строка 1073 · function

```
void FBasicTokenParser::ClearErrorState()
```

AST · строки 1073–1076

```
1075 Вызывает SetError(FErrorState::NoError, FText::GetEmpty())
```

<a id="sym-1009367"></a>

## FBasicToken::FBasicToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 25 · prototype

```
FBasicToken::FBasicToken()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009319)

<a id="sym-1009368"></a>

## FBasicToken::InitToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 33 · prototype

```
void FBasicToken::InitToken(EPropertyType InConstType=CPT_None)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009320)

Комментарий исходника

```
Resets this token, clearing any details that were previously set (allows
you to init the token to some predefined value type).

@param  InConstType	Optional param that lets you init this to some known value type.
```

<a id="sym-1009369"></a>

## FBasicToken::Clone

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 40 · prototype

```
void FBasicToken::Clone(const FBasicToken & Other)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009321)

Комментарий исходника

```
Copies the properties from another token into this one.

@param  Other		The token to copy properties from.
```

<a id="sym-1009370"></a>

## FBasicToken::Matches

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 47 · prototype

```
bool FBasicToken::Matches(const FName & Name) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009323)

Комментарий исходника

```
Determines if this token matches the specified name.
```

<a id="sym-1009371"></a>

## FBasicToken::Matches

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 50 · prototype

```
bool FBasicToken::Matches(const TCHAR * Str,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009322)

Комментарий исходника

```
Determines if this token matches the specified string.
```

<a id="sym-1009372"></a>

## FBasicToken::StartsWith

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 53 · prototype

```
bool FBasicToken::StartsWith(const TCHAR * Str,bool bCaseSensitive=false) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009324)

Комментарий исходника

```
Determines if this token has the specified string as a prefix.
```

<a id="sym-1009373"></a>

## FBasicToken::IsBool

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 56 · prototype

```
bool FBasicToken::IsBool() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009325)

Комментарий исходника

```
Determines if this token has a boolean ConstantType.
```

<a id="sym-1009374"></a>

## FBasicToken::SetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 62 · prototype

```
void FBasicToken::SetConstInt(int32 InInt)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009326)

<a id="sym-1009375"></a>

## FBasicToken::SetConstBool

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 63 · prototype

```
void FBasicToken::SetConstBool(bool InBool)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009327)

<a id="sym-1009376"></a>

## FBasicToken::SetConstDouble

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 64 · prototype

```
void FBasicToken::SetConstDouble(double InDouble)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009328)

<a id="sym-1009377"></a>

## FBasicToken::SetConstName

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 65 · prototype

```
void FBasicToken::SetConstName(FName InName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009329)

<a id="sym-1009378"></a>

## FBasicToken::SetConstString

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 66 · prototype

```
void FBasicToken::SetConstString(TCHAR * InString,int32 MaxLength=MAX_STRING_CONST_SIZE)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009330)

<a id="sym-1009379"></a>

## FBasicToken::SetGuid

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 67 · prototype

```
void FBasicToken::SetGuid(TCHAR * InString,int32 MaxLength=MAX_STRING_CONST_SIZE)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009331)

<a id="sym-1009380"></a>

## FBasicToken::GetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 80 · prototype

```
bool FBasicToken::GetConstInt(int32 & ValOut) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009333)

Комментарий исходника

```
Retrieves an int value from this token (if it is a constant 
int/byte/double/etc. type).

@param  ValOut	Will hold the integer value if this is successfully.
@return True if this represents a constant that can be converted to an integer, otherwise false (ValOut is invalid).
```

<a id="sym-1009381"></a>

## FBasicToken::GetConstantValue

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 89 · prototype

```
FString FBasicToken::GetConstantValue() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009332)

Комментарий исходника

```
If this represents a constant value, then this returns a string 
representing the value of said constant (formated according to the type).

@return A default error string if this is not a constant (or an 
        unsupported type), else a string containing the constant value.
```

<a id="sym-1009382"></a>

## FBasicTokenParser::FBasicTokenParser

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 147 · function

```
FBasicTokenParser::FBasicTokenParser()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1009383"></a>

## FBasicTokenParser::ResetParser

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 157 · prototype

```
void FBasicTokenParser::ResetParser(const TCHAR * SourceBuffer,int32 StartingLineNumber=1)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009340)

Комментарий исходника

```
Sets up this to start parsing a new expression string and resets any 
state lingering from the previous one.

@param  SourceBuffer			The expression string you wish to parse next.
@param  StartingLineNumber	The base line number to start counting from as this parses.
```

<a id="sym-1009384"></a>

## FBasicTokenParser::ClearCachedComment

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 162 · prototype

```
void FBasicTokenParser::ClearCachedComment()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009341)

Комментарий исходника

```
Clears out the most recent parsed comment.
```

<a id="sym-1009385"></a>

## FBasicTokenParser::GetToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 180 · prototype

```
bool FBasicTokenParser::GetToken(FBasicToken & Token,bool bNoConsts=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009342)

Комментарий исходника

```
Gets the next token from the input stream, advancing the variables which 
keep track of the current input position and line. 

@param  Token [out]	Receives the value of the parsed text; if Token is 
					pre-initialized, special logic is performed to attempt
					to evaluated Token in the context of that type. Useful
					for distinguishing between ambiguous symbols like enum tags.
@param  bNoConsts	Specify true to indicate that tokens representing 
					literal const values are not allowed.
@return True if a token was successfully processed, false otherwise.
```

<a id="sym-1009386"></a>

## FBasicTokenParser::GetRawToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 191 · prototype

```
bool FBasicTokenParser::GetRawToken(FBasicToken & Token,TCHAR StopChar=TCHAR ('\n'))
```

[Разбор связанной реализации](symbols-1010.md#sym-1009343)

Комментарий исходника

```
Put all text from the current position up to either EOL or the StopToken
into Token. Advances the compiler's current position.

@param  Token [out]	Will contain the text that was parsed.
@param  StopChar		Stop processing when this character is reached.

@return True if a token was successfully processed, false otherwise.
```

<a id="sym-1009387"></a>

## FBasicTokenParser::GetRawTokenRespectingQuotes

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 199 · prototype

```
bool FBasicTokenParser::GetRawTokenRespectingQuotes(FBasicToken & Token,TCHAR StopChar=TCHAR ('\n'))
```

[Разбор связанной реализации](symbols-1010.md#sym-1009344)

Комментарий исходника

```
Doesn't quit if StopChar is found inside a double-quoted string, but does 
NOT support quote escapes.

@return True if a token was successfully processed, false otherwise.
```

<a id="sym-1009388"></a>

## FBasicTokenParser::GetIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 206 · prototype

```
bool FBasicTokenParser::GetIdentifier(FBasicToken & Token,bool bNoConsts=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009345)

Комментарий исходника

```
Parse out an identifier from the expression stream.

@return True if a token was successfully processed, false otherwise.
```

<a id="sym-1009389"></a>

## FBasicTokenParser::GetSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 213 · prototype

```
bool FBasicTokenParser::GetSymbol(FBasicToken & Token)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009346)

Комментарий исходника

```
Parse out a symbol from the expression stream.

@return True if a token was successfully processed, false otherwise.
```

<a id="sym-1009390"></a>

## FBasicTokenParser::GetConstInt

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 220 · prototype

```
bool FBasicTokenParser::GetConstInt(int32 & Result,const TCHAR * ErrorContext=NULL)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009347)

Комментарий исходника

```
Parse out an int constant from the expression stream.

@return True if a int was successfully processed, false otherwise.
```

<a id="sym-1009391"></a>

## FBasicTokenParser::UngetToken

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 226 · prototype

```
void FBasicTokenParser::UngetToken(FBasicToken & Token)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009348)

Комментарий исходника

```
Rolls back the line number and moves the parsing pointer back to where 
the specified token started.
```

<a id="sym-1009392"></a>

## FBasicTokenParser::PeekChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 236 · prototype

```
TCHAR FBasicTokenParser::PeekChar()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009349)

Комментарий исходника

```
Look at a single character from the input stream and return it, or 0=end.
Has no effect on the input stream.
```

<a id="sym-1009393"></a>

## FBasicTokenParser::GetChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 241 · prototype

```
TCHAR FBasicTokenParser::GetChar(bool bLiteral=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009350)

Комментарий исходника

```
Get a single character from the input stream and return it, or 0=end.
```

<a id="sym-1009394"></a>

## FBasicTokenParser::GetLeadingChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 246 · prototype

```
TCHAR FBasicTokenParser::GetLeadingChar()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009351)

Комментарий исходника

```
Skip past all spaces, tabs, and comments in the input stream.
```

<a id="sym-1009395"></a>

## FBasicTokenParser::UngetChar

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 251 · prototype

```
void FBasicTokenParser::UngetChar()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009352)

Комментарий исходника

```
Unget the previous character retrieved with GetChar().
```

<a id="sym-1009396"></a>

## FBasicTokenParser::MatchIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 265 · prototype

```
bool FBasicTokenParser::MatchIdentifier(FName Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009353)

Комментарий исходника

```
Determines if the next token in the stream is an identifier that matches 
the specified FName  (and consumes it if it does). This is used primarily 
for checking for required symbols during parsing.

@param  Match	The name you wish to check for.
@return True if a match was consumed, false otherwise.
```

<a id="sym-1009397"></a>

## FBasicTokenParser::MatchIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 271 · prototype

```
bool FBasicTokenParser::MatchIdentifier(const TCHAR * Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009354)

Комментарий исходника

```
Determines if the next token in the stream is an identifier that matches 
the specified string (and consumes it if it does).
```

<a id="sym-1009398"></a>

## FBasicTokenParser::PeekIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 277 · prototype

```
bool FBasicTokenParser::PeekIdentifier(FName Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009355)

Комментарий исходника

```
Determines if the next token in the stream is an identifier that matches 
the specified name (does NOT consume it).
```

<a id="sym-1009399"></a>

## FBasicTokenParser::PeekIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 283 · prototype

```
bool FBasicTokenParser::PeekIdentifier(const TCHAR * Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009356)

Комментарий исходника

```
Determines if the next token in the stream is an identifier that matches 
the specified string (does NOT consume it).
```

<a id="sym-1009400"></a>

## FBasicTokenParser::MatchSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 289 · prototype

```
bool FBasicTokenParser::MatchSymbol(const TCHAR * Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009357)

Комментарий исходника

```
Determines if the next token in the stream is a symbol that matches 
the specified string (and consumes it if it does).
```

<a id="sym-1009401"></a>

## FBasicTokenParser::PeekSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 295 · prototype

```
bool FBasicTokenParser::PeekSymbol(const TCHAR * Match)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009358)

Комментарий исходника

```
Determines if the next token in the stream is a symbol that matches 
the specified string (does NOT consume it).
```

<a id="sym-1009402"></a>

## FBasicTokenParser::RequireIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 305 · prototype

```
bool FBasicTokenParser::RequireIdentifier(FName Match,const TCHAR * ErrorContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009359)

Комментарий исходника

```
Ensures that the next token in the stream is an identifier that matches 
the specified name (and errors out if it isn't).
```

<a id="sym-1009403"></a>

## FBasicTokenParser::RequireIdentifier

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 311 · prototype

```
bool FBasicTokenParser::RequireIdentifier(const TCHAR * Match,const TCHAR * ErrorContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009360)

Комментарий исходника

```
Ensures that the next token in the stream is an identifier that matches 
the specified string (and errors out if it isn't).
```

<a id="sym-1009404"></a>

## FBasicTokenParser::RequireSymbol

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 317 · prototype

```
bool FBasicTokenParser::RequireSymbol(const TCHAR * Match,const TCHAR * ErrorContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009361)

Комментарий исходника

```
Ensures that the next token in the stream is a symbol that matches 
the specified string (and errors out if it isn't).
```

<a id="sym-1009405"></a>

## FBasicTokenParser::RequireSemi

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 323 · prototype

```
bool FBasicTokenParser::RequireSemi()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009362)

Комментарий исходника

```
Ensures that the next token in the stream is a semi-colon character (and 
errors out if it isn't).
```

<a id="sym-1009406"></a>

## FBasicTokenParser::IsValid

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 333 · prototype

```
bool FBasicTokenParser::IsValid() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009365)

Комментарий исходника

```
Checks to see if an error has been caught by the internal error state.
```

<a id="sym-1009407"></a>

## FBasicTokenParser::FErrorState::FErrorState

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 347 · function

```
FBasicTokenParser::FErrorState::FErrorState()
```

AST · строки 347–349

```
348 Инициализирует — : State(NoError)
349 Пустое тело функции.
```

<a id="sym-1009408"></a>

## FBasicTokenParser::FErrorState::Throw

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 352 · prototype

```
void FBasicTokenParser::FErrorState::Throw(bool bLogFatal) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009334)

Комментарий исходника

```
Will take the current error and logs it, optionally fatally
```

<a id="sym-1009409"></a>

## FBasicTokenParser::GetErrorState

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 366 · prototype

```
const FErrorState & FBasicTokenParser::GetErrorState() const
```

Комментарий исходника

```
Retrieves the parser's internal error state (so that users can interpret 
what might have gone wrong while tokenizing).
```

<a id="sym-1009410"></a>

## FBasicTokenParser::SetError

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 381 · prototype

```
void FBasicTokenParser::SetError(TEnumAsByte<FErrorState::EErrorType> ErrorCode,FText Description,bool bLogFatal=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009363)

Комментарий исходника

```
Takes the provided error and throws it (if the ErrorCode isn't 
FErrorState::NoError). 

@param  ErrorCode	Should match up with FErrorState::EErrorType, but is
					meant to be extensible by subclasses (so it could be 
					out of that range).
@param  Description	A detailed localized string, describing what exactly 
					went wrong (meant to be user facing).
@param  bLogFatal	Optional param where you can make a fatal log along 
					with the thrown error (in case error handling is turned off).
```

<a id="sym-1009411"></a>

## FBasicTokenParser::ClearErrorState

Source/Editor/BlueprintGraph/Private/BasicTokenParser.h, строка 386 · prototype

```
void FBasicTokenParser::ClearErrorState()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009366)

Комментарий исходника

```
Resets the internal error state, such that the parser can continue on.
```

<a id="sym-1009412"></a>

## FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 120 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner(UEdGraph * MacroGraph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009419)

Комментарий исходника

```
Constructs a UK2Node_MacroInstance spawner. Evolved from 
FK2ActionMenuBuilder::AttachMacroGraphAction(). Sets up the spawner to 
set spawned nodes with the supplied macro.

@param  MacroGraph	The macro you want spawned nodes referencing.
@return A new node-spawner, setup to spawn a UK2Node_MacroInstance.
```

<a id="sym-1009413"></a>

## FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 129 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner(UFunction * InterfaceFunction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009421)

Комментарий исходника

```
Constructs a UK2Node_Message spawner. Sets up the spawner to set 
spawned nodes with the supplied function.

@param  InterfaceFunction	The function you want spawned nodes referencing.
@return A new node-spawner, setup to spawn a UK2Node_Message.
```

<a id="sym-1009414"></a>

## FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 141 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009423)

Комментарий исходника

```
Constructs a UEdGraphNode_Comment spawner. Since UEdGraphNode_Comment is
not a UK2Node then we can't have it create a spawner for itself (using 
UK2Node's GetMenuActions() method).

@param  DocNodeType	The node class type that you want the spawner to be responsible for.

@return A new node-spawner, setup to spawn a UEdGraphNode_Comment.
```

<a id="sym-1009415"></a>

## FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 148 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009425)

Комментарий исходника

```
@return
```

<a id="sym-1009416"></a>

## FBlueprintNodeSpawnerFactory::MakeAssignDelegateNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 157 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeAssignDelegateNodeSpawner(FMulticastDelegateProperty * DelegateProperty)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009427)

Комментарий исходника

```
Constructs a delegate binding node along with a connected event that is  
triggered from the specified delegate.

@param  DelegateProperty	The delegate the spawner will bind to.
@return A new node-spawner, setup to spawn a UK2Node_AssignDelegate.
```

<a id="sym-1009417"></a>

## FBlueprintNodeSpawnerFactory::MakeComponentBoundEventSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 165 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeComponentBoundEventSpawner(FMulticastDelegateProperty * DelegateProperty)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009428)

Комментарий исходника

```
@param  DelegateProperty	
@return
```

<a id="sym-1009418"></a>

## FBlueprintNodeSpawnerFactory::MakeActorBoundEventSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 173 · prototype

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeActorBoundEventSpawner(FMulticastDelegateProperty * DelegateProperty)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009429)

Комментарий исходника

```
@param  DelegateProperty	
@return
```

<a id="sym-1009419"></a>

## FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 177 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner(UEdGraph * MacroGraph)
```

AST · строки 177–198

```
179 Вызывает check(MacroGraph != nullptr)
180 Вызывает check(MacroGraph->GetSchema()->GetGraphType(MacroGraph) == GT_Macro)
182 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_MacroInstance::StaticClass());
183 Вызывает check(NodeSpawner != nullptr)
185 Объявляет — auto CustomizeMacroNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<UEdGraph> InMacroGraph) { UK2Node_MacroInstance* MacroNode = CastChecked<UK2Node_MacroInstance>(NewNode); if (InMacroGraph.IsValid()) { MacroNode->SetMacroGraph(InMacroGraph.Get()); } };
194 Объявляет — TWeakObjectPtr<UEdGraph> GraphPtr = MacroGraph;
195 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeMacroNodeLambda, GraphPtr)
197 Возвращает NodeSpawner
```

<a id="sym-1009420"></a>

## FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner::__anond5e9c9b40102

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 186 · function

```
FBlueprintNodeSpawnerFactory::MakeMacroNodeSpawner::__anond5e9c9b40102(UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<UEdGraph> InMacroGraph)
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — []
187 Объявляет — UK2Node_MacroInstance* MacroNode = CastChecked<UK2Node_MacroInstance>(NewNode);
188 Если (InMacroGraph.IsValid())
190   Вызывает MacroNode->SetMacroGraph(InMacroGraph.Get())
```

<a id="sym-1009421"></a>

## FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 201 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner(UFunction * InterfaceFunction)
```

AST · строки 201–218

```
203 Вызывает check(InterfaceFunction != nullptr)
204 Вызывает check(FKismetEditorUtilities::IsClassABlueprintInterface(CastChecked<UClass>(InterfaceFunction->GetOuter())))
206 Объявляет — UBlueprintFunctionNodeSpawner* NodeSpawner = UBlueprintFunctionNodeSpawner::Create(UK2Node_Message::StaticClass(), InterfaceFunction);
207 Вызывает check(NodeSpawner != nullptr)
209 Объявляет — auto SetNodeFunctionLambda = [](UEdGraphNode* NewNode, FFieldVariant FuncField) { UK2Node_Message* MessageNode = CastChecked<UK2Node_Message>(NewNode); MessageNode->FunctionReference.SetFromField<UFunction>(FuncField.Get<UField>(), /*bIsConsideredSelfContext =*/false); };
214 Записывает в NodeSpawner->SetNodeFieldDelegate значение UBlueprintFunctionNodeSpawner::FSetNodeFieldDelegate::CreateStatic(SetNodeFunctionLambda)
216 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение FText::Format(LOCTEXT("MessageNodeMenuName", "{0} (Message)"), NodeSpawner->DefaultMenuSignature.MenuName)
217 Возвращает NodeSpawner
```

<a id="sym-1009422"></a>

## FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner::__anond5e9c9b40202

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 210 · function

```
FBlueprintNodeSpawnerFactory::MakeMessageNodeSpawner::__anond5e9c9b40202(UEdGraphNode* NewNode, FFieldVariant FuncField)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — []
211 Объявляет — UK2Node_Message* MessageNode = CastChecked<UK2Node_Message>(NewNode);
212 Вызывает MessageNode->FunctionReference.SetFromField<UFunction>(FuncField.Get<UField>(), /*bIsConsideredSelfContext =*/false)
```

<a id="sym-1009423"></a>

## FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 222 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner()
```

AST · строки 222–250

```
224 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(DocNodeType::StaticClass());
225 Вызывает check(NodeSpawner != nullptr)
227 Объявляет — auto CustomizeMessageNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode) { DocNodeType* DocNode = CastChecked<DocNodeType>(NewNode); UEdGraph* OuterGraph = NewNode->GetGraph(); check(OuterGraph != nullptr); UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(OuterGraph); check(Blueprint != nullptr); const float OldNodePosX = static_cast<float>(NewNode->NodePosX); const float OldNodePosY = static_cast<float>(NewNode->NodePosY); const float OldHalfHeight = NewNode->NodeHeight / 2.f; const float OldHalfWidth = NewNode->NodeWidth / 2.f; static const float DocNodePadding = 50.0f; FSlateRect Bounds(OldNodePosX - OldHalfWidth, OldNodePosY - OldHalfHeight, OldNodePosX + OldHalfWidth, OldNodePosY + OldHalfHeight); FKismetEditorUtilities::GetBoundsForSelectedNodes(Blueprint, Bounds, DocNodePadding); DocNode->SetBounds(Bounds); };
247 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeMessageNodeLambda)
249 Возвращает NodeSpawner
```

<a id="sym-1009424"></a>

## FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner::__anond5e9c9b40302

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 228 · function

```
FBlueprintNodeSpawnerFactory::MakeDocumentationNodeSpawner::__anond5e9c9b40302(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 228–245

```
227 Захват лямбды — []
229 Объявляет — DocNodeType* DocNode = CastChecked<DocNodeType>(NewNode);
231 Объявляет — UEdGraph* OuterGraph = NewNode->GetGraph();
232 Вызывает check(OuterGraph != nullptr)
233 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(OuterGraph);
234 Вызывает check(Blueprint != nullptr)
236 Объявляет — const float OldNodePosX = static_cast<float>(NewNode->NodePosX);
237 Объявляет — const float OldNodePosY = static_cast<float>(NewNode->NodePosY);
238 Объявляет — const float OldHalfHeight = NewNode->NodeHeight / 2.f;
239 Объявляет — const float OldHalfWidth = NewNode->NodeWidth / 2.f;
241 Объявляет — static const float DocNodePadding = 50.0f;
242 Объявляет — FSlateRect Bounds(OldNodePosX - OldHalfWidth, OldNodePosY - OldHalfHeight, OldNodePosX + OldHalfWidth, OldNodePosY + OldHalfHeight);
243 Вызывает FKismetEditorUtilities::GetBoundsForSelectedNodes(Blueprint, Bounds, DocNodePadding)
244 Вызывает DocNode->SetBounds(Bounds)
```

<a id="sym-1009425"></a>

## FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 253 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner()
```

AST · строки 253–272

```
255 Объявляет — UBlueprintNodeSpawner* NodeSpawner = MakeDocumentationNodeSpawner<UEdGraphNode_Comment>();
256 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение LOCTEXT("AddCommentActionMenuName", "Add Comment...")
258 Объявляет — auto OverrideMenuNameLambda = [](FBlueprintActionContext const& Context, IBlueprintNodeBinder::FBindingSet const& /*Bindings*/, FBlueprintActionUiSpec* UiSpecOut) { for (UBlueprint* Blueprint : Context.Blueprints) { if (FKismetEditorUtilities::GetNumberOfSelectedNodes(Blueprint) > 0) { UiSpecOut->MenuName = LOCTEXT("AddCommentFromSelectionMenuName", "Add Comment to Selection"); break; } } };
269 Записывает в NodeSpawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(OverrideMenuNameLambda)
271 Возвращает NodeSpawner
```

<a id="sym-1009426"></a>

## FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner::__anond5e9c9b40402

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 259 · function

```
FBlueprintNodeSpawnerFactory::MakeCommentNodeSpawner::__anond5e9c9b40402(FBlueprintActionContext const& Context, IBlueprintNodeBinder::FBindingSet const& , FBlueprintActionUiSpec* UiSpecOut)
```

Лямбда AST · строки 259–268

```
258 Захват лямбды — []
260 Перебор — for (UBlueprint* Blueprint : Context.Blueprints)
262   Если (FKismetEditorUtilities::GetNumberOfSelectedNodes(Blueprint) > 0)
264     Записывает в UiSpecOut->MenuName значение LOCTEXT("AddCommentFromSelectionMenuName", "Add Comment to Selection")
265     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1009427"></a>

## FBlueprintNodeSpawnerFactory::MakeAssignDelegateNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 275 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeAssignDelegateNodeSpawner(FMulticastDelegateProperty * DelegateProperty)
```

AST · строки 275–280

```
279 Возвращает UBlueprintDelegateNodeSpawner::Create(UK2Node_AssignDelegate::StaticClass(), DelegateProperty)
```

<a id="sym-1009428"></a>

## FBlueprintNodeSpawnerFactory::MakeComponentBoundEventSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 283 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeComponentBoundEventSpawner(FMulticastDelegateProperty * DelegateProperty)
```

AST · строки 283–286

```
285 Возвращает UBlueprintBoundEventNodeSpawner::Create(UK2Node_ComponentBoundEvent::StaticClass(), DelegateProperty)
```

<a id="sym-1009429"></a>

## FBlueprintNodeSpawnerFactory::MakeActorBoundEventSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 289 · function

```
UBlueprintNodeSpawner * FBlueprintNodeSpawnerFactory::MakeActorBoundEventSpawner(FMulticastDelegateProperty * DelegateProperty)
```

AST · строки 289–292

```
291 Возвращает UBlueprintBoundEventNodeSpawner::Create(UK2Node_ActorBoundEvent::StaticClass(), DelegateProperty)
```

<a id="sym-1009430"></a>

## BlueprintActionDatabaseImpl::IsPropertyBlueprintVisible

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 310 · prototype

```
bool BlueprintActionDatabaseImpl::IsPropertyBlueprintVisible(FProperty const * const Property)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009456)

Комментарий исходника

```
Mimics UEdGraphSchema_K2::CanUserKismetAccessVariable(); however, this 
omits the filtering that CanUserKismetAccessVariable() does (saves that 
for later with FBlueprintActionFilter).

@param  Property		The property you want to check.
@return True if the property can be seen from a blueprint.
```

<a id="sym-1009431"></a>

## BlueprintActionDatabaseImpl::IsBlueprintInterfaceFunction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 319 · prototype

```
bool BlueprintActionDatabaseImpl::IsBlueprintInterfaceFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009457)

Комментарий исходника

```
Checks to see if the specified function is a blueprint owned function
that was inherited from an implemented interface.

@param  Function	 The function to check.
@return True if the function is owned by a blueprint, and some (implemented) interface has a matching function name.
```

<a id="sym-1009432"></a>

## BlueprintActionDatabaseImpl::IsInheritedBlueprintFunction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 328 · prototype

```
bool BlueprintActionDatabaseImpl::IsInheritedBlueprintFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009458)

Комментарий исходника

```
Checks to see if the specified function is a blueprint owned function
that was inherited from the blueprint's parent.

@param  Function	 The function to check.
@return True if the function is owned by a blueprint, and some parent has a matching function name.
```

<a id="sym-1009433"></a>

## BlueprintActionDatabaseImpl::GetClassMemberActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 338 · prototype

```
void BlueprintActionDatabaseImpl::GetClassMemberActions(UClass * const Class,FActionList & ActionListOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009459)

Комментарий исходника

```
Retrieves all the actions pertaining to a class and its fields (functions,
variables, delegates, etc.). Actions that are conceptually owned by the 
class.

@param  Class			The class you want actions for.
@param  ActionListOut	The array you want filled with the requested actions.
```

<a id="sym-1009434"></a>

## BlueprintActionDatabaseImpl::AddClassFunctionActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 354 · prototype

```
void BlueprintActionDatabaseImpl::AddClassFunctionActions(UClass const * const Class,FActionList & ActionListOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009460)

Комментарий исходника

```
Loops over all of the class's functions and creates a node-spawners for
any that are viable for blueprint use. Evolved from 
FK2ActionMenuBuilder::GetFuncNodesForClass(), plus a series of other
FK2ActionMenuBuilder methods (GetAllInterfaceMessageActions,
GetEventsForBlueprint, etc). 

Ideally, any node that is constructed from a UFunction should go in here 
(so we only ever loop through the class's functions once). We handle
UK2Node_CallFunction alongside UK2Node_Event.

@param  Class			The class whose functions you want node-spawners for.
@param  ActionListOut	The list you want populated with the new spawners.
```

<a id="sym-1009435"></a>

## BlueprintActionDatabaseImpl::AddClassPropertyActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 364 · prototype

```
void BlueprintActionDatabaseImpl::AddClassPropertyActions(UClass const * const Class,FActionList & ActionListOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009461)

Комментарий исходника

```
Loops over all of the class's properties and creates node-spawners for 
any that are viable for blueprint use. Evolved from certain parts of 
FK2ActionMenuBuilder::GetAllActionsForClass().

@param  Class			The class whose properties you want node-spawners for.
@param  ActionListOut	The list you want populated with the new spawners.
```

<a id="sym-1009436"></a>

## BlueprintActionDatabaseImpl::AddClassDataObjectActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 373 · prototype

```
void BlueprintActionDatabaseImpl::AddClassDataObjectActions(UClass const * const Class,FActionList & ActionListOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009462)

Комментарий исходника

```
Loops over all of the class's data object's properties and creates node-spawners for
any that are viable for blueprint use.

@param  Class			The class whose properties you want node-spawners for.
@param  ActionListOut	The list you want populated with the new spawners.
```

<a id="sym-1009437"></a>

## BlueprintActionDatabaseImpl::AddClassCastActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 383 · prototype

```
void BlueprintActionDatabaseImpl::AddClassCastActions(UClass * const Class,FActionList & ActionListOut)
```

Комментарий исходника

```
Evolved from FClassDynamicCastHelper::GetClassDynamicCastNodes(). If the
specified class is a viable blueprint variable type, then two cast nodes
are added for it (UK2Node_DynamicCast, and UK2Node_ClassDynamicCast).

@param  Class			The class who you want cast nodes for (they cast to this class).
@param  ActionListOut	The list you want populated with the new spawners.
```

<a id="sym-1009438"></a>

## BlueprintActionDatabaseImpl::AddBlueprintGraphActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 393 · prototype

```
void BlueprintActionDatabaseImpl::AddBlueprintGraphActions(UBlueprint const * const Blueprint,FActionList & ActionListOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009465)

Комментарий исходника

```
If the associated class is a blueprint generated class, then this will
loop over the blueprint's graphs and create any node-spawners associated
with those graphs (like UK2Node_MacroInstance spawners for macro graphs).

@param  Blueprint		The blueprint which you want graph associated node-spawners for.
@param  ActionListOut	The list you want populated with new spawners.
```

<a id="sym-1009439"></a>

## BlueprintActionDatabaseImpl::GetNodeSpecificActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 404 · prototype

```
void BlueprintActionDatabaseImpl::GetNodeSpecificActions(TSubclassOf<UEdGraphNode const> const NodeClass,FBlueprintActionDatabaseRegistrar & Registrar)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009468)

Комментарий исходника

```
Emulates UEdGraphSchema::GetGraphContextActions(). If the supplied class  
is a node type, then it will query the node's CDO for any actions it 
wishes to add. This helps us keep the code in this file paired down, and 
makes it easily extensible for new node types.

@param  NodeClass		The class which you want node-spawners for.
@param  ActionListOut	The list you want populated with new spawners.
```

<a id="sym-1009440"></a>

## BlueprintActionDatabaseImpl::OnBlueprintChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 413 · prototype

```
void BlueprintActionDatabaseImpl::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009469)

Комментарий исходника

```
Callback to refresh the database when a blueprint has been altered 
(clears the database entries for the blueprint's classes and recreates 
them... a property/function could have been added/removed).

@param  InBlueprint	The blueprint that has been altered.
```

<a id="sym-1009441"></a>

## BlueprintActionDatabaseImpl::OnAssetLoaded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 421 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetLoaded(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009470)

Комментарий исходника

```
Callback to refresh the database when a new object has just been loaded 
(to catch blueprint classes that weren't in the initial set, etc.) 

@param  NewObject	The object that was just loaded.
```

<a id="sym-1009442"></a>

## BlueprintActionDatabaseImpl::OnAssetAdded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 429 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetAdded(FAssetData const & NewAssetInfo)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009471)

Комментарий исходника

```
Callback to refresh the database when a new object has just been created 
(to catch new blueprint classes that weren't in the initial set, etc.) 

@param  NewAssetInfo	Data regarding the newly added asset.
```

<a id="sym-1009443"></a>

## BlueprintActionDatabaseImpl::OnAssetsPendingDelete

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 438 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009472)

Комментарий исходника

```
Callback to clear out object references so that a object can be deleted 
without resistance from the actions cached here. Objects passed here
won't necessarily be deleted (the user could still choose to cancel).

@param  ObjectsForDelete	A list of objects that MIGHT be deleted.
```

<a id="sym-1009444"></a>

## BlueprintActionDatabaseImpl::OnAssetRemoved

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 446 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetRemoved(FAssetData const & AssetInfo)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009473)

Комментарий исходника

```
Callback to refresh the database when an object has been deleted (to  
clear any related entries that were stored in the database) 

@param  AssetInfo	Data regarding the freshly removed asset.
```

<a id="sym-1009445"></a>

## BlueprintActionDatabaseImpl::OnAssetRemoved

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 454 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetRemoved(UObject * AssetObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009474)

Комментарий исходника

```
Callback to refresh the database when an object has been deleted/unloaded
(to clear any related entries that were stored in the database) 

@param  AssetObject	The object being removed/deleted/unloaded.
```

<a id="sym-1009446"></a>

## BlueprintActionDatabaseImpl::OnBlueprintUnloaded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 462 · prototype

```
void BlueprintActionDatabaseImpl::OnBlueprintUnloaded(UBlueprint * BlueprintObj)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009475)

Комментарий исходника

```
Callback to refresh the database when a blueprint has been unloaded
(to clear any related entries that were stored in the database) 

@param  BlueprintObj	The blueprint being unloaded.
```

<a id="sym-1009447"></a>

## BlueprintActionDatabaseImpl::OnAssetRenamed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 470 · prototype

```
void BlueprintActionDatabaseImpl::OnAssetRenamed(FAssetData const & AssetInfo,const FString & InOldName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009476)

Комментарий исходника

```
Callback to refresh the database when an object has been renamed (to clear 
any related classes that were stored in the database under the old name) 

@param  AssetInfo	Data regarding the freshly removed asset.
```

<a id="sym-1009448"></a>

## BlueprintActionDatabaseImpl::OnWorldAdded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 477 · prototype

```
void BlueprintActionDatabaseImpl::OnWorldAdded(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009477)

Комментарий исходника

```
Callback to refresh/add all level blueprints owned by this world to the database

@param  NewWorld		The world that was added.
```

<a id="sym-1009449"></a>

## BlueprintActionDatabaseImpl::OnWorldDestroyed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 484 · prototype

```
void BlueprintActionDatabaseImpl::OnWorldDestroyed(UWorld * DestroyedWorld)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009478)

Комментарий исходника

```
Callback to clear all levels from the database when a world is destroyed 

@param  DestroyedWorld	The world that was destroyed
```

<a id="sym-1009450"></a>

## BlueprintActionDatabaseImpl::OnRefreshLevelScripts

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 491 · prototype

```
void BlueprintActionDatabaseImpl::OnRefreshLevelScripts(UWorld * World)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009479)

Комментарий исходника

```
Callback to re-evaluate all level blueprints owned by the world when the layout has changed

@param  World			The owner of the level and the world to be re-evaluated.
```

<a id="sym-1009451"></a>

## BlueprintActionDatabaseImpl::IsObjectValidForDatabase

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 499 · prototype

```
bool BlueprintActionDatabaseImpl::IsObjectValidForDatabase(UObject const * Object)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009480)

Комментарий исходника

```
Returns TRUE if the Object is valid for the database

@param Object		Object to check for validity
@return				TRUE if the Blueprint is valid for the database
```

<a id="sym-1009452"></a>

## BlueprintActionDatabaseImpl::OnModulesChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 504 · prototype

```
void BlueprintActionDatabaseImpl::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009454)

Комментарий исходника

```
Refreshes database after a module is loaded or unloaded.
```

<a id="sym-1009453"></a>

## BlueprintActionDatabaseImpl::OnReloadComplete

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 509 · prototype

```
void BlueprintActionDatabaseImpl::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009455)

Комментарий исходника

```
Refreshes database after project was hot-reloaded.
```

<a id="sym-1009454"></a>

## BlueprintActionDatabaseImpl::OnModulesChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 539 · function

```
void BlueprintActionDatabaseImpl::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

AST · строки 539–569

```
541 Выбор ветви — switch (InModuleChangeReason)
543   Ветка EModuleChangeReason::ModuleLoaded
545     Если (!LoadedModules.Contains(InModuleName))
547       Вызывает PendingModules.Add(InModuleName)
549     Выходит из ближайшего цикла или switch — break;
551   Ветка EModuleChangeReason::ModuleUnloaded
553     Если (!PendingModules.Remove(InModuleName))
556       Если (LoadedModules.Remove(InModuleName))
558         Записывает в bRefreshAllRequested значение true
563     Вызывает checkf(!LoadedModules.Contains(InModuleName), TEXT("Module %s was unloaded, but wasn't unregistered from the Blueprint action database."), *InModuleName.ToString())
564     Выходит из ближайшего цикла или switch — break;
566   Ветка default
567     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1009455"></a>

## BlueprintActionDatabaseImpl::OnReloadComplete

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 572 · function

```
void BlueprintActionDatabaseImpl::OnReloadComplete(EReloadCompleteReason Reason)
```

Выполняет присваивание BlueprintActionDatabaseImpl::bRefreshAllRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–575

```
574 Записывает в BlueprintActionDatabaseImpl::bRefreshAllRequested значение true
```

<a id="sym-1009456"></a>

## BlueprintActionDatabaseImpl::IsPropertyBlueprintVisible

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 578 · function

```
bool BlueprintActionDatabaseImpl::IsPropertyBlueprintVisible(FProperty const * const Property)
```

AST · строки 578–592

```
580 Объявляет — bool const bIsAccessible = Property->HasAllPropertyFlags(CPF_BlueprintVisible);
582 Объявляет — bool const bIsDelegate = Property->IsA(FMulticastDelegateProperty::StaticClass());
583 Объявляет — bool const bIsAssignableOrCallable = Property->HasAnyPropertyFlags(CPF_BlueprintAssignable | CPF_BlueprintCallable);
585 Объявляет — bool bVisible = !Property->HasAnyPropertyFlags(CPF_Parm) && (bIsAccessible || (bIsDelegate && bIsAssignableOrCallable));
586 Если (bVisible)
588   Записывает в bVisible значение FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(Property->GetOwnerStruct(), Property->GetFName())
591 Возвращает bVisible
```

<a id="sym-1009457"></a>

## BlueprintActionDatabaseImpl::IsBlueprintInterfaceFunction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 595 · function

```
bool BlueprintActionDatabaseImpl::IsBlueprintInterfaceFunction(const UFunction * Function)
```

AST · строки 595–617

```
597 Объявляет — bool bIsBpInterfaceFunc = false;
598 Если (UClass* FuncClass = Function->GetOwnerClass())
600   Если (UBlueprint* BpOuter = Cast<UBlueprint>(FuncClass->ClassGeneratedBy))
602     Объявляет — FName FuncName = Function->GetFName();
604     Цикл — for (int32 InterfaceIndex = 0; (InterfaceIndex < BpOuter->ImplementedInterfaces.Num()) && !bIsBpInterfaceFunc; ++InterfaceIndex)
606       Объявляет — FBPInterfaceDescription& InterfaceDesc = BpOuter->ImplementedInterfaces[InterfaceIndex];
607       Если (!InterfaceDesc.Interface)
609         Переходит к следующей итерации — continue;
612       Записывает в bIsBpInterfaceFunc значение (InterfaceDesc.Interface->FindFunctionByName(FuncName) != nullptr)
616 Возвращает bIsBpInterfaceFunc
```

<a id="sym-1009458"></a>

## BlueprintActionDatabaseImpl::IsInheritedBlueprintFunction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 620 · function

```
bool BlueprintActionDatabaseImpl::IsInheritedBlueprintFunction(const UFunction * Function)
```

AST · строки 620–635

```
622 Объявляет — bool bIsBpInheritedFunc = false;
623 Если (UClass* FuncClass = Function->GetOwnerClass())
625   Если (UBlueprint* BpOwner = Cast<UBlueprint>(FuncClass->ClassGeneratedBy))
627     Объявляет — FName FuncName = Function->GetFName();
628     Если (UClass* ParentClass = BpOwner->ParentClass)
630       Записывает в bIsBpInheritedFunc значение (ParentClass->FindFunctionByName(FuncName, EIncludeSuperFlag::IncludeSuper) != nullptr)
634 Возвращает bIsBpInheritedFunc
```

<a id="sym-1009459"></a>

## BlueprintActionDatabaseImpl::GetClassMemberActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 638 · function

```
void BlueprintActionDatabaseImpl::GetClassMemberActions(UClass * const Class,FActionList & ActionListOut)
```

AST · строки 638–651

```
643 Вызывает AddClassFunctionActions(Class, ActionListOut)
644 Вызывает AddClassPropertyActions(Class, ActionListOut)
645 Вызывает AddClassDataObjectActions(Class, ActionListOut)
650 Вызывает AddClassCastActions(Class, ActionListOut)
```

<a id="sym-1009460"></a>

## BlueprintActionDatabaseImpl::AddClassFunctionActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 654 · function

```
void BlueprintActionDatabaseImpl::AddClassFunctionActions(UClass const * const Class,FActionList & ActionListOut)
```

AST · строки 654–720

```
656 Объявляет — using namespace FBlueprintNodeSpawnerFactory;
657 Вызывает check(Class != nullptr)
661 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::ExcludeSuper); FunctionIt; ++FunctionIt)
663   Объявляет — UFunction* Function = *FunctionIt;
665   Объявляет — bool const bIsInheritedFunction = BlueprintActionDatabaseImpl::IsInheritedBlueprintFunction(Function);
666   Если (bIsInheritedFunction)
670     Переходит к следующей итерации — continue;
674   Если (!FBlueprintActionDatabase::IsFunctionAllowed(Function, FBlueprintActionDatabase::EPermissionsContext::Node))
676     Переходит к следующей итерации — continue;
679   Объявляет — bool const bIsBpInterfaceFunc = BlueprintActionDatabaseImpl::IsBlueprintInterfaceFunction(Function);
680   Если (UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(Function) && !bIsBpInterfaceFunc)
682     Если (UBlueprintEventNodeSpawner* NodeSpawner = UBlueprintEventNodeSpawner::Create(Function))
684       Вызывает ActionListOut.Add(NodeSpawner)
691   Объявляет — const bool bIsRegisteredPromotionFunc = TypePromoDebug::IsTypePromoEnabled() && FTypePromotion::IsFunctionPromotionReady(Function) && FTypePromotion::IsOperatorSpawnerRegistered(Function);
696   Если (UEdGraphSchema_K2::CanUserKismetCallFunction(Function))
702     Объявляет — UBlueprintFunctionNodeSpawner* FuncSpawner = UBlueprintFunctionNodeSpawner::Create(Function);
706     Если (!bIsRegisteredPromotionFunc)
708       Вызывает ActionListOut.Add(FuncSpawner)
713     Если (FKismetEditorUtilities::IsClassABlueprintInterface(Class) && !Class->GetBoolMetaData(TEXT("CannotGenerateMessageNodes")))
716       Вызывает ActionListOut.Add(MakeMessageNodeSpawner(Function))
```

<a id="sym-1009461"></a>

## BlueprintActionDatabaseImpl::AddClassPropertyActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 723 · function

```
void BlueprintActionDatabaseImpl::AddClassPropertyActions(UClass const * const Class,FActionList & ActionListOut)
```

AST · строки 723–781

```
725 Объявляет — using namespace FBlueprintNodeSpawnerFactory;
727 Объявляет — bool const bIsComponent = Class->IsChildOf<UActorComponent>();
728 Объявляет — bool const bIsActorClass = Class->IsChildOf<AActor>();
732 Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
734   Объявляет — FProperty* Property = *PropertyIt;
735   Если (!IsPropertyBlueprintVisible(Property))
737     Переходит к следующей итерации — continue;
740   Объявляет — bool const bIsDelegate = Property->IsA(FMulticastDelegateProperty::StaticClass());
741   Если (bIsDelegate)
743     Объявляет — FMulticastDelegateProperty* DelegateProperty = CastFieldChecked<FMulticastDelegateProperty>(Property);
744     Если (DelegateProperty->HasAnyPropertyFlags(CPF_BlueprintAssignable))
746       Объявляет — UBlueprintNodeSpawner* AddSpawner = UBlueprintDelegateNodeSpawner::Create(UK2Node_AddDelegate::StaticClass(), DelegateProperty);
747       Вызывает ActionListOut.Add(AddSpawner)
749       Объявляет — UBlueprintNodeSpawner* AssignSpawner = MakeAssignDelegateNodeSpawner(DelegateProperty);
750       Вызывает ActionListOut.Add(AssignSpawner)
753     Если (DelegateProperty->HasAnyPropertyFlags(CPF_BlueprintCallable))
755       Объявляет — UBlueprintNodeSpawner* CallSpawner = UBlueprintDelegateNodeSpawner::Create(UK2Node_CallDelegate::StaticClass(), DelegateProperty);
756       Вызывает ActionListOut.Add(CallSpawner)
759     Объявляет — UBlueprintNodeSpawner* RemoveSpawner = UBlueprintDelegateNodeSpawner::Create(UK2Node_RemoveDelegate::StaticClass(), DelegateProperty);
760     Вызывает ActionListOut.Add(RemoveSpawner)
761     Объявляет — UBlueprintNodeSpawner* ClearSpawner = UBlueprintDelegateNodeSpawner::Create(UK2Node_ClearDelegate::StaticClass(), DelegateProperty);
762     Вызывает ActionListOut.Add(ClearSpawner)
764     Если (bIsComponent)
766       Вызывает ActionListOut.Add(MakeComponentBoundEventSpawner(DelegateProperty))
768     Иначе
768       Если (bIsActorClass)
770         Вызывает ActionListOut.Add(MakeActorBoundEventSpawner(DelegateProperty))
773   Иначе
775     Объявляет — UBlueprintVariableNodeSpawner* GetterSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Property);
776     Вызывает ActionListOut.Add(GetterSpawner)
777     Объявляет — UBlueprintVariableNodeSpawner* SetterSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableSet::StaticClass(), Property);
778     Вызывает ActionListOut.Add(SetterSpawner)
```

<a id="sym-1009462"></a>

## BlueprintActionDatabaseImpl::AddClassDataObjectActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 784 · function

```
void BlueprintActionDatabaseImpl::AddClassDataObjectActions(UClass const * const Class,FActionList & ActionListOut)
```

AST · строки 784–809

```
786 Объявляет — using namespace FBlueprintNodeSpawnerFactory;
790 Объявляет — const UStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
791 Объявляет — const UStruct* ParentSparseDataStruct = Class->GetSuperClass() ? Class->GetSuperClass()->GetSparseClassDataStruct() : nullptr;
792 Если (ParentSparseDataStruct != SparseDataStruct)
794   Цикл — for (TFieldIterator<FProperty> PropertyIt(SparseDataStruct, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
796     Объявляет — FProperty* Property = *PropertyIt;
797     Если (!IsPropertyBlueprintVisible(Property))
799       Переходит к следующей итерации — continue;
802     Объявляет — UClass* NonConstClass = const_cast<UClass*>(Class);
803     Объявляет — UBlueprintVariableNodeSpawner* GetterSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Property, nullptr, NonConstClass);
804     Вызывает ActionListOut.Add(GetterSpawner)
```

<a id="sym-1009463"></a>

## BlueprintActionDatabaseImpl::AddClassCastActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 812 · function

```
void BlueprintActionDatabaseImpl::AddClassCastActions(UClass * Class,FActionList & ActionListOut)
```

AST · строки 812–836

```
814 Записывает в Class значение Class->GetAuthoritativeClass()
815 Вызывает check(Class)
817 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
818 Объявляет — bool bIsCastPermitted = UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Class) && FBlueprintActionDatabase::IsClassAllowed(Class, FBlueprintActionDatabase::EPermissionsContext::Node);
820 Если (bIsCastPermitted)
822   Объявляет — auto CustomizeCastNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, UClass* TargetType) { UK2Node_DynamicCast* CastNode = CastChecked<UK2Node_DynamicCast>(NewNode); CastNode->TargetType = TargetType; };
828   Объявляет — UBlueprintNodeSpawner* CastObjNodeSpawner = UBlueprintNodeSpawner::Create<UK2Node_DynamicCast>();
829   Записывает в CastObjNodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeCastNodeLambda, Class)
830   Вызывает ActionListOut.Add(CastObjNodeSpawner)
832   Объявляет — UBlueprintNodeSpawner* CastClassNodeSpawner = UBlueprintNodeSpawner::Create<UK2Node_ClassDynamicCast>();
833   Записывает в CastClassNodeSpawner->CustomizeNodeDelegate значение CastObjNodeSpawner->CustomizeNodeDelegate
834   Вызывает ActionListOut.Add(CastClassNodeSpawner)
```

<a id="sym-1009464"></a>

## BlueprintActionDatabaseImpl::AddClassCastActions::__anond5e9c9b40502

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 823 · function

```
BlueprintActionDatabaseImpl::AddClassCastActions::__anond5e9c9b40502(UEdGraphNode* NewNode, bool bIsTemplateNode, UClass* TargetType)
```

Лямбда AST · строки 823–826

```
822 Захват лямбды — []
824 Объявляет — UK2Node_DynamicCast* CastNode = CastChecked<UK2Node_DynamicCast>(NewNode);
825 Записывает в CastNode->TargetType значение TargetType
```

<a id="sym-1009465"></a>

## BlueprintActionDatabaseImpl::AddBlueprintGraphActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 839 · function

```
void BlueprintActionDatabaseImpl::AddBlueprintGraphActions(UBlueprint const * const Blueprint,FActionList & ActionListOut)
```

AST · строки 839–908

```
841 Объявляет — using namespace FBlueprintNodeSpawnerFactory;
843 Перебор — for (UEdGraph* MacroGraph : Blueprint->MacroGraphs)
845   Вызывает ActionListOut.Add(MakeMacroNodeSpawner(MacroGraph))
848 Объявляет — auto CreateEntriesForGraphLambda = [Blueprint, &ActionListOut](UEdGraph* FunctionGraph) { if (!FunctionGraph) { return; } TArray<UK2Node_FunctionEntry*> GraphEntryNodes; FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(GraphEntryNodes); for (UK2Node_FunctionEntry* FunctionEntry : GraphEntryNodes) { UFunction* SkeletonFunction = FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, FunctionGraph->GetFName()); // Create entries for function parameters if (SkeletonFunction != nullptr) { for (TFieldIterator<FProperty> ParamIt(SkeletonFunction); ParamIt && (ParamIt->PropertyFlags & CPF_Parm); ++ParamIt) { FProperty* Param = *ParamIt; const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_ReturnParm) && (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm)); if (bIsFunctionInput) { UBlueprintNodeSpawner* GetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Param, FunctionGraph); ActionListOut.Add(GetVarSpawner); } } } // Create entries for local variables for (FBPVariableDescription const& LocalVar : FunctionEntry->LocalVariables) { // Create a member reference so we can safely resolve the FProperty FMemberReference Reference; Reference.SetLocalMember(LocalVar.VarName, FunctionGraph->GetName(), LocalVar.VarGuid); UBlueprintNodeSpawner* GetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromLocal(UK2Node_VariableGet::StaticClass(), FunctionGraph, LocalVar, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)); ActionListOut.Add(GetVarSpawner); UBlueprintNodeSpawner* SetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromLocal(UK2Node_VariableSet::StaticClass(), FunctionGraph, LocalVar, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)); ActionListOut.Add(SetVarSpawner); } } };
892 Объявляет — auto CreateEntriesLambda = [&](const TArray<UEdGraph*>& Graphs) { for (UEdGraph* const Graph : Graphs) { CreateEntriesForGraphLambda(Graph); } };
901 Вызывает CreateEntriesLambda(Blueprint->FunctionGraphs)
904 Перебор — for (const FBPInterfaceDescription& Interface : Blueprint->ImplementedInterfaces)
906   Вызывает CreateEntriesLambda(Interface.Graphs)
```

<a id="sym-1009466"></a>

## BlueprintActionDatabaseImpl::AddBlueprintGraphActions::__anond5e9c9b40602

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 849 · function

```
BlueprintActionDatabaseImpl::AddBlueprintGraphActions::__anond5e9c9b40602(UEdGraph* FunctionGraph)
```

Лямбда AST · строки 849–890

```
848 Захват лямбды — [Blueprint, &ActionListOut]
850 Если (!FunctionGraph)
852   Завершает вызов без значения
855 Объявляет — TArray<UK2Node_FunctionEntry*> GraphEntryNodes;
856 Вызывает FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(GraphEntryNodes)
858 Перебор — for (UK2Node_FunctionEntry* FunctionEntry : GraphEntryNodes)
860   Объявляет — UFunction* SkeletonFunction = FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, FunctionGraph->GetFName());
863   Если (SkeletonFunction != nullptr)
865     Цикл — for (TFieldIterator<FProperty> ParamIt(SkeletonFunction); ParamIt && (ParamIt->PropertyFlags & CPF_Parm); ++ParamIt)
867       Объявляет — FProperty* Param = *ParamIt;
868       Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_ReturnParm) && (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm));
869       Если (bIsFunctionInput)
871         Объявляет — UBlueprintNodeSpawner* GetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Param, FunctionGraph);
872         Вызывает ActionListOut.Add(GetVarSpawner)
878   Перебор — for (FBPVariableDescription const& LocalVar : FunctionEntry->LocalVariables)
881     Объявляет — FMemberReference Reference;
882     Вызывает Reference.SetLocalMember(LocalVar.VarName, FunctionGraph->GetName(), LocalVar.VarGuid)
884     Объявляет — UBlueprintNodeSpawner* GetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromLocal(UK2Node_VariableGet::StaticClass(), FunctionGraph, LocalVar, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass));
885     Вызывает ActionListOut.Add(GetVarSpawner)
886     Объявляет — UBlueprintNodeSpawner* SetVarSpawner = UBlueprintVariableNodeSpawner::CreateFromLocal(UK2Node_VariableSet::StaticClass(), FunctionGraph, LocalVar, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass));
887     Вызывает ActionListOut.Add(SetVarSpawner)
```

<a id="sym-1009467"></a>

## BlueprintActionDatabaseImpl::AddBlueprintGraphActions::__anond5e9c9b40702

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 893 · function

```
BlueprintActionDatabaseImpl::AddBlueprintGraphActions::__anond5e9c9b40702(const TArray<UEdGraph*>& Graphs)
```

Лямбда AST · строки 893–898

```
892 Захват лямбды — [&]
894 Перебор — for (UEdGraph* const Graph : Graphs)
896   Вызывает CreateEntriesForGraphLambda(Graph)
```

<a id="sym-1009468"></a>

## BlueprintActionDatabaseImpl::GetNodeSpecificActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 911 · function

```
void BlueprintActionDatabaseImpl::GetNodeSpecificActions(TSubclassOf<UEdGraphNode const> const NodeClass,FBlueprintActionDatabaseRegistrar & Registrar)
```

AST · строки 911–940

```
913 Объявляет — using namespace FBlueprintNodeSpawnerFactory;
915 Если (NodeClass->IsChildOf<UK2Node>() && !NodeClass->HasAnyClassFlags(CLASS_Abstract))
917   Объявляет — UK2Node const* const NodeCDO = NodeClass->GetDefaultObject<UK2Node>();
918   Вызывает check(NodeCDO != nullptr)
919   Вызывает NodeCDO->GetMenuActions(Registrar)
929 Если (NodeClass == UEdGraphNode_Comment::StaticClass())
931   Вызывает Registrar.AddBlueprintAction(MakeCommentNodeSpawner())
933 Иначе
933   Если (NodeClass == UEdGraphNode_Documentation::StaticClass())
936     Объявляет — UBlueprintNodeSpawner* DocumentationSpawner = MakeDocumentationNodeSpawner<UEdGraphNode_Documentation>();
937     Записывает в DocumentationSpawner->DefaultMenuSignature.Category значение LOCTEXT("DocumentationNodeCategory", "Documentation")
938     Вызывает Registrar.AddBlueprintAction(DocumentationSpawner)
```

<a id="sym-1009469"></a>

## BlueprintActionDatabaseImpl::OnBlueprintChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 943 · function

```
void BlueprintActionDatabaseImpl::OnBlueprintChanged(UBlueprint * Blueprint)
```

AST · строки 943–950

```
945 Если (IsObjectValidForDatabase(Blueprint))
947   Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
948   Вызывает ActionDatabase.RefreshAssetActions(Blueprint)
```

<a id="sym-1009470"></a>

## BlueprintActionDatabaseImpl::OnAssetLoaded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 953 · function

```
void BlueprintActionDatabaseImpl::OnAssetLoaded(UObject * NewObject)
```

AST · строки 953–964

```
955 Если (UBlueprint* NewBlueprint = Cast<UBlueprint>(NewObject))
957   Вызывает OnBlueprintChanged(NewBlueprint)
959 Иначе
961   Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
962   Вызывает ActionDatabase.RefreshAssetActions(NewObject)
```

<a id="sym-1009471"></a>

## BlueprintActionDatabaseImpl::OnAssetAdded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 967 · function

```
void BlueprintActionDatabaseImpl::OnAssetAdded(FAssetData const & NewAssetInfo)
```

AST · строки 967–982

```
969 Если (NewAssetInfo.IsAssetLoaded())
971   Объявляет — UObject* AssetObject = NewAssetInfo.GetAsset();
972   Если (UBlueprint* NewBlueprint = Cast<UBlueprint>(AssetObject))
974     Вызывает OnBlueprintChanged(NewBlueprint)
976   Иначе
978     Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
979     Вызывает ActionDatabase.RefreshAssetActions(AssetObject)
```

<a id="sym-1009472"></a>

## BlueprintActionDatabaseImpl::OnAssetsPendingDelete

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 985 · function

```
void BlueprintActionDatabaseImpl::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

AST · строки 985–1015

```
987 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
988 Перебор — for (UObject* DeletingObject : ObjectsForDelete)
997   Если (ActionDatabase.ClearAssetActions(DeletingObject))
999     Вызывает ensure(IsObjectValidForDatabase(DeletingObject))
1002     Вызывает PendingDelete.Add(DeletingObject)
1006   Иначе
1006     Если (const IBlueprintAssetHandler* Handler = FBlueprintAssetHandler::Get().FindHandler(DeletingObject->GetClass()))
1008       Объявляет — UBlueprint* Blueprint = Handler->RetrieveBlueprint(DeletingObject);
1009       Если (Blueprint && ActionDatabase.ClearAssetActions(Blueprint))
1011         Вызывает PendingDelete.Add(Blueprint)
```

<a id="sym-1009473"></a>

## BlueprintActionDatabaseImpl::OnAssetRemoved

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1018 · function

```
void BlueprintActionDatabaseImpl::OnAssetRemoved(FAssetData const & AssetInfo)
```

AST · строки 1018–1031

```
1020 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1022 Если (AssetInfo.IsAssetLoaded())
1024   Объявляет — UObject* AssetObject = AssetInfo.GetAsset();
1025   Вызывает OnAssetRemoved(AssetObject)
1027 Иначе
1029   Вызывает ActionDatabase.ClearUnloadedAssetActions(AssetInfo.GetSoftObjectPath())
```

<a id="sym-1009474"></a>

## BlueprintActionDatabaseImpl::OnAssetRemoved

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1034 · function

```
void BlueprintActionDatabaseImpl::OnAssetRemoved(UObject * AssetObject)
```

AST · строки 1034–1048

```
1036 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1037 Вызывает ActionDatabase.ClearAssetActions(AssetObject)
1039 Цикл — for (auto It(PendingDelete.CreateIterator()); It; ++It)
1041   Если ((*It).Get() == AssetObject)
1044     Вызывает It.RemoveCurrent()
1045     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1009475"></a>

## BlueprintActionDatabaseImpl::OnBlueprintUnloaded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1051 · function

```
void BlueprintActionDatabaseImpl::OnBlueprintUnloaded(UBlueprint * BlueprintObj)
```

Передаёт управление OnAssetRemoved с аргументами BlueprintObj. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает OnAssetRemoved(BlueprintObj)
```

<a id="sym-1009476"></a>

## BlueprintActionDatabaseImpl::OnAssetRenamed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1057 · function

```
void BlueprintActionDatabaseImpl::OnAssetRenamed(FAssetData const & AssetInfo,const FString & InOldName)
```

AST · строки 1057–1065

```
1059 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1061 Если (!AssetInfo.IsAssetLoaded())
1063   Вызывает ActionDatabase.MoveUnloadedAssetActions(FSoftObjectPath(InOldName), AssetInfo.GetSoftObjectPath())
```

<a id="sym-1009477"></a>

## BlueprintActionDatabaseImpl::OnWorldAdded

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1068 · function

```
void BlueprintActionDatabaseImpl::OnWorldAdded(UWorld * NewWorld)
```

AST · строки 1068–1074

```
1070 Если (IsObjectValidForDatabase(NewWorld))
1072   Вызывает FBlueprintActionDatabase::Get().RefreshAssetActions((UObject*)NewWorld)
```

<a id="sym-1009478"></a>

## BlueprintActionDatabaseImpl::OnWorldDestroyed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1077 · function

```
void BlueprintActionDatabaseImpl::OnWorldDestroyed(UWorld * DestroyedWorld)
```

AST · строки 1077–1083

```
1079 Если (IsObjectValidForDatabase(DestroyedWorld))
1081   Вызывает FBlueprintActionDatabase::Get().ClearAssetActions((UObject*)DestroyedWorld)
```

<a id="sym-1009479"></a>

## BlueprintActionDatabaseImpl::OnRefreshLevelScripts

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1086 · function

```
void BlueprintActionDatabaseImpl::OnRefreshLevelScripts(UWorld * World)
```

AST · строки 1086–1092

```
1088 Если (IsObjectValidForDatabase(World))
1090   Вызывает FBlueprintActionDatabase::Get().RefreshAssetActions((UObject*)World)
```

<a id="sym-1009480"></a>

## BlueprintActionDatabaseImpl::IsObjectValidForDatabase

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1095 · function

```
bool BlueprintActionDatabaseImpl::IsObjectValidForDatabase(UObject const * Object)
```

AST · строки 1095–1134

```
1097 Объявляет — bool bReturn = false;
1098 Если ( Object == nullptr )
1100   Записывает в bReturn значение false
1102 Иначе
1102   Если (Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor | PKG_ForDiffing))
1105     Записывает в bReturn значение false
1107   Иначе
1107     Если (Object->IsAsset())
1109       Записывает в bReturn значение true
1111     Иначе
1111       Если (Object->IsA<UBlueprint>())
1114         Объявляет — UObject* PotentialAsset = Object->GetOuter();
1115         Цикл с условием — while (PotentialAsset)
1117           Если (PotentialAsset->IsAsset())
1119             Записывает в bReturn значение true
1120             Выходит из ближайшего цикла или switch — break;
1122           Записывает в PotentialAsset значение PotentialAsset->GetOuter()
1125       Иначе
1125         Если (UWorld const* World = Cast<UWorld>(Object))
1128           Если (World->WorldType == EWorldType::Editor )
1130             Записывает в bReturn значение true
1133 Возвращает bReturn
```

<a id="sym-1009481"></a>

## FBlueprintActionDatabase::Get

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1142 · function

```
FBlueprintActionDatabase & FBlueprintActionDatabase::Get()
```

Границы Ctags · строки 1142–1153

```
1144 Если (DatabaseInst == nullptr)
1146   Записывает в DatabaseInst значение new FBlueprintActionDatabase()
1149   Вызывает DatabaseInst->Init()
1152 Возвращает *DatabaseInst
```

<a id="sym-1009482"></a>

## FBlueprintActionDatabase::TryGet

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1156 · function

```
FBlueprintActionDatabase * FBlueprintActionDatabase::TryGet()
```

AST · строки 1156–1159

```
1158 Возвращает DatabaseInst
```

<a id="sym-1009483"></a>

## FBlueprintActionDatabase::FBlueprintActionDatabase

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1162 · function

```
FBlueprintActionDatabase::FBlueprintActionDatabase()
```

AST · строки 1162–1164

```
1163 Пустое тело функции.
```

<a id="sym-1009484"></a>

## FBlueprintActionDatabase::Init

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1166 · function

```
void FBlueprintActionDatabase::Init()
```

AST · строки 1166–1186

```
1168 Вызывает RefreshAll()
1169 Записывает в OnAssetLoadedDelegateHandle значение FCoreUObjectDelegates::OnAssetLoaded.AddStatic(&BlueprintActionDatabaseImpl::OnAssetLoaded)
1171 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1172 Записывает в OnAssetAddedDelegateHandle значение AssetRegistry.OnAssetAdded().AddStatic(&BlueprintActionDatabaseImpl::OnAssetAdded)
1173 Записывает в OnAssetRemovedDelegateHandle значение AssetRegistry.OnAssetRemoved().AddStatic(&BlueprintActionDatabaseImpl::OnAssetRemoved)
1174 Записывает в OnAssetRenamedDelegateHandle значение AssetRegistry.OnAssetRenamed().AddStatic(&BlueprintActionDatabaseImpl::OnAssetRenamed)
1176 Записывает в OnAssetsPreDeleteDelegateHandle значение FEditorDelegates::OnAssetsPreDelete.AddStatic(&BlueprintActionDatabaseImpl::OnAssetsPendingDelete)
1177 Записывает в OnBlueprintUnloadedDelegateHandle значение FKismetEditorUtilities::OnBlueprintUnloaded.AddStatic(&BlueprintActionDatabaseImpl::OnBlueprintUnloaded)
1179 Записывает в OnWorldAddedDelegateHandle значение GEngine->OnWorldAdded().AddStatic(&BlueprintActionDatabaseImpl::OnWorldAdded)
1180 Записывает в OnWorldDestroyedDelegateHandle значение GEngine->OnWorldDestroyed().AddStatic(&BlueprintActionDatabaseImpl::OnWorldDestroyed)
1181 Записывает в RefreshLevelScriptActionsDelegateHandle значение FWorldDelegates::RefreshLevelScriptActions.AddStatic(&BlueprintActionDatabaseImpl::OnRefreshLevelScripts)
1183 Записывает в OnModulesChangedDelegateHandle значение FModuleManager::Get().OnModulesChanged().AddStatic(&BlueprintActionDatabaseImpl::OnModulesChanged)
1185 Записывает в OnReloadCompleteDelegateHandle значение FCoreUObjectDelegates::ReloadCompleteDelegate.AddStatic(&BlueprintActionDatabaseImpl::OnReloadComplete)
```

<a id="sym-1009485"></a>

## FBlueprintActionDatabase::~FBlueprintActionDatabase

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1189 · function

```
FBlueprintActionDatabase::~FBlueprintActionDatabase()
```

AST · строки 1189–1218

```
1191 Вызывает FCoreUObjectDelegates::OnAssetLoaded.Remove(OnAssetLoadedDelegateHandle)
1193 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
1195   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
1196   Если (AssetRegistry)
1198     Вызывает AssetRegistry->OnAssetAdded().Remove(OnAssetAddedDelegateHandle)
1199     Вызывает AssetRegistry->OnAssetRemoved().Remove(OnAssetRemovedDelegateHandle)
1200     Вызывает AssetRegistry->OnAssetRenamed().Remove(OnAssetRenamedDelegateHandle)
1204 Вызывает FEditorDelegates::OnAssetsPreDelete.Remove(OnAssetsPreDeleteDelegateHandle)
1205 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.Remove(OnBlueprintUnloadedDelegateHandle)
1207 Если (GEngine)
1209   Вызывает GEngine->OnWorldAdded().Remove(OnWorldAddedDelegateHandle)
1210   Вызывает GEngine->OnWorldDestroyed().Remove(OnWorldDestroyedDelegateHandle)
1213 Вызывает FWorldDelegates::RefreshLevelScriptActions.Remove(RefreshLevelScriptActionsDelegateHandle)
1214 Вызывает FModuleManager::Get().OnModulesChanged().Remove(OnModulesChangedDelegateHandle)
1217 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Remove(OnReloadCompleteDelegateHandle)
```

<a id="sym-1009486"></a>

## FBlueprintActionDatabase::AddReferencedObjects

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1221 · function

```
void FBlueprintActionDatabase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1221–1255

```
1223 Перебор — for (TPair<FObjectKey, TArray<TObjectPtr<UBlueprintNodeSpawner>>>& ActionListIt : ActionRegistry)
1225   Объявляет — TArray<TObjectPtr<UBlueprintNodeSpawner>>& ActionList = ActionListIt.Value;
1226   Перебор — for (TObjectPtr<UBlueprintNodeSpawner>& Action : ActionList)
1229     Если (!Action || (GIsGarbageCollecting && !Action->IsValidLowLevel()))
1231       Объявляет — const UObject* Key = ActionListIt.Key.ResolveObjectPtr();
1232       Вызывает ensureMsgf(false, TEXT("Invalid action (0x%016llx) registered for object: %s"), (int64)(PTRINT)Action.Get(), Key ? *Key->GetName() : TEXT("NULL"))
1233       Переходит к следующей итерации — continue;
1236     Вызывает Collector.AddReferencedObject(Action)
1240 Перебор — for (TPair<FSoftObjectPath, TArray<TObjectPtr<UBlueprintNodeSpawner>>>& UnloadedActionListIt : UnloadedActionRegistry)
1242   Объявляет — TArray<TObjectPtr<UBlueprintNodeSpawner>>& ActionList = UnloadedActionListIt.Value;
1243   Перебор — for (TObjectPtr<UBlueprintNodeSpawner>& Action : ActionList)
1246     Если (!Action || (GIsGarbageCollecting && !Action->IsValidLowLevel()))
1248       Вызывает ensureMsgf(false, TEXT("Invalid action (0x%016llx) registered for unloaded object path: %s"), (int64)(PTRINT)Action.Get(), *UnloadedActionListIt.Key.ToString())
1249       Переходит к следующей итерации — continue;
1252     Вызывает Collector.AddReferencedObject(Action)
```

<a id="sym-1009487"></a>

## FBlueprintActionDatabase::GetReferencerName

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1257 · function

```
FString FBlueprintActionDatabase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlueprintActionDatabase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1257–1260

```
1259 Возвращает TEXT("FBlueprintActionDatabase")
```

<a id="sym-1009488"></a>

## FBlueprintActionDatabase::Tick

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1271 · function

```
void FBlueprintActionDatabase::Tick(float DeltaTime)
```

AST · строки 1271–1395

```
1273 Объявляет — const double DurationThreshold = FMath::Min(0.003, DeltaTime * 0.01);
1275 Если (BlueprintActionDatabaseImpl::bRefreshAllRequested)
1277   Вызывает RefreshAll()
1279 Иначе
1279   Если (!BlueprintActionDatabaseImpl::PendingModules.IsEmpty())
1281     Вызывает PreRefresh(false)
1286 Если (!BlueprintActionDatabaseImpl::PendingModules.IsEmpty())
1288   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::ProcessLoadedModules)
1293   Объявляет — TGuardValue<bool> ScopedInitialization(BlueprintActionDatabaseImpl::bIsInitializing, true);
1297   Перебор — for (const FName& LoadedModule : BlueprintActionDatabaseImpl::PendingModules)
1299     Если (BlueprintActionDatabaseImpl::LoadedModules.Contains(LoadedModule))
1301       Переходит к следующей итерации — continue;
1305     Объявляет — const FName ModuleScriptPackageName = FPackageName::GetModuleScriptPackageName(LoadedModule);
1306     Если (const UPackage* ModuleScriptPackage = FindPackage(nullptr, *ModuleScriptPackageName.ToString()))
1308       Объявляет — TArray<UObject*> ObjectsToProcess;
1309       Вызывает GetObjectsWithPackage(ModuleScriptPackage, ObjectsToProcess, EGetObjectsFlags::None, RF_ClassDefaultObject)
1310       Перебор — for (UObject* Object : ObjectsToProcess)
1312         Объявляет — UClass* ObjectAsClass = Cast<UClass>(Object);
1313         Объявляет — const bool bIsNativeTypeObject = ObjectAsClass != nullptr || Object->IsA<UScriptStruct>() || Object->IsA<UEnum>();
1316         Если (!bIsNativeTypeObject || ActionRegistry.Contains(Object))
1318           Переходит к следующей итерации — continue;
1321         Если (ObjectAsClass)
1323           Вызывает RefreshClassActions(ObjectAsClass)
1325         Иначе
1327           Вызывает RefreshAssetActions(Object)
1333       Вызывает BlueprintActionDatabaseImpl::LoadedModules.Add(LoadedModule)
1337   Вызывает BlueprintActionDatabaseImpl::PendingModules.Empty()
1342 Перебор — for (TWeakObjectPtr<UObject> AssetObj : BlueprintActionDatabaseImpl::PendingDelete)
1344   Если (AssetObj.IsValid())
1346     Вызывает RefreshAssetActions(AssetObj.Get())
1349 Вызывает BlueprintActionDatabaseImpl::PendingDelete.Empty()
1354 Объявляет — int32 PrimedCount = 0;
1356 Цикл с условием — while ((ActionPrimingQueue.Num() > 0) && (PrimedCount < GBlueprintDatabasePrimingMaxPerFrame))
1358   Объявляет — auto ActionIndex = ActionPrimingQueue.CreateIterator();
1360   Объявляет — const FObjectKey& ActionsKey = ActionIndex.Key();
1361   Если (ActionsKey.ResolveObjectPtr())
1364     Если (FActionList* ClassActionList = ActionRegistry.Find(ActionsKey))
1366       Объявляет — int32& ActionListIndex = ActionIndex.Value();
1367       Цикл — for (; (ActionListIndex < ClassActionList->Num()) && (PrimedCount < GBlueprintDatabasePrimingMaxPerFrame); ++ActionListIndex)
1369         Объявляет — UBlueprintNodeSpawner* Action = (*ClassActionList)[ActionListIndex];
1370         Вызывает Action->Prime()
1371         Операция — ++PrimedCount
1374       Если (ActionListIndex >= ClassActionList->Num())
1376         Вызывает ActionPrimingQueue.Remove(ActionsKey)
1379     Иначе
1381       Вызывает ActionPrimingQueue.Remove(ActionsKey)
1384   Иначе
1386     Вызывает ActionPrimingQueue.Remove(ActionsKey)
1391 Цикл с условием — while (ActionRemoveQueue.Num() > 0)
1393   Вызывает ClearAssetActions(ActionRemoveQueue.Pop())
```

<a id="sym-1009489"></a>

## FBlueprintActionDatabase::GetStatId

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1398 · function

```
TStatId FBlueprintActionDatabase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBlueprintActionDatabase, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1398–1401

```
1400 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBlueprintActionDatabase, STATGROUP_Tickables)
```

<a id="sym-1009490"></a>

## FBlueprintActionDatabase::DeferredRemoveEntry

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1404 · function

```
void FBlueprintActionDatabase::DeferredRemoveEntry(FObjectKey const & InKey)
```

Передаёт управление ActionRemoveQueue.AddUnique с аргументами InKey. Сам вызов записан как отдельная инструкция.

AST · строки 1404–1407

```
1406 Вызывает ActionRemoveQueue.AddUnique(InKey)
```

<a id="sym-1009491"></a>

## FBlueprintActionDatabase::RefreshAll

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1410 · function

```
void FBlueprintActionDatabase::RefreshAll()
```

AST · строки 1410–1456

```
1412 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::RefreshAll)
1414 Объявляет — TGuardValue<bool> ScopedInitialization(BlueprintActionDatabaseImpl::bIsInitializing, true);
1415 Записывает в BlueprintActionDatabaseImpl::bRefreshAllRequested значение false
1418 Вызывает PreRefresh(true)
1421 Цикл — for (TObjectIterator<UBlueprint> BlueprintIt; BlueprintIt; ++BlueprintIt)
1423   Объявляет — UBlueprint* Blueprint = *BlueprintIt;
1426   Объявляет — const bool bIsLevelScript = FBlueprintEditorUtils::IsLevelScriptBlueprint(Blueprint);
1427   Если (bIsLevelScript)
1429     Объявляет — const ULevelScriptBlueprint* LSBP = CastChecked<ULevelScriptBlueprint>(Blueprint);
1430     Если (UWorld* World = LSBP->GetWorld())
1432       Вызывает ClearAssetActions(World)
1437   Вызывает ClearAssetActions(Blueprint)
1440 Вызывает ActionRegistry.Empty()
1441 Вызывает UnloadedActionRegistry.Empty()
1442 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
1444   Объявляет — UClass* const Class = (*ClassIt);
1445   Вызывает RefreshClassActions(Class)
1448 Вызывает FComponentTypeRegistry::Get().SubscribeToComponentList(ComponentTypes).RemoveAll(this)
1451 Вызывает FComponentTypeRegistry::Get().SubscribeToComponentList(ComponentTypes).AddRaw(this, &FBlueprintActionDatabase::RefreshComponentActions)
1452 Вызывает RefreshComponentActions()
1455 Вызывает RefreshWorlds()
```

<a id="sym-1009492"></a>

## FBlueprintActionDatabase::RefreshWorlds

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1459 · function

```
void FBlueprintActionDatabase::RefreshWorlds()
```

AST · строки 1459–1474

```
1462 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
1464 Перебор — for (const FWorldContext& Context : WorldContexts)
1466   Если ( Context.WorldType == EWorldType::Editor )
1468     Если ( UWorld* CurrentWorld = Context.World())
1470       Вызывает RefreshAssetActions((UObject*)CurrentWorld)
```

<a id="sym-1009493"></a>

## FBlueprintActionDatabase::RefreshClassActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1477 · function

```
void FBlueprintActionDatabase::RefreshClassActions(UClass * const Class)
```

AST · строки 1477–1617

```
1479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::RefreshClassActions)
1481 Объявляет — using namespace BlueprintActionDatabaseImpl;
1482 Вызывает check(Class != nullptr)
1484 Объявляет — bool const bFilterClass = !IsClassAllowed(Class, EPermissionsContext::Asset);
1485 Объявляет — bool const bOutOfDateClass = Class->HasAnyClassFlags(CLASS_NewerVersionExists);
1486 Объявляет — bool const bHiddenClass = Class->HasAnyClassFlags(CLASS_Hidden);
1487 Объявляет — bool const bIsBlueprintClass = (Cast<UBlueprintGeneratedClass>(Class) != nullptr);
1488 Объявляет — bool const bIsLevelScript = Class->ClassGeneratedBy && Cast<UBlueprint>(Class->ClassGeneratedBy)->BlueprintType == EBlueprintType::BPTYPE_LevelScript;
1491 Объявляет — bool const bIsTransientClass = Class->HasAnyFlags(RF_Transient) && !Class->IsNative() && !bIsBlueprintClass;
1493 Если (bOutOfDateClass || bIsLevelScript || bHiddenClass || bIsTransientClass)
1495   Вызывает ActionRegistry.Remove(Class)
1496   Завершает вызов без значения
1498 Иначе
1498   Если (bIsBlueprintClass)
1501     Если (bFilterClass)
1503       Завершает вызов без значения
1506     Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy);
1507     Если ((Blueprint != nullptr) && BlueprintActionDatabaseImpl::IsObjectValidForDatabase(Blueprint))
1511       Объявляет — bool const bRefresh = !bIsInitializing || (Blueprint->SkeletonGeneratedClass == nullptr) || (Blueprint->SkeletonGeneratedClass == Class);
1514       Если (bRefresh)
1516         Вызывает RefreshAssetActions(Blueprint)
1523   Иначе
1523     Если (Class->IsChildOf<UEdGraphNode>())
1526       Если (bFilterClass)
1528         Завершает вызов без значения
1532       Объявляет — FActionList& ClassActionList = ActionRegistry.FindOrAdd(Class);
1533       Если (!bIsInitializing)
1535         Вызывает ClassActionList.Empty()
1539       Объявляет — FBlueprintActionDatabaseRegistrar Registrar(ActionRegistry, UnloadedActionRegistry, ActionPrimingQueue, Class);
1540       Если (!bIsInitializing)
1545         Записывает в Registrar.ActionKeyFilter значение Class
1551       Вызывает GetNodeSpecificActions(Class, Registrar)
1555       Если (HasClassFiltering())
1557         Объявляет — FActionList& ClassActionList = ActionRegistry.FindOrAdd(Class);
1558         Вызывает ClassActionList.RemoveAllSwap([this](UBlueprintNodeSpawner* InAction) { return !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node); })
1564     Иначе
1564       Если (Class->IsChildOf<UBlueprint>())
1567         Если (bFilterClass)
1569           Завершает вызов без значения
1572         Объявляет — FBlueprintActionDatabaseRegistrar Registrar(ActionRegistry, UnloadedActionRegistry, ActionPrimingQueue);
1573         Вызывает Cast<UBlueprint>(Class->GetDefaultObject(false))->GetTypeActions(Registrar)
1575       Иначе
1577         Объявляет — FActionList& ClassActionList = ActionRegistry.FindOrAdd(Class);
1578         Если (!bIsInitializing && !bFilterClass)
1580           Вызывает ClassActionList.Empty()
1584           Объявляет — FBlueprintActionDatabaseRegistrar Registrar(ActionRegistry, UnloadedActionRegistry, ActionPrimingQueue);
1585           Записывает в Registrar.ActionKeyFilter значение Class
1587           Вызывает RegisterAllNodeActions(Registrar)
1590         Вызывает GetClassMemberActions(Class, ClassActionList)
1593         Если (ClassActionList.Num() > 0)
1595           Вызывает ActionPrimingQueue.Add(Class, 0)
1597           Если (HasClassFiltering())
1600             Вызывает ClassActionList.RemoveAllSwap([this](UBlueprintNodeSpawner* InAction) { return !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node); })
1606         Иначе
1608           Вызывает ActionRegistry.Remove(Class)
1613 Если (!bIsInitializing && !bIsBlueprintClass)
1615   Вызывает EntryRefreshDelegate.Broadcast(Class)
```

<a id="sym-1009494"></a>

## FBlueprintActionDatabase::RefreshClassActions::__anond5e9c9b40802

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1559 · function

```
FBlueprintActionDatabase::RefreshClassActions::__anond5e9c9b40802(UBlueprintNodeSpawner* InAction)
```

Лямбда AST · строки 1559–1561

```
1558 Захват лямбды — [this]
1560 Возвращает !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node)
```

<a id="sym-1009495"></a>

## FBlueprintActionDatabase::RefreshClassActions::__anond5e9c9b40902

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1601 · function

```
FBlueprintActionDatabase::RefreshClassActions::__anond5e9c9b40902(UBlueprintNodeSpawner* InAction)
```

Лямбда AST · строки 1601–1603

```
1600 Захват лямбды — [this]
1602 Возвращает !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node)
```

<a id="sym-1009496"></a>

## FBlueprintActionDatabase::RefreshAssetActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1620 · function

```
void FBlueprintActionDatabase::RefreshAssetActions(UObject * const AssetObject)
```

AST · строки 1620–1751

```
1622 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::RefreshAssetActions)
1624 Объявляет — using namespace BlueprintActionDatabaseImpl;
1628 Если (IsRunningCommandlet())
1630   Завершает вызов без значения
1633 Объявляет — FActionList& AssetActionList = ActionRegistry.FindOrAdd(AssetObject);
1634 Перебор — for (UBlueprintNodeSpawner* Action : AssetActionList)
1639   Вызывает Action->ClearCachedTemplateNode()
1641 Вызывает AssetActionList.Empty()
1643 Если (!IsObjectValidForDatabase(AssetObject))
1645   Завершает вызов без значения
1648 Если (!IsClassAllowed(AssetObject->GetClass(), EPermissionsContext::Asset))
1650   Завершает вызов без значения
1653 Объявляет — UBlueprint* BlueprintAsset = Cast<UBlueprint>(AssetObject);
1654 Если (BlueprintAsset != nullptr)
1656   Вызывает AddBlueprintGraphActions(BlueprintAsset, AssetActionList)
1657   Если (UClass* SkeletonClass = BlueprintAsset->SkeletonGeneratedClass)
1659     Вызывает GetClassMemberActions(SkeletonClass, AssetActionList)
1662   Объявляет — FBlueprintActionDatabaseRegistrar Registrar(ActionRegistry, UnloadedActionRegistry, ActionPrimingQueue);
1663   Если (!bIsInitializing)
1668     Записывает в Registrar.ActionKeyFilter значение BlueprintAsset->GeneratedClass
1670   Вызывает BlueprintAsset->GetInstanceActions(Registrar)
1672   Объявляет — UBlueprint::FChangedEvent& OnBPChanged = BlueprintAsset->OnChanged();
1673   Объявляет — UBlueprint::FCompiledEvent& OnBPCompiled = BlueprintAsset->OnCompiled();
1676   Если (!OnBPChanged.IsBoundToObject(this))
1678     Вызывает OnBPChanged.AddRaw(this, &FBlueprintActionDatabase::OnBlueprintChanged)
1680   Если (!OnBPCompiled.IsBoundToObject(this))
1682     Вызывает OnBPCompiled.AddRaw(this, &FBlueprintActionDatabase::OnBlueprintChanged)
1686 Объявляет — UWorld* WorldAsset = Cast<UWorld>(AssetObject);
1687 Если (WorldAsset && WorldAsset->WorldType == EWorldType::Editor)
1689   Перебор — for( ULevel* Level : WorldAsset->GetLevels() )
1691     Объявляет — UBlueprint* LevelScript = Level->GetLevelScriptBlueprint(true);
1692     Если (LevelScript != nullptr)
1694       Вызывает AddBlueprintGraphActions(LevelScript, AssetActionList)
1695       Если (UClass* SkeletonClass = LevelScript->SkeletonGeneratedClass)
1697         Вызывает GetClassMemberActions(SkeletonClass, AssetActionList)
1700       Если (!LevelScript->OnChanged().IsBoundToObject(this))
1702         Вызывает LevelScript->OnChanged().AddRaw(this, &FBlueprintActionDatabase::OnBlueprintChanged)
1704       Если (!LevelScript->OnCompiled().IsBoundToObject(this))
1706         Вызывает LevelScript->OnCompiled().AddRaw(this, &FBlueprintActionDatabase::OnBlueprintChanged)
1712 Объявляет — FBlueprintActionDatabaseRegistrar Registrar(ActionRegistry, UnloadedActionRegistry, ActionPrimingQueue);
1713 Записывает в Registrar.ActionKeyFilter значение AssetObject
1715 Вызывает RegisterAllNodeActions(Registrar)
1718 Вызывает ClearUnloadedAssetActions(FSoftObjectPath(AssetObject))
1720 Если (!IsValid(AssetObject))
1722   Вызывает ClearAssetActions(AssetObject)
1724 Иначе
1724   Если (AssetActionList.Num() > 0)
1727     Вызывает ActionPrimingQueue.Add(AssetObject, 0)
1733   Иначе
1733     Если (!BlueprintAsset && (!WorldAsset || WorldAsset->WorldType != EWorldType::Editor))
1735       Вызывает ClearAssetActions(AssetObject)
1738 Если (!bIsInitializing)
1740   Вызывает EntryRefreshDelegate.Broadcast(AssetObject)
1743 Если (HasClassFiltering())
1746   Вызывает AssetActionList.RemoveAllSwap([this](UBlueprintNodeSpawner* InAction) { return !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node); })
```

<a id="sym-1009497"></a>

## FBlueprintActionDatabase::RefreshAssetActions::__anond5e9c9b40a02

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1747 · function

```
FBlueprintActionDatabase::RefreshAssetActions::__anond5e9c9b40a02(UBlueprintNodeSpawner* InAction)
```

Лямбда AST · строки 1747–1749

```
1746 Захват лямбды — [this]
1748 Возвращает !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node)
```

<a id="sym-1009498"></a>

## FBlueprintActionDatabase::RefreshComponentActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1754 · function

```
void FBlueprintActionDatabase::RefreshComponentActions()
```

AST · строки 1754–1782

```
1756 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::RefreshComponentActions)
1758 Вызывает check(ComponentTypes)
1759 Объявляет — FActionList& ClassActionList = ActionRegistry.FindOrAdd(UBlueprintComponentNodeSpawner::StaticClass());
1760 Вызывает ClassActionList.Empty(ComponentTypes->Num())
1761 Перебор — for (const FComponentTypeEntry& ComponentType : *ComponentTypes)
1763   Если (!IsClassAllowed(ComponentType.ComponentClass, EPermissionsContext::Node))
1765     Переходит к следующей итерации — continue;
1768   Если (UBlueprintComponentNodeSpawner* NodeSpawner = UBlueprintComponentNodeSpawner::Create(ComponentType))
1770     Вызывает ClassActionList.Add(NodeSpawner)
1774 Если (HasClassFiltering())
1777   Вызывает ClassActionList.RemoveAllSwap([this](UBlueprintNodeSpawner* InAction) { return !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node); })
```

<a id="sym-1009499"></a>

## FBlueprintActionDatabase::RefreshComponentActions::__anond5e9c9b40b02

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1778 · function

```
FBlueprintActionDatabase::RefreshComponentActions::__anond5e9c9b40b02(UBlueprintNodeSpawner* InAction)
```

Лямбда AST · строки 1778–1780

```
1777 Захват лямбды — [this]
1779 Возвращает !IsClassAllowed(InAction->NodeClass.Get(), EPermissionsContext::Node)
```

<a id="sym-1009500"></a>

## FBlueprintActionDatabase::ClearAssetActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1785 · function

```
bool FBlueprintActionDatabase::ClearAssetActions(UObject * const AssetObject)
```

AST · строки 1785–1789

```
1787 Объявляет — FObjectKey ObjectKey(AssetObject);
1788 Возвращает ClearAssetActions(ObjectKey)
```

<a id="sym-1009501"></a>

## FBlueprintActionDatabase::ClearAssetActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1792 · function

```
bool FBlueprintActionDatabase::ClearAssetActions(const FObjectKey & AssetObjectKey)
```

AST · строки 1792–1827

```
1794 Объявляет — FActionList* ActionList = ActionRegistry.Find(AssetObjectKey);
1796 Объявляет — bool const bHasEntry = (ActionList != nullptr);
1797 Если (bHasEntry)
1799   Перебор — for (UBlueprintNodeSpawner* Action : *ActionList)
1801     Если (Action != nullptr)
1806       Вызывает Action->ClearCachedTemplateNode()
1809   Вызывает ActionRegistry.Remove(AssetObjectKey)
1812 Если (UObject* AssetObject = AssetObjectKey.ResolveObjectPtr())
1814   Если (UBlueprint* BlueprintAsset = Cast<UBlueprint>(AssetObject))
1816     Вызывает BlueprintAsset->OnChanged().RemoveAll(this)
1817     Вызывает BlueprintAsset->OnCompiled().RemoveAll(this)
1820   Если (bHasEntry && (ActionList->Num() > 0) && !BlueprintActionDatabaseImpl::bIsInitializing)
1822     Вызывает EntryRemovedDelegate.Broadcast(AssetObject)
1826 Возвращает bHasEntry
```

<a id="sym-1009502"></a>

## FBlueprintActionDatabase::ClearUnloadedAssetActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1830 · function

```
void FBlueprintActionDatabase::ClearUnloadedAssetActions(const FSoftObjectPath & ObjectPath)
```

AST · строки 1830–1846

```
1833 Если (auto* UnloadedActionList = UnloadedActionRegistry.Find(ObjectPath))
1835   Перебор — for(UBlueprintNodeSpawner* NodeSpawner : *UnloadedActionList)
1837     Объявляет — FActionList* ActionList = ActionRegistry.Find(NodeSpawner->NodeClass.Get());
1840     Вызывает ActionList->Remove(NodeSpawner)
1844   Вызывает UnloadedActionRegistry.Remove(ObjectPath)
```

<a id="sym-1009503"></a>

## FBlueprintActionDatabase::MoveUnloadedAssetActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1849 · function

```
void FBlueprintActionDatabase::MoveUnloadedAssetActions(const FSoftObjectPath & SourceObjectPath,const FSoftObjectPath & TargetObjectPath)
```

AST · строки 1849–1862

```
1852 Если (auto* UnloadedActionList = UnloadedActionRegistry.Find(SourceObjectPath))
1854   Вызывает check(!UnloadedActionRegistry.Find(TargetObjectPath))
1857   Вызывает UnloadedActionRegistry.Add(TargetObjectPath, *UnloadedActionList)
1860   Вызывает UnloadedActionRegistry.Remove(SourceObjectPath)
```

<a id="sym-1009504"></a>

## FBlueprintActionDatabase::GetAllActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1865 · function

```
FBlueprintActionDatabase::FActionRegistry const & FBlueprintActionDatabase::GetAllActions()
```

Границы Ctags · строки 1865–1874

```
1869 Если (ActionRegistry.Num() == 0)
1871   Вызывает RefreshAll()
1873 Возвращает ActionRegistry
```

<a id="sym-1009505"></a>

## FBlueprintActionDatabase::RegisterAllNodeActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1877 · function

```
void FBlueprintActionDatabase::RegisterAllNodeActions(FBlueprintActionDatabaseRegistrar & Registrar)
```

AST · строки 1877–1890

```
1879 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionDatabase::RegisterAllNodeActions)
1882 Объявляет — TArray<UClass*> NodeClassList;
1883 Вызывает GetDerivedClasses(UK2Node::StaticClass(), NodeClassList)
1885 Перебор — for (UClass* NodeClass : NodeClassList)
1887   Объявляет — TGuardValue< TSubclassOf<UEdGraphNode> > ScopedNodeClass(Registrar.GeneratingClass, NodeClass);
1888   Вызывает BlueprintActionDatabaseImpl::GetNodeSpecificActions(NodeClass, Registrar)
```

<a id="sym-1009506"></a>

## FBlueprintActionDatabase::OnBlueprintChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1892 · function

```
void FBlueprintActionDatabase::OnBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 1892–1903

```
1894 Если ( InBlueprint->BlueprintType == BPTYPE_LevelScript )
1897   Вызывает RefreshWorlds()
1899 Иначе
1901   Вызывает BlueprintActionDatabaseImpl::OnBlueprintChanged(InBlueprint)
```

<a id="sym-1009507"></a>

## FBlueprintActionDatabase::PreRefresh

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1905 · function

```
void FBlueprintActionDatabase::PreRefresh(bool bRefreshAll)
```

Передаёт управление FTypePromotion::RefreshPromotionTables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1905–1909

```
1908 Вызывает FTypePromotion::RefreshPromotionTables()
```

<a id="sym-1009508"></a>

## FBlueprintActionDatabase::IsClassAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1911 · function

```
bool FBlueprintActionDatabase::IsClassAllowed(UClass const * InClass,EPermissionsContext InContext)
```

AST · строки 1911–1941

```
1913 Если (InClass == nullptr)
1915   Возвращает false
1918 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
1920 Выбор ветви — switch(InContext)
1922   Ветка EPermissionsContext::Property
1923   Ветка EPermissionsContext::Node
1924   Ветка EPermissionsContext::Asset
1925     Если (BlueprintEditorSettings->HasClassFiltering())
1927       Возвращает BlueprintEditorSettings->IsClassAllowed(InClass)
1929     Выходит из ближайшего цикла или switch — break;
1930   Ветка EPermissionsContext::Pin
1931     Если (BlueprintEditorSettings->HasClassOnPinFiltering())
1933       Возвращает BlueprintEditorSettings->IsClassAllowedOnPin(InClass)
1935     Выходит из ближайшего цикла или switch — break;
1936   Ветка default
1937     Выходит из ближайшего цикла или switch — break;
1940 Возвращает true
```

<a id="sym-1009509"></a>

## FBlueprintActionDatabase::IsClassAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1943 · function

```
bool FBlueprintActionDatabase::IsClassAllowed(const FTopLevelAssetPath & InClassPath,EPermissionsContext InContext)
```

AST · строки 1943–1973

```
1945 Если (!InClassPath.IsValid())
1947   Возвращает false
1950 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
1952 Выбор ветви — switch(InContext)
1954   Ветка EPermissionsContext::Property
1955   Ветка EPermissionsContext::Node
1956   Ветка EPermissionsContext::Asset
1957     Если (BlueprintEditorSettings->HasClassPathFiltering())
1959       Возвращает BlueprintEditorSettings->IsClassPathAllowed(InClassPath)
1961     Выходит из ближайшего цикла или switch — break;
1962   Ветка EPermissionsContext::Pin
1963     Если (BlueprintEditorSettings->HasClassPathOnPinFiltering())
1965       Возвращает BlueprintEditorSettings->IsClassPathAllowedOnPin(InClassPath)
1967     Выходит из ближайшего цикла или switch — break;
1968   Ветка default
1969     Выходит из ближайшего цикла или switch — break;
1972 Возвращает true
```

<a id="sym-1009510"></a>

## FBlueprintActionDatabase::HasClassFiltering

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1975 · function

```
bool FBlueprintActionDatabase::HasClassFiltering()
```

AST · строки 1975–1982

```
1977 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
1978 Возвращает BlueprintEditorSettings->HasClassFiltering() || BlueprintEditorSettings->HasClassOnPinFiltering() || BlueprintEditorSettings->HasClassPathFiltering() || BlueprintEditorSettings->HasClassPathOnPinFiltering()
```

<a id="sym-1009511"></a>

## FBlueprintActionDatabase::IsFieldAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 1984 · function

```
bool FBlueprintActionDatabase::IsFieldAllowed(UField const * InField,EPermissionsContext InContext)
```

AST · строки 1984–2004

```
1986 Если (UFunction const* Function = Cast<UFunction>(InField))
1988   Возвращает IsFunctionAllowed(Function, InContext)
1990 Иначе
1990   Если (UEnum const* Enum = Cast<UEnum>(InField))
1992     Возвращает IsEnumAllowed(Enum, InContext)
1994   Иначе
1994     Если (UScriptStruct const* ScriptStruct = Cast<UScriptStruct>(InField))
1996       Возвращает IsStructAllowed(ScriptStruct, InContext)
1998     Иначе
1998       Если (UClass const* Class = Cast<UClass>(InField))
2000         Возвращает IsClassAllowed(Class, InContext)
2003 Возвращает true
```

<a id="sym-1009512"></a>

## FBlueprintActionDatabase::IsFunctionAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2006 · function

```
bool FBlueprintActionDatabase::IsFunctionAllowed(UFunction const * InFunction,EPermissionsContext InContext)
```

AST · строки 2006–2083

```
2008 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
2009 Объявляет — const FPathPermissionList& FunctionPermissions = BlueprintEditorSettings->GetFunctionPermissions();
2010 Объявляет — const FPathPermissionList& EnumPermissions = BlueprintEditorSettings->GetEnumPermissions();
2011 Объявляет — const FPathPermissionList& StructPermissions = BlueprintEditorSettings->GetStructPermissions();
2012 Объявляет — const FNamePermissionList& PinCategoryPermissions = BlueprintEditorSettings->GetPinCategoryPermissions();
2015 Если (FunctionPermissions.HasFiltering())
2017   Объявляет — TStringBuilder<256> ResultBuilder;
2018   Вызывает InFunction->GetPathName(nullptr, ResultBuilder)
2019   Если (!FunctionPermissions.PassesFilter(ResultBuilder.ToView()))
2021     Возвращает false
2025 Если (UClass* Class = InFunction->GetOuterUClass())
2027   Если (!IsClassAllowed(Class, EPermissionsContext::Asset))
2029     Вызывает UE_LOGF(LogBlueprint, Warning, "Function %ls was filtered because its class (%ls) was filtered", *InFunction->GetPathName(), *Class->GetName())
2030     Возвращает false
2035 Если (EnumPermissions.HasFiltering() || StructPermissions.HasFiltering() || PinCategoryPermissions.HasFiltering())
2037   Цикл — for (TFieldIterator<FProperty> PropertyIt(InFunction); PropertyIt; ++PropertyIt)
2039     Объявляет — FProperty* Property = *PropertyIt;
2040     Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
2042       Если (StructProperty->Struct)
2044         Если (!IsStructAllowed(StructProperty->Struct, EPermissionsContext::Pin))
2046           Вызывает UE_LOGF(LogBlueprint, Warning, "Function %ls was filtered because one of its parameters %ls (struct %ls) was filtered", *InFunction->GetPathName(), *Property->GetName(), *StructProperty->Struct->GetPathName())
2047           Возвращает false
2051     Иначе
2051       Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
2053         Если (UEnum* Enum = EnumProperty->GetEnum())
2055           Если (!IsEnumAllowed(Enum, EPermissionsContext::Pin))
2057             Вызывает UE_LOGF(LogBlueprint, Warning, "Function %ls was filtered because one of its parameters %ls (enum %ls) was filtered", *InFunction->GetPathName(), *Property->GetName(), *Enum->GetPathName())
2058             Возвращает false
2062       Иначе
2064         Объявляет — FEdGraphPinType PinType;
2065         Если (GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(Property, PinType))
2067           Если (!IsPinTypeAllowed(PinType))
2069             Вызывает UE_LOGF(LogBlueprint, Warning, "Function %ls was filtered because one of its parameters %ls (%ls) was filtered", *InFunction->GetPathName(), *Property->GetName(), *Property->GetCPPType())
2070             Возвращает false
2073         Иначе
2075           Вызывает UE_LOGF(LogBlueprint, Warning, "Function %ls was filtered because one of its parameters %ls (%ls) was not able to be converted to a pin", *InFunction->GetPathName(), *Property->GetName(), *Property->GetCPPType())
2076           Возвращает false
2082 Возвращает true
```

<a id="sym-1009513"></a>

## FBlueprintActionDatabase::IsEnumAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2085 · function

```
bool FBlueprintActionDatabase::IsEnumAllowed(UEnum const * InEnum,EPermissionsContext InContext)
```

AST · строки 2085–2095

```
2087 Объявляет — const FPathPermissionList& EnumPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetEnumPermissions();
2088 Если (EnumPermissions.HasFiltering())
2090   Объявляет — TStringBuilder<256> ResultBuilder;
2091   Вызывает InEnum->GetPathName(nullptr, ResultBuilder)
2092   Возвращает EnumPermissions.PassesFilter(ResultBuilder.ToView())
2094 Возвращает true
```

<a id="sym-1009514"></a>

## FBlueprintActionDatabase::IsEnumAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2097 · function

```
bool FBlueprintActionDatabase::IsEnumAllowed(const FTopLevelAssetPath & InEnumPath,EPermissionsContext InContext)
```

AST · строки 2097–2105

```
2099 Объявляет — const FPathPermissionList& EnumPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetEnumPermissions();
2100 Если (EnumPermissions.HasFiltering())
2102   Возвращает EnumPermissions.PassesFilter(InEnumPath.ToString())
2104 Возвращает true
```

<a id="sym-1009515"></a>

## FBlueprintActionDatabase::IsStructAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2107 · function

```
bool FBlueprintActionDatabase::IsStructAllowed(UScriptStruct const * InStruct,EPermissionsContext InContext)
```

AST · строки 2107–2117

```
2109 Объявляет — const FPathPermissionList& StructPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetStructPermissions();
2110 Если (StructPermissions.HasFiltering())
2112   Объявляет — TStringBuilder<256> ResultBuilder;
2113   Вызывает InStruct->GetPathName(nullptr, ResultBuilder)
2114   Возвращает StructPermissions.PassesFilter(ResultBuilder.ToView())
2116 Возвращает true
```

<a id="sym-1009516"></a>

## FBlueprintActionDatabase::IsStructAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2119 · function

```
bool FBlueprintActionDatabase::IsStructAllowed(const FTopLevelAssetPath & InStructPath,EPermissionsContext InContext)
```

AST · строки 2119–2127

```
2121 Объявляет — const FPathPermissionList& StructPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetStructPermissions();
2122 Если (StructPermissions.HasFiltering())
2124   Возвращает StructPermissions.PassesFilter(InStructPath.ToString())
2126 Возвращает true
```

<a id="sym-1009517"></a>

## FBlueprintActionDatabase::IsPinTypeAllowed

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabase.cpp, строка 2129 · function

```
bool FBlueprintActionDatabase::IsPinTypeAllowed(const FEdGraphPinType & InPinType,const FTopLevelAssetPath & InUnloadedAssetPath)
```

AST · строки 2129–2189

```
2132 Объявляет — const FNamePermissionList& PinCategoryPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetPinCategoryPermissions();
2133 Если (PinCategoryPermissions.HasFiltering())
2135   Если (!PinCategoryPermissions.PassesFilter(InPinType.PinCategory))
2137     Возвращает false
2140   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
2142     Если (InUnloadedAssetPath.IsValid())
2144       Возвращает IsStructAllowed(InUnloadedAssetPath, EPermissionsContext::Pin)
2146     Иначе
2146       Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InPinType.PinSubCategoryObject))
2148         Возвращает IsStructAllowed(ScriptStruct, EPermissionsContext::Pin)
2151   Иначе
2151     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Enum || InPinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
2153       Если (InUnloadedAssetPath.IsValid())
2155         Возвращает IsEnumAllowed(InUnloadedAssetPath, EPermissionsContext::Pin)
2157       Иначе
2157         Если (const UEnum* Enum = Cast<UEnum>(InPinType.PinSubCategoryObject))
2159           Возвращает IsEnumAllowed(Enum, EPermissionsContext::Pin)
2162     Иначе
2162       Если (InPinType.PinCategory == UEdGraphSchema_K2::AllObjectTypes || InPinType.PinCategory == UEdGraphSchema_K2::PC_Class || InPinType.PinCategory == UEdGraphSchema_K2::PC_Object || InPinType.PinCategory == UEdGraphSchema_K2::PC_Interface || InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass || InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
2169         Если (InUnloadedAssetPath.IsValid())
2171           Возвращает IsClassAllowed(InUnloadedAssetPath, EPermissionsContext::Pin)
2173         Иначе
2173           Если (const UClass* Class = Cast<UClass>(InPinType.PinSubCategoryObject))
2175             Возвращает IsClassAllowed(Class, EPermissionsContext::Pin)
2178       Иначе
2178         Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Delegate || InPinType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate)
2181           Если (const UFunction* PinSignature = FMemberReference::ResolveSimpleMemberReference<UFunction>(InPinType.PinSubCategoryMemberReference))
2183             Возвращает IsFunctionAllowed(PinSignature, EPermissionsContext::Pin)
2188 Возвращает true
```

<a id="sym-1009518"></a>

## BlueprintActionDatabaseRegistrarImpl::ResolveClassKey

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 38 · prototype

```
UObject const * BlueprintActionDatabaseRegistrarImpl::ResolveClassKey(UClass const * ClassKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009520)

<a id="sym-1009519"></a>

## BlueprintActionDatabaseRegistrarImpl::ResolveActionKey

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 39 · prototype

```
UObject const * BlueprintActionDatabaseRegistrarImpl::ResolveActionKey(UObject const * UserPassedKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009521)

<a id="sym-1009520"></a>

## BlueprintActionDatabaseRegistrarImpl::ResolveClassKey

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 43 · function

```
UObject const * BlueprintActionDatabaseRegistrarImpl::ResolveClassKey(UClass const * ClassKey)
```

AST · строки 43–51

```
45 Объявляет — UObject const* ResolvedKey = ClassKey;
46 Если (UBlueprintGeneratedClass const* BlueprintClass = Cast<UBlueprintGeneratedClass>(ClassKey))
48   Записывает в ResolvedKey значение CastChecked<UBlueprint>(BlueprintClass->ClassGeneratedBy.Get(), ECastCheckedType::NullAllowed)
50 Возвращает ResolvedKey
```

<a id="sym-1009521"></a>

## BlueprintActionDatabaseRegistrarImpl::ResolveActionKey

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 54 · function

```
UObject const * BlueprintActionDatabaseRegistrarImpl::ResolveActionKey(UObject const * UserPassedKey)
```

AST · строки 54–80

```
56 Объявляет — UObject const* ResolvedKey = nullptr;
57 Если (UClass const* Class = Cast<UClass>(UserPassedKey))
59   Записывает в ResolvedKey значение ResolveClassKey(Class)
70 Иначе
70   Если (UserPassedKey->IsAsset())
72     Записывает в ResolvedKey значение UserPassedKey
74   Иначе
74     Если (UField const* MemberField = Cast<UField>(UserPassedKey))
76       Записывает в ResolvedKey значение ResolveClassKey(MemberField->GetOwnerClass())
79 Возвращает ResolvedKey
```

<a id="sym-1009522"></a>

## FBlueprintActionDatabaseRegistrar::FBlueprintActionDatabaseRegistrar

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 87 · function

```
FBlueprintActionDatabaseRegistrar::FBlueprintActionDatabaseRegistrar(FActionRegistry & Database,FUnloadedActionRegistry & UnloadedDatabase,FPrimingQueue & PrimingQueue,TSubclassOf<UEdGraphNode> DefaultKey)
```

AST · строки 87–95

```
88 Инициализирует — : GeneratingClass(DefaultKey) , ActionDatabase(Database) , UnloadedActionDatabase(UnloadedDatabase) , ActionKeyFilter(nullptr) , ActionPrimingQueue(PrimingQueue)
94 Записывает в AssetTools значение &FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get()
```

<a id="sym-1009523"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 98 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 98–124

```
100 Объявляет — UField const* ActionKey = GeneratingClass;
104 Объявляет — const UField* MemberField = FBlueprintNodeSpawnerUtils::GetAssociatedFunction(NodeSpawner);
105 Если (!MemberField)
107   Объявляет — const FProperty* MemberProperty = FBlueprintNodeSpawnerUtils::GetAssociatedProperty(NodeSpawner);
108   Если (MemberProperty)
110     Записывает в MemberField значение MemberProperty->GetOwnerUField()
113 Если (MemberField)
115   Записывает в ActionKey значение MemberField
118 Если (!FBlueprintActionDatabase::IsFieldAllowed(ActionKey, FBlueprintActionDatabase::EPermissionsContext::Asset))
120   Возвращает false
123 Возвращает AddActionToDatabase(ActionKey, NodeSpawner)
```

<a id="sym-1009524"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 127 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UClass const * ClassOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 127–140

```
129 Если (!FBlueprintActionDatabase::IsClassAllowed(ClassOwner, FBlueprintActionDatabase::EPermissionsContext::Asset))
131   Возвращает false
139 Возвращает AddActionToDatabase(ClassOwner, NodeSpawner)
```

<a id="sym-1009525"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 143 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UEnum const * EnumOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 143–156

```
145 Если (!FBlueprintActionDatabase::IsEnumAllowed(EnumOwner, FBlueprintActionDatabase::EPermissionsContext::Asset))
147   Возвращает false
155 Возвращает AddActionToDatabase(EnumOwner, NodeSpawner)
```

<a id="sym-1009526"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 159 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UScriptStruct const * StructOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 159–172

```
161 Если (!FBlueprintActionDatabase::IsStructAllowed(StructOwner, FBlueprintActionDatabase::EPermissionsContext::Asset))
163   Возвращает false
171 Возвращает AddActionToDatabase(StructOwner, NodeSpawner)
```

<a id="sym-1009527"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 175 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UField const * FieldOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 175–188

```
177 Если (!FBlueprintActionDatabase::IsFieldAllowed(FieldOwner, FBlueprintActionDatabase::EPermissionsContext::Asset))
179   Возвращает false
187 Возвращает AddActionToDatabase(FieldOwner, NodeSpawner)
```

<a id="sym-1009528"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 191 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UObject const * AssetOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 191–206

```
193 Если (AssetTools && !AssetTools->IsAssetClassSupported(AssetOwner->GetClass()))
195   Возвращает false
204 Вызывает check(AssetOwner->IsAsset())
205 Возвращает AddActionToDatabase(AssetOwner, NodeSpawner)
```

<a id="sym-1009529"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 209 · function

```
bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(FAssetData const & AssetDataOwner,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 209–229

```
211 Объявляет — bool bReturnResult = false;
215 Если (AssetDataOwner.IsAssetLoaded())
217   Записывает в bReturnResult значение AddBlueprintAction(AssetDataOwner.GetAsset(), NodeSpawner)
219 Иначе
221   Записывает в bReturnResult значение AddBlueprintAction(NodeSpawner->NodeClass, NodeSpawner)
222   Если (bReturnResult)
224     Объявляет — auto& ActionList = UnloadedActionDatabase.FindOrAdd(AssetDataOwner.GetSoftObjectPath());
225     Вызывает ActionList.Add(NodeSpawner)
228 Возвращает bReturnResult
```

<a id="sym-1009530"></a>

## FBlueprintActionDatabaseRegistrar::IsOpenForRegistration

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 232 · function

```
bool FBlueprintActionDatabaseRegistrar::IsOpenForRegistration(UObject const * OwnerKey)
```

AST · строки 232–240

```
234 Объявляет — UObject const* ActionKey = BlueprintActionDatabaseRegistrarImpl::ResolveActionKey(OwnerKey);
235 Если (ActionKey == nullptr)
237   Записывает в ActionKey значение GeneratingClass
239 Возвращает (ActionKey != nullptr) && ((ActionKeyFilter == nullptr) || (ActionKeyFilter == ActionKey) || (ActionKeyFilter == OwnerKey))
```

<a id="sym-1009531"></a>

## FBlueprintActionDatabaseRegistrar::IsOpenForRegistration

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 243 · function

```
bool FBlueprintActionDatabaseRegistrar::IsOpenForRegistration(FAssetData const & AssetKey)
```

AST · строки 243–251

```
245 Объявляет — UObject const* OwnerKey = GeneratingClass;
246 Если (AssetKey.IsAssetLoaded())
248   Записывает в OwnerKey значение AssetKey.GetAsset()
250 Возвращает IsOpenForRegistration(OwnerKey)
```

<a id="sym-1009532"></a>

## FBlueprintActionDatabaseRegistrar::RegisterStructActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 254 · function

```
int32 FBlueprintActionDatabaseRegistrar::RegisterStructActions(const FMakeStructSpawnerDelegate & MakeActionCallback)
```

AST · строки 254–303

```
256 Объявляет — int32 RegisteredCount = 0;
258 Объявляет — const FPathPermissionList& Permissions = GetMutableDefault<UBlueprintEditorSettings>()->GetStructPermissions();
260 Объявляет — auto RegisterStruct = [this, &MakeActionCallback, &RegisteredCount, &Permissions](const UScriptStruct* InStruct) { if ((InStruct->StructFlags & STRUCT_NewerVersionExists) == 0) { if (Permissions.HasFiltering()) { TStringBuilder<256> ResultBuilder; InStruct->GetPathName(nullptr, ResultBuilder); if (!Permissions.PassesFilter(ResultBuilder.ToView())) { return; } } if (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(InStruct)) { RegisteredCount += (int32)AddActionToDatabase(InStruct, NewAction); } } };
285 Если (const UObject* RegistrarTarget = GetActionKeyFilter())
287   Если (const UScriptStruct* StructAsset = Cast<UScriptStruct>(RegistrarTarget))
289     Вызывает check(IsOpenForRegistration(StructAsset))
290     Вызывает RegisterStruct(StructAsset)
294 Иначе
296   Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
298     Объявляет — UScriptStruct const* Struct = (*StructIt);
299     Вызывает RegisterStruct(Struct)
302 Возвращает RegisteredCount
```

<a id="sym-1009533"></a>

## FBlueprintActionDatabaseRegistrar::RegisterStructActions::__anon01ba31270102

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 261 · function

```
FBlueprintActionDatabaseRegistrar::RegisterStructActions::__anon01ba31270102(const UScriptStruct* InStruct)
```

Лямбда AST · строки 261–279

```
260 Захват лямбды — [this, &MakeActionCallback, &RegisteredCount, &Permissions]
262 Если ((InStruct->StructFlags & STRUCT_NewerVersionExists) == 0)
264   Если (Permissions.HasFiltering())
266     Объявляет — TStringBuilder<256> ResultBuilder;
267     Вызывает InStruct->GetPathName(nullptr, ResultBuilder)
268     Если (!Permissions.PassesFilter(ResultBuilder.ToView()))
270       Завершает вызов без значения
274   Если (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(InStruct))
276     Обновляет RegisteredCount операцией += с (int32)AddActionToDatabase(InStruct, NewAction)
```

<a id="sym-1009534"></a>

## FBlueprintActionDatabaseRegistrar::RegisterEnumActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 306 · function

```
int32 FBlueprintActionDatabaseRegistrar::RegisterEnumActions(const FMakeEnumSpawnerDelegate & MakeActionCallback)
```

AST · строки 306–356

```
308 Объявляет — int32 RegisteredCount = 0;
310 Объявляет — const FPathPermissionList& Permissions = GetMutableDefault<UBlueprintEditorSettings>()->GetEnumPermissions();
312 Объявляет — auto RegisterEnum = [this, &MakeActionCallback, &RegisteredCount, &Permissions](const UEnum* InEnum) { if (!InEnum->HasAnyEnumFlags(EEnumFlags::NewerVersionExists) && UEdGraphSchema_K2::IsAllowableBlueprintVariableType(InEnum)) { if (Permissions.HasFiltering()) { TStringBuilder<256> ResultBuilder; InEnum->GetPathName(nullptr, ResultBuilder); if (!Permissions.PassesFilter(ResultBuilder.ToView())) { return; } } if (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(InEnum)) { RegisteredCount += (int32)AddActionToDatabase(InEnum, NewAction); } } };
333 Если (const UObject* RegistrarTarget = GetActionKeyFilter())
335   Если (const UClass* TargetClass = Cast<UClass>(RegistrarTarget))
337     Цикл — for (TFieldIterator<UEnum> EnumIt(TargetClass, EFieldIteratorFlags::ExcludeSuper); EnumIt; ++EnumIt)
339       Вызывает RegisterEnum(*EnumIt)
342   Иначе
342     Если (const UEnum* TargetEnum = Cast<UEnum>(RegistrarTarget))
344       Вызывает RegisterEnum(TargetEnum)
347 Иначе
349   Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
351     Вызывает RegisterEnum(*EnumIt)
355 Возвращает RegisteredCount
```

<a id="sym-1009535"></a>

## FBlueprintActionDatabaseRegistrar::RegisterEnumActions::__anon01ba31270202

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 313 · function

```
FBlueprintActionDatabaseRegistrar::RegisterEnumActions::__anon01ba31270202(const UEnum* InEnum)
```

Лямбда AST · строки 313–331

```
312 Захват лямбды — [this, &MakeActionCallback, &RegisteredCount, &Permissions]
314 Если (!InEnum->HasAnyEnumFlags(EEnumFlags::NewerVersionExists) && UEdGraphSchema_K2::IsAllowableBlueprintVariableType(InEnum))
316   Если (Permissions.HasFiltering())
318     Объявляет — TStringBuilder<256> ResultBuilder;
319     Вызывает InEnum->GetPathName(nullptr, ResultBuilder)
320     Если (!Permissions.PassesFilter(ResultBuilder.ToView()))
322       Завершает вызов без значения
326   Если (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(InEnum))
328     Обновляет RegisteredCount операцией += с (int32)AddActionToDatabase(InEnum, NewAction)
```

<a id="sym-1009536"></a>

## FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 359 · function

```
int32 FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions(const UClass * TargetType,const FMakeFuncSpawnerDelegate & MakeActionCallback)
```

AST · строки 359–438

```
361 Операция — struct RegisterClassFactoryActions_Utils { static bool IsFactoryMethod(const UFunction* Function, const UClass* InTargetType) { if (!Function->HasAnyFunctionFlags(FUNC_Static)) { return false; } if (!Function->GetOwnerClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists) && (!Function->HasMetaData(FBlueprintMetadata::MD_DeprecatedFunction) || GetDefault<UBlueprintEditorSettings>()->bExposeDeprecatedFunctions)) { FObjectProperty* ReturnProperty = CastField<FObjectProperty>(Function->GetReturnProperty()); // see if the function is a static factory method bool const bIsFactoryMethod = (ReturnProperty != nullptr) && (ReturnProperty->PropertyClass != nullptr) && ReturnProperty->PropertyClass->IsChildOf(InTargetType); return bIsFactoryMethod; } else { return false; } } }
387 Объявляет — int32 RegisteredCount = 0;
388 Если (const UObject* RegistrarTarget = GetActionKeyFilter())
390   Если (const UClass* TargetClass = Cast<UClass>(RegistrarTarget))
392     Если (!TargetClass->HasAnyClassFlags(CLASS_Abstract) && !TargetClass->IsChildOf(TargetType))
394       Цикл — for (TFieldIterator<UFunction> FuncIt(TargetClass, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
396         Объявляет — UFunction* Function = *FuncIt;
397         Если (!RegisterClassFactoryActions_Utils::IsFactoryMethod(Function, TargetType))
399           Переходит к следующей итерации — continue;
401         Иначе
401           Если (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(Function))
403             Обновляет RegisteredCount операцией += с (int32)AddBlueprintAction(Function, NewAction)
409 Иначе
415   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
417     Объявляет — UClass* Class = *ClassIt;
418     Если (Class->HasAnyClassFlags(CLASS_Abstract) || !Class->IsChildOf(TargetType))
420       Переходит к следующей итерации — continue;
423     Цикл — for (TFieldIterator<UFunction> FuncIt(Class, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
425       Объявляет — UFunction* Function = *FuncIt;
426       Если (!RegisterClassFactoryActions_Utils::IsFactoryMethod(Function, TargetType))
428         Переходит к следующей итерации — continue;
430       Иначе
430         Если (UBlueprintNodeSpawner* NewAction = MakeActionCallback.Execute(Function))
432           Обновляет RegisteredCount операцией += с (int32)AddBlueprintAction(Function, NewAction)
437 Возвращает 0
```

<a id="sym-1009537"></a>

## FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions::RegisterClassFactoryActions_Utils::IsFactoryMethod

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 363 · function

```
bool FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions::RegisterClassFactoryActions_Utils::IsFactoryMethod(const UFunction * Function,const UClass * InTargetType)
```

AST · строки 363–384

```
365 Если (!Function->HasAnyFunctionFlags(FUNC_Static))
367   Возвращает false
370 Если (!Function->GetOwnerClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists) && (!Function->HasMetaData(FBlueprintMetadata::MD_DeprecatedFunction) || GetDefault<UBlueprintEditorSettings>()->bExposeDeprecatedFunctions))
373   Объявляет — FObjectProperty* ReturnProperty = CastField<FObjectProperty>(Function->GetReturnProperty());
375   Объявляет — bool const bIsFactoryMethod = (ReturnProperty != nullptr) && (ReturnProperty->PropertyClass != nullptr) && ReturnProperty->PropertyClass->IsChildOf(InTargetType);
378   Возвращает bIsFactoryMethod
380 Иначе
382   Возвращает false
```

<a id="sym-1009538"></a>

## FBlueprintActionDatabaseRegistrar::AddActionToDatabase

Source/Editor/BlueprintGraph/Private/BlueprintActionDatabaseRegistrar.cpp, строка 441 · function

```
bool FBlueprintActionDatabaseRegistrar::AddActionToDatabase(UObject const * ActionKey,UBlueprintNodeSpawner * NodeSpawner)
```

AST · строки 441–464

```
443 Вызывает ensureMsgf(GeneratingClass == nullptr || NodeSpawner->NodeClass == GeneratingClass, TEXT("We expect a nodes to add only spawners for its own type... Maybe a sub-class is adding nodes it shouldn't?"))
444 Если (IsOpenForRegistration(ActionKey))
446   Записывает в ActionKey значение BlueprintActionDatabaseRegistrarImpl::ResolveActionKey(ActionKey)
447   Если (ActionKey == nullptr)
449     Записывает в ActionKey значение GeneratingClass
451   Объявляет — FBlueprintActionDatabase::FActionList& ActionList = ActionDatabase.FindOrAdd(ActionKey);
453   Объявляет — int32* QueuedIndex = ActionPrimingQueue.Find(ActionKey);
454   Если (QueuedIndex == nullptr)
456     Объявляет — int32 PrimingIndex = ActionList.Num();
457     Вызывает ActionPrimingQueue.Add(ActionKey, PrimingIndex)
460   Вызывает ActionList.Add(NodeSpawner)
461   Возвращает true
463 Возвращает false
```

<a id="sym-1009539"></a>

## BlueprintActionFilterImpl::GetAuthoritativeBlueprintClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 68 · prototype

```
UClass * BlueprintActionFilterImpl::GetAuthoritativeBlueprintClass(UBlueprint const * const Blueprint)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009583)

Комментарий исходника

```
Blueprints have several classes associated with them (the skeleton, for
UI reflection, and the full generated class). This retrieves the 
"authoritative" one for comparisons and queries.

@param  Blueprint	The blueprint you want a class for.
@return The authoritative class for the specified blueprint.
```

<a id="sym-1009540"></a>

## BlueprintActionFilterImpl::IsClassOfType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 80 · prototype

```
bool BlueprintActionFilterImpl::IsClassOfType(UClass const * ClassToTest,UClass const * TypeToCheckFor,bool const bNeedsExactMatch=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009584)

Комментарий исходника

```
Since objects (like a blueprint) can have multiple classes (skeleton, 
generated, etc.), this utility method provides a way to compare two 
classes and ensure both are using the same class type.

@param  ClassToTest		The class you're querying for.
@param  TypeToCheckFor	The type you want to test for (this is asking "is ClassToTest a TypeToCheckFor class?")
@param  bNeedsExactMatch	Optional parameter. If false, will check IsChildOf() and ImplementsInterface(), otherwise it just checks for equivalence.
@return True if the ClassToTest is the same type as (or inherited from) TypeToCheckFor.
```

<a id="sym-1009541"></a>

## BlueprintActionFilterImpl::FindInheritedInterfaceClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 91 · prototype

```
UClass const * BlueprintActionFilterImpl::FindInheritedInterfaceClass(UClass const * SubClass,TSubclassOf<UInterface> Interface)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009585)

Комментарий исходника

```
This not only tells you if an interface is implemented by a class, but 
walks the class inheritance chain to find out which super class actually 
adds the interface.

@param  SubClass		The class you're querying for.
@param  Interface	The interface you want to look for.
@return Null if the class doesn't implement the function, otherwise the super class that adds it (could be the class passed in).
```

<a id="sym-1009542"></a>

## BlueprintActionFilterImpl::GetHiddenFieldPaths

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 98 · prototype

```
const TArray<FString> & BlueprintActionFilterImpl::GetHiddenFieldPaths()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009586)

Комментарий исходника

```
@return
```

<a id="sym-1009543"></a>

## BlueprintActionFilterImpl::GetHiddenNodeTypes

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 105 · prototype

```
const TArray<TSubclassOf<UEdGraphNode>> & BlueprintActionFilterImpl::GetHiddenNodeTypes()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009587)

Комментарий исходника

```
@return
```

<a id="sym-1009544"></a>

## BlueprintActionFilterImpl::IsImpure

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 114 · prototype

```
bool BlueprintActionFilterImpl::IsImpure(FBlueprintActionInfo & NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009588)

Комментарий исходника

```
Utility method to check and see if the specified node-spawner would 
produce an impure node.

@param  NodeSpawner	The action you want to query.
@return True if the action will spawn an impure node, false if not (or unknown).
```

<a id="sym-1009545"></a>

## BlueprintActionFilterImpl::IsLatent

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 123 · prototype

```
bool BlueprintActionFilterImpl::IsLatent(FBlueprintActionInfo & NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009589)

Комментарий исходника

```
Utility method to check and see if the specified node-spawner would 
produce a latent node.

@param  NodeSpawner	The action you want to query.
@return True if the action will spawn a latent node, false if not (or unknown).
```

<a id="sym-1009546"></a>

## BlueprintActionFilterImpl::IsGloballyAccessible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 133 · prototype

```
bool BlueprintActionFilterImpl::IsGloballyAccessible(FFieldVariant Field)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009590)

Комментарий исходника

```
Utility method to check and see if the specified field is a public global
or static field (that is has a persistent extent that span's the 
program's lifetime).

@param  Field	The field you want to check.
@return True if the field is global/static (and public), false if it has a limited extent (or is private/protected).
```

<a id="sym-1009547"></a>

## BlueprintActionFilterImpl::IsEventUnimplementable

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 143 · prototype

```
bool BlueprintActionFilterImpl::IsEventUnimplementable(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009591)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would
produce an event that does NOT belong to the specified blueprint.

@param  Filter			Holds the blueprint context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the node-spawner would produce an event incompatible with the specified blueprint(s).
```

<a id="sym-1009548"></a>

## BlueprintActionFilterImpl::IsFieldInaccessible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 154 · prototype

```
bool BlueprintActionFilterImpl::IsFieldInaccessible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009592)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner has an 
associated field that is not accessible by the blueprint (it's private or
protected).

@param  Filter			Holds the blueprint context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the node-spawner is associated with a private field.
```

<a id="sym-1009549"></a>

## BlueprintActionFilterImpl::IsRestrictedClassMember

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 165 · prototype

```
bool BlueprintActionFilterImpl::IsRestrictedClassMember(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009593)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner has an 
associated class that is "restricted" and thusly, hidden from the 
blueprint.

@param  Filter			Holds the blueprint context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the node-spawner belongs to a class that is restricted to certain blueprints (not this one).
```

<a id="sym-1009550"></a>

## BlueprintActionFilterImpl::IsAssetPermissionNotGranted

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 176 · prototype

```
bool BlueprintActionFilterImpl::IsAssetPermissionNotGranted(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009594)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce an asset-related action that cannot be accessed according to 
asset permissions

@param  Filter			Holds the blueprint context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a variable-set node for a read-only property.
```

<a id="sym-1009551"></a>

## BlueprintActionFilterImpl::IsPermissionNotGranted

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 187 · prototype

```
bool BlueprintActionFilterImpl::IsPermissionNotGranted(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009595)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce a variable-set node when the property is read-only (in this
blueprint).

@param  Filter			Holds the blueprint context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a variable-set node for a read-only property.
```

<a id="sym-1009552"></a>

## BlueprintActionFilterImpl::IsDeprecated

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 197 · prototype

```
bool BlueprintActionFilterImpl::IsDeprecated(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009596)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce a node (or comes from an associated class) that is deprecated.

@param  Filter			Filter context (unused) for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a node that is deprecated.
```

<a id="sym-1009553"></a>

## BlueprintActionFilterImpl::IsPropertyAccessorNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 207 · prototype

```
bool BlueprintActionFilterImpl::IsPropertyAccessorNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009602)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce a node (or comes from an associated class) that is deprecated.

@param  Filter			Filter context (unused) for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a node that is deprecated.
```

<a id="sym-1009554"></a>

## BlueprintActionFilterImpl::IsThreadSafetyIncompatible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 217 · prototype

```
bool BlueprintActionFilterImpl::IsThreadSafetyIncompatible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009603)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would produce a node with thread safety
characteristics that are incompatible with the specification of the containing graph. 

@param  Filter			Filter context (unused) for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a node that has incompatible thread safety.
```

<a id="sym-1009555"></a>

## BlueprintActionFilterImpl::IsIncompatibleImpureNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 227 · prototype

```
bool BlueprintActionFilterImpl::IsIncompatibleImpureNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009604)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce an impure node, incompatible with the specified graphs.

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn an impure node (and the graph doesn't allow them).
```

<a id="sym-1009556"></a>

## BlueprintActionFilterImpl::IsIncompatibleLatentNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 237 · prototype

```
bool BlueprintActionFilterImpl::IsIncompatibleLatentNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009605)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce a latent node, incompatible with the specified graph.

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a node (and the graph wouldn't allow it).
```

<a id="sym-1009557"></a>

## BlueprintActionFilterImpl::IsIncompatibleWithGraphType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 247 · prototype

```
bool BlueprintActionFilterImpl::IsIncompatibleWithGraphType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009606)

Комментарий исходника

```
Rejection test that checks to see if the supplied node-spawner would 
produce a node incompatible with the specified graph.

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would spawn a node (and the graph wouldn't allow it).
```

<a id="sym-1009558"></a>

## BlueprintActionFilterImpl::IsRejectedGlobalField

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 257 · prototype

```
bool BlueprintActionFilterImpl::IsRejectedGlobalField(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009598)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner has any associated
"non-target" fields that are global/static.

@param  Filter			Holds the TagetClass context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action should be rejected.
```

<a id="sym-1009559"></a>

## BlueprintActionFilterImpl::IsNonImportedObject

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 267 · prototype

```
bool BlueprintActionFilterImpl::IsNonImportedObject(FBlueprintActionFilter const & Filter,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009597)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner represents an object
that does NOT exist within the scope of the editor's current import set.

@param  Filter			The filter context for this test.
@param  InObject			The associated object you wish to query.
@return True if the action is associated with an object that is not included in any imported or global namespace.
```

<a id="sym-1009560"></a>

## BlueprintActionFilterImpl::IsNonTargetMember

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 278 · prototype

```
bool BlueprintActionFilterImpl::IsNonTargetMember(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009599)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner is associated with 
a field that belongs to a class that is not allowed (ignores global/
static fields).

@param  Filter					Holds the class context for this test.
@param  BlueprintAction			The action you wish to query.
@return True if the action is associated with a non-allowed class member.
```

<a id="sym-1009561"></a>

## BlueprintActionFilterImpl::IsFieldCategoryHidden

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 288 · prototype

```
bool BlueprintActionFilterImpl::IsFieldCategoryHidden(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009600)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner is associated with 
a field that is hidden from the specified blueprint (via metadata).

@param  Filter			Holds the class context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action is associated with a hidden field.
```

<a id="sym-1009562"></a>

## BlueprintActionFilterImpl::IsActionHiddenByConfig

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 297 · prototype

```
bool BlueprintActionFilterImpl::IsActionHiddenByConfig(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009601)

Комментарий исходника

```
@param  Filter    
@param  BlueprintAction    
@return
```

<a id="sym-1009563"></a>

## BlueprintActionFilterImpl::IsFilteredNodeType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 307 · prototype

```
bool BlueprintActionFilterImpl::IsFilteredNodeType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009607)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner would produce a 
node type that isn't allowed

@param  Filter				Holds the class context for this test.
@param  BlueprintAction		The action you wish to query.
@return True if the action would produce a denied node.
```

<a id="sym-1009564"></a>

## BlueprintActionFilterImpl::IsUnBoundBindingSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 318 · prototype

```
bool BlueprintActionFilterImpl::IsUnBoundBindingSpawner(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009608)

Комментарий исходника

```
Rejection test that checks to see if the node-spawner is tied to a 
specific object that is not currently selected.


@param  Filter			Holds the selected object context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action would produce a bound node, tied to an object that isn't selected.
```

<a id="sym-1009565"></a>

## BlueprintActionFilterImpl::IsOutOfScopeLocalVariable

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 327 · prototype

```
bool BlueprintActionFilterImpl::IsOutOfScopeLocalVariable(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009609)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009566"></a>

## BlueprintActionFilterImpl::IsLevelScriptActionValid

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 336 · prototype

```
bool BlueprintActionFilterImpl::IsLevelScriptActionValid(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009610)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009567"></a>

## BlueprintActionFilterImpl::IsSchemaIncompatible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 345 · prototype

```
bool BlueprintActionFilterImpl::IsSchemaIncompatible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009611)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009568"></a>

## BlueprintActionFilterImpl::HasMatchingPin

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 354 · prototype

```
bool BlueprintActionFilterImpl::HasMatchingPin(FBlueprintActionInfo & BlueprintAction,UEdGraphPin const * Pin)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009614)

Комментарий исходника

```
@param  BlueprintAction	
@param  Pin	
@return
```

<a id="sym-1009569"></a>

## BlueprintActionFilterImpl::IsPinCompatibleWithTargetSelf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 363 · prototype

```
bool BlueprintActionFilterImpl::IsPinCompatibleWithTargetSelf(UEdGraphPin const * Pin,FBlueprintActionInfo & MemberNodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009615)

Комментарий исходника

```
@param  Pin	
@param  MemberNodeSpawner
@return
```

<a id="sym-1009570"></a>

## BlueprintActionFilterImpl::IsFunctionMissingPinParam

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 372 · prototype

```
bool BlueprintActionFilterImpl::IsFunctionMissingPinParam(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009616)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009571"></a>

## BlueprintActionFilterImpl::ArrayFunctionHasParamOfType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 377 · prototype

```
bool BlueprintActionFilterImpl::ArrayFunctionHasParamOfType(const UFunction * ArrayFunction,UEdGraph const * InGraph,const FEdGraphPinType & DesiredPinType,bool bWantOutput)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009617)

<a id="sym-1009572"></a>

## BlueprintActionFilterImpl::IsMissmatchedPropertyType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 386 · prototype

```
bool BlueprintActionFilterImpl::IsMissmatchedPropertyType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009619)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009573"></a>

## BlueprintActionFilterImpl::IsMissingMatchingPinParam

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 395 · prototype

```
bool BlueprintActionFilterImpl::IsMissingMatchingPinParam(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009620)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009574"></a>

## BlueprintActionFilterImpl::IsNotSubClassCast

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 405 · prototype

```
bool BlueprintActionFilterImpl::IsNotSubClassCast(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009621)

Комментарий исходника

```
Dynamic casts should only show results for casting to classes that the 
context pin is a child of (and not itself).

@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009575"></a>

## BlueprintActionFilterImpl::IsNodeTemplateSelfFiltered

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 415 · prototype

```
bool BlueprintActionFilterImpl::IsNodeTemplateSelfFiltered(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009622)

Комментарий исходника

```
Rejection test that checks if the NodeTemplate (if any)
decides to filter itself out of the action list

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return
```

<a id="sym-1009576"></a>

## BlueprintActionFilterImpl::IsIncompatibleAnimNotification

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 425 · prototype

```
bool BlueprintActionFilterImpl::IsIncompatibleAnimNotification(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009623)

Комментарий исходника

```
Rejection test that checks if the skeleton associated with the current blueprint
will raise any of the available anim notification events

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action is an animnotification that is incompatible with the current skeleton
```

<a id="sym-1009577"></a>

## BlueprintActionFilterImpl::IsExtraneousInterfaceCall

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 434 · prototype

```
bool BlueprintActionFilterImpl::IsExtraneousInterfaceCall(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009624)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1009578"></a>

## BlueprintActionFilterImpl::IsIncompatibleMacroInstance

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 443 · prototype

```
bool BlueprintActionFilterImpl::IsIncompatibleMacroInstance(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009625)

Комментарий исходника

```
Rejection test that checks if a macro instance is incompatible with the current graph context

@param  Filter			Holds the graph context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the macro instance is incompatible with the current graph context
```

<a id="sym-1009579"></a>

## BlueprintActionFilterImpl::IsStaleFieldAction

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 453 · prototype

```
bool BlueprintActionFilterImpl::IsStaleFieldAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009626)

Комментарий исходника

```
Rejection test to help unblock common crashes, where programmers forget 
to refresh the BlueprintActionDatabase when a blueprint has been re-compiled.

@param  Filter			Holds the action/field context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action is stale (associated with a TRASH or REINST class).
```

<a id="sym-1009580"></a>

## BlueprintActionFilterImpl::IsHiddenInNonEditorBlueprint

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 463 · prototype

```
bool BlueprintActionFilterImpl::IsHiddenInNonEditorBlueprint(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009627)

Комментарий исходника

```
Rejection test whether editor module functionality should be filtered out for 
this specific blueprint (relies on whether or not base class is part of an editor module).

@param  Filter			Holds the action/field context for this test.
@param  BlueprintAction	The action you wish to query.
@return True if the action is invalid to use in the current blueprint
```

<a id="sym-1009581"></a>

## BlueprintActionFilterImpl::FilterTestFuncPtrToFuncName

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 481 · function

```
const FString & BlueprintActionFilterImpl::FilterTestFuncPtrToFuncName(uint64 TestFuncPtr)
```

Границы Ctags · строки 481–497

```
483 Объявляет — static TMap<uint64, FString> FuncPtrToFuncNameMap;
485 Объявляет — const FString* FuncNamePtr = FuncPtrToFuncNameMap.Find(TestFuncPtr);
486 Если (!FuncNamePtr)
488   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FilterTestProfile_FuncPtrToFuncName)
490   Объявляет — FProgramCounterSymbolInfo SymbolInfo;
491   Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(TestFuncPtr, SymbolInfo)
493   Записывает в FuncNamePtr значение &FuncPtrToFuncNameMap.Add(TestFuncPtr, SymbolInfo.FunctionName)
496 Возвращает *FuncNamePtr
```

<a id="sym-1009582"></a>

## BlueprintActionFilterImpl::FilterTestFuncPtrToCpuSpecId

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 499 · function

```
uint32 BlueprintActionFilterImpl::FilterTestFuncPtrToCpuSpecId(uint64 TestFuncPtr)
```

AST · строки 499–511

```
501 Объявляет — static TMap<uint64, uint32> FuncPtrToCpuSpecIdMap;
503 Объявляет — uint32* CpuSpecIdPtr = FuncPtrToCpuSpecIdMap.Find(TestFuncPtr);
504 Если (!CpuSpecIdPtr)
506   Вызывает check(UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
507   Записывает в CpuSpecIdPtr значение &FuncPtrToCpuSpecIdMap.Add(TestFuncPtr, FCpuProfilerTrace::OutputEventType(*FilterTestFuncPtrToFuncName(TestFuncPtr)))
510 Возвращает *CpuSpecIdPtr
```

<a id="sym-1009583"></a>

## BlueprintActionFilterImpl::GetAuthoritativeBlueprintClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 516 · function

```
UClass * BlueprintActionFilterImpl::GetAuthoritativeBlueprintClass(UBlueprint const * const Blueprint)
```

AST · строки 516–545

```
518 Объявляет — UClass* BpClass = (Blueprint->SkeletonGeneratedClass != nullptr) ? Blueprint->SkeletonGeneratedClass : Blueprint->GeneratedClass;
521 Если (BpClass == nullptr)
523   Записывает в BpClass значение Blueprint->ParentClass
526 Объявляет — UClass* AuthoritativeClass = BpClass;
527 Если (BpClass != nullptr)
529   Если (ensureMsgf(!BpClass->GetClass()->IsChildOf<UBlueprintGeneratedClass>() || BpClass->ClassGeneratedBy , TEXT("Ambiguous Blueprint: '%s'; with skeleton: %s (%s), class: %s (%s), and parent: %s (%s) - authoratative class: %s (%s)") , *Blueprint->GetPathName() , Blueprint->SkeletonGeneratedClass ? *Blueprint->SkeletonGeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->SkeletonGeneratedClass ? *Blueprint->SkeletonGeneratedClass->GetClass()->GetName() : TEXT("N/A") , Blueprint->GeneratedClass ? *Blueprint->GeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->GeneratedClass ? *Blueprint->GeneratedClass->GetClass()->GetName() : TEXT("N/A") , Blueprint->ParentClass ? *Blueprint->ParentClass->GetName() : TEXT("[NULL]") , Blueprint->ParentClass ? *Blueprint->ParentClass->GetClass()->GetName() : TEXT("N/A") , BpClass ? *BpClass->GetName() : TEXT("[NULL]") , BpClass ? *BpClass->GetClass()->GetName() : TEXT("N/A")) )
541     Записывает в AuthoritativeClass значение BpClass->GetAuthoritativeClass()
544 Возвращает AuthoritativeClass
```

<a id="sym-1009584"></a>

## BlueprintActionFilterImpl::IsClassOfType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 548 · function

```
bool BlueprintActionFilterImpl::IsClassOfType(UClass const * ClassToTest,UClass const * TypeToCheckFor,bool const bNeedsExactMatch)
```

AST · строки 548–566

```
554 Объявляет — UClass const* AuthoritativeTestClass = const_cast<UClass*>(ClassToTest)->GetAuthoritativeClass();
555 Объявляет — UClass const* AuthoritativeToTestFor = const_cast<UClass*>(TypeToCheckFor)->GetAuthoritativeClass();
557 Если (bNeedsExactMatch)
559   Возвращает (AuthoritativeTestClass == AuthoritativeToTestFor)
561 Иначе
563   Возвращает AuthoritativeTestClass->IsChildOf(AuthoritativeToTestFor) || AuthoritativeTestClass->ImplementsInterface(AuthoritativeToTestFor)
```

<a id="sym-1009585"></a>

## BlueprintActionFilterImpl::FindInheritedInterfaceClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 569 · function

```
UClass const * BlueprintActionFilterImpl::FindInheritedInterfaceClass(UClass const * SubClass,TSubclassOf<UInterface> Interface)
```

AST · строки 569–587

```
571 Объявляет — UClass const* ImplementsInterface = nullptr;
573 Объявляет — UClass const* ClassToCheck = SubClass;
574 Цикл с условием — while ((ClassToCheck != nullptr) && (ImplementsInterface == nullptr))
576   Перебор — for (FImplementedInterface const& ClassInterface : ClassToCheck->Interfaces)
578     Объявляет — UClass const* InterfaceClass = ClassInterface.Class;
579     Если (InterfaceClass->IsChildOf(Interface))
581       Записывает в ImplementsInterface значение ClassToCheck
584   Записывает в ClassToCheck значение ClassToCheck->GetSuperClass()
586 Возвращает ImplementsInterface
```

<a id="sym-1009586"></a>

## BlueprintActionFilterImpl::GetHiddenFieldPaths

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 590 · function

```
const TArray<FString> & BlueprintActionFilterImpl::GetHiddenFieldPaths()
```

Границы Ctags · строки 590–604

```
592 Объявляет — static TArray<FString> HiddenFields;
594 Объявляет — static bool bInited = false;
595 Если (!bInited)
597   Объявляет — FString const HiddenFieldsId("BlueprintHiddenFields");
598   Вызывает GConfig->GetArray(*ConfigSection, *HiddenFieldsId, HiddenFields, GEditorIni)
600   Записывает в bInited значение true
603 Возвращает HiddenFields
```

<a id="sym-1009587"></a>

## BlueprintActionFilterImpl::GetHiddenNodeTypes

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 607 · function

```
const TArray<TSubclassOf<UEdGraphNode>> & BlueprintActionFilterImpl::GetHiddenNodeTypes()
```

Границы Ctags · строки 607–632

```
609 Объявляет — static TArray< TSubclassOf<UEdGraphNode> > HiddenNodeTypes;
611 Объявляет — static bool bInited = false;
612 Если (!bInited)
614   Объявляет — TArray<FString> HiddenClassNames;
616   Объявляет — FString const HiddenFieldsId("BlueprintHiddenNodes");
617   Вызывает GConfig->GetArray(*ConfigSection, *HiddenFieldsId, HiddenClassNames, GEditorIni)
619   Вызывает HiddenNodeTypes.Reserve(HiddenClassNames.Num())
620   Перебор — for (FString const& ClassName : HiddenClassNames)
622     Если (UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName))
624       Вызывает HiddenNodeTypes.Add(FoundClass)
628   Записывает в bInited значение true
631 Возвращает HiddenNodeTypes
```

<a id="sym-1009588"></a>

## BlueprintActionFilterImpl::IsImpure

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 635 · function

```
bool BlueprintActionFilterImpl::IsImpure(FBlueprintActionInfo & BlueprintAction)
```

AST · строки 635–660

```
637 Объявляет — bool bIsImpure = false;
639 Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
641   Записывает в bIsImpure значение (Function->HasAnyFunctionFlags(FUNC_BlueprintPure) == false)
643 Иначе
645   Объявляет — UClass const* NodeClass = BlueprintAction.GetNodeClass();
646   Вызывает check(NodeClass != nullptr)
652   Записывает в bIsImpure значение (NodeClass == UK2Node_IfThenElse::StaticClass()) || (NodeClass == UK2Node_MultiGate::StaticClass()) || (NodeClass == UK2Node_MakeArray::StaticClass()) || (NodeClass == UK2Node_Message::StaticClass()) || (NodeClass == UK2Node_ExecutionSequence::StaticClass())
659 Возвращает bIsImpure
```

<a id="sym-1009589"></a>

## BlueprintActionFilterImpl::IsLatent

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 663 · function

```
bool BlueprintActionFilterImpl::IsLatent(FBlueprintActionInfo & BlueprintAction)
```

AST · строки 663–678

```
665 Объявляет — bool bIsLatent = false;
667 Объявляет — UClass const* NodeClass = BlueprintAction.GetNodeClass();
668 Если ((NodeClass != nullptr) && NodeClass->IsChildOf<UK2Node_BaseAsyncTask>())
670   Записывает в bIsLatent значение true
672 Иначе
672   Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
674     Записывает в bIsLatent значение (Function->HasMetaData(FBlueprintMetadata::MD_Latent) != false)
677 Возвращает bIsLatent
```

<a id="sym-1009590"></a>

## BlueprintActionFilterImpl::IsGloballyAccessible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 681 · function

```
bool BlueprintActionFilterImpl::IsGloballyAccessible(FFieldVariant Field)
```

AST · строки 681–705

```
683 Объявляет — bool bHasPersistentExtents = false;
686 Объявляет — bool bIsPublic = Field.IsUObject() ? Field.ToUObject()->HasAnyFlags(RF_Public) : true;
688 Объявляет — UClass* ClassOuter = Cast<UClass>(Field.IsUObject() ? Field.ToUObject()->GetOuter() : Field.ToField()->GetOwner<UObject>());
692 Если (ClassOuter == nullptr)
694   Записывает в bHasPersistentExtents значение true
696 Иначе
696   Если (UFunction const* Function = Cast<UFunction>(Field.ToUObject()))
698     Обновляет bIsPublic операцией |= с !Function->HasMetaData(FBlueprintMetadata::MD_Protected) && !Function->HasMetaData(FBlueprintMetadata::MD_Private)
701     Записывает в bHasPersistentExtents значение Function->HasAnyFunctionFlags(FUNC_Static)
704 Возвращает bIsPublic && bHasPersistentExtents
```

<a id="sym-1009591"></a>

## BlueprintActionFilterImpl::IsEventUnimplementable

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 708 · function

```
bool BlueprintActionFilterImpl::IsEventUnimplementable(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 708–753

```
710 Объявляет — bool bIsFilteredOut = false;
711 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
713 Если (UBlueprintEventNodeSpawner const* EventSpawner = Cast<UBlueprintEventNodeSpawner>(BlueprintAction.NodeSpawner))
715   Если (UFunction const* EventFunc = EventSpawner->GetEventFunction())
717     Объявляет — UClass* FuncOwner = EventFunc->GetOuterUClass();
718     Перебор — for (UBlueprint const* Blueprint : FilterContext.Blueprints)
720       Объявляет — UClass const* BpClass = GetAuthoritativeBlueprintClass(Blueprint);
721       Если (!ensureMsgf(BpClass != nullptr , TEXT("Unable to resolve IsEventUnimplementable() - Blueprint (%s) missing an authoratative class (skel: %s, generated: %s, parent: %s)") , *Blueprint->GetName() , Blueprint->SkeletonGeneratedClass ? *Blueprint->SkeletonGeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->GeneratedClass ? *Blueprint->GeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->ParentClass ? *Blueprint->ParentClass->GetName() : TEXT("[NULL]")) )
728         Переходит к следующей итерации — continue;
734       Если (IsClassOfType(BpClass, FuncOwner, /*bNeedsExactMatch =*/true))
736         Записывает в bIsFilteredOut значение true
737         Выходит из ближайшего цикла или switch — break;
743       Если (!IsClassOfType(BpClass, FuncOwner))
745         Записывает в bIsFilteredOut значение true
746         Выходит из ближайшего цикла или switch — break;
752 Возвращает bIsFilteredOut
```

<a id="sym-1009592"></a>

## BlueprintActionFilterImpl::IsFieldInaccessible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 756 · function

```
bool BlueprintActionFilterImpl::IsFieldInaccessible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 756–846

```
758 Объявляет — bool bIsFilteredOut = false;
759 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
761 Объявляет — FFieldVariant Field = BlueprintAction.GetAssociatedMemberField();
762 Объявляет — bool const bIsMemberAction = Field.IsValid() && Field.GetOwnerClass() != nullptr;
764 Если (bIsMemberAction)
766   Объявляет — bool const bIsProtected = Field.HasMetaData(FBlueprintMetadata::MD_Protected);
767   Объявляет — bool const bIsPrivate = Field.HasMetaData(FBlueprintMetadata::MD_Private);
768   Объявляет — bool const bIsPublic = !bIsPrivate && !bIsProtected;
814   Если ( !bIsPublic )
816     Объявляет — UClass const* ActionOwner = BlueprintAction.GetOwnerClass();
817     Перебор — for (UBlueprint const* Blueprint : FilterContext.Blueprints)
819       Объявляет — UClass const* BpClass = GetAuthoritativeBlueprintClass(Blueprint);
820       Если (!ensureMsgf(BpClass != nullptr , TEXT("Unable to resolve IsFieldInaccessible() - Blueprint (%s) missing an authoratative class (skel: %s, generated: %s, parent: %s)") , *Blueprint->GetName() , Blueprint->SkeletonGeneratedClass ? *Blueprint->SkeletonGeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->GeneratedClass ? *Blueprint->GeneratedClass->GetName() : TEXT("[NULL]") , Blueprint->ParentClass ? *Blueprint->ParentClass->GetName() : TEXT("[NULL]")))
827         Переходит к следующей итерации — continue;
831       Если (bIsPrivate && !IsClassOfType(BpClass, ActionOwner, /*bNeedsExactMatch =*/true))
833         Записывает в bIsFilteredOut значение true
834         Выходит из ближайшего цикла или switch — break;
836       Иначе
836         Если (bIsProtected && !IsClassOfType(BpClass, ActionOwner))
838           Записывает в bIsFilteredOut значение true
839           Выходит из ближайшего цикла или switch — break;
845 Возвращает bIsFilteredOut
```

<a id="sym-1009593"></a>

## BlueprintActionFilterImpl::IsRestrictedClassMember

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 849 · function

```
bool BlueprintActionFilterImpl::IsRestrictedClassMember(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 849–910

```
851 Объявляет — bool bIsFilteredOut = false;
852 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
854 Если (UClass const* ActionClass = BlueprintAction.GetOwnerClass())
856   Если (ActionClass->HasMetaData(FBlueprintMetadata::MD_RestrictedToClasses))
858     Объявляет — FString const& ClassRestrictions = ActionClass->GetMetaData(FBlueprintMetadata::MD_RestrictedToClasses);
861     Объявляет — TArray<FString> ParsedClassRestrictions;
862     Вызывает ClassRestrictions.ParseIntoArray(ParsedClassRestrictions, TEXT(","))
863     Перебор — for (FString& ValidClassName : ParsedClassRestrictions)
865       Записывает в ValidClassName значение ValidClassName.TrimStartAndEnd()
868     Перебор — for (UBlueprint const* TargetContext : FilterContext.Blueprints)
870       Объявляет — UClass* TargetClass = TargetContext->GeneratedClass;
871       Если (!TargetClass)
874         Переходит к следующей итерации — continue;
877       Объявляет — bool bIsClassListed = false;
879       Объявляет — UClass const* QueryClass = TargetClass;
882       Цикл с условием — while (!bIsClassListed && (QueryClass != nullptr))
884         Объявляет — FString const ClassName = QueryClass->GetName();
886         Перебор — for (const FString& ValidClassName : ParsedClassRestrictions)
888           Записывает в bIsClassListed значение (ClassName == ValidClassName)
889           Если (bIsClassListed)
891             Выходит из ближайшего цикла или switch — break;
895         Записывает в QueryClass значение QueryClass->GetSuperClass()
900       Если (!bIsClassListed)
902         Записывает в bIsFilteredOut значение true
903         Выходит из ближайшего цикла или switch — break;
909 Возвращает bIsFilteredOut
```

<a id="sym-1009594"></a>

## BlueprintActionFilterImpl::IsAssetPermissionNotGranted

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 913 · function

```
bool BlueprintActionFilterImpl::IsAssetPermissionNotGranted(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 913–946

```
915 Объявляет — bool bIsFilteredOut = false;
916 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
919 Объявляет — UObject const* const Owner = BlueprintAction.GetActionOwner();
920 Если (Owner && Owner->IsAsset())
922   Если (Filter.AssetReferenceFilter.IsValid())
924     Объявляет — bool const bIsAccessible = Filter.AssetReferenceFilter->PassesFilter(FAssetData(Owner, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering));
925     Если (!bIsAccessible)
927       Записывает в bIsFilteredOut значение true
932 Иначе
932   Если (UBlueprintAssetNodeSpawner const* AssetNodeSpawner = Cast<UBlueprintAssetNodeSpawner>(BlueprintAction.NodeSpawner))
934     Объявляет — const FAssetData& AssetData = AssetNodeSpawner->GetAssetData();
935     Если (Filter.AssetReferenceFilter.IsValid() && AssetData.IsValid())
937       Объявляет — bool const bIsAccessible = Filter.AssetReferenceFilter->PassesFilter(AssetData);
938       Если (!bIsAccessible)
940         Записывает в bIsFilteredOut значение true
945 Возвращает bIsFilteredOut
```

<a id="sym-1009595"></a>

## BlueprintActionFilterImpl::IsPermissionNotGranted

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 949 · function

```
bool BlueprintActionFilterImpl::IsPermissionNotGranted(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 949–968

```
951 Объявляет — bool bIsFilteredOut = false;
952 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
954 Если (FProperty const* const Property = BlueprintAction.GetAssociatedProperty())
956   Объявляет — UClass const* const NodeClass = BlueprintAction.GetNodeClass();
957   Перебор — for (UBlueprint const* Blueprint : FilterContext.Blueprints)
959     Объявляет — bool const bIsWritable = (FBlueprintEditorUtils::IsPropertyWritableInBlueprint(Blueprint, Property) == FBlueprintEditorUtils::EPropertyWritableState::Writable);
960     Если (!bIsWritable && NodeClass && NodeClass->IsChildOf<UK2Node_VariableSet>())
962       Записывает в bIsFilteredOut значение true
967 Возвращает bIsFilteredOut
```

<a id="sym-1009596"></a>

## BlueprintActionFilterImpl::IsDeprecated

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 971 · function

```
bool BlueprintActionFilterImpl::IsDeprecated(FBlueprintActionFilter const &,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 971–987

```
973 Объявляет — bool bIsFilteredOut = false;
975 Вызывает ensure(BlueprintAction.GetNodeClass() != nullptr)
976 Если (UClass const* NodeClass = BlueprintAction.GetNodeClass())
978   Обновляет bIsFilteredOut операцией |= с NodeClass->HasAnyClassFlags(CLASS_Deprecated)
981 Если (UClass const* ActionClass = BlueprintAction.GetOwnerClass())
983   Обновляет bIsFilteredOut операцией |= с ActionClass->HasAnyClassFlags(CLASS_Deprecated)
986 Возвращает bIsFilteredOut
```

<a id="sym-1009597"></a>

## BlueprintActionFilterImpl::IsNonImportedObject

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 990 · function

```
bool BlueprintActionFilterImpl::IsNonImportedObject(FBlueprintActionFilter const & Filter,const UObject * InObject)
```

AST · строки 990–1005

```
993 Объявляет — bool bIsFilteredOut = false;
995 Если (InObject)
997   Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = Filter.Context.EditorPtr.Pin();
998   Если (BlueprintEditor.IsValid())
1000     Записывает в bIsFilteredOut значение BlueprintEditor->IsNonImportedObject(InObject)
1004 Возвращает bIsFilteredOut
```

<a id="sym-1009598"></a>

## BlueprintActionFilterImpl::IsRejectedGlobalField

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1008 · function

```
bool BlueprintActionFilterImpl::IsRejectedGlobalField(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1008–1045

```
1010 Объявляет — const bool bRejectAllGlobalFields = Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_RejectGlobalFields);
1011 Объявляет — const bool bRejectNonImportedFields = Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_RejectNonImportedFields);
1013 Объявляет — bool bIsFilteredOut = false;
1014 Объявляет — FFieldVariant Field = BlueprintAction.GetAssociatedMemberField();
1015 Если (Field.IsValid() && IsGloballyAccessible(Field))
1017   Объявляет — const UStruct* OuterType = nullptr;
1018   Если (const UField* FieldAsUObject = Cast<UField>(Field.ToUObject()))
1020     Записывает в OuterType значение FieldAsUObject->GetOwnerStruct()
1022   Иначе
1024     Записывает в OuterType значение Field.ToField()->GetOwnerStruct()
1027   Записывает в bIsFilteredOut значение bRejectAllGlobalFields || (bRejectNonImportedFields && OuterType && IsNonImportedObject(Filter, OuterType))
1029   Объявляет — UClass* FieldClass = Field.GetOwnerClass();
1030   Если (bIsFilteredOut && (FieldClass != nullptr))
1032     Перебор — for (const auto& ClassData : Filter.TargetClasses)
1034       Объявляет — bool const bIsInternalMemberField = IsClassOfType(ClassData.TargetClass, FieldClass);
1035       Если (bIsInternalMemberField)
1037         Записывает в bIsFilteredOut значение false
1038         Выходит из ближайшего цикла или switch — break;
1044 Возвращает bIsFilteredOut
```

<a id="sym-1009599"></a>

## BlueprintActionFilterImpl::IsNonTargetMember

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1048 · function

```
bool BlueprintActionFilterImpl::IsNonTargetMember(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1048–1083

```
1050 Объявляет — bool bIsFilteredOut = false;
1053 Объявляет — const bool bPermitNonTargetGlobals = !Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_RejectGlobalFields);
1055 Объявляет — FFieldVariant ClassField = BlueprintAction.GetAssociatedMemberField();
1056 Объявляет — bool const bIsMemberAction = ClassField.IsValid() && ClassField.GetOwnerClass() != nullptr;
1058 Если (bIsMemberAction)
1060   Объявляет — UClass const* ActionClass = BlueprintAction.GetOwnerClass();
1061   Вызывает checkSlow(ActionClass != nullptr)
1065   Объявляет — bool const bSkip = (bPermitNonTargetGlobals && IsGloballyAccessible(ClassField)) || BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_Message>();
1066   Если (!bSkip)
1068     Записывает в bIsFilteredOut значение Filter.TargetClasses.Num() > 0
1070     Перебор — for (const auto& ClassData : Filter.TargetClasses)
1072       Объявляет — bool const bIsTargetOwnedField = IsClassOfType(ClassData.TargetClass, ActionClass);
1073       Если (bIsTargetOwnedField)
1075         Записывает в bIsFilteredOut значение false
1076         Выходит из ближайшего цикла или switch — break;
1082 Возвращает bIsFilteredOut
```

<a id="sym-1009600"></a>

## BlueprintActionFilterImpl::IsFieldCategoryHidden

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1086 · function

```
bool BlueprintActionFilterImpl::IsFieldCategoryHidden(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1086–1112

```
1088 Объявляет — bool bIsFilteredOut = false;
1090 Объявляет — const UFunction* NodeFunction = BlueprintAction.GetAssociatedFunction();
1091 Если ((NodeFunction != nullptr) && NodeFunction->HasAnyFunctionFlags(FUNC_Static))
1093   Записывает в bIsFilteredOut значение false
1095 Иначе
1097   Записывает в bIsFilteredOut значение (Filter.TargetClasses.Num() > 0)
1099   Перебор — for (const auto& ClassData : Filter.TargetClasses)
1102     Объявляет — FBlueprintActionUiSpec UiSpec = BlueprintAction.NodeSpawner->GetUiSpec(Filter.Context, BlueprintAction.GetBindings());
1103     Если (!FEditorCategoryUtils::IsCategoryHiddenFromClass(ClassData.HiddenCategories, ClassData.TargetClass, UiSpec.Category.ToString()))
1105       Записывает в bIsFilteredOut значение false
1106       Выходит из ближайшего цикла или switch — break;
1111 Возвращает bIsFilteredOut
```

<a id="sym-1009601"></a>

## BlueprintActionFilterImpl::IsActionHiddenByConfig

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1115 · function

```
bool BlueprintActionFilterImpl::IsActionHiddenByConfig(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1115–1141

```
1117 Объявляет — bool bIsFilteredOut = false;
1119 Объявляет — FFieldVariant ActionField = BlueprintAction.GetAssociatedMemberField();
1120 Если (ActionField.IsValid())
1122   Объявляет — const TArray<FString>& HiddenFields = GetHiddenFieldPaths();
1124   Объявляет — FString const FieldPath = ActionField.GetPathName();
1125   Если (HiddenFields.Contains(FieldPath))
1127     Записывает в bIsFilteredOut значение true
1131 Если (!bIsFilteredOut)
1133   Объявляет — const TArray< TSubclassOf<UEdGraphNode> >& HiddenNodes = GetHiddenNodeTypes();
1134   Если (HiddenNodes.Contains(BlueprintAction.GetNodeClass()))
1136     Записывает в bIsFilteredOut значение true
1140 Возвращает bIsFilteredOut
```

<a id="sym-1009602"></a>

## BlueprintActionFilterImpl::IsPropertyAccessorNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1144 · function

```
bool BlueprintActionFilterImpl::IsPropertyAccessorNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1144–1154

```
1146 Объявляет — bool bIsAccessor = false;
1148 Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
1150   Записывает в bIsAccessor значение (Function->HasMetaData(FBlueprintMetadata::MD_PropertySetFunction) || Function->HasMetaData(FBlueprintMetadata::MD_PropertyGetFunction))
1153 Возвращает bIsAccessor
```

<a id="sym-1009603"></a>

## BlueprintActionFilterImpl::IsThreadSafetyIncompatible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1157 · function

```
bool BlueprintActionFilterImpl::IsThreadSafetyIncompatible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1157–1180

```
1159 Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
1161   Объявляет — bool bAllowNonThreadSafeNodes = true;
1163   Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1165   Перебор — for (UEdGraph* Graph : FilterContext.Graphs)
1167     Если (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema()))
1169       Обновляет bAllowNonThreadSafeNodes операцией &= с !K2Schema->IsGraphMarkedThreadSafe(Graph)
1173   Если (!bAllowNonThreadSafeNodes)
1175     Возвращает !FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(Function)
1179 Возвращает false
```

<a id="sym-1009604"></a>

## BlueprintActionFilterImpl::IsIncompatibleImpureNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1183 · function

```
bool BlueprintActionFilterImpl::IsIncompatibleImpureNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1183–1198

```
1185 Объявляет — bool bAllowImpureNodes = true;
1186 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1188 Перебор — for (UEdGraph* Graph : FilterContext.Graphs)
1190   Если (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema()))
1192     Обновляет bAllowImpureNodes операцией &= с K2Schema->DoesGraphSupportImpureFunctions(Graph)
1196 Объявляет — bool bIsFilteredOut = !bAllowImpureNodes && IsImpure(BlueprintAction);
1197 Возвращает bIsFilteredOut
```

<a id="sym-1009605"></a>

## BlueprintActionFilterImpl::IsIncompatibleLatentNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1201 · function

```
bool BlueprintActionFilterImpl::IsIncompatibleLatentNode(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1201–1219

```
1203 Объявляет — bool bAllowLatentNodes = true;
1204 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1206 Перебор — for (UEdGraph* Graph : FilterContext.Graphs)
1208   Если (const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>())
1210     Если (K2Schema->GetGraphType(Graph) == GT_Function)
1212       Записывает в bAllowLatentNodes значение false
1217 Объявляет — bool bIsFilteredOut = !bAllowLatentNodes && IsLatent(BlueprintAction);
1218 Возвращает bIsFilteredOut
```

<a id="sym-1009606"></a>

## BlueprintActionFilterImpl::IsIncompatibleWithGraphType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1222 · function

```
bool BlueprintActionFilterImpl::IsIncompatibleWithGraphType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1222–1242

```
1224 Объявляет — bool bIsFilteredOut = false;
1225 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1227 Если (UClass const* NodeClass = BlueprintAction.GetNodeClass())
1229   Если (UEdGraphNode const* NodeCDO = CastChecked<UEdGraphNode>(NodeClass->GetDefaultObject(false)))
1231     Перебор — for (UEdGraph* Graph : FilterContext.Graphs)
1233       Если (!NodeCDO->IsCompatibleWithGraph(Graph))
1235         Записывает в bIsFilteredOut значение true
1236         Выходит из ближайшего цикла или switch — break;
1241 Возвращает bIsFilteredOut
```

<a id="sym-1009607"></a>

## BlueprintActionFilterImpl::IsFilteredNodeType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1245 · function

```
bool BlueprintActionFilterImpl::IsFilteredNodeType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1245–1280

```
1247 Объявляет — bool bIsFilteredOut = (Filter.PermittedNodeTypes.Num() > 0);
1250 Объявляет — const bool bPermitChildClasses = !Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
1253 Объявляет — const bool bRejectChildClasses = !Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_PermitRejectionSubClasses);
1255 Объявляет — UClass const* NodeClass = BlueprintAction.GetNodeClass();
1256 Если (NodeClass != nullptr)
1258   Перебор — for (TSubclassOf<UEdGraphNode> AllowedClass : Filter.PermittedNodeTypes)
1260     Если ((AllowedClass == NodeClass) || (bPermitChildClasses && NodeClass->IsChildOf(AllowedClass)))
1263       Записывает в bIsFilteredOut значение false
1264       Выходит из ближайшего цикла или switch — break;
1268   Цикл — for (int32 ClassIndx = 0; !bIsFilteredOut && (ClassIndx < Filter.RejectedNodeTypes.Num()); ++ClassIndx)
1270     Объявляет — TSubclassOf<UEdGraphNode> ExcludedClass = Filter.RejectedNodeTypes[ClassIndx];
1271     Если ((ExcludedClass == NodeClass) || (bRejectChildClasses && NodeClass->IsChildOf(ExcludedClass)))
1274       Записывает в bIsFilteredOut значение true
1275       Выходит из ближайшего цикла или switch — break;
1279 Возвращает bIsFilteredOut
```

<a id="sym-1009608"></a>

## BlueprintActionFilterImpl::IsUnBoundBindingSpawner

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1283 · function

```
bool BlueprintActionFilterImpl::IsUnBoundBindingSpawner(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1283–1293

```
1285 Объявляет — bool const bIsBindingSpecificSpawner = (Cast<UBlueprintBoundEventNodeSpawner>(BlueprintAction.NodeSpawner) != nullptr || Cast<UBlueprintBoundNodeSpawner>(BlueprintAction.NodeSpawner) != nullptr);
1287 Объявляет — bool bIsFilteredOut = false;
1288 Если (bIsBindingSpecificSpawner)
1290   Записывает в bIsFilteredOut значение (BlueprintAction.GetBindings().Num() <= 0)
1292 Возвращает bIsFilteredOut
```

<a id="sym-1009609"></a>

## BlueprintActionFilterImpl::IsOutOfScopeLocalVariable

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1296 · function

```
bool BlueprintActionFilterImpl::IsOutOfScopeLocalVariable(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1296–1317

```
1298 Объявляет — bool bIsFilteredOut = false;
1299 Если (UBlueprintVariableNodeSpawner const* VarSpawner = Cast<UBlueprintVariableNodeSpawner>(BlueprintAction.NodeSpawner))
1301   Если (VarSpawner->IsLocalVariable())
1303     Записывает в bIsFilteredOut значение (Filter.Context.Graphs.Num() == 0)
1305     Объявляет — UEdGraph const* VarOuter = Cast<UEdGraph const>(VarSpawner->GetVarOuter().ToUObject());
1306     Перебор — for (UEdGraph* Graph : Filter.Context.Graphs)
1308       Если (FBlueprintEditorUtils::GetTopLevelGraph(Graph) != VarOuter)
1310         Записывает в bIsFilteredOut значение true
1311         Выходит из ближайшего цикла или switch — break;
1316 Возвращает bIsFilteredOut
```

<a id="sym-1009610"></a>

## BlueprintActionFilterImpl::IsLevelScriptActionValid

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1320 · function

```
bool BlueprintActionFilterImpl::IsLevelScriptActionValid(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1320–1353

```
1322 Объявляет — bool bIsFilteredOut = false;
1323 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1324 Объявляет — UClass* OuterClass = nullptr;
1326 Если ( UFunction const* NodeFunction = BlueprintAction.GetAssociatedFunction() )
1328   Записывает в OuterClass значение Cast<UClass>( NodeFunction->GetOuter() )
1330 Иначе
1330   Если ( FProperty const* NodeProperty = BlueprintAction.GetAssociatedProperty() )
1332     Записывает в OuterClass значение NodeProperty->GetOwner<UClass>()
1335 Если ( OuterClass )
1337   Объявляет — UBlueprint const* BPOwner = Cast<UBlueprint>( OuterClass->ClassGeneratedBy );
1338   Если ( BPOwner && BPOwner->BlueprintType == BPTYPE_LevelScript )
1340     Записывает в bIsFilteredOut значение true
1341     Перебор — for( auto Blueprint : FilterContext.Blueprints )
1343       Если ( BPOwner->GetBlueprintGuid() == Blueprint->GetBlueprintGuid() )
1345         Записывает в bIsFilteredOut значение false
1346         Выходит из ближайшего цикла или switch — break;
1352 Возвращает bIsFilteredOut
```

<a id="sym-1009611"></a>

## BlueprintActionFilterImpl::IsSchemaIncompatible

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1356 · function

```
bool BlueprintActionFilterImpl::IsSchemaIncompatible(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1356–1420

```
1358 Объявляет — bool bIsFilteredOut = false;
1359 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1361 Объявляет — UClass const* NodeClass = BlueprintAction.GetNodeClass();
1362 Объявляет — UEdGraphNode const* NodeCDO = CastChecked<UEdGraphNode>(NodeClass->GetDefaultObject(false));
1363 Вызывает checkSlow(NodeCDO != nullptr)
1367 Если (FilterContext.Graphs.Num() > 0)
1369   Объявляет — auto IsSchemaIncompatibleLambda = [NodeCDO](TArray<UEdGraph*> const& GraphList)->bool { bool bIsCompatible = true; for (UEdGraph const* Graph : GraphList) { if (!NodeCDO->CanCreateUnderSpecifiedSchema(Graph->GetSchema())) { bIsCompatible = false; break; } } return !bIsCompatible; };
1383   Записывает в bIsFilteredOut значение IsSchemaIncompatibleLambda(FilterContext.Graphs)
1385 Иначе
1391   Объявляет — auto AreAnySchemasCompatibleLambda = [NodeCDO](TArray<UEdGraph*> const& GraphList)->bool { bool bIsCompatible = false; for (UEdGraph const* Graph : GraphList) { if (NodeCDO->CanCreateUnderSpecifiedSchema(Graph->GetSchema())) { bIsCompatible = true; break; } } return bIsCompatible; };
1405   Записывает в bIsFilteredOut значение true
1406   Перебор — for (UBlueprint const* Blueprint : FilterContext.Blueprints)
1408     Объявляет — TArray<UEdGraph*> BpGraphList;
1409     Вызывает Blueprint->GetAllGraphs(BpGraphList)
1411     Если (AreAnySchemasCompatibleLambda(BpGraphList))
1413       Записывает в bIsFilteredOut значение false
1414       Выходит из ближайшего цикла или switch — break;
1419 Возвращает bIsFilteredOut
```

<a id="sym-1009612"></a>

## BlueprintActionFilterImpl::IsSchemaIncompatible::__anon555ebfc50102

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1370 · function

```
bool BlueprintActionFilterImpl::IsSchemaIncompatible::__anon555ebfc50102(TArray<UEdGraph*> const& GraphList)
```

Лямбда AST · строки 1370–1381

```
1369 Захват лямбды — [NodeCDO]
1371 Объявляет — bool bIsCompatible = true;
1372 Перебор — for (UEdGraph const* Graph : GraphList)
1374   Если (!NodeCDO->CanCreateUnderSpecifiedSchema(Graph->GetSchema()))
1376     Записывает в bIsCompatible значение false
1377     Выходит из ближайшего цикла или switch — break;
1380 Возвращает !bIsCompatible
```

<a id="sym-1009613"></a>

## BlueprintActionFilterImpl::IsSchemaIncompatible::__anon555ebfc50202

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1392 · function

```
bool BlueprintActionFilterImpl::IsSchemaIncompatible::__anon555ebfc50202(TArray<UEdGraph*> const& GraphList)
```

Лямбда AST · строки 1392–1403

```
1391 Захват лямбды — [NodeCDO]
1393 Объявляет — bool bIsCompatible = false;
1394 Перебор — for (UEdGraph const* Graph : GraphList)
1396   Если (NodeCDO->CanCreateUnderSpecifiedSchema(Graph->GetSchema()))
1398     Записывает в bIsCompatible значение true
1399     Выходит из ближайшего цикла или switch — break;
1402 Возвращает bIsCompatible
```

<a id="sym-1009614"></a>

## BlueprintActionFilterImpl::HasMatchingPin

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1423 · function

```
bool BlueprintActionFilterImpl::HasMatchingPin(FBlueprintActionInfo & BlueprintAction,UEdGraphPin const * Pin)
```

AST · строки 1423–1463

```
1425 Объявляет — bool bHasCompatiblePin = false;
1427 Объявляет — UEdGraph* OuterGraph = Pin->GetOwningNode()->GetGraph();
1428 Если (UEdGraphNode* TemplateNode = BlueprintAction.NodeSpawner->GetTemplateNode(OuterGraph, BlueprintAction.GetBindings()))
1430   Если (TemplateNode->Pins.Num() == 0)
1432     Вызывает TemplateNode->AllocateDefaultPins()
1435   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(OuterGraph);
1436   Вызывает check(Blueprint != nullptr)
1437   Объявляет — UEdGraphSchema const* Schema = OuterGraph->GetSchema();
1439   Объявляет — UClass const* CallingContext = GetAuthoritativeBlueprintClass(Blueprint);
1440   Объявляет — UK2Node* K2TemplateNode = Cast<UK2Node>(TemplateNode);
1441   Объявляет — UK2Node* OwningK2Node = Cast<UK2Node>(Pin->GetOwningNode());
1443   Цикл — for (int32 PinIndex = 0; !bHasCompatiblePin && (PinIndex < TemplateNode->Pins.Num()); ++PinIndex)
1445     Объявляет — UEdGraphPin* TemplatePin = TemplateNode->Pins[PinIndex];
1446     Если (!Schema->ArePinsCompatible(Pin, TemplatePin, CallingContext))
1448       Переходит к следующей итерации — continue;
1450     Записывает в bHasCompatiblePin значение true
1452     Если (K2TemplateNode != nullptr)
1454       Объявляет — FString DisallowedReason;
1456       Записывает в bHasCompatiblePin значение !K2TemplateNode->IsConnectionDisallowed(TemplatePin, Pin, DisallowedReason) && (!OwningK2Node || !OwningK2Node->IsConnectionDisallowed(Pin, TemplatePin, DisallowedReason))
1462 Возвращает bHasCompatiblePin
```

<a id="sym-1009615"></a>

## BlueprintActionFilterImpl::IsPinCompatibleWithTargetSelf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1466 · function

```
bool BlueprintActionFilterImpl::IsPinCompatibleWithTargetSelf(UEdGraphPin const * Pin,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1466–1542

```
1468 Объявляет — bool bIsCompatible = false;
1469 Объявляет — UClass const* TargetClass = BlueprintAction.GetOwnerClass();
1470 Если (BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_Message>())
1476   Записывает в TargetClass значение UObject::StaticClass()
1479 Если ((Pin->Direction == EGPD_Output) && (TargetClass != nullptr))
1481   Объявляет — FEdGraphPinType const& PinType = Pin->PinType;
1482   Объявляет — UEdGraphSchema const* const PinSchema = Pin->GetSchema();
1483   Вызывает checkSlow(PinSchema != nullptr)
1485   Объявляет — UClass const* PinObjClass = nullptr;
1486   Если (PinSchema->IsSelfPin(*Pin))
1488     Объявляет — UBlueprint const* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(Pin->GetOwningNode());
1489     Записывает в PinObjClass значение GetAuthoritativeBlueprintClass(Blueprint)
1491   Иначе
1491     Если (PinType.PinSubCategoryObject.IsValid() && (PinType.PinCategory == UEdGraphSchema_K2::PC_Object || PinType.PinCategory == UEdGraphSchema_K2::PC_Interface))
1494       Записывает в PinObjClass значение Cast<UClass>(PinType.PinSubCategoryObject.Get())
1497   Если (PinObjClass != nullptr)
1499     Если (IsClassOfType(PinObjClass, TargetClass))
1501       Записывает в bIsCompatible значение true
1502       Если (PinType.IsArray())
1504         Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
1506           Записывает в bIsCompatible значение UK2Node_CallFunction::CanFunctionSupportMultipleTargets(Function)
1508         Иначе
1510           Объявляет — UEdGraph* OuterGraph = Pin->GetOwningNode()->GetGraph();
1511           Если (UK2Node* TemplateNode = Cast<UK2Node>(BlueprintAction.NodeSpawner->GetTemplateNode(OuterGraph)))
1513             Записывает в bIsCompatible значение TemplateNode->AllowMultipleSelfs(/*bInputAsArray =*/true)
1518     Иначе
1518       Если (!PinType.IsArray() && (BlueprintAction.GetNodeClass() == UK2Node_CallFunction::StaticClass()))
1524         Объявляет — IBlueprintNodeBinder::FBindingSet const& Bindings = BlueprintAction.GetBindings();
1527         Если (Bindings.Num() == 1)
1529           Объявляет — FProperty* MemberBinding = Bindings.CreateConstIterator()->Get<FProperty>();
1531           Если ((MemberBinding != nullptr) && BlueprintAction.NodeSpawner->IsBindingCompatible(MemberBinding))
1533             Объявляет — const UClass* BindingOwner = MemberBinding->GetOwnerClass();
1534             Записывает в bIsCompatible значение IsClassOfType(PinObjClass, BindingOwner)
1541 Возвращает bIsCompatible
```

<a id="sym-1009616"></a>

## BlueprintActionFilterImpl::IsFunctionMissingPinParam

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1545 · function

```
bool BlueprintActionFilterImpl::IsFunctionMissingPinParam(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1545–1594

```
1547 Объявляет — bool bIsFilteredOut = false;
1548 Если (UFunction const* AssociatedFunc = BlueprintAction.GetAssociatedFunction())
1550   Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
1551   Объявляет — bool const bIsEventSpawner = BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_Event>();
1552   Объявляет — bool const bIsArrayFunction = BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_CallArrayFunction>();
1554   Если (BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_PromotableOperator>())
1556     Возвращает false
1559   Цикл — for (int32 PinIndex = 0; !bIsFilteredOut && (PinIndex < Filter.Context.Pins.Num()); ++PinIndex)
1561     Объявляет — UEdGraphPin const* ContextPin = Filter.Context.Pins[PinIndex];
1563     Объявляет — FEdGraphPinType const& PinType = ContextPin->PinType;
1564     Объявляет — UK2Node const* const K2Node = CastChecked<UK2Node const>(ContextPin->GetOwningNode());
1565     Объявляет — EEdGraphPinDirection const PinDir = ContextPin->Direction;
1567     Если (K2Schema->IsExecPin(*ContextPin))
1569       Записывает в bIsFilteredOut значение (bIsEventSpawner && (PinDir == EGPD_Output)) || !IsImpure(BlueprintAction)
1571     Иначе
1576       Объявляет — bool const bWantsOutputConnection = (PinDir == EGPD_Input) ^ bIsEventSpawner;
1579       Если ( K2Schema->FunctionHasParamOfType(AssociatedFunc, K2Node->GetGraph(), PinType, bWantsOutputConnection) || (bIsArrayFunction && ArrayFunctionHasParamOfType(AssociatedFunc, K2Node->GetGraph(), PinType, bWantsOutputConnection) && !PinType.IsContainer()) )
1582         Записывает в bIsFilteredOut значение false
1584       Иначе
1587         Записывает в bIsFilteredOut значение bIsEventSpawner || !IsPinCompatibleWithTargetSelf(ContextPin, BlueprintAction)
1593 Возвращает bIsFilteredOut
```

<a id="sym-1009617"></a>

## BlueprintActionFilterImpl::ArrayFunctionHasParamOfType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1597 · function

```
bool BlueprintActionFilterImpl::ArrayFunctionHasParamOfType(const UFunction * ArrayFunction,UEdGraph const * InGraph,const FEdGraphPinType & DesiredPinType,bool bWantOutput)
```

AST · строки 1597–1649

```
1599 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
1601 Объявляет — TSet<FName> HiddenPins;
1602 Вызывает FBlueprintEditorUtils::GetHiddenPinsForFunction(InGraph, ArrayFunction, HiddenPins)
1604 Объявляет — FName ParamTag = FBlueprintMetadata::MD_ArrayDependentParam;
1605 Если (DesiredPinType.IsArray())
1607   Записывает в ParamTag значение FBlueprintMetadata::MD_ArrayParam
1609 Объявляет — const FString& FlaggedParamMetaData = ArrayFunction->GetMetaData(ParamTag);
1611 Объявляет — TArray<FString> WildcardPinNameStrs;
1612 Объявляет — TArray<FName> WildcardPinNames;
1613 Вызывает FlaggedParamMetaData.ParseIntoArray(WildcardPinNameStrs, TEXT(","), /*CullEmpty =*/true)
1614 Вызывает Algo::Transform(WildcardPinNameStrs, WildcardPinNames, [](const FString& NameStr) { return FName(*NameStr); })
1616 Цикл — for (TFieldIterator<FProperty> PropIt(ArrayFunction); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
1618   Объявляет — FProperty* FuncParam = *PropIt;
1620   Объявляет — const bool bIsFunctionInput = !FuncParam->HasAnyPropertyFlags(CPF_OutParm) || FuncParam->HasAnyPropertyFlags(CPF_ReferenceParm);
1621   Если (bWantOutput == bIsFunctionInput)
1623     Переходит к следующей итерации — continue;
1626   Объявляет — const FName ParamName = FuncParam->GetFName();
1628   Если (HiddenPins.Contains(ParamName) || !WildcardPinNames.Contains(ParamName))
1630     Переходит к следующей итерации — continue;
1633   Объявляет — FEdGraphPinType ParamPinType;
1634   Если (K2Schema->ConvertPropertyToPinType(FuncParam, ParamPinType))
1636     Записывает в ParamPinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
1638     Объявляет — const FEdGraphPinType& InputType = (bIsFunctionInput) ? ParamPinType : DesiredPinType;
1639     Объявляет — const FEdGraphPinType& OutputType = (bIsFunctionInput) ? DesiredPinType : ParamPinType;
1641     Если (K2Schema->ArePinTypesCompatible(OutputType, InputType))
1643       Возвращает true
1648 Возвращает false
```

<a id="sym-1009618"></a>

## BlueprintActionFilterImpl::ArrayFunctionHasParamOfType::__anon555ebfc50302

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1614 · function

```
BlueprintActionFilterImpl::ArrayFunctionHasParamOfType::__anon555ebfc50302(const FString& NameStr)
```

Лямбда AST · строки 1614–1614

```
1614 Захват лямбды — []
1614 Возвращает FName(*NameStr)
```

<a id="sym-1009619"></a>

## BlueprintActionFilterImpl::IsMissmatchedPropertyType

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1652 · function

```
bool BlueprintActionFilterImpl::IsMissmatchedPropertyType(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1652–1713

```
1654 Объявляет — bool bIsFilteredOut = false;
1655 Если (FProperty const* Property = BlueprintAction.GetAssociatedProperty())
1657   Объявляет — TArray<UEdGraphPin*> const& ContextPins = Filter.Context.Pins;
1658   Если (ContextPins.Num() > 0)
1660     Объявляет — bool const bIsDelegate = Property->IsA<FMulticastDelegateProperty>();
1661     Объявляет — bool const bIsGetter = BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_VariableGet>();
1662     Объявляет — bool const bIsSetter = BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_VariableSet>();
1664     Цикл — for (int32 PinIndex = 0; !bIsFilteredOut && PinIndex < ContextPins.Num(); ++PinIndex)
1666       Объявляет — UEdGraphPin const* ContextPin = ContextPins[PinIndex];
1667       Объявляет — FEdGraphPinType const& ContextPinType = ContextPin->PinType;
1668       Объявляет — UEdGraphSchema_K2 const* K2Schema = CastChecked<UEdGraphSchema_K2 const>(ContextPin->GetSchema());
1671       Если (IsPinCompatibleWithTargetSelf(ContextPin, BlueprintAction))
1673         Переходит к следующей итерации — continue;
1675       Иначе
1675         Если (bIsDelegate)
1679           Записывает в bIsFilteredOut значение !HasMatchingPin(BlueprintAction, ContextPin)
1681         Иначе
1681           Если (ContextPinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
1684             Записывает в bIsFilteredOut значение bIsGetter
1686           Иначе
1686             Если (bIsGetter || bIsSetter)
1688               Записывает в bIsFilteredOut значение true
1690               Объявляет — EEdGraphPinDirection const PinDir = ContextPin->Direction;
1691               Если ((PinDir == EGPD_Input) && bIsGetter)
1693                 Объявляет — FEdGraphPinType OutputPinType;
1694                 Вызывает K2Schema->ConvertPropertyToPinType(Property, OutputPinType)
1695                 Записывает в bIsFilteredOut значение !K2Schema->ArePinTypesCompatible(OutputPinType, ContextPinType)
1697               Иначе
1697                 Если ((PinDir == EGPD_Output) && bIsSetter)
1699                   Объявляет — FEdGraphPinType InputPinType;
1700                   Вызывает K2Schema->ConvertPropertyToPinType(Property, InputPinType)
1701                   Записывает в bIsFilteredOut значение !K2Schema->ArePinTypesCompatible(ContextPinType, InputPinType)
1704             Иначе
1706               Вызывает ensureMsgf(false, TEXT("Unhandled property/node pair, we've probably made some bad assuptions."))
1712 Возвращает bIsFilteredOut
```

<a id="sym-1009620"></a>

## BlueprintActionFilterImpl::IsMissingMatchingPinParam

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1716 · function

```
bool BlueprintActionFilterImpl::IsMissingMatchingPinParam(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1716–1738

```
1718 Объявляет — bool bIsFilteredOut = false;
1723 Объявляет — bool const bTestPinCompatibility = (BlueprintAction.GetAssociatedProperty() == nullptr) && BlueprintAction.GetBindings().Num() == 0 && !BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_PromotableOperator>();
1725 Если (bTestPinCompatibility)
1727   Перебор — for (UEdGraphPin const* ContextPin : Filter.Context.Pins)
1729     Если (!HasMatchingPin(BlueprintAction, ContextPin))
1731       Записывает в bIsFilteredOut значение true
1732       Выходит из ближайшего цикла или switch — break;
1737 Возвращает bIsFilteredOut
```

<a id="sym-1009621"></a>

## BlueprintActionFilterImpl::IsNotSubClassCast

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1741 · function

```
bool BlueprintActionFilterImpl::IsNotSubClassCast(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1741–1783

```
1743 Объявляет — bool bIsFilteredOut = false;
1745 Если (BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_DynamicCast>())
1747   Перебор — for(UEdGraphPin const* ContextPin : Filter.Context.Pins)
1750     Если (ContextPin->Direction != EGPD_Output)
1752       Выходит из ближайшего цикла или switch — break;
1755     Если (ContextPin->PinType.PinSubCategoryObject.IsValid())
1757       Объявляет — UClass const* CastClass = BlueprintAction.GetOwnerClass();
1758       Вызывает checkSlow(CastClass != nullptr)
1760       Объявляет — UClass const* ContextPinClass = Cast<UClass>(ContextPin->PinType.PinSubCategoryObject.Get());
1763       Если (ContextPinClass == nullptr)
1765         Переходит к следующей итерации — continue;
1769       Если (CastClass->IsChildOf<UInterface>())
1771         Переходит к следующей итерации — continue;
1774       Если ((ContextPinClass == CastClass) || !IsClassOfType(CastClass, ContextPinClass))
1776         Записывает в bIsFilteredOut значение true
1777         Выходит из ближайшего цикла или switch — break;
1782 Возвращает bIsFilteredOut
```

<a id="sym-1009622"></a>

## BlueprintActionFilterImpl::IsNodeTemplateSelfFiltered

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1786 · function

```
bool BlueprintActionFilterImpl::IsNodeTemplateSelfFiltered(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

Возвращает результат BlueprintAction.NodeSpawner->IsTemplateNodeFilteredOut с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1786–1789

```
1788 Возвращает BlueprintAction.NodeSpawner->IsTemplateNodeFilteredOut(Filter)
```

<a id="sym-1009623"></a>

## BlueprintActionFilterImpl::IsIncompatibleAnimNotification

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1792 · function

```
bool BlueprintActionFilterImpl::IsIncompatibleAnimNotification(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1792–1827

```
1794 Объявляет — bool bIsFilteredOut = false;
1796 Если ( BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_Event>() )
1798   Если (UAnimNotifyEventNodeSpawner const* const AnimNotifyEventNodeSpawner = Cast<UAnimNotifyEventNodeSpawner>(BlueprintAction.NodeSpawner))
1802     Объявляет — const FSoftObjectPath& SkeletonObjectPath = AnimNotifyEventNodeSpawner->GetSkeletonObjectPath();
1803     Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1804     Объявляет — bool bFoundInAllBlueprints = true;
1805     Объявляет — const bool bUseSkeletonCheck = Filter.TargetClasses.Num() != 0;
1807     Перебор — for (const UBlueprint* Blueprint : FilterContext.Blueprints)
1809       Объявляет — bool bFoundInCurrentBlueprint = false;
1810       Если (const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
1812         Если ( !bUseSkeletonCheck || FSoftObjectPath(AnimBlueprint->TargetSkeleton) == SkeletonObjectPath )
1814           Записывает в bFoundInCurrentBlueprint значение true
1815           Выходит из ближайшего цикла или switch — break;
1818       Обновляет bFoundInAllBlueprints операцией &= с bFoundInCurrentBlueprint
1822     Записывает в bIsFilteredOut значение !bFoundInAllBlueprints
1826 Возвращает bIsFilteredOut
```

<a id="sym-1009624"></a>

## BlueprintActionFilterImpl::IsExtraneousInterfaceCall

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1830 · function

```
bool BlueprintActionFilterImpl::IsExtraneousInterfaceCall(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1830–1897

```
1832 Объявляет — bool bIsFilteredOut = false;
1834 Объявляет — const UClass* NodeClass = BlueprintAction.GetNodeClass();
1835 Если (NodeClass->IsChildOf<UK2Node_Message>())
1837   Объявляет — UFunction const* Function = BlueprintAction.GetAssociatedFunction();
1838   Вызывает checkSlow(Function != nullptr)
1840   Объявляет — UClass* InterfaceClass = Function->GetOwnerClass();
1841   Вызывает checkSlow(InterfaceClass->IsChildOf<UInterface>())
1843   Объявляет — bool const bCanBeAddedToBlueprints = FKismetEditorUtilities::IsClassABlueprintImplementableInterface(InterfaceClass);
1845   Записывает в bIsFilteredOut значение (Filter.TargetClasses.Num() > 0)
1846   Перебор — for (const auto& ClassData : Filter.TargetClasses)
1848     Объявляет — bool const bImplementsInterface = IsClassOfType(ClassData.TargetClass, InterfaceClass);
1852     Объявляет — bool const bIsBlueprintClass = (Cast<UBlueprintGeneratedClass>(ClassData.TargetClass) != nullptr);
1858     Если (!bImplementsInterface && (!bIsBlueprintClass || bCanBeAddedToBlueprints))
1860       Записывает в bIsFilteredOut значение false
1861       Выходит из ближайшего цикла или switch — break;
1865 Иначе
1865   Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
1867     Объявляет — UClass* FuncClass = Function->GetOwnerClass();
1868     Объявляет — bool const bIsInterfaceAction = FuncClass->IsChildOf<UInterface>();
1870     Если (bIsInterfaceAction && !NodeClass->IsChildOf<UK2Node_Event>())
1872       Записывает в bIsFilteredOut значение (Filter.TargetClasses.Num() > 0)
1873       Перебор — for (const auto& ClassData : Filter.TargetClasses)
1875         Объявляет — UClass const* InterfaceImplementingClass = FindInheritedInterfaceClass(ClassData.TargetClass, FuncClass);
1886         Объявляет — bool const bImplementedByBlueprint = (InterfaceImplementingClass != nullptr) && (Cast<UBlueprint>(InterfaceImplementingClass->ClassGeneratedBy) != nullptr);
1887         Если (!bImplementedByBlueprint)
1889           Записывает в bIsFilteredOut значение false
1890           Выходит из ближайшего цикла или switch — break;
1896 Возвращает bIsFilteredOut
```

<a id="sym-1009625"></a>

## BlueprintActionFilterImpl::IsIncompatibleMacroInstance

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1900 · function

```
bool BlueprintActionFilterImpl::IsIncompatibleMacroInstance(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1900–1936

```
1902 Объявляет — bool bIsFilteredOut = false;
1904 Объявляет — const bool bRejectNonImportedMacros = Filter.HasAllFlags(FBlueprintActionFilter::BPFILTER_RejectNonImportedFields);
1906 Если (BlueprintAction.GetNodeClass()->IsChildOf<UK2Node_MacroInstance>())
1908   Если (const UBlueprint* MacroBP = Cast<const UBlueprint>(BlueprintAction.GetActionOwner()))
1910     Если (bRejectNonImportedMacros && IsNonImportedObject(Filter, MacroBP))
1912       Возвращает true
1915     Если (!ensure(MacroBP->ParentClass != nullptr))
1917       Возвращает true
1920     Цикл — for(auto BlueprintIt = Filter.Context.Blueprints.CreateConstIterator(); BlueprintIt && !bIsFilteredOut; ++BlueprintIt)
1922       Объявляет — const UBlueprint* Blueprint = *BlueprintIt;
1923       Если (!ensure(Blueprint != nullptr && Blueprint->ParentClass != nullptr))
1925         Возвращает true
1928       Записывает в bIsFilteredOut значение (Blueprint != MacroBP) && (MacroBP->BlueprintType != BPTYPE_MacroLibrary || !Blueprint->ParentClass || !Blueprint->ParentClass->IsChildOf(MacroBP->ParentClass))
1935 Возвращает bIsFilteredOut
```

<a id="sym-1009626"></a>

## BlueprintActionFilterImpl::IsStaleFieldAction

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1939 · function

```
bool BlueprintActionFilterImpl::IsStaleFieldAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1939–1944

```
1941 Объявляет — bool const bIsFilteredOut = FBlueprintNodeSpawnerUtils::IsStaleFieldAction(BlueprintAction.NodeSpawner);
1942 Вызывает ensureMsgf(!bIsFilteredOut, TEXT("Invalid BlueprintActionDatabase entry (for %s). Was the database properly updated when this class was compiled?"), *BlueprintAction.GetOwnerClass()->GetName())
1943 Возвращает bIsFilteredOut
```

<a id="sym-1009627"></a>

## BlueprintActionFilterImpl::IsHiddenInNonEditorBlueprint

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1947 · function

```
bool BlueprintActionFilterImpl::IsHiddenInNonEditorBlueprint(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 1947–1980

```
1949 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
1951 Объявляет — bool bVisible = true;
1953 Если (Function)
1956   Объявляет — const bool bIsEditorOnlyFunction = IsEditorOnlyObject(Function) || Function->HasAnyFunctionFlags(FUNC_EditorOnly);
1957   Объявляет — const bool bIsUncookedOnlyFunction = Function->GetOutermost()->HasAnyPackageFlags(PKG_UncookedOnly);
1959   Если (bIsEditorOnlyFunction)
1961     Перебор — for (const UBlueprint* Blueprint : Filter.Context.Blueprints)
1963       Обновляет bVisible операцией &= с UK2Node_CallFunction::CanEditorOnlyFunctionBeCalled(Function, Blueprint->ParentClass)
1967   Если (bIsUncookedOnlyFunction)
1969     Перебор — for (const UBlueprint* Blueprint : Filter.Context.Blueprints)
1971       Объявляет — const UClass* BlueprintClass = Blueprint->ParentClass;
1972       Объявляет — const bool bIsEditorBlueprintClass = (BlueprintClass != nullptr) && IsEditorOnlyObject(BlueprintClass);
1973       Объявляет — const bool bIsUncookedBlueprintClass = (BlueprintClass != nullptr) && BlueprintClass->GetOutermost()->HasAnyPackageFlags(PKG_UncookedOnly);
1974       Обновляет bVisible операцией &= с (bIsEditorBlueprintClass || bIsUncookedBlueprintClass)
1979 Возвращает !bVisible
```

<a id="sym-1009628"></a>

## FBlueprintActionInfo::FBlueprintActionInfo

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 1999 · function

```
FBlueprintActionInfo::FBlueprintActionInfo(UObject const * ActionOwnerIn,UBlueprintNodeSpawner const * Action)
```

AST · строки 1999–2009

```
2000 Инициализирует — : NodeSpawner(Action) , ActionOwner(ActionOwnerIn) , CacheFlags(0) , CachedOwnerClass(nullptr) , CachedActionField((UObject*)nullptr) , CachedActionProperty(nullptr) , CachedActionFunction(nullptr)
2008 Вызывает checkSlow(NodeSpawner != nullptr)
```

<a id="sym-1009629"></a>

## FBlueprintActionInfo::FBlueprintActionInfo

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2012 · function

```
FBlueprintActionInfo::FBlueprintActionInfo(FBlueprintActionInfo const & Rhs,IBlueprintNodeBinder::FBindingSet const & InBindings)
```

AST · строки 2012–2023

```
2013 Инициализирует — : NodeSpawner(Rhs.NodeSpawner) , ActionOwner(Rhs.ActionOwner) , CacheFlags(Rhs.CacheFlags) , CachedOwnerClass(Rhs.CachedOwnerClass) , CachedActionField(Rhs.CachedActionField) , CachedActionProperty(Rhs.CachedActionProperty) , CachedActionFunction(Rhs.CachedActionFunction) , Bindings(InBindings)
2022 Вызывает checkSlow(NodeSpawner != nullptr)
```

<a id="sym-1009630"></a>

## FBlueprintActionInfo::GetActionOwner

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2026 · function

```
UObject const * FBlueprintActionInfo::GetActionOwner() const
```

Возвращает результат ActionOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2026–2029

```
2028 Возвращает ActionOwner.Get()
```

<a id="sym-1009631"></a>

## FBlueprintActionInfo::GetBindings

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2032 · function

```
IBlueprintNodeBinder::FBindingSet const & FBlueprintActionInfo::GetBindings() const
```

Границы Ctags · строки 2032–2035

```
2034 Возвращает Bindings
```

<a id="sym-1009632"></a>

## FBlueprintActionInfo::GetOwnerClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2038 · function

```
UClass const * FBlueprintActionInfo::GetOwnerClass()
```

AST · строки 2038–2064

```
2040 Если ((CacheFlags & EBlueprintActionInfoFlags::CachedClass) == 0)
2042   Записывает в CachedOwnerClass значение Cast<UClass>(ActionOwner.Get())
2043   Если (CachedOwnerClass == GetNodeClass())
2045     Записывает в CachedOwnerClass значение nullptr
2047   Иначе
2047     Если (const UBlueprint* AsBlueprint = Cast<UBlueprint>(ActionOwner.Get()))
2049       Записывает в CachedOwnerClass значение AsBlueprint->SkeletonGeneratedClass.Get()
2052   Если (CachedOwnerClass == nullptr)
2054     Объявляет — FFieldVariant AssociatedMemberField = GetAssociatedMemberField();
2055     Если (AssociatedMemberField.IsValid())
2057       Записывает в CachedOwnerClass значение AssociatedMemberField.GetOwnerClass()
2061   Обновляет CacheFlags операцией |= с EBlueprintActionInfoFlags::CachedClass
2063 Возвращает CachedOwnerClass.Get()
```

<a id="sym-1009633"></a>

## FBlueprintActionInfo::GetNodeClass

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2067 · function

```
UClass const * FBlueprintActionInfo::GetNodeClass()
```

AST · строки 2067–2072

```
2069 Объявляет — UClass const* NodeClass = NodeSpawner->NodeClass;
2070 Вызывает checkSlow(NodeClass != nullptr)
2071 Возвращает NodeClass
```

<a id="sym-1009634"></a>

## FBlueprintActionInfo::GetAssociatedMemberField

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2075 · function

```
FFieldVariant FBlueprintActionInfo::GetAssociatedMemberField()
```

AST · строки 2075–2090

```
2077 Если ((CacheFlags & EBlueprintActionInfoFlags::CachedField) == 0)
2079   Если (const UFunction* AssociatedFunction = FBlueprintNodeSpawnerUtils::GetAssociatedFunction(NodeSpawner))
2081     Записывает в CachedActionField значение const_cast<UFunction*>(AssociatedFunction)
2083   Иначе
2083     Если (const FProperty* AssociatedProperty = FBlueprintNodeSpawnerUtils::GetAssociatedProperty(NodeSpawner))
2085       Записывает в CachedActionField значение const_cast<FProperty*>(AssociatedProperty)
2087   Обновляет CacheFlags операцией |= с EBlueprintActionInfoFlags::CachedField
2089 Возвращает CachedActionField
```

<a id="sym-1009635"></a>

## FBlueprintActionInfo::GetAssociatedProperty

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2093 · function

```
FProperty const * FBlueprintActionInfo::GetAssociatedProperty()
```

AST · строки 2093–2112

```
2095 Если ((CacheFlags & EBlueprintActionInfoFlags::CachedProperty) == 0)
2097   Если (CacheFlags & EBlueprintActionInfoFlags::CachedField)
2099     Записывает в CachedActionProperty значение CastField<FProperty>(CachedActionField.ToField())
2101   Иначе
2103     Записывает в CachedActionProperty значение FBlueprintNodeSpawnerUtils::GetAssociatedProperty(NodeSpawner)
2104     Если (CachedActionProperty != nullptr)
2106       Записывает в CachedActionField значение const_cast<FProperty*>(CachedActionProperty)
2107       Обновляет CacheFlags операцией |= с EBlueprintActionInfoFlags::CachedProperty
2111 Возвращает CachedActionProperty
```

<a id="sym-1009636"></a>

## FBlueprintActionInfo::GetAssociatedFunction

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2115 · function

```
UFunction const * FBlueprintActionInfo::GetAssociatedFunction()
```

AST · строки 2115–2135

```
2117 Если ((CacheFlags & EBlueprintActionInfoFlags::CachedFunction) == 0)
2119   Если (CacheFlags & EBlueprintActionInfoFlags::CachedField)
2121     Записывает в CachedActionFunction значение Cast<UFunction>(CachedActionField.ToUObject())
2123   Иначе
2125     Записывает в CachedActionFunction значение FBlueprintNodeSpawnerUtils::GetAssociatedFunction(NodeSpawner)
2126     Если (CachedActionFunction != nullptr)
2128       Записывает в CachedActionField значение const_cast<UFunction*>(CachedActionFunction)
2129       Обновляет CacheFlags операцией |= с EBlueprintActionInfoFlags::CachedProperty
2132   Обновляет CacheFlags операцией |= с EBlueprintActionInfoFlags::CachedFunction
2134 Возвращает CachedActionFunction
```

<a id="sym-1009637"></a>

## FActionFilterTest::FActionFilterTest

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2147 · function

```
FActionFilterTest::FActionFilterTest(const FRejectionDelegate Delegate,FString Name,EActionFilterTestFlags Flags)
```

AST · строки 2147–2152

```
2147 Инициализирует — : RejectionDelegate(Delegate), Name(Name), Flags(Flags)
2151 Пустое тело функции.
```

<a id="sym-1009638"></a>

## FActionFilterTest::Call

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2154 · function

```
bool FActionFilterTest::Call(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & ActionInfo)
```

AST · строки 2154–2159

```
2156 Вызывает check(RejectionDelegate.IsBound())
2158 Возвращает RejectionDelegate.Execute(Filter, ActionInfo)
```

<a id="sym-1009639"></a>

## FActionFilterTest::operator ==

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2161 · function

```
bool FActionFilterTest::operator ==(const FActionFilterTest & other) const
```

AST · строки 2161–2164

```
2163 Возвращает Name == other.Name && Flags == other.Flags
```

<a id="sym-1009640"></a>

## FBlueprintActionFilter::FBlueprintActionFilter

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2170 · function

```
FBlueprintActionFilter::FBlueprintActionFilter(const EFlags InFlags)
```

AST · строки 2170–2244

```
2171 Инициализирует — : FilterFlags(InFlags)
2173 Объявляет — using namespace BlueprintActionFilterImpl;
2176 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
2178   Обновляет FilterFlags операцией &= с ~BPFILTER_RejectNonImportedFields
2181 Записывает в BluprintGraphModule значение &FModuleManager::LoadModuleChecked<FBlueprintGraphModule>("BlueprintGraph")
2195 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsNodeTemplateSelfFiltered))
2197 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsIncompatibleAnimNotification))
2198 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsAssetPermissionNotGranted))
2199 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsMissingMatchingPinParam))
2200 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsMissmatchedPropertyType))
2201 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsFunctionMissingPinParam))
2202 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsIncompatibleLatentNode))
2203 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsIncompatibleImpureNode))
2204 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsPropertyAccessorNode))
2206 Если (HasAnyFlags(BPFILTER_RejectIncompatibleThreadSafety))
2208   Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsThreadSafetyIncompatible))
2211 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsActionHiddenByConfig))
2212 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsFieldCategoryHidden))
2214 Если (HasAnyFlags(BPFILTER_RejectGlobalFields | BPFILTER_RejectNonImportedFields))
2216   Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsRejectedGlobalField))
2219 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsFieldInaccessible))
2220 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsNotSubClassCast))
2221 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsEventUnimplementable))
2222 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsPermissionNotGranted))
2223 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsRestrictedClassMember))
2224 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsIncompatibleWithGraphType))
2225 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsSchemaIncompatible))
2226 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsExtraneousInterfaceCall))
2227 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsIncompatibleMacroInstance))
2229 Если (!HasAnyFlags(BPFILTER_PermitDeprecated))
2231   Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsDeprecated))
2234 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsFilteredNodeType))
2235 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsNonTargetMember))
2236 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsUnBoundBindingSpawner))
2237 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsOutOfScopeLocalVariable))
2238 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsLevelScriptActionValid))
2239 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsHiddenInNonEditorBlueprint))
2243 Вызывает AddRejectionTest(FRejectionTestDelegate::CreateStatic(IsStaleFieldAction))
```

<a id="sym-1009641"></a>

## FBlueprintActionFilter::AddUnique

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2247 · function

```
void FBlueprintActionFilter::AddUnique(TArray<FTargetClassFilterData> & ToArray,UClass * TargetClass)
```

AST · строки 2247–2257

```
2249 Перебор — for (const FTargetClassFilterData& ClassData : ToArray)
2251   Если (ClassData.TargetClass == TargetClass)
2253     Завершает вызов без значения
2256 Вызывает FBlueprintActionFilter::Add(ToArray, TargetClass)
```

<a id="sym-1009642"></a>

## FBlueprintActionFilter::Add

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2260 · function

```
void FBlueprintActionFilter::Add(TArray<FTargetClassFilterData> & ToArray,UClass * TargetClass)
```

AST · строки 2260–2268

```
2262 Объявляет — TArray<FString> ClassHideCategories;
2263 Вызывает FEditorCategoryUtils::GetClassHideCategories(TargetClass, ClassHideCategories)
2264 Вызывает ClassHideCategories.Sort()
2265 Вызывает ClassHideCategories.SetNum(Algo::Unique(ClassHideCategories))
2266 Объявляет — FTargetClassFilterData Data = { TargetClass, MoveTemp(ClassHideCategories) };
2267 Вызывает ToArray.Add(MoveTemp(Data))
```

<a id="sym-1009643"></a>

## FBlueprintActionFilter::AddRejectionTest

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2271 · function

```
void FBlueprintActionFilter::AddRejectionTest(FRejectionTestDelegate RejectionTestDelegate)
```

AST · строки 2271–2284

```
2273 Если (ensureMsgf(RejectionTestDelegate.IsBound(), TEXT("Cannot add a rejection test without a bound delegate")))
2275   Вызывает FilterTests.Add(RejectionTestDelegate)
2277   Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2278     Объявляет — FFilterTestProfileRecord FilterTestProfileRecord;
2279     Записывает в FilterTestProfileRecord.TestFuncPtr значение RejectionTestDelegate.GetBoundProgramCounterForTimerManager()
2281     Вызывает FilterTestProfiles.Add(FilterTests.Num() - 1, MoveTemp(FilterTestProfileRecord))
```

<a id="sym-1009644"></a>

## FBlueprintActionFilter::AddRejectionTest

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2287 · function

```
void FBlueprintActionFilter::AddRejectionTest(TSharedRef<FActionFilterTest> RejectionTest)
```

Передаёт управление AddRejectionTest с аргументами RejectionTest->RejectionDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 2287–2290

```
2289 Вызывает AddRejectionTest(RejectionTest->RejectionDelegate)
```

<a id="sym-1009645"></a>

## FBlueprintActionFilter::IsFiltered

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2293 · function

```
bool FBlueprintActionFilter::IsFiltered(FBlueprintActionInfo & BlueprintAction)
```

AST · строки 2293–2319

```
2295 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionFilter::IsFiltered)
2297 Объявляет — bool bIsFiltered = IsFilteredByThis(BlueprintAction);
2298 Если (!bIsFiltered)
2300   Перебор — for (FBlueprintActionFilter& OrFilter : OrFilters)
2302     Если (OrFilter.IsFiltered(BlueprintAction))
2304       Записывает в bIsFiltered значение true
2305       Выходит из ближайшего цикла или switch — break;
2310 Если (bIsFiltered)
2312   Перебор — for (FBlueprintActionFilter& AndFilter : AndFilters)
2314     Обновляет bIsFiltered операцией &= с AndFilter.IsFiltered(BlueprintAction)
2318 Возвращает bIsFiltered
```

<a id="sym-1009646"></a>

## FBlueprintActionFilter::operator |=

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2322 · function

```
FBlueprintActionFilter const & FBlueprintActionFilter::operator |=(FBlueprintActionFilter const & Rhs)
```

Границы Ctags · строки 2322–2326

```
2324 Вызывает OrFilters.Add(Rhs)
2325 Возвращает *this
```

<a id="sym-1009647"></a>

## FBlueprintActionFilter::operator &=

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2329 · function

```
FBlueprintActionFilter const & FBlueprintActionFilter::operator &=(FBlueprintActionFilter const & Rhs)
```

Границы Ctags · строки 2329–2333

```
2331 Вызывает AndFilters.Add(Rhs)
2332 Возвращает *this
```

<a id="sym-1009648"></a>

## FBlueprintActionFilter::IsFilteredByThis

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2336 · function

```
bool FBlueprintActionFilter::IsFilteredByThis(FBlueprintActionInfo & BlueprintAction) const
```

AST · строки 2336–2442

```
2338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionFilter::IsFilteredByThis)
2340 Объявляет — FBlueprintActionFilter const& FilterRef = *this;
2350 Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2351   Объявляет — const bool bIsFilterTestProfilingEnabled = IsFilterTestTraceLoggingEnabled() || IsFilterTestStatsLoggingEnabled();
2354 Объявляет — bool bIsFiltered = false;
2357 Цикл — for (int32 TestIndex = FilterTests.Num() - 1; TestIndex >= 0; --TestIndex)
2359   Объявляет — FRejectionTestDelegate const& RejectionTestDelegate = FilterTests[TestIndex];
2360   Вызывает checkSlow(RejectionTestDelegate.IsBound())
2362   Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2363     Объявляет — bool bTraceEventEmitted = false;
2364     Объявляет — double StartTime = 0;
2365     Объявляет — FFilterTestProfileRecord* FilterTestProfileRecord = nullptr;
2366     Если (bIsFilterTestProfilingEnabled)
2368       Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
2370         Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(BlueprintActionFilterImpl::FilterTestProfileEventName)
2371         Записывает в bTraceEventEmitted значение true
2373       Записывает в StartTime значение FPlatformTime::Seconds()
2374       Записывает в FilterTestProfileRecord значение BeginFilterTestProfileEvent(TestIndex, RejectionTestDelegate.GetBoundProgramCounterForTimerManager())
2378   Записывает в bIsFiltered значение RejectionTestDelegate.Execute(FilterRef, BlueprintAction)
2380   Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2381     Если (FilterTestProfileRecord)
2383       Вызывает EndFilterTestProfileEvent(FilterTestProfileRecord, bIsFiltered, StartTime)
2384       Если (bTraceEventEmitted)
2386         Вызывает FCpuProfilerTrace::OutputEndEvent()
2391   Если (bIsFiltered)
2393     Выходит из ближайшего цикла или switch — break;
2397 Если (!bIsFiltered)
2399   Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2400     Объявляет — int32 ExtraTestProfileRecordIndex = FilterTests.Num();
2403   Перебор — for (const FBlueprintGraphModule::FActionMenuRejectionTest& ExtraRejectionTest : BluprintGraphModule->GetExtendedActionMenuFilters())
2405     Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2406       Объявляет — bool bTraceEventEmitted = false;
2407       Объявляет — double StartTime = 0;
2408       Объявляет — FFilterTestProfileRecord* FilterTestProfileRecord = nullptr;
2409       Если (bIsFilterTestProfilingEnabled)
2411         Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
2413           Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(BlueprintActionFilterImpl::FilterTestProfileEventName)
2414           Записывает в bTraceEventEmitted значение true
2416         Записывает в StartTime значение FPlatformTime::Seconds()
2417         Записывает в FilterTestProfileRecord значение BeginFilterTestProfileEvent(ExtraTestProfileRecordIndex++, ExtraRejectionTest.GetBoundProgramCounterForTimerManager())
2421     Записывает в bIsFiltered значение ExtraRejectionTest.Execute(FilterRef, BlueprintAction)
2423     Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
2424       Если (FilterTestProfileRecord)
2426         Вызывает EndFilterTestProfileEvent(FilterTestProfileRecord, bIsFiltered, StartTime)
2427         Если (bTraceEventEmitted)
2429           Вызывает FCpuProfilerTrace::OutputEndEvent()
2434     Если (bIsFiltered)
2436       Выходит из ближайшего цикла или switch — break;
2441 Возвращает bIsFiltered
```

<a id="sym-1009649"></a>

## FBlueprintActionFilter::IsFilterTestTraceLoggingEnabled

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2446 · function

```
bool FBlueprintActionFilter::IsFilterTestTraceLoggingEnabled()
```

Возвращает результат BlueprintActionFilterImpl::CVarBPEnableActionMenuFilterTestTraceLogging.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2446–2449

```
2448 Возвращает BlueprintActionFilterImpl::CVarBPEnableActionMenuFilterTestTraceLogging.GetValueOnGameThread()
```

<a id="sym-1009650"></a>

## FBlueprintActionFilter::IsFilterTestStatsLoggingEnabled

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2451 · function

```
bool FBlueprintActionFilter::IsFilterTestStatsLoggingEnabled()
```

Возвращает результат BlueprintActionFilterImpl::CVarBPEnableActionMenuFilterTestStatsLogging.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2451–2454

```
2453 Возвращает BlueprintActionFilterImpl::CVarBPEnableActionMenuFilterTestStatsLogging.GetValueOnGameThread()
```

<a id="sym-1009651"></a>

## FBlueprintActionFilter::GetFilterTestProfile

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2456 · function

```
TArray<FString> FBlueprintActionFilter::GetFilterTestProfile()
```

AST · строки 2456–2484

```
2458 Объявляет — TArray<FString> Result;
2460 Объявляет — auto AddFilterTestProfile = [&Result](int32 DisplayIndex, const FFilterTestProfileRecord& FilterTestProfile) { const FString& FilterTestFunctionName = BlueprintActionFilterImpl::FilterTestFuncPtrToFuncName(FilterTestProfile.TestFuncPtr); Result.Add(FString::Printf(TEXT("[%02d]: %s | %d tested | %d failed | %.02f ms | %.02f us (per test)"), DisplayIndex, *FilterTestFunctionName, FilterTestProfile.NumIterations, FilterTestProfile.NumFilteredOut, FilterTestProfile.TotalTimeMs, FilterTestProfile.NumIterations > 0 ? FilterTestProfile.TotalTimeMs / FilterTestProfile.NumIterations * 1000.0f : 0.0f) ); };
2473 Цикл — for (int32 FilterTestIndex = FilterTests.Num() - 1; FilterTestIndex >= 0; --FilterTestIndex)
2475   Вызывает AddFilterTestProfile(FilterTests.Num() - FilterTestIndex, FilterTestProfiles[FilterTestIndex])
2478 Цикл — for (int32 ExtendedFilterTestIndex = FilterTests.Num(); ExtendedFilterTestIndex < FilterTests.Num() + BluprintGraphModule->GetExtendedActionMenuFilters().Num(); ++ExtendedFilterTestIndex)
2480   Вызывает AddFilterTestProfile(ExtendedFilterTestIndex, FilterTestProfiles[ExtendedFilterTestIndex])
2483 Возвращает Result
```

<a id="sym-1009652"></a>

## FBlueprintActionFilter::GetFilterTestProfile::__anon555ebfc50502

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2461 · function

```
FBlueprintActionFilter::GetFilterTestProfile::__anon555ebfc50502(int32 DisplayIndex, const FFilterTestProfileRecord& FilterTestProfile)
```

Лямбда AST · строки 2461–2471

```
2460 Захват лямбды — [&Result]
2462 Объявляет — const FString& FilterTestFunctionName = BlueprintActionFilterImpl::FilterTestFuncPtrToFuncName(FilterTestProfile.TestFuncPtr);
2463 Вызывает Result.Add(FString::Printf(TEXT("[%02d]: %s | %d tested | %d failed | %.02f ms | %.02f us (per test)"), DisplayIndex, *FilterTestFunctionName, FilterTestProfile.NumIterations, FilterTestProfile.NumFilteredOut, FilterTestProfile.TotalTimeMs, FilterTestProfile.NumIterations > 0 ? FilterTestProfile.TotalTimeMs / FilterTestProfile.NumIterations * 1000.0f : 0.0f) )
```

<a id="sym-1009653"></a>

## FBlueprintActionFilter::BeginFilterTestProfileEvent

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2486 · function

```
FBlueprintActionFilter::FFilterTestProfileRecord * FBlueprintActionFilter::BeginFilterTestProfileEvent(int32 FilterTestIndex,uint64 FilterTestFuncPtr) const
```

AST · строки 2486–2503

```
2488 Объявляет — FFilterTestProfileRecord* FilterTestProfileRecord = FilterTestProfiles.Find(FilterTestIndex);
2489 Если (!FilterTestProfileRecord)
2491   Записывает в FilterTestProfileRecord значение &FilterTestProfiles.Add(FilterTestIndex)
2492   Записывает в FilterTestProfileRecord->TestFuncPtr значение FilterTestFuncPtr
2495 Если (IsFilterTestTraceLoggingEnabled() && UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
2497   Вызывает FCpuProfilerTrace::OutputBeginEvent(BlueprintActionFilterImpl::FilterTestFuncPtrToCpuSpecId(FilterTestFuncPtr))
2498   Вызывает check(FilterTestProfileRecord->bOutputBeginEventEmitted == false)
2499   Записывает в FilterTestProfileRecord->bOutputBeginEventEmitted значение true
2502 Возвращает FilterTestProfileRecord
```

<a id="sym-1009654"></a>

## FBlueprintActionFilter::EndFilterTestProfileEvent

Source/Editor/BlueprintGraph/Private/BlueprintActionFilter.cpp, строка 2505 · function

```
void FBlueprintActionFilter::EndFilterTestProfileEvent(FFilterTestProfileRecord * InEvent,bool bWasFiltered,double StartTime) const
```

AST · строки 2505–2525

```
2507 Если (InEvent)
2509   Если (InEvent->bOutputBeginEventEmitted)
2511     Вызывает FCpuProfilerTrace::OutputEndEvent()
2512     Записывает в InEvent->bOutputBeginEventEmitted значение false
2515   Если (IsFilterTestStatsLoggingEnabled())
2517     Обновляет InEvent->NumIterations операцией += с 1
2518     Обновляет InEvent->TotalTimeMs операцией += с (FPlatformTime::Seconds() - StartTime) * 1000.0f
2519     Если (bWasFiltered)
2521       Обновляет InEvent->NumFilteredOut операцией += с 1
```

<a id="sym-1009655"></a>

## FActionFilterCacheKey::FActionFilterCacheKey

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 11 · function

```
FActionFilterCacheKey::FActionFilterCacheKey(const FBlueprintActionInfo & InAction)
```

AST · строки 11–16

```
13 Записывает в KeyHash значение GetTypeHash(InAction.NodeSpawner)
14 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(InAction.GetActionOwner()))
15 Записывает в KeyHash значение HashCombine(KeyHash, InAction.GetBindings().Num())
```

<a id="sym-1009656"></a>

## operator ==

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 18 · function

```
bool operator ==(const FActionFilterCacheKey & A,const FActionFilterCacheKey & B)
```

Результат определяет оператор == для левого операнда A.KeyHash и правого операнда B.KeyHash.

AST · строки 18–21

```
20 Возвращает A.KeyHash == B.KeyHash
```

<a id="sym-1009657"></a>

## GetTypeHash

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 23 · function

```
uint32 GetTypeHash(const FActionFilterCacheKey & InKey)
```

AST · строки 23–26

```
25 Возвращает InKey.KeyHash
```

<a id="sym-1009658"></a>

## TActionFilterCacheKeyNode::TActionFilterCacheKeyNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 36 · function

```
TActionFilterCacheKeyNode::TActionFilterCacheKeyNode(const TKeyType & Key,TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr)
```

AST · строки 36–39

```
36 Инициализирует — : Key(MakeShared<TKeyType>(Key)), Comparison(Comparison)
39 Пустое тело функции.
```

<a id="sym-1009659"></a>

## TActionFilterCacheKeyNode::~TActionFilterCacheKeyNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 41 · prototype

```
TActionFilterCacheKeyNode::~TActionFilterCacheKeyNode()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1009660"></a>

## TActionFilterCacheKeyNode::UnCacheSelf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 43 · function

```
void TActionFilterCacheKeyNode::UnCacheSelf()
```

AST · строки 43–57

```
45 Если (Parent.IsValid())
47   Объявляет — const FSharedNode SharedParent = Parent.Pin();
50   Вызывает SharedParent->Children.RemoveSingleSwap(this->AsShared(), EAllowShrinking::No)
52   Если (SharedParent->Children.IsEmpty())
54     Вызывает SharedParent->UnCacheSelf()
```

<a id="sym-1009661"></a>

## TActionFilterCacheKeyNode::KeysMatch

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 61 · function

```
bool TActionFilterCacheKeyNode::KeysMatch(const void * RawKey) const
```

AST · строки 61–71

```
63 Если (Comparison.IsBound())
65   Возвращает Comparison.Execute(*Key, *StaticCast<const TKeyType*>(RawKey))
67 Иначе
69   Возвращает *Key == *StaticCast<const TKeyType*>(RawKey)
```

<a id="sym-1009662"></a>

## TActionFilterCacheLeaf::TActionFilterCacheLeaf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 84 · function

```
TActionFilterCacheLeaf::TActionFilterCacheLeaf(const TKeyType & Key,TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr)
```

AST · строки 84–87

```
84 Инициализирует — : TActionFilterCacheKeyNode<TKeyType>(Key, Comparison), CachedFilterResults(MakeShared<TMap<FActionFilterCacheKey, bool>>())
87 Пустое тело функции.
```

<a id="sym-1009663"></a>

## TActionFilterCacheLeaf::~TActionFilterCacheLeaf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 89 · prototype

```
TActionFilterCacheLeaf::~TActionFilterCacheLeaf()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1009664"></a>

## TActionFilterCacheLeaf::GetLeafAccessCount

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 91 · function

```
uint32 TActionFilterCacheLeaf::GetLeafAccessCount() const
```

AST · строки 91–94

```
93 Возвращает AccessCount
```

<a id="sym-1009665"></a>

## TActionFilterCacheLeaf::DecrementLeafAccessCount

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 97 · function

```
void TActionFilterCacheLeaf::DecrementLeafAccessCount()
```

AST · строки 97–103

```
99 Если (AccessCount > 0)
101   Операция — --AccessCount
```

<a id="sym-1009666"></a>

## FActionFilterCache::FActionFilterCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 113 · function

```
FActionFilterCache::FActionFilterCache()
```

AST · строки 113–123

```
115 Если (!ReloadCompleteDelegate.IsValid())
117   Записывает в ReloadCompleteDelegate значение FCoreUObjectDelegates::ReloadCompleteDelegate.AddStatic(&FActionFilterCache::OnReloadComplete)
119 Если (!ModuleChangedDelegate.IsValid())
121   Записывает в ModuleChangedDelegate значение FModuleManager::Get().OnModulesChanged().AddStatic(&FActionFilterCache::OnModuleChanged)
```

<a id="sym-1009667"></a>

## FActionFilterCache::OnReloadComplete

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 125 · function

```
void FActionFilterCache::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление ClearAllCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает ClearAllCache()
```

<a id="sym-1009668"></a>

## FActionFilterCache::OnModuleChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 130 · function

```
void FActionFilterCache::OnModuleChanged(FName ModuleName,EModuleChangeReason ChangeReason)
```

Передаёт управление ClearAllCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает ClearAllCache()
```

<a id="sym-1009669"></a>

## FActionFilterCache::ClearAllCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 135 · function

```
void FActionFilterCache::ClearAllCache()
```

AST · строки 135–139

```
137 Записывает в SharedCache значение MakeShared<FActionFilterCacheNode>()
138 Вызывает CacheLeafs.Empty()
```

<a id="sym-1009670"></a>

## FActionFilterCache::CacheFilteredResult

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 141 · function

```
void FActionFilterCache::CacheFilteredResult(const FBlueprintActionFilter & Filter,FBlueprintActionInfo & BlueprintAction,bool bWasFilteredOut)
```

AST · строки 141–145

```
143 Объявляет — const TSharedPtr<TMap<FActionFilterCacheKey, bool>> Cache = GetCachedFilterResults(Filter);
144 Вызывает Cache->Add(FActionFilterCacheKey(BlueprintAction), bWasFilteredOut)
```

<a id="sym-1009671"></a>

## FActionFilterCache::IsFilteredByCachedResult

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 147 · function

```
bool FActionFilterCache::IsFilteredByCachedResult(const FBlueprintActionFilter & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 147–156

```
149 Объявляет — const TSharedPtr<TMap<FActionFilterCacheKey, bool>> Cache = GetCachedFilterResults(Filter);
150 Если (const bool* Result = Cache->Find(FActionFilterCacheKey(BlueprintAction)))
152   Возвращает *Result
155 Возвращает false
```

<a id="sym-1009672"></a>

## FActionFilterCache::GetCachedFilterResults

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 158 · function

```
TSharedPtr<TMap<FActionFilterCacheKey,bool>> FActionFilterCache::GetCachedFilterResults(const FBlueprintActionFilter & Filter)
```

AST · строки 158–233

```
161 Если (CachedFilterResults.IsValid())
163   Возвращает CachedFilterResults
166 Объявляет — TSharedPtr<FActionFilterCacheNode> Current = SharedCache;
169 Операция — #define LOOKUP_CACHE_KEY(Key) \ FindOrCacheChildNode(Current, Key, #Key)
173 Операция — #define LOOKUP_CACHE_KEY_LEAF(Key) \ FindOrCacheLeaf(Current, Key, #Key)
179 Операция — #define LOOKUP_CACHE_KEY_PREDICATE(Key, Comparison) \ FindOrCacheChildNode<decltype(Key)>(Current, Key, #Key, TDelegate<bool(const decltype(Key)&, const decltype(Key)&)>::CreateLambda(Comparison))
185 Операция — #define LOOKUP_CACHE_KEY_LEAF_PREDICATE(Key, Comparison) \ FindOrCacheLeaf<decltype(Key)>(Current, Key, #Key, TDelegate<bool(const decltype(Key)&, const decltype(Key)&)>::CreateLambda(Comparison))
195 Вызывает LOOKUP_CACHE_KEY(Filter.Context.Blueprints)
196 Вызывает LOOKUP_CACHE_KEY(Filter.Context.Graphs)
197 Вызывает LOOKUP_CACHE_KEY(Filter.Context.EditorPtr)
200 Вызывает LOOKUP_CACHE_KEY(Filter.TargetClasses)
203 Вызывает LOOKUP_CACHE_KEY(Filter.RejectedNodeTypes)
204 Вызывает LOOKUP_CACHE_KEY(Filter.PermittedNodeTypes)
210 Вызывает LOOKUP_CACHE_KEY_LEAF_PREDICATE(Filter.Context.Pins, [](const TArray<UEdGraphPin*>& A, const TArray<UEdGraphPin*>& B) { if (A.Num() != B.Num()) { return false; } for (int32 Index = 0; Index < A.Num(); ++Index) { if (A[Index]->Direction != B[Index]->Direction) { return false; } if (A[Index]->PinType != B[Index]->PinType) { return false; } } return true; })
232 Возвращает CachedFilterResults
```

<a id="sym-1009673"></a>

## FActionFilterCache::GetCachedFilterResults::__anone4001bb80102

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 211 · function

```
FActionFilterCache::GetCachedFilterResults::__anone4001bb80102(const TArray<UEdGraphPin*>& A, const TArray<UEdGraphPin*>& B)
```

Лямбда AST · строки 211–228

```
210 Захват лямбды — []
212 Если (A.Num() != B.Num())
214   Возвращает false
216 Цикл — for (int32 Index = 0; Index < A.Num(); ++Index)
218   Если (A[Index]->Direction != B[Index]->Direction)
220     Возвращает false
222   Если (A[Index]->PinType != B[Index]->PinType)
224     Возвращает false
227 Возвращает true
```

<a id="sym-1009674"></a>

## FActionFilterCache::PopCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.cpp, строка 235 · function

```
void FActionFilterCache::PopCache()
```

AST · строки 235–267

```
237 Объявляет — int32 MinIndex = 0;
238 Объявляет — uint32 MinAccessCount = TNumericLimits<uint32>::Max();
239 Цикл — for (int32 LeafIndex = 0; LeafIndex < CacheLeafs.Num(); ++LeafIndex)
241   Объявляет — TWeakPtr<FActionFilterCacheNode>& Leaf = CacheLeafs[LeafIndex];
243   Если (!Leaf.IsValid())
245     Записывает в MinIndex значение LeafIndex
246     Выходит из ближайшего цикла или switch — break;
249   Объявляет — const uint32 AccessCount = Leaf.Pin()->GetLeafAccessCount();
250   Если (AccessCount < MinAccessCount)
252     Записывает в MinAccessCount значение AccessCount
253     Записывает в MinIndex значение LeafIndex
257   Вызывает Leaf.Pin()->DecrementLeafAccessCount()
260 Объявляет — TWeakPtr<FActionFilterCacheNode> RemovedElement = CacheLeafs[MinIndex];
261 Если (RemovedElement.IsValid())
263   Вызывает RemovedElement.Pin()->UnCacheSelf()
266 Вызывает CacheLeafs.RemoveAt(MinIndex, EAllowShrinking::No)
```

<a id="sym-1009675"></a>

## FActionFilterCacheKey::FActionFilterCacheKey

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 22 · prototype

```
FActionFilterCacheKey::FActionFilterCacheKey(const FBlueprintActionInfo & InAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009655)

<a id="sym-1009676"></a>

## operator ==

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 25 · prototype

```
bool operator ==(const FActionFilterCacheKey & A,const FActionFilterCacheKey & B)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009656)

<a id="sym-1009677"></a>

## GetTypeHash

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 26 · prototype

```
uint32 GetTypeHash(const FActionFilterCacheKey & InKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009657)

<a id="sym-1009678"></a>

## FActionFilterCacheNode::FActionFilterCacheNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 58 · prototype

```
FActionFilterCacheNode::FActionFilterCacheNode()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1009679"></a>

## FActionFilterCacheNode::~FActionFilterCacheNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 59 · prototype

```
FActionFilterCacheNode::~FActionFilterCacheNode()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1009680"></a>

## FActionFilterCacheNode::Find

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 63 · function

```
TSharedKeyNode<TKeyType> FActionFilterCacheNode::Find(const TKeyType & Key) const
```

AST · строки 63–73

```
65 Перебор — for (const TSharedPtr<FActionFilterCacheNode>& Child : Children)
67   Если (Child->KeysMatch(&Key))
69     Возвращает StaticCastSharedPtr<TActionFilterCacheKeyNode<TKeyType>>(Child)
72 Возвращает nullptr
```

<a id="sym-1009681"></a>

## FActionFilterCacheNode::FindOrCacheChildNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 80 · function

```
TSharedKeyNode<TKeyType> FActionFilterCacheNode::FindOrCacheChildNode(const TKeyType & Key,const FString & InDebugName=FString (),TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr,bool * OutFoundWithoutCaching=nullptr)
```

AST · строки 80–97

```
82 Объявляет — TSharedKeyNode<TKeyType> Result = Find(Key);
83 Если (OutFoundWithoutCaching)
85   Записывает в *OutFoundWithoutCaching значение Result.IsValid()
88 Если (Result.IsValid())
90   Возвращает Result
93 Ветка препроцессора — #if UE_BUILD_DEBUG
94   Записывает в DebugName значение InDebugName
96 Возвращает Cache(new TActionFilterCacheKeyNode<TKeyType>(Key, Comparison))
```

<a id="sym-1009682"></a>

## FActionFilterCacheNode::FindOrCacheChildLeaf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 104 · function

```
TSharedLeaf<TKeyType> FActionFilterCacheNode::FindOrCacheChildLeaf(const TKeyType & Key,const FString & InDebugName=FString (),TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr,bool * OutFoundWithoutCaching=nullptr)
```

AST · строки 104–122

```
106 Объявляет — TSharedKeyNode<TKeyType> Result = Find(Key);
107 Если (OutFoundWithoutCaching)
109   Записывает в *OutFoundWithoutCaching значение Result.IsValid()
112 Если (Result.IsValid())
114   Объявляет — TSharedLeaf<TKeyType> Leaf = StaticCastSharedPtr<TActionFilterCacheLeaf<TKeyType>>(Result);
115   Операция — ++Leaf->AccessCount
116   Возвращает Leaf
118 Ветка препроцессора — #if UE_BUILD_DEBUG
119   Записывает в DebugName значение InDebugName
121 Возвращает Cache(new TActionFilterCacheLeaf<TKeyType>(Key, Comparison))
```

<a id="sym-1009683"></a>

## FActionFilterCacheNode::GetLeafAccessCount

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 126 · function

```
uint32 FActionFilterCacheNode::GetLeafAccessCount() const
```

AST с фрагментами · строки 126–130

```
128 Вызывает checkf(false, TEXT("GetLeafAccessCount was called on a non-leaf node"))
129 Возвращает 0
```

<a id="sym-1009684"></a>

## FActionFilterCacheNode::DecrementLeafAccessCount

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 134 · function

```
void FActionFilterCacheNode::DecrementLeafAccessCount()
```

Текст тела в диапазоне Ctags · строки 134–137

```
136 Строка реализации — checkf(false, TEXT("DecrementLeafAccessCount was called on a non-leaf node"))
```

<a id="sym-1009685"></a>

## FActionFilterCacheNode::UnCacheSelf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 140 · function

```
void FActionFilterCacheNode::UnCacheSelf()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1009686"></a>

## FActionFilterCacheNode::KeysMatch

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 147 · function

```
bool FActionFilterCacheNode::KeysMatch(const void * RawKey) const
```

AST с фрагментами · строки 147–151

```
149 Вызывает checkf(false, TEXT("Tried to call KeysMatch on a Node with no keys"))
150 Возвращает false
```

<a id="sym-1009687"></a>

## FActionFilterCacheNode::Cache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 154 · function

```
TSharedPtr<TNodeType> FActionFilterCacheNode::Cache(TNodeType * Child)
```

AST · строки 154–159

```
156 Записывает в Child->Parent значение AsShared()
157 Вызывает Children.Emplace(MakeShareable<FActionFilterCacheNode>(Child))
158 Возвращает StaticCastSharedPtr<TNodeType>(Children.Last())
```

<a id="sym-1009688"></a>

## FActionFilterCache::FActionFilterCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 178 · prototype

```
FActionFilterCache::FActionFilterCache()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009666)

<a id="sym-1009689"></a>

## FActionFilterCache::OnReloadComplete

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 180 · prototype

```
void FActionFilterCache::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009667)

<a id="sym-1009690"></a>

## FActionFilterCache::OnModuleChanged

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 181 · prototype

```
void FActionFilterCache::OnModuleChanged(FName ModuleName,EModuleChangeReason ChangeReason)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009668)

<a id="sym-1009691"></a>

## FActionFilterCache::ClearAllCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 182 · prototype

```
void FActionFilterCache::ClearAllCache()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009669)

<a id="sym-1009692"></a>

## FActionFilterCache::GetCachedFilterResults

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 186 · prototype

```
TSharedPtr<TMap<FActionFilterCacheKey,bool>> FActionFilterCache::GetCachedFilterResults(const FBlueprintActionFilter & Filter)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009672)

Комментарий исходника

```
get the cached map used by FBlueprintActionFilter::IsFilteredByThis to determine whether BP actions are filtered out
```

<a id="sym-1009693"></a>

## FActionFilterCache::FindOrCacheChildNode

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 189 · function

```
void FActionFilterCache::FindOrCacheChildNode(TSharedPtr<FActionFilterCacheNode> & Current,const TKeyType & Key,FString DebugName,TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr)
```

AST · строки 189–194

```
191 Объявляет — TSharedPtr<TActionFilterCacheKeyNode<TKeyType>> Found = Current->FindOrCacheChildNode(Key, DebugName, Comparison);
192 Записывает в Current значение StaticCastSharedPtr<FActionFilterCacheNode>(Found)
```

<a id="sym-1009694"></a>

## FActionFilterCache::FindOrCacheLeaf

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 197 · function

```
void FActionFilterCache::FindOrCacheLeaf(TSharedPtr<FActionFilterCacheNode> & Current,const TKeyType & Key,FString DebugName,TDelegate<bool (const TKeyType &,const TKeyType &)> Comparison=nullptr)
```

AST · строки 197–213

```
199 Объявляет — bool bFoundWithoutCaching = false;
200 Объявляет — TSharedPtr<TActionFilterCacheLeaf<TKeyType>> Found = Current->FindOrCacheChildLeaf(Key, DebugName, Comparison, &bFoundWithoutCaching);
201 Записывает в CachedFilterResults значение Found->CachedFilterResults
202 Записывает в Current значение StaticCastSharedPtr<FActionFilterCacheNode>(Found)
205 Если (!bFoundWithoutCaching)
207   Если (CacheLeafs.Num() >= CVarCacheLeafCapacity.GetValueOnGameThread())
209     Вызывает PopCache()
211   Вызывает CacheLeafs.Push(Found)
```

<a id="sym-1009695"></a>

## FActionFilterCache::PopCache

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 216 · prototype

```
void FActionFilterCache::PopCache()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009674)

Комментарий исходника

```
Find the least likely item in the cache to be used again, and remove it to make room for more data
```

<a id="sym-1009696"></a>

## FActionFilterCache::CacheFilteredResult

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 219 · prototype

```
void FActionFilterCache::CacheFilteredResult(const FBlueprintActionFilter & Filter,FBlueprintActionInfo & BlueprintAction,bool bWasFilteredOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009670)

Комментарий исходника

```
Cache result
```

<a id="sym-1009697"></a>

## FActionFilterCache::IsFilteredByCachedResult

Source/Editor/BlueprintGraph/Private/BlueprintActionFilterResultCache.h, строка 222 · prototype

```
bool FActionFilterCache::IsFilteredByCachedResult(const FBlueprintActionFilter & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009671)

Комментарий исходника

```
Filter function
```

<a id="sym-1009698"></a>

## UBlueprintAssetNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintAssetNodeSpawner.cpp, строка 15 · function

```
UBlueprintAssetNodeSpawner * UBlueprintAssetNodeSpawner::Create(TSubclassOf<UEdGraphNode> const InNodeClass,const FAssetData & InAssetData,UObject * InOuter,FCustomizeNodeDelegate InPostSpawnDelegate)
```

AST · строки 15–31

```
17 Вызывает check(InNodeClass != nullptr)
18 Вызывает check(InNodeClass->IsChildOf<UEdGraphNode>())
20 Если (InOuter == nullptr)
22   Записывает в InOuter значение GetTransientPackage()
25 Объявляет — UBlueprintAssetNodeSpawner* NodeSpawner = NewObject<UBlueprintAssetNodeSpawner>(InOuter);
26 Записывает в NodeSpawner->NodeClass значение InNodeClass
27 Записывает в NodeSpawner->CustomizeNodeDelegate значение InPostSpawnDelegate
28 Записывает в NodeSpawner->AssetData значение InAssetData
30 Возвращает NodeSpawner
```

<a id="sym-1009699"></a>

## UBlueprintAssetNodeSpawner::GetAssetData

Source/Editor/BlueprintGraph/Private/BlueprintAssetNodeSpawner.cpp, строка 33 · function

```
const FAssetData & UBlueprintAssetNodeSpawner::GetAssetData() const
```

Границы Ctags · строки 33–36

```
35 Возвращает AssetData
```

<a id="sym-1009700"></a>

## BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuName

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 43 · prototype

```
FText BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuName(FMulticastDelegateProperty const * Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009702)

<a id="sym-1009701"></a>

## BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuCategory

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 44 · prototype

```
FText BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuCategory(FMulticastDelegateProperty const * Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009703)

<a id="sym-1009702"></a>

## BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuName

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 48 · function

```
FText BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuName(FMulticastDelegateProperty const * Delegate)
```

AST · строки 48–54

```
50 Объявляет — bool const bShowFriendlyNames = GetDefault<UEditorStyleSettings>()->bShowFriendlyNames;
51 Объявляет — FText const DelegateName = bShowFriendlyNames ? FText::FromString(UEditorEngine::GetFriendlyName(Delegate)) : FText::FromName(Delegate->GetFName());
53 Возвращает FText::Format(LOCTEXT("ComponentEventName", "Add {0}"), DelegateName)
```

<a id="sym-1009703"></a>

## BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuCategory

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 57 · function

```
FText BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuCategory(FMulticastDelegateProperty const * Delegate)
```

AST · строки 57–65

```
59 Объявляет — FText DelegateCategory = FText::FromString(FObjectEditorUtils::GetCategory(Delegate));
60 Если (DelegateCategory.IsEmpty())
62   Записывает в DelegateCategory значение FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Delegates)
64 Возвращает DelegateCategory
```

<a id="sym-1009704"></a>

## UBlueprintBoundEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 72 · function

```
UBlueprintBoundEventNodeSpawner * UBlueprintBoundEventNodeSpawner::Create(TSubclassOf<UK2Node_Event> NodeClass,FMulticastDelegateProperty * EventDelegate,UObject * Outer)
```

AST · строки 72–91

```
74 Если (Outer == nullptr)
76   Записывает в Outer значение GetTransientPackage()
79 Объявляет — UBlueprintBoundEventNodeSpawner* NodeSpawner = NewObject<UBlueprintBoundEventNodeSpawner>(Outer);
80 Записывает в NodeSpawner->NodeClass значение NodeClass
81 Записывает в NodeSpawner->EventDelegate значение EventDelegate
83 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
84 Записывает в MenuSignature.MenuName значение BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuName(EventDelegate)
85 Записывает в MenuSignature.Category значение BlueprintBoundEventNodeSpawnerImpl::GetDefaultMenuCategory(EventDelegate)
88 Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
90 Возвращает NodeSpawner
```

<a id="sym-1009705"></a>

## UBlueprintBoundEventNodeSpawner::UBlueprintBoundEventNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 94 · function

```
UBlueprintBoundEventNodeSpawner::UBlueprintBoundEventNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 94–98

```
95 Инициализирует — : Super(ObjectInitializer) , EventDelegate(nullptr)
97 Пустое тело функции.
```

<a id="sym-1009706"></a>

## UBlueprintBoundEventNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 101 · function

```
FBlueprintNodeSignature UBlueprintBoundEventNodeSpawner::GetSpawnerSignature() const
```

Возвращает результат FBlueprintNodeSignature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–107

```
106 Возвращает FBlueprintNodeSignature()
```

<a id="sym-1009707"></a>

## UBlueprintBoundEventNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 110 · function

```
UEdGraphNode * UBlueprintBoundEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 110–118

```
112 Объявляет — UK2Node_Event* EventNode = nullptr;
113 Если (Bindings.Num() > 0)
115   Записывает в EventNode значение CastChecked<UK2Node_Event>(Super::Invoke(ParentGraph, Bindings, Location))
117 Возвращает EventNode
```

<a id="sym-1009708"></a>

## UBlueprintBoundEventNodeSpawner::FindPreExistingEvent

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 121 · function

```
UK2Node_Event const * UBlueprintBoundEventNodeSpawner::FindPreExistingEvent(UBlueprint * Blueprint,FBindingSet const & Bindings) const
```

AST · строки 121–143

```
123 Объявляет — UK2Node_Event const* PreExistingEvent = nullptr;
125 Объявляет — FBindingObject BoundObject;
126 Если (Bindings.Num() > 0)
128   Записывает в BoundObject значение *Bindings.CreateConstIterator()
131 Если (BoundObject != nullptr)
133   Если (NodeClass->IsChildOf<UK2Node_ComponentBoundEvent>())
135     Записывает в PreExistingEvent значение FKismetEditorUtilities::FindBoundEventForComponent(Blueprint, EventDelegate->GetFName(), BoundObject.GetFName())
137   Иначе
137     Если (NodeClass->IsChildOf<UK2Node_ActorBoundEvent>())
139       Записывает в PreExistingEvent значение FKismetEditorUtilities::FindBoundEventForActor(CastChecked<AActor>(BoundObject.Get<UObject>()), EventDelegate->GetFName())
142 Возвращает PreExistingEvent
```

<a id="sym-1009709"></a>

## UBlueprintBoundEventNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 146 · function

```
bool UBlueprintBoundEventNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

AST · строки 146–172

```
148 Объявляет — bool bMatchesNodeType = false;
149 Если (NodeClass->IsChildOf<UK2Node_ComponentBoundEvent>())
151   Объявляет — FObjectProperty const* BindingProperty = BindingCandidate.Get<FObjectProperty>();
152   Записывает в bMatchesNodeType значение (BindingProperty != nullptr)
154 Иначе
154   Если (NodeClass->IsChildOf<UK2Node_ActorBoundEvent>())
156     Записывает в bMatchesNodeType значение BindingCandidate.IsA<AActor>()
159 Объявляет — const FMulticastDelegateProperty* Delegate = GetEventDelegate();
161 Если ( !ensureMsgf(!FBlueprintNodeSpawnerUtils::IsStaleFieldAction(this), TEXT("Invalid BlueprintBoundEventNodeSpawner (for %s). Was the action database properly updated when this class was compiled?"), *Delegate->GetOwnerClass()->GetName()))
165   Возвращает false
168 Объявляет — UClass* DelegateOwner = Delegate->GetOwnerClass()->GetAuthoritativeClass();
169 Объявляет — UClass* BindingClass = FBlueprintNodeSpawnerUtils::GetBindingClass(BindingCandidate)->GetAuthoritativeClass();
171 Возвращает bMatchesNodeType && BindingClass && BindingClass->IsChildOf(DelegateOwner) && !FObjectEditorUtils::IsVariableCategoryHiddenFromClass(Delegate, BindingClass)
```

<a id="sym-1009710"></a>

## UBlueprintBoundEventNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 175 · function

```
bool UBlueprintBoundEventNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

AST · строки 175–197

```
177 Объявляет — bool bWasBound = false;
178 Если (UK2Node_ComponentBoundEvent* ComponentEventNode = Cast<UK2Node_ComponentBoundEvent>(Node))
180   Если (FObjectProperty const* BoundProperty = Binding.Get<FObjectProperty>())
182     Вызывает ComponentEventNode->InitializeComponentBoundEventParams(BoundProperty, EventDelegate.Get())
183     Записывает в bWasBound значение true
184     Вызывает Node->ReconstructNode()
187 Иначе
187   Если (UK2Node_ActorBoundEvent* ActorEventNode = CastChecked<UK2Node_ActorBoundEvent>(Node))
189     Если (AActor* BoundActor = Binding.Get<AActor>())
191       Вызывает ActorEventNode->InitializeActorBoundEventParams(BoundActor, EventDelegate.Get())
192       Записывает в bWasBound значение true
193       Вызывает Node->ReconstructNode()
196 Возвращает bWasBound
```

<a id="sym-1009711"></a>

## UBlueprintBoundEventNodeSpawner::GetEventDelegate

Source/Editor/BlueprintGraph/Private/BlueprintBoundEventNodeSpawner.cpp, строка 200 · function

```
FMulticastDelegateProperty const * UBlueprintBoundEventNodeSpawner::GetEventDelegate() const
```

Возвращает результат EventDelegate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает EventDelegate.Get()
```

<a id="sym-1009712"></a>

## UBlueprintBoundNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 20 · function

```
UBlueprintBoundNodeSpawner * UBlueprintBoundNodeSpawner::Create(TSubclassOf<UEdGraphNode> NodeClass,UObject * Outer)
```

AST · строки 20–31

```
22 Если (Outer == nullptr)
24   Записывает в Outer значение GetTransientPackage()
27 Объявляет — UBlueprintBoundNodeSpawner* NodeSpawner = NewObject<UBlueprintBoundNodeSpawner>(Outer);
28 Записывает в NodeSpawner->NodeClass значение NodeClass
30 Возвращает NodeSpawner
```

<a id="sym-1009713"></a>

## UBlueprintBoundNodeSpawner::UBlueprintBoundNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 34 · function

```
UBlueprintBoundNodeSpawner::UBlueprintBoundNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 34–37

```
35 Инициализирует — : Super(ObjectInitializer)
36 Пустое тело функции.
```

<a id="sym-1009714"></a>

## UBlueprintBoundNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 40 · function

```
FBlueprintNodeSignature UBlueprintBoundNodeSpawner::GetSpawnerSignature() const
```

Возвращает результат FBlueprintNodeSignature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–46

```
45 Возвращает FBlueprintNodeSignature()
```

<a id="sym-1009715"></a>

## UBlueprintBoundNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 49 · function

```
UEdGraphNode * UBlueprintBoundNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 49–62

```
51 Объявляет — UEdGraphNode* Result = nullptr;
52 Если ( FindPreExistingNodeDelegate.IsBound() )
54   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
55   Записывает в Result значение FindPreExistingNodeDelegate.Execute( Blueprint, Bindings )
57 Если ( Result == nullptr)
59   Записывает в Result значение UBlueprintNodeSpawner::Invoke( ParentGraph, Bindings, Location )
61 Возвращает Result
```

<a id="sym-1009716"></a>

## UBlueprintBoundNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 65 · function

```
bool UBlueprintBoundNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

AST · строки 65–72

```
67 Если (CanBindObjectDelegate.IsBound())
69   Возвращает CanBindObjectDelegate.Execute(BindingCandidate.Get<UObject>())
71 Возвращает false
```

<a id="sym-1009717"></a>

## UBlueprintBoundNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Private/BlueprintBoundNodeSpawner.cpp, строка 75 · function

```
bool UBlueprintBoundNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

AST · строки 75–82

```
77 Если (OnBindObjectDelegate.IsBound())
79   Возвращает OnBindObjectDelegate.Execute(Node, Binding.Get<UObject>())
81 Возвращает false
```

<a id="sym-1009718"></a>

## BlueprintComponentNodeSpawnerImpl::GetMenuCategoryFormat

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 53 · function

```
FText BlueprintComponentNodeSpawnerImpl::GetMenuCategoryFormat()
```

Возвращает результат LOCTEXT с аргументами "ComponentCategory", "Add Component|{0}". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("ComponentCategory", "Add Component|{0}")
```

<a id="sym-1009719"></a>

## BlueprintComponentNodeSpawnerImpl::GetDefaultMenuCategory

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 59 · function

```
FText BlueprintComponentNodeSpawnerImpl::GetDefaultMenuCategory(const TSubclassOf<UActorComponent> ComponentClass)
```

AST · строки 59–72

```
61 Объявляет — TArray<FString> ClassGroupNames;
62 Вызывает ComponentClass->GetClassGroupNames(ClassGroupNames)
64 Объявляет — static const FText DefaultClassGroup(LOCTEXT("DefaultClassGroup", "Common"));
66 Если (ClassGroupNames.Contains(DefaultClassGroup.ToString()) || (ClassGroupNames.Num() == 0))
68   Возвращает DefaultClassGroup
71 Возвращает FText::FromString(ClassGroupNames[0])
```

<a id="sym-1009720"></a>

## UBlueprintComponentNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 80 · function

```
UBlueprintComponentNodeSpawner * UBlueprintComponentNodeSpawner::Create(const FComponentTypeEntry & Entry)
```

AST · строки 80–148

```
82 Объявляет — using namespace BlueprintComponentNodeSpawnerImpl;
84 Объявляет — UClass* ComponentClass = Entry.ComponentClass;
85 Если (ComponentClass == nullptr)
89   Объявляет — UBlueprintComponentNodeSpawner* NodeSpawner = NewObject<UBlueprintComponentNodeSpawner>(GetTransientPackage());
90   Записывает в NodeSpawner->ComponentClass значение nullptr
91   Записывает в NodeSpawner->NodeClass значение UK2Node_AddComponent::StaticClass()
92   Записывает в NodeSpawner->ComponentName значение Entry.ComponentName
93   Записывает в NodeSpawner->ComponentAssetName значение Entry.ComponentAssetName
95   Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
96   Объявляет — FText const ComponentTypeName = FText::FromString(Entry.ComponentName);
97   Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("AddComponentMenuName", "Add {0}"), ComponentTypeName)
100   Записывает в MenuSignature.Category значение FText::Format(GetMenuCategoryFormat(), LOCTEXT("BlueprintComponentCategory", "Custom"))
101   Записывает в MenuSignature.Tooltip значение FText::Format(LOCTEXT("AddComponentTooltip", "Spawn a {0}"), ComponentTypeName)
104   Если (MenuSignature.Keywords.IsEmpty())
106     Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
111   Записывает в MenuSignature.Icon значение FSlateIconFinder::FindIconForClass(UActorComponent::StaticClass())
112   Записывает в MenuSignature.DocLink значение TEXT("Shared/GraphNodes/Blueprint/UK2Node_AddComponent")
113   Записывает в MenuSignature.DocExcerptTag значение TEXT("AddComponent")
115   Возвращает NodeSpawner
118 Если (ComponentClass->ClassWithin && ComponentClass->ClassWithin != UObject::StaticClass())
122   Возвращает nullptr
125 Объявляет — UClass* const AuthoritativeClass = ComponentClass->GetAuthoritativeClass();
127 Объявляет — UBlueprintComponentNodeSpawner* NodeSpawner = NewObject<UBlueprintComponentNodeSpawner>(GetTransientPackage());
128 Записывает в NodeSpawner->ComponentClass значение AuthoritativeClass
129 Записывает в NodeSpawner->NodeClass значение UK2Node_AddComponent::StaticClass()
131 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
132 Объявляет — FText const ComponentTypeName = AuthoritativeClass->GetDisplayNameText();
133 Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("AddComponentMenuName", "Add {0}"), ComponentTypeName)
134 Записывает в MenuSignature.Category значение FText::Format(GetMenuCategoryFormat(), GetDefaultMenuCategory(AuthoritativeClass))
135 Записывает в MenuSignature.Tooltip значение FText::Format(LOCTEXT("AddComponentTooltip", "Spawn a {0}"), ComponentTypeName)
136 Записывает в MenuSignature.Keywords значение AuthoritativeClass->GetMetaDataText(*FBlueprintMetadata::MD_FunctionKeywords.ToString(), TEXT("UObjectKeywords"), AuthoritativeClass->GetFullGroupName(false))
139 Если (MenuSignature.Keywords.IsEmpty())
141   Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
143 Записывает в MenuSignature.Icon значение FSlateIconFinder::FindIconForClass(AuthoritativeClass)
144 Записывает в MenuSignature.DocLink значение TEXT("Shared/GraphNodes/Blueprint/UK2Node_AddComponent")
145 Записывает в MenuSignature.DocExcerptTag значение AuthoritativeClass->GetName()
147 Возвращает NodeSpawner
```

<a id="sym-1009721"></a>

## UBlueprintComponentNodeSpawner::UBlueprintComponentNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 151 · function

```
UBlueprintComponentNodeSpawner::UBlueprintComponentNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 151–154

```
152 Инициализирует — : Super(ObjectInitializer)
153 Пустое тело функции.
```

<a id="sym-1009722"></a>

## UBlueprintComponentNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 157 · function

```
FBlueprintNodeSignature UBlueprintComponentNodeSpawner::GetSpawnerSignature() const
```

AST · строки 157–162

```
159 Объявляет — FBlueprintNodeSignature SpawnerSignature(NodeClass);
160 Вызывает SpawnerSignature.AddSubObject(ComponentClass.Get())
161 Возвращает SpawnerSignature
```

<a id="sym-1009723"></a>

## UBlueprintComponentNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 167 · function

```
UEdGraphNode * UBlueprintComponentNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 167–262

```
169 Объявляет — UClass* ComponentType = ComponentClass;
170 Объявляет — auto PostSpawnLambda = [ComponentType](UEdGraphNode* NewNode, bool bIsTemplateNode, FCustomizeNodeDelegate UserDelegate) { UK2Node_AddComponent* AddCompNode = CastChecked<UK2Node_AddComponent>(NewNode); UBlueprint* Blueprint = AddCompNode->GetBlueprint(); UFunction* AddComponentFunc = FindFieldChecked<UFunction>(AActor::StaticClass(), UK2Node_AddComponent::GetAddComponentFunctionName()); AddCompNode->FunctionReference.SetFromField<UFunction>(AddComponentFunc, !bIsTemplateNode && FBlueprintEditorUtils::IsActorBased(Blueprint)); AddCompNode->TemplateType = ComponentType; UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode); };
183 Объявляет — FCustomizeNodeDelegate PostSpawnDelegate = FCustomizeNodeDelegate::CreateLambda(PostSpawnLambda, CustomizeNodeDelegate);
185 Объявляет — UK2Node_AddComponent* NewNode = Super::SpawnNode<UK2Node_AddComponent>(NodeClass, ParentGraph, FBindingSet(), Location, PostSpawnDelegate);
186 Если (NewNode->Pins.Num() == 0)
188   Вызывает NewNode->AllocateDefaultPins()
192 Объявляет — UEdGraphPin* ReturnPin = NewNode->GetReturnValuePin();
193 Если (ReturnPin != nullptr)
195   Если (ComponentClass != nullptr)
197     Записывает в ReturnPin->PinType.PinSubCategoryObject значение ComponentType
199   Иначе
201     Записывает в ReturnPin->PinType.PinSubCategoryObject значение UActorComponent::StaticClass()
205 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
206 Если (!bIsTemplateNode)
208   Объявляет — TSubclassOf<UActorComponent> Class = ComponentClass;
209   Если (Class == nullptr)
211     Объявляет — const ELoadFlags LoadFlags = LOAD_None;
212     Объявляет — UObject* LoadedObject = LoadObject<UObject>(/*Outer =*/ nullptr, *ComponentAssetName, /*Filename =*/ nullptr, LoadFlags);
213     Если (LoadedObject == nullptr)
215       Возвращает nullptr
219     Если (const UBlueprint* LoadedObjectAsBlueprint = Cast<UBlueprint>(LoadedObject))
221       Записывает в Class значение TSubclassOf<UActorComponent>(LoadedObjectAsBlueprint->GeneratedClass)
223     Иначе
225       Записывает в Class значение TSubclassOf<UActorComponent>(Cast<UBlueprintGeneratedClass>(LoadedObject))
228     Если (Class == nullptr)
230       Возвращает nullptr
235     Записывает в NewNode->TemplateType значение Class
238   Объявляет — UActorComponent* ComponentTemplate = nullptr;
239   Если (FKismetEditorUtilities::IsClassABlueprintSpawnableComponent(Class))
241     Объявляет — UBlueprint* Blueprint = NewNode->GetBlueprint();
243     Объявляет — FName DesiredComponentName = NewNode->MakeNewComponentTemplateName(Blueprint->GeneratedClass, Class);
244     Записывает в ComponentTemplate значение NewObject<UActorComponent>(Blueprint->GeneratedClass, Class, DesiredComponentName, RF_ArchetypeObject | RF_Public | RF_Transactional)
246     Вызывает Blueprint->ComponentTemplates.Add(ComponentTemplate)
250   Объявляет — UEdGraphPin* TemplateNamePin = NewNode->GetTemplateNamePinChecked();
251   Если (TemplateNamePin != nullptr)
253     Записывает в TemplateNamePin->DefaultValue значение ComponentTemplate ? ComponentTemplate->GetName() : TEXT("")
255   Вызывает NewNode->ReconstructNode()
259 Вызывает ApplyBindings(NewNode, Bindings)
261 Возвращает NewNode
```

<a id="sym-1009724"></a>

## UBlueprintComponentNodeSpawner::Invoke::__anon6ad018fa0102

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 171 · function

```
UBlueprintComponentNodeSpawner::Invoke::__anon6ad018fa0102(UEdGraphNode* NewNode, bool bIsTemplateNode, FCustomizeNodeDelegate UserDelegate)
```

Лямбда AST · строки 171–181

```
170 Захват лямбды — [ComponentType]
172 Объявляет — UK2Node_AddComponent* AddCompNode = CastChecked<UK2Node_AddComponent>(NewNode);
173 Объявляет — UBlueprint* Blueprint = AddCompNode->GetBlueprint();
175 Объявляет — UFunction* AddComponentFunc = FindFieldChecked<UFunction>(AActor::StaticClass(), UK2Node_AddComponent::GetAddComponentFunctionName());
176 Вызывает AddCompNode->FunctionReference.SetFromField<UFunction>(AddComponentFunc, !bIsTemplateNode && FBlueprintEditorUtils::IsActorBased(Blueprint))
178 Записывает в AddCompNode->TemplateType значение ComponentType
180 Вызывает UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode)
```

<a id="sym-1009725"></a>

## UBlueprintComponentNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 265 · function

```
FBlueprintActionUiSpec UBlueprintComponentNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

AST · строки 265–287

```
267 Объявляет — UEdGraph* TargetGraph = (Context.Graphs.Num() > 0) ? Context.Graphs[0] : nullptr;
268 Объявляет — FBlueprintActionUiSpec MenuSignature = PrimeDefaultUiSpec(TargetGraph);
270 Если (Bindings.Num() > 0)
272   Объявляет — FText AssetName;
274   Объявляет — FBindingObject Binding = *Bindings.CreateConstIterator();
275   Если (Binding.IsValid())
277     Записывает в AssetName значение FText::FromName(Binding.GetFName())
281   Объявляет — FText const ComponentTypeName = FText::FromName(ComponentClass->GetFName());
282   Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("AddBoundComponentMenuName", "Add {0} (as {1})"), AssetName, ComponentTypeName)
283   Записывает в MenuSignature.Tooltip значение FText::Format(LOCTEXT("AddBoundComponentTooltip", "Spawn {0} using {1}"), ComponentTypeName, AssetName)
285 Вызывает DynamicUiSignatureGetter.ExecuteIfBound(Context, Bindings, &MenuSignature)
286 Возвращает MenuSignature
```

<a id="sym-1009726"></a>

## UBlueprintComponentNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 290 · function

```
bool UBlueprintComponentNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

AST · строки 290–299

```
292 Объявляет — bool bCanBindWith = false;
293 Если (BindingCandidate.IsUObject() && BindingCandidate.Get<UObject>()->IsAsset())
295   Объявляет — TArray< TSubclassOf<UActorComponent> > ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(BindingCandidate.Get<UObject>());
296   Записывает в bCanBindWith значение ComponentClasses.Contains(ComponentClass)
298 Возвращает bCanBindWith
```

<a id="sym-1009727"></a>

## UBlueprintComponentNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 302 · function

```
bool UBlueprintComponentNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

AST · строки 302–315

```
304 Объявляет — bool bSuccessfulBinding = false;
305 Объявляет — UK2Node_AddComponent* AddCompNode = CastChecked<UK2Node_AddComponent>(Node);
307 Объявляет — UActorComponent* ComponentTemplate = AddCompNode->GetTemplateFromNode();
308 Если (ComponentTemplate != nullptr)
310   Вызывает check(!Binding.IsValid() || Binding.IsUObject())
311   Записывает в bSuccessfulBinding значение FComponentAssetBrokerage::AssignAssetToComponent(ComponentTemplate, Binding.Get<UObject>())
312   Вызывает AddCompNode->ReconstructNode()
314 Возвращает bSuccessfulBinding
```

<a id="sym-1009728"></a>

## UBlueprintComponentNodeSpawner::GetComponentClass

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 318 · function

```
TSubclassOf<UActorComponent> UBlueprintComponentNodeSpawner::GetComponentClass() const
```

AST · строки 318–321

```
320 Возвращает ComponentClass
```

<a id="sym-1009729"></a>

## UBlueprintComponentNodeSpawner::IsTemplateNodeFilteredOut

Source/Editor/BlueprintGraph/Private/BlueprintComponentNodeSpawner.cpp, строка 324 · function

```
bool UBlueprintComponentNodeSpawner::IsTemplateNodeFilteredOut(const FBlueprintActionFilter & Filter) const
```

AST · строки 324–345

```
326 Объявляет — bool bIsFilteredOut = false;
328 Если (Filter.HasAnyFlags(FBlueprintActionFilter::BPFILTER_RejectNonImportedFields))
330   Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = Filter.Context.EditorPtr.Pin();
331   Если (BlueprintEditor.IsValid())
333     Если (ComponentClass)
335       Записывает в bIsFilteredOut значение BlueprintEditor->IsNonImportedObject(ComponentClass)
337     Иначе
337       Если (FPackageName::IsValidObjectPath(ComponentAssetName))
339         Записывает в bIsFilteredOut значение BlueprintEditor->IsNonImportedObject(ComponentAssetName)
344 Возвращает bIsFilteredOut || UBlueprintNodeSpawner::IsTemplateNodeFilteredOut(Filter)
```

<a id="sym-1009730"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuName

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 39 · prototype

```
FText BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuName(FMulticastDelegateProperty const * Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009733)

<a id="sym-1009731"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuCategory

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 40 · prototype

```
FText BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuCategory(FMulticastDelegateProperty const * Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009734)

<a id="sym-1009732"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuIcon

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 41 · prototype

```
FSlateIcon BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuIcon(FMulticastDelegateProperty const * Delegate,FLinearColor & ColorOut)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009735)

<a id="sym-1009733"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuName

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 45 · function

```
FText BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuName(FMulticastDelegateProperty const * Delegate)
```

AST · строки 45–49

```
47 Объявляет — bool const bShowFriendlyNames = GetDefault<UEditorStyleSettings>()->bShowFriendlyNames;
48 Возвращает bShowFriendlyNames ? FText::FromString(UEditorEngine::GetFriendlyName(Delegate)) : FText::FromName(Delegate->GetFName())
```

<a id="sym-1009734"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuCategory

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 52 · function

```
FText BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuCategory(FMulticastDelegateProperty const * Delegate)
```

AST · строки 52–60

```
54 Объявляет — FText DelegateCategory = FText::FromString(FObjectEditorUtils::GetCategory(Delegate));
55 Если (DelegateCategory.IsEmpty())
57   Записывает в DelegateCategory значение FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Delegates)
59 Возвращает DelegateCategory
```

<a id="sym-1009735"></a>

## BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuIcon

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 63 · function

```
FSlateIcon BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuIcon(FMulticastDelegateProperty const * Delegate,FLinearColor & ColorOut)
```

AST · строки 63–69

```
65 Объявляет — FName const PropertyName = Delegate->GetFName();
66 Объявляет — UStruct* const PropertyOwner = CastChecked<UStruct>(Delegate->GetOwner<UField>());
68 Возвращает UK2Node_Variable::GetVariableIconAndColor(PropertyOwner, PropertyName, ColorOut)
```

<a id="sym-1009736"></a>

## UBlueprintDelegateNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 76 · function

```
UBlueprintDelegateNodeSpawner * UBlueprintDelegateNodeSpawner::Create(TSubclassOf<UK2Node_BaseMCDelegate> NodeClass,FMulticastDelegateProperty const * const Property,UObject * Outer)
```

AST · строки 76–123

```
78 Вызывает check(Property != nullptr)
79 Если (Outer == nullptr)
81   Записывает в Outer значение GetTransientPackage()
88 Объявляет — UBlueprintDelegateNodeSpawner* NodeSpawner = NewObject<UBlueprintDelegateNodeSpawner>(Outer);
89 Вызывает NodeSpawner->SetField(const_cast<FMulticastDelegateProperty*>(Property))
90 Записывает в NodeSpawner->NodeClass значение NodeClass
96 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
98 Записывает в MenuSignature.Category значение BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuCategory(Property)
101 Записывает в MenuSignature.Icon значение BlueprintDelegateNodeSpawnerImpl::GetDefaultMenuIcon(Property, MenuSignature.IconTint)
107 Объявляет — auto SetDelegateLambda = [](UEdGraphNode* NewNode, FFieldVariant InField) { FMulticastDelegateProperty const* MCDProperty = CastField<FMulticastDelegateProperty>(InField.ToField()); UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(NewNode); if ((DelegateNode != nullptr) && (MCDProperty != nullptr)) { UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(NewNode); UClass* OwnerClass = MCDProperty->GetOwnerClass(); DelegateNode->SetFromProperty(MCDProperty, false, OwnerClass); } };
120 Записывает в NodeSpawner->SetNodeFieldDelegate значение FSetNodeFieldDelegate::CreateStatic(SetDelegateLambda)
122 Возвращает NodeSpawner
```

<a id="sym-1009737"></a>

## UBlueprintDelegateNodeSpawner::Create::__anonf3cea4620102

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 108 · function

```
UBlueprintDelegateNodeSpawner::Create::__anonf3cea4620102(UEdGraphNode* NewNode, FFieldVariant InField)
```

Лямбда AST · строки 108–119

```
107 Захват лямбды — []
109 Объявляет — FMulticastDelegateProperty const* MCDProperty = CastField<FMulticastDelegateProperty>(InField.ToField());
111 Объявляет — UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(NewNode);
112 Если ((DelegateNode != nullptr) && (MCDProperty != nullptr))
114   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(NewNode);
115   Объявляет — UClass* OwnerClass = MCDProperty->GetOwnerClass();
117   Вызывает DelegateNode->SetFromProperty(MCDProperty, false, OwnerClass)
```

<a id="sym-1009738"></a>

## UBlueprintDelegateNodeSpawner::UBlueprintDelegateNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 126 · function

```
UBlueprintDelegateNodeSpawner::UBlueprintDelegateNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 126–129

```
127 Инициализирует — : Super(ObjectInitializer)
128 Пустое тело функции.
```

<a id="sym-1009739"></a>

## UBlueprintDelegateNodeSpawner::GetDelegateProperty

Source/Editor/BlueprintGraph/Private/BlueprintDelegateNodeSpawner.cpp, строка 132 · function

```
FMulticastDelegateProperty const * UBlueprintDelegateNodeSpawner::GetDelegateProperty() const
```

AST · строки 132–135

```
134 Возвращает CastField<FMulticastDelegateProperty>(GetField().ToField())
```

<a id="sym-1009740"></a>

## UBlueprintEditorSettings::UBlueprintEditorSettings

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 30 · function

```
UBlueprintEditorSettings::UBlueprintEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–110

```
31 Инициализирует — : Super(ObjectInitializer) // Style Settings , bDrawMidpointArrowsInBlueprints(false) , bShowGraphInstructionText(true) , bHideUnrelatedNodes(false) , bShowShortTooltips(true) , bShowFunctionParameterIcon(true) , bShowFunctionLocalVariableIcon(true) // Workflow Settings , bEnableInputTriggerSupportWarnings(false) , bSplitContextTargetSettings(true) , bExposeAllMemberComponentFunctions(true) , bShowContextualFavorites(false) , bExposeDeprecatedFunctions(false) , bCompactCallOnMemberNodes(false) , bFlattenFavoritesMenus(true) , bAutoCastObjectConnections(false) , bShowViewportOnSimulate(false) , bSpawnDefaultBlueprintNodes(true) , bHideConstructionScriptComponentsInDetailsView(true) , bNavigateToNativeFunctionsFromCallNodes(true) , bDoubleClickNavigatesToParent(true) , bEnableTypePromotion(true) , bShowPanelContextMenuForIncompatibleConnections(true) , TypePromotionPinDenyList { UEdGraphSchema_K2::PC_String, UEdGraphSchema_K2::PC_Text } , BreakpointReloadMethod(EBlueprintBreakpointReloadMethod::RestoreAll) , bEnablePinValueInspectionTooltips(true) , bEnableNamespaceEditorFeatures(true) , bEnableContextMenuTimeSlicing(true) , ContextMenuTimeSlicingThresholdMs(50) , bIncludeActionsForSelectedAssetsInContextMenu(false) , bLimitAssetActionBindingToSingleSelectionOnly(false) , bLoadSelectedAssetsForContextMenuActionBinding(true) , bDoNotMarkAllInstancesDirtyOnDefaultValueChange(true) // Experimental , bFavorPureCastNodes(false) // Compiler Settings , SaveOnCompile(SoC_Never) , bJumpToNodeErrors(false) , bAllowExplicitImpureNodeDisabling(true) // Developer Settings , bShowActionMenuItemSignatures(false) // Perf Settings , NodeTemplateCacheCapMB(20.f) // Find-in-Blueprints Settings , AllowIndexAllBlueprints(EFiBIndexAllPermission::LoadOnly) , bSearchForReferencesWhenVariableTypeChanged(false) // No category , bShowInheritedVariables(false) , bAlwaysShowInterfacesInOverrides(true) , bShowParentClassInOverrides(true) , bShowEmptySections(true) , bShowAccessSpecifier(false) , bIncludeCommentNodesInBookmarksTab(true) , bShowBookmarksForCurrentDocumentOnlyInTab(false) , bEnableNamespaceFilteringFeatures(false) , bEnableNamespaceImportingFeatures(false) , bInheritImportedNamespacesFromParentBP(false)
91 Объявляет — UEditorExperimentalSettings const* ExperimentalSettings = GetDefault<UEditorExperimentalSettings>();
92 Записывает в bDrawMidpointArrowsInBlueprints значение ExperimentalSettings->bDrawMidpointArrowsInBlueprints
95 Объявляет — UEditorPerProjectUserSettings const* UserSettings = GetDefault<UEditorPerProjectUserSettings>();
96 Записывает в bShowActionMenuItemSignatures значение UserSettings->bDisplayActionListItemRefIds
98 Объявляет — FString const ClassConfigKey = GetClass()->GetPathName();
100 Объявляет — bool bOldSaveOnCompileVal = false;
102 Если (GConfig->GetBool(*ClassConfigKey, TEXT("bSaveOnCompile"), bOldSaveOnCompileVal, GEditorPerProjectIni) && bOldSaveOnCompileVal)
104   Записывает в SaveOnCompile значение SoC_SuccessOnly
107 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
108 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddUObject(this, &UBlueprintEditorSettings::OnAssetRenamed)
109 Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddUObject(this, &UBlueprintEditorSettings::OnAssetRemoved)
```

<a id="sym-1009741"></a>

## UBlueprintEditorSettings::OnAssetRenamed

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 112 · function

```
void UBlueprintEditorSettings::OnAssetRenamed(FAssetData const & AssetInfo,const FString & InOldName)
```

AST · строки 112–120

```
114 Объявляет — FPerBlueprintSettings Temp;
115 Если (PerBlueprintSettings.RemoveAndCopyValue(InOldName, Temp))
117   Вызывает PerBlueprintSettings.Add(AssetInfo.GetObjectPathString(), Temp)
118   Вызывает SaveConfig()
```

<a id="sym-1009742"></a>

## UBlueprintEditorSettings::OnAssetRemoved

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 122 · function

```
void UBlueprintEditorSettings::OnAssetRemoved(UObject * Object)
```

AST · строки 122–129

```
124 Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object))
126   Вызывает FKismetDebugUtilities::ClearBreakpoints(Blueprint)
127   Вызывает FKismetDebugUtilities::ClearPinWatches(Blueprint)
```

<a id="sym-1009743"></a>

## UBlueprintEditorSettings::PostInitProperties

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 131 · function

```
void UBlueprintEditorSettings::PostInitProperties()
```

AST · строки 131–142

```
133 Вызывает Super::PostInitProperties()
137 Записывает в bEnableNamespaceFilteringFeatures значение bEnableNamespaceEditorFeatures
138 Записывает в bEnableNamespaceImportingFeatures значение bEnableNamespaceEditorFeatures
141 Вызывает FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags()
```

<a id="sym-1009744"></a>

## UBlueprintEditorSettings::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 144 · function

```
void UBlueprintEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 144–191

```
146 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
148 Объявляет — bool bShouldRebuildRegistry = false;
150 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, bExposeDeprecatedFunctions))
152   Записывает в bShouldRebuildRegistry значение true
156 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, bEnableTypePromotion) || PropertyName == GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, TypePromotionPinDenyList))
159   Записывает в bShouldRebuildRegistry значение true
162 Если (bShouldRebuildRegistry)
164   Вызывает FBlueprintActionDatabase::Get().RefreshAll()
167 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, bEnableNamespaceEditorFeatures))
171   Записывает в bEnableNamespaceFilteringFeatures значение bEnableNamespaceEditorFeatures
172   Записывает в bEnableNamespaceImportingFeatures значение bEnableNamespaceEditorFeatures
175   Вызывает FBlueprintNamespaceHelper::RefreshEditorFeatureConsoleFlags()
178   Вызывает FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures()
180 Иначе
180   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, NamespacesToAlwaysInclude))
183     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
184     Перебор — for (const TSharedRef<IBlueprintEditor>& BlueprintEditor : BlueprintEditorModule.GetBlueprintEditors())
186       Вызывает BlueprintEditor->CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested)
190 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1009745"></a>

## UBlueprintEditorSettings::RegisterIsClassAllowedDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 193 · function

```
void UBlueprintEditorSettings::RegisterIsClassAllowedDelegate(const FName OwnerName,FOnIsClassAllowed Delegate)
```

Передаёт управление IsClassAllowedDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает IsClassAllowedDelegates.Add(OwnerName, Delegate)
```

<a id="sym-1009746"></a>

## UBlueprintEditorSettings::UnregisterIsClassAllowedDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 198 · function

```
void UBlueprintEditorSettings::UnregisterIsClassAllowedDelegate(const FName OwnerName)
```

Передаёт управление IsClassAllowedDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает IsClassAllowedDelegates.Remove(OwnerName)
```

<a id="sym-1009747"></a>

## UBlueprintEditorSettings::IsClassAllowed

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 203 · function

```
bool UBlueprintEditorSettings::IsClassAllowed(const UClass * InClass) const
```

AST · строки 203–213

```
205 Перебор — for (const TPair<FName, FOnIsClassAllowed>& DelegatePair : IsClassAllowedDelegates)
207   Если (!DelegatePair.Value.Execute(InClass))
209     Возвращает false
212 Возвращает true
```

<a id="sym-1009748"></a>

## UBlueprintEditorSettings::RegisterIsClassPathAllowedDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 215 · function

```
void UBlueprintEditorSettings::RegisterIsClassPathAllowedDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

Передаёт управление IsClassPathAllowedDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает IsClassPathAllowedDelegates.Add(OwnerName, Delegate)
```

<a id="sym-1009749"></a>

## UBlueprintEditorSettings::UnregisterIsClassPathAllowedDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 220 · function

```
void UBlueprintEditorSettings::UnregisterIsClassPathAllowedDelegate(const FName OwnerName)
```

Передаёт управление IsClassPathAllowedDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает IsClassPathAllowedDelegates.Remove(OwnerName)
```

<a id="sym-1009750"></a>

## UBlueprintEditorSettings::IsClassPathAllowed

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 225 · function

```
bool UBlueprintEditorSettings::IsClassPathAllowed(const FTopLevelAssetPath & InClassPath) const
```

AST · строки 225–235

```
227 Перебор — for (const TPair<FName, FOnIsClassPathAllowed>& DelegatePair : IsClassPathAllowedDelegates)
229   Если (!DelegatePair.Value.Execute(InClassPath))
231     Возвращает false
234 Возвращает true
```

<a id="sym-1009751"></a>

## UBlueprintEditorSettings::RegisterIsClassAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 237 · function

```
void UBlueprintEditorSettings::RegisterIsClassAllowedOnPinDelegate(const FName OwnerName,FOnIsClassAllowed Delegate)
```

Передаёт управление IsClassAllowedOnPinDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает IsClassAllowedOnPinDelegates.Add(OwnerName, Delegate)
```

<a id="sym-1009752"></a>

## UBlueprintEditorSettings::UnregisterIsClassAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 242 · function

```
void UBlueprintEditorSettings::UnregisterIsClassAllowedOnPinDelegate(const FName OwnerName)
```

Передаёт управление IsClassAllowedOnPinDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает IsClassAllowedOnPinDelegates.Remove(OwnerName)
```

<a id="sym-1009753"></a>

## UBlueprintEditorSettings::IsClassAllowedOnPin

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 247 · function

```
bool UBlueprintEditorSettings::IsClassAllowedOnPin(const UClass * InClass) const
```

AST · строки 247–257

```
249 Перебор — for (const TPair<FName, FOnIsClassAllowed>& DelegatePair : IsClassAllowedOnPinDelegates)
251   Если (!DelegatePair.Value.Execute(InClass))
253     Возвращает false
256 Возвращает true
```

<a id="sym-1009754"></a>

## UBlueprintEditorSettings::RegisterIsClassPathAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 259 · function

```
void UBlueprintEditorSettings::RegisterIsClassPathAllowedOnPinDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

Передаёт управление IsClassPathAllowedOnPinDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает IsClassPathAllowedOnPinDelegates.Add(OwnerName, Delegate)
```

<a id="sym-1009755"></a>

## UBlueprintEditorSettings::UnregisterIsClassPathAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 264 · function

```
void UBlueprintEditorSettings::UnregisterIsClassPathAllowedOnPinDelegate(const FName OwnerName)
```

Передаёт управление IsClassPathAllowedOnPinDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает IsClassPathAllowedOnPinDelegates.Remove(OwnerName)
```

<a id="sym-1009756"></a>

## UBlueprintEditorSettings::IsClassPathAllowedOnPin

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 269 · function

```
bool UBlueprintEditorSettings::IsClassPathAllowedOnPin(const FTopLevelAssetPath & InClassPath) const
```

AST · строки 269–279

```
271 Перебор — for (const TPair<FName, FOnIsClassPathAllowed>& DelegatePair : IsClassPathAllowedOnPinDelegates)
273   Если (!DelegatePair.Value.Execute(InClassPath))
275     Возвращает false
278 Возвращает true
```

<a id="sym-1009757"></a>

## UBlueprintEditorSettings::RegisterIsFunctionAllowedForAssetDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 281 · function

```
void UBlueprintEditorSettings::RegisterIsFunctionAllowedForAssetDelegate(const FName OwnerName,FOnIsFunctionAllowedForAsset Delegate)
```

AST · строки 281–284

```
283 Вызывает IsFunctionAllowedForAssetDelegates.Add(OwnerName, MoveTemp(Delegate))
```

<a id="sym-1009758"></a>

## UBlueprintEditorSettings::UnregisterIsFunctionAllowedForAssetDelegate

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 286 · function

```
void UBlueprintEditorSettings::UnregisterIsFunctionAllowedForAssetDelegate(const FName OwnerName)
```

Передаёт управление IsFunctionAllowedForAssetDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает IsFunctionAllowedForAssetDelegates.Remove(OwnerName)
```

<a id="sym-1009759"></a>

## UBlueprintEditorSettings::IsFunctionAllowed

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 291 · function

```
bool UBlueprintEditorSettings::IsFunctionAllowed(const UBlueprint * InBlueprint,const FName InFunctionName) const
```

Возвращает результат IsFunctionAllowedForPermissions с аргументами InBlueprint, InFunctionName, FunctionPermissions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает IsFunctionAllowedForPermissions(InBlueprint, InFunctionName, FunctionPermissions)
```

<a id="sym-1009760"></a>

## UBlueprintEditorSettings::IsFunctionAllowedForAsset

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 296 · function

```
bool UBlueprintEditorSettings::IsFunctionAllowedForAsset(const UBlueprint * InBlueprint,const FName InFunctionName) const
```

AST · строки 296–306

```
298 Перебор — for (const TPair<FName, FOnIsFunctionAllowedForAsset>& DelegatePair : IsFunctionAllowedForAssetDelegates)
300   Если (!DelegatePair.Value.Execute(InBlueprint, InFunctionName))
302     Возвращает false
305 Возвращает IsFunctionAllowed(InBlueprint, InFunctionName)
```

<a id="sym-1009761"></a>

## UBlueprintEditorSettings::IsFunctionAllowedForPermissions

Source/Editor/BlueprintGraph/Private/BlueprintEditorSettings.cpp, строка 308 · function

```
bool UBlueprintEditorSettings::IsFunctionAllowedForPermissions(const UBlueprint * InBlueprint,const FName InFunctionName,const FPathPermissionList & InFunctionPermissions)
```

AST · строки 308–335

```
310 Если (!InFunctionPermissions.HasFiltering())
312   Возвращает true
315 Если (InFunctionPermissions.PassesFilter(InFunctionName))
317   Возвращает true
320 Если (InBlueprint)
322   Если (const UClass* NativeParentClass = FBlueprintEditorUtils::FindFirstNativeClass(InBlueprint->ParentClass))
324     Если (const UFunction* NativeParentFunction = NativeParentClass->FindFunctionByName(InFunctionName))
326       Если (InFunctionPermissions.PassesFilter(NativeParentFunction->GetPathName()))
328         Возвращает true
334 Возвращает false
```

<a id="sym-1009762"></a>

## UBlueprintEventNodeSpawnerImpl::RemoveGhostNodes

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 47 · prototype

```
void UBlueprintEventNodeSpawnerImpl::RemoveGhostNodes(UEdGraphNode * InNode,UEdGraph * InParentGraph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009763)

Комментарий исходника

```
Helper function for removing a ghost node (and connected ghost nodes, e.g., an autogenerated super call)

@param InNode			The node to start with
@param InParentGraph		The graph to remove the nodes from
```

<a id="sym-1009763"></a>

## UBlueprintEventNodeSpawnerImpl::RemoveGhostNodes

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 51 · function

```
void UBlueprintEventNodeSpawnerImpl::RemoveGhostNodes(UEdGraphNode * InNode,UEdGraph * InParentGraph)
```

AST · строки 51–70

```
53 Если (InNode && InNode->IsAutomaticallyPlacedGhostNode())
56   Перебор — for (UEdGraphPin* Pin : InNode->Pins)
58     Объявляет — TArray<UEdGraphPin*> LinkedToCopy = Pin->LinkedTo;
59     Перебор — for (UEdGraphPin* OtherPin : LinkedToCopy)
62       Вызывает OtherPin->BreakLinkTo(Pin)
63       Вызывает RemoveGhostNodes(OtherPin->GetOwningNode(), InParentGraph)
67   Вызывает InNode->BreakAllNodeLinks()
68   Вызывает InParentGraph->RemoveNode(InNode)
```

<a id="sym-1009764"></a>

## UBlueprintEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 77 · function

```
UBlueprintEventNodeSpawner * UBlueprintEventNodeSpawner::Create(UFunction const * const EventFunc,UObject * Outer)
```

AST · строки 77–103

```
79 Вызывает check(EventFunc != nullptr)
81 Если (Outer == nullptr)
83   Записывает в Outer значение GetTransientPackage()
86 Объявляет — UBlueprintEventNodeSpawner* NodeSpawner = NewObject<UBlueprintEventNodeSpawner>(Outer);
87 Записывает в NodeSpawner->EventFunc значение EventFunc
88 Записывает в NodeSpawner->NodeClass значение UK2Node_Event::StaticClass()
90 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
91 Объявляет — FText const FuncName = UEdGraphSchema_K2::GetFriendlySignatureName(EventFunc);
92 Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("EventWithSignatureName", "Event {0}"), FuncName)
93 Записывает в MenuSignature.Category значение UK2Node_CallFunction::GetDefaultCategoryForFunction(EventFunc, LOCTEXT("AddEventCategory", "Add Event"))
95 Записывает в MenuSignature.Keywords значение UK2Node_CallFunction::GetKeywordsForFunction(EventFunc)
96 Если (MenuSignature.Keywords.IsEmpty())
98   Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
100 Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
102 Возвращает NodeSpawner
```

<a id="sym-1009765"></a>

## UBlueprintEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 106 · function

```
UBlueprintEventNodeSpawner * UBlueprintEventNodeSpawner::Create(TSubclassOf<UK2Node_Event> NodeClass,FName CustomEventName,UObject * Outer)
```

AST · строки 106–134

```
108 Если (Outer == nullptr)
110   Записывает в Outer значение GetTransientPackage()
113 Объявляет — UBlueprintEventNodeSpawner* NodeSpawner = NewObject<UBlueprintEventNodeSpawner>(Outer);
114 Записывает в NodeSpawner->NodeClass значение NodeClass
115 Записывает в NodeSpawner->CustomEventName значение CustomEventName
117 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
118 Если (CustomEventName.IsNone())
120   Записывает в MenuSignature.MenuName значение LOCTEXT("AddCustomEvent", "Add Custom Event...")
121   Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.CustomEvent_16x")
123 Иначе
125   Объявляет — FText const EventName = FText::FromName(CustomEventName);
126   Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("EventWithSignatureName", "Event {0}"), EventName)
127   Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
133 Возвращает NodeSpawner
```

<a id="sym-1009766"></a>

## UBlueprintEventNodeSpawner::UBlueprintEventNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 137 · function

```
UBlueprintEventNodeSpawner::UBlueprintEventNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 137–141

```
138 Инициализирует — : Super(ObjectInitializer) , EventFunc(nullptr)
140 Пустое тело функции.
```

<a id="sym-1009767"></a>

## UBlueprintEventNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 144 · function

```
FBlueprintNodeSignature UBlueprintEventNodeSpawner::GetSpawnerSignature() const
```

AST · строки 144–157

```
146 Объявляет — FBlueprintNodeSignature SpawnerSignature(NodeClass);
147 Если (IsForCustomEvent() && !CustomEventName.IsNone())
149   Объявляет — static const FName CustomSignatureKey(TEXT("CustomEvent"));
150   Вызывает SpawnerSignature.AddNamedValue(CustomSignatureKey, CustomEventName.ToString())
152 Иначе
154   Вызывает SpawnerSignature.AddSubObject(const_cast<UFunction*>(ToRawPtr(EventFunc)))
156 Возвращает SpawnerSignature
```

<a id="sym-1009768"></a>

## UBlueprintEventNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 160 · function

```
UEdGraphNode * UBlueprintEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 160–236

```
162 Вызывает check(ParentGraph != nullptr)
163 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
165 Объявляет — UK2Node_Event* EventNode = nullptr;
166 Если (!FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph))
170   Объявляет — UK2Node_Event const* PreExistingNode = FindPreExistingEvent(Blueprint, Bindings);
172   Записывает в EventNode значение const_cast<UK2Node_Event*>(PreExistingNode)
175 Объявляет — bool const bIsCustomEvent = IsForCustomEvent();
176 Вызывает check(bIsCustomEvent || (EventFunc != nullptr))
178 Объявляет — FName EventName = CustomEventName;
179 Если (!bIsCustomEvent)
181   Записывает в EventName значение EventFunc->GetFName()
185 Перебор — for (UEdGraph* FuncGraph : Blueprint->FunctionGraphs)
187   Если (FuncGraph && FuncGraph->GetFName() == EventName)
189     Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntry;
190     Вызывает FuncGraph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntry)
191     Если (FunctionEntry.Num())
193       Возвращает FunctionEntry[0]
195     Иначе
197       Возвращает nullptr
204 Если (EventNode && EventNode->IsAutomaticallyPlacedGhostNode())
206   Вызывает UBlueprintEventNodeSpawnerImpl::RemoveGhostNodes(EventNode, ParentGraph)
207   Записывает в EventNode значение nullptr
211 Если (EventNode == nullptr)
213   Объявляет — auto PostSpawnLambda = [](UEdGraphNode* NewNode, bool bInIsTemplateNode, UFunction const* InEventFunc, FName InEventName, FCustomizeNodeDelegate UserDelegate) { UK2Node_Event* K2EventNode = CastChecked<UK2Node_Event>(NewNode); if (InEventFunc != nullptr) { K2EventNode->EventReference.SetFromField<UFunction>(InEventFunc, false); K2EventNode->bOverrideFunction = true; } else if (!bInIsTemplateNode) { K2EventNode->CustomFunctionName = InEventName; } UserDelegate.ExecuteIfBound(NewNode, bInIsTemplateNode); };
229   Объявляет — FCustomizeNodeDelegate PostSpawnDelegate = FCustomizeNodeDelegate::CreateStatic(PostSpawnLambda, ToRawPtr(EventFunc), EventName, CustomizeNodeDelegate);
230   Записывает в EventNode значение Super::SpawnNode<UK2Node_Event>(NodeClass, ParentGraph, Bindings, Location, PostSpawnDelegate)
235 Возвращает EventNode
```

<a id="sym-1009769"></a>

## UBlueprintEventNodeSpawner::Invoke::__anondf9765890102

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 214 · function

```
UBlueprintEventNodeSpawner::Invoke::__anondf9765890102(UEdGraphNode* NewNode, bool bInIsTemplateNode, UFunction const* InEventFunc, FName InEventName, FCustomizeNodeDelegate UserDelegate)
```

Лямбда AST · строки 214–227

```
213 Захват лямбды — []
215 Объявляет — UK2Node_Event* K2EventNode = CastChecked<UK2Node_Event>(NewNode);
216 Если (InEventFunc != nullptr)
218   Вызывает K2EventNode->EventReference.SetFromField<UFunction>(InEventFunc, false)
219   Записывает в K2EventNode->bOverrideFunction значение true
221 Иначе
221   Если (!bInIsTemplateNode)
223     Записывает в K2EventNode->CustomFunctionName значение InEventName
226 Вызывает UserDelegate.ExecuteIfBound(NewNode, bInIsTemplateNode)
```

<a id="sym-1009770"></a>

## UBlueprintEventNodeSpawner::GetEventFunction

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 239 · function

```
UFunction const * UBlueprintEventNodeSpawner::GetEventFunction() const
```

AST · строки 239–242

```
241 Возвращает EventFunc
```

<a id="sym-1009771"></a>

## UBlueprintEventNodeSpawner::FindPreExistingEvent

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 245 · function

```
UK2Node_Event const * UBlueprintEventNodeSpawner::FindPreExistingEvent(UBlueprint * Blueprint,FBindingSet const &) const
```

AST · строки 245–263

```
247 Объявляет — UK2Node_Event* PreExistingNode = nullptr;
249 Вызывает check(Blueprint != nullptr)
250 Если (IsForCustomEvent())
252   Записывает в PreExistingNode значение FBlueprintEditorUtils::FindCustomEventNode(Blueprint, CustomEventName)
254 Иначе
256   Вызывает check(EventFunc != nullptr)
257   Объявляет — UClass* ClassOwner = EventFunc->GetOwnerClass()->GetAuthoritativeClass();
259   Записывает в PreExistingNode значение FBlueprintEditorUtils::FindOverrideForFunction(Blueprint, ClassOwner, EventFunc->GetFName())
262 Возвращает PreExistingNode
```

<a id="sym-1009772"></a>

## UBlueprintEventNodeSpawner::IsForCustomEvent

Source/Editor/BlueprintGraph/Private/BlueprintEventNodeSpawner.cpp, строка 266 · function

```
bool UBlueprintEventNodeSpawner::IsForCustomEvent() const
```

AST · строки 266–269

```
268 Возвращает (EventFunc == nullptr)
```

<a id="sym-1009773"></a>

## UBlueprintFieldNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 19 · function

```
UBlueprintFieldNodeSpawner * UBlueprintFieldNodeSpawner::Create(TSubclassOf<UK2Node> NodeClass,FFieldVariant Field,UObject * Outer,UClass const * OwnerClass)
```

AST · строки 19–31

```
21 Если (Outer == nullptr)
23   Записывает в Outer значение GetTransientPackage()
25 Объявляет — UBlueprintFieldNodeSpawner* NodeSpawner = NewObject<UBlueprintFieldNodeSpawner>(Outer);
26 Вызывает NodeSpawner->SetField(Field)
27 Записывает в NodeSpawner->NodeClass значение NodeClass
28 Записывает в NodeSpawner->OwnerClass значение OwnerClass
30 Возвращает NodeSpawner
```

<a id="sym-1009774"></a>

## UBlueprintFieldNodeSpawner::UBlueprintFieldNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 34 · function

```
UBlueprintFieldNodeSpawner::UBlueprintFieldNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 34–39

```
35 Инициализирует — : Super(ObjectInitializer) , OwnerClass(nullptr) , Field(nullptr)
38 Пустое тело функции.
```

<a id="sym-1009775"></a>

## UBlueprintFieldNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 42 · function

```
FBlueprintNodeSignature UBlueprintFieldNodeSpawner::GetSpawnerSignature() const
```

AST · строки 42–56

```
44 Объявляет — FBlueprintNodeSignature SpawnerSignature(NodeClass);
45 Если (Field)
47   Вызывает SpawnerSignature.AddSubObject(Field)
49 Иначе
51   Вызывает check(Property.Get())
52   Вызывает SpawnerSignature.AddKeyValue(Property->GetPathName())
55 Возвращает SpawnerSignature
```

<a id="sym-1009776"></a>

## UBlueprintFieldNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 59 · function

```
UEdGraphNode * UBlueprintFieldNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 59–69

```
61 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FFieldVariant InField, FSetNodeFieldDelegate SetFieldDelegate, FCustomizeNodeDelegate UserDelegate) { SetFieldDelegate.ExecuteIfBound(NewNode, InField); UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode); };
67 Объявляет — FCustomizeNodeDelegate PostSpawnSetupDelegate = FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, GetField(), SetNodeFieldDelegate, CustomizeNodeDelegate);
68 Возвращает Super::SpawnNode<UEdGraphNode>(NodeClass, ParentGraph, Bindings, Location, PostSpawnSetupDelegate)
```

<a id="sym-1009777"></a>

## UBlueprintFieldNodeSpawner::Invoke::__anonc7a1408b0102

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 62 · function

```
UBlueprintFieldNodeSpawner::Invoke::__anonc7a1408b0102(UEdGraphNode* NewNode, bool bIsTemplateNode, FFieldVariant InField, FSetNodeFieldDelegate SetFieldDelegate, FCustomizeNodeDelegate UserDelegate)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — []
63 Вызывает SetFieldDelegate.ExecuteIfBound(NewNode, InField)
64 Вызывает UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode)
```

<a id="sym-1009778"></a>

## UBlueprintFieldNodeSpawner::GetField

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 72 · function

```
FFieldVariant UBlueprintFieldNodeSpawner::GetField() const
```

AST · строки 72–75

```
74 Возвращает Field ? FFieldVariant(Field) : FFieldVariant(Property.Get())
```

<a id="sym-1009779"></a>

## UBlueprintFieldNodeSpawner::SetField

Source/Editor/BlueprintGraph/Private/BlueprintFieldNodeSpawner.cpp, строка 77 · function

```
void UBlueprintFieldNodeSpawner::SetField(FFieldVariant InField)
```

AST · строки 77–87

```
79 Если (InField.IsUObject())
81   Записывает в Field значение InField.Get<UField>()
83 Иначе
85   Записывает в Property значение InField.Get<FProperty>()
```

<a id="sym-1009780"></a>

## BlueprintFunctionNodeSpawnerImpl::BindFunctionNode

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 71 · prototype

```
bool BlueprintFunctionNodeSpawnerImpl::BindFunctionNode(UK2Node_CallFunction * NewNode,FBindingObject BoundObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009784)

Комментарий исходника

```
@param  NewNode	
@param  BoundObject	
@return
```

<a id="sym-1009781"></a>

## BlueprintFunctionNodeSpawnerImpl::BindFunctionNode

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 81 · prototype

```
bool BlueprintFunctionNodeSpawnerImpl::BindFunctionNode(UK2Node_CallFunction * NewNode,UBlueprintNodeSpawner * BindingSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009786)

Комментарий исходника

```
@param  NewNode	
@param  BindingSpawner	
@return
```

<a id="sym-1009782"></a>

## BlueprintFunctionNodeSpawnerImpl::CalculateBindingPosition

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 89 · prototype

```
FVector2D BlueprintFunctionNodeSpawnerImpl::CalculateBindingPosition(UEdGraphNode * const InputNode)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009787)

Комментарий исходника

```
@param  InputNode
@return
```

<a id="sym-1009783"></a>

## BlueprintFunctionNodeSpawnerImpl::IsStructOperatorFunc

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 99 · prototype

```
bool BlueprintFunctionNodeSpawnerImpl::IsStructOperatorFunc(const UScriptStruct * Struct,const UFunction * Function,FName const OperatorMetaTag)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009788)

Комментарий исходника

```
@param  Struct	
@param  Function	
@param  OperatorMetaTag	
@return
```

<a id="sym-1009784"></a>

## BlueprintFunctionNodeSpawnerImpl::BindFunctionNode

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 103 · function

```
bool BlueprintFunctionNodeSpawnerImpl::BindFunctionNode(UK2Node_CallFunction * NewNode,FBindingObject BoundObject)
```

AST · строки 103–141

```
105 Объявляет — bool bSuccessfulBinding = false;
107 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(NewNode->GetGraph());
108 Если (!bIsTemplateNode)
110   Если (FProperty const* BoundProperty = BoundObject.Get<FProperty>())
112     Если (UK2Node_CallFunctionOnMember* CallOnMemberNode = Cast<UK2Node_CallFunctionOnMember>(NewNode))
117       Вызывает CallOnMemberNode->MemberVariableToCallOn.SetFromField<FProperty>(BoundProperty, /*bIsConsideredSelfContext =*/false)
118       Записывает в bSuccessfulBinding значение true
119       Вызывает CallOnMemberNode->ReconstructNode()
121     Иначе
123       Объявляет — UBlueprintNodeSpawner* TempNodeSpawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), BoundProperty);
124       Записывает в bSuccessfulBinding значение BindFunctionNode<UK2Node_VariableGet>(NewNode, TempNodeSpawner)
127   Иначе
127     Если (AActor* BoundActor = BoundObject.Get<AActor>())
129       Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* InNewNode, bool /*bIsTemplateNode*/, AActor* ActorInst) { UK2Node_Literal* ActorRefNode = CastChecked<UK2Node_Literal>(InNewNode); ActorRefNode->SetObjectRef(ActorInst); };
134       Объявляет — UBlueprintNodeSpawner::FCustomizeNodeDelegate PostSpawnDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, BoundActor);
136       Объявляет — UBlueprintNodeSpawner* TempNodeSpawner = UBlueprintNodeSpawner::Create<UK2Node_Literal>(/*Outer =*/GetTransientPackage(), PostSpawnDelegate);
137       Записывает в bSuccessfulBinding значение BindFunctionNode<UK2Node_Literal>(NewNode, TempNodeSpawner)
140 Возвращает bSuccessfulBinding
```

<a id="sym-1009785"></a>

## BlueprintFunctionNodeSpawnerImpl::BindFunctionNode::__anonb42f516d0102

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 130 · function

```
BlueprintFunctionNodeSpawnerImpl::BindFunctionNode::__anonb42f516d0102(UEdGraphNode* InNewNode, bool , AActor* ActorInst)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — []
131 Объявляет — UK2Node_Literal* ActorRefNode = CastChecked<UK2Node_Literal>(InNewNode);
132 Вызывает ActorRefNode->SetObjectRef(ActorInst)
```

<a id="sym-1009786"></a>

## BlueprintFunctionNodeSpawnerImpl::BindFunctionNode

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 145 · function

```
bool BlueprintFunctionNodeSpawnerImpl::BindFunctionNode(UK2Node_CallFunction * NewNode,UBlueprintNodeSpawner * BindingSpawner)
```

AST · строки 145–165

```
147 Объявляет — bool bSuccessfulBinding = false;
149 Объявляет — FVector2D BindingPos = CalculateBindingPosition(NewNode);
150 Объявляет — UEdGraph* ParentGraph = NewNode->GetGraph();
151 Объявляет — NodeType* BindingNode = CastChecked<NodeType>(BindingSpawner->Invoke(ParentGraph, IBlueprintNodeBinder::FBindingSet(), BindingPos));
153 Обновляет BindingOffset.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight(BindingNode)
155 Объявляет — UEdGraphPin* LiteralOutput = BindingNode->GetValuePin();
156 Объявляет — UEdGraphPin* CallSelfInput = NewNode->FindPin(UEdGraphSchema_K2::PN_Self);
158 Если ((LiteralOutput != nullptr) && (CallSelfInput != nullptr))
160   Вызывает LiteralOutput->MakeLinkTo(CallSelfInput)
161   Записывает в bSuccessfulBinding значение true
164 Возвращает bSuccessfulBinding
```

<a id="sym-1009787"></a>

## BlueprintFunctionNodeSpawnerImpl::CalculateBindingPosition

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 168 · function

```
FVector2D BlueprintFunctionNodeSpawnerImpl::CalculateBindingPosition(UEdGraphNode * const InputNode)
```

AST · строки 168–181

```
170 Объявляет — float const EstimatedVarNodeWidth = 224.0f;
171 Объявляет — FVector2D AttachingNodePos;
172 Записывает в AttachingNodePos.X значение InputNode->NodePosX - EstimatedVarNodeWidth
174 Объявляет — float const EstimatedVarNodeHeight = 48.0f;
175 Объявляет — float const EstimatedFuncNodeHeight = UEdGraphSchema_K2::EstimateNodeHeight(InputNode);
176 Объявляет — float const FuncNodeMidYCoordinate = InputNode->NodePosY + (EstimatedFuncNodeHeight / 2.0f);
177 Записывает в AttachingNodePos.Y значение FuncNodeMidYCoordinate - (EstimatedVarNodeWidth / 2.0f)
179 Обновляет AttachingNodePos операцией += с BindingOffset
180 Возвращает AttachingNodePos
```

<a id="sym-1009788"></a>

## BlueprintFunctionNodeSpawnerImpl::IsStructOperatorFunc

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 184 · function

```
bool BlueprintFunctionNodeSpawnerImpl::IsStructOperatorFunc(const UScriptStruct * Struct,const UFunction * Function,FName const OperatorMetaTag)
```

AST · строки 184–202

```
186 Объявляет — bool bIsOperatorFunc = false;
188 Объявляет — FString NamedOperatorFunction = Struct->GetMetaData(OperatorMetaTag);
189 Если (!NamedOperatorFunction.IsEmpty())
191   Объявляет — UObject* OperatorOuter = nullptr;
192   Если (ResolveName(OperatorOuter, NamedOperatorFunction, /*Create =*/false, /*Throw =*/false))
194     Если ((Function->GetOuter() == OperatorOuter) && (Function->GetName() == NamedOperatorFunction))
197       Записывает в bIsOperatorFunc значение true
201 Возвращает bIsOperatorFunc
```

<a id="sym-1009789"></a>

## UBlueprintFunctionNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 210 · function

```
UBlueprintFunctionNodeSpawner * UBlueprintFunctionNodeSpawner::Create(UFunction const * const Function,UObject * Outer)
```

AST · строки 210–250

```
212 Вызывает check(Function != nullptr)
214 Объявляет — bool const bIsPure = Function->HasAllFunctionFlags(FUNC_BlueprintPure);
215 Объявляет — bool const bHasArrayPointerParms = Function->HasMetaData(FBlueprintMetadata::MD_ArrayParam);
216 Объявляет — bool const bIsCommutativeAssociativeBinaryOp = Function->HasMetaData(FBlueprintMetadata::MD_CommutativeAssociativeBinaryOperator);
217 Объявляет — bool const bIsMaterialParamCollectionFunc = Function->HasMetaData(FBlueprintMetadata::MD_MaterialParameterCollectionFunction);
218 Объявляет — bool const bIsDataTableFunc = Function->HasMetaData(FBlueprintMetadata::MD_DataTablePin);
220 Объявляет — bool const bIsPromotableFunction = TypePromoDebug::IsTypePromoEnabled() && FTypePromotion::IsFunctionPromotionReady(Function);
222 Объявляет — TSubclassOf<UK2Node_CallFunction> NodeClass;
223 Если (bIsPromotableFunction)
225   Записывает в NodeClass значение UK2Node_PromotableOperator::StaticClass()
227 Иначе
227   Если (bIsCommutativeAssociativeBinaryOp && bIsPure)
229     Записывает в NodeClass значение UK2Node_CommutativeAssociativeBinaryOperator::StaticClass()
231   Иначе
231     Если (bIsMaterialParamCollectionFunc)
233       Записывает в NodeClass значение UK2Node_CallMaterialParameterCollectionFunction::StaticClass()
235     Иначе
235       Если (bIsDataTableFunc)
237         Записывает в NodeClass значение UK2Node_CallDataTableFunction::StaticClass()
240       Иначе
240         Если (bHasArrayPointerParms)
242           Записывает в NodeClass значение UK2Node_CallArrayFunction::StaticClass()
244         Иначе
246           Записывает в NodeClass значение UK2Node_CallFunction::StaticClass()
249 Возвращает Create(NodeClass, Function, Outer)
```

<a id="sym-1009790"></a>

## UBlueprintFunctionNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 253 · function

```
UBlueprintFunctionNodeSpawner * UBlueprintFunctionNodeSpawner::Create(TSubclassOf<UK2Node_CallFunction> NodeClass,UFunction const * const Function,UObject * Outer)
```

AST · строки 253–356

```
255 Если (Outer == nullptr)
257   Записывает в Outer значение GetTransientPackage()
264 Объявляет — bool const bIsPromotableFunction = TypePromoDebug::IsTypePromoEnabled() && FTypePromotion::IsFunctionPromotionReady(Function);
268 Объявляет — FName OpName = FTypePromotion::GetOpNameFromFunction(Function);
271 Если (bIsPromotableFunction && FTypePromotion::IsOperatorSpawnerRegistered(Function))
273   Если (UBlueprintFunctionNodeSpawner* OpSpawner = FTypePromotion::GetOperatorSpawner(OpName))
275     Возвращает OpSpawner
279 Объявляет — UBlueprintFunctionNodeSpawner* NodeSpawner = NewObject<UBlueprintFunctionNodeSpawner>(Outer);
280 Вызывает NodeSpawner->SetField(const_cast<UFunction*>(Function))
282 Если (NodeClass == nullptr)
284   Записывает в NodeSpawner->NodeClass значение UK2Node_CallFunction::StaticClass()
286 Иначе
288   Записывает в NodeSpawner->NodeClass значение NodeClass
295 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
297 Если (bIsPromotableFunction)
299   Записывает в MenuSignature.MenuName значение FTypePromotion::GetUserFacingOperatorName(OpName)
300   Записывает в MenuSignature.Category значение LOCTEXT("UtilityOperatorCategory", "Utilities|Operators")
302   Записывает в MenuSignature.Tooltip значение FTypePromotion::GetUserFacingOperatorName(OpName)
303   Записывает в MenuSignature.Keywords значение FTypePromotion::GetKeywordsForOperator(OpName)
304   Вызывает FTypePromotion::RegisterOperatorSpawner(OpName, NodeSpawner)
306 Иначе
308   Объявляет — constexpr bool bAllowFriendlyNames = true;
309   Записывает в MenuSignature.MenuName значение ObjectTools::GetUserFacingFunctionName(Function, bAllowFriendlyNames)
310   Записывает в MenuSignature.Category значение UK2Node_CallFunction::GetDefaultCategoryForFunction(Function, FText::GetEmpty())
311   Записывает в MenuSignature.Tooltip значение FText::FromString(ObjectTools::GetDefaultTooltipForFunction(Function))
313   Записывает в MenuSignature.Keywords значение UK2Node_CallFunction::GetKeywordsForFunction(Function)
317 Если (MenuSignature.Keywords.IsEmpty())
319   Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
322 Записывает в MenuSignature.Icon значение UK2Node_CallFunction::GetPaletteIconForFunction(Function, MenuSignature.IconTint)
324 Если (MenuSignature.Category.IsEmpty())
326   Записывает в MenuSignature.Category значение BlueprintFunctionNodeSpawnerImpl::FallbackCategory
329 Если (MenuSignature.Tooltip.IsEmpty() && !bIsPromotableFunction)
331   Записывает в MenuSignature.Tooltip значение MenuSignature.MenuName
334 Если (Function->HasMetaData(FBlueprintMetadata::MD_DeprecatedFunction))
336   Записывает в MenuSignature.MenuName значение FBlueprintEditorUtils::GetDeprecatedMemberMenuItemName(MenuSignature.MenuName)
343 Объявляет — auto SetNodeFunctionLambda = [](UEdGraphNode* NewNode, FFieldVariant InField) { // user could have changed the node class (to something like // UK2Node_BaseAsyncTask, which also wraps a function) if (UK2Node_CallFunction* FuncNode = Cast<UK2Node_CallFunction>(NewNode)) { FuncNode->SetFromFunction(Cast<UFunction>(InField.ToUObject())); } };
352 Записывает в NodeSpawner->SetNodeFieldDelegate значение FSetNodeFieldDelegate::CreateStatic(SetNodeFunctionLambda)
355 Возвращает NodeSpawner
```

<a id="sym-1009791"></a>

## UBlueprintFunctionNodeSpawner::Create::__anonb42f516d0202

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 344 · function

```
UBlueprintFunctionNodeSpawner::Create::__anonb42f516d0202(UEdGraphNode* NewNode, FFieldVariant InField)
```

Лямбда AST · строки 344–351

```
343 Захват лямбды — []
347 Если (UK2Node_CallFunction* FuncNode = Cast<UK2Node_CallFunction>(NewNode))
349   Вызывает FuncNode->SetFromFunction(Cast<UFunction>(InField.ToUObject()))
```

<a id="sym-1009792"></a>

## UBlueprintFunctionNodeSpawner::UBlueprintFunctionNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 359 · function

```
UBlueprintFunctionNodeSpawner::UBlueprintFunctionNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 359–362

```
360 Инициализирует — : Super(ObjectInitializer)
361 Пустое тело функции.
```

<a id="sym-1009793"></a>

## UBlueprintFunctionNodeSpawner::Prime

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 365 · function

```
void UBlueprintFunctionNodeSpawner::Prime()
```

AST · строки 365–369

```
366 Пустое тело функции.
```

<a id="sym-1009794"></a>

## UBlueprintFunctionNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 372 · function

```
FBlueprintActionUiSpec UBlueprintFunctionNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

AST · строки 372–459

```
375 Объявляет — using namespace BlueprintFunctionNodeSpawnerImpl;
377 Объявляет — UEdGraph* TargetGraph = (Context.Graphs.Num() > 0) ? Context.Graphs[0] : nullptr;
378 Объявляет — FBlueprintActionUiSpec MenuSignature = PrimeDefaultUiSpec(TargetGraph);
384 Объявляет — FString const CategoryString = MenuSignature.Category.ToString();
386 Объявляет — bool const bIsUncategorized = (CategoryString == FallbackCategory.ToString());
387 Если (bIsUncategorized)
389   Вызывает checkSlow(Context.Blueprints.Num() > 0)
390   Объявляет — UBlueprint* TargetBlueprint = Context.Blueprints[0];
393   Объявляет — UClass const* TargetClass = (TargetBlueprint->GeneratedClass != nullptr) ? TargetBlueprint->GeneratedClass : TargetBlueprint->ParentClass;
394   Перебор — for (UEdGraphPin* Pin : Context.Pins)
396     Если ((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) && Pin->PinType.PinSubCategoryObject.IsValid())
399       Записывает в TargetClass значение CastChecked<UClass>(Pin->PinType.PinSubCategoryObject.Get())
403   Объявляет — UFunction const* WrappedFunction = GetFunction();
404   Вызывает checkSlow(WrappedFunction != nullptr)
405   Объявляет — UClass* FunctionClass = WrappedFunction->GetOwnerClass()->GetAuthoritativeClass();
407   Если (!TargetClass || !TargetClass->IsChildOf(FunctionClass))
410     Если (Bindings.Num() == 0)
412       Записывает в MenuSignature.Category значение FEditorCategoryUtils::BuildCategoryString( FCommonEditorCategory::Class, FText::FromString(FunctionClass->GetDisplayNameText().ToString()) )
415     Иначе
417       Записывает в MenuSignature.Category значение FText::FromString(FunctionClass->GetDisplayNameText().ToString())
425 Перебор — for (UEdGraphPin* Pin : Context.Pins)
427   Объявляет — const UScriptStruct* PinStruct = Cast<const UScriptStruct>(Pin->PinType.PinSubCategoryObject.Get());
428   Если (PinStruct != nullptr)
430     Объявляет — UFunction const* WrappedFunction = GetFunction();
431     Вызывает checkSlow(WrappedFunction != nullptr)
433     Объявляет — bool const bIsStructOperator = IsStructOperatorFunc(PinStruct, WrappedFunction, FBlueprintMetadata::MD_NativeBreakFunction) || IsStructOperatorFunc(PinStruct, WrappedFunction, FBlueprintMetadata::MD_NativeMakeFunction);
436     Если (bIsStructOperator)
438       Записывает в MenuSignature.Category значение LOCTEXT("EmptyFunctionCategory", "|")
439       Выходит из ближайшего цикла или switch — break;
447 Если (Bindings.Num() == 1)
449   Объявляет — FObjectProperty const* ObjectProperty = Bindings.CreateConstIterator()->Get<FObjectProperty>();
450   Если (ObjectProperty != nullptr)
452     Объявляет — FString BoundFunctionName = FString::Printf(TEXT("%s (%s)"), *MenuSignature.MenuName.ToString(), *ObjectProperty->GetName());
454     Записывает в MenuSignature.MenuName значение FText::FromString(BoundFunctionName)
457 Вызывает DynamicUiSignatureGetter.ExecuteIfBound(Context, Bindings, &MenuSignature)
458 Возвращает MenuSignature
```

<a id="sym-1009795"></a>

## UBlueprintFunctionNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 462 · function

```
UEdGraphNode * UBlueprintFunctionNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 462–489

```
464 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, UFunction const* Function, FSetNodeFieldDelegate SetFieldDelegate, FCustomizeNodeDelegate UserDelegate) { SetFieldDelegate.ExecuteIfBound(NewNode, const_cast<UFunction*>(Function)); UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode); };
469 Объявляет — FCustomizeNodeDelegate PostSpawnSetupDelegate = FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, GetFunction(), SetNodeFieldDelegate, CustomizeNodeDelegate);
471 Объявляет — UClass* SpawnClass = NodeClass;
473 Объявляет — const UBlueprintEditorSettings* BPSettings = GetDefault<UBlueprintEditorSettings>();
474 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
476 Объявляет — bool const bSpawnCallOnMember = (Bindings.Num() == 1) && Bindings.CreateConstIterator()->Get<FObjectProperty>();
477 Если (bSpawnCallOnMember && (bIsTemplateNode || BPSettings->bCompactCallOnMemberNodes))
479   Записывает в SpawnClass значение UK2Node_CallFunctionOnMember::StaticClass()
484 Записывает в BlueprintFunctionNodeSpawnerImpl::BindingOffset значение FVector2D::ZeroVector
486 Объявляет — UEdGraphNode* SpawnedNode = Super::SpawnNode<UEdGraphNode>(SpawnClass, ParentGraph, Bindings, Location, PostSpawnSetupDelegate);
487 Вызывает SpawnedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
488 Возвращает SpawnedNode
```

<a id="sym-1009796"></a>

## UBlueprintFunctionNodeSpawner::Invoke::__anonb42f516d0302

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 465 · function

```
UBlueprintFunctionNodeSpawner::Invoke::__anonb42f516d0302(UEdGraphNode* NewNode, bool bIsTemplateNode, UFunction const* Function, FSetNodeFieldDelegate SetFieldDelegate, FCustomizeNodeDelegate UserDelegate)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — []
466 Вызывает SetFieldDelegate.ExecuteIfBound(NewNode, const_cast<UFunction*>(Function))
467 Вызывает UserDelegate.ExecuteIfBound(NewNode, bIsTemplateNode)
```

<a id="sym-1009797"></a>

## UBlueprintFunctionNodeSpawner::CanBindMultipleObjects

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 492 · function

```
bool UBlueprintFunctionNodeSpawner::CanBindMultipleObjects() const
```

AST · строки 492–497

```
494 Объявляет — UFunction const* Function = GetFunction();
495 Вызывает check(Function != nullptr)
496 Возвращает UK2Node_CallFunction::CanFunctionSupportMultipleTargets(Function)
```

<a id="sym-1009798"></a>

## UBlueprintFunctionNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 500 · function

```
bool UBlueprintFunctionNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

AST · строки 500–522

```
502 Объявляет — UFunction const* Function = GetFunction();
503 Вызывает checkSlow(Function != nullptr)
505 Если ( !ensureMsgf(!FBlueprintNodeSpawnerUtils::IsStaleFieldAction(this), TEXT("Invalid BlueprintFunctionNodeSpawner (for %s). Was the action database properly updated when this class was compiled?"), *Function->GetOwnerClass()->GetName()) )
509   Возвращает false
512 Объявляет — bool const bNodeTypeMatches = (NodeClass == UK2Node_CallFunction::StaticClass());
513 Объявляет — bool bClassOwnerMatches = false;
515 Объявляет — UClass* BindingClass = FBlueprintNodeSpawnerUtils::GetBindingClass(BindingCandidate)->GetAuthoritativeClass();
516 Если (UClass const* FuncOwner = Function->GetOwnerClass()->GetAuthoritativeClass())
518   Записывает в bClassOwnerMatches значение BindingClass && BindingClass->IsChildOf(FuncOwner)
521 Возвращает bNodeTypeMatches && bClassOwnerMatches && !FObjectEditorUtils::IsFunctionHiddenFromClass(Function, BindingClass)
```

<a id="sym-1009799"></a>

## UBlueprintFunctionNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 525 · function

```
bool UBlueprintFunctionNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

AST · строки 525–528

```
527 Возвращает BlueprintFunctionNodeSpawnerImpl::BindFunctionNode(CastChecked<UK2Node_CallFunction>(Node), Binding)
```

<a id="sym-1009800"></a>

## UBlueprintFunctionNodeSpawner::GetFunction

Source/Editor/BlueprintGraph/Private/BlueprintFunctionNodeSpawner.cpp, строка 531 · function

```
UFunction const * UBlueprintFunctionNodeSpawner::GetFunction() const
```

AST · строки 531–534

```
533 Возвращает Cast<UFunction>(GetField().ToUObject())
```

<a id="sym-1009801"></a>

## IMPLEMENT_MODULE

Source/Editor/BlueprintGraph/Private/BlueprintGraphModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FBlueprintGraphModule,BlueprintGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1009802"></a>

## FBlueprintGraphModule::ShutdownModule

Source/Editor/BlueprintGraph/Private/BlueprintGraphModule.cpp, строка 12 · function

```
void FBlueprintGraphModule::ShutdownModule()
```

AST · строки 12–17

```
14 Вызывает UEdGraphSchema_K2::Shutdown()
15 Вызывает FTypePromotion::Shutdown()
16 Вызывает AssetBlueprintGraphActions.Reset()
```

<a id="sym-1009803"></a>

## FBlueprintGraphModule::RegisterGraphAction

Source/Editor/BlueprintGraph/Private/BlueprintGraphModule.cpp, строка 19 · function

```
void FBlueprintGraphModule::RegisterGraphAction(const UClass * AssetType,TUniquePtr<FAssetBlueprintGraphActions> Action)
```

AST · строки 19–23

```
21 Вызывает ensure(!AssetBlueprintGraphActions.Contains(AssetType))
22 Вызывает AssetBlueprintGraphActions.Add(AssetType, MoveTemp(Action))
```

<a id="sym-1009804"></a>

## FBlueprintGraphModule::UnregisterGraphAction

Source/Editor/BlueprintGraph/Private/BlueprintGraphModule.cpp, строка 25 · function

```
void FBlueprintGraphModule::UnregisterGraphAction(const UClass * AssetType)
```

Передаёт управление AssetBlueprintGraphActions.Remove с аргументами AssetType. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает AssetBlueprintGraphActions.Remove(AssetType)
```

<a id="sym-1009805"></a>

## FBlueprintGraphModule::GetAssetBlueprintGraphActions

Source/Editor/BlueprintGraph/Private/BlueprintGraphModule.cpp, строка 30 · function

```
const FAssetBlueprintGraphActions * FBlueprintGraphModule::GetAssetBlueprintGraphActions(const UClass * AssetType) const
```

AST · строки 30–37

```
32 Если (const TUniquePtr<FAssetBlueprintGraphActions>* Actions = AssetBlueprintGraphActions.Find(AssetType))
34   Возвращает Actions->Get()
36 Возвращает nullptr
```

<a id="sym-1009806"></a>

## FBlueprintGraphPanelPinFactory::CreatePin

Source/Editor/BlueprintGraph/Private/BlueprintGraphPanelPinFactory.cpp, строка 26 · function

```
TSharedPtr<class SGraphPin> FBlueprintGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 26–82

```
28 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
30   Объявляет — UObject* Outer = InPin->GetOuter();
33   Объявляет — const UEdGraphPin* DataTablePin = nullptr;
34   Если (Outer->IsA(UK2Node_CallFunction::StaticClass()))
36     Объявляет — const UK2Node_CallFunction* CallFunctionNode = CastChecked<UK2Node_CallFunction>(Outer);
37     Если (CallFunctionNode)
39       Объявляет — const UFunction* FunctionToCall = CallFunctionNode->GetTargetFunction();
40       Если (FunctionToCall)
42         Объявляет — const FString& DataTablePinName = FunctionToCall->GetMetaData(FBlueprintMetadata::MD_DataTablePin);
43         Записывает в DataTablePin значение CallFunctionNode->FindPin(DataTablePinName)
47   Иначе
47     Если (Outer->IsA(UK2Node_GetDataTableRow::StaticClass()))
49       Объявляет — const UK2Node_GetDataTableRow* GetDataTableRowNode = CastChecked<UK2Node_GetDataTableRow>(Outer);
50       Записывает в DataTablePin значение GetDataTableRowNode->GetDataTablePin()
53   Если (DataTablePin)
55     Если (DataTablePin->DefaultObject != nullptr && DataTablePin->LinkedTo.Num() == 0)
57       Если (auto DataTable = Cast<UDataTable>(DataTablePin->DefaultObject))
59         Возвращает SNew(SGraphPinDataTableRowName, InPin, DataTable)
61       Если (DataTablePin->DefaultObject->IsA(UCurveTable::StaticClass()))
63         Объявляет — UCurveTable* CurveTable = (UCurveTable*)DataTablePin->DefaultObject;
64         Если (CurveTable)
66           Объявляет — TArray<TSharedPtr<FName>> RowNames;
68           Цикл — for (TMap<FName, FRealCurve*>::TConstIterator Iterator(CurveTable->GetRowMap()); Iterator; ++Iterator)
71             Объявляет — TSharedPtr<FName> RowNameItem = MakeShareable(new FName(Iterator.Key()));
72             Вызывает RowNames.Add(RowNameItem)
74           Возвращает SNew(SGraphPinNameList, InPin, RowNames)
81 Возвращает nullptr
```

<a id="sym-1009807"></a>

## FBindingObject::AddStructReferencedObjects

Source/Editor/BlueprintGraph/Private/BlueprintNodeBinder.cpp, строка 5 · function

```
void FBindingObject::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 5–15

```
7 Если (bIsUObject)
9   Вызывает Collector.AddReferencedObject(Object)
11 Иначе
11   Если (FField* CurrentField = Get<FField>())
13     Вызывает CurrentField->AddReferencedObjects(Collector)
```

<a id="sym-1009808"></a>

## BlueprintNodeSignatureImpl::FindUniqueKeyName

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 34 · prototype

```
FName BlueprintNodeSignatureImpl::FindUniqueKeyName(FName BaseName,TMap<FName,FString> & KeyMap)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009809)

Комментарий исходника

```
Iterates through the given KeyMap and looks for name collisions. Will 
append an incrementing value until a collision is not detected.

@param  BaseName	The base name you want some permutation of.
@param  KeyMap	The map you want the name key for.
@return A unique name key for the supplied map.
```

<a id="sym-1009809"></a>

## BlueprintNodeSignatureImpl::FindUniqueKeyName

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 38 · function

```
FName BlueprintNodeSignatureImpl::FindUniqueKeyName(FName BaseName,TMap<FName,FString> & KeyMap)
```

AST · строки 38–48

```
40 Объявляет — FName SingatureKey = BaseName;
42 Объявляет — int32 FNameIndex = 0;
43 Цикл с условием — while (KeyMap.Find(SingatureKey) != nullptr)
45   Записывает в SingatureKey значение FName(BaseName, ++FNameIndex)
47 Возвращает SingatureKey
```

<a id="sym-1009810"></a>

## FBlueprintNodeSignature::FBlueprintNodeSignature

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 55 · function

```
FBlueprintNodeSignature::FBlueprintNodeSignature(FString const & UserString)
```

AST · строки 55–78

```
57 Объявляет — using namespace BlueprintNodeSignatureImpl;
59 Объявляет — FString SanitizedSignature = UserString;
60 Вызывает SanitizedSignature.RemoveFromStart(SignatureOpeningStr)
61 Вызывает SanitizedSignature.RemoveFromEnd(SignatureClosingStr)
63 Объявляет — TArray<FString> SignatureElements;
64 Вызывает SanitizedSignature.ParseIntoArray(SignatureElements, *SignatureElementDelim, 1)
66 Перебор — for (FString& SignatureElement : SignatureElements)
68   Вызывает SignatureElement.TrimStartInline()
70   Объявляет — FString SignatureKey, SignatureValue;
71   Вызывает SignatureElement.Split(SignatureKeyDelim, &SignatureKey, &SignatureValue)
74   Вызывает SignatureValue.RemoveFromStart(TEXT("\""), ESearchCase::CaseSensitive)
75   Вызывает SignatureValue.RemoveFromEnd(TEXT("\""), ESearchCase::CaseSensitive)
76   Вызывает AddNamedValue(FName(*SignatureKey), SignatureValue)
```

<a id="sym-1009811"></a>

## FBlueprintNodeSignature::FBlueprintNodeSignature

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 81 · function

```
FBlueprintNodeSignature::FBlueprintNodeSignature(TSubclassOf<UEdGraphNode> NodeClass)
```

Передаёт управление SetNodeClass с аргументами NodeClass. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает SetNodeClass(NodeClass)
```

<a id="sym-1009812"></a>

## FBlueprintNodeSignature::SetNodeClass

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 87 · function

```
void FBlueprintNodeSignature::SetNodeClass(TSubclassOf<UEdGraphNode> NodeClass)
```

AST · строки 87–100

```
89 Объявляет — static const FName NodeClassSignatureKey(TEXT("NodeName"));
91 Если (NodeClass != nullptr)
93   Вызывает AddNamedValue(NodeClassSignatureKey, NodeClass->GetPathName())
95 Иначе
97   Вызывает SignatureSet.Remove(NodeClassSignatureKey)
98   Вызывает MarkDirty()
```

<a id="sym-1009813"></a>

## FBlueprintNodeSignature::AddSubObject

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 103 · function

```
void FBlueprintNodeSignature::AddSubObject(FFieldVariant SignatureObj)
```

AST · строки 103–111

```
107 Объявляет — using namespace BlueprintNodeSignatureImpl;
108 Объявляет — FName SubObjectSignatureKey = FindUniqueKeyName(LegacySubObjSignatureKey, SignatureSet);
110 Вызывает AddNamedValue(SubObjectSignatureKey, SignatureObj.GetPathName())
```

<a id="sym-1009814"></a>

## FBlueprintNodeSignature::AddKeyValue

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 114 · function

```
void FBlueprintNodeSignature::AddKeyValue(FString const & KeyValue)
```

AST · строки 114–122

```
118 Объявляет — using namespace BlueprintNodeSignatureImpl;
119 Объявляет — FName SignatureKey = FindUniqueKeyName(LegacySubObjSignatureKey, SignatureSet);
121 Вызывает AddNamedValue(SignatureKey, KeyValue)
```

<a id="sym-1009815"></a>

## FBlueprintNodeSignature::AddNamedValue

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 125 · function

```
void FBlueprintNodeSignature::AddNamedValue(FName SignatureKey,FString const & Value)
```

AST · строки 125–129

```
127 Вызывает SignatureSet.Add(SignatureKey, Value)
128 Вызывает MarkDirty()
```

<a id="sym-1009816"></a>

## FBlueprintNodeSignature::IsValid

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 132 · function

```
bool FBlueprintNodeSignature::IsValid() const
```

AST · строки 132–135

```
134 Возвращает (SignatureSet.Num() > 0)
```

<a id="sym-1009817"></a>

## FBlueprintNodeSignature::ToString

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 138 · function

```
FString const & FBlueprintNodeSignature::ToString() const
```

Границы Ctags · строки 138–162

```
140 Объявляет — using namespace BlueprintNodeSignatureImpl;
142 Если (CachedSignatureString.IsEmpty() && IsValid())
144   Объявляет — TArray<FString> SignatureElements;
145   Перебор — for (auto& SignatureElement : SignatureSet)
147     Объявляет — FString ObjSignature = SignatureElement.Key.ToString() + SignatureKeyDelim + TEXT("\"") + SignatureElement.Value + TEXT("\"");
148     Вызывает SignatureElements.Add(ObjSignature)
150   Вызывает SignatureElements.Sort()
152   Записывает в CachedSignatureString значение SignatureOpeningStr
153   Перебор — for (FString& SignatureElement : SignatureElements)
155     Обновляет CachedSignatureString операцией += с SignatureElement + SignatureElementDelim
157   Вызывает CachedSignatureString.RemoveFromEnd(SignatureElementDelim)
158   Обновляет CachedSignatureString операцией += с SignatureClosingStr
161 Возвращает CachedSignatureString
```

<a id="sym-1009818"></a>

## FBlueprintNodeSignature::AsGuid

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 165 · function

```
FGuid const & FBlueprintNodeSignature::AsGuid() const
```

Границы Ctags · строки 165–199

```
167 Объявляет — static const int32 BytesPerMd5Hash = 16;
168 Объявляет — static const int32 BytesPerGuidVal = 4;
169 Объявляет — static const int32 MembersPerGuid = 4;
170 Объявляет — static const int32 BitsPerByte = 8;
172 Если (!CachedSignatureGuid.IsValid() && IsValid())
174   Объявляет — FString const& SignatureString = ToString();
176   Объявляет — FMD5 Md5Gen;
177   Объявляет — uint8 HashedBytes[BytesPerMd5Hash];
178   Вызывает Md5Gen.Update((unsigned char*)TCHAR_TO_ANSI(*SignatureString), SignatureString.Len())
179   Вызывает Md5Gen.Final(HashedBytes)
182   Цикл — for (int32 GuidIndex = 0; GuidIndex < MembersPerGuid; ++GuidIndex)
184     Объявляет — int32 const Md5UpperIndex = (GuidIndex + 1) * BytesPerGuidVal - 1;
185     Объявляет — int32 const Md5LowerIndex = (Md5UpperIndex - BytesPerGuidVal) + 1;
187     Объявляет — int32 GuidValue = 0;
189     Объявляет — int32 BitOffset = 1;
190     Цикл — for (int32 Md5ByteIndex = Md5UpperIndex; Md5ByteIndex >= Md5LowerIndex; --Md5ByteIndex)
192       Обновляет GuidValue операцией += с HashedBytes[Md5ByteIndex] * BitOffset
193       Обновляет BitOffset операцией <<= с BitsPerByte
195     Записывает в CachedSignatureGuid[GuidIndex] значение GuidValue
198 Возвращает CachedSignatureGuid
```

<a id="sym-1009819"></a>

## FBlueprintNodeSignature::MarkDirty

Source/Editor/BlueprintGraph/Private/BlueprintNodeSignature.cpp, строка 202 · function

```
void FBlueprintNodeSignature::MarkDirty()
```

AST · строки 202–206

```
204 Вызывает CachedSignatureGuid.Invalidate()
205 Вызывает CachedSignatureString.Empty()
```

<a id="sym-1009820"></a>

## BlueprintNodeSpawnerImpl::GetSharedTemplateCache

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 34 · prototype

```
FBlueprintNodeTemplateCache * BlueprintNodeSpawnerImpl::GetSharedTemplateCache(bool const bNoInit=false)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009821)

Комментарий исходника

```
Retrieves a singleton like instance of FBlueprintNodeTemplateCache, will
spawn one if 

@return
```

<a id="sym-1009821"></a>

## BlueprintNodeSpawnerImpl::GetSharedTemplateCache

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 38 · function

```
FBlueprintNodeTemplateCache * BlueprintNodeSpawnerImpl::GetSharedTemplateCache(bool const bNoInit)
```

AST · строки 38–46

```
40 Объявляет — static FBlueprintNodeTemplateCache* NodeTemplateManager = nullptr;
41 Если (!bNoInit && (NodeTemplateManager == nullptr))
43   Записывает в NodeTemplateManager значение new FBlueprintNodeTemplateCache()
45 Возвращает NodeTemplateManager
```

<a id="sym-1009822"></a>

## UBlueprintNodeSpawner::Create

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 53 · function

```
UBlueprintNodeSpawner * UBlueprintNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,UObject * Outer,FCustomizeNodeDelegate CustomizeNodeDelegate)
```

AST · строки 53–68

```
55 Вызывает check(NodeClass != nullptr)
56 Вызывает check(NodeClass->IsChildOf<UEdGraphNode>())
58 Если (Outer == nullptr)
60   Записывает в Outer значение GetTransientPackage()
63 Объявляет — UBlueprintNodeSpawner* NodeSpawner = NewObject<UBlueprintNodeSpawner>(Outer);
64 Записывает в NodeSpawner->NodeClass значение NodeClass
65 Записывает в NodeSpawner->CustomizeNodeDelegate значение CustomizeNodeDelegate
67 Возвращает NodeSpawner
```

<a id="sym-1009823"></a>

## UBlueprintNodeSpawner::UBlueprintNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 71 · function

```
UBlueprintNodeSpawner::UBlueprintNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 71–74

```
72 Инициализирует — : Super(ObjectInitializer)
73 Пустое тело функции.
```

<a id="sym-1009824"></a>

## UBlueprintNodeSpawner::BeginDestroy

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 77 · function

```
void UBlueprintNodeSpawner::BeginDestroy()
```

AST · строки 77–81

```
79 Вызывает ClearCachedTemplateNode()
80 Вызывает Super::BeginDestroy()
```

<a id="sym-1009825"></a>

## UBlueprintNodeSpawner::Prime

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 84 · function

```
void UBlueprintNodeSpawner::Prime()
```

AST · строки 84–108

```
86 Если (FBlueprintNodeSpawnerUtils::IsStaleFieldAction(this))
88   Объявляет — const UFunction* AssociatedFunction = FBlueprintNodeSpawnerUtils::GetAssociatedFunction(this);
89   Объявляет — const FProperty* AssociatedProperty = FBlueprintNodeSpawnerUtils::GetAssociatedProperty(this);
90   Вызывает ensureMsgf(false, TEXT("Priming invalid BlueprintActionDatabase entry (for %s). Was the database properly updated when this class was compiled?"), AssociatedFunction ? *AssociatedFunction->GetPathName() : *AssociatedProperty->GetPathName())
92   Завершает вызов без значения
95 Если (UEdGraphNode* CachedTemplateNode = GetTemplateNode())
100   Если (CachedTemplateNode->Pins.Num() == 0)
104     Вызывает CachedTemplateNode->AllocateDefaultPins()
107 Вызывает PrimeDefaultUiSpec()
```

<a id="sym-1009826"></a>

## UBlueprintNodeSpawner::PrimeDefaultUiSpec

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 111 · function

```
FBlueprintActionUiSpec const & UBlueprintNodeSpawner::PrimeDefaultUiSpec(UEdGraph * TargetGraph) const
```

Границы Ctags · строки 111–248

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintNodeSpawner::PrimeDefaultUiSpec)
115 Объявляет — bool bTemplateNodeFetched = false;
116 Объявляет — UEdGraphNode* NodeTemplate = nullptr;
118 Объявляет — FBlueprintActionUiSpec& MenuSignature = const_cast<FBlueprintActionUiSpec&>(DefaultMenuSignature);
124 Если (MenuSignature.MenuName.IsEmpty())
126   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
127   Если (NodeTemplate != nullptr)
129     Записывает в MenuSignature.MenuName значение NodeTemplate->GetNodeTitle(ENodeTitleType::MenuTitle)
133   Если (MenuSignature.MenuName.IsEmpty() && (TargetGraph != nullptr))
135     Записывает в MenuSignature.MenuName значение FText::FromName(GetFName())
137   Записывает в bTemplateNodeFetched значение true
144 Если (MenuSignature.Category.IsEmpty())
146   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
148   Если (UK2Node* K2ReferenceNode = Cast<UK2Node>(NodeTemplate))
150     Записывает в MenuSignature.Category значение K2ReferenceNode->GetMenuCategory()
154   Если (MenuSignature.Category.IsEmpty() && (TargetGraph != nullptr))
157     Записывает в MenuSignature.Category значение NSLOCTEXT("BlueprintNodeSpawner", "EmptyMenuCategory", "|")
159   Записывает в bTemplateNodeFetched значение true
166 Если (MenuSignature.Tooltip.IsEmpty())
168   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
169   Если (NodeTemplate != nullptr)
171     Записывает в MenuSignature.Tooltip значение NodeTemplate->GetTooltipText()
175   Если (MenuSignature.Tooltip.IsEmpty() && (TargetGraph != nullptr))
177     Записывает в MenuSignature.Tooltip значение MenuSignature.MenuName
179   Записывает в bTemplateNodeFetched значение true
186 Если (MenuSignature.Keywords.IsEmpty())
188   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
189   Если (NodeTemplate != nullptr)
191     Записывает в MenuSignature.Keywords значение NodeTemplate->GetKeywords()
195   Если (MenuSignature.Keywords.IsEmpty() && (TargetGraph != nullptr))
198     Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
200   Записывает в bTemplateNodeFetched значение true
207 Если (!MenuSignature.Icon.IsSet())
209   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
210   Если (NodeTemplate != nullptr)
212     Записывает в MenuSignature.Icon значение NodeTemplate->GetIconAndTint(MenuSignature.IconTint)
216   Если (!MenuSignature.Icon.IsSet() && (TargetGraph != nullptr))
219     Записывает в MenuSignature.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Default_16x")
221   Записывает в bTemplateNodeFetched значение true
228 Если (MenuSignature.DocExcerptTag.IsEmpty())
230   Записывает в NodeTemplate значение bTemplateNodeFetched ? NodeTemplate : GetTemplateNode(TargetGraph)
231   Если (NodeTemplate != nullptr)
233     Записывает в MenuSignature.DocLink значение NodeTemplate->GetDocumentationLink()
234     Записывает в MenuSignature.DocExcerptTag значение NodeTemplate->GetDocumentationExcerptName()
239   Если (MenuSignature.DocExcerptTag.IsEmpty() && (TargetGraph != nullptr))
242     Записывает в MenuSignature.DocExcerptTag значение TEXT(" ")
244   Записывает в bTemplateNodeFetched значение true
247 Возвращает MenuSignature
```

<a id="sym-1009827"></a>

## UBlueprintNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 251 · function

```
FBlueprintNodeSignature UBlueprintNodeSpawner::GetSpawnerSignature() const
```

AST · строки 251–264

```
253 Объявляет — FBlueprintNodeSignature SpawnerSignature;
254 Если (UK2Node const* NodeTemplate = Cast<UK2Node>(GetTemplateNode()))
256   Записывает в SpawnerSignature значение NodeTemplate->GetSignature()
259 Если (!SpawnerSignature.IsValid())
261   Вызывает SpawnerSignature.SetNodeClass(NodeClass)
263 Возвращает SpawnerSignature
```

<a id="sym-1009828"></a>

## UBlueprintNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 267 · function

```
FBlueprintActionUiSpec UBlueprintNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

AST · строки 267–274

```
269 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintNodeSpawner::GetUiSpec)
271 Объявляет — FBlueprintActionUiSpec MenuSignature = PrimeDefaultUiSpec();
272 Вызывает DynamicUiSignatureGetter.ExecuteIfBound(Context, Bindings, &MenuSignature)
273 Возвращает MenuSignature
```

<a id="sym-1009829"></a>

## UBlueprintNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 277 · function

```
UEdGraphNode * UBlueprintNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 277–280

```
279 Возвращает SpawnNode<UEdGraphNode>(NodeClass, ParentGraph, Bindings, Location, CustomizeNodeDelegate)
```

<a id="sym-1009830"></a>

## UBlueprintNodeSpawner::GetCachedTemplateNode

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 283 · function

```
UEdGraphNode * UBlueprintNodeSpawner::GetCachedTemplateNode() const
```

AST · строки 283–286

```
285 Возвращает BlueprintNodeSpawnerImpl::GetSharedTemplateCache()->GetNodeTemplate(this, NoInit)
```

<a id="sym-1009831"></a>

## UBlueprintNodeSpawner::GetTemplateNode

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 289 · function

```
UEdGraphNode * UBlueprintNodeSpawner::GetTemplateNode(UEdGraph * TargetGraph,FBindingSet const & Bindings) const
```

AST · строки 289–302

```
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintNodeSpawner::GetTemplateNode)
293 Объявляет — UEdGraphNode* TemplateNode = BlueprintNodeSpawnerImpl::GetSharedTemplateCache()->GetNodeTemplate(this, TargetGraph);
295 Если (TemplateNode && Bindings.Num() > 0)
297   Объявляет — UEdGraphNode* BoundTemplateNode = DuplicateObject(TemplateNode, TemplateNode->GetOuter());
298   Вызывает ApplyBindings(BoundTemplateNode, Bindings)
299   Возвращает BoundTemplateNode
301 Возвращает TemplateNode
```

<a id="sym-1009832"></a>

## UBlueprintNodeSpawner::ClearCachedTemplateNode

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 305 · function

```
void UBlueprintNodeSpawner::ClearCachedTemplateNode() const
```

AST · строки 305–312

```
307 Объявляет — FBlueprintNodeTemplateCache* TemplateCache = BlueprintNodeSpawnerImpl::GetSharedTemplateCache(/*bNoInit =*/true);
308 Если (TemplateCache != nullptr)
310   Вызывает TemplateCache->ClearCachedTemplate(this)
```

<a id="sym-1009833"></a>

## UBlueprintNodeSpawner::IsTemplateNodeFilteredOut

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 314 · function

```
bool UBlueprintNodeSpawner::IsTemplateNodeFilteredOut(FBlueprintActionFilter const & Filter) const
```

AST · строки 314–324

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintNodeSpawner::IsTemplateNodeFilteredOut)
318 Объявляет — bool bIsFilteredOut = false;
319 Если (UK2Node* NodeTemplate = Cast<UK2Node>(GetTemplateNode()))
321   Записывает в bIsFilteredOut значение NodeTemplate->IsActionFilteredOut(Filter)
323 Возвращает bIsFilteredOut
```

<a id="sym-1009834"></a>

## UBlueprintNodeSpawner::SpawnEdGraphNode

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawner.cpp, строка 327 · function

```
UEdGraphNode * UBlueprintNodeSpawner::SpawnEdGraphNode(TSubclassOf<UEdGraphNode> InNodeClass,UEdGraph * ParentGraph,const FBindingSet & Bindings,FVector2D Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

AST · строки 327–359

```
329 Объявляет — UEdGraphNode* NewNode = nullptr;
330 Если (InNodeClass != nullptr)
332   Записывает в NewNode значение NewObject<UEdGraphNode>(ParentGraph, InNodeClass)
333   Вызывает check(NewNode != nullptr)
334   Вызывает NewNode->CreateNewGuid()
338   Записывает в NewNode->NodePosX значение static_cast<int32>(Location.X)
339   Записывает в NewNode->NodePosY значение static_cast<int32>(Location.Y)
341   Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
342   Вызывает PostSpawnDelegate.ExecuteIfBound(NewNode, bIsTemplateNode)
344   Если (!bIsTemplateNode)
346     Вызывает NewNode->SetFlags(RF_Transactional)
347     Вызывает NewNode->AllocateDefaultPins()
348     Вызывает NewNode->PostPlacedNewNode()
350     Вызывает ParentGraph->Modify()
352     Вызывает ParentGraph->AddNode(NewNode, /*bFromUI =*/true, /*bSelectNewNode =*/false)
355   Вызывает ApplyBindings(NewNode, Bindings)
358 Возвращает NewNode
```

<a id="sym-1009835"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedField

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.cpp, строка 20 · function

```
FFieldVariant FBlueprintNodeSpawnerUtils::GetAssociatedField(UBlueprintNodeSpawner const * BlueprintAction)
```

AST · строки 20–38

```
22 Объявляет — FFieldVariant ClassField;
24 Если (UFunction const* Function = GetAssociatedFunction(BlueprintAction))
26   Записывает в ClassField значение Function
28 Иначе
28   Если (FProperty const* Property = GetAssociatedProperty(BlueprintAction))
30     Записывает в ClassField значение Property
37 Возвращает ClassField
```

<a id="sym-1009836"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedFunction

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.cpp, строка 41 · function

```
UFunction const * FBlueprintNodeSpawnerUtils::GetAssociatedFunction(UBlueprintNodeSpawner const * BlueprintAction)
```

AST · строки 41–55

```
43 Объявляет — UFunction const* Function = nullptr;
45 Если (UBlueprintFunctionNodeSpawner const* FuncNodeSpawner = Cast<UBlueprintFunctionNodeSpawner>(BlueprintAction))
47   Записывает в Function значение FuncNodeSpawner->GetFunction()
49 Иначе
49   Если (UBlueprintEventNodeSpawner const* EventSpawner = Cast<UBlueprintEventNodeSpawner>(BlueprintAction))
51     Записывает в Function значение EventSpawner->GetEventFunction()
54 Возвращает Function
```

<a id="sym-1009837"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedProperty

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.cpp, строка 58 · function

```
FProperty const * FBlueprintNodeSpawnerUtils::GetAssociatedProperty(UBlueprintNodeSpawner const * BlueprintAction)
```

AST · строки 58–75

```
60 Объявляет — FProperty const* Property = nullptr;
62 Если (UBlueprintDelegateNodeSpawner const* PropertySpawner = Cast<UBlueprintDelegateNodeSpawner>(BlueprintAction))
64   Записывает в Property значение PropertySpawner->GetDelegateProperty()
66 Иначе
66   Если (UBlueprintVariableNodeSpawner const* VarSpawner = Cast<UBlueprintVariableNodeSpawner>(BlueprintAction))
68     Записывает в Property значение VarSpawner->GetVarProperty()
70   Иначе
70     Если (UBlueprintBoundEventNodeSpawner const* BoundSpawner = Cast<UBlueprintBoundEventNodeSpawner>(BlueprintAction))
72       Записывает в Property значение BoundSpawner->GetEventDelegate()
74 Возвращает Property
```

<a id="sym-1009838"></a>

## FBlueprintNodeSpawnerUtils::GetBindingClass

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.cpp, строка 78 · function

```
UClass * FBlueprintNodeSpawnerUtils::GetBindingClass(FBindingObject Binding)
```

AST · строки 78–94

```
80 Объявляет — UClass* BindingClass = nullptr;
81 Если (Binding.IsUObject())
83   Записывает в BindingClass значение Binding.Get<UObject>()->GetClass()
85 Иначе
85   Если (const FObjectProperty* ObjProperty = Binding.Get<FObjectProperty>())
87     Записывает в BindingClass значение ObjProperty->PropertyClass
89   Иначе
91     Вызывает check(false)
93 Возвращает BindingClass
```

<a id="sym-1009839"></a>

## FBlueprintNodeSpawnerUtils::IsStaleFieldAction

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.cpp, строка 97 · function

```
bool FBlueprintNodeSpawnerUtils::IsStaleFieldAction(UBlueprintNodeSpawner const * BlueprintAction)
```

AST · строки 97–119

```
99 Объявляет — bool bHasStaleAssociatedField= false;
100 Объявляет — UClass* ClassOwner = nullptr;
102 Если (const UFunction* AssociatedFunction = GetAssociatedFunction(BlueprintAction))
104   Записывает в ClassOwner значение AssociatedFunction->GetOwnerClass()
106 Иначе
106   Если (const FProperty* AssociatedProperty = GetAssociatedProperty(BlueprintAction))
108     Записывает в ClassOwner значение AssociatedProperty->GetOwnerClass()
111 Если (ClassOwner != nullptr)
115   Записывает в bHasStaleAssociatedField значение ClassOwner->HasAnyClassFlags(CLASS_NewerVersionExists) || (ClassOwner->GetOutermost() == GetTransientPackage())
118 Возвращает bHasStaleAssociatedField
```

<a id="sym-1009840"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedField

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.h, строка 22 · prototype

```
FFieldVariant FBlueprintNodeSpawnerUtils::GetAssociatedField(UBlueprintNodeSpawner const * BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009835)

Комментарий исходника

```
Certain node-spawners are associated with specific UFields (functions, 
properties, etc.). This attempts to retrieve the field from the spawner.

@param  BlueprintAction	The node-spawner you want an associated field for.
@return The action's associated field (null if it doesn't have one).
```

<a id="sym-1009841"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedFunction

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.h, строка 32 · prototype

```
UFunction const * FBlueprintNodeSpawnerUtils::GetAssociatedFunction(UBlueprintNodeSpawner const * BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009836)

Комментарий исходника

```
Certain node-spawners are associated with specific UFunctions (call-
function, and event spawners). This attempts to retrieve the function 
from the spawner.

@param  BlueprintAction	The node-spawner you want an associated function for.
@return The action's associated function (null if it doesn't have one).
```

<a id="sym-1009842"></a>

## FBlueprintNodeSpawnerUtils::GetAssociatedProperty

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.h, строка 42 · prototype

```
FProperty const * FBlueprintNodeSpawnerUtils::GetAssociatedProperty(UBlueprintNodeSpawner const * BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009837)

Комментарий исходника

```
Certain node-spawners are associated with specific UProperties (get/set 
nodes, delegates, etc.). This attempts to retrieve a property from the
the spawner.

@param  BlueprintAction	The node-spawner you want an associated property for.
@return The action's associated property (null if it doesn't have one).
```

<a id="sym-1009843"></a>

## FBlueprintNodeSpawnerUtils::GetBindingClass

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.h, строка 52 · prototype

```
UClass * FBlueprintNodeSpawnerUtils::GetBindingClass(FBindingObject Binding)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009838)

Комментарий исходника

```
Utility function to pull UClass info from a tentative binding object 
(defaults to the object's class, uses the PropertyClass if the object is
an object property).

@param  Binding	The binding you want a class for.
@return A UClass that corresponds to the supplied binding.
```

<a id="sym-1009844"></a>

## FBlueprintNodeSpawnerUtils::IsStaleFieldAction

Source/Editor/BlueprintGraph/Private/BlueprintNodeSpawnerUtils.h, строка 61 · prototype

```
bool FBlueprintNodeSpawnerUtils::IsStaleFieldAction(UBlueprintNodeSpawner const * BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009839)

Комментарий исходника

```
Checks if the node-spawner's associated action is stale (meaning it 
belongs to a TRASH or REINST class).

@param  BlueprintAction    The node-spawner you want to check.
@return True if the action is stale (associated with a TRASH or REINST class).
```

<a id="sym-1009845"></a>

## FBlueprintNodeStatics::CreateSelfPin

Source/Editor/BlueprintGraph/Private/BlueprintNodeStatics.cpp, строка 26 · function

```
UEdGraphPin * FBlueprintNodeStatics::CreateSelfPin(UK2Node * Node,const UFunction * Function)
```

AST · строки 26–65

```
29 Объявляет — const UFunction* FirstDeclaredFunction = Function;
30 Цикл с условием — while (FirstDeclaredFunction->GetSuperFunction() != nullptr)
32   Записывает в FirstDeclaredFunction значение FirstDeclaredFunction->GetSuperFunction()
36 Объявляет — UClass* FunctionClass = CastChecked<UClass>(FirstDeclaredFunction->GetOuter());
42 Если (FunctionClass->ClassGeneratedBy)
44   Записывает в FunctionClass значение FunctionClass->GetAuthoritativeClass()
47 Объявляет — UEdGraphPin* SelfPin = NULL;
48 Если (FunctionClass == Node->GetBlueprint()->GeneratedClass)
51   Записывает в SelfPin значение Node->CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UEdGraphSchema_K2::PSC_Self, nullptr, UEdGraphSchema_K2::PN_Self)
53 Иначе
53   Если (FunctionClass->IsChildOf(UInterface::StaticClass()))
55     Записывает в SelfPin значение Node->CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Interface, FunctionClass, UEdGraphSchema_K2::PN_Self)
57   Иначе
60     Записывает в SelfPin значение Node->CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, FunctionClass, UEdGraphSchema_K2::PN_Self)
62 Вызывает check(SelfPin != nullptr)
64 Возвращает SelfPin
```

<a id="sym-1009846"></a>

## FBlueprintNodeStatics::CreateParameterPinsForFunction

Source/Editor/BlueprintGraph/Private/BlueprintNodeStatics.cpp, строка 67 · function

```
bool FBlueprintNodeStatics::CreateParameterPinsForFunction(UK2Node * Node,const UFunction * Function,TFunctionRef<void (UEdGraphPin *)> PostParameterPinCreatedCallback)
```

AST · строки 67–121

```
69 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
72 Объявляет — bool bAllPinsGood = true;
73 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
75   Объявляет — FProperty* Param = *PropIt;
76   Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_ReturnParm) && (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm));
77   Объявляет — const bool bIsRefParam = Param->HasAnyPropertyFlags(CPF_ReferenceParm) && bIsFunctionInput;
79   Объявляет — const EEdGraphPinDirection Direction = bIsFunctionInput ? EGPD_Input : EGPD_Output;
81   Объявляет — UEdGraphNode::FCreatePinParams PinParams;
82   Записывает в PinParams.bIsReference значение bIsRefParam
83   Объявляет — UEdGraphPin* Pin = Node->CreatePin(Direction, NAME_None, Param->GetFName(), PinParams);
84   Объявляет — const bool bPinGood = (Pin && K2Schema->ConvertPropertyToPinType(Param, /*out*/ Pin->PinType));
86   Если (bPinGood)
89     Объявляет — const FString& PinDisplayName = Param->GetMetaData(FBlueprintMetadata::MD_DisplayName);
90     Если (!PinDisplayName.IsEmpty())
92       Записывает в Pin->PinFriendlyName значение FText::FromString(PinDisplayName)
94     Иначе
94       Если (Function->GetReturnProperty() == Param && Function->HasMetaData(FBlueprintMetadata::MD_ReturnDisplayName))
96         Записывает в Pin->PinFriendlyName значение Function->GetMetaDataText(FBlueprintMetadata::MD_ReturnDisplayName)
100     Записывает в Pin->bDefaultValueIsIgnored значение Param->HasAllPropertyFlags(CPF_ConstParm | CPF_ReferenceParm) && (!Function->HasMetaData(FBlueprintMetadata::MD_AutoCreateRefTerm) || Pin->PinType.IsContainer())
102     Записывает в Pin->bAdvancedView значение Param->HasAllPropertyFlags(CPF_AdvancedDisplay)
104     Объявляет — FString ParamValue;
105     Если (K2Schema->FindFunctionParameterDefaultValue(Function, Param, ParamValue))
107       Вызывает K2Schema->SetPinAutogeneratedDefaultValue(Pin, ParamValue)
109     Иначе
111       Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
114     Вызывает PostParameterPinCreatedCallback(Pin)
117   Записывает в bAllPinsGood значение bAllPinsGood && bPinGood
120 Возвращает bAllPinsGood
```

<a id="sym-1009847"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintNodeCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1009848"></a>

## BlueprintNodeTemplateCacheImpl::IsCompatible

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 64 · prototype

```
bool BlueprintNodeTemplateCacheImpl::IsCompatible(UEdGraphNode * NodeObj,UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009856)

Комментарий исходника

```
Checks to see if this node is compatible with the given graph (to know if
a node template can be spawned within it).

@param  NodeObj	The CDO of the node you want to spawn.
@param  Graph	The graph you want to check compatibility for.
@return True if the node and graph are compatible (for templating purposes).
```

<a id="sym-1009849"></a>

## BlueprintNodeTemplateCacheImpl::FindCompatibleGraph

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 75 · prototype

```
UEdGraph * BlueprintNodeTemplateCacheImpl::FindCompatibleGraph(UBlueprint * BlueprintOuter,UEdGraphNode * NodeObj,bool (* IsCompatibleFunc)(UEdGraph *)=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009857)

Комментарий исходника

```
Looks through a blueprint for compatible graphs (ones that the specified
node can spawn into).

@param  BlueprintOuter	The blueprint to search through.
@param  NodeObj			The CDO of the node you want to spawn.
@param  IsCompatibleFunc	An option callback function to further filter out incompatible nodes.
@return The first compatible graph found (null if no graph was found).
```

<a id="sym-1009850"></a>

## BlueprintNodeTemplateCacheImpl::MakeCompatibleBlueprint

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 86 · prototype

```
UBlueprint * BlueprintNodeTemplateCacheImpl::MakeCompatibleBlueprint(TSubclassOf<UBlueprint> BlueprintClass,UClass * ParentClass,TSubclassOf<UBlueprintGeneratedClass> GeneratedClassType)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009858)

Комментарий исходника

```
Creates a transient, temporary blueprint. Intended to be used as a 
template-node's outer (grandparent).

@param  BlueprintClass		The class of blueprint to make.
@param  ParentClass			The class type of blueprint to make (actor, object, etc.).
@param  GeneratedClassType	The type of class that the blueprint should generate.
@return A newly spawned (transient) blueprint.
```

<a id="sym-1009851"></a>

## BlueprintNodeTemplateCacheImpl::AddGraph

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 96 · prototype

```
UEdGraph * BlueprintNodeTemplateCacheImpl::AddGraph(UBlueprint * BlueprintOuter,TSubclassOf<UEdGraphSchema> SchemaClass)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009859)

Комментарий исходника

```
Creates a new transient graph, for template node use (meant to be used as
a template node's outer).

@param  BlueprintOuter	The blueprint to nest the new graph under.
@param  SchemaClass		The schema to assign the new graph.
@return A newly created graph.
```

<a id="sym-1009852"></a>

## BlueprintNodeTemplateCacheImpl::MarkGraphForTemplateUse

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 104 · prototype

```
void BlueprintNodeTemplateCacheImpl::MarkGraphForTemplateUse(UEdGraph * NewGraph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009860)

Комментарий исходника

```
Adds metadata to the supplied graph, flagging it as a graph belonging to 
the BlueprintNodeTemplateCache (so we can easily identify it later on).

@param  NewGraph	The graph to flag.
```

<a id="sym-1009853"></a>

## BlueprintNodeTemplateCacheImpl::IsTemplateOuter

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 113 · prototype

```
bool BlueprintNodeTemplateCacheImpl::IsTemplateOuter(UEdGraph * ParentGraph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009861)

Комментарий исходника

```
Determines if the specified graph is one that was allocated by 
BlueprintNodeTemplateCache (to house template nodes).

@param  ParentGraph	The graph you want checked.
@return True if this graph belongs to a BlueprintNodeTemplateCache, false if not.
```

<a id="sym-1009854"></a>

## BlueprintNodeTemplateCacheImpl::GetCacheCapSize

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 120 · prototype

```
int32 BlueprintNodeTemplateCacheImpl::GetCacheCapSize()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009862)

Комментарий исходника

```
Converts the cache memory cap into bytes (form user settings).

@return The user defined cache cap (in bytes).
```

<a id="sym-1009855"></a>

## BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 130 · prototype

```
int32 BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint(UObject const * Object)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009863)

Комментарий исходника

```
Totals the size of the specified object, along with any other objects 
that have it in their outer chain. Does not account for any allocated 
memory that belongs to the object(s).

@param  Object	The object you want an estimated byte size for.
@return An estimated size (in bytes)... currently does not account for any allocated memory that the object may be responsible for.
```

<a id="sym-1009856"></a>

## BlueprintNodeTemplateCacheImpl::IsCompatible

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 134 · function

```
bool BlueprintNodeTemplateCacheImpl::IsCompatible(UEdGraphNode * NodeObj,UEdGraph * Graph)
```

AST · строки 134–139

```
136 Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
137 Возвращает ensureMsgf(Schema != nullptr, TEXT("PROTO_BP graph with invalid schema: %s "), *Graph->GetName()) && NodeObj->CanCreateUnderSpecifiedSchema(Schema)
```

<a id="sym-1009857"></a>

## BlueprintNodeTemplateCacheImpl::FindCompatibleGraph

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 142 · function

```
UEdGraph * BlueprintNodeTemplateCacheImpl::FindCompatibleGraph(UBlueprint * BlueprintOuter,UEdGraphNode * NodeObj,bool (* IsCompatibleFunc)(UEdGraph *))
```

AST · строки 142–167

```
144 Объявляет — UEdGraph* FoundGraph = nullptr;
146 Объявляет — TArray<UObject*> BlueprintChildObjs;
147 Вызывает GetObjectsWithOuter(BlueprintOuter, BlueprintChildObjs, EGetObjectsFlags::None, /*ExclusionFlags =*/ RF_NoFlags, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage)
149 Перебор — for (UObject* Child : BlueprintChildObjs)
151   Объявляет — UEdGraph* ChildGraph = Cast<UEdGraph>(Child);
152   Объявляет — bool bIsCompatible = (ChildGraph != nullptr) && IsCompatible(NodeObj, ChildGraph);
154   Если (bIsCompatible && (IsCompatibleFunc != nullptr))
156     Записывает в bIsCompatible значение IsCompatibleFunc(ChildGraph)
159   Если (bIsCompatible)
161     Записывает в FoundGraph значение ChildGraph
162     Выходит из ближайшего цикла или switch — break;
166 Возвращает FoundGraph
```

<a id="sym-1009858"></a>

## BlueprintNodeTemplateCacheImpl::MakeCompatibleBlueprint

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 170 · function

```
UBlueprint * BlueprintNodeTemplateCacheImpl::MakeCompatibleBlueprint(TSubclassOf<UBlueprint> BlueprintClass,UClass * ParentClass,TSubclassOf<UBlueprintGeneratedClass> GeneratedClassType)
```

AST · строки 170–202

```
172 Объявляет — EBlueprintType BlueprintType = BPTYPE_Normal;
174 Если (GeneratedClassType == nullptr)
176   Записывает в GeneratedClassType значение UBlueprintGeneratedClass::StaticClass()
179 Объявляет — UPackage* BlueprintOuter = GetTransientPackage();
180 Объявляет — const FString DesiredName = FString::Printf(TEXT("PROTO_BP_%s"), *BlueprintClass->GetName());
181 Объявляет — const FName BlueprintName = MakeUniqueObjectName(BlueprintOuter, BlueprintClass, FName(*DesiredName));
183 Записывает в BlueprintClass значение FBlueprintEditorUtils::FindFirstNativeClass(BlueprintClass)
184 Объявляет — UBlueprint* NewBlueprint = FKismetEditorUtilities::CreateBlueprint(ParentClass, BlueprintOuter, BlueprintName, BlueprintType, BlueprintClass, GeneratedClassType);
185 Вызывает NewBlueprint->SetFlags(RF_Transient)
187 Операция — ++MadeBlueprintCount
189 Объявляет — const float AproxBlueprintSize = static_cast<float>(ApproximateMemFootprint(NewBlueprint));
190 Объявляет — const float MadeBlueprintCountFloat = static_cast<float>(MadeBlueprintCount);
194 Записывает в AverageBlueprintSize значение static_cast<int32>( (AverageBlueprintSize * ((MadeBlueprintCountFloat - 1.0f) / MadeBlueprintCountFloat)) + (AproxBlueprintSize / MadeBlueprintCountFloat) + 0.5f )
201 Возвращает NewBlueprint
```

<a id="sym-1009859"></a>

## BlueprintNodeTemplateCacheImpl::AddGraph

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 205 · function

```
UEdGraph * BlueprintNodeTemplateCacheImpl::AddGraph(UBlueprint * BlueprintOuter,TSubclassOf<UEdGraphSchema> SchemaClass)
```

AST · строки 205–215

```
207 Объявляет — UClass* GraphClass = UEdGraph::StaticClass();
208 Объявляет — FName const GraphName = MakeUniqueObjectName(BlueprintOuter, GraphClass, FName(TEXT("TEMPLATE_NODE_OUTER")));
210 Объявляет — UEdGraph* NewGraph = NewObject<UEdGraph>(BlueprintOuter, GraphClass, GraphName, RF_Transient);
211 Записывает в NewGraph->Schema значение SchemaClass
213 Вызывает MarkGraphForTemplateUse(NewGraph)
214 Возвращает NewGraph
```

<a id="sym-1009860"></a>

## BlueprintNodeTemplateCacheImpl::MarkGraphForTemplateUse

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 218 · function

```
void BlueprintNodeTemplateCacheImpl::MarkGraphForTemplateUse(UEdGraph * NewGraph)
```

AST · строки 218–223

```
220 Объявляет — UPackage* TemplatePackage = NewGraph->GetPackage();
221 Объявляет — FMetaData& PackageMetadata = TemplatePackage->GetMetaData();
222 Вызывает PackageMetadata.SetValue(NewGraph, TemplateGraphMetaTag, TEXT("true"))
```

<a id="sym-1009861"></a>

## BlueprintNodeTemplateCacheImpl::IsTemplateOuter

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 226 · function

```
bool BlueprintNodeTemplateCacheImpl::IsTemplateOuter(UEdGraph * ParentGraph)
```

AST · строки 226–235

```
228 Если (ParentGraph && ParentGraph->HasAnyFlags(RF_Transactional))
230   Объявляет — UPackage* GraphPackage = ParentGraph->GetPackage();
231   Объявляет — FMetaData& PackageMetadata = GraphPackage->GetMetaData();
232   Возвращает PackageMetadata.HasValue(ParentGraph, TemplateGraphMetaTag)
234 Возвращает false
```

<a id="sym-1009862"></a>

## BlueprintNodeTemplateCacheImpl::GetCacheCapSize

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 238 · function

```
int32 BlueprintNodeTemplateCacheImpl::GetCacheCapSize()
```

AST · строки 238–243

```
240 Объявляет — const UBlueprintEditorSettings* BpSettings = GetDefault<UBlueprintEditorSettings>();
242 Возвращает (static_cast<int32>(BpSettings->NodeTemplateCacheCapMB) << 20)
```

<a id="sym-1009863"></a>

## BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 246 · function

```
int32 BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint(UObject const * Object)
```

AST · строки 246–258

```
248 Объявляет — TArray<UObject*> ChildObjs;
249 Вызывает GetObjectsWithOuter(Object, ChildObjs, EGetObjectsFlags::IncludeNestedObjects)
251 Объявляет — int32 ApproimateDataSize = sizeof(*Object);
252 Перебор — for (UObject* ChildObj : ChildObjs)
255   Обновляет ApproimateDataSize операцией += с sizeof(*ChildObj)
257 Возвращает ApproimateDataSize
```

<a id="sym-1009864"></a>

## FBlueprintNodeTemplateCache::FBlueprintNodeTemplateCache

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 265 · function

```
FBlueprintNodeTemplateCache::FBlueprintNodeTemplateCache()
```

AST · строки 265–275

```
266 Инициализирует — : ApproximateObjectMem(0)
268 Объявляет — using namespace BlueprintNodeTemplateCacheImpl;
270 Объявляет — UBlueprint* StandardBlueprint = MakeCompatibleBlueprint(UBlueprint::StaticClass(), AActor::StaticClass(), UBlueprintGeneratedClass::StaticClass());
271 Вызывает CacheBlueprintOuter(StandardBlueprint)
273 Объявляет — UBlueprint* AnimBlueprint = MakeCompatibleBlueprint(UAnimBlueprint::StaticClass(), UAnimInstance::StaticClass(), UAnimBlueprintGeneratedClass::StaticClass());
274 Вызывает CacheBlueprintOuter(AnimBlueprint)
```

<a id="sym-1009865"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 278 · function

```
UEdGraphNode * FBlueprintNodeTemplateCache::GetNodeTemplate(UBlueprintNodeSpawner const * NodeSpawner,UEdGraph * TargetGraph)
```

AST · строки 278–445

```
280 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintNodeTemplateCache::GetNodeTemplate)
282 Объявляет — using namespace BlueprintNodeTemplateCacheImpl;
284 Объявляет — bool bIsOverMemCap = false;
285 Объявляет — auto LogCacheFullMsg = [&bIsOverMemCap]() { if (!bIsOverMemCap) { static int32 LoggedCapSize = -1; int32 const CurrentCacheSize = GetCacheCapSize(); // log only once for each cap size change if (LoggedCapSize != CurrentCacheSize) { UE_LOGF(LogBlueprintNodeCache, Display, "The blueprint template-node cache is full. As a result, you may experience interactions which are slower than normal. To avoid this, increase the cache's cap in the blueprint editor prefences."); LoggedCapSize = CurrentCacheSize; } bIsOverMemCap = true; } };
302 Объявляет — UEdGraphNode* TemplateNode = nullptr;
303 Если (auto* FoundNode = NodeTemplateCache.Find(NodeSpawner))
305   Записывает в TemplateNode значение *FoundNode
307 Иначе
307   Если (NodeSpawner->NodeClass != nullptr)
309     Объявляет — UEdGraphNode* NodeCDO = NodeSpawner->NodeClass->GetDefaultObject<UEdGraphNode>();
310     Вызывает check(NodeCDO != nullptr)
312     Объявляет — UBlueprint* TargetBlueprint = nullptr;
313     Объявляет — TSubclassOf<UBlueprint> BlueprintClass;
315     Объявляет — bool const bHasTargetGraph = (TargetGraph != nullptr);
316     Если (bHasTargetGraph)
322       Записывает в TargetBlueprint значение FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph)
323       Вызывает check(TargetBlueprint != nullptr)
324       Записывает в BlueprintClass значение TargetBlueprint->GetClass()
328       Объявляет — auto IsCompatibleUserGraph = [](UEdGraph* Graph)->bool { return !Graph->HasAnyFlags(RF_Transient); };
333       Записывает в TargetGraph значение FindCompatibleGraph(TargetBlueprint, NodeCDO, IsCompatibleUserGraph)
334       Вызывает check(TargetGraph != nullptr)
337     Объявляет — UBlueprint* CompatibleBlueprint = nullptr;
338     Объявляет — UEdGraph* CompatibleOuter = nullptr;
340     Перебор — for (UBlueprint* Blueprint : TemplateOuters)
342       Записывает в CompatibleOuter значение FindCompatibleGraph(Blueprint, NodeCDO)
343       Если (CompatibleOuter != nullptr)
345         Вызывает MarkGraphForTemplateUse(CompatibleOuter)
348       Если (CompatibleOuter != nullptr)
350         Записывает в CompatibleBlueprint значение Blueprint
351         Выходит из ближайшего цикла или switch — break;
353       Иначе
353         Если ((BlueprintClass != nullptr) && Blueprint->GetClass()->IsChildOf(BlueprintClass))
355           Записывает в CompatibleBlueprint значение Blueprint
368     Записывает в ActiveMemFootprint значение GetEstimateCacheSize()
370     Объявляет — int32 const CacheCapSize = GetCacheCapSize();
371     Если (ActiveMemFootprint > CacheCapSize)
373       Вызывает LogCacheFullMsg()
380     Если (bHasTargetGraph)
382       Если (CompatibleBlueprint == nullptr)
387         Если (!bIsOverMemCap && ((AverageBlueprintSize == 0) || (ActiveMemFootprint + AverageBlueprintSize <= CacheCapSize)))
390           Объявляет — TSubclassOf<UBlueprintGeneratedClass> GeneratedClassType = UBlueprintGeneratedClass::StaticClass();
391           Если (TargetBlueprint->GeneratedClass != nullptr)
393             Записывает в GeneratedClassType значение TargetBlueprint->GeneratedClass->GetClass()
396           Объявляет — UClass* ParentClass = TargetBlueprint->ParentClass != nullptr ? TargetBlueprint->ParentClass.Get() : UObject::StaticClass();
397           Записывает в CompatibleBlueprint значение MakeCompatibleBlueprint(BlueprintClass, ParentClass, GeneratedClassType)
398           Если (!CacheBlueprintOuter(CompatibleBlueprint))
400             Вызывает LogCacheFullMsg()
404           Записывает в CompatibleOuter значение FindCompatibleGraph(CompatibleBlueprint, NodeCDO)
405           Если (CompatibleOuter != nullptr)
407             Вызывает MarkGraphForTemplateUse(CompatibleOuter)
410         Иначе
412           Записывает в CompatibleBlueprint значение TargetBlueprint
413           Записывает в CompatibleOuter значение FindCompatibleGraph(TargetBlueprint, NodeCDO, &BlueprintNodeTemplateCacheImpl::IsTemplateOuter)
415           Вызывает LogCacheFullMsg()
419       Если (CompatibleOuter == nullptr)
421         Записывает в CompatibleOuter значение AddGraph(CompatibleBlueprint, TargetGraph->Schema)
422         Вызывает ensureMsgf( CompatibleOuter->Schema != nullptr, TEXT("Invalid schema for template graph (from '%s :: %s')."), *TargetBlueprint->GetName(), *TargetGraph->GetName() )
425         Если (CompatibleBlueprint != TargetBlueprint)
427           Объявляет — int32 const ApproxGraphSize = ApproximateMemFootprint(CompatibleOuter);
428           Обновляет ActiveMemFootprint операцией += с ApproxGraphSize
429           Обновляет ApproximateObjectMem операцией += с ApproxGraphSize
434     Если (CompatibleOuter != nullptr)
436       Записывает в TemplateNode значение NodeSpawner->Invoke(CompatibleOuter, IBlueprintNodeBinder::FBindingSet(), FVector2D::ZeroVector)
437       Если (!bIsOverMemCap && !CacheTemplateNode(NodeSpawner, TemplateNode))
439         Вызывает LogCacheFullMsg()
444 Возвращает TemplateNode
```

<a id="sym-1009866"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate::__anoneda7a6f70102

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 286 · function

```
FBlueprintNodeTemplateCache::GetNodeTemplate::__anoneda7a6f70102()
```

Лямбда AST · строки 286–299

```
285 Захват лямбды — [&bIsOverMemCap]
287 Если (!bIsOverMemCap)
289   Объявляет — static int32 LoggedCapSize = -1;
290   Объявляет — int32 const CurrentCacheSize = GetCacheCapSize();
292   Если (LoggedCapSize != CurrentCacheSize)
294     Вызывает UE_LOGF(LogBlueprintNodeCache, Display, "The blueprint template-node cache is full. As a result, you may experience interactions which are slower than normal. To avoid this, increase the cache's cap in the blueprint editor prefences.")
295     Записывает в LoggedCapSize значение CurrentCacheSize
297   Записывает в bIsOverMemCap значение true
```

<a id="sym-1009867"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate::__anoneda7a6f70202

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 329 · function

```
bool FBlueprintNodeTemplateCache::GetNodeTemplate::__anoneda7a6f70202(UEdGraph* Graph)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — []
330 Возвращает !Graph->HasAnyFlags(RF_Transient)
```

<a id="sym-1009868"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 448 · function

```
UEdGraphNode * FBlueprintNodeTemplateCache::GetNodeTemplate(UBlueprintNodeSpawner const * NodeSpawner,ENoInit) const
```

AST · строки 448–456

```
450 Объявляет — UEdGraphNode* TemplateNode = nullptr;
451 Если (auto* FoundNode = NodeTemplateCache.Find(NodeSpawner))
453   Возвращает *FoundNode
455 Возвращает nullptr
```

<a id="sym-1009869"></a>

## FBlueprintNodeTemplateCache::ClearCachedTemplate

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 459 · function

```
void FBlueprintNodeTemplateCache::ClearCachedTemplate(UBlueprintNodeSpawner const * NodeSpawner)
```

Передаёт управление NodeTemplateCache.Remove с аргументами NodeSpawner. Сам вызов записан как отдельная инструкция.

AST · строки 459–463

```
461 Вызывает NodeTemplateCache.Remove(NodeSpawner)
```

<a id="sym-1009870"></a>

## FBlueprintNodeTemplateCache::GetEstimateCacheSize

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 466 · function

```
int64 FBlueprintNodeTemplateCache::GetEstimateCacheSize() const
```

AST · строки 466–474

```
468 Объявляет — int64 TotalEstimatedSize = ApproximateObjectMem;
469 Обновляет TotalEstimatedSize операцией += с TemplateOuters.GetAllocatedSize()
470 Обновляет TotalEstimatedSize операцией += с NodeTemplateCache.GetAllocatedSize()
471 Обновляет TotalEstimatedSize операцией += с sizeof(*this)
473 Возвращает TotalEstimatedSize
```

<a id="sym-1009871"></a>

## FBlueprintNodeTemplateCache::RecalculateCacheSize

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 477 · function

```
int64 FBlueprintNodeTemplateCache::RecalculateCacheSize()
```

AST · строки 477–487

```
479 Записывает в ApproximateObjectMem значение 0
480 Перебор — for (UBlueprint* Blueprint : TemplateOuters)
484   Обновляет ApproximateObjectMem операцией += с BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint(Blueprint)
486 Возвращает ApproximateObjectMem
```

<a id="sym-1009872"></a>

## FBlueprintNodeTemplateCache::IsTemplateOuter

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 490 · function

```
bool FBlueprintNodeTemplateCache::IsTemplateOuter(UEdGraph * ParentGraph)
```

Возвращает результат BlueprintNodeTemplateCacheImpl::IsTemplateOuter с аргументами ParentGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает BlueprintNodeTemplateCacheImpl::IsTemplateOuter(ParentGraph)
```

<a id="sym-1009873"></a>

## FBlueprintNodeTemplateCache::AddReferencedObjects

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 496 · function

```
void FBlueprintNodeTemplateCache::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 496–503

```
498 Перебор — for (auto& TemplateEntry : NodeTemplateCache)
500   Вызывает Collector.AddReferencedObject(TemplateEntry.Value)
502 Вызывает Collector.AddReferencedObjects(TemplateOuters)
```

<a id="sym-1009874"></a>

## FBlueprintNodeTemplateCache::GetReferencerName

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 505 · function

```
FString FBlueprintNodeTemplateCache::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlueprintNodeTemplateCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает TEXT("FBlueprintNodeTemplateCache")
```

<a id="sym-1009875"></a>

## FBlueprintNodeTemplateCache::CacheBlueprintOuter

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 511 · function

```
bool FBlueprintNodeTemplateCache::CacheBlueprintOuter(UBlueprint * Blueprint)
```

AST · строки 511–526

```
513 Объявляет — using namespace BlueprintNodeTemplateCacheImpl;
514 Объявляет — int32 const ApproxBlueprintSize = ApproximateMemFootprint(Blueprint);
516 Если (ActiveMemFootprint + ApproxBlueprintSize > GetCacheCapSize())
518   Возвращает false
520 Иначе
522   Обновляет ApproximateObjectMem операцией += с ApproxBlueprintSize
523   Вызывает TemplateOuters.Add(Blueprint)
524   Возвращает true
```

<a id="sym-1009876"></a>

## FBlueprintNodeTemplateCache::CacheTemplateNode

Source/Editor/BlueprintGraph/Private/BlueprintNodeTemplateCache.cpp, строка 529 · function

```
bool FBlueprintNodeTemplateCache::CacheTemplateNode(UBlueprintNodeSpawner const * NodeSpawner,UEdGraphNode * NewNode)
```

AST · строки 529–549

```
531 Объявляет — using namespace BlueprintNodeTemplateCacheImpl;
533 Если (NewNode == nullptr)
535   Возвращает true
538 Объявляет — int32 const ApproxNodeSize = BlueprintNodeTemplateCacheImpl::ApproximateMemFootprint(NewNode);
539 Если (ActiveMemFootprint + ApproxNodeSize > GetCacheCapSize())
541   Возвращает false
543 Иначе
545   Обновляет ApproximateObjectMem операцией += с ApproxNodeSize
546   Вызывает NodeTemplateCache.Add(NodeSpawner, NewNode)
547   Возвращает true
```

<a id="sym-1009877"></a>

## TypePromotionImpl::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 30 · prototype

```
TypePromotionImpl::UE_MT_DECLARE_RW_ACCESS_DETECTOR(InstanceAccessProtector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-1009878"></a>

## FTypePromotion::Get

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 54 · function

```
FTypePromotion & FTypePromotion::Get()
```

Границы Ctags · строки 54–62

```
56 Если (Instance == nullptr)
58   Вызывает UE_MT_SCOPED_WRITE_ACCESS(TypePromotionImpl::InstanceAccessProtector)
59   Записывает в Instance значение new FTypePromotion()
61 Возвращает *Instance
```

<a id="sym-1009879"></a>

## FTypePromotion::Shutdown

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 64 · function

```
void FTypePromotion::Shutdown()
```

AST · строки 64–72

```
66 Если (Instance)
68   Вызывает UE_MT_SCOPED_WRITE_ACCESS(TypePromotionImpl::InstanceAccessProtector)
69   Операция — delete Instance
70   Записывает в Instance значение nullptr
```

<a id="sym-1009880"></a>

## FTypePromotion::FTypePromotion

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 74 · function

```
FTypePromotion::FTypePromotion()
```

AST · строки 74–78

```
75 Инициализирует — : PromotionTable(CreatePromotionTable())
77 Вызывает CreateOpTable()
```

<a id="sym-1009881"></a>

## FTypePromotion::~FTypePromotion

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 80 · function

```
FTypePromotion::~FTypePromotion()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1009882"></a>

## FTypePromotion::CreatePromotionTable

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 84 · function

```
TMap<FName,TArray<FName>> FTypePromotion::CreatePromotionTable()
```

AST · строки 84–94

```
86 Возвращает { // Type_X... Can be promoted to... { UEdGraphSchema_K2::PC_Int, { UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Int64 } }, { UEdGraphSchema_K2::PC_Byte, { UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Int, UEdGraphSchema_K2::PC_Int64 } }, { UEdGraphSchema_K2::PC_Real, { UEdGraphSchema_K2::PC_Int64 } }, { UEdGraphSchema_K2::PC_Wildcard, { UEdGraphSchema_K2::PC_Int, UEdGraphSchema_K2::PC_Int64, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Byte, UEdGraphSchema_K2::PC_Boolean } }, }
```

<a id="sym-1009883"></a>

## FTypePromotion::GetPrimitivePromotionTable

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 96 · function

```
const TMap<FName,TArray<FName>> * const FTypePromotion::GetPrimitivePromotionTable()
```

AST · строки 96–104

```
98 Если (Instance)
100   Возвращает &Instance->PromotionTable
103 Возвращает nullptr
```

<a id="sym-1009884"></a>

## FTypePromotion::GetAvailablePrimitivePromotions

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 106 · function

```
const TArray<FName> * FTypePromotion::GetAvailablePrimitivePromotions(const FEdGraphPinType & Type)
```

AST · строки 106–111

```
108 Объявляет — const TMap<FName, TArray<FName>>* PromoTable = GetPrimitivePromotionTable();
110 Возвращает PromoTable->Find(Type.PinCategory)
```

<a id="sym-1009885"></a>

## FTypePromotion::IsValidPromotion

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 113 · function

```
bool FTypePromotion::IsValidPromotion(const FEdGraphPinType & A,const FEdGraphPinType & B)
```

AST · строки 113–135

```
117 Если (A.PinCategory == UEdGraphSchema_K2::PC_Struct || B.PinCategory == UEdGraphSchema_K2::PC_Struct)
119   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
121   Объявляет — const TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> Res = K2Schema->SearchForAutocastFunction(A, B);
123   Объявляет — const UFunction* AutoFunc = Res.IsSet() ? Res->FunctionOwner->FindFunctionByName(Res->TargetFunction) : nullptr;
129   Возвращает AutoFunc != nullptr && !AutoFunc->HasMetaData(FBlueprintMetadata::MD_IgnoreTypePromotion)
131 Иначе
133   Возвращает FTypePromotion::GetHigherType(A, B) == ETypeComparisonResult::TypeBHigher
```

<a id="sym-1009886"></a>

## FTypePromotion::HasStructConversion

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 137 · function

```
bool FTypePromotion::HasStructConversion(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin)
```

AST · строки 137–165

```
139 Вызывает check(InputPin)
140 Вызывает check(OutputPin)
142 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
145 Объявляет — const TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> AutoCastRes = K2Schema->SearchForAutocastFunction(OutputPin->PinType, InputPin->PinType);
146 Объявляет — const UFunction* AutoFunc = AutoCastRes.IsSet() ? AutoCastRes->FunctionOwner->FindFunctionByName(AutoCastRes->TargetFunction) : nullptr;
152 Объявляет — const bool bCanAutocast = AutoFunc && !AutoFunc->HasMetaData(FBlueprintMetadata::MD_IgnoreTypePromotion);
154 Если (bCanAutocast)
156   Возвращает true
161 Объявляет — const bool bCanAutoConvert = K2Schema->FindSpecializedConversionNode(OutputPin->PinType, *InputPin, false).IsSet();
164 Возвращает bCanAutoConvert
```

<a id="sym-1009887"></a>

## FTypePromotion::GetHigherType

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 167 · function

```
FTypePromotion::ETypeComparisonResult FTypePromotion::GetHigherType(const FEdGraphPinType & A,const FEdGraphPinType & B)
```

AST · строки 167–170

```
169 Возвращает FTypePromotion::Get().GetHigherType_Internal(A, B)
```

<a id="sym-1009888"></a>

## FTypePromotion::GetHigherType_Internal

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 172 · function

```
FTypePromotion::ETypeComparisonResult FTypePromotion::GetHigherType_Internal(const FEdGraphPinType & A,const FEdGraphPinType & B) const
```

AST · строки 172–210

```
174 Если (A == B)
176   Возвращает ETypeComparisonResult::TypesEqual
179 Иначе
179   Если (PromotionTable.Contains(A.PinCategory) && PromotionTable[A.PinCategory].Contains(B.PinCategory))
181     Возвращает ETypeComparisonResult::TypeBHigher
184   Иначе
184     Если (PromotionTable.Contains(B.PinCategory) && PromotionTable[B.PinCategory].Contains(A.PinCategory))
186       Возвращает ETypeComparisonResult::TypeAHigher
189     Иначе
189       Если (A.PinCategory == NAME_None && B.PinCategory != NAME_None)
191         Возвращает ETypeComparisonResult::TypeBHigher
193       Иначе
193         Если (B.PinCategory == NAME_None && A.PinCategory != NAME_None)
195           Возвращает ETypeComparisonResult::TypeAHigher
198         Иначе
198           Если (A.PinCategory == UEdGraphSchema_K2::PC_Struct && B.PinCategory != UEdGraphSchema_K2::PC_Struct)
200             Возвращает ETypeComparisonResult::TypeAHigher
203           Иначе
203             Если (A.PinCategory != UEdGraphSchema_K2::PC_Struct && B.PinCategory == UEdGraphSchema_K2::PC_Struct)
205               Возвращает ETypeComparisonResult::TypeBHigher
209 Возвращает ETypeComparisonResult::InvalidComparison
```

<a id="sym-1009889"></a>

## FTypePromotion::IsFunctionPromotionReady

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 212 · function

```
bool FTypePromotion::IsFunctionPromotionReady(const UFunction * const FuncToConsider)
```

AST · строки 212–215

```
214 Возвращает FTypePromotion::Get().IsFunctionPromotionReady_Internal(FuncToConsider)
```

<a id="sym-1009890"></a>

## FTypePromotion::IsFunctionPromotionReady_Internal

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 217 · function

```
bool FTypePromotion::IsFunctionPromotionReady_Internal(const UFunction * const FuncToConsider) const
```

AST · строки 217–228

```
219 Объявляет — const FName FuncOpName = GetOpNameFromFunction(FuncToConsider);
221 Объявляет — FScopeLock ScopeLock(&Lock);
222 Если (const FFunctionsList* FuncList = OperatorTable.Find(FuncOpName))
224   Возвращает FuncList->Contains(FuncToConsider)
227 Возвращает false
```

<a id="sym-1009891"></a>

## FTypePromotion::GetPromotedType

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 230 · function

```
FEdGraphPinType FTypePromotion::GetPromotedType(const TArray<UEdGraphPin * > & WildcardPins)
```

AST · строки 230–233

```
232 Возвращает FTypePromotion::Get().GetPromotedType_Internal(WildcardPins)
```

<a id="sym-1009892"></a>

## FTypePromotion::GetPromotedType_Internal

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 235 · function

```
FEdGraphPinType FTypePromotion::GetPromotedType_Internal(const TArray<UEdGraphPin * > & WildcardPins) const
```

AST · строки 235–258

```
238 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotionTable::GetPromotedType)
240 Объявляет — FEdGraphPinType HighestPinType = FEdGraphPinType();
242 Перебор — for (const UEdGraphPin* CurPin : WildcardPins)
244   Если (CurPin)
246     Объявляет — ETypeComparisonResult Res = GetHigherType(/* A */ HighestPinType, /* B */ CurPin->PinType);
249     Выбор ветви — switch(Res)
251       Ветка ETypeComparisonResult::TypeBHigher
252         Записывает в HighestPinType значение CurPin->PinType
253         Выходит из ближайшего цикла или switch — break;
257 Возвращает HighestPinType
```

<a id="sym-1009893"></a>

## FTypePromotion::FindBestMatchingFunc

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 260 · function

```
UFunction * FTypePromotion::FindBestMatchingFunc(FName Operation,const TArray<UEdGraphPin * > & PinsToConsider)
```

AST · строки 260–263

```
262 Возвращает FTypePromotion::Get().FindBestMatchingFunc_Internal(Operation, PinsToConsider)
```

<a id="sym-1009894"></a>

## PropertyCompatibleWithPin

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 265 · function

```
bool PropertyCompatibleWithPin(const FProperty * Param,FEdGraphPinType const & TypeToMatch)
```

AST · строки 265–279

```
267 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
269 Объявляет — FEdGraphPinType ParamType;
270 Если (Schema->ConvertPropertyToPinType(Param, /* out */ ParamType))
272   Если (Schema->ArePinTypesCompatible(TypeToMatch, ParamType) && FTypePromotion::GetHigherType(TypeToMatch, ParamType) != FTypePromotion::ETypeComparisonResult::InvalidComparison)
275     Возвращает true
278 Возвращает false
```

<a id="sym-1009895"></a>

## FTypePromotion::FindBestMatchingFunc_Internal

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 281 · function

```
UFunction * FTypePromotion::FindBestMatchingFunc_Internal(FName Operation,const TArray<UEdGraphPin * > & PinsToConsider)
```

AST · строки 281–396

```
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotionTable::FindBestMatchingFunc_Internal)
285 Объявляет — FScopeLock ScopeLock(&Lock);
287 Объявляет — const FFunctionsList* FuncList = OperatorTable.Find(Operation);
288 Если (!FuncList)
290   Возвращает nullptr
294 Объявляет — UFunction* BestFunc = nullptr;
295 Объявляет — FEdGraphPinType BestFuncLowestInputType;
296 Объявляет — FEdGraphPinType BestFuncOutputType;
297 Объявляет — int32 BestScore = -1;
299 Объявляет — const bool bIsSinglePin = PinsToConsider.Num() == 1;
300 Объявляет — const bool bIsComparisonOp = GetComparisonOpNames().Contains(Operation);
301 Объявляет — const bool bHasStruct = PinsToConsider.ContainsByPredicate([](const UEdGraphPin* Pin) { return Pin && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct; });
303 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
307 Объявляет — TSet<const UEdGraphPin*> CheckedPins;
309 Перебор — for (UFunction* Func : *FuncList)
311   Объявляет — int32 FuncScore = -1;
312   Вызывает CheckedPins.Reset()
313   Объявляет — bool bIsInvalidMatch = false;
317   Объявляет — FEdGraphPinType CurFuncHighestInputType;
318   Объявляет — FEdGraphPinType CurFuncOutputType;
321   Цикл — for (TFieldIterator<FProperty> PropIt(Func); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
323     Объявляет — const FProperty* Param = *PropIt;
324     Объявляет — FEdGraphPinType ParamType;
325     Если (Schema->ConvertPropertyToPinType(Param, /* out */ ParamType))
328       Если (ParamType.PinCategory == UEdGraphSchema_K2::PC_Struct && !bHasStruct)
330         Записывает в bIsInvalidMatch значение true
331         Выходит из ближайшего цикла или switch — break;
334       Перебор — for (const UEdGraphPin* Pin : PinsToConsider)
338         Объявляет — const bool bObjectTypesMatch = ParamType.PinCategory == UEdGraphSchema_K2::PC_Object && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object;
339         Объявляет — const bool bClassTypesMatch = ParamType.PinCategory == UEdGraphSchema_K2::PC_Class && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class;
342         Если ((!CheckedPins.Contains(Pin) || bIsSinglePin) && (bObjectTypesMatch || bClassTypesMatch || Schema->ArePinTypesCompatible(Pin->PinType, ParamType)))
346           Если (bIsSinglePin || bIsComparisonOp || (Param->HasAnyPropertyFlags(CPF_ReturnParm) && Pin->Direction == EGPD_Output) || (!Param->HasAnyPropertyFlags(CPF_ReturnParm) && Pin->Direction == EGPD_Input))
350             Операция — ++FuncScore
351             Вызывает CheckedPins.Add(Pin)
354           Выходит из ближайшего цикла или switch — break;
359       Если (Param->HasAnyPropertyFlags(CPF_ReturnParm))
361         Записывает в CurFuncOutputType значение ParamType
363       Иначе
363         Если (CurFuncHighestInputType.PinCategory == NAME_None || FTypePromotion::GetHigherType(ParamType, CurFuncHighestInputType) == ETypeComparisonResult::TypeBHigher)
365           Записывает в CurFuncHighestInputType значение ParamType
371   Объявляет — ETypeComparisonResult InputCompareRes = BestFuncLowestInputType.PinCategory != NAME_None ? FTypePromotion::GetHigherType(CurFuncHighestInputType, BestFuncLowestInputType) : ETypeComparisonResult::InvalidComparison;
372   Объявляет — ETypeComparisonResult OutputCompareRes = BestFuncOutputType.PinCategory != NAME_None ? FTypePromotion::GetHigherType(CurFuncOutputType, BestFuncOutputType) : ETypeComparisonResult::InvalidComparison;
375   Объявляет — const bool bHasInputOutputPreference = InputCompareRes != ETypeComparisonResult::TypeBHigher && OutputCompareRes != ETypeComparisonResult::TypeAHigher;
380   Объявляет — const bool bScoresEqualAndPreferred = FuncScore == BestScore && FuncScore != -1 && (bIsComparisonOp || bIsSinglePin || (InputCompareRes == ETypeComparisonResult::TypeAHigher || OutputCompareRes == ETypeComparisonResult::TypeAHigher));
387   Если (!bIsInvalidMatch && (bScoresEqualAndPreferred || (FuncScore > BestScore && (bHasInputOutputPreference || bIsComparisonOp))))
389     Записывает в BestScore значение FuncScore
390     Записывает в BestFuncLowestInputType значение CurFuncHighestInputType
391     Записывает в BestFuncOutputType значение CurFuncOutputType
392     Записывает в BestFunc значение Func
395 Возвращает BestFunc
```

<a id="sym-1009896"></a>

## FTypePromotion::FindBestMatchingFunc_Internal::__anon9beb628a0102

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 301 · function

```
FTypePromotion::FindBestMatchingFunc_Internal::__anon9beb628a0102(const UEdGraphPin* Pin)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — []
301 Возвращает Pin && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct
```

<a id="sym-1009897"></a>

## FTypePromotion::GetAllFuncsForOp

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 398 · function

```
void FTypePromotion::GetAllFuncsForOp(FName Operation,TArray<UFunction * > & OutFuncs)
```

AST · строки 398–401

```
400 Возвращает FTypePromotion::Get().GetAllFuncsForOp_Internal(Operation, OutFuncs)
```

<a id="sym-1009898"></a>

## FTypePromotion::GetAllOpNames

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 403 · function

```
const TSet<FName> & FTypePromotion::GetAllOpNames()
```

Границы Ctags · строки 403–420

```
405 Объявляет — static const TSet<FName> OpsArray = { OperatorNames::Add, OperatorNames::Multiply, OperatorNames::Subtract, OperatorNames::Divide, OperatorNames::Greater, OperatorNames::GreaterEq, OperatorNames::Less, OperatorNames::LessEq, OperatorNames::NotEq, OperatorNames::Equal };
419 Возвращает OpsArray
```

<a id="sym-1009899"></a>

## FTypePromotion::GetComparisonOpNames

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 422 · function

```
const TSet<FName> & FTypePromotion::GetComparisonOpNames()
```

Границы Ctags · строки 422–434

```
424 Объявляет — static const TSet<FName> ComparisonOps = { OperatorNames::Greater, OperatorNames::GreaterEq, OperatorNames::Less, OperatorNames::LessEq, OperatorNames::NotEq, OperatorNames::Equal };
433 Возвращает ComparisonOps
```

<a id="sym-1009900"></a>

## FTypePromotion::GetKeywordsForOperator

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 436 · function

```
const FText & FTypePromotion::GetKeywordsForOperator(const FName Operator)
```

Границы Ctags · строки 436–454

```
438 Объявляет — static const TMap<FName, FText> OpKeywords = { { OperatorNames::Add, LOCTEXT("AddKeywords", "+ add plus") }, { OperatorNames::Multiply, LOCTEXT("MultiplyKeywords", "* multiply") }, { OperatorNames::Subtract, LOCTEXT("SubtractKeywords", "- subtract minus") }, { OperatorNames::Divide, LOCTEXT("DivideKeywords", "/ divide division") }, { OperatorNames::Greater, LOCTEXT("GreaterKeywords", "> greater") }, { OperatorNames::GreaterEq, LOCTEXT("GreaterEqKeywords", ">= greater") }, { OperatorNames::Less, LOCTEXT("LessKeywords", "< less") }, { OperatorNames::LessEq, LOCTEXT("LessEqKeywords", "<= less") }, { OperatorNames::NotEq, LOCTEXT("NotEqKeywords", "!= not equal") }, { OperatorNames::Equal, LOCTEXT("EqualKeywords", "== equal") }, { OperatorNames::NoOp, FText() }, };
452 Объявляет — const FText* Keywords = OpKeywords.Find(Operator);
453 Возвращает Keywords ? *Keywords : OpKeywords[OperatorNames::NoOp]
```

<a id="sym-1009901"></a>

## FTypePromotion::GetUserFacingOperatorName

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 456 · function

```
const FText & FTypePromotion::GetUserFacingOperatorName(const FName Operator)
```

Границы Ctags · строки 456–476

```
458 Объявляет — static const TMap<FName, FText> OperatorDisplayNames = { { OperatorNames::Add, LOCTEXT("AddDisplayName", "Add") }, { OperatorNames::Multiply, LOCTEXT("MultiplyDisplayName", "Multiply") }, { OperatorNames::Subtract, LOCTEXT("SubtractDisplayName", "Subtract") }, { OperatorNames::Divide, LOCTEXT("DivideDisplayName", "Divide") }, { OperatorNames::Greater, LOCTEXT("GreaterDisplayName", "Greater ( > )") }, { OperatorNames::GreaterEq, LOCTEXT("GreaterEqDisplayName", "Greater Equal ( >= )") }, { OperatorNames::Less, LOCTEXT("LessDisplayName", "Less ( < )") }, { OperatorNames::LessEq, LOCTEXT("LessEqDisplayName", "Less Equal ( <= )") }, { OperatorNames::NotEq, LOCTEXT("NotEqDisplayName", "Not Equal ( != )") }, { OperatorNames::Equal, LOCTEXT("EqualDisplayName", "Equal ( == )") }, { OperatorNames::NoOp, FText() }, };
474 Объявляет — const FText* Keywords = OperatorDisplayNames.Find(Operator);
475 Возвращает Keywords ? *Keywords : OperatorDisplayNames[OperatorNames::NoOp]
```

<a id="sym-1009902"></a>

## FTypePromotion::IsComparisonFunc

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 478 · function

```
bool FTypePromotion::IsComparisonFunc(UFunction const * const Func)
```

AST · строки 478–481

```
480 Возвращает Func && GetComparisonOpNames().Contains(GetOpNameFromFunction(Func))
```

<a id="sym-1009903"></a>

## FTypePromotion::IsComparisonOpName

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 483 · function

```
bool FTypePromotion::IsComparisonOpName(const FName OpName)
```

AST · строки 483–486

```
485 Возвращает GetComparisonOpNames().Contains(OpName)
```

<a id="sym-1009904"></a>

## FTypePromotion::GetAllFuncsForOp_Internal

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 488 · function

```
void FTypePromotion::GetAllFuncsForOp_Internal(FName Operation,TArray<UFunction * > & OutFuncs)
```

AST · строки 488–494

```
490 Вызывает OutFuncs.Empty()
492 Объявляет — FScopeLock ScopeLock(&Lock);
493 Вызывает OutFuncs.Append(OperatorTable[Operation])
```

<a id="sym-1009905"></a>

## FTypePromotion::GetOpNameFromFunction

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 496 · function

```
FName FTypePromotion::GetOpNameFromFunction(UFunction const * const Func)
```

AST · строки 496–517

```
498 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotion::GetOpNameFromFunction)
499 Если (!Func)
501   Возвращает OperatorNames::NoOp
504 Объявляет — TStringBuilder<256> FuncName;
505 Вызывает Func->GetFName().ToString(FuncName)
506 Объявляет — TStringView FuncNameView = FuncName.ToView();
508 Объявляет — int32 Index = FuncNameView.Find(TEXT("_"));
510 Объявляет — FName FuncNameChopped(FuncNameView.Mid(0, Index));
511 Если (GetAllOpNames().Contains(FuncNameChopped))
513   Возвращает FuncNameChopped
516 Возвращает OperatorNames::NoOp
```

<a id="sym-1009906"></a>

## FTypePromotion::CreateOpTable

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 519 · function

```
void FTypePromotion::CreateOpTable()
```

AST · строки 519–559

```
521 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotion::CreateOpTable)
522 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
524 Объявляет — FCriticalSection NewOperatorTableLock;
525 Объявляет — TMap<FName, FFunctionsList> NewOperatorTable;
527 Объявляет — TArray<UClass*> Libraries;
528 Вызывает GetDerivedClasses(UBlueprintFunctionLibrary::StaticClass(), Libraries)
529 Вызывает ParallelFor(Libraries.Num(), [this, &Schema, &NewOperatorTable, &NewOperatorTableLock, &Libraries](int32 Index) { UClass* Library = Libraries[Index]; // Ignore abstract libraries/classes if (!Library || Library->HasAnyClassFlags(CLASS_Abstract)) { return; } for (UFunction* Function : TFieldRange<UFunction>(Library, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated)) { if (!IsPromotableFunction(Function)) { continue; } FEdGraphPinType FuncPinType; FName OpName = GetOpNameFromFunction(Function); if (OpName != OperatorNames::NoOp && Schema->ConvertPropertyToPinType(Function->GetReturnProperty(), /* out */ FuncPinType)) { FScopeLock ScopeLock(&NewOperatorTableLock); NewOperatorTable.FindOrAdd(OpName).Add(Function); } } })
557 Объявляет — FScopeLock ScopeLock(&Lock);
558 Записывает в OperatorTable значение MoveTemp(NewOperatorTable)
```

<a id="sym-1009907"></a>

## FTypePromotion::CreateOpTable::__anon9beb628a0202

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 531 · function

```
FTypePromotion::CreateOpTable::__anon9beb628a0202(int32 Index)
```

Лямбда AST · строки 531–555

```
530 Захват лямбды — [this, &Schema, &NewOperatorTable, &NewOperatorTableLock, &Libraries]
532 Объявляет — UClass* Library = Libraries[Index];
534 Если (!Library || Library->HasAnyClassFlags(CLASS_Abstract))
536   Завершает вызов без значения
539 Перебор — for (UFunction* Function : TFieldRange<UFunction>(Library, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated))
541   Если (!IsPromotableFunction(Function))
543     Переходит к следующей итерации — continue;
546   Объявляет — FEdGraphPinType FuncPinType;
547   Объявляет — FName OpName = GetOpNameFromFunction(Function);
549   Если (OpName != OperatorNames::NoOp && Schema->ConvertPropertyToPinType(Function->GetReturnProperty(), /* out */ FuncPinType))
551     Объявляет — FScopeLock ScopeLock(&NewOperatorTableLock);
552     Вызывает NewOperatorTable.FindOrAdd(OpName).Add(Function)
```

<a id="sym-1009908"></a>

## FTypePromotion::AddOpFunction

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 561 · function

```
void FTypePromotion::AddOpFunction(FName OpName,UFunction * Function)
```

AST · строки 561–565

```
563 Объявляет — FScopeLock ScopeLock(&Lock);
564 Вызывает OperatorTable.FindOrAdd(OpName).Add(Function)
```

<a id="sym-1009909"></a>

## IsPinTypeDeniedForTypePromotion

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 567 · function

```
bool IsPinTypeDeniedForTypePromotion(const UFunction * Function)
```

AST · строки 567–589

```
569 Объявляет — const TSet<FName>& DenyList = GetDefault<UBlueprintEditorSettings>()->TypePromotionPinDenyList;
571 Вызывает check(Function)
572 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
575 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
577   Объявляет — const FProperty* Param = *PropIt;
578   Объявляет — FEdGraphPinType ParamType;
579   Если (Schema->ConvertPropertyToPinType(Param, /* out */ ParamType))
581     Если (DenyList.Contains(ParamType.PinCategory))
583       Возвращает true
588 Возвращает false
```

<a id="sym-1009910"></a>

## FTypePromotion::IsPromotableFunction

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 591 · function

```
bool FTypePromotion::IsPromotableFunction(const UFunction * Function)
```

AST · строки 591–605

```
593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotion::IsPromotableFunction)
597 Объявляет — FName OpName = GetOpNameFromFunction(Function);
598 Возвращает Function && Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->GetReturnProperty() && OpName != OperatorNames::NoOp && !IsPinTypeDeniedForTypePromotion(Function) && // Users can deny specific functions from being considered for type promotion !Function->HasMetaData(FBlueprintMetadata::MD_IgnoreTypePromotion)
```

<a id="sym-1009911"></a>

## FTypePromotion::IsOperatorSpawnerRegistered

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 607 · function

```
bool FTypePromotion::IsOperatorSpawnerRegistered(UFunction const * const Func)
```

AST · строки 607–610

```
609 Возвращает FTypePromotion::GetOperatorSpawner(FTypePromotion::GetOpNameFromFunction(Func)) != nullptr
```

<a id="sym-1009912"></a>

## FTypePromotion::RegisterOperatorSpawner

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 612 · function

```
void FTypePromotion::RegisterOperatorSpawner(FName OpName,UBlueprintFunctionNodeSpawner * Spawner)
```

AST · строки 612–623

```
614 Если (Instance)
616   Объявляет — FScopeLock ScopeLock(&Instance->Lock);
617   Если (OpName != OperatorNames::NoOp && !Instance->OperatorNodeSpawnerMap.Contains(OpName))
619     Вызывает Spawner->AddToRoot()
620     Вызывает Instance->OperatorNodeSpawnerMap.Add(OpName, Spawner)
```

<a id="sym-1009913"></a>

## FTypePromotion::GetOperatorSpawner

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 625 · function

```
UBlueprintFunctionNodeSpawner * FTypePromotion::GetOperatorSpawner(FName OpName)
```

AST · строки 625–637

```
627 Если (Instance)
629   Объявляет — FScopeLock ScopeLock(&Instance->Lock);
630   Если (Instance->OperatorNodeSpawnerMap.Contains(OpName))
632     Возвращает Instance->OperatorNodeSpawnerMap[OpName]
636 Возвращает nullptr
```

<a id="sym-1009914"></a>

## FTypePromotion::ClearNodeSpawners

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 639 · function

```
void FTypePromotion::ClearNodeSpawners()
```

AST · строки 639–650

```
641 Если (Instance)
643   Объявляет — FScopeLock ScopeLock(&Instance->Lock);
644   Перебор — for (const TPair<FName, UBlueprintFunctionNodeSpawner*>& Pair : Instance->OperatorNodeSpawnerMap)
646     Вызывает Pair.Value->RemoveFromRoot()
648   Вызывает Instance->OperatorNodeSpawnerMap.Empty()
```

<a id="sym-1009915"></a>

## FTypePromotion::RefreshPromotionTables

Source/Editor/BlueprintGraph/Private/BlueprintTypePromotion.cpp, строка 652 · function

```
void FTypePromotion::RefreshPromotionTables(EReloadCompleteReason Reason)
```

AST · строки 652–667

```
654 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTypePromotionTable::RefreshPromotionTables)
656 Если (Instance)
660   Объявляет — FScopeLock ScopeLock(&Instance->Lock);
662   Вызывает FTypePromotion::ClearNodeSpawners()
664   Вызывает Instance->OperatorTable.Empty()
665   Вызывает Instance->CreateOpTable()
```

<a id="sym-1009916"></a>

## UBlueprintVariableNodeSpawner::CreateFromMemberOrParam

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 45 · function

```
UBlueprintVariableNodeSpawner * UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(TSubclassOf<UK2Node_Variable> NodeClass,FProperty const * VarProperty,UEdGraph * VarContext,UClass * OwnerClass)
```

AST · строки 45–114

```
47 Вызывает check(VarProperty != nullptr)
53 Объявляет — UBlueprintVariableNodeSpawner* NodeSpawner = NewObject<UBlueprintVariableNodeSpawner>(GetTransientPackage());
54 Записывает в NodeSpawner->NodeClass значение NodeClass
55 Вызывает NodeSpawner->SetField(const_cast<FProperty*>(VarProperty))
56 Записывает в NodeSpawner->LocalVarOuter значение VarContext
62 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
63 Объявляет — FString const VarSubCategory = FObjectEditorUtils::GetCategory(VarProperty);
64 Записывает в MenuSignature.Category значение FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Variables, FText::FromString(VarSubCategory))
66 Объявляет — FText const VarName = NodeSpawner->GetVariableName();
68 Если (NodeClass != nullptr)
70   Если (NodeClass->IsChildOf(UK2Node_VariableGet::StaticClass()))
72     Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("GetterMenuName", "Get {0}"), VarName)
73     Записывает в MenuSignature.Tooltip значение UK2Node_VariableGet::GetPropertyTooltip(VarProperty)
75   Иначе
75     Если (NodeClass->IsChildOf(UK2Node_VariableSet::StaticClass()))
77       Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("SetterMenuName", "Set {0}"), VarName)
78       Записывает в MenuSignature.Tooltip значение UK2Node_VariableSet::GetPropertyTooltip(VarProperty)
85 Если (MenuSignature.Keywords.IsEmpty())
88   Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
90 Записывает в MenuSignature.Icon значение UK2Node_Variable::GetVarIconFromPinType(NodeSpawner->GetVarType(), MenuSignature.IconTint)
96 Объявляет — auto MemberVarSetupLambda = [](UEdGraphNode* NewNode, FFieldVariant InField, UClass* OwnerClass) { if (FProperty const* Property = CastField<FProperty>(InField.ToField())) { UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(NewNode); OwnerClass = OwnerClass ? OwnerClass : Property->GetOwnerClass(); // We need to use a generated class instead of a skeleton class for IsChildOf, so if the OwnerClass has a Blueprint, grab the GeneratedClass const bool bOwnerClassIsSelfContext = (Blueprint->SkeletonGeneratedClass->GetAuthoritativeClass() == OwnerClass) || Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass); const bool bIsFunctionVariable = Property->GetOwner<UFunction>() != nullptr; UK2Node_Variable* VarNode = CastChecked<UK2Node_Variable>(NewNode); VarNode->SetFromProperty(Property, bOwnerClassIsSelfContext && !bIsFunctionVariable, OwnerClass); } };
111 Записывает в NodeSpawner->SetNodeFieldDelegate значение FSetNodeFieldDelegate::CreateStatic(MemberVarSetupLambda, OwnerClass)
113 Возвращает NodeSpawner
```

<a id="sym-1009917"></a>

## UBlueprintVariableNodeSpawner::CreateFromMemberOrParam::__anon85f5e88d0102

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 97 · function

```
UBlueprintVariableNodeSpawner::CreateFromMemberOrParam::__anon85f5e88d0102(UEdGraphNode* NewNode, FFieldVariant InField, UClass* OwnerClass)
```

Лямбда AST · строки 97–110

```
96 Захват лямбды — []
98 Если (FProperty const* Property = CastField<FProperty>(InField.ToField()))
100   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(NewNode);
101   Записывает в OwnerClass значение OwnerClass ? OwnerClass : Property->GetOwnerClass()
104   Объявляет — const bool bOwnerClassIsSelfContext = (Blueprint->SkeletonGeneratedClass->GetAuthoritativeClass() == OwnerClass) || Blueprint->SkeletonGeneratedClass->IsChildOf(OwnerClass);
105   Объявляет — const bool bIsFunctionVariable = Property->GetOwner<UFunction>() != nullptr;
107   Объявляет — UK2Node_Variable* VarNode = CastChecked<UK2Node_Variable>(NewNode);
108   Вызывает VarNode->SetFromProperty(Property, bOwnerClassIsSelfContext && !bIsFunctionVariable, OwnerClass)
```

<a id="sym-1009918"></a>

## UBlueprintVariableNodeSpawner::CreateFromLocal

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 117 · function

```
UBlueprintVariableNodeSpawner * UBlueprintVariableNodeSpawner::CreateFromLocal(TSubclassOf<UK2Node_Variable> NodeClass,UEdGraph * VarContext,FBPVariableDescription const & VarDesc,FProperty * VarProperty,UObject * Outer)
```

AST · строки 117–169

```
119 Вызывает check(VarContext != nullptr)
120 Если (Outer == nullptr)
122   Записывает в Outer значение GetTransientPackage()
131 Объявляет — UBlueprintVariableNodeSpawner* NodeSpawner = NewObject<UBlueprintVariableNodeSpawner>(Outer);
132 Записывает в NodeSpawner->NodeClass значение NodeClass
133 Записывает в NodeSpawner->LocalVarOuter значение VarContext
134 Записывает в NodeSpawner->LocalVarDesc значение VarDesc
135 Вызывает NodeSpawner->SetField(VarProperty)
141 Объявляет — FBlueprintActionUiSpec& MenuSignature = NodeSpawner->DefaultMenuSignature;
142 Записывает в MenuSignature.Category значение FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Variables, VarDesc.Category)
144 Объявляет — FText const VarName = NodeSpawner->GetVariableName();
146 Если (NodeClass != nullptr)
148   Если (NodeClass->IsChildOf(UK2Node_VariableGet::StaticClass()))
150     Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("LocalGetterMenuName", "Get {0}"), VarName)
151     Записывает в MenuSignature.Tooltip значение UK2Node_VariableGet::GetBlueprintVarTooltip(VarDesc)
153   Иначе
153     Если (NodeClass->IsChildOf(UK2Node_VariableSet::StaticClass()))
155       Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("LocalSetterMenuName", "Set {0}"), VarName)
156       Записывает в MenuSignature.Tooltip значение UK2Node_VariableSet::GetBlueprintVarTooltip(VarDesc)
161 Если (MenuSignature.Keywords.IsEmpty())
164   Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
166 Записывает в MenuSignature.Icon значение UK2Node_Variable::GetVarIconFromPinType(NodeSpawner->GetVarType(), MenuSignature.IconTint)
168 Возвращает NodeSpawner
```

<a id="sym-1009919"></a>

## UBlueprintVariableNodeSpawner::UBlueprintVariableNodeSpawner

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 172 · function

```
UBlueprintVariableNodeSpawner::UBlueprintVariableNodeSpawner(FObjectInitializer const & ObjectInitializer)
```

AST · строки 172–175

```
173 Инициализирует — : Super(ObjectInitializer)
174 Пустое тело функции.
```

<a id="sym-1009920"></a>

## UBlueprintVariableNodeSpawner::Prime

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 178 · function

```
void UBlueprintVariableNodeSpawner::Prime()
```

AST · строки 178–182

```
179 Пустое тело функции.
```

<a id="sym-1009921"></a>

## UBlueprintVariableNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 185 · function

```
FBlueprintNodeSignature UBlueprintVariableNodeSpawner::GetSpawnerSignature() const
```

AST · строки 185–196

```
187 Объявляет — FBlueprintNodeSignature SpawnerSignature(NodeClass);
188 Если (IsUserLocalVariable())
190   Вызывает SpawnerSignature.AddSubObject(LocalVarOuter)
191   Объявляет — static const FName LocalVarSignatureKey(TEXT("LocalVarName"));
192   Вызывает SpawnerSignature.AddNamedValue(LocalVarSignatureKey, LocalVarDesc.VarName.ToString())
195 Возвращает SpawnerSignature
```

<a id="sym-1009922"></a>

## UBlueprintVariableNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 199 · function

```
FBlueprintActionUiSpec UBlueprintVariableNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

AST · строки 199–232

```
201 Объявляет — UEdGraph* TargetGraph = (Context.Graphs.Num() > 0) ? Context.Graphs[0] : nullptr;
202 Объявляет — FBlueprintActionUiSpec MenuSignature = PrimeDefaultUiSpec(TargetGraph);
204 Если (FProperty const* WrappedVariable = GetVarProperty())
206   Вызывает checkSlow(Context.Blueprints.Num() > 0)
207   Объявляет — UBlueprint const* TargetBlueprint = Context.Blueprints[0];
210   Объявляет — UClass const* TargetClass = (TargetBlueprint->GeneratedClass != nullptr) ? TargetBlueprint->GeneratedClass : TargetBlueprint->ParentClass;
211   Перебор — for (UEdGraphPin* Pin : Context.Pins)
213     Если ((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) && Pin->PinType.PinSubCategoryObject.IsValid())
216       Записывает в TargetClass значение CastChecked<UClass>(Pin->PinType.PinSubCategoryObject.Get())
220   Объявляет — UClass const* EffectiveOwnerClass = WrappedVariable->GetOwnerClass();
221   Записывает в EffectiveOwnerClass значение EffectiveOwnerClass ? EffectiveOwnerClass : ToRawPtr(OwnerClass)
222   Объявляет — const bool bIsOwningClassValid = EffectiveOwnerClass && (!Cast<const UBlueprintGeneratedClass>(EffectiveOwnerClass) || EffectiveOwnerClass->ClassGeneratedBy);
223   Объявляет — UClass const* VariableClass = bIsOwningClassValid ? EffectiveOwnerClass->GetAuthoritativeClass() : nullptr;
224   Если (VariableClass && (!TargetClass || !TargetClass->IsChildOf(VariableClass)))
226     Записывает в MenuSignature.Category значение FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Class, FText::FromString(VariableClass->GetDisplayNameText().ToString()))
230 Вызывает DynamicUiSignatureGetter.ExecuteIfBound(Context, Bindings, &MenuSignature)
231 Возвращает MenuSignature
```

<a id="sym-1009923"></a>

## UBlueprintVariableNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 235 · function

```
UEdGraphNode * UBlueprintVariableNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 235–263

```
237 Объявляет — UEdGraphNode* NewNode = nullptr;
240 Если (IsLocalVariable())
242   Объявляет — auto LocalVarSetupLambda = [](UEdGraphNode* InNewNode, bool bIsTemplateNode, FName VarName, FFieldVariant VarOuter, FGuid VarGuid, FCustomizeNodeDelegate UserDelegate) { UK2Node_Variable* VarNode = CastChecked<UK2Node_Variable>(InNewNode); VarNode->VariableReference.SetLocalMember(VarName, VarOuter.GetName(), VarGuid); UserDelegate.ExecuteIfBound(InNewNode, bIsTemplateNode); };
249   Объявляет — FCustomizeNodeDelegate PostSpawnDelegate = CustomizeNodeDelegate;
250   Если (FFieldVariant LocalVariableOuter = GetVarOuter())
252     Записывает в PostSpawnDelegate значение FCustomizeNodeDelegate::CreateStatic(LocalVarSetupLambda, IsUserLocalVariable() ? LocalVarDesc.VarName : GetField().GetFName(), LocalVariableOuter, LocalVarDesc.VarGuid, CustomizeNodeDelegate)
255   Записывает в NewNode значение UBlueprintNodeSpawner::SpawnNode<UEdGraphNode>(NodeClass, ParentGraph, Bindings, Location, PostSpawnDelegate)
257 Иначе
259   Записывает в NewNode значение Super::Invoke(ParentGraph, Bindings, Location)
262 Возвращает NewNode
```

<a id="sym-1009924"></a>

## UBlueprintVariableNodeSpawner::Invoke::__anon85f5e88d0202

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 243 · function

```
UBlueprintVariableNodeSpawner::Invoke::__anon85f5e88d0202(UEdGraphNode* InNewNode, bool bIsTemplateNode, FName VarName, FFieldVariant VarOuter, FGuid VarGuid, FCustomizeNodeDelegate UserDelegate)
```

Лямбда AST · строки 243–247

```
242 Захват лямбды — []
244 Объявляет — UK2Node_Variable* VarNode = CastChecked<UK2Node_Variable>(InNewNode);
245 Вызывает VarNode->VariableReference.SetLocalMember(VarName, VarOuter.GetName(), VarGuid)
246 Вызывает UserDelegate.ExecuteIfBound(InNewNode, bIsTemplateNode)
```

<a id="sym-1009925"></a>

## UBlueprintVariableNodeSpawner::IsUserLocalVariable

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 266 · function

```
bool UBlueprintVariableNodeSpawner::IsUserLocalVariable() const
```

AST · строки 266–269

```
268 Возвращает (LocalVarDesc.VarName != NAME_None)
```

<a id="sym-1009926"></a>

## UBlueprintVariableNodeSpawner::IsLocalVariable

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 272 · function

```
bool UBlueprintVariableNodeSpawner::IsLocalVariable() const
```

AST · строки 272–275

```
274 Возвращает (LocalVarDesc.VarName != NAME_None) || (LocalVarOuter != nullptr)
```

<a id="sym-1009927"></a>

## UBlueprintVariableNodeSpawner::GetVarOuter

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 278 · function

```
FFieldVariant UBlueprintVariableNodeSpawner::GetVarOuter() const
```

AST · строки 278–290

```
280 Объявляет — FFieldVariant VarOuter;
281 Если (IsLocalVariable())
283   Записывает в VarOuter значение LocalVarOuter
285 Иначе
285   Если (FProperty const* MemberVariable = GetVarProperty())
287     Записывает в VarOuter значение MemberVariable->GetOwnerVariant()
289 Возвращает VarOuter
```

<a id="sym-1009928"></a>

## UBlueprintVariableNodeSpawner::GetVarProperty

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 293 · function

```
FProperty const * UBlueprintVariableNodeSpawner::GetVarProperty() const
```

AST · строки 293–297

```
296 Возвращает CastField<const FProperty>(GetField().ToField())
```

<a id="sym-1009929"></a>

## UBlueprintVariableNodeSpawner::GetVarType

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 300 · function

```
FEdGraphPinType UBlueprintVariableNodeSpawner::GetVarType() const
```

AST · строки 300–313

```
302 Объявляет — FEdGraphPinType VarType;
303 Если (IsUserLocalVariable())
305   Записывает в VarType значение LocalVarDesc.VarType
307 Иначе
307   Если (FProperty const* VarProperty = GetVarProperty())
309     Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
310     Вызывает K2Schema->ConvertPropertyToPinType(VarProperty, VarType)
312 Возвращает VarType
```

<a id="sym-1009930"></a>

## UBlueprintVariableNodeSpawner::GetVariableName

Source/Editor/BlueprintGraph/Private/BlueprintVariableNodeSpawner.cpp, строка 316 · function

```
FText UBlueprintVariableNodeSpawner::GetVariableName() const
```

AST · строки 316–330

```
318 Объявляет — FText VarName;
320 Объявляет — bool bShowFriendlyNames = GetDefault<UEditorStyleSettings>()->bShowFriendlyNames;
321 Если (IsUserLocalVariable())
323   Записывает в VarName значение bShowFriendlyNames ? FText::FromString(LocalVarDesc.FriendlyName) : FText::FromName(LocalVarDesc.VarName)
325 Иначе
325   Если (FProperty const* MemberVariable = GetVarProperty())
327     Записывает в VarName значение bShowFriendlyNames ? FText::FromString(UEditorEngine::GetFriendlyName(MemberVariable)) : FText::FromName(MemberVariable->GetFName())
329 Возвращает VarName
```

<a id="sym-1009931"></a>

## UE::K2NodeCallFunction::Private::IsCalledFunctionPure

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 31 · function

```
bool UE::K2NodeCallFunction::Private::IsCalledFunctionPure(const UEdGraphNode * Node)
```

AST · строки 31–39

```
33 Если (const UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(Node))
35   Возвращает CallFunctionNode->IsNodePure()
38 Возвращает false
```

<a id="sym-1009932"></a>

## UE::K2NodeCallFunction::Private::IsMutableContainerFunction

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 47 · function

```
bool UE::K2NodeCallFunction::Private::IsMutableContainerFunction(UFunction * Function)
```

AST · строки 47–55

```
49 Вызывает check(Function)
51 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
52 Вызывает check(K2Schema)
54 Возвращает K2Schema->AllowedMutableContainerFunctions.Contains(FAllowedMutableContainerFunction{Function, TEXT("")})
```

<a id="sym-1009933"></a>

## UE::K2NodeCallFunction::Private::IsMutableContainerInput

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 57 · function

```
bool UE::K2NodeCallFunction::Private::IsMutableContainerInput(FName InputName,UFunction * Function)
```

AST · строки 57–68

```
59 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
60 Вызывает check(K2Schema)
62 Если (const FAllowedMutableContainerFunction* Entry = K2Schema->AllowedMutableContainerFunctions.Find(FAllowedMutableContainerFunction{Function, TEXT("")}))
64   Возвращает (InputName == Entry->ContainerParameterName)
67 Возвращает false
```

<a id="sym-1009934"></a>

## UE::K2NodeCallFunction::Private::FindMatchingReferencedNetOrFieldNotifyPropertyAndPin

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 70 · function

```
bool UE::K2NodeCallFunction::Private::FindMatchingReferencedNetOrFieldNotifyPropertyAndPin(TArray<UEdGraphPin * > & RemainingPins,FProperty * FunctionProperty,FProperty * & NetProperty,FProperty * & FieldNotifyProperty,UEdGraphPin * & PropertyObjectPin)
```

AST · строки 70–122

```
72 Записывает в NetProperty значение nullptr
73 Записывает в FieldNotifyProperty значение nullptr
74 Записывает в PropertyObjectPin значение nullptr
76 Объявляет — const bool bIsValidProperty = (FunctionProperty->HasAllPropertyFlags(CPF_OutParm | CPF_ReferenceParm) && !FunctionProperty->HasAnyPropertyFlags(CPF_ReturnParm | CPF_ConstParm)) || IsMutableContainerInput(FunctionProperty->GetFName(), FunctionProperty->GetTypedOwner<UFunction>()) ;
81 Если (bIsValidProperty)
83   Цикл — for (int32 i = 0; i < RemainingPins.Num(); ++i)
85     Если (FunctionProperty->GetFName() == RemainingPins[i]->PinName)
87       Объявляет — bool bResult = false;
88       Объявляет — UEdGraphPin* ParamPin = RemainingPins[i];
89       Вызывает RemainingPins.RemoveAtSwap(i)
90       Если (UEdGraphPin* PinToTry = FEdGraphUtilities::GetNetFromPin(ParamPin))
96         Если (UK2Node_VariableGet* GetPropertyNode = Cast<UK2Node_VariableGet>(PinToTry->GetOwningNode()))
98           Если (FProperty* ToCheck = GetPropertyNode->GetPropertyForVariable())
100             Если (UNLIKELY(FKismetCompilerUtilities::IsPropertyUsesFieldNotificationSetValueAndBroadcast(ToCheck)))
102               Записывает в FieldNotifyProperty значение ToCheck
103               Записывает в PropertyObjectPin значение GetPropertyNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)
104               Записывает в bResult значение true
106             Если (UNLIKELY(ToCheck->HasAnyPropertyFlags(CPF_Net)))
108               Записывает в NetProperty значение ToCheck
109               Записывает в PropertyObjectPin значение GetPropertyNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)
110               Записывает в bResult значение true
116       Возвращает bResult
121 Возвращает false
```

<a id="sym-1009935"></a>

## FImportTextErrorContext::FImportTextErrorContext

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 137 · function

```
FImportTextErrorContext::FImportTextErrorContext(FCompilerResultsLog & InMessageLog,UObject * InTargetObject)
```

AST · строки 137–143

```
138 Инициализирует — : FOutputDevice() , MessageLog(InMessageLog) , TargetObject(InTargetObject) , NumErrors(0)
142 Пустое тело функции.
```

<a id="sym-1009936"></a>

## FImportTextErrorContext::Serialize

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 145 · function

```
void FImportTextErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 145–157

```
147 Если (TargetObject == NULL)
149   Вызывает MessageLog.Error(V)
151 Иначе
153   Объявляет — const FString ErrorString = FString::Printf(TEXT("Invalid default on node @@: %s"), V);
154   Вызывает MessageLog.Error(*ErrorString, TargetObject)
156 Операция — NumErrors++
```

<a id="sym-1009937"></a>

## FKCHandler_CallFunction::CreateFunctionCallStatement

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 172 · function

```
void FKCHandler_CallFunction::CreateFunctionCallStatement(FKismetFunctionContext & Context,UEdGraphNode * Node,UEdGraphPin * SelfPin)
```

AST · строки 172–661

```
174 Объявляет — using namespace UE::KismetCompiler;
176 Объявляет — int32 NumErrorsAtStart = CompilerContext.MessageLog.NumErrors;
179 Если (UFunction* Function = FindFunction(Context, Node))
181   Вызывает CheckIfFunctionIsCallable(Function, Context, Node)
186   Объявляет — TArray<UEdGraphPin*> RemainingPins;
187   Вызывает RemainingPins.Append(Node->Pins)
189   Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
192   Вызывает RemainingPins.RemoveAll([Schema](UEdGraphPin* Pin) { return (Pin->bOrphanedPin || Schema->IsMetaPin(*Pin)); })
195   Объявляет — const bool bIsLatent = Function->HasMetaData(FBlueprintMetadata::MD_Latent);
196   Если (bIsLatent && (CompilerContext.UbergraphContext != &Context))
198     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ContainsLatentCall_Error", "@@ contains a latent call, which cannot exist outside of the event graph").ToString(), Node)
201   Объявляет — UEdGraphPin* LatentInfoPin = nullptr;
203   Если (TMap<FName, FString>* MetaData = FMetaData::GetMapForObject(Function))
205     Цикл — for (TMap<FName, FString>::TConstIterator It(*MetaData); It; ++It)
207       Объявляет — const FName& Key = It.Key();
209       Если (Key == TEXT("LatentInfo"))
211         Объявляет — UEdGraphPin* Pin = Node->FindPin(It.Value());
212         Если (Pin && (Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() == 0))
214           Записывает в LatentInfoPin значение Pin
216           Объявляет — UEdGraphPin* PinToTry = FEdGraphUtilities::GetNetFromPin(Pin);
217           Если (FBPTerminal** Term = Context.NetMap.Find(PinToTry))
219             Вызывает check((*Term)->bIsLiteral)
221             Объявляет — int32 LatentUUID = CompilerContext.MessageLog.CalculateStableIdentifierForLatentActionManager(LatentInfoPin->GetOwningNode());
223             Объявляет — const FString ExecutionFunctionName = UEdGraphSchema_K2::FN_ExecuteUbergraphBase.ToString() + TEXT("_") + Context.Blueprint->GetName();
224             Записывает в (*Term)->Name значение FString::Printf(TEXT("(Linkage=%s,UUID=%s,ExecutionFunction=%s,CallbackTarget=None)"), *FString::FromInt(INDEX_NONE), *FString::FromInt(LatentUUID), *ExecutionFunctionName)
227             Объявляет — UEdGraphNode* TrueSourceNode = Cast<UEdGraphNode>(Context.MessageLog.FindSourceObject(Node));
228             Вызывает Context.NewClass->GetDebugData().RegisterUUIDAssociation(TrueSourceNode, LatentUUID)
231         Иначе
233           Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FindPinFromLinkage_ErrorFmt", "Function {0} (called from @@) was specified with LatentInfo metadata but does not have a pin named {1}"), FText::FromString(Function->GetName()), FText::FromString(It.Value())).ToString(), Node)
241   Объявляет — FBPTerminal* LHSTerm = nullptr;
242   Объявляет — TArray<FBPTerminal*> RHSTerms;
243   Объявляет — UEdGraphPin* ThenExecPin = nullptr;
244   Объявляет — UEdGraphNode* LatentTargetNode = nullptr;
245   Объявляет — int32 LatentTargetParamIndex = INDEX_NONE;
248   Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
249   Объявляет — UScriptStruct* Vector3fStruct = TVariantStructure<FVector3f>::Get();
250   Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
251   Объявляет — UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
263   Операция — using CastEntryT = TPair<FBPTerminal*, CastingUtils::FImplicitCastParams>;
264   Объявляет — TArray<CastEntryT> ModifiedCastInputs;
267   Объявляет — bool bMatchedAllParams = true;
268   Цикл — for (TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & CPF_Parm); ++It)
270     Объявляет — FProperty* Property = *It;
272     Объявляет — bool bFoundParam = false;
273     Цикл — for (int32 i = 0; !bFoundParam && (i < RemainingPins.Num()); ++i)
275       Объявляет — UEdGraphPin* PinMatch = RemainingPins[i];
276       Если (Property->GetFName() == PinMatch->PinName)
279         Если (UK2Node_CallFunction::IsStructureWildcardProperty(Function, Property->GetFName()) || FKismetCompilerUtilities::IsTypeCompatibleWithProperty(PinMatch, Property, CompilerContext.MessageLog, CompilerContext.GetSchema(), Context.NewClass))
282           Объявляет — UEdGraphPin* PinToTry = FEdGraphUtilities::GetNetFromPin(PinMatch);
284           Если (FBPTerminal** Term = Context.NetMap.Find(PinToTry))
287             Если ( (*Term)->bIsLiteral && (PinMatch != LatentInfoPin))
289               Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
290               Если ( StructProperty )
292                 Объявляет — UScriptStruct* Struct = StructProperty->Struct;
293                 Если ( Struct != VectorStruct && Struct != Vector3fStruct && Struct != RotatorStruct && Struct != TransformStruct )
299                   Если ( (*Term)->Name.IsEmpty() )
301                     Записывает в (*Term)->Name значение TEXT("()")
304                   Объявляет — int32 StructSize = Struct->GetStructureSize();
305                   Вызывает [this, StructSize, StructProperty, Node, Term, &bMatchedAllParams]() { uint8* StructData = (uint8*)FMemory_Alloca(StructSize); StructProperty->InitializeValue(StructData); // Import the literal text to a dummy struct to verify it's well-formed FImportTextErrorContext ErrorPipe(CompilerContext.MessageLog, Node); StructProperty->ImportText_Direct(*((*Term)->Name), StructData, nullptr, 0, &ErrorPipe); if(ErrorPipe.NumErrors > 0) { bMatchedAllParams = false; } }()
323             Если (Property->HasAnyPropertyFlags(CPF_ReturnParm))
325               Записывает в LHSTerm значение *Term
327             Иначе
329               Объявляет — FBPTerminal* RHSTerm = *Term;
332               Если (FBPTerminal** InterfaceTerm = InterfaceTermMap.Find(PinMatch))
334                 Объявляет — UClass* InterfaceClass = CastChecked<UClass>(PinMatch->PinType.PinSubCategoryObject.Get());
336                 Объявляет — FBPTerminal* ClassTerm = Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal);
337                 Записывает в ClassTerm->Name значение InterfaceClass->GetName()
338                 Записывает в ClassTerm->bIsLiteral значение true
339                 Записывает в ClassTerm->Source значение Node
340                 Записывает в ClassTerm->ObjectLiteral значение InterfaceClass
341                 Записывает в ClassTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Class
345                 Объявляет — FBlueprintCompiledStatement& CastStatement = Context.AppendStatementForNode(Node);
346                 Записывает в CastStatement.Type значение InterfaceClass->HasAnyClassFlags(CLASS_Interface) ? KCST_CastObjToInterface : KCST_CastInterfaceToObj
347                 Записывает в CastStatement.LHS значение *InterfaceTerm
348                 Вызывает CastStatement.RHS.Add(ClassTerm)
349                 Вызывает CastStatement.RHS.Add(*Term)
351                 Записывает в RHSTerm значение *InterfaceTerm
354               Если (const CastingUtils::FImplicitCastParams* CastParams = Context.ImplicitCastMap.Find(PinMatch))
356                 Вызывает CastingUtils::InsertImplicitCastStatement(Context, *CastParams, RHSTerm)
358                 Объявляет — FBPTerminal* ImplicitCastTerm = CastParams->TargetTerminal;
359                 Вызывает check(ImplicitCastTerm)
361                 Объявляет — const bool bIsNonConstReference = Property->HasAllPropertyFlags(CPF_OutParm | CPF_ReferenceParm) && !Property->HasAllPropertyFlags(CPF_ConstParm);
365                 Если (bIsNonConstReference)
367                   Объявляет — CastingUtils::FImplicitCastParams& InverseCastParams = ModifiedCastInputs.Emplace_GetRef(ImplicitCastTerm, *CastParams).Value;
369                   Объявляет — const CastingUtils::FloatingPointCastType CastType = CastParams->Conversion.Type;
370                   Если (CastType == CastingUtils::FloatingPointCastType::FloatToDouble)
372                     Записывает в InverseCastParams.Conversion.Type значение CastingUtils::FloatingPointCastType::DoubleToFloat
374                   Иначе
374                     Если (CastType == CastingUtils::FloatingPointCastType::DoubleToFloat)
376                       Записывает в InverseCastParams.Conversion.Type значение CastingUtils::FloatingPointCastType::FloatToDouble
378                   Записывает в InverseCastParams.TargetTerminal значение RHSTerm
381                 Вызывает Context.ImplicitCastMap.Remove(PinMatch)
383                 Записывает в RHSTerm значение ImplicitCastTerm
386               Объявляет — int32 ParameterIndex = RHSTerms.Add(RHSTerm);
388               Если (PinMatch == LatentInfoPin)
391                 Записывает в ThenExecPin значение CompilerContext.GetSchema()->FindExecutionPin(*Node, EGPD_Output)
393                 Если ( ThenExecPin && (ThenExecPin->LinkedTo.Num() > 0) )
395                   Записывает в LatentTargetNode значение ThenExecPin->LinkedTo[0]->GetOwningNode()
398                 Если (LatentTargetNode)
400                   Записывает в LatentTargetParamIndex значение ParameterIndex
406             Если (Property->HasAnyPropertyFlags(CPF_OutParm) && !((*Term)->IsTermWritable()))
408               Если (Property->HasAnyPropertyFlags(CPF_ReferenceParm))
410                 Если (!Property->HasAnyPropertyFlags(CPF_ConstParm))
412                   Если (UE::K2NodeCallFunction::Private::IsMutableContainerFunction(Function))
414                     Если (Schema->bEnableMutableContainerWarnings)
416                       Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("MutatingReadOnlyData_Warning", "Array is changing read-only data @@. This will become an error in a future engine release.").ToString(), (*Term)->SourcePin)
419                   Иначе
421                     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("PassReadOnlyReferenceParam_Error", "Cannot pass a read-only variable to a reference parameter @@").ToString(), PinMatch)
425               Иначе
427                 Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("PassReadOnlyOutputParam_Error", "Cannot pass a read-only variable to a output parameter @@").ToString(), PinMatch)
431           Иначе
433             Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveTermPassed_Error", "Failed to resolve term passed into @@").ToString(), PinMatch)
434             Записывает в bMatchedAllParams значение false
437         Иначе
439           Записывает в bMatchedAllParams значение false
442         Записывает в bFoundParam значение true
443         Вызывает RemainingPins.RemoveAt(i)
447     Если (!bFoundParam)
449       Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FindPinParameter_ErrorFmt", "Could not find a pin for the parameter {0} of {1} on @@"), FText::FromString(Property->GetName()), FText::FromString(Function->GetName())).ToString(), Node)
450       Записывает в bMatchedAllParams значение false
455   Если (RemainingPins.Num() > 0)
457     Объявляет — const bool bIsVariadic = Function->HasMetaData(FBlueprintMetadata::MD_Variadic);
458     Если (bIsVariadic)
461       Перебор — for (UEdGraphPin* RemainingPin : RemainingPins)
464         Если (RemainingPin->LinkedTo.Num() == 0)
466           Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("UnlinkedVariadicPin_Error", "The variadic pin @@ must be connected. Connect something to @@.").ToString(), RemainingPin, RemainingPin->GetOwningNodeUnchecked())
467           Переходит к следующей итерации — continue;
470         Объявляет — UEdGraphPin* PinToTry = FEdGraphUtilities::GetNetFromPin(RemainingPin);
471         Если (FBPTerminal** Term = Context.NetMap.Find(PinToTry))
473           Объявляет — FBPTerminal* RHSTerm = *Term;
474           Вызывает RHSTerms.Add(RHSTerm)
476         Иначе
478           Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveTermVariadic_Error", "Failed to resolve variadic term passed into @@").ToString(), RemainingPin)
479           Записывает в bMatchedAllParams значение false
483     Иначе
486       Перебор — for (const UEdGraphPin* RemainingPin : RemainingPins)
488         Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("PinMismatchParameter_ErrorFmt", "Pin @@ named {0} doesn't match any parameters of function {1}"), FText::FromName(RemainingPin->PinName), FText::FromString(Function->GetName())).ToString(), RemainingPin)
493   Если (NumErrorsAtStart == CompilerContext.MessageLog.NumErrors)
496     Объявляет — TArray<FBPTerminal*> ContextTerms;
497     Если (SelfPin)
499       Объявляет — const bool bIsConstSelfContext = Context.IsConstFunction();
500       Объявляет — const bool bIsNonConstFunction = !Function->HasAnyFunctionFlags(FUNC_Const|FUNC_Static);
501       Объявляет — const bool bEnforceConstCorrectness = Context.EnforceConstCorrectness();
502       Объявляет — auto CheckAndAddSelfTermLambda = [this, &Node, &ContextTerms, bIsConstSelfContext, bIsNonConstFunction, bEnforceConstCorrectness](FBPTerminal* Target) { bool bIsSelfTerm = true; if(Target != nullptr) { const UEdGraphPin* SourcePin = Target->SourcePin; bIsSelfTerm = (SourcePin == nullptr || CompilerContext.GetSchema()->IsSelfPin(*SourcePin)); } // Ensure const correctness within the context of the function call: // a) Attempting to call a non-const, non-static function within a const function graph (i.e. 'const self' as context) // b) Attempting to call a non-const, non-static function with a 'const' term linked to the target pin as the function context if(bIsSelfTerm && bIsConstSelfContext && bIsNonConstFunction) { // If we're not enforcing const correctness in this context, emit a warning here rather than an error, and allow compilation of this statement to proceed
						if(Target != nullptr)
						{
							if(bEnforceConstCorrectness)
							{
								CompilerContext.MessageLog.Error(*LOCTEXT("NonConstFunctionCallOnReadOnlyTarget_Error", "Function @@ can modify state and cannot be called on @@ because it is a read-only Target in this context").ToString(), Node, Target->Source);
							}
							else
							{
								CompilerContext.MessageLog.Warning(*LOCTEXT("NonConstFunctionCallOnReadOnlyTarget_Warning", "Function @@ can modify state and should not be called on @@ because it is considered to be a read-only Target in this context").ToString(), Node, Target->Source);
							}
						}
						else
						{
							if(bEnforceConstCorrectness)
							{
								CompilerContext.MessageLog.Error(*LOCTEXT("NonConstFunctionCallOnReadOnlySelfScope_Error", "Function @@ can modify state and cannot be called on 'self' because it is a read-only Target in this context").ToString(), Node);
							}
							else
							{
								CompilerContext.MessageLog.Warning(*LOCTEXT("NonConstFunctionCallOnReadOnlySelfScope_Warning", "Function @@ can modify state and should not be called on 'self' because it is considered to be a read-only Target in this context").ToString(), Node); } } } ContextTerms.Add(Target); };
544       Если ( SelfPin->LinkedTo.Num() > 0 )
546         Цикл — for(int32 i = 0; i < SelfPin->LinkedTo.Num(); i++)
548           Объявляет — FBPTerminal** pContextTerm = Context.NetMap.Find(SelfPin->LinkedTo[i]);
549           Если (ensureMsgf(pContextTerm != nullptr, TEXT("'%s' is missing a target input - if this is a server build, the input may be a cosmetic only property which was discarded (if this is the case, and this is expecting component variable try resaving.)"), *Node->GetPathName()))
551             Вызывает CheckAndAddSelfTermLambda(*pContextTerm)
555       Иначе
557         Объявляет — FBPTerminal** pContextTerm = Context.NetMap.Find(SelfPin);
558         Вызывает CheckAndAddSelfTermLambda((pContextTerm != nullptr) ? *pContextTerm : nullptr)
563     Объявляет — UEdGraphNode** pSrcEventNode = NULL;
564     Если (!bIsLatent)
566       Записывает в pSrcEventNode значение CompilerContext.CallsIntoUbergraph.Find(Node)
570     Объявляет — FBlueprintCompiledStatement* LatentStatement = nullptr;
571     Перебор — for (FBPTerminal* Target : ContextTerms)
578       Объявляет — const bool bIsInterfaceContextTerm = Target && Target->AssociatedVarProperty && Target->AssociatedVarProperty->IsA<FInterfaceProperty>();
580       Объявляет — UClass* FunctionOwnerClass = Function->GetOwnerClass();
581       Объявляет — const bool bIsInterfaceFunc = FunctionOwnerClass ? FunctionOwnerClass->HasAnyClassFlags(CLASS_Interface) : false;
583       Объявляет — FBlueprintCompiledStatement& Statement = Context.AppendStatementForNode(Node);
584       Записывает в Statement.FunctionToCall значение Function
585       Записывает в Statement.FunctionContext значение Target
586       Записывает в Statement.Type значение KCST_CallFunction
587       Записывает в Statement.bIsInterfaceContext значение bIsInterfaceFunc || bIsInterfaceContextTerm
588       Записывает в Statement.bIsParentContext значение Node->IsA<UK2Node_CallParentFunction>()
590       Записывает в Statement.LHS значение LHSTerm
591       Записывает в Statement.RHS значение RHSTerms
593       Если (!bIsLatent)
596         Если (pSrcEventNode)
598           Объявляет — UEdGraphPin* ExecOut = CompilerContext.GetSchema()->FindExecutionPin(**pSrcEventNode, EGPD_Output);
600           Вызывает check(CompilerContext.UbergraphContext)
601           Вызывает CompilerContext.UbergraphContext->GotoFixupRequestMap.Add(&Statement, ExecOut)
602           Записывает в Statement.UbergraphCallIndex значение 0
605       Иначе
608         Если (LatentTargetNode && (Target == ContextTerms.Last()))
610           Вызывает check(LatentTargetParamIndex != INDEX_NONE)
611           Записывает в Statement.UbergraphCallIndex значение LatentTargetParamIndex
612           Вызывает Context.GotoFixupRequestMap.Add(&Statement, ThenExecPin)
613           Записывает в LatentStatement значение &Statement
617       Вызывает AdditionalCompiledStatementHandling(Context, Node, Statement)
619       Если (Statement.Type == KCST_CallFunction && Function->HasAnyFunctionFlags(FUNC_Delegate))
621         Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("CallingDelegate_Error", "@@ is trying to call a delegate function - delegates cannot be called directly").ToString(), Node)
625         Записывает в Statement.Type значение KCST_CallDelegate
630     Перебор — for (const auto& It : ModifiedCastInputs)
632       Объявляет — FBPTerminal* LocalRHSTerm = It.Get<0>();
633       Объявляет — CastingUtils::FImplicitCastParams LocalInverseCastParams = It.Get<1>();
635       Вызывает CastingUtils::InsertImplicitCastStatement(Context, LocalInverseCastParams, LocalRHSTerm)
640     Если (bIsLatent)
643       Объявляет — FBlueprintCompiledStatement& PopStatement = Context.AppendStatementForNode(Node);
644       Записывает в PopStatement.Type значение KCST_EndOfThread
646     Иначе
649       Если (!UE::K2NodeCallFunction::Private::IsCalledFunctionPure(Node))
651         Вызывает GenerateSimpleThenGoto(Context, *Node)
656 Иначе
658   Объявляет — FString WarningMessage = FText::Format(LOCTEXT("FindFunction_ErrorFmt", "Could not find the function '{0}' called from @@"), FText::FromString(GetFunctionNameFromNode(Node).ToString())).ToString();
659   Вызывает CompilerContext.MessageLog.Warning(*WarningMessage, Node)
```

<a id="sym-1009938"></a>

## FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0102

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 192 · function

```
FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0102(UEdGraphPin* Pin)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [Schema]
192 Возвращает (Pin->bOrphanedPin || Schema->IsMetaPin(*Pin))
```

<a id="sym-1009939"></a>

## FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0202

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 306 · function

```
FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0202()
```

Лямбда AST · строки 306–317

```
305 Захват лямбды — [this, StructSize, StructProperty, Node, Term, &bMatchedAllParams]
307 Объявляет — uint8* StructData = (uint8*)FMemory_Alloca(StructSize);
308 Вызывает StructProperty->InitializeValue(StructData)
311 Объявляет — FImportTextErrorContext ErrorPipe(CompilerContext.MessageLog, Node);
312 Вызывает StructProperty->ImportText_Direct(*((*Term)->Name), StructData, nullptr, 0, &ErrorPipe)
313 Если (ErrorPipe.NumErrors > 0)
315   Записывает в bMatchedAllParams значение false
```

<a id="sym-1009940"></a>

## FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0302

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 503 · function

```
FKCHandler_CallFunction::CreateFunctionCallStatement::__anonfde66d8c0302(FBPTerminal* Target)
```

Лямбда AST · строки 503–542

```
502 Захват лямбды — [this, &Node, &ContextTerms, bIsConstSelfContext, bIsNonConstFunction, bEnforceConstCorrectness]
504 Объявляет — bool bIsSelfTerm = true;
505 Если (Target != nullptr)
507   Объявляет — const UEdGraphPin* SourcePin = Target->SourcePin;
508   Записывает в bIsSelfTerm значение (SourcePin == nullptr || CompilerContext.GetSchema()->IsSelfPin(*SourcePin))
514 Если (bIsSelfTerm && bIsConstSelfContext && bIsNonConstFunction)
517   Если (Target != nullptr)
519     Если (bEnforceConstCorrectness)
521       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NonConstFunctionCallOnReadOnlyTarget_Error", "Function @@ can modify state and cannot be called on @@ because it is a read-only Target in this context").ToString(), Node, Target->Source)
523     Иначе
525       Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("NonConstFunctionCallOnReadOnlyTarget_Warning", "Function @@ can modify state and should not be called on @@ because it is considered to be a read-only Target in this context").ToString(), Node, Target->Source)
528   Иначе
530     Если (bEnforceConstCorrectness)
532       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NonConstFunctionCallOnReadOnlySelfScope_Error", "Function @@ can modify state and cannot be called on 'self' because it is a read-only Target in this context").ToString(), Node)
534     Иначе
536       Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("NonConstFunctionCallOnReadOnlySelfScope_Warning", "Function @@ can modify state and should not be called on 'self' because it is considered to be a read-only Target in this context").ToString(), Node)
541 Вызывает ContextTerms.Add(Target)
```

<a id="sym-1009941"></a>

## FKCHandler_CallFunction::GetCallingContext

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 663 · function

```
UClass * FKCHandler_CallFunction::GetCallingContext(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 663–691

```
666 Объявляет — UClass* SearchScope = Context.NewClass;
668 Если (UK2Node_CallParentFunction* ParentCall = Cast<UK2Node_CallParentFunction>(Node))
671   Объявляет — const FName FuncName = ParentCall->FunctionReference.GetMemberName();
672   Объявляет — UClass* SearchContext = Context.NewClass->GetSuperClass();
674   Объявляет — UFunction* ParentFunc = nullptr;
675   Если (SearchContext)
677     Записывает в ParentFunc значение SearchContext->FindFunctionByName(FuncName)
680   Возвращает ParentFunc ? ParentFunc->GetOuterUClass() : nullptr
682 Иначе
684   Если (UEdGraphPin* SelfPin = CompilerContext.GetSchema()->FindSelfPin(*Node, EGPD_Input))
686     Записывает в SearchScope значение Cast<UClass>(Context.GetScopeFromPinType(SelfPin->PinType, Context.NewClass))
690 Возвращает SearchScope
```

<a id="sym-1009942"></a>

## FKCHandler_CallFunction::GetTrueCallingClass

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 693 · function

```
UClass * FKCHandler_CallFunction::GetTrueCallingClass(FKismetFunctionContext & Context,UEdGraphPin * SelfPin)
```

AST · строки 693–709

```
695 Если (SelfPin)
699   Объявляет — FEdGraphPinType& Type = SelfPin->PinType;
700   Если ((Type.PinCategory == UEdGraphSchema_K2::PC_Object) || (Type.PinCategory == UEdGraphSchema_K2::PC_Class) || (Type.PinCategory == UEdGraphSchema_K2::PC_Interface))
702     Если (!Type.PinSubCategory.IsNone() && (Type.PinSubCategory != UEdGraphSchema_K2::PSC_Self))
704       Возвращает Cast<UClass>(Type.PinSubCategoryObject.Get())
708 Возвращает Context.NewClass
```

<a id="sym-1009943"></a>

## FKCHandler_CallFunction::RegisterNets

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 711 · function

```
void FKCHandler_CallFunction::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 711–791

```
713 Вызывает check(Node)
715 Если (UFunction* Function = FindFunction(Context, Node))
717   Объявляет — TArray<FName> DefaultToSelfParamNames;
718   Объявляет — TArray<FName> RequiresSetValue;
720   Если (Function->HasMetaData(FBlueprintMetadata::MD_DefaultToSelf))
722     Объявляет — const FName DefaltToSelfPinName = *Function->GetMetaData(FBlueprintMetadata::MD_DefaultToSelf);
724     Вызывает DefaultToSelfParamNames.Add(DefaltToSelfPinName)
726   Если (Function->HasMetaData(FBlueprintMetadata::MD_WorldContext))
728     Объявляет — UEdGraphSchema_K2 const* K2Schema = CompilerContext.GetSchema();
729     Объявляет — const bool bHasIntrinsicWorldContext = !K2Schema->IsStaticFunctionGraph(Context.SourceGraph) && FBlueprintEditorUtils::ImplementsGetWorld(Context.Blueprint);
731     Объявляет — const FName WorldContextPinName = *Function->GetMetaData(FBlueprintMetadata::MD_WorldContext);
733     Если (bHasIntrinsicWorldContext)
735       Вызывает DefaultToSelfParamNames.Add(WorldContextPinName)
737     Иначе
737       Если (!Function->HasMetaData(FBlueprintMetadata::MD_CallableWithoutWorldContext))
739         Вызывает RequiresSetValue.Add(WorldContextPinName)
743   Перебор — for (UEdGraphPin* Pin : Node->Pins)
745     Объявляет — const bool bIsConnected = (Pin->LinkedTo.Num() != 0);
748     Если (!bIsConnected && (Pin->DefaultObject == nullptr))
750       Если (DefaultToSelfParamNames.Contains(Pin->PinName) && FKismetCompilerUtilities::ValidateSelfCompatibility(Pin, Context))
752         Вызывает ensure(Pin->PinType.PinSubCategoryObject != nullptr)
753         Вызывает ensure((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) || (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface))
755         Объявляет — FBPTerminal* Term = Context.RegisterLiteral(Pin);
756         Записывает в Term->Type.PinSubCategory значение UEdGraphSchema_K2::PN_Self
757         Вызывает Context.NetMap.Add(Pin, Term)
759       Иначе
759         Если (RequiresSetValue.Contains(Pin->PinName))
761           Вызывает CompilerContext.MessageLog.Error(*NSLOCTEXT("KismetCompiler", "PinMustHaveConnection_Error", "Pin @@ must have a connection").ToString(), Pin)
767 Перебор — for (UEdGraphPin* Pin : Node->Pins)
769   Вызывает check(Pin)
771   Если ((Pin->Direction != EGPD_Input) || (Pin->LinkedTo.Num() == 0))
773     Переходит к следующей итерации — continue;
779   Если (((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface) && (Pin->LinkedTo[0]->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)) || ((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) && (Pin->LinkedTo[0]->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)))
782     Объявляет — FBPTerminal* InterfaceTerm = Context.CreateLocalTerminal();
783     Вызывает InterfaceTerm->CopyFromPin(Pin, Context.NetNameMap->MakeValidName(Pin, TEXT("CastInput")))
784     Записывает в InterfaceTerm->Source значение Node
786     Вызывает InterfaceTermMap.Add(Pin, InterfaceTerm)
790 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
```

<a id="sym-1009944"></a>

## FKCHandler_CallFunction::RegisterNet

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 793 · function

```
void FKCHandler_CallFunction::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 793–798

```
796 Объявляет — FBPTerminal* Term = Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net));
797 Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1009945"></a>

## FKCHandler_CallFunction::FindFunction

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 800 · function

```
UFunction * FKCHandler_CallFunction::FindFunction(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 800–822

```
802 Объявляет — UClass* CallingContext = GetCallingContext(Context, Node);
804 Если (CallingContext)
806   Объявляет — const UBlueprint* BlueprintContext = UBlueprint::GetBlueprintFromClass(CallingContext);
812   Если (!BlueprintContext || (BlueprintContext->bBeingCompiled && !FBlueprintCompilationManager::IsGeneratedClassLayoutReady()) || (!BlueprintContext->bBeingCompiled && !BlueprintContext->IsUpToDate()))
814     Записывает в CallingContext значение FBlueprintEditorUtils::GetMostUpToDateClass(CallingContext)
817   Объявляет — const FName FunctionName = GetFunctionNameFromNode(Node);
818   Возвращает CallingContext->FindFunctionByName(FunctionName)
821 Возвращает nullptr
```

<a id="sym-1009946"></a>

## FKCHandler_CallFunction::Transform

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 824 · function

```
void FKCHandler_CallFunction::Transform(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 824–1039

```
827 Объявляет — UK2Node_CallFunction* CallFuncNode = Cast<UK2Node_CallFunction>(Node);
828 Если (!CallFuncNode)
830   Завершает вызов без значения
833 Объявляет — const bool bIsPure = CallFuncNode->IsNodePure();
834 Объявляет — bool bIsPureAndNoUsedOutputs = false;
835 Если (bIsPure)
839   Объявляет — bool bAnyOutputsUsed = false;
840   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
842     Объявляет — UEdGraphPin* Pin = Node->Pins[PinIndex];
843     Если ((Pin->Direction == EGPD_Output) && (Pin->LinkedTo.Num() > 0))
845       Записывает в bAnyOutputsUsed значение true
846       Выходит из ближайшего цикла или switch — break;
850   Если (!bAnyOutputsUsed)
853     Записывает в bIsPureAndNoUsedOutputs значение true
857 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
860 Если (UFunction* Function = FindFunction(Context, Node))
862   Объявляет — const bool bIsLatent = Function->HasMetaData(FBlueprintMetadata::MD_Latent);
863   Если (bIsLatent)
865     Объявляет — UEdGraphPin* OldOutPin = K2Schema->FindExecutionPin(*CallFuncNode, EGPD_Output);
867     Если ((OldOutPin != NULL) && (OldOutPin->LinkedTo.Num() > 0))
870       Объявляет — UK2Node_ExecutionSequence* DummyNode = CompilerContext.SpawnIntermediateNode<UK2Node_ExecutionSequence>(CallFuncNode);
871       Вызывает DummyNode->AllocateDefaultPins()
874       Объявляет — UEdGraphPin* NewInPin = K2Schema->FindExecutionPin(*DummyNode, EGPD_Input);
875       Объявляет — UEdGraphPin* NewOutPin = K2Schema->FindExecutionPin(*DummyNode, EGPD_Output);
877       Если ((NewInPin != NULL) && (NewOutPin != NULL))
879         Вызывает CompilerContext.MessageLog.NotifyIntermediatePinCreation(NewOutPin, OldOutPin)
881         Цикл с условием — while (OldOutPin->LinkedTo.Num() > 0)
883           Объявляет — UEdGraphPin* LinkedPin = OldOutPin->LinkedTo[0];
885           Вызывает LinkedPin->BreakLinkTo(OldOutPin)
886           Вызывает LinkedPin->MakeLinkTo(NewOutPin)
889         Вызывает OldOutPin->MakeLinkTo(NewInPin)
908   Если (!bIsPureAndNoUsedOutputs && Function->NumParms > 0 && Function->HasAllFunctionFlags(FUNC_HasOutParms))
915     Объявляет — TArray<UEdGraphPin*> RemainingPins;
916     Вызывает RemainingPins.Reserve(Node->Pins.Num())
917     Перебор — for (UEdGraphPin* Pin : Node->Pins)
919       Объявляет — const bool bIsMutableContainerInput = UE::K2NodeCallFunction::Private::IsMutableContainerInput(Pin->GetFName(), Function) ;
923       Объявляет — const bool bIsNonConstReference = (!Pin->PinType.bIsConst && Pin->PinType.bIsReference) || bIsMutableContainerInput ;
928       Если (Pin->Direction == EGPD_Input && bIsNonConstReference && Pin->LinkedTo.Num() > 0)
932         Вызывает RemainingPins.Add(Pin)
936     Если (RemainingPins.Num() > 0)
938       Объявляет — FProperty* NetProperty = nullptr;
939       Объявляет — FProperty* FieldNotifyProperty = nullptr;
940       Объявляет — UEdGraphPin* PropertyObjectPin = nullptr;
941       Объявляет — UEdGraphPin* OldThenPin = CallFuncNode->GetThenPin();
948       Цикл — for (TFieldIterator<FProperty> It(Function); It; ++It)
950         Если (UE::K2NodeCallFunction::Private::FindMatchingReferencedNetOrFieldNotifyPropertyAndPin(RemainingPins, *It, NetProperty, FieldNotifyProperty, PropertyObjectPin))
952           Если (bIsPure)
957             Выходит из ближайшего цикла или switch — break;
960           Если (FieldNotifyProperty)
962             Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
963             Вызывает check(Schema)
964             Объявляет — const bool bNeedsFieldNotifyWarning = !UE::K2NodeCallFunction::Private::IsMutableContainerFunction(Function) || Schema->bEnableMutableContainerWarnings ;
969             Если (bNeedsFieldNotifyWarning)
971               Вызывает CompilerContext.MessageLog.Warning(*NSLOCTEXT("KismetCompiler", "RefFieldNotifyProperty_Warning", "@@ references a Field Notify property. The property may not be Broadcast correctly. Consider using a temporary variable.").ToString(), Node)
975           Если (NetProperty)
977             Если (UEdGraphNode* MarkPropertyDirtyNode = FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty(Context, NetProperty, PropertyObjectPin))
980               Объявляет — UEdGraphPin* NewThenPin = MarkPropertyDirtyNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
981               Объявляет — UEdGraphPin* NewInPin = MarkPropertyDirtyNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute);
983               Если (ensure(NewThenPin) && ensure(NewInPin))
985                 Если (OldThenPin)
987                   Вызывает NewThenPin->CopyPersistentDataFromOldPin(*OldThenPin)
988                   Вызывает OldThenPin->BreakAllPinLinks()
989                   Вызывает OldThenPin->MakeLinkTo(NewInPin)
991                   Записывает в OldThenPin значение NewThenPin
994                 Иначе
1000                   Если (bIsLatent)
1002                     Вызывает CompilerContext.MessageLog.Warning(*NSLOCTEXT("KismetCompiler", "LatentPushModel_Warning", "@@ is a latent node with references to a net property. The property may not be marked dirty in the correct frame.").ToString(), Node)
1005                   Объявляет — UEdGraphPin* OldInPin = CallFuncNode->FindPin(UEdGraphSchema_K2::PN_Execute);
1006                   Если (OldInPin)
1008                     Вызывает NewInPin->CopyPersistentDataFromOldPin(*OldInPin)
1009                     Вызывает OldInPin->BreakAllPinLinks()
1011                     Вызывает NewThenPin->MakeLinkTo(OldInPin)
1012                     Записывает в OldThenPin значение NewThenPin
1031         Если (RemainingPins.Num() == 0)
1033           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1009947"></a>

## FKCHandler_CallFunction::Compile

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 1041 · function

```
void FKCHandler_CallFunction::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 1041–1078

```
1043 Вызывает check(NULL != Node)
1046 Если (!UE::K2NodeCallFunction::Private::IsCalledFunctionPure(Node))
1049   Объявляет — UEdGraphPin* ExecTriggeringPin = CompilerContext.GetSchema()->FindExecutionPin(*Node, EGPD_Input);
1050   Если (ExecTriggeringPin == NULL)
1052     Вызывает CompilerContext.MessageLog.Error(*NSLOCTEXT("KismetCompiler", "NoValidExecutionPinForCallFunc_Error", "@@ must have a valid execution pin").ToString(), Node)
1053     Завершает вызов без значения
1055   Иначе
1055     Если (ExecTriggeringPin->LinkedTo.Num() == 0)
1057       Вызывает CompilerContext.MessageLog.Warning(*NSLOCTEXT("KismetCompiler", "NodeNeverExecuted_Warning", "@@ will never be executed").ToString(), Node)
1058       Завершает вызов без значения
1063 Объявляет — UEdGraphPin* SelfPin = CompilerContext.GetSchema()->FindSelfPin(*Node, EGPD_Input);
1064 Если (SelfPin && (SelfPin->LinkedTo.Num() == 0))
1066   Объявляет — FEdGraphPinType SelfType;
1067   Записывает в SelfType.PinCategory значение UEdGraphSchema_K2::PC_Object
1068   Записывает в SelfType.PinSubCategory значение UEdGraphSchema_K2::PSC_Self
1070   Если (!CompilerContext.GetSchema()->ArePinTypesCompatible(SelfType, SelfPin->PinType, Context.NewClass) && (SelfPin->DefaultObject == NULL))
1072     Вызывает CompilerContext.MessageLog.Error(*NSLOCTEXT("KismetCompiler", "PinMustHaveConnectionPruned_Error", "Pin @@ must have a connection.  Self pins cannot be connected to nodes that are culled.").ToString(), SelfPin)
1077 Вызывает CreateFunctionCallStatement(Context, Node, SelfPin)
```

<a id="sym-1009948"></a>

## FKCHandler_CallFunction::CheckIfFunctionIsCallable

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 1080 · function

```
void FKCHandler_CallFunction::CheckIfFunctionIsCallable(UFunction * Function,FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 1080–1091

```
1083 Если (!Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && (Function->GetOuter() != Context.NewClass))
1085   Объявляет — const bool bIsParentFunction = Node && Node->IsA<UK2Node_CallParentFunction>();
1086   Если (!bIsParentFunction && Function->GetName().Find(UEdGraphSchema_K2::FN_ExecuteUbergraphBase.ToString()))
1088     Вызывает CompilerContext.MessageLog.Error(*FText::Format(NSLOCTEXT("KismetCompiler", "ShouldNotCallFromBlueprint_ErrorFmt", "Function '{0}' called from @@ should not be called from a Blueprint"), FText::FromString(Function->GetName())).ToString(), Node)
```

<a id="sym-1009949"></a>

## FKCHandler_CallFunction::GetFunctionNameFromNode

Source/Editor/BlueprintGraph/Private/CallFunctionHandler.cpp, строка 1094 · function

```
FName FKCHandler_CallFunction::GetFunctionNameFromNode(UEdGraphNode * Node) const
```

AST · строки 1094–1106

```
1096 Объявляет — UK2Node_CallFunction* CallFuncNode = Cast<UK2Node_CallFunction>(Node);
1097 Если (CallFuncNode)
1099   Возвращает CallFuncNode->FunctionReference.GetMemberName()
1101 Иначе
1103   Вызывает CompilerContext.MessageLog.Error(*NSLOCTEXT("KismetCompiler", "UnableResolveFunctionName_Error", "Unable to resolve function name for @@").ToString(), Node)
1104   Возвращает NAME_None
```

<a id="sym-1009950"></a>

## FKCHandlerDelegateHelper::CheckOutputsParametersInDelegateSignature

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 40 · function

```
void FKCHandlerDelegateHelper::CheckOutputsParametersInDelegateSignature(const UFunction * SignatureFunc,const UK2Node * DelegateNode,FCompilerResultsLog & MessageLog)
```

Передаёт управление FKismetCompilerUtilities::DetectValuesReturnedByRef с аргументами SignatureFunc, DelegateNode, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FKismetCompilerUtilities::DetectValuesReturnedByRef(SignatureFunc, DelegateNode, MessageLog)
```

<a id="sym-1009951"></a>

## FKCHandlerDelegateHelper::FindAndCheckDelegateProperty

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 45 · function

```
FMulticastDelegateProperty * FKCHandlerDelegateHelper::FindAndCheckDelegateProperty(FKismetFunctionContext & Context,UK2Node_BaseMCDelegate * DelegateNode,FCompilerResultsLog & MessageLog,const UEdGraphSchema_K2 * Schema)
```

AST · строки 45–101

```
47 Вызывает check(NULL != DelegateNode)
49 Объявляет — UEdGraphPin* Pin = Schema->FindSelfPin(*DelegateNode, EEdGraphPinDirection::EGPD_Input);
50 Объявляет — UStruct* DelegateScope = Pin ? Context.GetScopeFromPinType(Pin->PinType, Context.NewClass) : NULL;
53 Если (!Pin || !DelegateScope)
55   Вызывает MessageLog.Error(*LOCTEXT("NoDelegateProperty", "Event Dispatcher has no property @@").ToString(), DelegateNode)
56   Возвращает NULL
60 Объявляет — UClass* PropertyOwnerClass = CastChecked<UClass>(DelegateScope);
61 Объявляет — FMulticastDelegateProperty* BoundProperty = NULL;
62 Цикл — for (TFieldIterator<FMulticastDelegateProperty> It(PropertyOwnerClass); It; ++It)
64   Объявляет — FMulticastDelegateProperty* Prop = *It;
65   Если (DelegateNode->GetPropertyName() == Prop->GetFName())
67     Записывает в BoundProperty значение Prop
68     Выходит из ближайшего цикла или switch — break;
72 Если (!BoundProperty)
74   Если (!FKismetCompilerUtilities::IsMissingMemberPotentiallyLoading(Context.Blueprint, DelegateNode->DelegateReference.GetMemberParentClass()))
76     Объявляет — FString const OwnerName = PropertyOwnerClass->GetName();
77     Объявляет — FString const PropName = DelegateNode->GetPropertyName().ToString();
79     Вызывает MessageLog.Error(*FText::Format(LOCTEXT("DelegateNotFoundFmt", "Could not find an event-dispatcher named \"{0}\" in '{1}'.\nMake sure '{2}' has been compiled for @@"), FText::FromString(PropName), FText::FromString(OwnerName), FText::FromString(OwnerName)).ToString(), DelegateNode)
81   Возвращает NULL
86 Объявляет — const UFunction* OrgSignature = DelegateNode->GetDelegateSignature();
87 Если (const UEdGraphPin* DelegatePin = DelegateNode->GetDelegatePin())
89   Объявляет — const UFunction* PinSignature = FMemberReference::ResolveSimpleMemberReference<UFunction>(DelegatePin->PinType.PinSubCategoryMemberReference);
90   Если (!OrgSignature || !PinSignature || !OrgSignature->IsSignatureCompatibleWith(PinSignature))
92     Вызывает MessageLog.Error(*LOCTEXT("WrongDelegate", "Wrong Event Dispatcher. Refresh node @@").ToString(), DelegateNode)
93     Возвращает NULL
97 Вызывает CheckOutputsParametersInDelegateSignature(OrgSignature, DelegateNode, MessageLog)
100 Возвращает BoundProperty
```

<a id="sym-1009952"></a>

## FKCHandlerDelegateHelper::CreateInnerTerm

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 103 · function

```
FBPTerminal * FKCHandlerDelegateHelper::CreateInnerTerm(FKismetFunctionContext & Context,UEdGraphPin * SelfPin,UEdGraphPin * NetPin,FMulticastDelegateProperty * BoundProperty,UK2Node_BaseMCDelegate * DelegateNode,FCompilerResultsLog & MessageLog)
```

AST · строки 103–131

```
105 Вызывает check(SelfPin && NetPin && BoundProperty && DelegateNode)
107 Объявляет — FBPTerminal* Term = new FBPTerminal();
108 Вызывает Context.VariableReferences.Add(Term)
109 Вызывает Term->CopyFromPin(SelfPin, BoundProperty->GetName())
110 Записывает в Term->AssociatedVarProperty значение BoundProperty
112 Объявляет — FBPTerminal** pContextTerm = Context.NetMap.Find(NetPin);
113 Если ((NULL == pContextTerm) && (SelfPin == NetPin))
115   Вызывает Context.NetMap.Add(SelfPin, Term)
116   Записывает в pContextTerm значение Context.NetMap.Find(NetPin)
119 Если (pContextTerm)
121   Если (Term != *pContextTerm)
123     Записывает в Term->Context значение *pContextTerm
126 Иначе
128   Вызывает MessageLog.Error(*FString(*LOCTEXT("FindDynamicallyBoundDelegate_Error", "Couldn't find target for dynamically bound delegate node @@").ToString()), DelegateNode)
130 Возвращает Term
```

<a id="sym-1009953"></a>

## FKCHandlerDelegateHelper::RegisterMultipleSelfAndMCDelegateProperty

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 133 · function

```
void FKCHandlerDelegateHelper::RegisterMultipleSelfAndMCDelegateProperty(FKismetFunctionContext & Context,UK2Node_BaseMCDelegate * DelegateNode,FCompilerResultsLog & MessageLog,const UEdGraphSchema_K2 * Schema,FDelegateOwnerId::FInnerTermMap & InnerTermMap)
```

AST · строки 133–160

```
136 Если (DelegateNode && Schema)
138   Объявляет — FMulticastDelegateProperty* BoundProperty = FindAndCheckDelegateProperty(Context, DelegateNode, MessageLog, Schema);
139   Если (BoundProperty)
141     Объявляет — UEdGraphPin* SelfPin = Schema->FindSelfPin(*DelegateNode, EEdGraphPinDirection::EGPD_Input);
142     Вызывает check(SelfPin)
144     Если (0 == SelfPin->LinkedTo.Num())
146       Объявляет — FBPTerminal* Term = CreateInnerTerm(Context, SelfPin, FEdGraphUtilities::GetNetFromPin(SelfPin), BoundProperty, DelegateNode, MessageLog);
147       Вызывает Context.NetMap.Add(SelfPin, Term)
148       Вызывает InnerTermMap.Add(FDelegateOwnerId(SelfPin, DelegateNode), Term)
149       Завершает вызов без значения
152     Цикл — for (int32 LinkIndex = 0; LinkIndex < SelfPin->LinkedTo.Num(); ++LinkIndex)
154       Объявляет — UEdGraphPin* NetPin = SelfPin->LinkedTo[LinkIndex];
155       Объявляет — FBPTerminal* Term = CreateInnerTerm(Context, SelfPin, NetPin, BoundProperty, DelegateNode, MessageLog);
156       Вызывает InnerTermMap.Add(FDelegateOwnerId(NetPin, DelegateNode), Term)
```

<a id="sym-1009954"></a>

## FKCHandler_AddRemoveDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 165 · function

```
void FKCHandler_AddRemoveDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 165–185

```
167 Объявляет — UK2Node_BaseMCDelegate * DelegateNode = CastChecked<UK2Node_BaseMCDelegate>(Node);
169 Вызывает FKCHandlerDelegateHelper::RegisterMultipleSelfAndMCDelegateProperty(Context, DelegateNode, CompilerContext.MessageLog, CompilerContext.GetSchema(), InnerTermMap)
171 Объявляет — UEdGraphPin* Pin = DelegateNode->GetDelegatePin();
172 Вызывает check(NULL != Pin)
173 Если (0 == Pin->LinkedTo.Num())
175   Вызывает CompilerContext.MessageLog.Error(*FString(*LOCTEXT("AddRemoveDelegate_NoDelegateInput", "Event Dispatcher pin is not connected @@").ToString()), DelegateNode)
177 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(Pin);
178 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
179 Объявляет — FBPTerminal* Term = FoundTerm ? *FoundTerm : NULL;
180 Если (NULL == Term)
182   Записывает в Term значение Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net))
183   Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1009955"></a>

## FKCHandler_AddRemoveDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 187 · function

```
void FKCHandler_AddRemoveDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 187–221

```
189 Объявляет — UK2Node_BaseMCDelegate* DelegateNode = CastChecked<UK2Node_BaseMCDelegate>(Node);
191 Объявляет — UEdGraphPin* DelegatePin = DelegateNode->GetDelegatePin();
192 Вызывает check(NULL != DelegatePin)
193 Объявляет — FBPTerminal** DelegateInputTerm = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(DelegatePin));
194 Вызывает check(DelegateInputTerm && *DelegateInputTerm)
196 Объявляет — UEdGraphPin* SelfPin = CompilerContext.GetSchema()->FindSelfPin(*DelegateNode, EEdGraphPinDirection::EGPD_Input);
197 Вызывает check(SelfPin)
199 Объявляет — TArray<UEdGraphPin*> Links = SelfPin->LinkedTo;
200 Если (!Links.Num())
202   Вызывает Links.Add(SelfPin)
205 Цикл — for (auto NetIt = Links.CreateIterator(); NetIt; ++NetIt)
207   Объявляет — UEdGraphPin* NetPin = *NetIt;
208   Вызывает check(NetPin)
210   Объявляет — FBlueprintCompiledStatement& AddStatement = Context.AppendStatementForNode(DelegateNode);
211   Записывает в AddStatement.Type значение Command
213   Объявляет — FBPTerminal** VarDelegate = InnerTermMap.Find(FDelegateOwnerId(NetPin, DelegateNode));
214   Вызывает check(VarDelegate && *VarDelegate)
215   Записывает в AddStatement.LHS значение *VarDelegate
216   Вызывает AddStatement.RHS.Add(*DelegateInputTerm)
219 Вызывает GenerateSimpleThenGoto(Context, *DelegateNode, DelegateNode->FindPin(UEdGraphSchema_K2::PN_Then))
220 Вызывает FNodeHandlingFunctor::Compile(Context, DelegateNode)
```

<a id="sym-1009956"></a>

## FKCHandler_CreateDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 223 · function

```
void FKCHandler_CreateDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 223–294

```
225 Объявляет — UK2Node_CreateDelegate * DelegateNode = CastChecked<UK2Node_CreateDelegate>(Node);
226 Вызывает check(NULL != DelegateNode)
228 Объявляет — const FName DelegateFunctionName = DelegateNode->GetFunctionName();
229 Если (DelegateFunctionName == NAME_None)
231   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoDelegateFunctionName", "@@ : missing a function/event name.").ToString(), DelegateNode)
232   Завершает вызов без значения
235 Если (!DelegateNode->GetDelegateSignature())
237   Объявляет — const FString ErrorStr = LOCTEXT("NoDelegateFunction", "@@ : unable to determine expected signature - is the delegate pin connected?").ToString();
238   Вызывает CompilerContext.MessageLog.Error(*ErrorStr, DelegateNode)
239   Завершает вызов без значения
243 Объявляет — UEdGraphPin* InputPin = DelegateNode->GetObjectInPin();
244 Вызывает check(NULL != InputPin)
246 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(InputPin);
248 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
249 Объявляет — FBPTerminal* InputObjTerm = FoundTerm ? *FoundTerm : NULL;
250 Если (NULL == InputObjTerm)
252   Если (InputPin->LinkedTo.Num() == 0)
254     Записывает в InputObjTerm значение Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal)
255     Записывает в InputObjTerm->Name значение Context.NetNameMap->MakeValidName(Net)
256     Записывает в InputObjTerm->Type.PinSubCategory значение UEdGraphSchema_K2::PN_Self
258   Иначе
260     Записывает в InputObjTerm значение Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net))
263   Вызывает Context.NetMap.Add(Net, InputObjTerm)
268 Объявляет — UEdGraphPin* OutPin = DelegateNode->GetDelegateOutPin();
269 Вызывает check(NULL != OutPin)
270 Если (!OutPin->LinkedTo.Num())
272   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoDelegateSignature", "No delegate signature @@").ToString(), DelegateNode)
273   Завершает вызов без значения
275 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(OutPin);
277 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
278 Объявляет — FBPTerminal* OutDelegateTerm = FoundTerm ? *FoundTerm : NULL;
279 Если (NULL == OutDelegateTerm)
281   Записывает в OutDelegateTerm значение Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net))
282   Если (NULL == FMemberReference::ResolveSimpleMemberReference<UFunction>(OutDelegateTerm->Type.PinSubCategoryMemberReference))
284     Вызывает FMemberReference::FillSimpleMemberReference<UFunction>(DelegateNode->GetDelegateSignature(), OutDelegateTerm->Type.PinSubCategoryMemberReference)
286   Если (NULL == FMemberReference::ResolveSimpleMemberReference<UFunction>(OutDelegateTerm->Type.PinSubCategoryMemberReference))
288     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("UnconnectedDelegateSig", "Event Dispatcher has no signature @@").ToString(), OutPin)
289     Завершает вызов без значения
291   Вызывает Context.NetMap.Add(Net, OutDelegateTerm)
```

<a id="sym-1009957"></a>

## FKCHandler_CreateDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 296 · function

```
void FKCHandler_CreateDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 296–332

```
298 Объявляет — UK2Node_CreateDelegate * DelegateNode = CastChecked<UK2Node_CreateDelegate>(Node);
299 Вызывает check(NULL != DelegateNode)
301 Объявляет — FBlueprintCompiledStatement& Statement = Context.AppendStatementForNode(Node);
302 Записывает в Statement.Type значение KCST_BindDelegate
305 Объявляет — UEdGraphPin* OutPin = DelegateNode->GetDelegateOutPin();
306 Вызывает check(NULL != OutPin)
307 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(OutPin);
308 Вызывает check(NULL != Net)
309 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
310 Вызывает check(FoundTerm && *FoundTerm)
311 Записывает в Statement.LHS значение *FoundTerm
315 Объявляет — FBPTerminal* DelegateNameTerm = Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal);
316 Записывает в DelegateNameTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Name
317 Записывает в DelegateNameTerm->Name значение DelegateNode->GetFunctionName().ToString()
318 Записывает в DelegateNameTerm->bIsLiteral значение true
319 Вызывает Statement.RHS.Add(DelegateNameTerm)
323 Объявляет — UEdGraphPin* InputPin = DelegateNode->GetObjectInPin();
324 Вызывает check(NULL != InputPin)
325 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(InputPin);
326 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
327 Вызывает check(FoundTerm && *FoundTerm)
328 Вызывает Statement.RHS.Add(*FoundTerm)
331 Вызывает FNodeHandlingFunctor::Compile(Context, Node)
```

<a id="sym-1009958"></a>

## FKCHandler_ClearDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 334 · function

```
void FKCHandler_ClearDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 334–338

```
336 Объявляет — UK2Node_ClearDelegate * DelegateNode = CastChecked<UK2Node_ClearDelegate>(Node);
337 Вызывает FKCHandlerDelegateHelper::RegisterMultipleSelfAndMCDelegateProperty(Context, DelegateNode, CompilerContext.MessageLog, CompilerContext.GetSchema(), InnerTermMap)
```

<a id="sym-1009959"></a>

## FKCHandler_ClearDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 340 · function

```
void FKCHandler_ClearDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 340–368

```
342 Объявляет — UK2Node_BaseMCDelegate* DelegateNode = CastChecked<UK2Node_BaseMCDelegate>(Node);
344 Объявляет — UEdGraphPin* SelfPin = CompilerContext.GetSchema()->FindSelfPin(*DelegateNode, EEdGraphPinDirection::EGPD_Input);
345 Вызывает check(SelfPin)
347 Объявляет — TArray<UEdGraphPin*> Links = SelfPin->LinkedTo;
348 Если (!Links.Num())
350   Вызывает Links.Add(SelfPin)
353 Цикл — for (auto NetIt = Links.CreateIterator(); NetIt; ++NetIt)
355   Объявляет — UEdGraphPin* NetPin = *NetIt;
356   Вызывает check(NetPin)
358   Объявляет — FBlueprintCompiledStatement& AddStatement = Context.AppendStatementForNode(DelegateNode);
359   Записывает в AddStatement.Type значение KCST_ClearMulticastDelegate
361   Объявляет — FBPTerminal** VarDelegate = InnerTermMap.Find(FDelegateOwnerId(NetPin, DelegateNode));
362   Вызывает check(VarDelegate && *VarDelegate)
363   Записывает в AddStatement.LHS значение *VarDelegate
366 Вызывает GenerateSimpleThenGoto(Context, *DelegateNode, DelegateNode->FindPin(UEdGraphSchema_K2::PN_Then))
367 Вызывает FNodeHandlingFunctor::Compile(Context, DelegateNode)
```

<a id="sym-1009960"></a>

## FKCHandler_CallDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 373 · function

```
void FKCHandler_CallDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 373–379

```
375 Объявляет — UK2Node_CallDelegate * DelegateNode = CastChecked<UK2Node_CallDelegate>(Node);
376 Вызывает FKCHandlerDelegateHelper::RegisterMultipleSelfAndMCDelegateProperty(Context, DelegateNode, CompilerContext.MessageLog, CompilerContext.GetSchema(), InnerTermMap)
378 Вызывает FKCHandler_CallFunction::RegisterNets(Context, Node)
```

<a id="sym-1009961"></a>

## FKCHandler_CallDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 381 · function

```
void FKCHandler_CallDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 381–433

```
383 Вызывает check(Node)
384 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
385 Объявляет — const UFunction* SignatureFunction = FindFunction(Context, Node);
386 Если (!SignatureFunction)
388   Объявляет — UK2Node_CallDelegate* DelegateNode = CastChecked<UK2Node_CallDelegate>(Node);
389   Если (!FKismetCompilerUtilities::IsMissingMemberPotentiallyLoading(Context.Blueprint, DelegateNode->DelegateReference.GetMemberParentClass()))
391     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("CallDelegateNoSignature_Error", "Cannot find signature function for @@").ToString(), Node)
393   Завершает вызов без значения
396 Если (SignatureFunction->HasMetaData(FBlueprintMetadata::MD_DefaultToSelf))
398   Вызывает CompilerContext.MessageLog.Error( *FText::Format( LOCTEXT("CallDelegateWrongMeta_ErrorFmt", "Signature function should not have {0} metadata. @@"), FText::FromString(FBlueprintMetadata::MD_DefaultToSelf.ToString()) ).ToString(), Node )
405   Завершает вызов без значения
408 Если (SignatureFunction->HasMetaData(FBlueprintMetadata::MD_WorldContext))
410   Вызывает CompilerContext.MessageLog.Error( *FText::Format( LOCTEXT("CallDelegateWrongMeta_ErrorFmt", "Signature function should not have {0} metadata. @@"), FText::FromString(FBlueprintMetadata::MD_WorldContext.ToString()) ).ToString(), Node )
417   Завершает вызов без значения
420 Если (SignatureFunction->HasMetaData(FBlueprintMetadata::MD_AutoCreateRefTerm))
422   Вызывает CompilerContext.MessageLog.Error( *FText::Format( LOCTEXT("CallDelegateWrongMeta_ErrorFmt", "Signature function should not have {0} metadata. @@"), FText::FromString(FBlueprintMetadata::MD_AutoCreateRefTerm.ToString()) ).ToString(), Node )
429   Завершает вызов без значения
432 Вызывает FKCHandler_CallFunction::Compile(Context, Node)
```

<a id="sym-1009962"></a>

## FKCHandler_CallDelegate::FindFunction

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 435 · function

```
UFunction * FKCHandler_CallDelegate::FindFunction(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 435–442

```
437 Объявляет — const UK2Node_CallDelegate* DelegateNode = CastChecked<UK2Node_CallDelegate>(Node);
438 Объявляет — const UClass* TestClass = Context.NewClass;
439 Вызывает check(TestClass)
440 Объявляет — const bool bIsSkeletonClass = TestClass->HasAnyFlags(RF_Transient) && TestClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint);
441 Возвращает DelegateNode->GetDelegateSignature(!bIsSkeletonClass)
```

<a id="sym-1009963"></a>

## FKCHandler_CallDelegate::AdditionalCompiledStatementHandling

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.cpp, строка 444 · function

```
void FKCHandler_CallDelegate::AdditionalCompiledStatementHandling(FKismetFunctionContext & Context,UEdGraphNode * Node,FBlueprintCompiledStatement & Statement)
```

AST · строки 444–482

```
446 Если (NULL == Statement.FunctionContext)
448   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("CallDelegateNoContext_Error", "Call delegate has no context. @@").ToString(), Node)
449   Завершает вызов без значения
452 Вызывает check(NULL != Statement.FunctionToCall)
453 Если (UClass* FunctionOwner = Statement.FunctionToCall->GetOwnerClass())
455   Если (FunctionOwner != FunctionOwner->GetAuthoritativeClass())
457     Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("CallDelegateWrongOwner", "Signature on delegate doesn't belong to authoritative class. @@").ToString(), Node)
461 Объявляет — const UK2Node_BaseMCDelegate* DelegateNode = CastChecked<UK2Node_BaseMCDelegate>(Node);
465 Объявляет — FBPTerminal** VarDelegate = NULL;
466 Перебор — for (auto Pair : Context.NetMap)
468   Если (Pair.Value == Statement.FunctionContext)
470     Вызывает check(Pair.Key)
471     Записывает в VarDelegate значение InnerTermMap.Find(FDelegateOwnerId(Pair.Key, DelegateNode))
472     Если (VarDelegate && *VarDelegate)
474       Выходит из ближайшего цикла или switch — break;
478 Вызывает check(VarDelegate && *VarDelegate)
480 Записывает в Statement.FunctionContext значение *VarDelegate
481 Записывает в Statement.Type значение KCST_CallDelegate
```

<a id="sym-1009964"></a>

## FDelegateOwnerId::FDelegateOwnerId

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 29 · function

```
FDelegateOwnerId::FDelegateOwnerId(const class UEdGraphPin * InOutputPin,const class UK2Node_BaseMCDelegate * InDelegateNode)
```

AST · строки 29–33

```
30 Инициализирует — : OutputPin(InOutputPin), DelegateNode(InDelegateNode)
32 Вызывает ensure(OutputPin && DelegateNode)
```

<a id="sym-1009965"></a>

## FDelegateOwnerId::operator ==

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 35 · function

```
bool FDelegateOwnerId::operator ==(const FDelegateOwnerId & Other) const
```

AST · строки 35–38

```
37 Возвращает (Other.OutputPin == OutputPin) && (Other.DelegateNode == DelegateNode)
```

<a id="sym-1009966"></a>

## GetTypeHash

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 40 · function

```
uint32 GetTypeHash(const FDelegateOwnerId & DelegateOwnerId)
```

AST · строки 40–43

```
42 Возвращает FCrc::MemCrc_DEPRECATED(&DelegateOwnerId,sizeof(FDelegateOwnerId))
```

<a id="sym-1009967"></a>

## FKCHandler_AddRemoveDelegate::FKCHandler_AddRemoveDelegate

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 54 · function

```
FKCHandler_AddRemoveDelegate::FKCHandler_AddRemoveDelegate(FKismetCompilerContext & InCompilerContext,EKismetCompiledStatementType InCommand)
```

AST · строки 54–58

```
55 Инициализирует — : FNodeHandlingFunctor(InCompilerContext) , Command(InCommand)
57 Пустое тело функции.
```

<a id="sym-1009968"></a>

## FKCHandler_AddRemoveDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 60 · prototype

```
void FKCHandler_AddRemoveDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009954)

<a id="sym-1009969"></a>

## FKCHandler_AddRemoveDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 61 · prototype

```
void FKCHandler_AddRemoveDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009955)

<a id="sym-1009970"></a>

## FKCHandler_CreateDelegate::FKCHandler_CreateDelegate

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 70 · function

```
FKCHandler_CreateDelegate::FKCHandler_CreateDelegate(FKismetCompilerContext & InCompilerContext)
```

AST · строки 70–73

```
71 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
72 Пустое тело функции.
```

<a id="sym-1009971"></a>

## FKCHandler_CreateDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 75 · prototype

```
void FKCHandler_CreateDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009956)

<a id="sym-1009972"></a>

## FKCHandler_CreateDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 76 · prototype

```
void FKCHandler_CreateDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009957)

<a id="sym-1009973"></a>

## FKCHandler_ClearDelegate::FKCHandler_ClearDelegate

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 87 · function

```
FKCHandler_ClearDelegate::FKCHandler_ClearDelegate(FKismetCompilerContext & InCompilerContext)
```

AST · строки 87–90

```
88 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
89 Пустое тело функции.
```

<a id="sym-1009974"></a>

## FKCHandler_ClearDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 92 · prototype

```
void FKCHandler_ClearDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009958)

<a id="sym-1009975"></a>

## FKCHandler_ClearDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 93 · prototype

```
void FKCHandler_ClearDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009959)

<a id="sym-1009976"></a>

## FKCHandler_CallDelegate::FKCHandler_CallDelegate

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 104 · function

```
FKCHandler_CallDelegate::FKCHandler_CallDelegate(FKismetCompilerContext & InCompilerContext)
```

AST · строки 104–107

```
105 Инициализирует — : FKCHandler_CallFunction(InCompilerContext)
106 Пустое тело функции.
```

<a id="sym-1009977"></a>

## FKCHandler_CallDelegate::RegisterNets

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 109 · prototype

```
void FKCHandler_CallDelegate::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009960)

<a id="sym-1009978"></a>

## FKCHandler_CallDelegate::Compile

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 110 · prototype

```
void FKCHandler_CallDelegate::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009961)

<a id="sym-1009979"></a>

## FKCHandler_CallDelegate::FindFunction

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 111 · prototype

```
UFunction * FKCHandler_CallDelegate::FindFunction(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009962)

<a id="sym-1009980"></a>

## FKCHandler_CallDelegate::CheckIfFunctionIsCallable

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 112 · function

```
void FKCHandler_CallDelegate::CheckIfFunctionIsCallable(UFunction * Function,FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1009981"></a>

## FKCHandler_CallDelegate::AdditionalCompiledStatementHandling

Source/Editor/BlueprintGraph/Private/DelegateNodeHandlers.h, строка 113 · prototype

```
void FKCHandler_CallDelegate::AdditionalCompiledStatementHandling(FKismetFunctionContext & Context,UEdGraphNode * Node,FBlueprintCompiledStatement & Statement)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009963)

<a id="sym-1009982"></a>

## FKCHandler_DynamicCast::RegisterNets

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.cpp, строка 34 · function

```
void FKCHandler_DynamicCast::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 34–54

```
36 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
38 Если (const UK2Node_DynamicCast* DynamicCastNode = Cast<UK2Node_DynamicCast>(Node))
40   Объявляет — UEdGraphPin* BoolSuccessPin = DynamicCastNode->GetBoolSuccessPin();
43   Если (BoolSuccessPin == nullptr)
46     Объявляет — FBPTerminal* BoolTerm = Context.CreateLocalTerminal();
47     Записывает в BoolTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Boolean
48     Записывает в BoolTerm->Source значение Node
49     Записывает в BoolTerm->Name значение Context.NetNameMap->MakeValidName(Node, TEXT("CastSuccess"))
50     Вызывает BoolTermMap.Add(Node, BoolTerm)
```

<a id="sym-1009983"></a>

## FKCHandler_DynamicCast::RegisterNet

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.cpp, строка 56 · function

```
void FKCHandler_DynamicCast::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 56–60

```
58 Объявляет — FBPTerminal* Term = Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net));
59 Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1009984"></a>

## FKCHandler_DynamicCast::Compile

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.cpp, строка 62 · function

```
void FKCHandler_DynamicCast::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 62–185

```
64 Объявляет — const UK2Node_DynamicCast* DynamicCastNode = CastChecked<UK2Node_DynamicCast>(Node);
66 Если (DynamicCastNode->TargetType == NULL)
68   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("BadCastNoTargetType_Error", "Node @@ has an invalid target type, please delete and recreate it").ToString(), Node)
72 Объявляет — UEdGraphPin* SourceObjectPin = DynamicCastNode->GetCastSourcePin();
73 Объявляет — UEdGraphPin* PinToTry = FEdGraphUtilities::GetNetFromPin(SourceObjectPin);
74 Объявляет — FBPTerminal** ObjectToCast = Context.NetMap.Find(PinToTry);
76 Если (!ObjectToCast)
78   Записывает в ObjectToCast значение Context.LiteralHackMap.Find(PinToTry)
80   Если (!ObjectToCast || !(*ObjectToCast))
82     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InvalidConnectionOnNode_Error", "Node @@ has an invalid connection on @@").ToString(), Node, SourceObjectPin)
83     Завершает вызов без значения
88 Объявляет — const UEdGraphPin* CastOutputPin = DynamicCastNode->GetCastResultPin();
89 Если ( !CastOutputPin )
91   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InvalidDynamicCastClass_Error", "Node @@ has an invalid target class").ToString(), Node)
92   Завершает вызов без значения
95 Объявляет — FBPTerminal** CastResultTerm = Context.NetMap.Find(CastOutputPin);
96 Если (!CastResultTerm || !(*CastResultTerm))
98   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InvalidDynamicCastClass_CompilerError", "Node @@ has an invalid target class. (Inner compiler error?)").ToString(), Node)
99   Завершает вызов без значения
103 Объявляет — FBPTerminal* ClassTerm = Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal);
104 Записывает в ClassTerm->Name значение DynamicCastNode->TargetType->GetName()
105 Записывает в ClassTerm->bIsLiteral значение true
106 Записывает в ClassTerm->Source значение Node
107 Записывает в ClassTerm->ObjectLiteral значение DynamicCastNode->TargetType
108 Записывает в ClassTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Class
110 Объявляет — UClass const* const InputObjClass = Cast<UClass>((*ObjectToCast)->Type.PinSubCategoryObject.Get());
111 Объявляет — UClass const* const OutputObjClass = Cast<UClass>((*CastResultTerm)->Type.PinSubCategoryObject.Get());
113 Объявляет — const bool bIsOutputInterface = ((OutputObjClass != NULL) && OutputObjClass->HasAnyClassFlags(CLASS_Interface));
114 Объявляет — const bool bIsInputInterface = ((InputObjClass != NULL) && InputObjClass->HasAnyClassFlags(CLASS_Interface));
116 Объявляет — EKismetCompiledStatementType CastOpType = KCST_DynamicCast;
117 Если (bIsInputInterface)
119   Если (bIsOutputInterface)
121     Записывает в CastOpType значение KCST_CrossInterfaceCast
123   Иначе
125     Записывает в CastOpType значение KCST_CastInterfaceToObj
128 Иначе
128   Если (bIsOutputInterface)
130     Записывает в CastOpType значение KCST_CastObjToInterface
133 Если (KCST_MetaCast == CastType)
135   Если (bIsInputInterface || bIsOutputInterface)
137     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InvalidClassDynamicCastClass_Error", "Node @@ has an invalid target class. Interfaces are not supported.").ToString(), Node)
138     Завершает вызов без значения
140   Записывает в CastOpType значение KCST_MetaCast
144 Объявляет — FBlueprintCompiledStatement& CastStatement = Context.AppendStatementForNode(Node);
145 Записывает в CastStatement.Type значение CastOpType
146 Записывает в CastStatement.LHS значение *CastResultTerm
147 Вызывает CastStatement.RHS.Add(ClassTerm)
148 Вызывает CastStatement.RHS.Add(*ObjectToCast)
150 Объявляет — FBPTerminal** BoolSuccessTerm = nullptr;
151 Если (UEdGraphPin* BoolSuccessPin = DynamicCastNode->GetBoolSuccessPin())
153   Записывает в BoolSuccessTerm значение Context.NetMap.Find(BoolSuccessPin)
155 Иначе
157   Записывает в BoolSuccessTerm значение BoolTermMap.Find(DynamicCastNode)
159 Вызывает check(BoolSuccessTerm != nullptr)
162 Объявляет — FBlueprintCompiledStatement& CheckResultStatement = Context.AppendStatementForNode(Node);
163 Записывает в CheckResultStatement.Type значение KCST_ObjectToBool
164 Записывает в CheckResultStatement.LHS значение *BoolSuccessTerm
165 Вызывает CheckResultStatement.RHS.Add(*CastResultTerm)
167 Объявляет — UEdGraphPin* SuccessExecPin = DynamicCastNode->GetValidCastPin();
168 Объявляет — bool const bIsPureCast = (SuccessExecPin == nullptr);
169 Если (!bIsPureCast)
171   Объявляет — UEdGraphPin* FailurePin = DynamicCastNode->GetInvalidCastPin();
172   Вызывает check(FailurePin != nullptr)
174   Объявляет — FBlueprintCompiledStatement& FailCastGoto = Context.AppendStatementForNode(Node);
175   Записывает в FailCastGoto.Type значение KCST_GotoIfNot
176   Записывает в FailCastGoto.LHS значение *BoolSuccessTerm
177   Вызывает Context.GotoFixupRequestMap.Add(&FailCastGoto, FailurePin)
180   Объявляет — FBlueprintCompiledStatement& SuccessCastGoto = Context.AppendStatementForNode(Node);
181   Записывает в SuccessCastGoto.Type значение KCST_UnconditionalGoto
182   Записывает в SuccessCastGoto.LHS значение *BoolSuccessTerm
183   Вызывает Context.GotoFixupRequestMap.Add(&SuccessCastGoto, SuccessExecPin)
```

<a id="sym-1009985"></a>

## FKCHandler_DynamicCast::FKCHandler_DynamicCast

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.h, строка 25 · function

```
FKCHandler_DynamicCast::FKCHandler_DynamicCast(FKismetCompilerContext & InCompilerContext,EKismetCompiledStatementType InCastType)
```

AST · строки 25–29

```
26 Инициализирует — : FNodeHandlingFunctor(InCompilerContext) , CastType(InCastType)
28 Пустое тело функции.
```

<a id="sym-1009986"></a>

## FKCHandler_DynamicCast::RegisterNets

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.h, строка 31 · prototype

```
void FKCHandler_DynamicCast::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009982)

<a id="sym-1009987"></a>

## FKCHandler_DynamicCast::RegisterNet

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.h, строка 32 · prototype

```
void FKCHandler_DynamicCast::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009983)

<a id="sym-1009988"></a>

## FKCHandler_DynamicCast::Compile

Source/Editor/BlueprintGraph/Private/DynamicCastHandler.h, строка 33 · prototype

```
void FKCHandler_DynamicCast::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009984)

<a id="sym-1009989"></a>

## UE::EdGraphSchemaK2::Private::GetAuthoritativeClass

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 126 · function

```
UClass * UE::EdGraphSchemaK2::Private::GetAuthoritativeClass(const TProperty & Property)
```

AST · строки 126–165

```
128 Объявляет — UClass* PropertyClass = nullptr;
129 Если (std::is_same_v<TProperty, FObjectPropertyBase>)
131   Записывает в PropertyClass значение Property.PropertyClass
133 Иначе
133   Если (std::is_same_v<TProperty, FSoftObjectProperty>)
135     Записывает в PropertyClass значение Property.PropertyClass
137   Иначе
137     Если (std::is_same_v<TProperty, FInterfaceProperty>)
139       Записывает в PropertyClass значение Property.InterfaceClass
141     Иначе
141       Если (std::is_same_v<TProperty, FClassProperty>)
143         Записывает в PropertyClass значение Property.MetaClass
145       Иначе
145         Если (std::is_same_v<TProperty, FSoftClassProperty>)
147           Записывает в PropertyClass значение Property.MetaClass
149         Иначе
151           Операция — static_assert(TAlwaysFalse<TProperty>, "Invalid property used.");
154 Если (PropertyClass && PropertyClass->ClassGeneratedBy)
156   Записывает в PropertyClass значение PropertyClass->GetAuthoritativeClass()
159 Если (PropertyClass && FKismetEditorUtilities::IsClassABlueprintSkeleton(PropertyClass))
161   Вызывает UE_LOGF(LogBlueprint, Warning, "'%ls' is a skeleton class. SubCategoryObject will serialize to a null value.", *PropertyClass->GetFullName())
164 Возвращает PropertyClass
```

<a id="sym-1009990"></a>

## GatherPinsImpl::FromAssetData

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 287 · prototype

```
TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> GatherPinsImpl::FromAssetData(const FAssetData & InAsset,FName CategoryName,EObjectReferenceType ReferenceType)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009996)

<a id="sym-1009991"></a>

## GatherPinsImpl::FromObject

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 288 · prototype

```
TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> GatherPinsImpl::FromObject(UField * Field,FName CategoryName,EObjectReferenceType ReferenceType)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009997)

<a id="sym-1009992"></a>

## GatherPinsImpl::SortPinTypes

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 289 · prototype

```
void GatherPinsImpl::SortPinTypes(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & PinArray)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009998)

<a id="sym-1009993"></a>

## GatherPinsImpl::FindEnums

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 291 · prototype

```
void GatherPinsImpl::FindEnums(const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> & Owner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1010000)

<a id="sym-1009994"></a>

## GatherPinsImpl::FindStructs

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 292 · prototype

```
void GatherPinsImpl::FindStructs(const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> & Owner)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010001)

<a id="sym-1009995"></a>

## GatherPinsImpl::FindObjectsAndInterfaces

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 293 · prototype

```
void GatherPinsImpl::FindObjectsAndInterfaces(const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> & ObjectsOwner,const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> & InterfacesOwner)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010002)

<a id="sym-1009996"></a>

## GatherPinsImpl::FromAssetData

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 296 · function

```
TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> GatherPinsImpl::FromAssetData(const FAssetData & InAsset,FName CategoryName,EObjectReferenceType ReferenceType)
```

AST · строки 296–305

```
298 Возвращает MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>( FText::FromString(FName::NameToDisplayString(InAsset.AssetName.ToString(), false)) , CategoryName , InAsset , FText::FromString(InAsset.GetObjectPathString()) , false , (uint8)ReferenceType)
```

<a id="sym-1009997"></a>

## GatherPinsImpl::FromObject

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 307 · function

```
TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> GatherPinsImpl::FromObject(UField * Field,FName CategoryName,EObjectReferenceType ReferenceType)
```

AST · строки 307–315

```
309 Возвращает MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>( CategoryName , Field , Field->GetToolTipText() , false , (uint8)ReferenceType)
```

<a id="sym-1009998"></a>

## GatherPinsImpl::SortPinTypes

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 317 · function

```
void GatherPinsImpl::SortPinTypes(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & PinArray)
```

AST · строки 317–324

```
319 Вызывает PinArray.Sort( [](const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& A, const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& B) { return A->GetCachedDescriptionString().Compare(B->GetCachedDescriptionString()) < 0; })
```

<a id="sym-1009999"></a>

## GatherPinsImpl::SortPinTypes::__anon438ebf540102

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 321 · function

```
GatherPinsImpl::SortPinTypes::__anon438ebf540102(const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& A, const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& B)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — []
322 Возвращает A->GetCachedDescriptionString().Compare(B->GetCachedDescriptionString()) < 0
```

<a id="sym-1010000"></a>

## GatherPinsImpl::FindEnums

Source/Editor/BlueprintGraph/Private/EdGraphSchema_K2.cpp, строка 326 · function

```
void GatherPinsImpl::FindEnums(const TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> & Owner)
```

AST · строки 326–361

```
328 Объявляет — TSet<FTopLevelAssetPath> ProcessedAssets;
330 Вызывает check(Owner->bReadOnly)
332 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
334   Объявляет — UEnum* CurrentEnum = *EnumIt;
335   Вызывает ProcessedAssets.Add(FTopLevelAssetPath(CurrentEnum))
336   Если (UEdGraphSchema_K2::IsAllowableBlueprintVariableType(CurrentEnum))
338     Вызывает Owner->Children.Emplace( FromObject(CurrentEnum , UEdGraphSchema_K2::PC_Byte , EObjectReferenceType::NotAnObject))
345 Объявляет — TArray<FAssetData> AssetData;
346 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
347 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UUserDefinedEnum::StaticClass()->GetClassPathName(), AssetData)
349 Перебор — for (const FAssetData& Asset : AssetData)
351   Если (Asset.IsValid() && !ProcessedAssets.Contains(FTopLevelAssetPath(Asset.PackageName, Asset.AssetName)))
353     Вызывает Owner->Children.Emplace( FromAssetData(Asset , UEdGraphSchema_K2::PC_Byte , EObjectReferenceType::NotAnObject))
360 Вызывает SortPinTypes(Owner->Children)
```

