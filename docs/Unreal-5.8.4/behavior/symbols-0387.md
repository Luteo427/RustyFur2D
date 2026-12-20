# Записи 386001–387000

[По модулям](README.md) · [Предыдущий том](symbols-0386.md) · [Следующий том](symbols-0388.md)

<a id="sym-386001"></a>

## UNiagaraNodeUsageSelector::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 31 · prototype

```
void UNiagaraNodeUsageSelector::OnPinRemoved(UEdGraphPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385987)

<a id="sym-386002"></a>

## UNiagaraNodeUsageSelector::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 32 · prototype

```
FText UNiagaraNodeUsageSelector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385996)

<a id="sym-386003"></a>

## UNiagaraNodeUsageSelector::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 36 · prototype

```
void UNiagaraNodeUsageSelector::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385978)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-386004"></a>

## UNiagaraNodeUsageSelector::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 37 · prototype

```
bool UNiagaraNodeUsageSelector::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385975)

<a id="sym-386005"></a>

## UNiagaraNodeUsageSelector::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 38 · prototype

```
void UNiagaraNodeUsageSelector::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385976)

<a id="sym-386006"></a>

## UNiagaraNodeUsageSelector::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 39 · prototype

```
void UNiagaraNodeUsageSelector::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385981)

<a id="sym-386007"></a>

## UNiagaraNodeUsageSelector::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 40 · prototype

```
bool UNiagaraNodeUsageSelector::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385982)

<a id="sym-386008"></a>

## UNiagaraNodeUsageSelector::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 41 · prototype

```
bool UNiagaraNodeUsageSelector::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385983)

<a id="sym-386009"></a>

## UNiagaraNodeUsageSelector::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 42 · prototype

```
bool UNiagaraNodeUsageSelector::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385984)

<a id="sym-386010"></a>

## UNiagaraNodeUsageSelector::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 43 · prototype

```
UEdGraphPin * UNiagaraNodeUsageSelector::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385979)

<a id="sym-386011"></a>

## UNiagaraNodeUsageSelector::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 44 · prototype

```
void UNiagaraNodeUsageSelector::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385980)

<a id="sym-386012"></a>

## UNiagaraNodeUsageSelector::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 48 · prototype

```
FGuid UNiagaraNodeUsageSelector::AddOutput(FNiagaraTypeDefinition Type,const FName & Name)
```

[Разбор связанной реализации](symbols-0386.md#sym-385986)

Комментарий исходника

```
Helper function to create a variable to add to the OutputVars and FGuid to add to OutputVarGuids.
```

<a id="sym-386013"></a>

## UNiagaraNodeUsageSelector::AttemptUpdatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 50 · prototype

```
void UNiagaraNodeUsageSelector::AttemptUpdatePins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385964)

<a id="sym-386014"></a>

## UNiagaraNodeUsageSelector::AreInputPinsOutdated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 51 · prototype

```
bool UNiagaraNodeUsageSelector::AreInputPinsOutdated() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385972)

<a id="sym-386015"></a>

## UNiagaraNodeUsageSelector::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 54 · prototype

```
TArray<int32> UNiagaraNodeUsageSelector::GetOptionValues() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385965)

Комментарий исходника

```
Retrieves option values. Required to determine separator entries since we no longer have case information after pin creation.
```

<a id="sym-386016"></a>

## UNiagaraNodeUsageSelector::AddOptionPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 58 · prototype

```
void UNiagaraNodeUsageSelector::AddOptionPin(const FNiagaraVariable & OutputVariable,int32 Value,int32 InsertionSlot=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0386.md#sym-385963)

Комментарий исходника

```
Use this function to add an option pin in allocation or insertion. Optionally at a specific slot.
```

<a id="sym-386017"></a>

## UNiagaraNodeUsageSelector::AreInputCaseLabelsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 60 · function

```
bool UNiagaraNodeUsageSelector::AreInputCaseLabelsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-386018"></a>

## UNiagaraNodeUsageSelector::OnInputCaseLabelSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 61 · function

```
void UNiagaraNodeUsageSelector::OnInputCaseLabelSubmitted(const FText & Text,ETextCommit::Type Arg,int32 OptionValue) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-386019"></a>

## UNiagaraNodeUsageSelector::VerifyCaseLabelCandidate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 62 · prototype

```
bool UNiagaraNodeUsageSelector::VerifyCaseLabelCandidate(const FText & InCandidate,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385967)

<a id="sym-386020"></a>

## UNiagaraNodeUsageSelector::GetInputCaseTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 64 · function

```
FText UNiagaraNodeUsageSelector::GetInputCaseTooltip(int32 Case) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FText::GetEmpty()
```

<a id="sym-386021"></a>

## UNiagaraNodeUsageSelector::GetInputCaseButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 65 · prototype

```
FText UNiagaraNodeUsageSelector::GetInputCaseButtonTooltip(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385968)

<a id="sym-386022"></a>

## UNiagaraNodeUsageSelector::OnInputCaseTooltipSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 66 · function

```
void UNiagaraNodeUsageSelector::OnInputCaseTooltipSubmitted(const FText & Text,ETextCommit::Type Arg,int32 OptionValue) const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-386023"></a>

## UNiagaraNodeUsageSelector::GetInputCaseContextOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 68 · function

```
TSharedRef<SWidget> UNiagaraNodeUsageSelector::GetInputCaseContextOptions(int32 Case)
```

AST · строки 68–68

```
68 Возвращает SNullWidget::NullWidget
```

<a id="sym-386024"></a>

## UNiagaraNodeUsageSelector::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 71 · prototype

```
FString UNiagaraNodeUsageSelector::GetInputCaseName(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385969)

Комментарий исходника

```
Used to determine the text for the separators
```

<a id="sym-386025"></a>

## UNiagaraNodeUsageSelector::GetInputCaseNameAsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 72 · prototype

```
FText UNiagaraNodeUsageSelector::GetInputCaseNameAsText(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385970)

<a id="sym-386026"></a>

## UNiagaraNodeUsageSelector::GetOptionPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 75 · prototype

```
FName UNiagaraNodeUsageSelector::GetOptionPinName(const FNiagaraVariable & Variable,int32 Value) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385971)

Комментарий исходника

```
Ideally we wouldn't need this due to the separators but to maintain backwards compatibility pin names needs to stay consistent with what they were
```

<a id="sym-386027"></a>

## UNiagaraNodeUsageSelector::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 78 · prototype

```
void UNiagaraNodeUsageSelector::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385990)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-386028"></a>

## UNiagaraNodeUsageSelector::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 79 · prototype

```
bool UNiagaraNodeUsageSelector::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385993)

<a id="sym-386029"></a>

## UNiagaraNodeUsageSelector::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 80 · prototype

```
bool UNiagaraNodeUsageSelector::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385994)

<a id="sym-386030"></a>

## UNiagaraNodeUsageSelector::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 81 · function

```
bool UNiagaraNodeUsageSelector::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-386031"></a>

## UNiagaraNodeUsageSelector::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 82 · prototype

```
bool UNiagaraNodeUsageSelector::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385962)

<a id="sym-386032"></a>

## UNiagaraNodeUsageSelector::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 91 · prototype

```
void UNiagaraNodeUsageSelector::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385989)

Комментарий исходника

```
private UNiagaraNodeWithDynamicPins interface
```

<a id="sym-386033"></a>

## UNiagaraNodeUsageSelector::GetOptionPinFriendlyName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 94 · prototype

```
FText UNiagaraNodeUsageSelector::GetOptionPinFriendlyName(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385966)

Комментарий исходника

```
The output variable's name is used as the pin friendly name, as we have case labels to make them readable.
```

<a id="sym-386034"></a>

## UNiagaraNodeWithDynamicPins::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 25 · function

```
void UNiagaraNodeWithDynamicPins::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 25–66

```
27 Вызывает Super::PinConnectionListChanged(Pin)
30 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
31 Если (Pin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryMisc && Pin->PinType.PinSubCategory == AddPinSubCategory && Pin->LinkedTo.Num() > 0)
33   Объявляет — FNiagaraTypeDefinition LinkedPinType = Schema->PinToTypeDefinition(Pin->LinkedTo[0]);
36   Если (LinkedPinType == FNiagaraTypeDefinition::GetGenericNumericDef() && Pin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryMisc && Pin->PinType.PinSubCategory == UNiagaraNodeWithDynamicPins::AddPinSubCategory && !AllowNiagaraTypeForAddPin(LinkedPinType))
39     Записывает в LinkedPinType значение GetNiagaraGraph()->GetCachedNumericConversion(Pin->LinkedTo[0])
41   Записывает в Pin->PinType значение Schema->TypeDefinitionToPinType(LinkedPinType)
43   Объявляет — FName NewPinName;
44   Объявляет — FText NewPinFriendlyName;
45   Объявляет — FNiagaraParameterHandle LinkedPinHandle(Pin->LinkedTo[0]->PinName);
46   Объявляет — FNiagaraNamespaceMetadata LinkedPinNamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(LinkedPinHandle.GetHandleParts());
47   Если (LinkedPinNamespaceMetadata.IsValid())
50     Записывает в NewPinName значение LinkedPinHandle.GetHandleParts().Last()
52   Иначе
54     Записывает в NewPinName значение Pin->LinkedTo[0]->PinName
55     Записывает в NewPinFriendlyName значение Pin->LinkedTo[0]->PinFriendlyName
58   Записывает в Pin->PinName значение NewPinName
59   Записывает в Pin->PinFriendlyName значение NewPinFriendlyName
61   Вызывает CreateAddPin(Pin->Direction)
62   Вызывает OnNewTypedPinAdded(Pin)
63   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-386035"></a>

## GetAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 68 · function

```
UEdGraphPin * GetAddPin(TArray<UEdGraphPin * > Pins,EEdGraphPinDirection Direction)
```

AST · строки 68–80

```
70 Перебор — for (UEdGraphPin* Pin : Pins)
72   Если (Pin->Direction == Direction && Pin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryMisc && Pin->PinType.PinSubCategory == UNiagaraNodeWithDynamicPins::AddPinSubCategory)
76     Возвращает Pin
79 Возвращает nullptr
```

<a id="sym-386036"></a>

## UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 82 · function

```
bool UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 82–87

```
84 Возвращает InType.GetScriptStruct() != nullptr && InType != FNiagaraTypeDefinition::GetGenericNumericDef() && !InType.IsInternalType()
```

<a id="sym-386037"></a>

## UNiagaraNodeWithDynamicPins::RequestNewTypedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 89 · function

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::RequestNewTypedPin(EEdGraphPinDirection Direction,const FNiagaraTypeDefinition & Type)
```

AST · строки 89–105

```
91 Объявляет — TStringBuilder<128> DefaultName;
92 Если (Direction == EGPD_Input)
94   Объявляет — FPinCollectorArray InPins;
95   Вызывает GetInputPins(InPins)
96   Операция — DefaultName << TEXT("Input ") << InPins.Num()
98 Иначе
100   Объявляет — FPinCollectorArray OutPins;
101   Вызывает GetOutputPins(OutPins)
102   Операция — DefaultName << TEXT("Output ") << OutPins.Num()
104 Возвращает RequestNewTypedPin(Direction, Type, DefaultName.ToString())
```

<a id="sym-386038"></a>

## UNiagaraNodeWithDynamicPins::RequestNewTypedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 107 · function

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::RequestNewTypedPin(EEdGraphPinDirection Direction,const FNiagaraTypeDefinition & Type,const FName InName)
```

AST · строки 107–129

```
109 Объявляет — FScopedTransaction Transaction(LOCTEXT("NewPinAdded", "Added new pin"));
111 Вызывает Modify()
112 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
113 Объявляет — UEdGraphPin* AddPin = GetAddPin(GetAllPins(), Direction);
114 Вызывает checkf(AddPin != nullptr, TEXT("Add pin is missing"))
115 Вызывает AddPin->Modify()
116 Записывает в AddPin->PinType значение Schema->TypeDefinitionToPinType(Type)
117 Записывает в AddPin->PinName значение InName
119 Вызывает CreateAddPin(Direction)
121 Вызывает OnNewTypedPinAdded(AddPin)
123 Вызывает checkf(AddPin != nullptr && AddPin->IsPendingKill() == false, TEXT("The pin was invalidated. Most likely due to reallocation in OnNewTypedPinAdded and failure to restore the pin pointer"))
126 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
128 Возвращает AddPin
```

<a id="sym-386039"></a>

## UNiagaraNodeWithDynamicPins::CreateAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 131 · function

```
void UNiagaraNodeWithDynamicPins::CreateAddPin(EEdGraphPinDirection Direction)
```

AST · строки 131–138

```
133 Если (!AllowDynamicPins())
135   Завершает вызов без значения
137 Вызывает CreatePin(Direction, FEdGraphPinType(UEdGraphSchema_Niagara::PinCategoryMisc, AddPinSubCategory, nullptr, EPinContainerType::None, false, FEdGraphTerminalType()), TEXT("Add"))
```

<a id="sym-386040"></a>

## UNiagaraNodeWithDynamicPins::IsAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 140 · function

```
bool UNiagaraNodeWithDynamicPins::IsAddPin(const UEdGraphPin * Pin)
```

AST · строки 140–144

```
142 Возвращает Pin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryMisc && Pin->PinType.PinSubCategory == AddPinSubCategory
```

<a id="sym-386041"></a>

## UNiagaraNodeWithDynamicPins::IsExecPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 146 · function

```
bool UNiagaraNodeWithDynamicPins::IsExecPin(const UEdGraphPin * Pin) const
```

AST · строки 146–150

```
148 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
149 Возвращает Pin->PinType == Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()) && Pin->PinName == TEXT("")
```

<a id="sym-386042"></a>

## UNiagaraNodeWithDynamicPins::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 152 · function

```
bool UNiagaraNodeWithDynamicPins::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 152–160

```
154 Если (IsAddPin(Pin) || IsParameterMapPin(Pin))
156   Возвращает false
159 Возвращает true
```

<a id="sym-386043"></a>

## UNiagaraNodeWithDynamicPins::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 162 · function

```
bool UNiagaraNodeWithDynamicPins::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 162–165

```
164 Возвращает CanModifyPin(Pin) && !IsExecPin(Pin) && !Pin->bOrphanedPin
```

<a id="sym-386044"></a>

## UNiagaraNodeWithDynamicPins::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 167 · function

```
bool UNiagaraNodeWithDynamicPins::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 167–170

```
169 Возвращает CanModifyPin(Pin) && !IsExecPin(Pin)
```

<a id="sym-386045"></a>

## UNiagaraNodeWithDynamicPins::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 172 · function

```
bool UNiagaraNodeWithDynamicPins::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

AST · строки 172–201

```
174 Если (!CanModifyPin(Pin) || IsExecPin(Pin) || Pin->bOrphanedPin)
176   Возвращает false
179 Объявляет — TArray<const UEdGraphPin*> PinArray;
180 Если (Pin->Direction == EGPD_Output)
182   Вызывает GetOutputPins(PinArray)
184 Иначе
186   Вызывает GetInputPins(PinArray)
189 Объявляет — int32 Index = PinArray.Find(Pin);
190 Если (PinArray.IsValidIndex(Index + DirectionToMove))
192   Объявляет — const UEdGraphPin* PinToMoveTo = PinArray[Index + DirectionToMove];
193   Если (!CanModifyPin(PinToMoveTo) || PinToMoveTo->bOrphanedPin)
195     Возвращает false
197   Возвращает true
200 Возвращает false
```

<a id="sym-386046"></a>

## UNiagaraNodeWithDynamicPins::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 203 · function

```
void UNiagaraNodeWithDynamicPins::MoveDynamicPin(UEdGraphPin * Pin,int32 MoveAmount)
```

AST · строки 203–254

```
205 Вызывает Modify()
206 Вызывает Pin->Modify()
208 Объявляет — bool bModifiedPins = false;
209 Объявляет — int32 DirectionToMove = MoveAmount > 0 ? 1 : -1;
210 Цикл — for (int Step = 0; Step < abs(MoveAmount); Step++)
212   Объявляет — FPinCollectorArray SameDirectionPins;
213   Если (Pin->Direction == EGPD_Input)
215     Вызывает GetInputPins(SameDirectionPins)
217   Иначе
219     Вызывает GetOutputPins(SameDirectionPins)
222   Цикл — for (int32 i = 0; i < SameDirectionPins.Num(); i++)
224     Если (SameDirectionPins[i] == Pin)
226       Если (i + DirectionToMove >= 0 && i + DirectionToMove < SameDirectionPins.Num())
228         Объявляет — UEdGraphPin* PinOld = SameDirectionPins[i + DirectionToMove];
229         Если (PinOld)
231           Вызывает PinOld->Modify()
234         Объявляет — int32 RealPinIdx = INDEX_NONE;
235         Объявляет — int32 SwapRealPinIdx = INDEX_NONE;
236         Вызывает Pins.Find(Pin, RealPinIdx)
237         Вызывает Pins.Find(PinOld, SwapRealPinIdx)
239         Записывает в Pins[SwapRealPinIdx] значение Pin
240         Записывает в Pins[RealPinIdx] значение PinOld
243         Записывает в bModifiedPins значение true
244         Выходит из ближайшего цикла или switch — break;
250 Если (bModifiedPins)
252   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-386047"></a>

## UNiagaraNodeWithDynamicPins::IsValidPinToCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 256 · function

```
bool UNiagaraNodeWithDynamicPins::IsValidPinToCompile(UEdGraphPin * Pin) const
```

AST · строки 256–259

```
258 Возвращает !IsAddPin(Pin) && Super::IsValidPinToCompile(Pin)
```

<a id="sym-386048"></a>

## UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 261 · function

```
void UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 261–397

```
263 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
264 Если (Context->Pin != nullptr)
266   Объявляет — FToolMenuSection& Section = Menu->AddSection("EditPin", LOCTEXT("EditPinMenuHeader", "Edit Pin"));
267   Если (CanRenamePinFromContextMenu(Context->Pin))
269     Объявляет — UEdGraphPin* Pin = const_cast<UEdGraphPin*>(Context->Pin);
270     Объявляет — TSharedRef<SWidget> RenameWidget = SNew(SBox) .WidthOverride(100) .Padding(FMargin(5, 0, 0, 0)) [ SNew(SEditableTextBox) .Text_UObject(this, &UNiagaraNodeWithDynamicPins::GetPinNameText, Pin) .OnTextCommitted_UObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::PinNameTextCommitted, Pin) .OnVerifyTextChanged_UObject(this, &UNiagaraNodeWithDynamicPins::VerifyEditablePinName, Context->Pin) ];
280     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("RenameWidget", RenameWidget, LOCTEXT("NameMenuItem", "Name")))
282   Иначе
282     Если (CanRenamePin(Context->Pin))
284       Вызывает Section.AddMenuEntry( NAME_None, LOCTEXT("RenameDynamicPin", "Rename pin"), LOCTEXT("RenameDynamicPinToolTip", "Rename this pin."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::RenameDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin))))
292   Если (CanRemovePin(Context->Pin))
294     Вызывает Section.AddMenuEntry( "RemoveDynamicPin", LOCTEXT("RemoveDynamicPin", "Remove pin"), LOCTEXT("RemoveDynamicPinToolTip", "Remove this pin and any connections."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::RemoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin))))
302   Объявляет — FPinCollectorArray SameDirectionPins;
303   Если (Context->Pin->Direction == EGPD_Input)
305     Вызывает GetInputPins(SameDirectionPins)
307   Иначе
309     Вызывает GetOutputPins(SameDirectionPins)
311   Объявляет — int32 PinIdx = INDEX_NONE;
312   Вызывает SameDirectionPins.Find(const_cast<UEdGraphPin*>(Context->Pin), PinIdx)
314   Объявляет — FText MoveUpLabel = LOCTEXT("MoveDynamicPinUp", "Move pin up");
315   Если (PinIdx != 0 && CanMovePin(Context->Pin, -1))
317     Объявляет — FText MoveUpTooltip = LOCTEXT("MoveDynamicPinToolTipUp", "Move this pin and any connections up.");
318     Если (CanMovePin(Context->Pin, -2))
320       Вызывает Section.AddSubMenu( "MoveDynamicPinUp", MoveUpLabel, MoveUpTooltip, FNewToolMenuDelegate::CreateLambda([=,this](UToolMenu* InSubMenuBuilder) { FToolMenuSection& SubSection = InSubMenuBuilder->FindOrAddSection("MovePin"); for (int i = PinIdx - 1; i >= 0; i--) { int32 MoveAmount = i - PinIdx; if (!CanMovePin(Context->Pin, MoveAmount)) { break; } FText PinName = FText::FromName(SameDirectionPins[i]->PinName); SubSection.AddMenuEntry(FName("MoveDynamicPinUp" + FString::FromInt(i)), FText::Format(LOCTEXT("MoveDynamicPinUpLabel", "Move up {0} - above '{1}'"), abs(MoveAmount), PinName), MoveUpTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronUp"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), MoveAmount)) ); } }))
344     Иначе
346       Вызывает Section.AddMenuEntry( "MoveDynamicPinUp", MoveUpLabel, LOCTEXT("MoveDynamicPinToolTipUpSlot", "Move this pin and any connections one slot up."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronUp"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), -1)))
355   Объявляет — FText MoveDownLabel = LOCTEXT("MoveDynamicPinDown", "Move pin down");
356   Если (PinIdx >= 0 && CanMovePin(Context->Pin, 1) && PinIdx < SameDirectionPins.Num() - 1)
358     Объявляет — FText MoveDownTooltip = LOCTEXT("MoveDynamicPinToolTipDown", "Move this pin and any connections down.");
359     Если (CanMovePin(Context->Pin, 2))
361       Вызывает Section.AddSubMenu( "MoveDynamicPinDown", MoveDownLabel, MoveDownTooltip, FNewToolMenuDelegate::CreateLambda([=, this](UToolMenu* InSubMenuBuilder) { FToolMenuSection& SubSection = InSubMenuBuilder->FindOrAddSection("MovePin"); for (int i = PinIdx + 1; i < SameDirectionPins.Num(); i++) { int32 MoveAmount = i - PinIdx; if (!CanMovePin(Context->Pin, MoveAmount)) { break; } FText PinName = FText::FromName(SameDirectionPins[i]->PinName); SubSection.AddMenuEntry(FName("MoveDynamicPinDown" + FString::FromInt(i)), FText::Format(LOCTEXT("MoveDynamicPinDownLabel", "Move down {0} - below '{1}'"), abs(MoveAmount), PinName), MoveDownTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronDown"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), MoveAmount)) ); } }))
385     Иначе
387       Вызывает Section.AddMenuEntry( "MoveDynamicPinDown", MoveDownLabel, MoveDownTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronDown"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), 1)))
```

<a id="sym-386049"></a>

## UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions::__anon6d72a49d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 325 · function

```
UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions::__anon6d72a49d0102(UToolMenu* InSubMenuBuilder)
```

Лямбда AST · строки 325–342

```
324 Захват лямбды — [=,this]
326 Объявляет — FToolMenuSection& SubSection = InSubMenuBuilder->FindOrAddSection("MovePin");
327 Цикл — for (int i = PinIdx - 1; i >= 0; i--)
329   Объявляет — int32 MoveAmount = i - PinIdx;
330   Если (!CanMovePin(Context->Pin, MoveAmount))
332     Выходит из ближайшего цикла или switch — break;
334   Объявляет — FText PinName = FText::FromName(SameDirectionPins[i]->PinName);
335   Вызывает SubSection.AddMenuEntry(FName("MoveDynamicPinUp" + FString::FromInt(i)), FText::Format(LOCTEXT("MoveDynamicPinUpLabel", "Move up {0} - above '{1}'"), abs(MoveAmount), PinName), MoveUpTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronUp"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), MoveAmount)) )
```

<a id="sym-386050"></a>

## UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions::__anon6d72a49d0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 366 · function

```
UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions::__anon6d72a49d0202(UToolMenu* InSubMenuBuilder)
```

Лямбда AST · строки 366–383

```
365 Захват лямбды — [=, this]
367 Объявляет — FToolMenuSection& SubSection = InSubMenuBuilder->FindOrAddSection("MovePin");
368 Цикл — for (int i = PinIdx + 1; i < SameDirectionPins.Num(); i++)
370   Объявляет — int32 MoveAmount = i - PinIdx;
371   Если (!CanMovePin(Context->Pin, MoveAmount))
373     Выходит из ближайшего цикла или switch — break;
375   Объявляет — FText PinName = FText::FromName(SameDirectionPins[i]->PinName);
376   Вызывает SubSection.AddMenuEntry(FName("MoveDynamicPinDown" + FString::FromInt(i)), FText::Format(LOCTEXT("MoveDynamicPinDownLabel", "Move down {0} - below '{1}'"), abs(MoveAmount), PinName), MoveDownTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ChevronDown"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeWithDynamicPins*>(this), &UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu, const_cast<UEdGraphPin*>(Context->Pin), MoveAmount)) )
```

<a id="sym-386051"></a>

## UNiagaraNodeWithDynamicPins::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 399 · function

```
void UNiagaraNodeWithDynamicPins::AddParameter(FNiagaraVariable Parameter,TEnumAsByte<EEdGraphPinDirection> Direction)
```

Передаёт управление AddParameterPin с аргументами Parameter, Direction. Сам вызов записан как отдельная инструкция.

AST · строки 399–403

```
402 Вызывает AddParameterPin(Parameter, Direction)
```

<a id="sym-386052"></a>

## UNiagaraNodeWithDynamicPins::AddParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 405 · function

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::AddParameterPin(FNiagaraVariable Parameter,TEnumAsByte<EEdGraphPinDirection> Direction)
```

AST · строки 405–428

```
407 Если (this->IsA<UNiagaraNodeParameterMapBase>())
410   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("AddNewPinTransaction", "Add pin to node"));
412   Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
413   Вызывает checkf(Graph != nullptr, TEXT("Failed to get niagara graph when adding pin!"))
416   Если (FNiagaraConstants::FindEngineConstant(Parameter) == nullptr)
418     Вызывает Parameter.SetName(Graph->MakeUniqueParameterName(Parameter.GetName()))
421   Вызывает Graph->Modify()
422   Вызывает Graph->AddParameter(Parameter)
424   Вызывает Modify()
425   Возвращает this->RequestNewTypedPin(Direction, Parameter.GetType(), Parameter.GetName())
427 Возвращает RequestNewTypedPin(Direction, Parameter.GetType(), Parameter.GetName())
```

<a id="sym-386053"></a>

## UNiagaraNodeWithDynamicPins::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 430 · function

```
void UNiagaraNodeWithDynamicPins::AddParameter(const UNiagaraScriptVariable * ScriptVar,TEnumAsByte<EEdGraphPinDirection> Direction)
```

Передаёт управление AddParameterPin с аргументами ScriptVar, Direction. Сам вызов записан как отдельная инструкция.

AST · строки 430–434

```
433 Вызывает AddParameterPin(ScriptVar, Direction)
```

<a id="sym-386054"></a>

## UNiagaraNodeWithDynamicPins::AddParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 436 · function

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::AddParameterPin(const UNiagaraScriptVariable * ScriptVar,TEnumAsByte<EEdGraphPinDirection> Direction)
```

AST · строки 436–454

```
438 Объявляет — const FNiagaraVariable& Parameter = ScriptVar->Variable;
439 Если (this->IsA<UNiagaraNodeParameterMapBase>())
442   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("AddNewPinTransaction", "Add pin to node"));
444   Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
445   Вызывает checkf(Graph != nullptr, TEXT("Failed to get niagara graph when adding pin!"))
447   Вызывает Graph->Modify()
448   Вызывает Graph->AddParameter(ScriptVar)
450   Вызывает Modify()
451   Возвращает this->RequestNewTypedPin(Direction, Parameter.GetType(), Parameter.GetName())
453 Возвращает RequestNewTypedPin(Direction, Parameter.GetType(), Parameter.GetName())
```

<a id="sym-386055"></a>

## UNiagaraNodeWithDynamicPins::AddExistingParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 456 · function

```
void UNiagaraNodeWithDynamicPins::AddExistingParameter(FNiagaraVariable Parameter,const UEdGraphPin * AddPin)
```

AST · строки 456–473

```
458 Если (this->IsA<UNiagaraNodeParameterMapBase>())
461   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("AddNewPinTransaction", "Add pin to node"));
463   Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
464   Вызывает checkf(Graph != nullptr, TEXT("Failed to get niagara graph when adding pin!"))
466   Вызывает Modify()
467   Объявляет — UEdGraphPin* Pin = this->RequestNewTypedPin(AddPin->Direction, Parameter.GetType(), Parameter.GetName());
469 Иначе
471   Вызывает RequestNewTypedPin(AddPin->Direction, Parameter.GetType(), Parameter.GetName())
```

<a id="sym-386056"></a>

## UNiagaraNodeWithDynamicPins::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 475 · function

```
void UNiagaraNodeWithDynamicPins::RemoveDynamicPin(UEdGraphPin * Pin)
```

AST · строки 475–479

```
477 Вызывает RemovePin(Pin)
478 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-386057"></a>

## UNiagaraNodeWithDynamicPins::GetPinNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 481 · function

```
FText UNiagaraNodeWithDynamicPins::GetPinNameText(UEdGraphPin * Pin) const
```

Возвращает результат FText::FromName с аргументами Pin->PinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-386058"></a>

## UNiagaraNodeWithDynamicPins::PinNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 486 · function

```
void UNiagaraNodeWithDynamicPins::PinNameTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

AST · строки 486–497

```
488 Если (CommitType == ETextCommit::OnEnter)
490   Объявляет — FScopedTransaction RemovePinTransaction(LOCTEXT("RenamePinTransaction", "Rename pin"));
491   Вызывает Modify()
492   Объявляет — FString PinOldName = Pin->PinName.ToString();
493   Записывает в Pin->PinName значение *Text.ToString()
494   Вызывает OnPinRenamed(Pin, PinOldName)
495   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-386059"></a>

## UNiagaraNodeWithDynamicPins::RenameDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 499 · function

```
void UNiagaraNodeWithDynamicPins::RenameDynamicPinFromMenu(UEdGraphPin * Pin)
```

Передаёт управление SetIsPinRenamePending с аргументами Pin, true. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает SetIsPinRenamePending(Pin, true)
```

<a id="sym-386060"></a>

## UNiagaraNodeWithDynamicPins::RemoveDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 504 · function

```
void UNiagaraNodeWithDynamicPins::RemoveDynamicPinFromMenu(UEdGraphPin * Pin)
```

AST · строки 504–508

```
506 Объявляет — FScopedTransaction RemovePinTransaction(LOCTEXT("RemovePinTransaction", "Remove pin"));
507 Вызывает RemoveDynamicPin(Pin)
```

<a id="sym-386061"></a>

## UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 510 · function

```
void UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu(UEdGraphPin * Pin,int32 DirectionToMove)
```

AST · строки 510–514

```
512 Объявляет — FScopedTransaction MovePinTransaction(LOCTEXT("MovePinTransaction", "Moved pin"));
513 Вызывает MoveDynamicPin(Pin, DirectionToMove)
```

<a id="sym-386062"></a>

## UNiagaraNodeWithDynamicPins::GetCompilationInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 516 · function

```
void UNiagaraNodeWithDynamicPins::GetCompilationInputPins(FPinCollectorArray & InputPins) const
```

AST · строки 516–525

```
518 Перебор — for (UEdGraphPin* Pin : Pins)
520   Если (Pin->Direction == EGPD_Input && !Pin->bOrphanedPin && !IsAddPin(Pin))
522     Вызывает InputPins.Add(Pin)
```

<a id="sym-386063"></a>

## UNiagaraNodeWithDynamicPins::GetCompilationOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWithDynamicPins.cpp, строка 527 · function

```
void UNiagaraNodeWithDynamicPins::GetCompilationOutputPins(FPinCollectorArray & OutputPins) const
```

AST · строки 527–536

```
529 Перебор — for (UEdGraphPin* Pin : Pins)
531   Если (Pin->Direction == EGPD_Output && !Pin->bOrphanedPin && !IsAddPin(Pin))
533     Вызывает OutputPins.Add(Pin)
```

<a id="sym-386064"></a>

## UNiagaraNodeWriteDataSet::UNiagaraNodeWriteDataSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 14 · function

```
UNiagaraNodeWriteDataSet::UNiagaraNodeWriteDataSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-386065"></a>

## UNiagaraNodeWriteDataSet::AddConditionPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 19 · function

```
void UNiagaraNodeWriteDataSet::AddConditionPin(int32 PinIndex)
```

AST · строки 19–28

```
21 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
22 Объявляет — const bool ConditionPinDefaulValue = true;
23 Объявляет — UEdGraphPin* ConditionPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetBoolDef()), ConditionVarName, PinIndex);
24 Записывает в ConditionPin->bDefaultValueIsIgnored значение false
25 Записывает в ConditionPin->DefaultValue значение ConditionPinDefaulValue ? TEXT("true") : TEXT("false")
26 Записывает в ConditionPin->PinFriendlyName значение LOCTEXT("UNiagaraNodeWriteDataSetConditionPin", "Condition")
```

<a id="sym-386066"></a>

## UNiagaraNodeWriteDataSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 31 · function

```
void UNiagaraNodeWriteDataSet::AllocateDefaultPins()
```

AST · строки 31–55

```
33 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
35 Если (DataSet.Type == ENiagaraDataSetType::Event)
42 Вызывает AddParameterMapPins()
43 Вызывает AddConditionPin()
45 Объявляет — bool useFriendlyNames = (VariableFriendlyNames.Num() == Variables.Num());
46 Цикл — for (int32 i = 0; i < Variables.Num(); i++)
48   Объявляет — FNiagaraVariable& Var = Variables[i];
49   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
50   Если (useFriendlyNames && VariableFriendlyNames[i].IsEmpty() == false)
52     Записывает в NewPin->PinFriendlyName значение FText::AsCultureInvariant(VariableFriendlyNames[i])
```

<a id="sym-386067"></a>

## UNiagaraNodeWriteDataSet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 57 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeWriteDataSet::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphNodeWriteDataSet, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SNew(SNiagaraGraphNodeWriteDataSet, this)
```

<a id="sym-386068"></a>

## UNiagaraNodeWriteDataSet::SynchronizeWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 62 · function

```
bool UNiagaraNodeWriteDataSet::SynchronizeWithStruct()
```

AST · строки 62–71

```
64 Объявляет — bool bSynchronized = Super::SynchronizeWithStruct();
65 Если (EventName.IsNone())
67   Записывает в EventName значение DataSet.Name
68   Вызывает VisualsChangedDelegate.Broadcast(this)
70 Возвращает bSynchronized
```

<a id="sym-386069"></a>

## UNiagaraNodeWriteDataSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 73 · function

```
FText UNiagaraNodeWriteDataSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 73–76

```
75 Возвращает FText::Format(LOCTEXT("NiagaraDataSetWriteFormat", "{0} Write"), FText::FromName(DataSet.Name))
```

<a id="sym-386070"></a>

## UNiagaraNodeWriteDataSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 78 · function

```
void UNiagaraNodeWriteDataSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 78–119

```
81 Объявляет — UNiagaraNodeWriteDataSet* MutableThis = const_cast<UNiagaraNodeWriteDataSet*>(this);
83 Объявляет — bool bError = false;
87 Объявляет — TArray<int32> Inputs;
88 Вызывает CompileInputPins(Translator, Inputs)
90 Объявляет — bool bGPUSim = Translator->IsCompileOptionDefined(TEXT("GPUComputeSim"));
92 Если (bGPUSim)
94   Вызывает Translator->Error(LOCTEXT("CannotRunWriteDataSetGPU", "Cannot use an event write node on GPU sims!"), this, nullptr)
97 Объявляет — bool bIsEventScript = UNiagaraScript::IsParticleEventScript(Translator->GetTargetUsage());
98 Если (bIsEventScript)
100   Вызывает Translator->Error(LOCTEXT("CannotRunWriteDataSetFromEventScript", "Cannot use an event write node in an Event Handler!"), this, nullptr)
103 Объявляет — FString IssuesWithStruct;
104 Если (!IsSynchronizedWithStruct(true, &IssuesWithStruct,false))
106   Вызывает Translator->Error(FText::FromString(IssuesWithStruct), this, nullptr)
109 Если (EventName.IsNone())
111   Записывает в MutableThis->EventName значение DataSet.Name
112   Вызывает VisualsChangedDelegate.Broadcast(MutableThis)
115 Объявляет — FNiagaraDataSetID AlteredDataSet = DataSet;
116 Записывает в AlteredDataSet.Name значение EventName
117 Вызывает Translator->WriteDataSet(AlteredDataSet, Variables, ENiagaraDataSetAccessMode::AppendConsume, Inputs, Outputs)
```

<a id="sym-386071"></a>

## UNiagaraNodeWriteDataSet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 121 · function

```
void UNiagaraNodeWriteDataSet::PostLoad()
```

AST · строки 121–144

```
123 Вызывает Super::PostLoad()
125 Объявляет — bool bFoundMatchingPin = false;
126 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
128   Если (Pins[PinIndex]->Direction == EGPD_Input && Pins[PinIndex]->PinName == ConditionVarName)
130     Записывает в bFoundMatchingPin значение true
131     Выходит из ближайшего цикла или switch — break;
135 Если (!bFoundMatchingPin)
137   Вызывает AddConditionPin(1)
140 Если (EventName.IsNone())
142   Записывает в EventName значение DataSet.Name
```

<a id="sym-386072"></a>

## UNiagaraNodeWriteDataSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeWriteDataSet.cpp, строка 146 · function

```
void UNiagaraNodeWriteDataSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 146–174

```
148 Если (bRecursive)
150   Вызывает OutHistory.VisitInputPins(this, bFilterForCompilation)
153 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
155   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
156   Завершает вызов без значения
159 Объявляет — int32 ParamMapIdx = INDEX_NONE;
160 Если (GetInputPin(0)->LinkedTo.Num() != 0)
162   Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(UNiagaraNode::TraceOutputPin(GetInputPin(0)->LinkedTo[0]))
165 Если (ParamMapIdx != INDEX_NONE)
167   Объявляет — uint32 NodeIdx = OutHistory.BeginNodeVisitation(ParamMapIdx, this);
168   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
171 Вызывает OutHistory.RegisterDataSetWrite(ParamMapIdx, DataSet)
173 Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, GetOutputPin(0))
```

<a id="sym-386073"></a>

## FNiagaraParameterNotificationWidgetProvider::FNiagaraParameterNotificationWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNotificationWidgetProvider.h, строка 11 · function

```
FNiagaraParameterNotificationWidgetProvider::FNiagaraParameterNotificationWidgetProvider(TSharedRef<SWidget> WidgetToDisplay)
```

AST · строки 11–11

```
11 Инициализирует — : NotificationWidget(WidgetToDisplay)
11 Пустое тело функции.
```

<a id="sym-386074"></a>

## FNiagaraParameterNotificationWidgetProvider::~FNiagaraParameterNotificationWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNotificationWidgetProvider.h, строка 13 · prototype

```
FNiagaraParameterNotificationWidgetProvider::~FNiagaraParameterNotificationWidgetProvider()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-386075"></a>

## FNiagaraParameterNotificationWidgetProvider::OnSetCompletionState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNotificationWidgetProvider.h, строка 15 · function

```
void FNiagaraParameterNotificationWidgetProvider::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-386076"></a>

## FNiagaraParameterNotificationWidgetProvider::AsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNotificationWidgetProvider.h, строка 16 · function

```
TSharedRef<SWidget> FNiagaraParameterNotificationWidgetProvider::AsWidget()
```

AST · строки 16–16

```
16 Возвращает NotificationWidget
```

<a id="sym-386077"></a>

## UNiagaraOutliner::UNiagaraOutliner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 13 · function

```
UNiagaraOutliner::UNiagaraOutliner(const FObjectInitializer & Initializer)
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-386078"></a>

## UNiagaraOutliner::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 19 · function

```
void UNiagaraOutliner::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–29

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Вызывает OnChanged()
26 Записывает в CaptureSettings.bTriggerCapture значение false
28 Вызывает SaveConfig()
```

<a id="sym-386079"></a>

## UNiagaraOutliner::OnChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 32 · function

```
void UNiagaraOutliner::OnChanged()
```

AST · строки 32–39

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает Modify()
38 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-386080"></a>

## UNiagaraOutliner::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 41 · function

```
void UNiagaraOutliner::Reset()
```

AST · строки 41–46

```
43 Вызывает Data.WorldData.Reset()
44 Вызывает SystemSimCaches.Reset()
45 Вызывает OnChanged()
```

<a id="sym-386081"></a>

## UNiagaraOutliner::UpdateData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 48 · function

```
void UNiagaraOutliner::UpdateData(const FNiagaraOutlinerData & NewData)
```

AST · строки 48–59

```
50 Вызывает FNiagaraOutlinerData::StaticStruct()->CopyScriptStruct(&Data, &NewData)
54 Вызывает SystemSimCaches.Reset()
56 Вызывает OnChanged()
```

<a id="sym-386082"></a>

## UNiagaraOutliner::UpdateSystemSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 61 · function

```
void UNiagaraOutliner::UpdateSystemSimCache(FName ComponentName,TObjectPtr<UNiagaraSimCache> NewSimCache)
```

AST · строки 61–73

```
63 Если (NewSimCache)
65   Объявляет — TObjectPtr<UNiagaraSimCache>& SimCache = SystemSimCaches.FindOrAdd(ComponentName);
66   Записывает в SimCache значение NewSimCache
68 Иначе
70   Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Niagara Outliner received empty sim cache data.")
72 Вызывает OnChanged()
```

<a id="sym-386083"></a>

## UNiagaraOutliner::FindSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 75 · function

```
UNiagaraSimCache * UNiagaraOutliner::FindSimCache(FName ComponentName)
```

AST · строки 75–82

```
77 Если (TObjectPtr<UNiagaraSimCache>* SimCachePtr = SystemSimCaches.Find(ComponentName))
79   Возвращает SimCachePtr->Get()
81 Возвращает nullptr
```

<a id="sym-386084"></a>

## UNiagaraOutliner::FindWorldData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 84 · function

```
const FNiagaraOutlinerWorldData * UNiagaraOutliner::FindWorldData(const FString & WorldName)
```

Возвращает результат Data.WorldData.Find с аргументами WorldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Data.WorldData.Find(WorldName)
```

<a id="sym-386085"></a>

## UNiagaraOutliner::FindSystemData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 89 · function

```
const FNiagaraOutlinerSystemData * UNiagaraOutliner::FindSystemData(const FString & WorldName,const FString & SystemName)
```

AST · строки 89–96

```
91 Если (const FNiagaraOutlinerWorldData* WorldData = FindWorldData(WorldName))
93   Возвращает WorldData->Systems.Find(SystemName)
95 Возвращает nullptr
```

<a id="sym-386086"></a>

## UNiagaraOutliner::FindComponentData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 98 · function

```
const FNiagaraOutlinerSystemInstanceData * UNiagaraOutliner::FindComponentData(const FString & WorldName,const FString & SystemName,const FString & ComponentName)
```

AST · строки 98–105

```
100 Если (const FNiagaraOutlinerSystemData* SystemData = FindSystemData(WorldName, SystemName))
102   Возвращает SystemData->SystemInstances.FindByPredicate([&](const FNiagaraOutlinerSystemInstanceData& InData){ return ComponentName == InData.ComponentName;})
104 Возвращает nullptr
```

<a id="sym-386087"></a>

## UNiagaraOutliner::FindComponentData::__anonc65d4d2e0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 102 · function

```
UNiagaraOutliner::FindComponentData::__anonc65d4d2e0102(const FNiagaraOutlinerSystemInstanceData& InData)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [&]
102 Возвращает ComponentName == InData.ComponentName
```

<a id="sym-386088"></a>

## UNiagaraOutliner::FindEmitterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 107 · function

```
const FNiagaraOutlinerEmitterInstanceData * UNiagaraOutliner::FindEmitterData(const FString & WorldName,const FString & SystemName,const FString & ComponentName,const FString & EmitterName)
```

AST · строки 107–114

```
109 Если (const FNiagaraOutlinerSystemInstanceData* InstData = FindComponentData(WorldName, SystemName, ComponentName))
111   Возвращает InstData->Emitters.FindByPredicate([&](const FNiagaraOutlinerEmitterInstanceData& Emitter){ return EmitterName == Emitter.EmitterName;})
113 Возвращает nullptr
```

<a id="sym-386089"></a>

## UNiagaraOutliner::FindEmitterData::__anonc65d4d2e0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.cpp, строка 111 · function

```
UNiagaraOutliner::FindEmitterData::__anonc65d4d2e0202(const FNiagaraOutlinerEmitterInstanceData& Emitter)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [&]
111 Возвращает EmitterName == Emitter.EmitterName
```

<a id="sym-386090"></a>

## FNiagaraOutlinerFilterSettings::FNiagaraOutlinerFilterSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 48 · function

```
FNiagaraOutlinerFilterSettings::FNiagaraOutlinerFilterSettings()
```

AST · строки 48–53

```
49 Инициализирует — : bFilterBySystemExecutionState(0) , bFilterByEmitterExecutionState(0) , bFilterByEmitterSimTarget(0) , bFilterBySystemCullState(0)
53 Пустое тело функции.
```

<a id="sym-386091"></a>

## FNiagaraOutlinerFilterSettings::AnyActive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 55 · function

```
bool FNiagaraOutlinerFilterSettings::AnyActive() const
```

AST · строки 55–58

```
57 Возвращает bFilterBySystemExecutionState || bFilterByEmitterExecutionState || bFilterByEmitterSimTarget || bFilterBySystemCullState
```

<a id="sym-386092"></a>

## FNiagaraOutlinerViewSettings::GetSortMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 112 · function

```
ENiagaraOutlinerSortMode FNiagaraOutlinerViewSettings::GetSortMode()
```

AST · строки 112–119

```
114 Если (SortMode == ENiagaraOutlinerSortMode::Auto)
116   Возвращает ViewMode == ENiagaraOutlinerViewModes::State ? ENiagaraOutlinerSortMode::FilterMatches : ENiagaraOutlinerSortMode::AverageTime
118 Возвращает SortMode
```

<a id="sym-386093"></a>

## UNiagaraOutliner::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 128 · prototype

```
UNiagaraOutliner::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 128–128

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-386094"></a>

## UNiagaraOutliner::OnChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 132 · prototype

```
void UNiagaraOutliner::OnChanged()
```

[Разбор связанной реализации](symbols-0387.md#sym-386079)

<a id="sym-386095"></a>

## UNiagaraOutliner::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 136 · prototype

```
void UNiagaraOutliner::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0387.md#sym-386078)

Комментарий исходника

```
UObject Interface
```

<a id="sym-386096"></a>

## UNiagaraOutliner::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 140 · function

```
void UNiagaraOutliner::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Передаёт управление PreEditChange с аргументами PropertyAboutToChange. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает PreEditChange(PropertyAboutToChange)
```

<a id="sym-386097"></a>

## UNiagaraOutliner::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 141 · function

```
void UNiagaraOutliner::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление PostEditChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает PostEditChange()
```

<a id="sym-386098"></a>

## UNiagaraOutliner::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 142 · function

```
void UNiagaraOutliner::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

Передаёт управление PreEditChange с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает PreEditChange(nullptr)
```

<a id="sym-386099"></a>

## UNiagaraOutliner::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 143 · function

```
void UNiagaraOutliner::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

Передаёт управление PostEditChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает PostEditChange()
```

<a id="sym-386100"></a>

## UNiagaraOutliner::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 147 · prototype

```
void UNiagaraOutliner::Reset()
```

[Разбор связанной реализации](symbols-0387.md#sym-386080)

<a id="sym-386101"></a>

## UNiagaraOutliner::UpdateData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 148 · prototype

```
void UNiagaraOutliner::UpdateData(const FNiagaraOutlinerData & NewData)
```

[Разбор связанной реализации](symbols-0387.md#sym-386081)

<a id="sym-386102"></a>

## UNiagaraOutliner::UpdateSystemSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 149 · prototype

```
void UNiagaraOutliner::UpdateSystemSimCache(FName CompName,TObjectPtr<UNiagaraSimCache> NewSimCache)
```

[Разбор связанной реализации](symbols-0387.md#sym-386082)

<a id="sym-386103"></a>

## UNiagaraOutliner::FindSimCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 151 · prototype

```
UNiagaraSimCache * UNiagaraOutliner::FindSimCache(FName ComponentName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386083)

<a id="sym-386104"></a>

## UNiagaraOutliner::FindWorldData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 153 · prototype

```
const FNiagaraOutlinerWorldData * UNiagaraOutliner::FindWorldData(const FString & WorldName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386084)

<a id="sym-386105"></a>

## UNiagaraOutliner::FindSystemData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 154 · prototype

```
const FNiagaraOutlinerSystemData * UNiagaraOutliner::FindSystemData(const FString & WorldName,const FString & SystemName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386085)

<a id="sym-386106"></a>

## UNiagaraOutliner::FindComponentData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 155 · prototype

```
const FNiagaraOutlinerSystemInstanceData * UNiagaraOutliner::FindComponentData(const FString & WorldName,const FString & SystemName,const FString & ComponentName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386086)

<a id="sym-386107"></a>

## UNiagaraOutliner::FindEmitterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 156 · prototype

```
const FNiagaraOutlinerEmitterInstanceData * UNiagaraOutliner::FindEmitterData(const FString & WorldName,const FString & SystemName,const FString & ComponentName,const FString & EmitterName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386088)

<a id="sym-386108"></a>

## UNiagaraOutliner::GetAllSystemNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 158 · prototype

```
const void UNiagaraOutliner::GetAllSystemNames(TArray<FString> & OutSystems)
```

Реализация для этой записи пока не установлена.

<a id="sym-386109"></a>

## UNiagaraOutliner::GetAllComponentNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 159 · prototype

```
const void UNiagaraOutliner::GetAllComponentNames(TArray<FString> & OutSystems)
```

Реализация для этой записи пока не установлена.

<a id="sym-386110"></a>

## UNiagaraOutliner::GetAllEmitterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOutliner.h, строка 160 · prototype

```
const void UNiagaraOutliner::GetAllEmitterNames(TArray<FString> & OutSystems)
```

Реализация для этой записи пока не установлена.

<a id="sym-386111"></a>

## UNiagaraOverviewNode::UNiagaraOverviewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 32 · function

```
UNiagaraOverviewNode::UNiagaraOverviewNode()
```

AST · строки 32–38

```
33 Инициализирует — : OwningSystem(nullptr) , EmitterHandleGuid(FGuid()) , bRenamePending(false)
37 Записывает в UEdGraphNode::bCanRenameNode значение true
```

<a id="sym-386112"></a>

## FindEmitterHandleByID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 40 · function

```
FNiagaraEmitterHandle * FindEmitterHandleByID(UNiagaraSystem * System,const FGuid & Guid)
```

AST · строки 40–54

```
42 Вызывает check(System != nullptr)
44 Цикл — for (int Idx = 0; Idx < System->GetNumEmitters(); ++Idx)
46   Объявляет — FNiagaraEmitterHandle& EmitterHandle = System->GetEmitterHandle(Idx);
47   Если (EmitterHandle.GetId() == Guid)
49     Возвращает &EmitterHandle
53 Возвращает nullptr
```

<a id="sym-386113"></a>

## UNiagaraOverviewNode::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 56 · function

```
void UNiagaraOverviewNode::Initialize(UNiagaraSystem * InOwningSystem)
```

Выполняет присваивание OwningSystem из InOwningSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в OwningSystem значение InOwningSystem
```

<a id="sym-386114"></a>

## UNiagaraOverviewNode::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 61 · function

```
void UNiagaraOverviewNode::Initialize(UNiagaraSystem * InOwningSystem,FGuid InEmitterHandleGuid)
```

AST · строки 61–65

```
63 Записывает в OwningSystem значение InOwningSystem
64 Записывает в EmitterHandleGuid значение InEmitterHandleGuid
```

<a id="sym-386115"></a>

## UNiagaraOverviewNode::UpdateStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 67 · function

```
void UNiagaraOverviewNode::UpdateStatus()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-386116"></a>

## UNiagaraOverviewNode::GetEmitterHandleGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 71 · function

```
const FGuid UNiagaraOverviewNode::GetEmitterHandleGuid() const
```

AST · строки 71–74

```
73 Возвращает EmitterHandleGuid
```

<a id="sym-386117"></a>

## UNiagaraOverviewNode::TryGetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 76 · function

```
FNiagaraEmitterHandle * UNiagaraOverviewNode::TryGetEmitterHandle() const
```

AST · строки 76–79

```
78 Возвращает FindEmitterHandleByID(GetOwningSystem(), GetEmitterHandleGuid())
```

<a id="sym-386118"></a>

## UNiagaraOverviewNode::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 81 · function

```
FText UNiagaraOverviewNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 81–102

```
83 Если (OwningSystem == nullptr)
85   Возвращает FText::GetEmpty()
88 Если (EmitterHandleGuid.IsValid())
90   Объявляет — const FNiagaraEmitterHandle* Handle = FindEmitterHandleByID(OwningSystem, EmitterHandleGuid);
91   Если (ensureMsgf(Handle != nullptr, TEXT("Failed to find matching emitter handle for existing overview node!")))
93     Возвращает FText::FromName(Handle->GetName())
96   Возвращает LOCTEXT("UnknownEmitterName", "Unknown Emitter")
98 Иначе
100   Возвращает FText::FromString(OwningSystem->GetName())
```

<a id="sym-386119"></a>

## UNiagaraOverviewNode::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 104 · function

```
FLinearColor UNiagaraOverviewNode::GetNodeTitleColor() const
```

AST · строки 104–139

```
106 Если (bColorsAreInitialized == false)
108   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
109   Записывает в EmitterColor значение NiagaraEditorModule.GetWidgetProvider()->GetColorForExecutionCategory(UNiagaraStackEntry::FExecutionCategoryNames::Emitter)
110   Записывает в StatelessEmitterColor значение NiagaraEditorModule.GetWidgetProvider()->GetColorForExecutionCategory(UNiagaraStackEntry::FExecutionCategoryNames::StatelessEmitter)
111   Записывает в SystemColor значение NiagaraEditorModule.GetWidgetProvider()->GetColorForExecutionCategory(UNiagaraStackEntry::FExecutionCategoryNames::System)
112   Записывает в IsolatedColor значение FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.OverviewNode.IsolatedColor")
113   Записывает в NotIsolatedColor значение FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.OverviewNode.NotIsolatedColor")
114   Записывает в bColorsAreInitialized значение true
117 Если (EmitterHandleGuid.IsValid())
119   Если (OwningSystem != nullptr)
121     Объявляет — const FNiagaraEmitterHandle* Handle = FindEmitterHandleByID(OwningSystem, EmitterHandleGuid);
122     Если (ensureMsgf(Handle != nullptr, TEXT("Failed to find matching emitter handle for existing overview node!")))
124       Если (OwningSystem->GetIsolateEnabled())
126         Возвращает Handle->IsIsolated() ? IsolatedColor : NotIsolatedColor
128       Иначе
128         Если ( Handle->GetEmitterMode() == ENiagaraEmitterMode::Stateless )
130           Возвращает StatelessEmitterColor
135   Возвращает EmitterColor
138 Возвращает SystemColor
```

<a id="sym-386120"></a>

## IsSystemAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 141 · function

```
bool IsSystemAsset(UNiagaraSystem * System)
```

AST · строки 141–154

```
143 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::Get().LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
144 Объявляет — TSharedPtr<FNiagaraSystemViewModel> OwningSystemViewModel = NiagaraEditorModule.GetExistingViewModelForSystem(System);
145 Если (OwningSystemViewModel.IsValid())
147   Если (OwningSystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
149     Возвращает true
153 Возвращает false
```

<a id="sym-386121"></a>

## UNiagaraOverviewNode::GetCanRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 156 · function

```
bool UNiagaraOverviewNode::GetCanRenameNode() const
```

AST · строки 156–159

```
158 Возвращает IsSystemAsset(OwningSystem) && EmitterHandleGuid.IsValid()
```

<a id="sym-386122"></a>

## UNiagaraOverviewNode::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 161 · function

```
bool UNiagaraOverviewNode::CanUserDeleteNode() const
```

AST · строки 161–164

```
163 Возвращает IsSystemAsset(OwningSystem) && EmitterHandleGuid.IsValid()
```

<a id="sym-386123"></a>

## UNiagaraOverviewNode::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 166 · function

```
bool UNiagaraOverviewNode::CanDuplicateNode() const
```

AST · строки 166–170

```
169 Возвращает HasAnyFlags(RF_ClassDefaultObject) || EmitterHandleGuid.IsValid()
```

<a id="sym-386124"></a>

## UNiagaraOverviewNode::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 172 · function

```
void UNiagaraOverviewNode::OnRenameNode(const FString & NewName)
```

AST · строки 172–186

```
174 Записывает в bRenamePending значение false
176 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::Get().LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
177 Объявляет — TSharedPtr<FNiagaraSystemViewModel> OwningSystemViewModel = NiagaraEditorModule.GetExistingViewModelForSystem(OwningSystem);
178 Если (OwningSystemViewModel.IsValid())
180   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelPtr = OwningSystemViewModel->GetEmitterHandleViewModelById(EmitterHandleGuid);
181   Если (EmitterHandleViewModelPtr.IsValid())
183     Вызывает EmitterHandleViewModelPtr->SetName(*NewName)
```

<a id="sym-386125"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 188 · function

```
void UNiagaraOverviewNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 188–337

```
190 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::Get().LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
191 Объявляет — TSharedPtr<FNiagaraSystemViewModel> OwningSystemViewModel = NiagaraEditorModule.GetExistingViewModelForSystem(OwningSystem);
192 Если (OwningSystemViewModel.IsValid())
194   Объявляет — FToolMenuSection& Section = Menu->AddSection("Emitter Actions", LOCTEXT("EmitterActions", "Emitter Actions"));
196   Объявляет — bool bSingleSelection = OwningSystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds().Num() == 1;
198   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelPtr = OwningSystemViewModel->GetEmitterHandleViewModelById(EmitterHandleGuid);
199   Если (EmitterHandleViewModelPtr.IsValid())
201     Объявляет — TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelPtr.ToSharedRef();
202     Объявляет — TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel = EmitterHandleViewModel->GetEmitterViewModel();
204     Если (OwningSystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
206       Вызывает Section.AddMenuEntry( "ToggleEmittersEnabled", LOCTEXT("ToggleEmittersEnabled", "Enabled"), LOCTEXT("ToggleEmittersEnabledToolTip", "Toggle whether or not the selected emitters are enabled."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FNiagaraEditorUtilities::ToggleSelectedEmittersEnabled, OwningSystemViewModel.ToSharedRef()), FCanExecuteAction(), FGetActionCheckState::CreateStatic(&FNiagaraEditorUtilities::GetSelectedEmittersEnabledCheckState, OwningSystemViewModel.ToSharedRef()) ), EUserInterfaceActionType::ToggleButton )
219       Вызывает Section.AddMenuEntry( "ToggleEmittersIsolated", LOCTEXT("ToggleEmittersIsolated", "Isolated"), LOCTEXT("ToggleEmittersIsolatedToolTip", "Toggle whether or not the selected emitters are isolated."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FNiagaraEditorUtilities::ToggleSelectedEmittersIsolated, OwningSystemViewModel.ToSharedRef()), FCanExecuteAction(), FGetActionCheckState::CreateStatic(&FNiagaraEditorUtilities::GetSelectedEmittersIsolatedCheckState, OwningSystemViewModel.ToSharedRef()) ), EUserInterfaceActionType::ToggleButton )
232       Вызывает Section.AddMenuEntry( "RenameEmitter", LOCTEXT("RenameEmitter", "Rename Emitter"), LOCTEXT("RenameEmitterToolTip", "Rename this local emitter copy."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(EmitterHandleViewModel, &FNiagaraEmitterHandleViewModel::SetIsRenamePending, true) ) )
242       Вызывает Section.AddSeparator("DebugEmitterSplit")
243       Вызывает Section.AddMenuEntry( "DebugEmitter", LOCTEXT("DebugEmitter", "Watch Emitter In Niagara Debugger"), LOCTEXT("DebugEmitterToolTip", "Open Niagara Debugger and track this emitter in the world"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(EmitterHandleViewModel, &FNiagaraEmitterHandleViewModel::BeginDebugEmitter) ) )
252       Вызывает Section.AddSeparator("DebugEmitterSplit2")
255     Вызывает Section.AddMenuEntry( "RemoveParentEmitter", LOCTEXT("RemoveParentEmitter", "Remove Parent Emitter"), LOCTEXT("RemoveParentEmitterToolTip", "Removes this emitter's parent, preventing inheritance of any further changes."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(EmitterViewModel, &FNiagaraEmitterViewModel::RemoveParentEmitter), FCanExecuteAction::CreateLambda( [bSingleSelection, bHasParent = EmitterViewModel->HasParentEmitter()]() { return bSingleSelection && bHasParent; } ) ) )
271     Вызывает Section.AddMenuEntry( "ShowEmitterInContentBrowser", LOCTEXT("ShowEmitterInContentBrowser", "Show in Content Browser"), LOCTEXT("ShowEmitterInContentBrowserToolTip", "Show the selected emitter in the Content Browser."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FNiagaraEditorUtilities::ShowParentEmitterInContentBrowser, EmitterViewModel), FCanExecuteAction::CreateLambda( [bSingleSelection, bHasParent = EmitterViewModel->HasParentEmitter()]() { return bSingleSelection && bHasParent; } ) ) )
287     Вызывает Section.AddMenuEntry( "CreateAssetFromThis", LOCTEXT("CreateAssetFromThisEmitter", "Create Asset From This"), LOCTEXT("CreateAssetFromThisEmitterToolTip", "Create an emitter asset from this emitter."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FNiagaraEditorUtilities::CreateAssetFromEmitter, EmitterHandleViewModel), FCanExecuteAction::CreateLambda( [bSingleSelection, EmitterHandleViewModel]() { return bSingleSelection && EmitterHandleViewModel->GetOwningSystemEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset; } ) ) )
307 Объявляет — FToolMenuSection& EditSection = Menu->AddSection("EmitterEdit", LOCTEXT("Edit", "Edit"));
309 Вызывает EditSection.AddMenuEntry(FGenericCommands::Get().Cut)
310 Вызывает EditSection.AddMenuEntry(FGenericCommands::Get().Copy)
311 Вызывает EditSection.AddMenuEntry(FGenericCommands::Get().Delete)
312 Вызывает EditSection.AddMenuEntry(FGenericCommands::Get().Rename)
316 Объявляет — FToolMenuSection& Section = Menu->AddSection("Alignment", LOCTEXT("Alignment", "Alignment"));
317 Вызывает Section.AddSubMenu( "Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { { FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); } { FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
```

<a id="sym-386126"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 264 · function

```
UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90102()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [bSingleSelection, bHasParent = EmitterViewModel->HasParentEmitter()]
265 Возвращает bSingleSelection && bHasParent
```

<a id="sym-386127"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 280 · function

```
UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90202()
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [bSingleSelection, bHasParent = EmitterViewModel->HasParentEmitter()]
281 Возвращает bSingleSelection && bHasParent
```

<a id="sym-386128"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 296 · function

```
UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90302()
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [bSingleSelection, EmitterHandleViewModel]
297 Возвращает bSingleSelection && EmitterHandleViewModel->GetOwningSystemEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset
```

<a id="sym-386129"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 322 · function

```
UNiagaraOverviewNode::GetNodeContextMenuActions::__anon578050b90402(UToolMenu* InMenu)
```

Лямбда AST · строки 322–335

```
321 Захват лямбды — []
324 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
325 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
326 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
327 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
331 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
332 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
333 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-386130"></a>

## UNiagaraOverviewNode::CanCreateUnderSpecifiedSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 339 · function

```
bool UNiagaraOverviewNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 339–342

```
341 Возвращает Schema->IsA<UEdGraphSchema_NiagaraSystemOverview>()
```

<a id="sym-386131"></a>

## UNiagaraOverviewNode::GetOwningSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraOverviewNode.cpp, строка 344 · function

```
UNiagaraSystem * UNiagaraOverviewNode::GetOwningSystem() const
```

AST · строки 344–347

```
346 Возвращает OwningSystem
```

<a id="sym-386132"></a>

## UNiagaraParameterCollectionFactoryNew::UNiagaraParameterCollectionFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterCollectionFactoryNew.cpp, строка 13 · function

```
UNiagaraParameterCollectionFactoryNew::UNiagaraParameterCollectionFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
14 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UNiagaraParameterCollection::StaticClass()
18 Записывает в bCreateNew значение false
19 Записывает в bEditAfterNew значение true
20 Записывает в bCreateNew значение true
```

<a id="sym-386133"></a>

## UNiagaraParameterCollectionFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterCollectionFactoryNew.cpp, строка 23 · function

```
UObject * UNiagaraParameterCollectionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–31

```
25 Вызывает check(Class->IsChildOf(UNiagaraParameterCollection::StaticClass()))
27 Объявляет — UNiagaraParameterCollection* NewCollection = NewObject<UNiagaraParameterCollection>(InParent, Class, Name, Flags | RF_Transactional);
28 Вызывает NewCollection->RefreshCompileId()
30 Возвращает NewCollection
```

<a id="sym-386134"></a>

## UNiagaraParameterCollectionInstanceFactoryNew::UNiagaraParameterCollectionInstanceFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterCollectionFactoryNew.cpp, строка 35 · function

```
UNiagaraParameterCollectionInstanceFactoryNew::UNiagaraParameterCollectionInstanceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–45

```
36 Инициализирует — : Super(ObjectInitializer)
39 Записывает в SupportedClass значение UNiagaraParameterCollectionInstance::StaticClass()
40 Записывает в bCreateNew значение false
41 Записывает в bEditAfterNew значение true
42 Записывает в bCreateNew значение true
44 Записывает в InitialParent значение nullptr
```

<a id="sym-386135"></a>

## UNiagaraParameterCollectionInstanceFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterCollectionFactoryNew.cpp, строка 47 · function

```
UObject * UNiagaraParameterCollectionInstanceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 47–59

```
49 Вызывает check(Class->IsChildOf(UNiagaraParameterCollectionInstance::StaticClass()))
51 Объявляет — UNiagaraParameterCollectionInstance* NewCollection = NewObject<UNiagaraParameterCollectionInstance>(InParent, Class, Name, Flags | RF_Transactional);
53 Если (InitialParent)
55   Вызывает NewCollection->SetParent(InitialParent)
58 Возвращает NewCollection
```

<a id="sym-386136"></a>

## UNiagaraParameterDefinitions::UNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 14 · function

```
UNiagaraParameterDefinitions::UNiagaraParameterDefinitions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–23

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bPromoteToTopInAddMenus значение false
18 Записывает в MenuSortOrder значение 100
19 Если (UniqueId.IsValid() == false)
21   Записывает в UniqueId значение FGuid::NewGuid()
```

<a id="sym-386137"></a>

## UNiagaraParameterDefinitions::~UNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 25 · function

```
UNiagaraParameterDefinitions::~UNiagaraParameterDefinitions()
```

AST · строки 25–31

```
27 Перебор — for (FParameterDefinitionsBindingNameSubscription& Subscription : ExternalParameterDefinitionsSubscriptions)
29   Вызывает Subscription.SubscribedParameterDefinitions->GetOnParameterDefinitionsChanged().RemoveAll(this)
```

<a id="sym-386138"></a>

## UNiagaraParameterDefinitions::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 33 · function

```
void UNiagaraParameterDefinitions::PostLoad()
```

AST · строки 33–41

```
35 Вызывает Super::PostLoad()
36 Если (HasAnyFlags(RF_ClassDefaultObject) == false && GetPackage() != GetTransientPackage())
38   Вызывает FNiagaraEditorModule::Get().EnsureReservedDefinitionUnique(UniqueId)
39   Вызывает SynchronizeWithSubscribedParameterDefinitions()
```

<a id="sym-386139"></a>

## UNiagaraParameterDefinitions::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 43 · function

```
void UNiagaraParameterDefinitions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 43–47

```
45 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
46 Вызывает OnParameterDefinitionsChangedDelegate.Broadcast()
```

<a id="sym-386140"></a>

## UNiagaraParameterDefinitions::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 49 · function

```
void UNiagaraParameterDefinitions::AddParameter(const FNiagaraVariable & NewVariable)
```

AST · строки 49–58

```
51 Объявляет — FScopedTransaction AddTransaction(LOCTEXT("AddParameter", "Add Parameter"));
52 Вызывает Modify()
53 Объявляет — TObjectPtr<UNiagaraScriptVariable>& NewScriptVariable = ScriptVariables.Add_GetRef(NewObject<UNiagaraScriptVariable>(this, FName(), RF_Transactional));
54 Вызывает NewScriptVariable->Init(NewVariable, FNiagaraVariableMetaData())
55 Вызывает NewScriptVariable->SetIsStaticSwitch(false)
56 Вызывает NewScriptVariable->SetIsSubscribedToParameterDefinitions(true)
57 Вызывает NotifyParameterDefinitionsChanged()
```

<a id="sym-386141"></a>

## UNiagaraParameterDefinitions::HasParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 60 · function

```
bool UNiagaraParameterDefinitions::HasParameter(const FNiagaraVariable & Variable)
```

AST · строки 60–68

```
62 Объявляет — TObjectPtr<UNiagaraScriptVariable>* NewScriptVariable = ScriptVariables.FindByPredicate([Variable](TObjectPtr<UNiagaraScriptVariable> ScriptVariable) { return ScriptVariable->Variable == Variable; });
67 Возвращает NewScriptVariable != nullptr
```

<a id="sym-386142"></a>

## UNiagaraParameterDefinitions::HasParameter::__anon497bc2f90102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 63 · function

```
UNiagaraParameterDefinitions::HasParameter::__anon497bc2f90102(TObjectPtr<UNiagaraScriptVariable> ScriptVariable)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [Variable]
64 Возвращает ScriptVariable->Variable == Variable
```

<a id="sym-386143"></a>

## UNiagaraParameterDefinitions::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 70 · function

```
void UNiagaraParameterDefinitions::FindOrAddParameter(const FNiagaraVariable & Variable)
```

AST · строки 70–81

```
72 Объявляет — TObjectPtr<UNiagaraScriptVariable>* NewScriptVariable = ScriptVariables.FindByPredicate([Variable](TObjectPtr<UNiagaraScriptVariable> ScriptVariable) { return ScriptVariable->Variable == Variable; });
77 Если (NewScriptVariable == nullptr)
79   Вызывает AddParameter(Variable)
```

<a id="sym-386144"></a>

## UNiagaraParameterDefinitions::FindOrAddParameter::__anon497bc2f90202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 73 · function

```
UNiagaraParameterDefinitions::FindOrAddParameter::__anon497bc2f90202(TObjectPtr<UNiagaraScriptVariable> ScriptVariable)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [Variable]
74 Возвращает ScriptVariable->Variable == Variable
```

<a id="sym-386145"></a>

## UNiagaraParameterDefinitions::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 83 · function

```
void UNiagaraParameterDefinitions::RemoveParameter(const FNiagaraVariable & VariableToRemove)
```

AST · строки 83–95

```
85 Объявляет — const int32 Idx = ScriptVariables.IndexOfByPredicate([&VariableToRemove](const UNiagaraScriptVariable* ScriptVariable){ return ScriptVariable->Variable == VariableToRemove; });
86 Если (Idx != INDEX_NONE)
88   Вызывает Modify()
89   Объявляет — const FGuid RemovedScriptVarGuid = ScriptVariables[Idx]->Metadata.GetVariableGuid();
91   Вызывает UnsubscribeBindingNameFromExternalParameterDefinitions(RemovedScriptVarGuid)
92   Вызывает ScriptVariables.RemoveAtSwap(Idx, EAllowShrinking::No)
93   Вызывает NotifyParameterDefinitionsChanged()
```

<a id="sym-386146"></a>

## UNiagaraParameterDefinitions::RemoveParameter::__anon497bc2f90302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 85 · function

```
UNiagaraParameterDefinitions::RemoveParameter::__anon497bc2f90302(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&VariableToRemove]
85 Возвращает ScriptVariable->Variable == VariableToRemove
```

<a id="sym-386147"></a>

## UNiagaraParameterDefinitions::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 97 · function

```
void UNiagaraParameterDefinitions::RenameParameter(const FNiagaraVariable & VariableToRename,const FName NewName)
```

AST · строки 97–109

```
99 Если (TObjectPtr<UNiagaraScriptVariable>* ScriptVariablePtr = ScriptVariables.FindByPredicate([&VariableToRename](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable == VariableToRename; }))
101   Объявляет — const FNiagaraVariable OldVariable = VariableToRename;
102   Вызывает Modify()
103   Объявляет — UNiagaraScriptVariable* ScriptVariable = *ScriptVariablePtr;
104   Вызывает ScriptVariable->Modify()
105   Вызывает ScriptVariable->Variable.SetName(NewName)
106   Вызывает ScriptVariable->UpdateChangeId()
107   Вызывает NotifyParameterDefinitionsChanged()
```

<a id="sym-386148"></a>

## UNiagaraParameterDefinitions::RenameParameter::__anon497bc2f90402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 99 · function

```
UNiagaraParameterDefinitions::RenameParameter::__anon497bc2f90402(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [&VariableToRename]
99 Возвращает ScriptVariable->Variable == VariableToRename
```

<a id="sym-386149"></a>

## UNiagaraParameterDefinitions::GetParametersConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 111 · function

```
const TArray<UNiagaraScriptVariable * > & UNiagaraParameterDefinitions::GetParametersConst() const
```

Границы Ctags · строки 111–114

```
113 Возвращает ScriptVariables
```

<a id="sym-386150"></a>

## UNiagaraParameterDefinitions::GetChangeIdHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 116 · function

```
int32 UNiagaraParameterDefinitions::GetChangeIdHash() const
```

AST · строки 116–124

```
118 Объявляет — int32 ChangeIdHash = 0;
119 Перебор — for (const UNiagaraScriptVariable* ScriptVar : ScriptVariables)
121   Записывает в ChangeIdHash значение HashCombine(ChangeIdHash, GetTypeHash(ScriptVar->GetChangeId()))
123 Возвращает ChangeIdHash
```

<a id="sym-386151"></a>

## UNiagaraParameterDefinitions::GetParameterIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 126 · function

```
TSet<FGuid> UNiagaraParameterDefinitions::GetParameterIds() const
```

AST · строки 126–135

```
128 Объявляет — TSet<FGuid> OutParameterIds;
129 Вызывает OutParameterIds.Reserve(ScriptVariables.Num())
130 Перебор — for (const UNiagaraScriptVariable* ScriptVariable : ScriptVariables)
132   Вызывает OutParameterIds.Add(ScriptVariable->Metadata.GetVariableGuid())
134 Возвращает OutParameterIds
```

<a id="sym-386152"></a>

## UNiagaraParameterDefinitions::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 137 · function

```
UNiagaraScriptVariable * UNiagaraParameterDefinitions::GetScriptVariable(const FNiagaraVariable & Var)
```

AST · строки 137–144

```
139 Если (TObjectPtr<UNiagaraScriptVariable> const* ScriptVarPtr = ScriptVariables.FindByPredicate([Var](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Variable == Var; }))
141   Возвращает *ScriptVarPtr
143 Возвращает nullptr
```

<a id="sym-386153"></a>

## UNiagaraParameterDefinitions::GetScriptVariable::__anon497bc2f90502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 139 · function

```
UNiagaraParameterDefinitions::GetScriptVariable::__anon497bc2f90502(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [Var]
139 Возвращает ScriptVar->Variable == Var
```

<a id="sym-386154"></a>

## UNiagaraParameterDefinitions::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 146 · function

```
UNiagaraScriptVariable * UNiagaraParameterDefinitions::GetScriptVariable(const FGuid & ScriptVarId)
```

AST · строки 146–153

```
148 Если (TObjectPtr<UNiagaraScriptVariable> const* ScriptVarPtr = ScriptVariables.FindByPredicate([ScriptVarId](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Metadata.GetVariableGuid() == ScriptVarId; }))
150   Возвращает *ScriptVarPtr
152 Возвращает nullptr
```

<a id="sym-386155"></a>

## UNiagaraParameterDefinitions::GetScriptVariable::__anon497bc2f90602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 148 · function

```
UNiagaraParameterDefinitions::GetScriptVariable::__anon497bc2f90602(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [ScriptVarId]
148 Возвращает ScriptVar->Metadata.GetVariableGuid() == ScriptVarId
```

<a id="sym-386156"></a>

## UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 155 · function

```
void UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions,const FGuid & ExternalScriptVarId,const FGuid & InternalScriptVarId)
```

AST · строки 155–177

```
157 Объявляет — FParameterDefinitionsBindingNameSubscription* LibrarySubscription = ExternalParameterDefinitionsSubscriptions.FindByPredicate([NewParameterDefinitions](const FParameterDefinitionsBindingNameSubscription& Subscription) { return Subscription.SubscribedParameterDefinitions->GetUniqueID() == NewParameterDefinitions->GetUniqueID(); });
158 Если (!LibrarySubscription)
160   Объявляет — FParameterDefinitionsBindingNameSubscription& NewLibrarySubscription = ExternalParameterDefinitionsSubscriptions.AddDefaulted_GetRef();
161   Записывает в NewLibrarySubscription.SubscribedParameterDefinitions значение NewParameterDefinitions
162   Записывает в LibrarySubscription значение &NewLibrarySubscription
165 Объявляет — FScriptVarBindingNameSubscription* BindingNameSubscription = LibrarySubscription->BindingNameSubscriptions.FindByPredicate([&ExternalScriptVarId](const FScriptVarBindingNameSubscription& Subscription){ return Subscription.ExternalScriptVarId == ExternalScriptVarId; });
166 Если (!BindingNameSubscription)
168   Объявляет — FScriptVarBindingNameSubscription& NewBindingNameSubscription = LibrarySubscription->BindingNameSubscriptions.AddDefaulted_GetRef();
169   Записывает в NewBindingNameSubscription.ExternalScriptVarId значение ExternalScriptVarId
170   Записывает в BindingNameSubscription значение &NewBindingNameSubscription
173 Если (ensureMsgf(BindingNameSubscription->InternalScriptVarIds.Contains(InternalScriptVarId) == false, TEXT("Tried to add internal script var key that was already linked!")))
175   Вызывает BindingNameSubscription->InternalScriptVarIds.Add(InternalScriptVarId)
```

<a id="sym-386157"></a>

## UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions::__anon497bc2f90702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 157 · function

```
UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions::__anon497bc2f90702(const FParameterDefinitionsBindingNameSubscription& Subscription)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [NewParameterDefinitions]
157 Возвращает Subscription.SubscribedParameterDefinitions->GetUniqueID() == NewParameterDefinitions->GetUniqueID()
```

<a id="sym-386158"></a>

## UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions::__anon497bc2f90802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 165 · function

```
UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions::__anon497bc2f90802(const FScriptVarBindingNameSubscription& Subscription)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [&ExternalScriptVarId]
165 Возвращает Subscription.ExternalScriptVarId == ExternalScriptVarId
```

<a id="sym-386159"></a>

## UNiagaraParameterDefinitions::UnsubscribeBindingNameFromExternalParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 179 · function

```
void UNiagaraParameterDefinitions::UnsubscribeBindingNameFromExternalParameterDefinitions(const FGuid & InternalScriptVarToUnsubscribeId)
```

AST · строки 179–188

```
181 Перебор — for (FParameterDefinitionsBindingNameSubscription& LibrarySubscription : ExternalParameterDefinitionsSubscriptions)
183   Перебор — for (FScriptVarBindingNameSubscription& BindingNameSubscription : LibrarySubscription.BindingNameSubscriptions)
185     Вызывает BindingNameSubscription.InternalScriptVarIds.Remove(InternalScriptVarToUnsubscribeId)
```

<a id="sym-386160"></a>

## UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 190 · function

```
void UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions()
```

AST · строки 190–238

```
192 Цикл — for (int32 LibraryIdx = ExternalParameterDefinitionsSubscriptions.Num() - 1; LibraryIdx > -1; --LibraryIdx)
194   Объявляет — FParameterDefinitionsBindingNameSubscription& LibrarySubscription = ExternalParameterDefinitionsSubscriptions[LibraryIdx];
195   Если (LibrarySubscription.SubscribedParameterDefinitions == nullptr)
197     Вызывает ExternalParameterDefinitionsSubscriptions.RemoveAt(LibraryIdx)
198     Переходит к следующей итерации — continue;
201   Цикл — for (int32 BindingIdx = LibrarySubscription.BindingNameSubscriptions.Num() - 1; BindingIdx > -1; --BindingIdx)
203     Объявляет — const FScriptVarBindingNameSubscription& BindingNameSubscription = LibrarySubscription.BindingNameSubscriptions[BindingIdx];
204     Объявляет — const FGuid& ExternalScriptVarId = BindingNameSubscription.ExternalScriptVarId;
205     Если (const UNiagaraScriptVariable* ExternalScriptVar = LibrarySubscription.SubscribedParameterDefinitions->GetScriptVariable(ExternalScriptVarId))
207       Объявляет — const FGuid& ExternalScriptVarChangeId = ExternalScriptVar->GetChangeId();
208       Объявляет — const FName& ExternalScriptVarName = ExternalScriptVar->Variable.GetName();
209       Перебор — for (const FGuid& InternalScriptVarId : BindingNameSubscription.InternalScriptVarIds)
211         Если (TObjectPtr<UNiagaraScriptVariable> const* ScriptVarPtr = ScriptVariables.FindByPredicate([&InternalScriptVarId](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Metadata.GetVariableGuid() == InternalScriptVarId; }))
213           Объявляет — UNiagaraScriptVariable* ScriptVar = *ScriptVarPtr;
214           Если (ScriptVar->GetChangeId() != ExternalScriptVarChangeId)
216             Вызывает ScriptVar->DefaultBinding.SetName(ExternalScriptVarName)
217             Вызывает ScriptVar->SetChangeId(ExternalScriptVarChangeId)
218             Вызывает NotifyParameterDefinitionsChanged()
221         Иначе
223           Вызывает ensureMsgf(false, TEXT("Failed to find script variable with matching key to subscriptions list! Deleted a parameter without deleting the subscription record!"))
227     Иначе
230       Вызывает LibrarySubscription.BindingNameSubscriptions.RemoveAt(BindingIdx)
231       Если (LibrarySubscription.BindingNameSubscriptions.Num() == 0)
233         Вызывает ExternalParameterDefinitionsSubscriptions.RemoveAt(LibraryIdx)
```

<a id="sym-386161"></a>

## UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions::__anon497bc2f90902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 211 · function

```
UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions::__anon497bc2f90902(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [&InternalScriptVarId]
211 Возвращает ScriptVar->Metadata.GetVariableGuid() == InternalScriptVarId
```

<a id="sym-386162"></a>

## UNiagaraParameterDefinitions::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 240 · function

```
TArray<UNiagaraParameterDefinitions * > UNiagaraParameterDefinitions::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

AST · строки 240–267

```
242 Объявляет — const TArray<UNiagaraParameterDefinitions*> SubscribedParameterDefinitions = bSkipSubscribedParameterDefinitions ? GetSubscribedParameterDefinitions() : TArray<UNiagaraParameterDefinitions*>();
243 Объявляет — auto GetParameterDefinitionsIsSubscribed = [&SubscribedParameterDefinitions](const UNiagaraParameterDefinitions* ParameterDefinitions)->bool { return SubscribedParameterDefinitions.ContainsByPredicate([&ParameterDefinitions](const UNiagaraParameterDefinitions* SubscribedParameterDefinitions) { return ParameterDefinitions->GetDefinitionsUniqueId() == SubscribedParameterDefinitions->GetDefinitionsUniqueId(); }); };
247 Объявляет — TArray<FAssetData> ParameterDefinitionsAssetData;
248 Объявляет — TArray<UNiagaraParameterDefinitions*> AvailableParameterDefinitions;
249 Объявляет — TArray<FString> ExternalPackagePaths = { GetPackage()->GetOutermost()->GetPathName() };
250 Вызывает ensureMsgf(FNiagaraEditorUtilities::GetAvailableParameterDefinitions(ExternalPackagePaths, ParameterDefinitionsAssetData), TEXT("Failed to get parameter libraries!"))
252 Перебор — for (const FAssetData& ParameterDefinitionsAssetDatum : ParameterDefinitionsAssetData)
254   Объявляет — UNiagaraParameterDefinitions* ParameterDefinitions = Cast<UNiagaraParameterDefinitions>(ParameterDefinitionsAssetDatum.GetAsset());
255   Если (ParameterDefinitions == nullptr)
257     Переходит к следующей итерации — continue;
259   Иначе
259     Если (bSkipSubscribedParameterDefinitions && GetParameterDefinitionsIsSubscribed(ParameterDefinitions))
261       Переходит к следующей итерации — continue;
263   Вызывает AvailableParameterDefinitions.Add(ParameterDefinitions)
266 Возвращает AvailableParameterDefinitions
```

<a id="sym-386163"></a>

## UNiagaraParameterDefinitions::GetAvailableParameterDefinitions::__anon497bc2f90a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 243 · function

```
bool UNiagaraParameterDefinitions::GetAvailableParameterDefinitions::__anon497bc2f90a02(const UNiagaraParameterDefinitions* ParameterDefinitions)
```

Лямбда AST · строки 243–245

```
243 Захват лямбды — [&SubscribedParameterDefinitions]
244 Возвращает SubscribedParameterDefinitions.ContainsByPredicate([&ParameterDefinitions](const UNiagaraParameterDefinitions* SubscribedParameterDefinitions) { return ParameterDefinitions->GetDefinitionsUniqueId() == SubscribedParameterDefinitions->GetDefinitionsUniqueId(); })
```

<a id="sym-386164"></a>

## UNiagaraParameterDefinitions::GetAvailableParameterDefinitions::__anon497bc2f90a02::__anon497bc2f90b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 244 · function

```
UNiagaraParameterDefinitions::GetAvailableParameterDefinitions::__anon497bc2f90a02::__anon497bc2f90b02(const UNiagaraParameterDefinitions* SubscribedParameterDefinitions)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [&ParameterDefinitions]
244 Возвращает ParameterDefinitions->GetDefinitionsUniqueId() == SubscribedParameterDefinitions->GetDefinitionsUniqueId()
```

<a id="sym-386165"></a>

## UNiagaraParameterDefinitions::GetSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 269 · function

```
const TArray<UNiagaraParameterDefinitions * > UNiagaraParameterDefinitions::GetSubscribedParameterDefinitions() const
```

AST · строки 269–277

```
271 Объявляет — TArray<UNiagaraParameterDefinitions*> OutSubscribedParameterDefinitions;
272 Перебор — for (const FParameterDefinitionsBindingNameSubscription& Subscription : ExternalParameterDefinitionsSubscriptions)
274   Вызывает OutSubscribedParameterDefinitions.Add(Subscription.SubscribedParameterDefinitions)
276 Возвращает OutSubscribedParameterDefinitions
```

<a id="sym-386166"></a>

## UNiagaraParameterDefinitions::NotifyParameterDefinitionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitions.cpp, строка 279 · function

```
void UNiagaraParameterDefinitions::NotifyParameterDefinitionsChanged()
```

Передаёт управление OnParameterDefinitionsChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает OnParameterDefinitionsChangedDelegate.Broadcast()
```

<a id="sym-386167"></a>

## UNiagaraParameterDefinitionsFactory::UNiagaraParameterDefinitionsFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitionsFactory.cpp, строка 11 · function

```
UNiagaraParameterDefinitionsFactory::UNiagaraParameterDefinitionsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UNiagaraParameterDefinitions::StaticClass()
15 Записывает в bEditAfterNew значение true
16 Записывает в bCreateNew значение true
```

<a id="sym-386168"></a>

## UNiagaraParameterDefinitionsFactory::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterDefinitionsFactory.cpp, строка 19 · function

```
UObject * UNiagaraParameterDefinitionsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–26

```
21 Вызывает check(Class->IsChildOf(UNiagaraParameterDefinitions::StaticClass()))
23 Объявляет — UNiagaraParameterDefinitions* NewLibrary = NewObject<UNiagaraParameterDefinitions>(InParent, Class, Name, Flags | RF_Transactional);
25 Возвращает NewLibrary
```

<a id="sym-386169"></a>

## NiagaraDebugShouldLogEntriesByNameSubstring

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 53 · function

```
bool NiagaraDebugShouldLogEntriesByNameSubstring(const FString & InNameStr)
```

AST · строки 53–64

```
55 Перебор — for (const FString& Str : CheckTheseNameSubstrings)
57   Если (InNameStr.EndsWith(Str))
59     Возвращает true
63 Возвращает false
```

<a id="sym-386170"></a>

## NiagaraDebugShouldLogEntriesByNameSubstring

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 65 · function

```
bool NiagaraDebugShouldLogEntriesByNameSubstring(const FName & InName)
```

AST · строки 65–74

```
67 Если (CheckTheseNameSubstrings.Num() == 0)
69   Возвращает false
72 Объявляет — FString NameStr = InName.ToString();
73 Возвращает NiagaraDebugShouldLogEntriesByNameSubstring(NameStr)
```

<a id="sym-386171"></a>

## FGraphTraversalHandle::PushNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 81 · function

```
void FGraphTraversalHandle::PushNode(const UEdGraphNode * Node)
```

AST · строки 81–94

```
83 Если (ensure(Node))
85   Вызывает ensure(Node->NodeGuid.IsValid())
86   Вызывает Path.Push(Node->NodeGuid)
87   Вызывает FriendlyPath.Push(Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString())
89 Иначе
91   Вызывает Path.Push(FGuid())
92   Вызывает FriendlyPath.Push(FString())
```

<a id="sym-386172"></a>

## FGraphTraversalHandle::PushNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 96 · function

```
void FGraphTraversalHandle::PushNode(const FNiagaraCompilationNode * Node)
```

AST · строки 96–109

```
98 Если (ensure(Node))
100   Вызывает ensure(Node->NodeGuid.IsValid())
101   Вызывает Path.Push(Node->NodeGuid)
102   Вызывает FriendlyPath.Push(Node->FullTitle)
104 Иначе
106   Вызывает Path.Push(FGuid())
107   Вызывает FriendlyPath.Push(FString())
```

<a id="sym-386173"></a>

## FGraphTraversalHandle::PushPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 111 · function

```
void FGraphTraversalHandle::PushPin(const UEdGraphPin * Pin)
```

AST · строки 111–138

```
113 Если (ensure(Pin && Pin->GetOwningNode()))
115   Вызывает PushNode(Pin->GetOwningNode())
117   Если (Pin->PersistentGuid.IsValid())
119     Вызывает Path.Push(Pin->PersistentGuid)
121   Иначе
123     Объявляет — int32 Index = Pin->GetOwningNode()->GetPinIndex((UEdGraphPin*)Pin);
124     Объявляет — FGuid PinIndexGuid(Index, 0, 0, 0);
125     Вызывает Path.Push(PinIndexGuid)
128   Вызывает FriendlyPath.Push(Pin->GetOwningNode()->GetNodeTitle(ENodeTitleType::FullTitle).ToString() + TEXT("->") + Pin->PinName.ToString())
130 Иначе
132   Вызывает Path.Push(FGuid())
133   Вызывает FriendlyPath.Push(FString())
135   Вызывает Path.Push(FGuid())
136   Вызывает FriendlyPath.Push(FString())
```

<a id="sym-386174"></a>

## FGraphTraversalHandle::PushPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 140 · function

```
void FGraphTraversalHandle::PushPin(const FNiagaraCompilationPin * Pin)
```

AST · строки 140–166

```
142 Если (ensure(Pin && Pin->OwningNode))
144   Вызывает PushNode(Pin->OwningNode)
146   Если (Pin->PersistentGuid.IsValid())
148     Вызывает Path.Push(Pin->PersistentGuid)
150   Иначе
152     Объявляет — FGuid PinIndexGuid(Pin->SourcePinIndex, 0, 0, 0);
153     Вызывает Path.Push(PinIndexGuid)
156   Вызывает FriendlyPath.Push(Pin->OwningNode->FullTitle + TEXT("->") + Pin->PinName.ToString())
158 Иначе
160   Вызывает Path.Push(FGuid())
161   Вызывает FriendlyPath.Push(FString())
163   Вызывает Path.Push(FGuid())
164   Вызывает FriendlyPath.Push(FString())
```

<a id="sym-386175"></a>

## FGraphTraversalHandle::PopNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 168 · function

```
void FGraphTraversalHandle::PopNode()
```

AST · строки 168–172

```
170 Вызывает Path.Pop()
171 Вызывает FriendlyPath.Pop()
```

<a id="sym-386176"></a>

## FGraphTraversalHandle::PopPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 175 · function

```
void FGraphTraversalHandle::PopPin()
```

AST · строки 175–181

```
177 Вызывает PopNode()
179 Вызывает Path.Pop()
180 Вызывает FriendlyPath.Pop()
```

<a id="sym-386177"></a>

## TNiagaraParameterMapHistory::TNiagaraParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 184 · function

```
TNiagaraParameterMapHistory::TNiagaraParameterMapHistory()
```

Выполняет присваивание OriginatingScriptUsage из ENiagaraScriptUsage::Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в OriginatingScriptUsage значение ENiagaraScriptUsage::Function
```

<a id="sym-386178"></a>

## FNiagaraParameterUtilities::GetValidNamespacesForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 189 · function

```
void FNiagaraParameterUtilities::GetValidNamespacesForReading(const UNiagaraScript * InScript,TArray<FString> & OutputNamespaces)
```

AST · строки 189–192

```
191 Вызывает GetValidNamespacesForReading(InScript->GetUsage(), 0, OutputNamespaces)
```

<a id="sym-386179"></a>

## FNiagaraParameterUtilities::GetValidNamespacesForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 194 · function

```
void FNiagaraParameterUtilities::GetValidNamespacesForReading(ENiagaraScriptUsage InScriptUsage,int32 InUsageBitmask,TArray<FString> & OutputNamespaces)
```

AST · строки 194–219

```
196 Объявляет — TArray<ENiagaraScriptUsage> SupportedContexts;
197 Вызывает SupportedContexts.Add(InScriptUsage)
198 Если (UNiagaraScript::IsStandaloneScript(InScriptUsage))
200   Вызывает SupportedContexts.Append(UNiagaraScript::GetSupportedUsageContextsForBitmask(InUsageBitmask))
203 Вызывает OutputNamespaces.Add(PARAM_MAP_MODULE_STR)
204 Вызывает OutputNamespaces.Add(PARAM_MAP_ENGINE_STR)
205 Вызывает OutputNamespaces.Add(PARAM_MAP_NPC_STR)
206 Вызывает OutputNamespaces.Add(PARAM_MAP_USER_STR)
207 Вызывает OutputNamespaces.Add(PARAM_MAP_SYSTEM_STR)
208 Вызывает OutputNamespaces.Add(PARAM_MAP_EMITTER_STR)
209 Вызывает OutputNamespaces.Add(PARAM_MAP_INDICES_STR)
211 Перебор — for (ENiagaraScriptUsage Usage : SupportedContexts)
213   Если (UNiagaraScript::IsParticleScript(Usage))
215     Вызывает OutputNamespaces.Add(PARAM_MAP_ATTRIBUTE_STR)
216     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-386180"></a>

## FNiagaraParameterUtilities::GetNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 221 · function

```
FString FNiagaraParameterUtilities::GetNamespace(const FNiagaraVariable & InVar,bool bIncludeDelimiter)
```

AST · строки 221–236

```
223 Объявляет — TArray<FString> SplitName;
224 Вызывает InVar.GetName().ToString().ParseIntoArray(SplitName, TEXT("."))
226 Вызывает check(SplitName.Num() > 0)
228 Если (bIncludeDelimiter)
230   Возвращает SplitName[0] + TEXT(".")
232 Иначе
234   Возвращает SplitName[0]
```

<a id="sym-386181"></a>

## FNiagaraParameterUtilities::IsValidNamespaceForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 238 · function

```
bool FNiagaraParameterUtilities::IsValidNamespaceForReading(ENiagaraScriptUsage InScriptUsage,int32 InUsageBitmask,FString Namespace)
```

AST · строки 238–279

```
240 Объявляет — TArray<FString> OutputNamespaces;
241 Вызывает GetValidNamespacesForReading(InScriptUsage, InUsageBitmask, OutputNamespaces)
243 Объявляет — TArray<FString> ConcernedNamespaces;
244 Вызывает ConcernedNamespaces.Add(PARAM_MAP_MODULE_STR)
245 Вызывает ConcernedNamespaces.Add(PARAM_MAP_ENGINE_STR)
246 Вызывает ConcernedNamespaces.Add(PARAM_MAP_NPC_STR)
247 Вызывает ConcernedNamespaces.Add(PARAM_MAP_USER_STR)
248 Вызывает ConcernedNamespaces.Add(PARAM_MAP_SYSTEM_STR)
249 Вызывает ConcernedNamespaces.Add(PARAM_MAP_EMITTER_STR)
250 Вызывает ConcernedNamespaces.Add(PARAM_MAP_ATTRIBUTE_STR)
251 Вызывает ConcernedNamespaces.Add(PARAM_MAP_INDICES_STR)
254 Если (!Namespace.EndsWith(TEXT(".")))
256   Вызывает Namespace.Append(TEXT("."))
260 Перебор — for (const FString& ValidNamespace : OutputNamespaces)
262   Если (Namespace.StartsWith(ValidNamespace))
264     Возвращает true
269 Перебор — for (const FString& ConcernedNamespace : ConcernedNamespaces)
271   Если (Namespace.StartsWith(ConcernedNamespace))
273     Возвращает false
278 Возвращает true
```

<a id="sym-386182"></a>

## TNiagaraParameterMapHistory::RegisterParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 282 · function

```
int32 TNiagaraParameterMapHistory::RegisterParameterMapPin(const FPin * Pin)
```

AST · строки 282–286

```
284 Объявляет — int32 RetIdx = MapPinHistory.Add(Pin);
285 Возвращает RetIdx
```

<a id="sym-386183"></a>

## TNiagaraParameterMapHistory::RegisterConstantPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 289 · function

```
void TNiagaraParameterMapHistory::RegisterConstantPin(const FGraphTraversalHandle & InTraversalPath,const FPin * InPin,const FString & InValue)
```

AST · строки 289–308

```
291 Если (GraphBridge::IsStaticPin(InPin))
293   Объявляет — FGraphTraversalHandle Handle = InTraversalPath;
294   Вызывает Handle.PushPin(InPin)
296   Объявляет — FString* FoundValue = PinToConstantValues.Find(Handle);
297   Если (FoundValue != nullptr)
299     Вызывает ensure(*FoundValue == InValue)
301   Вызывает PinToConstantValues.Add(Handle, InValue)
303   Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(Handle.ToString(true)))
305     Вызывает UE_LOGF(LogNiagaraEditor, Log, "RegisterConstantPin \"%ls\" Pin: \"%ls\"", *InValue, *Handle.ToString(true))
```

<a id="sym-386184"></a>

## TNiagaraParameterMapHistory::RegisterConstantVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 312 · function

```
void TNiagaraParameterMapHistory::RegisterConstantVariableWrite(const FString & InValue,int32 VarIdx,bool bIsSettingDefault,bool bLinkNotValue)
```

AST · строки 312–337

```
315 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
317 Если (bIsSettingDefault == false && PerVariableConstantValue.Num() > VarIdx && VarIdx >= 0)
319   Вызывает PerVariableConstantValue[VarIdx].AddUnique(InValue)
321   Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(Variables[VarIdx].GetName().ToString()))
323     Вызывает UE_LOGF(LogNiagaraEditor, Log, "RegisterConstantVariableWrite Value \"%ls\" Var: \"%ls\"", *InValue, *Variables[VarIdx].GetName().ToString())
326 Иначе
326   Если (bIsSettingDefault == true && PerVariableConstantDefaultValue.Num() > VarIdx && VarIdx >= 0)
328     Вызывает PerVariableConstantDefaultValue[VarIdx].AddUnique(InValue)
330     Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(Variables[VarIdx].GetName().ToString()))
332       Вызывает UE_LOGF(LogNiagaraEditor, Log, "RegisterConstantVariableWrite Default \"%ls\" Var: \"%ls\"", *InValue, *Variables[VarIdx].GetName().ToString())
```

<a id="sym-386185"></a>

## TNiagaraParameterMapHistory::BeginNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 340 · function

```
uint32 TNiagaraParameterMapHistory::BeginNodeVisitation(const FNode * Node)
```

AST · строки 340–346

```
342 Объявляет — uint32 AddedIndex = MapNodeVisitations.Add(Node);
343 Вызывает MapNodeVariableMetaData.Add(TTuple<uint32, uint32>(Variables.Num(), 0))
344 Вызывает check(MapNodeVisitations.Num() == MapNodeVariableMetaData.Num())
345 Возвращает AddedIndex
```

<a id="sym-386186"></a>

## TNiagaraParameterMapHistory::EndNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 349 · function

```
void TNiagaraParameterMapHistory::EndNodeVisitation(uint32 IndexFromBeginNode)
```

AST · строки 349–354

```
351 Вызывает check(IndexFromBeginNode < (uint32)MapNodeVisitations.Num())
352 Вызывает check(MapNodeVisitations.Num() == MapNodeVariableMetaData.Num())
353 Записывает в MapNodeVariableMetaData[IndexFromBeginNode].Value значение Variables.Num()
```

<a id="sym-386187"></a>

## TNiagaraParameterMapHistory::FindVariableByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 358 · function

```
int32 TNiagaraParameterMapHistory::FindVariableByName(const FName & VariableName,bool bAllowPartialMatch) const
```

AST · строки 358–373

```
360 Если (!bAllowPartialMatch)
362   Объявляет — int32 FoundIdx = Variables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == VariableName); });
367   Возвращает FoundIdx
369 Иначе
371   Возвращает FNiagaraVariable::SearchArrayForPartialNameMatch(Variables, VariableName)
```

<a id="sym-386188"></a>

## TNiagaraParameterMapHistory::FindVariableByName::__anon5cd3d3cd0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 363 · function

```
bool TNiagaraParameterMapHistory::FindVariableByName::__anon5cd3d3cd0102(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&]
364 Возвращает (InObj.GetName() == VariableName)
```

<a id="sym-386189"></a>

## TNiagaraParameterMapHistory::FindVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 377 · function

```
int32 TNiagaraParameterMapHistory::FindVariable(const FName & VariableName,const FNiagaraTypeDefinition & Type) const
```

AST · строки 377–385

```
379 Объявляет — int32 FoundIdx = Variables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == VariableName && InObj.GetType() == Type); });
384 Возвращает FoundIdx
```

<a id="sym-386190"></a>

## TNiagaraParameterMapHistory::FindVariable::__anon5cd3d3cd0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 380 · function

```
bool TNiagaraParameterMapHistory::FindVariable::__anon5cd3d3cd0202(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [&]
381 Возвращает (InObj.GetName() == VariableName && InObj.GetType() == Type)
```

<a id="sym-386191"></a>

## TNiagaraParameterMapHistory::ConditionalUpdateAliasedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 393 · function

```
void TNiagaraParameterMapHistory::ConditionalUpdateAliasedVariable(int32 VariableIndex,const FNiagaraVariableBase & InAliasedVariable)
```

AST · строки 393–406

```
395 Если (VariablesWithOriginalAliasesIntact.IsValidIndex(VariableIndex))
397   Объявляет — FNiagaraVariable& AliasedVariable = VariablesWithOriginalAliasesIntact[VariableIndex];
399   Если (AliasedVariable.GetName() != InAliasedVariable.GetName() && !FNiagaraParameterUtilities::IsAliasedModuleParameter(AliasedVariable) && FNiagaraParameterUtilities::IsAliasedModuleParameter(InAliasedVariable))
403     Вызывает AliasedVariable.SetName(InAliasedVariable.GetName())
```

<a id="sym-386192"></a>

## TNiagaraParameterMapHistory::AddVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 409 · function

```
int32 TNiagaraParameterMapHistory::AddVariable(const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,FName ModuleName,const FPin * InPin,TOptional<FNiagaraVariableMetaData> InMetaData)
```

AST · строки 409–457

```
416 Объявляет — FNiagaraVariable Var = InVar;
418 Объявляет — int32 FoundIdx = FindVariable(Var.GetName(), Var.GetType());
419 Если (FoundIdx == INDEX_NONE)
421   Записывает в FoundIdx значение Variables.Add(Var)
422   Вызывает VariablesWithOriginalAliasesIntact.Add(InAliasedVar)
423   Вызывает PerVariableWarnings.AddDefaulted(1)
424   Вызывает PerVariableWriteHistory.AddDefaulted(1)
425   Вызывает PerVariableReadHistory.AddDefaulted(1)
426   Вызывает PerVariableConstantValue.AddDefaulted(1)
427   Вызывает PerVariableConstantDefaultValue.AddDefaulted(1)
429   Если (InMetaData.IsSet())
431     Вызывает VariableMetaData.Add(InMetaData.GetValue())
432     Вызывает check(Variables.Num() == VariableMetaData.Num())
435 Иначе
437   Если (Variables[FoundIdx].GetType() != Var.GetType())
439     Вызывает PerVariableWarnings[FoundIdx].Append(FString::Printf(TEXT("Type mismatch %s instead of %s in map!"), *Var.GetType().GetName(), *Variables[FoundIdx].GetType().GetName()))
442   Вызывает ConditionalUpdateAliasedVariable(FoundIdx, InAliasedVar)
445 Если (InPin != nullptr)
447   Вызывает PerVariableWriteHistory[FoundIdx].Emplace(InPin, ModuleName)
450 Вызывает check(Variables.Num() == PerVariableWarnings.Num())
451 Вызывает check(Variables.Num() == PerVariableReadHistory.Num())
452 Вызывает check(Variables.Num() == PerVariableWriteHistory.Num())
453 Вызывает check(Variables.Num() == PerVariableConstantValue.Num())
454 Вызывает check(Variables.Num() == PerVariableConstantDefaultValue.Num())
456 Возвращает FoundIdx
```

<a id="sym-386193"></a>

## TNiagaraParameterMapHistory::AddExternalVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 460 · function

```
int32 TNiagaraParameterMapHistory::AddExternalVariable(const FNiagaraVariable & Var)
```

Возвращает результат AddVariable с аргументами Var, Var, NAME_None, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает AddVariable(Var, Var, NAME_None, nullptr)
```

<a id="sym-386194"></a>

## TNiagaraParameterMapHistory::GetFinalPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 466 · function

```
const typename GraphBridge::FPin * TNiagaraParameterMapHistory::GetFinalPin() const
```

AST · строки 466–473

```
468 Если (MapPinHistory.Num() > 0)
470   Возвращает MapPinHistory[MapPinHistory.Num() - 1]
472 Возвращает nullptr
```

<a id="sym-386195"></a>

## TNiagaraParameterMapHistory::GetOriginalPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 476 · function

```
const typename GraphBridge::FPin * TNiagaraParameterMapHistory::GetOriginalPin() const
```

AST · строки 476–483

```
478 Если (MapPinHistory.Num() > 0)
480   Возвращает MapPinHistory[0]
482 Возвращает nullptr
```

<a id="sym-386196"></a>

## FNiagaraParameterUtilities::ResolveEmitterAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 486 · function

```
FName FNiagaraParameterUtilities::ResolveEmitterAlias(const FName & InName,const FString & InAlias)
```

AST · строки 486–499

```
489 Если (InAlias.IsEmpty())
491   Возвращает InName
494 Объявляет — FNiagaraVariable Var(FNiagaraTypeDefinition::GetFloatDef(), InName);
495 Объявляет — FNiagaraAliasContext ResolveAliasesContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript);
496 Вызывает ResolveAliasesContext.ChangeEmitterToEmitterName(InAlias)
497 Записывает в Var значение FNiagaraUtilities::ResolveAliases(Var, ResolveAliasesContext)
498 Возвращает Var.GetName()
```

<a id="sym-386197"></a>

## FNiagaraParameterUtilities::MakeSafeNamespaceString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 503 · function

```
FString FNiagaraParameterUtilities::MakeSafeNamespaceString(const FString & InStr)
```

AST · строки 503–507

```
505 Объявляет — FString Sanitized = FNiagaraHlslTranslator::GetSanitizedSymbolName(InStr);
506 Возвращает Sanitized
```

<a id="sym-386198"></a>

## FNiagaraParameterUtilities::ResolveAsBasicAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 510 · function

```
FNiagaraVariable FNiagaraParameterUtilities::ResolveAsBasicAttribute(const FNiagaraVariable & InVar,bool bSanitizeString)
```

AST · строки 510–529

```
512 Если (IsAttribute(InVar))
514   Объявляет — FString ParamName = InVar.GetName().ToString();
515   Вызывает ParamName.RemoveAt(0, FString(PARAM_MAP_ATTRIBUTE_STR).Len())
517   Если (bSanitizeString)
519     Записывает в ParamName значение MakeSafeNamespaceString(ParamName)
521   Объявляет — FNiagaraVariable RetVar = InVar;
522   Вызывает RetVar.SetName(*ParamName)
523   Возвращает RetVar
525 Иначе
527   Возвращает InVar
```

<a id="sym-386199"></a>

## FNiagaraParameterUtilities::BasicAttributeToNamespacedAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 531 · function

```
FNiagaraVariable FNiagaraParameterUtilities::BasicAttributeToNamespacedAttribute(const FNiagaraVariable & InVar,bool bSanitizeString)
```

AST · строки 531–544

```
533 Объявляет — FString ParamName = InVar.GetName().ToString();
534 Вызывает ParamName.InsertAt(0, FString(PARAM_MAP_ATTRIBUTE_STR))
536 Если (bSanitizeString)
538   Записывает в ParamName значение MakeSafeNamespaceString(ParamName)
541 Объявляет — FNiagaraVariable RetVar = InVar;
542 Вызывает RetVar.SetName(*ParamName)
543 Возвращает RetVar
```

<a id="sym-386200"></a>

## FNiagaraParameterUtilities::VariableToNamespacedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 546 · function

```
FNiagaraVariable FNiagaraParameterUtilities::VariableToNamespacedVariable(const FNiagaraVariable & InVar,FString Namespace)
```

AST · строки 546–562

```
548 Объявляет — FString ParamName = Namespace;
549 Если (Namespace.EndsWith(TEXT(".")))
551   Обновляет ParamName операцией += с InVar.GetName().ToString()
553 Иначе
555   Обновляет ParamName операцией += с TEXT(".") + InVar.GetName().ToString()
559 Объявляет — FNiagaraVariable RetVar = InVar;
560 Вызывает RetVar.SetName(*ParamName)
561 Возвращает RetVar
```

<a id="sym-386201"></a>

## FNiagaraParameterUtilities::IsInNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 564 · function

```
bool FNiagaraParameterUtilities::IsInNamespace(const FNiagaraVariableBase & InVar,const FString & Namespace)
```

AST · строки 564–583

```
566 Объявляет — const bool FastTest = InVar.IsInNameSpace(Namespace);
582 Возвращает FastTest
```

<a id="sym-386202"></a>

## FNiagaraParameterUtilities::IsAliasedModuleParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 585 · function

```
bool FNiagaraParameterUtilities::IsAliasedModuleParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_MODULE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает IsInNamespace(InVar, PARAM_MAP_MODULE_STR)
```

<a id="sym-386203"></a>

## FNiagaraParameterUtilities::IsAliasedEmitterParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 590 · function

```
bool FNiagaraParameterUtilities::IsAliasedEmitterParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_EMITTER_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает IsInNamespace(InVar, PARAM_MAP_EMITTER_STR)
```

<a id="sym-386204"></a>

## FNiagaraParameterUtilities::IsAliasedEmitterParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 595 · function

```
bool FNiagaraParameterUtilities::IsAliasedEmitterParameter(const FString & InVarName)
```

AST · строки 595–598

```
597 Возвращает IsAliasedEmitterParameter(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), *InVarName))
```

<a id="sym-386205"></a>

## FNiagaraParameterUtilities::IsSystemParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 601 · function

```
bool FNiagaraParameterUtilities::IsSystemParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_SYSTEM_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает IsInNamespace(InVar, PARAM_MAP_SYSTEM_STR)
```

<a id="sym-386206"></a>

## FNiagaraParameterUtilities::IsEngineParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 606 · function

```
bool FNiagaraParameterUtilities::IsEngineParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_ENGINE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает IsInNamespace(InVar, PARAM_MAP_ENGINE_STR)
```

<a id="sym-386207"></a>

## FNiagaraParameterUtilities::IsPerInstanceEngineParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 611 · function

```
bool FNiagaraParameterUtilities::IsPerInstanceEngineParameter(const FNiagaraVariable & InVar,const FString & EmitterAlias)
```

AST · строки 611–616

```
613 Объявляет — FString EmitterEngineNamespaceAlias = TEXT("Engine.") + EmitterAlias + TEXT(".");
614 Возвращает IsInNamespace(InVar, PARAM_MAP_ENGINE_OWNER_STR) || IsInNamespace(InVar, PARAM_MAP_ENGINE_SYSTEM_STR) || IsInNamespace(InVar, PARAM_MAP_ENGINE_EMITTER_STR) || IsInNamespace(InVar, EmitterEngineNamespaceAlias)
```

<a id="sym-386208"></a>

## FNiagaraParameterUtilities::IsUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 618 · function

```
bool FNiagaraParameterUtilities::IsUserParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_USER_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает IsInNamespace(InVar, PARAM_MAP_USER_STR)
```

<a id="sym-386209"></a>

## FNiagaraParameterUtilities::IsRapidIterationParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 623 · function

```
bool FNiagaraParameterUtilities::IsRapidIterationParameter(const FNiagaraVariable & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_RAPID_ITERATION_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает IsInNamespace(InVar, PARAM_MAP_RAPID_ITERATION_STR)
```

<a id="sym-386210"></a>

## FNiagaraParameterUtilities::SplitRapidIterationParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 628 · function

```
bool FNiagaraParameterUtilities::SplitRapidIterationParameterName(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage,FString & EmitterName,FString & FunctionCallName,FString & InputName)
```

AST · строки 628–654

```
630 Объявляет — TArray<FString> SplitName;
631 Вызывает InVar.GetName().ToString().ParseIntoArray(SplitName, TEXT("."))
632 Объявляет — int32 MinimumSplitCount = InUsage == ENiagaraScriptUsage::SystemSpawnScript || InUsage == ENiagaraScriptUsage::SystemUpdateScript ? 3 : 4;
633 Если (SplitName.Num() >= MinimumSplitCount && (SplitName[0] + ".") == PARAM_MAP_RAPID_ITERATION_STR)
635   Объявляет — int32 CurrentIndex = 1;
636   Если (InUsage == ENiagaraScriptUsage::SystemSpawnScript || InUsage == ENiagaraScriptUsage::SystemUpdateScript)
638     Записывает в EmitterName значение FString()
640   Иначе
642     Записывает в EmitterName значение SplitName[CurrentIndex]
643     Операция — CurrentIndex++
646   Записывает в FunctionCallName значение SplitName[CurrentIndex]
647   Операция — CurrentIndex++
650   Записывает в InputName значение FString::Join(TArrayView<FString>(SplitName).Slice(CurrentIndex, SplitName.Num() - CurrentIndex), TEXT("."))
651   Возвращает true
653 Возвращает false
```

<a id="sym-386211"></a>

## FNiagaraParameterUtilities::IsAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 656 · function

```
bool FNiagaraParameterUtilities::IsAttribute(const FNiagaraVariableBase & InVar)
```

Возвращает результат IsInNamespace с аргументами InVar, PARAM_MAP_ATTRIBUTE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает IsInNamespace(InVar, PARAM_MAP_ATTRIBUTE_STR)
```

<a id="sym-386212"></a>

## TNiagaraParameterMapHistory::GetDefaultValuePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 662 · function

```
const typename GraphBridge::FInputPin * TNiagaraParameterMapHistory::GetDefaultValuePin(int32 VarIdx) const
```

AST · строки 662–673

```
664 Если (PerVariableWriteHistory[VarIdx].Num() > 0)
666   Объявляет — const TModuleScopedPin<FPin>& ScopedPin = PerVariableWriteHistory[VarIdx][0];
667   Если (ScopedPin.Pin != nullptr && ScopedPin.Pin->Direction == EEdGraphPinDirection::EGPD_Input && GraphBridge::IsParameterMapGet(GraphBridge::GetOwningNode(ScopedPin.Pin)))
669     Возвращает GraphBridge::GetPinAsInput(ScopedPin.Pin)
672 Возвращает nullptr
```

<a id="sym-386213"></a>

## DoesVariableIncludeNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 675 · function

```
bool DoesVariableIncludeNamespace(const FName & InVariableName,const TCHAR * Namespace)
```

AST · строки 675–688

```
677 Объявляет — TArray<FString> SplitName;
678 Вызывает InVariableName.ToString().ParseIntoArray(SplitName, TEXT("."))
680 Цикл — for (int32 i = 1; i < SplitName.Num() - 1; i++)
682   Если (SplitName[i].Equals(Namespace, ESearchCase::IgnoreCase))
684     Возвращает true
687 Возвращает false
```

<a id="sym-386214"></a>

## ReplaceVariableNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 690 · function

```
FName ReplaceVariableNamespace(const FName & InVariableName,const TCHAR * Namespace)
```

AST · строки 690–711

```
692 Объявляет — TArray<FString> SplitName;
693 Вызывает InVariableName.ToString().ParseIntoArray(SplitName, TEXT("."))
695 Объявляет — TArray<FString> JoinString;
696 Объявляет — bool bFound = false;
697 Цикл — for (int32 i = 0; i < SplitName.Num(); i++)
699   Если (!bFound && SplitName[i].Equals(Namespace, ESearchCase::IgnoreCase))
701     Записывает в bFound значение true
702     Переходит к следующей итерации — continue;
704   Иначе
706     Вызывает JoinString.Add(SplitName[i])
710 Возвращает *FString::Join(JoinString, TEXT("."))
```

<a id="sym-386215"></a>

## FNiagaraParameterUtilities::IsInitialName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 713 · function

```
bool FNiagaraParameterUtilities::IsInitialName(const FName & InVariableName)
```

Возвращает результат DoesVariableIncludeNamespace с аргументами InVariableName, PARAM_MAP_INITIAL_BASE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает DoesVariableIncludeNamespace(InVariableName, PARAM_MAP_INITIAL_BASE_STR)
```

<a id="sym-386216"></a>

## FNiagaraParameterUtilities::IsInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 718 · function

```
bool FNiagaraParameterUtilities::IsInitialValue(const FNiagaraVariableBase & InVar)
```

AST · строки 718–721

```
720 Возвращает IsInitialName(InVar.GetName())
```

<a id="sym-386217"></a>

## FNiagaraParameterUtilities::IsPreviousName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 723 · function

```
bool FNiagaraParameterUtilities::IsPreviousName(const FName & InVariableName)
```

Возвращает результат DoesVariableIncludeNamespace с аргументами InVariableName, PARAM_MAP_PREVIOUS_BASE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает DoesVariableIncludeNamespace(InVariableName, PARAM_MAP_PREVIOUS_BASE_STR)
```

<a id="sym-386218"></a>

## FNiagaraParameterUtilities::IsPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 728 · function

```
bool FNiagaraParameterUtilities::IsPreviousValue(const FNiagaraVariableBase & InVar)
```

AST · строки 728–731

```
730 Возвращает IsPreviousName(InVar.GetName())
```

<a id="sym-386219"></a>

## FNiagaraParameterUtilities::GetSourceForInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 733 · function

```
FNiagaraVariable FNiagaraParameterUtilities::GetSourceForInitialValue(const FNiagaraVariable & InVar)
```

AST · строки 733–738

```
735 Объявляет — FNiagaraVariable Var = InVar;
736 Вызывает Var.SetName(GetSourceForInitialValue(InVar.GetName()))
737 Возвращает Var
```

<a id="sym-386220"></a>

## FNiagaraParameterUtilities::GetSourceForInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 740 · function

```
FName FNiagaraParameterUtilities::GetSourceForInitialValue(const FName & InVariableName)
```

Возвращает результат ReplaceVariableNamespace с аргументами InVariableName, PARAM_MAP_INITIAL_BASE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает ReplaceVariableNamespace(InVariableName, PARAM_MAP_INITIAL_BASE_STR)
```

<a id="sym-386221"></a>

## FNiagaraParameterUtilities::GetSourceForPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 745 · function

```
FNiagaraVariable FNiagaraParameterUtilities::GetSourceForPreviousValue(const FNiagaraVariable & InVar)
```

AST · строки 745–750

```
747 Объявляет — FNiagaraVariable Var = InVar;
748 Вызывает Var.SetName(GetSourceForPreviousValue(InVar.GetName()))
749 Возвращает Var
```

<a id="sym-386222"></a>

## FNiagaraParameterUtilities::GetSourceForPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 752 · function

```
FName FNiagaraParameterUtilities::GetSourceForPreviousValue(const FName & InVariableName)
```

Возвращает результат ReplaceVariableNamespace с аргументами InVariableName, PARAM_MAP_PREVIOUS_BASE_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает ReplaceVariableNamespace(InVariableName, PARAM_MAP_PREVIOUS_BASE_STR)
```

<a id="sym-386223"></a>

## TNiagaraParameterMapHistory::IsPrimaryDataSetOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 758 · function

```
bool TNiagaraParameterMapHistory::IsPrimaryDataSetOutput(const FNiagaraVariableBase & InVar,const UNiagaraScript * InScript,bool bAllowDataInterfaces,bool bAllowStatics) const
```

AST · строки 758–761

```
760 Возвращает IsPrimaryDataSetOutput(InVar, InScript->GetUsage(), bAllowDataInterfaces)
```

<a id="sym-386224"></a>

## TNiagaraParameterMapHistory::IsPrimaryDataSetOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 764 · function

```
bool TNiagaraParameterMapHistory::IsPrimaryDataSetOutput(const FNiagaraVariableBase & InVar,ENiagaraScriptUsage Usage,bool bAllowDataInterfaces,bool bAllowStatics) const
```

AST · строки 764–795

```
766 Если (bAllowDataInterfaces == false && InVar.GetType().GetClass() != nullptr)
768   Возвращает false
771 Если (bAllowStatics == false && InVar.GetType().IsStatic())
773   Возвращает false
776 Если (Usage == ENiagaraScriptUsage::EmitterSpawnScript || Usage == ENiagaraScriptUsage::EmitterUpdateScript || Usage == ENiagaraScriptUsage::SystemSpawnScript || Usage == ENiagaraScriptUsage::SystemUpdateScript)
781   Перебор — for (const FString& EmitterEncounteredNamespace : EmitterNamespacesEncountered)
783     Если (InVar.IsInNameSpace(EmitterEncounteredNamespace))
785       Возвращает true
788   Возвращает InVar.IsInNameSpace(FStringView(PARAM_MAP_SYSTEM_STR)) || InVar.IsInNameSpace(FStringView(PARAM_MAP_EMITTER_STR))
790 Иначе
790   Если (Usage == ENiagaraScriptUsage::Module || Usage == ENiagaraScriptUsage::Function)
792     Возвращает InVar.IsInNameSpace(FStringView(PARAM_MAP_MODULE_STR))
794 Возвращает InVar.IsInNameSpace(FStringView(PARAM_MAP_ATTRIBUTE_STR))
```

<a id="sym-386225"></a>

## FNiagaraParameterUtilities::IsWrittenToScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 797 · function

```
bool FNiagaraParameterUtilities::IsWrittenToScriptUsage(const FNiagaraVariable & InVar,ENiagaraScriptUsage Usage,bool bAllowDataInterfaces)
```

AST · строки 797–814

```
799 Если (bAllowDataInterfaces == false && InVar.GetType().GetClass() != nullptr)
801   Возвращает false
804 Если (Usage == ENiagaraScriptUsage::EmitterSpawnScript || Usage == ENiagaraScriptUsage::EmitterUpdateScript || Usage == ENiagaraScriptUsage::SystemSpawnScript || Usage == ENiagaraScriptUsage::SystemUpdateScript)
807   Возвращает IsInNamespace(InVar, PARAM_MAP_SYSTEM_STR) || IsInNamespace(InVar, PARAM_MAP_EMITTER_STR)
809 Иначе
809   Если (Usage == ENiagaraScriptUsage::Module || Usage == ENiagaraScriptUsage::Function)
811     Возвращает IsInNamespace(InVar, PARAM_MAP_MODULE_STR)
813 Возвращает IsInNamespace(InVar, PARAM_MAP_ATTRIBUTE_STR)
```

<a id="sym-386226"></a>

## FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 816 · function

```
FNiagaraVariable FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage)
```

AST · строки 816–831

```
818 Если (UNiagaraScript::IsParticleScript(InUsage))
820   Возвращает VariableToNamespacedVariable(InVar, PARAM_MAP_EMITTER_STR)
822 Иначе
822   Если (UNiagaraScript::IsStandaloneScript(InUsage))
824     Возвращает VariableToNamespacedVariable(InVar, PARAM_MAP_MODULE_STR)
826   Иначе
826     Если (UNiagaraScript::IsEmitterSpawnScript(InUsage) || UNiagaraScript::IsEmitterUpdateScript(InUsage) || UNiagaraScript::IsSystemSpawnScript(InUsage) || UNiagaraScript::IsSystemUpdateScript(InUsage))
828       Возвращает VariableToNamespacedVariable(InVar, PARAM_MAP_USER_STR)
830 Возвращает InVar
```

<a id="sym-386227"></a>

## FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 833 · function

```
FNiagaraVariable FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable(const FNiagaraVariable & InVar,const UNiagaraScript * InScript)
```

AST · строки 833–836

```
835 Возвращает MoveToExternalConstantNamespaceVariable(InVar, InScript->GetUsage())
```

<a id="sym-386228"></a>

## FNiagaraParameterUtilities::IsExportableExternalConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 838 · function

```
bool FNiagaraParameterUtilities::IsExportableExternalConstant(const FNiagaraVariable & InVar,const UNiagaraScript * InScript)
```

AST · строки 838–848

```
840 Если (InScript->IsEquivalentUsage(ENiagaraScriptUsage::SystemSpawnScript))
842   Возвращает IsExternalConstantNamespace(InVar, InScript, FGuid())
844 Иначе
846   Возвращает false
```

<a id="sym-386229"></a>

## FNiagaraParameterUtilities::IsExternalConstantNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 850 · function

```
bool FNiagaraParameterUtilities::IsExternalConstantNamespace(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage,int32 InUsageBitmask)
```

AST · строки 850–897

```
853 Если (IsInNamespace(InVar, PARAM_MAP_NPC_STR))
855   Возвращает true
859 Если (IsInNamespace(InVar, PARAM_MAP_ENGINE_STR))
861   Возвращает true
864 Если (IsInNamespace(InVar, PARAM_MAP_USER_STR))
866   Возвращает true
869 Если (IsInNamespace(InVar, PARAM_MAP_INDICES_STR))
871   Возвращает true
877 Если (UNiagaraScript::IsStandaloneScript(InUsage))
879   Объявляет — TArray<ENiagaraScriptUsage> SupportedContexts = UNiagaraScript::GetSupportedUsageContextsForBitmask(InUsageBitmask);
880   Если (((!SupportedContexts.Contains(ENiagaraScriptUsage::EmitterSpawnScript) && !SupportedContexts.Contains(ENiagaraScriptUsage::EmitterUpdateScript)) && IsInNamespace(InVar, PARAM_MAP_EMITTER_STR)) || ((!SupportedContexts.Contains(ENiagaraScriptUsage::SystemSpawnScript) && !SupportedContexts.Contains(ENiagaraScriptUsage::SystemUpdateScript)) && IsInNamespace(InVar, PARAM_MAP_SYSTEM_STR)))
883     Возвращает true
888 Если (UNiagaraScript::IsParticleScript(InUsage))
890   Если (IsInNamespace(InVar, PARAM_MAP_EMITTER_STR) || IsInNamespace(InVar, PARAM_MAP_SYSTEM_STR))
892     Возвращает true
896 Возвращает false
```

<a id="sym-386230"></a>

## FNiagaraParameterUtilities::IsExternalConstantNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 899 · function

```
bool FNiagaraParameterUtilities::IsExternalConstantNamespace(const FNiagaraVariable & InVar,const UNiagaraScript * InScript,const FGuid & VersionGuid)
```

AST · строки 899–902

```
901 Возвращает IsExternalConstantNamespace(InVar, InScript->GetUsage(), InScript->GetScriptData(VersionGuid)->ModuleUsageBitmask)
```

<a id="sym-386231"></a>

## TNiagaraParameterMapHistory::GetFinalOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 905 · function

```
const typename GraphBridge::FOutputNode * TNiagaraParameterMapHistory::GetFinalOutputNode() const
```

AST · строки 905–913

```
907 Если (const FPin* Pin = GetFinalPin())
909   Возвращает GraphBridge::AsOutputNode(GraphBridge::GetOwningNode(Pin))
912 Возвращает nullptr
```

<a id="sym-386232"></a>

## FNiagaraParameterUtilities::ConvertVariableToRapidIterationConstantName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 915 · function

```
FNiagaraVariable FNiagaraParameterUtilities::ConvertVariableToRapidIterationConstantName(FNiagaraVariable InVar,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

Возвращает результат FNiagaraUtilities::ConvertVariableToRapidIterationConstantName с аргументами InVar, InEmitterName, InUsage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает FNiagaraUtilities::ConvertVariableToRapidIterationConstantName(InVar, InEmitterName, InUsage)
```

<a id="sym-386233"></a>

## TNiagaraParameterMapHistory::ShouldIgnoreVariableDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 921 · function

```
bool TNiagaraParameterMapHistory::ShouldIgnoreVariableDefault(const FNiagaraVariable & Var) const
```

AST · строки 921–929

```
925 Объявляет — bool bShouldBeIgnored = false;
926 Обновляет bShouldBeIgnored операцией |= с (Var == FNiagaraVariable(FNiagaraTypeDefinition::GetIDDef(), TEXT("Particles.ID")))
927 Обновляет bShouldBeIgnored операцией |= с (Var == FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Particles.UniqueID")))
928 Возвращает bShouldBeIgnored
```

<a id="sym-386234"></a>

## TNiagaraParameterMapHistory::IsVariableFromCustomIterationNamespaceOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 932 · function

```
bool TNiagaraParameterMapHistory::IsVariableFromCustomIterationNamespaceOverride(const FNiagaraVariable & InVar) const
```

AST · строки 932–943

```
934 Перебор — for (const FName& Name : IterationNamespaceOverridesEncountered)
936   Если (Name.IsValid())
938     Если (InVar.IsInNameSpace(Name))
939       Возвращает true
942 Возвращает false
```

<a id="sym-386235"></a>

## TNiagaraParameterMapHistoryBuilder::TNiagaraParameterMapHistoryBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 946 · function

```
TNiagaraParameterMapHistoryBuilder::TNiagaraParameterMapHistoryBuilder()
```

AST · строки 946–963

```
948 Вызывает ContextuallyVisitedNodes.AddDefaulted(1)
949 Вызывает PinToParameterMapIndices.AddDefaulted(1)
950 Вызывает PinToConstantIndices.AddDefaulted(1)
951 Вызывает VariableToConstantIndices.AddDefaulted(1)
952 Записывает в bFilterByScriptAllowList значение false
953 Записывает в bIgnoreDisabled значение true
954 Записывает в FilterScriptType значение ENiagaraScriptUsage::Function
956 Записывает в ConstantResolver значение MakePimpl<FConstantResolver, EPimplPtrMode::DeepCopy>()
962 Записывает в bIncludeParameterCollectionInfo значение !FUObjectThreadContext::Get().IsRoutingPostLoad
```

<a id="sym-386236"></a>

## TNiagaraParameterMapHistoryBuilder::BuildParameterMaps

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 966 · function

```
void TNiagaraParameterMapHistoryBuilder::BuildParameterMaps(const FOutputNode * OutputNode,bool bRecursive)
```

AST · строки 966–981

```
968 Объявляет — const ENiagaraScriptUsage NodeUsage = GraphBridge::GetOutputNodeUsage(OutputNode);
970 Если (UNiagaraScript::LogCompileStaticVars > 0)
972   Вызывает UE_LOGF(LogNiagaraEditor, Log, "************** BuildParameterMaps %d  **************", int(NodeUsage))
974 Объявляет — TOptional<FName> StackContextAlias = GraphBridge::GetOutputNodeStackContextOverride(OutputNode);
975 Вызывает BeginUsage(NodeUsage, StackContextAlias.Get(ScriptUsageContextNameStack.Num() > 0 ? ScriptUsageContextNameStack.Top() : NAME_None))
977 Объявляет — constexpr bool bFilterForCompilation = true;
978 Вызывает OutputNode->BuildParameterMapHistory(*this, bRecursive, bFilterForCompilation)
980 Вызывает EndUsage()
```

<a id="sym-386237"></a>

## TNiagaraParameterMapHistoryBuilder::EnableScriptAllowList

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 984 · function

```
void TNiagaraParameterMapHistoryBuilder::EnableScriptAllowList(bool bInEnable,ENiagaraScriptUsage InScriptType)
```

AST · строки 984–988

```
986 Записывает в bFilterByScriptAllowList значение bInEnable
987 Записывает в FilterScriptType значение InScriptType
```

<a id="sym-386238"></a>

## TNiagaraParameterMapHistoryBuilder::HasCurrentUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 991 · function

```
bool TNiagaraParameterMapHistoryBuilder::HasCurrentUsageContext() const
```

AST · строки 991–994

```
993 Возвращает RelevantScriptUsageContext.Num() > 0
```

<a id="sym-386239"></a>

## TNiagaraParameterMapHistoryBuilder::ContextContains

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 998 · function

```
bool TNiagaraParameterMapHistoryBuilder::ContextContains(ENiagaraScriptUsage InUsage) const
```

AST · строки 998–1008

```
1000 Если (RelevantScriptUsageContext.Num() == 0)
1002   Возвращает false
1004 Иначе
1006   Возвращает RelevantScriptUsageContext.Contains(InUsage)
```

<a id="sym-386240"></a>

## TNiagaraParameterMapHistoryBuilder::GetCurrentUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1011 · function

```
ENiagaraScriptUsage TNiagaraParameterMapHistoryBuilder::GetCurrentUsageContext() const
```

AST · строки 1011–1016

```
1013 Если (RelevantScriptUsageContext.Num() == 0)
1014   Возвращает ENiagaraScriptUsage::Function
1015 Возвращает RelevantScriptUsageContext.Last()
```

<a id="sym-386241"></a>

## TNiagaraParameterMapHistoryBuilder::GetBaseUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1019 · function

```
ENiagaraScriptUsage TNiagaraParameterMapHistoryBuilder::GetBaseUsageContext() const
```

AST · строки 1019–1024

```
1021 Если (RelevantScriptUsageContext.Num() == 0)
1022   Возвращает ENiagaraScriptUsage::Function
1023 Возвращает RelevantScriptUsageContext[0]
```

<a id="sym-386242"></a>

## TNiagaraParameterMapHistoryBuilder::CreateParameterMap

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1027 · function

```
int32 TNiagaraParameterMapHistoryBuilder::CreateParameterMap()
```

AST · строки 1027–1042

```
1029 Объявляет — int32 RetValue = Histories.AddDefaulted(1);
1030 Объявляет — FHistory& History = Histories[RetValue];
1032 Объявляет — FName StackName = ScriptUsageContextNameStack.Num() > 0 ? ScriptUsageContextNameStack.Top() : NAME_None;
1034 Если (StackName.IsValid())
1036   Вызывает History.IterationNamespaceOverridesEncountered.AddUnique(StackName)
1039 Записывает в History.bParameterCollectionsSkipped значение !bIncludeParameterCollectionInfo
1041 Возвращает RetValue
```

<a id="sym-386243"></a>

## TNiagaraParameterMapHistoryBuilder::BeginNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1045 · function

```
uint32 TNiagaraParameterMapHistoryBuilder::BeginNodeVisitation(int32 WhichParameterMap,const FNode * Node)
```

AST · строки 1045–1055

```
1047 Если (WhichParameterMap != INDEX_NONE)
1049   Возвращает Histories[WhichParameterMap].BeginNodeVisitation(Node)
1051 Иначе
1053   Возвращает INDEX_NONE
```

<a id="sym-386244"></a>

## TNiagaraParameterMapHistoryBuilder::EndNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1058 · function

```
void TNiagaraParameterMapHistoryBuilder::EndNodeVisitation(int32 WhichParameterMap,uint32 IndexFromBeginNode)
```

AST · строки 1058–1064

```
1060 Если (WhichParameterMap != INDEX_NONE)
1062   Возвращает Histories[WhichParameterMap].EndNodeVisitation(IndexFromBeginNode)
```

<a id="sym-386245"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterDataSetWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1067 · function

```
void TNiagaraParameterMapHistoryBuilder::RegisterDataSetWrite(int32 WhichParameterMap,const FNiagaraDataSetID & DataSet)
```

AST · строки 1067–1073

```
1069 Если (Histories.IsValidIndex(WhichParameterMap))
1071   Вызывает Histories[WhichParameterMap].AdditionalDataSetWrites.AddUnique(DataSet)
```

<a id="sym-386246"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1076 · function

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin(int32 WhichParameterMap,const FPin * Pin)
```

AST · строки 1076–1103

```
1078 Если (Pin && UNiagaraScript::LogCompileStaticVars > 0)
1080   Вызывает UE_LOGF(LogNiagaraEditor, Log, "FNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin %d > %ls .... %p", WhichParameterMap, *GraphBridge::GetNodeTitle(GraphBridge::GetOwningNode(Pin)), Pin)
1082 Если (Pin && WhichParameterMap != INDEX_NONE)
1084   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
1086     Вызывает PinToParameterMapIndices.Last().Add(Pin, WhichParameterMap)
1087     Если (UNiagaraScript::LogCompileStaticVars > 0)
1089       Вызывает UE_LOGF(LogNiagaraEditor, Log, "FNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin Added %d", WhichParameterMap)
1092   Иначе
1092     Если (UNiagaraScript::LogCompileStaticVars > 0)
1094       Вызывает UE_LOGF(LogNiagaraEditor, Log, "FNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin Not Output %p", Pin)
1097   Возвращает Histories[WhichParameterMap].RegisterParameterMapPin(Pin)
1099 Иначе
1101   Возвращает INDEX_NONE
```

<a id="sym-386247"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1106 · function

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantPin(int32 WhichConstant,const FPin * Pin)
```

AST · строки 1106–1121

```
1108 Если (WhichConstant != INDEX_NONE)
1110   Вызывает PinToConstantIndices.Last().Add(Pin, WhichConstant)
1112   Если (Histories.Num() > 0)
1113     Вызывает Histories.Last().RegisterConstantPin(ActivePath, Pin, Constants[WhichConstant])
1115   Возвращает WhichConstant
1117 Иначе
1119   Возвращает INDEX_NONE
```

<a id="sym-386248"></a>

## TNiagaraParameterMapHistoryBuilder::IsStaticVariableExportableToOuterScopeBasedOnCurrentContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1124 · function

```
bool TNiagaraParameterMapHistoryBuilder::IsStaticVariableExportableToOuterScopeBasedOnCurrentContext(const FNiagaraVariable & Var) const
```

AST · строки 1124–1139

```
1126 Если ((IsInEncounteredEmitterNamespace(Var) || FNiagaraParameterUtilities::IsAliasedEmitterParameter(Var)) && (ContextContains(ENiagaraScriptUsage::EmitterSpawnScript) || ContextContains(ENiagaraScriptUsage::EmitterUpdateScript)))
1128   Возвращает true
1130 Иначе
1130   Если (FNiagaraParameterUtilities::IsAttribute(Var) && (UNiagaraScript::IsParticleScript(GetBaseUsageContext())))
1132     Возвращает true
1134   Иначе
1134     Если (FNiagaraParameterUtilities::IsSystemParameter(Var) && (UNiagaraScript::IsSystemScript(GetBaseUsageContext()) || UNiagaraScript::IsEmitterScript(GetBaseUsageContext())))
1136       Возвращает true
1138 Возвращает false
```

<a id="sym-386249"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1142 · function

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantVariableWrite(int32 WhichParamMapIdx,int32 WhichConstant,int32 WhichVarIdx,bool bIsSettingDefault,bool bIsLinkNotValue)
```

AST · строки 1142–1196

```
1144 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1145 Если (WhichConstant != INDEX_NONE)
1147   Объявляет — const FNiagaraVariableBase& Var = Histories[WhichParamMapIdx].Variables[WhichVarIdx];
1148   Если (Var.IsValid())
1150     Вызывает VariableToConstantIndices.Last().Add(Var, WhichConstant)
1152     Если (WhichParamMapIdx != INDEX_NONE)
1154       Вызывает Histories[WhichParamMapIdx].RegisterConstantVariableWrite(Constants[WhichConstant], WhichVarIdx, bIsSettingDefault, bIsLinkNotValue)
1157     Если (bIsLinkNotValue == false && Constants[WhichConstant].Len() != 0 && Var.GetType().IsStatic())
1159       Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(Var.GetType());
1160       Если (TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanHandlePinDefaults())
1162         Объявляет — FNiagaraVariable VarWithValue = Var;
1163         Вызывает VarWithValue.AllocateData()
1164         Если (TypeEditorUtilities->SetValueFromPinDefaultString(Constants[WhichConstant], VarWithValue))
1168           Объявляет — int32 LastStaticVarIdx = StaticVariables.Find(Var);
1169           Объявляет — int32 AddedIdx = INDEX_NONE;
1170           Если (LastStaticVarIdx == INDEX_NONE)
1172             Записывает в AddedIdx значение StaticVariables.Add(VarWithValue)
1174           Иначе
1174             Если (false == VarWithValue.HoldsSameData(StaticVariables[LastStaticVarIdx]))
1176               Записывает в AddedIdx значение StaticVariables.Add(VarWithValue)
1179           Если (AddedIdx != INDEX_NONE)
1181             Объявляет — bool bExportable = IsStaticVariableExportableToOuterScopeBasedOnCurrentContext(Var);
1182             Объявляет — int32 AddedBoolIdx = StaticVariableExportable.Emplace(bExportable);
1183             Вызывает ensure(AddedBoolIdx == AddedIdx)
1190   Возвращает WhichConstant
1192 Иначе
1194   Возвращает INDEX_NONE
```

<a id="sym-386250"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1200 · function

```
FString TNiagaraParameterMapHistoryBuilder::GetConstant(int32 InIndex)
```

AST · строки 1200–1205

```
1202 Если (Constants.IsValidIndex(InIndex))
1203   Возвращает Constants[InIndex]
1204 Возвращает FString()
```

<a id="sym-386251"></a>

## TNiagaraParameterMapHistoryBuilder::AddOrGetConstantFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1208 · function

```
int32 TNiagaraParameterMapHistoryBuilder::AddOrGetConstantFromValue(const FString & Value)
```

Возвращает результат Constants.AddUnique с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает Constants.AddUnique(Value)
```

<a id="sym-386252"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantFromInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1214 · function

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantFromInputPin(const FInputPin * InputPin,const FString & PinDefaultValue)
```

AST · строки 1214–1243

```
1216 Объявляет — int32 ConstantIdx = INDEX_NONE;
1217 Если (InputPin && InputPin->Direction == EEdGraphPinDirection::EGPD_Input)
1219   Если (const FOutputPin* ConnectedOutputPin = GraphBridge::GetLinkedOutputPin(InputPin))
1221     Записывает в ConstantIdx значение GetConstantFromOutputPin(ConnectedOutputPin)
1222     Вызывает RegisterConstantPin(ConstantIdx, InputPin)
1224   Иначе
1226     Вызывает ensure(InputPin->Direction == EEdGraphPinDirection::EGPD_Input)
1227     Если (!PinDefaultValue.IsEmpty() && !InputPin->PinName.IsNone())
1229       Записывает в ConstantIdx значение AddOrGetConstantFromValue(PinDefaultValue)
1230       Вызывает RegisterConstantPin(ConstantIdx, InputPin)
1235 Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(InputPin->PinName.ToString()))
1237   Объявляет — FGraphTraversalHandle TestPath = ActivePath;
1238   Вызывает TestPath.PushPin(InputPin)
1239   Вызывает UE_LOGF(LogNiagaraEditor, Log, "RegisterConstantFromInputPin Value \"%ls\" Var: \"%ls\"", ConstantIdx != INDEX_NONE ? *Constants[ConstantIdx] : TEXT("INDEX_NONE"), *TestPath.ToString())
1242 Возвращает ConstantIdx
```

<a id="sym-386253"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1246 · function

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromInputPin(const FInputPin * InputPin) const
```

AST · строки 1246–1266

```
1248 Если (InputPin && InputPin->Direction == EEdGraphPinDirection::EGPD_Input)
1250   Если (InputPin)
1252     Объявляет — const int32* IdxPtr = PinToConstantIndices.Last().Find(InputPin);
1253     Если (IdxPtr != nullptr)
1255       Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(InputPin->PinName.ToString()))
1257         Объявляет — FGraphTraversalHandle TestPath = ActivePath;
1258         Вызывает TestPath.PushPin(InputPin)
1259         Вызывает UE_LOGF(LogNiagaraEditor, Log, "GetConstantFromInputPin Value \"%ls\" Var: \"%ls\"", *Constants[*IdxPtr], *TestPath.ToString())
1261       Возвращает *IdxPtr
1265 Возвращает INDEX_NONE
```

<a id="sym-386254"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1269 · function

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromOutputPin(const FOutputPin * OutputPin) const
```

AST · строки 1269–1289

```
1271 Если (OutputPin && OutputPin->Direction == EEdGraphPinDirection::EGPD_Output)
1273   Если (OutputPin)
1275     Объявляет — const int32* IdxPtr = PinToConstantIndices.Last().Find(OutputPin);
1276     Если (IdxPtr != nullptr)
1278       Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(OutputPin->GetName()))
1280         Объявляет — FGraphTraversalHandle TestPath = ActivePath;
1281         Вызывает TestPath.PushPin(OutputPin)
1282         Вызывает UE_LOGF(LogNiagaraEditor, Log, "GetConstantFromOutputPin Value \"%ls\" Var: \"%ls\"", *Constants[*IdxPtr], *TestPath.ToString())
1284       Возвращает *IdxPtr
1288 Возвращает INDEX_NONE
```

<a id="sym-386255"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1292 · function

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromVariableRead(const FNiagaraVariableBase & InVar)
```

AST · строки 1292–1311

```
1294 Если (InVar.IsValid())
1296   Цикл — for (int32 i = VariableToConstantIndices.Num() - 1; i >= 0; i--)
1298     Объявляет — const int32* IdxPtr = VariableToConstantIndices[i].Find(InVar);
1299     Если (IdxPtr != nullptr)
1301       Если (UNiagaraScript::LogCompileStaticVars > 0 || NiagaraDebugShouldLogEntriesByNameSubstring(ActivePath.ToString()))
1303         Вызывает UE_LOGF(LogNiagaraEditor, Log, "GetConstantFromVariableRead Value \"%ls\" Var: \"%ls\" Path: \"%ls\"", *Constants[*IdxPtr], *InVar.GetName().ToString(), *ActivePath.ToString())
1305       Возвращает *IdxPtr
1310 Возвращает INDEX_NONE
```

<a id="sym-386256"></a>

## TNiagaraParameterMapHistoryBuilder::TraceParameterMapOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1314 · function

```
int32 TNiagaraParameterMapHistoryBuilder::TraceParameterMapOutputPin(const FOutputPin * OutputPin)
```

AST · строки 1314–1328

```
1316 Если (OutputPin && OutputPin->Direction == EEdGraphPinDirection::EGPD_Output)
1318   Если (OutputPin)
1320     Объявляет — const int32* IdxPtr = PinToParameterMapIndices.Last().Find(OutputPin);
1321     Если (IdxPtr != nullptr)
1323       Возвращает *IdxPtr
1327 Возвращает INDEX_NONE
```

<a id="sym-386257"></a>

## TNiagaraParameterMapHistoryBuilder::GetPinPreviouslyVisited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1331 · function

```
bool TNiagaraParameterMapHistoryBuilder::GetPinPreviouslyVisited(const FPin * InPin) const
```

AST · строки 1331–1339

```
1333 Если (InPin != nullptr)
1335   Возвращает GetNodePreviouslyVisited(GraphBridge::GetOwningNode(InPin))
1338 Возвращает true
```

<a id="sym-386258"></a>

## TNiagaraParameterMapHistoryBuilder::GetNodePreviouslyVisited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1343 · function

```
bool TNiagaraParameterMapHistoryBuilder::GetNodePreviouslyVisited(const FNode * Node) const
```

AST · строки 1343–1346

```
1345 Возвращает ContextuallyVisitedNodes.Last().Contains(Node)
```

<a id="sym-386259"></a>

## TNiagaraParameterMapHistoryBuilder::FindMatchingParameterMapFromContextInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1349 · function

```
int32 TNiagaraParameterMapHistoryBuilder::FindMatchingParameterMapFromContextInputs(const FNiagaraVariable & InVar) const
```

AST · строки 1349–1375

```
1351 Если (CallingContext.Num() == 0)
1353   Возвращает INDEX_NONE
1355 Объявляет — const FNode* Node = CallingContext.Last();
1356 Объявляет — TArray<const FInputPin*> Inputs = GraphBridge::GetInputPins(Node);
1358 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
1360   Объявляет — FNiagaraVariable CallInputVar = GraphBridge::GetPinVariable(Inputs[i], false, ENiagaraStructConversion::UserFacing);
1361   Если (CallInputVar.IsEquivalent(InVar) && CallInputVar.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
1363     Объявляет — const FOutputPin* OutputPin = GraphBridge::GetLinkedOutputPin(Inputs[i]);
1364     Если (OutputPin && PinToParameterMapIndices.Num() >= 2)
1366       Объявляет — const int32* ParamMapIdxPtr = PinToParameterMapIndices[PinToParameterMapIndices.Num() - 2].Find(OutputPin);
1367       Если (ParamMapIdxPtr != nullptr)
1369         Возвращает *ParamMapIdxPtr
1374 Возвращает INDEX_NONE
```

<a id="sym-386260"></a>

## TNiagaraParameterMapHistoryBuilder::FindMatchingStaticFromContextInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1378 · function

```
int32 TNiagaraParameterMapHistoryBuilder::FindMatchingStaticFromContextInputs(const FNiagaraVariable & InVar) const
```

AST · строки 1378–1414

```
1380 Если (CallingContext.Num() == 0 || PinToConstantIndices.Num() < 2)
1382   Возвращает INDEX_NONE
1385 Объявляет — const TMap<const FPin*, int32>& ConstantIndexMapping = PinToConstantIndices[PinToConstantIndices.Num() - 2];
1386 Объявляет — const FNode* Node = CallingContext.Last();
1387 Объявляет — TArray<const FInputPin*> Inputs = GraphBridge::GetInputPins(Node);
1389 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
1391   Объявляет — FNiagaraVariable CallInputVar = GraphBridge::GetPinVariable(Inputs[i], false, ENiagaraStructConversion::UserFacing);
1392   Если (CallInputVar.IsEquivalent(InVar))
1394     Объявляет — const int32* IdxPtr = nullptr;
1396     Если (const FOutputPin* OutputPin = GraphBridge::GetLinkedOutputPin(Inputs[i]))
1399       Записывает в IdxPtr значение ConstantIndexMapping.Find(OutputPin)
1401     Иначе
1404       Записывает в IdxPtr значение ConstantIndexMapping.Find(Inputs[i])
1407     Если (IdxPtr)
1409       Возвращает *IdxPtr
1413 Возвращает INDEX_NONE
```

<a id="sym-386261"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1417 · function

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const UNiagaraScript * Script)
```

AST · строки 1417–1425

```
1423 Объявляет — UNiagaraEmitter* Emitter = Script->GetTypedOuter<UNiagaraEmitter>();
1424 Вызывает BeginTranslation(Emitter)
```

<a id="sym-386262"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1428 · function

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const UNiagaraScript * Script)
```

Передаёт управление EmitterNameContextStack.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1428–1431

```
1430 Вызывает EmitterNameContextStack.Reset()
```

<a id="sym-386263"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1434 · function

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const UNiagaraEmitter * Emitter)
```

AST · строки 1434–1446

```
1440 Если (Emitter)
1442   Объявляет — FString EmitterUniqueName = Emitter->GetUniqueEmitterName();
1443   Вызывает EmitterNameContextStack.Add(*EmitterUniqueName)
1445 Вызывает BuildCurrentAliases()
```

<a id="sym-386264"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1449 · function

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const UNiagaraEmitter * Emitter)
```

Передаёт управление EmitterNameContextStack.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1449–1452

```
1451 Вызывает EmitterNameContextStack.Reset()
```

<a id="sym-386265"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1455 · function

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const FString & EmitterUniqueName)
```

AST · строки 1455–1466

```
1461 Если (EmitterUniqueName.IsEmpty() == false)
1463   Вызывает EmitterNameContextStack.Add(*EmitterUniqueName)
1465 Вызывает BuildCurrentAliases()
```

<a id="sym-386266"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1468 · function

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const FString & EmitterUniqueName)
```

Передаёт управление EmitterNameContextStack.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1468–1471

```
1470 Вызывает EmitterNameContextStack.Reset()
```

<a id="sym-386267"></a>

## TNiagaraParameterMapHistoryBuilder::BeginUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1474 · function

```
void TNiagaraParameterMapHistoryBuilder::BeginUsage(ENiagaraScriptUsage InUsage,FName InStageName)
```

AST · строки 1474–1480

```
1476 Вызывает RelevantScriptUsageContext.Push(InUsage)
1477 Вызывает ScriptUsageContextNameStack.Push(InStageName)
1479 Вызывает BuildCurrentAliases()
```

<a id="sym-386268"></a>

## TNiagaraParameterMapHistoryBuilder::EndUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1483 · function

```
void TNiagaraParameterMapHistoryBuilder::EndUsage()
```

AST · строки 1483–1487

```
1485 Вызывает RelevantScriptUsageContext.Pop()
1486 Вызывает ScriptUsageContextNameStack.Pop()
```

<a id="sym-386269"></a>

## TNiagaraParameterMapHistoryBuilder::GetCallingContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1490 · function

```
const typename GraphBridge::FNode * TNiagaraParameterMapHistoryBuilder::GetCallingContext() const
```

AST · строки 1490–1493

```
1492 Возвращает CallingContext.IsEmpty() ? nullptr : CallingContext.Last()
```

<a id="sym-386270"></a>

## TNiagaraParameterMapHistoryBuilder::InTopLevelFunctionCall

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1496 · function

```
bool TNiagaraParameterMapHistoryBuilder::InTopLevelFunctionCall(ENiagaraScriptUsage InFilterScriptType) const
```

AST · строки 1496–1518

```
1498 Если (InFilterScriptType == ENiagaraScriptUsage::EmitterSpawnScript || InFilterScriptType == ENiagaraScriptUsage::EmitterUpdateScript || InFilterScriptType == ENiagaraScriptUsage::SystemSpawnScript || InFilterScriptType == ENiagaraScriptUsage::SystemUpdateScript)
1500   Если (CallingContext.Num() <= 1)
1502     Возвращает true
1504   Иначе
1504     Если (CallingContext.Num() <= 2 && GraphBridge::GetNodeAsEmitter(CallingContext[0]) != nullptr)
1506       Возвращает true
1509 Иначе
1509   Если (UNiagaraScript::IsParticleScript(InFilterScriptType))
1511     Если (CallingContext.Num() <= 1)
1513       Возвращает true
1517 Возвращает false
```

<a id="sym-386271"></a>

## TNiagaraParameterMapHistoryBuilder::EnterFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1522 · function

```
void TNiagaraParameterMapHistoryBuilder::EnterFunction(const FString & InNodeName,const FGraph * InGraph,const FNode * Node)
```

AST · строки 1522–1537

```
1524 Вызывает RegisterNodeVisitation(Node)
1525 Вызывает CallingContext.Push(Node)
1526 Вызывает ActivePath.PushNode(Node)
1527 Вызывает CallingGraphContext.Push(InGraph)
1528 Вызывает PinToParameterMapIndices.Emplace()
1529 Вызывает PinToConstantIndices.Emplace()
1530 Вызывает FunctionNameContextStack.Emplace(*InNodeName)
1531 Вызывает BuildCurrentAliases()
1532 Если (EncounteredFunctionNames.Num() != 0)
1534   Вызывает EncounteredFunctionNames.Last().AddUnique(InNodeName)
1536 Вызывает ContextuallyVisitedNodes.Emplace()
```

<a id="sym-386272"></a>

## TNiagaraParameterMapHistoryBuilder::ExitFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1540 · function

```
void TNiagaraParameterMapHistoryBuilder::ExitFunction(const FNode * Node)
```

AST · строки 1540–1550

```
1542 Вызывает CallingContext.Pop()
1543 Вызывает CallingGraphContext.Pop()
1544 Вызывает ActivePath.PopNode()
1545 Вызывает PinToParameterMapIndices.Pop()
1546 Вызывает FunctionNameContextStack.Pop()
1547 Вызывает PinToConstantIndices.Pop()
1548 Вызывает BuildCurrentAliases()
1549 Вызывает ContextuallyVisitedNodes.Pop()
```

<a id="sym-386273"></a>

## TNiagaraParameterMapHistoryBuilder::EnterEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1553 · function

```
void TNiagaraParameterMapHistoryBuilder::EnterEmitter(const FString & InEmitterName,const FGraph * InGraph,const FNode * Node)
```

AST · строки 1553–1583

```
1555 Вызывает RegisterNodeVisitation(Node)
1556 Вызывает CallingContext.Push(Node)
1557 Вызывает ActivePath.PushNode(Node)
1558 Вызывает CallingGraphContext.Push(InGraph)
1559 Вызывает EmitterNameContextStack.Emplace(*InEmitterName)
1560 Вызывает BuildCurrentAliases()
1565 Объявляет — const FEmitterNode* EmitterNode = GraphBridge::GetNodeAsEmitter(Node);
1566 Если (EmitterNode != nullptr)
1568   Вызывает RelevantScriptUsageContext.Emplace(GraphBridge::GetEmitterUsage(EmitterNode))
1570 Иначе
1572   Вызывает RelevantScriptUsageContext.Emplace(ENiagaraScriptUsage::EmitterSpawnScript)
1575 Перебор — for (FHistory& History : Histories)
1577   Вызывает History.EmitterNamespacesEncountered.AddUnique(InEmitterName)
1579 Вызывает EncounteredEmitterNames.AddUnique(InEmitterName)
1580 Объявляет — TArray<FString> EmptyFuncs;
1581 Вызывает EncounteredFunctionNames.Push(EmptyFuncs)
1582 Вызывает ContextuallyVisitedNodes.Emplace()
```

<a id="sym-386274"></a>

## TNiagaraParameterMapHistoryBuilder::ExitEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1586 · function

```
void TNiagaraParameterMapHistoryBuilder::ExitEmitter(const FString & InEmitterName,const FNode * Node)
```

AST · строки 1586–1595

```
1588 Вызывает CallingContext.Pop()
1589 Вызывает CallingGraphContext.Pop()
1590 Вызывает EmitterNameContextStack.Pop()
1591 Вызывает ActivePath.PopNode()
1592 Вызывает BuildCurrentAliases()
1593 Вызывает ContextuallyVisitedNodes.Pop()
1594 Вызывает EncounteredFunctionNames.Pop()
```

<a id="sym-386275"></a>

## TNiagaraParameterMapHistoryBuilder::IsInEncounteredFunctionNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1599 · function

```
bool TNiagaraParameterMapHistoryBuilder::IsInEncounteredFunctionNamespace(const FNiagaraVariable & InVar) const
```

AST · строки 1599–1612

```
1601 Если (EncounteredFunctionNames.Num() != 0)
1603   Перебор — for (FString EncounteredNamespace : EncounteredFunctionNames.Last())
1605     Если (FNiagaraParameterUtilities::IsInNamespace(InVar, EncounteredNamespace))
1607       Возвращает true
1611 Возвращает false
```

<a id="sym-386276"></a>

## TNiagaraParameterMapHistoryBuilder::IsInEncounteredEmitterNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1615 · function

```
bool TNiagaraParameterMapHistoryBuilder::IsInEncounteredEmitterNamespace(const FNiagaraVariable & InVar) const
```

AST · строки 1615–1625

```
1617 Перебор — for (FString EmitterEncounteredNamespace : EncounteredEmitterNames)
1619   Если (FNiagaraParameterUtilities::IsInNamespace(InVar, EmitterEncounteredNamespace))
1621     Возвращает true
1624 Возвращает false
```

<a id="sym-386277"></a>

## TNiagaraParameterMapHistoryBuilder::ResolveAliases

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1631 · function

```
FNiagaraVariable TNiagaraParameterMapHistoryBuilder::ResolveAliases(const FNiagaraVariable & InVar) const
```

AST · строки 1631–1636

```
1633 Объявляет — FNiagaraVariable Var = FNiagaraUtilities::ResolveAliases(InVar, ResolveAliasContext);
1635 Возвращает Var
```

<a id="sym-386278"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1639 · function

```
void TNiagaraParameterMapHistoryBuilder::RegisterNodeVisitation(const FNode * Node)
```

AST · строки 1639–1647

```
1641 Если (OnNodeVisitedDelegate.IsBound())
1643   Вызывает OnNodeVisitedDelegate.Broadcast(Node)
1646 Вызывает ContextuallyVisitedNodes.Last().AddUnique(Node)
```

<a id="sym-386279"></a>

## TNiagaraParameterMapHistoryBuilder::GetModuleAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1651 · function

```
const FString * TNiagaraParameterMapHistoryBuilder::GetModuleAlias() const
```

AST · строки 1651–1656

```
1653 Возвращает ResolveAliasContext.GetModuleName().IsSet() ? &ResolveAliasContext.GetModuleName().GetValue() : nullptr
```

<a id="sym-386280"></a>

## TNiagaraParameterMapHistoryBuilder::GetEmitterAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1659 · function

```
const FString * TNiagaraParameterMapHistoryBuilder::GetEmitterAlias() const
```

AST · строки 1659–1664

```
1661 Возвращает ResolveAliasContext.GetEmitterName().IsSet() ? &ResolveAliasContext.GetEmitterName().GetValue() : nullptr
```

<a id="sym-386281"></a>

## TNiagaraParameterMapHistoryBuilder::VisitInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1667 · function

```
void TNiagaraParameterMapHistoryBuilder::VisitInputPin(const FInputPin * Pin,bool bFilterForCompilation)
```

AST · строки 1667–1703

```
1669 Если (Pin && ensure(Pin->Direction == EEdGraphPinDirection::EGPD_Input))
1671   Если (const FOutputPin* LinkedPin = GraphBridge::GetLinkedOutputPin(Pin))
1673     Объявляет — const FNode* Node = GraphBridge::GetOwningNode(LinkedPin);
1675     Если (!GetNodePreviouslyVisited(Node))
1677       Если (UNiagaraScript::LogCompileStaticVars > 0)
1679         Вызывает UE_LOGF(LogNiagaraEditor, Log, "Build Parameter Map History: %ls %ls", *GraphBridge::GetNodeClassName(Node), *GraphBridge::GetNodeTitle(Node))
1681       Вызывает Node->BuildParameterMapHistory(*this, true, bFilterForCompilation)
1682       Вызывает RegisterNodeVisitation(Node)
1685     Если (GraphBridge::IsParameterMapPin(Pin))
1687       Объявляет — int32 ParamMapIdx = TraceParameterMapOutputPin(LinkedPin);
1689       Если (UNiagaraScript::LogCompileStaticVars > 0)
1691         Если (ParamMapIdx == INDEX_NONE)
1693           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Found bad pin!")
1696         Вызывает UE_LOGF(LogNiagaraEditor, Log, "Build Parameter Map History: %ls %ls PMapIdx: %d", *GraphBridge::GetNodeClassName(Node), *GraphBridge::GetNodeTitle(Node), ParamMapIdx)
1699       Вызывает RegisterParameterMapPin(ParamMapIdx, Pin)
```

<a id="sym-386282"></a>

## TNiagaraParameterMapHistoryBuilder::VisitInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1706 · function

```
void TNiagaraParameterMapHistoryBuilder::VisitInputPins(const FNode * InNode,bool bFilterForCompilation)
```

AST · строки 1706–1714

```
1708 Объявляет — TArray<const FInputPin*> InputPins = GraphBridge::GetInputPins(InNode);
1710 Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
1712   Вызывает VisitInputPin(InputPins[i], bFilterForCompilation)
```

<a id="sym-386283"></a>

## TNiagaraParameterMapHistoryBuilder::IsNamespacedVariableRelevantToScriptType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1717 · function

```
bool TNiagaraParameterMapHistoryBuilder::IsNamespacedVariableRelevantToScriptType(const FNiagaraVariable & InVar,ENiagaraScriptUsage InFilterScriptType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1717–1720

```
1719 Возвращает true
```

<a id="sym-386284"></a>

## TNiagaraParameterMapHistoryBuilder::ShouldTrackVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1723 · function

```
bool TNiagaraParameterMapHistoryBuilder::ShouldTrackVariable(const FNiagaraVariable & InVar)
```

AST · строки 1723–1734

```
1725 Если (!bFilterByScriptAllowList)
1727   Возвращает true
1729 Если (IsNamespacedVariableRelevantToScriptType(InVar, FilterScriptType))
1731   Возвращает true
1733 Возвращает false
```

<a id="sym-386285"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1737 · function

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableWrite(int32 ParamMapIdx,const FInputPin * InPin)
```

AST · строки 1737–1764

```
1739 Объявляет — FNiagaraVariable Var = GraphBridge::GetPinVariable(InPin, false, ENiagaraStructConversion::UserFacing);
1741 Если (!ShouldTrackVariable(Var))
1743   Возвращает INDEX_NONE
1745 Объявляет — FNiagaraVariable AliasedVar = Var;
1746 Записывает в Var значение ResolveAliases(Var)
1748 Объявляет — int32 FoundIdx = AddVariableToHistory(Histories[ParamMapIdx], Var, AliasedVar, InPin);
1749 Если (InPin && Var.GetType().IsStatic())
1751   Объявляет — const FOutputPin* LinkedPin = GraphBridge::GetLinkedOutputPin(InPin);
1752   Объявляет — const int32 ConstantIdx = LinkedPin ? GetConstantFromOutputPin(LinkedPin) : AddOrGetConstantFromValue(InPin->DefaultValue);
1756   Вызывает RegisterConstantPin(ConstantIdx, InPin)
1757   Если (FoundIdx != INDEX_NONE && ParamMapIdx != INDEX_NONE && ConstantIdx != INDEX_NONE)
1759     Вызывает RegisterConstantVariableWrite(ParamMapIdx, ConstantIdx, FoundIdx, false, false)
1763 Возвращает FoundIdx
```

<a id="sym-386286"></a>

## TNiagaraParameterMapHistoryBuilder::HandleParameterCollectionRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1767 · function

```
void TNiagaraParameterMapHistoryBuilder::HandleParameterCollectionRead(const FNiagaraVariableBase & InVar,int32 ParamMapIndex)
```

AST · строки 1767–1773

```
1769 Если (bIncludeParameterCollectionInfo)
1771   Вызывает AddParameterCollection(this->AvailableCollections->FindCollection(InVar), ParamMapIndex)
```

<a id="sym-386287"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1776 · function

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableWrite(int32 ParameterMapIndex,const FNiagaraVariable & Var)
```

AST · строки 1776–1786

```
1778 Если (!ShouldTrackVariable(Var))
1780   Возвращает INDEX_NONE
1782 Объявляет — FNiagaraVariable ResolvedVar = ResolveAliases(Var);
1784 Объявляет — int32 FoundIdx = AddVariableToHistory(Histories[ParameterMapIndex], ResolvedVar, Var, nullptr);
1785 Возвращает FoundIdx
```

<a id="sym-386288"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1790 · function

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableRead(int32 ParamMapIdx,const FPin * InPin,bool RegisterReadsAsVariables,const FInputPin * InDefaultPin,bool bFilterForCompilation,bool & OutUsedDefault)
```

AST с фрагментами · строки 1790–1994

```
1792 Объявляет — FString DefaultValue;
1793 Записывает в OutUsedDefault значение false
1794 Объявляет — FNiagaraVariable Var = GraphBridge::GetPinVariable(InPin, false, ENiagaraStructConversion::UserFacing);
1796 Объявляет — FHistory& History = Histories[ParamMapIdx];
1798 Если (!ShouldTrackVariable(Var))
1800   Возвращает INDEX_NONE
1802 Объявляет — FNiagaraVariable AliasedVar = Var;
1803 Записывает в Var значение ResolveAliases(Var)
1806 Вызывает HandleParameterCollectionRead(Var, ParamMapIdx)
1808 Объявляет — const FString* ModuleAlias = GetModuleAlias();
1809 Объявляет — FName ModuleName = ModuleAlias ? FName(**ModuleAlias) : NAME_None;
1811 Объявляет — bool AddWriteHistory = true;
1812 Объявляет — bool bUseRapidIterationParam = true;
1814 Объявляет — int32 FoundIdx = History.FindVariable(Var.GetName(), Var.GetType());
1815 Если (FoundIdx == INDEX_NONE)
1817   Если (RegisterReadsAsVariables)
1819     Записывает в OutUsedDefault значение true
1821     Если (InDefaultPin)
1823       Вызывает VisitInputPin(InDefaultPin, bFilterForCompilation)
1824       Записывает в DefaultValue значение InDefaultPin->DefaultValue
1827     Записывает в FoundIdx значение AddVariableToHistory(History, Var, AliasedVar, InDefaultPin)
1828     Записывает в AddWriteHistory значение false
1831     Если (const FGraph* Graph = GraphBridge::GetOwningGraph(GraphBridge::GetOwningNode(InPin)))
1833       Объявляет — FNiagaraScriptVariableBinding VariableBinding;
1834       Объявляет — TOptional<ENiagaraDefaultMode> DefaultMode = GraphBridge::GetGraphDefaultMode(Graph, AliasedVar, VariableBinding);
1835       Если (DefaultMode.IsSet() && *DefaultMode == ENiagaraDefaultMode::Binding && VariableBinding.IsValid())
1837         Объявляет — FNiagaraVariable BoundVar = FNiagaraVariable(Var.GetType(), VariableBinding.GetName());
1838         Если (FNiagaraConstants::GetOldPositionTypeVariables().Contains(BoundVar))
1841           Вызывает BoundVar.SetType(FNiagaraTypeDefinition::GetPositionDef())
1844         Объявляет — FNiagaraVariable AliasedBoundVar = BoundVar;
1845         Записывает в BoundVar значение ResolveAliases(AliasedBoundVar)
1847         Объявляет — int32 FoundIdxBinding = AddVariableToHistory(History, BoundVar, AliasedBoundVar, nullptr);
1849         Записывает в DefaultValue значение History.Variables[FoundIdxBinding].GetName().ToString()
1850         Записывает в bUseRapidIterationParam значение false
1852         Обновляет History.PerVariableReadHistory[FoundIdxBinding].AddDefaulted_GetRef().ReadPin операцией = typename с FHistory::FModuleScopedPin(InDefaultPin, ModuleName)
1857 Иначе
1859   Если (History.Variables[FoundIdx].GetType() != Var.GetType())
1861     Вызывает History.PerVariableWarnings[FoundIdx].Append(FString::Printf(TEXT("Type mismatch %s instead of %s in map!"), *Var.GetType().GetName(), *History.Variables[FoundIdx].GetType().GetName()))
1864   Вызывает History.ConditionalUpdateAliasedVariable(FoundIdx, AliasedVar)
1867 Объявляет — typename FHistory::FReadHistory& ReadEntry = History.PerVariableReadHistory[FoundIdx].AddDefaulted_GetRef();
1868 Обновляет ReadEntry.ReadPin операцией = typename с FHistory::FModuleScopedPin(InPin, ModuleName)
1869 Если (AddWriteHistory && History.PerVariableWriteHistory[FoundIdx].Num())
1871   Записывает в ReadEntry.PreviousWritePin значение History.PerVariableWriteHistory[FoundIdx].Last()
1874 Вызывает check(History.Variables.Num() == History.PerVariableWarnings.Num())
1875 Вызывает check(History.Variables.Num() == History.PerVariableWriteHistory.Num())
1876 Вызывает check(History.Variables.Num() == History.PerVariableReadHistory.Num())
1877 Вызывает check(History.Variables.Num() == History.PerVariableConstantValue.Num())
1878 Вызывает check(History.Variables.Num() == History.PerVariableConstantDefaultValue.Num())
1880 Если (OutUsedDefault && InDefaultPin && GraphBridge::IsStaticPin(InDefaultPin))
1882   Объявляет — int32 ConstantIdx = INDEX_NONE;
1883   Объявляет — ENiagaraScriptUsage Usage = GetCurrentUsageContext();
1885   Объявляет — FString EmitterNamespace;
1886   Если (!UNiagaraScript::IsSystemScript(Usage) && Histories[ParamMapIdx].EmitterNamespacesEncountered.Num() > 0)
1888     Записывает в EmitterNamespace значение Histories[ParamMapIdx].EmitterNamespacesEncountered.Last()
1890   Иначе
1890     Если (!UNiagaraScript::IsSystemScript(Usage) )
1892       Если (EmitterNamespace.IsEmpty() && EmitterNameContextStack.Num() > 0)
1893         Записывает в EmitterNamespace значение EmitterNameContextStack.Last().ToString()
1894       Иначе
1895         Записывает в EmitterNamespace значение TEXT("Emitter")
1898   Объявляет — bool bWroteVarNameToDefaultValue = false;
1900   Если (bUseRapidIterationParam && /*InTopLevelFunctionCall(Usage) && */FNiagaraParameterUtilities::IsAliasedModuleParameter(Histories[ParamMapIdx].VariablesWithOriginalAliasesIntact[FoundIdx]))
1902     Объявляет — FNiagaraVariable VarRapid = FNiagaraParameterUtilities::ConvertVariableToRapidIterationConstantName(Histories[ParamMapIdx].Variables[FoundIdx], EmitterNamespace.Len() == 0 ? nullptr : *EmitterNamespace, Usage);
1904     Объявляет — int32 StaticIdx = INDEX_NONE;
1908     Если (!bIgnoreStaticRapidIterationParameters)
1910       Записывает в StaticIdx значение StaticVariables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == VarRapid.GetName()); })
1913       Операция — ;
1916     Если (StaticIdx == INDEX_NONE)
1918       Записывает в StaticIdx значение StaticVariables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == Var.GetName()); })
1921       Операция — ;
1924     Если (ConstantResolver->ResolveConstant(VarRapid))
1926       Записывает в DefaultValue значение VarRapid.GetType().ToString(VarRapid.GetData())
1928     Иначе
1928       Если (StaticIdx != INDEX_NONE)
1930         Записывает в DefaultValue значение StaticVariables[StaticIdx].GetType().ToString(StaticVariables[StaticIdx].GetData())
1932       Иначе
1932         Если (DefaultValue.Len() == 0)
1935           Объявляет — FNiagaraVariable VarDefault = Var;
1936           Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(VarDefault)
1937           Записывает в DefaultValue значение VarDefault.GetType().ToString(VarDefault.GetData())
1940     Если (UNiagaraScript::LogCompileStaticVars > 0)
1942       Объявляет — FGraphTraversalHandle TestPath = ActivePath;
1943       Вызывает TestPath.PushPin(InPin)
1944       Вызывает UE_LOGF(LogNiagaraEditor, Log, "HandleVariableRead RapidIt Value \"%ls\" Var: \"%ls\" Path: \"%ls\"", *DefaultValue, *VarRapid.GetName().ToString(), *TestPath.ToString())
1949   Иначе
1949     Если (FNiagaraParameterUtilities::IsExternalConstantNamespace(Var, Usage, 0) || Var.IsInNameSpace(EmitterNamespace) || Var.IsInNameSpace(FNiagaraConstants::SystemNamespace) || Var.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespace))
1951       Объявляет — const FNiagaraVariable& VarRapid = Histories[ParamMapIdx].Variables[FoundIdx];
1952       Объявляет — int32 StaticIdx = StaticVariables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == VarRapid.GetName()); });
1955       Операция — ;
1957       Если (ConstantResolver->ResolveConstant(Var))
1959         Записывает в DefaultValue значение Var.GetType().ToString(Var.GetData())
1961       Иначе
1961         Если (StaticIdx != INDEX_NONE)
1963           Записывает в DefaultValue значение StaticVariables[StaticIdx].GetType().ToString(StaticVariables[StaticIdx].GetData())
1965         Иначе
1967           Записывает в DefaultValue значение Var.GetName().ToString()
1968           Записывает в bWroteVarNameToDefaultValue значение true
1971       Если (UNiagaraScript::LogCompileStaticVars > 0)
1973         Объявляет — FGraphTraversalHandle TestPath = ActivePath;
1974         Вызывает TestPath.PushPin(InPin)
1975         Вызывает UE_LOGF(LogNiagaraEditor, Log, "HandleVariableRead Ext Value \"%ls\" Var: \"%ls\" Path: \"%ls\"", *DefaultValue, *VarRapid.GetName().ToString(), *TestPath.ToString())
1979   Записывает в ConstantIdx значение AddOrGetConstantFromValue(DefaultValue)
1981   Вызывает RegisterConstantPin(ConstantIdx, InPin)
1982   Если (FoundIdx != INDEX_NONE && ParamMapIdx != INDEX_NONE && ConstantIdx != INDEX_NONE)
1984     Вызывает RegisterConstantVariableWrite(ParamMapIdx, ConstantIdx, FoundIdx, true, bWroteVarNameToDefaultValue)
1987 Иначе
1987   Если (FoundIdx != INDEX_NONE && ParamMapIdx != INDEX_NONE && GraphBridge::IsStaticPin(InPin))
1989     Объявляет — int32 ConstantIdx = GetConstantFromVariableRead(Histories[ParamMapIdx].Variables[FoundIdx]);
1990     Вызывает RegisterConstantPin(ConstantIdx, InPin)
1993 Возвращает FoundIdx
```

<a id="sym-386289"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1911 · function

```
bool TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0302(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 1911–1913

```
1910 Захват лямбды — [&]
1912 Возвращает (InObj.GetName() == VarRapid.GetName())
```

<a id="sym-386290"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1919 · function

```
bool TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0402(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 1919–1921

```
1918 Захват лямбды — [&]
1920 Возвращает (InObj.GetName() == Var.GetName())
```

<a id="sym-386291"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1953 · function

```
bool TNiagaraParameterMapHistoryBuilder::HandleVariableRead::__anon5cd3d3cd0502(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 1953–1955

```
1952 Захват лямбды — [&]
1954 Возвращает (InObj.GetName() == VarRapid.GetName())
```

<a id="sym-386292"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterEncounterableVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 1997 · function

```
void TNiagaraParameterMapHistoryBuilder::RegisterEncounterableVariables(TConstArrayView<FNiagaraVariable> Variables)
```

AST · строки 1997–2000

```
1999 Вызывает EncounterableExternalVariables.Append(Variables.GetData(), Variables.Num())
```

<a id="sym-386293"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterExternalStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2003 · function

```
void TNiagaraParameterMapHistoryBuilder::RegisterExternalStaticVariables(TConstArrayView<FNiagaraVariable> Variables)
```

AST · строки 2003–2023

```
2005 Объявляет — int32 LastIdx = StaticVariables.Num();
2006 Вызывает StaticVariables.Append(Variables.GetData(), Variables.Num())
2009 Цикл — for (int32 i = LastIdx; i < StaticVariables.Num(); i++)
2011   Вызывает StaticVariableExportable.Emplace(true)
2014 Если (UNiagaraScript::LogCompileStaticVars > 0)
2016   Вызывает UE_LOGF(LogNiagaraEditor, Log, "FNiagaraParameterMapHistoryBuilder::RegisterExternalStaticVariables ===================================")
2017   Цикл — for (int32 i = 0; i < StaticVariables.Num(); i++)
2019     Вызывает UE_LOGF(LogNiagaraEditor, Log, "[%d] %ls", i, *StaticVariables[i].ToString())
2021   Вызывает UE_LOGF(LogNiagaraEditor, Log, "  ===================================")
```

<a id="sym-386294"></a>

## UpdateAliasedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2025 · function

```
void UpdateAliasedVariable(FNiagaraVariable & AliasedVar,const FNiagaraVariable & OriginalUnaliasedVar,const FNiagaraVariable & UpdatedUnaliasedVar)
```

AST · строки 2025–2058

```
2027 Вызывает AliasedVar.SetType(UpdatedUnaliasedVar.GetType())
2029 Объявляет — TArray<FString> AliasedSplitName;
2030 Вызывает AliasedVar.GetName().ToString().ParseIntoArray(AliasedSplitName, TEXT("."))
2032 Объявляет — TArray<FString> OriginalUnaliasedSplitName;
2033 Вызывает OriginalUnaliasedVar.GetName().ToString().ParseIntoArray(OriginalUnaliasedSplitName, TEXT("."))
2035 Объявляет — TArray<FString> UpdatedUnaliasedSplitName;
2036 Вызывает UpdatedUnaliasedVar.GetName().ToString().ParseIntoArray(UpdatedUnaliasedSplitName, TEXT("."))
2038 Объявляет — TArray<FString> JoinName;
2039 Цикл — for (int32 i = 0; i < AliasedSplitName.Num(); i++)
2041   Если (i >= OriginalUnaliasedSplitName.Num() || i >= UpdatedUnaliasedSplitName.Num())
2043     Переходит к следующей итерации — continue;
2048   Вызывает JoinName.Add(AliasedSplitName[i])
2056 Объявляет — FString OutVarStrName = FString::Join(JoinName, TEXT("."));
2057 Вызывает AliasedVar.SetName(*OutVarStrName)
```

<a id="sym-386295"></a>

## TNiagaraParameterMapHistoryBuilder::HandleExternalVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2061 · function

```
int32 TNiagaraParameterMapHistoryBuilder::HandleExternalVariableRead(int32 ParamMapIdx,const FName & Name)
```

AST · строки 2061–2130

```
2063 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
2065 Объявляет — FHistory& History = Histories[ParamMapIdx];
2067 Объявляет — FNiagaraVariable Var(FNiagaraTypeDefinition(), Name);
2069 Если (!ShouldTrackVariable(Var))
2071   Возвращает INDEX_NONE
2073 Объявляет — FNiagaraVariable AliasedVar = Var;
2074 Записывает в Var значение ResolveAliases(Var)
2075 Объявляет — FNiagaraVariable OriginalUnaliasedVar = Var;
2078 Если (bIncludeParameterCollectionInfo)
2080   Объявляет — FNiagaraVariable FoundTempVar;
2081   Объявляет — FParameterCollection Collection = this->AvailableCollections->FindMatchingCollection(Name, true, FoundTempVar);
2083   Если (AddParameterCollection(Collection, ParamMapIdx))
2085     Записывает в Var значение FoundTempVar
2086     Вызывает UpdateAliasedVariable(AliasedVar, OriginalUnaliasedVar, Var)
2090 Объявляет — int32 FoundIdx = Histories[ParamMapIdx].FindVariableByName(Name, true);
2092 Если (FoundIdx == -1)
2094   Объявляет — const FNiagaraVariable* TempKnownConstant = FNiagaraConstants::GetKnownConstant(Name, true);
2096   Если (!Var.IsValid() && TempKnownConstant != nullptr)
2098     Записывает в Var значение *TempKnownConstant
2099     Вызывает UpdateAliasedVariable(AliasedVar, OriginalUnaliasedVar, Var)
2102   Если (!Var.IsValid())
2104     Объявляет — int32 EncounterableFoundIdx = FNiagaraVariable::SearchArrayForPartialNameMatch(EncounterableExternalVariables, Name);
2106     Если (EncounterableFoundIdx != INDEX_NONE)
2108       Записывает в Var значение EncounterableExternalVariables[EncounterableFoundIdx]
2109       Вызывает UpdateAliasedVariable(AliasedVar, OriginalUnaliasedVar, Var)
2113   Если (Var.IsValid())
2115     Записывает в FoundIdx значение AddVariableToHistory(Histories[ParamMapIdx], Var, AliasedVar, nullptr)
2117   Иначе
2124 Иначе
2129 Возвращает FoundIdx
```

<a id="sym-386296"></a>

## TNiagaraParameterMapHistoryBuilder::AddParameterCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2133 · function

```
bool TNiagaraParameterMapHistoryBuilder::AddParameterCollection(FParameterCollection Collection,int32 ParamMapIndex)
```

AST · строки 2133–2149

```
2135 Если (!Collection)
2137   Возвращает false
2140 Объявляет — FNiagaraCompilationGraphBridge::FParameterCollectionStore& CollectionStore = Histories[ParamMapIndex].EncounteredParameterCollections;
2142 Объявляет — int32 Index = CollectionStore.Collections.AddUnique(Collection);
2143 Вызывает CollectionStore.CollectionNamespaces.SetNum(CollectionStore.Collections.Num())
2144 Вызывает CollectionStore.CollectionVariables.SetNum(CollectionStore.Collections.Num())
2145 Записывает в CollectionStore.CollectionNamespaces[Index] значение Collection->GetFullNamespaceName()
2146 Записывает в CollectionStore.CollectionVariables[Index] значение Collection->GetParameters()
2148 Возвращает true
```

<a id="sym-386297"></a>

## TNiagaraParameterMapHistoryBuilder::AddParameterCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2153 · function

```
bool TNiagaraParameterMapHistoryBuilder::AddParameterCollection(FParameterCollection Collection,int32 ParamMapIndex)
```

AST · строки 2153–2162

```
2155 Если (!Collection.IsValid())
2157   Возвращает false
2160 Вызывает Histories[ParamMapIndex].EncounteredParameterCollections.Handles.AddUnique(Collection)
2161 Возвращает true
```

<a id="sym-386298"></a>

## TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2165 · function

```
void TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable(int32 & OutValue,const FInputPin * InDefaultPin)
```

AST · строки 2165–2213

```
2167 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
2169 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
2170 Записывает в OutValue значение 0
2171 Объявляет — FNiagaraVariable Var = GraphBridge::GetPinVariable(InDefaultPin, true, ENiagaraStructConversion::UserFacing);
2172 Объявляет — FNiagaraVariable VarDefault = Var;
2173 Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(VarDefault)
2174 Если (VarDefault.GetType().IsStatic())
2176   Объявляет — FNiagaraVariable VarWithValue = FNiagaraVariable(Var.GetType(), Var.GetName());
2177   Объявляет — FString Value;
2178   Если (const FOutputPin* ConnectedOutputPin = GraphBridge::GetLinkedOutputPin(InDefaultPin))
2180     Объявляет — int32 InputConstant = GetConstantFromOutputPin(ConnectedOutputPin);
2181     Если (InputConstant != INDEX_NONE)
2183       Записывает в Value значение Constants[InputConstant]
2186   Иначе
2186     Если (ensure(InDefaultPin->Direction == EEdGraphPinDirection::EGPD_Input))
2188       Записывает в Value значение InDefaultPin->DefaultValue
2192   Если (Value.Len() != 0)
2194     Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(Var.GetType());
2195     Если (TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanHandlePinDefaults() )
2197       Вызывает TypeEditorUtilities->SetValueFromPinDefaultString(Value, VarWithValue)
2201   Если (VarWithValue.IsDataAllocated())
2203     Если (VarWithValue.GetType().IsSameBaseDefinition(FNiagaraTypeDefinition::GetBoolDef()))
2205       Записывает в OutValue значение VarWithValue.GetValue<bool>()
2207     Иначе
2207       Если (VarWithValue.GetType().IsSameBaseDefinition(FNiagaraTypeDefinition::GetIntDef()) || VarWithValue.GetType().IsEnum())
2209         Записывает в OutValue значение VarWithValue.GetValue<int32>()
```

<a id="sym-386299"></a>

## TNiagaraParameterMapHistoryBuilder::FindStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2216 · function

```
int32 TNiagaraParameterMapHistoryBuilder::FindStaticVariable(const FNiagaraVariable & Var) const
```

AST · строки 2216–2225

```
2218 Объявляет — FString Value = Var.GetName().ToString();
2219 Объявляет — int32 FoundOverrideIdx = StaticVariables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == *Value); });
2222 Операция — ;
2224 Возвращает FoundOverrideIdx
```

<a id="sym-386300"></a>

## TNiagaraParameterMapHistoryBuilder::FindStaticVariable::__anon5cd3d3cd0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2220 · function

```
bool TNiagaraParameterMapHistoryBuilder::FindStaticVariable::__anon5cd3d3cd0602(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 2220–2222

```
2219 Захват лямбды — [&]
2221 Возвращает (InObj.GetName() == *Value)
```

<a id="sym-386301"></a>

## TNiagaraParameterMapHistoryBuilder::ShouldProcessDepthTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2228 · function

```
bool TNiagaraParameterMapHistoryBuilder::ShouldProcessDepthTraversal(const FGraph * Graph)
```

AST · строки 2228–2243

```
2231 Если (MaxGraphDepthTraversal == INDEX_NONE || CurrentGraphDepth < MaxGraphDepthTraversal)
2234   Если (StaticVariableSearchContext.bCollectingStaticVariablesOnly)
2236     Возвращает GraphBridge::GetGraphReferencesStaticVariables(Graph, StaticVariableSearchContext)
2239   Возвращает true
2242 Возвращает false
```

<a id="sym-386302"></a>

## TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2246 · function

```
void TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable(int32 & OutValue,const FNiagaraVariable & Var)
```

AST · строки 2246–2290

```
2249 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
2251 Записывает в OutValue значение 0
2252 Объявляет — FNiagaraVariable VarDefault = Var;
2253 Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(VarDefault)
2254 Если (VarDefault.GetType().IsStatic())
2256   Объявляет — FNiagaraVariable VarWithValue = FNiagaraVariable(Var.GetType(), Var.GetName());
2257   Объявляет — FString Value = Var.GetName().ToString();
2258   Объявляет — int32 Input = INDEX_NONE;
2261   Если (Value.Len() != 0)
2263     Если (!VarWithValue.IsDataAllocated())
2265       Объявляет — int32 FoundOverrideIdx = StaticVariables.IndexOfByPredicate([&](const FNiagaraVariable& InObj) -> bool { return (InObj.GetName() == *Value); });
2268       Операция — ;
2270       Если (FoundOverrideIdx != INDEX_NONE)
2272         Вызывает VarWithValue.SetData(StaticVariables[FoundOverrideIdx].GetData())
2277   Если (VarWithValue.IsDataAllocated())
2279     Если (VarWithValue.GetType().IsSameBaseDefinition(FNiagaraTypeDefinition::GetBoolDef()))
2281       Записывает в OutValue значение VarWithValue.GetValue<bool>()
2283     Иначе
2283       Если (VarWithValue.GetType().IsSameBaseDefinition(FNiagaraTypeDefinition::GetIntDef()) || VarWithValue.GetType().IsEnum())
2285         Записывает в OutValue значение VarWithValue.GetValue<int32>()
```

<a id="sym-386303"></a>

## TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable::__anon5cd3d3cd0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2266 · function

```
bool TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable::__anon5cd3d3cd0702(const FNiagaraVariable& InObj)
```

Лямбда AST · строки 2266–2268

```
2265 Захват лямбды — [&]
2267 Возвращает (InObj.GetName() == *Value)
```

<a id="sym-386304"></a>

## TNiagaraParameterMapHistoryBuilder::AddVariableToHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2294 · function

```
int32 TNiagaraParameterMapHistoryBuilder::AddVariableToHistory(FHistory & History,const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,const FPin * InPin)
```

AST · строки 2294–2300

```
2296 Объявляет — const FString* ModuleAlias = GetModuleAlias();
2297 Объявляет — const FName ModuleName = ModuleAlias ? FName(**ModuleAlias) : NAME_None;
2299 Возвращает History.AddVariable(InVar, InAliasedVar, ModuleName, InPin)
```

<a id="sym-386305"></a>

## TNiagaraParameterMapHistoryBuilder::BuildCurrentAliases

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2303 · function

```
void TNiagaraParameterMapHistoryBuilder::BuildCurrentAliases()
```

AST · строки 2303–2396

```
2305 Если (RelevantScriptUsageContext.Num() > 0)
2307   Записывает в ResolveAliasContext значение FNiagaraAliasContext(RelevantScriptUsageContext.Top())
2309 Иначе
2311   Записывает в ResolveAliasContext значение FNiagaraAliasContext()
2315 Объявляет — TStringBuilder<1024> Callstack;
2316 Цикл — for (int32 i = 0; i < FunctionNameContextStack.Num(); i++)
2318   Если (i != 0)
2320     Операция — Callstack << TEXT(".")
2322   Вызывает FunctionNameContextStack[i].AppendString(Callstack)
2325 Если (Callstack.Len() > 0)
2327   Вызывает ResolveAliasContext.ChangeModuleToModuleName(Callstack.ToString())
2330 Вызывает Callstack.Reset()
2331 Цикл — for (int32 i = 0; i < EmitterNameContextStack.Num(); i++)
2333   Если (i != 0)
2335     Операция — Callstack << TEXT(".")
2337   Вызывает EmitterNameContextStack[i].AppendString(Callstack)
2340 Если (Callstack.Len() > 0)
2342   Вызывает ResolveAliasContext.ChangeEmitterToEmitterName(Callstack.ToString())
2347 Объявляет — FString Callstack;
2348 Цикл — for (int32 i = 0; i < RelevantScriptUsageContext.Num(); i++)
2350   Выбор ветви — switch (RelevantScriptUsageContext[i])
2353     Ветка ENiagaraScriptUsage::Function
2354     Ветка ENiagaraScriptUsage::Module
2355     Ветка ENiagaraScriptUsage::DynamicInput
2356       Выходит из ближайшего цикла или switch — break;
2357     Ветка ENiagaraScriptUsage::ParticleSpawnScript
2358     Ветка ENiagaraScriptUsage::ParticleSpawnScriptInterpolated
2359     Ветка ENiagaraScriptUsage::ParticleUpdateScript
2360     Ветка ENiagaraScriptUsage::ParticleEventScript
2361       Записывает в Callstack значение TEXT("Particles")
2362       Выходит из ближайшего цикла или switch — break;
2363     Ветка ENiagaraScriptUsage::ParticleSimulationStageScript
2365       Если (ScriptUsageContextNameStack.Num() == 0 || ScriptUsageContextNameStack.Last() == NAME_None)
2366         Записывает в Callstack значение TEXT("Particles")
2367       Иначе
2368         Записывает в Callstack значение ScriptUsageContextNameStack.Last().ToString()
2370       Выходит из ближайшего цикла или switch — break;
2371     Ветка ENiagaraScriptUsage::ParticleGPUComputeScript
2372       Записывает в Callstack значение TEXT("Particles")
2373       Выходит из ближайшего цикла или switch — break;
2374     Ветка ENiagaraScriptUsage::EmitterSpawnScript
2375     Ветка ENiagaraScriptUsage::EmitterUpdateScript
2376       Записывает в Callstack значение TEXT("Emitter")
2378       Если (ResolveAliasContext.GetEmitterName().IsSet())
2380         Записывает в Callstack значение *ResolveAliasContext.GetEmitterName().GetValue()
2383       Выходит из ближайшего цикла или switch — break;
2384     Ветка ENiagaraScriptUsage::SystemSpawnScript
2385     Ветка ENiagaraScriptUsage::SystemUpdateScript
2386       Записывает в Callstack значение TEXT("System")
2387       Выходит из ближайшего цикла или switch — break;
2391 Если (!Callstack.IsEmpty())
2393   Вызывает ResolveAliasContext.ChangeStackContext(Callstack)
```

<a id="sym-386306"></a>

## FCompileConstantResolver::ResolveConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2398 · function

```
bool FCompileConstantResolver::ResolveConstant(FNiagaraVariable & OutConstant) const
```

AST · строки 2398–2497

```
2400 Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetFunctionDebugStateEnum(), TEXT("Function.DebugState")))
2402   Объявляет — FNiagaraInt32 EnumValue;
2403   Записывает в EnumValue.Value значение (uint8)CalculateDebugState()
2404   Вызывает OutConstant.SetValue(EnumValue)
2405   Возвращает true
2409 Если (Translator)
2411   Возвращает Translator->GetLiteralConstantVariable(OutConstant)
2415 Если (FVersionedNiagaraEmitterData* EmitterData = Emitter.GetEmitterData())
2417   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.Localspace")))
2419     Вызывает OutConstant.SetValue(EmitterData->bLocalSpace ? FNiagaraBool(true) : FNiagaraBool(false))
2420     Возвращает true
2422   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.Determinism")))
2424     Вызывает OutConstant.SetValue(EmitterData->bDeterminism ? FNiagaraBool(true) : FNiagaraBool(false))
2425     Возвращает true
2427   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.InterpolatedSpawn")))
2429     Вызывает OutConstant.SetValue(EmitterData->UsesInterpolatedSpawning() ? FNiagaraBool(true) : FNiagaraBool(false))
2430     Возвращает true
2432   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetSimulationTargetEnum(), TEXT("Emitter.SimulationTarget")))
2434     Объявляет — FNiagaraInt32 EnumValue;
2435     Записывает в EnumValue.Value значение (uint8)EmitterData->SimTarget
2436     Вызывает OutConstant.SetValue(EnumValue)
2437     Возвращает true
2439   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetScriptUsageEnum(), TEXT("Script.Usage")))
2441     Объявляет — FNiagaraInt32 EnumValue;
2442     Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(Usage)
2443     Вызывает OutConstant.SetValue(EnumValue)
2444     Возвращает true
2446   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetScriptContextEnum(), TEXT("Script.Context")))
2448     Объявляет — FNiagaraInt32 EnumValue;
2449     Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(Usage)
2450     Вызывает OutConstant.SetValue(EnumValue)
2451     Возвращает true
2456 Если (System)
2458   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.Localspace")))
2460     Вызывает OutConstant.SetValue(FNiagaraBool(false))
2461     Возвращает true
2463   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.Determinism")))
2465     Вызывает OutConstant.SetValue(FNiagaraBool(true))
2466     Возвращает true
2468   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emitter.InterpolatedSpawn")))
2470     Вызывает OutConstant.SetValue(FNiagaraBool(false))
2471     Возвращает true
2473   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetSimulationTargetEnum(), TEXT("Emitter.SimulationTarget")))
2475     Объявляет — FNiagaraInt32 EnumValue;
2476     Записывает в EnumValue.Value значение (uint8)ENiagaraSimTarget::CPUSim
2477     Вызывает OutConstant.SetValue(EnumValue)
2478     Возвращает true
2480   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetScriptUsageEnum(), TEXT("Script.Usage")))
2482     Объявляет — FNiagaraInt32 EnumValue;
2483     Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(Usage)
2484     Вызывает OutConstant.SetValue(EnumValue)
2485     Возвращает true
2487   Если (OutConstant == FNiagaraVariable(FNiagaraTypeDefinition::GetScriptContextEnum(), TEXT("Script.Context")))
2489     Объявляет — FNiagaraInt32 EnumValue;
2490     Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(Usage)
2491     Вызывает OutConstant.SetValue(EnumValue)
2492     Возвращает true
2496 Возвращает false
```

<a id="sym-386307"></a>

## FCompileConstantResolver::CalculateDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2499 · function

```
ENiagaraFunctionDebugState FCompileConstantResolver::CalculateDebugState() const
```

AST · строки 2499–2515

```
2502 Объявляет — const UNiagaraSystem* OwnerSystem = System ? System : (Emitter.Emitter ? Cast<const UNiagaraSystem>(Emitter.Emitter->GetOuter()) : nullptr);
2503 Если ( OwnerSystem != nullptr )
2505   Возвращает OwnerSystem->ShouldDisableDebugSwitches() ? ENiagaraFunctionDebugState::NoDebug : DebugState
2509 Если ( Translator != nullptr )
2511   Возвращает Translator->DisableDebugSwitches() ? ENiagaraFunctionDebugState::NoDebug : DebugState
2514 Возвращает DebugState
```

<a id="sym-386308"></a>

## FCompileConstantResolver::WithDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2518 · function

```
FCompileConstantResolver FCompileConstantResolver::WithDebugState(ENiagaraFunctionDebugState InDebugState) const
```

AST · строки 2518–2523

```
2520 Объявляет — FCompileConstantResolver Copy = *this;
2521 Записывает в Copy.DebugState значение InDebugState
2522 Возвращает Copy
```

<a id="sym-386309"></a>

## FCompileConstantResolver::WithUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2525 · function

```
FCompileConstantResolver FCompileConstantResolver::WithUsage(ENiagaraScriptUsage ScriptUsage) const
```

AST · строки 2525–2530

```
2527 Объявляет — FCompileConstantResolver Copy = *this;
2528 Записывает в Copy.Usage значение ScriptUsage
2529 Возвращает Copy
```

<a id="sym-386310"></a>

## FCompileConstantResolver::AsEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2532 · function

```
FCompileConstantResolver FCompileConstantResolver::AsEmitter(const FVersionedNiagaraEmitter & InEmitter) const
```

AST · строки 2532–2538

```
2534 Объявляет — FCompileConstantResolver Copy = *this;
2535 Записывает в Copy.Emitter значение InEmitter
2536 Записывает в Copy.System значение nullptr
2537 Возвращает Copy
```

<a id="sym-386311"></a>

## FCompileConstantResolver::BuildTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2541 · function

```
uint32 FCompileConstantResolver::BuildTypeHash() const
```

AST · строки 2541–2582

```
2543 Объявляет — union { struct { uint8 Usage; uint8 DebugState; uint8 EmitterSimTarget; uint8 bHasSystem : 1; uint8 bHasEmitter : 1; uint8 bEmitterLocalSpace : 1; uint8 bEmitterDeterminism : 1; uint8 bEmitterInterpolatedSpawn : 1; }; uint32 Hash; } HashUnion;
2559 Записывает в HashUnion.Hash значение 0
2561 Если (Emitter.Emitter)
2563   Записывает в HashUnion.bHasEmitter значение true
2564   Если (FVersionedNiagaraEmitterData* EmitterData = Emitter.GetEmitterData())
2566     Записывает в HashUnion.EmitterSimTarget значение static_cast<uint8>(EmitterData->SimTarget)
2567     Записывает в HashUnion.bEmitterLocalSpace значение EmitterData->bLocalSpace
2568     Записывает в HashUnion.bEmitterDeterminism значение EmitterData->bDeterminism
2569     Записывает в HashUnion.bEmitterInterpolatedSpawn значение EmitterData->UsesInterpolatedSpawning()
2573 Если (System)
2575   Записывает в HashUnion.bHasSystem значение true
2578 Записывает в HashUnion.Usage значение static_cast<uint8>(Usage)
2579 Записывает в HashUnion.DebugState значение static_cast<uint8>(DebugState)
2581 Возвращает HashUnion.Hash
```

<a id="sym-386312"></a>

## TNiagaraParameterMapHistoryWithMetaDataBuilder::AddVariableToHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2585 · function

```
int32 TNiagaraParameterMapHistoryWithMetaDataBuilder::AddVariableToHistory(FHistory & History,const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,const FPin * InPin)
```

AST · строки 2585–2597

```
2587 Объявляет — const FString* ModuleAlias = GetModuleAlias();
2588 Объявляет — const FName ModuleName = ModuleAlias ? FName(**ModuleAlias) : NAME_None;
2590 Объявляет — TOptional<FNiagaraVariableMetaData> MetaData = CallingGraphContext.Last()->GetMetaData(InAliasedVar);
2591 Если (MetaData.IsSet())
2593   Возвращает History.AddVariable(InVar, InAliasedVar, ModuleName, InPin, MetaData)
2595 Объявляет — TOptional<FNiagaraVariableMetaData> BlankMetaData = FNiagaraVariableMetaData();
2596 Возвращает History.AddVariable(InVar, InAliasedVar, ModuleName, InPin, BlankMetaData)
```

<a id="sym-386313"></a>

## NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2603 · function

```
void NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds(const T * InObject,TArray<FGuid> & ChangeIds)
```

AST · строки 2603–2612

```
2605 Если (InObject)
2607   Вызывает InObject->ForEachScript([&ChangeIds](const UNiagaraScript* Script) { ChangeIds.Add(Script->GetBaseChangeID()); })
```

<a id="sym-386314"></a>

## NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds::__anon5cd3d3cd0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2608 · function

```
NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds::__anon5cd3d3cd0a02(const UNiagaraScript* Script)
```

Лямбда AST · строки 2608–2610

```
2607 Захват лямбды — [&ChangeIds]
2609 Вызывает ChangeIds.Add(Script->GetBaseChangeID())
```

<a id="sym-386315"></a>

## FNiagaraGraphCachedBuiltHistory::IsValidForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2616 · function

```
bool FNiagaraGraphCachedBuiltHistory::IsValidForSystem(const UNiagaraSystem * InSystem) const
```

AST · строки 2616–2626

```
2618 Если (!InSystem)
2620   Возвращает false
2623 Объявляет — TArray<FGuid> TestChangeIds;
2624 Вызывает NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds(InSystem, TestChangeIds)
2625 Возвращает TestChangeIds == SourceAssetChangeIds
```

<a id="sym-386316"></a>

## FNiagaraGraphCachedBuiltHistory::SetSourceSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2628 · function

```
void FNiagaraGraphCachedBuiltHistory::SetSourceSystem(const UNiagaraSystem * InSystem)
```

AST · строки 2628–2636

```
2630 Вызывает SourceAssetChangeIds.Reset()
2632 Если (InSystem)
2634   Вызывает NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds(InSystem, SourceAssetChangeIds)
```

<a id="sym-386317"></a>

## FNiagaraGraphCachedBuiltHistory::IsValidForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2638 · function

```
bool FNiagaraGraphCachedBuiltHistory::IsValidForEmitter(const FVersionedNiagaraEmitterData * InEmitterData) const
```

AST · строки 2638–2648

```
2640 Если (!InEmitterData)
2642   Возвращает false
2645 Объявляет — TArray<FGuid> TestChangeIds;
2646 Вызывает NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds(InEmitterData, TestChangeIds)
2647 Возвращает TestChangeIds == SourceAssetChangeIds
```

<a id="sym-386318"></a>

## FNiagaraGraphCachedBuiltHistory::SetSourceEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2650 · function

```
void FNiagaraGraphCachedBuiltHistory::SetSourceEmitter(const FVersionedNiagaraEmitterData * InEmitterData)
```

AST · строки 2650–2658

```
2652 Вызывает SourceAssetChangeIds.Reset()
2654 Если (InEmitterData)
2656   Вызывает NiagaraGraphCachedBuiltHistoryImpl::CollectScriptChangeIds(InEmitterData, SourceAssetChangeIds)
```

<a id="sym-386319"></a>

## TNiagaraParameterMapHistoryWithMetaDataBuilder::AddGraphToCallingGraphContextStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraParameterMapHistory.cpp, строка 2661 · function

```
void TNiagaraParameterMapHistoryWithMetaDataBuilder::AddGraphToCallingGraphContextStack(const FGraph * InGraph)
```

Передаёт управление CallingGraphContext.Add с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 2661–2664

```
2663 Вызывает CallingGraphContext.Add(InGraph)
```

<a id="sym-386320"></a>

## UNiagaraScriptFactoryNew::UNiagaraScriptFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 26 · function

```
UNiagaraScriptFactoryNew::UNiagaraScriptFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–34

```
27 Инициализирует — : Super(ObjectInitializer)
30 Записывает в SupportedClass значение UNiagaraScript::StaticClass()
31 Записывает в bCreateNew значение false
32 Записывает в bEditAfterNew значение true
33 Записывает в bCreateNew значение true
```

<a id="sym-386321"></a>

## UNiagaraScriptFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 36 · function

```
UObject * UNiagaraScriptFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 36–62

```
38 Вызывает check(Class->IsChildOf(UNiagaraScript::StaticClass()))
40 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
41 Вызывает check(Settings)
43 Объявляет — UNiagaraScript* NewScript;
44 Объявляет — const FSoftObjectPath& SettingDefaultScript = GetDefaultScriptFromSettings(Settings);
45 Объявляет — UNiagaraScript* Default = Cast<UNiagaraScript>(SettingDefaultScript.TryLoad());
46 Если (Default != nullptr && Cast<UNiagaraScriptSource>(Default->GetLatestSource()) != nullptr && Cast<UNiagaraScriptSource>(Default->GetLatestSource())->NodeGraph != nullptr)
50   Записывает в NewScript значение Cast<UNiagaraScript>(StaticDuplicateObject(Default, InParent, Name, Flags, Class))
52 Иначе
54   Вызывает UE_LOGF(LogNiagaraEditor, Log, "Default Script \"%ls\" could not be loaded. Creating graph procedurally.", *SettingDefaultScript.ToString())
56   Записывает в NewScript значение NewObject<UNiagaraScript>(InParent, Class, Name, Flags | RF_Transactional)
57   Записывает в NewScript->Usage значение GetScriptUsage()
58   Вызывает InitializeScript(NewScript)
61 Возвращает NewScript
```

<a id="sym-386322"></a>

## UNiagaraScriptFactoryNew::GetDefaultScriptFromSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 64 · function

```
const FSoftObjectPath & UNiagaraScriptFactoryNew::GetDefaultScriptFromSettings(const UNiagaraEditorSettings * Settings)
```

Границы Ctags · строки 64–88

```
66 Выбор ветви — switch (GetScriptUsage())
68   Ветка ENiagaraScriptUsage::Module
69     Если (Settings->DefaultModuleScript.IsValid())
71       Возвращает Settings->DefaultModuleScript
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ENiagaraScriptUsage::DynamicInput
75     Если (Settings->DefaultDynamicInputScript.IsValid())
77       Возвращает Settings->DefaultDynamicInputScript
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ENiagaraScriptUsage::Function
81     Если (Settings->DefaultFunctionScript.IsValid())
83       Возвращает Settings->DefaultFunctionScript
85     Выходит из ближайшего цикла или switch — break;
87 Возвращает Settings->DefaultScript
```

<a id="sym-386323"></a>

## UNiagaraScriptFactoryNew::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 90 · function

```
FText UNiagaraScriptFactoryNew::GetDisplayName() const
```

AST · строки 90–93

```
92 Возвращает FText::FromName(GetAssetTypeActionName())
```

<a id="sym-386324"></a>

## UNiagaraScriptFactoryNew::InitializeScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 95 · function

```
void UNiagaraScriptFactoryNew::InitializeScript(UNiagaraScript * NewScript)
```

AST · строки 95–199

```
97 Если (NewScript != nullptr)
99   Объявляет — UNiagaraScriptSource* Source = NewObject<UNiagaraScriptSource>(NewScript, NAME_None, RF_Transactional);
100   Если (Source)
102     Объявляет — UNiagaraGraph* CreatedGraph = NewObject<UNiagaraGraph>(Source, NAME_None, RF_Transactional);
103     Записывает в Source->NodeGraph значение CreatedGraph
105     Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = Cast<UEdGraphSchema_Niagara>(CreatedGraph->GetSchema());
107     Объявляет — FGraphNodeCreator<UNiagaraNodeOutput> OutputNodeCreator(*CreatedGraph);
108     Объявляет — UNiagaraNodeOutput* OutputNode = OutputNodeCreator.CreateNode();
109     Вызывает OutputNode->SetUsage(NewScript->Usage)
111     Объявляет — FGraphNodeCreator<UNiagaraNodeInput> InputNodeCreator(*CreatedGraph);
112     Объявляет — UNiagaraNodeInput* InputNode = InputNodeCreator.CreateNode();
113     Записывает в InputNode->Usage значение ENiagaraInputNodeUsage::Parameter
115     Объявляет — UNiagaraNodeParameterMapGet* GetNode = nullptr;
116     Объявляет — UNiagaraNodeParameterMapSet* SetNode = nullptr;
118     Выбор ветви — switch (NewScript->Usage)
120       Ветка ENiagaraScriptUsage::DynamicInput
122         Объявляет — FNiagaraVariable InVar(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("MapIn"));
123         Записывает в InputNode->Input значение InVar
125         Объявляет — FNiagaraVariable OutVar(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Output"));
126         Вызывает OutputNode->Outputs.Add(OutVar)
128         Вызывает OutputNodeCreator.Finalize()
129         Вызывает InputNodeCreator.Finalize()
131         Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapGet> GetNodeCreator(*CreatedGraph);
132         Записывает в GetNode значение GetNodeCreator.CreateNode()
133         Вызывает GetNodeCreator.Finalize()
134         Объявляет — UEdGraphPin* FloatOutPin = GetNode->RequestNewTypedPin(EGPD_Output, FNiagaraTypeDefinition::GetFloatDef(), TEXT("Module.InputArg"));
136         Если (FloatOutPin)
138           Вызывает NiagaraSchema->TryCreateConnection(InputNode->GetOutputPin(0), GetNode->GetInputPin(0))
139           Вызывает NiagaraSchema->TryCreateConnection(FloatOutPin, OutputNode->GetInputPin(0))
143         Выходит из ближайшего цикла или switch — break;
144       Ветка ENiagaraScriptUsage::Module
146         Объявляет — FNiagaraVariable InVar(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("MapIn"));
147         Записывает в InputNode->Input значение InVar
149         Объявляет — FNiagaraVariable OutVar(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("Output"));
150         Вызывает OutputNode->Outputs.Add(OutVar)
152         Вызывает OutputNodeCreator.Finalize()
153         Вызывает InputNodeCreator.Finalize()
155         Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapGet> GetNodeCreator(*CreatedGraph);
156         Записывает в GetNode значение GetNodeCreator.CreateNode()
157         Вызывает GetNodeCreator.Finalize()
158         Объявляет — UEdGraphPin* FloatOutPin = GetNode->RequestNewTypedPin(EGPD_Output, FNiagaraTypeDefinition::GetFloatDef(), TEXT("Module.InputArg"));
160         Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapSet> SetNodeCreator(*CreatedGraph);
161         Записывает в SetNode значение SetNodeCreator.CreateNode()
162         Вызывает SetNodeCreator.Finalize()
163         Объявляет — UEdGraphPin* FloatInPin = SetNode->RequestNewTypedPin(EGPD_Input, FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particles.DummyFloat"));
165         Если (FloatOutPin)
167           Вызывает NiagaraSchema->TryCreateConnection(InputNode->GetOutputPin(0), SetNode->GetInputPin(0))
168           Вызывает NiagaraSchema->TryCreateConnection(InputNode->GetOutputPin(0), GetNode->GetInputPin(0))
169           Вызывает NiagaraSchema->TryCreateConnection(SetNode->GetOutputPin(0), OutputNode->GetInputPin(0))
170           Вызывает NiagaraSchema->TryCreateConnection(FloatOutPin, FloatInPin)
173         Выходит из ближайшего цикла или switch — break;
174       Ветка default
175       Ветка ENiagaraScriptUsage::Function
177         Объявляет — FNiagaraVariable InVar(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Input"));
178         Записывает в InputNode->Input значение InVar
180         Объявляет — FNiagaraVariable OutVar(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Output"));
181         Вызывает OutputNode->Outputs.Add(OutVar)
183         Вызывает OutputNodeCreator.Finalize()
184         Вызывает InputNodeCreator.Finalize()
186         Вызывает NiagaraSchema->TryCreateConnection(InputNode->GetOutputPin(0), OutputNode->GetInputPin(0))
188         Выходит из ближайшего цикла или switch — break;
191     Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*CreatedGraph)
193     Вызывает NewScript->SetLatestSource(Source)
196     Вызывает NewScript->RequestCompile(FGuid())
```

<a id="sym-386325"></a>

## UNiagaraScriptFactoryNew::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 201 · function

```
ENiagaraScriptUsage UNiagaraScriptFactoryNew::GetScriptUsage() const
```

AST · строки 201–204

```
203 Возвращает ENiagaraScriptUsage::Module
```

<a id="sym-386326"></a>

## UNiagaraModuleScriptFactory::UNiagaraModuleScriptFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 209 · function

```
UNiagaraModuleScriptFactory::UNiagaraModuleScriptFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 209–212

```
210 Инициализирует — : Super(ObjectInitializer)
211 Пустое тело функции.
```

<a id="sym-386327"></a>

## UNiagaraModuleScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 214 · function

```
FName UNiagaraModuleScriptFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "NiagaraEditor.Thumbnails.Modules". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает TEXT("NiagaraEditor.Thumbnails.Modules")
```

<a id="sym-386328"></a>

## UNiagaraModuleScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 219 · function

```
FName UNiagaraModuleScriptFactory::GetAssetTypeActionName() const
```

AST · строки 219–222

```
221 Возвращает UAssetDefinition_NiagaraScript::ModuleScriptName
```

<a id="sym-386329"></a>

## UNiagaraModuleScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 224 · function

```
ENiagaraScriptUsage UNiagaraModuleScriptFactory::GetScriptUsage() const
```

AST · строки 224–227

```
226 Возвращает ENiagaraScriptUsage::Module
```

<a id="sym-386330"></a>

## UNiagaraFunctionScriptFactory::UNiagaraFunctionScriptFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 232 · function

```
UNiagaraFunctionScriptFactory::UNiagaraFunctionScriptFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 232–235

```
233 Инициализирует — : Super(ObjectInitializer)
234 Пустое тело функции.
```

<a id="sym-386331"></a>

## UNiagaraFunctionScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 237 · function

```
FName UNiagaraFunctionScriptFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "NiagaraEditor.Thumbnails.Functions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает TEXT("NiagaraEditor.Thumbnails.Functions")
```

<a id="sym-386332"></a>

## UNiagaraFunctionScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 242 · function

```
FName UNiagaraFunctionScriptFactory::GetAssetTypeActionName() const
```

AST · строки 242–245

```
244 Возвращает UAssetDefinition_NiagaraScript::FunctionScriptName
```

<a id="sym-386333"></a>

## UNiagaraFunctionScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 247 · function

```
ENiagaraScriptUsage UNiagaraFunctionScriptFactory::GetScriptUsage() const
```

AST · строки 247–250

```
249 Возвращает ENiagaraScriptUsage::Function
```

<a id="sym-386334"></a>

## UNiagaraDynamicInputScriptFactory::UNiagaraDynamicInputScriptFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 255 · function

```
UNiagaraDynamicInputScriptFactory::UNiagaraDynamicInputScriptFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 255–258

```
256 Инициализирует — : Super(ObjectInitializer)
257 Пустое тело функции.
```

<a id="sym-386335"></a>

## UNiagaraDynamicInputScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 260 · function

```
FName UNiagaraDynamicInputScriptFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "NiagaraEditor.Thumbnails.DynamicInputs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает TEXT("NiagaraEditor.Thumbnails.DynamicInputs")
```

<a id="sym-386336"></a>

## UNiagaraDynamicInputScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 265 · function

```
FName UNiagaraDynamicInputScriptFactory::GetAssetTypeActionName() const
```

AST · строки 265–268

```
267 Возвращает UAssetDefinition_NiagaraScript::DynamicInputScriptName
```

<a id="sym-386337"></a>

## UNiagaraDynamicInputScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptFactory.cpp, строка 270 · function

```
ENiagaraScriptUsage UNiagaraDynamicInputScriptFactory::GetScriptUsage() const
```

AST · строки 270–273

```
272 Возвращает ENiagaraScriptUsage::DynamicInput
```

<a id="sym-386338"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 56 · function

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InOwningFunctionCallNode,UEdGraphPin & InOverridePin)
```

AST · строки 56–132

```
62 Инициализирует — : OwningScript(&InOwningScript) , OwningFunctionCallNode(&InOwningFunctionCallNode) , OverridePin(&InOverridePin)
67 Записывает в InputName значение FNiagaraParameterHandle(OverridePin->PinName).GetName().ToString()
68 Записывает в OverrideNode значение CastChecked<UNiagaraNodeParameterMapSet>(OverridePin->GetOwningNode())
69 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
70 Записывает в Type значение NiagaraSchema->PinToTypeDefinition(OverridePin)
72 Если (OverridePin->LinkedTo.Num() == 0)
74   Записывает в LocalValueString значение OverridePin->DefaultValue
76 Иначе
76   Если (OverridePin->LinkedTo.Num() == 1)
78     Записывает в OverrideValueNodePersistentId значение OverridePin->LinkedTo[0]->GetOwningNode()->NodeGuid
80     Если (OverridePin->LinkedTo[0]->GetOwningNode()->IsA<UNiagaraNodeParameterMapGet>())
82       Записывает в LinkedValueData значение FNiagaraStackLinkedValueData()
83       Записывает в LinkedValueData->LinkedParameterValue значение NiagaraSchema->PinToNiagaraVariable(OverridePin->LinkedTo[0])
84       Объявляет — FNiagaraParameterHandle LinkedValueHandle = FNiagaraParameterHandle(LinkedValueData->LinkedParameterValue.GetName());
85       Если (LinkedValueHandle.IsOutputHandle() || LinkedValueHandle.IsStackContextHandle() || LinkedValueHandle.IsEmitterHandle() || LinkedValueHandle.IsParticleAttributeHandle())
92         Объявляет — TArray<FName> HandleParts = LinkedValueHandle.GetHandleParts();
93         Если (HandleParts.Num() > 2)
95           Объявляет — FString FunctionName = HandleParts[1].ToString();
96           Объявляет — TObjectPtr<UEdGraphNode>* ReferencedFunctionCallNodePtr = OwningFunctionCallNode->GetGraph()->Nodes.FindByPredicate( [FunctionName](UEdGraphNode* Node) { return Node->IsA<UNiagaraNodeFunctionCall>() && CastChecked<UNiagaraNodeFunctionCall>(Node)->GetFunctionName() == FunctionName; });
98           Если (ReferencedFunctionCallNodePtr != nullptr)
100             Записывает в LinkedValueData->LinkedFunctionNodeId значение (*ReferencedFunctionCallNodePtr)->NodeGuid
105     Иначе
105       Если (OverridePin->LinkedTo[0]->GetOwningNode()->IsA<UNiagaraNodeInput>())
107         Объявляет — UNiagaraNodeInput* DataInputNode = CastChecked<UNiagaraNodeInput>(OverridePin->LinkedTo[0]->GetOwningNode());
108         Если ( DataInputNode->IsDataInterface() )
110           Записывает в DataInterfaceValueInputName значение DataInputNode->Input.GetName()
111           Записывает в DataInterfaceValue значение DataInputNode->GetDataInterface()
113         Иначе
115           Записывает в ObjectAssetInputVariable значение DataInputNode->Input
116           Записывает в ObjectAssetValue значение DataInputNode->GetObjectAsset()
119       Иначе
119         Если (OverridePin->LinkedTo[0]->GetOwningNode()->IsA<UNiagaraNodeFunctionCall>())
121           Записывает в DynamicValueFunction значение MakeShared<FNiagaraStackFunctionMergeAdapter>(InOwningEmitter, *OwningScript.Get(), *CastChecked<UNiagaraNodeFunctionCall>(OverridePin->LinkedTo[0]->GetOwningNode()), INDEX_NONE)
123         Иначе
125           Вызывает UE_LOGF(LogNiagaraEditor, Error, "Invalid Stack Graph - Unsupported input node connection. Owning Node: %ls", *OverrideNode->GetPathName())
128   Иначе
130     Вызывает UE_LOGF(LogNiagaraEditor, Error, "Invalid Stack Graph - Input had multiple connections. Owning Node: %ls", *OverrideNode->GetPathName())
```

<a id="sym-386339"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter::__anon9414669c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 97 · function

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter::__anon9414669c0102(UEdGraphNode* Node)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [FunctionName]
97 Возвращает Node->IsA<UNiagaraNodeFunctionCall>() && CastChecked<UNiagaraNodeFunctionCall>(Node)->GetFunctionName() == FunctionName
```

<a id="sym-386340"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 134 · function

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InOwningFunctionCallNode,FStringView InInputName,FNiagaraVariable InRapidIterationParameter)
```

AST · строки 134–146

```
140 Инициализирует — : OwningScript(&InOwningScript) , OwningFunctionCallNode(&InOwningFunctionCallNode) , InputName(InInputName) , Type(InRapidIterationParameter.GetType()) , LocalValueRapidIterationParameter(InRapidIterationParameter)
145 Пустое тело функции.
```

<a id="sym-386341"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 148 · function

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(UEdGraphPin * InStaticSwitchPin)
```

AST · строки 148–155

```
149 Инициализирует — : OwningFunctionCallNode(CastChecked<UNiagaraNodeFunctionCall>(InStaticSwitchPin->GetOwningNode())) , InputName(InStaticSwitchPin->PinName.ToString()) , StaticSwitchValue(InStaticSwitchPin->DefaultValue)
153 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
154 Записывает в Type значение NiagaraSchema->PinToTypeDefinition(InStaticSwitchPin)
```

<a id="sym-386342"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 157 · function

```
UNiagaraScript * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningScript() const
```

Возвращает результат OwningScript.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает OwningScript.Get()
```

<a id="sym-386343"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningFunctionCall

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 162 · function

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningFunctionCall() const
```

Возвращает результат OwningFunctionCallNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает OwningFunctionCallNode.Get()
```

<a id="sym-386344"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 167 · function

```
FString FNiagaraStackFunctionInputOverrideMergeAdapter::GetInputName() const
```

AST · строки 167–170

```
169 Возвращает InputName
```

<a id="sym-386345"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 172 · function

```
UNiagaraNodeParameterMapSet * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNode() const
```

Возвращает результат OverrideNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает OverrideNode.Get()
```

<a id="sym-386346"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 177 · function

```
const FNiagaraTypeDefinition & FNiagaraStackFunctionInputOverrideMergeAdapter::GetType() const
```

Границы Ctags · строки 177–180

```
179 Возвращает Type
```

<a id="sym-386347"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 182 · function

```
UEdGraphPin * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverridePin() const
```

AST · строки 182–185

```
184 Возвращает OverridePin
```

<a id="sym-386348"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNodeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 187 · function

```
const FGuid & FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNodeId() const
```

Границы Ctags · строки 187–190

```
189 Возвращает OverrideValueNodePersistentId
```

<a id="sym-386349"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 192 · function

```
TOptional<FString> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueString() const
```

AST · строки 192–195

```
194 Возвращает LocalValueString
```

<a id="sym-386350"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueRapidIterationParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 197 · function

```
TOptional<FNiagaraVariable> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueRapidIterationParameter() const
```

AST · строки 197–200

```
199 Возвращает LocalValueRapidIterationParameter
```

<a id="sym-386351"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLinkedValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 202 · function

```
TOptional<FNiagaraStackLinkedValueData> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLinkedValueData() const
```

AST · строки 202–205

```
204 Возвращает LinkedValueData
```

<a id="sym-386352"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValueInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 207 · function

```
TOptional<FName> FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValueInputName() const
```

AST · строки 207–210

```
209 Возвращает DataInterfaceValueInputName
```

<a id="sym-386353"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetInputVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 212 · function

```
TOptional<FNiagaraVariableBase> FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetInputVariable() const
```

AST · строки 212–215

```
214 Возвращает ObjectAssetInputVariable
```

<a id="sym-386354"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 217 · function

```
UObject * FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetValue() const
```

AST · строки 217–220

```
219 Возвращает ObjectAssetValue
```

<a id="sym-386355"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 222 · function

```
UNiagaraDataInterface * FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValue() const
```

AST · строки 222–225

```
224 Возвращает DataInterfaceValue
```

<a id="sym-386356"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDynamicValueFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 227 · function

```
TSharedPtr<FNiagaraStackFunctionMergeAdapter> FNiagaraStackFunctionInputOverrideMergeAdapter::GetDynamicValueFunction() const
```

AST · строки 227–230

```
229 Возвращает DynamicValueFunction
```

<a id="sym-386357"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetStaticSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 232 · function

```
TOptional<FString> FNiagaraStackFunctionInputOverrideMergeAdapter::GetStaticSwitchValue() const
```

AST · строки 232–235

```
234 Возвращает StaticSwitchValue
```

<a id="sym-386358"></a>

## FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 237 · function

```
FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InFunctionCallNode,int32 InStackIndex)
```

AST · строки 237–387

```
239 Записывает в OwningScript значение &InOwningScript
240 Записывает в FunctionCallNode значение &InFunctionCallNode
241 Записывает в StackIndex значение InStackIndex
243 Объявляет — FVersionedNiagaraEmitterData* EmitterData = InOwningEmitter.GetEmitterData();
244 Записывает в bUsesScratchPadScript значение EmitterData->ScratchPads->Scripts.Contains(FunctionCallNode->FunctionScript) || EmitterData->ParentScratchPads->Scripts.Contains(FunctionCallNode->FunctionScript)
247 Объявляет — FString UniqueEmitterName = InOwningEmitter.Emitter->GetUniqueEmitterName();
249 Объявляет — UNiagaraNodeOutput* FunctionCallOutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(*FunctionCallNode);
250 Если (FunctionCallOutputNode == nullptr)
252   Вызывает UE_LOGF(LogNiagaraEditor, Warning, "FunctionCallOutputNode is nullptr in FNiagaraStackFunctionMergeAdapter, results may be incorrect")
254 Объявляет — FCompileConstantResolver ConstantResolver = FunctionCallOutputNode ? FCompileConstantResolver(InOwningEmitter, FunctionCallOutputNode->GetUsage()) : FCompileConstantResolver();
257 Объявляет — TSet<FName> AliasedInputsAdded;
258 Объявляет — UNiagaraNodeParameterMapSet* OverrideNode = FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode(*FunctionCallNode);
259 Если (OverrideNode != nullptr)
261   Перебор — for(UEdGraphPin* OverridePin : FNiagaraStackGraphUtilities::GetOverridePinsForFunction(*OverrideNode, *FunctionCallNode))
263     Вызывает InputOverrides.Add(MakeShared<FNiagaraStackFunctionInputOverrideMergeAdapter>(InOwningEmitter, *OwningScript.Get(), *FunctionCallNode.Get(), *OverridePin))
264     Вызывает AliasedInputsAdded.Add(*OverridePin->PinName.ToString())
271 Объявляет — TArray<FNiagaraVariable> RapidIterationInputDefaultValues;
272 Если (InFunctionCallNode.FunctionScript != nullptr)
274   Объявляет — TArray<FNiagaraVariable> FunctionInputVariables;
275   Объявляет — TArray<FName> FunctionInputVariableNames;
278   Объявляет — FCompileConstantResolver Resolver(InOwningEmitter, InOwningScript.GetUsage());
279   Объявляет — TArray<FNiagaraVariable> AllFunctionInputVariables;
280   Вызывает GetStackFunctionInputs(*FunctionCallNode, AllFunctionInputVariables, Resolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly, false)
282   Объявляет — const int32 AllFunctionInputVariableCount = AllFunctionInputVariables.Num();
283   Вызывает FunctionInputVariables.Reserve(AllFunctionInputVariableCount)
284   Вызывает FunctionInputVariableNames.Reserve(AllFunctionInputVariableCount)
286   Перебор — for (const FNiagaraVariable& FunctionInputVariable : AllFunctionInputVariables)
288     Если (FunctionInputVariable.IsValid() && FNiagaraStackGraphUtilities::IsRapidIterationType(FunctionInputVariable.GetType()))
290       Вызывает FunctionInputVariables.Add(FunctionInputVariable)
291       Вызывает FunctionInputVariableNames.Add(FunctionInputVariable.GetName())
296   Объявляет — TArray<UEdGraphPin*> FunctionInputDefaultValuePins;
297   Вызывает FunctionInputDefaultValuePins.AddZeroed(FunctionInputVariables.Num())
298   Вызывает FunctionCallNode->FindParameterMapDefaultValuePins(FunctionInputVariableNames, InOwningScript.GetUsage(), ConstantResolver, FunctionInputDefaultValuePins)
300   Цикл — for (int32 i = 0; i < FunctionInputVariables.Num(); i++)
302     Объявляет — FNiagaraVariable FunctionInputVariable = FunctionInputVariables[i];
303     Объявляет — UEdGraphPin* FunctionInputDefaultPin = FunctionInputDefaultValuePins[i];
304     Если (FunctionInputDefaultPin != nullptr)
307       Объявляет — FNiagaraVariable FunctionInputDefaultVariable = UEdGraphSchema_Niagara::PinToNiagaraVariable(FunctionInputDefaultPin);
308       Если (FunctionInputDefaultVariable.GetData() != nullptr)
310         Вызывает FunctionInputVariable.SetData(FunctionInputDefaultVariable.GetData())
314     Если (FunctionInputVariable.GetData() == nullptr)
317       Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(FunctionInputVariable)
320     Если (FunctionInputVariable.GetData() != nullptr)
322       Объявляет — FNiagaraParameterHandle AliasedFunctionInputHandle = FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(FNiagaraParameterHandle(FunctionInputVariable.GetName()), &InFunctionCallNode);
323       Объявляет — FNiagaraVariable FunctionInputRapidIterationParameter = FNiagaraStackGraphUtilities::CreateRapidIterationParameter(UniqueEmitterName, OwningScript->GetUsage(), AliasedFunctionInputHandle.GetParameterHandleString(), FunctionInputVariable.GetType());
325       Вызывает FunctionInputRapidIterationParameter.SetData(FunctionInputVariable.GetData())
326       Вызывает RapidIterationInputDefaultValues.Add(FunctionInputRapidIterationParameter)
332 Объявляет — FString RapidIterationParameterNamePrefix = TEXT("Constants." + UniqueEmitterName + ".");
333 Объявляет — TArray<FNiagaraVariable> RapidIterationParameters;
334 Вызывает OwningScript->RapidIterationParameters.GetParameters(RapidIterationParameters)
335 Перебор — for (const FNiagaraVariable& RapidIterationParameter : RapidIterationParameters)
337   Объявляет — FNiagaraParameterHandle AliasedInputHandle(*RapidIterationParameter.GetName().ToString().RightChop(RapidIterationParameterNamePrefix.Len()));
338   Если (AliasedInputHandle.GetNamespace().ToString() == FunctionCallNode->GetFunctionName())
342     Если (FunctionCallNode->IsA<UNiagaraNodeAssignment>() && (OwningScript->GetUsage() == ENiagaraScriptUsage::EmitterSpawnScript || OwningScript->GetUsage() == ENiagaraScriptUsage::EmitterUpdateScript))
345       Объявляет — FString InputName = AliasedInputHandle.GetName().ToString();
346       Если (InputName.StartsWith(UniqueEmitterName + TEXT(".")))
348         Объявляет — FString UnaliasedInputName = TEXT("Emitter") + InputName.RightChop(UniqueEmitterName.Len());
349         Записывает в AliasedInputHandle значение FNiagaraParameterHandle(AliasedInputHandle.GetNamespace(), *UnaliasedInputName)
353     Если (AliasedInputsAdded.Contains(AliasedInputHandle.GetParameterHandleString()) == false)
356       Объявляет — bool bMatchesDefault = false;
357       Объявляет — FNiagaraVariable* RapidIterationInputDefaultValue = RapidIterationInputDefaultValues.FindByPredicate([RapidIterationParameter](const FNiagaraVariable& DefaultValue) { return DefaultValue.GetName() == RapidIterationParameter.GetName() && DefaultValue.GetType() == RapidIterationParameter.GetType(); });
359       Если (RapidIterationInputDefaultValue != nullptr)
361         Объявляет — const uint8* CurrentValueData = OwningScript->RapidIterationParameters.GetParameterData(RapidIterationParameter);
362         Если (CurrentValueData != nullptr)
364           Записывает в bMatchesDefault значение FMemory::Memcmp(CurrentValueData, RapidIterationInputDefaultValue->GetData(), RapidIterationParameter.GetSizeInBytes()) == 0
368       Если (bMatchesDefault == false)
370         Вызывает InputOverrides.Add(MakeShared<FNiagaraStackFunctionInputOverrideMergeAdapter>(*OwningScript.Get(), *FunctionCallNode.Get(), AliasedInputHandle.GetName().ToString(), RapidIterationParameter))
376 Объявляет — TArray<UEdGraphPin*> StaticSwitchPins;
377 Объявляет — TSet<UEdGraphPin*> StaticSwitchPinsHidden;
378 Вызывает FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(*FunctionCallNode.Get(), StaticSwitchPins, StaticSwitchPinsHidden, ConstantResolver)
380 Перебор — for (UEdGraphPin* StaticSwitchPin : StaticSwitchPins)
382   Если (StaticSwitchPin->AutogeneratedDefaultValue.IsEmpty() || StaticSwitchPin->DoesDefaultValueMatchAutogenerated() == false)
384     Вызывает InputOverrides.Add(MakeShared<FNiagaraStackFunctionInputOverrideMergeAdapter>(StaticSwitchPin))
```

<a id="sym-386359"></a>

## FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter::__anon9414669c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 358 · function

```
FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter::__anon9414669c0202(const FNiagaraVariable& DefaultValue)
```

Лямбда AST · строки 358–358

```
357 Захват лямбды — [RapidIterationParameter]
358 Возвращает DefaultValue.GetName() == RapidIterationParameter.GetName() && DefaultValue.GetType() == RapidIterationParameter.GetType()
```

<a id="sym-386360"></a>

## FNiagaraStackFunctionMergeAdapter::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 389 · function

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionMergeAdapter::GetFunctionCallNode() const
```

Возвращает результат FunctionCallNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает FunctionCallNode.Get()
```

<a id="sym-386361"></a>

## FNiagaraStackFunctionMergeAdapter::GetStackIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 394 · function

```
int32 FNiagaraStackFunctionMergeAdapter::GetStackIndex() const
```

AST · строки 394–397

```
396 Возвращает StackIndex
```

<a id="sym-386362"></a>

## FNiagaraStackFunctionMergeAdapter::GetUsesScratchPadScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 399 · function

```
bool FNiagaraStackFunctionMergeAdapter::GetUsesScratchPadScript() const
```

AST · строки 399–402

```
401 Возвращает bUsesScratchPadScript
```

<a id="sym-386363"></a>

## FNiagaraStackFunctionMergeAdapter::GetInputOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 404 · function

```
const TArray<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>> & FNiagaraStackFunctionMergeAdapter::GetInputOverrides() const
```

Границы Ctags · строки 404–407

```
406 Возвращает InputOverrides
```

<a id="sym-386364"></a>

## FNiagaraStackFunctionMergeAdapter::GetInputOverrideByInputNameAndType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 409 · function

```
TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> FNiagaraStackFunctionMergeAdapter::GetInputOverrideByInputNameAndType(const FString & InputName,const FNiagaraTypeDefinition & InputType) const
```

AST · строки 409–419

```
411 Перебор — for (TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride : InputOverrides)
413   Если (InputOverride->GetInputName() == InputName && InputOverride->GetType() == InputType)
415     Возвращает InputOverride
418 Возвращает TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter>()
```

<a id="sym-386365"></a>

## FNiagaraStackFunctionMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 421 · function

```
void FNiagaraStackFunctionMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

AST · строки 421–435

```
423 Если (FunctionCallNode.IsValid())
425   Вызывает OutFunctionCallNodes.Add(FunctionCallNode.Get())
428 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride : InputOverrides)
430   Если (InputOverride->GetDynamicValueFunction().IsValid())
432     Вызывает InputOverride->GetDynamicValueFunction()->GatherFunctionCallNodes(OutFunctionCallNodes)
```

<a id="sym-386366"></a>

## FNiagaraScriptStackMergeAdapter::FNiagaraScriptStackMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 437 · function

```
FNiagaraScriptStackMergeAdapter::FNiagaraScriptStackMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraNodeOutput & InOutputNode,UNiagaraScript & InScript)
```

AST · строки 437–465

```
439 Записывает в OutputNode значение &InOutputNode
440 Вызывает InputNode.Reset()
441 Записывает в Script значение &InScript
442 Записывает в UniqueEmitterName значение InOwningEmitter.Emitter->GetUniqueEmitterName()
444 Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> StackGroups;
445 Вызывает GetStackNodeGroups(*OutputNode, StackGroups)
447 Если (StackGroups.Num() >= 2 && StackGroups[0].EndNode->IsA<UNiagaraNodeInput>())
449   Записывает в InputNode значение Cast<UNiagaraNodeInput>(StackGroups[0].EndNode)
452 Если (StackGroups.Num() > 2 && StackGroups[0].EndNode->IsA<UNiagaraNodeInput>() && StackGroups.Last().EndNode->IsA<UNiagaraNodeOutput>())
454   Цикл — for (int i = 1; i < StackGroups.Num() - 1; i++)
456     Объявляет — UNiagaraNodeFunctionCall* ModuleFunctionCallNode = Cast<UNiagaraNodeFunctionCall>(StackGroups[i].EndNode);
457     Если (ModuleFunctionCallNode != nullptr)
460       Объявляет — int32 StackIndex = i - 1;
461       Вызывает ModuleFunctions.Add(MakeShared<FNiagaraStackFunctionMergeAdapter>(InOwningEmitter, *Script.Get(), *ModuleFunctionCallNode, StackIndex))
```

<a id="sym-386367"></a>

## FNiagaraScriptStackMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 467 · function

```
UNiagaraNodeInput * FNiagaraScriptStackMergeAdapter::GetInputNode() const
```

Возвращает результат InputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает InputNode.Get()
```

<a id="sym-386368"></a>

## FNiagaraScriptStackMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 472 · function

```
UNiagaraNodeOutput * FNiagaraScriptStackMergeAdapter::GetOutputNode() const
```

Возвращает результат OutputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает OutputNode.Get()
```

<a id="sym-386369"></a>

## FNiagaraScriptStackMergeAdapter::GetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 477 · function

```
UNiagaraScript * FNiagaraScriptStackMergeAdapter::GetScript() const
```

Возвращает результат Script.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает Script.Get()
```

<a id="sym-386370"></a>

## FNiagaraScriptStackMergeAdapter::GetUniqueEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 482 · function

```
FString FNiagaraScriptStackMergeAdapter::GetUniqueEmitterName() const
```

AST · строки 482–485

```
484 Возвращает UniqueEmitterName
```

<a id="sym-386371"></a>

## FNiagaraScriptStackMergeAdapter::GetModuleFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 487 · function

```
const TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> & FNiagaraScriptStackMergeAdapter::GetModuleFunctions() const
```

Границы Ctags · строки 487–490

```
489 Возвращает ModuleFunctions
```

<a id="sym-386372"></a>

## FNiagaraScriptStackMergeAdapter::GetModuleFunctionById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 492 · function

```
TSharedPtr<FNiagaraStackFunctionMergeAdapter> FNiagaraScriptStackMergeAdapter::GetModuleFunctionById(FGuid FunctionCallNodeId) const
```

AST · строки 492–502

```
494 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> Modulefunction : ModuleFunctions)
496   Если (Modulefunction->GetFunctionCallNode()->NodeGuid == FunctionCallNodeId)
498     Возвращает Modulefunction
501 Возвращает TSharedPtr<FNiagaraStackFunctionMergeAdapter>()
```

<a id="sym-386373"></a>

## FNiagaraScriptStackMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 504 · function

```
void FNiagaraScriptStackMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

AST · строки 504–510

```
506 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleFunction : ModuleFunctions)
508   Вызывает ModuleFunction->GatherFunctionCallNodes(OutFunctionCallNodes)
```

<a id="sym-386374"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 512 · function

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,const FNiagaraEventScriptProperties * InEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, InEventScriptProperties, nullptr, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает Initialize(InEmitter, InEventScriptProperties, nullptr, InOutputNode)
```

<a id="sym-386375"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 517 · function

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,FNiagaraEventScriptProperties * InEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, InEventScriptProperties, InEventScriptProperties, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает Initialize(InEmitter, InEventScriptProperties, InEventScriptProperties, InOutputNode)
```

<a id="sym-386376"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 522 · function

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, nullptr, nullptr, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает Initialize(InEmitter, nullptr, nullptr, InOutputNode)
```

<a id="sym-386377"></a>

## FNiagaraEventHandlerMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 527 · function

```
void FNiagaraEventHandlerMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const FNiagaraEventScriptProperties * InEventScriptProperties,FNiagaraEventScriptProperties * InEditableEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

AST · строки 527–541

```
529 Записывает в Emitter значение InEmitter.ToWeakPtr()
531 Записывает в EventScriptProperties значение InEventScriptProperties
532 Записывает в EditableEventScriptProperties значение InEditableEventScriptProperties
534 Записывает в OutputNode значение InOutputNode
536 Если (EventScriptProperties != nullptr && OutputNode != nullptr)
538   Записывает в EventStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode.Get(), *EventScriptProperties->Script)
539   Записывает в InputNode значение EventStack->GetInputNode()
```

<a id="sym-386378"></a>

## FNiagaraEventHandlerMergeAdapter::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 543 · function

```
FVersionedNiagaraEmitter FNiagaraEventHandlerMergeAdapter::GetEmitter() const
```

Возвращает результат Emitter.ResolveWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает Emitter.ResolveWeakPtr()
```

<a id="sym-386379"></a>

## FNiagaraEventHandlerMergeAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 548 · function

```
FGuid FNiagaraEventHandlerMergeAdapter::GetUsageId() const
```

AST · строки 548–558

```
550 Если (EventScriptProperties != nullptr)
552   Возвращает EventScriptProperties->Script->GetUsageId()
554 Иначе
556   Возвращает OutputNode->GetUsageId()
```

<a id="sym-386380"></a>

## FNiagaraEventHandlerMergeAdapter::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 560 · function

```
const FNiagaraEventScriptProperties * FNiagaraEventHandlerMergeAdapter::GetEventScriptProperties() const
```

AST · строки 560–563

```
562 Возвращает EventScriptProperties
```

<a id="sym-386381"></a>

## FNiagaraEventHandlerMergeAdapter::GetEditableEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 565 · function

```
FNiagaraEventScriptProperties * FNiagaraEventHandlerMergeAdapter::GetEditableEventScriptProperties() const
```

AST · строки 565–568

```
567 Возвращает EditableEventScriptProperties
```

<a id="sym-386382"></a>

## FNiagaraEventHandlerMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 570 · function

```
UNiagaraNodeOutput * FNiagaraEventHandlerMergeAdapter::GetOutputNode() const
```

Возвращает результат OutputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает OutputNode.Get()
```

<a id="sym-386383"></a>

## FNiagaraEventHandlerMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 575 · function

```
UNiagaraNodeInput * FNiagaraEventHandlerMergeAdapter::GetInputNode() const
```

Возвращает результат InputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает InputNode.Get()
```

<a id="sym-386384"></a>

## FNiagaraEventHandlerMergeAdapter::GetEventStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 580 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEventHandlerMergeAdapter::GetEventStack() const
```

AST · строки 580–583

```
582 Возвращает EventStack
```

<a id="sym-386385"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 585 · function

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,const UNiagaraSimulationStageBase * InSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, InSimulationStage, nullptr, InSimulationStageIndex, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает Initialize(InEmitter, InSimulationStage, nullptr, InSimulationStageIndex, InOutputNode)
```

<a id="sym-386386"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 590 · function

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraSimulationStageBase * InSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, InSimulationStage, InSimulationStage, InSimulationStageIndex, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает Initialize(InEmitter, InSimulationStage, InSimulationStage, InSimulationStageIndex, InOutputNode)
```

<a id="sym-386387"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 595 · function

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraNodeOutput * InOutputNode)
```

Передаёт управление Initialize с аргументами InEmitter, nullptr, nullptr, INDEX_NONE, InOutputNode. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает Initialize(InEmitter, nullptr, nullptr, INDEX_NONE, InOutputNode)
```

<a id="sym-386388"></a>

## FNiagaraSimulationStageMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 600 · function

```
void FNiagaraSimulationStageMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const UNiagaraSimulationStageBase * InSimulationStage,UNiagaraSimulationStageBase * InEditableSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

AST · строки 600–615

```
602 Записывает в Emitter значение InEmitter.ToWeakPtr()
604 Записывает в SimulationStage значение InSimulationStage
605 Записывает в EditableSimulationStage значение InEditableSimulationStage
607 Записывает в OutputNode значение InOutputNode
608 Записывает в SimulationStageIndex значение InSimulationStageIndex
610 Если (SimulationStage != nullptr && OutputNode != nullptr)
612   Записывает в SimulationStageStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode.Get(), *SimulationStage->Script)
613   Записывает в InputNode значение SimulationStageStack->GetInputNode()
```

<a id="sym-386389"></a>

## FNiagaraSimulationStageMergeAdapter::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 617 · function

```
FVersionedNiagaraEmitter FNiagaraSimulationStageMergeAdapter::GetEmitter() const
```

Возвращает результат Emitter.ResolveWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает Emitter.ResolveWeakPtr()
```

<a id="sym-386390"></a>

## FNiagaraSimulationStageMergeAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 622 · function

```
FGuid FNiagaraSimulationStageMergeAdapter::GetUsageId() const
```

AST · строки 622–632

```
624 Если (SimulationStage != nullptr)
626   Возвращает SimulationStage->Script->GetUsageId()
628 Иначе
630   Возвращает OutputNode->GetUsageId()
```

<a id="sym-386391"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 634 · function

```
const UNiagaraSimulationStageBase * FNiagaraSimulationStageMergeAdapter::GetSimulationStage() const
```

AST · строки 634–637

```
636 Возвращает SimulationStage
```

<a id="sym-386392"></a>

## FNiagaraSimulationStageMergeAdapter::GetEditableSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 639 · function

```
UNiagaraSimulationStageBase * FNiagaraSimulationStageMergeAdapter::GetEditableSimulationStage() const
```

AST · строки 639–642

```
641 Возвращает EditableSimulationStage
```

<a id="sym-386393"></a>

## FNiagaraSimulationStageMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 644 · function

```
UNiagaraNodeOutput * FNiagaraSimulationStageMergeAdapter::GetOutputNode() const
```

Возвращает результат OutputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает OutputNode.Get()
```

<a id="sym-386394"></a>

## FNiagaraSimulationStageMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 649 · function

```
UNiagaraNodeInput * FNiagaraSimulationStageMergeAdapter::GetInputNode() const
```

Возвращает результат InputNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает InputNode.Get()
```

<a id="sym-386395"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStageIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 654 · function

```
int32 FNiagaraSimulationStageMergeAdapter::GetSimulationStageIndex() const
```

AST · строки 654–657

```
656 Возвращает SimulationStageIndex
```

<a id="sym-386396"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStageStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 659 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraSimulationStageMergeAdapter::GetSimulationStageStack() const
```

AST · строки 659–662

```
661 Возвращает SimulationStageStack
```

<a id="sym-386397"></a>

## FNiagaraRendererMergeAdapter::FNiagaraRendererMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 664 · function

```
FNiagaraRendererMergeAdapter::FNiagaraRendererMergeAdapter(UNiagaraRendererProperties & InRenderer)
```

AST · строки 664–667

```
666 Записывает в Renderer значение &InRenderer
```

<a id="sym-386398"></a>

## FNiagaraRendererMergeAdapter::GetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 669 · function

```
UNiagaraRendererProperties * FNiagaraRendererMergeAdapter::GetRenderer()
```

Возвращает результат Renderer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Renderer.Get()
```

<a id="sym-386399"></a>

## FNiagaraInputSummaryMergeAdapter::FNiagaraInputSummaryMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 674 · function

```
FNiagaraInputSummaryMergeAdapter::FNiagaraInputSummaryMergeAdapter(const FFunctionInputSummaryViewKey & Key,const FFunctionInputSummaryViewMetadata & Value)
```

AST · строки 674–678

```
675 Инициализирует — : Key(Key) , Value(Value)
677 Пустое тело функции.
```

<a id="sym-386400"></a>

## FNiagaraInputSummaryMergeAdapter::GetKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 680 · function

```
const FFunctionInputSummaryViewKey & FNiagaraInputSummaryMergeAdapter::GetKey() const
```

Границы Ctags · строки 680–683

```
682 Возвращает Key
```

<a id="sym-386401"></a>

## FNiagaraInputSummaryMergeAdapter::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 684 · function

```
const FFunctionInputSummaryViewMetadata & FNiagaraInputSummaryMergeAdapter::GetValue() const
```

Границы Ctags · строки 684–687

```
686 Возвращает Value
```

<a id="sym-386402"></a>

## FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 689 · function

```
FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter()
```

AST · строки 689–692

```
690 Инициализирует — : bIsInitialized(false)
691 Пустое тело функции.
```

<a id="sym-386403"></a>

## FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 694 · function

```
FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter(const FVersionedNiagaraEmitter InTargetEmitter,const FVersionedNiagaraEmitter & InInstanceEmitter,const FVersionedNiagaraEmitter & InParentEmitter)
```

AST · строки 694–700

```
695 Инициализирует — : TargetEmitter(InTargetEmitter) , InstanceEmitter(InInstanceEmitter) , ParentEmitter(InParentEmitter) , bIsInitialized(false)
699 Пустое тело функции.
```

<a id="sym-386404"></a>

## FNiagaraScratchPadMergeAdapter::GetScratchPadScriptForFunctionId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 702 · function

```
UNiagaraScript * FNiagaraScratchPadMergeAdapter::GetScratchPadScriptForFunctionId(FGuid FunctionId)
```

AST · строки 702–711

```
704 Если (bIsInitialized == false)
706   Вызывает Initialize()
709 Объявляет — UNiagaraScript** ParentScratchPadScriptPtr = FunctionIdToScratchPadScript.Find(FunctionId);
710 Возвращает ParentScratchPadScriptPtr != nullptr ? *ParentScratchPadScriptPtr : nullptr
```

<a id="sym-386405"></a>

## FNiagaraScratchPadMergeAdapter::GetMergedEmitterRecords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 714 · function

```
TArray<FNiagaraScratchPadMergeAdapter::FMergeRecord> FNiagaraScratchPadMergeAdapter::GetMergedEmitterRecords() const
```

AST · строки 714–746

```
716 Объявляет — TArray< FNiagaraScratchPadMergeAdapter::FMergeRecord > FoundArray;
719 Объявляет — TArray<FVersionedNiagaraEmitter> ParentEmitters;
720 Объявляет — FVersionedNiagaraEmitter CurrentParent = ParentEmitter;
721 Цикл с условием — while (CurrentParent.Emitter != nullptr)
723   Вызывает ParentEmitters.Insert(CurrentParent, 0)
724   Записывает в CurrentParent значение CurrentParent.GetEmitterData()->GetParent()
727 Перебор — for (FVersionedNiagaraEmitter CurrentParentEmitter : ParentEmitters)
729   Объявляет — FVersionedNiagaraEmitterData* CurrentParentEmitterData = CurrentParentEmitter.GetEmitterData();
730   Если (CurrentParentEmitterData->GetParent().Emitter == nullptr)
732     Перебор — for (UNiagaraScript* Script : CurrentParentEmitterData->ParentScratchPads->Scripts)
735       Вызывает FoundArray.Emplace(CurrentParentEmitter, Script, FGuid())
738   Перебор — for (UNiagaraScript* Script : CurrentParentEmitterData->ScratchPads->Scripts)
741     Вызывает FoundArray.Emplace(CurrentParentEmitter, Script, FGuid())
745 Возвращает FoundArray
```

<a id="sym-386406"></a>

## FNiagaraScratchPadMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 748 · function

```
void FNiagaraScratchPadMergeAdapter::Initialize()
```

AST · строки 748–854

```
750 Объявляет — FVersionedNiagaraEmitterData* TargetEmitterData = TargetEmitter.GetEmitterData();
751 Если (TargetEmitterData->ScratchPads->Scripts.Num() > 0 || TargetEmitterData->ParentScratchPads->Scripts.Num() > 0)
754   Объявляет — TArray<FVersionedNiagaraEmitter> ParentEmitters;
755   Объявляет — FVersionedNiagaraEmitter CurrentParent = ParentEmitter;
756   Цикл с условием — while (CurrentParent.Emitter != nullptr)
758     Вызывает ParentEmitters.Insert(CurrentParent, 0)
759     Записывает в CurrentParent значение CurrentParent.GetEmitterData()->GetParent()
763   Объявляет — TMap<UNiagaraScript*, UNiagaraScript*> SourceScratchPadScriptToTargetCopyScratchPadScript;
764   Объявляет — int32 TargetCopyIndex = 0;
765   Перебор — for (FVersionedNiagaraEmitter CurrentParentEmitter : ParentEmitters)
767     Объявляет — TArray<UNiagaraScript*> ParentScratchPadScripts;
768     Объявляет — FVersionedNiagaraEmitterData* CurrentParentEmitterData = CurrentParentEmitter.GetEmitterData();
769     Если (CurrentParentEmitterData->GetParent().Emitter == nullptr)
771       Вызывает ParentScratchPadScripts.Append(CurrentParentEmitterData->ParentScratchPads->Scripts)
773     Вызывает ParentScratchPadScripts.Append(CurrentParentEmitterData->ScratchPads->Scripts)
775     Перебор — for (UNiagaraScript* ParentScratchPadScript : ParentScratchPadScripts)
777       Объявляет — UNiagaraScript* TargetCopy;
778       Если (ensureMsgf(TargetCopyIndex < TargetEmitterData->ParentScratchPads->Scripts.Num(), TEXT("Parent scratch pad script was missing from the Target's copies. Emitter %s"), *GetPathNameSafe(InstanceEmitter.Emitter)))
780         Записывает в TargetCopy значение TargetEmitterData->ParentScratchPads->Scripts[TargetCopyIndex]
782       Иначе
784         Записывает в TargetCopy значение nullptr
786       Вызывает SourceScratchPadScriptToTargetCopyScratchPadScript.Add(ParentScratchPadScript, TargetCopy)
787       Операция — TargetCopyIndex++
792   Если (FVersionedNiagaraEmitterData* InstanceEmitterData = InstanceEmitter.GetEmitterData())
794     Цикл — for (int32 InstanceScratchPadScriptIndex = 0; InstanceScratchPadScriptIndex < InstanceEmitterData->ScratchPads->Scripts.Num(); InstanceScratchPadScriptIndex++)
796       Объявляет — UNiagaraScript* TargetCopy;
797       Если (ensureMsgf(InstanceScratchPadScriptIndex < TargetEmitterData->ScratchPads->Scripts.Num(), TEXT("Instance scratch pad script was missing from the Target's copies. Emitter %s"), *GetPathNameSafe(InstanceEmitter.Emitter)))
799         Записывает в TargetCopy значение TargetEmitterData->ScratchPads->Scripts[InstanceScratchPadScriptIndex]
801       Иначе
803         Записывает в TargetCopy значение nullptr
805       Вызывает SourceScratchPadScriptToTargetCopyScratchPadScript.Add(InstanceEmitterData->ScratchPads->Scripts[InstanceScratchPadScriptIndex], TargetCopy)
811   Объявляет — TArray<FVersionedNiagaraEmitter> SourceEmitters;
812   Вызывает SourceEmitters.Append(ParentEmitters)
813   Если (InstanceEmitter.Emitter != nullptr)
815     Вызывает SourceEmitters.Add(InstanceEmitter)
817   Перебор — for (FVersionedNiagaraEmitter SourceEmitter : SourceEmitters)
819     Объявляет — FVersionedNiagaraEmitterData* SourceEmitterData = SourceEmitter.GetEmitterData();
820     Если (SourceEmitterData->ScratchPads->Scripts.Num() > 0 || (SourceEmitterData->GetParent().Emitter == nullptr && SourceEmitterData->ParentScratchPads->Scripts.Num() > 0))
822       Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(SourceEmitterData->GraphSource);
823       Если (ScriptSource != nullptr)
825         Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
826         Вызывает ScriptSource->NodeGraph->GetNodesOfClass(OutputNodes)
827         Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
829           Объявляет — TArray<UNiagaraNode*> TraversedNodes;
830           Вызывает UNiagaraGraph::BuildTraversal(TraversedNodes, OutputNode, false)
831           Перебор — for (UNiagaraNode* TraversedNode : TraversedNodes)
833             Объявляет — UNiagaraNodeFunctionCall* TraversedFunctionNode = Cast<UNiagaraNodeFunctionCall>(TraversedNode);
834             Если (TraversedFunctionNode != nullptr && TraversedFunctionNode->FunctionScript != nullptr && TraversedFunctionNode->FunctionScript->IsAsset() == false && TraversedFunctionNode->GetClass() == UNiagaraNodeFunctionCall::StaticClass())
839               Объявляет — UNiagaraScript* ScratchPadScript = TraversedFunctionNode->FunctionScript;
840               Если (SourceEmitterData->ScratchPads->Scripts.Contains(ScratchPadScript) || (SourceEmitterData->GetParent().Emitter == nullptr && SourceEmitterData->ParentScratchPads->Scripts.Contains(ScratchPadScript)))
843                 Вызывает FunctionIdToScratchPadScript.Add(TraversedFunctionNode->NodeGuid, SourceScratchPadScriptToTargetCopyScratchPadScript[TraversedFunctionNode->FunctionScript])
853 Записывает в bIsInitialized значение true
```

<a id="sym-386407"></a>

## FNiagaraEmitterMergeAdapter::FNiagaraEmitterMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 856 · function

```
FNiagaraEmitterMergeAdapter::FNiagaraEmitterMergeAdapter(const FVersionedNiagaraEmitter & InEmitter)
```

Передаёт управление Initialize с аргументами InEmitter, InEmitter. Сам вызов записан как отдельная инструкция.

AST · строки 856–859

```
858 Вызывает Initialize(InEmitter, InEmitter)
```

<a id="sym-386408"></a>

## FNiagaraEmitterMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 861 · function

```
void FNiagaraEmitterMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const FVersionedNiagaraEmitter & InEditableEmitter)
```

AST · строки 861–974

```
863 Записывает в Emitter значение InEmitter.ToWeakPtr()
864 Записывает в EditableEmitter значение InEditableEmitter.ToWeakPtr()
865 Объявляет — FVersionedNiagaraEmitterData* EmitterData = Emitter.GetEmitterData();
866 Если (EmitterData == nullptr)
868   Завершает вызов без значения
870 Объявляет — UNiagaraScriptSource* EmitterScriptSource = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
871 Объявляет — UNiagaraGraph* Graph = EmitterScriptSource->NodeGraph;
872 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
873 Вызывает Graph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
875 Объявляет — TArray<UNiagaraNodeOutput*> EventOutputNodes;
876 Объявляет — TArray<UNiagaraNodeOutput*> SimulationStageOutputNodes;
877 Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
879   Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::EmitterSpawnScript))
881     Записывает в EmitterSpawnStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode, *EmitterData->EmitterSpawnScriptProps.Script)
883   Иначе
883     Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::EmitterUpdateScript))
885       Записывает в EmitterUpdateStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode, *EmitterData->EmitterUpdateScriptProps.Script)
887     Иначе
887       Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleSpawnScript))
889         Записывает в ParticleSpawnStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode, *EmitterData->SpawnScriptProps.Script)
891       Иначе
891         Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleUpdateScript))
893           Записывает в ParticleUpdateStack значение MakeShared<FNiagaraScriptStackMergeAdapter>(InEmitter, *OutputNode, *EmitterData->UpdateScriptProps.Script)
895         Иначе
895           Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleEventScript))
897             Вызывает EventOutputNodes.Add(OutputNode)
899           Иначе
899             Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleSimulationStageScript))
901               Вызывает SimulationStageOutputNodes.Add(OutputNode)
907 Перебор — for (const FNiagaraEventScriptProperties& EventScriptProperties : EmitterData->GetEventHandlers())
909   Объявляет — UNiagaraNodeOutput** MatchingOutputNodePtr = EventOutputNodes.FindByPredicate( [=](UNiagaraNodeOutput* EventOutputNode) { return EventOutputNode->GetUsageId() == EventScriptProperties.Script->GetUsageId(); });
912   Объявляет — UNiagaraNodeOutput* MatchingOutputNode = MatchingOutputNodePtr != nullptr ? *MatchingOutputNodePtr : nullptr;
914   Если (EditableEmitter.Emitter == nullptr)
916     Вызывает EventHandlers.Add(MakeShared<FNiagaraEventHandlerMergeAdapter>(InEmitter, &EventScriptProperties, MatchingOutputNode))
918   Иначе
920     Объявляет — FNiagaraEventScriptProperties* EditableEventScriptProperties = EditableEmitter.GetEmitterData()->GetEventHandlerByIdUnsafe(EventScriptProperties.Script->GetUsageId());
921     Вызывает EventHandlers.Add(MakeShared<FNiagaraEventHandlerMergeAdapter>(InEmitter, EditableEventScriptProperties, MatchingOutputNode))
924   Если (MatchingOutputNode != nullptr)
926     Вызывает EventOutputNodes.Remove(MatchingOutputNode)
930 Перебор — for (UNiagaraNodeOutput* EventOutputNode : EventOutputNodes)
932   Вызывает EventHandlers.Add(MakeShared<FNiagaraEventHandlerMergeAdapter>(InEmitter, EventOutputNode))
937 Цикл — for (int32 SimulationStageIndex = 0; SimulationStageIndex < EmitterData->GetSimulationStages().Num(); SimulationStageIndex++)
939   Объявляет — const UNiagaraSimulationStageBase* SimulationStage = EmitterData->GetSimulationStages()[SimulationStageIndex];
941   Объявляет — UNiagaraNodeOutput** MatchingOutputNodePtr = SimulationStageOutputNodes.FindByPredicate( [=](UNiagaraNodeOutput* SimulationStageOutputNode) { return SimulationStageOutputNode->GetUsageId() == SimulationStage->Script->GetUsageId(); });
944   Объявляет — UNiagaraNodeOutput* MatchingOutputNode = MatchingOutputNodePtr != nullptr ? *MatchingOutputNodePtr : nullptr;
946   Если (EditableEmitter.Emitter == nullptr)
948     Вызывает SimulationStages.Add(MakeShared<FNiagaraSimulationStageMergeAdapter>(InEmitter, SimulationStage, SimulationStageIndex, MatchingOutputNode))
950   Иначе
952     Объявляет — UNiagaraSimulationStageBase* EditableSimulationStage = EditableEmitter.GetEmitterData()->GetSimulationStageById(SimulationStage->Script->GetUsageId());
953     Вызывает SimulationStages.Add(MakeShared<FNiagaraSimulationStageMergeAdapter>(InEmitter, EditableSimulationStage, SimulationStageIndex, MatchingOutputNode))
956   Если (MatchingOutputNode != nullptr)
958     Вызывает SimulationStageOutputNodes.Remove(MatchingOutputNode)
962 Перебор — for (UNiagaraNodeOutput* SimulationStageOutputNode : SimulationStageOutputNodes)
964   Вызывает SimulationStages.Add(MakeShared<FNiagaraSimulationStageMergeAdapter>(InEmitter, SimulationStageOutputNode))
968 Перебор — for (UNiagaraRendererProperties* RendererProperties : EmitterData->GetRenderers())
970   Вызывает Renderers.Add(MakeShared<FNiagaraRendererMergeAdapter>(*RendererProperties))
973 Записывает в EditorData значение Cast<const UNiagaraEmitterEditorData>(EmitterData->GetEditorData())
```

<a id="sym-386409"></a>

## FNiagaraEmitterMergeAdapter::Initialize::__anon9414669c0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 910 · function

```
FNiagaraEmitterMergeAdapter::Initialize::__anon9414669c0302(UNiagaraNodeOutput* EventOutputNode)
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — [=]
910 Возвращает EventOutputNode->GetUsageId() == EventScriptProperties.Script->GetUsageId()
```

<a id="sym-386410"></a>

## FNiagaraEmitterMergeAdapter::Initialize::__anon9414669c0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 942 · function

```
FNiagaraEmitterMergeAdapter::Initialize::__anon9414669c0402(UNiagaraNodeOutput* SimulationStageOutputNode)
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — [=]
942 Возвращает SimulationStageOutputNode->GetUsageId() == SimulationStage->Script->GetUsageId()
```

<a id="sym-386411"></a>

## FNiagaraEmitterMergeAdapter::GetEditableEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 976 · function

```
FVersionedNiagaraEmitter FNiagaraEmitterMergeAdapter::GetEditableEmitter() const
```

Возвращает результат EditableEmitter.ResolveWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 976–979

```
978 Возвращает EditableEmitter.ResolveWeakPtr()
```

<a id="sym-386412"></a>

## FNiagaraEmitterMergeAdapter::GetEmitterSpawnStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 981 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetEmitterSpawnStack() const
```

AST · строки 981–984

```
983 Возвращает EmitterSpawnStack
```

<a id="sym-386413"></a>

## FNiagaraEmitterMergeAdapter::GetEmitterUpdateStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 986 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetEmitterUpdateStack() const
```

AST · строки 986–989

```
988 Возвращает EmitterUpdateStack
```

<a id="sym-386414"></a>

## FNiagaraEmitterMergeAdapter::GetParticleSpawnStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 991 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetParticleSpawnStack() const
```

AST · строки 991–994

```
993 Возвращает ParticleSpawnStack
```

<a id="sym-386415"></a>

## FNiagaraEmitterMergeAdapter::GetParticleUpdateStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 996 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetParticleUpdateStack() const
```

AST · строки 996–999

```
998 Возвращает ParticleUpdateStack
```

<a id="sym-386416"></a>

## FNiagaraEmitterMergeAdapter::GetEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1001 · function

```
const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> FNiagaraEmitterMergeAdapter::GetEventHandlers() const
```

AST · строки 1001–1004

```
1003 Возвращает EventHandlers
```

<a id="sym-386417"></a>

## FNiagaraEmitterMergeAdapter::GetSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1006 · function

```
const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> FNiagaraEmitterMergeAdapter::GetSimulationStages() const
```

AST · строки 1006–1009

```
1008 Возвращает SimulationStages
```

<a id="sym-386418"></a>

## FNiagaraEmitterMergeAdapter::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1011 · function

```
const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> FNiagaraEmitterMergeAdapter::GetRenderers() const
```

AST · строки 1011–1014

```
1013 Возвращает Renderers
```

<a id="sym-386419"></a>

## FNiagaraEmitterMergeAdapter::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1016 · function

```
const UNiagaraEmitterEditorData * FNiagaraEmitterMergeAdapter::GetEditorData() const
```

Возвращает результат EditorData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1019

```
1018 Возвращает EditorData.Get()
```

<a id="sym-386420"></a>

## FNiagaraEmitterMergeAdapter::GetScriptStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1021 · function

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetScriptStack(ENiagaraScriptUsage Usage,FGuid ScriptUsageId)
```

AST · строки 1021–1056

```
1023 Выбор ветви — switch (Usage)
1025   Ветка ENiagaraScriptUsage::EmitterSpawnScript
1026     Возвращает EmitterSpawnStack
1027   Ветка ENiagaraScriptUsage::EmitterUpdateScript
1028     Возвращает EmitterUpdateStack
1029   Ветка ENiagaraScriptUsage::ParticleSpawnScript
1030     Возвращает ParticleSpawnStack
1031   Ветка ENiagaraScriptUsage::ParticleUpdateScript
1032     Возвращает ParticleUpdateStack
1033   Ветка ENiagaraScriptUsage::ParticleEventScript
1034     Перебор — for (TSharedPtr<FNiagaraEventHandlerMergeAdapter> EventHandler : EventHandlers)
1036       Если (EventHandler->GetUsageId() == ScriptUsageId)
1038         Возвращает EventHandler->GetEventStack()
1041     Выходит из ближайшего цикла или switch — break;
1042   Ветка ENiagaraScriptUsage::ParticleSimulationStageScript
1043     Перебор — for (TSharedPtr<FNiagaraSimulationStageMergeAdapter> SimulationStage : SimulationStages)
1045       Если (SimulationStage->GetUsageId() == ScriptUsageId)
1047         Возвращает SimulationStage->GetSimulationStageStack()
1050     Выходит из ближайшего цикла или switch — break;
1051   Ветка default
1052     Вызывает checkf(false, TEXT("Unsupported usage"))
1055 Возвращает TSharedPtr<FNiagaraScriptStackMergeAdapter>()
```

<a id="sym-386421"></a>

## FNiagaraEmitterMergeAdapter::GetEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1058 · function

```
TSharedPtr<FNiagaraEventHandlerMergeAdapter> FNiagaraEmitterMergeAdapter::GetEventHandler(FGuid EventScriptUsageId)
```

AST · строки 1058–1068

```
1060 Перебор — for (TSharedRef<FNiagaraEventHandlerMergeAdapter> EventHandler : EventHandlers)
1062   Если (EventHandler->GetUsageId() == EventScriptUsageId)
1064     Возвращает EventHandler
1067 Возвращает TSharedPtr<FNiagaraEventHandlerMergeAdapter>()
```

<a id="sym-386422"></a>

## FNiagaraEmitterMergeAdapter::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1070 · function

```
TSharedPtr<FNiagaraSimulationStageMergeAdapter> FNiagaraEmitterMergeAdapter::GetSimulationStage(FGuid SimulationStageUsageId)
```

AST · строки 1070–1080

```
1072 Перебор — for (TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStage : SimulationStages)
1074   Если (SimulationStage->GetUsageId() == SimulationStageUsageId)
1076     Возвращает SimulationStage
1079 Возвращает TSharedPtr<FNiagaraSimulationStageMergeAdapter>()
```

<a id="sym-386423"></a>

## FNiagaraEmitterMergeAdapter::GetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1082 · function

```
TSharedPtr<FNiagaraRendererMergeAdapter> FNiagaraEmitterMergeAdapter::GetRenderer(FGuid RendererMergeId)
```

AST · строки 1082–1092

```
1084 Перебор — for (TSharedRef<FNiagaraRendererMergeAdapter> Renderer : Renderers)
1086   Если (Renderer->GetRenderer()->GetMergeId() == RendererMergeId)
1088     Возвращает Renderer
1091 Возвращает TSharedPtr<FNiagaraRendererMergeAdapter>()
```

<a id="sym-386424"></a>

## FNiagaraEmitterMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1094 · function

```
void FNiagaraEmitterMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

AST · строки 1094–1111

```
1096 Вызывает EmitterSpawnStack->GatherFunctionCallNodes(OutFunctionCallNodes)
1097 Вызывает EmitterUpdateStack->GatherFunctionCallNodes(OutFunctionCallNodes)
1098 Вызывает ParticleSpawnStack->GatherFunctionCallNodes(OutFunctionCallNodes)
1099 Вызывает ParticleUpdateStack->GatherFunctionCallNodes(OutFunctionCallNodes)
1100 Перебор — for (TSharedRef<FNiagaraEventHandlerMergeAdapter> EventHandler : EventHandlers)
1102   Если (TSharedPtr<FNiagaraScriptStackMergeAdapter> EventStack = EventHandler->GetEventStack())
1104     Вызывает EventStack->GatherFunctionCallNodes(OutFunctionCallNodes)
1107 Перебор — for (TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStage : SimulationStages)
1109   Вызывает SimulationStage->GetSimulationStageStack()->GatherFunctionCallNodes(OutFunctionCallNodes)
```

<a id="sym-386425"></a>

## FNiagaraScriptStackDiffResults::FNiagaraScriptStackDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1113 · function

```
FNiagaraScriptStackDiffResults::FNiagaraScriptStackDiffResults()
```

AST · строки 1113–1116

```
1114 Инициализирует — : bIsValid(true)
1115 Пустое тело функции.
```

<a id="sym-386426"></a>

## FNiagaraScriptStackDiffResults::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1118 · function

```
bool FNiagaraScriptStackDiffResults::IsEmpty() const
```

AST · строки 1118–1134

```
1120 Возвращает RemovedBaseModules.Num() == 0 && AddedOtherModules.Num() == 0 && MovedBaseModules.Num() == 0 && MovedOtherModules.Num() == 0 && ChangedVersionBaseModules.Num() == 0 && ChangedVersionOtherModules.Num() == 0 && EnabledChangedBaseModules.Num() == 0 && EnabledChangedOtherModules.Num() == 0 && RemovedBaseInputOverrides.Num() == 0 && AddedOtherInputOverrides.Num() == 0 && ModifiedOtherInputOverrides.Num() == 0 && ChangedBaseUsage.IsSet() == false && ChangedOtherUsage.IsSet() == false
```

<a id="sym-386427"></a>

## FNiagaraScriptStackDiffResults::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1136 · function

```
bool FNiagaraScriptStackDiffResults::IsValid() const
```

AST · строки 1136–1139

```
1138 Возвращает bIsValid
```

<a id="sym-386428"></a>

## FNiagaraScriptStackDiffResults::AddError

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1141 · function

```
void FNiagaraScriptStackDiffResults::AddError(FText ErrorMessage)
```

AST · строки 1141–1145

```
1143 Вызывает ErrorMessages.Add(ErrorMessage)
1144 Записывает в bIsValid значение false
```

<a id="sym-386429"></a>

## FNiagaraScriptStackDiffResults::GetErrorMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1147 · function

```
const TArray<FText> & FNiagaraScriptStackDiffResults::GetErrorMessages() const
```

Границы Ctags · строки 1147–1150

```
1149 Возвращает ErrorMessages
```

<a id="sym-386430"></a>

## FNiagaraEmitterDiffResults::FNiagaraEmitterDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1152 · function

```
FNiagaraEmitterDiffResults::FNiagaraEmitterDiffResults()
```

AST · строки 1152–1156

```
1153 Инициализирует — : bScratchPadModified(false) , bIsValid(true)
1155 Пустое тело функции.
```

<a id="sym-386431"></a>

## FNiagaraEmitterDiffResults::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1158 · function

```
bool FNiagaraEmitterDiffResults::IsValid() const
```

AST · строки 1158–1185

```
1160 Объявляет — bool bEventHandlerDiffsAreValid = true;
1161 Перебор — for (const FNiagaraModifiedEventHandlerDiffResults& EventHandlerDiffResults : ModifiedEventHandlers)
1163   Если (EventHandlerDiffResults.ScriptDiffResults.IsValid() == false)
1165     Записывает в bEventHandlerDiffsAreValid значение false
1166     Выходит из ближайшего цикла или switch — break;
1169 Объявляет — bool bSimulationStageDiffsAreValid = true;
1170 Перебор — for (const FNiagaraModifiedSimulationStageDiffResults& SimulationStageDiffResults : ModifiedSimulationStages)
1172   Если (SimulationStageDiffResults.ScriptDiffResults.IsValid() == false)
1174     Записывает в bSimulationStageDiffsAreValid значение false
1175     Выходит из ближайшего цикла или switch — break;
1178 Возвращает bIsValid && bEventHandlerDiffsAreValid && bSimulationStageDiffsAreValid && EmitterSpawnDiffResults.IsValid() && EmitterUpdateDiffResults.IsValid() && ParticleSpawnDiffResults.IsValid() && ParticleUpdateDiffResults.IsValid()
```

<a id="sym-386432"></a>

## FNiagaraEmitterDiffResults::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1187 · function

```
bool FNiagaraEmitterDiffResults::IsEmpty() const
```

AST · строки 1187–1210

```
1189 Возвращает DifferentEmitterProperties.Num() == 0 && EmitterSpawnDiffResults.IsEmpty() && EmitterUpdateDiffResults.IsEmpty() && ParticleSpawnDiffResults.IsEmpty() && ParticleUpdateDiffResults.IsEmpty() && RemovedBaseEventHandlers.Num() == 0 && AddedOtherEventHandlers.Num() == 0 && ModifiedEventHandlers.Num() == 0 && RemovedBaseSimulationStages.Num() == 0 && AddedOtherSimulationStages.Num() == 0 && ModifiedSimulationStages.Num() == 0 && RemovedBaseRenderers.Num() == 0 && AddedOtherRenderers.Num() == 0 && ModifiedBaseRenderers.Num() == 0 && ModifiedOtherRenderers.Num() == 0 && AddedSummaryEntriesInOther.Num() == 0 && AddedSummarySectionsInOther.Num() == 0 && ModifiedStackEntryDisplayNames.Num() == 0 && AddedOrModifiedStackNotesInOther.Num() == 0 && bScratchPadModified == false && NewShouldShowSummaryViewValue.IsSet() == false
```

<a id="sym-386433"></a>

## FNiagaraEmitterDiffResults::AddError

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1212 · function

```
void FNiagaraEmitterDiffResults::AddError(FText ErrorMessage)
```

AST · строки 1212–1216

```
1214 Вызывает ErrorMessages.Add(ErrorMessage)
1215 Записывает в bIsValid значение false
```

<a id="sym-386434"></a>

## FNiagaraEmitterDiffResults::GetErrorMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1218 · function

```
const TArray<FText> & FNiagaraEmitterDiffResults::GetErrorMessages() const
```

Границы Ctags · строки 1218–1221

```
1220 Возвращает ErrorMessages
```

<a id="sym-386435"></a>

## FNiagaraEmitterDiffResults::GetErrorMessagesString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1223 · function

```
FString FNiagaraEmitterDiffResults::GetErrorMessagesString() const
```

AST · строки 1223–1231

```
1225 Объявляет — TArray<FString> ErrorMessageStrings;
1226 Перебор — for (FText ErrorMessage : ErrorMessages)
1228   Вызывает ErrorMessageStrings.Add(ErrorMessage.ToString())
1230 Возвращает FString::Join(ErrorMessageStrings, TEXT("\n"))
```

<a id="sym-386436"></a>

## FNiagaraEmitterDiffResults::HasVersionChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1233 · function

```
bool FNiagaraEmitterDiffResults::HasVersionChanges() const
```

AST · строки 1233–1253

```
1235 Перебор — for (auto& EventHandlerDiff : ModifiedEventHandlers)
1237   Если (EventHandlerDiff.ScriptDiffResults.ChangedVersionOtherModules.Num() > 0)
1239     Возвращает true
1242 Перебор — for (auto& SimStageDiff : ModifiedSimulationStages)
1244   Если (SimStageDiff.ScriptDiffResults.ChangedVersionOtherModules.Num() > 0)
1246     Возвращает true
1249 Возвращает EmitterSpawnDiffResults.ChangedVersionOtherModules.Num() > 0 || EmitterUpdateDiffResults.ChangedVersionOtherModules.Num() > 0 || ParticleSpawnDiffResults.ChangedVersionOtherModules.Num() > 0 || ParticleUpdateDiffResults.ChangedVersionOtherModules.Num() > 0
```

<a id="sym-386437"></a>

## FNiagaraScriptMergeManager::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1255 · function

```
TSharedRef<FNiagaraScriptMergeManager> FNiagaraScriptMergeManager::Get()
```

AST · строки 1255–1259

```
1257 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
1258 Возвращает NiagaraEditorModule.GetScriptMergeManager()
```

<a id="sym-386438"></a>

## FNiagaraScriptMergeManager::GetForcedChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1261 · function

```
void FNiagaraScriptMergeManager::GetForcedChangeIds(const TMap<FGuid,UNiagaraNodeFunctionCall * > & InParentFunctionIdToNodeMap,const TMap<FGuid,UNiagaraNodeFunctionCall * > & InParentAtLastMergeFunctionIdToNodeMap,const TMap<FGuid,UNiagaraNodeFunctionCall * > & InInstanceFunctionIdToNodeMap,TMap<FGuid,FGuid> & OutFunctionIdToForcedChangeId) const
```

AST · строки 1261–1313

```
1267 Перебор — for(const TPair<FGuid, UNiagaraNodeFunctionCall*>& InstanceFunctionIdNodePair : InInstanceFunctionIdToNodeMap)
1269   Объявляет — const FGuid& InstanceFunctionId = InstanceFunctionIdNodePair.Key;
1270   Объявляет — UNiagaraNodeFunctionCall* InstanceFunctionNode = InstanceFunctionIdNodePair.Value;
1272   Объявляет — UNiagaraNodeFunctionCall*const* MatchingParentFunctionNodePtr = InParentFunctionIdToNodeMap.Find(InstanceFunctionId);
1273   Объявляет — UNiagaraNodeFunctionCall*const* MatchingParentAtLastMergeFunctionNodePtr = InParentAtLastMergeFunctionIdToNodeMap.Find(InstanceFunctionId);
1275   Если (MatchingParentFunctionNodePtr == nullptr && MatchingParentAtLastMergeFunctionNodePtr == nullptr)
1279     Вызывает OutFunctionIdToForcedChangeId.Add(InstanceFunctionId, InstanceFunctionNode->GetChangeId())
1281   Иначе
1281     Если (MatchingParentFunctionNodePtr != nullptr && MatchingParentAtLastMergeFunctionNodePtr != nullptr)
1283       Если ((*MatchingParentFunctionNodePtr)->GetChangeId() == (*MatchingParentAtLastMergeFunctionNodePtr)->GetChangeId())
1287         Вызывает OutFunctionIdToForcedChangeId.Add(InstanceFunctionId, InstanceFunctionNode->GetChangeId())
1289       Иначе
1291         Если (InstanceFunctionNode->GetChangeId() == (*MatchingParentAtLastMergeFunctionNodePtr)->GetChangeId())
1296           Вызывает OutFunctionIdToForcedChangeId.Add(InstanceFunctionId, (*MatchingParentFunctionNodePtr)->GetChangeId())
1300     Иначе
1300       Если (MatchingParentAtLastMergeFunctionNodePtr != nullptr)
1304         Вызывает OutFunctionIdToForcedChangeId.Add(InstanceFunctionId, InstanceFunctionNode->GetChangeId())
1306       Иначе
1308         Вызывает ensureMsgf(MatchingParentFunctionNodePtr == nullptr, TEXT("Error while merging changes for emitter instance function node: %s.  A node with this change id was not found in the last merge parent, but it was found on parent node: %s"), *InstanceFunctionNode->GetPathName(), *(*MatchingParentFunctionNodePtr)->GetPathName())
```

<a id="sym-386439"></a>

## FNiagaraScriptMergeManager::ForceInstanceChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1315 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ForceInstanceChangeIds(TSharedRef<FNiagaraEmitterMergeAdapter> MergedInstanceAdapter,const FVersionedNiagaraEmitter & OriginalEmitterInstance,const TMap<FGuid,FGuid> & FunctionIdToForcedChangedId) const
```

AST · строки 1315–1402

```
1317 Объявляет — FApplyDiffResults DiffResults;
1319 Если (FunctionIdToForcedChangedId.Num() != 0)
1321   Объявляет — auto It = FunctionIdToForcedChangedId.CreateConstIterator();
1322   Объявляет — FVersionedNiagaraEmitter Emitter = MergedInstanceAdapter->GetEditableEmitter();
1324   Объявляет — TArray<UNiagaraGraph*> Graphs;
1325   Объявляет — TArray<UNiagaraScript*> Scripts;
1326   Вызывает Emitter.GetEmitterData()->GetScripts(Scripts)
1328   Объявляет — TArray<UNiagaraScript*> OriginalScripts;
1329   Вызывает OriginalEmitterInstance.GetEmitterData()->GetScripts(OriginalScripts)
1332   Перебор — for (UNiagaraScript* Script : Scripts)
1334     Если (Script != nullptr && Script->GetLatestSource() != nullptr)
1336       Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(Script->GetLatestSource());
1337       Если (ScriptSource != nullptr)
1339         Вызывает Graphs.AddUnique(ScriptSource->NodeGraph)
1345   Объявляет — TArray<UNiagaraNode*> Nodes;
1346   Перебор — for (UNiagaraGraph* Graph : Graphs)
1348     Вызывает Graph->GetNodesOfClass(Nodes)
1352   Объявляет — bool bAnySet = false;
1353   Цикл с условием — while (It)
1355     Перебор — for (UNiagaraNode* Node : Nodes)
1357       Если (Node->NodeGuid == It.Key())
1359         Вызывает Node->ForceChangeId(It.Value(), false)
1360         Записывает в bAnySet значение true
1361         Выходит из ближайшего цикла или switch — break;
1364     Операция — ++It
1367   Если (bAnySet)
1369     Перебор — for (UNiagaraGraph* Graph : Graphs)
1371       Вызывает Graph->MarkGraphRequiresSynchronization(TEXT("Overwrote change id's within graph."))
1375   Записывает в DiffResults.bModifiedGraph значение bAnySet
1377   Если (bAnySet)
1379     Объявляет — bool bAnyUpdated = false;
1380     Объявляет — TMap<FString, FString> RenameMap;
1381     Вызывает RenameMap.Add(TEXT("Emitter"), TEXT("Emitter"))
1382     Перебор — for (UNiagaraScript* Script : Scripts)
1384       Перебор — for (UNiagaraScript* OriginalScript : OriginalScripts)
1386         Если (Script->Usage == OriginalScript->Usage && Script->GetUsageId() == OriginalScript->GetUsageId())
1388           Обновляет bAnyUpdated операцией |= с Script->SynchronizeExecutablesWithCompilation(OriginalScript, RenameMap)
1393     Если (bAnyUpdated)
1400 Записывает в DiffResults.bSucceeded значение true
1401 Возвращает DiffResults
```

<a id="sym-386440"></a>

## FNiagaraScriptMergeManager::UpdateModuleVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1404 · function

```
void FNiagaraScriptMergeManager::UpdateModuleVersions(const FVersionedNiagaraEmitter & Instance,const FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 1404–1517

```
1407 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> ChangedVersionBaseModules;
1408 Вызывает ChangedVersionBaseModules.Append(DiffResults.EmitterSpawnDiffResults.ChangedVersionBaseModules)
1409 Вызывает ChangedVersionBaseModules.Append(DiffResults.EmitterUpdateDiffResults.ChangedVersionBaseModules)
1410 Вызывает ChangedVersionBaseModules.Append(DiffResults.ParticleSpawnDiffResults.ChangedVersionBaseModules)
1411 Вызывает ChangedVersionBaseModules.Append(DiffResults.ParticleUpdateDiffResults.ChangedVersionBaseModules)
1412 Перебор — for (auto& EventHandlerDiff : DiffResults.ModifiedEventHandlers)
1414   Вызывает ChangedVersionBaseModules.Append(EventHandlerDiff.ScriptDiffResults.ChangedVersionBaseModules)
1416 Перебор — for (auto& SimStageDiff : DiffResults.ModifiedSimulationStages)
1418   Вызывает ChangedVersionBaseModules.Append(SimStageDiff.ScriptDiffResults.ChangedVersionBaseModules)
1421 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> ChangedVersionOtherModules;
1422 Вызывает ChangedVersionOtherModules.Append(DiffResults.EmitterSpawnDiffResults.ChangedVersionOtherModules)
1423 Вызывает ChangedVersionOtherModules.Append(DiffResults.EmitterUpdateDiffResults.ChangedVersionOtherModules)
1424 Вызывает ChangedVersionOtherModules.Append(DiffResults.ParticleSpawnDiffResults.ChangedVersionOtherModules)
1425 Вызывает ChangedVersionOtherModules.Append(DiffResults.ParticleUpdateDiffResults.ChangedVersionOtherModules)
1426 Перебор — for (auto& EventHandlerDiff : DiffResults.ModifiedEventHandlers)
1428   Вызывает ChangedVersionOtherModules.Append(EventHandlerDiff.ScriptDiffResults.ChangedVersionOtherModules)
1430 Перебор — for (auto& SimStageDiff : DiffResults.ModifiedSimulationStages)
1432   Вызывает ChangedVersionOtherModules.Append(SimStageDiff.ScriptDiffResults.ChangedVersionOtherModules)
1436 Объявляет — UNiagaraSystem* System = nullptr;
1437 Если (ChangedVersionOtherModules.Num() > 0)
1439   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel;
1441   Записывает в System значение NewObject<UNiagaraSystem>(GetTransientPackage(), NAME_None, RF_Transient)
1442   Вызывает UNiagaraSystemFactoryNew::InitializeSystem(System, true)
1443   Записывает в SystemViewModel значение MakeShared<FNiagaraSystemViewModel>()
1444   Объявляет — FNiagaraSystemViewModelOptions SystemOptions;
1445   Записывает в SystemOptions.bCanModifyEmittersFromTimeline значение false
1446   Записывает в SystemOptions.bCanSimulate значение false
1447   Записывает в SystemOptions.bCanAutoCompile значение false
1448   Записывает в SystemOptions.bIsForDataProcessingOnly значение true
1449   Записывает в SystemOptions.EditMode значение ENiagaraSystemViewModelEditMode::EmitterDuringMerge
1450   Записывает в SystemOptions.MessageLogGuid значение System->GetAssetGuid()
1451   Вызывает SystemViewModel->Initialize(*System, SystemOptions)
1452   Вызывает SystemViewModel->GetEditorData().SetOwningSystemIsPlaceholder(true, *System)
1453   Вызывает SystemViewModel->AddEmitter(Instance)
1456   Цикл — for (int i = 0; i < ChangedVersionOtherModules.Num(); i++)
1458     Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> BaseModule = ChangedVersionBaseModules[i];
1459     Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> ChangedModule = ChangedVersionOtherModules[i];
1460     Объявляет — FGuid NewScriptVersion = BaseModule->GetFunctionCallNode()->SelectedScriptVersion;
1463     Объявляет — UNiagaraStackModuleItem* ModuleItem = nullptr;
1464     Объявляет — UNiagaraStackViewModel* EmitterStackViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterStackViewModel();
1465     Объявляет — TArray<UNiagaraStackEntry*> EntriesToCheck;
1466     Вызывает EmitterStackViewModel->GetRootEntry()->GetUnfilteredChildren(EntriesToCheck)
1467     Цикл с условием — while (EntriesToCheck.Num() > 0)
1469       Объявляет — UNiagaraStackEntry* Entry = EntriesToCheck.Pop();
1470       Объявляет — UNiagaraStackModuleItem* ModuleItemToCheck = Cast<UNiagaraStackModuleItem>(Entry);
1471       Если (ModuleItemToCheck && ModuleItemToCheck->GetModuleNode().NodeGuid == ChangedModule->GetFunctionCallNode()->NodeGuid)
1473         Записывает в ModuleItem значение ModuleItemToCheck
1474         Выходит из ближайшего цикла или switch — break;
1476       Вызывает Entry->GetUnfilteredChildren(EntriesToCheck)
1479     Объявляет — FNiagaraScriptVersionUpgradeContext UpgradeContext;
1480     Записывает в UpgradeContext.ConstantResolver значение FCompileConstantResolver(Instance, FNiagaraStackGraphUtilities::GetOutputNodeUsage(*ChangedModule->GetFunctionCallNode()))
1481     Если (ModuleItem)
1483       Записывает в UpgradeContext.CreateClipboardCallback значение [ModuleItem](UNiagaraClipboardContent* ClipboardContent) { ModuleItem->RefreshChildren(); ModuleItem->Copy(ClipboardContent); if (ClipboardContent->Functions.Num() > 0) { ClipboardContent->FunctionInputs = ClipboardContent->Functions[0]->Inputs; ClipboardContent->Functions.Empty(); } }
1493       Записывает в UpgradeContext.ApplyClipboardCallback значение [ModuleItem](UNiagaraClipboardContent* ClipboardContent, FText& OutWarning) { ModuleItem->Paste(ClipboardContent, OutWarning); }
1495     Вызывает ChangedModule->GetFunctionCallNode()->ChangeScriptVersion(NewScriptVersion, UpgradeContext, true /*bShowNotesInStack*/, true /*bDeferOverridePinUpdate*/)
1496     Вызывает ChangedModule->GetFunctionCallNode()->RefreshFromExternalChanges()
1501   Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter>& ChangedModule : ChangedVersionOtherModules)
1503     Объявляет — FNiagaraScriptVersionUpgradeContext UpgradeContext;
1504     Записывает в UpgradeContext.ConstantResolver значение FCompileConstantResolver(Instance, FNiagaraStackGraphUtilities::GetOutputNodeUsage(*ChangedModule->GetFunctionCallNode()))
1506     Вызывает ChangedModule->GetFunctionCallNode()->UpdateOverridePins(UpgradeContext)
1512 Если (System)
1514   Вызывает System->ResetToEmptySystem()
1515   Вызывает System->MarkAsGarbage()
```

<a id="sym-386441"></a>

## FNiagaraScriptMergeManager::UpdateModuleVersions::__anon9414669c0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1484 · function

```
FNiagaraScriptMergeManager::UpdateModuleVersions::__anon9414669c0502(UNiagaraClipboardContent* ClipboardContent)
```

Лямбда AST · строки 1484–1492

```
1483 Захват лямбды — [ModuleItem]
1485 Вызывает ModuleItem->RefreshChildren()
1486 Вызывает ModuleItem->Copy(ClipboardContent)
1487 Если (ClipboardContent->Functions.Num() > 0)
1489   Записывает в ClipboardContent->FunctionInputs значение ClipboardContent->Functions[0]->Inputs
1490   Вызывает ClipboardContent->Functions.Empty()
```

<a id="sym-386442"></a>

## FNiagaraScriptMergeManager::UpdateModuleVersions::__anon9414669c0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1493 · function

```
FNiagaraScriptMergeManager::UpdateModuleVersions::__anon9414669c0602(UNiagaraClipboardContent* ClipboardContent, FText& OutWarning)
```

Лямбда AST · строки 1493–1493

```
1493 Захват лямбды — [ModuleItem]
1493 Вызывает ModuleItem->Paste(ClipboardContent, OutWarning)
```

<a id="sym-386443"></a>

## FNiagaraScriptMergeManager::GetEmitterMergeState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1524 · function

```
FNiagaraScriptMergeManager::EmitterMergeState FNiagaraScriptMergeManager::GetEmitterMergeState(const FNiagaraEmitterDiffResults & DiffResults,const FVersionedNiagaraEmitter & Parent,const FVersionedNiagaraEmitter & Instance) const
```

AST · строки 1524–1550

```
1526 Объявляет — EmitterMergeState State = EmitterMergeState::CopyProperties;
1527 Если (DiffResults.IsValid() == false)
1529   Записывает в State значение EmitterMergeState::Failed
1531 Иначе
1531   Если (DiffResults.IsEmpty())
1534     Объявляет — FNiagaraEmitterDiffResults DiffResultsFromParent = DiffEmitters(Parent, Instance);
1535     Если (DiffResultsFromParent.IsValid() && DiffResultsFromParent.IsEmpty())
1537       Записывает в State значение EmitterMergeState::Unchanged
1539     Иначе
1539       Если (Instance.Emitter->IsVersioningEnabled())
1542         Записывает в State значение EmitterMergeState::CopyProperties
1544       Иначе
1546         Записывает в State значение EmitterMergeState::DuplicateParent
1549 Возвращает State
```

<a id="sym-386444"></a>

## FNiagaraScriptMergeManager::MergeEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1552 · function

```
INiagaraMergeManager::FMergeEmitterResults FNiagaraScriptMergeManager::MergeEmitter(const FVersionedNiagaraEmitter & Parent,const FVersionedNiagaraEmitter & ParentAtLastMerge,const FVersionedNiagaraEmitter & Instance) const
```

AST · строки 1552–1868

```
1554 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptMergeManager_MergeEmitter)
1555 Объявляет — FMergeEmitterResults MergeResults;
1556 Объявляет — const bool bNoParentAtLastMerge = (ParentAtLastMerge.Emitter == nullptr);
1557 Объявляет — FVersionedNiagaraEmitter FirstEmitterToDiffAgainst = bNoParentAtLastMerge ? Parent : ParentAtLastMerge;
1558 Объявляет — FNiagaraEmitterDiffResults DiffResults = DiffEmitters(FirstEmitterToDiffAgainst, Instance);
1561 Объявляет — EmitterMergeState State = GetEmitterMergeState(DiffResults, Parent, Instance);
1563 Если (State == EmitterMergeState::Unchanged)
1565   Записывает в MergeResults.MergeResult значение EMergeEmitterResult::SucceededNoDifferences
1567 Иначе
1567   Если (State == EmitterMergeState::DuplicateParent)
1569     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EmitterMergeState::DuplicateParent)
1573     Записывает в MergeResults.MergeResult значение EMergeEmitterResult::SucceededDifferencesApplied
1574     Записывает в MergeResults.MergedInstance значение Parent.Emitter->DuplicateWithoutMerging(GetTransientPackage())
1575     Вызывает MergeResults.MergedInstance->DisableVersioning(Parent.Version)
1576     Объявляет — FVersionedNiagaraEmitterData* MergedEmitterData = MergeResults.MergedInstance->GetLatestEmitterData();
1577     Вызывает MergedEmitterData->ParentScratchPads->AppendScripts(MergedEmitterData->ScratchPads)
1579   Иначе
1579     Если (State == EmitterMergeState::Failed)
1581       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EmitterMergeState::Failed)
1583       Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToDiff
1584       Записывает в MergeResults.ErrorMessages значение DiffResults.GetErrorMessages()
1586       Объявляет — auto ReportScriptStackDiffErrors = [](FMergeEmitterResults& EmitterMergeResults, const FNiagaraScriptStackDiffResults& ScriptStackDiffResults, FText ScriptName) { FText ScriptStackDiffInvalidFormat = LOCTEXT("ScriptStackDiffInvalidFormat", "Failed to diff {0} script stack.  {1} Errors:"); if (ScriptStackDiffResults.IsValid() == false) { EmitterMergeResults.ErrorMessages.Add(FText::Format(ScriptStackDiffInvalidFormat, ScriptName, ScriptStackDiffResults.GetErrorMessages().Num())); for (const FText& ErrorMessage : ScriptStackDiffResults.GetErrorMessages()) { EmitterMergeResults.ErrorMessages.Add(ErrorMessage); } } };
1599       Вызывает ReportScriptStackDiffErrors(MergeResults, DiffResults.EmitterSpawnDiffResults, LOCTEXT("EmitterSpawnScriptName", "Emitter Spawn"))
1600       Вызывает ReportScriptStackDiffErrors(MergeResults, DiffResults.EmitterUpdateDiffResults, LOCTEXT("EmitterUpdateScriptName", "Emitter Update"))
1601       Вызывает ReportScriptStackDiffErrors(MergeResults, DiffResults.ParticleSpawnDiffResults, LOCTEXT("ParticleSpawnScriptName", "Particle Spawn"))
1602       Вызывает ReportScriptStackDiffErrors(MergeResults, DiffResults.ParticleUpdateDiffResults, LOCTEXT("ParticleUpdateScriptName", "Particle Update"))
1604       Перебор — for (const FNiagaraModifiedEventHandlerDiffResults& EventHandlerDiffResults : DiffResults.ModifiedEventHandlers)
1606         Объявляет — FText EventHandlerName = FText::Format(LOCTEXT("EventHandlerScriptNameFormat", "Event Handler - {0}"), FText::FromName(EventHandlerDiffResults.BaseAdapter->GetEventScriptProperties()->SourceEventName));
1607         Вызывает ReportScriptStackDiffErrors(MergeResults, EventHandlerDiffResults.ScriptDiffResults, EventHandlerName)
1610     Иначе
1610       Если (State == EmitterMergeState::CopyProperties)
1612         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EmitterMergeState::CopyProperties)
1614         Объявляет — UNiagaraEmitter* MergedInstance = Parent.Emitter->DuplicateWithoutMerging(GetTransientPackage());
1615         Вызывает MergedInstance->DisableVersioning(Parent.Version)
1616         Объявляет — FVersionedNiagaraEmitter VersionedMergedInstance = FVersionedNiagaraEmitter(MergedInstance, Parent.Version);
1617         Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> MergedInstanceAdapter = MakeShared<FNiagaraEmitterMergeAdapter>(VersionedMergedInstance);
1622         Объявляет — FNiagaraEmitterDiffResults VersionChangeDiffResults = DiffEmitters(Parent, Instance);
1623         Если (VersionChangeDiffResults.HasVersionChanges())
1626           Вызывает UpdateModuleVersions(Instance, VersionChangeDiffResults)
1629           Объявляет — UNiagaraEmitter* ParentAtLastMergeCopy = Cast<UNiagaraEmitter>(StaticDuplicateObject(FirstEmitterToDiffAgainst.Emitter, GetTransientPackage()));
1630           Вызывает ParentAtLastMergeCopy->ClearFlags(RF_Standalone | RF_Public)
1631           Объявляет — FVersionedNiagaraEmitter VersionedParentCopy = FVersionedNiagaraEmitter(ParentAtLastMergeCopy, FirstEmitterToDiffAgainst.Version);
1632           Объявляет — FNiagaraEmitterDiffResults ParentsDiffResults = DiffEmitters(Parent, VersionedParentCopy);
1633           Вызывает UpdateModuleVersions(VersionedParentCopy, ParentsDiffResults)
1636           Записывает в DiffResults значение DiffEmitters(VersionedParentCopy, Instance)
1637           Вызывает ensureMsgf(DiffResults.HasVersionChanges() == false, TEXT("Emitter still has pending version changes after merge! Asset %s"), *Instance.Emitter->GetPathName())
1640         Объявляет — TMap<FGuid, UNiagaraNodeFunctionCall*> ParentFunctionIdToNodeMap;
1641         Объявляет — TMap<FGuid, UNiagaraNodeFunctionCall*> LastMergedParentFunctionIdToNodeMap;
1642         Объявляет — TMap<FGuid, UNiagaraNodeFunctionCall*> InstanceFunctionIdToNodeMap;
1644         Объявляет — auto PopulateIdToNodeMap = [](TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter, TMap<FGuid, UNiagaraNodeFunctionCall*>& Map) { TArray<UNiagaraNodeFunctionCall*> EmitterFunctionCalls; EmitterAdapter->GatherFunctionCallNodes(EmitterFunctionCalls); for (UNiagaraNodeFunctionCall* EmitterFunctionCall : EmitterFunctionCalls) { Map.Add(EmitterFunctionCall->NodeGuid, EmitterFunctionCall); } };
1656         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk1)
1657         Вызывает PopulateIdToNodeMap(MakeShared<FNiagaraEmitterMergeAdapter>(Parent), ParentFunctionIdToNodeMap)
1658         Вызывает PopulateIdToNodeMap(DiffResults.BaseEmitterAdapter.ToSharedRef(), LastMergedParentFunctionIdToNodeMap)
1659         Вызывает PopulateIdToNodeMap(DiffResults.OtherEmitterAdapter.ToSharedRef(), InstanceFunctionIdToNodeMap)
1662         Объявляет — TMap<FGuid, FGuid> FunctionIdToForcedChangeId;
1664         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk2)
1665         Вызывает GetForcedChangeIds(ParentFunctionIdToNodeMap, LastMergedParentFunctionIdToNodeMap, InstanceFunctionIdToNodeMap, FunctionIdToForcedChangeId)
1668         Объявляет — FVersionedNiagaraEmitterData* MergedEmitterData = VersionedMergedInstance.GetEmitterData();
1669         Вызывает MergedEmitterData->ParentScratchPads->AppendScripts(MergedEmitterData->ScratchPads)
1670         Вызывает CopyInstanceScratchPadScripts(VersionedMergedInstance, Instance.GetEmitterData())
1671         Объявляет — TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter = MakeShared<FNiagaraScratchPadMergeAdapter>(VersionedMergedInstance, Instance, Parent);
1673         Записывает в MergeResults.MergeResult значение EMergeEmitterResult::SucceededDifferencesApplied
1674         Объявляет — FApplyDiffResults EmitterSpawnResults = ApplyScriptStackDiff(MergedInstanceAdapter, MergedInstanceAdapter->GetEmitterSpawnStack().ToSharedRef(), ScratchPadAdapter, DiffResults.EmitterSpawnDiffResults, bNoParentAtLastMerge);
1675         Если (EmitterSpawnResults.bSucceeded == false)
1677           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1679         Обновляет MergeResults.bModifiedGraph операцией |= с EmitterSpawnResults.bModifiedGraph
1680         Вызывает MergeResults.ErrorMessages.Append(EmitterSpawnResults.ErrorMessages)
1682         Объявляет — FApplyDiffResults EmitterUpdateResults = ApplyScriptStackDiff(MergedInstanceAdapter, MergedInstanceAdapter->GetEmitterUpdateStack().ToSharedRef(), ScratchPadAdapter, DiffResults.EmitterUpdateDiffResults, bNoParentAtLastMerge);
1683         Если (EmitterUpdateResults.bSucceeded == false)
1685           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1687         Обновляет MergeResults.bModifiedGraph операцией |= с EmitterUpdateResults.bModifiedGraph
1688         Вызывает MergeResults.ErrorMessages.Append(EmitterUpdateResults.ErrorMessages)
1690         Объявляет — FApplyDiffResults ParticleSpawnResults = ApplyScriptStackDiff(MergedInstanceAdapter, MergedInstanceAdapter->GetParticleSpawnStack().ToSharedRef(), ScratchPadAdapter, DiffResults.ParticleSpawnDiffResults, bNoParentAtLastMerge);
1691         Если (ParticleSpawnResults.bSucceeded == false)
1693           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1695         Обновляет MergeResults.bModifiedGraph операцией |= с ParticleSpawnResults.bModifiedGraph
1696         Вызывает MergeResults.ErrorMessages.Append(ParticleSpawnResults.ErrorMessages)
1698         Объявляет — FApplyDiffResults ParticleUpdateResults = ApplyScriptStackDiff(MergedInstanceAdapter, MergedInstanceAdapter->GetParticleUpdateStack().ToSharedRef(), ScratchPadAdapter, DiffResults.ParticleUpdateDiffResults, bNoParentAtLastMerge);
1699         Если (ParticleUpdateResults.bSucceeded == false)
1701           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1703         Обновляет MergeResults.bModifiedGraph операцией |= с ParticleUpdateResults.bModifiedGraph
1704         Вызывает MergeResults.ErrorMessages.Append(ParticleUpdateResults.ErrorMessages)
1706         Объявляет — FApplyDiffResults EventHandlerResults = ApplyEventHandlerDiff(MergedInstanceAdapter, ScratchPadAdapter, DiffResults, bNoParentAtLastMerge);
1707         Если (EventHandlerResults.bSucceeded == false)
1709           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1711         Обновляет MergeResults.bModifiedGraph операцией |= с EventHandlerResults.bModifiedGraph
1712         Вызывает MergeResults.ErrorMessages.Append(EventHandlerResults.ErrorMessages)
1714         Объявляет — FApplyDiffResults SimulationStageResults = ApplySimulationStageDiff(MergedInstanceAdapter, ScratchPadAdapter, DiffResults, bNoParentAtLastMerge);
1715         Если (SimulationStageResults.bSucceeded == false)
1717           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1719         Обновляет MergeResults.bModifiedGraph операцией |= с SimulationStageResults.bModifiedGraph
1720         Вызывает MergeResults.ErrorMessages.Append(SimulationStageResults.ErrorMessages)
1722         Объявляет — FApplyDiffResults RendererResults = ApplyRendererDiff(VersionedMergedInstance, DiffResults, bNoParentAtLastMerge);
1723         Если (RendererResults.bSucceeded == false)
1725           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1727         Обновляет MergeResults.bModifiedGraph операцией |= с RendererResults.bModifiedGraph
1728         Вызывает MergeResults.ErrorMessages.Append(RendererResults.ErrorMessages)
1730         Объявляет — FApplyDiffResults InputSummaryResults = ApplyEmitterSummaryDiff(VersionedMergedInstance, DiffResults);
1731         Если (InputSummaryResults.bSucceeded == false)
1733           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1735         Обновляет MergeResults.bModifiedGraph операцией |= с InputSummaryResults.bModifiedGraph
1736         Вызывает MergeResults.ErrorMessages.Append(InputSummaryResults.ErrorMessages)
1738         Вызывает CopyPropertiesToBase(VersionedMergedInstance.GetEmitterData(), Instance.GetEmitterData(), DiffResults.DifferentEmitterProperties)
1741         Если (FVersionedNiagaraEmitterData* MergedDataForUsageSync = VersionedMergedInstance.GetEmitterData())
1743           Если (UNiagaraScript* MergedSpawnScript = MergedDataForUsageSync->SpawnScriptProps.Script)
1745             Объявляет — const ENiagaraScriptUsage RequiredUsage = MergedDataForUsageSync->UsesInterpolatedSpawning() ? ENiagaraScriptUsage::ParticleSpawnScriptInterpolated : ENiagaraScriptUsage::ParticleSpawnScript;
1746             Если (MergedSpawnScript->GetUsage() != RequiredUsage)
1748               Вызывает MergedSpawnScript->Modify()
1749               Вызывает MergedSpawnScript->SetUsage(RequiredUsage)
1750               Если (MergedDataForUsageSync->GraphSource)
1752                 Вызывает MergedDataForUsageSync->GraphSource->MarkNotSynchronized(TEXT("Resync SpawnScript Usage with InterpolatedSpawnMode after merge"))
1758         Объявляет — FApplyDiffResults StackEntryDisplayNameDiffs = ApplyStackEntryDisplayNameDiffs(VersionedMergedInstance, DiffResults);
1759         Если (StackEntryDisplayNameDiffs.bSucceeded == false)
1761           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1763         Обновляет MergeResults.bModifiedGraph операцией |= с StackEntryDisplayNameDiffs.bModifiedGraph
1764         Вызывает MergeResults.ErrorMessages.Append(StackEntryDisplayNameDiffs.ErrorMessages)
1766         Объявляет — FApplyDiffResults StackNotesDiffs = ApplyStackNoteDiffs(VersionedMergedInstance, DiffResults);
1767         Если (StackNotesDiffs.bSucceeded == false)
1769           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1771         Обновляет MergeResults.bModifiedGraph операцией |= с StackNotesDiffs.bModifiedGraph
1772         Вызывает MergeResults.ErrorMessages.Append(StackNotesDiffs.ErrorMessages)
1774         Ветка препроцессора — #if 0
1775           Вызывает UE_LOGF(LogNiagaraEditor, Log, "A")
1779           Объявляет — UNiagaraScript* UpdateScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleUpdateScript, FGuid());
1780           Объявляет — UNiagaraScript* SpawnScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleSpawnScript, FGuid());
1781           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn Parameters")
1782           Вызывает SpawnScript->GetVMExecutableData().Parameters.DumpParameters()
1783           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn RI Parameters")
1784           Вызывает SpawnScript->RapidIterationParameters.DumpParameters()
1785           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update Parameters")
1786           Вызывает UpdateScript->GetVMExecutableData().Parameters.DumpParameters()
1787           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update RI Parameters")
1788           Вызывает UpdateScript->RapidIterationParameters.DumpParameters()
1792         Объявляет — FApplyDiffResults ChangeIdResults = ForceInstanceChangeIds(MergedInstanceAdapter, Instance, FunctionIdToForcedChangeId);
1793         Если (ChangeIdResults.bSucceeded == false)
1795           Записывает в MergeResults.MergeResult значение EMergeEmitterResult::FailedToMerge
1797         Обновляет MergeResults.bModifiedGraph операцией |= с ChangeIdResults.bModifiedGraph
1798         Вызывает MergeResults.ErrorMessages.Append(ChangeIdResults.ErrorMessages)
1800         Ветка препроцессора — #if 0
1801           Вызывает UE_LOGF(LogNiagaraEditor, Log, "B")
1805           Объявляет — UNiagaraScript* UpdateScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleUpdateScript, FGuid());
1806           Объявляет — UNiagaraScript* SpawnScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleSpawnScript, FGuid());
1807           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn Parameters")
1808           Вызывает SpawnScript->GetVMExecutableData().Parameters.DumpParameters()
1809           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn RI Parameters")
1810           Вызывает SpawnScript->RapidIterationParameters.DumpParameters()
1811           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update Parameters")
1812           Вызывает UpdateScript->GetVMExecutableData().Parameters.DumpParameters()
1813           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update RI Parameters")
1814           Вызывает UpdateScript->RapidIterationParameters.DumpParameters()
1818         Вызывает FNiagaraStackGraphUtilities::CleanUpStaleRapidIterationParameters(VersionedMergedInstance)
1820         Ветка препроцессора — #if 0
1821           Вызывает UE_LOGF(LogNiagaraEditor, Log, "C")
1825           Объявляет — UNiagaraScript* UpdateScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleUpdateScript, FGuid());
1826           Объявляет — UNiagaraScript* SpawnScript = MergedInstance->GetScript(ENiagaraScriptUsage::ParticleSpawnScript, FGuid());
1827           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn Parameters")
1828           Вызывает SpawnScript->GetVMExecutableData().Parameters.DumpParameters()
1829           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Spawn RI Parameters")
1830           Вызывает SpawnScript->RapidIterationParameters.DumpParameters()
1831           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update Parameters")
1832           Вызывает UpdateScript->GetVMExecutableData().Parameters.DumpParameters()
1833           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Update RI Parameters")
1834           Вызывает UpdateScript->RapidIterationParameters.DumpParameters()
1837         Если (MergeResults.MergeResult == EMergeEmitterResult::SucceededDifferencesApplied)
1839           Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(MergedEmitterData->GraphSource);
1840           Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*ScriptSource->NodeGraph)
1841           Записывает в MergeResults.MergedInstance значение MergedInstance
1844         Объявляет — TMap<FGuid, FGuid> FinalChangeIds;
1845         Вызывает FNiagaraEditorUtilities::GatherChangeIds(*MergedInstance, FinalChangeIds, TEXT("Final"))
1847       Иначе
1849         Вызывает checkf(false, TEXT("Unknown merge state!"))
1852 Если (MergeResults.MergeResult != INiagaraMergeManager::EMergeEmitterResult::SucceededNoDifferences && MergeResults.MergeResult != INiagaraMergeManager::EMergeEmitterResult::SucceededDifferencesApplied)
1854   Объявляет — TArray<FText> Errors;
1855   Вызывает Errors.Add(FText::Format(LOCTEXT("MergeFailedFormat", "Failed to merge changes from parent emitter {0}"), FText::FromString(Parent.Emitter->GetName())))
1856   Вызывает Errors.Append(MergeResults.ErrorMessages)
1858   Объявляет — UNiagaraMessageDataText* Message = NewObject<UNiagaraMessageDataText>(GetTransientPackage());
1859   Вызывает Message->Init( FText::Join(FText::FromString("\n"), Errors), LOCTEXT("MergeFailedFormatShort", "Failed to merge changes from parent emitter"), ENiagaraMessageSeverity::Error, "Emitter Merge")
1863   Вызывает Message->SetAllowDismissal(false)
1864   Записывает в MergeResults.MergeNiagaraMessage значение Message
1867 Возвращает MergeResults
```

<a id="sym-386445"></a>

## FNiagaraScriptMergeManager::MergeEmitter::__anon9414669c0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1587 · function

```
FNiagaraScriptMergeManager::MergeEmitter::__anon9414669c0702(FMergeEmitterResults& EmitterMergeResults, const FNiagaraScriptStackDiffResults& ScriptStackDiffResults, FText ScriptName)
```

Лямбда AST · строки 1587–1597

```
1586 Захват лямбды — []
1588 Объявляет — FText ScriptStackDiffInvalidFormat = LOCTEXT("ScriptStackDiffInvalidFormat", "Failed to diff {0} script stack.  {1} Errors:");
1589 Если (ScriptStackDiffResults.IsValid() == false)
1591   Вызывает EmitterMergeResults.ErrorMessages.Add(FText::Format(ScriptStackDiffInvalidFormat, ScriptName, ScriptStackDiffResults.GetErrorMessages().Num()))
1592   Перебор — for (const FText& ErrorMessage : ScriptStackDiffResults.GetErrorMessages())
1594     Вызывает EmitterMergeResults.ErrorMessages.Add(ErrorMessage)
```

<a id="sym-386446"></a>

## FNiagaraScriptMergeManager::MergeEmitter::__anon9414669c0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1645 · function

```
FNiagaraScriptMergeManager::MergeEmitter::__anon9414669c0802(TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter, TMap<FGuid, UNiagaraNodeFunctionCall*>& Map)
```

Лямбда AST · строки 1645–1652

```
1644 Захват лямбды — []
1646 Объявляет — TArray<UNiagaraNodeFunctionCall*> EmitterFunctionCalls;
1647 Вызывает EmitterAdapter->GatherFunctionCallNodes(EmitterFunctionCalls)
1648 Перебор — for (UNiagaraNodeFunctionCall* EmitterFunctionCall : EmitterFunctionCalls)
1650   Вызывает Map.Add(EmitterFunctionCall->NodeGuid, EmitterFunctionCall)
```

<a id="sym-386447"></a>

## FNiagaraScriptMergeManager::IsMergeableScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1870 · function

```
bool FNiagaraScriptMergeManager::IsMergeableScriptUsage(ENiagaraScriptUsage ScriptUsage) const
```

AST · строки 1870–1878

```
1872 Возвращает ScriptUsage == ENiagaraScriptUsage::EmitterSpawnScript || ScriptUsage == ENiagaraScriptUsage::EmitterUpdateScript || ScriptUsage == ENiagaraScriptUsage::ParticleSpawnScript || ScriptUsage == ENiagaraScriptUsage::ParticleUpdateScript || ScriptUsage == ENiagaraScriptUsage::ParticleEventScript || ScriptUsage == ENiagaraScriptUsage::ParticleSimulationStageScript
```

<a id="sym-386448"></a>

## FNiagaraScriptMergeManager::HasBaseModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1880 · function

```
bool FNiagaraScriptMergeManager::HasBaseModule(const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId)
```

AST · строки 1880–1885

```
1882 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
1883 Объявляет — TSharedPtr<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter = BaseEmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId);
1884 Возвращает BaseScriptStackAdapter.IsValid() && BaseScriptStackAdapter->GetModuleFunctionById(ModuleId).IsValid()
```

<a id="sym-386449"></a>

## FNiagaraScriptMergeManager::FindBaseModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1887 · function

```
bool FNiagaraScriptMergeManager::FindBaseModule(const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,class UNiagaraScript * & OutActualScript,FGuid & OutScriptVersionGuid,FVersionedNiagaraEmitter & OutBaseEmitter)
```

AST · строки 1887–1952

```
1890 Записывает в OutScriptVersionGuid значение FGuid()
1891 Записывает в OutActualScript значение nullptr
1892 Записывает в OutBaseEmitter значение FVersionedNiagaraEmitter()
1894 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
1895 Объявляет — TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadMergeAdapter = GetScratchPadMergeAdapterUsingCache(BaseEmitter);
1896 Объявляет — TSharedPtr<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter = BaseEmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId);
1897 Если (BaseScriptStackAdapter.IsValid())
1899   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> AdapterFound = BaseScriptStackAdapter->GetModuleFunctionById(ModuleId);
1900   Если (AdapterFound.IsValid())
1902     Объявляет — UNiagaraNodeFunctionCall* CallNode = AdapterFound->GetFunctionCallNode();
1903     Если (CallNode)
1905       Объявляет — UNiagaraScript* Script = CallNode->FunctionScript;
1906       Если (Script)
1908         Объявляет — int32 IndexToMatch = INDEX_NONE;
1909         Объявляет — bool bParents = false;
1910         Объявляет — FVersionedNiagaraEmitterData* EmitterData = BaseEmitter.Emitter->GetEmitterData(BaseEmitter.Version);
1911         Если (EmitterData)
1913           Если (EmitterData->ScratchPads)
1915             Записывает в IndexToMatch значение EmitterData->ScratchPads->FindIndexForScript(Script)
1917           Если (INDEX_NONE == IndexToMatch && EmitterData->ParentScratchPads)
1919             Записывает в IndexToMatch значение EmitterData->ParentScratchPads->FindIndexForScript(Script)
1920             Записывает в bParents значение true
1924         Если (bParents && IndexToMatch != INDEX_NONE)
1926           Объявляет — TArray< FNiagaraScratchPadMergeAdapter::FMergeRecord > MergeRecordsInOrder = ScratchPadMergeAdapter->GetMergedEmitterRecords();
1927           Если (MergeRecordsInOrder.IsValidIndex(IndexToMatch))
1929             Записывает в OutScriptVersionGuid значение MergeRecordsInOrder[IndexToMatch].OriginalScriptVersion
1930             Записывает в OutActualScript значение MergeRecordsInOrder[IndexToMatch].OriginalScript
1931             Записывает в OutBaseEmitter значение MergeRecordsInOrder[IndexToMatch].OriginalEmitter
1932             Возвращает true
1936         Иначе
1936           Если (!bParents && IndexToMatch != INDEX_NONE)
1938             Записывает в OutScriptVersionGuid значение CallNode->SelectedScriptVersion
1939             Записывает в OutActualScript значение Script
1940             Записывает в OutBaseEmitter значение BaseEmitter
1941             Возвращает true
1946       Возвращает false
1951 Возвращает false
```

<a id="sym-386450"></a>

## FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1954 · function

```
bool FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,FNiagaraVariableBase Variable)
```

AST · строки 1954–1992

```
1956 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptMergeManager_IsModuleInputDifferentFromBase)
1958 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(Emitter);
1959 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
1961 Объявляет — TSharedRef<FNiagaraScriptStackMergeAdapter> ScriptStackAdapter = EmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId).ToSharedRef();
1962 Объявляет — TSharedPtr<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter = BaseEmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId);
1964 Если (BaseScriptStackAdapter.IsValid() == false)
1966   Возвращает false
1969 Объявляет — FNiagaraScriptStackDiffResults ScriptStackDiffResults;
1970 Вызывает DiffScriptStacks(BaseScriptStackAdapter.ToSharedRef(), ScriptStackAdapter, ScriptStackDiffResults)
1972 Если (ScriptStackDiffResults.IsValid() == false)
1974   Возвращает true
1977 Если (ScriptStackDiffResults.IsEmpty())
1979   Возвращает false
1982 Объявляет — auto FindInputOverrideByInputName = [=](TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride) { FNiagaraVariableBase CandidateVariable(InputOverride->GetType(), FName(InputOverride->GetInputName())); return InputOverride->GetOwningFunctionCall()->NodeGuid == ModuleId && CandidateVariable == Variable; };
1988 Возвращает ScriptStackDiffResults.RemovedBaseInputOverrides.FindByPredicate(FindInputOverrideByInputName) != nullptr || ScriptStackDiffResults.AddedOtherInputOverrides.FindByPredicate(FindInputOverrideByInputName) != nullptr || ScriptStackDiffResults.ModifiedOtherInputOverrides.FindByPredicate(FindInputOverrideByInputName) != nullptr
```

<a id="sym-386451"></a>

## FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase::__anon9414669c0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1983 · function

```
FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase::__anon9414669c0902(TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride)
```

Лямбда AST · строки 1983–1986

```
1982 Захват лямбды — [=]
1984 Объявляет — FNiagaraVariableBase CandidateVariable(InputOverride->GetType(), FName(InputOverride->GetInputName()));
1985 Возвращает InputOverride->GetOwningFunctionCall()->NodeGuid == ModuleId && CandidateVariable == Variable
```

<a id="sym-386452"></a>

## FNiagaraScriptMergeManager::DoesSummaryItemExistInBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 1994 · function

```
bool FNiagaraScriptMergeManager::DoesSummaryItemExistInBase(const FVersionedNiagaraEmitter & Emitter,FHierarchyElementIdentity Identity)
```

AST · строки 1994–2006

```
1996 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptMergeManager_DoesSummaryItemExistInBase)
1998 Объявляет — FVersionedNiagaraEmitter BaseEmitter = Emitter.GetEmitterData()->GetParent();
1999 Если (BaseEmitter.GetEmitterData() != nullptr)
2001   Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2002   Возвращает BaseEmitterAdapter->GetEditorData()->GetSummaryRoot()->FindChildWithIdentity(Identity, true) != nullptr
2005 Возвращает false
```

<a id="sym-386453"></a>

## FNiagaraScriptMergeManager::ResetModuleInputToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2008 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ResetModuleInputToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & VersionedBaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,FString InputName)
```

AST · строки 2008–2066

```
2010 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(VersionedEmitter);
2011 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(VersionedBaseEmitter);
2012 Объявляет — TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadMergeAdapter = GetScratchPadMergeAdapterUsingCache(VersionedEmitter);
2015 Объявляет — FNiagaraScriptStackDiffResults ResetDiffResults;
2016 Вызывает DiffScriptStacks(EmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId).ToSharedRef(), BaseEmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId).ToSharedRef(), ResetDiffResults)
2018 Объявляет — FText EmitterPath = FText::FromString(VersionedEmitter.Emitter->GetPathName());
2019 Если (ResetDiffResults.IsValid() == false)
2021   Объявляет — FApplyDiffResults Results;
2022   Записывает в Results.bSucceeded значение false
2023   Записывает в Results.bModifiedGraph значение false
2024   Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("ResetFailedBecauseOfDiffMessage", "Failed to reset input back to it's base value.  It couldn't be diffed successfully.  Emitter: {0}  Input:{1}"), EmitterPath, FText::FromString(InputName)))
2026   Возвращает Results
2029 Если (ResetDiffResults.IsEmpty())
2031   Объявляет — FApplyDiffResults Results;
2032   Записывает в Results.bSucceeded значение false
2033   Записывает в Results.bModifiedGraph значение false
2034   Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("ResetFailedBecauseOfEmptyDiffMessage", "Failed to reset input back to it's base value.  It wasn't different from the base.  Emitter: {0}  Input:{1}"), EmitterPath, FText::FromString(InputName)))
2036   Возвращает Results
2039 Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
2040 Объявляет — FVersionedNiagaraEmitterData* BaseEmitterData = VersionedBaseEmitter.GetEmitterData();
2041 Если (EmitterData->ParentScratchPads->Scripts.Num() != (BaseEmitterData->ParentScratchPads->Scripts.Num() + BaseEmitterData->ScratchPads->Scripts.Num()))
2043   Объявляет — FApplyDiffResults Results;
2044   Записывает в Results.bSucceeded значение false
2045   Записывает в Results.bModifiedGraph значение false
2046   Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("ResetFailedBecauseOfScratchPadScripts", "Failed to reset input back to it's base value.  Its scratch pad scripts were out of sync.  Emitter: {0}  Input:{1}"), EmitterPath, FText::FromString(InputName)))
2048   Возвращает Results
2052 Вызывает ResetDiffResults.RemovedBaseModules.Empty()
2053 Вызывает ResetDiffResults.AddedOtherModules.Empty()
2055 Объявляет — auto FindUnrelatedInputOverrides = [=](TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride) { return InputOverride->GetOwningFunctionCall()->NodeGuid != ModuleId || InputOverride->GetInputName() != InputName; };
2060 Вызывает ResetDiffResults.RemovedBaseInputOverrides.RemoveAll(FindUnrelatedInputOverrides)
2061 Вызывает ResetDiffResults.AddedOtherInputOverrides.RemoveAll(FindUnrelatedInputOverrides)
2062 Вызывает ResetDiffResults.ModifiedBaseInputOverrides.RemoveAll(FindUnrelatedInputOverrides)
2063 Вызывает ResetDiffResults.ModifiedOtherInputOverrides.RemoveAll(FindUnrelatedInputOverrides)
2065 Возвращает ApplyScriptStackDiff(EmitterAdapter, EmitterAdapter->GetScriptStack(ScriptUsage, ScriptUsageId).ToSharedRef(), ScratchPadMergeAdapter, ResetDiffResults, false)
```

<a id="sym-386454"></a>

## FNiagaraScriptMergeManager::ResetModuleInputToBase::__anon9414669c0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2056 · function

```
FNiagaraScriptMergeManager::ResetModuleInputToBase::__anon9414669c0a02(TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride)
```

Лямбда AST · строки 2056–2058

```
2055 Захват лямбды — [=]
2057 Возвращает InputOverride->GetOwningFunctionCall()->NodeGuid != ModuleId || InputOverride->GetInputName() != InputName
```

<a id="sym-386455"></a>

## FNiagaraScriptMergeManager::HasBaseEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2068 · function

```
bool FNiagaraScriptMergeManager::HasBaseEventHandler(const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

AST · строки 2068–2072

```
2070 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2071 Возвращает BaseEmitterAdapter->GetEventHandler(EventScriptUsageId).IsValid()
```

<a id="sym-386456"></a>

## FNiagaraScriptMergeManager::IsEventHandlerPropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2074 · function

```
bool FNiagaraScriptMergeManager::IsEventHandlerPropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

AST · строки 2074–2090

```
2076 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(Emitter);
2077 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2079 Объявляет — TSharedPtr<FNiagaraEventHandlerMergeAdapter> EventHandlerAdapter = EmitterAdapter->GetEventHandler(EventScriptUsageId);
2080 Объявляет — TSharedPtr<FNiagaraEventHandlerMergeAdapter> BaseEventHandlerAdapter = BaseEmitterAdapter->GetEventHandler(EventScriptUsageId);
2082 Если (EventHandlerAdapter->GetEditableEventScriptProperties() == nullptr || BaseEventHandlerAdapter->GetEventScriptProperties() == nullptr)
2084   Возвращает true
2087 Объявляет — TArray<FProperty*> DifferentProperties;
2088 Вызывает DiffEditableProperties(BaseEventHandlerAdapter->GetEventScriptProperties(), EventHandlerAdapter->GetEventScriptProperties(), *FNiagaraEventScriptProperties::StaticStruct(), DifferentProperties)
2089 Возвращает DifferentProperties.Num() > 0
```

<a id="sym-386457"></a>

## FNiagaraScriptMergeManager::ResetEventHandlerPropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2092 · function

```
void FNiagaraScriptMergeManager::ResetEventHandlerPropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

AST · строки 2092–2110

```
2094 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(VersionedEmitter);
2095 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2097 Объявляет — TSharedPtr<FNiagaraEventHandlerMergeAdapter> EventHandlerAdapter = EmitterAdapter->GetEventHandler(EventScriptUsageId);
2098 Объявляет — TSharedPtr<FNiagaraEventHandlerMergeAdapter> BaseEventHandlerAdapter = BaseEmitterAdapter->GetEventHandler(EventScriptUsageId);
2100 Если (EventHandlerAdapter->GetEditableEventScriptProperties() == nullptr || BaseEventHandlerAdapter->GetEventScriptProperties() == nullptr)
2103   Завершает вызов без значения
2106 Объявляет — TArray<FProperty*> DifferentProperties;
2107 Вызывает DiffEditableProperties(BaseEventHandlerAdapter->GetEventScriptProperties(), EventHandlerAdapter->GetEventScriptProperties(), *FNiagaraEventScriptProperties::StaticStruct(), DifferentProperties)
2108 Вызывает CopyPropertiesToBase(EventHandlerAdapter->GetEditableEventScriptProperties(), BaseEventHandlerAdapter->GetEventScriptProperties(), DifferentProperties)
2109 Вызывает VersionedEmitter.Emitter->PostEditChange()
```

<a id="sym-386458"></a>

## FNiagaraScriptMergeManager::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2112 · function

```
bool FNiagaraScriptMergeManager::HasBaseSimulationStage(const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

AST · строки 2112–2116

```
2114 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2115 Возвращает BaseEmitterAdapter->GetSimulationStage(SimulationStageScriptUsageId).IsValid()
```

<a id="sym-386459"></a>

## FNiagaraScriptMergeManager::IsSimulationStagePropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2118 · function

```
bool FNiagaraScriptMergeManager::IsSimulationStagePropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

AST · строки 2118–2134

```
2120 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(Emitter);
2121 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2123 Объявляет — TSharedPtr<FNiagaraSimulationStageMergeAdapter> SimulationStageAdapter = EmitterAdapter->GetSimulationStage(SimulationStageScriptUsageId);
2124 Объявляет — TSharedPtr<FNiagaraSimulationStageMergeAdapter> BaseSimulationStageAdapter = BaseEmitterAdapter->GetSimulationStage(SimulationStageScriptUsageId);
2126 Если (SimulationStageAdapter->GetEditableSimulationStage() == nullptr || BaseSimulationStageAdapter->GetSimulationStage() == nullptr)
2128   Возвращает true
2131 Объявляет — TArray<FProperty*> DifferentProperties;
2132 Вызывает DiffEditableProperties(BaseSimulationStageAdapter->GetSimulationStage(), SimulationStageAdapter->GetSimulationStage(), *BaseSimulationStageAdapter->GetSimulationStage()->GetClass(), DifferentProperties)
2133 Возвращает DifferentProperties.Num() > 0
```

<a id="sym-386460"></a>

## FNiagaraScriptMergeManager::ResetSimulationStagePropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2136 · function

```
void FNiagaraScriptMergeManager::ResetSimulationStagePropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

AST · строки 2136–2154

```
2138 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(VersionedEmitter);
2139 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2141 Объявляет — TSharedPtr<FNiagaraSimulationStageMergeAdapter> SimulationStageAdapter = EmitterAdapter->GetSimulationStage(SimulationStageScriptUsageId);
2142 Объявляет — TSharedPtr<FNiagaraSimulationStageMergeAdapter> BaseSimulationStageAdapter = BaseEmitterAdapter->GetSimulationStage(SimulationStageScriptUsageId);
2144 Если (SimulationStageAdapter->GetEditableSimulationStage() == nullptr || BaseSimulationStageAdapter->GetSimulationStage() == nullptr)
2147   Завершает вызов без значения
2150 Объявляет — TArray<FProperty*> DifferentProperties;
2151 Вызывает DiffEditableProperties(BaseSimulationStageAdapter->GetSimulationStage(), SimulationStageAdapter->GetSimulationStage(), *BaseSimulationStageAdapter->GetSimulationStage()->GetClass(), DifferentProperties)
2152 Вызывает CopyPropertiesToBase(SimulationStageAdapter->GetEditableSimulationStage(), BaseSimulationStageAdapter->GetSimulationStage(), DifferentProperties)
2153 Вызывает VersionedEmitter.Emitter->PostEditChange()
```

<a id="sym-386461"></a>

## FNiagaraScriptMergeManager::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2156 · function

```
bool FNiagaraScriptMergeManager::HasBaseRenderer(const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

AST · строки 2156–2160

```
2158 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2159 Возвращает BaseEmitterAdapter->GetRenderer(RendererMergeId).IsValid()
```

<a id="sym-386462"></a>

## FNiagaraScriptMergeManager::IsRendererDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2162 · function

```
bool FNiagaraScriptMergeManager::IsRendererDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

AST · строки 2162–2182

```
2164 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(Emitter);
2165 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2167 Объявляет — FNiagaraEmitterDiffResults DiffResults;
2168 Вызывает DiffRenderers(BaseEmitterAdapter->GetRenderers(), EmitterAdapter->GetRenderers(), DiffResults)
2170 Если (DiffResults.IsValid() == false)
2172   Возвращает true
2175 Если (DiffResults.ModifiedOtherRenderers.Num() == 0)
2177   Возвращает false
2180 Объявляет — auto FindRendererByMergeId = [=](TSharedRef<FNiagaraRendererMergeAdapter> Renderer) { return Renderer->GetRenderer()->GetMergeId() == RendererMergeId; };
2181 Возвращает DiffResults.ModifiedOtherRenderers.FindByPredicate(FindRendererByMergeId) != nullptr
```

<a id="sym-386463"></a>

## FNiagaraScriptMergeManager::IsRendererDifferentFromBase::__anon9414669c0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2180 · function

```
FNiagaraScriptMergeManager::IsRendererDifferentFromBase::__anon9414669c0b02(TSharedRef<FNiagaraRendererMergeAdapter> Renderer)
```

Лямбда AST · строки 2180–2180

```
2180 Захват лямбды — [=]
2180 Возвращает Renderer->GetRenderer()->GetMergeId() == RendererMergeId
```

<a id="sym-386464"></a>

## FNiagaraScriptMergeManager::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2184 · function

```
void FNiagaraScriptMergeManager::ResetRendererToBase(FVersionedNiagaraEmitter Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

AST · строки 2184–2205

```
2186 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> EmitterAdapter = GetEmitterMergeAdapterUsingCache(Emitter);
2187 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = GetEmitterMergeAdapterUsingCache(BaseEmitter);
2190 Объявляет — FNiagaraEmitterDiffResults ResetDiffResults;
2191 Вызывает DiffRenderers(EmitterAdapter->GetRenderers(), BaseEmitterAdapter->GetRenderers(), ResetDiffResults)
2193 Объявляет — auto FindUnrelatedRenderers = [=](TSharedRef<FNiagaraRendererMergeAdapter> Renderer) { return Renderer->GetRenderer()->GetMergeId() != RendererMergeId; };
2199 Вызывает ResetDiffResults.RemovedBaseRenderers.Empty()
2200 Вызывает ResetDiffResults.AddedOtherRenderers.Empty()
2201 Вызывает ResetDiffResults.ModifiedBaseRenderers.RemoveAll(FindUnrelatedRenderers)
2202 Вызывает ResetDiffResults.ModifiedOtherRenderers.RemoveAll(FindUnrelatedRenderers)
2204 Вызывает ApplyRendererDiff(Emitter, ResetDiffResults, false)
```

<a id="sym-386465"></a>

## FNiagaraScriptMergeManager::ResetRendererToBase::__anon9414669c0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2194 · function

```
FNiagaraScriptMergeManager::ResetRendererToBase::__anon9414669c0c02(TSharedRef<FNiagaraRendererMergeAdapter> Renderer)
```

Лямбда AST · строки 2194–2196

```
2193 Захват лямбды — [=]
2195 Возвращает Renderer->GetRenderer()->GetMergeId() != RendererMergeId
```

<a id="sym-386466"></a>

## FNiagaraScriptMergeManager::IsEmitterEditablePropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2207 · function

```
bool FNiagaraScriptMergeManager::IsEmitterEditablePropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter)
```

AST · строки 2207–2212

```
2209 Объявляет — TArray<FProperty*> DifferentProperties;
2210 Вызывает DiffEditableProperties(BaseEmitter.GetEmitterData(), Emitter.GetEmitterData(), *FVersionedNiagaraEmitterData::StaticStruct(), DifferentProperties)
2211 Возвращает DifferentProperties.Num() > 0
```

<a id="sym-386467"></a>

## FNiagaraScriptMergeManager::ResetEmitterEditablePropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2214 · function

```
void FNiagaraScriptMergeManager::ResetEmitterEditablePropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter)
```

AST · строки 2214–2220

```
2216 Объявляет — TArray<FProperty*> DifferentProperties;
2217 Вызывает DiffEditableProperties(BaseEmitter.GetEmitterData(), VersionedEmitter.GetEmitterData(), *FVersionedNiagaraEmitterData::StaticStruct(), DifferentProperties)
2218 Вызывает CopyPropertiesToBase(VersionedEmitter.GetEmitterData(), BaseEmitter.GetEmitterData(), DifferentProperties)
2219 Вызывает VersionedEmitter.Emitter->PostEditChange()
```

<a id="sym-386468"></a>

## FNiagaraScriptMergeManager::DiffEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2222 · function

```
FNiagaraEmitterDiffResults FNiagaraScriptMergeManager::DiffEmitters(const FVersionedNiagaraEmitter & BaseEmitter,const FVersionedNiagaraEmitter & OtherEmitter) const
```

AST · строки 2222–2288

```
2224 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptMergeManager_DiffEmitters)
2226 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter = MakeShared<FNiagaraEmitterMergeAdapter>(BaseEmitter);
2227 Объявляет — TSharedRef<FNiagaraEmitterMergeAdapter> OtherEmitterAdapter = MakeShared<FNiagaraEmitterMergeAdapter>(OtherEmitter);
2229 Объявляет — FNiagaraEmitterDiffResults EmitterDiffResults;
2230 Если (BaseEmitterAdapter->GetEmitterSpawnStack().IsValid() && OtherEmitterAdapter->GetEmitterSpawnStack().IsValid())
2232   Вызывает DiffScriptStacks(BaseEmitterAdapter->GetEmitterSpawnStack().ToSharedRef(), OtherEmitterAdapter->GetEmitterSpawnStack().ToSharedRef(), EmitterDiffResults.EmitterSpawnDiffResults)
2234 Иначе
2236   Вызывает EmitterDiffResults.AddError(LOCTEXT("EmitterSpawnStacksInvalidMessage", "One of the emitter spawn script stacks was invalid."))
2239 Если (BaseEmitterAdapter->GetEmitterUpdateStack().IsValid() && OtherEmitterAdapter->GetEmitterUpdateStack().IsValid())
2241   Вызывает DiffScriptStacks(BaseEmitterAdapter->GetEmitterUpdateStack().ToSharedRef(), OtherEmitterAdapter->GetEmitterUpdateStack().ToSharedRef(), EmitterDiffResults.EmitterUpdateDiffResults)
2243 Иначе
2245   Вызывает EmitterDiffResults.AddError(LOCTEXT("EmitterUpdateStacksInvalidMessage", "One of the emitter update script stacks was invalid."))
2248 Если (BaseEmitterAdapter->GetParticleSpawnStack().IsValid() && OtherEmitterAdapter->GetParticleSpawnStack().IsValid())
2250   Вызывает DiffScriptStacks(BaseEmitterAdapter->GetParticleSpawnStack().ToSharedRef(), OtherEmitterAdapter->GetParticleSpawnStack().ToSharedRef(), EmitterDiffResults.ParticleSpawnDiffResults)
2252 Иначе
2254   Вызывает EmitterDiffResults.AddError(LOCTEXT("ParticleSpawnStacksInvalidMessage", "One of the particle spawn script stacks was invalid."))
2257 Если (BaseEmitterAdapter->GetParticleUpdateStack().IsValid() && OtherEmitterAdapter->GetParticleUpdateStack().IsValid())
2259   Вызывает DiffScriptStacks(BaseEmitterAdapter->GetParticleUpdateStack().ToSharedRef(), OtherEmitterAdapter->GetParticleUpdateStack().ToSharedRef(), EmitterDiffResults.ParticleUpdateDiffResults)
2261 Иначе
2263   Вызывает EmitterDiffResults.AddError(LOCTEXT("ParticleUpdateStacksInvalidMessage", "One of the particle update script stacks was invalid."))
2265 Объявляет — FVersionedNiagaraEmitterData* BaseEmitterData = BaseEmitter.GetEmitterData();
2266 Объявляет — FVersionedNiagaraEmitterData* OtherEmitterData = OtherEmitter.GetEmitterData();
2268 Вызывает DiffEventHandlers(BaseEmitterAdapter->GetEventHandlers(), OtherEmitterAdapter->GetEventHandlers(), EmitterDiffResults)
2269 Вызывает DiffSimulationStages(BaseEmitterAdapter->GetSimulationStages(), OtherEmitterAdapter->GetSimulationStages(), EmitterDiffResults)
2270 Вызывает DiffRenderers(BaseEmitterAdapter->GetRenderers(), OtherEmitterAdapter->GetRenderers(), EmitterDiffResults)
2271 Вызывает DiffEmitterSummary(BaseEmitterAdapter->GetEditorData(), OtherEmitterAdapter->GetEditorData(), EmitterDiffResults)
2272 Вызывает DiffEditableProperties(BaseEmitterData, OtherEmitterData, *FVersionedNiagaraEmitterData::StaticStruct(), EmitterDiffResults.DifferentEmitterProperties)
2273 Вызывает DiffStackEntryDisplayNames(BaseEmitterAdapter->GetEditorData(), OtherEmitterAdapter->GetEditorData(), EmitterDiffResults.ModifiedStackEntryDisplayNames)
2274 Вызывает DiffStackNotes(BaseEmitterAdapter->GetEditorData(), OtherEmitterAdapter->GetEditorData(), EmitterDiffResults)
2276 Объявляет — TArray<UNiagaraScript*> BaseScratchPadScripts;
2277 Вызывает BaseScratchPadScripts.Append(BaseEmitterData->ParentScratchPads->Scripts)
2278 Вызывает BaseScratchPadScripts.Append(BaseEmitterData->ScratchPads->Scripts)
2279 Объявляет — TArray<UNiagaraScript*> OtherScratchPadScripts;
2280 Вызывает OtherScratchPadScripts.Append(OtherEmitterData->ParentScratchPads->Scripts)
2281 Вызывает OtherScratchPadScripts.Append(OtherEmitterData->ScratchPads->Scripts)
2282 Вызывает DiffScratchPadScripts(BaseScratchPadScripts, OtherScratchPadScripts, EmitterDiffResults)
2284 Записывает в EmitterDiffResults.BaseEmitterAdapter значение BaseEmitterAdapter
2285 Записывает в EmitterDiffResults.OtherEmitterAdapter значение OtherEmitterAdapter
2287 Возвращает EmitterDiffResults
```

<a id="sym-386469"></a>

## FCommonValuePair::FCommonValuePair

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2293 · function

```
FCommonValuePair::FCommonValuePair(ValueType InBaseValue,ValueType InOtherValue)
```

AST · строки 2293–2297

```
2294 Инициализирует — : BaseValue(InBaseValue) , OtherValue(InOtherValue)
2296 Пустое тело функции.
```

<a id="sym-386470"></a>

## DiffLists

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2312 · function

```
FListDiffResults<ValueType> DiffLists(const TArray<ValueType> & BaseList,const TArray<ValueType> OtherList,KeyFromValueDelegate KeyFromValue)
```

AST · строки 2312–2350

```
2314 Объявляет — FListDiffResults<ValueType> DiffResults;
2316 Объявляет — TMap<KeyType, ValueType> BaseKeyToValueMap;
2317 Объявляет — TSet<KeyType> BaseKeys;
2318 Перебор — for (ValueType BaseValue : BaseList)
2320   Объявляет — KeyType BaseKey = KeyFromValue(BaseValue);
2321   Вызывает BaseKeyToValueMap.Add(BaseKey, BaseValue)
2322   Вызывает BaseKeys.Add(BaseKey)
2325 Объявляет — TMap<KeyType, ValueType> OtherKeyToValueMap;
2326 Объявляет — TSet<KeyType> OtherKeys;
2327 Перебор — for (ValueType OtherValue : OtherList)
2329   Объявляет — KeyType OtherKey = KeyFromValue(OtherValue);
2330   Вызывает OtherKeyToValueMap.Add(OtherKey, OtherValue)
2331   Вызывает OtherKeys.Add(OtherKey)
2334 Перебор — for (KeyType RemovedKey : BaseKeys.Difference(OtherKeys))
2336   Вызывает DiffResults.RemovedBaseValues.Add(BaseKeyToValueMap[RemovedKey])
2339 Перебор — for (KeyType AddedKey : OtherKeys.Difference(BaseKeys))
2341   Вызывает DiffResults.AddedOtherValues.Add(OtherKeyToValueMap[AddedKey])
2344 Перебор — for (KeyType CommonKey : BaseKeys.Intersect(OtherKeys))
2346   Вызывает DiffResults.CommonValuePairs.Add(FCommonValuePair<ValueType>(BaseKeyToValueMap[CommonKey], OtherKeyToValueMap[CommonKey]))
2349 Возвращает DiffResults
```

<a id="sym-386471"></a>

## FNiagaraScriptMergeManager::DiffEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2352 · function

```
void FNiagaraScriptMergeManager::DiffEventHandlers(const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> & BaseEventHandlers,const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> & OtherEventHandlers,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2352–2401

```
2354 Объявляет — FListDiffResults<TSharedRef<FNiagaraEventHandlerMergeAdapter>> EventHandlerListDiffResults = DiffLists<TSharedRef<FNiagaraEventHandlerMergeAdapter>, FGuid>( BaseEventHandlers, OtherEventHandlers, [](TSharedRef<FNiagaraEventHandlerMergeAdapter> EventHandler) { return EventHandler->GetUsageId(); });
2359 Вызывает DiffResults.RemovedBaseEventHandlers.Append(EventHandlerListDiffResults.RemovedBaseValues)
2360 Вызывает DiffResults.AddedOtherEventHandlers.Append(EventHandlerListDiffResults.AddedOtherValues)
2362 Перебор — for (const FCommonValuePair<TSharedRef<FNiagaraEventHandlerMergeAdapter>>& CommonValuePair : EventHandlerListDiffResults.CommonValuePairs)
2364   Если (CommonValuePair.BaseValue->GetEventScriptProperties() == nullptr || CommonValuePair.BaseValue->GetOutputNode() == nullptr)
2366     Вызывает DiffResults.AddError(FText::Format(LOCTEXT("InvalidBaseEventHandlerDiffFailedFormat", "Failed to diff event handlers, the base event handler was invalid.  Script Usage Id: {0}"), FText::FromString(CommonValuePair.BaseValue->GetUsageId().ToString())))
2369   Иначе
2369     Если (CommonValuePair.OtherValue->GetEventScriptProperties() == nullptr || CommonValuePair.OtherValue->GetOutputNode() == nullptr)
2371       Вызывает DiffResults.AddError(FText::Format(LOCTEXT("InvalidOtherEventHandlerDiffFailedFormat", "Failed to diff event handlers, the other event handler was invalid.  Script Usage Id: {0}"), FText::FromString(CommonValuePair.OtherValue->GetUsageId().ToString())))
2374     Иначе
2376       Объявляет — TArray<FProperty*> DifferentProperties;
2377       Вызывает DiffEditableProperties(CommonValuePair.BaseValue->GetEventScriptProperties(), CommonValuePair.OtherValue->GetEventScriptProperties(), *FNiagaraEventScriptProperties::StaticStruct(), DifferentProperties)
2379       Объявляет — FNiagaraScriptStackDiffResults EventHandlerScriptStackDiffResults;
2380       Вызывает DiffScriptStacks(CommonValuePair.BaseValue->GetEventStack().ToSharedRef(), CommonValuePair.OtherValue->GetEventStack().ToSharedRef(), EventHandlerScriptStackDiffResults)
2382       Если (DifferentProperties.Num() > 0 || EventHandlerScriptStackDiffResults.IsValid() == false || EventHandlerScriptStackDiffResults.IsEmpty() == false)
2384         Объявляет — FNiagaraModifiedEventHandlerDiffResults ModifiedEventHandlerResults;
2385         Записывает в ModifiedEventHandlerResults.BaseAdapter значение CommonValuePair.BaseValue
2386         Записывает в ModifiedEventHandlerResults.OtherAdapter значение CommonValuePair.OtherValue
2387         Вызывает ModifiedEventHandlerResults.ChangedProperties.Append(DifferentProperties)
2388         Записывает в ModifiedEventHandlerResults.ScriptDiffResults значение EventHandlerScriptStackDiffResults
2389         Вызывает DiffResults.ModifiedEventHandlers.Add(ModifiedEventHandlerResults)
2392       Если (EventHandlerScriptStackDiffResults.IsValid() == false)
2394         Перебор — for (const FText& EventHandlerScriptStackDiffErrorMessage : EventHandlerScriptStackDiffResults.GetErrorMessages())
2396           Вызывает DiffResults.AddError(EventHandlerScriptStackDiffErrorMessage)
```

<a id="sym-386472"></a>

## FNiagaraScriptMergeManager::DiffEventHandlers::__anon9414669c0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2357 · function

```
FNiagaraScriptMergeManager::DiffEventHandlers::__anon9414669c0d02(TSharedRef<FNiagaraEventHandlerMergeAdapter> EventHandler)
```

Лямбда AST · строки 2357–2357

```
2357 Захват лямбды — []
2357 Возвращает EventHandler->GetUsageId()
```

<a id="sym-386473"></a>

## FNiagaraScriptMergeManager::DiffSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2403 · function

```
void FNiagaraScriptMergeManager::DiffSimulationStages(const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> & BaseSimulationStages,const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> & OtherSimulationStages,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2403–2471

```
2405 Объявляет — FListDiffResults<TSharedRef<FNiagaraSimulationStageMergeAdapter>> SimulationStageListDiffResults = DiffLists<TSharedRef<FNiagaraSimulationStageMergeAdapter>, FGuid>( BaseSimulationStages, OtherSimulationStages, [](TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStage) { return SimulationStage->GetUsageId(); });
2411 Объявляет — auto OrderSimulationStageByIndex = [](TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStageA, TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStageB) { return SimulationStageA->GetSimulationStageIndex() < SimulationStageB->GetSimulationStageIndex(); };
2416 Вызывает SimulationStageListDiffResults.RemovedBaseValues.Sort(OrderSimulationStageByIndex)
2417 Вызывает SimulationStageListDiffResults.AddedOtherValues.Sort(OrderSimulationStageByIndex)
2419 Объявляет — auto OrderCommonSimulationStagePairByBaseIndex = []( const FCommonValuePair<TSharedRef<FNiagaraSimulationStageMergeAdapter>>& CommonValuesA, const FCommonValuePair<TSharedRef<FNiagaraSimulationStageMergeAdapter>>& CommonValuesB) { return CommonValuesA.BaseValue->GetSimulationStageIndex() < CommonValuesB.BaseValue->GetSimulationStageIndex(); };
2426 Вызывает SimulationStageListDiffResults.CommonValuePairs.Sort(OrderCommonSimulationStagePairByBaseIndex)
2429 Вызывает DiffResults.RemovedBaseSimulationStages.Append(SimulationStageListDiffResults.RemovedBaseValues)
2430 Вызывает DiffResults.AddedOtherSimulationStages.Append(SimulationStageListDiffResults.AddedOtherValues)
2432 Перебор — for (const FCommonValuePair<TSharedRef<FNiagaraSimulationStageMergeAdapter>>& CommonValuePair : SimulationStageListDiffResults.CommonValuePairs)
2434   Если (CommonValuePair.BaseValue->GetSimulationStage() == nullptr || CommonValuePair.BaseValue->GetOutputNode() == nullptr)
2436     Вызывает DiffResults.AddError(FText::Format(LOCTEXT("InvalidBaseSimulationStageDiffFailedFormat", "Failed to diff shader stages, the base shader stage was invalid.  Script Usage Id: {0}"), FText::FromString(CommonValuePair.BaseValue->GetUsageId().ToString())))
2439   Иначе
2439     Если (CommonValuePair.OtherValue->GetSimulationStage() == nullptr || CommonValuePair.OtherValue->GetOutputNode() == nullptr)
2441       Вызывает DiffResults.AddError(FText::Format(LOCTEXT("InvalidOtherSimulationStageDiffFailedFormat", "Failed to diff shader stage, the other shader stage was invalid.  Script Usage Id: {0}"), FText::FromString(CommonValuePair.OtherValue->GetUsageId().ToString())))
2444     Иначе
2446       Объявляет — TArray<FProperty*> DifferentProperties;
2447       Вызывает DiffEditableProperties(CommonValuePair.BaseValue->GetSimulationStage(), CommonValuePair.OtherValue->GetSimulationStage(), *CommonValuePair.BaseValue->GetSimulationStage()->GetClass(), DifferentProperties)
2449       Объявляет — FNiagaraScriptStackDiffResults SimulationStageScriptStackDiffResults;
2450       Вызывает DiffScriptStacks(CommonValuePair.BaseValue->GetSimulationStageStack().ToSharedRef(), CommonValuePair.OtherValue->GetSimulationStageStack().ToSharedRef(), SimulationStageScriptStackDiffResults)
2452       Если (DifferentProperties.Num() > 0 || SimulationStageScriptStackDiffResults.IsValid() == false || SimulationStageScriptStackDiffResults.IsEmpty() == false)
2454         Объявляет — FNiagaraModifiedSimulationStageDiffResults ModifiedSimulationStageResults;
2455         Записывает в ModifiedSimulationStageResults.BaseAdapter значение CommonValuePair.BaseValue
2456         Записывает в ModifiedSimulationStageResults.OtherAdapter значение CommonValuePair.OtherValue
2457         Вызывает ModifiedSimulationStageResults.ChangedProperties.Append(DifferentProperties)
2458         Записывает в ModifiedSimulationStageResults.ScriptDiffResults значение SimulationStageScriptStackDiffResults
2459         Вызывает DiffResults.ModifiedSimulationStages.Add(ModifiedSimulationStageResults)
2462       Если (SimulationStageScriptStackDiffResults.IsValid() == false)
2464         Перебор — for (const FText& SimulationStageScriptStackDiffErrorMessage : SimulationStageScriptStackDiffResults.GetErrorMessages())
2466           Вызывает DiffResults.AddError(SimulationStageScriptStackDiffErrorMessage)
```

<a id="sym-386474"></a>

## FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c0e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2408 · function

```
FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c0e02(TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStage)
```

Лямбда AST · строки 2408–2408

```
2408 Захват лямбды — []
2408 Возвращает SimulationStage->GetUsageId()
```

<a id="sym-386475"></a>

## FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c0f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2412 · function

```
FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c0f02(TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStageA, TSharedRef<FNiagaraSimulationStageMergeAdapter> SimulationStageB)
```

Лямбда AST · строки 2412–2414

```
2411 Захват лямбды — []
2413 Возвращает SimulationStageA->GetSimulationStageIndex() < SimulationStageB->GetSimulationStageIndex()
```

<a id="sym-386476"></a>

## FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c1002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2422 · function

```
FNiagaraScriptMergeManager::DiffSimulationStages::__anon9414669c1002( const FCommonValuePair<TSharedRef<FNiagaraSimulationStageMergeAdapter>>& CommonValuesA, const FCommonValuePair<TSharedRef<FNiagaraSimulationStageMergeAdapter>>& CommonValuesB)
```

Лямбда AST · строки 2422–2424

```
2419 Захват лямбды — []
2423 Возвращает CommonValuesA.BaseValue->GetSimulationStageIndex() < CommonValuesB.BaseValue->GetSimulationStageIndex()
```

<a id="sym-386477"></a>

## FNiagaraScriptMergeManager::DiffRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2473 · function

```
void FNiagaraScriptMergeManager::DiffRenderers(const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> & BaseRenderers,const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> & OtherRenderers,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2473–2491

```
2475 Объявляет — FListDiffResults<TSharedRef<FNiagaraRendererMergeAdapter>> RendererListDiffResults = DiffLists<TSharedRef<FNiagaraRendererMergeAdapter>, FGuid>( BaseRenderers, OtherRenderers, [](TSharedRef<FNiagaraRendererMergeAdapter> Renderer) { return Renderer->GetRenderer()->GetMergeId(); });
2480 Вызывает DiffResults.RemovedBaseRenderers.Append(RendererListDiffResults.RemovedBaseValues)
2481 Вызывает DiffResults.AddedOtherRenderers.Append(RendererListDiffResults.AddedOtherValues)
2483 Перебор — for (const FCommonValuePair<TSharedRef<FNiagaraRendererMergeAdapter>>& CommonValuePair : RendererListDiffResults.CommonValuePairs)
2485   Если (CommonValuePair.BaseValue->GetRenderer()->Equals(CommonValuePair.OtherValue->GetRenderer()) == false)
2487     Вызывает DiffResults.ModifiedBaseRenderers.Add(CommonValuePair.BaseValue)
2488     Вызывает DiffResults.ModifiedOtherRenderers.Add(CommonValuePair.OtherValue)
```

<a id="sym-386478"></a>

## FNiagaraScriptMergeManager::DiffRenderers::__anon9414669c1102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2478 · function

```
FNiagaraScriptMergeManager::DiffRenderers::__anon9414669c1102(TSharedRef<FNiagaraRendererMergeAdapter> Renderer)
```

Лямбда AST · строки 2478–2478

```
2478 Захват лямбды — []
2478 Возвращает Renderer->GetRenderer()->GetMergeId()
```

<a id="sym-386479"></a>

## FNiagaraScriptMergeManager::DiffEmitterSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2493 · function

```
void FNiagaraScriptMergeManager::DiffEmitterSummary(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2493–2538

```
2495 Если (BaseEditorData == nullptr || OtherEditorData == nullptr)
2497   Завершает вызов без значения
2500 Записывает в DiffResults.NewShouldShowSummaryViewValue значение OtherEditorData->ShouldShowSummaryView()
2502 Объявляет — TArray<const UHierarchyElement*> AddedItemsInOther;
2503 Объявляет — TArray<const UHierarchyElement*> RemovedItemsInBase;
2504 Объявляет — TArray<const UHierarchySection*> AddedSections;
2506 Объявляет — UHierarchyRoot* BaseRoot = BaseEditorData->GetSummaryRoot();
2507 Объявляет — UHierarchyRoot* OtherRoot = OtherEditorData->GetSummaryRoot();
2509 Объявляет — TArray<UHierarchyElement*> BaseItems;
2510 Вызывает BaseRoot->GetChildrenOfType(BaseItems, true)
2512 Объявляет — TArray<UHierarchyElement*> OtherItems;
2513 Вызывает OtherRoot->GetChildrenOfType(OtherItems, true)
2515 Объявляет — FListDiffResults<UHierarchyElement*> SummaryItemDiff = DiffLists<UHierarchyElement*, FHierarchyElementIdentity>( BaseItems, OtherItems, [](UHierarchyElement* HierarchyItem) { return HierarchyItem->GetPersistentIdentity(); });
2520 Вызывает DiffResults.AddedSummaryEntriesInOther.Append(SummaryItemDiff.AddedOtherValues)
2522 Объявляет — TConstArrayView<const TObjectPtr<UHierarchySection>> BaseSections = BaseRoot->GetSectionData();
2523 Объявляет — TConstArrayView<const TObjectPtr<UHierarchySection>> OtherSections = OtherRoot->GetSectionData();
2525 Перебор — for (const UHierarchySection* OtherSection : OtherSections)
2527   Объявляет — FHierarchyElementIdentity OtherSectionIdentity = OtherSection->GetPersistentIdentity();
2528   Если (!BaseSections.ContainsByPredicate([OtherSectionIdentity](const UHierarchySection* BaseSection) { return BaseSection->GetPersistentIdentity() == OtherSectionIdentity; }))
2533     Вызывает AddedSections.Add(OtherSection)
2537 Записывает в DiffResults.AddedSummarySectionsInOther значение AddedSections
```

<a id="sym-386480"></a>

## FNiagaraScriptMergeManager::DiffEmitterSummary::__anon9414669c1202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2518 · function

```
FNiagaraScriptMergeManager::DiffEmitterSummary::__anon9414669c1202(UHierarchyElement* HierarchyItem)
```

Лямбда AST · строки 2518–2518

```
2518 Захват лямбды — []
2518 Возвращает HierarchyItem->GetPersistentIdentity()
```

<a id="sym-386481"></a>

## FNiagaraScriptMergeManager::DiffEmitterSummary::__anon9414669c1302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2529 · function

```
FNiagaraScriptMergeManager::DiffEmitterSummary::__anon9414669c1302(const UHierarchySection* BaseSection)
```

Лямбда AST · строки 2529–2531

```
2528 Захват лямбды — [OtherSectionIdentity]
2530 Возвращает BaseSection->GetPersistentIdentity() == OtherSectionIdentity
```

<a id="sym-386482"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2540 · function

```
void FNiagaraScriptMergeManager::DiffScriptStacks(TSharedRef<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter,TSharedRef<FNiagaraScriptStackMergeAdapter> OtherScriptStackAdapter,FNiagaraScriptStackDiffResults & DiffResults) const
```

AST · строки 2540–2623

```
2543 Объявляет — FListDiffResults<TSharedRef<FNiagaraStackFunctionMergeAdapter>> ModuleListDiffResults = DiffLists<TSharedRef<FNiagaraStackFunctionMergeAdapter>, FGuid>( BaseScriptStackAdapter->GetModuleFunctions(), OtherScriptStackAdapter->GetModuleFunctions(), [](TSharedRef<FNiagaraStackFunctionMergeAdapter> FunctionAdapter) { return FunctionAdapter->GetFunctionCallNode()->NodeGuid; });
2549 Объявляет — auto OrderModuleByStackIndex = [](TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleA, TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleB) { return ModuleA->GetStackIndex() < ModuleB->GetStackIndex(); };
2554 Вызывает ModuleListDiffResults.RemovedBaseValues.Sort(OrderModuleByStackIndex)
2555 Вызывает ModuleListDiffResults.AddedOtherValues.Sort(OrderModuleByStackIndex)
2557 Объявляет — auto OrderCommonModulePairByBaseStackIndex = []( const FCommonValuePair<TSharedRef<FNiagaraStackFunctionMergeAdapter>>& CommonValuesA, const FCommonValuePair<TSharedRef<FNiagaraStackFunctionMergeAdapter>>& CommonValuesB) { return CommonValuesA.BaseValue->GetStackIndex() < CommonValuesB.BaseValue->GetStackIndex(); };
2564 Вызывает ModuleListDiffResults.CommonValuePairs.Sort(OrderCommonModulePairByBaseStackIndex)
2567 Вызывает DiffResults.RemovedBaseModules.Append(ModuleListDiffResults.RemovedBaseValues)
2568 Вызывает DiffResults.AddedOtherModules.Append(ModuleListDiffResults.AddedOtherValues)
2570 Перебор — for (const FCommonValuePair<TSharedRef<FNiagaraStackFunctionMergeAdapter>>& CommonValuePair : ModuleListDiffResults.CommonValuePairs)
2572   Если (CommonValuePair.BaseValue->GetStackIndex() != CommonValuePair.OtherValue->GetStackIndex())
2574     Вызывает DiffResults.MovedBaseModules.Add(CommonValuePair.BaseValue)
2575     Вызывает DiffResults.MovedOtherModules.Add(CommonValuePair.OtherValue)
2578   Если (CommonValuePair.BaseValue->GetFunctionCallNode()->IsNodeEnabled() != CommonValuePair.OtherValue->GetFunctionCallNode()->IsNodeEnabled())
2580     Вызывает DiffResults.EnabledChangedBaseModules.Add(CommonValuePair.BaseValue)
2581     Вызывает DiffResults.EnabledChangedOtherModules.Add(CommonValuePair.OtherValue)
2584   Если (CommonValuePair.BaseValue->GetFunctionCallNode()->SelectedScriptVersion != CommonValuePair.OtherValue->GetFunctionCallNode()->SelectedScriptVersion)
2586     Вызывает DiffResults.ChangedVersionBaseModules.Add(CommonValuePair.BaseValue)
2587     Вызывает DiffResults.ChangedVersionOtherModules.Add(CommonValuePair.OtherValue)
2590   Объявляет — UNiagaraScript* BaseFunctionScript = CommonValuePair.BaseValue->GetFunctionCallNode()->FunctionScript;
2591   Объявляет — UNiagaraScript* OtherFunctionScript = CommonValuePair.OtherValue->GetFunctionCallNode()->FunctionScript;
2592   Объявляет — bool bFunctionScriptsMatch = BaseFunctionScript == OtherFunctionScript;
2593   Объявляет — bool bFunctionScriptsAreNotAssets = BaseFunctionScript != nullptr && BaseFunctionScript->IsAsset() == false && OtherFunctionScript != nullptr && OtherFunctionScript->IsAsset() == false;
2596   Если (bFunctionScriptsMatch || bFunctionScriptsAreNotAssets)
2598     Вызывает DiffFunctionInputs(CommonValuePair.BaseValue, CommonValuePair.OtherValue, DiffResults)
2600   Иначе
2602     Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("FunctionScriptMismatchFormat", "Function scripts for function {0} did not match.  Parent: {1} Child: {2}.  This can be fixed by removing the module from the parent, merging the removal to the child, then removing it from the child, and then re-adding it to the parent and merging again."), FText::FromString(CommonValuePair.BaseValue->GetFunctionCallNode()->GetFunctionName()), FText::FromString(CommonValuePair.BaseValue->GetFunctionCallNode()->FunctionScript != nullptr ? CommonValuePair.BaseValue->GetFunctionCallNode()->FunctionScript->GetPathName() : TEXT("(null)")), FText::FromString(CommonValuePair.OtherValue->GetFunctionCallNode()->FunctionScript != nullptr ? CommonValuePair.OtherValue->GetFunctionCallNode()->FunctionScript->GetPathName() : TEXT("(null)")));
2606     Вызывает DiffResults.AddError(ErrorMessage)
2612 Объявляет — auto GetUsageIgnoreInterpolation = [](ENiagaraScriptUsage InUsage) -> ENiagaraScriptUsage { return InUsage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated ? ENiagaraScriptUsage::ParticleSpawnScript : InUsage; };
2618 Если (GetUsageIgnoreInterpolation(BaseScriptStackAdapter->GetScript()->GetUsage()) != GetUsageIgnoreInterpolation(OtherScriptStackAdapter->GetScript()->GetUsage()))
2620   Записывает в DiffResults.ChangedBaseUsage значение BaseScriptStackAdapter->GetScript()->GetUsage()
2621   Записывает в DiffResults.ChangedOtherUsage значение OtherScriptStackAdapter->GetScript()->GetUsage()
```

<a id="sym-386483"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2546 · function

```
FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1402(TSharedRef<FNiagaraStackFunctionMergeAdapter> FunctionAdapter)
```

Лямбда AST · строки 2546–2546

```
2546 Захват лямбды — []
2546 Возвращает FunctionAdapter->GetFunctionCallNode()->NodeGuid
```

<a id="sym-386484"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2550 · function

```
FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1502(TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleA, TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleB)
```

Лямбда AST · строки 2550–2552

```
2549 Захват лямбды — []
2551 Возвращает ModuleA->GetStackIndex() < ModuleB->GetStackIndex()
```

<a id="sym-386485"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2560 · function

```
FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1602( const FCommonValuePair<TSharedRef<FNiagaraStackFunctionMergeAdapter>>& CommonValuesA, const FCommonValuePair<TSharedRef<FNiagaraStackFunctionMergeAdapter>>& CommonValuesB)
```

Лямбда AST · строки 2560–2562

```
2557 Захват лямбды — []
2561 Возвращает CommonValuesA.BaseValue->GetStackIndex() < CommonValuesB.BaseValue->GetStackIndex()
```

<a id="sym-386486"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2614 · function

```
ENiagaraScriptUsage FNiagaraScriptMergeManager::DiffScriptStacks::__anon9414669c1702(ENiagaraScriptUsage InUsage)
```

Лямбда AST · строки 2614–2616

```
2613 Захват лямбды — []
2615 Возвращает InUsage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated ? ENiagaraScriptUsage::ParticleSpawnScript : InUsage
```

<a id="sym-386487"></a>

## FNiagaraScriptMergeManager::DiffFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2625 · function

```
void FNiagaraScriptMergeManager::DiffFunctionInputs(TSharedRef<FNiagaraStackFunctionMergeAdapter> BaseFunctionAdapter,TSharedRef<FNiagaraStackFunctionMergeAdapter> OtherFunctionAdapter,FNiagaraScriptStackDiffResults & DiffResults) const
```

AST · строки 2625–2656

```
2627 Объявляет — FListDiffResults<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>> ListDiffResults = DiffLists<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>, FNiagaraVariableBase>( BaseFunctionAdapter->GetInputOverrides(), OtherFunctionAdapter->GetInputOverrides(), [](TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverrideAdapter) { return FNiagaraVariableBase(InputOverrideAdapter->GetType(), FName(InputOverrideAdapter->GetInputName())); });
2635 Вызывает DiffResults.RemovedBaseInputOverrides.Append(ListDiffResults.RemovedBaseValues)
2636 Вызывает DiffResults.AddedOtherInputOverrides.Append(ListDiffResults.AddedOtherValues)
2638 Перебор — for (const FCommonValuePair<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>>& CommonValuePair : ListDiffResults.CommonValuePairs)
2640   Объявляет — TOptional<bool> FunctionMatch = DoFunctionInputOverridesMatch(CommonValuePair.BaseValue, CommonValuePair.OtherValue);
2641   Если (FunctionMatch.IsSet())
2643     Если (FunctionMatch.GetValue() == false)
2645       Вызывает DiffResults.ModifiedBaseInputOverrides.Add(CommonValuePair.BaseValue)
2646       Вызывает DiffResults.ModifiedOtherInputOverrides.Add(CommonValuePair.OtherValue)
2649   Иначе
2651     Вызывает DiffResults.AddError(FText::Format(LOCTEXT("FunctionInputDiffFailedFormat", "Failed to diff function inputs.  Function name: {0}  Input Name: {1}"), FText::FromString(BaseFunctionAdapter->GetFunctionCallNode()->GetFunctionName()), FText::FromString(CommonValuePair.BaseValue->GetInputName())))
```

<a id="sym-386488"></a>

## FNiagaraScriptMergeManager::DiffFunctionInputs::__anon9414669c1802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2631 · function

```
FNiagaraScriptMergeManager::DiffFunctionInputs::__anon9414669c1802(TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverrideAdapter)
```

Лямбда AST · строки 2631–2633

```
2630 Захват лямбды — []
2632 Возвращает FNiagaraVariableBase(InputOverrideAdapter->GetType(), FName(InputOverrideAdapter->GetInputName()))
```

<a id="sym-386489"></a>

## FNiagaraScriptMergeManager::DiffEditableProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2658 · function

```
void FNiagaraScriptMergeManager::DiffEditableProperties(const void * BaseDataAddress,const void * OtherDataAddress,UStruct & Struct,TArray<FProperty * > & OutDifferentProperties) const
```

AST · строки 2658–2672

```
2660 Цикл — for (TFieldIterator<FProperty> PropertyIterator(&Struct); PropertyIterator; ++PropertyIterator)
2662   Если ((PropertyIterator->HasAllPropertyFlags(CPF_Edit) && PropertyIterator->HasMetaData("NiagaraNoMerge") == false))
2664     Если (PropertyIterator->Identical( PropertyIterator->ContainerPtrToValuePtr<void>(BaseDataAddress), PropertyIterator->ContainerPtrToValuePtr<void>(OtherDataAddress), PPF_DeepComparison) == false)
2668       Вызывает OutDifferentProperties.Add(*PropertyIterator)
```

<a id="sym-386490"></a>

## FNiagaraScriptMergeManager::DiffStackEntryDisplayNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2674 · function

```
void FNiagaraScriptMergeManager::DiffStackEntryDisplayNames(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,TMap<FString,FText> & OutModifiedStackEntryDisplayNames) const
```

AST · строки 2674–2689

```
2676 Если (BaseEditorData != nullptr && OtherEditorData != nullptr)
2679   Объявляет — const TMap<FString, FText>& OtherRenames = OtherEditorData->GetStackEditorData().GetAllStackEntryDisplayNames();
2680   Перебор — for (auto& Pair : OtherRenames)
2682     Объявляет — const FText* BaseDisplayName = BaseEditorData->GetStackEditorData().GetStackEntryDisplayName(Pair.Key);
2683     Если (BaseDisplayName == nullptr || !BaseDisplayName->EqualTo(Pair.Value))
2685       Вызывает OutModifiedStackEntryDisplayNames.Add(Pair.Key, Pair.Value)
```

<a id="sym-386491"></a>

## FNiagaraScriptMergeManager::DiffStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2691 · function

```
void FNiagaraScriptMergeManager::DiffStackNotes(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2691–2707

```
2693 Если (BaseEditorData != nullptr && OtherEditorData != nullptr)
2695   Объявляет — const TMap<FString, FNiagaraStackNoteData>& OtherStackNotes = OtherEditorData->GetStackEditorData().GetAllStackNotes();
2696   Перебор — for(const auto& Pair : OtherStackNotes)
2699     Объявляет — TOptional<FNiagaraStackNoteData> BaseStackNote = BaseEditorData->GetStackEditorData().GetStackNote(Pair.Key);
2701     Если (BaseStackNote.Get(FNiagaraStackNoteData()) != Pair.Value)
2703       Вызывает DiffResults.AddedOrModifiedStackNotesInOther.Add(Pair.Key, Pair.Value)
```

<a id="sym-386492"></a>

## FNiagaraScriptMergeManager::DiffScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2709 · function

```
void FNiagaraScriptMergeManager::DiffScratchPadScripts(const TArray<UNiagaraScript * > & BaseScratchPadScripts,const TArray<UNiagaraScript * > & OtherEmitterScratchPadScripts,FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 2709–2728

```
2711 Если (BaseScratchPadScripts.Num() != OtherEmitterScratchPadScripts.Num())
2713   Записывает в DiffResults.bScratchPadModified значение true
2714   Завершает вызов без значения
2717 Цикл — for (int32 ScratchPadScriptIndex = 0; ScratchPadScriptIndex < BaseScratchPadScripts.Num(); ScratchPadScriptIndex++)
2719   Объявляет — UNiagaraScript* BaseScratchPadScript = BaseScratchPadScripts[ScratchPadScriptIndex];
2720   Объявляет — UNiagaraScript* OtherScratchPadScript = OtherEmitterScratchPadScripts[ScratchPadScriptIndex];
2721   Если (!BaseScratchPadScript->GetFName().IsEqual(OtherScratchPadScript->GetFName(), ENameCase::IgnoreCase, false) || BaseScratchPadScript->GetBaseChangeID() != OtherScratchPadScript->GetBaseChangeID())
2724     Записывает в DiffResults.bScratchPadModified значение true
2725     Завершает вызов без значения
```

<a id="sym-386493"></a>

## FNiagaraScriptMergeManager::DoFunctionInputOverridesMatch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2730 · function

```
TOptional<bool> FNiagaraScriptMergeManager::DoFunctionInputOverridesMatch(TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> BaseFunctionInputAdapter,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OtherFunctionInputAdapter) const
```

AST · строки 2730–2870

```
2733 Если ((BaseFunctionInputAdapter->GetLocalValueString().IsSet() && OtherFunctionInputAdapter->GetLocalValueString().IsSet() == false) || (BaseFunctionInputAdapter->GetLocalValueString().IsSet() == false && OtherFunctionInputAdapter->GetLocalValueString().IsSet()))
2736   Возвращает false
2739 Если (BaseFunctionInputAdapter->GetLocalValueString().IsSet() && OtherFunctionInputAdapter->GetLocalValueString().IsSet())
2741   Возвращает BaseFunctionInputAdapter->GetLocalValueString().GetValue() == OtherFunctionInputAdapter->GetLocalValueString().GetValue()
2745 Если ((BaseFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet() && OtherFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet() == false) || (BaseFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet() == false && OtherFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet()))
2748   Возвращает false
2751 Если (BaseFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet() && OtherFunctionInputAdapter->GetLocalValueRapidIterationParameter().IsSet())
2753   Объявляет — const uint8* BaseRapidIterationParameterValue = BaseFunctionInputAdapter->GetOwningScript()->RapidIterationParameters .GetParameterData(BaseFunctionInputAdapter->GetLocalValueRapidIterationParameter().GetValue());
2755   Объявляет — const uint8* OtherRapidIterationParameterValue = OtherFunctionInputAdapter->GetOwningScript()->RapidIterationParameters .GetParameterData(OtherFunctionInputAdapter->GetLocalValueRapidIterationParameter().GetValue());
2757   Если (BaseRapidIterationParameterValue == nullptr || OtherRapidIterationParameterValue == nullptr)
2759     Возвращает TOptional<bool>()
2761   Возвращает FMemory::Memcmp( BaseRapidIterationParameterValue, OtherRapidIterationParameterValue, BaseFunctionInputAdapter->GetLocalValueRapidIterationParameter().GetValue().GetSizeInBytes()) == 0
2768 Если ((BaseFunctionInputAdapter->GetLinkedValueData().IsSet() && OtherFunctionInputAdapter->GetLinkedValueData().IsSet() == false) || (BaseFunctionInputAdapter->GetLinkedValueData().IsSet() == false && OtherFunctionInputAdapter->GetLinkedValueData().IsSet()))
2771   Возвращает false
2774 Если (BaseFunctionInputAdapter->GetLinkedValueData().IsSet() && OtherFunctionInputAdapter->GetLinkedValueData().IsSet())
2776   Возвращает BaseFunctionInputAdapter->GetLinkedValueData().GetValue() == OtherFunctionInputAdapter->GetLinkedValueData().GetValue()
2780 Если ((BaseFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet() && OtherFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet() == false) || (BaseFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet() == false && OtherFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet()) || (BaseFunctionInputAdapter->GetDataInterfaceValue() != nullptr && OtherFunctionInputAdapter->GetDataInterfaceValue() == nullptr) || (BaseFunctionInputAdapter->GetDataInterfaceValue() == nullptr && OtherFunctionInputAdapter->GetDataInterfaceValue() != nullptr))
2785   Возвращает false
2788 Если (BaseFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet() && OtherFunctionInputAdapter->GetDataInterfaceValueInputName().IsSet() && BaseFunctionInputAdapter->GetDataInterfaceValue() != nullptr && OtherFunctionInputAdapter->GetDataInterfaceValue() != nullptr)
2791   Возвращает BaseFunctionInputAdapter->GetDataInterfaceValueInputName().GetValue() == OtherFunctionInputAdapter->GetDataInterfaceValueInputName().GetValue() && BaseFunctionInputAdapter->GetDataInterfaceValue()->Equals(OtherFunctionInputAdapter->GetDataInterfaceValue())
2797 Если (BaseFunctionInputAdapter->GetObjectAssetInputVariable().IsSet() != OtherFunctionInputAdapter->GetObjectAssetInputVariable().IsSet())
2799   Возвращает false
2802 Если (BaseFunctionInputAdapter->GetObjectAssetInputVariable().IsSet() && OtherFunctionInputAdapter->GetObjectAssetInputVariable().IsSet())
2804   Возвращает BaseFunctionInputAdapter->GetObjectAssetInputVariable().GetValue() == OtherFunctionInputAdapter->GetObjectAssetInputVariable().GetValue() && BaseFunctionInputAdapter->GetObjectAssetValue() == OtherFunctionInputAdapter->GetObjectAssetValue()
2810 Если ((BaseFunctionInputAdapter->GetDynamicValueFunction().IsValid() && OtherFunctionInputAdapter->GetDynamicValueFunction().IsValid() == false) || (BaseFunctionInputAdapter->GetDynamicValueFunction().IsValid() == false && OtherFunctionInputAdapter->GetDynamicValueFunction().IsValid()))
2813   Возвращает false
2816 Если (BaseFunctionInputAdapter->GetDynamicValueFunction().IsValid() && OtherFunctionInputAdapter->GetDynamicValueFunction().IsValid())
2818   Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> BaseDynamicValueFunction = BaseFunctionInputAdapter->GetDynamicValueFunction().ToSharedRef();
2819   Объявляет — TSharedRef<FNiagaraStackFunctionMergeAdapter> OtherDynamicValueFunction = OtherFunctionInputAdapter->GetDynamicValueFunction().ToSharedRef();
2821   Объявляет — UNiagaraNodeCustomHlsl* BaseCustomHlsl = Cast<UNiagaraNodeCustomHlsl>(BaseDynamicValueFunction->GetFunctionCallNode());
2822   Объявляет — UNiagaraNodeCustomHlsl* OtherCustomHlsl = Cast<UNiagaraNodeCustomHlsl>(OtherDynamicValueFunction->GetFunctionCallNode());
2823   Если (BaseCustomHlsl != nullptr || OtherCustomHlsl != nullptr)
2825     Если ((BaseCustomHlsl != nullptr && OtherCustomHlsl == nullptr) || (BaseCustomHlsl == nullptr && OtherCustomHlsl != nullptr))
2828       Возвращает false
2831     Если (BaseCustomHlsl->GetCustomHlsl() != OtherCustomHlsl->GetCustomHlsl() || BaseCustomHlsl->ScriptUsage != OtherCustomHlsl->ScriptUsage)
2833       Возвращает false
2836   Иначе
2836     Если (BaseDynamicValueFunction->GetUsesScratchPadScript() || OtherDynamicValueFunction->GetUsesScratchPadScript())
2838       Если ((BaseDynamicValueFunction->GetUsesScratchPadScript() && OtherDynamicValueFunction->GetUsesScratchPadScript() == false) || (BaseDynamicValueFunction->GetUsesScratchPadScript() == false && OtherDynamicValueFunction->GetUsesScratchPadScript()))
2841         Возвращает false
2844       Если (BaseDynamicValueFunction->GetFunctionCallNode()->NodeGuid != OtherDynamicValueFunction->GetFunctionCallNode()->NodeGuid)
2846         Возвращает false
2849     Иначе
2849       Если (BaseDynamicValueFunction->GetFunctionCallNode()->FunctionScript != OtherDynamicValueFunction->GetFunctionCallNode()->FunctionScript)
2851         Возвращает false
2854   Объявляет — FNiagaraScriptStackDiffResults FunctionDiffResults;
2855   Вызывает DiffFunctionInputs(BaseDynamicValueFunction, OtherDynamicValueFunction, FunctionDiffResults)
2857   Возвращает FunctionDiffResults.RemovedBaseInputOverrides.Num() == 0 && FunctionDiffResults.AddedOtherInputOverrides.Num() == 0 && FunctionDiffResults.ModifiedOtherInputOverrides.Num() == 0
2864 Если (BaseFunctionInputAdapter->GetStaticSwitchValue().IsSet() && OtherFunctionInputAdapter->GetStaticSwitchValue().IsSet())
2866   Возвращает BaseFunctionInputAdapter->GetStaticSwitchValue().GetValue() == OtherFunctionInputAdapter->GetStaticSwitchValue().GetValue()
2869 Возвращает TOptional<bool>()
```

<a id="sym-386494"></a>

## FNiagaraScriptMergeManager::AddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2872 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::AddModule(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,UNiagaraScript & OwningScript,UNiagaraNodeOutput & TargetOutputNode,TSharedRef<FNiagaraStackFunctionMergeAdapter> AddModule) const
```

AST · строки 2872–2933

```
2879 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::AddModule)
2881 Объявляет — FApplyDiffResults Results;
2883 Объявляет — UNiagaraNodeFunctionCall* AddedModuleNode = nullptr;
2884 Если (AddModule->GetFunctionCallNode()->IsA<UNiagaraNodeAssignment>())
2886   Объявляет — UNiagaraNodeAssignment* AssignmentNode = CastChecked<UNiagaraNodeAssignment>(AddModule->GetFunctionCallNode());
2887   Объявляет — const TArray<FNiagaraVariable>& Targets = AssignmentNode->GetAssignmentTargets();
2888   Объявляет — const TArray<FString>& Defaults = AssignmentNode->GetAssignmentDefaults();
2889   Записывает в AddedModuleNode значение FNiagaraStackGraphUtilities::AddParameterModuleToStack(Targets, TargetOutputNode, AddModule->GetStackIndex(),Defaults)
2890   Записывает в AddedModuleNode->NodeGuid значение AddModule->GetFunctionCallNode()->NodeGuid
2891   Вызывает AddedModuleNode->RefreshFromExternalChanges()
2892   Записывает в Results.bModifiedGraph значение true
2894 Иначе
2896   Объявляет — UNiagaraScript* FunctionScript = nullptr;
2897   Объявляет — FGuid VersionGuid;
2898   Если (AddModule->GetUsesScratchPadScript())
2900     Записывает в FunctionScript значение ScratchPadAdapter->GetScratchPadScriptForFunctionId(AddModule->GetFunctionCallNode()->NodeGuid)
2902   Иначе
2904     Записывает в FunctionScript значение AddModule->GetFunctionCallNode()->FunctionScript
2905     Записывает в VersionGuid значение AddModule->GetFunctionCallNode()->SelectedScriptVersion
2908   Записывает в AddedModuleNode значение FNiagaraStackGraphUtilities::AddScriptModuleToStack(FunctionScript, TargetOutputNode, AddModule->GetStackIndex(), AddModule->GetFunctionCallNode()->GetFunctionName(), VersionGuid)
2909   Записывает в AddedModuleNode->NodeGuid значение AddModule->GetFunctionCallNode()->NodeGuid
2910   Записывает в Results.bModifiedGraph значение true
2913 Если (AddedModuleNode != nullptr)
2915   Записывает в AddedModuleNode->NodeGuid значение AddModule->GetFunctionCallNode()->NodeGuid
2917   Вызывает AddedModuleNode->SetEnabledState(AddModule->GetFunctionCallNode()->GetDesiredEnabledState(), AddModule->GetFunctionCallNode()->HasUserSetTheEnabledState())
2918   Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> InputOverride : AddModule->GetInputOverrides())
2920     Объявляет — FApplyDiffResults AddInputResults = AddInputOverride(BaseEmitterAdapter, ScratchPadAdapter, OwningScript, *AddedModuleNode, InputOverride);
2921     Обновляет Results.bSucceeded операцией &= с AddInputResults.bSucceeded
2922     Обновляет Results.bModifiedGraph операцией |= с AddInputResults.bModifiedGraph
2923     Вызывает Results.ErrorMessages.Append(AddInputResults.ErrorMessages)
2926 Иначе
2928   Записывает в Results.bSucceeded значение false
2929   Вызывает Results.ErrorMessages.Add(LOCTEXT("AddModuleFailed", "Failed to add module from diff."))
2932 Возвращает Results
```

<a id="sym-386495"></a>

## FNiagaraScriptMergeManager::RemoveInputOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2935 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::RemoveInputOverride(UNiagaraScript & OwningScript,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OverrideToRemove) const
```

AST · строки 2935–2993

```
2937 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::RemoveInputOverride)
2939 Объявляет — FApplyDiffResults Results;
2940 Записывает в Results.bSucceeded значение true
2941 Записывает в Results.bModifiedGraph значение false
2944 Если (OverrideToRemove->GetDynamicValueFunction().IsValid())
2946   Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> DynamicValueInputOverrideToRemove : OverrideToRemove->GetDynamicValueFunction()->GetInputOverrides())
2948     Объявляет — FApplyDiffResults DynamicValueInputResults = RemoveInputOverride(OwningScript, DynamicValueInputOverrideToRemove);
2949     Обновляет Results.bSucceeded операцией &= с DynamicValueInputResults.bSucceeded
2950     Обновляет Results.bModifiedGraph операцией |= с DynamicValueInputResults.bModifiedGraph
2951     Вызывает Results.ErrorMessages.Append(DynamicValueInputResults.ErrorMessages)
2955 Если (OverrideToRemove->GetOverridePin() != nullptr && OverrideToRemove->GetOverrideNode() != nullptr)
2957   Вызывает FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin(*OverrideToRemove->GetOverridePin())
2958   Вызывает OverrideToRemove->GetOverrideNode()->RemovePin(OverrideToRemove->GetOverridePin())
2959   Записывает в Results.bModifiedGraph значение true
2961 Иначе
2961   Если (OverrideToRemove->GetLocalValueRapidIterationParameter().IsSet())
2963     Вызывает OwningScript.Modify()
2964     Вызывает OwningScript.RapidIterationParameters.RemoveParameter(OverrideToRemove->GetLocalValueRapidIterationParameter().GetValue())
2966   Иначе
2966     Если (OverrideToRemove->GetStaticSwitchValue().IsSet())
2968       Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
2969       Объявляет — UEdGraphPin** StaticSwitchPinPtr = OverrideToRemove->GetOwningFunctionCall()->Pins.FindByPredicate([&OverrideToRemove, &Schema](UEdGraphPin* Pin) { if (Pin->Direction != EGPD_Input) { return false; } FNiagaraVariable PinVariable = Schema->PinToNiagaraVariable(Pin); return PinVariable.GetName() == *OverrideToRemove->GetInputName() && PinVariable.GetType() == OverrideToRemove->GetType(); });
2980       Если (StaticSwitchPinPtr != nullptr && (*StaticSwitchPinPtr)->AutogeneratedDefaultValue.IsEmpty() == false)
2982         Записывает в (*StaticSwitchPinPtr)->DefaultValue значение (*StaticSwitchPinPtr)->AutogeneratedDefaultValue
2983         Записывает в Results.bModifiedGraph значение true
2986     Иначе
2988       Записывает в Results.bSucceeded значение false
2989       Вызывает Results.ErrorMessages.Add(LOCTEXT("RemoveInputOverrideFailed", "Failed to remove input override because it was invalid."))
2992 Возвращает Results
```

<a id="sym-386496"></a>

## FNiagaraScriptMergeManager::RemoveInputOverride::__anon9414669c1902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2970 · function

```
FNiagaraScriptMergeManager::RemoveInputOverride::__anon9414669c1902(UEdGraphPin* Pin)
```

Лямбда AST · строки 2970–2978

```
2969 Захват лямбды — [&OverrideToRemove, &Schema]
2971 Если (Pin->Direction != EGPD_Input)
2973   Возвращает false
2975 Объявляет — FNiagaraVariable PinVariable = Schema->PinToNiagaraVariable(Pin);
2976 Возвращает PinVariable.GetName() == *OverrideToRemove->GetInputName() && PinVariable.GetType() == OverrideToRemove->GetType()
```

<a id="sym-386497"></a>

## FNiagaraScriptMergeManager::AddInputOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 2995 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::AddInputOverride(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,UNiagaraScript & OwningScript,UNiagaraNodeFunctionCall & TargetFunctionCall,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OverrideToAdd) const
```

AST · строки 2995–3243

```
3002 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::AddInputOverride)
3004 Объявляет — FApplyDiffResults Results;
3007 Объявляет — UNiagaraNodeAssignment* AssignmentNode = Cast<UNiagaraNodeAssignment>(&TargetFunctionCall);
3008 Если (AssignmentNode)
3010   Объявляет — FNiagaraParameterHandle FunctionInputHandle(FNiagaraConstants::ModuleNamespace, *OverrideToAdd->GetInputName());
3011   Объявляет — UNiagaraNodeAssignment* PreviousVersionAssignmentNode = Cast<UNiagaraNodeAssignment>(OverrideToAdd->GetOwningFunctionCall());
3012   Объявляет — bool bAnyAdded = false;
3013   Цикл — for (int32 i = 0; i < PreviousVersionAssignmentNode->NumTargets(); i++)
3015     Объявляет — const FNiagaraVariable& Var = PreviousVersionAssignmentNode->GetAssignmentTarget(i);
3017     Объявляет — int32 FoundVarIdx = AssignmentNode->FindAssignmentTarget(Var.GetName());
3018     Если (FoundVarIdx == INDEX_NONE)
3020       Вызывает AssignmentNode->AddAssignmentTarget(Var, &PreviousVersionAssignmentNode->GetAssignmentDefaults()[i])
3021       Записывает в bAnyAdded значение true
3025   Если (bAnyAdded)
3027     Вызывает AssignmentNode->RefreshFromExternalChanges()
3031 Объявляет — FNiagaraParameterHandle FunctionInputHandle(FNiagaraConstants::ModuleNamespace, *OverrideToAdd->GetInputName());
3032 Объявляет — FNiagaraParameterHandle AliasedFunctionInputHandle = FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(FunctionInputHandle, &TargetFunctionCall);
3034 Если (OverrideToAdd->GetOverridePin() != nullptr)
3036   Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
3037   Объявляет — FNiagaraTypeDefinition InputType = NiagaraSchema->PinToTypeDefinition(OverrideToAdd->GetOverridePin());
3039   Объявляет — FNiagaraVariable InputVariable(InputType, FunctionInputHandle.GetParameterHandleString());
3040   Объявляет — TOptional<FNiagaraVariableMetaData> InputMetaData = TargetFunctionCall.GetNiagaraGraph()->GetMetaData(InputVariable);
3041   Объявляет — FGuid InputVariableGuid = InputMetaData.IsSet() ? InputMetaData->GetVariableGuid() : FGuid();
3043   Объявляет — UEdGraphPin& InputOverridePin = FNiagaraStackGraphUtilities::GetOrCreateStackFunctionInputOverridePin(TargetFunctionCall, AliasedFunctionInputHandle, InputType, InputVariableGuid, OverrideToAdd->GetOverrideNode()->NodeGuid);
3044   Если (InputOverridePin.LinkedTo.Num() != 0)
3046     Записывает в Results.bSucceeded значение false
3047     Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("AddPinBasedInputOverrideFailedOverridePinStillLinkedFormat", "Failed to add input override because the target override pin was still linked to other nodes.  Target Script Usage: {0} Target Script Usage Id: {1} Target Node: {2} Target Input Handle: {3} Linked Node: {4} Linked Pin: {5}"), FNiagaraTypeDefinition::GetScriptUsageEnum()->GetDisplayNameTextByValue((int64)OwningScript.GetUsage()), FText::FromString(OwningScript.GetUsageId().ToString(EGuidFormats::DigitsWithHyphens)), FText::FromString(TargetFunctionCall.GetFunctionName()), FText::FromName(AliasedFunctionInputHandle.GetParameterHandleString()), InputOverridePin.LinkedTo[0] != nullptr && InputOverridePin.LinkedTo[0]->GetOwningNode() != nullptr ? InputOverridePin.LinkedTo[0]->GetOwningNode()->GetNodeTitle(ENodeTitleType::ListView) : FText::FromString(TEXT("(null)")), InputOverridePin.LinkedTo[0] != nullptr ? FText::FromName(InputOverridePin.LinkedTo[0]->PinName) : FText::FromString(TEXT("(null)"))))
3060   Иначе
3062     Если (OverrideToAdd->GetLocalValueString().IsSet())
3064       Записывает в InputOverridePin.DefaultValue значение OverrideToAdd->GetLocalValueString().GetValue()
3065       Записывает в Results.bSucceeded значение true
3067     Иначе
3067       Если (OverrideToAdd->GetLinkedValueData().IsSet())
3069         Вызывает check(OverrideToAdd->GetOverrideNode() && OverrideToAdd->GetOverrideNode()->GetNiagaraGraph())
3070         Объявляет — FNiagaraVariableBase OldLinkedParameter = OverrideToAdd->GetLinkedValueData()->LinkedParameterValue;
3071         Объявляет — FNiagaraParameterHandle OldLinkedParameterHandle = FNiagaraParameterHandle(OldLinkedParameter.GetName());
3072         Объявляет — FGuid LinkedFunctionCallNodeId = OverrideToAdd->GetLinkedValueData()->LinkedFunctionNodeId;
3073         Объявляет — UNiagaraScriptVariable* ScriptVar = OverrideToAdd->GetOverrideNode()->GetNiagaraGraph()->GetScriptVariable(OldLinkedParameter);
3074         Объявляет — ENiagaraDefaultMode DesiredMode = ENiagaraDefaultMode::Value;
3075         Если (ScriptVar)
3076           Записывает в DesiredMode значение ScriptVar->DefaultMode
3077         Если (GNiagaraForceFailIfPreviouslyNotSetOnMerge > 0)
3078           Записывает в DesiredMode значение ENiagaraDefaultMode::FailIfPreviouslyNotSet
3082         Объявляет — FNiagaraVariableBase NewLinkedParameter;
3083         Если (LinkedFunctionCallNodeId.IsValid() && OldLinkedParameterHandle.GetHandleParts().Num() >= 3 && ( OldLinkedParameterHandle.IsOutputHandle() || OldLinkedParameterHandle.IsStackContextHandle() || OldLinkedParameterHandle.IsEmitterHandle() || OldLinkedParameterHandle.IsParticleAttributeHandle()))
3090           Объявляет — TObjectPtr<UEdGraphNode>* ReferencedFunctionCallNodePtr = TargetFunctionCall.GetGraph()->Nodes.FindByPredicate( [&LinkedFunctionCallNodeId](UEdGraphNode* Node) { return Node->IsA<UNiagaraNodeFunctionCall>() && Node->NodeGuid == LinkedFunctionCallNodeId; });
3092           Если (ReferencedFunctionCallNodePtr != nullptr)
3094             Объявляет — UNiagaraNodeFunctionCall* ReferencedFunctionCallNode = CastChecked<UNiagaraNodeFunctionCall>(*ReferencedFunctionCallNodePtr);
3095             Объявляет — FString FunctionName = OldLinkedParameterHandle.GetHandleParts()[1].ToString();
3096             Если (ReferencedFunctionCallNode->GetFunctionName() != FunctionName)
3099               Объявляет — TArray<FName> OldHandleParts = OldLinkedParameterHandle.GetHandleParts();
3100               Объявляет — TArray<FString> NewHandleNameParts;
3101               Вызывает NewHandleNameParts.Add(OldHandleParts[0].ToString())
3102               Вызывает NewHandleNameParts.Add(ReferencedFunctionCallNode->GetFunctionName())
3103               Цикл — for (int32 i = 2; i < OldHandleParts.Num(); i++)
3105                 Вызывает NewHandleNameParts.Add(OldHandleParts[i].ToString())
3107               Записывает в NewLinkedParameter значение FNiagaraVariableBase(OldLinkedParameter.GetType(), *FString::Join(NewHandleNameParts, TEXT(".")))
3111         Если (NewLinkedParameter.IsValid() == false)
3113           Записывает в NewLinkedParameter значение OldLinkedParameter
3116         Объявляет — TSet KnownParameters = { NewLinkedParameter };
3117         Вызывает FNiagaraStackGraphUtilities::SetLinkedParameterValueForFunctionInput(InputOverridePin, NewLinkedParameter, KnownParameters, DesiredMode, OverrideToAdd->GetOverrideNodeId())
3118         Объявляет — FGuid LinkedOutputId = FNiagaraStackGraphUtilities::GetScriptVariableIdForLinkedModuleParameter(NewLinkedParameter, *TargetFunctionCall.GetNiagaraGraph());
3119         Если (LinkedOutputId.IsValid())
3121           Вызывает TargetFunctionCall.UpdateInputNameBinding(LinkedOutputId, NewLinkedParameter.GetName())
3123         Записывает в Results.bSucceeded значение true
3125       Иначе
3125         Если (OverrideToAdd->GetDataInterfaceValueInputName().IsSet() && OverrideToAdd->GetDataInterfaceValue() != nullptr)
3127           Объявляет — FName OverrideValueInputName = OverrideToAdd->GetDataInterfaceValueInputName().GetValue();
3128           Объявляет — UNiagaraDataInterface* OverrideValueObject = OverrideToAdd->GetDataInterfaceValue();
3129           Объявляет — UNiagaraDataInterface* NewOverrideValueObject;
3130           Вызывает FNiagaraStackGraphUtilities::SetDataInterfaceValueForFunctionInput(InputOverridePin, OverrideToAdd->GetDataInterfaceValue()->GetClass(), OverrideValueInputName.ToString(), NewOverrideValueObject, OverrideToAdd->GetOverrideNodeId())
3131           Вызывает OverrideValueObject->CopyTo(NewOverrideValueObject)
3132           Записывает в Results.bSucceeded значение true
3134         Иначе
3134           Если (OverrideToAdd->GetObjectAssetInputVariable().IsSet())
3136             Объявляет — FNiagaraVariableBase OverrideVariable = OverrideToAdd->GetObjectAssetInputVariable().GetValue();
3137             Объявляет — UObject* OverrideObjectValue = OverrideToAdd->GetObjectAssetValue();
3138             Вызывает FNiagaraStackGraphUtilities::SetObjectAssetValueForFunctionInput(InputOverridePin, OverrideVariable.GetType().GetClass(), OverrideVariable.GetName().ToString(), OverrideObjectValue)
3139             Записывает в Results.bSucceeded значение true
3141           Иначе
3141             Если (OverrideToAdd->GetDynamicValueFunction().IsValid())
3143               Объявляет — UNiagaraNodeCustomHlsl* CustomHlslFunction = Cast<UNiagaraNodeCustomHlsl>(OverrideToAdd->GetDynamicValueFunction()->GetFunctionCallNode());
3144               Если (CustomHlslFunction != nullptr)
3146                 Объявляет — UNiagaraNodeCustomHlsl* DynamicInputFunctionCall;
3147                 Вызывает FNiagaraStackGraphUtilities::SetCustomExpressionForFunctionInput(InputOverridePin, CustomHlslFunction->GetCustomHlsl(), DynamicInputFunctionCall, OverrideToAdd->GetOverrideNodeId())
3148                 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> DynamicInputInputOverride : OverrideToAdd->GetDynamicValueFunction()->GetInputOverrides())
3150                   Объявляет — FApplyDiffResults AddResults = AddInputOverride(BaseEmitterAdapter, ScratchPadAdapter, OwningScript, *((UNiagaraNodeFunctionCall*)DynamicInputFunctionCall), DynamicInputInputOverride);
3151                   Обновляет Results.bSucceeded операцией &= с AddResults.bSucceeded
3152                   Обновляет Results.bModifiedGraph операцией |= с AddResults.bModifiedGraph
3153                   Вызывает Results.ErrorMessages.Append(AddResults.ErrorMessages)
3156               Иначе
3156                 Если (OverrideToAdd->GetDynamicValueFunction()->GetFunctionCallNode())
3158                   Объявляет — UNiagaraScript* FunctionScript = nullptr;
3159                   Если (OverrideToAdd->GetDynamicValueFunction()->GetUsesScratchPadScript())
3161                     Записывает в FunctionScript значение ScratchPadAdapter->GetScratchPadScriptForFunctionId(OverrideToAdd->GetOverrideNodeId())
3163                   Иначе
3165                     Записывает в FunctionScript значение OverrideToAdd->GetDynamicValueFunction()->GetFunctionCallNode()->FunctionScript
3168                   Объявляет — UNiagaraNodeFunctionCall* DynamicInputFunctionCall;
3169                   Вызывает FNiagaraStackGraphUtilities::SetDynamicInputForFunctionInput(InputOverridePin, FunctionScript, DynamicInputFunctionCall, OverrideToAdd->GetOverrideNodeId(), OverrideToAdd->GetDynamicValueFunction()->GetFunctionCallNode()->GetFunctionName(), OverrideToAdd->GetDynamicValueFunction()->GetFunctionCallNode()->SelectedScriptVersion)
3171                   Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> DynamicInputInputOverride : OverrideToAdd->GetDynamicValueFunction()->GetInputOverrides())
3173                     Объявляет — FApplyDiffResults AddResults = AddInputOverride(BaseEmitterAdapter, ScratchPadAdapter, OwningScript, *DynamicInputFunctionCall, DynamicInputInputOverride);
3174                     Обновляет Results.bSucceeded операцией &= с AddResults.bSucceeded
3175                     Обновляет Results.bModifiedGraph операцией |= с AddResults.bModifiedGraph
3176                     Вызывает Results.ErrorMessages.Append(AddResults.ErrorMessages)
3180             Иначе
3182               Записывает в Results.bSucceeded значение false
3183               Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("AddPinBasedInputOverrideFailed", "Failed to add input override {0} to function {1} because it was invalid."), FText::FromString(OverrideToAdd->GetInputName()), FText::FromString(TargetFunctionCall.GetFunctionName())))
3187   Записывает в Results.bModifiedGraph значение true
3189 Иначе
3191   Если (OverrideToAdd->GetLocalValueRapidIterationParameter().IsSet())
3193     Объявляет — FNiagaraVariable RapidIterationParameter = FNiagaraStackGraphUtilities::CreateRapidIterationParameter( BaseEmitterAdapter->GetEditableEmitter().Emitter->GetUniqueEmitterName(), OwningScript.GetUsage(), AliasedFunctionInputHandle.GetParameterHandleString(), OverrideToAdd->GetLocalValueRapidIterationParameter().GetValue().GetType());
3195     Объявляет — const uint8* SourceData = OverrideToAdd->GetOwningScript()->RapidIterationParameters.GetParameterData(OverrideToAdd->GetLocalValueRapidIterationParameter().GetValue());
3196     Вызывает OwningScript.Modify()
3197     Объявляет — bool bAddParameterIfMissing = true;
3198     Вызывает OwningScript.RapidIterationParameters.SetParameterData(SourceData, RapidIterationParameter, bAddParameterIfMissing)
3199     Записывает в Results.bSucceeded значение true
3201   Иначе
3201     Если (OverrideToAdd->GetStaticSwitchValue().IsSet())
3203       Объявляет — TArray<UEdGraphPin*> StaticSwitchPins;
3204       Объявляет — TSet<UEdGraphPin*> StaticSwitchPinsHidden;
3205       Объявляет — FCompileConstantResolver ConstantResolver(BaseEmitterAdapter->GetEditableEmitter(), OwningScript.GetUsage());
3206       Вызывает FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(TargetFunctionCall, StaticSwitchPins, StaticSwitchPinsHidden, ConstantResolver)
3207       Объявляет — UEdGraphPin** MatchingStaticSwitchPinPtr = StaticSwitchPins.FindByPredicate([&OverrideToAdd](UEdGraphPin* StaticSwitchPin) { return StaticSwitchPin->PinName == *OverrideToAdd->GetInputName(); });
3208       Если (MatchingStaticSwitchPinPtr != nullptr)
3210         Объявляет — UEdGraphPin* MatchingStaticSwitchPin = *MatchingStaticSwitchPinPtr;
3211         Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
3212         Объявляет — FNiagaraTypeDefinition SwitchType = NiagaraSchema->PinToTypeDefinition(MatchingStaticSwitchPin);
3213         Если (SwitchType == OverrideToAdd->GetType())
3215           Записывает в MatchingStaticSwitchPin->DefaultValue значение OverrideToAdd->GetStaticSwitchValue().GetValue()
3216           Вызывает TargetFunctionCall.MarkNodeRequiresSynchronization(TEXT("Static Switch Value Changed"), true)
3217           Записывает в Results.bModifiedGraph значение true
3218           Записывает в Results.bSucceeded значение true
3220         Иначе
3222           Записывает в Results.bSucceeded значение false
3223           Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("AddStaticInputOverrideFailedWrongTypeFormat", "Failed to add static switch input override {0} to function {1} because a the type of the pin matched by name did not match."), FText::FromString(OverrideToAdd->GetInputName()), FText::FromString(TargetFunctionCall.GetFunctionName())))
3227       Иначе
3229         Объявляет — FNiagaraVariableBase StaticSwitchVariable(OverrideToAdd->GetType(), *OverrideToAdd->GetInputName());
3230         Вызывает TargetFunctionCall.AddOrphanedStaticSwitchPinForDataRetention(StaticSwitchVariable, OverrideToAdd->GetStaticSwitchValue().GetValue())
3231         Записывает в Results.bSucceeded значение true
3234     Иначе
3236       Записывает в Results.bSucceeded значение false
3237       Вызывает Results.ErrorMessages.Add(FText::Format(LOCTEXT("AddParameterBasedInputOverrideFailedFormat", "Failed to add input override {0} to function {1} because it was invalid."), FText::FromString(OverrideToAdd->GetInputName()), FText::FromString(TargetFunctionCall.GetFunctionName())))
3240   Записывает в Results.bModifiedGraph значение false
3242 Возвращает Results
```

<a id="sym-386498"></a>

## FNiagaraScriptMergeManager::AddInputOverride::__anon9414669c1a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3091 · function

```
FNiagaraScriptMergeManager::AddInputOverride::__anon9414669c1a02(UEdGraphNode* Node)
```

Лямбда AST · строки 3091–3091

```
3091 Захват лямбды — [&LinkedFunctionCallNodeId]
3091 Возвращает Node->IsA<UNiagaraNodeFunctionCall>() && Node->NodeGuid == LinkedFunctionCallNodeId
```

<a id="sym-386499"></a>

## FNiagaraScriptMergeManager::AddInputOverride::__anon9414669c1b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3207 · function

```
FNiagaraScriptMergeManager::AddInputOverride::__anon9414669c1b02(UEdGraphPin* StaticSwitchPin)
```

Лямбда AST · строки 3207–3207

```
3207 Захват лямбды — [&OverrideToAdd]
3207 Возвращает StaticSwitchPin->PinName == *OverrideToAdd->GetInputName()
```

<a id="sym-386500"></a>

## FNiagaraScriptMergeManager::CopyPropertiesToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3245 · function

```
void FNiagaraScriptMergeManager::CopyPropertiesToBase(void * BaseDataAddress,const void * OtherDataAddress,TArray<FProperty * > PropertiesToCopy) const
```

AST · строки 3245–3251

```
3247 Перебор — for (FProperty* PropertyToCopy : PropertiesToCopy)
3249   Вызывает PropertyToCopy->CopyCompleteValue(PropertyToCopy->ContainerPtrToValuePtr<void>(BaseDataAddress), PropertyToCopy->ContainerPtrToValuePtr<void>(OtherDataAddress))
```

<a id="sym-386501"></a>

## FNiagaraScriptMergeManager::CopyInstanceScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3253 · function

```
void FNiagaraScriptMergeManager::CopyInstanceScratchPadScripts(const FVersionedNiagaraEmitter & MergedInstance,FVersionedNiagaraEmitterData * SourceInstance) const
```

AST · строки 3253–3262

```
3255 Объявляет — TObjectPtr<UNiagaraScratchPadContainer> ScratchPadContainer = MergedInstance.GetEmitterData()->ScratchPads;
3256 Перебор — for (UNiagaraScript* SourceScratchPadScript : SourceInstance->ScratchPads->Scripts)
3258   Объявляет — FName UniqueObjectName = FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraScript>(ScratchPadContainer, SourceScratchPadScript->GetName());
3259   Объявляет — UNiagaraScript* MergedInstanceScratchPadScript = CastChecked<UNiagaraScript>(StaticDuplicateObject(SourceScratchPadScript, ScratchPadContainer, UniqueObjectName));
3260   Вызывает ScratchPadContainer->Scripts.Add(MergedInstanceScratchPadScript)
```

<a id="sym-386502"></a>

## FNiagaraScriptMergeManager::ApplyScriptStackDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3264 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyScriptStackDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraScriptStackDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

AST · строки 3264–3452

```
3271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyScriptStackDiff)
3273 Объявляет — FApplyDiffResults Results;
3275 Если (DiffResults.IsEmpty())
3277   Записывает в Results.bSucceeded значение true
3278   Записывает в Results.bModifiedGraph значение false
3279   Возвращает Results
3282 Операция — struct FAddInputOverrideActionData { UNiagaraNodeFunctionCall* TargetFunctionCall; TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> OverrideToAdd; }
3289 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> RemoveModules;
3290 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> AddModules;
3291 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>> RemoveInputOverrides;
3292 Объявляет — TArray<FAddInputOverrideActionData> AddInputOverrideActionDatas;
3293 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> EnableModules;
3294 Объявляет — TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> DisableModules;
3296 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> RemovedModule : DiffResults.RemovedBaseModules)
3298   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> MatchingModuleAdapter = BaseScriptStackAdapter->GetModuleFunctionById(RemovedModule->GetFunctionCallNode()->NodeGuid);
3299   Если (MatchingModuleAdapter.IsValid())
3301     Если (bNoParentAtLastMerge)
3306       Вызывает DisableModules.Add(MatchingModuleAdapter.ToSharedRef())
3308     Иначе
3310       Вызывает RemoveModules.Add(MatchingModuleAdapter.ToSharedRef())
3315 Вызывает AddModules.Append(DiffResults.AddedOtherModules)
3317 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> RemovedInputOverrideAdapter : DiffResults.RemovedBaseInputOverrides)
3319   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraStackGraphUtilities::RemovedInputOverrideAdapter)
3321   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> MatchingModuleAdapter = BaseScriptStackAdapter->GetModuleFunctionById(RemovedInputOverrideAdapter->GetOwningFunctionCall()->NodeGuid);
3322   Если (MatchingModuleAdapter.IsValid())
3324     Объявляет — TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> MatchingInputOverrideAdapter = MatchingModuleAdapter->GetInputOverrideByInputNameAndType(RemovedInputOverrideAdapter->GetInputName(), RemovedInputOverrideAdapter->GetType());
3326     Если (MatchingInputOverrideAdapter.IsValid())
3328       Вызывает RemoveInputOverrides.Add(MatchingInputOverrideAdapter.ToSharedRef())
3333 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> AddedInputOverrideAdapter : DiffResults.AddedOtherInputOverrides)
3335   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraStackGraphUtilities::AddedInputOverrideAdapter)
3337   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> MatchingModuleAdapter = BaseScriptStackAdapter->GetModuleFunctionById(AddedInputOverrideAdapter->GetOwningFunctionCall()->NodeGuid);
3338   Если (MatchingModuleAdapter.IsValid())
3340     Объявляет — TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> MatchingInputOverrideAdapter = MatchingModuleAdapter->GetInputOverrideByInputNameAndType(AddedInputOverrideAdapter->GetInputName(), AddedInputOverrideAdapter->GetType());
3342     Если (MatchingInputOverrideAdapter.IsValid())
3344       Вызывает RemoveInputOverrides.AddUnique(MatchingInputOverrideAdapter.ToSharedRef())
3347     Объявляет — FAddInputOverrideActionData AddInputOverrideActionData;
3348     Записывает в AddInputOverrideActionData.TargetFunctionCall значение MatchingModuleAdapter->GetFunctionCallNode()
3349     Записывает в AddInputOverrideActionData.OverrideToAdd значение AddedInputOverrideAdapter
3350     Вызывает AddInputOverrideActionDatas.Add(AddInputOverrideActionData)
3354 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> ModifiedInputOverrideAdapter : DiffResults.ModifiedOtherInputOverrides)
3356   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraStackGraphUtilities::ModifiedInputOverrideAdapter)
3358   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> MatchingModuleAdapter = BaseScriptStackAdapter->GetModuleFunctionById(ModifiedInputOverrideAdapter->GetOwningFunctionCall()->NodeGuid);
3359   Если (MatchingModuleAdapter.IsValid())
3361     Объявляет — TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> MatchingInputOverrideAdapter = MatchingModuleAdapter->GetInputOverrideByInputNameAndType(ModifiedInputOverrideAdapter->GetInputName(), ModifiedInputOverrideAdapter->GetType());
3363     Если (MatchingInputOverrideAdapter.IsValid())
3365       Вызывает RemoveInputOverrides.AddUnique(MatchingInputOverrideAdapter.ToSharedRef())
3368     Объявляет — FAddInputOverrideActionData AddInputOverrideActionData;
3369     Записывает в AddInputOverrideActionData.TargetFunctionCall значение MatchingModuleAdapter->GetFunctionCallNode()
3370     Записывает в AddInputOverrideActionData.OverrideToAdd значение ModifiedInputOverrideAdapter
3371     Вызывает AddInputOverrideActionDatas.Add(AddInputOverrideActionData)
3375 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> EnabledChangedModule : DiffResults.EnabledChangedOtherModules)
3377   Объявляет — TSharedPtr<FNiagaraStackFunctionMergeAdapter> MatchingModuleAdapter = BaseScriptStackAdapter->GetModuleFunctionById(EnabledChangedModule->GetFunctionCallNode()->NodeGuid);
3378   Если (MatchingModuleAdapter.IsValid())
3380     Если (EnabledChangedModule->GetFunctionCallNode()->IsNodeEnabled())
3382       Вызывает EnableModules.Add(MatchingModuleAdapter.ToSharedRef())
3384     Иначе
3386       Вызывает DisableModules.Add(MatchingModuleAdapter.ToSharedRef())
3392 Если (DiffResults.ChangedOtherUsage.IsSet())
3394   Вызывает BaseScriptStackAdapter->GetScript()->SetUsage(DiffResults.ChangedOtherUsage.GetValue())
3395   Вызывает BaseScriptStackAdapter->GetOutputNode()->SetUsage(DiffResults.ChangedOtherUsage.GetValue())
3399 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> RemoveModule : RemoveModules)
3401   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraStackGraphUtilities::RemoveModuleFromStack)
3403   Объявляет — bool bRemoveResults = FNiagaraStackGraphUtilities::RemoveModuleFromStack(*BaseScriptStackAdapter->GetScript(), *RemoveModule->GetFunctionCallNode());
3404   Если (bRemoveResults == false)
3406     Записывает в Results.bSucceeded значение false
3407     Вызывает Results.ErrorMessages.Add(LOCTEXT("RemoveModuleFailedMessage", "Failed to remove module while applying diff"))
3409   Иначе
3411     Записывает в Results.bModifiedGraph значение true
3415 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> AddModuleAdapter : AddModules)
3417   Объявляет — FApplyDiffResults AddModuleResults = AddModule(BaseEmitterAdapter, ScratchPadAdapter, *BaseScriptStackAdapter->GetScript(), *BaseScriptStackAdapter->GetOutputNode(), AddModuleAdapter);
3418   Обновляет Results.bSucceeded операцией &= с AddModuleResults.bSucceeded
3419   Обновляет Results.bModifiedGraph операцией |= с AddModuleResults.bModifiedGraph
3420   Вызывает Results.ErrorMessages.Append(AddModuleResults.ErrorMessages)
3423 Перебор — for (TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> RemoveInputOverrideItem : RemoveInputOverrides)
3425   Объявляет — FApplyDiffResults RemoveInputOverrideResults = RemoveInputOverride(*BaseScriptStackAdapter->GetScript(), RemoveInputOverrideItem);
3426   Обновляет Results.bSucceeded операцией &= с RemoveInputOverrideResults.bSucceeded
3427   Обновляет Results.bModifiedGraph операцией |= с RemoveInputOverrideResults.bModifiedGraph
3428   Вызывает Results.ErrorMessages.Append(RemoveInputOverrideResults.ErrorMessages)
3431 Перебор — for (const FAddInputOverrideActionData& AddInputOverrideActionData : AddInputOverrideActionDatas)
3433   Объявляет — FApplyDiffResults AddInputOverrideResults = AddInputOverride(BaseEmitterAdapter, ScratchPadAdapter, *BaseScriptStackAdapter->GetScript(), *AddInputOverrideActionData.TargetFunctionCall, AddInputOverrideActionData.OverrideToAdd.ToSharedRef());
3435   Обновляет Results.bSucceeded операцией &= с AddInputOverrideResults.bSucceeded
3436   Обновляет Results.bModifiedGraph операцией |= с AddInputOverrideResults.bModifiedGraph
3437   Вызывает Results.ErrorMessages.Append(AddInputOverrideResults.ErrorMessages)
3441 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::SetModuleIsEnabled)
3442 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> EnableModule : EnableModules)
3444   Вызывает FNiagaraStackGraphUtilities::SetModuleIsEnabled(*EnableModule->GetFunctionCallNode(), true)
3446 Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> DisableModule : DisableModules)
3448   Вызывает FNiagaraStackGraphUtilities::SetModuleIsEnabled(*DisableModule->GetFunctionCallNode(), false)
3451 Возвращает Results
```

<a id="sym-386503"></a>

## FNiagaraScriptMergeManager::ApplyEventHandlerDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3454 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyEventHandlerDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

AST · строки 3454–3562

```
3460 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyEventHandlerDiff)
3462 Объявляет — FApplyDiffResults Results;
3463 Если (DiffResults.RemovedBaseEventHandlers.Num() > 0)
3466   Записывает в Results.bSucceeded значение false
3467   Записывает в Results.bModifiedGraph значение false
3468   Вызывает Results.ErrorMessages.Add(LOCTEXT("RemovedEventHandlersUnsupported", "Apply diff failed, removed event handlers are currently unsupported."))
3469   Возвращает Results
3473 Перебор — for (const FNiagaraModifiedEventHandlerDiffResults& ModifiedEventHandler : DiffResults.ModifiedEventHandlers)
3475   Если (ModifiedEventHandler.OtherAdapter->GetEventScriptProperties() == nullptr)
3477     Записывает в Results.bSucceeded значение false
3478     Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingModifiedEventPropertiesFormat", "Apply diff failed.  The modified event handler with id: {0} was missing it's event properties."), FText::FromString(ModifiedEventHandler.OtherAdapter->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3482   Иначе
3482     Если (ModifiedEventHandler.OtherAdapter->GetOutputNode() == nullptr)
3484       Записывает в Results.bSucceeded значение false
3485       Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingModifiedEventOutputNodeFormat", "Apply diff failed.  The modified event handler with id: {0} was missing it's output node."), FText::FromString(ModifiedEventHandler.OtherAdapter->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3489     Иначе
3491       Объявляет — TSharedPtr<FNiagaraEventHandlerMergeAdapter> MatchingBaseEventHandlerAdapter = BaseEmitterAdapter->GetEventHandler(ModifiedEventHandler.OtherAdapter->GetUsageId());
3492       Если (MatchingBaseEventHandlerAdapter.IsValid())
3494         Если (ModifiedEventHandler.ChangedProperties.Num() > 0)
3496           Вызывает CopyPropertiesToBase(MatchingBaseEventHandlerAdapter->GetEditableEventScriptProperties(), ModifiedEventHandler.OtherAdapter->GetEditableEventScriptProperties(), ModifiedEventHandler.ChangedProperties)
3498         Если (ModifiedEventHandler.ScriptDiffResults.IsEmpty() == false)
3500           Объявляет — FApplyDiffResults ApplyEventHandlerStackDiffResults = ApplyScriptStackDiff( BaseEmitterAdapter, MatchingBaseEventHandlerAdapter->GetEventStack().ToSharedRef(), ScratchPadAdapter, ModifiedEventHandler.ScriptDiffResults, bNoParentAtLastMerge);
3503           Обновляет Results.bSucceeded операцией &= с ApplyEventHandlerStackDiffResults.bSucceeded
3504           Обновляет Results.bModifiedGraph операцией |= с ApplyEventHandlerStackDiffResults.bModifiedGraph
3505           Вызывает Results.ErrorMessages.Append(ApplyEventHandlerStackDiffResults.ErrorMessages)
3511 Объявляет — UNiagaraScriptSource* EmitterSource = CastChecked<UNiagaraScriptSource>(BaseEmitterAdapter->GetEditableEmitter().GetEmitterData()->GraphSource);
3512 Объявляет — UNiagaraGraph* EmitterGraph = EmitterSource->NodeGraph;
3513 Перебор — for (TSharedRef<FNiagaraEventHandlerMergeAdapter> AddedEventHandler : DiffResults.AddedOtherEventHandlers)
3515   Если (AddedEventHandler->GetEventScriptProperties() == nullptr)
3517     Записывает в Results.bSucceeded значение false
3518     Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingAddedEventPropertiesFormat", "Apply diff failed.  The added event handler with id: {0} was missing it's event properties."), FText::FromString(AddedEventHandler->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3522   Иначе
3522     Если (AddedEventHandler->GetOutputNode() == nullptr)
3524       Записывает в Results.bSucceeded значение false
3525       Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingAddedEventOutputNodeFormat", "Apply diff failed.  The added event handler with id: {0} was missing it's output node."), FText::FromString(AddedEventHandler->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3529     Иначе
3531       Объявляет — FVersionedNiagaraEmitter BaseEmitter = BaseEmitterAdapter->GetEditableEmitter();
3532       Объявляет — FNiagaraEventScriptProperties AddedEventScriptProperties = *AddedEventHandler->GetEventScriptProperties();
3533       Записывает в AddedEventScriptProperties.Script значение NewObject<UNiagaraScript>(BaseEmitter.Emitter, MakeUniqueObjectName(BaseEmitter.Emitter, UNiagaraScript::StaticClass(), "EventScript"), RF_Transactional)
3535       Вызывает AddedEventScriptProperties.Script->SetUsage(ENiagaraScriptUsage::ParticleEventScript)
3536       Вызывает AddedEventScriptProperties.Script->SetUsageId(AddedEventHandler->GetUsageId())
3537       Вызывает AddedEventScriptProperties.Script->SetLatestSource(EmitterSource)
3538       Вызывает BaseEmitter.Emitter->AddEventHandler(AddedEventScriptProperties, BaseEmitter.Version)
3540       Объявляет — FGuid PreferredOutputNodeGuid = AddedEventHandler->GetOutputNode()->NodeGuid;
3541       Объявляет — FGuid PreferredInputNodeGuid = AddedEventHandler->GetInputNode()->NodeGuid;
3542       Объявляет — UNiagaraNodeOutput* EventOutputNode = FNiagaraStackGraphUtilities::ResetGraphForOutput(*EmitterGraph, ENiagaraScriptUsage::ParticleEventScript, AddedEventScriptProperties.Script->GetUsageId(), PreferredOutputNodeGuid, PreferredInputNodeGuid);
3543       Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleAdapter : AddedEventHandler->GetEventStack()->GetModuleFunctions())
3545         Объявляет — FApplyDiffResults AddModuleResults = AddModule(BaseEmitterAdapter, ScratchPadAdapter, *AddedEventScriptProperties.Script, *EventOutputNode, ModuleAdapter);
3546         Обновляет Results.bSucceeded операцией &= с AddModuleResults.bSucceeded
3547         Вызывает Results.ErrorMessages.Append(AddModuleResults.ErrorMessages)
3551       Объявляет — UNiagaraScriptSource* AddedEventScriptSourceFromDiff = Cast<UNiagaraScriptSource>(AddedEventHandler->GetEventScriptProperties()->Script->GetLatestSource());
3552       Объявляет — UNiagaraGraph* AddedEventScriptGraphFromDiff = AddedEventScriptSourceFromDiff->NodeGraph;
3553       Объявляет — FGuid ScriptBaseIdFromDiff = AddedEventScriptGraphFromDiff->GetBaseId(ENiagaraScriptUsage::ParticleEventScript, AddedEventHandler->GetUsageId());
3554       Объявляет — UNiagaraScriptSource* AddedEventScriptSource = Cast<UNiagaraScriptSource>(AddedEventScriptProperties.Script->GetLatestSource());
3555       Объявляет — UNiagaraGraph* AddedEventScriptGraph = AddedEventScriptSource->NodeGraph;
3556       Вызывает AddedEventScriptGraph->ForceBaseId(ENiagaraScriptUsage::ParticleEventScript, AddedEventHandler->GetUsageId(), ScriptBaseIdFromDiff)
3558       Записывает в Results.bModifiedGraph значение true
3561 Возвращает Results
```

<a id="sym-386504"></a>

## FNiagaraScriptMergeManager::ApplySimulationStageDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3564 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplySimulationStageDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

AST · строки 3564–3675

```
3570 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplySimulationStageDiff)
3572 Объявляет — FApplyDiffResults Results;
3573 Если (DiffResults.RemovedBaseSimulationStages.Num() > 0)
3575   Записывает в Results.bSucceeded значение false
3576   Записывает в Results.bModifiedGraph значение false
3578   Вызывает Results.ErrorMessages.Add(LOCTEXT("RemovedSimulationStagesUnsupported", "Apply diff failed, removed shader stages are currently unsupported."))
3579   Возвращает Results
3582 Перебор — for (const FNiagaraModifiedSimulationStageDiffResults& ModifiedSimulationStage : DiffResults.ModifiedSimulationStages)
3584   Если (ModifiedSimulationStage.OtherAdapter->GetSimulationStage() == nullptr)
3586     Записывает в Results.bSucceeded значение false
3587     Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingModifiedSimulationStageObjectFormat", "Apply diff failed.  The modified shader stage with id: {0} was missing it's shader stage object."), FText::FromString(ModifiedSimulationStage.OtherAdapter->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3591   Иначе
3591     Если (ModifiedSimulationStage.OtherAdapter->GetOutputNode() == nullptr)
3593       Записывает в Results.bSucceeded значение false
3594       Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingModifiedSimulationStageOutputNodeFormat", "Apply diff failed.  The modified shader stage with id: {0} was missing it's output node."), FText::FromString(ModifiedSimulationStage.OtherAdapter->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3598     Иначе
3600       Объявляет — TSharedPtr<FNiagaraSimulationStageMergeAdapter> MatchingBaseSimulationStageAdapter = BaseEmitterAdapter->GetSimulationStage(ModifiedSimulationStage.OtherAdapter->GetUsageId());
3601       Если (MatchingBaseSimulationStageAdapter.IsValid())
3603         Если (ModifiedSimulationStage.ChangedProperties.Num() > 0)
3605           Вызывает CopyPropertiesToBase(MatchingBaseSimulationStageAdapter->GetEditableSimulationStage(), ModifiedSimulationStage.OtherAdapter->GetEditableSimulationStage(), ModifiedSimulationStage.ChangedProperties)
3607         Если (ModifiedSimulationStage.ScriptDiffResults.IsEmpty() == false)
3609           Объявляет — FApplyDiffResults ApplySimulationStageStackDiffResults = ApplyScriptStackDiff( BaseEmitterAdapter, MatchingBaseSimulationStageAdapter->GetSimulationStageStack().ToSharedRef(), ScratchPadAdapter, ModifiedSimulationStage.ScriptDiffResults, bNoParentAtLastMerge);
3612           Обновляет Results.bSucceeded операцией &= с ApplySimulationStageStackDiffResults.bSucceeded
3613           Обновляет Results.bModifiedGraph операцией |= с ApplySimulationStageStackDiffResults.bModifiedGraph
3614           Вызывает Results.ErrorMessages.Append(ApplySimulationStageStackDiffResults.ErrorMessages)
3620 Объявляет — FVersionedNiagaraEmitterData* BaseEmitterData = BaseEmitterAdapter->GetEditableEmitter().GetEmitterData();
3621 Объявляет — UNiagaraScriptSource* EmitterSource = CastChecked<UNiagaraScriptSource>(BaseEmitterData->GraphSource);
3622 Объявляет — UNiagaraGraph* EmitterGraph = EmitterSource->NodeGraph;
3623 Перебор — for (TSharedRef<FNiagaraSimulationStageMergeAdapter> AddedOtherSimulationStage : DiffResults.AddedOtherSimulationStages)
3625   Если (AddedOtherSimulationStage->GetSimulationStage() == nullptr)
3627     Записывает в Results.bSucceeded значение false
3628     Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingAddedSimulationStageObjectFormat", "Apply diff failed.  The added shader stage with id: {0} was missing it's shader stage object."), FText::FromString(AddedOtherSimulationStage->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3632   Иначе
3632     Если (AddedOtherSimulationStage->GetOutputNode() == nullptr)
3634       Записывает в Results.bSucceeded значение false
3635       Вызывает Results.ErrorMessages.Add(FText::Format( LOCTEXT("MissingAddedSimulationStageOutputNodeFormat", "Apply diff failed.  The added shader stage with id: {0} was missing it's output node."), FText::FromString(AddedOtherSimulationStage->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens))))
3639     Иначе
3641       Объявляет — UNiagaraEmitter* BaseEmitter = BaseEmitterAdapter->GetEditableEmitter().Emitter;
3642       Объявляет — UNiagaraSimulationStageBase* AddedSimulationStage = CastChecked<UNiagaraSimulationStageBase>(StaticDuplicateObject(AddedOtherSimulationStage->GetSimulationStage(), BaseEmitter));
3643       Записывает в AddedSimulationStage->Script значение NewObject<UNiagaraScript>(AddedSimulationStage, MakeUniqueObjectName(AddedSimulationStage, UNiagaraScript::StaticClass(), "SimulationStage"), RF_Transactional)
3645       Вызывает AddedSimulationStage->Script->SetUsage(ENiagaraScriptUsage::ParticleSimulationStageScript)
3646       Вызывает AddedSimulationStage->Script->SetUsageId(AddedOtherSimulationStage->GetUsageId())
3647       Вызывает AddedSimulationStage->Script->SetLatestSource(EmitterSource)
3648       Вызывает BaseEmitter->AddSimulationStage(AddedSimulationStage, BaseEmitterAdapter->GetEditableEmitter().Version)
3650       Объявляет — int32 TargetIndex = FMath::Min(AddedOtherSimulationStage->GetSimulationStageIndex(), BaseEmitterData->GetSimulationStages().Num() - 1);
3651       Вызывает BaseEmitter->MoveSimulationStageToIndex(AddedSimulationStage, TargetIndex, BaseEmitterAdapter->GetEditableEmitter().Version)
3653       Объявляет — FGuid PreferredOutputNodeGuid = AddedOtherSimulationStage->GetOutputNode()->NodeGuid;
3654       Объявляет — FGuid PreferredInputNodeGuid = AddedOtherSimulationStage->GetInputNode()->NodeGuid;
3655       Объявляет — UNiagaraNodeOutput* SimulationStageOutputNode = FNiagaraStackGraphUtilities::ResetGraphForOutput(*EmitterGraph, ENiagaraScriptUsage::ParticleSimulationStageScript, AddedSimulationStage->Script->GetUsageId(), PreferredOutputNodeGuid, PreferredInputNodeGuid);
3656       Перебор — for (TSharedRef<FNiagaraStackFunctionMergeAdapter> ModuleAdapter : AddedOtherSimulationStage->GetSimulationStageStack()->GetModuleFunctions())
3658         Объявляет — FApplyDiffResults AddModuleResults = AddModule(BaseEmitterAdapter, ScratchPadAdapter, *AddedSimulationStage->Script, *SimulationStageOutputNode, ModuleAdapter);
3659         Обновляет Results.bSucceeded операцией &= с AddModuleResults.bSucceeded
3660         Вызывает Results.ErrorMessages.Append(AddModuleResults.ErrorMessages)
3664       Объявляет — UNiagaraScriptSource* AddedSimulationStageSourceFromDiff = Cast<UNiagaraScriptSource>(AddedOtherSimulationStage->GetSimulationStage()->Script->GetLatestSource());
3665       Объявляет — UNiagaraGraph* AddedSimulationStageGraphFromDiff = AddedSimulationStageSourceFromDiff->NodeGraph;
3666       Объявляет — FGuid ScriptBaseIdFromDiff = AddedSimulationStageGraphFromDiff->GetBaseId(ENiagaraScriptUsage::ParticleSimulationStageScript, AddedOtherSimulationStage->GetUsageId());
3667       Объявляет — UNiagaraScriptSource* AddedSimulationStageSource = Cast<UNiagaraScriptSource>(AddedSimulationStage->Script->GetLatestSource());
3668       Объявляет — UNiagaraGraph* AddedSimulationStageGraph = AddedSimulationStageSource->NodeGraph;
3669       Вызывает AddedSimulationStageGraph->ForceBaseId(ENiagaraScriptUsage::ParticleSimulationStageScript, AddedOtherSimulationStage->GetUsageId(), ScriptBaseIdFromDiff)
3671       Записывает в Results.bModifiedGraph значение true
3674 Возвращает Results
```

<a id="sym-386505"></a>

## FNiagaraScriptMergeManager::ApplyRendererDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3677 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyRendererDiff(const FVersionedNiagaraEmitter & BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

AST · строки 3677–3741

```
3679 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyRendererDiff)
3681 Объявляет — TArray<UNiagaraRendererProperties*> RenderersToRemove;
3682 Объявляет — TArray<UNiagaraRendererProperties*> RenderersToAdd;
3683 Объявляет — TArray<UNiagaraRendererProperties*> RenderersToDisable;
3684 Объявляет — FVersionedNiagaraEmitterData* BaseEmitterData = BaseEmitter.GetEmitterData();
3686 Перебор — for (TSharedRef<FNiagaraRendererMergeAdapter> RemovedRenderer : DiffResults.RemovedBaseRenderers)
3688   Объявляет — auto FindRendererByMergeId = [=](UNiagaraRendererProperties* Renderer) { return Renderer->GetMergeId() == RemovedRenderer->GetRenderer()->GetMergeId(); };
3689   Объявляет — UNiagaraRendererProperties* const* MatchingRendererPtr = BaseEmitterData->GetRenderers().FindByPredicate(FindRendererByMergeId);
3690   Если (MatchingRendererPtr != nullptr)
3692     Если (bNoParentAtLastMerge)
3697       Вызывает RenderersToDisable.Add(*MatchingRendererPtr)
3699     Иначе
3701       Вызывает RenderersToRemove.Add(*MatchingRendererPtr)
3706 Перебор — for (TSharedRef<FNiagaraRendererMergeAdapter> AddedRenderer : DiffResults.AddedOtherRenderers)
3708   Вызывает RenderersToAdd.Add(Cast<UNiagaraRendererProperties>(StaticDuplicateObject(AddedRenderer->GetRenderer(), BaseEmitter.Emitter)))
3711 Перебор — for (TSharedRef<FNiagaraRendererMergeAdapter> ModifiedRenderer : DiffResults.ModifiedOtherRenderers)
3713   Объявляет — auto FindRendererByMergeId = [=](UNiagaraRendererProperties* Renderer) { return Renderer->GetMergeId() == ModifiedRenderer->GetRenderer()->GetMergeId(); };
3714   Объявляет — UNiagaraRendererProperties*const* MatchingRendererPtr = BaseEmitterData->GetRenderers().FindByPredicate(FindRendererByMergeId);
3715   Если (MatchingRendererPtr != nullptr)
3717     Вызывает RenderersToRemove.Add(*MatchingRendererPtr)
3718     Вызывает RenderersToAdd.Add(Cast<UNiagaraRendererProperties>(StaticDuplicateObject(ModifiedRenderer->GetRenderer(), BaseEmitter.Emitter)))
3722 Перебор — for (UNiagaraRendererProperties* RendererToRemove : RenderersToRemove)
3724   Вызывает BaseEmitter.Emitter->RemoveRenderer(RendererToRemove, BaseEmitter.Version)
3727 Перебор — for (UNiagaraRendererProperties* RendererToAdd : RenderersToAdd)
3729   Вызывает BaseEmitter.Emitter->AddRenderer(RendererToAdd, BaseEmitter.Version)
3732 Перебор — for (UNiagaraRendererProperties* RendererToDisable : RenderersToDisable)
3734   Записывает в RendererToDisable->bIsEnabled значение false
3737 Объявляет — FApplyDiffResults Results;
3738 Записывает в Results.bSucceeded значение true
3739 Записывает в Results.bModifiedGraph значение false
3740 Возвращает Results
```

<a id="sym-386506"></a>

## FNiagaraScriptMergeManager::ApplyRendererDiff::__anon9414669c1c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3688 · function

```
FNiagaraScriptMergeManager::ApplyRendererDiff::__anon9414669c1c02(UNiagaraRendererProperties* Renderer)
```

Лямбда AST · строки 3688–3688

```
3688 Захват лямбды — [=]
3688 Возвращает Renderer->GetMergeId() == RemovedRenderer->GetRenderer()->GetMergeId()
```

<a id="sym-386507"></a>

## FNiagaraScriptMergeManager::ApplyRendererDiff::__anon9414669c1d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3713 · function

```
FNiagaraScriptMergeManager::ApplyRendererDiff::__anon9414669c1d02(UNiagaraRendererProperties* Renderer)
```

Лямбда AST · строки 3713–3713

```
3713 Захват лямбды — [=]
3713 Возвращает Renderer->GetMergeId() == ModifiedRenderer->GetRenderer()->GetMergeId()
```

<a id="sym-386508"></a>

## FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3743 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff(const FVersionedNiagaraEmitter & BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 3743–3845

```
3745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff)
3747 Объявляет — FVersionedNiagaraEmitterData* BaseEmitterData = BaseEmitter.GetEmitterData();
3748 Объявляет — UNiagaraEmitterEditorData* EditorData = Cast<UNiagaraEmitterEditorData>(BaseEmitterData->GetEditorData());
3751 Если (EditorData == nullptr)
3753   Объявляет — FApplyDiffResults Results;
3754   Записывает в Results.bSucceeded значение false
3755   Записывает в Results.bModifiedGraph значение false
3756   Возвращает Results
3759 Вызывает check(EditorData != GetDefault<UNiagaraEmitterEditorData>())
3760 Вызывает check(EditorData->GetOuter() == BaseEmitter.Emitter)
3762 Вызывает EditorData->Modify()
3764 Объявляет — UHierarchyRoot* BaseRoot = EditorData->GetSummaryRoot();
3767 Перебор — for (const UHierarchySection* AddedOtherSection : DiffResults.AddedSummarySectionsInOther)
3769   Вызывает BaseRoot->DuplicateSectionFromOtherRoot(*AddedOtherSection)
3772 Перебор — for (const UHierarchyElement* AddedInput : DiffResults.AddedSummaryEntriesInOther)
3774   Если (UHierarchyElement* SummaryItemParent = AddedInput->GetTypedOuter<UHierarchyElement>())
3776     Объявляет — FHierarchyElementIdentity ParentIdentity = SummaryItemParent->GetPersistentIdentity();
3778     Если (ParentIdentity.IsValid())
3780       Объявляет — const bool bParentIsRoot = SummaryItemParent->IsA<UHierarchyRoot>();
3782       Если (bParentIsRoot)
3789         Если (BaseRoot->FindChildWithIdentity(AddedInput->GetPersistentIdentity(), false) == nullptr)
3791           Объявляет — UHierarchyElement* NewChild = BaseRoot->CopyAndAddItemAsChild(*AddedInput);
3792           Вызывает NewChild->GetChildrenMutable().Empty()
3794           Если (FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = NewChild->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>())
3796             Если (SectionAssociation->Section.IsValid())
3798               Объявляет — const TObjectPtr<UHierarchySection>* NewSection = BaseRoot->GetSectionData().FindByPredicate([OriginalSection = SectionAssociation->Section](UHierarchySection* SectionCandidate) { return SectionCandidate->GetSectionName().IsEqual(OriginalSection->GetSectionName()); });
3803               Если (NewSection)
3805                 Записывает в SectionAssociation->Section значение (*NewSection)
3811       Иначе
3816         Если (BaseRoot->FindChildWithIdentity(AddedInput->GetPersistentIdentity(), true) == nullptr)
3818           Объявляет — UHierarchyElement* NewChild = BaseRoot->CopyAndAddItemUnderParentIdentity(*AddedInput, ParentIdentity);
3821           Если (NewChild == nullptr)
3823             Вызывает UE_LOGF(LogNiagaraEditor, Log, "Item %ls could not be added during merge process", *AddedInput->ToString())
3825           Иначе
3828             Вызывает NewChild->GetChildrenMutable().Empty()
3836 Если (DiffResults.NewShouldShowSummaryViewValue.IsSet())
3838   Вызывает EditorData->SetShowSummaryView(DiffResults.NewShouldShowSummaryViewValue.GetValue())
3841 Объявляет — FApplyDiffResults Results;
3842 Записывает в Results.bSucceeded значение true
3843 Записывает в Results.bModifiedGraph значение false
3844 Возвращает Results
```

<a id="sym-386509"></a>

## FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff::__anon9414669c1e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3799 · function

```
FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff::__anon9414669c1e02(UHierarchySection* SectionCandidate)
```

Лямбда AST · строки 3799–3801

```
3798 Захват лямбды — [OriginalSection = SectionAssociation->Section]
3800 Возвращает SectionCandidate->GetSectionName().IsEqual(OriginalSection->GetSectionName())
```

<a id="sym-386510"></a>

## FNiagaraScriptMergeManager::ApplyStackEntryDisplayNameDiffs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3847 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyStackEntryDisplayNameDiffs(FVersionedNiagaraEmitter BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 3847–3864

```
3849 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyStackEntryDisplayNameDiffs)
3850 Если (DiffResults.ModifiedStackEntryDisplayNames.Num() > 0)
3852   Объявляет — UNiagaraEmitterEditorData* EditorData = Cast<UNiagaraEmitterEditorData>(BaseEmitter.GetEmitterData()->GetEditorData());
3854   Перебор — for (auto& Pair : DiffResults.ModifiedStackEntryDisplayNames)
3856     Вызывает EditorData->GetStackEditorData().SetStackEntryDisplayName(Pair.Key, Pair.Value)
3860 Объявляет — FApplyDiffResults Results;
3861 Записывает в Results.bSucceeded значение true
3862 Записывает в Results.bModifiedGraph значение false
3863 Возвращает Results
```

<a id="sym-386511"></a>

## FNiagaraScriptMergeManager::ApplyStackNoteDiffs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3866 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults FNiagaraScriptMergeManager::ApplyStackNoteDiffs(FVersionedNiagaraEmitter BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

AST · строки 3866–3884

```
3868 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNiagaraScriptMergeManager::ApplyStackNoteDiffs)
3869 Если (DiffResults.AddedOrModifiedStackNotesInOther.Num() > 0)
3871   Если (UNiagaraEmitterEditorData* EmitterEditorData = Cast<UNiagaraEmitterEditorData>(BaseEmitter.GetEmitterData()->GetEditorData()))
3873     Перебор — for(const auto& Pair : DiffResults.AddedOrModifiedStackNotesInOther)
3875       Вызывает EmitterEditorData->GetStackEditorData().AddOrReplaceStackNote(Pair.Key, Pair.Value, false)
3880 Объявляет — FApplyDiffResults Results;
3881 Записывает в Results.bSucceeded значение true
3882 Записывает в Results.bModifiedGraph значение false
3883 Возвращает Results
```

<a id="sym-386512"></a>

## FNiagaraScriptMergeManager::FindOrAddMergeAdapterCacheForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3886 · function

```
FNiagaraScriptMergeManager::FCachedMergeAdapter * FNiagaraScriptMergeManager::FindOrAddMergeAdapterCacheForEmitter(const FVersionedNiagaraEmitter & VersionedEmitter)
```

AST · строки 3886–3903

```
3888 Объявляет — FCachedMergeAdapter* CachedMergeAdapter = CachedMergeAdapters.Find(VersionedEmitter);
3889 Если (CachedMergeAdapter == nullptr)
3891   Записывает в CachedMergeAdapter значение &CachedMergeAdapters.Add(VersionedEmitter)
3893 Иначе
3895   Если (CachedMergeAdapter->ChangeId != VersionedEmitter.Emitter->GetChangeId())
3897     Записывает в CachedMergeAdapter->ChangeId значение VersionedEmitter.Emitter->GetChangeId()
3898     Вызывает CachedMergeAdapter->EmitterMergeAdapter.Reset()
3899     Вызывает CachedMergeAdapter->ScratchPadMergeAdapter.Reset()
3902 Возвращает CachedMergeAdapter
```

<a id="sym-386513"></a>

## FNiagaraScriptMergeManager::ClearMergeAdapterCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3905 · function

```
void FNiagaraScriptMergeManager::ClearMergeAdapterCache()
```

Передаёт управление CachedMergeAdapters.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3905–3908

```
3907 Вызывает CachedMergeAdapters.Empty()
```

<a id="sym-386514"></a>

## FNiagaraScriptMergeManager::GetEmitterMergeAdapterUsingCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3910 · function

```
TSharedRef<FNiagaraEmitterMergeAdapter> FNiagaraScriptMergeManager::GetEmitterMergeAdapterUsingCache(const FVersionedNiagaraEmitter & Emitter)
```

AST · строки 3910–3921

```
3912 Объявляет — FCachedMergeAdapter* CachedMergeAdapter = FindOrAddMergeAdapterCacheForEmitter(Emitter);
3914 Если (CachedMergeAdapter->EmitterMergeAdapter.IsValid() == false || CachedMergeAdapter->EmitterMergeAdapter->GetEditableEmitter().Emitter == nullptr)
3917   Записывает в CachedMergeAdapter->EmitterMergeAdapter значение MakeShared<FNiagaraEmitterMergeAdapter>(Emitter)
3920 Возвращает CachedMergeAdapter->EmitterMergeAdapter.ToSharedRef()
```

<a id="sym-386515"></a>

## FNiagaraScriptMergeManager::GetScratchPadMergeAdapterUsingCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.cpp, строка 3923 · function

```
TSharedRef<FNiagaraScratchPadMergeAdapter> FNiagaraScriptMergeManager::GetScratchPadMergeAdapterUsingCache(const FVersionedNiagaraEmitter & VersionedEmitter)
```

AST · строки 3923–3933

```
3925 Объявляет — FCachedMergeAdapter* CachedMergeAdapter = FindOrAddMergeAdapterCacheForEmitter(VersionedEmitter);
3927 Если (CachedMergeAdapter->ScratchPadMergeAdapter.IsValid() == false)
3929   Записывает в CachedMergeAdapter->ScratchPadMergeAdapter значение MakeShared<FNiagaraScratchPadMergeAdapter>(VersionedEmitter, FVersionedNiagaraEmitter(), VersionedEmitter.GetEmitterData()->GetParent())
3932 Возвращает CachedMergeAdapter->ScratchPadMergeAdapter.ToSharedRef()
```

<a id="sym-386516"></a>

## FNiagaraStackLinkedValueData::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 40 · function

```
bool FNiagaraStackLinkedValueData::operator ==(const FNiagaraStackLinkedValueData & Other) const
```

AST · строки 40–43

```
42 Возвращает LinkedParameterValue == Other.LinkedParameterValue && LinkedFunctionNodeId == Other.LinkedFunctionNodeId
```

<a id="sym-386517"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 49 · prototype

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InOwningFunctionCallNode,UEdGraphPin & InOverridePin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386338)

<a id="sym-386518"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 55 · prototype

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InOwningFunctionCallNode,FStringView InInputName,FNiagaraVariable InRapidIterationParameter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386340)

<a id="sym-386519"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 61 · prototype

```
FNiagaraStackFunctionInputOverrideMergeAdapter::FNiagaraStackFunctionInputOverrideMergeAdapter(UEdGraphPin * InStaticSwitchPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386341)

<a id="sym-386520"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 63 · prototype

```
UNiagaraScript * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningScript() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386342)

<a id="sym-386521"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningFunctionCall

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 64 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOwningFunctionCall() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386343)

<a id="sym-386522"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 65 · prototype

```
FString FNiagaraStackFunctionInputOverrideMergeAdapter::GetInputName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386344)

<a id="sym-386523"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 66 · prototype

```
UNiagaraNodeParameterMapSet * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386345)

<a id="sym-386524"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 67 · prototype

```
UEdGraphPin * FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverridePin() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386347)

<a id="sym-386525"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNodeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 68 · prototype

```
const FGuid & FNiagaraStackFunctionInputOverrideMergeAdapter::GetOverrideNodeId() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386348)

<a id="sym-386526"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 69 · prototype

```
const FNiagaraTypeDefinition & FNiagaraStackFunctionInputOverrideMergeAdapter::GetType() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386346)

<a id="sym-386527"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 71 · prototype

```
TOptional<FString> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueString() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386349)

<a id="sym-386528"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueRapidIterationParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 72 · prototype

```
TOptional<FNiagaraVariable> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLocalValueRapidIterationParameter() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386350)

<a id="sym-386529"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetLinkedValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 73 · prototype

```
TOptional<FNiagaraStackLinkedValueData> FNiagaraStackFunctionInputOverrideMergeAdapter::GetLinkedValueData() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386351)

<a id="sym-386530"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValueInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 74 · prototype

```
TOptional<FName> FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValueInputName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386352)

<a id="sym-386531"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 75 · prototype

```
UNiagaraDataInterface * FNiagaraStackFunctionInputOverrideMergeAdapter::GetDataInterfaceValue() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386355)

<a id="sym-386532"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetInputVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 76 · prototype

```
TOptional<FNiagaraVariableBase> FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetInputVariable() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386353)

<a id="sym-386533"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 77 · prototype

```
UObject * FNiagaraStackFunctionInputOverrideMergeAdapter::GetObjectAssetValue() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386354)

<a id="sym-386534"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetDynamicValueFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 78 · prototype

```
TSharedPtr<FNiagaraStackFunctionMergeAdapter> FNiagaraStackFunctionInputOverrideMergeAdapter::GetDynamicValueFunction() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386356)

<a id="sym-386535"></a>

## FNiagaraStackFunctionInputOverrideMergeAdapter::GetStaticSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 79 · prototype

```
TOptional<FString> FNiagaraStackFunctionInputOverrideMergeAdapter::GetStaticSwitchValue() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386357)

<a id="sym-386536"></a>

## FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 106 · prototype

```
FNiagaraStackFunctionMergeAdapter::FNiagaraStackFunctionMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraScript & InOwningScript,UNiagaraNodeFunctionCall & InFunctionCallNode,int32 InStackIndex)
```

[Разбор связанной реализации](symbols-0387.md#sym-386358)

<a id="sym-386537"></a>

## FNiagaraStackFunctionMergeAdapter::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 108 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionMergeAdapter::GetFunctionCallNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386360)

<a id="sym-386538"></a>

## FNiagaraStackFunctionMergeAdapter::GetStackIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 110 · prototype

```
int32 FNiagaraStackFunctionMergeAdapter::GetStackIndex() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386361)

<a id="sym-386539"></a>

## FNiagaraStackFunctionMergeAdapter::GetUsesScratchPadScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 112 · prototype

```
bool FNiagaraStackFunctionMergeAdapter::GetUsesScratchPadScript() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386362)

<a id="sym-386540"></a>

## FNiagaraStackFunctionMergeAdapter::GetInputOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 114 · prototype

```
const TArray<TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter>> & FNiagaraStackFunctionMergeAdapter::GetInputOverrides() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386363)

<a id="sym-386541"></a>

## FNiagaraStackFunctionMergeAdapter::GetInputOverrideByInputNameAndType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 116 · prototype

```
TSharedPtr<FNiagaraStackFunctionInputOverrideMergeAdapter> FNiagaraStackFunctionMergeAdapter::GetInputOverrideByInputNameAndType(const FString & InputName,const FNiagaraTypeDefinition & InputType) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386364)

<a id="sym-386542"></a>

## FNiagaraStackFunctionMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 118 · prototype

```
void FNiagaraStackFunctionMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386365)

<a id="sym-386543"></a>

## FNiagaraScriptStackMergeAdapter::FNiagaraScriptStackMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 131 · prototype

```
FNiagaraScriptStackMergeAdapter::FNiagaraScriptStackMergeAdapter(const FVersionedNiagaraEmitter & InOwningEmitter,UNiagaraNodeOutput & InOutputNode,UNiagaraScript & InScript)
```

[Разбор связанной реализации](symbols-0387.md#sym-386366)

<a id="sym-386544"></a>

## FNiagaraScriptStackMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 133 · prototype

```
UNiagaraNodeOutput * FNiagaraScriptStackMergeAdapter::GetOutputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386368)

<a id="sym-386545"></a>

## FNiagaraScriptStackMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 134 · prototype

```
UNiagaraNodeInput * FNiagaraScriptStackMergeAdapter::GetInputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386367)

<a id="sym-386546"></a>

## FNiagaraScriptStackMergeAdapter::GetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 136 · prototype

```
UNiagaraScript * FNiagaraScriptStackMergeAdapter::GetScript() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386369)

<a id="sym-386547"></a>

## FNiagaraScriptStackMergeAdapter::GetUniqueEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 138 · prototype

```
FString FNiagaraScriptStackMergeAdapter::GetUniqueEmitterName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386370)

<a id="sym-386548"></a>

## FNiagaraScriptStackMergeAdapter::GetModuleFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 140 · prototype

```
const TArray<TSharedRef<FNiagaraStackFunctionMergeAdapter>> & FNiagaraScriptStackMergeAdapter::GetModuleFunctions() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386371)

<a id="sym-386549"></a>

## FNiagaraScriptStackMergeAdapter::GetModuleFunctionById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 142 · prototype

```
TSharedPtr<FNiagaraStackFunctionMergeAdapter> FNiagaraScriptStackMergeAdapter::GetModuleFunctionById(FGuid FunctionCallNodeId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386372)

<a id="sym-386550"></a>

## FNiagaraScriptStackMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 144 · prototype

```
void FNiagaraScriptStackMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386373)

<a id="sym-386551"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 157 · prototype

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,const FNiagaraEventScriptProperties * InEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386374)

<a id="sym-386552"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 158 · prototype

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,FNiagaraEventScriptProperties * InEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386375)

<a id="sym-386553"></a>

## FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 159 · prototype

```
FNiagaraEventHandlerMergeAdapter::FNiagaraEventHandlerMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386376)

<a id="sym-386554"></a>

## FNiagaraEventHandlerMergeAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 161 · prototype

```
FGuid FNiagaraEventHandlerMergeAdapter::GetUsageId() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386379)

<a id="sym-386555"></a>

## FNiagaraEventHandlerMergeAdapter::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 162 · prototype

```
FVersionedNiagaraEmitter FNiagaraEventHandlerMergeAdapter::GetEmitter() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386378)

<a id="sym-386556"></a>

## FNiagaraEventHandlerMergeAdapter::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 163 · prototype

```
const FNiagaraEventScriptProperties * FNiagaraEventHandlerMergeAdapter::GetEventScriptProperties() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386380)

<a id="sym-386557"></a>

## FNiagaraEventHandlerMergeAdapter::GetEditableEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 164 · prototype

```
FNiagaraEventScriptProperties * FNiagaraEventHandlerMergeAdapter::GetEditableEventScriptProperties() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386381)

<a id="sym-386558"></a>

## FNiagaraEventHandlerMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 165 · prototype

```
UNiagaraNodeOutput * FNiagaraEventHandlerMergeAdapter::GetOutputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386382)

<a id="sym-386559"></a>

## FNiagaraEventHandlerMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 166 · prototype

```
UNiagaraNodeInput * FNiagaraEventHandlerMergeAdapter::GetInputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386383)

<a id="sym-386560"></a>

## FNiagaraEventHandlerMergeAdapter::GetEventStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 167 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEventHandlerMergeAdapter::GetEventStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386384)

<a id="sym-386561"></a>

## FNiagaraEventHandlerMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 170 · prototype

```
void FNiagaraEventHandlerMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const FNiagaraEventScriptProperties * InEventScriptProperties,FNiagaraEventScriptProperties * InEditableEventScriptProperties,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386377)

<a id="sym-386562"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 185 · prototype

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,const UNiagaraSimulationStageBase * InSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386385)

<a id="sym-386563"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 186 · prototype

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraSimulationStageBase * InSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386386)

<a id="sym-386564"></a>

## FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 187 · prototype

```
FNiagaraSimulationStageMergeAdapter::FNiagaraSimulationStageMergeAdapter(const FVersionedNiagaraEmitter & InEmitter,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386387)

<a id="sym-386565"></a>

## FNiagaraSimulationStageMergeAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 189 · prototype

```
FGuid FNiagaraSimulationStageMergeAdapter::GetUsageId() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386390)

<a id="sym-386566"></a>

## FNiagaraSimulationStageMergeAdapter::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 190 · prototype

```
FVersionedNiagaraEmitter FNiagaraSimulationStageMergeAdapter::GetEmitter() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386389)

<a id="sym-386567"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 191 · prototype

```
const UNiagaraSimulationStageBase * FNiagaraSimulationStageMergeAdapter::GetSimulationStage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386391)

<a id="sym-386568"></a>

## FNiagaraSimulationStageMergeAdapter::GetEditableSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 192 · prototype

```
UNiagaraSimulationStageBase * FNiagaraSimulationStageMergeAdapter::GetEditableSimulationStage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386392)

<a id="sym-386569"></a>

## FNiagaraSimulationStageMergeAdapter::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 193 · prototype

```
UNiagaraNodeOutput * FNiagaraSimulationStageMergeAdapter::GetOutputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386393)

<a id="sym-386570"></a>

## FNiagaraSimulationStageMergeAdapter::GetInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 194 · prototype

```
UNiagaraNodeInput * FNiagaraSimulationStageMergeAdapter::GetInputNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386394)

<a id="sym-386571"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStageIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 195 · prototype

```
int32 FNiagaraSimulationStageMergeAdapter::GetSimulationStageIndex() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386395)

<a id="sym-386572"></a>

## FNiagaraSimulationStageMergeAdapter::GetSimulationStageStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 196 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraSimulationStageMergeAdapter::GetSimulationStageStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386396)

<a id="sym-386573"></a>

## FNiagaraSimulationStageMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 199 · prototype

```
void FNiagaraSimulationStageMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const UNiagaraSimulationStageBase * InSimulationStage,UNiagaraSimulationStageBase * InEditableSimulationStage,int32 InSimulationStageIndex,UNiagaraNodeOutput * InOutputNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386388)

<a id="sym-386574"></a>

## FNiagaraRendererMergeAdapter::FNiagaraRendererMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 215 · prototype

```
FNiagaraRendererMergeAdapter::FNiagaraRendererMergeAdapter(UNiagaraRendererProperties & InRenderer)
```

[Разбор связанной реализации](symbols-0387.md#sym-386397)

<a id="sym-386575"></a>

## FNiagaraRendererMergeAdapter::GetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 217 · prototype

```
UNiagaraRendererProperties * FNiagaraRendererMergeAdapter::GetRenderer()
```

[Разбор связанной реализации](symbols-0387.md#sym-386398)

<a id="sym-386576"></a>

## FNiagaraInputSummaryMergeAdapter::FNiagaraInputSummaryMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 226 · prototype

```
FNiagaraInputSummaryMergeAdapter::FNiagaraInputSummaryMergeAdapter(const FFunctionInputSummaryViewKey & Key,const FFunctionInputSummaryViewMetadata & Value)
```

[Разбор связанной реализации](symbols-0387.md#sym-386399)

<a id="sym-386577"></a>

## FNiagaraInputSummaryMergeAdapter::GetKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 228 · prototype

```
const FFunctionInputSummaryViewKey & FNiagaraInputSummaryMergeAdapter::GetKey() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386400)

<a id="sym-386578"></a>

## FNiagaraInputSummaryMergeAdapter::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 229 · prototype

```
const FFunctionInputSummaryViewMetadata & FNiagaraInputSummaryMergeAdapter::GetValue() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386401)

<a id="sym-386579"></a>

## FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 239 · prototype

```
FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter()
```

[Разбор связанной реализации](symbols-0387.md#sym-386402)

<a id="sym-386580"></a>

## FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 241 · prototype

```
FNiagaraScratchPadMergeAdapter::FNiagaraScratchPadMergeAdapter(const FVersionedNiagaraEmitter InTargetEmitter,const FVersionedNiagaraEmitter & InInstanceEmitter,const FVersionedNiagaraEmitter & InParentEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386403)

<a id="sym-386581"></a>

## FNiagaraScratchPadMergeAdapter::GetScratchPadScriptForFunctionId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 243 · prototype

```
UNiagaraScript * FNiagaraScratchPadMergeAdapter::GetScratchPadScriptForFunctionId(FGuid FunctionId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386404)

<a id="sym-386582"></a>

## FNiagaraScratchPadMergeAdapter::FMergeRecord::FMergeRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 248 · function

```
FNiagaraScratchPadMergeAdapter::FMergeRecord::FMergeRecord(FVersionedNiagaraEmitter & InOriginalEmitter,UNiagaraScript * InOriginalScript,const FGuid & InOriginalScriptVersion)
```

AST · строки 248–248

```
248 Инициализирует — : OriginalEmitter(InOriginalEmitter), OriginalScript(InOriginalScript), OriginalScriptVersion(InOriginalScriptVersion)
248 Пустое тело функции.
```

<a id="sym-386583"></a>

## FNiagaraScratchPadMergeAdapter::GetMergedEmitterRecords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 256 · prototype

```
TArray<FMergeRecord> FNiagaraScratchPadMergeAdapter::GetMergedEmitterRecords() const
```

Комментарий исходника

```
Get the collapsed merge records for this merge session
```

<a id="sym-386584"></a>

## FNiagaraScratchPadMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 259 · prototype

```
void FNiagaraScratchPadMergeAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0387.md#sym-386406)

<a id="sym-386585"></a>

## FNiagaraEmitterMergeAdapter::FNiagaraEmitterMergeAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 272 · prototype

```
FNiagaraEmitterMergeAdapter::FNiagaraEmitterMergeAdapter(const FVersionedNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386407)

<a id="sym-386586"></a>

## FNiagaraEmitterMergeAdapter::GetEditableEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 274 · prototype

```
FVersionedNiagaraEmitter FNiagaraEmitterMergeAdapter::GetEditableEmitter() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386411)

<a id="sym-386587"></a>

## FNiagaraEmitterMergeAdapter::GetEmitterSpawnStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 276 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetEmitterSpawnStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386412)

<a id="sym-386588"></a>

## FNiagaraEmitterMergeAdapter::GetEmitterUpdateStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 277 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetEmitterUpdateStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386413)

<a id="sym-386589"></a>

## FNiagaraEmitterMergeAdapter::GetParticleSpawnStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 278 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetParticleSpawnStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386414)

<a id="sym-386590"></a>

## FNiagaraEmitterMergeAdapter::GetParticleUpdateStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 279 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetParticleUpdateStack() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386415)

<a id="sym-386591"></a>

## FNiagaraEmitterMergeAdapter::GetEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 280 · prototype

```
const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> FNiagaraEmitterMergeAdapter::GetEventHandlers() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386416)

<a id="sym-386592"></a>

## FNiagaraEmitterMergeAdapter::GetSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 281 · prototype

```
const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> FNiagaraEmitterMergeAdapter::GetSimulationStages() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386417)

<a id="sym-386593"></a>

## FNiagaraEmitterMergeAdapter::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 282 · prototype

```
const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> FNiagaraEmitterMergeAdapter::GetRenderers() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386418)

<a id="sym-386594"></a>

## FNiagaraEmitterMergeAdapter::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 283 · prototype

```
const UNiagaraEmitterEditorData * FNiagaraEmitterMergeAdapter::GetEditorData() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386419)

<a id="sym-386595"></a>

## FNiagaraEmitterMergeAdapter::GetScriptStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 285 · prototype

```
TSharedPtr<FNiagaraScriptStackMergeAdapter> FNiagaraEmitterMergeAdapter::GetScriptStack(ENiagaraScriptUsage Usage,FGuid UsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386420)

<a id="sym-386596"></a>

## FNiagaraEmitterMergeAdapter::GetEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 287 · prototype

```
TSharedPtr<FNiagaraEventHandlerMergeAdapter> FNiagaraEmitterMergeAdapter::GetEventHandler(FGuid EventScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386421)

<a id="sym-386597"></a>

## FNiagaraEmitterMergeAdapter::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 289 · prototype

```
TSharedPtr<FNiagaraSimulationStageMergeAdapter> FNiagaraEmitterMergeAdapter::GetSimulationStage(FGuid SimulationStageUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386422)

<a id="sym-386598"></a>

## FNiagaraEmitterMergeAdapter::GetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 291 · prototype

```
TSharedPtr<FNiagaraRendererMergeAdapter> FNiagaraEmitterMergeAdapter::GetRenderer(FGuid RendererMergeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386423)

<a id="sym-386599"></a>

## FNiagaraEmitterMergeAdapter::GatherFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 293 · prototype

```
void FNiagaraEmitterMergeAdapter::GatherFunctionCallNodes(TArray<UNiagaraNodeFunctionCall * > & OutFunctionCallNodes) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386424)

<a id="sym-386600"></a>

## FNiagaraEmitterMergeAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 296 · prototype

```
void FNiagaraEmitterMergeAdapter::Initialize(const FVersionedNiagaraEmitter & InEmitter,const FVersionedNiagaraEmitter & InEditableEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386408)

<a id="sym-386601"></a>

## FNiagaraScriptStackDiffResults::FNiagaraScriptStackDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 318 · prototype

```
FNiagaraScriptStackDiffResults::FNiagaraScriptStackDiffResults()
```

[Разбор связанной реализации](symbols-0387.md#sym-386425)

<a id="sym-386602"></a>

## FNiagaraScriptStackDiffResults::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 320 · prototype

```
bool FNiagaraScriptStackDiffResults::IsEmpty() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386426)

<a id="sym-386603"></a>

## FNiagaraScriptStackDiffResults::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 322 · prototype

```
bool FNiagaraScriptStackDiffResults::IsValid() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386427)

<a id="sym-386604"></a>

## FNiagaraScriptStackDiffResults::AddError

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 324 · prototype

```
void FNiagaraScriptStackDiffResults::AddError(FText ErrorMessage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386428)

<a id="sym-386605"></a>

## FNiagaraScriptStackDiffResults::GetErrorMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 326 · prototype

```
const TArray<FText> & FNiagaraScriptStackDiffResults::GetErrorMessages() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386429)

<a id="sym-386606"></a>

## FNiagaraEmitterDiffResults::FNiagaraEmitterDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 371 · prototype

```
FNiagaraEmitterDiffResults::FNiagaraEmitterDiffResults()
```

[Разбор связанной реализации](symbols-0387.md#sym-386430)

<a id="sym-386607"></a>

## FNiagaraEmitterDiffResults::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 373 · prototype

```
bool FNiagaraEmitterDiffResults::IsValid() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386431)

<a id="sym-386608"></a>

## FNiagaraEmitterDiffResults::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 375 · prototype

```
bool FNiagaraEmitterDiffResults::IsEmpty() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386432)

<a id="sym-386609"></a>

## FNiagaraEmitterDiffResults::AddError

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 377 · prototype

```
void FNiagaraEmitterDiffResults::AddError(FText ErrorMessage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386433)

<a id="sym-386610"></a>

## FNiagaraEmitterDiffResults::GetErrorMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 379 · prototype

```
const TArray<FText> & FNiagaraEmitterDiffResults::GetErrorMessages() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386434)

<a id="sym-386611"></a>

## FNiagaraEmitterDiffResults::GetErrorMessagesString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 381 · prototype

```
FString FNiagaraEmitterDiffResults::GetErrorMessagesString() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386435)

<a id="sym-386612"></a>

## FNiagaraEmitterDiffResults::HasVersionChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 382 · prototype

```
bool FNiagaraEmitterDiffResults::HasVersionChanges() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386436)

<a id="sym-386613"></a>

## FNiagaraScriptMergeManager::FApplyDiffResults::FApplyDiffResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 428 · function

```
FNiagaraScriptMergeManager::FApplyDiffResults::FApplyDiffResults()
```

AST · строки 428–432

```
429 Инициализирует — : bSucceeded(true) , bModifiedGraph(false)
431 Пустое тело функции.
```

<a id="sym-386614"></a>

## FNiagaraScriptMergeManager::UpdateModuleVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 440 · prototype

```
void FNiagaraScriptMergeManager::UpdateModuleVersions(const FVersionedNiagaraEmitter & Instance,const FNiagaraEmitterDiffResults & EmitterDiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386440)

<a id="sym-386615"></a>

## FNiagaraScriptMergeManager::MergeEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 442 · prototype

```
INiagaraMergeManager::FMergeEmitterResults FNiagaraScriptMergeManager::MergeEmitter(const FVersionedNiagaraEmitter & Parent,const FVersionedNiagaraEmitter & ParentAtLastMerge,const FVersionedNiagaraEmitter & Instance) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386444)

<a id="sym-386616"></a>

## FNiagaraScriptMergeManager::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 444 · prototype

```
TSharedRef<FNiagaraScriptMergeManager> FNiagaraScriptMergeManager::Get()
```

[Разбор связанной реализации](symbols-0387.md#sym-386437)

<a id="sym-386617"></a>

## FNiagaraScriptMergeManager::DiffEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 446 · prototype

```
FNiagaraEmitterDiffResults FNiagaraScriptMergeManager::DiffEmitters(const FVersionedNiagaraEmitter & BaseEmitter,const FVersionedNiagaraEmitter & OtherEmitter) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386468)

<a id="sym-386618"></a>

## FNiagaraScriptMergeManager::IsMergeableScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 448 · prototype

```
bool FNiagaraScriptMergeManager::IsMergeableScriptUsage(ENiagaraScriptUsage ScriptUsage) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386447)

<a id="sym-386619"></a>

## FNiagaraScriptMergeManager::HasBaseModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 450 · prototype

```
bool FNiagaraScriptMergeManager::HasBaseModule(const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386448)

<a id="sym-386620"></a>

## FNiagaraScriptMergeManager::FindBaseModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 453 · prototype

```
bool FNiagaraScriptMergeManager::FindBaseModule(const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,class UNiagaraScript * & OutActualScript,FGuid & OutScriptVersionGuid,FVersionedNiagaraEmitter & OutBaseEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386449)

Комментарий исходника

```
Find the module originating this module id in the scratch lists
```

<a id="sym-386621"></a>

## FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 455 · prototype

```
bool FNiagaraScriptMergeManager::IsModuleInputDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,FNiagaraVariableBase Variable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386450)

<a id="sym-386622"></a>

## FNiagaraScriptMergeManager::DoesSummaryItemExistInBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 458 · prototype

```
bool FNiagaraScriptMergeManager::DoesSummaryItemExistInBase(const FVersionedNiagaraEmitter & Emitter,FHierarchyElementIdentity Identity)
```

[Разбор связанной реализации](symbols-0387.md#sym-386452)

Комментарий исходника

```
Check whether a given summary item identity exists in the parent of a given emitter.
```

<a id="sym-386623"></a>

## FNiagaraScriptMergeManager::ResetModuleInputToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 460 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ResetModuleInputToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & VersionedBaseEmitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FGuid ModuleId,FString InputName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386453)

<a id="sym-386624"></a>

## FNiagaraScriptMergeManager::HasBaseEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 462 · prototype

```
bool FNiagaraScriptMergeManager::HasBaseEventHandler(const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386455)

<a id="sym-386625"></a>

## FNiagaraScriptMergeManager::IsEventHandlerPropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 464 · prototype

```
bool FNiagaraScriptMergeManager::IsEventHandlerPropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386456)

<a id="sym-386626"></a>

## FNiagaraScriptMergeManager::ResetEventHandlerPropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 466 · prototype

```
void FNiagaraScriptMergeManager::ResetEventHandlerPropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid EventScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386457)

<a id="sym-386627"></a>

## FNiagaraScriptMergeManager::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 468 · prototype

```
bool FNiagaraScriptMergeManager::HasBaseSimulationStage(const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386458)

<a id="sym-386628"></a>

## FNiagaraScriptMergeManager::IsSimulationStagePropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 470 · prototype

```
bool FNiagaraScriptMergeManager::IsSimulationStagePropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386459)

<a id="sym-386629"></a>

## FNiagaraScriptMergeManager::ResetSimulationStagePropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 472 · prototype

```
void FNiagaraScriptMergeManager::ResetSimulationStagePropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid SimulationStageScriptUsageId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386460)

<a id="sym-386630"></a>

## FNiagaraScriptMergeManager::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 474 · prototype

```
bool FNiagaraScriptMergeManager::HasBaseRenderer(const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386461)

<a id="sym-386631"></a>

## FNiagaraScriptMergeManager::IsRendererDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 476 · prototype

```
bool FNiagaraScriptMergeManager::IsRendererDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386462)

<a id="sym-386632"></a>

## FNiagaraScriptMergeManager::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 478 · prototype

```
void FNiagaraScriptMergeManager::ResetRendererToBase(FVersionedNiagaraEmitter Emitter,const FVersionedNiagaraEmitter & BaseEmitter,FGuid RendererMergeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386464)

<a id="sym-386633"></a>

## FNiagaraScriptMergeManager::IsEmitterEditablePropertySetDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 480 · prototype

```
bool FNiagaraScriptMergeManager::IsEmitterEditablePropertySetDifferentFromBase(const FVersionedNiagaraEmitter & Emitter,const FVersionedNiagaraEmitter & BaseEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386466)

<a id="sym-386634"></a>

## FNiagaraScriptMergeManager::ResetEmitterEditablePropertySetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 482 · prototype

```
void FNiagaraScriptMergeManager::ResetEmitterEditablePropertySetToBase(const FVersionedNiagaraEmitter & VersionedEmitter,const FVersionedNiagaraEmitter & BaseEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386467)

<a id="sym-386635"></a>

## FNiagaraScriptMergeManager::DiffEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 484 · prototype

```
void FNiagaraScriptMergeManager::DiffEventHandlers(const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> & BaseEventHandlers,const TArray<TSharedRef<FNiagaraEventHandlerMergeAdapter>> & OtherEventHandlers,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386471)

<a id="sym-386636"></a>

## FNiagaraScriptMergeManager::DiffSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 486 · prototype

```
void FNiagaraScriptMergeManager::DiffSimulationStages(const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> & BaseSimulationStages,const TArray<TSharedRef<FNiagaraSimulationStageMergeAdapter>> & OtherSimulationStages,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386473)

<a id="sym-386637"></a>

## FNiagaraScriptMergeManager::DiffRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 488 · prototype

```
void FNiagaraScriptMergeManager::DiffRenderers(const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> & BaseRenderers,const TArray<TSharedRef<FNiagaraRendererMergeAdapter>> & OtherRenderers,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386477)

<a id="sym-386638"></a>

## FNiagaraScriptMergeManager::DiffEmitterSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 490 · prototype

```
void FNiagaraScriptMergeManager::DiffEmitterSummary(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386479)

<a id="sym-386639"></a>

## FNiagaraScriptMergeManager::DiffScriptStacks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 492 · prototype

```
void FNiagaraScriptMergeManager::DiffScriptStacks(TSharedRef<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter,TSharedRef<FNiagaraScriptStackMergeAdapter> OtherScriptStackAdapter,FNiagaraScriptStackDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386482)

<a id="sym-386640"></a>

## FNiagaraScriptMergeManager::DiffFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 494 · prototype

```
void FNiagaraScriptMergeManager::DiffFunctionInputs(TSharedRef<FNiagaraStackFunctionMergeAdapter> BaseFunctionAdapter,TSharedRef<FNiagaraStackFunctionMergeAdapter> OtherFunctionAdapter,FNiagaraScriptStackDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386487)

<a id="sym-386641"></a>

## FNiagaraScriptMergeManager::DiffEditableProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 496 · prototype

```
void FNiagaraScriptMergeManager::DiffEditableProperties(const void * BaseDataAddress,const void * OtherDataAddress,UStruct & Struct,TArray<FProperty * > & OutDifferentProperties) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386489)

<a id="sym-386642"></a>

## FNiagaraScriptMergeManager::DiffStackEntryDisplayNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 498 · prototype

```
void FNiagaraScriptMergeManager::DiffStackEntryDisplayNames(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,TMap<FString,FText> & OutModifiedStackEntryDisplayNames) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386490)

<a id="sym-386643"></a>

## FNiagaraScriptMergeManager::DiffStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 500 · prototype

```
void FNiagaraScriptMergeManager::DiffStackNotes(const UNiagaraEmitterEditorData * BaseEditorData,const UNiagaraEmitterEditorData * OtherEditorData,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386491)

<a id="sym-386644"></a>

## FNiagaraScriptMergeManager::DiffScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 502 · prototype

```
void FNiagaraScriptMergeManager::DiffScratchPadScripts(const TArray<UNiagaraScript * > & BaseScratchPadScripts,const TArray<UNiagaraScript * > & OtherEmitterScratchPadScripts,FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386492)

<a id="sym-386645"></a>

## FNiagaraScriptMergeManager::CopyPropertiesToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 504 · prototype

```
void FNiagaraScriptMergeManager::CopyPropertiesToBase(void * BaseDataAddress,const void * OtherDataAddress,TArray<FProperty * > PropertiesToCopy) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386500)

<a id="sym-386646"></a>

## FNiagaraScriptMergeManager::ClearMergeAdapterCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 506 · prototype

```
void FNiagaraScriptMergeManager::ClearMergeAdapterCache()
```

[Разбор связанной реализации](symbols-0387.md#sym-386513)

<a id="sym-386647"></a>

## FNiagaraScriptMergeManager::GetEmitterMergeState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 521 · prototype

```
EmitterMergeState FNiagaraScriptMergeManager::GetEmitterMergeState(const FNiagaraEmitterDiffResults & DiffResults,const FVersionedNiagaraEmitter & Parent,const FVersionedNiagaraEmitter & Instance) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386443)

<a id="sym-386648"></a>

## FNiagaraScriptMergeManager::DoFunctionInputOverridesMatch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 523 · prototype

```
TOptional<bool> FNiagaraScriptMergeManager::DoFunctionInputOverridesMatch(TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> BaseFunctionInputAdapter,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OtherFunctionInputAdapter) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386493)

<a id="sym-386649"></a>

## FNiagaraScriptMergeManager::CopyInstanceScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 525 · prototype

```
void FNiagaraScriptMergeManager::CopyInstanceScratchPadScripts(const FVersionedNiagaraEmitter & MergedInstance,FVersionedNiagaraEmitterData * SourceInstance) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386501)

<a id="sym-386650"></a>

## FNiagaraScriptMergeManager::ApplyScriptStackDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 527 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyScriptStackDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScriptStackMergeAdapter> BaseScriptStackAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraScriptStackDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386502)

<a id="sym-386651"></a>

## FNiagaraScriptMergeManager::ApplyEventHandlerDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 534 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyEventHandlerDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386503)

<a id="sym-386652"></a>

## FNiagaraScriptMergeManager::ApplySimulationStageDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 540 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplySimulationStageDiff(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386504)

<a id="sym-386653"></a>

## FNiagaraScriptMergeManager::ApplyRendererDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 546 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyRendererDiff(const FVersionedNiagaraEmitter & BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults,const bool bNoParentAtLastMerge) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386505)

<a id="sym-386654"></a>

## FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 548 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyEmitterSummaryDiff(const FVersionedNiagaraEmitter & BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386508)

<a id="sym-386655"></a>

## FNiagaraScriptMergeManager::ApplyStackEntryDisplayNameDiffs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 550 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyStackEntryDisplayNameDiffs(FVersionedNiagaraEmitter BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386510)

<a id="sym-386656"></a>

## FNiagaraScriptMergeManager::ApplyStackNoteDiffs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 552 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ApplyStackNoteDiffs(FVersionedNiagaraEmitter BaseEmitter,const FNiagaraEmitterDiffResults & DiffResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386511)

<a id="sym-386657"></a>

## FNiagaraScriptMergeManager::AddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 554 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::AddModule(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,UNiagaraScript & OwningScript,UNiagaraNodeOutput & TargetOutputNode,TSharedRef<FNiagaraStackFunctionMergeAdapter> AddModule) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386494)

<a id="sym-386658"></a>

## FNiagaraScriptMergeManager::RemoveInputOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 561 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::RemoveInputOverride(UNiagaraScript & OwningScript,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OverrideToRemove) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386495)

<a id="sym-386659"></a>

## FNiagaraScriptMergeManager::AddInputOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 563 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::AddInputOverride(TSharedRef<FNiagaraEmitterMergeAdapter> BaseEmitterAdapter,TSharedRef<FNiagaraScratchPadMergeAdapter> ScratchPadAdapter,UNiagaraScript & OwningScript,UNiagaraNodeFunctionCall & TargetFunctionCall,TSharedRef<FNiagaraStackFunctionInputOverrideMergeAdapter> OverrideToAdd) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386497)

<a id="sym-386660"></a>

## FNiagaraScriptMergeManager::FindOrAddMergeAdapterCacheForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 570 · prototype

```
FCachedMergeAdapter * FNiagaraScriptMergeManager::FindOrAddMergeAdapterCacheForEmitter(const FVersionedNiagaraEmitter & VersionedEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386512)

<a id="sym-386661"></a>

## FNiagaraScriptMergeManager::GetEmitterMergeAdapterUsingCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 572 · prototype

```
TSharedRef<FNiagaraEmitterMergeAdapter> FNiagaraScriptMergeManager::GetEmitterMergeAdapterUsingCache(const FVersionedNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386514)

<a id="sym-386662"></a>

## FNiagaraScriptMergeManager::GetScratchPadMergeAdapterUsingCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 574 · prototype

```
TSharedRef<FNiagaraScratchPadMergeAdapter> FNiagaraScriptMergeManager::GetScratchPadMergeAdapterUsingCache(const FVersionedNiagaraEmitter & VersionedEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386515)

<a id="sym-386663"></a>

## FNiagaraScriptMergeManager::GetForcedChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 576 · prototype

```
void FNiagaraScriptMergeManager::GetForcedChangeIds(const TMap<FGuid,UNiagaraNodeFunctionCall * > & InParentFunctionIdToNodeMap,const TMap<FGuid,UNiagaraNodeFunctionCall * > & InParentAtLastMergeFunctionIdToNodeMap,const TMap<FGuid,UNiagaraNodeFunctionCall * > & InInstanceFunctionIdToNodeMap,TMap<FGuid,FGuid> & OutFunctionIdToForcedChangeId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386438)

<a id="sym-386664"></a>

## FNiagaraScriptMergeManager::ForceInstanceChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptMergeManager.h, строка 582 · prototype

```
FApplyDiffResults FNiagaraScriptMergeManager::ForceInstanceChangeIds(TSharedRef<FNiagaraEmitterMergeAdapter> MergedInstanceAdapter,const FVersionedNiagaraEmitter & OriginalEmitterInstance,const TMap<FGuid,FGuid> & ChangeIdsThatNeedToBeReset) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386439)

<a id="sym-386665"></a>

## UNiagaraScriptSource::RegisterVMCompilationIdDependencies

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 33 · function

```
void UNiagaraScriptSource::RegisterVMCompilationIdDependencies(FNiagaraScriptHashCollector & Collector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

AST · строки 33–62

```
35 Если (!AllowShaderCompiling())
37   Завершает вызов без значения
40 Если (UNiagaraScript::IsGPUScript(InUsage))
42   Завершает вызов без значения
45 Если (UNiagaraScript::IsParticleScript(InUsage) || UNiagaraScript::IsEmitterScript(InUsage) || UNiagaraScript::IsSystemScript(InUsage))
47   Если (NodeGraph)
49     Вызывает NodeGraph->RebuildCachedCompileIds()
50     Объявляет — FNiagaraCompileHash Hash = FNiagaraCompileHash(NodeGraph->GetCompileReferencedDataHash(InUsage, InUsageId));
52     Если (Hash.IsValid())
54       Вызывает Collector.AddHash(Hash, GetPathName())
56     Иначе
58       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Failed to get a valid referenced data hash back! %ls", *GetPathNameSafe(this))
```

<a id="sym-386666"></a>

## UNiagaraScriptSource::ComputeVMCompilationId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 65 · function

```
void UNiagaraScriptSource::ComputeVMCompilationId(FNiagaraVMExecutableDataId & Id,FNiagaraScriptHashCollector & HashCollector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

AST · строки 65–104

```
67 Если (!AllowShaderCompiling())
69   Завершает вызов без значения
72 Записывает в Id.ScriptUsageType значение InUsage
73 Записывает в Id.ScriptUsageTypeID значение InUsageId
74 Записывает в Id.CompilerVersionID значение FNiagaraCustomVersion::GetLatestScriptCompileVersion()
75 Если (NodeGraph)
77   Вызывает NodeGraph->RebuildCachedCompileIds()
78   Записывает в Id.BaseScriptCompileHash значение FNiagaraCompileHash(NodeGraph->GetCompileDataHash(InUsage, InUsageId))
80   Вызывает NodeGraph->GatherExternalDependencyData(InUsage, InUsageId, HashCollector)
84 Объявляет — FSHAHash Hash = GetShaderFileHash((TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf")), EShaderPlatform::SP_PCD3D_SM5);
85 Вызывает HashCollector.AddHash(FNiagaraCompileHash(Hash.Hash, sizeof(Hash.Hash) / sizeof(uint8)), TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf"))
86 Записывает в Hash значение GetShaderFileHash((TEXT("/Plugin/FX/Niagara/Private/NiagaraShaderVersion.ush")), EShaderPlatform::SP_PCD3D_SM5)
87 Вызывает HashCollector.AddHash(FNiagaraCompileHash(Hash.Hash, sizeof(Hash.Hash) / sizeof(uint8)), TEXT("/Plugin/FX/Niagara/Private/NiagaraShaderVersion.ush"))
88 Записывает в Hash значение GetShaderFileHash((TEXT("/Engine/Public/ShaderVersion.ush")), EShaderPlatform::SP_PCD3D_SM5)
89 Вызывает HashCollector.AddHash(FNiagaraCompileHash(Hash.Hash, sizeof(Hash.Hash) / sizeof(uint8)), TEXT("/Engine/Public/ShaderVersion.ush"))
92 Объявляет — FSHAHash StructHash = FNiagaraGlobalParameters::GetStructHash();
93 Вызывает HashCollector.AddHash(FNiagaraCompileHash(StructHash.Hash, sizeof(StructHash.Hash) / sizeof(uint8)), TEXT("FNiagaraGlobalParameters"))
95 Если (!UNiagaraScript::IsSystemScript(InUsage))
97   Записывает в StructHash значение FNiagaraSystemParameters::GetStructHash()
98   Вызывает HashCollector.AddHash(FNiagaraCompileHash(StructHash.Hash, sizeof(StructHash.Hash) / sizeof(uint8)), TEXT("FNiagaraSystemParameters"))
99   Записывает в StructHash значение FNiagaraOwnerParameters::GetStructHash()
100   Вызывает HashCollector.AddHash(FNiagaraCompileHash(StructHash.Hash, sizeof(StructHash.Hash) / sizeof(uint8)), TEXT("FNiagaraOwnerParameters"))
101   Записывает в StructHash значение FNiagaraEmitterParameters::GetStructHash()
102   Вызывает HashCollector.AddHash(FNiagaraCompileHash(StructHash.Hash, sizeof(StructHash.Hash) / sizeof(uint8)), TEXT("FNiagaraEmitterParameters"))
```

<a id="sym-386667"></a>

## UNiagaraScriptSource::RefreshGraphCompileId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 106 · function

```
void UNiagaraScriptSource::RefreshGraphCompileId()
```

AST · строки 106–112

```
108 Если (NodeGraph)
110   Вызывает NodeGraph->ConditionalRebuildCompileIdCache()
```

<a id="sym-386668"></a>

## UNiagaraScriptSource::ReportAnalyticsData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 114 · function

```
void UNiagaraScriptSource::ReportAnalyticsData(FNiagaraScriptSourceAnalytics & InData) const
```

AST · строки 114–148

```
116 Объявляет — static const UEnum* EnumType = StaticEnum<ENiagaraScriptUsage>();
118 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
119 Вызывает NodeGraph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
120 Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
122   Объявляет — FString UsageString = TEXT("Script.") + EnumType->GetNameStringByValue(static_cast<uint64>(OutputNode->GetUsage()));
125   Объявляет — TArray<UNiagaraNodeFunctionCall*> ModuleNodes;
126   Вызывает FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*OutputNode, ModuleNodes)
128   Перебор — for (UNiagaraNodeFunctionCall* Node : ModuleNodes)
130     Если (!Node->FunctionScript || !Node->GetScriptData())
132       Переходит к следующей итерации — continue;
135     Если (!Node->IsNodeEnabled())
137       Операция — InData.DisabledModules++
138       Переходит к следующей итерации — continue;
140     Операция — InData.ActiveModules++
141     Если (NiagaraAnalytics::IsPluginAsset(Node->FunctionScript))
143       Объявляет — FNiagaraAssetVersion AssetVersion = Node->GetScriptData()->Version;
144       Вызывает InData.UsedNiagaraModules.Add(FString::Format(TEXT("{0}:{1}.{2}"), {GetPathNameSafe(Node->FunctionScript->GetPackage()), AssetVersion.MajorVersion, AssetVersion.MinorVersion}))
```

<a id="sym-386669"></a>

## UNiagaraScriptSource::GetCompileBaseId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 150 · function

```
FGuid UNiagaraScriptSource::GetCompileBaseId(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

Возвращает результат NodeGraph->GetBaseId с аргументами InUsage, InUsageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает NodeGraph->GetBaseId(InUsage, InUsageId)
```

<a id="sym-386670"></a>

## UNiagaraScriptSource::GetCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 155 · function

```
FNiagaraCompileHash UNiagaraScriptSource::GetCompileHash(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

Возвращает результат NodeGraph->GetCompileDataHash с аргументами InUsage, InUsageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает NodeGraph->GetCompileDataHash(InUsage, InUsageId)
```

<a id="sym-386671"></a>

## UNiagaraScriptSource::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 160 · function

```
void UNiagaraScriptSource::ForceGraphToRecompileOnNextCheck()
```

Передаёт управление NodeGraph->ForceGraphToRecompileOnNextCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает NodeGraph->ForceGraphToRecompileOnNextCheck()
```

<a id="sym-386672"></a>

## UNiagaraScriptSource::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 165 · function

```
void UNiagaraScriptSource::RefreshFromExternalChanges()
```

AST · строки 165–177

```
167 Если (NodeGraph)
169   Перебор — for (UEdGraphNode* Node : NodeGraph->Nodes)
171     Если (UNiagaraNode* NiagaraNode = Cast<UNiagaraNode>(Node))
173       Вызывает NiagaraNode->RefreshFromExternalChanges()
```

<a id="sym-386673"></a>

## UNiagaraScriptSource::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 179 · function

```
void UNiagaraScriptSource::PostLoad()
```

AST · строки 179–193

```
181 Вызывает Super::PostLoad()
183 Если (NodeGraph)
186   Вызывает NodeGraph->ConditionalPostLoad()
189   Вызывает NodeGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UNiagaraScriptSource::OnGraphChanged))
190   Вызывает NodeGraph->AddOnGraphNeedsRecompileHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UNiagaraScriptSource::OnGraphChanged))
191   Вызывает NodeGraph->OnDataInterfaceChanged().AddUObject(this, &UNiagaraScriptSource::OnGraphDataInterfaceChanged)
```

<a id="sym-386674"></a>

## UNiagaraScriptSource::CreateCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 195 · function

```
UNiagaraScriptSource * UNiagaraScriptSource::CreateCompilationCopy(const TArray<ENiagaraScriptUsage> & CompileUsages)
```

AST · строки 195–202

```
197 Объявляет — UNiagaraScriptSource* Result = NewObject<UNiagaraScriptSource>();
198 Записывает в Result->NodeGraph значение NodeGraph->CreateCompilationCopy(CompileUsages)
199 Записывает в Result->bIsCompilationCopy значение true
200 Вызывает Result->AddToRoot()
201 Возвращает Result
```

<a id="sym-386675"></a>

## UNiagaraScriptSource::ReleaseCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 204 · function

```
void UNiagaraScriptSource::ReleaseCompilationCopy()
```

AST · строки 204–213

```
206 Если (bIsCompilationCopy && !bIsReleased)
208   Записывает в bIsReleased значение true
209   Записывает в NodeGraph значение nullptr
210   Вызывает RemoveFromRoot()
211   Вызывает MarkAsGarbage()
```

<a id="sym-386676"></a>

## UNiagaraScriptSource::IsSynchronized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 215 · function

```
bool UNiagaraScriptSource::IsSynchronized(const FGuid & InChangeId)
```

AST · строки 215–225

```
217 Если (NodeGraph)
219   Возвращает NodeGraph->IsOtherSynchronized(InChangeId)
221 Иначе
223   Возвращает false
```

<a id="sym-386677"></a>

## UNiagaraScriptSource::MarkNotSynchronized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 227 · function

```
void UNiagaraScriptSource::MarkNotSynchronized(FString Reason)
```

AST · строки 227–233

```
229 Если (NodeGraph)
231   Вызывает NodeGraph->MarkGraphRequiresSynchronization(Reason)
```

<a id="sym-386678"></a>

## UNiagaraScriptSource::PostLoadFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 235 · function

```
void UNiagaraScriptSource::PostLoadFromEmitter(FVersionedNiagaraEmitter OwningEmitter)
```

AST · строки 235–261

```
237 Объявляет — const int32 NiagaraCustomVersion = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
238 Если (NiagaraCustomVersion < FNiagaraCustomVersion::ScriptsNowUseAGuidForIdentificationInsteadOfAnIndex)
240   Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
241   Вызывает NodeGraph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
242   Объявляет — FVersionedNiagaraEmitterData* EmitterData = OwningEmitter.GetEmitterData();
243   Цикл — for (int32 i = 0; i < EmitterData->GetEventHandlers().Num(); i++)
245     Объявляет — const FNiagaraEventScriptProperties& EventScriptProperties = EmitterData->GetEventHandlers()[i];
246     Вызывает EventScriptProperties.Script->SetUsageId(FGuid::NewGuid())
248     Объявляет — auto FindOutputNodeByUsageIndex = [=](UNiagaraNodeOutput* OutputNode) { return OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleEventScript && OutputNode->ScriptTypeIndex_DEPRECATED == EventScriptProperties.Script->UsageIndex_DEPRECATED; };
252     Объявляет — UNiagaraNodeOutput** MatchingOutputNodePtr = OutputNodes.FindByPredicate(FindOutputNodeByUsageIndex);
253     Если (MatchingOutputNodePtr != nullptr)
255       Объявляет — UNiagaraNodeOutput* MatchingOutputNode = *MatchingOutputNodePtr;
256       Вызывает MatchingOutputNode->SetUsageId(EventScriptProperties.Script->GetUsageId())
259   Вызывает NodeGraph->MarkGraphRequiresSynchronization("Modified while handling a change to the niagara custom version.")
```

<a id="sym-386679"></a>

## UNiagaraScriptSource::PostLoadFromEmitter::__anon2d3a33a20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 249 · function

```
UNiagaraScriptSource::PostLoadFromEmitter::__anon2d3a33a20102(UNiagaraNodeOutput* OutputNode)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [=]
250 Возвращает OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleEventScript && OutputNode->ScriptTypeIndex_DEPRECATED == EventScriptProperties.Script->UsageIndex_DEPRECATED
```

<a id="sym-386680"></a>

## FindObjectNamesRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 263 · function

```
void FindObjectNamesRecursive(UNiagaraGraph * InGraph,ENiagaraScriptUsage Usage,FGuid UsageId,FString EmitterUniqueName,TSet<UNiagaraGraph * > & VisitedGraphs,TMap<FName,UNiagaraDataInterface * > & Result)
```

AST · строки 263–304

```
265 Если (!InGraph)
267   Завершает вызов без значения
270 Объявляет — TArray<UNiagaraNode*> Nodes;
271 Объявляет — UNiagaraNodeOutput* OutputNode = InGraph->FindEquivalentOutputNode(Usage, UsageId);
272 Вызывает InGraph->BuildTraversal(Nodes, OutputNode)
273 Перебор — for (UEdGraphNode* Node : Nodes)
275   Если (UNiagaraNode* InNode = Cast<UNiagaraNode>(Node))
277     Если (UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(InNode))
279       Если (InputNode->Input.IsDataInterface())
281         Объявляет — UNiagaraDataInterface* DataInterface = InputNode->GetDataInterface();
282         Объявляет — bool bIsParameterMapDataInterface = false;
283         Объявляет — FName DIName = FNiagaraHlslTranslator::GetDataInterfaceName(InputNode->Input.GetName(), EmitterUniqueName, bIsParameterMapDataInterface);
284         Если (Result.Contains(DIName) && Result[DIName] != DataInterface)
286           Вызывает UE_LOGF(LogNiagaraEditor, Verbose, "Duplicate data interface name %ls in graph %ls. One of the data interfaces will override the other when resolving the name.", *DIName.ToString(), *InGraph->GetPathName())
288         Вызывает Result.Add(DIName, DataInterface)
290       Переходит к следующей итерации — continue;
293     Если (UNiagaraNodeFunctionCall* FunctionCallNode = Cast<UNiagaraNodeFunctionCall>(InNode))
295       Объявляет — UNiagaraGraph* FunctionGraph = FunctionCallNode->GetCalledGraph();
296       Если (VisitedGraphs.Contains(FunctionGraph) == false)
298         Вызывает VisitedGraphs.Add(FunctionGraph)
299         Вызывает FindObjectNamesRecursive(FunctionGraph, FunctionCallNode->GetCalledUsage(), FGuid(), EmitterUniqueName, VisitedGraphs, Result)
```

<a id="sym-386681"></a>

## UNiagaraScriptSource::ComputeObjectNameMap

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 306 · function

```
TMap<FName,UNiagaraDataInterface * > UNiagaraScriptSource::ComputeObjectNameMap(UNiagaraSystem & System,ENiagaraScriptUsage Usage,FGuid UsageId,FString EmitterUniqueName) const
```

AST · строки 306–362

```
308 Объявляет — TMap<FName, UNiagaraDataInterface*> Result;
309 Если (!NodeGraph)
311   Возвращает Result
314 Объявляет — TSet<UNiagaraGraph*> VisitedGraphs;
315 Если (Usage == ENiagaraScriptUsage::ParticleGPUComputeScript)
318   Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
319   Вызывает NodeGraph->GetNodesOfClass(OutputNodes)
320   Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
322     Если (OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleSpawnScript || OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated || OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleUpdateScript || OutputNode->GetUsage() == ENiagaraScriptUsage::ParticleSimulationStageScript)
327       Вызывает FindObjectNamesRecursive(NodeGraph, OutputNode->GetUsage(), OutputNode->GetUsageId(), EmitterUniqueName, VisitedGraphs, Result)
331 Иначе
334   Вызывает FindObjectNamesRecursive(NodeGraph, Usage, UsageId, EmitterUniqueName, VisitedGraphs, Result)
336   Если (Usage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated)
339     Вызывает FindObjectNamesRecursive(NodeGraph, ENiagaraScriptUsage::ParticleUpdateScript, FGuid(), EmitterUniqueName, VisitedGraphs, Result)
341   Иначе
341     Если (Usage == ENiagaraScriptUsage::SystemSpawnScript || Usage == ENiagaraScriptUsage::SystemUpdateScript)
344       Объявляет — ENiagaraScriptUsage EmitterUsage = Usage == ENiagaraScriptUsage::SystemSpawnScript ? ENiagaraScriptUsage::EmitterSpawnScript : ENiagaraScriptUsage::EmitterUpdateScript;
348       Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : System.GetEmitterHandles())
350         Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetIsEnabled() ? EmitterHandle.GetEmitterData() : nullptr;
351         Если (EmitterData)
353           Если (UNiagaraScriptSource* EmitterSource = Cast<UNiagaraScriptSource>(EmitterData->GraphSource); EmitterSource != nullptr)
355             Вызывает FindObjectNamesRecursive(EmitterSource->NodeGraph, EmitterUsage, FGuid(), EmitterHandle.GetUniqueInstanceName(), VisitedGraphs, Result)
361 Возвращает Result
```

<a id="sym-386682"></a>

## UNiagaraScriptSource::AddModuleIfMissing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 364 · function

```
bool UNiagaraScriptSource::AddModuleIfMissing(FString ModulePath,ENiagaraScriptUsage Usage,bool & bOutFoundModule)
```

AST · строки 364–387

```
366 Объявляет — FSoftObjectPath SystemUpdateScriptRef(ModulePath);
367 Объявляет — FAssetData ModuleScriptAsset;
368 Записывает в ModuleScriptAsset.PackageName значение SystemUpdateScriptRef.GetAssetPath().GetPackageName()
369 Записывает в ModuleScriptAsset.AssetName значение SystemUpdateScriptRef.GetAssetPath().GetAssetName()
370 Записывает в bOutFoundModule значение false
372 Если (ModuleScriptAsset.IsValid())
374   Записывает в bOutFoundModule значение true
375   Если (UNiagaraNodeOutput* OutputNode = NodeGraph->FindOutputNode(Usage))
377     Объявляет — TArray<UNiagaraNodeFunctionCall*> FoundCalls;
378     Если (!FNiagaraStackGraphUtilities::FindScriptModulesInStack(ModuleScriptAsset, *OutputNode, FoundCalls))
380       Вызывает FNiagaraStackGraphUtilities::AddScriptModuleToStack(ModuleScriptAsset, *OutputNode)
381       Возвращает true
386 Возвращает false
```

<a id="sym-386683"></a>

## UNiagaraScriptSource::MigrateParameterDataToHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 389 · function

```
void UNiagaraScriptSource::MigrateParameterDataToHierarchyRoot(FVersionedNiagaraScriptData & OwnerData)
```

AST · строки 389–395

```
391 Если (NodeGraph)
393   Вызывает NodeGraph->MigrateParameterScriptDataToHierarchyRoot(OwnerData)
```

<a id="sym-386684"></a>

## UNiagaraScriptSource::FixupRenamedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 397 · function

```
void UNiagaraScriptSource::FixupRenamedParameters(UNiagaraNodeFunctionCall * FunctionCallNode,TConstArrayView<FNiagaraVariable> ModuleInputVariables,FNiagaraParameterStore & RapidIterationParameters,const TArray<FNiagaraVariable> & OldRapidIterationVariables,const FVersionedNiagaraEmitter & VersionedEmitter,ENiagaraScriptUsage ScriptUsage) const
```

AST · строки 397–488

```
400 Объявляет — UNiagaraGraph* Graph = FunctionCallNode->GetCalledGraph();
401 Объявляет — const FString UniqueEmitterName = VersionedEmitter.Emitter ? VersionedEmitter.Emitter->GetUniqueEmitterName() : FString();
403 Объявляет — TArray<TOptional<FNiagaraVariableMetaData>, TInlineAllocator<16>> ModulePinMetaData;
404 Объявляет — TArray<FName, TInlineAllocator<16>> ModulePinAliasedName;
405 Объявляет — TArray<FString, TInlineAllocator<16>> ModulePinConstantName;
406 Объявляет — TArray<int32, TInlineAllocator<16>> ModulePinNameSpaceEnd;
408 Объявляет — const int32 ModuleInputPinCount = ModuleInputVariables.Num();
409 Вызывает ModulePinMetaData.Reserve(ModuleInputPinCount)
410 Вызывает ModulePinAliasedName.Reserve(ModuleInputPinCount)
411 Вызывает ModulePinConstantName.Reserve(ModuleInputPinCount)
412 Вызывает ModulePinNameSpaceEnd.Reserve(ModuleInputPinCount)
414 Объявляет — const FName FunctionName = *FunctionCallNode->GetFunctionName();
416 Цикл — for (int32 ModuleInputPinIt = 0; ModuleInputPinIt < ModuleInputPinCount; ++ModuleInputPinIt)
418   Объявляет — const FNiagaraVariable& ModuleInputVariable = ModuleInputVariables[ModuleInputPinIt];
420   Вызывает ModulePinMetaData.Add(Graph->GetMetaData(ModuleInputVariable))
421   Объявляет — FNiagaraParameterHandle AliasedFunctionInputHandle = FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(ModuleInputVariable.GetName(), FunctionName);
422   Объявляет — const FName& AliasedName = ModulePinAliasedName.Add_GetRef(AliasedFunctionInputHandle.GetParameterHandleString());
423   Объявляет — const FString& ConstantName = ModulePinConstantName.Add_GetRef(FNiagaraUtilities::CreateRapidIterationConstantName(AliasedName, *UniqueEmitterName, ScriptUsage));
425   Вызывает ConstantName.FindLastChar(TEXT('.'), ModulePinNameSpaceEnd.AddDefaulted_GetRef())
429 Перебор — for (const FNiagaraVariable& OldRapidIterationVar : OldRapidIterationVariables)
431   Если (FGuid* BoundGuid = RapidIterationParameters.ParameterGuidMapping.Find(OldRapidIterationVar))
433     Цикл — for (int32 ModuleInputPinIt = 0; ModuleInputPinIt < ModuleInputPinCount; ++ModuleInputPinIt)
435       Объявляет — const FNiagaraVariable& InputVar = ModuleInputVariables[ModuleInputPinIt];
436       Объявляет — const FStringView ConstantName(ModulePinConstantName[ModuleInputPinIt]);
437       Объявляет — const int32 NameSpaceEnd = ModulePinNameSpaceEnd[ModuleInputPinIt];
439       Объявляет — bool bNameMatches = FStringView(FNameBuilder(OldRapidIterationVar.GetName())) == ConstantName;
442       Если (NameSpaceEnd != INDEX_NONE)
444         Если (!OldRapidIterationVar.IsInNameSpace(ConstantName.Left(NameSpaceEnd)))
446           Переходит к следующей итерации — continue;
450       Объявляет — const TOptional<FNiagaraVariableMetaData>& VariableMetaData = ModulePinMetaData[ModuleInputPinIt];
452       Если (VariableMetaData.IsSet() && VariableMetaData->GetVariableGuid() == *BoundGuid)
455         Если (bNameMatches)
457           Переходит к следующей итерации — continue;
461         Объявляет — const FName& AliasedName = ModulePinAliasedName[ModuleInputPinIt];
462         Объявляет — FNiagaraVariable NewRapidIterationVar = FNiagaraStackGraphUtilities::CreateRapidIterationParameter(UniqueEmitterName, ScriptUsage, AliasedName, InputVar.GetType());
463         Вызывает RapidIterationParameters.RenameParameter(OldRapidIterationVar, NewRapidIterationVar.GetName())
464         Выходит из ближайшего цикла или switch — break;
468       Если (OldRapidIterationVar.GetType() == FNiagaraTypeDefinition::GetVec3Def() && InputVar.GetType() == FNiagaraTypeDefinition::GetPositionDef())
471         Если (!bNameMatches)
473           Переходит к следующей итерации — continue;
477         Если (RapidIterationParameters.IndexOf(OldRapidIterationVar) != INDEX_NONE)
479           Объявляет — FNiagaraVariable RapidIterationAlias(FNiagaraTypeDefinition::GetPositionDef(), OldRapidIterationVar.GetName());
480           Вызывает RapidIterationParameters.RemoveParameter(RapidIterationAlias)
481           Вызывает RapidIterationParameters.ChangeParameterType(OldRapidIterationVar, FNiagaraTypeDefinition::GetPositionDef())
482           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-386685"></a>

## UNiagaraScriptSource::InitializeNewParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 490 · function

```
void UNiagaraScriptSource::InitializeNewParameters(UNiagaraNodeFunctionCall * FunctionCallNode,TConstArrayView<FNiagaraVariable> ModuleInputVariables,FNiagaraParameterStore & RapidIterationParameters,const FVersionedNiagaraEmitter & VersionedEmitter,ENiagaraScriptUsage ScriptUsage,TSet<FNiagaraVariableBase> & ValidRapidIterationParameters) const
```

AST · строки 490–561

```
492 Объявляет — const FString UniqueEmitterName = VersionedEmitter.Emitter ? VersionedEmitter.Emitter->GetUniqueEmitterName() : FString();
493 Объявляет — UNiagaraGraph* Graph = FunctionCallNode->GetCalledGraph();
494 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = Graph->GetNiagaraSchema();
496 Объявляет — TArray<FName, TInlineAllocator<16>> PinNames;
497 Объявляет — TArray<UEdGraphPin*, TInlineAllocator<16>> DefaultPins;
498 Объявляет — TArray<FNiagaraParameterHandle, TInlineAllocator<16>> AliasHandles;
499 Объявляет — TArray<FNiagaraVariable, TInlineAllocator<16>> Parameters;
501 Объявляет — const int32 FunctionInputPinCount = ModuleInputVariables.Num();
502 Вызывает PinNames.Reserve(FunctionInputPinCount)
503 Вызывает DefaultPins.Reserve(FunctionInputPinCount)
504 Вызывает AliasHandles.Reserve(FunctionInputPinCount)
505 Вызывает Parameters.Reserve(FunctionInputPinCount)
507 Объявляет — const FName FunctionNodeName = *FunctionCallNode->GetFunctionName();
509 Цикл — for (int32 FunctionInputPinIt = 0; FunctionInputPinIt < FunctionInputPinCount; ++FunctionInputPinIt)
511   Объявляет — const FNiagaraVariable& ModuleInputVariable = ModuleInputVariables[FunctionInputPinIt];
512   Если (ModuleInputVariable.GetType().IsValid() == false)
514     Вызывает UE_LOGF(LogNiagaraEditor, Error, "Invalid input type found while attempting initialize new rapid iteration parameters. Function Node: %ls %ls Input Name: %ls", *FunctionCallNode->GetPathName(), *FunctionCallNode->GetFunctionName(), *ModuleInputVariable.GetName().ToString())
516     Переходит к следующей итерации — continue;
519   Если (FNiagaraStackGraphUtilities::IsRapidIterationType(ModuleInputVariable.GetType()))
521     Объявляет — FNiagaraParameterHandle AliasedFunctionInputHandle = FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(ModuleInputVariable.GetName(), FunctionNodeName);
522     Объявляет — FNiagaraVariable RapidIterationParameter = FNiagaraStackGraphUtilities::CreateRapidIterationParameter(UniqueEmitterName, ScriptUsage, AliasedFunctionInputHandle.GetParameterHandleString(), ModuleInputVariable.GetType());
523     Вызывает ValidRapidIterationParameters.Add(RapidIterationParameter)
524     Объявляет — int32 ParameterIndex = RapidIterationParameters.IndexOf(RapidIterationParameter);
527     Если (ParameterIndex == INDEX_NONE)
529       Вызывает PinNames.Add(ModuleInputVariable.GetName())
530       Вызывает AliasHandles.Add(AliasedFunctionInputHandle)
531       Вызывает Parameters.Add(RapidIterationParameter)
536 Если (!PinNames.IsEmpty())
538   Объявляет — const int32 DefaultPinCount = PinNames.Num();
539   Вызывает DefaultPins.Init(nullptr, DefaultPinCount)
541   Объявляет — FCompileConstantResolver ConstantResolver(VersionedEmitter, ScriptUsage);
542   Вызывает FunctionCallNode->FindParameterMapDefaultValuePins(PinNames, ScriptUsage, ConstantResolver, DefaultPins)
544   Цикл — for (int32 DefaultPinIt = 0; DefaultPinIt < DefaultPinCount; ++DefaultPinIt)
546     Объявляет — UEdGraphPin* DefaultPin = DefaultPins[DefaultPinIt];
547     Если (DefaultPin != nullptr && DefaultPin->LinkedTo.Num() == 0)
550       Объявляет — UEdGraphPin* OverridePin = FNiagaraStackGraphUtilities::GetStackFunctionInputOverridePin(*FunctionCallNode, AliasHandles[DefaultPinIt]);
551       Если (OverridePin == nullptr)
553         Объявляет — FNiagaraVariable DefaultVariable = NiagaraSchema->PinToNiagaraVariable(DefaultPin, true);
554         Вызывает check(DefaultVariable.GetData() != nullptr)
555         Объявляет — bool bAddParameterIfMissing = true;
556         Вызывает RapidIterationParameters.SetParameterData(DefaultVariable.GetData(), Parameters[DefaultPinIt], bAddParameterIfMissing)
```

<a id="sym-386686"></a>

## UNiagaraScriptSource::CleanUpOldAndInitializeNewRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 563 · function

```
void UNiagaraScriptSource::CleanUpOldAndInitializeNewRapidIterationParameters(const FVersionedNiagaraEmitter & Emitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FNiagaraParameterStore & RapidIterationParameters) const
```

AST · строки 563–633

```
565 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_ScriptSource_InitializeNewRapidIterationParameters)
566 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
567 Если (ScriptUsage == ENiagaraScriptUsage::ParticleGPUComputeScript)
569   Объявляет — TArray<UNiagaraNodeOutput*> TempOutputNodes;
570   Вызывает NodeGraph->FindOutputNodes(TempOutputNodes)
571   Перебор — for (UNiagaraNodeOutput* OutputNode : TempOutputNodes)
573     Если (UNiagaraScript::IsParticleScript(OutputNode->GetUsage()))
575       Вызывает OutputNodes.AddUnique(OutputNode)
579 Иначе
581   Объявляет — UNiagaraNodeOutput* OutputNode = NodeGraph->FindEquivalentOutputNode(ScriptUsage, ScriptUsageId);
582   Вызывает OutputNodes.Add(OutputNode)
585 Объявляет — TArray<FNiagaraVariable> OldRapidIterationVariables;
586 Вызывает RapidIterationParameters.GetParameters(OldRapidIterationVariables)
588 Объявляет — TSet<FNiagaraVariableBase> ValidRapidIterationParameters;
589 Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
591   Если (OutputNode != nullptr)
593     Объявляет — TArray<UNiagaraNode*> Nodes;
594     Вызывает NodeGraph->BuildTraversal(Nodes, OutputNode)
596     Перебор — for(UNiagaraNode* Node : Nodes)
598       Объявляет — UNiagaraNodeFunctionCall* FunctionCallNode = Cast<UNiagaraNodeFunctionCall>(Node);
599       Если (FunctionCallNode == nullptr || FunctionCallNode->HasValidScriptAndGraph() == false)
601         Переходит к следующей итерации — continue;
605       Объявляет — UNiagaraGraph* Graph = FunctionCallNode->GetCalledGraph();
606       Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = Graph->GetNiagaraSchema();
608       Объявляет — TArray<FNiagaraVariable> ModuleInputVariables;
609       Объявляет — FCompileConstantResolver ConstantResolver(Emitter, ScriptUsage);
611       Вызывает GetStackFunctionInputs(*FunctionCallNode, ModuleInputVariables, ConstantResolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly)
614       Если (!ModuleInputVariables.IsEmpty())
616         Вызывает FixupRenamedParameters(FunctionCallNode, ModuleInputVariables, RapidIterationParameters, OldRapidIterationVariables, Emitter, ScriptUsage)
617         Вызывает InitializeNewParameters(FunctionCallNode, ModuleInputVariables, RapidIterationParameters, Emitter, OutputNode->GetUsage(), ValidRapidIterationParameters)
624 Объявляет — TArray<FNiagaraVariable> CurrentRapidIterationVariables;
625 Вызывает RapidIterationParameters.GetParameters(CurrentRapidIterationVariables)
626 Перебор — for (const FNiagaraVariable& CurrentRapidIterationVariable : CurrentRapidIterationVariables)
628   Если (ValidRapidIterationParameters.Contains(CurrentRapidIterationVariable) == false)
630     Вызывает RapidIterationParameters.RemoveParameter(CurrentRapidIterationVariable)
```

<a id="sym-386687"></a>

## UNiagaraScriptSource::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 681 · function

```
void UNiagaraScriptSource::OnGraphChanged(const FEdGraphEditAction & Action)
```

Передаёт управление OnChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-386688"></a>

## UNiagaraScriptSource::OnGraphDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 686 · function

```
void UNiagaraScriptSource::OnGraphDataInterfaceChanged()
```

Передаёт управление OnChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-386689"></a>

## UNiagaraScriptSource::GetChangeID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 691 · function

```
FGuid UNiagaraScriptSource::GetChangeID()
```

Возвращает результат NodeGraph->GetChangeID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает NodeGraph->GetChangeID()
```

<a id="sym-386690"></a>

## UNiagaraScriptSource::GetOuterEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 696 · function

```
FVersionedNiagaraEmitter UNiagaraScriptSource::GetOuterEmitter() const
```

AST · строки 696–711

```
698 Объявляет — UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(GetOuter());
699 Если (Emitter == nullptr)
701   Возвращает FVersionedNiagaraEmitter()
703 Перебор — for (FNiagaraAssetVersion& Version : Emitter->GetAllAvailableVersions())
705   Если (FVersionedNiagaraEmitterData* EmitterData = Emitter->GetEmitterData(Version.VersionGuid); EmitterData->GraphSource == this)
707     Возвращает FVersionedNiagaraEmitter(Emitter, Version.VersionGuid)
710 Возвращает FVersionedNiagaraEmitter()
```

<a id="sym-386691"></a>

## UNiagaraScriptSource::CollectDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 713 · function

```
void UNiagaraScriptSource::CollectDataInterfaces(TArray<const UNiagaraDataInterfaceBase * > & DataInterfaces) const
```

AST · строки 713–738

```
715 Если (!NodeGraph)
717   Завершает вызов без значения
719 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
720 Вызывает NodeGraph->FindOutputNodes(OutputNodes)
722 Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
724   Объявляет — TArray<UNiagaraNode*> TraversalNodes;
725   Вызывает NodeGraph->BuildTraversal(TraversalNodes, OutputNode, true)
727   Перебор — for (const UNiagaraNode* TraversalNode : TraversalNodes)
729     Если (const UNiagaraNodeInput* NodeInput = Cast<const UNiagaraNodeInput>(TraversalNode))
731       Если (NodeInput->Input.IsDataInterface())
733         Вызывает DataInterfaces.Add(NodeInput->GetDataInterface())
```

<a id="sym-386692"></a>

## UNiagaraScriptSource::SynchronizeGraphParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 740 · function

```
void UNiagaraScriptSource::SynchronizeGraphParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitionsBase * > TargetDefinitions,const TArray<UNiagaraParameterDefinitionsBase * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

AST · строки 740–754

```
747 Если (!NodeGraph)
749   Завершает вызов без значения
751 Объявляет — TArray<UNiagaraParameterDefinitions*> QualifiedTargetDefinitions = FNiagaraEditorUtilities::DowncastParameterDefinitionsBaseArray(TargetDefinitions);
752 Объявляет — TArray<UNiagaraParameterDefinitions*> QualifiedAllDefinitions = FNiagaraEditorUtilities::DowncastParameterDefinitionsBaseArray(AllDefinitions);
753 Вызывает NodeGraph->SynchronizeParametersWithParameterDefinitions(QualifiedTargetDefinitions, QualifiedAllDefinitions, AllDefinitionsParameterIds, Subscriber, Args)
```

<a id="sym-386693"></a>

## UNiagaraScriptSource::RenameGraphAssignmentAndSetNodePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 756 · function

```
void UNiagaraScriptSource::RenameGraphAssignmentAndSetNodePins(const FName OldName,const FName NewName)
```

AST · строки 756–763

```
758 Если (!NodeGraph)
760   Завершает вызов без значения
762 Вызывает NodeGraph->RenameAssignmentAndSetNodePins(OldName, NewName)
```

<a id="sym-386694"></a>

## UNiagaraScriptSource::GetLinkedPositionTypeInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 765 · function

```
void UNiagaraScriptSource::GetLinkedPositionTypeInputs(const TArray<FNiagaraVariable> & ParametersToCheck,TSet<FNiagaraVariable> & OutLinkedParameters)
```

AST · строки 765–822

```
767 Если (!NodeGraph)
769   Завершает вызов без значения
771 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
772 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
773 Вызывает NodeGraph->FindOutputNodes(OutputNodes)
775 Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
777   Объявляет — TArray<UNiagaraNode*> TraversalNodes;
778   Вызывает NodeGraph->BuildTraversal(TraversalNodes, OutputNode, true)
780   Перебор — for (UNiagaraNode* TraversalNode : TraversalNodes)
782     Объявляет — UNiagaraNodeFunctionCall* FunctionCallNode = Cast<UNiagaraNodeFunctionCall>(TraversalNode);
783     Если (!FunctionCallNode)
785       Переходит к следующей итерации — continue;
787     Объявляет — UNiagaraNodeParameterMapSet* OverrideNode = FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode(*FunctionCallNode);
788     Если (!OverrideNode)
790       Переходит к следующей итерации — continue;
794     Объявляет — TArray<UEdGraphPin*> OverrideInputPins;
795     Объявляет — TArray<UEdGraphPin*> LinkedModuleOutputs;
796     Вызывает OverrideNode->GetInputPins(OverrideInputPins)
797     Перебор — for (UEdGraphPin* OverridePin : OverrideInputPins)
799       Если (OverridePin->Direction != EGPD_Input || !OverridePin->PinName.ToString().StartsWith(FunctionCallNode->GetFunctionName()))
801         Переходит к следующей итерации — continue;
805       Если (UEdGraphPin* LinkedValuePin = FNiagaraStackGraphUtilities::GetLinkedValueHandleForFunctionInput(*OverridePin))
807         Перебор — for (const FNiagaraVariable& UserVar : ParametersToCheck)
809           Если (LinkedValuePin->PinName == UserVar.GetName())
811             Объявляет — FNiagaraVariable LinkedInputVar = Schema->PinToNiagaraVariable(OverridePin);
812             Если (LinkedInputVar.GetType() == FNiagaraTypeDefinition::GetPositionDef())
814               Вызывает OutLinkedParameters.Add(UserVar)
```

<a id="sym-386695"></a>

## UNiagaraScriptSource::ChangedLinkedInputTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 824 · function

```
void UNiagaraScriptSource::ChangedLinkedInputTypes(const FNiagaraVariable & ParametersToChange,const FNiagaraTypeDefinition & NewType)
```

AST · строки 824–831

```
826 Если (!NodeGraph)
828   Завершает вызов без значения
830 Вызывает NodeGraph->ChangeParameterType({ParametersToChange}, NewType)
```

<a id="sym-386696"></a>

## UNiagaraScriptSource::ReplaceScriptReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptSource.cpp, строка 833 · function

```
void UNiagaraScriptSource::ReplaceScriptReferences(UNiagaraScript * OldScript,UNiagaraScript * NewScript)
```

AST · строки 833–840

```
835 Если (!NodeGraph)
837   Завершает вызов без значения
839 Вызывает NodeGraph->ReplaceScriptReferences(OldScript, NewScript)
```

<a id="sym-386697"></a>

## UNiagaraScriptVariable::UNiagaraScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 16 · function

```
UNiagaraScriptVariable::UNiagaraScriptVariable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer) , DefaultMode(ENiagaraDefaultMode::Value) , DefaultValueVariant() , StaticSwitchDefaultValue(0) , bIsStaticSwitch(false) , bSubscribedToParameterDefinitions(false) , ChangeId(FGuid()) , bOverrideParameterDefinitionsDefaultValue(false)
25 Пустое тело функции.
```

<a id="sym-386698"></a>

## UNiagaraScriptVariable::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 28 · function

```
void UNiagaraScriptVariable::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–45

```
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
32 Ветка препроцессора — #if WITH_EDITOR
33   Вызывает UpdateChangeId()
35   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(GetOuter()))
37     Вызывает Graph->ScriptVariableChanged(Variable)
38     Вызывает Graph->NotifyGraphNeedsRecompile()
40   Иначе
40     Если (UNiagaraParameterDefinitions* Definitions = Cast<UNiagaraParameterDefinitions>(GetOuter()))
42       Вызывает Definitions->NotifyParameterDefinitionsChanged()
```

<a id="sym-386699"></a>

## UNiagaraScriptVariable::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 47 · function

```
void UNiagaraScriptVariable::Init(const FNiagaraVariable & InVar,const FNiagaraVariableMetaData & InVarMetaData)
```

AST · строки 47–61

```
49 Записывает в Variable значение InVar
50 Записывает в Metadata значение InVarMetaData
51 Вызывает AllocateData()
53 Если (!Metadata.GetVariableGuid().IsValid())
55   Вызывает Metadata.CreateNewGuid()
57 Если (ChangeId.IsValid() == false)
59   Вызывает UpdateChangeId()
```

<a id="sym-386700"></a>

## UNiagaraScriptVariable::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 63 · function

```
void UNiagaraScriptVariable::InitFrom(const UNiagaraScriptVariable * Value,bool bCreateNewGuid)
```

AST · строки 63–79

```
65 Цикл — for (TFieldIterator<FProperty> PropertyIt(GetClass(), EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
67   Объявляет — FProperty* Property = *PropertyIt;
68   Объявляет — const uint8* SourceAddr = Property->ContainerPtrToValuePtr<uint8>(Value);
69   Объявляет — uint8* DestinationAddr = Property->ContainerPtrToValuePtr<uint8>(this);
71   Вызывает Property->CopyCompleteValue(DestinationAddr, SourceAddr)
75 Если (bCreateNewGuid)
77   Вызывает Metadata.CreateNewGuid()
```

<a id="sym-386701"></a>

## UNiagaraScriptVariable::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 81 · function

```
void UNiagaraScriptVariable::PostLoad()
```

AST · строки 81–110

```
83 Вызывает Super::PostLoad()
85 Если (GIsEditor)
87   Вызывает SetFlags(RF_Transactional)
90 Если (!Metadata.GetVariableGuid().IsValid())
92   Вызывает Metadata.SetVariableGuid(GenerateStableGuid(this))
94 Если (ChangeId.IsValid() == false)
96   Вызывает UpdateChangeId()
100 Объявляет — const int32 NiagaraCustomVersion = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
101 Если (NiagaraCustomVersion < FNiagaraCustomVersion::MoveDefaultValueFromFNiagaraVariableMetaDataToUNiagaraScriptVariable)
103   Вызывает AllocateData()
104   Если (Metadata.GetIsStaticSwitch_DEPRECATED())
106     Вызывает SetIsStaticSwitch(true)
107     Вызывает SetStaticSwitchDefaultValue(Metadata.GetStaticSwitchDefaultValue_DEPRECATED())
```

<a id="sym-386702"></a>

## UNiagaraScriptVariable::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 112 · function

```
bool UNiagaraScriptVariable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 112–127

```
114 Объявляет — bool bSuccess = InVisitor->UpdatePOD<uint8>(TEXT("NiagaraScriptVariable.DefaultMode"), static_cast<uint8>(DefaultMode)) && InVisitor->UpdateName(TEXT("NiagaraScriptVariable.DefaultBinding.Name"), DefaultBinding.Name) && InVisitor->UpdatePOD(TEXT("NiagaraScriptVariable.StaticSwitchDefaultValue"), StaticSwitchDefaultValue) && InVisitor->UpdatePOD(TEXT("NiagaraScriptVariable.bIsStaticSwitch"), bIsStaticSwitch) && Variable.AppendCompileHash(InVisitor) && DefaultValueVariant.AppendCompileHash(InVisitor);
121 Перебор — for (const FName& AlternateAlias : Metadata.AlternateAliases)
123   Записывает в bSuccess значение bSuccess && InVisitor->UpdateName(TEXT("NiagaraScriptVariable.Metadata.AlternateAliases"), AlternateAlias)
126 Возвращает bSuccess
```

<a id="sym-386703"></a>

## UNiagaraScriptVariable::SetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 129 · function

```
void UNiagaraScriptVariable::SetIsSubscribedToParameterDefinitions(bool bInSubscribedToParameterDefinitions)
```

AST · строки 129–137

```
132 Если (bInSubscribedToParameterDefinitions && (ChangeId.IsValid() == false))
134   Вызывает UpdateChangeId()
136 Записывает в bSubscribedToParameterDefinitions значение bInSubscribedToParameterDefinitions
```

<a id="sym-386704"></a>

## UNiagaraScriptVariable::SetIsOverridingParameterDefinitionsDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 139 · function

```
void UNiagaraScriptVariable::SetIsOverridingParameterDefinitionsDefaultValue(bool bInOverridingParameterDefinitionsDefaultValue)
```

AST · строки 139–143

```
141 Вызывает ensureMsgf(GetIsSubscribedToParameterDefinitions(), TEXT("Set overriding parameter definitions default value but script var is not synchronizing with a parameter definitions!"))
142 Записывает в bOverrideParameterDefinitionsDefaultValue значение bInOverridingParameterDefinitionsDefaultValue
```

<a id="sym-386705"></a>

## UNiagaraScriptVariable::DefaultsAreEquivalent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 146 · function

```
bool UNiagaraScriptVariable::DefaultsAreEquivalent(const UNiagaraScriptVariable * ScriptVarA,const UNiagaraScriptVariable * ScriptVarB)
```

AST · строки 146–169

```
148 Если (ScriptVarA->DefaultMode != ScriptVarB->DefaultMode)
150   Возвращает false
153 Выбор ветви — switch (ScriptVarA->DefaultMode)
154   Ветка ENiagaraDefaultMode::Binding
155     Возвращает ScriptVarA->DefaultBinding.GetName() == ScriptVarB->DefaultBinding.GetName()
156   Ветка ENiagaraDefaultMode::Custom
157     Возвращает false
158   Ветка ENiagaraDefaultMode::FailIfPreviouslyNotSet
159     Возвращает true
160   Ветка ENiagaraDefaultMode::Value
161     Вызывает ensureMsgf( ScriptVarA->GetDefaultValueVariant().GetMode() != ENiagaraVariantMode::None && ScriptVarB->GetDefaultValueVariant().GetMode() != ENiagaraVariantMode::None, TEXT("Encountered UNiagaraScriptVariable with invalid DefaultValueVariant mode! Was it not postloaded?"))
164     Возвращает ScriptVarA->GetDefaultValueVariant() == ScriptVarB->GetDefaultValueVariant()
165 Операция — ;
167 Вызывает ensureMsgf(false, TEXT("Encountered unknown ENiagaraDefaultMode when comparing UNiagaraScriptVariable defaults!"))
168 Возвращает false
```

<a id="sym-386706"></a>

## UNiagaraScriptVariable::GenerateStableGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 171 · function

```
FGuid UNiagaraScriptVariable::GenerateStableGuid(const UNiagaraScriptVariable * ScriptVariable)
```

AST · строки 171–187

```
177 Объявляет — FString IdentifierString = ScriptVariable->GetPathName() + ScriptVariable->Variable.GetName().ToString() + ScriptVariable->Variable.GetType().GetName();
180 Объявляет — uint32 HashBuffer[]{ 0, 0, 0, 0 };
181 Объявляет — FMD5 IdentifierStringHash;
182 Вызывает IdentifierStringHash.Update((uint8*)GetData(IdentifierString), IdentifierString.Len() * sizeof(TCHAR))
183 Вызывает IdentifierStringHash.Final((uint8*)&HashBuffer)
186 Возвращает FGuid(HashBuffer[0], HashBuffer[1], HashBuffer[2], HashBuffer[3])
```

<a id="sym-386707"></a>

## FNiagaraScriptVariableData::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 189 · function

```
void FNiagaraScriptVariableData::Init(const FNiagaraVariable & InVariable,const FNiagaraVariableMetaData & InMetadata)
```

AST · строки 189–204

```
191 Записывает в Variable значение InVariable
192 Записывает в Metadata значение InMetadata
194 Вызывает AllocateData()
196 Если (!Metadata.GetVariableGuid().IsValid())
198   Вызывает Metadata.CreateNewGuid()
200 Если (ChangeId.IsValid() == false)
202   Вызывает UpdateChangeId()
```

<a id="sym-386708"></a>

## FNiagaraScriptVariableData::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 206 · function

```
void FNiagaraScriptVariableData::InitFrom(const UNiagaraScriptVariable & ScriptVariable,bool bCreateNewGuid)
```

AST · строки 206–225

```
208 Вызывает Init(ScriptVariable.Variable, ScriptVariable.Metadata)
210 Записывает в DefaultMode значение ScriptVariable.DefaultMode
211 Записывает в DefaultBinding значение ScriptVariable.DefaultBinding
212 Записывает в bSubscribedToParameterDefinitions значение ScriptVariable.GetIsSubscribedToParameterDefinitions()
213 Записывает в bOverrideParameterDefinitionsDefaultValue значение ScriptVariable.GetIsOverridingParameterDefinitionsDefaultValue()
215 Записывает в DefaultValueVariant значение ScriptVariable.GetDefaultValueVariant()
216 Записывает в StaticSwitchDefaultValue значение ScriptVariable.GetStaticSwitchDefaultValue()
217 Записывает в bIsStaticSwitch значение ScriptVariable.GetIsStaticSwitch()
218 Записывает в ChangeId значение ScriptVariable.GetChangeId()
221 Если (bCreateNewGuid)
223   Вызывает Metadata.CreateNewGuid()
```

<a id="sym-386709"></a>

## FNiagaraScriptVariableData::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 227 · function

```
void FNiagaraScriptVariableData::InitFrom(const FNiagaraScriptVariableData & Source,bool bCreateNewGuid)
```

AST · строки 227–246

```
229 Вызывает Init(Source.Variable, Source.Metadata)
231 Записывает в DefaultMode значение Source.DefaultMode
232 Записывает в DefaultBinding значение Source.DefaultBinding
233 Записывает в bSubscribedToParameterDefinitions значение Source.GetIsSubscribedToParameterDefinitions()
234 Записывает в bOverrideParameterDefinitionsDefaultValue значение Source.GetIsOverridingParameterDefinitionsDefaultValue()
236 Записывает в DefaultValueVariant значение Source.DefaultValueVariant
237 Записывает в StaticSwitchDefaultValue значение Source.StaticSwitchDefaultValue
238 Записывает в bIsStaticSwitch значение Source.bIsStaticSwitch
239 Записывает в ChangeId значение Source.ChangeId
242 Если (bCreateNewGuid)
244   Вызывает Metadata.CreateNewGuid()
```

<a id="sym-386710"></a>

## FNiagaraScriptVariableData::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraScriptVariable.cpp, строка 248 · function

```
bool FNiagaraScriptVariableData::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 248–255

```
250 Если (!FNiagaraEditorUtilities::NestedPropertiesAppendCompileHash(static_cast<const void*>(this), StaticStruct(), EFieldIteratorFlags::ExcludeSuper, StaticStruct()->GetName(), InVisitor))
252   Возвращает false
254 Возвращает true
```

<a id="sym-386711"></a>

## UNiagaraSimCacheFactoryNew::UNiagaraSimCacheFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSimCacheFactoryNew.cpp, строка 8 · function

```
UNiagaraSimCacheFactoryNew::UNiagaraSimCacheFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
10 Записывает в SupportedClass значение UNiagaraSimCache::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-386712"></a>

## UNiagaraSimCacheFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSimCacheFactoryNew.cpp, строка 15 · function

```
bool UNiagaraSimCacheFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-386713"></a>

## UNiagaraSimCacheFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSimCacheFactoryNew.cpp, строка 20 · function

```
UObject * UNiagaraSimCacheFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–23

```
22 Возвращает NewObject<UNiagaraSimCache>(InParent, InClass, InName, Flags)
```

<a id="sym-386714"></a>

## UNiagaraSimCacheFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSimCacheFactoryNew.h, строка 15 · prototype

```
bool UNiagaraSimCacheFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386712)

<a id="sym-386715"></a>

## UNiagaraSimCacheFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSimCacheFactoryNew.h, строка 16 · prototype

```
UObject * UNiagaraSimCacheFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386713)

<a id="sym-386716"></a>

## UNiagaraStackEditorData::GetStackEntryIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 10 · function

```
bool UNiagaraStackEditorData::GetStackEntryIsRenamePending(const FString & StackEntryKey) const
```

AST · строки 10–14

```
12 Объявляет — const bool* bIsRenamePendingPtr = StackEntryKeyToRenamePendingMap.Find(StackEntryKey);
13 Возвращает bIsRenamePendingPtr != nullptr && *bIsRenamePendingPtr
```

<a id="sym-386717"></a>

## UNiagaraStackEditorData::SetStackEntryIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 16 · function

```
void UNiagaraStackEditorData::SetStackEntryIsRenamePending(const FString & StackEntryKey,bool bIsRenamePending)
```

AST · строки 16–19

```
18 Записывает в StackEntryKeyToRenamePendingMap.FindOrAdd(StackEntryKey) значение bIsRenamePending
```

<a id="sym-386718"></a>

## UNiagaraStackEditorData::GetStackEntryIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 21 · function

```
bool UNiagaraStackEditorData::GetStackEntryIsExpanded(const FString & StackEntryKey,bool bIsExpandedDefault) const
```

AST · строки 21–25

```
23 Объявляет — const bool* bIsExpandedPtr = StackEntryKeyToExpandedMap.Find(StackEntryKey);
24 Возвращает bIsExpandedPtr != nullptr ? *bIsExpandedPtr : bIsExpandedDefault
```

<a id="sym-386719"></a>

## UNiagaraStackEditorData::SetStackEntryIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 27 · function

```
void UNiagaraStackEditorData::SetStackEntryIsExpanded(const FString & StackEntryKey,bool bIsExpanded)
```

AST · строки 27–41

```
29 Объявляет — bool bBroadcast = false;
30 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the expanded state with an empty key")))
33   Записывает в bBroadcast значение GetStackEntryIsExpanded(StackEntryKey, true) != bIsExpanded
34   Записывает в StackEntryKeyToExpandedMap.FindOrAdd(StackEntryKey) значение bIsExpanded
37 Если (bBroadcast)
39   Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-386720"></a>

## UNiagaraStackEditorData::GetStackEntryIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 43 · function

```
bool UNiagaraStackEditorData::GetStackEntryIsExpandedInOverview(const FString & StackEntryKey,bool bIsExpandedDefault) const
```

AST · строки 43–47

```
45 Объявляет — const bool* bIsExpandedPtr = StackEntryKeyToExpandedOverviewMap.Find(StackEntryKey);
46 Возвращает bIsExpandedPtr != nullptr ? *bIsExpandedPtr : bIsExpandedDefault
```

<a id="sym-386721"></a>

## UNiagaraStackEditorData::SetStackEntryIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 49 · function

```
void UNiagaraStackEditorData::SetStackEntryIsExpandedInOverview(const FString & StackEntryKey,bool bIsExpanded)
```

AST · строки 49–63

```
51 Объявляет — bool bBroadcast = false;
52 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the expanded state with an empty key")))
55   Записывает в bBroadcast значение GetStackEntryIsExpandedInOverview(StackEntryKey, true) != bIsExpanded
56   Записывает в StackEntryKeyToExpandedOverviewMap.FindOrAdd(StackEntryKey) значение bIsExpanded
59 Если (bBroadcast)
61   Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-386722"></a>

## UNiagaraStackEditorData::GetStackEntryWasExpandedPreSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 65 · function

```
bool UNiagaraStackEditorData::GetStackEntryWasExpandedPreSearch(const FString & StackEntryKey,bool bWasExpandedPreSearchDefault) const
```

AST · строки 65–69

```
67 Объявляет — const bool* bWasExpandedPreSearchPtr = StackEntryKeyToPreSearchExpandedMap.Find(StackEntryKey);
68 Возвращает bWasExpandedPreSearchPtr != nullptr ? *bWasExpandedPreSearchPtr : bWasExpandedPreSearchDefault
```

<a id="sym-386723"></a>

## UNiagaraStackEditorData::SetStackEntryWasExpandedPreSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 71 · function

```
void UNiagaraStackEditorData::SetStackEntryWasExpandedPreSearch(const FString & StackEntryKey,bool bWasExpandedPreSearch)
```

AST · строки 71–77

```
73 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the pre-search expanded state with an empty key")))
75   Записывает в StackEntryKeyToPreSearchExpandedMap.FindOrAdd(StackEntryKey) значение bWasExpandedPreSearch
```

<a id="sym-386724"></a>

## UNiagaraStackEditorData::GetAllStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 79 · function

```
const TMap<FString,FNiagaraStackNoteData> & UNiagaraStackEditorData::GetAllStackNotes()
```

Границы Ctags · строки 79–82

```
81 Возвращает StackNotes
```

<a id="sym-386725"></a>

## UNiagaraStackEditorData::GetStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 84 · function

```
TOptional<FNiagaraStackNoteData> UNiagaraStackEditorData::GetStackNote(const FString & StackEntryKey)
```

AST · строки 84–92

```
86 Если (StackNotes.Contains(StackEntryKey))
88   Возвращает StackNotes[StackEntryKey]
91 Возвращает {}
```

<a id="sym-386726"></a>

## UNiagaraStackEditorData::HasStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 94 · function

```
bool UNiagaraStackEditorData::HasStackNote(const FString & StackEntryKey)
```

AST · строки 94–102

```
96 Если (StackNotes.Contains(StackEntryKey))
98   Возвращает true
101 Возвращает false
```

<a id="sym-386727"></a>

## UNiagaraStackEditorData::AddOrReplaceStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 104 · function

```
void UNiagaraStackEditorData::AddOrReplaceStackNote(const FString & StackEntryKey,FNiagaraStackNoteData NewStackMessage,bool bBroadcast)
```

AST · строки 104–112

```
106 Вызывает StackNotes.Add(StackEntryKey, NewStackMessage)
108 Если (bBroadcast)
110   Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-386728"></a>

## UNiagaraStackEditorData::DeleteStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 114 · function

```
void UNiagaraStackEditorData::DeleteStackNote(const FString & StackEntryKey)
```

AST · строки 114–120

```
116 Если (StackNotes.Contains(StackEntryKey))
118   Вызывает StackNotes.Remove(StackEntryKey)
```

<a id="sym-386729"></a>

## UNiagaraStackEditorData::TransferDeprecatedStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 122 · function

```
void UNiagaraStackEditorData::TransferDeprecatedStackNotes(const UNiagaraNodeFunctionCall & FunctionCallNode)
```

AST · строки 122–131

```
124 Перебор — for(const FNiagaraStackMessage& StackMessage : FunctionCallNode.GetDeprecatedCustomNotes())
126   Объявляет — FNiagaraStackNoteData StackNoteData;
127   Записывает в StackNoteData.MessageHeader значение StackMessage.ShortDescription
128   Записывает в StackNoteData.Message значение StackMessage.MessageText
129   Вызывает AddOrReplaceStackNote(FNiagaraStackGraphUtilities::StackKeys::GenerateStackModuleEditorDataKey(FunctionCallNode), StackNoteData, false)
```

<a id="sym-386730"></a>

## UNiagaraStackEditorData::GetStackEntryInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 133 · function

```
ENiagaraStackEntryInlineDisplayMode UNiagaraStackEditorData::GetStackEntryInlineDisplayMode(const FString & StackEntryKey) const
```

AST · строки 133–137

```
135 Объявляет — const ENiagaraStackEntryInlineDisplayMode* InlineDisplayModePtr = StackEntryKeyToInlineDisplayModeMap.Find(StackEntryKey);
136 Возвращает InlineDisplayModePtr != nullptr ? *InlineDisplayModePtr : ENiagaraStackEntryInlineDisplayMode::None
```

<a id="sym-386731"></a>

## UNiagaraStackEditorData::SetStackEntryInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 139 · function

```
void UNiagaraStackEditorData::SetStackEntryInlineDisplayMode(const FString & StackEntryKey,ENiagaraStackEntryInlineDisplayMode InlineDisplayMode)
```

AST · строки 139–152

```
141 Объявляет — bool bBroadcast = false;
142 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the inline display mode with an empty key")))
144   Записывает в bBroadcast значение GetStackEntryInlineDisplayMode(StackEntryKey) != InlineDisplayMode
145   Записывает в StackEntryKeyToInlineDisplayModeMap.FindOrAdd(StackEntryKey) значение InlineDisplayMode
148 Если (bBroadcast)
150   Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-386732"></a>

## UNiagaraStackEditorData::GetStackItemShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 154 · function

```
bool UNiagaraStackEditorData::GetStackItemShowAdvanced(const FString & StackEntryKey,bool bShowAdvancedDefault) const
```

AST · строки 154–158

```
156 Объявляет — const bool* bShowAdvancedPtr = StackItemKeyToShowAdvancedMap.Find(StackEntryKey);
157 Возвращает bShowAdvancedPtr != nullptr ? *bShowAdvancedPtr : bShowAdvancedDefault
```

<a id="sym-386733"></a>

## UNiagaraStackEditorData::SetStackItemShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 160 · function

```
void UNiagaraStackEditorData::SetStackItemShowAdvanced(const FString & StackEntryKey,bool bShowAdvanced)
```

AST · строки 160–166

```
162 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the show advanced state with an empty key")))
164   Записывает в StackItemKeyToShowAdvancedMap.FindOrAdd(StackEntryKey) значение bShowAdvanced
```

<a id="sym-386734"></a>

## UNiagaraStackEditorData::GetStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 168 · function

```
FText UNiagaraStackEditorData::GetStackEntryActiveSection(const FString & StackEntryKey,FText ActiveSectionDefault) const
```

AST · строки 168–172

```
170 Объявляет — const FText* ActiveSectionPtr = StackEntryKeyToActiveSectionMap.Find(StackEntryKey);
171 Возвращает ActiveSectionPtr != nullptr ? *ActiveSectionPtr : ActiveSectionDefault
```

<a id="sym-386735"></a>

## UNiagaraStackEditorData::SetStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 174 · function

```
void UNiagaraStackEditorData::SetStackEntryActiveSection(const FString & StackEntryKey,FText ActiveSection)
```

AST · строки 174–180

```
176 Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the active section with an empty key")))
178   Записывает в StackEntryKeyToActiveSectionMap.FindOrAdd(StackEntryKey) значение ActiveSection
```

<a id="sym-386736"></a>

## UNiagaraStackEditorData::ClearStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 182 · function

```
void UNiagaraStackEditorData::ClearStackEntryActiveSection(const FString & StackEntryKey)
```

Передаёт управление StackEntryKeyToActiveSectionMap.Remove с аргументами StackEntryKey. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает StackEntryKeyToActiveSectionMap.Remove(StackEntryKey)
```

<a id="sym-386737"></a>

## UNiagaraStackEditorData::GetStackEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 187 · function

```
const FText * UNiagaraStackEditorData::GetStackEntryDisplayName(const FString & StackEntryKey) const
```

Возвращает результат StackEntryKeyToDisplayName.Find с аргументами StackEntryKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает StackEntryKeyToDisplayName.Find(StackEntryKey)
```

<a id="sym-386738"></a>

## UNiagaraStackEditorData::SetStackEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 192 · function

```
void UNiagaraStackEditorData::SetStackEntryDisplayName(const FString & StackEntryKey,const FText & InDisplayName)
```

AST · строки 192–212

```
194 Объявляет — bool bBroadcast = false;
196 Если (InDisplayName.IsEmptyOrWhitespace())
199   Вызывает StackEntryKeyToDisplayName.Remove(StackEntryKey)
200   Записывает в bBroadcast значение true
202 Иначе
202   Если (ensureMsgf(StackEntryKey.IsEmpty() == false, TEXT("Can not set the display name with an empty key")))
204     Записывает в StackEntryKeyToDisplayName.FindOrAdd(StackEntryKey) значение InDisplayName
205     Записывает в bBroadcast значение true
208 Если (bBroadcast)
210   Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-386739"></a>

## UNiagaraStackEditorData::GetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 214 · function

```
bool UNiagaraStackEditorData::GetShowOnlyModified() const
```

AST · строки 214–217

```
216 Возвращает bShowOnlyModified
```

<a id="sym-386740"></a>

## UNiagaraStackEditorData::SetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 219 · function

```
void UNiagaraStackEditorData::SetShowOnlyModified(bool bInShowOnlyModified)
```

Выполняет присваивание bShowOnlyModified из bInShowOnlyModified. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bShowOnlyModified значение bInShowOnlyModified
```

<a id="sym-386741"></a>

## UNiagaraStackEditorData::GetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 224 · function

```
bool UNiagaraStackEditorData::GetShowAllAdvanced() const
```

AST · строки 224–227

```
226 Возвращает bShowAllAdvanced
```

<a id="sym-386742"></a>

## UNiagaraStackEditorData::SetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 229 · function

```
void UNiagaraStackEditorData::SetShowAllAdvanced(bool bInShowAllAdvanced)
```

Выполняет присваивание bShowAllAdvanced из bInShowAllAdvanced. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в bShowAllAdvanced значение bInShowAllAdvanced
```

<a id="sym-386743"></a>

## UNiagaraStackEditorData::GetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 234 · function

```
bool UNiagaraStackEditorData::GetShowOutputs() const
```

AST · строки 234–237

```
236 Возвращает bShowOutputs
```

<a id="sym-386744"></a>

## UNiagaraStackEditorData::SetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 239 · function

```
void UNiagaraStackEditorData::SetShowOutputs(bool bInShowOutputs)
```

Выполняет присваивание bShowOutputs из bInShowOutputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в bShowOutputs значение bInShowOutputs
```

<a id="sym-386745"></a>

## UNiagaraStackEditorData::GetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 244 · function

```
bool UNiagaraStackEditorData::GetShowLinkedInputs() const
```

AST · строки 244–247

```
246 Возвращает bShowLinkedInputs
```

<a id="sym-386746"></a>

## UNiagaraStackEditorData::SetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 249 · function

```
void UNiagaraStackEditorData::SetShowLinkedInputs(bool bInShowLinkedInputs)
```

Выполняет присваивание bShowLinkedInputs из bInShowLinkedInputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в bShowLinkedInputs значение bInShowLinkedInputs
```

<a id="sym-386747"></a>

## UNiagaraStackEditorData::GetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 254 · function

```
bool UNiagaraStackEditorData::GetShowOnlyIssues() const
```

AST · строки 254–257

```
256 Возвращает bShowOnlyIssues
```

<a id="sym-386748"></a>

## UNiagaraStackEditorData::SetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 259 · function

```
void UNiagaraStackEditorData::SetShowOnlyIssues(bool bInShowOnlyIssues)
```

Выполняет присваивание bShowOnlyIssues из bInShowOnlyIssues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в bShowOnlyIssues значение bInShowOnlyIssues
```

<a id="sym-386749"></a>

## UNiagaraStackEditorData::GetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 264 · function

```
double UNiagaraStackEditorData::GetLastScrollPosition() const
```

AST · строки 264–267

```
266 Возвращает LastScrollPosition
```

<a id="sym-386750"></a>

## UNiagaraStackEditorData::SetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 269 · function

```
void UNiagaraStackEditorData::SetLastScrollPosition(double InLastScrollPosition)
```

Выполняет присваивание LastScrollPosition из InLastScrollPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–272

```
271 Записывает в LastScrollPosition значение InLastScrollPosition
```

<a id="sym-386751"></a>

## UNiagaraStackEditorData::DismissStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 274 · function

```
void UNiagaraStackEditorData::DismissStackIssue(FString IssueId)
```

Передаёт управление DismissedStackIssueIds.AddUnique с аргументами IssueId. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает DismissedStackIssueIds.AddUnique(IssueId)
```

<a id="sym-386752"></a>

## UNiagaraStackEditorData::UndismissAllIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 279 · function

```
void UNiagaraStackEditorData::UndismissAllIssues()
```

Передаёт управление DismissedStackIssueIds.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает DismissedStackIssueIds.Empty()
```

<a id="sym-386753"></a>

## UNiagaraStackEditorData::GetDismissedStackIssueIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 284 · function

```
const TArray<FString> & UNiagaraStackEditorData::GetDismissedStackIssueIds()
```

Границы Ctags · строки 284–287

```
286 Возвращает DismissedStackIssueIds
```

<a id="sym-386754"></a>

## UNiagaraStackEditorData::GetStatelessModuleShowWhenDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 289 · function

```
bool UNiagaraStackEditorData::GetStatelessModuleShowWhenDisabled(const FString & StackEntryKey) const
```

AST · строки 289–293

```
291 Объявляет — const FNiagaraStatelessModuleEditorData* StatelessModuleEditorData = StackEntryKeyToStatelessModuleEditorData.Find(StackEntryKey);
292 Возвращает StatelessModuleEditorData != nullptr && StatelessModuleEditorData->bShowWhenDisabled
```

<a id="sym-386755"></a>

## UNiagaraStackEditorData::SetStatelessModuleShowWhenDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackEditorData.cpp, строка 295 · function

```
void UNiagaraStackEditorData::SetStatelessModuleShowWhenDisabled(const FString & StackEntryKey,bool bInShowWhenDisabled)
```

AST · строки 295–299

```
297 Объявляет — FNiagaraStatelessModuleEditorData& StatelessModuleEditorData = StackEntryKeyToStatelessModuleEditorData.FindOrAdd(StackEntryKey);
298 Записывает в StatelessModuleEditorData.bShowWhenDisabled значение bInShowWhenDisabled
```

<a id="sym-386756"></a>

## FNiagaraStackFunctionInputBinder::FNiagaraStackFunctionInputBinder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 15 · function

```
FNiagaraStackFunctionInputBinder::FNiagaraStackFunctionInputBinder()
```

AST · строки 15–19

```
16 Инициализирует — : DefaultPin(nullptr) , OverridePin(nullptr)
18 Пустое тело функции.
```

<a id="sym-386757"></a>

## FNiagaraStackFunctionInputBinder::TryBind

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 21 · function

```
bool FNiagaraStackFunctionInputBinder::TryBind(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FName InMetaDataKey,FString InMetaDataValue,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

AST · строки 21–54

```
33 Объявляет — UNiagaraGraph* FunctionGraph = InFunctionCallNode->GetCalledGraph();
35 Объявляет — FInputMatchesPredicate InputMatches;
36 Вызывает InputMatches.BindLambda([=](FNiagaraVariable InputVariable) { TOptional<FNiagaraVariableMetaData> InputMetadata = FunctionGraph->GetMetaData(InputVariable); if (InputMetadata.IsSet()) { FString* ValueString = InputMetadata->PropertyMetaData.Find(InMetaDataKey); if (ValueString != nullptr && *ValueString == InMetaDataValue) { return true; } } return false; })
50 Объявляет — FText InputMatchDescription = FText::Format(LOCTEXT("MetadataMatchDescriptionFormat", "metadata key = '{0}' and value = '{1}'"), FText::FromName(InMetaDataKey), FText::FromString(InMetaDataValue));
52 Возвращает TryBindInternal(InScript, InDependentScripts, InConstantResolver, InOwningEmitterUniqueName, InFunctionCallNode, InputMatches, InputMatchDescription, InInputType, bInIsRequired, OutErrorMessage)
```

<a id="sym-386758"></a>

## FNiagaraStackFunctionInputBinder::TryBind::__anon865f2f9c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 37 · function

```
FNiagaraStackFunctionInputBinder::TryBind::__anon865f2f9c0102(FNiagaraVariable InputVariable)
```

Лямбда AST · строки 37–48

```
36 Захват лямбды — [=]
38 Объявляет — TOptional<FNiagaraVariableMetaData> InputMetadata = FunctionGraph->GetMetaData(InputVariable);
39 Если (InputMetadata.IsSet())
41   Объявляет — FString* ValueString = InputMetadata->PropertyMetaData.Find(InMetaDataKey);
42   Если (ValueString != nullptr && *ValueString == InMetaDataValue)
44     Возвращает true
47 Возвращает false
```

<a id="sym-386759"></a>

## FNiagaraStackFunctionInputBinder::TryBind

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 56 · function

```
bool FNiagaraStackFunctionInputBinder::TryBind(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FName InInputName,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

AST · строки 56–76

```
67 Объявляет — FName QualifiedInputName = *(TEXT("Module.") + InInputName.ToString());
68 Объявляет — FInputMatchesPredicate InputMatches = FInputMatchesPredicate::CreateLambda([=](FNiagaraVariable InputVariable) { return InputVariable.GetName() == InInputName || InputVariable.GetName() == QualifiedInputName; });
73 Объявляет — FText InputMatchDescription = FText::Format(LOCTEXT("NameMatchDescriptionFormat", "name = '{0}'"), FText::FromName(InInputName));
74 Возвращает TryBindInternal(InScript, InDependentScripts, InConstantResolver, InOwningEmitterUniqueName, InFunctionCallNode, InputMatches, InputMatchDescription, InInputType, bInIsRequired, OutErrorMessage)
```

<a id="sym-386760"></a>

## FNiagaraStackFunctionInputBinder::TryBind::__anon865f2f9c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 69 · function

```
FNiagaraStackFunctionInputBinder::TryBind::__anon865f2f9c0202(FNiagaraVariable InputVariable)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [=]
70 Возвращает InputVariable.GetName() == InInputName || InputVariable.GetName() == QualifiedInputName
```

<a id="sym-386761"></a>

## FNiagaraStackFunctionInputBinder::TryBindInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 78 · function

```
bool FNiagaraStackFunctionInputBinder::TryBindInternal(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FInputMatchesPredicate InputMatchesCallback,FText InputMatchDescription,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

AST · строки 78–185

```
90 Записывает в Script значение InScript
91 Перебор — for (UNiagaraScript* DependentScript : InDependentScripts)
93   Вызывает DependentScripts.Add(TWeakObjectPtr<UNiagaraScript>(DependentScript))
95 Записывает в FunctionCallNode значение InFunctionCallNode
97 Объявляет — TArray<FNiagaraVariable> InputVariables;
98 Объявляет — TSet<FNiagaraVariable> HiddenInputVariables;
99 Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(*FunctionCallNode, InputVariables, HiddenInputVariables, InConstantResolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly)
100 Объявляет — bool bInputFound = false;
101 Перебор — for (const FNiagaraVariable& InputVariable : InputVariables)
103   Если (HiddenInputVariables.Contains(InputVariable))
105     Переходит к следующей итерации — continue;
108   Если (InputMatchesCallback.Execute(InputVariable))
110     Записывает в InputName значение InputVariable.GetName()
112     Если (InInputType.IsSet() && InputVariable.GetType() != InInputType.GetValue())
114       Записывает в OutErrorMessage значение FText::Format(LOCTEXT("TypeErrorFormat", "Input type {0} didn't match the required type {1}."), InputVariable.GetType().GetNameText(), InputType.GetNameText())
116       Вызывает Reset()
117       Возвращает false
120     Записывает в InputType значение InputVariable.GetType()
122     Объявляет — TOptional<FNiagaraVariableMetaData> InputMetadata = InFunctionCallNode->GetNiagaraGraph()->GetMetaData(InputVariable);
123     Записывает в InputVariableGuid значение InputMetadata.IsSet() ? InputMetadata->GetVariableGuid() : FGuid()
125     Записывает в AliasedParameterHandle значение FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(FNiagaraParameterHandle(InputVariable.GetName()), FunctionCallNode.Get())
127     Вызывает RefreshGraphPins()
128     Если (OverridePin != nullptr && OverridePin->LinkedTo.Num() > 0)
130       Записывает в OutErrorMessage значение LOCTEXT("InputOverriddenError", "Input is overridden in the stack and doesn't support setting a local value.")
131       Вызывает Reset()
132       Возвращает false
135     Если (DefaultPin == nullptr)
137       Записывает в OutErrorMessage значение LOCTEXT("MiddingDefaultError", "Could not find the default pin for this input in the source graph, it may be hidden by a static switch.")
138       Вызывает Reset()
139       Возвращает false
142     Если (FNiagaraStackGraphUtilities::IsRapidIterationType(InputType))
144       Записывает в RapidIterationParameter значение FNiagaraStackGraphUtilities::CreateRapidIterationParameter( InOwningEmitterUniqueName, Script->GetUsage(), AliasedParameterHandle.GetParameterHandleString(), InputVariable.GetType())
151     Записывает в bInputFound значение true
152     Выходит из ближайшего цикла или switch — break;
157 Объявляет — UNiagaraGraph* CalledGraph = FunctionCallNode->GetCalledGraph();
158 Если (!bInputFound && CalledGraph)
160   Перебор — for (FNiagaraVariable InputVar : CalledGraph->FindStaticSwitchInputs())
162     Если (InputMatchesCallback.Execute(InputVar) && (!InInputType.IsSet() || InputVar.GetType() == InInputType.GetValue()))
164       Записывает в InputName значение InputVar.GetName()
165       Записывает в InputType значение InputVar.GetType()
166       Записывает в AliasedParameterHandle значение FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(FNiagaraParameterHandle(InputVar.GetName()), FunctionCallNode.Get())
167       Вызывает RefreshGraphPins()
168       Записывает в bInputFound значение true
169       Выходит из ближайшего цикла или switch — break;
174 Если (bInputFound == false)
176   Вызывает Reset()
177   Если (bInIsRequired)
179     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RequiredButNotFoundErrorFormat", "No input found with {0}"), InputMatchDescription)
180     Возвращает false
184 Возвращает true
```

<a id="sym-386762"></a>

## FNiagaraStackFunctionInputBinder::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 187 · function

```
bool FNiagaraStackFunctionInputBinder::IsValid() const
```

AST · строки 187–199

```
189 Если (Script.IsValid())
191   Если (ValidScriptGraphChangeIdForOverridePin != Script->GetSource(FunctionCallNode->SelectedScriptVersion)->GetChangeID() || ValidScriptGraphChangeIdForDefaultPin != GetChangeIdFromFunctionScript())
194     Вызывает RefreshGraphPins()
196   Возвращает (OverridePin == nullptr || OverridePin->LinkedTo.Num() == 0) && DefaultPin != nullptr
198 Возвращает false
```

<a id="sym-386763"></a>

## FNiagaraStackFunctionInputBinder::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 201 · function

```
void FNiagaraStackFunctionInputBinder::Reset()
```

AST · строки 201–214

```
203 Вызывает Script.Reset()
204 Вызывает DependentScripts.Empty()
205 Вызывает FunctionCallNode.Reset()
206 Записывает в InputType значение FNiagaraTypeDefinition()
207 Записывает в InputName значение NAME_None
208 Записывает в AliasedParameterHandle значение FNiagaraParameterHandle()
209 Записывает в ValidScriptGraphChangeIdForOverridePin значение FGuid()
210 Записывает в ValidScriptGraphChangeIdForDefaultPin значение FGuid()
211 Записывает в RapidIterationParameter значение FNiagaraVariable()
212 Записывает в DefaultPin значение nullptr
213 Записывает в OverridePin значение nullptr
```

<a id="sym-386764"></a>

## FNiagaraStackFunctionInputBinder::GetInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 216 · function

```
FName FNiagaraStackFunctionInputBinder::GetInputName() const
```

AST · строки 216–219

```
218 Возвращает InputName
```

<a id="sym-386765"></a>

## FNiagaraStackFunctionInputBinder::GetInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 221 · function

```
FNiagaraTypeDefinition FNiagaraStackFunctionInputBinder::GetInputType() const
```

AST · строки 221–224

```
223 Возвращает InputType
```

<a id="sym-386766"></a>

## FNiagaraStackFunctionInputBinder::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 226 · function

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionInputBinder::GetFunctionCallNode() const
```

Возвращает результат FunctionCallNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает FunctionCallNode.Get()
```

<a id="sym-386767"></a>

## FNiagaraStackFunctionInputBinder::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 231 · function

```
TArray<uint8> FNiagaraStackFunctionInputBinder::GetData() const
```

AST · строки 231–259

```
233 Вызывает checkf(Script.IsValid(), TEXT("Bound script is not valid"))
234 Если (ValidScriptGraphChangeIdForOverridePin != Script->GetSource(FunctionCallNode->SelectedScriptVersion)->GetChangeID() || ValidScriptGraphChangeIdForDefaultPin != GetChangeIdFromFunctionScript())
237   Вызывает RefreshGraphPins()
238   Если (!OverridePin || OverridePin->LinkedTo.Num() == 0)
240     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "FNiagaraStackFunctionInputBinder - OverridePin is no longer valid because the function was overriden")
246 Объявляет — TArray<uint8> Data;
247 Вызывает Data.AddUninitialized(InputType.GetSize())
248 Если (RapidIterationParameter.IsValid() && Script->RapidIterationParameters.IndexOf(RapidIterationParameter) != -1)
250   Вызывает Script->RapidIterationParameters.CopyParameterData(RapidIterationParameter, Data.GetData())
252 Иначе
254   Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
255   Объявляет — UEdGraphPin* ValuePin = OverridePin != nullptr ? OverridePin : DefaultPin;
256   Вызывает FMemory::Memcpy(Data.GetData(), Schema->PinToNiagaraVariable(ValuePin, true).GetData(), InputType.GetSize())
258 Возвращает Data
```

<a id="sym-386768"></a>

## FNiagaraStackFunctionInputBinder::SetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 261 · function

```
void FNiagaraStackFunctionInputBinder::SetData(const uint8 * InValue,int32 InSize)
```

AST · строки 261–305

```
263 Вызывает checkf(InSize == InputType.GetSize(), TEXT("Set value size doesn't match bound value size"))
264 Если (FMemory::Memcmp(GetData().GetData(), InValue, InSize) != 0)
266   Если ( RapidIterationParameter.IsValid() )
268     Вызывает Script->Modify()
269     Вызывает Script->RapidIterationParameters.SetParameterData(InValue, RapidIterationParameter, true)
270     Перебор — for (TWeakObjectPtr<UNiagaraScript> DependentScript : DependentScripts)
272       Вызывает checkf(DependentScript.IsValid(), TEXT("Bound dependent script is no longer valid"))
273       Вызывает DependentScript->Modify()
274       Вызывает DependentScript->RapidIterationParameters.SetParameterData(InValue, RapidIterationParameter, true)
280   Если ( !RapidIterationParameter.IsValid() || InputType.IsStatic() )
282     Вызывает checkf(FunctionCallNode.IsValid(), TEXT("Bound function call is no longer valid"))
284     Объявляет — FNiagaraVariable TempVariable(InputType, NAME_None);
285     Вызывает TempVariable.SetData(InValue)
287     Объявляет — FString PinDefaultValue;
288     Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
289     Объявляет — bool bSuccess = Schema->TryGetPinDefaultValueFromNiagaraVariable(TempVariable, PinDefaultValue);
290     Вызывает checkf(bSuccess, TEXT("Default value not supported for type %s"), *InputType.GetName())
292     Если (OverridePin == nullptr)
294       Записывает в OverridePin значение &FNiagaraStackGraphUtilities::GetOrCreateStackFunctionInputOverridePin(*FunctionCallNode, AliasedParameterHandle, InputType, InputVariableGuid, FGuid())
297     Вызывает OverridePin->Modify()
298     Записывает в OverridePin->DefaultValue значение PinDefaultValue
300     Вызывает Cast<UNiagaraNode>(OverridePin->GetOwningNode())->MarkNodeRequiresSynchronization(TEXT("OverridePin Default Value Changed"), true)
301     Записывает в ValidScriptGraphChangeIdForOverridePin значение Script->GetSource(FunctionCallNode->SelectedScriptVersion)->GetChangeID()
302     Записывает в ValidScriptGraphChangeIdForDefaultPin значение GetChangeIdFromFunctionScript()
```

<a id="sym-386769"></a>

## FNiagaraStackFunctionInputBinder::GetChangeIdFromFunctionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 307 · function

```
FGuid FNiagaraStackFunctionInputBinder::GetChangeIdFromFunctionScript() const
```

AST · строки 307–314

```
309 Если (FunctionCallNode->FunctionScript != nullptr && FunctionCallNode->GetFunctionScriptSource() != nullptr)
311   Возвращает FunctionCallNode->GetFunctionScriptSource()->GetChangeID()
313 Возвращает FGuid()
```

<a id="sym-386770"></a>

## FNiagaraStackFunctionInputBinder::RefreshGraphPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStackFunctionInputBinder.cpp, строка 316 · function

```
void FNiagaraStackFunctionInputBinder::RefreshGraphPins() const
```

AST · строки 316–335

```
318 Если (FunctionCallNode.IsValid() == false || FunctionCallNode->FunctionScript == nullptr || FunctionCallNode->GetFunctionScriptSource() == nullptr)
320   Записывает в OverridePin значение nullptr
321   Записывает в DefaultPin значение nullptr
322   Завершает вызов без значения
325 Записывает в OverridePin значение FNiagaraStackGraphUtilities::GetStackFunctionInputOverridePin(*FunctionCallNode, AliasedParameterHandle)
326 Записывает в DefaultPin значение FunctionCallNode->FindParameterMapDefaultValuePin(InputName, Script->GetUsage(), FCompileConstantResolver())
329 Если (DefaultPin == nullptr)
331   Записывает в DefaultPin значение FunctionCallNode->FindStaticSwitchInputPin(InputName)
333 Записывает в ValidScriptGraphChangeIdForOverridePin значение Script->GetSource(FunctionCallNode->SelectedScriptVersion)->GetChangeID()
334 Записывает в ValidScriptGraphChangeIdForDefaultPin значение GetChangeIdFromFunctionScript()
```

<a id="sym-386771"></a>

## UNiagaraStatelessEmitterTemplateFactoryNew::UNiagaraStatelessEmitterTemplateFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStatelessEmitterTemplateFactoryNew.cpp, строка 19 · function

```
UNiagaraStatelessEmitterTemplateFactoryNew::UNiagaraStatelessEmitterTemplateFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–24

```
21 Записывает в SupportedClass значение UNiagaraStatelessEmitterTemplate::StaticClass()
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
```

<a id="sym-386772"></a>

## UNiagaraStatelessEmitterTemplateFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStatelessEmitterTemplateFactoryNew.cpp, строка 26 · function

```
bool UNiagaraStatelessEmitterTemplateFactoryNew::ShouldShowInNewMenu() const
```

AST · строки 26–30

```
28 Объявляет — using namespace NiagaraStatelessEmitterTemplateFactoryNewPrivate;
29 Возвращает GbAllowTemplateCreation
```

<a id="sym-386773"></a>

## UNiagaraStatelessEmitterTemplateFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStatelessEmitterTemplateFactoryNew.cpp, строка 32 · function

```
UObject * UNiagaraStatelessEmitterTemplateFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 32–35

```
34 Возвращает NewObject<UNiagaraStatelessEmitterTemplate>(InParent, InClass, InName, Flags)
```

<a id="sym-386774"></a>

## UNiagaraStatelessEmitterTemplateFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStatelessEmitterTemplateFactoryNew.h, строка 13 · prototype

```
bool UNiagaraStatelessEmitterTemplateFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386772)

<a id="sym-386775"></a>

## UNiagaraStatelessEmitterTemplateFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraStatelessEmitterTemplateFactoryNew.h, строка 14 · prototype

```
UObject * UNiagaraStatelessEmitterTemplateFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386773)

<a id="sym-386776"></a>

## NiagaraSystemCookStats::__anonf3ec50fe0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 41 · function

```
NiagaraSystemCookStats::__anonf3ec50fe0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Вызывает UsageStats.LogStats(AddStat, TEXT("NiagaraSystem.Usage"), TEXT(""))
```

<a id="sym-386777"></a>

## NiagaraSystemCompilingManagerImpl::GetNiagaraShaderType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 50 · function

```
FNiagaraShaderType * NiagaraSystemCompilingManagerImpl::GetNiagaraShaderType()
```

AST · строки 50–65

```
52 Объявляет — FNiagaraShaderType* FoundShaderType = nullptr;
53 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
55   Если (FNiagaraShaderType* ShaderType = ShaderTypeIt->GetNiagaraShaderType())
57     Если (ensure(FoundShaderType == nullptr))
59       Записывает в FoundShaderType значение ShaderType
64 Возвращает FoundShaderType
```

<a id="sym-386778"></a>

## NiagaraSystemCompilingManagerImpl::BuildShaderMapId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 67 · function

```
FNiagaraShaderMapId NiagaraSystemCompilingManagerImpl::BuildShaderMapId(FNiagaraShaderType * ShaderType,const ITargetPlatform * TargetPlatform,EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,const FNiagaraVMExecutableDataId & BaseScriptId)
```

AST · строки 67–106

```
69 Объявляет — FNiagaraShaderMapId ShaderMapId;
70 Записывает в ShaderMapId.FeatureLevel значение FeatureLevel
71 Записывает в ShaderMapId.bUsesRapidIterationParams значение BaseScriptId.bUsesRapidIterationParams
72 Вызывает BaseScriptId.BaseScriptCompileHash.ToSHAHash(ShaderMapId.BaseCompileHash)
73 Записывает в ShaderMapId.CompilerVersionID значение BaseScriptId.CompilerVersionID
75 Вызывает ShaderMapId.ReferencedCompileHashes.Reserve(BaseScriptId.ReferencedCompileHashes.Num())
76 Перебор — for (const FNiagaraCompileHash& Hash : BaseScriptId.ReferencedCompileHashes)
78   Вызывает Hash.ToSHAHash(ShaderMapId.ReferencedCompileHashes.AddDefaulted_GetRef())
81 Вызывает ShaderMapId.AdditionalDefines.Empty(BaseScriptId.AdditionalDefines.Num())
82 Перебор — for (const FString& Define : BaseScriptId.AdditionalDefines)
84   Вызывает ShaderMapId.AdditionalDefines.Emplace(Define)
87 Объявляет — const TArray<FString> AdditionalVariableStrings = BaseScriptId.GetAdditionalVariableStrings();
88 Вызывает ShaderMapId.AdditionalVariables.Empty(AdditionalVariableStrings.Num())
89 Перебор — for (const FString& Variable : AdditionalVariableStrings)
91   Вызывает ShaderMapId.AdditionalVariables.Emplace(Variable)
94 Вызывает ShaderMapId.ShaderTypeDependencies.Emplace(ShaderType, ShaderPlatform)
96 Если (TargetPlatform)
98   Вызывает ShaderMapId.LayoutParams.InitializeForPlatform(TargetPlatform->IniPlatformName(), TargetPlatform->HasEditorOnlyData())
100 Иначе
102   Вызывает ShaderMapId.LayoutParams.InitializeForCurrent()
105 Возвращает ShaderMapId
```

<a id="sym-386779"></a>

## NiagaraSystemCompilingManagerImpl::EnsureGlobalsInitialized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 108 · function

```
void NiagaraSystemCompilingManagerImpl::EnsureGlobalsInitialized(const FNiagaraSystemCompilationTask & CompilationTask)
```

AST · строки 108–116

```
112 Вызывает GetTargetPlatformManagerRef().ShaderFormatVersion(TEXT("VVM_1_0"))
115 Вызывает GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory()
```

<a id="sym-386780"></a>

## NiagaraSystemCompilingManagerImpl::SyncEmitterEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 118 · function

```
void NiagaraSystemCompilingManagerImpl::SyncEmitterEnabledState(UNiagaraSystem * System)
```

AST · строки 118–156

```
120 Если (!System)
122   Завершает вызов без значения
126 Объявляет — TArray<UNiagaraNodeEmitter*> EmitterNodes;
128 Объявляет — constexpr int32 ExpectedNodesPerEmitter = 2;
129 Вызывает EmitterNodes.Reserve(ExpectedNodesPerEmitter * System->GetEmitterHandles().Num())
131 Перебор — for (UNiagaraScript* SystemScript : { System->GetSystemSpawnScript(), System->GetSystemUpdateScript() })
133   Объявляет — FVersionedNiagaraScriptData* ScriptData = SystemScript ? SystemScript->GetLatestScriptData() : nullptr;
134   Если (UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(ScriptData ? ScriptData->GetSource() : nullptr))
136     Если (ScriptSource->NodeGraph)
138       Объявляет — TArray<UNiagaraNodeEmitter*> GraphEmitterNodes;
139       Вызывает ScriptSource->NodeGraph->GetNodesOfClass(GraphEmitterNodes)
141       Перебор — for (UNiagaraNodeEmitter* GraphEmitterNode : GraphEmitterNodes)
143         Если (GraphEmitterNode)
145           Вызывает EmitterNodes.AddUnique(GraphEmitterNode)
152 Перебор — for (UNiagaraNodeEmitter* EmitterNode : EmitterNodes)
154   Вызывает EmitterNode->SyncEnabledState()
```

<a id="sym-386781"></a>

## FNiagaraSystemCompilingManager::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 160 · function

```
FNiagaraSystemCompilingManager & FNiagaraSystemCompilingManager::Get()
```

Границы Ctags · строки 160–164

```
162 Объявляет — static FNiagaraSystemCompilingManager Singleton;
163 Возвращает Singleton
```

<a id="sym-386782"></a>

## FNiagaraSystemCompilingManager::GetAssetTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 166 · function

```
FName FNiagaraSystemCompilingManager::GetAssetTypeName() const
```

Возвращает результат TEXT с аргументами "UE-NiagaraSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает TEXT("UE-NiagaraSystem")
```

<a id="sym-386783"></a>

## FNiagaraSystemCompilingManager::GetAssetNameFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 171 · function

```
FTextFormat FNiagaraSystemCompilingManager::GetAssetNameFormat() const
```

AST · строки 171–174

```
173 Возвращает LOCTEXT("NiagaraSystemAssetFormat", "{0}|plural(one=Niagara System,other=Niagara Systems)")
```

<a id="sym-386784"></a>

## FNiagaraSystemCompilingManager::GetDependentTypeNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 176 · function

```
TArrayView<FName> FNiagaraSystemCompilingManager::GetDependentTypeNames() const
```

AST · строки 176–184

```
178 Объявляет — static FName DependentTypeNames[] = { FShaderCompilingManager::GetStaticAssetTypeName(), };
183 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-386785"></a>

## FNiagaraSystemCompilingManager::GetNumRemainingAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 186 · function

```
int32 FNiagaraSystemCompilingManager::GetNumRemainingAssets() const
```

AST · строки 186–200

```
188 Объявляет — int32 RemainingAssetCount = 0;
195 Объявляет — FReadScopeLock Read(QueueLock);
196 Записывает в RemainingAssetCount значение QueuedRequests.Num() + ActiveTasks.Num()
199 Возвращает RemainingAssetCount
```

<a id="sym-386786"></a>

## FNiagaraSystemCompilingManager::FinishCompilationForObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 202 · function

```
void FNiagaraSystemCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 202–215

```
204 Если (InObjects.Num() == 0)
206   Завершает вызов без значения
208 Перебор — for (UObject* Iter : InObjects)
210   Если (UNiagaraSystem* Asset = Cast<UNiagaraSystem>(Iter))
212     Вызывает Asset->WaitForCompilationComplete_SkipPendingOnDemand(true)
```

<a id="sym-386787"></a>

## FNiagaraSystemCompilingManager::FinishAllCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 217 · function

```
void FNiagaraSystemCompilingManager::FinishAllCompilation()
```

AST · строки 217–229

```
219 Объявляет — TArray<UObject*> SystemsToFinish;
220 Цикл — for (TObjectIterator<UNiagaraSystem> SystemIterator; SystemIterator; ++SystemIterator)
222   Объявляет — UNiagaraSystem* Asset = *SystemIterator;
223   Если (Asset->HasOutstandingCompilationRequests(true))
225     Вызывает SystemsToFinish.Add(Asset)
228 Вызывает FinishCompilationForObjects(SystemsToFinish)
```

<a id="sym-386788"></a>

## FNiagaraSystemCompilingManager::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 231 · function

```
void FNiagaraSystemCompilingManager::Shutdown()
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-386789"></a>

## FNiagaraSystemCompilingManager::CheckStalledTask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 235 · function

```
void FNiagaraSystemCompilingManager::CheckStalledTask(double CurrentTime,FNiagaraSystemCompilationTask * Task) const
```

AST · строки 235–266

```
237 Объявляет — const double ElapsedTime = CurrentTime - Task->LaunchStartTime;
239 Если (ElapsedTime > GNiagaraCompilationStalledTaskWarningTime)
241   Объявляет — bool bWarn = true;
243   Если (!Task->bStalled)
245     Записывает в Task->LastStallWarningTime значение CurrentTime
246     Записывает в Task->bStalled значение true
249   Иначе
251     Объявляет — const double TimeSinceLastWarning = CurrentTime - Task->LastStallWarningTime;
252     Если (TimeSinceLastWarning < GNiagaraCompilationStalledTaskWarningTime)
254       Записывает в bWarn значение false
258   Если (bWarn)
260     Вызывает UE_LOGF(LogNiagaraEditor, Log, "NiagaraSystemCompilingManager - compilation task [%ls] stalled for %f seconds.  Status - %ls", *Task->GetDescription(), (float)ElapsedTime, *Task->GetStatusString())
263     Записывает в Task->LastStallWarningTime значение CurrentTime
```

<a id="sym-386790"></a>

## FNiagaraSystemCompilingManager::ProcessAsyncTasks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 268 · function

```
void FNiagaraSystemCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST с фрагментами · строки 268–368

```
271 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = NiagaraSystemCookStats::UsageStats.TimeSyncWork()
271 Операция — ;
271 Вызывает Timer.TrackCyclesOnly()
271 Фрагмент с неоднозначным синтаксисом — )
271 Операция — ;
275 Объявляет — TArray<FGameThreadFunction> PendingFunctions;
278 Объявляет — FWriteScopeLock Write(GameThreadFunctionLock);
279 Записывает в PendingFunctions значение MoveTemp(GameThreadFunctions)
282 Перебор — for (FGameThreadFunction& PendingFunction : PendingFunctions)
284   Вызывает PendingFunction()
289 Объявляет — double CurrentTime = FPlatformTime::Seconds();
291 Объявляет — FReadScopeLock ReadScope(QueueLock);
292 Перебор — for (FNiagaraCompilationTaskHandle TaskHandle : ActiveTasks)
294   Объявляет — FTaskPtr TaskPtr = SystemRequestMap.FindRef(TaskHandle);
295   Если (TaskPtr.IsValid())
297     Вызывает CheckStalledTask(CurrentTime, TaskPtr.Get())
298     Вызывает TaskPtr->Tick()
304 Объявляет — FWriteScopeLock WriteScope(QueueLock);
307 Объявляет — TArray<FNiagaraCompilationTaskHandle> TasksToRemove;
308 Объявляет — TArray<FNiagaraCompilationTaskHandle> TasksToRetrieve;
309 Цикл — for (TArray<FNiagaraCompilationTaskHandle>::TIterator TaskIt(ActiveTasks); TaskIt; ++TaskIt)
311   Объявляет — FTaskPtr TaskPtr = SystemRequestMap.FindRef(*TaskIt);
313   Объявляет — bool bRemoveCurrent = true;
314   Если (TaskPtr.IsValid())
316     Если (TaskPtr->AreResultsPending())
318       Вызывает TasksToRetrieve.Add(*TaskIt)
320     Иначе
320       Если (TaskPtr->CanRemove())
322         Вызывает TasksToRemove.Add(*TaskIt)
324       Иначе
326         Записывает в bRemoveCurrent значение false
330   Если (bRemoveCurrent)
332     Вызывает TaskIt.RemoveCurrent()
337 Цикл — for (TArray<FNiagaraCompilationTaskHandle>::TIterator TaskIt(RequestsAwaitingRetrieval); TaskIt; ++TaskIt)
339   Объявляет — FTaskPtr TaskPtr = SystemRequestMap.FindRef(*TaskIt);
340   Если (!TaskPtr.IsValid() || TaskPtr->CanRemove())
342     Вызывает TasksToRemove.Add(*TaskIt)
343     Вызывает TaskIt.RemoveCurrent()
348 Перебор — for (FNiagaraCompilationTaskHandle TaskToRemove : TasksToRemove)
350   Вызывает ensure(!QueuedRequests.Contains(TaskToRemove))
351   Вызывает SystemRequestMap.Remove(TaskToRemove)
355 Перебор — for (FNiagaraCompilationTaskHandle TaskToRetrieve : TasksToRetrieve)
357   Вызывает ensure(!QueuedRequests.Contains(TaskToRetrieve))
358   Вызывает RequestsAwaitingRetrieval.Add(TaskToRetrieve)
364 Цикл с условием — while (ConditionalLaunchTask())
```

<a id="sym-386791"></a>

## FNiagaraSystemCompilingManager::AddSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 370 · function

```
FNiagaraCompilationTaskHandle FNiagaraSystemCompilingManager::AddSystem(UNiagaraSystem * System,FCompileOptions CompileOptions)
```

AST с фрагментами · строки 370–549

```
372 Вызывает check(IsInGameThread())
374 Операция — struct FCompilableScriptInfo { FCompilableScriptInfo(UNiagaraScript* InScript, bool bForced, int32 InEmitterIndex, bool InGpuEmitter, bool& bHasCompilation) : Script(InScript) , EmitterIndex(InEmitterIndex) { const bool bIsValidScriptTarget = Script && Script->IsCompilable(); // when we successfully get rid of the CPU side scripts (particle spawn/update) for GPU emitters we can reinstate this check // && InGpuEmitter == Script->IsGPUScript(); if (!bIsValidScriptTarget) { return; } Script->ComputeVMCompilationId(CompileId, FGuid()); bRequiresCompilation = !CompileId.IsValid() || CompileId != Script->GetVMExecutableDataCompilationId(); bHasCompilation = bHasCompilation || bRequiresCompilation; } void UpdateComputeShaders(bool InGpuEmitter, FNiagaraShaderType* ShaderType, const ITargetPlatform* TargetPlatform, TConstArrayView<FPlatformFeatureLevelPair> FeatureLevels, bool& bHasCompilation) { // check if the GPU shaders need compilation if (UNiagaraScript::AreGpuScriptsCompiledBySystem() && InGpuEmitter && Script->IsGPUScript()) { ShaderRequests.Reserve(FeatureLevels.Num()); for (const FPlatformFeatureLevelPair& PlatformFeatureLevel : FeatureLevels) { const bool bScriptIsMissingOrDirty = true; const FNiagaraShaderMapId ShaderMapId = NiagaraSystemCompilingManagerImpl::BuildShaderMapId( ShaderType, TargetPlatform, PlatformFeatureLevel.Key, PlatformFeatureLevel.Value, CompileId); if (bRequiresCompilation || !Script->IsShaderMapCached(TargetPlatform, ShaderMapId)) { if (Script->ShouldCompile(PlatformFeatureLevel.Key)) { FNiagaraSystemCompilationTask::FShaderCompileRequest& Request = ShaderRequests.AddDefaulted_GetRef(); Request.ShaderMapId = ShaderMapId; Request.ShaderPlatform = PlatformFeatureLevel.Key; } } } // for GPU scripts we only need to worry about compilation if we actually have some shaders that are required. So we // override bRequiresCompilation based on that so platforms that exclude all shaders will not generate a compile request bRequiresCompilation = !ShaderRequests.IsEmpty(); } bHasCompilation = bHasCompilation || bRequiresCompilation; } FNiagaraVMExecutableDataId CompileId; TArray<FNiagaraSystemCompilationTask::FShaderCompileRequest> ShaderRequests; UNiagaraScript* Script; int32 EmitterIndex = INDEX_NONE; bool bRequiresCompilation = false; }
444 Вызывает NiagaraSystemCompilingManagerImpl::SyncEmitterEnabledState(System)
446 Объявляет — TArray<FPlatformFeatureLevelPair> FeatureLevels;
447 Вызывает FindOrAddFeatureLevels(CompileOptions, FeatureLevels)
449 Объявляет — TArray<UNiagaraScript*> AllScripts;
450 Объявляет — TArray<FCompilableScriptInfo> ScriptsToCompile;
451 Объявляет — bool bHasScriptToCompile = false;
454 Перебор — for (UNiagaraScript* SystemScript : { System->GetSystemSpawnScript(), System->GetSystemUpdateScript() })
456   Вызывает AllScripts.Add(SystemScript)
457   Вызывает ScriptsToCompile.Emplace(SystemScript, CompileOptions.bForced, INDEX_NONE /*EmitterIndex*/, false /*InGpuEmitter*/, bHasScriptToCompile)
460 Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = System->GetEmitterHandles();
461 Объявляет — const int32 EmitterCount = EmitterHandles.Num();
462 Цикл — for (int32 EmitterIt = 0; EmitterIt < EmitterCount; ++EmitterIt)
464   Объявляет — const FNiagaraEmitterHandle& Handle = EmitterHandles[EmitterIt];
465   Если (!Handle.GetIsEnabled())
467     Переходит к следующей итерации — continue;
470   Если (CompileOptions.TargetPlatform)
472     Если (const UNiagaraEmitter* Emitter = Handle.GetInstance().Emitter)
474       Если (!Emitter->NeedsLoadForTargetPlatform(CompileOptions.TargetPlatform))
476         Переходит к следующей итерации — continue;
481   Если (const FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
483     Объявляет — constexpr bool bCompilableOnly = false;
484     Объявляет — constexpr bool bEnabledOnly = true;
486     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
487     Вызывает EmitterData->GetScripts(EmitterScripts, bCompilableOnly, bEnabledOnly)
489     Объявляет — const bool bGpuEmitter = EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim;
490     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
492       Вызывает AllScripts.Add(EmitterScript)
493       Объявляет — FCompilableScriptInfo& ScriptToCompile = ScriptsToCompile.Emplace_GetRef(EmitterScript, CompileOptions.bForced, EmitterIt, bGpuEmitter, bHasScriptToCompile);
494       Вызывает ScriptToCompile.UpdateComputeShaders(bGpuEmitter, NiagaraShaderType, CompileOptions.TargetPlatform, FeatureLevels, bHasScriptToCompile)
499 Если (!bHasScriptToCompile)
501   Возвращает INDEX_NONE
504 Объявляет — FNiagaraCompilationTaskHandle RequestHandle = NextTaskHandle++;
507 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = NiagaraSystemCookStats::UsageStats.TimeSyncWork()
507 Операция — ;
507 Вызывает Timer.TrackCyclesOnly()
507 Фрагмент с неоднозначным синтаксисом — )
507 Операция — ;
511 Если (RequestHandle == INDEX_NONE)
513   Записывает в RequestHandle значение NextTaskHandle++
516 Объявляет — FTaskPtr CompilationTask;
519 Объявляет — FWriteScopeLock WriteLock(QueueLock);
521 Вызывает QueuedRequests.Add(RequestHandle)
522 Записывает в CompilationTask значение SystemRequestMap.Add( RequestHandle, MakeShared<FNiagaraSystemCompilationTask, ESPMode::ThreadSafe>(RequestHandle, System, CompileOptions.RIParamMode))
527 Записывает в CompilationTask->PrepareStartTime значение FPlatformTime::Seconds()
530 Вызывает CompilationTask->DigestParameterCollections(CompileOptions.ParameterCollections)
531 Вызывает CompilationTask->DigestSystemInfo()
532 Вызывает CompilationTask->DigestShaderInfo(CompileOptions.TargetPlatform, NiagaraShaderType)
534 Записывает в CompilationTask->bForced значение CompileOptions.bForced
536 Перебор — for (const FCompilableScriptInfo& ScriptToCompile : ScriptsToCompile)
538   Вызывает CompilationTask->AddScript(ScriptToCompile.EmitterIndex, ScriptToCompile.Script, ScriptToCompile.CompileId, ScriptToCompile.bRequiresCompilation, ScriptToCompile.ShaderRequests)
541 Вызывает NiagaraSystemCompilingManagerImpl::EnsureGlobalsInitialized(*CompilationTask)
543 Записывает в CompilationTask->QueueStartTime значение FPlatformTime::Seconds()
546 Вызывает ConditionalLaunchTask()
548 Возвращает RequestHandle
```

<a id="sym-386792"></a>

## FNiagaraSystemCompilingManager::AddSystem::FCompilableScriptInfo::FCompilableScriptInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 376 · function

```
FNiagaraSystemCompilingManager::AddSystem::FCompilableScriptInfo::FCompilableScriptInfo(UNiagaraScript * InScript,bool bForced,int32 InEmitterIndex,bool InGpuEmitter,bool & bHasCompilation)
```

AST · строки 376–394

```
377 Инициализирует — : Script(InScript) , EmitterIndex(InEmitterIndex)
380 Объявляет — const bool bIsValidScriptTarget = Script && Script->IsCompilable();
385 Если (!bIsValidScriptTarget)
387   Завершает вызов без значения
390 Вызывает Script->ComputeVMCompilationId(CompileId, FGuid())
391 Записывает в bRequiresCompilation значение !CompileId.IsValid() || CompileId != Script->GetVMExecutableDataCompilationId()
393 Записывает в bHasCompilation значение bHasCompilation || bRequiresCompilation
```

<a id="sym-386793"></a>

## FNiagaraSystemCompilingManager::AddSystem::FCompilableScriptInfo::UpdateComputeShaders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 396 · function

```
void FNiagaraSystemCompilingManager::AddSystem::FCompilableScriptInfo::UpdateComputeShaders(bool InGpuEmitter,FNiagaraShaderType * ShaderType,const ITargetPlatform * TargetPlatform,TConstArrayView<FPlatformFeatureLevelPair> FeatureLevels,bool & bHasCompilation)
```

AST · строки 396–431

```
399 Если (UNiagaraScript::AreGpuScriptsCompiledBySystem() && InGpuEmitter && Script->IsGPUScript())
401   Вызывает ShaderRequests.Reserve(FeatureLevels.Num())
403   Перебор — for (const FPlatformFeatureLevelPair& PlatformFeatureLevel : FeatureLevels)
405     Объявляет — const bool bScriptIsMissingOrDirty = true;
407     Объявляет — const FNiagaraShaderMapId ShaderMapId = NiagaraSystemCompilingManagerImpl::BuildShaderMapId( ShaderType, TargetPlatform, PlatformFeatureLevel.Key, PlatformFeatureLevel.Value, CompileId);
414     Если (bRequiresCompilation || !Script->IsShaderMapCached(TargetPlatform, ShaderMapId))
416       Если (Script->ShouldCompile(PlatformFeatureLevel.Key))
418         Объявляет — FNiagaraSystemCompilationTask::FShaderCompileRequest& Request = ShaderRequests.AddDefaulted_GetRef();
419         Записывает в Request.ShaderMapId значение ShaderMapId
420         Записывает в Request.ShaderPlatform значение PlatformFeatureLevel.Key
427   Записывает в bRequiresCompilation значение !ShaderRequests.IsEmpty()
430 Записывает в bHasCompilation значение bHasCompilation || bRequiresCompilation
```

<a id="sym-386794"></a>

## FNiagaraSystemCompilingManager::PollSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 551 · function

```
bool FNiagaraSystemCompilingManager::PollSystemCompile(FNiagaraCompilationTaskHandle TaskHandle,bool bPeek,bool bWait,FNiagaraSystemAsyncCompileResults & Results)
```

AST с фрагментами · строки 551–582

```
553 Объявляет — FTaskPtr TaskPtr;
556 Объявляет — FReadScopeLock ReadLock(QueueLock);
558 Записывает в TaskPtr значение SystemRequestMap.FindRef(TaskHandle)
561 Если (TaskPtr.IsValid())
563   Если (bWait)
565     Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = NiagaraSystemCookStats::UsageStats.TimeAsyncWait()
565     Операция — ;
565     Вызывает Timer.TrackCyclesOnly()
565     Фрагмент с неоднозначным синтаксисом — )
565     Операция — ;
567     Вызывает TaskPtr->WaitTillCompileCompletion()
570   Если (TaskPtr->Poll(Results))
572     Если (!bPeek)
574       Записывает в TaskPtr->ResultsRetrieved значение true
577     Возвращает true
581 Возвращает false
```

<a id="sym-386795"></a>

## FNiagaraSystemCompilingManager::AbortSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 584 · function

```
void FNiagaraSystemCompilingManager::AbortSystemCompile(FNiagaraCompilationTaskHandle TaskHandle)
```

AST · строки 584–598

```
586 Объявляет — FTaskPtr TaskPtr;
589 Объявляет — FReadScopeLock ReadLock(QueueLock);
591 Записывает в TaskPtr значение SystemRequestMap.FindRef(TaskHandle)
594 Если (TaskPtr.IsValid())
596   Вызывает TaskPtr->Abort()
```

<a id="sym-386796"></a>

## FNiagaraSystemCompilingManager::AdvanceAsyncTasks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 600 · function

```
void FNiagaraSystemCompilingManager::AdvanceAsyncTasks()
```

AST · строки 600–604

```
602 Вызывает GShaderCompilingManager->ProcessAsyncResults(true /*TimeSlice*/, false /*BlockOnGlobalShaderCompletion*/)
603 Вызывает ProcessAsyncTasks(true /*bLimitExecutionTime*/)
```

<a id="sym-386797"></a>

## FNiagaraSystemCompilingManager::QueueGameThreadFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 606 · function

```
void FNiagaraSystemCompilingManager::QueueGameThreadFunction(FGameThreadFunction GameThreadTask)
```

AST · строки 606–611

```
608 Объявляет — FWriteScopeLock Write(GameThreadFunctionLock);
610 Вызывает GameThreadFunctions.Add(GameThreadTask)
```

<a id="sym-386798"></a>

## FNiagaraSystemCompilingManager::ConditionalLaunchTask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 613 · function

```
bool FNiagaraSystemCompilingManager::ConditionalLaunchTask()
```

AST · строки 613–667

```
616 Объявляет — FReadScopeLock Read(QueueLock);
618 Объявляет — const int32 ActiveRequestCount = ActiveTasks.Num();
619 Объявляет — const int32 QueuedRequestCount = QueuedRequests.Num();
621 Если (QueuedRequestCount == 0)
623   Возвращает false
625 Иначе
625   Если (ActiveRequestCount >= GNiagaraCompilationMaxActiveTaskCount)
627     Записывает в PeakPendingTaskCount значение FMath::Max(PeakPendingTaskCount, QueuedRequestCount)
629     Если (PeakPendingTaskCount > PeakReportedPendingTaskCount)
631       Объявляет — constexpr double MinTimeBetweenReports = 5.0;
632       Объявляет — const double CurrentTime = FPlatformTime::Seconds();
633       Если (CurrentTime - LastTaskCountReportTime >= MinTimeBetweenReports)
635         Записывает в PeakReportedPendingTaskCount значение PeakPendingTaskCount
636         Записывает в LastTaskCountReportTime значение CurrentTime
638         Вызывает UE_LOGF(LogNiagaraEditor, Display, "Wanted to launch a task, but there's already %d active tasks - keeping %d requests queued. Consider increasing fx.Niagara.Compilation.MaxActiveTaskCount which is currently %d", ActiveRequestCount, PeakPendingTaskCount, GNiagaraCompilationMaxActiveTaskCount)
642     Возвращает false
647 Объявляет — FWriteScopeLock Write(QueueLock);
649 Если (!QueuedRequests.IsEmpty() && ActiveTasks.Num() < GNiagaraCompilationMaxActiveTaskCount)
651   Объявляет — FNiagaraCompilationTaskHandle TaskHandle = QueuedRequests[0];
652   Вызывает QueuedRequests.RemoveAt(0)
654   Объявляет — FTaskPtr CompileTask = SystemRequestMap.FindRef(TaskHandle);
655   Если (CompileTask.IsValid())
657     Записывает в CompileTask->LaunchStartTime значение FPlatformTime::Seconds()
658     Вызывает CompileTask->BeginTasks()
659     Вызывает ActiveTasks.Add(TaskHandle)
661     Возвращает true
666 Возвращает false
```

<a id="sym-386799"></a>

## FNiagaraSystemCompilingManager::FindOrAddFeatureLevels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 669 · function

```
void FNiagaraSystemCompilingManager::FindOrAddFeatureLevels(const FCompileOptions & CompileOptions,TArray<FPlatformFeatureLevelPair> & FeatureLevels)
```

AST · строки 669–707

```
671 Если (NiagaraShaderType == nullptr)
673   Записывает в NiagaraShaderType значение NiagaraSystemCompilingManagerImpl::GetNiagaraShaderType()
676 Если (ensure(NiagaraShaderType))
678   Если (CompileOptions.TargetPlatform)
680     Объявляет — TArray<FPlatformFeatureLevelPair>* CachedFeatureLevels = PlatformFeatureLevels.Find(CompileOptions.TargetPlatform);
681     Если (!CachedFeatureLevels)
683       Записывает в CachedFeatureLevels значение &PlatformFeatureLevels.Add(CompileOptions.TargetPlatform)
685       Объявляет — TArray<FName> DesiredShaderFormats;
686       Вызывает CompileOptions.TargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
687       Перебор — for (const FName& ShaderFormat : DesiredShaderFormats)
689         Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormat);
690         Объявляет — ERHIFeatureLevel::Type TargetFeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
692         Если (NiagaraShaderType->ShouldCompilePermutation(FShaderPermutationParameters(ShaderPlatform)))
694           Вызывает CachedFeatureLevels->AddUnique(MakeTuple(ShaderPlatform, TargetFeatureLevel))
699     Записывает в FeatureLevels значение *CachedFeatureLevels
701   Иначе
704     Вызывает FeatureLevels.Add(MakeTuple(CompileOptions.PreviewShaderPlatform, CompileOptions.PreviewFeatureLevel))
```

<a id="sym-386800"></a>

## FNiagaraEditorModule::RequestCompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 709 · function

```
FNiagaraCompilationTaskHandle FNiagaraEditorModule::RequestCompileSystem(UNiagaraSystem * System,bool bForced,const ITargetPlatform * TargetPlatform)
```

AST · строки 709–723

```
711 Объявляет — FNiagaraSystemCompilingManager::FCompileOptions CompileOptions;
712 Записывает в CompileOptions.bForced значение bForced
713 Записывает в CompileOptions.TargetPlatform значение TargetPlatform
715 Записывает в CompileOptions.PreviewFeatureLevel значение UNiagaraScript::GetPreviewFeatureLevel()
716 Записывает в CompileOptions.PreviewShaderPlatform значение GShaderPlatformForFeatureLevel[CompileOptions.PreviewFeatureLevel]
718 Вызывает ParameterCollectionAssetCache.RefreshCache(!FUObjectThreadContext::Get().IsRoutingPostLoad /*bAllowLoading*/)
719 Объявляет — const TArray<TWeakObjectPtr<UNiagaraParameterCollection>>& Collections = ParameterCollectionAssetCache.Get();
720 Записывает в CompileOptions.ParameterCollections значение ParameterCollectionAssetCache.Get()
722 Возвращает FNiagaraSystemCompilingManager::Get().AddSystem(System, CompileOptions)
```

<a id="sym-386801"></a>

## FNiagaraEditorModule::PollSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 725 · function

```
bool FNiagaraEditorModule::PollSystemCompile(FNiagaraCompilationTaskHandle TaskHandle,FNiagaraSystemAsyncCompileResults & Results,bool bWait,bool bPeek)
```

AST · строки 725–728

```
727 Возвращает FNiagaraSystemCompilingManager::Get().PollSystemCompile(TaskHandle, bPeek, bWait, Results)
```

<a id="sym-386802"></a>

## FNiagaraEditorModule::AbortSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.cpp, строка 730 · function

```
void FNiagaraEditorModule::AbortSystemCompile(FNiagaraCompilationTaskHandle TaskHandle)
```

AST · строки 730–733

```
732 Возвращает FNiagaraSystemCompilingManager::Get().AbortSystemCompile(TaskHandle)
```

<a id="sym-386803"></a>

## FNiagaraSystemCompilingManager::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 27 · prototype

```
FNiagaraSystemCompilingManager & FNiagaraSystemCompilingManager::Get()
```

[Разбор связанной реализации](symbols-0387.md#sym-386781)

<a id="sym-386804"></a>

## FNiagaraSystemCompilingManager::AddSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 29 · prototype

```
FNiagaraCompilationTaskHandle FNiagaraSystemCompilingManager::AddSystem(UNiagaraSystem * System,FCompileOptions CompileOptions)
```

[Разбор связанной реализации](symbols-0387.md#sym-386791)

<a id="sym-386805"></a>

## FNiagaraSystemCompilingManager::PollSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 30 · prototype

```
bool FNiagaraSystemCompilingManager::PollSystemCompile(FNiagaraCompilationTaskHandle TaskHandle,bool bPeek,bool bWait,FNiagaraSystemAsyncCompileResults & Results)
```

[Разбор связанной реализации](symbols-0387.md#sym-386794)

<a id="sym-386806"></a>

## FNiagaraSystemCompilingManager::AbortSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 31 · prototype

```
void FNiagaraSystemCompilingManager::AbortSystemCompile(FNiagaraCompilationTaskHandle TaskHandle)
```

[Разбор связанной реализации](symbols-0387.md#sym-386795)

<a id="sym-386807"></a>

## FNiagaraSystemCompilingManager::AdvanceAsyncTasks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 33 · prototype

```
void FNiagaraSystemCompilingManager::AdvanceAsyncTasks()
```

[Разбор связанной реализации](symbols-0387.md#sym-386796)

<a id="sym-386808"></a>

## FNiagaraSystemCompilingManager::QueueGameThreadFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 36 · prototype

```
void FNiagaraSystemCompilingManager::QueueGameThreadFunction(FGameThreadFunction GameThreadTask)
```

[Разбор связанной реализации](symbols-0387.md#sym-386797)

<a id="sym-386809"></a>

## FNiagaraSystemCompilingManager::GetAssetTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 40 · prototype

```
FName FNiagaraSystemCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386782)

Комментарий исходника

```
Begin - IAssetCompilingManager
```

<a id="sym-386810"></a>

## FNiagaraSystemCompilingManager::GetAssetNameFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 41 · prototype

```
FTextFormat FNiagaraSystemCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386783)

<a id="sym-386811"></a>

## FNiagaraSystemCompilingManager::GetDependentTypeNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 42 · prototype

```
TArrayView<FName> FNiagaraSystemCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386784)

<a id="sym-386812"></a>

## FNiagaraSystemCompilingManager::GetNumRemainingAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 43 · prototype

```
int32 FNiagaraSystemCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386785)

<a id="sym-386813"></a>

## FNiagaraSystemCompilingManager::FinishCompilationForObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 44 · prototype

```
void FNiagaraSystemCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-0387.md#sym-386786)

<a id="sym-386814"></a>

## FNiagaraSystemCompilingManager::FinishAllCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 45 · prototype

```
void FNiagaraSystemCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-0387.md#sym-386787)

<a id="sym-386815"></a>

## FNiagaraSystemCompilingManager::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 46 · prototype

```
void FNiagaraSystemCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-0387.md#sym-386788)

<a id="sym-386816"></a>

## FNiagaraSystemCompilingManager::ProcessAsyncTasks

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 47 · prototype

```
void FNiagaraSystemCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-0387.md#sym-386790)

<a id="sym-386817"></a>

## FNiagaraSystemCompilingManager::ConditionalLaunchTask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 50 · prototype

```
bool FNiagaraSystemCompilingManager::ConditionalLaunchTask()
```

[Разбор связанной реализации](symbols-0387.md#sym-386798)

<a id="sym-386818"></a>

## FNiagaraSystemCompilingManager::CheckStalledTask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 51 · prototype

```
void FNiagaraSystemCompilingManager::CheckStalledTask(double CurrentTime,FNiagaraSystemCompilationTask * Task) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386789)

<a id="sym-386819"></a>

## FNiagaraSystemCompilingManager::FindOrAddFeatureLevels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemCompilingManager.h, строка 57 · prototype

```
void FNiagaraSystemCompilingManager::FindOrAddFeatureLevels(const FCompileOptions & CompileOptions,TArray<FPlatformFeatureLevelPair> & FeatureLevels)
```

[Разбор связанной реализации](symbols-0387.md#sym-386799)

<a id="sym-386820"></a>

## FNiagaraSystemDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemDetailsCustomization.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FNiagaraSystemDetails::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FNiagaraSystemDetails>()
```

<a id="sym-386821"></a>

## FNiagaraSystemDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemDetailsCustomization.cpp, строка 15 · function

```
void FNiagaraSystemDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 15–53

```
18 Вызывает InDetailLayout.HideCategory("Scalability")
20 Вызывает InDetailLayout.SortCategories( [](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName& CategoryName = Pair.Key; if (CategoryName == "System") { SortOrder = 1; } else if (CategoryName == "Rendering") { SortOrder = 2; } else if (CategoryName == "Debug") { SortOrder = 3; } else if (CategoryName == "Performance") { SortOrder = 4; } else { SortOrder += 5; } Pair.Value->SetSortOrder(SortOrder); } } )
```

<a id="sym-386822"></a>

## FNiagaraSystemDetails::CustomizeDetails::__anonb672b4400102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemDetailsCustomization.cpp, строка 22 · function

```
FNiagaraSystemDetails::CustomizeDetails::__anonb672b4400102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 22–51

```
21 Захват лямбды — []
23 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
25   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
26   Объявляет — const FName& CategoryName = Pair.Key;
28   Если (CategoryName == "System")
30     Записывает в SortOrder значение 1
32   Иначе
32     Если (CategoryName == "Rendering")
34       Записывает в SortOrder значение 2
36     Иначе
36       Если (CategoryName == "Debug")
38         Записывает в SortOrder значение 3
40       Иначе
40         Если (CategoryName == "Performance")
42           Записывает в SortOrder значение 4
44         Иначе
46           Обновляет SortOrder операцией += с 5
49   Вызывает Pair.Value->SetSortOrder(SortOrder)
```

<a id="sym-386823"></a>

## FNiagaraSystemDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemDetailsCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraSystemDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0387.md#sym-386820)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-386824"></a>

## FNiagaraSystemDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemDetailsCustomization.h, строка 20 · prototype

```
void FNiagaraSystemDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0387.md#sym-386821)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-386825"></a>

## UNiagaraSystemEditorFolder::GetFolderName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 23 · function

```
const FName UNiagaraSystemEditorFolder::GetFolderName() const
```

AST · строки 23–26

```
25 Возвращает FolderName
```

<a id="sym-386826"></a>

## UNiagaraSystemEditorFolder::SetFolderName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 28 · function

```
void UNiagaraSystemEditorFolder::SetFolderName(FName InFolderName)
```

Выполняет присваивание FolderName из InFolderName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в FolderName значение InFolderName
```

<a id="sym-386827"></a>

## UNiagaraSystemEditorFolder::GetChildFolders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 33 · function

```
const TArray<UNiagaraSystemEditorFolder * > & UNiagaraSystemEditorFolder::GetChildFolders() const
```

Границы Ctags · строки 33–36

```
35 Возвращает ChildFolders
```

<a id="sym-386828"></a>

## UNiagaraSystemEditorFolder::AddChildFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 38 · function

```
void UNiagaraSystemEditorFolder::AddChildFolder(UNiagaraSystemEditorFolder * ChildFolder)
```

AST · строки 38–42

```
40 Вызывает Modify()
41 Вызывает ChildFolders.Add(ChildFolder)
```

<a id="sym-386829"></a>

## UNiagaraSystemEditorFolder::RemoveChildFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 44 · function

```
void UNiagaraSystemEditorFolder::RemoveChildFolder(UNiagaraSystemEditorFolder * ChildFolder)
```

AST · строки 44–48

```
46 Вызывает Modify()
47 Вызывает ChildFolders.Remove(ChildFolder)
```

<a id="sym-386830"></a>

## UNiagaraSystemEditorFolder::GetChildEmitterHandleIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 50 · function

```
const TArray<FGuid> & UNiagaraSystemEditorFolder::GetChildEmitterHandleIds() const
```

Границы Ctags · строки 50–53

```
52 Возвращает ChildEmitterHandleIds
```

<a id="sym-386831"></a>

## UNiagaraSystemEditorFolder::AddChildEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 55 · function

```
void UNiagaraSystemEditorFolder::AddChildEmitterHandleId(FGuid ChildEmitterHandleId)
```

AST · строки 55–59

```
57 Вызывает Modify()
58 Вызывает ChildEmitterHandleIds.Add(ChildEmitterHandleId)
```

<a id="sym-386832"></a>

## UNiagaraSystemEditorFolder::RemoveChildEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 61 · function

```
void UNiagaraSystemEditorFolder::RemoveChildEmitterHandleId(FGuid ChildEmitterHandleId)
```

AST · строки 61–65

```
63 Вызывает Modify()
64 Вызывает ChildEmitterHandleIds.Remove(ChildEmitterHandleId)
```

<a id="sym-386833"></a>

## UNiagaraSystemEditorData::UNiagaraSystemEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 67 · function

```
UNiagaraSystemEditorData::UNiagaraSystemEditorData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–81

```
69 Записывает в RootFolder значение ObjectInitializer.CreateDefaultSubobject<UNiagaraSystemEditorFolder>(this, TEXT("RootFolder"))
70 Записывает в StackEditorData значение ObjectInitializer.CreateDefaultSubobject<UNiagaraStackEditorData>(this, TEXT("StackEditorData"))
71 Записывает в UserParameterHierarchy значение CreateDefaultSubobject<UHierarchyRoot>(TEXT("UserParameterHierarchyRoot"))
72 Вызывает OwnerTransform.SetLocation(FVector(0.0f, 0.0f, 0.0f))
73 Записывает в PlaybackRangeMin значение 0
74 Записывает в PlaybackRangeMax значение 10
75 Записывает в bSystemIsPlaceholder значение false
77 Если (const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>())
79   Вызывает SetUseOrbitMode(Settings->bSystemViewportInOrbitMode)
```

<a id="sym-386834"></a>

## UNiagaraSystemEditorData::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 83 · function

```
void UNiagaraSystemEditorData::PostInitProperties()
```

AST · строки 83–91

```
85 Вызывает Super::PostInitProperties()
86 Если (HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad) == false)
88   Записывает в SystemOverviewGraph значение NewObject<UEdGraph>(this, "NiagaraOverview", RF_Transactional)
89   Записывает в SystemOverviewGraph->Schema значение UEdGraphSchema_NiagaraSystemOverview::StaticClass()
```

<a id="sym-386835"></a>

## UNiagaraSystemEditorData::PostLoadFromOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 93 · function

```
void UNiagaraSystemEditorData::PostLoadFromOwner(UObject * InOwner)
```

AST · строки 93–150

```
95 Объявляет — UNiagaraSystem* OwningSystem = CastChecked<UNiagaraSystem>(InOwner, ECastCheckedType::NullChecked);
97 Если (RootFolder == nullptr)
99   Записывает в RootFolder значение NewObject<UNiagaraSystemEditorFolder>(this, TEXT("RootFolder"), RF_Transactional)
101 Если (StackEditorData == nullptr)
103   Записывает в StackEditorData значение NewObject<UNiagaraStackEditorData>(this, TEXT("StackEditorData"), RF_Transactional)
105 Если (UserParameterHierarchy == nullptr)
107   Записывает в UserParameterHierarchy значение NewObject<UHierarchyRoot>(this, TEXT("UserParameterHierarchyRoot"), RF_Transactional)
110 Объявляет — TArray<FNiagaraVariable> UserParameters;
111 Вызывает OwningSystem->GetExposedParameters().GetUserParameters(UserParameters)
112 Перебор — for(FNiagaraVariable& UserParameter : UserParameters)
114   Объявляет — FNiagaraVariable RedirectedUserParameter = UserParameter;
115   Вызывает OwningSystem->GetExposedParameters().RedirectUserVariable(RedirectedUserParameter)
116   Вызывает FindOrAddUserScriptVariable(RedirectedUserParameter, *OwningSystem)
119 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
121 Если (NiagaraVer < FNiagaraCustomVersion::PlaybackRangeStoredOnSystem)
123   Вызывает UpdatePlaybackRangeFromEmitters(*OwningSystem)
126 Если (SystemOverviewGraph == nullptr)
128   Записывает в SystemOverviewGraph значение NewObject<UEdGraph>(this, "NiagaraOverview", RF_Transactional)
129   Записывает в SystemOverviewGraph->Schema значение UEdGraphSchema_NiagaraSystemOverview::StaticClass()
133 Вызывает SyncUserScriptVariables(OwningSystem)
134 Вызывает InitOnSyncScriptVariables(*OwningSystem)
136 Если (SystemOverviewGraph->Nodes.Num() == 0)
138   Вызывает SynchronizeOverviewGraphWithSystem(*OwningSystem)
141 Вызывает PostLoad_TransferModuleStackNotesToNewFormat(OwningSystem)
144 Объявляет — TArray<UNiagaraNode*> NiagaraNodes;
145 Вызывает SystemOverviewGraph->GetNodesOfClass<UNiagaraNode>(NiagaraNodes)
146 Перебор — for (UNiagaraNode* NiagaraNode : NiagaraNodes)
148   Вызывает NiagaraNode->DestroyNode()
```

<a id="sym-386836"></a>

## UNiagaraSystemEditorData::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 153 · function

```
void UNiagaraSystemEditorData::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 153–160

```
155 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
156 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UEdGraph::StaticClass()))
157 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraOverviewNode::StaticClass()))
158 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraScriptVariable::StaticClass()))
159 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UHierarchyRoot::StaticClass()))
```

<a id="sym-386837"></a>

## UNiagaraSystemEditorData::GetRootFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 163 · function

```
UNiagaraSystemEditorFolder & UNiagaraSystemEditorData::GetRootFolder() const
```

Границы Ctags · строки 163–166

```
165 Возвращает *RootFolder
```

<a id="sym-386838"></a>

## UNiagaraSystemEditorData::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 168 · function

```
UNiagaraStackEditorData & UNiagaraSystemEditorData::GetStackEditorData() const
```

Границы Ctags · строки 168–171

```
170 Возвращает *StackEditorData
```

<a id="sym-386839"></a>

## UNiagaraSystemEditorData::GetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 173 · function

```
TRange<float> UNiagaraSystemEditorData::GetPlaybackRange() const
```

AST · строки 173–176

```
175 Возвращает TRange<float>(PlaybackRangeMin, PlaybackRangeMax)
```

<a id="sym-386840"></a>

## UNiagaraSystemEditorData::SetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 178 · function

```
void UNiagaraSystemEditorData::SetPlaybackRange(TRange<float> InPlaybackRange)
```

AST · строки 178–182

```
180 Записывает в PlaybackRangeMin значение InPlaybackRange.GetLowerBoundValue()
181 Записывает в PlaybackRangeMax значение InPlaybackRange.GetUpperBoundValue()
```

<a id="sym-386841"></a>

## UNiagaraSystemEditorData::SetPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 184 · function

```
void UNiagaraSystemEditorData::SetPlaybackFrameRate(const FFrameRate InPlaybackFrameRate)
```

Выполняет присваивание PlaybackFrameRate из InPlaybackFrameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в PlaybackFrameRate значение InPlaybackFrameRate
```

<a id="sym-386842"></a>

## UNiagaraSystemEditorData::SetLockPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 189 · function

```
void UNiagaraSystemEditorData::SetLockPlaybackFrameRate(bool bInLockPlaybackFrameRate)
```

Выполняет присваивание bLockPlaybackFrameRate из bInLockPlaybackFrameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в bLockPlaybackFrameRate значение bInLockPlaybackFrameRate
```

<a id="sym-386843"></a>

## UNiagaraSystemEditorData::GetSystemOverviewGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 194 · function

```
UEdGraph * UNiagaraSystemEditorData::GetSystemOverviewGraph() const
```

AST · строки 194–197

```
196 Возвращает SystemOverviewGraph
```

<a id="sym-386844"></a>

## UNiagaraSystemEditorData::GetSystemOverviewGraphViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 199 · function

```
const FNiagaraGraphViewSettings & UNiagaraSystemEditorData::GetSystemOverviewGraphViewSettings() const
```

Границы Ctags · строки 199–202

```
201 Возвращает OverviewGraphViewSettings
```

<a id="sym-386845"></a>

## UNiagaraSystemEditorData::SetSystemOverviewGraphViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 204 · function

```
void UNiagaraSystemEditorData::SetSystemOverviewGraphViewSettings(const FNiagaraGraphViewSettings & InOverviewGraphViewSettings)
```

Выполняет присваивание OverviewGraphViewSettings из InOverviewGraphViewSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в OverviewGraphViewSettings значение InOverviewGraphViewSettings
```

<a id="sym-386846"></a>

## UNiagaraSystemEditorData::GetOwningSystemIsPlaceholder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 209 · function

```
bool UNiagaraSystemEditorData::GetOwningSystemIsPlaceholder() const
```

AST · строки 209–212

```
211 Возвращает bSystemIsPlaceholder
```

<a id="sym-386847"></a>

## UNiagaraSystemEditorData::SetOwningSystemIsPlaceholder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 214 · function

```
void UNiagaraSystemEditorData::SetOwningSystemIsPlaceholder(bool bInSystemIsPlaceholder,UNiagaraSystem & OwnerSystem)
```

AST · строки 214–218

```
216 Записывает в bSystemIsPlaceholder значение bInSystemIsPlaceholder
217 Вызывает SynchronizeOverviewGraphWithSystem(OwnerSystem)
```

<a id="sym-386848"></a>

## UNiagaraSystemEditorData::UpdatePlaybackRangeFromEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 220 · function

```
void UNiagaraSystemEditorData::UpdatePlaybackRangeFromEmitters(UNiagaraSystem & OwnerSystem)
```

AST · строки 220–240

```
222 Если (OwnerSystem.GetEmitterHandles().Num() > 0)
224   Объявляет — float EmitterPlaybackRangeMin = TNumericLimits<float>::Max();
225   Объявляет — float EmitterPlaybackRangeMax = TNumericLimits<float>::Lowest();
227   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem.GetEmitterHandles())
229     Объявляет — UNiagaraEmitterEditorData* EmitterEditorData = Cast<UNiagaraEmitterEditorData>(EmitterHandle.GetEmitterData()->GetEditorData());
230     Если (EmitterEditorData != nullptr)
232       Записывает в EmitterPlaybackRangeMin значение FMath::Min(PlaybackRangeMin, EmitterEditorData->GetPlaybackRange().GetLowerBoundValue())
233       Записывает в EmitterPlaybackRangeMax значение FMath::Max(PlaybackRangeMax, EmitterEditorData->GetPlaybackRange().GetUpperBoundValue())
237   Записывает в PlaybackRangeMin значение EmitterPlaybackRangeMin
238   Записывает в PlaybackRangeMax значение EmitterPlaybackRangeMax
```

<a id="sym-386849"></a>

## UNiagaraSystemEditorData::PostLoad_TransferModuleStackNotesToNewFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 242 · function

```
void UNiagaraSystemEditorData::PostLoad_TransferModuleStackNotesToNewFormat(UObject * InOwner)
```

AST · строки 242–286

```
245 Объявляет — UNiagaraSystem* System = Cast<UNiagaraSystem>(InOwner);
247 Объявляет — TArray<UNiagaraScriptSourceBase*> SourceBases;
249 Если (UNiagaraScript* SystemSpawnScript = System->GetSystemSpawnScript())
251   Вызывает SystemSpawnScript->ConditionalPostLoad()
253   Если (UNiagaraScriptSource* GraphSource = Cast<UNiagaraScriptSource>(SystemSpawnScript->GetLatestSource()))
255     Вызывает GraphSource->ConditionalPostLoad()
256     Вызывает SourceBases.Add(GraphSource)
260 Если (UNiagaraScript* SystemUpdateScript = System->GetSystemUpdateScript())
262   Вызывает SystemUpdateScript->ConditionalPostLoad()
264   Если (UNiagaraScriptSource* GraphSource = Cast<UNiagaraScriptSource>(SystemUpdateScript->GetLatestSource()))
266     Вызывает GraphSource->ConditionalPostLoad()
267     Вызывает SourceBases.Add(GraphSource)
271 Перебор — for(UNiagaraScriptSourceBase* SourceBase : SourceBases)
273   Объявляет — UNiagaraScriptSource* Source = CastChecked<UNiagaraScriptSource>(SourceBase);
275   Объявляет — TArray<UNiagaraNodeFunctionCall*> FunctionCallNodes;
276   Вызывает Source->NodeGraph->GetNodesOfClass(FunctionCallNodes)
278   Перебор — for(UNiagaraNodeFunctionCall* FunctionCallNode : FunctionCallNodes)
280     Если (FunctionCallNode->GetDeprecatedCustomNotes().Num() > 0)
282       Вызывает StackEditorData->TransferDeprecatedStackNotes(*FunctionCallNode)
```

<a id="sym-386850"></a>

## FindOuterNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 288 · function

```
void FindOuterNodes(const TArray<UNiagaraOverviewNode * > OverviewNodes,UNiagaraOverviewNode * & OutLeft,UNiagaraOverviewNode * & OutRight)
```

AST · строки 288–312

```
290 Если (OverviewNodes.Num() > 0)
292   Записывает в OutLeft значение OverviewNodes[0]
293   Записывает в OutRight значение OutLeft
294   Цикл — for (int32 i = 1; i < OverviewNodes.Num(); i++)
296     Объявляет — UNiagaraOverviewNode* Current = OverviewNodes[i];
297     Если (Current->NodePosX < OutLeft->NodePosX)
299       Записывает в OutLeft значение Current
301     Если (Current->NodePosX > OutRight->NodePosX)
303       Записывает в OutRight значение Current
307 Иначе
309   Записывает в OutLeft значение nullptr
310   Записывает в OutRight значение nullptr
```

<a id="sym-386851"></a>

## UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 314 · function

```
void UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem(UNiagaraSystem & OwnerSystem)
```

AST · строки 314–412

```
316 Объявляет — TArray<UNiagaraOverviewNode*> OverviewNodes;
317 Вызывает SystemOverviewGraph->GetNodesOfClass<UNiagaraOverviewNode>(OverviewNodes)
319 Объявляет — UNiagaraOverviewNode* LeftNode;
320 Объявляет — UNiagaraOverviewNode* RightNode;
321 Вызывает FindOuterNodes(OverviewNodes, LeftNode, RightNode)
324 Объявляет — int32 SystemNodeIndex = OverviewNodes.IndexOfByPredicate([] (UNiagaraOverviewNode* OverviewNode) { return OverviewNode->GetEmitterHandleGuid().IsValid() == false; });
325 Если (SystemNodeIndex != INDEX_NONE)
327   Если (bSystemIsPlaceholder)
330     Объявляет — UNiagaraOverviewNode* SystemNode = OverviewNodes[SystemNodeIndex];
331     Вызывает SystemNode->DestroyNode()
335   Вызывает OverviewNodes.RemoveAt(SystemNodeIndex)
337 Иначе
339   Если (bSystemIsPlaceholder == false)
341     Вызывает SystemOverviewGraph->Modify()
342     Объявляет — FGraphNodeCreator<UNiagaraOverviewNode> SystemOverviewNodeCreator(*SystemOverviewGraph);
343     Объявляет — UNiagaraOverviewNode* SystemOverviewNode = SystemOverviewNodeCreator.CreateNode(false);
344     Вызывает SystemOverviewNode->Initialize(&OwnerSystem)
346     Объявляет — FVector2D SystemOverviewNodeLocation = LeftNode != nullptr ? FVector2D(LeftNode->NodePosX - SystemOverviewNodePadding, LeftNode->NodePosY) : SystemOverviewGraph->GetGoodPlaceForNewNode();
349     Записывает в SystemOverviewNode->NodePosX значение SystemOverviewNodeLocation.X
350     Записывает в SystemOverviewNode->NodePosY значение SystemOverviewNodeLocation.Y
352     Вызывает SystemOverviewNodeCreator.Finalize()
354     Если (RightNode == nullptr)
356       Записывает в RightNode значение SystemOverviewNode
362 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem.GetEmitterHandles())
364   Объявляет — int32 EmitterNodeIndex = OverviewNodes.IndexOfByPredicate([&EmitterHandle] (UNiagaraOverviewNode* OverviewNode) { return OverviewNode->GetEmitterHandleGuid() == EmitterHandle.GetId(); });
365   Объявляет — UNiagaraOverviewNode* EmitterNode = nullptr;
366   Если (EmitterNodeIndex != INDEX_NONE)
369     Записывает в EmitterNode значение OverviewNodes[EmitterNodeIndex]
370     Вызывает OverviewNodes.RemoveAt(EmitterNodeIndex)
372   Иначе
374     Вызывает SystemOverviewGraph->Modify()
375     Объявляет — FGraphNodeCreator<UNiagaraOverviewNode> EmitterOverviewNodeCreator(*SystemOverviewGraph);
376     Объявляет — UNiagaraOverviewNode* EmitterOverviewNode = EmitterOverviewNodeCreator.CreateNode(false);
377     Вызывает EmitterOverviewNode->Initialize(&OwnerSystem, EmitterHandle.GetId())
379     Объявляет — FVector2D CurrentPos(EmitterOverviewNode->NodePosX, EmitterOverviewNode->NodePosY);
380     Объявляет — FVector2D EmitterOverviewNodeLocation = CurrentPos;
383     Если (EmitterOverviewNodeLocation.IsZero())
385       Записывает в EmitterOverviewNodeLocation значение RightNode != nullptr ? FVector2D(RightNode->NodePosX + SystemOverviewNodePadding, RightNode->NodePosY) : SystemOverviewGraph->GetGoodPlaceForNewNode()
390     Вызывает checkf(EmitterOverviewNode != nullptr, TEXT("Emitter overview node creation failed!"))
391     Записывает в EmitterOverviewNode->NodePosX значение EmitterOverviewNodeLocation.X
392     Записывает в EmitterOverviewNode->NodePosY значение EmitterOverviewNodeLocation.Y
394     Вызывает EmitterOverviewNodeCreator.Finalize()
396     Записывает в RightNode значение EmitterOverviewNode
397     Записывает в EmitterNode значение EmitterOverviewNode
399   Вызывает EmitterNode->Modify()
400   Вызывает EmitterNode->SetEnabledState(EmitterHandle.GetIsEnabled() ? ENodeEnabledState::Enabled : ENodeEnabledState::Disabled)
404 Перебор — for (UNiagaraOverviewNode* OverviewNode : OverviewNodes)
406   Вызывает OverviewNode->Modify()
407   Вызывает OverviewNode->DestroyNode()
411 Вызывает SystemOverviewGraph->NotifyGraphChanged()
```

<a id="sym-386852"></a>

## UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem::__anon43272ce20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 324 · function

```
UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem::__anon43272ce20102(UNiagaraOverviewNode* OverviewNode)
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Возвращает OverviewNode->GetEmitterHandleGuid().IsValid() == false
```

<a id="sym-386853"></a>

## UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem::__anon43272ce20202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 364 · function

```
UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem::__anon43272ce20202(UNiagaraOverviewNode* OverviewNode)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [&EmitterHandle]
364 Возвращает OverviewNode->GetEmitterHandleGuid() == EmitterHandle.GetId()
```

<a id="sym-386854"></a>

## UNiagaraSystemEditorData::InitOnSyncScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 414 · function

```
void UNiagaraSystemEditorData::InitOnSyncScriptVariables(UNiagaraSystem & System)
```

AST · строки 414–417

```
416 Вызывает System.GetExposedParameters().AddOnChangedHandler(FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraSystemEditorData::SyncUserScriptVariables, &System))
```

<a id="sym-386855"></a>

## UNiagaraSystemEditorData::SyncUserScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 419 · function

```
void UNiagaraSystemEditorData::SyncUserScriptVariables(UNiagaraSystem * System)
```

AST · строки 419–441

```
421 Объявляет — TArray<FNiagaraVariable> UserParameters;
422 Вызывает System->GetExposedParameters().GetUserParameters(UserParameters)
424 Объявляет — TArray<UNiagaraScriptVariable*> CurrentVariables = UserParameterMetaData;
426 Объявляет — TSet<UNiagaraScriptVariable*> UpdatedScriptVariables;
427 Перебор — for(FNiagaraVariable UserParameter : UserParameters)
429   Вызывает UpdatedScriptVariables.Add(FindOrAddUserScriptVariable(UserParameter, *System))
432 Перебор — for(UNiagaraScriptVariable* CurrentVariable : CurrentVariables)
434   Если (!UpdatedScriptVariables.Contains(CurrentVariable))
436     Вызывает UserParameterMetaData.Remove(CurrentVariable)
440 Вызывает OnUserParameterScriptVariablesSyncedDelegate.Broadcast()
```

<a id="sym-386856"></a>

## UNiagaraSystemEditorData::FindOrAddUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 443 · function

```
UNiagaraScriptVariable * UNiagaraSystemEditorData::FindOrAddUserScriptVariable(FNiagaraVariable UserParameter,UNiagaraSystem & System)
```

AST · строки 443–466

```
445 Объявляет — bool bSuccess = System.GetExposedParameters().RedirectUserVariable(UserParameter);
446 Если (bSuccess)
448   Объявляет — TObjectPtr<UNiagaraScriptVariable>* ExistingScriptVariable = UserParameterMetaData.FindByPredicate([UserParameter](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable == UserParameter; });
453   Если (ExistingScriptVariable == nullptr)
455     Объявляет — TObjectPtr<UNiagaraScriptVariable> NewScriptVariable = NewObject<UNiagaraScriptVariable>(this);
456     Объявляет — FNiagaraVariableMetaData MetaData;
457     Вызывает NewScriptVariable->Init(UserParameter, MetaData)
458     Вызывает UserParameterMetaData.Add(NewScriptVariable)
459     Возвращает NewScriptVariable
462   Возвращает *ExistingScriptVariable
465 Возвращает nullptr
```

<a id="sym-386857"></a>

## UNiagaraSystemEditorData::FindOrAddUserScriptVariable::__anon43272ce20302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 449 · function

```
UNiagaraSystemEditorData::FindOrAddUserScriptVariable::__anon43272ce20302(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [UserParameter]
450 Возвращает ScriptVariable->Variable == UserParameter
```

<a id="sym-386858"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 468 · function

```
const UNiagaraScriptVariable * UNiagaraSystemEditorData::FindUserScriptVariable(FGuid UserParameterGuid) const
```

AST · строки 468–481

```
470 Объявляет — const TObjectPtr<UNiagaraScriptVariable>* ExistingScriptVariable = UserParameterMetaData.FindByPredicate([UserParameterGuid](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Metadata.GetVariableGuid() == UserParameterGuid; });
475 Если (ExistingScriptVariable)
477   Возвращает *ExistingScriptVariable
480 Возвращает nullptr
```

<a id="sym-386859"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable::__anon43272ce20402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 471 · function

```
UNiagaraSystemEditorData::FindUserScriptVariable::__anon43272ce20402(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [UserParameterGuid]
472 Возвращает ScriptVariable->Metadata.GetVariableGuid() == UserParameterGuid
```

<a id="sym-386860"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 483 · function

```
const UNiagaraScriptVariable * UNiagaraSystemEditorData::FindUserScriptVariable(FNiagaraVariable UserParameter,const UNiagaraSystem & System) const
```

AST · строки 483–496

```
485 Объявляет — bool bSuccess = System.GetExposedParameters().RedirectUserVariable(UserParameter);
486 Если (bSuccess)
488   Объявляет — const TObjectPtr<UNiagaraScriptVariable>* ExistingScriptVariable = UserParameterMetaData.FindByPredicate([UserParameter] (const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable == UserParameter; });
490   Если (ExistingScriptVariable != nullptr)
492     Возвращает *ExistingScriptVariable
495 Возвращает nullptr
```

<a id="sym-386861"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable::__anon43272ce20502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 489 · function

```
UNiagaraSystemEditorData::FindUserScriptVariable::__anon43272ce20502(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 489–489

```
488 Захват лямбды — [UserParameter]
489 Возвращает ScriptVariable->Variable == UserParameter
```

<a id="sym-386862"></a>

## UNiagaraSystemEditorData::RenameUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 498 · function

```
bool UNiagaraSystemEditorData::RenameUserScriptVariable(FNiagaraVariable OldVariable,FName NewName)
```

AST · строки 498–514

```
500 Объявляет — TObjectPtr<UNiagaraScriptVariable>* ExistingScriptVariable = UserParameterMetaData.FindByPredicate([OldVariable](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable == OldVariable; });
505 Если (ExistingScriptVariable == nullptr)
507   Возвращает false
510 Вызывает (*ExistingScriptVariable)->Modify()
511 Вызывает (*ExistingScriptVariable)->Variable.SetName(NewName)
512 Вызывает (*ExistingScriptVariable)->UpdateChangeId()
513 Возвращает true
```

<a id="sym-386863"></a>

## UNiagaraSystemEditorData::RenameUserScriptVariable::__anon43272ce20602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 501 · function

```
UNiagaraSystemEditorData::RenameUserScriptVariable::__anon43272ce20602(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [OldVariable]
502 Возвращает ScriptVariable->Variable == OldVariable
```

<a id="sym-386864"></a>

## UNiagaraSystemEditorData::RemoveUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 516 · function

```
bool UNiagaraSystemEditorData::RemoveUserScriptVariable(FNiagaraVariable Variable)
```

AST · строки 516–522

```
518 Возвращает UserParameterMetaData.RemoveAll([Variable](const UNiagaraScriptVariable* ScriptVariable) { return ScriptVariable->Variable == Variable; }) > 0
```

<a id="sym-386865"></a>

## UNiagaraSystemEditorData::RemoveUserScriptVariable::__anon43272ce20702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 519 · function

```
UNiagaraSystemEditorData::RemoveUserScriptVariable::__anon43272ce20702(const UNiagaraScriptVariable* ScriptVariable)
```

Лямбда AST · строки 519–521

```
518 Захват лямбды — [Variable]
520 Возвращает ScriptVariable->Variable == Variable
```

<a id="sym-386866"></a>

## UNiagaraSystemEditorData::GetAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 524 · function

```
const FNiagaraPerAssetViewportSettings & UNiagaraSystemEditorData::GetAssetViewportSettings() const
```

Границы Ctags · строки 524–527

```
526 Возвращает AssetViewportSettings
```

<a id="sym-386867"></a>

## UNiagaraSystemEditorData::SetAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 529 · function

```
void UNiagaraSystemEditorData::SetAssetViewportSettings(FNiagaraPerAssetViewportSettings InSettings)
```

Выполняет присваивание AssetViewportSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 529–532

```
531 Записывает в AssetViewportSettings значение InSettings
```

<a id="sym-386868"></a>

## UNiagaraSystemEditorData::SetUseOrbitMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemEditorData.cpp, строка 534 · function

```
void UNiagaraSystemEditorData::SetUseOrbitMode(bool bInUseOrbitMode)
```

Выполняет присваивание AssetViewportSettings.bUseOrbitMode из bInUseOrbitMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 534–537

```
536 Записывает в AssetViewportSettings.bUseOrbitMode значение bInUseOrbitMode
```

<a id="sym-386869"></a>

## UNiagaraSystemFactoryNew::UNiagaraSystemFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 29 · function

```
UNiagaraSystemFactoryNew::UNiagaraSystemFactoryNew()
```

AST · строки 29–35

```
31 Записывает в SupportedClass значение UNiagaraSystem::StaticClass()
32 Записывает в bEditAfterNew значение true
33 Записывает в bCreateNew значение true
34 Записывает в SupportedWorkflows значение (uint8) (EFactoryCreateWorkflow::Default | EFactoryCreateWorkflow::Asynchronous)
```

<a id="sym-386870"></a>

## UNiagaraSystemFactoryNew::ConfigureProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 37 · function

```
bool UNiagaraSystemFactoryNew::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–41

```
40 Возвращает true
```

<a id="sym-386871"></a>

## UNiagaraSystemFactoryNew::ConfigurePropertiesAsync

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 43 · function

```
bool UNiagaraSystemFactoryNew::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

AST · строки 43–107

```
45 Объявляет — FSoftObjectPath Path = GetDefault<UNiagaraEditorSettings>()->SystemAssetWizardConfiguration;
46 Объявляет — UObject* ConfigUObject = Path.TryLoad();
47 Если (UTaggedAssetBrowserConfiguration* ConfigurationAsset = Cast<UTaggedAssetBrowserConfiguration>(ConfigUObject))
49   Объявляет — STaggedAssetBrowser::FInterfaceOverrideProfiles OverrideProfiles;
50   Записывает в OverrideProfiles.AssetViewOptionsProfileName значение FName("TaggedAssetBrowser")
51   Записывает в OverrideProfiles.DefaultFilterMenuExpansion значение EAssetTypeCategories::FX
52   Записывает в OverrideProfiles.FilterBarSaveName значение FName("TaggedAssetBrowser.NiagaraSystemFactory")
54   Объявляет — FDefaultDetailsTabConfiguration DefaultDetailsTabConfiguration;
55   Записывает в DefaultDetailsTabConfiguration.bUseDefaultDetailsTab значение true
56   Записывает в DefaultDetailsTabConfiguration.EmptySelectionMessage значение LOCTEXT("EmptySystemFactorySelectionMessage", "Select an emitter or system as a starting point for your new system.\nA system consists of one or more emitters.")
63   Объявляет — FString PackagePath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
64   Объявляет — FString AssetName = "TmpAsset";
65   Объявляет — FName PackageName = FName(PackagePath + "/" + AssetName);
66   Объявляет — FAssetData PseudoReferencingAsset(PackageName, FName(PackagePath), FName(AssetName), UObject::StaticClass()->GetClassPathName());
68   Объявляет — STaggedAssetBrowser::FArguments AssetBrowserArgs;
69   Вызывает AssetBrowserArgs .AvailableClasses({UNiagaraEmitter::StaticClass(), UNiagaraSystem::StaticClass()}) .DefaultDetailsTabConfiguration(DefaultDetailsTabConfiguration) .InterfaceOverrideProfiles(OverrideProfiles) .RecentAndFavoritesList(FNiagaraEditorModule::Get().GetRecentsManager()->GetRecentEmitterAndSystemsList()) .OnGetExtraFrontendFilters_UObject(this, &UNiagaraSystemFactoryNew::OnGetExtraFrontendFilters) .OnExtendAddFilterMenu_UObject(this, &UNiagaraSystemFactoryNew::OnExtendAddFilterMenu) .AdditionalReferencingAssets({ PseudoReferencingAsset })
78   Объявляет — SWindow::FArguments WindowArgs;
79   Вызывает WindowArgs.Title(LOCTEXT("SystemAssetBrowserWindowTitle", "Create Niagara System - Select an emitter or system as a base"))
80   Вызывает WindowArgs.SupportsMaximize(false)
81   Вызывает WindowArgs.SupportsMinimize(false)
82   Вызывает WindowArgs.ClientSize(FVector2D(1400, 750))
83   Вызывает WindowArgs.SizingRule(ESizingRule::UserSized)
85   Объявляет — STaggedAssetBrowserWindow::FArguments AssetBrowserWindowArgs;
86   Вызывает AssetBrowserWindowArgs.AssetBrowserArgs(AssetBrowserArgs)
87   Вызывает AssetBrowserWindowArgs.WindowArgs(WindowArgs)
89   Объявляет — STaggedAssetBrowserAssetFactoryWindow::FAsyncFactoryArguments AsyncArguments;
90   Вызывает AsyncArguments.Factory.Reset(this)
91   Записывает в AsyncArguments.OnAssetsActivated значение FOnAssetsActivated::CreateUObject(this, &UNiagaraSystemFactoryNew::OnAssetsActivated)
92   Записывает в AsyncArguments.OnFactoryConfigurePropertiesComplete значение OnComplete
93   Записывает в AsyncArguments.OnFactoryConfigurePropertiesCancelled значение OnCancelled
95   Объявляет — TSharedRef<STaggedAssetBrowserAssetFactoryWindow> CreateAssetBrowserWindow = SNew(STaggedAssetBrowserAssetFactoryWindow, *ConfigurationAsset, *UNiagaraSystem::StaticClass()) .AssetBrowserWindowArgs(AssetBrowserWindowArgs) .AsyncFactoryArguments(AsyncArguments);
99   Вызывает FSlateApplication::Get().AddWindow(CreateAssetBrowserWindow, true)
101   Возвращает true
105 Вызывает OnComplete.ExecuteIfBound(this)
106 Возвращает true
```

<a id="sym-386872"></a>

## UNiagaraSystemFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 109 · function

```
UObject * UNiagaraSystemFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 109–176

```
111 Вызывает check(Class->IsChildOf(UNiagaraSystem::StaticClass()))
113 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
114 Вызывает check(Settings)
116 Объявляет — UNiagaraSystem* NewSystem;
118 Если (SystemToCopy.IsValid())
120   Если (SystemToCopy->IsReadyToRun() == false)
122     Вызывает SystemToCopy->WaitForCompilationComplete()
125   Вызывает FNiagaraEditorModule::Get().GetRecentsManager()->SystemUsed(*SystemToCopy)
127   Записывает в NewSystem значение Cast<UNiagaraSystem>(StaticDuplicateObject(SystemToCopy.Get(), InParent, Name, Flags, Class))
128   Записывает в NewSystem->TemplateAssetDescription значение FText()
129   Записывает в NewSystem->Category значение FText()
133   Если (NewSystem->ThumbnailImage == nullptr)
135     Объявляет — FString ObjectFullName = SystemToCopy->GetFullName();
136     Объявляет — FName ObjectName = FName(ObjectFullName);
137     Объявляет — FString PackageFullName;
138     Вызывает ThumbnailTools::QueryPackageFileNameForObject(ObjectFullName, PackageFullName)
139     Объявляет — FThumbnailMap ThumbnailMap;
140     Вызывает ThumbnailTools::ConditionallyLoadThumbnailsFromPackage(PackageFullName, {FName(ObjectFullName)}, ThumbnailMap)
143     Если (ThumbnailMap.Contains(ObjectName))
145       Объявляет — FObjectThumbnail Thumbnail = ThumbnailMap[ObjectName];
147       Если (Thumbnail.GetImageWidth() != 0 && Thumbnail.GetImageHeight() != 0)
149         Вызывает ThumbnailTools::CacheThumbnail(NewSystem->GetFullName(), &Thumbnail, NewSystem->GetOutermost())
154 Иначе
154   Если (EmittersToAddToNewSystem.Num() > 0)
156     Записывает в NewSystem значение NewObject<UNiagaraSystem>(InParent, Class, Name, Flags | RF_Transactional)
157     Вызывает InitializeSystem(NewSystem, true)
159     Перебор — for (FVersionedNiagaraEmitter& EmitterToAddToNewSystem : EmittersToAddToNewSystem)
161       Вызывает FNiagaraEditorUtilities::AddEmitterToSystem(*NewSystem, *EmitterToAddToNewSystem.Emitter, EmitterToAddToNewSystem.Version)
164   Иначе
166     Записывает в NewSystem значение NewObject<UNiagaraSystem>(InParent, Class, Name, Flags | RF_Transactional)
167     Вызывает InitializeSystem(NewSystem, true)
170 Вызывает TryAssignDefaultEffectType(NewSystem)
172 Вызывает NewSystem->RequestCompile(false)
174 Вызывает FNiagaraEditorModule::Get().GetRecentsManager()->SystemUsed(*NewSystem)
175 Возвращает NewSystem
```

<a id="sym-386873"></a>

## UNiagaraSystemFactoryNew::InitializeSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 178 · function

```
void UNiagaraSystemFactoryNew::InitializeSystem(UNiagaraSystem * System,bool bCreateDefaultNodes)
```

AST · строки 178–211

```
180 Объявляет — UNiagaraScript* SystemSpawnScript = System->GetSystemSpawnScript();
181 Объявляет — UNiagaraScript* SystemUpdateScript = System->GetSystemUpdateScript();
183 Объявляет — UNiagaraScriptSource* SystemScriptSource = NewObject<UNiagaraScriptSource>(SystemSpawnScript, "SystemScriptSource", RF_Transactional);
185 Если (SystemScriptSource)
187   Записывает в SystemScriptSource->NodeGraph значение NewObject<UNiagaraGraph>(SystemScriptSource, "SystemScriptGraph", RF_Transactional)
190 Вызывает SystemSpawnScript->SetLatestSource(SystemScriptSource)
191 Вызывает SystemUpdateScript->SetLatestSource(SystemScriptSource)
193 Если (bCreateDefaultNodes)
195   Объявляет — FSoftObjectPath SystemUpdateScriptRef = GetDefault<UNiagaraEditorSettings>()->RequiredSystemUpdateScript;
196   Объявляет — UNiagaraScript* Script = Cast<UNiagaraScript>(SystemUpdateScriptRef.TryLoad());
198   Объявляет — FAssetData ModuleScriptAsset(Script);
199   Если (SystemScriptSource && ModuleScriptAsset.IsValid())
201     Объявляет — UNiagaraNodeOutput* SpawnOutputNode = FNiagaraStackGraphUtilities::ResetGraphForOutput(*SystemScriptSource->NodeGraph, ENiagaraScriptUsage::SystemSpawnScript, SystemSpawnScript->GetUsageId());
202     Объявляет — UNiagaraNodeOutput* UpdateOutputNode = FNiagaraStackGraphUtilities::ResetGraphForOutput(*SystemScriptSource->NodeGraph, ENiagaraScriptUsage::SystemUpdateScript, SystemUpdateScript->GetUsageId());
204     Если (UpdateOutputNode)
206       Вызывает FNiagaraStackGraphUtilities::AddScriptModuleToStack(ModuleScriptAsset, *UpdateOutputNode)
208     Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*SystemScriptSource->NodeGraph)
```

<a id="sym-386874"></a>

## UNiagaraSystemFactoryNew::TryAssignDefaultEffectType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 213 · function

```
void UNiagaraSystemFactoryNew::TryAssignDefaultEffectType(UNiagaraSystem * System)
```

AST · строки 213–223

```
215 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
216 Вызывает check(Settings)
218 Если (System->GetEffectType() == nullptr && Settings->GetDefaultEffectType())
220   Объявляет — UNiagaraEffectType* DefaultEffectType = Settings->GetDefaultEffectType();
221   Вызывает System->SetEffectType(DefaultEffectType)
```

<a id="sym-386875"></a>

## UNiagaraSystemFactoryNew::OnAssetsActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 225 · function

```
void UNiagaraSystemFactoryNew::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 225–242

```
227 Если (AssetData.Num() == 1)
229   Объявляет — const FAssetData& FirstAssetData = AssetData[0];
230   Если (FirstAssetData.GetClass() == UNiagaraSystem::StaticClass())
232     Записывает в SystemToCopy значение Cast<UNiagaraSystem>(FirstAssetData.GetAsset())
234   Иначе
234     Если (FirstAssetData.GetClass() == UNiagaraEmitter::StaticClass())
236       Объявляет — UNiagaraEmitter* EmitterAsset = Cast<UNiagaraEmitter>(FirstAssetData.GetAsset());
237       Объявляет — FVersionedNiagaraEmitter VersionedNiagaraEmitter(EmitterAsset, EmitterAsset->GetExposedVersion().VersionGuid);
239       Вызывает EmittersToAddToNewSystem.Add(VersionedNiagaraEmitter)
```

<a id="sym-386876"></a>

## UNiagaraSystemFactoryNew::OnAdditionalShouldFilterAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 244 · function

```
bool UNiagaraSystemFactoryNew::OnAdditionalShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 244–258

```
246 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
247 Если (Settings->IsAllowedAssetInNiagaraAssetBrowser(AssetData) == false)
249   Возвращает true
252 Если (Settings->IsAllowedAssetByClassUsage(AssetData) == false)
254   Возвращает true
257 Возвращает false
```

<a id="sym-386877"></a>

## UNiagaraSystemFactoryNew::OnExtendAddFilterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 260 · function

```
void UNiagaraSystemFactoryNew::OnExtendAddFilterMenu(UToolMenu * ToolMenu) const
```

AST · строки 260–275

```
262 Перебор — for (FToolMenuSection& Section : ToolMenu->Sections)
264   Вызывает Section.Blocks.RemoveAll([](FToolMenuEntry& ToolMenuEntry) { return ToolMenuEntry.Name == FName("Common"); })
270 Объявляет — TArray<FName> SectionsToKeep { FName("FilterBarAdvanced"), FName("FilterBarResetFilters"), FName("FX Filters"), FName("AssetFilterBarFilterAdvancedAsset"), FName("Niagara Filters"), FName("Niagara Tags") };
271 Вызывает ToolMenu->Sections.RemoveAll([&SectionsToKeep](FToolMenuSection& ToolMenuSection) { return SectionsToKeep.Contains(ToolMenuSection.Name) == false; })
```

<a id="sym-386878"></a>

## UNiagaraSystemFactoryNew::OnExtendAddFilterMenu::__anon7c3563a30102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 265 · function

```
UNiagaraSystemFactoryNew::OnExtendAddFilterMenu::__anon7c3563a30102(FToolMenuEntry& ToolMenuEntry)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — []
266 Возвращает ToolMenuEntry.Name == FName("Common")
```

<a id="sym-386879"></a>

## UNiagaraSystemFactoryNew::OnExtendAddFilterMenu::__anon7c3563a30202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 272 · function

```
UNiagaraSystemFactoryNew::OnExtendAddFilterMenu::__anon7c3563a30202(FToolMenuSection& ToolMenuSection)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&SectionsToKeep]
273 Возвращает SectionsToKeep.Contains(ToolMenuSection.Name) == false
```

<a id="sym-386880"></a>

## UNiagaraSystemFactoryNew::OnGetExtraFrontendFilters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemFactoryNew.cpp, строка 277 · function

```
TArray<TSharedRef<FFrontendFilter>> UNiagaraSystemFactoryNew::OnGetExtraFrontendFilters() const
```

AST · строки 277–290

```
279 Объявляет — TArray<TSharedRef<FFrontendFilter>> Result;
281 Объявляет — TSharedRef<FFrontendFilterCategory> NiagaraAdditionalFiltersCategory = MakeShared<FFrontendFilterCategory>(LOCTEXT("NiagaraPropertyFilterCategoryLabel", "Niagara Filters"), LOCTEXT("NiagaraAdditionalFiltersTooltip", "Additional filters for filtering Niagara assets"));
283 Вызывает Result.Add(MakeShared<FFrontendFilter_NiagaraEmitterInheritance>(true, NiagaraAdditionalFiltersCategory))
284 Вызывает Result.Add(MakeShared<FFrontendFilter_NiagaraEmitterInheritance>(false, NiagaraAdditionalFiltersCategory))
286 Вызывает Result.Add(MakeShared<FFrontendFilter_NiagaraSystemEffectType>(true, NiagaraAdditionalFiltersCategory))
287 Вызывает Result.Add(MakeShared<FFrontendFilter_NiagaraSystemEffectType>(false, NiagaraAdditionalFiltersCategory))
289 Возвращает Result
```

<a id="sym-386881"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::FSystemStateScriptResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 17 · function

```
FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::FSystemStateScriptResolver(const UNiagaraSystem * NiagaraSystem,UNiagaraNodeFunctionCall * SystemStateFunctionCall)
```

AST · строки 17–70

```
19 Объявляет — FCompileConstantResolver ConstantResolver = FCompileConstantResolver(NiagaraSystem, ENiagaraScriptUsage::SystemUpdateScript);
22 Объявляет — UNiagaraScript* SystemScript = const_cast<UNiagaraScript*>(NiagaraSystem->GetSystemUpdateScript());
26 Объявляет — const FName NAME_LoopBehavior("Loop Behavior");
27 Объявляет — const FName NAME_UseLoopDelay("UseLoopDelay");
28 Объявляет — const FName NAME_InactiveReponse("Inactive Response");
30 Объявляет — TArray<UNiagaraNodeStaticSwitch*> StaticSwitches;
31 Объявляет — UNiagaraGraph* NiagaraGraph = SystemStateFunctionCall->GetCalledGraph();
32 Вызывает NiagaraGraph->GetNodesOfClass<UNiagaraNodeStaticSwitch>(StaticSwitches)
34 Объявляет — auto FindStaticSwitch = [&StaticSwitches](FName SwitchName) -> UNiagaraNodeStaticSwitch* { for (UNiagaraNodeStaticSwitch* Switch : StaticSwitches) { if (Switch->InputParameterName == SwitchName) { return Switch; } } return nullptr; };
47 Записывает в WeakInactiveResponseSwitch значение FindStaticSwitch(NAME_InactiveReponse)
48 Записывает в WeakLoopBehaviorSwitch значение FindStaticSwitch(NAME_LoopBehavior)
49 Записывает в WeakUseLoopDelaySwitch значение FindStaticSwitch(NAME_UseLoopDelay)
54 Объявляет — const FNiagaraVariableBase DelayFirstLoopOnly(FNiagaraTypeDefinition::GetBoolDef(), FName("Module.Delay First Loop Only"));
55 Объявляет — const FNiagaraVariableBase LoopCount(FNiagaraTypeDefinition::GetIntDef(), FName("Module.Loop Count"));
56 Объявляет — const FNiagaraVariableBase LoopDelay(FNiagaraTypeDefinition::GetFloatDef(), FName("Module.Loop Delay"));
57 Объявляет — const FNiagaraVariableBase LoopDuration(FNiagaraTypeDefinition::GetFloatDef(), FName("Module.Loop Duration"));
58 Объявляет — const FNiagaraVariableBase RecalculateDurationEachLoop(FNiagaraTypeDefinition::GetBoolDef(), FName("Module.Recalculate Duration Each Loop"));
60 Объявляет — TArray<UNiagaraScript*> DependentScripts;
61 Объявляет — FString OwningEmitterName;
62 Объявляет — FText ErrorMessage;
64 Вызывает DelayFirstLoopOnlyInputBinder.TryBind(SystemScript, DependentScripts, ConstantResolver, OwningEmitterName, SystemStateFunctionCall, DelayFirstLoopOnly.GetName(), DelayFirstLoopOnly.GetType(), false, ErrorMessage)
65 Вызывает LoopCountInputBinder.TryBind(SystemScript, DependentScripts, ConstantResolver, OwningEmitterName, SystemStateFunctionCall, LoopCount.GetName(), LoopCount.GetType(), false, ErrorMessage)
66 Вызывает LoopDelayInputBinder.TryBind(SystemScript, DependentScripts, ConstantResolver, OwningEmitterName, SystemStateFunctionCall, LoopDelay.GetName(), LoopDelay.GetType(), false, ErrorMessage)
67 Вызывает LoopDurationInputBinder.TryBind(SystemScript, DependentScripts, ConstantResolver, OwningEmitterName, SystemStateFunctionCall, LoopDuration.GetName(), LoopDuration.GetType(), false, ErrorMessage)
68 Вызывает RecalculateDurationEachLoopInputBinder.TryBind(SystemScript, DependentScripts, ConstantResolver, OwningEmitterName, SystemStateFunctionCall, RecalculateDurationEachLoop.GetName(), RecalculateDurationEachLoop.GetType(), false, ErrorMessage)
```

<a id="sym-386882"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::FSystemStateScriptResolver::__anon43f805ae0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 36 · function

```
UNiagaraNodeStaticSwitch * FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::FSystemStateScriptResolver::__anon43f805ae0102(FName SwitchName)
```

Лямбда AST · строки 36–45

```
35 Захват лямбды — [&StaticSwitches]
37 Перебор — for (UNiagaraNodeStaticSwitch* Switch : StaticSwitches)
39   Если (Switch->InputParameterName == SwitchName)
41     Возвращает Switch
44 Возвращает nullptr
```

<a id="sym-386883"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 72 · function

```
bool FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::IsValid() const
```

AST · строки 72–75

```
74 Возвращает WeakInactiveResponseSwitch.IsValid() && WeakLoopBehaviorSwitch.IsValid() && WeakUseLoopDelaySwitch.IsValid()
```

<a id="sym-386884"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 77 · function

```
void FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveData(FNiagaraSystemStateData & SystemStateData) const
```

AST · строки 77–99

```
80 Записывает в SystemStateData.bRunUpdateScript значение true
82 Если (!ResolveInactiveReponse(SystemStateData))
84   Завершает вызов без значения
87 Если (!ResolveLoopBehavior(SystemStateData))
89   Завершает вызов без значения
92 Если (!ResolveLoopDelay(SystemStateData))
94   Завершает вызов без значения
98 Записывает в SystemStateData.bRunUpdateScript значение false
```

<a id="sym-386885"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveInactiveReponse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 102 · function

```
bool FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveInactiveReponse(FNiagaraSystemStateData & SystemStateData) const
```

AST · строки 102–115

```
104 Если (const UNiagaraNodeStaticSwitch* InactiveResponseSwitch = WeakInactiveResponseSwitch.Get())
106   Объявляет — TOptional<int> Value = InactiveResponseSwitch->GetSwitchValue();
107   Если (!Value.IsSet())
109     Возвращает false
111   Записывает в SystemStateData.InactiveResponse значение ENiagaraSystemInactiveResponse(Value.GetValue())
112   Возвращает SystemStateData.InactiveResponse == ENiagaraSystemInactiveResponse::Complete || SystemStateData.InactiveResponse == ENiagaraSystemInactiveResponse::Kill
114 Возвращает false
```

<a id="sym-386886"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveLoopBehavior

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 117 · function

```
bool FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveLoopBehavior(FNiagaraSystemStateData & SystemStateData) const
```

AST · строки 117–166

```
121 Объявляет — const UNiagaraNodeStaticSwitch* LoopBehaviorSwitch = WeakLoopBehaviorSwitch.Get();
122 Объявляет — TOptional<int> LoopBehaviorValue = LoopBehaviorSwitch ? TOptional<int>(LoopBehaviorSwitch->GetSwitchValue()) : TOptional<int>();
123 Выбор ветви — switch (LoopBehaviorValue.Get(-1))
125   Ветка 0
125     Записывает в SystemStateData.LoopBehavior значение ENiagaraLoopBehavior::Infinite
125     Выходит из ближайшего цикла или switch — break;
126   Ветка 1
126     Записывает в SystemStateData.LoopBehavior значение ENiagaraLoopBehavior::Once
126     Выходит из ближайшего цикла или switch — break;
127   Ветка 2
127     Записывает в SystemStateData.LoopBehavior значение ENiagaraLoopBehavior::Multiple
127     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Возвращает false
136 Объявляет — TOptional<float> LoopDurationValue = LoopDurationInputBinder.IsValid() ? TOptional<float>(LoopDurationInputBinder.GetValue<float>()) : TOptional<float>();
137 Если (!LoopDurationValue.IsSet())
139   Возвращает false
141 Записывает в SystemStateData.LoopDuration значение FNiagaraDistributionRangeFloat(LoopDurationValue.GetValue())
145 Если (SystemStateData.LoopBehavior == ENiagaraLoopBehavior::Multiple)
147   Объявляет — TOptional<int> LoopCountValue = LoopCountInputBinder.IsValid() ? TOptional<int>(LoopCountInputBinder.GetValue<int>()) : TOptional<int>();
148   Если (!LoopCountValue.IsSet())
150     Возвращает false
152   Записывает в SystemStateData.LoopCount значение LoopCountValue.GetValue()
156 Если (SystemStateData.LoopBehavior != ENiagaraLoopBehavior::Once)
158   Объявляет — TOptional<int> RecalculateDurationEachLoopValue = RecalculateDurationEachLoopInputBinder.IsValid() ? TOptional<int>(RecalculateDurationEachLoopInputBinder.GetValue<int>()) : TOptional<int>();
159   Если (!RecalculateDurationEachLoopValue.IsSet())
161     Возвращает false
163   Записывает в SystemStateData.bRecalculateDurationEachLoop значение RecalculateDurationEachLoopValue.GetValue() != 0
165 Возвращает true
```

<a id="sym-386887"></a>

## FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveLoopDelay

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 168 · function

```
bool FNiagaraSystemStateDataResolver::FSystemStateScriptResolver::ResolveLoopDelay(FNiagaraSystemStateData & SystemStateData) const
```

AST · строки 168–205

```
172 Объявляет — const UNiagaraNodeStaticSwitch* UseLoopDelaySwitch = WeakUseLoopDelaySwitch.Get();
173 Объявляет — TOptional<int> UseLoopDelayValue = UseLoopDelaySwitch ? TOptional<int>(UseLoopDelaySwitch->GetSwitchValue()) : TOptional<int>();
174 Если (!UseLoopDelayValue.IsSet())
176   Возвращает false
178 Записывает в SystemStateData.bLoopDelayEnabled значение UseLoopDelayValue.GetValue() != 0
179 Если (!SystemStateData.bLoopDelayEnabled)
181   Возвращает true
187 Объявляет — TOptional<int> DelayFirstLoopOnlyValue = DelayFirstLoopOnlyInputBinder.IsValid() ? TOptional<int>(DelayFirstLoopOnlyInputBinder.GetValue<int>()) : TOptional<int>();
188 Если (!DelayFirstLoopOnlyValue.IsSet())
190   Возвращает false
192 Записывает в SystemStateData.bDelayFirstLoopOnly значение DelayFirstLoopOnlyValue.GetValue() != 0
197 Объявляет — TOptional<float> LoopDelayValue = LoopDelayInputBinder.IsValid() ? TOptional<float>(LoopDelayInputBinder.GetValue<float>()) : TOptional<float>();
198 Если (!LoopDelayValue.IsSet())
200   Возвращает false
202 Записывает в SystemStateData.LoopDelay значение FNiagaraDistributionRangeFloat(LoopDelayValue.GetValue())
204 Возвращает true
```

<a id="sym-386888"></a>

## FNiagaraSystemStateDataResolver::TryResolve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 227 · function

```
TOptional<FNiagaraSystemStateData> FNiagaraSystemStateDataResolver::TryResolve(const UNiagaraSystem & NiagaraSystem)
```

AST · строки 227–297

```
231 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem.GetEmitterHandles())
233   Если ( EmitterHandle.GetIsEnabled() && EmitterHandle.GetEmitterMode() != ENiagaraEmitterMode::Stateless )
235     Возвращает TOptional<FNiagaraSystemStateData>()
240 Объявляет — const UNiagaraScript* Script = NiagaraSystem.GetSystemSpawnScript();
241 Объявляет — const UNiagaraScriptSource* ScriptSource = Script ? Cast<UNiagaraScriptSource>(Script->GetLatestSource()) : nullptr;
242 Если (!ScriptSource || !ScriptSource->NodeGraph)
244   Возвращает TOptional<FNiagaraSystemStateData>()
248 Объявляет — FNiagaraSystemStateData SystemStateData;
249 Если (UNiagaraNodeOutput* UpdateScriptOutput = ScriptSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::SystemUpdateScript, FGuid()))
251   Объявляет — TArray<UNiagaraNodeFunctionCall*> ModuleNodes;
252   Вызывает FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*UpdateScriptOutput, ModuleNodes)
253   Вызывает ModuleNodes.RemoveAll([](UNiagaraNodeFunctionCall* Node) { return !Node || !Node->IsNodeEnabled(); })
255   Объявляет — const TCHAR* SystemStateName = TEXT("/Niagara/Modules/System/SystemState.SystemState");
256   Если (ModuleNodes.Num() == 0)
258     Записывает в SystemStateData.bRunUpdateScript значение false
260   Иначе
260     Если (ModuleNodes.Num() == 1 && ModuleNodes[0]->FunctionScript->GetPathName() == SystemStateName)
262       Если (GbAllowSystemStateResolve)
264         Объявляет — UNiagaraNodeFunctionCall* SystemStateFunctionCall = ModuleNodes[0];
266         Объявляет — TSharedRef<FSystemStateScriptResolver> ScriptResolver = MakeShared<FSystemStateScriptResolver>(&NiagaraSystem, SystemStateFunctionCall);
267         Если (ScriptResolver->IsValid())
271           Объявляет — FNiagaraParameterMapHistoryBuilder History;
272           Вызывает SystemStateFunctionCall->BuildParameterMapHistory(History)
274           Записывает в SystemStateData.ScriptResolver значение ScriptResolver
275           Вызывает ScriptResolver->ResolveData(SystemStateData)
277           Записывает в SystemStateData.bRunUpdateScript значение false
284 Если (SystemStateData.bRunUpdateScript == false)
286   Если (UNiagaraNodeOutput* SpawnScriptOutput = ScriptSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::SystemSpawnScript, FGuid()))
288     Объявляет — TArray<UNiagaraNodeFunctionCall*> ModuleNodes;
289     Вызывает FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*SpawnScriptOutput, ModuleNodes)
290     Вызывает ModuleNodes.RemoveAll([](UNiagaraNodeFunctionCall* Node) { return !Node || !Node->IsNodeEnabled(); })
292     Записывает в SystemStateData.bRunSpawnScript значение ModuleNodes.Num() != 0
296 Возвращает SystemStateData
```

<a id="sym-386889"></a>

## FNiagaraSystemStateDataResolver::TryResolve::__anon43f805ae0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 253 · function

```
FNiagaraSystemStateDataResolver::TryResolve::__anon43f805ae0202(UNiagaraNodeFunctionCall* Node)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает !Node || !Node->IsNodeEnabled()
```

<a id="sym-386890"></a>

## FNiagaraSystemStateDataResolver::TryResolve::__anon43f805ae0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.cpp, строка 290 · function

```
FNiagaraSystemStateDataResolver::TryResolve::__anon43f805ae0302(UNiagaraNodeFunctionCall* Node)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает !Node || !Node->IsNodeEnabled()
```

<a id="sym-386891"></a>

## FNiagaraSystemStateDataResolver::TryResolve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraSystemStateDataResolver.h, строка 8 · prototype

```
TOptional<FNiagaraSystemStateData> FNiagaraSystemStateDataResolver::TryResolve(const UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0387.md#sym-386888)

<a id="sym-386892"></a>

## UNiagaraThumbnailRendererBase::CanVisualizeAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.cpp, строка 11 · function

```
bool UNiagaraThumbnailRendererBase::CanVisualizeAsset(UObject * Object)
```

AST · строки 11–14

```
13 Возвращает GetThumbnailTextureFromObject(Object) != nullptr
```

<a id="sym-386893"></a>

## UNiagaraThumbnailRendererBase::GetThumbnailSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.cpp, строка 16 · function

```
void UNiagaraThumbnailRendererBase::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 16–19

```
18 Вызывает Super::GetThumbnailSize(GetThumbnailTextureFromObject(Object), Zoom, OutWidth, OutHeight)
```

<a id="sym-386894"></a>

## UNiagaraThumbnailRendererBase::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.cpp, строка 21 · function

```
void UNiagaraThumbnailRendererBase::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 21–24

```
23 Вызывает Super::Draw(GetThumbnailTextureFromObject(Object), X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-386895"></a>

## UNiagaraEmitterThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.cpp, строка 26 · function

```
UTexture2D * UNiagaraEmitterThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

AST · строки 26–36

```
28 Объявляет — UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(Object);
29 Если (Emitter && Emitter->ThumbnailImage)
32   Вызывает Emitter->ThumbnailImage->BlockOnAnyAsyncBuild()
33   Возвращает Emitter->ThumbnailImage
35 Возвращает nullptr
```

<a id="sym-386896"></a>

## UNiagaraSystemThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.cpp, строка 38 · function

```
UTexture2D * UNiagaraSystemThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

AST · строки 38–48

```
40 Объявляет — UNiagaraSystem* System = Cast<UNiagaraSystem>(Object);
41 Если (System && System->ThumbnailImage)
44   Вызывает System->ThumbnailImage->BlockOnAnyAsyncBuild()
45   Возвращает System->ThumbnailImage
47 Возвращает nullptr
```

<a id="sym-386897"></a>

## UNiagaraThumbnailRendererBase::CanVisualizeAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 17 · prototype

```
bool UNiagaraThumbnailRendererBase::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0387.md#sym-386892)

Комментарий исходника

```
UThumbnailRenderer interface.
```

<a id="sym-386898"></a>

## UNiagaraThumbnailRendererBase::GetThumbnailSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 18 · prototype

```
void UNiagaraThumbnailRendererBase::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386893)

<a id="sym-386899"></a>

## UNiagaraThumbnailRendererBase::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 19 · prototype

```
void UNiagaraThumbnailRendererBase::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0387.md#sym-386894)

<a id="sym-386900"></a>

## UNiagaraThumbnailRendererBase::GetThumbnailTextureFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 22 · function

```
UTexture2D * UNiagaraThumbnailRendererBase::GetThumbnailTextureFromObject(UObject * Object) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-386901"></a>

## UNiagaraEmitterThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 31 · prototype

```
UTexture2D * UNiagaraEmitterThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386895)

<a id="sym-386902"></a>

## UNiagaraSystemThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraThumbnailRenderer.h, строка 40 · prototype

```
UTexture2D * UNiagaraSystemThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386896)

<a id="sym-386903"></a>

## FNiagaraTraversalStateContext::PushGraphInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 14 · function

```
void FNiagaraTraversalStateContext::PushGraphInternal(const FNiagaraCompilationNode * CallingNode,const FNiagaraCompilationGraph * Graph,const FNiagaraFixedConstantResolver & ConstantResolver)
```

AST · строки 14–189

```
16 Если (!Graph)
18   Завершает вызов без значения
22 Перебор — for (const TUniquePtr<FNiagaraCompilationNode>& Node : Graph->Nodes)
24   Если (const FNiagaraCompilationNodeStaticSwitch* StaticSwitchNode = Node->AsType<FNiagaraCompilationNodeStaticSwitch>())
26     Объявляет — int32 SwitchValue = 0;
27     Объявляет — bool IsValueSet = false;
29     Если (StaticSwitchNode->bSetByCompiler || StaticSwitchNode->bSetByPin)
31       Объявляет — const FNiagaraVariable* Found = FNiagaraConstants::FindStaticSwitchConstant(StaticSwitchNode->SwitchConstant);
32       Объявляет — FNiagaraVariable Constant = Found ? *Found : FNiagaraVariable();
33       Если (Found && ConstantResolver.ResolveConstant(Constant))
35         Если (StaticSwitchNode->SwitchType == ENiagaraStaticSwitchType::Bool)
37           Записывает в SwitchValue значение Constant.GetValue<bool>()
38           Записывает в IsValueSet значение true
40         Иначе
40           Если (StaticSwitchNode->SwitchType == ENiagaraStaticSwitchType::Integer || StaticSwitchNode->SwitchType == ENiagaraStaticSwitchType::Enum)
43             Записывает в SwitchValue значение Constant.GetValue<int32>()
44             Записывает в IsValueSet значение true
48     Иначе
48       Если (!StaticSwitchNode->bSetByCompiler && CallingNode)
50         Перебор — for (const FNiagaraCompilationInputPin& InputPin : CallingNode->InputPins)
52           Если (InputPin.PinName.IsEqual(StaticSwitchNode->InputParameterName) && InputPin.Variable.GetType() == StaticSwitchNode->InputType)
54             Если (FNiagaraCompilationNodeStaticSwitch::ResolveConstantValue(InputPin, SwitchValue))
56               Записывает в IsValueSet значение true
62     Если (IsValueSet)
64       Объявляет — const FGuid SwitchNodeHash = FGuid::Combine(TraversalStack.Top().FullStackHash, StaticSwitchNode->NodeGuid);
65       Если (ensure(!StaticSwitchValueMap.Contains(SwitchNodeHash)))
67         Вызывает StaticSwitchValueMap.Add(SwitchNodeHash, SwitchValue)
70     Иначе
74       Вызывает ensure(StaticSwitchNode->bSetByPin)
77   Иначе
77     Если (const FNiagaraCompilationNodeFunctionCall* InnerFunctionNode = Node->AsType<FNiagaraCompilationNodeFunctionCall>())
79       Объявляет — const FGuid InnerFunctionNodeHash = FGuid::Combine(TraversalStack.Top().FullStackHash, InnerFunctionNode->NodeGuid);
83       Объявляет — ENiagaraFunctionDebugState CachedDebugState = (CallingNode && InnerFunctionNode->bInheritDebugState) ? ConstantResolver.GetDebugState() : InnerFunctionNode->DebugState;
87       Если (!FunctionDebugStateMap.Contains(InnerFunctionNodeHash))
89         Вызывает FunctionDebugStateMap.Add(InnerFunctionNodeHash, CachedDebugState)
91       Иначе
93         Вызывает UE_LOGFMT(LogNiagaraEditor, Warning, "FNiagaraTraversalStateContext::PushGraphInternal() generated a non-unique InnerFunctionNodeHash.\n" \ "\t[SourceScript] {SourceScript}\n" \ "\t[CurrentHash] {CurrentHash}\n" \ "\t[ExistingDebugState] {ExistingDebugState}\n" \ "\t[NewDebugState] {NewDebugState}\n" \ "\t[InnerFunctionNode] {InnerFunctionNodeName} - {InnerFunctionNodeScriptName}", ("SourceScript", Graph->SourceScriptFullName), ("CurrentHash", InnerFunctionNodeHash.ToString(EGuidFormats::DigitsWithHyphens)), ("ExistingDebugState", static_cast<int32>(FunctionDebugStateMap[InnerFunctionNodeHash])), ("NewDebugState", static_cast<int32>(CachedDebugState)), ("InnerFunctionNodeName", InnerFunctionNode->FunctionName), ("InnerFunctionNodeScriptName", InnerFunctionNode->FunctionScriptName) )
107         Вызывает UE_LOGF(LogNiagaraEditor, Warning, "FNiagaraTraversalStateContext - Stack")
108         Цикл — for (int32 StackIt = TraversalStack.Num() - 1; StackIt >= 0; --StackIt)
110           Объявляет — FString StackMessage = FString::Printf(TEXT("[%d] - %s, %s"), StackIt, *TraversalStack[StackIt].NodeGuid.ToString(EGuidFormats::DigitsWithHyphens), *TraversalStack[StackIt].FullStackHash.ToString(EGuidFormats::DigitsWithHyphens));
115           Ветка препроцессора — #if WITH_NIAGARA_TRAVERSAL_FRIENDLY_NAME
116             Вызывает StackMessage.Append(TEXT(", "))
117             Вызывает StackMessage.Append(TraversalStack[StackIt].FriendlyName)
119           Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls", *StackMessage)
123       Если (CallingNode)
125         Перебор — for (const FNiagaraCompilationNodeFunctionCall::FTaggedVariable& TaggedVariable : InnerFunctionNode->PropagatedStaticSwitchParameters)
127           Объявляет — const FNiagaraCompilationInputPin* ValuePin = InnerFunctionNode->InputPins.FindByPredicate([&TaggedVariable](const FNiagaraCompilationInputPin& InputPin) -> bool { return InputPin.PinName == TaggedVariable.Key.GetName(); });
132           Если (ValuePin)
134             Объявляет — const FNiagaraCompilationInputPin* CallerInputPin = CallingNode->InputPins.FindByPredicate([&TaggedVariable](const FNiagaraCompilationInputPin& InputPin) -> bool { return InputPin.PinName == TaggedVariable.Value; });
139             Если (CallerInputPin)
141               Объявляет — const FFunctionDefaultValueMapKey DefaultValueKey = MakeTuple(InnerFunctionNodeHash, ValuePin->PinName);
143               Объявляет — const FString* ExistingDefaultValue = FunctionDefaultValueMap.Find(DefaultValueKey);
144               Если (ensure(!ExistingDefaultValue))
146                 Вызывает FunctionDefaultValueMap.Add(DefaultValueKey, CallerInputPin->DefaultValue)
148               Иначе
151                 Вызывает UE_LOGFMT(LogNiagaraEditor, Warning, "FNiagaraTraversalStateContext::PushGraphInternal() generated a non-unique function call.\n" \ "\t[SourceScript] {SourceScript}\n" \ "\t[ExistingDefaultValue] {ExistingDefaultValue}\n" \ "\t[NewDefaultValue] {NewDefaultValue}\n" \ "\t[ValuePin->PinName] {PinName}\n" \ "\t[TaggedVariable] {TaggedVariableName} - {TaggedVariableValue}\n" \ "\t[InnerFunctionNode] {FunctionName} - {FunctionScriptName}", ("SourceScript", Graph->SourceScriptFullName), ("ExistingDefaultValue", ExistingDefaultValue ? *ExistingDefaultValue : TEXT("<null>")), ("NewDefaultValue", CallerInputPin->DefaultValue), ("PinName", ValuePin->PinName.ToString()), ("TaggedVariableName", TaggedVariable.Key.GetName().ToString()), ("TaggedVariableValue", TaggedVariable.Value.ToString()), ("FunctionName", InnerFunctionNode->FunctionName), ("FunctionScriptName", InnerFunctionNode->FunctionScriptName) )
168                 Вызывает UE_LOGF(LogNiagaraEditor, Warning, "FNiagaraTraversalStateContext - Stack")
169                 Цикл — for (int32 StackIt = TraversalStack.Num() - 1; StackIt >= 0; --StackIt)
171                   Объявляет — FString StackMessage = FString::Printf(TEXT("[%d] - %s, %s"), StackIt, *TraversalStack[StackIt].NodeGuid.ToString(EGuidFormats::DigitsWithHyphens), *TraversalStack[StackIt].FullStackHash.ToString(EGuidFormats::DigitsWithHyphens));
176                   Ветка препроцессора — #if WITH_NIAGARA_TRAVERSAL_FRIENDLY_NAME
177                     Вызывает StackMessage.Append(TEXT(", "))
178                     Вызывает StackMessage.Append(TraversalStack[StackIt].FriendlyName)
180                   Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls", *StackMessage)
```

<a id="sym-386904"></a>

## FNiagaraTraversalStateContext::PushGraphInternal::__anon2eb58ed60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 128 · function

```
bool FNiagaraTraversalStateContext::PushGraphInternal::__anon2eb58ed60102(const FNiagaraCompilationInputPin& InputPin)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [&TaggedVariable]
129 Возвращает InputPin.PinName == TaggedVariable.Key.GetName()
```

<a id="sym-386905"></a>

## FNiagaraTraversalStateContext::PushGraphInternal::__anon2eb58ed60202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 135 · function

```
bool FNiagaraTraversalStateContext::PushGraphInternal::__anon2eb58ed60202(const FNiagaraCompilationInputPin& InputPin)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&TaggedVariable]
136 Возвращает InputPin.PinName == TaggedVariable.Value
```

<a id="sym-386906"></a>

## FNiagaraTraversalStateContext::BeginContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 191 · function

```
void FNiagaraTraversalStateContext::BeginContext(const FNiagaraCompilationGraph * ParentGraph,const FNiagaraFixedConstantResolver & ConstantResolver)
```

AST · строки 191–202

```
193 Если (ParentGraph)
195   Объявляет — FNiagaraTraversalStackEntry& StackTop = TraversalStack.AddDefaulted_GetRef();
196   Ветка препроцессора — #if WITH_NIAGARA_TRAVERSAL_FRIENDLY_NAME
197     Записывает в StackTop.FriendlyName значение TEXT("Root")
200   Вызывает PushGraphInternal(nullptr, ParentGraph, ConstantResolver)
```

<a id="sym-386907"></a>

## FNiagaraTraversalStateContext::PushFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 204 · function

```
void FNiagaraTraversalStateContext::PushFunction(const FNiagaraCompilationNodeFunctionCall * FunctionCall,const FNiagaraFixedConstantResolver & ConstantResolver)
```

AST · строки 204–230

```
206 Объявляет — TOptional<FGuid> CurrentStackHash;
207 Если (!TraversalStack.IsEmpty())
209   Записывает в CurrentStackHash значение TraversalStack.Top().FullStackHash
212 Объявляет — FNiagaraTraversalStackEntry& StackTop = TraversalStack.AddDefaulted_GetRef();
213 Ветка препроцессора — #if WITH_NIAGARA_TRAVERSAL_FRIENDLY_NAME
214   Записывает в StackTop.FriendlyName значение FString::Printf(TEXT("FunctionName - %s | FullName - %s | FullTitle - %s | NodeType - %d"), *FunctionCall->FunctionName, *FunctionCall->FullName, *FunctionCall->FullTitle, (int32)FunctionCall->NodeType)
221 Записывает в StackTop.NodeGuid значение FunctionCall->NodeGuid
222 Записывает в StackTop.FullStackHash значение CurrentStackHash.IsSet() ? FGuid::Combine(*CurrentStackHash, StackTop.NodeGuid) : StackTop.NodeGuid
226 Если (FunctionCall->CalledGraph)
228   Вызывает PushGraphInternal(FunctionCall, FunctionCall->CalledGraph.Get(), ConstantResolver)
```

<a id="sym-386908"></a>

## FNiagaraTraversalStateContext::PushEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 232 · function

```
void FNiagaraTraversalStateContext::PushEmitter(const FNiagaraCompilationNodeEmitter * Emitter)
```

AST · строки 232–253

```
234 Объявляет — TOptional<FGuid> CurrentStackHash;
235 Если (!TraversalStack.IsEmpty())
237   Записывает в CurrentStackHash значение TraversalStack.Top().FullStackHash
240 Объявляет — FNiagaraTraversalStackEntry& StackTop = TraversalStack.AddDefaulted_GetRef();
241 Ветка препроцессора — #if WITH_NIAGARA_TRAVERSAL_FRIENDLY_NAME
242   Записывает в StackTop.FriendlyName значение FString::Printf(TEXT("EmitterName - %s | FullName - %s | FullTitle - %s | NodeType - %d"), *Emitter->EmitterUniqueName, *Emitter->FullName, *Emitter->FullTitle, (int32)Emitter->NodeType)
249 Записывает в StackTop.NodeGuid значение Emitter->NodeGuid
250 Записывает в StackTop.FullStackHash значение CurrentStackHash.IsSet() ? FGuid::Combine(*CurrentStackHash, StackTop.NodeGuid) : StackTop.NodeGuid
```

<a id="sym-386909"></a>

## FNiagaraTraversalStateContext::PopFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 255 · function

```
void FNiagaraTraversalStateContext::PopFunction(const FNiagaraCompilationNodeFunctionCall * FunctionCall)
```

AST · строки 255–259

```
257 Вызывает check(!TraversalStack.IsEmpty() && TraversalStack.Top().NodeGuid == FunctionCall->NodeGuid)
258 Вызывает TraversalStack.Pop()
```

<a id="sym-386910"></a>

## FNiagaraTraversalStateContext::PopEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 261 · function

```
void FNiagaraTraversalStateContext::PopEmitter(const FNiagaraCompilationNodeEmitter * Emitter)
```

AST · строки 261–265

```
263 Вызывает check(!TraversalStack.IsEmpty() && TraversalStack.Top().NodeGuid == Emitter->NodeGuid)
264 Вызывает TraversalStack.Pop()
```

<a id="sym-386911"></a>

## FNiagaraTraversalStateContext::GetStaticSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 267 · function

```
bool FNiagaraTraversalStateContext::GetStaticSwitchValue(const FGuid & NodeGuid,int32 & StaticSwitchValue) const
```

AST · строки 267–278

```
269 Если (!TraversalStack.IsEmpty())
271   Если (const int32* ValuePtr = StaticSwitchValueMap.Find(FGuid::Combine(TraversalStack.Top().FullStackHash, NodeGuid)))
273     Записывает в StaticSwitchValue значение *ValuePtr
274     Возвращает true
277 Возвращает false
```

<a id="sym-386912"></a>

## FNiagaraTraversalStateContext::GetFunctionDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 280 · function

```
bool FNiagaraTraversalStateContext::GetFunctionDefaultValue(const FGuid & NodeGuid,FName PinName,FString & FunctionDefaultValue) const
```

AST · строки 280–292

```
282 Если (!TraversalStack.IsEmpty())
284   Объявляет — const FGuid StackGuid = FGuid::Combine(TraversalStack.Top().FullStackHash, NodeGuid);
285   Если (const FString* ValuePtr = FunctionDefaultValueMap.Find(MakeTuple(StackGuid, PinName)))
287     Записывает в FunctionDefaultValue значение *ValuePtr
288     Возвращает true
291 Возвращает false
```

<a id="sym-386913"></a>

## FNiagaraTraversalStateContext::GetFunctionDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 294 · function

```
bool FNiagaraTraversalStateContext::GetFunctionDebugState(const FGuid & NodeGuid,ENiagaraFunctionDebugState & DebugState) const
```

AST · строки 294–306

```
296 Если (!TraversalStack.IsEmpty())
298   Объявляет — const FGuid NodeHash = FGuid::Combine(TraversalStack.Top().FullStackHash, NodeGuid);
299   Если (const ENiagaraFunctionDebugState* ValuePtr = FunctionDebugStateMap.Find(NodeHash))
301     Записывает в DebugState значение *ValuePtr
302     Возвращает true
305 Возвращает false
```

<a id="sym-386914"></a>

## FNiagaraTraversalStateContext::GetCurrentDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 308 · function

```
bool FNiagaraTraversalStateContext::GetCurrentDebugState(ENiagaraFunctionDebugState & DebugState) const
```

AST · строки 308–319

```
310 Если (!TraversalStack.IsEmpty())
312   Если (const ENiagaraFunctionDebugState* ValuePtr = FunctionDebugStateMap.Find(TraversalStack.Top().FullStackHash))
314     Записывает в DebugState значение *ValuePtr
315     Возвращает true
318 Возвращает false
```

<a id="sym-386915"></a>

## FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 321 · function

```
FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver()
```

AST · строки 321–326

```
323 Вызывает InitConstants()
324 Вызывает SetScriptUsage(ENiagaraScriptUsage::Function)
325 Вызывает SetDebugState(ENiagaraFunctionDebugState::NoDebug)
```

<a id="sym-386916"></a>

## FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 328 · function

```
FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver(const FTranslator * InTranslator,ENiagaraScriptUsage ScriptUsage,ENiagaraFunctionDebugState DebugState)
```

AST · строки 328–334

```
329 Инициализирует — : Translator(InTranslator)
331 Вызывает InitConstants()
332 Вызывает SetScriptUsage(ScriptUsage)
333 Вызывает SetDebugState(DebugState)
```

<a id="sym-386917"></a>

## FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 336 · function

```
FNiagaraFixedConstantResolver::FNiagaraFixedConstantResolver(const FCompileConstantResolver & SrcConstantResolver)
```

AST · строки 336–346

```
338 Вызывает InitConstants()
339 Вызывает SetScriptUsage(SrcConstantResolver.GetUsage())
340 Вызывает SetDebugState(SrcConstantResolver.CalculateDebugState())
342 Перебор — for (FNiagaraVariable& ResolvedConstant : ResolvedConstants)
344   Вызывает SrcConstantResolver.ResolveConstant(ResolvedConstant)
```

<a id="sym-386918"></a>

## FNiagaraFixedConstantResolver::InitConstants

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 348 · function

```
void FNiagaraFixedConstantResolver::InitConstants()
```

AST · строки 348–371

```
350 Объявляет — static const FName ConstantNames[(uint8)EResolvedConstant::Count] = { TEXT("Function.DebugState"), TEXT("Script.Usage"), TEXT("Script.Context"), TEXT("Emitter.Localspace"), TEXT("Emitter.Determinism"), TEXT("Emitter.InterpolatedSpawn"), TEXT("Emitter.SimulationTarget") };
361 Записывает в ResolvedConstants значение { { FNiagaraTypeDefinition::GetFunctionDebugStateEnum(), ConstantNames[(uint8)EResolvedConstant::FunctionDebugState] }, { FNiagaraTypeDefinition::GetScriptUsageEnum(), ConstantNames[(uint8)EResolvedConstant::ScriptUsage] }, { FNiagaraTypeDefinition::GetScriptContextEnum(), ConstantNames[(uint8)EResolvedConstant::ScriptContext] }, { FNiagaraTypeDefinition::GetBoolDef(), ConstantNames[(uint8)EResolvedConstant::EmitterLocalspace] }, { FNiagaraTypeDefinition::GetBoolDef(), ConstantNames[(uint8)EResolvedConstant::EmitterDeterminism] }, { FNiagaraTypeDefinition::GetBoolDef(), ConstantNames[(uint8)EResolvedConstant::EmitterInterpolatedSpawn] }, { FNiagaraTypeDefinition::GetSimulationTargetEnum(), ConstantNames[(uint8)EResolvedConstant::EmitterSimulationTarget] } }
```

<a id="sym-386919"></a>

## FNiagaraFixedConstantResolver::SetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 373 · function

```
void FNiagaraFixedConstantResolver::SetScriptUsage(ENiagaraScriptUsage ScriptUsage)
```

AST · строки 373–386

```
376 Объявляет — FNiagaraInt32 EnumValue;
377 Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(ScriptUsage)
378 Вызывает ResolvedConstants[(uint8)EResolvedConstant::ScriptUsage].SetValue(EnumValue)
382 Объявляет — FNiagaraInt32 EnumValue;
383 Записывает в EnumValue.Value значение (uint8)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(ScriptUsage)
384 Вызывает ResolvedConstants[(uint8)EResolvedConstant::ScriptContext].SetValue(EnumValue)
```

<a id="sym-386920"></a>

## FNiagaraFixedConstantResolver::SetDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 388 · function

```
void FNiagaraFixedConstantResolver::SetDebugState(ENiagaraFunctionDebugState DebugState)
```

AST · строки 388–393

```
390 Объявляет — FNiagaraInt32 EnumValue;
391 Записывает в EnumValue.Value значение (uint8)DebugState
392 Вызывает ResolvedConstants[(uint8)EResolvedConstant::FunctionDebugState].SetValue(EnumValue)
```

<a id="sym-386921"></a>

## FNiagaraFixedConstantResolver::ResolveConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 395 · function

```
bool FNiagaraFixedConstantResolver::ResolveConstant(FNiagaraVariable & OutConstant) const
```

AST · строки 395–413

```
398 Если (Translator && Translator->GetLiteralConstantVariable(OutConstant))
400   Возвращает true
403 Если (const FNiagaraVariable* ResolvedConstant = ResolvedConstants.FindByKey(OutConstant))
405   Если (ResolvedConstant->IsDataAllocated())
407     Вызывает OutConstant.SetData(ResolvedConstant->GetData())
408     Возвращает true
412 Возвращает false
```

<a id="sym-386922"></a>

## FNiagaraFixedConstantResolver::WithDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 415 · function

```
FNiagaraFixedConstantResolver FNiagaraFixedConstantResolver::WithDebugState(ENiagaraFunctionDebugState InDebugState) const
```

AST · строки 415–420

```
417 Объявляет — FNiagaraFixedConstantResolver Copy = *this;
418 Вызывает Copy.SetDebugState(InDebugState)
419 Возвращает Copy
```

<a id="sym-386923"></a>

## FNiagaraFixedConstantResolver::WithUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 422 · function

```
FNiagaraFixedConstantResolver FNiagaraFixedConstantResolver::WithUsage(ENiagaraScriptUsage ScriptUsage) const
```

AST · строки 422–427

```
424 Объявляет — FNiagaraFixedConstantResolver Copy = *this;
425 Вызывает Copy.SetScriptUsage(ScriptUsage)
426 Возвращает Copy
```

<a id="sym-386924"></a>

## FNiagaraFixedConstantResolver::GetDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 429 · function

```
ENiagaraFunctionDebugState FNiagaraFixedConstantResolver::GetDebugState() const
```

AST · строки 429–433

```
431 Объявляет — FNiagaraInt32 EnumValue = ResolvedConstants[(uint8)EResolvedConstant::FunctionDebugState].GetValue<FNiagaraInt32>();
432 Возвращает (ENiagaraFunctionDebugState)EnumValue.Value
```

<a id="sym-386925"></a>

## FNiagaraFixedConstantResolver::AddChildResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 435 · function

```
void FNiagaraFixedConstantResolver::AddChildResolver(const FGuid & ChildId,const FNiagaraFixedConstantResolver & ChildResolver)
```

AST · строки 435–441

```
437 Если (ensure(FindChildResolver(ChildId) == nullptr))
439   Вызывает ChildResolvers.Emplace(ChildId, ChildResolver)
```

<a id="sym-386926"></a>

## FNiagaraFixedConstantResolver::FindChildResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 443 · function

```
const FNiagaraFixedConstantResolver * FNiagaraFixedConstantResolver::FindChildResolver(const FGuid & ChildId) const
```

AST · строки 443–451

```
445 Объявляет — const FNamedResolverPair* ChildResolver = ChildResolvers.FindByPredicate([ChildId](const FNamedResolverPair& NamedPair) -> bool { return NamedPair.Key == ChildId; });
450 Возвращает ChildResolver ? &ChildResolver->Value : nullptr
```

<a id="sym-386927"></a>

## FNiagaraFixedConstantResolver::FindChildResolver::__anon2eb58ed60302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.cpp, строка 446 · function

```
bool FNiagaraFixedConstantResolver::FindChildResolver::__anon2eb58ed60302(const FNamedResolverPair& NamedPair)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [ChildId]
447 Возвращает NamedPair.Key == ChildId
```

<a id="sym-386928"></a>

## FNiagaraTraversalStateContext::BeginContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 26 · prototype

```
void FNiagaraTraversalStateContext::BeginContext(const FNiagaraCompilationGraph * ParentGraph,const FNiagaraFixedConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0387.md#sym-386906)

<a id="sym-386929"></a>

## FNiagaraTraversalStateContext::PushFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 28 · prototype

```
void FNiagaraTraversalStateContext::PushFunction(const FNiagaraCompilationNodeFunctionCall * FunctionCall,const FNiagaraFixedConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0387.md#sym-386907)

<a id="sym-386930"></a>

## FNiagaraTraversalStateContext::PopFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 29 · prototype

```
void FNiagaraTraversalStateContext::PopFunction(const FNiagaraCompilationNodeFunctionCall * FunctionCall)
```

[Разбор связанной реализации](symbols-0387.md#sym-386909)

<a id="sym-386931"></a>

## FNiagaraTraversalStateContext::PushEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 31 · prototype

```
void FNiagaraTraversalStateContext::PushEmitter(const FNiagaraCompilationNodeEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386908)

<a id="sym-386932"></a>

## FNiagaraTraversalStateContext::PopEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 32 · prototype

```
void FNiagaraTraversalStateContext::PopEmitter(const FNiagaraCompilationNodeEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386910)

<a id="sym-386933"></a>

## FNiagaraTraversalStateContext::GetStaticSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 34 · prototype

```
bool FNiagaraTraversalStateContext::GetStaticSwitchValue(const FGuid & NodeGuid,int32 & StaticSwitchValue) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386911)

<a id="sym-386934"></a>

## FNiagaraTraversalStateContext::GetFunctionDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 35 · prototype

```
bool FNiagaraTraversalStateContext::GetFunctionDefaultValue(const FGuid & NodeGuid,FName PinName,FString & FunctionDefaultValue) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386912)

<a id="sym-386935"></a>

## FNiagaraTraversalStateContext::GetFunctionDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 36 · prototype

```
bool FNiagaraTraversalStateContext::GetFunctionDebugState(const FGuid & NodeGuid,ENiagaraFunctionDebugState & DebugState) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386913)

<a id="sym-386936"></a>

## FNiagaraTraversalStateContext::GetCurrentDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 38 · prototype

```
bool FNiagaraTraversalStateContext::GetCurrentDebugState(ENiagaraFunctionDebugState & DebugState) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386914)

<a id="sym-386937"></a>

## FNiagaraTraversalStateContext::PushGraphInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraTraversalStateContext.h, строка 49 · prototype

```
void FNiagaraTraversalStateContext::PushGraphInternal(const FNiagaraCompilationNode * CallingNode,const FNiagaraCompilationGraph * Graph,const FNiagaraFixedConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0387.md#sym-386903)

<a id="sym-386938"></a>

## UNiagaraValidationRuleSetFactoryNew::UNiagaraValidationRuleSetFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRuleSetFactoryNew.cpp, строка 8 · function

```
UNiagaraValidationRuleSetFactoryNew::UNiagaraValidationRuleSetFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
10 Записывает в SupportedClass значение UNiagaraValidationRuleSet::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-386939"></a>

## UNiagaraValidationRuleSetFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRuleSetFactoryNew.cpp, строка 15 · function

```
bool UNiagaraValidationRuleSetFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-386940"></a>

## UNiagaraValidationRuleSetFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRuleSetFactoryNew.cpp, строка 20 · function

```
UObject * UNiagaraValidationRuleSetFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–23

```
22 Возвращает NewObject<UNiagaraValidationRuleSet>(InParent, InClass, InName, Flags)
```

<a id="sym-386941"></a>

## UNiagaraValidationRuleSetFactoryNew::ShouldShowInNewMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRuleSetFactoryNew.h, строка 15 · prototype

```
bool UNiagaraValidationRuleSetFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386939)

<a id="sym-386942"></a>

## UNiagaraValidationRuleSetFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRuleSetFactoryNew.h, строка 16 · prototype

```
UObject * UNiagaraValidationRuleSetFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386940)

<a id="sym-386943"></a>

## NiagaraValidation::HasValidationRules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 47 · function

```
bool NiagaraValidation::HasValidationRules(UNiagaraSystem * NiagaraSystem)
```

AST · строки 47–83

```
49 Если ( NiagaraSystem != nullptr )
51   Если (const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>())
53     Перебор — for (const TSoftObjectPtr<UNiagaraValidationRuleSet>& ValidationRuleSetPtr : EditorSettings->DefaultValidationRuleSets)
55       Объявляет — const UNiagaraValidationRuleSet* ValidationRuleSet = ValidationRuleSetPtr.LoadSynchronous();
56       Если (ValidationRuleSet != nullptr && ValidationRuleSet->HasAnyRules())
58         Возвращает true
63   Если (UNiagaraEffectType* EffectType = NiagaraSystem->GetEffectType())
65     Перебор — for (UNiagaraValidationRule* Rule : EffectType->ValidationRules)
67       Если (Rule && Rule->IsEnabled())
69         Возвращает true
73     Перебор — for (UNiagaraValidationRuleSet* ValidationRuleSet : EffectType->ValidationRuleSets)
75       Если (ValidationRuleSet != nullptr && ValidationRuleSet->HasAnyRules())
77         Возвращает true
82 Возвращает false
```

<a id="sym-386944"></a>

## ForEachEmitterInContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 85 · function

```
void ForEachEmitterInContext(const FNiagaraValidationContext & Context,TFunctionRef<void (const FVersionedNiagaraEmitter &,UNiagaraStackEmitterPropertiesItem *)> Callback)
```

AST · строки 85–99

```
87 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
88 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : EmitterHandleViewModels)
90   Объявляет — const FVersionedNiagaraEmitter VersionedEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetInstance();
91   Если (IsValid(VersionedEmitter.Emitter) == false)
93     Переходит к следующей итерации — continue;
96   Объявляет — UNiagaraStackEmitterPropertiesItem* EmitterProperties = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleViewModel->GetEmitterStackViewModel());
97   Вызывает Callback(VersionedEmitter, EmitterProperties)
```

<a id="sym-386945"></a>

## NiagaraValidation::ValidateAllRulesInSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 103 · function

```
void NiagaraValidation::ValidateAllRulesInSystem(TSharedPtr<FNiagaraSystemViewModel> SysViewModel,TFunction<void (const FNiagaraValidationResult & Result)> ResultCallback)
```

AST · строки 103–179

```
105 Если (SysViewModel == nullptr)
107   Завершает вызов без значения
110 Объявляет — FNiagaraValidationContext Context;
111 Записывает в Context.ViewModel значение SysViewModel
112 Объявляет — TArray<FNiagaraValidationResult> NiagaraValidationResults;
114 Объявляет — UNiagaraSystem& NiagaraSystem = SysViewModel->GetSystem();
117 Объявляет — const auto& ExecuteValidateRules = [&](TConstArrayView<TObjectPtr<UNiagaraValidationRule>> ValidationRules) { for (const UNiagaraValidationRule* ValidationRule : ValidationRules) { if (ValidationRule && ValidationRule->IsEnabled()) { ValidationRule->CheckValidity(Context, NiagaraValidationResults); } } };
130 Если (const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>())
132   Перебор — for (const TSoftObjectPtr<UNiagaraValidationRuleSet>& ValidationRuleSetPtr : EditorSettings->DefaultValidationRuleSets)
134     Если (const UNiagaraValidationRuleSet* ValidationRuleSet = ValidationRuleSetPtr.LoadSynchronous())
136       Вызывает ExecuteValidateRules(ValidationRuleSet->ValidationRules)
142 Если (UNiagaraEffectType* EffectType = NiagaraSystem.GetEffectType())
144   Вызывает ExecuteValidateRules(EffectType->ValidationRules)
145   Перебор — for (UNiagaraValidationRuleSet* ValidationRuleSet : EffectType->ValidationRuleSets)
147     Если (ValidationRuleSet != nullptr)
149       Вызывает ExecuteValidateRules(ValidationRuleSet->ValidationRules)
155 Объявляет — TArray<UNiagaraStackModuleItem*> StackModuleItems = NiagaraValidation::GetAllStackEntriesInSystem<UNiagaraStackModuleItem>(Context.ViewModel);
156 Перебор — for (UNiagaraStackModuleItem* Module : StackModuleItems)
158   Если (Module && Module->GetIsEnabled())
160     Если (UNiagaraScript* Script = Module->GetModuleNode().FunctionScript)
162       Записывает в Context.Source значение Module
163       Перебор — for (UNiagaraValidationRule* ValidationRule : Script->ValidationRules)
165         Если (ValidationRule && ValidationRule->IsEnabled())
167           Вызывает ValidationRule->CheckValidity(Context, NiagaraValidationResults)
175 Перебор — for (const FNiagaraValidationResult& Result : NiagaraValidationResults)
177   Вызывает ResultCallback(Result)
```

<a id="sym-386946"></a>

## NiagaraValidation::ValidateAllRulesInSystem::__anon45dc85b20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 119 · function

```
NiagaraValidation::ValidateAllRulesInSystem::__anon45dc85b20102(TConstArrayView<TObjectPtr<UNiagaraValidationRule>> ValidationRules)
```

Лямбда AST · строки 119–127

```
118 Захват лямбды — [&]
120 Перебор — for (const UNiagaraValidationRule* ValidationRule : ValidationRules)
122   Если (ValidationRule && ValidationRule->IsEnabled())
124     Вызывает ValidationRule->CheckValidity(Context, NiagaraValidationResults)
```

<a id="sym-386947"></a>

## NiagaraValidation::GetRendererStackItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 181 · function

```
UNiagaraStackRendererItem * NiagaraValidation::GetRendererStackItem(UNiagaraStackViewModel * StackViewModel,UNiagaraRendererProperties * RendererProperties)
```

AST · строки 181–192

```
183 Объявляет — TArray<UNiagaraStackRendererItem*> RendererItems = NiagaraValidation::GetStackEntries<UNiagaraStackRendererItem>(StackViewModel);
184 Перебор — for (UNiagaraStackRendererItem* Item : RendererItems)
186   Если (Item->GetRendererProperties() == RendererProperties)
188     Возвращает Item
191 Возвращает nullptr
```

<a id="sym-386948"></a>

## NiagaraValidation::AddGoToFXTypeLink

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 194 · function

```
void NiagaraValidation::AddGoToFXTypeLink(FNiagaraValidationResult & Result,UNiagaraEffectType * FXType)
```

AST · строки 194–220

```
196 Если (FXType == nullptr)
198   Завершает вызов без значения
201 Объявляет — FNiagaraValidationFix& GoToValidationRulesLink = Result.Links.AddDefaulted_GetRef();
202 Записывает в GoToValidationRulesLink.Description значение LOCTEXT("GoToValidationRulesFix", "Go To Validation Rules")
203 Объявляет — TWeakObjectPtr<UNiagaraEffectType> WeakFXType = FXType;
204 Записывает в GoToValidationRulesLink.FixDelegate значение FNiagaraValidationFixDelegate::CreateLambda([WeakFXType] { FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools")); TWeakPtr<IAssetTypeActions> WeakAssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UNiagaraEffectType::StaticClass()); if (UNiagaraEffectType* FXType = WeakFXType.Get()) { if (TSharedPtr<IAssetTypeActions> AssetTypeActions = WeakAssetTypeActions.Pin()) { TArray<UObject*> AssetsToEdit; AssetsToEdit.Add(FXType); AssetTypeActions->OpenAssetEditor(AssetsToEdit); //TODO: Is there a way for us to auto navigate to and open up the validation rules inside FXType? } } })
```

<a id="sym-386949"></a>

## NiagaraValidation::AddGoToFXTypeLink::__anon45dc85b20202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 205 · function

```
NiagaraValidation::AddGoToFXTypeLink::__anon45dc85b20202
```

Лямбда AST · строки 205–219

```
204 Захват лямбды — [WeakFXType]
206 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
207 Объявляет — TWeakPtr<IAssetTypeActions> WeakAssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UNiagaraEffectType::StaticClass());
209 Если (UNiagaraEffectType* FXType = WeakFXType.Get())
211   Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = WeakAssetTypeActions.Pin())
213     Объявляет — TArray<UObject*> AssetsToEdit;
214     Вызывает AssetsToEdit.Add(FXType)
215     Вызывает AssetTypeActions->OpenAssetEditor(AssetsToEdit)
```

<a id="sym-386950"></a>

## NiagaraValidation::MakeDisableGPUSimulationFix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 222 · function

```
FNiagaraValidationFix NiagaraValidation::MakeDisableGPUSimulationFix(FVersionedNiagaraEmitterWeakPtr WeakEmitterPtr)
```

AST · строки 222–246

```
224 Возвращает FNiagaraValidationFix( LOCTEXT("GpuUsageInfoFix_SwitchToCput", "Set emitter to CPU"), FNiagaraValidationFixDelegate::CreateLambda( [WeakEmitterPtr]() { FVersionedNiagaraEmitter VersionedEmitter = WeakEmitterPtr.ResolveWeakPtr(); if (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData()) { const FScopedTransaction Transaction(LOCTEXT("SetCPUSim", "Set CPU Simulation")); VersionedEmitter.Emitter->Modify(); VersionedEmitterData->SimTarget = ENiagaraSimTarget::CPUSim; FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget)); FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty); VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version); UNiagaraSystem::RequestCompileForEmitter(VersionedEmitter); } } ) )
```

<a id="sym-386951"></a>

## NiagaraValidation::MakeDisableGPUSimulationFix::__anon45dc85b20302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 228 · function

```
NiagaraValidation::MakeDisableGPUSimulationFix::__anon45dc85b20302()
```

Лямбда AST · строки 228–243

```
227 Захват лямбды — [WeakEmitterPtr]
229 Объявляет — FVersionedNiagaraEmitter VersionedEmitter = WeakEmitterPtr.ResolveWeakPtr();
230 Если (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData())
232   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCPUSim", "Set CPU Simulation"));
234   Вызывает VersionedEmitter.Emitter->Modify()
235   Записывает в VersionedEmitterData->SimTarget значение ENiagaraSimTarget::CPUSim
237   Объявляет — FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget));
238   Объявляет — FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty);
239   Вызывает VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version)
241   Вызывает UNiagaraSystem::RequestCompileForEmitter(VersionedEmitter)
```

<a id="sym-386952"></a>

## NiagaraValidation::GatherPlatformSetConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 248 · function

```
TArray<FNiagaraPlatformSetConflictInfo> NiagaraValidation::GatherPlatformSetConflicts(const FNiagaraPlatformSet * SetA,const FNiagaraPlatformSet * SetB)
```

AST · строки 248–254

```
250 Объявляет — TArray<const FNiagaraPlatformSet*> PlatformSets = {SetA, SetB};
251 Объявляет — TArray<FNiagaraPlatformSetConflictInfo> Conflicts;
252 Вызывает FNiagaraPlatformSet::GatherConflicts(PlatformSets, Conflicts)
253 Возвращает MoveTemp(Conflicts)
```

<a id="sym-386953"></a>

## NiagaraValidation::GetPlatformConflictsString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 256 · function

```
FString NiagaraValidation::GetPlatformConflictsString(TConstArrayView<FNiagaraPlatformSetConflictInfo> ConflictInfos,int MaxPlatformsToShow)
```

AST · строки 256–288

```
258 Если (ConflictInfos.Num() > 0)
260   Объявляет — TSet<FName> ConflictPlatformNames;
261   Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : ConflictInfos)
263     Перебор — for (const FNiagaraPlatformSetConflictEntry& ConflictEntry : ConflictInfo.Conflicts)
265       Вызывает ConflictPlatformNames.Add(ConflictEntry.ProfileName)
269   Объявляет — TStringBuilder<256> ConflictPlatformsString;
270   Объявляет — int NumFounds = 0;
271   Перебор — for (FName PlatformName : ConflictPlatformNames)
273     Если (NumFounds >= MaxPlatformsToShow)
275       Вызывает ConflictPlatformsString.Append(TEXT(", ..."))
276       Выходит из ближайшего цикла или switch — break;
278     Если (NumFounds != 0)
280       Вызывает ConflictPlatformsString.Append(TEXT(", "))
282     Операция — ++NumFounds
283     Вызывает PlatformName.AppendString(ConflictPlatformsString)
285   Возвращает ConflictPlatformsString.ToString()
287 Возвращает FString()
```

<a id="sym-386954"></a>

## NiagaraValidation::GetPlatformConflictsString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 290 · function

```
FString NiagaraValidation::GetPlatformConflictsString(const FNiagaraPlatformSet & PlatformSetA,const FNiagaraPlatformSet & PlatformSetB,int MaxPlatformsToShow)
```

AST · строки 290–300

```
292 Объявляет — TArray<const FNiagaraPlatformSet*, TInlineAllocator<2>> CheckSets;
293 Вызывает CheckSets.Add(&PlatformSetA)
294 Вызывает CheckSets.Add(&PlatformSetB)
296 Объявляет — TArray<FNiagaraPlatformSetConflictInfo> ConflictInfos;
297 Вызывает FNiagaraPlatformSet::GatherConflicts(CheckSets, ConflictInfos)
299 Возвращает GetPlatformConflictsString(ConflictInfos, MaxPlatformsToShow)
```

<a id="sym-386955"></a>

## NiagaraValidation::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 302 · function

```
TSharedPtr<FNiagaraEmitterHandleViewModel> NiagaraValidation::GetEmitterViewModel(const FNiagaraValidationContext & Context,const UNiagaraEmitter * NiagaraEmitter)
```

AST · строки 302–323

```
304 Если (NiagaraEmitter == nullptr)
306   Возвращает nullptr
309 Объявляет — const TSharedRef<FNiagaraEmitterHandleViewModel>* EmitterViewModel = Context.ViewModel->GetEmitterHandleViewModels().FindByPredicate( [NiagaraEmitter](const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterViewModelRef) { FNiagaraEmitterHandle* EmitterHandle = EmitterViewModelRef->GetEmitterHandle(); return EmitterHandle && EmitterHandle->GetInstance().Emitter == NiagaraEmitter; } );
318 Если ( EmitterViewModel )
320   Возвращает *EmitterViewModel
322 Возвращает nullptr
```

<a id="sym-386956"></a>

## NiagaraValidation::GetEmitterViewModel::__anon45dc85b20402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 312 · function

```
NiagaraValidation::GetEmitterViewModel::__anon45dc85b20402(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterViewModelRef)
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — [NiagaraEmitter]
313 Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterViewModelRef->GetEmitterHandle();
314 Возвращает EmitterHandle && EmitterHandle->GetInstance().Emitter == NiagaraEmitter
```

<a id="sym-386957"></a>

## NiagaraValidation::GetModuleStaticInt32Value

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 325 · function

```
TOptional<int32> NiagaraValidation::GetModuleStaticInt32Value(const UNiagaraStackModuleItem * Module,FName ParameterName)
```

AST · строки 325–338

```
327 Объявляет — TArray<UNiagaraStackFunctionInput*> ModuleInputs;
328 Вызывает Module->GetParameterInputs(ModuleInputs)
330 Перебор — for (UNiagaraStackFunctionInput* Input : ModuleInputs)
332   Если (Input->IsStaticParameter() && Input->GetInputParameterHandle().GetName() == ParameterName)
334     Возвращает TOptional<int32>(*(int32*)Input->GetLocalValueStruct()->GetStructMemory())
337 Возвращает TOptional<int32>()
```

<a id="sym-386958"></a>

## NiagaraValidation::SetModuleStaticInt32Value

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 340 · function

```
void NiagaraValidation::SetModuleStaticInt32Value(UNiagaraStackModuleItem * Module,FName ParameterName,int32 NewValue)
```

AST · строки 340–354

```
342 Объявляет — TArray<UNiagaraStackFunctionInput*> ModuleInputs;
343 Вызывает Module->GetParameterInputs(ModuleInputs)
345 Перебор — for (UNiagaraStackFunctionInput* Input : ModuleInputs)
347   Если (Input->IsStaticParameter() && Input->GetInputParameterHandle().GetName() == ParameterName)
349     Объявляет — TSharedRef<FStructOnScope> ValueStruct = MakeShared<FStructOnScope>(Input->GetLocalValueStruct()->GetStruct());
350     Записывает в *(int32*)ValueStruct->GetStructMemory() значение NewValue
351     Вызывает Input->SetLocalValue(ValueStruct)
```

<a id="sym-386959"></a>

## NiagaraValidation::StructContainsUObjectProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 356 · function

```
bool NiagaraValidation::StructContainsUObjectProperty(UStruct * Struct)
```

AST · строки 356–383

```
358 Цикл — for (TFieldIterator<const FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
360   Объявляет — const FProperty* Property = *PropertyIt;
361   Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property))
364     Записывает в Property значение ArrayProperty->Inner
367   Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
369     Если (StructProperty->Struct)
371       Если (StructContainsUObjectProperty(StructProperty->Struct))
373         Возвращает true
377   Иначе
377     Если (CastField<const FWeakObjectProperty>(Property) || CastField<const FObjectProperty>(Property) || CastField<const FSoftObjectProperty>(Property))
379       Возвращает true
382 Возвращает false
```

<a id="sym-386960"></a>

## UNiagaraValidationRule_NoWarmupTime::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 385 · function

```
void UNiagaraValidationRule_NoWarmupTime::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 385–414

```
387 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
388 Если (System.NeedsWarmup() == false)
390   Завершает вызов без значения
393 Объявляет — FNiagaraValidationResult& Result = Results.Emplace_GetRef( Severity, LOCTEXT("WarumupSummary", "Warmup is enabled and not allowed."), LOCTEXT("WarmupDescription", "Warmup is enabled on this system and it not allowed due to in game performance cost."), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) );
400 Вызывает Result.Fixes.Emplace( LOCTEXT("WarmupSetToZero", "Set Warmup Time to 0"), FNiagaraValidationFixDelegate::CreateLambda( [WeakSystem = MakeWeakObjectPtr(&System)]() { if (UNiagaraSystem* NiagaraSystem = WeakSystem.Get()) { const FScopedTransaction Transaction(LOCTEXT("SetWarmupToZero", "Set Warmup Time to 0.0")); NiagaraSystem->Modify(); NiagaraSystem->SetWarmupTime(0.0f); } } ) )
```

<a id="sym-386961"></a>

## UNiagaraValidationRule_NoWarmupTime::CheckValidity::__anon45dc85b20502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 404 · function

```
UNiagaraValidationRule_NoWarmupTime::CheckValidity::__anon45dc85b20502()
```

Лямбда AST · строки 404–411

```
403 Захват лямбды — [WeakSystem = MakeWeakObjectPtr(&System)]
405 Если (UNiagaraSystem* NiagaraSystem = WeakSystem.Get())
407   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetWarmupToZero", "Set Warmup Time to 0.0"));
408   Вызывает NiagaraSystem->Modify()
409   Вызывает NiagaraSystem->SetWarmupTime(0.0f)
```

<a id="sym-386962"></a>

## UNiagaraValidationRule_NoEvents::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 416 · function

```
void UNiagaraValidationRule_NoEvents::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 416–447

```
418 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
419 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
421   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel.Get().GetEmitterHandle();
422   Если (!EmitterHandle->GetIsEnabled())
424     Переходит к следующей итерации — continue;
427   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
428   Если (!EmitterData || EmitterData->GetEventHandlers().Num() == 0)
430     Переходит к следующей итерации — continue;
433   Объявляет — TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&Platforms, &EmitterData->Platforms);
434   Если (Conflicts.Num() == 0)
436     Переходит к следующей итерации — continue;
439   Объявляет — const FString PlatformConflicts = NiagaraValidation::GetPlatformConflictsString(Conflicts);
441   Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
442   Записывает в Result.Severity значение Severity
443   Записывает в Result.SummaryText значение LOCTEXT("NoEventsSummary", "Events are not allowed.")
444   Записывает в Result.Description значение FText::Format(LOCTEXT("NoEventsDesc", "Events are not allowed on '{0}'."), FText::FromString(PlatformConflicts))
445   Записывает в Result.SourceObject значение NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel.Get().GetEmitterStackViewModel())
```

<a id="sym-386963"></a>

## UNiagaraValidationRule_FixedGPUBoundsSet::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 449 · function

```
void UNiagaraValidationRule_FixedGPUBoundsSet::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 449–474

```
452 Если (Context.ViewModel->GetSystem().bFixedBounds)
454   Завершает вызов без значения
458 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
459 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
461   Если (EmitterHandleModel->GetIsEnabled() == false)
463     Переходит к следующей итерации — continue;
466   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
467   Если (EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim && EmitterData->CalculateBoundsMode == ENiagaraEmitterCalculateBoundMode::Dynamic)
469     Объявляет — UNiagaraStackEmitterPropertiesItem* EmitterProperties = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel.Get().GetEmitterStackViewModel());
470     Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Error, LOCTEXT("GpuDynamicBoundsErrorSummary", "GPU emitters do not support dynamic bounds"), LOCTEXT("GpuDynamicBoundsErrorDescription", "Gpu emitter should either not be in dynamic mode or the system must have fixed bounds."), EmitterProperties);
471     Вызывает Results.Add(Result)
```

<a id="sym-386964"></a>

## IsEnabledForMaxQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 476 · function

```
bool IsEnabledForMaxQualityLevel(FNiagaraPlatformSet Platforms,int32 MaxQualityLevel)
```

AST · строки 476–486

```
478 Цикл — for (int i = 0; i < MaxQualityLevel; i++)
480   Если (Platforms.IsEnabledForQualityLevel(i))
482     Возвращает true
485 Возвращает false
```

<a id="sym-386965"></a>

## UNiagaraValidationRule_EmitterCount::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 488 · function

```
void UNiagaraValidationRule_EmitterCount::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 488–561

```
490 Объявляет — const int32 NumEmitterCountLimits = EmitterCountLimits.Num();
491 Если (NumEmitterCountLimits == 0)
493   Завершает вызов без значения
496 Объявляет — TArray<TArray<FNiagaraPlatformSetConflictInfo>, TInlineAllocator<8>> ConflictsPerLimit;
497 Объявляет — TArray<int32, TInlineAllocator<8>> EmitterCountPerLimit;
499 Вызывает EmitterCountPerLimit.AddDefaulted(NumEmitterCountLimits)
500 Вызывает ConflictsPerLimit.AddDefaulted(NumEmitterCountLimits)
502 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
503 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
504 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
506   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel.Get().GetEmitterHandle();
507   Если (!EmitterHandle->GetIsEnabled())
509     Переходит к следующей итерации — continue;
512   Объявляет — const FNiagaraPlatformSet* EmitterPlatformSet = EmitterHandle->GetPlatformSet();
513   Если (!EmitterPlatformSet)
515     Переходит к следующей итерации — continue;
518   Объявляет — const bool bIsStateful = EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard;
519   Объявляет — const bool bIsStateless = EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless;
521   Цикл — for (int32 i=0; i < NumEmitterCountLimits; ++i)
523     Если ((EmitterCountLimits[i].bIncludeStateful && bIsStateful) || (EmitterCountLimits[i].bIncludeStateless && bIsStateless))
525       Объявляет — const TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&EmitterCountLimits[i].Platforms, EmitterPlatformSet);
526       Если (Conflicts.Num() > 0)
528         Вызывает ConflictsPerLimit[i].Append(Conflicts)
529         Операция — ++EmitterCountPerLimit[i]
535 Цикл — for (int32 i=0; i < NumEmitterCountLimits; ++i)
537   Объявляет — const int32 EmitterCountLimit = EmitterCountLimits[i].EmitterCountLimit;
538   Если (EmitterCountPerLimit[i] <= EmitterCountLimit)
540     Переходит к следующей итерации — continue;
543   Объявляет — const FString PlatformConflicts = NiagaraValidation::GetPlatformConflictsString(ConflictsPerLimit[i]);
545   Объявляет — FText RuleName;
546   Если (EmitterCountLimits[i].RuleName.IsEmpty())
548     Записывает в RuleName значение LOCTEXT("EmitterCountLimitExceeded", "Emitter count limit exceeded")
550   Иначе
552     Записывает в RuleName значение FText::Format(LOCTEXT("EmitterCountLimitExceededFmt", "Emitter count limit '{0}' exceeded"), FText::FromString(EmitterCountLimits[i].RuleName))
555   Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
556   Записывает в Result.Severity значение Severity
557   Записывает в Result.SummaryText значение FText::Format(LOCTEXT("EmitterCountLimit", "{0} {1}/{2}."), RuleName, EmitterCountPerLimit[i], EmitterCountLimit)
558   Записывает в Result.Description значение FText::Format(LOCTEXT("EmitterCountLimitDesc", "{0} {1}/{2} for platforms '{3}' please reduce the emitter count to improve performance."), RuleName, EmitterCountPerLimit[i], EmitterCountLimit, FText::FromString(PlatformConflicts))
559   Записывает в Result.SourceObject значение NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel())
```

<a id="sym-386966"></a>

## UNiagaraValidationRule_RendererCount::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 563 · function

```
void UNiagaraValidationRule_RendererCount::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 563–642

```
565 Объявляет — const int32 NumRendererCountLimits = RendererCountLimits.Num();
566 Если (NumRendererCountLimits == 0)
568   Завершает вызов без значения
571 Объявляет — TArray<TArray<FNiagaraPlatformSetConflictInfo>, TInlineAllocator<8>> ConflictsPerLimit;
572 Объявляет — TArray<int32, TInlineAllocator<8>> RendererCountPerLimit;
574 Вызывает RendererCountPerLimit.AddDefaulted(NumRendererCountLimits)
575 Вызывает ConflictsPerLimit.AddDefaulted(NumRendererCountLimits)
577 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
578 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
579 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
581   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel.Get().GetEmitterHandle();
582   Если (!EmitterHandle->GetIsEnabled())
584     Переходит к следующей итерации — continue;
586   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
587   Если (EmitterData == nullptr)
589     Переходит к следующей итерации — continue;
592   Цикл — for (int32 i=0; i < NumRendererCountLimits; ++i)
594     Если ( NiagaraValidation::GatherPlatformSetConflicts(&RendererCountLimits[i].Platforms, &EmitterData->Platforms).Num() == 0 )
596       Переходит к следующей итерации — continue;
599     Вызывает EmitterData->ForEachRenderer( [this, i, &ConflictsPerLimit, &RendererCountPerLimit, &EmitterData](UNiagaraRendererProperties* RendererProperties) { if (RendererProperties->GetIsEnabled()) { TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&RendererCountLimits[i].Platforms, &EmitterData->Platforms); if (Conflicts.Num() > 0) { ConflictsPerLimit[i].Append(Conflicts); ++RendererCountPerLimit[i]; } } } )
616 Цикл — for (int32 i = 0; i < NumRendererCountLimits; ++i)
618   Объявляет — const int32 RendererCountLimit = RendererCountLimits[i].RendererCountLimit;
619   Если (RendererCountPerLimit[i] <= RendererCountLimit)
621     Переходит к следующей итерации — continue;
624   Объявляет — const FString PlatformConflicts = NiagaraValidation::GetPlatformConflictsString(ConflictsPerLimit[i]);
626   Объявляет — FText RuleName;
627   Если (RendererCountLimits[i].RuleName.IsEmpty())
629     Записывает в RuleName значение LOCTEXT("RendererCountLimitExceeded", "Renderer count limit exceeded")
631   Иначе
633     Записывает в RuleName значение FText::Format(LOCTEXT("RendererCountLimitExceededFmt", "Renderer count limit '{0}' exceeded"), FText::FromString(RendererCountLimits[i].RuleName))
636   Объявляет — FNiagaraValidationResult& Result = OutResults.AddDefaulted_GetRef();
637   Записывает в Result.Severity значение Severity
638   Записывает в Result.SummaryText значение FText::Format(LOCTEXT("RendererCountLimit", "{0} {1}/{2}."), RuleName, RendererCountPerLimit[i], RendererCountLimit)
639   Записывает в Result.Description значение FText::Format(LOCTEXT("RendererCountLimitDesc", "{0} {1}/{2} for platforms '{3}' please reduce the renderer count to improve performance."), RuleName, RendererCountPerLimit[i], RendererCountLimit, FText::FromString(PlatformConflicts))
640   Записывает в Result.SourceObject значение NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel())
```

<a id="sym-386967"></a>

## UNiagaraValidationRule_RendererCount::CheckValidity::__anon45dc85b20602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 601 · function

```
UNiagaraValidationRule_RendererCount::CheckValidity::__anon45dc85b20602(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 601–611

```
600 Захват лямбды — [this, i, &ConflictsPerLimit, &RendererCountPerLimit, &EmitterData]
602 Если (RendererProperties->GetIsEnabled())
604   Объявляет — TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&RendererCountLimits[i].Platforms, &EmitterData->Platforms);
605   Если (Conflicts.Num() > 0)
607     Вызывает ConflictsPerLimit[i].Append(Conflicts)
608     Операция — ++RendererCountPerLimit[i]
```

<a id="sym-386968"></a>

## UNiagaraValidationRule_BannedRenderers::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 644 · function

```
void UNiagaraValidationRule_BannedRenderers::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 644–697

```
646 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
647 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
648 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
650   Если ( EmitterHandleModel->GetIsEnabled() == false)
652     Переходит к следующей итерации — continue;
655   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
656   Если (EmitterData == nullptr)
658     Переходит к следующей итерации — continue;
661   Вызывает EmitterData->ForEachRenderer([&Results, EmitterHandleModel, this, &System](UNiagaraRendererProperties* RendererProperties) { if (RendererProperties->GetIsEnabled() && BannedRenderers.Contains(RendererProperties->GetClass())) { TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&Platforms, &RendererProperties->Platforms); if (Conflicts.Num() > 0) { if ( UNiagaraStackRendererItem* StackItem = NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties) ) { FNiagaraValidationResult& Result = Results.AddDefaulted_GetRef(); Result.Severity = Severity; Result.SummaryText = LOCTEXT("BannedRenderSummary", "Banned renderers used."); Result.Description = LOCTEXT("BannedRenderDescription", "Please ensure only allowed renderers are used for each platform according to the validation rules in the System's Effect Type."); Result.SourceObject = StackItem; NiagaraValidation::AddGoToFXTypeLink(Result, System.GetEffectType()); //Add autofix to disable the module FNiagaraValidationFix& DisableRendererFix = Result.Fixes.AddDefaulted_GetRef(); DisableRendererFix.Description = LOCTEXT("DisableBannedRendererFix", "Disable Banned Renderer"); TWeakObjectPtr<UNiagaraStackRendererItem> WeakRendererItem = StackItem; DisableRendererFix.FixDelegate = FNiagaraValidationFixDelegate::CreateLambda( [WeakRendererItem]() { if (UNiagaraStackRendererItem* RendererItem = WeakRendererItem.Get()) { RendererItem->SetIsEnabled(false); } } ); } } } })
```

<a id="sym-386969"></a>

## UNiagaraValidationRule_BannedRenderers::CheckValidity::__anon45dc85b20702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 662 · function

```
UNiagaraValidationRule_BannedRenderers::CheckValidity::__anon45dc85b20702(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 662–695

```
661 Захват лямбды — [&Results, EmitterHandleModel, this, &System]
663 Если (RendererProperties->GetIsEnabled() && BannedRenderers.Contains(RendererProperties->GetClass()))
665   Объявляет — TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&Platforms, &RendererProperties->Platforms);
666   Если (Conflicts.Num() > 0)
668     Если ( UNiagaraStackRendererItem* StackItem = NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties) )
670       Объявляет — FNiagaraValidationResult& Result = Results.AddDefaulted_GetRef();
672       Записывает в Result.Severity значение Severity
673       Записывает в Result.SummaryText значение LOCTEXT("BannedRenderSummary", "Banned renderers used.")
674       Записывает в Result.Description значение LOCTEXT("BannedRenderDescription", "Please ensure only allowed renderers are used for each platform according to the validation rules in the System's Effect Type.")
675       Записывает в Result.SourceObject значение StackItem
677       Вызывает NiagaraValidation::AddGoToFXTypeLink(Result, System.GetEffectType())
680       Объявляет — FNiagaraValidationFix& DisableRendererFix = Result.Fixes.AddDefaulted_GetRef();
681       Записывает в DisableRendererFix.Description значение LOCTEXT("DisableBannedRendererFix", "Disable Banned Renderer")
682       Объявляет — TWeakObjectPtr<UNiagaraStackRendererItem> WeakRendererItem = StackItem;
683       Записывает в DisableRendererFix.FixDelegate значение FNiagaraValidationFixDelegate::CreateLambda( [WeakRendererItem]() { if (UNiagaraStackRendererItem* RendererItem = WeakRendererItem.Get()) { RendererItem->SetIsEnabled(false); } } )
```

<a id="sym-386970"></a>

## UNiagaraValidationRule_BannedRenderers::CheckValidity::__anon45dc85b20702::__anon45dc85b20802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 685 · function

```
UNiagaraValidationRule_BannedRenderers::CheckValidity::__anon45dc85b20702::__anon45dc85b20802()
```

Лямбда AST · строки 685–690

```
684 Захват лямбды — [WeakRendererItem]
686 Если (UNiagaraStackRendererItem* RendererItem = WeakRendererItem.Get())
688   Вызывает RendererItem->SetIsEnabled(false)
```

<a id="sym-386971"></a>

## UNiagaraValidationRule_Lightweight::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 699 · function

```
void UNiagaraValidationRule_Lightweight::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 699–753

```
701 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
702 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
703 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
705   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel->GetEmitterHandle();
706   Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle && EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle->GetStatelessEmitter() : nullptr;
707   Если (StatelessEmitter == nullptr)
709     Переходит к следующей итерации — continue;
712   Объявляет — TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&Platforms, &StatelessEmitter->GetPlatformSet());
713   Если (Conflicts.Num() == 0)
715     Переходит к следующей итерации — continue;
718   Если (UsedWithEmitter.IsSet())
720     Вызывает OutResults.Emplace( UsedWithEmitter.GetValue(), LOCTEXT("StatelessNotAllowed", "Lightweight emitter is being used."), FText::Format(LOCTEXT("StatelessNotAllowedDesc", "Lightweight emitter {0} is not allowed, please disable or remove."), FText::FromName(StatelessEmitter->GetFName())), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) )
728   Если (UsingExperimentalModule.IsSet())
730     Перебор — for (const UNiagaraStatelessModule* StatelessModule : StatelessEmitter->GetModules())
732       Если (!StatelessModule || !StatelessModule->IsModuleEnabled())
734         Переходит к следующей итерации — continue;
737       Объявляет — bool bIsExperimental = false;
738       Объявляет — bool bIsEarlyAccess = false;
739       Объявляет — FString MostDerivedDevelopmentClassName;
740       Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(StatelessModule->GetClass(), bIsExperimental, bIsEarlyAccess, MostDerivedDevelopmentClassName)
741       Если (bIsExperimental || bIsEarlyAccess)
743         Вызывает OutResults.Emplace( UsingExperimentalModule.GetValue(), LOCTEXT("StatelessModuleNotAllowed", "Experimental lightweight modules are being used."), FText::Format(LOCTEXT("StatelessModuleNotAllowedDesc", "Experimental lightweight module {0} is not allowed, please disable or remove."), StatelessModule->GetClass()->GetDisplayNameText()), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) )
```

<a id="sym-386972"></a>

## UNiagaraValidationRule_BannedModules::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 755 · function

```
void UNiagaraValidationRule_BannedModules::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 755–821

```
757 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
759 Объявляет — TArray<UNiagaraStackModuleItem*> StackModuleItems = NiagaraValidation::GetAllStackEntriesInSystem<UNiagaraStackModuleItem>(Context.ViewModel);
761 Перебор — for (UNiagaraStackModuleItem* Item : StackModuleItems)
763   Если (!Item || !Item->GetIsEnabled())
765     Переходит к следующей итерации — continue;
768   Объявляет — UNiagaraNodeFunctionCall& FuncCall = Item->GetModuleNode();
769   Перебор — for (UNiagaraScript* BannedModule : BannedModules)
771     Если (BannedModule != FuncCall.FunctionScript)
773       Переходит к следующей итерации — continue;
776     Объявляет — FVersionedNiagaraEmitterData* EmitterData = Item->GetEmitterViewModel().IsValid() ? Item->GetEmitterViewModel()->GetEmitter().GetEmitterData() : nullptr;
777     Если ( EmitterData )
779       Объявляет — bool bApplyBan = (bBanOnCpu && EmitterData->SimTarget == ENiagaraSimTarget::CPUSim) || (bBanOnGpu && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim);
784       Объявляет — const TArray<FNiagaraPlatformSetConflictInfo> Conflicts = NiagaraValidation::GatherPlatformSetConflicts(&Platforms, &EmitterData->Platforms);
785       Обновляет bApplyBan операцией &= с Conflicts.Num() > 0
786       Если (!bApplyBan)
788         Переходит к следующей итерации — continue;
791     Иначе
791       Если (!bBanOnCpu)
794         Переходит к следующей итерации — continue;
797     Объявляет — const FTextFormat Format(LOCTEXT("BannedModuleFormat", "Module {0} is banned on some currently enabled platforms"));
798     Объявляет — const FText WarningMessage = FText::Format(Format, FText::FromString(FuncCall.FunctionScript->GetName()));
800     Объявляет — FNiagaraValidationResult& Result = Results.AddDefaulted_GetRef();
801     Записывает в Result.Severity значение Severity
802     Записывает в Result.SummaryText значение WarningMessage
803     Записывает в Result.Description значение LOCTEXT("BanndeModulesDescription", "Check this module against the Effect Type's Banned Modules validators")
804     Записывает в Result.SourceObject значение Item
806     Вызывает NiagaraValidation::AddGoToFXTypeLink(Result, System.GetEffectType())
809     Объявляет — FNiagaraValidationFix& DisableModuleFix = Result.Fixes.AddDefaulted_GetRef();
810     Записывает в DisableModuleFix.Description значение LOCTEXT("DisableBannedModuleFix", "Disable Banned Module")
811     Объявляет — TWeakObjectPtr<UNiagaraStackModuleItem> WeakModuleItem = Item;
812     Записывает в DisableModuleFix.FixDelegate значение FNiagaraValidationFixDelegate::CreateLambda([WeakModuleItem]() { if (UNiagaraStackModuleItem* ModuleItem = WeakModuleItem.Get()) { ModuleItem->SetEnabled(false); } })
```

<a id="sym-386973"></a>

## UNiagaraValidationRule_BannedModules::CheckValidity::__anon45dc85b20902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 813 · function

```
UNiagaraValidationRule_BannedModules::CheckValidity::__anon45dc85b20902()
```

Лямбда AST · строки 813–818

```
812 Захват лямбды — [WeakModuleItem]
814 Если (UNiagaraStackModuleItem* ModuleItem = WeakModuleItem.Get())
816   Вызывает ModuleItem->SetEnabled(false)
```

<a id="sym-386974"></a>

## UNiagaraValidationRule_BannedDataInterfaces::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 823 · function

```
void UNiagaraValidationRule_BannedDataInterfaces::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 823–890

```
825 Объявляет — UNiagaraSystem* NiagaraSystem = &Context.ViewModel->GetSystem();
827 Вызывает FNiagaraDataInterfaceUtilities::ForEachDataInterface( NiagaraSystem, [&](const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext) -> bool { UClass* DIClass = UsageContext.DataInterface->GetClass(); if (BannedDataInterfaces.Contains(DIClass) == false) { return true; } static const FText WarningFormat(LOCTEXT("BannedDataInteraceFormatWarn", "DataInterface '{0}' is banned on currently enabled platforms")); static const FText SystemDescFormat(LOCTEXT("BannedDataInteraceSystemFormatDesc", "DataInterface '{0} - {1}' is banned on currently enabled platforms")); static const FText EmitterDescFormat(LOCTEXT("BannedDataInteraceEmitterFormatDesc", "DataInterface '{0} - {1}' is banned on currently enabled platforms '{2}'")); UObject* WarningObject = nullptr; if (const UNiagaraEmitter* NiagaraEmitter = Cast<UNiagaraEmitter>(UsageContext.OwnerObject)) { const TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterViewModel = NiagaraValidation::GetEmitterViewModel(Context, NiagaraEmitter); if (EmitterViewModel == nullptr) { return true; } const FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel->GetEmitterHandle()->GetEmitterData(); if (EmitterData == nullptr) { return true; } const bool bIsBanEnabled = ((EmitterData->SimTarget == ENiagaraSimTarget::CPUSim) && bBanOnCpu) || ((EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim) && bBanOnGpu); if (bIsBanEnabled) { FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, EmitterData->Platforms); if (PlatformConflictsString.IsEmpty() == false) { Results.Emplace( Severity, FText::Format(WarningFormat, FText::FromName(UsageContext.Variable.GetName())), FText::Format(EmitterDescFormat, FText::FromName(UsageContext.Variable.GetName()), FText::FromName(DIClass->GetFName()), FText::FromString(PlatformConflictsString)), NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterViewModel->GetEmitterStackViewModel()) ); } } } else if (const UNiagaraSystem* NiagaraSystem = Cast<const UNiagaraSystem>(UsageContext.OwnerObject)) { if (bBanOnCpu == true) { Results.Emplace( Severity, FText::Format(WarningFormat, FText::FromName(UsageContext.Variable.GetName())), FText::Format(SystemDescFormat, FText::FromName(UsageContext.Variable.GetName()), FText::FromName(DIClass->GetFName())), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) ); } } return true; } )
```

<a id="sym-386975"></a>

## UNiagaraValidationRule_BannedDataInterfaces::CheckValidity::__anon45dc85b20a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 830 · function

```
bool UNiagaraValidationRule_BannedDataInterfaces::CheckValidity::__anon45dc85b20a02(const FNiagaraDataInterfaceUtilities::FDataInterfaceUsageContext& UsageContext)
```

Лямбда AST · строки 830–888

```
829 Захват лямбды — [&]
831 Объявляет — UClass* DIClass = UsageContext.DataInterface->GetClass();
832 Если (BannedDataInterfaces.Contains(DIClass) == false)
834   Возвращает true
837 Объявляет — static const FText WarningFormat(LOCTEXT("BannedDataInteraceFormatWarn", "DataInterface '{0}' is banned on currently enabled platforms"));
838 Объявляет — static const FText SystemDescFormat(LOCTEXT("BannedDataInteraceSystemFormatDesc", "DataInterface '{0} - {1}' is banned on currently enabled platforms"));
839 Объявляет — static const FText EmitterDescFormat(LOCTEXT("BannedDataInteraceEmitterFormatDesc", "DataInterface '{0} - {1}' is banned on currently enabled platforms '{2}'"));
841 Объявляет — UObject* WarningObject = nullptr;
842 Если (const UNiagaraEmitter* NiagaraEmitter = Cast<UNiagaraEmitter>(UsageContext.OwnerObject))
844   Объявляет — const TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterViewModel = NiagaraValidation::GetEmitterViewModel(Context, NiagaraEmitter);
845   Если (EmitterViewModel == nullptr)
847     Возвращает true
850   Объявляет — const FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel->GetEmitterHandle()->GetEmitterData();
851   Если (EmitterData == nullptr)
853     Возвращает true
856   Объявляет — const bool bIsBanEnabled = ((EmitterData->SimTarget == ENiagaraSimTarget::CPUSim) && bBanOnCpu) || ((EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim) && bBanOnGpu);
860   Если (bIsBanEnabled)
862     Объявляет — FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, EmitterData->Platforms);
863     Если (PlatformConflictsString.IsEmpty() == false)
865       Вызывает Results.Emplace( Severity, FText::Format(WarningFormat, FText::FromName(UsageContext.Variable.GetName())), FText::Format(EmitterDescFormat, FText::FromName(UsageContext.Variable.GetName()), FText::FromName(DIClass->GetFName()), FText::FromString(PlatformConflictsString)), NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterViewModel->GetEmitterStackViewModel()) )
874 Иначе
874   Если (const UNiagaraSystem* NiagaraSystem = Cast<const UNiagaraSystem>(UsageContext.OwnerObject))
876     Если (bBanOnCpu == true)
878       Вызывает Results.Emplace( Severity, FText::Format(WarningFormat, FText::FromName(UsageContext.Variable.GetName())), FText::Format(SystemDescFormat, FText::FromName(UsageContext.Variable.GetName()), FText::FromName(DIClass->GetFName())), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) )
887 Возвращает true
```

<a id="sym-386976"></a>

## NiagaraRendererCheckSortingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 893 · function

```
FNiagaraValidationResult * NiagaraRendererCheckSortingEnabled(const TSharedRef<FNiagaraEmitterHandleViewModel> & EmitterHandleModel,UNiagaraRendererProperties * InProperties,TArray<FNiagaraValidationResult> & Results,ENiagaraValidationSeverity Severity)
```

AST · строки 893–927

```
895 Объявляет — TRendererType* Properties = Cast<TRendererType>(InProperties);
896 Если (!Properties || !Properties->GetIsEnabled() || Properties->SortMode == ENiagaraSortMode::None)
898   Возвращает nullptr
901 Объявляет — UNiagaraStackRendererItem* StackItem = NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), Properties);
902 Если (StackItem == nullptr)
904   Возвращает nullptr
907 Объявляет — FNiagaraValidationResult& Result = Results.AddDefaulted_GetRef();
908 Записывает в Result.SummaryText значение LOCTEXT("RendererSortingEnabled", "Sorting is enabled on the renderer.")
909 Записывает в Result.Description значение LOCTEXT("RendererSortingEnabledDesc", "Sorting is enabled on the renderer, this costs performance consider if it can be disabled or not.")
910 Записывает в Result.Severity значение Severity
911 Записывает в Result.SourceObject значение StackItem
912 Вызывает Result.Fixes.Emplace( LOCTEXT("DisableSortingFix", "Disable sorting on the renderer"), FNiagaraValidationFixDelegate::CreateLambda( [WeakRenderer=MakeWeakObjectPtr(Properties)]() { if (WeakRenderer.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("DisableSorting", "Disable Sorting")); WeakRenderer.Get()->Modify(); WeakRenderer.Get()->SortMode = ENiagaraSortMode::None; } } ) )
926 Возвращает &Result
```

<a id="sym-386977"></a>

## NiagaraRendererCheckSortingEnabled::__anon45dc85b20b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 916 · function

```
NiagaraRendererCheckSortingEnabled::__anon45dc85b20b02()
```

Лямбда AST · строки 916–923

```
915 Захват лямбды — [WeakRenderer=MakeWeakObjectPtr(Properties)]
917 Если (WeakRenderer.IsValid())
919   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DisableSorting", "Disable Sorting"));
920   Вызывает WeakRenderer.Get()->Modify()
921   Записывает в WeakRenderer.Get()->SortMode значение ENiagaraSortMode::None
```

<a id="sym-386978"></a>

## UNiagaraValidationRule_RendererSortingEnabled::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 929 · function

```
void UNiagaraValidationRule_RendererSortingEnabled::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 929–967

```
931 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
932 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
933 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
935   Если (EmitterHandleModel->GetIsEnabled() == false)
937     Переходит к следующей итерации — continue;
940   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
941   Если (!EmitterData)
943     Переходит к следующей итерации — continue;
946   Объявляет — const FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, EmitterData->Platforms);
947   Если (PlatformConflictsString.IsEmpty())
949     Переходит к следующей итерации — continue;
952   Вызывает EmitterData->ForEachRenderer( [&Results, EmitterHandleModel, this, &System](UNiagaraRendererProperties* RendererProperties) { if ( NiagaraRendererCheckSortingEnabled<UNiagaraSpriteRendererProperties>(EmitterHandleModel, RendererProperties, Results, Severity) ) { return; } if ( NiagaraRendererCheckSortingEnabled<UNiagaraMeshRendererProperties>(EmitterHandleModel, RendererProperties, Results, Severity) ) { return; } } )
```

<a id="sym-386979"></a>

## UNiagaraValidationRule_RendererSortingEnabled::CheckValidity::__anon45dc85b20c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 954 · function

```
UNiagaraValidationRule_RendererSortingEnabled::CheckValidity::__anon45dc85b20c02(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 954–964

```
953 Захват лямбды — [&Results, EmitterHandleModel, this, &System]
955 Если ( NiagaraRendererCheckSortingEnabled<UNiagaraSpriteRendererProperties>(EmitterHandleModel, RendererProperties, Results, Severity) )
957   Завершает вызов без значения
960 Если ( NiagaraRendererCheckSortingEnabled<UNiagaraMeshRendererProperties>(EmitterHandleModel, RendererProperties, Results, Severity) )
962   Завершает вызов без значения
```

<a id="sym-386980"></a>

## UNiagaraValidationRule_GpuUsage::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 969 · function

```
void UNiagaraValidationRule_GpuUsage::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 969–1033

```
971 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
972 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : Context.ViewModel->GetEmitterHandleViewModels())
974   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel.Get().GetEmitterHandle();
975   Если (!EmitterHandle || EmitterHandle->GetIsEnabled() == false)
977     Переходит к следующей итерации — continue;
980   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetEmitterData();
981   Если (!EmitterData || EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim)
983     Переходит к следующей итерации — continue;
986   Объявляет — const FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, EmitterData->Platforms);
987   Если (PlatformConflictsString.IsEmpty())
989     Переходит к следующей итерации — continue;
992   Объявляет — FNiagaraValidationResult& ValidationResult = OutResults.Emplace_GetRef( Severity, LOCTEXT("GpuUsageInfo", "GPU compute may not be available."), FText::Format(LOCTEXT("GpuUsageInfoDetails", "GPU compute may not be enabled on platforms '{0}' consider making a fallback CPU emitter."), FText::FromString(PlatformConflictsString)), NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel->GetEmitterStackViewModel()) );
999   Вызывает ValidationResult.Fixes.Emplace( FText::Format(LOCTEXT("GpuUsageInfoFix_DisablePlatforms", "Disable emitter on '{0}'."), FText::FromString(PlatformConflictsString)), FNiagaraValidationFixDelegate::CreateLambda( [WeakEmitterPtr=EmitterHandle->GetInstance().ToWeakPtr(), PlatformsToDisable=Platforms]() { FVersionedNiagaraEmitter VersionedEmitter = WeakEmitterPtr.ResolveWeakPtr(); if (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData()) { TArray<FNiagaraPlatformSetConflictInfo> ConflictInfos; FNiagaraPlatformSet::GatherConflicts({&VersionedEmitterData->Platforms, &PlatformsToDisable}, ConflictInfos); for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : ConflictInfos) { for (const FNiagaraPlatformSetConflictEntry& ConflictEntry : ConflictInfo.Conflicts) { UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(ConflictEntry.ProfileName.ToString()); for (int32 iQualityLevel=0; iQualityLevel < 32; ++iQualityLevel) { if ( (ConflictEntry.QualityLevelMask & (1 << iQualityLevel)) != 0 ) { VersionedEmitterData->Platforms.SetDeviceProfileState(DeviceProfile, iQualityLevel, ENiagaraPlatformSelectionState::Disabled); } } } } } } ) )
1029   Вызывает ValidationResult.Fixes.Emplace( NiagaraValidation::MakeDisableGPUSimulationFix(EmitterHandle->GetInstance().ToWeakPtr()) )
```

<a id="sym-386981"></a>

## UNiagaraValidationRule_GpuUsage::CheckValidity::__anon45dc85b20d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1003 · function

```
UNiagaraValidationRule_GpuUsage::CheckValidity::__anon45dc85b20d02()
```

Лямбда AST · строки 1003–1025

```
1002 Захват лямбды — [WeakEmitterPtr=EmitterHandle->GetInstance().ToWeakPtr(), PlatformsToDisable=Platforms]
1004 Объявляет — FVersionedNiagaraEmitter VersionedEmitter = WeakEmitterPtr.ResolveWeakPtr();
1005 Если (FVersionedNiagaraEmitterData* VersionedEmitterData = VersionedEmitter.GetEmitterData())
1007   Объявляет — TArray<FNiagaraPlatformSetConflictInfo> ConflictInfos;
1008   Вызывает FNiagaraPlatformSet::GatherConflicts({&VersionedEmitterData->Platforms, &PlatformsToDisable}, ConflictInfos)
1010   Перебор — for (const FNiagaraPlatformSetConflictInfo& ConflictInfo : ConflictInfos)
1012     Перебор — for (const FNiagaraPlatformSetConflictEntry& ConflictEntry : ConflictInfo.Conflicts)
1014       Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(ConflictEntry.ProfileName.ToString());
1015       Цикл — for (int32 iQualityLevel=0; iQualityLevel < 32; ++iQualityLevel)
1017         Если ( (ConflictEntry.QualityLevelMask & (1 << iQualityLevel)) != 0 )
1019           Вызывает VersionedEmitterData->Platforms.SetDeviceProfileState(DeviceProfile, iQualityLevel, ENiagaraPlatformSelectionState::Disabled)
```

<a id="sym-386982"></a>

## UNiagaraValidationRule_RibbonRenderer::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1035 · function

```
void UNiagaraValidationRule_RibbonRenderer::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 1035–1118

```
1037 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
1038 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : Context.ViewModel->GetEmitterHandleViewModels())
1040   Если (EmitterHandleModel->GetIsEnabled() == false)
1042     Переходит к следующей итерации — continue;
1045   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleModel.Get().GetEmitterHandle();
1046   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetEmitterData();
1047   Если (EmitterData == nullptr)
1049     Переходит к следующей итерации — continue;
1052   Если (NiagaraValidation::GetPlatformConflictsString(Platforms, EmitterData->Platforms).IsEmpty())
1054     Переходит к следующей итерации — continue;
1057   Вызывает EmitterData->ForEachRenderer( [this, &Context, &Results, &EmitterData, &EmitterHandleModel, EmitterHandle](UNiagaraRendererProperties* RendererProperties) { UNiagaraRibbonRendererProperties* RibbonRenderer = Cast<UNiagaraRibbonRendererProperties>(RendererProperties); UNiagaraStackRendererItem* StackItem = NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties); if (!RibbonRenderer || !StackItem) { return; } const FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, RendererProperties->Platforms); if (PlatformConflictsString.IsEmpty()) { return; } if (bFailIfUsedByGPUSimulation && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim) { FNiagaraValidationResult& ValidationResult = Results.Emplace_GetRef( Severity, LOCTEXT("RibbonRenderer_GpuSimulationError", "Ribbon Renderer is used with GPU simulation"), FText::Format(LOCTEXT("RibbonRenderer_GpuSimulationErrorDetails", "Ribbon Renderer is used with GPU simulation and may not function as expected on '{0}'."), FText::FromString(PlatformConflictsString)), StackItem ); ValidationResult.Fixes.Emplace( NiagaraValidation::MakeDisableGPUSimulationFix(EmitterHandle->GetInstance().ToWeakPtr()) ); } if (bFailIfUsedByGPUInit && EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim && RibbonRenderer->bUseGPUInit) { FNiagaraValidationResult& ValidationResult = Results.Emplace_GetRef( Severity, LOCTEXT("RibbonRenderer_GpuInitError", "Ribbon Renderer is used with GPU init"), FText::Format(LOCTEXT("RibbonRenderer_GpuInitErrorDetails", "Ribbon Renderer is used with GPU init and may not function as expected on '{0}'."), FText::FromString(PlatformConflictsString)), StackItem ); ValidationResult.Fixes.Emplace( LOCTEXT("RibbonRenderer_GpuInitErrorFix", "Disable GPU init"), FNiagaraValidationFixDelegate::CreateLambda( [WeakRibbonRenderer=MakeWeakObjectPtr(RibbonRenderer)]() { if (WeakRibbonRenderer.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("RibbonRenderer_GpuInitErrorApplyFix", "Disable GPU Init")); WeakRibbonRenderer.Get()->Modify(); WeakRibbonRenderer.Get()->bUseGPUInit = false; FProperty* Property = FindFProperty<FProperty>(UNiagaraRibbonRendererProperties::StaticClass(), GET_MEMBER_NAME_CHECKED(UNiagaraRibbonRendererProperties, bUseGPUInit)); FPropertyChangedEvent PropertyChangedEvent(Property); WeakRibbonRenderer.Get()->PostEditChangeProperty(PropertyChangedEvent); } } ) ); } } )
```

<a id="sym-386983"></a>

## UNiagaraValidationRule_RibbonRenderer::CheckValidity::__anon45dc85b20e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1059 · function

```
UNiagaraValidationRule_RibbonRenderer::CheckValidity::__anon45dc85b20e02(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 1059–1115

```
1058 Захват лямбды — [this, &Context, &Results, &EmitterData, &EmitterHandleModel, EmitterHandle]
1060 Объявляет — UNiagaraRibbonRendererProperties* RibbonRenderer = Cast<UNiagaraRibbonRendererProperties>(RendererProperties);
1061 Объявляет — UNiagaraStackRendererItem* StackItem = NiagaraValidation::GetRendererStackItem(EmitterHandleModel.Get().GetEmitterStackViewModel(), RendererProperties);
1062 Если (!RibbonRenderer || !StackItem)
1064   Завершает вызов без значения
1067 Объявляет — const FString PlatformConflictsString = NiagaraValidation::GetPlatformConflictsString(Platforms, RendererProperties->Platforms);
1068 Если (PlatformConflictsString.IsEmpty())
1070   Завершает вызов без значения
1073 Если (bFailIfUsedByGPUSimulation && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
1075   Объявляет — FNiagaraValidationResult& ValidationResult = Results.Emplace_GetRef( Severity, LOCTEXT("RibbonRenderer_GpuSimulationError", "Ribbon Renderer is used with GPU simulation"), FText::Format(LOCTEXT("RibbonRenderer_GpuSimulationErrorDetails", "Ribbon Renderer is used with GPU simulation and may not function as expected on '{0}'."), FText::FromString(PlatformConflictsString)), StackItem );
1082   Вызывает ValidationResult.Fixes.Emplace( NiagaraValidation::MakeDisableGPUSimulationFix(EmitterHandle->GetInstance().ToWeakPtr()) )
1087 Если (bFailIfUsedByGPUInit && EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim && RibbonRenderer->bUseGPUInit)
1089   Объявляет — FNiagaraValidationResult& ValidationResult = Results.Emplace_GetRef( Severity, LOCTEXT("RibbonRenderer_GpuInitError", "Ribbon Renderer is used with GPU init"), FText::Format(LOCTEXT("RibbonRenderer_GpuInitErrorDetails", "Ribbon Renderer is used with GPU init and may not function as expected on '{0}'."), FText::FromString(PlatformConflictsString)), StackItem );
1096   Вызывает ValidationResult.Fixes.Emplace( LOCTEXT("RibbonRenderer_GpuInitErrorFix", "Disable GPU init"), FNiagaraValidationFixDelegate::CreateLambda( [WeakRibbonRenderer=MakeWeakObjectPtr(RibbonRenderer)]() { if (WeakRibbonRenderer.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("RibbonRenderer_GpuInitErrorApplyFix", "Disable GPU Init")); WeakRibbonRenderer.Get()->Modify(); WeakRibbonRenderer.Get()->bUseGPUInit = false; FProperty* Property = FindFProperty<FProperty>(UNiagaraRibbonRendererProperties::StaticClass(), GET_MEMBER_NAME_CHECKED(UNiagaraRibbonRendererProperties, bUseGPUInit)); FPropertyChangedEvent PropertyChangedEvent(Property); WeakRibbonRenderer.Get()->PostEditChangeProperty(PropertyChangedEvent); } } ) )
```

<a id="sym-386984"></a>

## UNiagaraValidationRule_RibbonRenderer::CheckValidity::__anon45dc85b20e02::__anon45dc85b20f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1100 · function

```
UNiagaraValidationRule_RibbonRenderer::CheckValidity::__anon45dc85b20e02::__anon45dc85b20f02()
```

Лямбда AST · строки 1100–1111

```
1099 Захват лямбды — [WeakRibbonRenderer=MakeWeakObjectPtr(RibbonRenderer)]
1101 Если (WeakRibbonRenderer.IsValid())
1103   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RibbonRenderer_GpuInitErrorApplyFix", "Disable GPU Init"));
1104   Вызывает WeakRibbonRenderer.Get()->Modify()
1105   Записывает в WeakRibbonRenderer.Get()->bUseGPUInit значение false
1107   Объявляет — FProperty* Property = FindFProperty<FProperty>(UNiagaraRibbonRendererProperties::StaticClass(), GET_MEMBER_NAME_CHECKED(UNiagaraRibbonRendererProperties, bUseGPUInit));
1108   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
1109   Вызывает WeakRibbonRenderer.Get()->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-386985"></a>

## UNiagaraValidationRule_InvalidEffectType::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1120 · function

```
void UNiagaraValidationRule_InvalidEffectType::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 1120–1125

```
1122 Объявляет — UNiagaraStackSystemPropertiesItem* SystemProperties = NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel());
1123 Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Error, LOCTEXT("InvalidEffectSummary", "Invalid Effect Type"), LOCTEXT("InvalidEffectDescription", "The effect type on this system was marked as invalid for production content and should only be used as placeholder."), SystemProperties);
1124 Вызывает Results.Add(Result)
```

<a id="sym-386986"></a>

## UNiagaraValidationRule_HasEffectType::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1127 · function

```
void UNiagaraValidationRule_HasEffectType::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1127–1160

```
1129 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
1130 Объявляет — UNiagaraSystem* System = &Context.ViewModel->GetSystem();
1132 Если (System->GetEffectType() == nullptr)
1134   Объявляет — UNiagaraStackSystemPropertiesItem* SystemProperties = NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel());
1136   Объявляет — FNiagaraValidationResult Result( Severity, LOCTEXT("SystemNotUsingEffectTypeIssue", "No Effect Type Specified"), LOCTEXT("SystemNotUsingEffectTypeIssueLong", "This system does not have an Effect Type assigned."), SystemProperties);
1142   Если (Settings->GetDefaultEffectType() != nullptr)
1144     Объявляет — TWeakObjectPtr<UNiagaraSystem> SystemWeak = System;
1145     Объявляет — TWeakObjectPtr<UNiagaraEffectType> DefaultEffectTypeWeak = Settings->GetDefaultEffectType();
1147     Объявляет — FNiagaraValidationFix& Fix = Result.Fixes.AddDefaulted_GetRef();
1148     Записывает в Fix.Description значение LOCTEXT("SwitchToDefaultEffectType", "Switch to the default effect type for this project.")
1149     Записывает в Fix.FixDelegate значение FNiagaraValidationFixDelegate::CreateLambda([SystemWeak, DefaultEffectTypeWeak]() { if (SystemWeak.IsValid() && DefaultEffectTypeWeak.IsValid()) { SystemWeak->SetEffectType(DefaultEffectTypeWeak.Get()); } })
1158   Вызывает OutResults.Add(Result)
```

<a id="sym-386987"></a>

## UNiagaraValidationRule_HasEffectType::CheckValidity::__anon45dc85b21002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1150 · function

```
UNiagaraValidationRule_HasEffectType::CheckValidity::__anon45dc85b21002()
```

Лямбда AST · строки 1150–1155

```
1149 Захват лямбды — [SystemWeak, DefaultEffectTypeWeak]
1151 Если (SystemWeak.IsValid() && DefaultEffectTypeWeak.IsValid())
1153   Вызывает SystemWeak->SetEffectType(DefaultEffectTypeWeak.Get())
```

<a id="sym-386988"></a>

## UDEPRECATED_NiagaraValidationRule_CheckDeprecatedEmitters::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1162 · function

```
void UDEPRECATED_NiagaraValidationRule_CheckDeprecatedEmitters::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1162–1165

```
1163 Пустое тело функции.
```

<a id="sym-386989"></a>

## UNiagaraValidationRule_LWC::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1167 · function

```
void UNiagaraValidationRule_LWC::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 1167–1241

```
1169 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
1170 Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
1171 Если (!System.SupportsLargeWorldCoordinates())
1173   Завершает вызов без значения
1177 Объявляет — TArray<UNiagaraStackModuleItem*> AllModules;
1178 Вызывает AllModules.Append(NiagaraValidation::GetStackEntries<UNiagaraStackModuleItem>(Context.ViewModel->GetSystemStackViewModel()))
1179 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
1180 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
1182   Объявляет — const FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel->GetEmitterHandle()->GetEmitterData();
1183   Если (EmitterHandleModel->GetIsEnabled() && EmitterData && EmitterData->bLocalSpace == false)
1185     Вызывает AllModules.Append(NiagaraValidation::GetStackEntries<UNiagaraStackModuleItem>(EmitterHandleModel.Get().GetEmitterStackViewModel()))
1189 Перебор — for (UNiagaraStackModuleItem* Module : AllModules)
1191   Объявляет — TArray<UNiagaraStackFunctionInput*> StackInputs;
1192   Вызывает Module->GetParameterInputs(StackInputs)
1194   Перебор — for (UNiagaraStackFunctionInput* Input : StackInputs)
1196     Если (Input->GetInputType() == FNiagaraTypeDefinition::GetPositionDef())
1199       Если (Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Local)
1201         Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Warning, FText::Format(LOCTEXT("LocalPosInputSummary", "Input '{0}' set to absolute value"), Input->GetDisplayName()), LOCTEXT("LocalPosInputDescription", "Position attributes should never be set to an absolute values, because they will be offset when using large world coordinates.\nInstead, set them relative to a known position like Engine.Owner.Position."), Input);
1202         Вызывает Results.Add(Result)
1206       Если (Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic && Input->GetDynamicInputNode() && Settings->bEnforceStrictStackTypes)
1208         Если (UNiagaraScriptSource* DynamicInputSource = Cast<UNiagaraScriptSource>(Input->GetDynamicInputNode()->GetFunctionScriptSource()))
1210           Объявляет — TArray<FNiagaraVariable> OutNodes;
1211           Вызывает DynamicInputSource->NodeGraph->GetOutputNodeVariables(OutNodes)
1212           Перебор — for (const FNiagaraVariable& OutVariable : OutNodes)
1214             Если (OutVariable.GetType() == FNiagaraTypeDefinition::GetVec3Def())
1216               Объявляет — FTextFormat DescriptionFormat = LOCTEXT("VecDILinkedToPosInputDescription", "The position input {0} is linked to a dynamic input that outputs a vector.\nPlease use a dynamic input that outputs a position instead or explicitly convert the vector to a position type.");
1217               Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Warning, LOCTEXT("VecDILinkedToPosInputSummary", "Position input is linked to a vector output"), FText::Format(DescriptionFormat, Input->GetDisplayName()), Input);
1218               Вызывает Results.Add(Result)
1225       Если ((Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Linked || Input->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::LinkedShared) && Settings->bEnforceStrictStackTypes)
1228         Объявляет — FNiagaraVariable VectorVar(FNiagaraTypeDefinition::GetVec3Def(), Input->GetLinkedParameterValue().GetName());
1229         Объявляет — const UNiagaraGraph* NiagaraGraph = Input->GetInputFunctionCallNode().GetNiagaraGraph();
1232         Если (NiagaraGraph && NiagaraGraph->GetMetaData(VectorVar).IsSet())
1234           Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Warning, FText::Format(LOCTEXT("PositionLinkedVectorSummary", "Input '{0}' is linked to a vector attribute"), Input->GetDisplayName()), LOCTEXT("PositionLinkedVectorDescription", "Position types should only be linked to position attributes. In this case, it is linked to a vector attribute and the implicit conversion can cause problems with large world coordinates."), Input);
1235           Вызывает Results.Add(Result)
```

<a id="sym-386990"></a>

## UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1243 · function

```
void UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & Results) const
```

AST · строки 1243–1315

```
1246 Объявляет — UNiagaraStackModuleItem* SourceModule = Cast<UNiagaraStackModuleItem>(Context.Source);
1247 Если (SourceModule && SourceModule->GetIsEnabled() && SourceModule->GetEmitterViewModel())
1249   Объявляет — static const FName NAME_GPUCollisionType("GPU Collision Type");
1250   Объявляет — static const FName NAME_ZDepthQueryType("Z Depth Query Type");
1253   Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleModel : Context.ViewModel->GetEmitterHandleViewModels())
1255     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel->GetEmitterHandle()->GetEmitterData();
1256     Если (EmitterHandleModel->GetIsEnabled() && EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim && EmitterHandleModel->GetEmitterViewModel() == SourceModule->GetEmitterViewModel())
1259       Объявляет — TOptional<int32> GPUCollisionType = NiagaraValidation::GetModuleStaticInt32Value(SourceModule, NAME_GPUCollisionType);
1260       Если (!GPUCollisionType.IsSet() || GPUCollisionType.GetValue() != 0)
1262         Переходит к следующей итерации — continue;
1264       Объявляет — TOptional<int32> ZDepthQueryType = NiagaraValidation::GetModuleStaticInt32Value(SourceModule, NAME_ZDepthQueryType);
1265       Если (!ZDepthQueryType.IsSet() || ZDepthQueryType.GetValue() != 0)
1267         Переходит к следующей итерации — continue;
1271       Объявляет — TArray<UNiagaraStackRendererItem*> RendererItems = NiagaraValidation::GetStackEntries<UNiagaraStackRendererItem>(EmitterHandleModel->GetEmitterStackViewModel());
1272       Перебор — for (UNiagaraStackRendererItem* Renderer : RendererItems)
1274         Если (UNiagaraRendererProperties* RendererProperties = Renderer->GetRendererProperties())
1276           Объявляет — TArray<UMaterialInterface*> OutMaterials;
1277           Вызывает RendererProperties->GetUsedMaterials(nullptr, OutMaterials)
1278           Перебор — for (UMaterialInterface* Material : OutMaterials)
1280             Если (!Material)
1282               Переходит к следующей итерации — continue;
1285             Если (IsOpaqueOrMaskedBlendMode(*Material))
1287               Объявляет — FText Description = LOCTEXT("NoOpaqueRenderMaterialDescription", "This renderer uses a material with a masked or opaque blend mode, which writes to the depth buffer.\nThis will cause conflicts when the collision module also uses depth buffer collisions.");
1288               Объявляет — FNiagaraValidationResult Result(ENiagaraValidationSeverity::Warning, FText::Format(LOCTEXT("NoOpaqueRenderMaterialSummary", "Renderer '{0}' has an opaque material"), Renderer->GetDisplayName()), Description, Renderer);
1291               Объявляет — static const auto* CVarGenerateMeshDistanceFields = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GenerateMeshDistanceFields"));
1292               Если (CVarGenerateMeshDistanceFields != nullptr && CVarGenerateMeshDistanceFields->GetValueOnGameThread() > 0)
1294                 Объявляет — FNiagaraValidationFix& DisableRendererFix = Result.Fixes.AddDefaulted_GetRef();
1295                 Записывает в DisableRendererFix.Description значение LOCTEXT("SwitchCollisionFix", "Change collision type to distance fields")
1296                 Объявляет — TWeakObjectPtr<UNiagaraStackModuleItem> WeakSourceModule = SourceModule;
1298                 Записывает в DisableRendererFix.FixDelegate значение FNiagaraValidationFixDelegate::CreateLambda( [WeakSourceModule]() { if (UNiagaraStackModuleItem* CollisionModule = WeakSourceModule.Get()) { NiagaraValidation::SetModuleStaticInt32Value(CollisionModule, NAME_GPUCollisionType, 1); } })
1307               Вызывает Results.Add(Result)
```

<a id="sym-386991"></a>

## UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity::__anon45dc85b21102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1300 · function

```
UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity::__anon45dc85b21102()
```

Лямбда AST · строки 1300–1305

```
1299 Захват лямбды — [WeakSourceModule]
1301 Если (UNiagaraStackModuleItem* CollisionModule = WeakSourceModule.Get())
1303   Вызывает NiagaraValidation::SetModuleStaticInt32Value(CollisionModule, NAME_GPUCollisionType, 1)
```

<a id="sym-386992"></a>

## UNiagaraValidationRule_NoFixedDeltaTime::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1317 · function

```
void UNiagaraValidationRule_NoFixedDeltaTime::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1317–1349

```
1320 Если (UNiagaraStackModuleItem* SourceModule = Cast<UNiagaraStackModuleItem>(Context.Source))
1322   Если (SourceModule->GetIsEnabled())
1324     Объявляет — UNiagaraSystem& System = SourceModule->GetSystemViewModel()->GetSystem();
1325     Если (System.HasFixedTickDelta())
1327       Вызывает OutResults.Emplace( ENiagaraValidationSeverity::Warning, LOCTEXT("NoFixedDeltaTimeModule", "Module does not support fixed tick delta time"), LOCTEXT("NoFixedDeltaTimeModuleDetailed", "This system uses a fixed tick delta time, which means it might tick multiple times per frame or might skip ticks depending on the global tick rate.\nModules that depend on external assets such as render targets or collision data will NOT work correctly when their tick is different from the engine tick.\nConsider disabling the fixed tick delta time."), SourceModule )
1336 Иначе
1338   Объявляет — UNiagaraSystem& System = Context.ViewModel->GetSystem();
1339   Если (System.HasFixedTickDelta())
1341     Вызывает OutResults.Emplace( ENiagaraValidationSeverity::Error, LOCTEXT("NoFixedDeltaTime", "Effect type does not allow fixed tick delta time"), LOCTEXT("NoFixedDeltaTimeDetailed", "This system uses a fixed tick delta time, which means it might tick multiple times per frame or might skip ticks depending on the global tick rate.\nThe selected effect type does not allow fixed tick delta times."), NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()) )
```

<a id="sym-386993"></a>

## UNiagaraValidationRule_SimulationStageBudget::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1351 · function

```
void UNiagaraValidationRule_SimulationStageBudget::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1351–1420

```
1353 Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleModel : Context.ViewModel->GetEmitterHandleViewModels())
1356   Если ( EmitterHandleModel->GetIsEnabled() == false )
1358     Переходит к следующей итерации — continue;
1362   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleModel.Get().GetEmitterHandle()->GetEmitterData();
1363   Если (EmitterData == nullptr)
1365     Переходит к следующей итерации — continue;
1368   Если ( EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim )
1370     Переходит к следующей итерации — continue;
1373   Объявляет — int32 TotalIterations = 0;
1374   Объявляет — int32 TotalEnabledStages = 0;
1375   Перебор — for ( UNiagaraSimulationStageBase* SimStageBase : EmitterData->GetSimulationStages() )
1377     Объявляет — UNiagaraSimulationStageGeneric* SimStage = Cast<UNiagaraSimulationStageGeneric>(SimStageBase);
1378     Если ( SimStage == nullptr || SimStage->bEnabled == false )
1380       Переходит к следующей итерации — continue;
1383     Объявляет — const int32 StageNumIterations = SimStage->NumIterations.GetDefaultValue<int32>();
1384     Операция — ++TotalEnabledStages
1385     Обновляет TotalIterations операцией += с StageNumIterations
1386     Если ( bMaxIterationsPerStageEnabled && StageNumIterations > MaxIterationsPerStage)
1388       Объявляет — UNiagaraStackEmitterPropertiesItem* EmitterProperties = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel.Get().GetEmitterStackViewModel());
1389       Вызывает OutResults.Emplace( Severity, FText::Format(LOCTEXT("SimStageTooManyIterationsFormat", "Simulation Stage '{0}' has too many iterations"), FText::FromName(SimStage->SimulationStageName)), FText::Format(LOCTEXT("SimStageTooManyIterationsDetailedFormat", "Simulation Stage '{0}' has {1} iterations and we only allow {2}"), FText::FromName(SimStage->SimulationStageName), FText::AsNumber(StageNumIterations), FText::AsNumber(MaxIterationsPerStage)), EmitterProperties )
1398   Если ( bMaxTotalIterationsEnabled && TotalIterations > MaxTotalIterations )
1400     Объявляет — UNiagaraStackEmitterPropertiesItem* EmitterProperties = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel.Get().GetEmitterStackViewModel());
1401     Вызывает OutResults.Emplace( Severity, LOCTEXT("SimStageTooManyTotalIterationsFormat", "Emitter has too many total simulation stage iterations"), FText::Format(LOCTEXT("SimStageTooManyTotalIterationsDetailedFormat", "Emitter has {0} total simulation stage iterations and we only allow {1}"), FText::AsNumber(TotalIterations), FText::AsNumber(MaxTotalIterations)), EmitterProperties )
1409   Если ( bMaxSimulationStagesEnabled && TotalEnabledStages > MaxSimulationStages )
1411     Объявляет — UNiagaraStackEmitterPropertiesItem* EmitterProperties = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterHandleModel.Get().GetEmitterStackViewModel());
1412     Вызывает OutResults.Emplace( Severity, LOCTEXT("TooManySimStagesFormat", "Emitter has too many simulation stages"), FText::Format(LOCTEXT("TooManySimStagesDetailedFormat", "Emitter has {0} simulation stages active and we only allow {1}"), FText::AsNumber(TotalEnabledStages), FText::AsNumber(MaxSimulationStages)), EmitterProperties )
```

<a id="sym-386994"></a>

## UNiagaraValidationRule_TickDependencyCheck::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1422 · function

```
void UNiagaraValidationRule_TickDependencyCheck::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1422–1524

```
1424 Если (!bCheckActorComponentInterface && !bCheckCameraDataInterface && !bCheckSkeletalMeshInterface)
1426   Завершает вызов без значения
1429 Объявляет — UNiagaraSystem* NiagaraSystem = &Context.ViewModel->GetSystem();
1430 Если (!NiagaraSystem->bRequireCurrentFrameData)
1432   Завершает вызов без значения
1435 Если (EffectTypesToExclude.Contains(TSoftObjectPtr<UNiagaraEffectType>(NiagaraSystem->GetEffectType())))
1437   Завершает вызов без значения
1440 Объявляет — TSet<UNiagaraDataInterface*> VisitedDIs;
1441 Вызывает NiagaraSystem->ForEachScriptWithRuntimeData( [&](const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData) { for ( const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDI : ScriptRuntimeData->GetResolvedDataInterfaces()) { // Have we already encounted this DI? UNiagaraDataInterface* RuntimeDI = ResolvedDI.ResolvedDataInterface; if ( VisitedDIs.Contains(RuntimeDI) ) { continue; } VisitedDIs.Add(RuntimeDI); // Should we generate issues for this DI? bool bWarnTickDependency = false; if (UNiagaraDataInterfaceCamera* CameraDataInterface = Cast<UNiagaraDataInterfaceCamera>(RuntimeDI)) { bWarnTickDependency = bCheckCameraDataInterface && CameraDataInterface->bRequireCurrentFrameData; } else if (UNiagaraDataInterfaceSkeletalMesh* SkeletalMeshDataInterface = Cast<UNiagaraDataInterfaceSkeletalMesh>(RuntimeDI)) { bWarnTickDependency = bCheckSkeletalMeshInterface && SkeletalMeshDataInterface->bRequireCurrentFrameData; } else if (UNiagaraDataInterfaceActorComponent* ActorComponentDataInterface = Cast<UNiagaraDataInterfaceActorComponent>(RuntimeDI)) { bWarnTickDependency = bCheckActorComponentInterface && ActorComponentDataInterface->bRequireCurrentFrameData; } if (bWarnTickDependency == false) { continue; } // Generate issue UObject* StackObject = nullptr; if (ResolvedDI.ResolvedSourceEmitterName.Len() > 0) { for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterViewModel : Context.ViewModel->GetEmitterHandleViewModels()) { if (EmitterViewModel->GetName() == FName(ResolvedDI.ResolvedSourceEmitterName)) { StackObject = NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterViewModel->GetEmitterStackViewModel()); break; } } } else { StackObject = NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel()); } if (StackObject == nullptr) { continue; } const FText DIClassText = FText::FromName(RuntimeDI->GetClass()->GetFName()); const FText DIVariableText = FText::FromName(ResolvedDI.Name); FNiagaraValidationResult& ValiationResult = OutResults.Emplace_GetRef( Severity, LOCTEXT("TickDependencyCheckFormat", "Performance issue due to late ticking which may cause waits on the game thread."), FText::Format(LOCTEXT("TickDependencyCheckDetailedFormat", "'{0}' has a tick dependency that can removed by unchecking 'RequireCurrentFrameData' on the data interface.  This could introduce a frame of latency but will allow the system to execute immediatly in the frame.  Parameter Name '{1}'."), DIClassText, DIVariableText), StackObject ); ValiationResult.Fixes.Emplace( FNiagaraValidationFix( LOCTEXT("TickDependencyCheckFix", "Disable RequireCurrentFrameData in System Properties"), FNiagaraValidationFixDelegate::CreateLambda( [WeakNiagaraSystem=MakeWeakObjectPtr(NiagaraSystem)]() { if (UNiagaraSystem* Sys = WeakNiagaraSystem.Get()) { const FScopedTransaction Transaction(LOCTEXT("FixtSystemRequireCurrentFrameData", "System Require Current Frame Data Disabled")); Sys->Modify(); Sys->bRequireCurrentFrameData = false; } } ) ) ); } } )
```

<a id="sym-386995"></a>

## UNiagaraValidationRule_TickDependencyCheck::CheckValidity::__anon45dc85b21202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1443 · function

```
UNiagaraValidationRule_TickDependencyCheck::CheckValidity::__anon45dc85b21202(const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData)
```

Лямбда AST · строки 1443–1522

```
1442 Захват лямбды — [&]
1444 Перебор — for ( const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDI : ScriptRuntimeData->GetResolvedDataInterfaces())
1447   Объявляет — UNiagaraDataInterface* RuntimeDI = ResolvedDI.ResolvedDataInterface;
1448   Если ( VisitedDIs.Contains(RuntimeDI) )
1450     Переходит к следующей итерации — continue;
1452   Вызывает VisitedDIs.Add(RuntimeDI)
1455   Объявляет — bool bWarnTickDependency = false;
1456   Если (UNiagaraDataInterfaceCamera* CameraDataInterface = Cast<UNiagaraDataInterfaceCamera>(RuntimeDI))
1458     Записывает в bWarnTickDependency значение bCheckCameraDataInterface && CameraDataInterface->bRequireCurrentFrameData
1460   Иначе
1460     Если (UNiagaraDataInterfaceSkeletalMesh* SkeletalMeshDataInterface = Cast<UNiagaraDataInterfaceSkeletalMesh>(RuntimeDI))
1462       Записывает в bWarnTickDependency значение bCheckSkeletalMeshInterface && SkeletalMeshDataInterface->bRequireCurrentFrameData
1464     Иначе
1464       Если (UNiagaraDataInterfaceActorComponent* ActorComponentDataInterface = Cast<UNiagaraDataInterfaceActorComponent>(RuntimeDI))
1466         Записывает в bWarnTickDependency значение bCheckActorComponentInterface && ActorComponentDataInterface->bRequireCurrentFrameData
1468   Если (bWarnTickDependency == false)
1470     Переходит к следующей итерации — continue;
1474   Объявляет — UObject* StackObject = nullptr;
1475   Если (ResolvedDI.ResolvedSourceEmitterName.Len() > 0)
1477     Перебор — for (const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterViewModel : Context.ViewModel->GetEmitterHandleViewModels())
1479       Если (EmitterViewModel->GetName() == FName(ResolvedDI.ResolvedSourceEmitterName))
1481         Записывает в StackObject значение NiagaraValidation::GetStackEntry<UNiagaraStackEmitterPropertiesItem>(EmitterViewModel->GetEmitterStackViewModel())
1482         Выходит из ближайшего цикла или switch — break;
1486   Иначе
1488     Записывает в StackObject значение NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel())
1491   Если (StackObject == nullptr)
1493     Переходит к следующей итерации — continue;
1496   Объявляет — const FText DIClassText = FText::FromName(RuntimeDI->GetClass()->GetFName());
1497   Объявляет — const FText DIVariableText = FText::FromName(ResolvedDI.Name);
1498   Объявляет — FNiagaraValidationResult& ValiationResult = OutResults.Emplace_GetRef( Severity, LOCTEXT("TickDependencyCheckFormat", "Performance issue due to late ticking which may cause waits on the game thread."), FText::Format(LOCTEXT("TickDependencyCheckDetailedFormat", "'{0}' has a tick dependency that can removed by unchecking 'RequireCurrentFrameData' on the data interface.  This could introduce a frame of latency but will allow the system to execute immediatly in the frame.  Parameter Name '{1}'."), DIClassText, DIVariableText), StackObject );
1505   Вызывает ValiationResult.Fixes.Emplace( FNiagaraValidationFix( LOCTEXT("TickDependencyCheckFix", "Disable RequireCurrentFrameData in System Properties"), FNiagaraValidationFixDelegate::CreateLambda( [WeakNiagaraSystem=MakeWeakObjectPtr(NiagaraSystem)]() { if (UNiagaraSystem* Sys = WeakNiagaraSystem.Get()) { const FScopedTransaction Transaction(LOCTEXT("FixtSystemRequireCurrentFrameData", "System Require Current Frame Data Disabled")); Sys->Modify(); Sys->bRequireCurrentFrameData = false; } } ) ) )
```

<a id="sym-386996"></a>

## UNiagaraValidationRule_TickDependencyCheck::CheckValidity::__anon45dc85b21202::__anon45dc85b21302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1510 · function

```
UNiagaraValidationRule_TickDependencyCheck::CheckValidity::__anon45dc85b21202::__anon45dc85b21302()
```

Лямбда AST · строки 1510–1517

```
1509 Захват лямбды — [WeakNiagaraSystem=MakeWeakObjectPtr(NiagaraSystem)]
1511 Если (UNiagaraSystem* Sys = WeakNiagaraSystem.Get())
1513   Объявляет — const FScopedTransaction Transaction(LOCTEXT("FixtSystemRequireCurrentFrameData", "System Require Current Frame Data Disabled"));
1514   Вызывает Sys->Modify()
1515   Записывает в Sys->bRequireCurrentFrameData значение false
```

<a id="sym-386997"></a>

## UNiagaraValidationRule_UserDataInterfaces::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1526 · function

```
void UNiagaraValidationRule_UserDataInterfaces::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1526–1569

```
1528 Объявляет — UNiagaraSystem* NiagaraSystem = &Context.ViewModel->GetSystem();
1529 Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = NiagaraSystem->GetExposedParameters();
1530 Если (ExposedParameters.GetDataInterfaces().Num() == 0)
1532   Завершает вызов без значения
1535 Объявляет — UObject* StackObject = NiagaraValidation::GetStackEntry<UNiagaraStackSystemPropertiesItem>(Context.ViewModel->GetSystemStackViewModel());
1536 Перебор — for (const FNiagaraVariableWithOffset& Variable : ExposedParameters.ReadParameterVariables())
1538   Если (Variable.IsDataInterface() == false)
1540     Переходит к следующей итерации — continue;
1543   Объявляет — UClass* DIClass = Variable.GetType().GetClass();
1544   Если (BannedDataInterfaces.Num() > 0 && !BannedDataInterfaces.Contains(DIClass))
1546     Переходит к следующей итерации — continue;
1550   Если (AllowDataInterfaces.Num() > 0 && AllowDataInterfaces.Contains(DIClass))
1552     Переходит к следующей итерации — continue;
1555   Если (bOnlyIncludeExposedUObjects && !NiagaraValidation::StructContainsUObjectProperty(DIClass))
1557     Переходит к следующей итерации — continue;
1560   Объявляет — const FText DIClassText = FText::FromName(DIClass->GetFName());
1561   Объявляет — const FText VariableText = FText::FromName(Variable.GetName());
1562   Вызывает OutResults.Emplace( Severity, FText::Format(LOCTEXT("UserDataInterfaceFormat", "User DataInterface '{0}' should be removed."), VariableText), FText::Format(LOCTEXT("UserDataInterfaceDetailedFormat", "DataInterface '{0}' type '{1}' may cause issues when exposed to UEFN and reduce performance when creating an instance.  Consider moving to system level and use object parameter binding on the data interface instead."), VariableText, DIClassText), StackObject )
```

<a id="sym-386998"></a>

## UNiagaraValidationRule_SingletonModule::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1571 · function

```
void UNiagaraValidationRule_SingletonModule::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1571–1617

```
1574 Если (UNiagaraStackModuleItem* SourceModule = Cast<UNiagaraStackModuleItem>(Context.Source))
1576   Если (SourceModule->GetIsEnabled())
1578     Объявляет — UNiagaraScript* ModuleScript = SourceModule->GetModuleNode().FunctionScript;
1579     Объявляет — TArray<UNiagaraStackModuleItem*> StackModuleItems = NiagaraValidation::GetAllStackEntriesInSystem<UNiagaraStackModuleItem>(Context.ViewModel);
1580     Перебор — for (UNiagaraStackModuleItem* Module : StackModuleItems)
1583       Если (Module && Module != SourceModule && Module->GetIsEnabled() && Module->GetModuleNode().FunctionScript == ModuleScript && SourceModule->GetEmitterViewModel().Get() == Module->GetEmitterViewModel().Get())
1585         Если (bCheckDetailedUsageContext)
1587           Объявляет — ENiagaraScriptUsage ModuleAUsage = FNiagaraStackGraphUtilities::GetOutputNodeUsage(SourceModule->GetModuleNode());
1588           Объявляет — ENiagaraScriptUsage ModuleBUsage = FNiagaraStackGraphUtilities::GetOutputNodeUsage(Module->GetModuleNode());
1589           Если (ModuleAUsage != ModuleBUsage)
1591             Переходит к следующей итерации — continue;
1594         Вызывает OutResults.Emplace_GetRef( Severity, LOCTEXT("SingletonModuleError", "Module can only be used once per stack"), LOCTEXT("SingletonModuleErrorDetailed", "This module is intended to be used as a singleton, so only once per emitter or system stack.\nThis is usually the case when there is a data dependency between modules because they share written attributes."), SourceModule ).Fixes.Emplace( FNiagaraValidationFix( LOCTEXT("SingletonModuleErrorFix", "Disable module"), FNiagaraValidationFixDelegate::CreateLambda( [WeakSourceModule=MakeWeakObjectPtr(SourceModule)]() { if (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get()) { StackModule->SetEnabled(false); } } ) ) )
```

<a id="sym-386999"></a>

## UNiagaraValidationRule_SingletonModule::CheckValidity::__anon45dc85b21402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1604 · function

```
UNiagaraValidationRule_SingletonModule::CheckValidity::__anon45dc85b21402()
```

Лямбда AST · строки 1604–1609

```
1603 Захват лямбды — [WeakSourceModule=MakeWeakObjectPtr(SourceModule)]
1605 Если (UNiagaraStackModuleItem* StackModule = WeakSourceModule.Get())
1607   Вызывает StackModule->SetEnabled(false)
```

<a id="sym-387000"></a>

## UNiagaraValidationRule_NoMapForOnCpu::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraValidationRules.cpp, строка 1619 · function

```
void UNiagaraValidationRule_NoMapForOnCpu::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

AST · строки 1619–1680

```
1622 Объявляет — TArray<UNiagaraStackModuleItem*> AllModules;
1623 Вызывает AllModules.Append(NiagaraValidation::GetStackEntries<UNiagaraStackModuleItem>(Context.ViewModel->GetSystemStackViewModel()))
1624 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = Context.ViewModel->GetEmitterHandleViewModels();
1625 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
1627   Если (EmitterHandleModel->GetIsEnabled())
1629     Вызывает AllModules.Append(NiagaraValidation::GetStackEntries<UNiagaraStackModuleItem>(EmitterHandleModel.Get().GetEmitterStackViewModel()))
1633 Перебор — for (UNiagaraStackModuleItem* Module : AllModules)
1635   Объявляет — ENiagaraScriptUsage ScriptUsage = Module->GetOutputNode()->GetUsage();
1636   Объявляет — FNiagaraEmitterViewModel* EmitterViewModel = Module->GetEmitterViewModel().Get();
1637   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel ? EmitterViewModel->GetEmitter().GetEmitterData() : nullptr;
1638   Если (!EmitterData)
1640     Переходит к следующей итерации — continue;
1643   Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim && FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(ScriptUsage) == ENiagaraScriptContextStaticSwitch::Particle)
1646     Переходит к следующей итерации — continue;
1649   Если (UNiagaraGraph* Graph = Module->GetModuleNode().GetCalledGraph())
1651     Объявляет — FObjectKey GraphKey(Graph);
1652     Объявляет — FGraphCheckResult& CheckResult = CachedResults.FindOrAdd(GraphKey);
1653     Если (CheckResult.ChangeID != Graph->GetChangeID())
1655       Записывает в CheckResult.ChangeID значение Graph->GetChangeID()
1656       Записывает в CheckResult.bContainsMapForNode значение false
1658       Объявляет — TArray<UNiagaraNode*> TraversalNodes;
1659       Вызывает Graph->BuildTraversal(TraversalNodes, ENiagaraScriptUsage::Module, FGuid())
1660       Перебор — for (UNiagaraNode* TraversalNode : TraversalNodes)
1662         Если (TraversalNode->IsA<UNiagaraNodeParameterMapFor>() || TraversalNode->IsA<UNiagaraNodeParameterMapForWithContinue>())
1664           Записывает в CheckResult.bContainsMapForNode значение true
1665           Выходит из ближайшего цикла или switch — break;
1669     Если (CheckResult.bContainsMapForNode)
1671       Вызывает OutResults.Emplace( Severity, LOCTEXT("NoMapForOnCpu", "Map for node doesn't work in cpu scripts"), LOCTEXT("NoMapForOnCpuDetailed", "This module contains a map for node, which does not work yet for cpu scripts.\nMap for nodes only work in particle gpu scripts. System and emitter scripts always run on the cpu."), Module )
```

