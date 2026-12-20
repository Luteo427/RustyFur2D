# Записи 522001–523000

[По модулям](README.md) · [Предыдущий том](symbols-0522.md) · [Следующий том](symbols-0524.md)

<a id="sym-522001"></a>

## SGraphNodeFloatConstant::OnSpinBoxValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 163 · function

```
void SGraphNodeFloatConstant::OnSpinBoxValueChanged(float Value)
```

AST · строки 163–167

```
165 Записывает в NodeFloatConstant->Value значение Value
166 Вызывает NodeFloatConstant->GetCustomizableObjectGraph()->GetOuter()->MarkPackageDirty()
```

<a id="sym-522002"></a>

## SGraphNodeFloatConstant::OnSpinBoxValueCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 170 · function

```
void SGraphNodeFloatConstant::OnSpinBoxValueCommitted(float Value,ETextCommit::Type)
```

AST · строки 170–174

```
172 Записывает в NodeFloatConstant->Value значение Value
173 Вызывает NodeFloatConstant->GetCustomizableObjectGraph()->GetOuter()->MarkPackageDirty()
```

<a id="sym-522003"></a>

## SGraphNodeFloatConstant::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 27 · function

```
SGraphNodeFloatConstant::SLATE_BEGIN_ARGS(SGraphNodeFloatConstant)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-522004"></a>

## SGraphNodeFloatConstant::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 29 · prototype

```
SGraphNodeFloatConstant::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-522005"></a>

## SGraphNodeFloatConstant::SGraphNodeFloatConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 31 · function

```
SGraphNodeFloatConstant::SGraphNodeFloatConstant()
```

AST · строки 31–31

```
31 Инициализирует — : SCustomizableObjectNode()
31 Пустое тело функции.
```

<a id="sym-522006"></a>

## SGraphNodeFloatConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 34 · prototype

```
void SGraphNodeFloatConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521993)

Комментарий исходника

```
Builds the SGraphNodeFloatConstant when needed
```

<a id="sym-522007"></a>

## SGraphNodeFloatConstant::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 37 · prototype

```
void SGraphNodeFloatConstant::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0522.md#sym-521994)

Комментарий исходника

```
Calls the needed functions to build the SGraphNode widgets
```

<a id="sym-522008"></a>

## SGraphNodeFloatConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 40 · prototype

```
void SGraphNodeFloatConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0522.md#sym-521995)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-522009"></a>

## SGraphNodeFloatConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 41 · prototype

```
void SGraphNodeFloatConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0522.md#sym-521999)

<a id="sym-522010"></a>

## SGraphNodeFloatConstant::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 42 · function

```
bool SGraphNodeFloatConstant::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-522011"></a>

## SGraphNodeFloatConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 45 · prototype

```
void SGraphNodeFloatConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0522.md#sym-521996)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-522012"></a>

## SGraphNodeFloatConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 46 · prototype

```
ECheckBoxState SGraphNodeFloatConstant::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521997)

<a id="sym-522013"></a>

## SGraphNodeFloatConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 47 · prototype

```
const FSlateBrush * SGraphNodeFloatConstant::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521998)

<a id="sym-522014"></a>

## SGraphNodeFloatConstant::OnSpinBoxValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 52 · prototype

```
void SGraphNodeFloatConstant::OnSpinBoxValueChanged(float Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522001)

Комментарий исходника

```
Callback for the OnValueChanged of the SpinBox
```

<a id="sym-522015"></a>

## SGraphNodeFloatConstant::OnSpinBoxValueCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 55 · prototype

```
void SGraphNodeFloatConstant::OnSpinBoxValueCommitted(float Value,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0523.md#sym-522002)

Комментарий исходника

```
Callback for the OnValueCommited of the SpinBox
```

<a id="sym-522016"></a>

## UCustomizableObjectNodeFloatConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 73 · prototype

```
UE_API FText UCustomizableObjectNodeFloatConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521988)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522017"></a>

## UCustomizableObjectNodeFloatConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 74 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeFloatConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521989)

<a id="sym-522018"></a>

## UCustomizableObjectNodeFloatConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 75 · prototype

```
UE_API FText UCustomizableObjectNodeFloatConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521990)

<a id="sym-522019"></a>

## UCustomizableObjectNodeFloatConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 78 · prototype

```
UE_API void UCustomizableObjectNodeFloatConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521987)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522020"></a>

## UCustomizableObjectNodeFloatConstant::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 79 · function

```
bool UCustomizableObjectNodeFloatConstant::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-522021"></a>

## UCustomizableObjectNodeFloatConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 80 · prototype

```
UE_API void UCustomizableObjectNodeFloatConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521991)

<a id="sym-522022"></a>

## UCustomizableObjectNodeFloatConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.h, строка 83 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeFloatConstant::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0522.md#sym-521992)

Комментарий исходника

```
Creates the SGraph Node widget for the thumbnail
```

<a id="sym-522023"></a>

## UCustomizableObjectNodeFloatParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.cpp, строка 17 · function

```
void UCustomizableObjectNodeFloatParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–26

```
19 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
20 Если ( PropertyThatChanged && (PropertyThatChanged->GetName() == TEXT("DescriptionImage") || PropertyThatChanged->GetName() == TEXT("Name")) )
22   Вызывает ReconstructNode()
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522024"></a>

## UCustomizableObjectNodeFloatParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.cpp, строка 29 · function

```
void UCustomizableObjectNodeFloatParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 29–45

```
31 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
33 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::RemovedParameterDecorations)
35   Вызывает ReconstructNode()
37 Иначе
37   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
39     Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
41       Записывает в Pin->PinName значение TEXT("Float")
42       Записывает в Pin->PinFriendlyName значение LOCTEXT("Float_Pin_Category", "Float")
```

<a id="sym-522025"></a>

## UCustomizableObjectNodeFloatParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.cpp, строка 48 · function

```
FName UCustomizableObjectNodeFloatParameter::GetCategory() const
```

AST · строки 48–51

```
50 Возвращает UEdGraphSchema_CustomizableObject::PC_Float
```

<a id="sym-522026"></a>

## FCustomizableObjectNodeFloatDescription::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.h, строка 24 · prototype

```
FCustomizableObjectNodeFloatDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-522027"></a>

## UCustomizableObjectNodeFloatParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.h, строка 41 · prototype

```
UE_API void UCustomizableObjectNodeFloatParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522023)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522028"></a>

## UCustomizableObjectNodeFloatParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.h, строка 44 · prototype

```
UE_API void UCustomizableObjectNodeFloatParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522024)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522029"></a>

## UCustomizableObjectNodeFloatParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatParameter.h, строка 47 · prototype

```
UE_API FName UCustomizableObjectNodeFloatParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522025)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-522030"></a>

## UCustomizableObjectNodeFloatSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatSwitch.cpp, строка 13 · function

```
void UCustomizableObjectNodeFloatSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–19

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Float
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-522031"></a>

## UCustomizableObjectNodeFloatSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatSwitch.h, строка 20 · prototype

```
void UCustomizableObjectNodeFloatSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522030)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-522032"></a>

## UCustomizableObjectNodeFloatVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatVariation.cpp, строка 12 · function

```
void UCustomizableObjectNodeFloatVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 12–26

```
14 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
16 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeVariationSerializationIssue)
18   Перебор — for (const FCustomizableObjectFloatVariation& OldVariation : Variations_DEPRECATED)
20     Объявляет — FCustomizableObjectVariation Variation;
21     Записывает в Variation.Tag значение OldVariation.Tag
23     Вызывает VariationsData.Add(Variation)
```

<a id="sym-522033"></a>

## UCustomizableObjectNodeFloatVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatVariation.cpp, строка 29 · function

```
FName UCustomizableObjectNodeFloatVariation::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает UEdGraphSchema_CustomizableObject::PC_Float
```

<a id="sym-522034"></a>

## UCustomizableObjectNodeFloatVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatVariation.h, строка 25 · prototype

```
UE_API void UCustomizableObjectNodeFloatVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522032)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522035"></a>

## UCustomizableObjectNodeFloatVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatVariation.h, строка 28 · prototype

```
UE_API FName UCustomizableObjectNodeFloatVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522033)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-522036"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 17 · function

```
FText UCustomizableObjectNodeGroupProjectorParameter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Group_Projector_Parameter_Tooltip", "Projects one or many textures to all children in the group it's connected to. It modifies only the materials that define a specific material asset texture parameter.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("Group_Projector_Parameter_Tooltip", "Projects one or many textures to all children in the group it's connected to. It modifies only the materials that define a specific material asset texture parameter.")
```

<a id="sym-522037"></a>

## UCustomizableObjectNodeGroupProjectorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 23 · function

```
void UCustomizableObjectNodeGroupProjectorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 23–47

```
25 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
27 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::GroupProjectorPinTypeAdded)
29   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
31     Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_GroupProjector
34 Иначе
34   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::GroupProjectorImagePinRemoved)
36     Вызывает ReconstructNode()
38   Иначе
38     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
41       Если (UEdGraphPin* Pin = FindPin(TEXT("Projector")))
43         Записывает в Pin->PinName значение TEXT("Group Projector")
44         Записывает в Pin->PinFriendlyName значение LOCTEXT("Group_Projector_Pin_Category", "Group Projector")
```

<a id="sym-522038"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 50 · function

```
FName UCustomizableObjectNodeGroupProjectorParameter::GetCategory() const
```

AST · строки 50–53

```
52 Возвращает UEdGraphSchema_CustomizableObject::PC_GroupProjector
```

<a id="sym-522039"></a>

## UCustomizableObjectNodeGroupProjectorParameter::OutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 56 · function

```
UEdGraphPin & UCustomizableObjectNodeGroupProjectorParameter::OutputPin() const
```

Границы Ctags · строки 56–61

```
58 Объявляет — const FName Type = UEdGraphSchema_CustomizableObject::PC_GroupProjector;
59 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(Type);
60 Возвращает *FindPin(PinName)
```

<a id="sym-522040"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetOptionTexturesFromTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 64 · function

```
TArray<FGroupProjectorParameterImage> UCustomizableObjectNodeGroupProjectorParameter::GetOptionTexturesFromTable() const
```

AST · строки 64–108

```
66 Объявляет — TArray<FGroupProjectorParameterImage> ArrayResult;
68 Если (OptionTexturesDataTable == nullptr)
70   Возвращает ArrayResult
73 Объявляет — TArray<FName> ArrayRowName = OptionTexturesDataTable->GetRowNames();
75 Объявляет — FProperty* PropertyTexturePath = OptionTexturesDataTable->FindTableProperty(DataTableTextureColumnName);
77 Если (PropertyTexturePath == nullptr)
79   Вызывает UE_LOGF(LogMutable, Warning, "WARNING: No column found with texture path information to load projection textures")
80   Возвращает ArrayResult
83 Объявляет — int32 NameIndex = 0;
85 Цикл — for (TMap<FName, uint8*>::TConstIterator RowIt = OptionTexturesDataTable->GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
87   Объявляет — uint8* RowData = RowIt.Value();
88   Объявляет — FString PropertyValue(TEXT(""));
89   Вызывает PropertyTexturePath->ExportText_InContainer(0, PropertyValue, RowData, RowData, nullptr, PPF_None)
90   Объявляет — UTexture2D* Texture = UE::Mutable::Private::LoadObject<UTexture2D>(nullptr, *PropertyValue);
92   Если (Texture == nullptr)
94     Вызывает UE_LOGF(LogMutable, Warning, "WARNING: Unable to load texture %ls", *PropertyValue)
96   Иначе
98     Объявляет — FGroupProjectorParameterImage GroupProjectorParameterImage;
99     Записывает в GroupProjectorParameterImage.OptionName значение ArrayRowName[NameIndex].ToString()
100     Записывает в GroupProjectorParameterImage.OptionTexture значение Texture
101     Вызывает ArrayResult.Add(GroupProjectorParameterImage)
104   Операция — NameIndex++
107 Возвращает ArrayResult
```

<a id="sym-522041"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetFinalOptionTexturesNoRepeat

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.cpp, строка 111 · function

```
TArray<FGroupProjectorParameterImage> UCustomizableObjectNodeGroupProjectorParameter::GetFinalOptionTexturesNoRepeat() const
```

AST · строки 111–134

```
113 Объявляет — TArray<FGroupProjectorParameterImage> ArrayDataTable = GetOptionTexturesFromTable();
115 Цикл — for (int32 i = 0; i < OptionTextures.Num(); ++i)
117   Объявляет — bool AlreadyAdded = false;
118   Цикл — for (int32 j = 0; j < ArrayDataTable.Num(); ++j)
120     Если (OptionTextures[i].OptionName == ArrayDataTable[j].OptionName)
122       Записывает в AlreadyAdded значение true
123       Выходит из ближайшего цикла или switch — break;
127   Если (!AlreadyAdded)
129     Вызывает ArrayDataTable.Add(OptionTextures[i])
133 Возвращает ArrayDataTable
```

<a id="sym-522042"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 90 · prototype

```
UE_API FText UCustomizableObjectNodeGroupProjectorParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522036)

Комментарий исходника

```
EdGraphNode interface.
```

<a id="sym-522043"></a>

## UCustomizableObjectNodeGroupProjectorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 93 · prototype

```
UE_API void UCustomizableObjectNodeGroupProjectorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522037)

Комментарий исходника

```
UCustomizableObjectNode interface.
```

<a id="sym-522044"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 96 · prototype

```
UE_API FName UCustomizableObjectNodeGroupProjectorParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522038)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-522045"></a>

## UCustomizableObjectNodeGroupProjectorParameter::OutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 99 · prototype

```
UE_API UEdGraphPin & UCustomizableObjectNodeGroupProjectorParameter::OutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522039)

Комментарий исходника

```
Own interface
```

<a id="sym-522046"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetOptionTexturesFromTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 102 · prototype

```
UE_API TArray<FGroupProjectorParameterImage> UCustomizableObjectNodeGroupProjectorParameter::GetOptionTexturesFromTable() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522040)

Комментарий исходника

```
Return array with the sticker name and UTexture2D for projection
```

<a id="sym-522047"></a>

## UCustomizableObjectNodeGroupProjectorParameter::GetFinalOptionTexturesNoRepeat

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeGroupProjectorParameter.h, строка 106 · prototype

```
UE_API TArray<FGroupProjectorParameterImage> UCustomizableObjectNodeGroupProjectorParameter::GetFinalOptionTexturesNoRepeat() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522041)

Комментарий исходника

```
Returns the final option images without repeated elements in the option names,
the data table has preference over elements in the OptionTextures array
```

<a id="sym-522048"></a>

## UCustomizableObjectNodeLayoutBlocks::UCustomizableObjectNodeLayoutBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.cpp, строка 22 · function

```
UCustomizableObjectNodeLayoutBlocks::UCustomizableObjectNodeLayoutBlocks()
```

AST · строки 22–26

```
23 Инициализирует — : Super()
25 Записывает в Layout значение CreateDefaultSubobject<UCustomizableObjectLayout>(FName("CustomizableObjectLayout"))
```

<a id="sym-522049"></a>

## UCustomizableObjectNodeLayoutBlocks::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.cpp, строка 29 · function

```
void UCustomizableObjectNodeLayoutBlocks::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 29–37

```
31 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
33 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::RemoveNodeLayout)
35   Вызывает DestroyNode()
```

<a id="sym-522050"></a>

## UCustomizableObjectNodeLayoutBlocks::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.cpp, строка 40 · function

```
void UCustomizableObjectNodeLayoutBlocks::Serialize(FArchive & Ar)
```

AST · строки 40–63

```
42 Вызывает Super::Serialize(Ar)
44 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
46 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::LayoutClassAdded)
48   Вызывает Layout->SetGridSize(GridSize_DEPRECATED)
49   Вызывает Layout->SetMaxGridSize(MaxGridSize_DEPRECATED)
50   Записывает в Layout->Blocks значение Blocks_DEPRECATED
51   Записывает в Layout->PackingStrategy значение PackingStrategy_DEPRECATED
53   Если (Layout->GetGridSize() == FIntPoint::ZeroValue)
55     Вызывает Layout->SetGridSize(FIntPoint(4))
58   Если (Layout->GetMaxGridSize() == FIntPoint::ZeroValue)
60     Вызывает Layout->SetMaxGridSize(FIntPoint(4))
```

<a id="sym-522051"></a>

## UCustomizableObjectNodeLayoutBlocks::UCustomizableObjectNodeLayoutBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.h, строка 29 · prototype

```
UE_API UCustomizableObjectNodeLayoutBlocks::UCustomizableObjectNodeLayoutBlocks()
```

[Разбор связанной реализации](symbols-0523.md#sym-522048)

<a id="sym-522052"></a>

## UCustomizableObjectNodeLayoutBlocks::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.h, строка 48 · prototype

```
UE_API void UCustomizableObjectNodeLayoutBlocks::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0523.md#sym-522050)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522053"></a>

## UCustomizableObjectNodeLayoutBlocks::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeLayoutBlocks.h, строка 51 · prototype

```
UE_API void UCustomizableObjectNodeLayoutBlocks::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522049)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522054"></a>

## UCustomizableObjectNodeMacroInstanceRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 16 · function

```
bool UCustomizableObjectNodeMacroInstanceRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 16–22

```
18 Объявляет — const UCustomizableObjectNodeMacroInstancePinData* PinDataOldPin = Cast<UCustomizableObjectNodeMacroInstancePinData>(Node.GetPinData(OldPin));
19 Объявляет — const UCustomizableObjectNodeMacroInstancePinData* PinDataNewPin = Cast<UCustomizableObjectNodeMacroInstancePinData>(Node.GetPinData(NewPin));
21 Возвращает PinDataOldPin->VariableId == PinDataNewPin->VariableId && OldPin.PinType.PinCategory == NewPin.PinType.PinCategory
```

<a id="sym-522055"></a>

## UCustomizableObjectNodeMacroInstanceRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 25 · function

```
void UCustomizableObjectNodeMacroInstanceRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 25–47

```
27 Перебор — for (UEdGraphPin* OldPin : OldPins)
29   Объявляет — bool bFound = false;
31   Перебор — for (UEdGraphPin* NewPin : NewPins)
33     Если (Equal(Node, *OldPin, *NewPin))
35       Записывает в bFound значение true
37       Вызывает PinsToRemap.Add(OldPin, NewPin)
38       Выходит из ближайшего цикла или switch — break;
42   Если (!bFound && OldPin->LinkedTo.Num())
44     Вызывает PinsToOrphan.Add(OldPin)
```

<a id="sym-522056"></a>

## UCustomizableObjectNodeMacroInstance::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 50 · function

```
UCustomizableObjectNodeMacroInstanceRemapPins * UCustomizableObjectNodeMacroInstance::CreateRemapPinsDefault() const
```

AST · строки 50–53

```
52 Возвращает NewObject<UCustomizableObjectNodeMacroInstanceRemapPins>()
```

<a id="sym-522057"></a>

## UCustomizableObjectNodeMacroInstance::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 56 · function

```
FText UCustomizableObjectNodeMacroInstance::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 56–69

```
58 Если (TitleType == ENodeTitleType::ListView || !ParentMacro)
60   Возвращает LOCTEXT("MacroInstanceNodeTitle", "Macro Instance")
62 Иначе
64   Объявляет — FFormatNamedArguments Args;
65   Вызывает Args.Add(TEXT("MacroInstanceName"), FText::FromName(ParentMacro->Name))
67   Возвращает FText::Format(LOCTEXT("MeshSection_Title", "{MacroInstanceName}\nMacro Instance"), Args)
```

<a id="sym-522058"></a>

## UCustomizableObjectNodeMacroInstance::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 72 · function

```
FText UCustomizableObjectNodeMacroInstance::GetTooltipText() const
```

AST · строки 72–81

```
74 Если (ParentMacroLibrary && ParentMacro)
76   Объявляет — FString Tooltip = ParentMacro->Name.ToString() + ":\n" + ParentMacro->Description;
77   Возвращает FText::FromString(Tooltip)
80 Возвращает LOCTEXT("MacroInstanceNodeTooltip", "Macro Instance")
```

<a id="sym-522059"></a>

## UCustomizableObjectNodeMacroInstance::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 84 · function

```
FLinearColor UCustomizableObjectNodeMacroInstance::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.15f, 0.15f, 0.15f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FLinearColor(0.15f, 0.15f, 0.15f)
```

<a id="sym-522060"></a>

## UCustomizableObjectNodeMacroInstance::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 90 · function

```
bool UCustomizableObjectNodeMacroInstance::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-522061"></a>

## UCustomizableObjectNodeMacroInstance::GetJumpTargetForDoubleClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 96 · function

```
UObject * UCustomizableObjectNodeMacroInstance::GetJumpTargetForDoubleClick() const
```

AST · строки 96–104

```
98 Если (ParentMacroLibrary && ParentMacro)
100   Возвращает ParentMacroLibrary
103 Возвращает nullptr
```

<a id="sym-522062"></a>

## UCustomizableObjectNodeMacroInstance::CanJumpToDefinition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 107 · function

```
bool UCustomizableObjectNodeMacroInstance::CanJumpToDefinition() const
```

AST · строки 107–110

```
109 Возвращает ParentMacroLibrary && ParentMacro
```

<a id="sym-522063"></a>

## UCustomizableObjectNodeMacroInstance::JumpToDefinition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 113 · function

```
void UCustomizableObjectNodeMacroInstance::JumpToDefinition() const
```

AST · строки 113–126

```
116 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GetJumpTargetForDoubleClick())
119 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(ParentMacroLibrary, false);
122 Если (FCustomizableObjectMacroLibraryEditor* Editor = static_cast<FCustomizableObjectMacroLibraryEditor*>(AssetEditor))
124   Вызывает Editor->SetSelectedMacro(ParentMacro, true)
```

<a id="sym-522064"></a>

## UCustomizableObjectNodeMacroInstance::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 129 · function

```
void UCustomizableObjectNodeMacroInstance::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 129–143

```
131 Если (ParentMacroLibrary && ParentMacro)
133   Перебор — for (const UCustomizableObjectMacroInputOutput* Variable : ParentMacro->InputOutputs)
135     Объявляет — EEdGraphPinDirection PinDirection = Variable->Type == ECOMacroIOType::COMVT_Input ? EEdGraphPinDirection::EGPD_Input : EEdGraphPinDirection::EGPD_Output;
136     Объявляет — UCustomizableObjectNodeMacroInstancePinData* PinData = NewObject<UCustomizableObjectNodeMacroInstancePinData>(this);
137     Записывает в PinData->VariableId значение Variable->UniqueId
139     Объявляет — const FName PinName = Variable->Name;
140     Вызывает CustomCreatePin(PinDirection, Variable->PinCategoryType, PinName, FText::FromName(PinName), PinData)
```

<a id="sym-522065"></a>

## UCustomizableObjectNodeMacroInstance::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 146 · function

```
void UCustomizableObjectNodeMacroInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 146–157

```
148 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
150 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
152 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeMacroInstance, ParentMacroLibrary))
154   Записывает в ParentMacro значение nullptr
155   Вызывает ReconstructNode()
```

<a id="sym-522066"></a>

## UCustomizableObjectNodeMacroInstance::GetMacroTunnelPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.cpp, строка 160 · function

```
UEdGraphPin * UCustomizableObjectNodeMacroInstance::GetMacroTunnelPin(ECOMacroIOType IONodeType,const FName & PinName) const
```

AST · строки 160–175

```
162 Объявляет — UEdGraphPin* MacroIOPin = nullptr;
164 Если (ParentMacroLibrary && ParentMacro)
167   Объявляет — EEdGraphPinDirection PinDirection = IONodeType == ECOMacroIOType::COMVT_Input ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input;
168   Объявляет — const UCustomizableObjectNodeTunnel* OutputNode = ParentMacro->GetIONode(IONodeType);
169   Вызывает check(OutputNode)
171   Записывает в MacroIOPin значение OutputNode->FindPin(PinName, PinDirection)
174 Возвращает (MacroIOPin && !MacroIOPin->bOrphanedPin) ? MacroIOPin : nullptr
```

<a id="sym-522067"></a>

## UCustomizableObjectNodeMacroInstanceRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 36 · prototype

```
bool UCustomizableObjectNodeMacroInstanceRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522054)

Комментарий исходника

```
Specific method to decide when two pins are equal
```

<a id="sym-522068"></a>

## UCustomizableObjectNodeMacroInstanceRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 39 · prototype

```
void UCustomizableObjectNodeMacroInstanceRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0523.md#sym-522055)

Комментарий исходника

```
Method to use in the RemapPins step of the node reconstruction process
```

<a id="sym-522069"></a>

## UCustomizableObjectNodeMacroInstance::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 61 · prototype

```
UE_API FText UCustomizableObjectNodeMacroInstance::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522057)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522070"></a>

## UCustomizableObjectNodeMacroInstance::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 62 · prototype

```
UE_API FText UCustomizableObjectNodeMacroInstance::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522058)

<a id="sym-522071"></a>

## UCustomizableObjectNodeMacroInstance::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 63 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeMacroInstance::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522059)

<a id="sym-522072"></a>

## UCustomizableObjectNodeMacroInstance::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 64 · prototype

```
UE_API bool UCustomizableObjectNodeMacroInstance::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522060)

<a id="sym-522073"></a>

## UCustomizableObjectNodeMacroInstance::GetJumpTargetForDoubleClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 65 · prototype

```
UE_API UObject * UCustomizableObjectNodeMacroInstance::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522061)

<a id="sym-522074"></a>

## UCustomizableObjectNodeMacroInstance::CanJumpToDefinition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 66 · prototype

```
UE_API bool UCustomizableObjectNodeMacroInstance::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522062)

<a id="sym-522075"></a>

## UCustomizableObjectNodeMacroInstance::JumpToDefinition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 67 · prototype

```
UE_API void UCustomizableObjectNodeMacroInstance::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522063)

<a id="sym-522076"></a>

## UCustomizableObjectNodeMacroInstance::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 70 · prototype

```
UE_API void UCustomizableObjectNodeMacroInstance::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522064)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522077"></a>

## UCustomizableObjectNodeMacroInstance::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 71 · prototype

```
UE_API UCustomizableObjectNodeMacroInstanceRemapPins * UCustomizableObjectNodeMacroInstance::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522056)

<a id="sym-522078"></a>

## UCustomizableObjectNodeMacroInstance::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 72 · prototype

```
UE_API void UCustomizableObjectNodeMacroInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522065)

<a id="sym-522079"></a>

## UCustomizableObjectNodeMacroInstance::GetMacroTunnelPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstance.h, строка 76 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeMacroInstance::GetMacroTunnelPin(ECOMacroIOType IONodeType,const FName & PinName) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522066)

Комментарий исходника

```
Given a Macro pin, this function returns its I/O tunnel pin.
```

<a id="sym-522080"></a>

## FCustomizableObjectNodeMacroInstanceDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMacroInstanceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeMacroInstanceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FCustomizableObjectNodeMacroInstanceDetails)
```

<a id="sym-522081"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 22 · function

```
void FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–83

```
24 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
26 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
27 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
29   Записывает в Node значение Cast<UCustomizableObjectNodeMacroInstance>(DetailsView->GetSelectedObjects()[0].Get())
32 Объявляет — IDetailCategoryBuilder& MacroInstanceCategory = DetailBuilder.EditCategory("MacroInstance");
34 Если (!Node)
36   Операция — MacroInstanceCategory.AddCustomRow(FText::FromString("MacroInstaceDetailsError")) [ SNew(STextBlock).Text(LOCTEXT("MacroInstaceDetailsErrorMessage", "Error: Node not found.")) ]
41   Завершает вызов без значения
44 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_STRING_CHECKED(UCustomizableObjectNodeMacroInstance, ParentMacro));
46 Записывает в SelectedSource значение GenerateComboboxSource()
49 Вызывает DetailBuilder.EditDefaultProperty(PropertyHandle)->CustomWidget() .IsValueEnabled(TAttribute<bool>::CreateSPLambda(this, [this]() { return Node->ParentMacroLibrary != nullptr; })) .NameContent() [ SNew(STextBlock).Text(LOCTEXT("ParentMacroText", "Parent Macro")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FMacroSelectorItem>>) .OptionsSource(&ComboboxSource) .OnComboBoxOpening_Lambda([this]() {GenerateComboboxSource(); }) .InitiallySelectedItem(SelectedSource) .OnGenerateWidget_Lambda([](TSharedPtr<FMacroSelectorItem> Item) { return SNew(STextBlock).Text(FText::FromName(Item->Macro->Name)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FMacroSelectorItem> Item, ESelectInfo::Type) { if (Item.IsValid()) { SelectedSource = Item; Node->ParentMacro = Item->Macro; Node->ReconstructNode(); } }) .Content() [ SNew(STextBlock).MinDesiredWidth(200) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FCustomizableObjectNodeMacroInstanceDetails::GetSelectedMacroName) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeMacroInstanceDetails::ResetSelectedParentMacro)))
```

<a id="sym-522082"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 50 · function

```
FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150102()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Возвращает Node->ParentMacroLibrary != nullptr
```

<a id="sym-522083"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 60 · function

```
FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150202()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает GenerateComboboxSource()
```

<a id="sym-522084"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 63 · function

```
FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150302(TSharedPtr<FMacroSelectorItem> Item)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает SNew(STextBlock).Text(FText::FromName(Item->Macro->Name))
```

<a id="sym-522085"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 67 · function

```
FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails::__anon3689ff150402(TSharedPtr<FMacroSelectorItem> Item, ESelectInfo::Type)
```

Лямбда AST · строки 67–74

```
66 Захват лямбды — [this]
68 Если (Item.IsValid())
70   Записывает в SelectedSource значение Item
71   Записывает в Node->ParentMacro значение Item->Macro
72   Вызывает Node->ReconstructNode()
```

<a id="sym-522086"></a>

## FCustomizableObjectNodeMacroInstanceDetails::GenerateComboboxSource

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 86 · function

```
TSharedPtr<FMacroSelectorItem> FCustomizableObjectNodeMacroInstanceDetails::GenerateComboboxSource()
```

AST · строки 86–115

```
88 Объявляет — TSharedPtr<FMacroSelectorItem> CurrentSelected = nullptr;
89 Вызывает ComboboxSource.Empty()
91 Если (Node && Node->ParentMacroLibrary)
93   Объявляет — UEdGraph* NodeGraph = Node->GetGraph();
94   Вызывает check(NodeGraph)
96   Перебор — for (UCustomizableObjectMacro* Macro : Node->ParentMacroLibrary->Macros)
99     Если (Macro && Macro->Graph != NodeGraph)
101       Объявляет — TSharedPtr<FMacroSelectorItem> MacroSelector = MakeShareable(new FMacroSelectorItem());
102       Записывает в MacroSelector->Macro значение Macro
104       Вызывает ComboboxSource.Add(MacroSelector)
106       Если (Node->ParentMacro && Node->ParentMacro == Macro)
108         Записывает в CurrentSelected значение MacroSelector
114 Возвращает CurrentSelected
```

<a id="sym-522087"></a>

## FCustomizableObjectNodeMacroInstanceDetails::GetSelectedMacroName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 118 · function

```
FText FCustomizableObjectNodeMacroInstanceDetails::GetSelectedMacroName() const
```

AST · строки 118–128

```
120 Объявляет — FText Text = FText::FromString("- Nothing Selected -");
122 Если (Node->ParentMacro)
124   Записывает в Text значение FText::FromName(Node->ParentMacro->Name)
127 Возвращает Text
```

<a id="sym-522088"></a>

## FCustomizableObjectNodeMacroInstanceDetails::ResetSelectedParentMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.cpp, строка 131 · function

```
void FCustomizableObjectNodeMacroInstanceDetails::ResetSelectedParentMacro()
```

AST · строки 131–138

```
133 Если (Node)
135   Записывает в Node->ParentMacro значение nullptr
136   Вызывает Node->ReconstructNode()
```

<a id="sym-522089"></a>

## FCustomizableObjectNodeMacroInstanceDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMacroInstanceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522080)

<a id="sym-522090"></a>

## FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.h, строка 26 · prototype

```
void FCustomizableObjectNodeMacroInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522081)

Комментарий исходника

```
Do not use. Add details customization in the other CustomizeDetails signature.
```

<a id="sym-522091"></a>

## FCustomizableObjectNodeMacroInstanceDetails::GenerateComboboxSource

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.h, строка 29 · prototype

```
TSharedPtr<FMacroSelectorItem> FCustomizableObjectNodeMacroInstanceDetails::GenerateComboboxSource()
```

[Разбор связанной реализации](symbols-0523.md#sym-522086)

Комментарий исходника

```
Generates the soruce of the combobox used to select a Macro.
```

<a id="sym-522092"></a>

## FCustomizableObjectNodeMacroInstanceDetails::GetSelectedMacroName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.h, строка 33 · prototype

```
FText FCustomizableObjectNodeMacroInstanceDetails::GetSelectedMacroName() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522087)

<a id="sym-522093"></a>

## FCustomizableObjectNodeMacroInstanceDetails::ResetSelectedParentMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMacroInstanceDetails.h, строка 36 · prototype

```
void FCustomizableObjectNodeMacroInstanceDetails::ResetSelectedParentMacro()
```

[Разбор связанной реализации](symbols-0523.md#sym-522088)

Комментарий исходника

```
Set the selected macro property to nullptr
```

<a id="sym-522094"></a>

## UCustomizableObjectNodeMaterialParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.cpp, строка 10 · function

```
FName UCustomizableObjectNodeMaterialParameter::GetCategory() const
```

AST · строки 10–13

```
12 Возвращает UEdGraphSchema_CustomizableObject::PC_Material
```

<a id="sym-522095"></a>

## UCustomizableObjectNodeMaterialParameter::GetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.cpp, строка 16 · function

```
TSoftObjectPtr<UMaterialInterface> UCustomizableObjectNodeMaterialParameter::GetMaterial() const
```

AST · строки 16–20

```
18 Вызывает unimplemented()
19 Возвращает nullptr
```

<a id="sym-522096"></a>

## UCustomizableObjectNodeMaterialParameter::GetMaterialPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.cpp, строка 23 · function

```
UEdGraphPin * UCustomizableObjectNodeMaterialParameter::GetMaterialPin() const
```

AST · строки 23–27

```
25 Вызывает unimplemented()
26 Возвращает nullptr
```

<a id="sym-522097"></a>

## UCustomizableObjectNodeMaterialParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.h, строка 24 · prototype

```
UE_API FName UCustomizableObjectNodeMaterialParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522094)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-522098"></a>

## UCustomizableObjectNodeMaterialParameter::GetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.h, строка 27 · prototype

```
UE_API TSoftObjectPtr<UMaterialInterface> UCustomizableObjectNodeMaterialParameter::GetMaterial() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522095)

Комментарий исходника

```
ICONodeSkeletalMeshSectionInterface interface
```

<a id="sym-522099"></a>

## UCustomizableObjectNodeMaterialParameter::GetMaterialPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMaterialParameter.h, строка 28 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeMaterialParameter::GetMaterialPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522096)

<a id="sym-522100"></a>

## UCustomizableObjectNodeModifierClipDeform::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 13 · function

```
void UCustomizableObjectNodeModifierClipDeform::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 13–23

```
15 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
17 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Mesh, TEXT("Clip Shape"), LOCTEXT("ClipShape", "Clip Shape"))
19 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
22 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522101"></a>

## UCustomizableObjectNodeModifierClipDeform::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 26 · function

```
void UCustomizableObjectNodeModifierClipDeform::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 26–37

```
28 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
30 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
32 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UnifyRequiredTags)
34   Записывает в RequiredTags значение Tags_DEPRECATED
35   Вызывает Tags_DEPRECATED.Empty()
```

<a id="sym-522102"></a>

## UCustomizableObjectNodeModifierClipDeform::IsExperimental

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 40 · function

```
bool UCustomizableObjectNodeModifierClipDeform::IsExperimental() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-522103"></a>

## UCustomizableObjectNodeModifierClipDeform::ClipShapePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 46 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierClipDeform::ClipShapePin() const
```

AST · строки 46–49

```
48 Возвращает FindPin(TEXT("Clip Shape"), EGPD_Input)
```

<a id="sym-522104"></a>

## UCustomizableObjectNodeModifierClipDeform::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 52 · function

```
FText UCustomizableObjectNodeModifierClipDeform::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Clip_Deform_Mesh", "Clip Deform Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("Clip_Deform_Mesh", "Clip Deform Mesh")
```

<a id="sym-522105"></a>

## UCustomizableObjectNodeModifierClipDeform::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipDeform.cpp, строка 58 · function

```
FText UCustomizableObjectNodeModifierClipDeform::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Clip_Deform_Tooltip", "Defines a clip with mesh deformation based on a shape mesh and blend weights.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–62

```
60 Возвращает LOCTEXT("Clip_Deform_Tooltip", "Defines a clip with mesh deformation based on a shape mesh and blend weights.")
```

<a id="sym-522106"></a>

## UCustomizableObjectNodeModifierClipMorph::UCustomizableObjectNodeModifierClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 20 · function

```
UCustomizableObjectNodeModifierClipMorph::UCustomizableObjectNodeModifierClipMorph()
```

AST · строки 20–34

```
21 Инициализирует — : Super()
23 Записывает в StartOffset значение FVector::ZeroVector
24 Записывает в bLocalStartOffset значение true
25 Записывает в B значение 0.f
26 Записывает в Radius значение 8.f
27 Записывает в Radius2 значение 4.f
28 Записывает в RotationAngle значение 0.f
29 Записывает в Exponent значение 1.f
31 Записывает в Origin значение FVector::ZeroVector
32 Записывает в Normal значение -FVector::UpVector
33 Записывает в MaxEffectRadius значение -1.f
```

<a id="sym-522107"></a>

## UCustomizableObjectNodeModifierClipMorph::GetOriginWithOffset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 37 · function

```
FVector UCustomizableObjectNodeModifierClipMorph::GetOriginWithOffset() const
```

AST · строки 37–54

```
39 Объявляет — FVector NewOrigin;
41 Если (bLocalStartOffset)
43   Объявляет — FVector XAxis, YAxis, ZAxis;
44   Вызывает FindLocalAxes(XAxis, YAxis, ZAxis)
46   Записывает в NewOrigin значение Origin + StartOffset.X * XAxis + StartOffset.Y * YAxis + StartOffset.Z * ZAxis
48 Иначе
50   Записывает в NewOrigin значение Origin + StartOffset
53 Возвращает NewOrigin
```

<a id="sym-522108"></a>

## UCustomizableObjectNodeModifierClipMorph::FindLocalAxes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 56 · function

```
void UCustomizableObjectNodeModifierClipMorph::FindLocalAxes(FVector & XAxis,FVector & YAxis,FVector & ZAxis) const
```

AST · строки 56–72

```
58 Записывает в YAxis значение FVector(0.f, 1.f, 0.f)
60 Если (FMath::Abs(FVector::DotProduct(Normal, YAxis)) > 0.95f)
62   Записывает в YAxis значение FVector(0.f, 0.f, 1.f)
65 Записывает в XAxis значение FVector::CrossProduct(Normal, YAxis)
66 Записывает в XAxis значение XAxis.RotateAngleAxis(RotationAngle, Normal)
67 Записывает в YAxis значение FVector::CrossProduct(Normal, XAxis)
68 Записывает в ZAxis значение Normal
70 Вызывает XAxis.Normalize()
71 Вызывает YAxis.Normalize()
```

<a id="sym-522109"></a>

## UCustomizableObjectNodeModifierClipMorph::ChangeStartOffsetTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 75 · function

```
void UCustomizableObjectNodeModifierClipMorph::ChangeStartOffsetTransform()
```

AST · строки 75–90

```
78 Объявляет — FVector XAxis, YAxis, ZAxis;
79 Вызывает FindLocalAxes(XAxis, YAxis, ZAxis)
81 Если (bLocalStartOffset)
83   Записывает в StartOffset значение FVector(FVector::DotProduct(StartOffset, XAxis), FVector::DotProduct(StartOffset, YAxis), FVector::DotProduct(StartOffset, ZAxis))
86 Иначе
88   Записывает в StartOffset значение StartOffset.X * XAxis + StartOffset.Y * YAxis + StartOffset.Z * ZAxis
```

<a id="sym-522110"></a>

## UCustomizableObjectNodeModifierClipMorph::InvertNormals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 93 · function

```
void UCustomizableObjectNodeModifierClipMorph::InvertNormals()
```

AST · строки 93–102

```
95 Если (bLocalStartOffset)
97   Обновляет StartOffset.Z операцией *= с -1.0f
98   Обновляет StartOffset.X операцией *= с -1.0f
101 Обновляет Normal операцией *= с -1.0f
```

<a id="sym-522111"></a>

## UCustomizableObjectNodeModifierClipMorph::UpdateOriginAndNormal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 105 · function

```
void UCustomizableObjectNodeModifierClipMorph::UpdateOriginAndNormal()
```

AST · строки 105–156

```
108 Если (TStrongObjectPtr<USkeletalMesh> SkeletalMesh = GetReferenceSkeletalMesh())
110   Цикл — for (int32 BoneIndex = 0; BoneIndex < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++BoneIndex)
112     Объявляет — const FName RefSkeletonBoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex);
115     Если (RefSkeletonBoneName == BoneName)
117       Объявляет — FVector Location = FVector::ZeroVector;
119       Объявляет — const TArray<FTransform>& ReferenceSkeletonBoneArray = SkeletalMesh->GetRefSkeleton().GetRefBonePose();
120       Объявляет — int32 ParentIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BoneName);
122       Объявляет — FVector ChildLocation = FVector::ForwardVector;
124       Цикл — for (int32 i = 0; i < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
126         Если (SkeletalMesh->GetRefSkeleton().GetParentIndex(i) == ParentIndex)
128           Записывает в ChildLocation значение ReferenceSkeletonBoneArray[i].TransformPosition(FVector::ZeroVector)
129           Выходит из ближайшего цикла или switch — break;
133       Цикл с условием — while (ParentIndex >= 0)
135         Записывает в Location значение ReferenceSkeletonBoneArray[ParentIndex].TransformPosition(Location)
136         Записывает в ChildLocation значение ReferenceSkeletonBoneArray[ParentIndex].TransformPosition(ChildLocation)
137         Записывает в ParentIndex значение SkeletalMesh->GetRefSkeleton().GetParentIndex(ParentIndex)
140       Объявляет — const FVector Direction = (ChildLocation - Location).GetSafeNormal();
143       Записывает в Origin значение Location
144       Записывает в Normal значение Direction
147       Если (bInvertNormal)
149         Вызывает InvertNormals()
152       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-522112"></a>

## UCustomizableObjectNodeModifierClipMorph::GetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 159 · function

```
TStrongObjectPtr<USkeletalMesh> UCustomizableObjectNodeModifierClipMorph::GetReferenceSkeletalMesh() const
```

AST · строки 159–175

```
161 Объявляет — TStrongObjectPtr<USkeletalMesh> SkeletalMesh = nullptr;
163 Если (ReferenceSkeletonComponent.IsNone())
165   Возвращает SkeletalMesh
168 Если (UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(GetCustomizableObjectGraph()->GetOuter()))
170   Объявляет — const FName ReferenceComponentName = ReferenceSkeletonComponent;
171   Записывает в SkeletalMesh значение TStrongObjectPtr(CustomizableObject->GetComponentMeshReferenceSkeletalMesh(ReferenceComponentName))
174 Возвращает SkeletalMesh
```

<a id="sym-522113"></a>

## UCustomizableObjectNodeModifierClipMorph::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 178 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierClipMorph::GetOutputPin() const
```

AST · строки 178–181

```
180 Возвращает FindPin(TEXT("Modifier"))
```

<a id="sym-522114"></a>

## UCustomizableObjectNodeModifierClipMorph::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 184 · function

```
void UCustomizableObjectNodeModifierClipMorph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 184–241

```
186 Объявляет — TSharedPtr<FCustomizableObjectEditor> Editor = StaticCastSharedPtr<FCustomizableObjectEditor>(GetGraphEditor());
189 Если (Editor)
192   Если (BoneName.IsNone())
194     Вызывает Editor->HideGizmoClipMorph(false)
195     Завершает вызов без значения
199   Если (ReferenceSkeletonComponent.IsNone())
201     Вызывает Editor->HideGizmoClipMorph(false)
202     Завершает вызов без значения
206   Если (const TStrongObjectPtr<USkeletalMesh> SkeletalMesh = GetReferenceSkeletalMesh(); !SkeletalMesh)
208     Вызывает Editor->HideGizmoClipMorph(false)
209     Завершает вызов без значения
215 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
217 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipMorph, bLocalStartOffset))
219   Вызывает ChangeStartOffsetTransform()
222 Иначе
222   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipMorph, BoneName))
224     Вызывает UpdateOriginAndNormal()
227   Иначе
227     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipMorph, bInvertNormal))
229       Вызывает InvertNormals()
235 Если (Editor)
237   Вызывает Editor->ShowGizmoClipMorph(*this)
240 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522115"></a>

## UCustomizableObjectNodeModifierClipMorph::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 244 · function

```
void UCustomizableObjectNodeModifierClipMorph::Serialize(FArchive & Ar)
```

AST · строки 244–266

```
246 Вызывает Super::Serialize(Ar)
248 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
250 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PostLoadToCustomVersion && bOldOffset_DEPRECATED && bLocalStartOffset)
255   Объявляет — FVector Tangent, Binormal;
256   Вызывает Origin.FindBestAxisVectors(Tangent, Binormal)
257   Объявляет — FVector OldOffset = StartOffset.X * Tangent + StartOffset.Y * Binormal + StartOffset.Z * Normal;
260   Объявляет — FVector XAxis, YAxis, ZAxis;
261   Вызывает FindLocalAxes(XAxis, YAxis, ZAxis)
263   Записывает в StartOffset значение FVector(FVector::DotProduct(OldOffset, XAxis), FVector::DotProduct(OldOffset, YAxis), FVector::DotProduct(OldOffset, ZAxis))
```

<a id="sym-522116"></a>

## UCustomizableObjectNodeModifierClipMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 269 · function

```
void UCustomizableObjectNodeModifierClipMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 269–277

```
271 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
273 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
276 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522117"></a>

## UCustomizableObjectNodeModifierClipMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 280 · function

```
FText UCustomizableObjectNodeModifierClipMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "ClipMeshWithPlaneAndMorph", "Clip Mesh With Plane and Morph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает LOCTEXT("ClipMeshWithPlaneAndMorph", "Clip Mesh With Plane and Morph")
```

<a id="sym-522118"></a>

## UCustomizableObjectNodeModifierClipMorph::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 286 · function

```
void UCustomizableObjectNodeModifierClipMorph::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 286–299

```
288 Вызывает Super::PinConnectionListChanged(Pin)
290 Если (Pin == GetOutputPin())
292   Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = GetGraphEditor();
294   Если (Editor.IsValid())
296     Вызывает Editor->UpdateGraphNodeProperties()
```

<a id="sym-522119"></a>

## UCustomizableObjectNodeModifierClipMorph::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 302 · function

```
void UCustomizableObjectNodeModifierClipMorph::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 302–316

```
304 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
306 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UnifyRequiredTags)
308   Записывает в RequiredTags значение Tags_DEPRECATED
309   Вызывает Tags_DEPRECATED.Empty()
312 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SnapToBoneComponentIndexToName)
314   Записывает в ReferenceSkeletonComponent значение FName(FString::FromInt(ReferenceSkeletonIndex_DEPRECATED))
```

<a id="sym-522120"></a>

## UCustomizableObjectNodeModifierClipMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipMorph.cpp, строка 319 · function

```
FText UCustomizableObjectNodeModifierClipMorph::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Clip_Mesh_Morph_Tooltip", "Defines a cutting plane on a bone to cut tagged Materials that go past it, while morphing the mesh after the cut to blend in more naturally.\nIt only cuts and morphs mesh that receives some influence of that bone or other descendant bones.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает LOCTEXT("Clip_Mesh_Morph_Tooltip", "Defines a cutting plane on a bone to cut tagged Materials that go past it, while morphing the mesh after the cut to blend in more naturally.\nIt only cuts and morphs mesh that receives some influence of that bone or other descendant bones.")
```

<a id="sym-522121"></a>

## UCustomizableObjectNodeModifierClipWithMesh::UCustomizableObjectNodeModifierClipWithMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 15 · function

```
UCustomizableObjectNodeModifierClipWithMesh::UCustomizableObjectNodeModifierClipWithMesh()
```

Выполняет присваивание Transform из FTransform::Identity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Transform значение FTransform::Identity
```

<a id="sym-522122"></a>

## UCustomizableObjectNodeModifierClipWithMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 21 · function

```
void UCustomizableObjectNodeModifierClipWithMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 21–31

```
23 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
25 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Mesh, TEXT("Clip Mesh"), LOCTEXT("ClipMesh", "Clip Mesh"))
27 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
30 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522123"></a>

## UCustomizableObjectNodeModifierClipWithMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 34 · function

```
void UCustomizableObjectNodeModifierClipWithMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 34–89

```
36 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
38 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
40 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UnifyRequiredTags)
42   Записывает в RequiredTags значение Tags_DEPRECATED
43   Вызывает Tags_DEPRECATED.Empty()
46 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ModifierClipWithMeshCleanup)
48   Перебор — for ( const FGuid& MeshSectionNodeID : ArrayMaterialNodeToClipWithID_DEPRECATED )
52     Если (UCustomizableObjectNode* ParentNode = GetCustomizableObjectExternalNode<UCustomizableObjectNode>(CustomizableObjectToClipWith_DEPRECATED.Get(), MeshSectionNodeID))
55       Объявляет — FString NewLegacyTag = MakeNodeAutoTag(ParentNode);
56       Вызывает RequiredTags.Add(NewLegacyTag)
58       Если (TArray<FString>* NodeEnableTags = ParentNode->GetEnableTagsArray())
60         Вызывает NodeEnableTags->AddUnique(NewLegacyTag)
62       Иначе
65         Вызывает ensure(false)
66         Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierClipWithMesh version upgrade failed.", *GetOutermost()->GetName())
71       Объявляет — UCustomizableObject* ThisNodeObject = GraphTraversal::GetObject(*this);
72       Если (CustomizableObjectToClipWith_DEPRECATED != ThisNodeObject)
74         Объявляет — FLegacyTag LegacyTag;
75         Записывает в LegacyTag.ParentObject значение CustomizableObjectToClipWith_DEPRECATED
76         Записывает в LegacyTag.ParentNode значение MeshSectionNodeID
77         Записывает в LegacyTag.Tag значение NewLegacyTag
78         Вызывает LegacyBackportsRequiredTags.AddUnique(LegacyTag)
81     Иначе
83       Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCustomizableObjectNodeModifierClipWithMesh has no parent. It will not be upgraded.", *GetOutermost()->GetName())
87   Вызывает ArrayMaterialNodeToClipWithID_DEPRECATED.Empty()
```

<a id="sym-522124"></a>

## UCustomizableObjectNodeModifierClipWithMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 92 · function

```
void UCustomizableObjectNodeModifierClipWithMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–108

```
94 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
96 Если (PropertyChangedEvent.Property == nullptr)
98   Завершает вызов без значения
101 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipWithMesh, Transform))
103   Если (TransformChangedDelegate.IsBound())
105     Вызывает TransformChangedDelegate.Broadcast(Transform)
```

<a id="sym-522125"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 111 · function

```
FText UCustomizableObjectNodeModifierClipWithMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Clip_Mesh_With_Mesh_Modifier", "Clip Mesh With Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает LOCTEXT("Clip_Mesh_With_Mesh_Modifier", "Clip Mesh With Mesh")
```

<a id="sym-522126"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 117 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierClipWithMesh::GetOutputPin() const
```

AST · строки 117–120

```
119 Возвращает FindPin(TEXT("Modifier"))
```

<a id="sym-522127"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetClipMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 123 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierClipWithMesh::GetClipMeshPin() const
```

AST · строки 123–126

```
125 Возвращает FindPin(TEXT("Clip Mesh"))
```

<a id="sym-522128"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshClipWithMesh.cpp, строка 129 · function

```
FText UCustomizableObjectNodeModifierClipWithMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Clip_Mesh_With_Mesh_Modifier_Tooltip", "Removes the part of a mesh section that is completely enclosed in a mesh volume.\nIt only removes the faces that fall completely inside the cutting volume, along with the vertices and edges that define only faces that are deleted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает LOCTEXT("Clip_Mesh_With_Mesh_Modifier_Tooltip", "Removes the part of a mesh section that is completely enclosed in a mesh volume.\nIt only removes the faces that fall completely inside the cutting volume, along with the vertices and edges that define only faces that are deleted.")
```

<a id="sym-522129"></a>

## ICustomizableObjectNodeMeshInterface::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshInterface.h, строка 29 · prototype

```
TArray<UCustomizableObjectLayout * > ICustomizableObjectNodeMeshInterface::GetLayouts(const UEdGraphPin & OutPin) const
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522130"></a>

## ICustomizableObjectNodeMeshInterface::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshInterface.h, строка 31 · prototype

```
UTexture2D * ICustomizableObjectNodeMeshInterface::FindTextureForPin(const UEdGraphPin * Pin) const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522131"></a>

## ICustomizableObjectNodeMeshInterface::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshInterface.h, строка 34 · prototype

```
TSoftObjectPtr<UStreamableRenderAsset> ICustomizableObjectNodeMeshInterface::GetMesh() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522132"></a>

## ICustomizableObjectNodeMeshInterface::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshInterface.h, строка 37 · prototype

```
UEdGraphPin * ICustomizableObjectNodeMeshInterface::GetMeshPin(int32 LOD,int32 SectionIndex) const
```

Явное объявление · строки 37–37

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522133"></a>

## ICustomizableObjectNodeMeshInterface::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshInterface.h, строка 47 · prototype

```
void ICustomizableObjectNodeMeshInterface::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522134"></a>

## UCustomizableObjectNodeMeshMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 25 · function

```
void UCustomizableObjectNodeMeshMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 25–32

```
27 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Mesh"), LOCTEXT("Mesh", "Mesh"))
29 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Mesh"), LOCTEXT("Mesh", "Mesh"))
30 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Factor"), LOCTEXT("Factor", "Factor"))
31 Записывает в MorphTargetNamePinRef значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Morph Target Name"), LOCTEXT("MorphTargetName", "Morph Target Name"))
```

<a id="sym-522135"></a>

## UCustomizableObjectNodeMeshMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 35 · function

```
FText UCustomizableObjectNodeMeshMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Morph", "Mesh Morph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("Mesh_Morph", "Mesh Morph")
```

<a id="sym-522136"></a>

## UCustomizableObjectNodeMeshMorph::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 41 · function

```
FLinearColor UCustomizableObjectNodeMeshMorph::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-522137"></a>

## UCustomizableObjectNodeMeshMorph::GetSourceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 47 · function

```
UCustomizableObjectNodeSkeletalMesh * UCustomizableObjectNodeMeshMorph::GetSourceSkeletalMesh() const
```

AST · строки 47–66

```
49 Если (const UEdGraphPin* Pin = MeshPin())
51   Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*Pin))
53     Объявляет — UEdGraphNode* InMeshNode = ConnectedPin->GetOwningNode();
54     Если (UCustomizableObjectNodeSkeletalMesh* SkeletalMeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(InMeshNode))
56       Возвращает SkeletalMeshNode
58     Иначе
58       Если (UCustomizableObjectNodeMeshMorph* MorphNode = Cast<UCustomizableObjectNodeMeshMorph>(InMeshNode))
60         Возвращает MorphNode->GetSourceSkeletalMesh()
65 Возвращает nullptr
```

<a id="sym-522138"></a>

## UCustomizableObjectNodeMeshMorph::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 69 · function

```
bool UCustomizableObjectNodeMeshMorph::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 69–98

```
71 Объявляет — bool Result = false;
73 Объявляет — const UCustomizableObjectNodeSkeletalMesh* SkeletalMeshNode = GetSourceSkeletalMesh();
75 Если (SkeletalMeshNode && SkeletalMeshNode->SkeletalMesh)
77   Объявляет — bool bOutdated = true;
78   Цикл — for (int m = 0; m < SkeletalMeshNode->SkeletalMesh->GetMorphTargets().Num(); ++m)
80     Объявляет — FString MorphName = SkeletalMeshNode->SkeletalMesh->GetMorphTargets()[m]->GetName();
81     Если (MorphTargetName == MorphName)
83       Записывает в bOutdated значение false
84       Выходит из ближайшего цикла или switch — break;
87   Записывает в Result значение bOutdated
91 Если (!Result && bHasCompilerMessage)
93   Вызывает RemoveWarnings()
94   Вызывает GetGraph()->NotifyGraphChanged()
97 Возвращает Result
```

<a id="sym-522139"></a>

## UCustomizableObjectNodeMeshMorph::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 101 · function

```
FString UCustomizableObjectNodeMeshMorph::GetRefreshMessage() const
```

AST · строки 101–104

```
103 Возвращает "Morph Target not found in the SkeletalMesh. Please Refresh Node and select a valid morph option."
```

<a id="sym-522140"></a>

## UCustomizableObjectNodeMeshMorph::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 107 · function

```
void UCustomizableObjectNodeMeshMorph::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 107–120

```
109 Вызывает Super::PinConnectionListChanged(Pin)
111 Если (Pin->Direction == EGPD_Input && Pin->PinName == "Mesh")
113   Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = GetGraphEditor();
115   Если (Editor.IsValid())
117     Вызывает Editor->UpdateGraphNodeProperties()
```

<a id="sym-522141"></a>

## UCustomizableObjectNodeMeshMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 123 · function

```
FText UCustomizableObjectNodeMeshMorph::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Morph_Tooltip", "Changes the weight of a mesh morph target.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LOCTEXT("Mesh_Morph_Tooltip", "Changes the weight of a mesh morph target.")
```

<a id="sym-522142"></a>

## UCustomizableObjectNodeMeshMorph::MorphTargetNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 129 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorph::MorphTargetNamePin() const
```

Возвращает результат MorphTargetNamePinRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает MorphTargetNamePinRef.Get()
```

<a id="sym-522143"></a>

## UCustomizableObjectNodeMeshMorph::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 135 · function

```
void UCustomizableObjectNodeMeshMorph::Serialize(FArchive & Ar)
```

AST · строки 135–149

```
137 Вызывает Super::Serialize(Ar)
139 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
141 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::DeformSkeletonOptionsAdded)
143   Если (bDeformAllBones_DEPRECATED)
145     Записывает в SelectionMethod_DEPRECATED значение EBoneDeformSelectionMethod::ALL_BUT_SELECTED
146     Вызывает BonesToDeform_DEPRECATED.Empty()
```

<a id="sym-522144"></a>

## UCustomizableObjectNodeMeshMorph::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 152 · function

```
bool UCustomizableObjectNodeMeshMorph::CanRenamePin(const UEdGraphPin & Pin) const
```

AST · строки 152–155

```
154 Возвращает &Pin == MorphTargetNamePin()
```

<a id="sym-522145"></a>

## UCustomizableObjectNodeMeshMorph::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 158 · function

```
FText UCustomizableObjectNodeMeshMorph::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 158–161

```
160 Возвращает CanRenamePin(Pin) == true ? FText::FromString(MorphTargetName) : FText()
```

<a id="sym-522146"></a>

## UCustomizableObjectNodeMeshMorph::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 164 · function

```
void UCustomizableObjectNodeMeshMorph::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 164–170

```
166 Если (CanRenamePin(Pin))
168   Записывает в MorphTargetName значение Value.ToString()
```

<a id="sym-522147"></a>

## UCustomizableObjectNodeMeshMorph::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 172 · function

```
FName UCustomizableObjectNodeMeshMorph::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

AST · строки 172–202

```
174 Объявляет — const UEdGraphPin* InputMorphNamePin = MorphTargetNamePin();
175 Вызывает check(InputMorphNamePin)
176 Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*InputMorphNamePin))
178   Если (const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*ConnectedPin, &GenerationContext.MacroNodesStack))
180     Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
183       Возвращает FName(StringNode->Value)
185     Иначе
187       Вызывает GenerationContext.Log(LOCTEXT("MorphStringNodeTypeNotHandled", "Could not extract the target name from the connected string providing node."), this, EMessageSeverity::Error)
188       Возвращает NAME_None
191   Иначе
193     Вызывает GenerationContext.Log(LOCTEXT("MorphStringNodeFailed", "Could not find a linked String node."), this, EMessageSeverity::Error)
194     Возвращает NAME_None
197 Иначе
200   Возвращает FName(MorphTargetName)
```

<a id="sym-522148"></a>

## UCustomizableObjectNodeMeshMorph::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.cpp, строка 205 · function

```
void UCustomizableObjectNodeMeshMorph::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 205–285

```
207 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
209 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
211   Если (!MorphTargetNamePinRef.Get())
213     Записывает в MorphTargetNamePinRef значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Morph Target Name"), LOCTEXT("MorphTargetName", "Morph Target Name"))
217 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MorphReshapeMigratedToReshapeNode)
219   Если (!bReshapeSkeleton_DEPRECATED && !bReshapePhysicsVolumes_DEPRECATED)
221     Завершает вызов без значения
224   Объявляет — UEdGraph* OwningGraph = GetGraph();
225   Объявляет — UEdGraphPin* InputMeshPin = MeshPin();
226   Объявляет — UEdGraphPin* OutputMeshPin = FindPin(TEXT("Mesh"), EGPD_Output);
227   Если (!OwningGraph || !InputMeshPin || !OutputMeshPin || InputMeshPin->LinkedTo.Num() == 0)
229     Завершает вызов без значения
232   Объявляет — UEdGraphPin* BaseSourcePin = InputMeshPin->LinkedTo[0];
235   Объявляет — TArray<UEdGraphPin*> DownstreamPins = OutputMeshPin->LinkedTo;
237   Объявляет — UCustomizableObjectNodeMeshReshape* NewReshape = NewObject<UCustomizableObjectNodeMeshReshape>(OwningGraph);
238   Вызывает NewReshape->SetFlags(RF_Transactional)
239   Вызывает OwningGraph->AddNode(NewReshape, /*bUserAction=*/false, /*bSelectNewNode=*/false)
240   Вызывает NewReshape->CreateNewGuid()
241   Вызывает NewReshape->PostPlacedNewNode()
242   Вызывает NewReshape->BeginConstruct()
243   Вызывает NewReshape->PostBackwardsCompatibleFixup()
244   Вызывает NewReshape->ReconstructNode()
249   Записывает в NewReshape->bReshapeVertices значение false
250   Записывает в NewReshape->bRecomputeNormals значение false
251   Записывает в NewReshape->bApplyLaplacianSmoothing значение false
252   Записывает в NewReshape->bReshapePose значение bReshapeSkeleton_DEPRECATED
253   Записывает в NewReshape->bReshapePhysics значение bReshapePhysicsVolumes_DEPRECATED
254   Записывает в NewReshape->SelectionMethod значение SelectionMethod_DEPRECATED
255   Записывает в NewReshape->PhysicsSelectionMethod значение PhysicsSelectionMethod_DEPRECATED
256   Записывает в NewReshape->BonesToDeform_DEPRECATED значение BonesToDeform_DEPRECATED
257   Записывает в NewReshape->PhysicsBodiesToDeform_DEPRECATED значение PhysicsBodiesToDeform_DEPRECATED
259   Записывает в NewReshape->NodePosX значение NodePosX + 320
260   Записывает в NewReshape->NodePosY значение NodePosY
262   Объявляет — UEdGraphPin* ReshapeBaseMesh = NewReshape->BaseMeshPin();
263   Объявляет — UEdGraphPin* ReshapeBaseShape = NewReshape->BaseShapePin();
264   Объявляет — UEdGraphPin* ReshapeTargetShape = NewReshape->TargetShapePin();
265   Объявляет — UEdGraphPin* ReshapeOutput = NewReshape->FindPin(TEXT("Mesh"), EGPD_Output);
266   Если (!ReshapeBaseMesh || !ReshapeBaseShape || !ReshapeTargetShape || !ReshapeOutput)
268     Завершает вызов без значения
271   Перебор — for (UEdGraphPin* Consumer : DownstreamPins)
273     Вызывает OutputMeshPin->BreakLinkTo(Consumer)
276   Вызывает OutputMeshPin->MakeLinkTo(ReshapeBaseMesh)
277   Вызывает OutputMeshPin->MakeLinkTo(ReshapeTargetShape)
278   Вызывает BaseSourcePin->MakeLinkTo(ReshapeBaseShape)
280   Перебор — for (UEdGraphPin* Consumer : DownstreamPins)
282     Вызывает ReshapeOutput->MakeLinkTo(Consumer)
```

<a id="sym-522149"></a>

## UCustomizableObjectNodeMeshMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 25 · prototype

```
FText UCustomizableObjectNodeMeshMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522135)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522150"></a>

## UCustomizableObjectNodeMeshMorph::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 26 · prototype

```
FLinearColor UCustomizableObjectNodeMeshMorph::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522136)

<a id="sym-522151"></a>

## UCustomizableObjectNodeMeshMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 27 · prototype

```
FText UCustomizableObjectNodeMeshMorph::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522141)

<a id="sym-522152"></a>

## UCustomizableObjectNodeMeshMorph::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 30 · prototype

```
bool UCustomizableObjectNodeMeshMorph::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522138)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522153"></a>

## UCustomizableObjectNodeMeshMorph::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 31 · prototype

```
FString UCustomizableObjectNodeMeshMorph::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522139)

<a id="sym-522154"></a>

## UCustomizableObjectNodeMeshMorph::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 32 · prototype

```
void UCustomizableObjectNodeMeshMorph::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522140)

<a id="sym-522155"></a>

## UCustomizableObjectNodeMeshMorph::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 33 · prototype

```
void UCustomizableObjectNodeMeshMorph::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522148)

<a id="sym-522156"></a>

## UCustomizableObjectNodeMeshMorph::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 34 · prototype

```
bool UCustomizableObjectNodeMeshMorph::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522144)

<a id="sym-522157"></a>

## UCustomizableObjectNodeMeshMorph::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 35 · prototype

```
FText UCustomizableObjectNodeMeshMorph::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522145)

<a id="sym-522158"></a>

## UCustomizableObjectNodeMeshMorph::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 36 · prototype

```
void UCustomizableObjectNodeMeshMorph::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522146)

<a id="sym-522159"></a>

## UCustomizableObjectNodeMeshMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 40 · prototype

```
void UCustomizableObjectNodeMeshMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522134)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522160"></a>

## UCustomizableObjectNodeMeshMorph::GetSourceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 45 · prototype

```
class:UCustomizableObjectNodeSkeletalMesh * UCustomizableObjectNodeMeshMorph::GetSourceSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522137)

Комментарий исходника

```
Own interface
```

<a id="sym-522161"></a>

## UCustomizableObjectNodeMeshMorph::MeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 47 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorph::MeshPin() const
```

AST · строки 47–50

```
49 Возвращает FindPin(TEXT("Mesh"), EGPD_Input)
```

<a id="sym-522162"></a>

## UCustomizableObjectNodeMeshMorph::FactorPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 52 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorph::FactorPin() const
```

AST · строки 52–55

```
54 Возвращает FindPin(TEXT("Factor"))
```

<a id="sym-522163"></a>

## UCustomizableObjectNodeMeshMorph::MorphTargetNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 57 · prototype

```
UEdGraphPin * UCustomizableObjectNodeMeshMorph::MorphTargetNamePin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522142)

<a id="sym-522164"></a>

## UCustomizableObjectNodeMeshMorph::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 59 · prototype

```
void UCustomizableObjectNodeMeshMorph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0523.md#sym-522143)

<a id="sym-522165"></a>

## UCustomizableObjectNodeMeshMorph::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorph.h, строка 61 · prototype

```
FName UCustomizableObjectNodeMeshMorph::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522147)

<a id="sym-522166"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 20 · function

```
void UCustomizableObjectNodeMeshMorphStackApplication::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 20–30

```
24 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh)
25 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Stack)
29 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-522167"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 33 · function

```
void UCustomizableObjectNodeMeshMorphStackApplication::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 33–67

```
35 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
37 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
39   Если (UEdGraphPin* InMeshPin = FindPin(TEXT("InMesh"), EGPD_Input))
41     Записывает в InMeshPin->PinName значение TEXT("Mesh")
42     Записывает в InMeshPin->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
45   Если (UEdGraphPin* InStackPin = FindPin(TEXT("Stack"), EGPD_Input))
47     Записывает в InStackPin->PinFriendlyName значение LOCTEXT("Stack_Pin_Category", "Stack")
50   Если (UEdGraphPin* OutMeshPin = FindPin(TEXT("Result Mesh"), EGPD_Output))
52     Записывает в OutMeshPin->PinName значение TEXT("Mesh")
53     Записывает в OutMeshPin->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
57 Иначе
57   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MorphStackCategoryName)
59     Перебор — for (UEdGraphPin* Pin : Pins)
61       Если (Pin->PinName == TEXT("Stack"))
63         Записывает в Pin->PinName значение UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Stack)
```

<a id="sym-522168"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 70 · function

```
FText UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Morph_Stack_Application", "Mesh Morph Stack Application". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("Mesh_Morph_Stack_Application", "Mesh Morph Stack Application")
```

<a id="sym-522169"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 76 · function

```
FLinearColor UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-522170"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 82 · function

```
FText UCustomizableObjectNodeMeshMorphStackApplication::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Morph_Stack_Application_Tooltip","Applies a morph stack to a mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает LOCTEXT("Morph_Stack_Application_Tooltip","Applies a morph stack to a mesh")
```

<a id="sym-522171"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 88 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorphStackApplication::GetMeshPin() const
```

AST · строки 88–92

```
90 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Mesh);
91 Возвращает FindPin(PinName, EGPD_Input)
```

<a id="sym-522172"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetStackPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 95 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorphStackApplication::GetStackPin() const
```

AST · строки 95–99

```
97 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Stack);
98 Возвращает FindPin(PinName, EGPD_Input)
```

<a id="sym-522173"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetMorphList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.cpp, строка 101 · function

```
TArray<FString> UCustomizableObjectNodeMeshMorphStackApplication::GetMorphList() const
```

AST · строки 101–146

```
103 Объявляет — const UEdGraphPin* MeshPin = GetMeshPin();
104 Если (!MeshPin)
106   Возвращает {}
109 Объявляет — const UEdGraphPin* OutputMeshPin = FollowInputPin(*MeshPin);
110 Если (!OutputMeshPin)
112   Возвращает {}
115 Объявляет — TArray<FString> MorphNames;
117 Объявляет — const UEdGraphPin* MeshNodePin = FindMeshBaseSource(*OutputMeshPin, false);
119 Если (MeshNodePin && MeshNodePin->GetOwningNode())
121   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
123   Если (const ICustomizableObjectNodeMeshInterface* MeshNode = Cast<ICustomizableObjectNodeMeshInterface>(MeshNodePin->GetOwningNode()))
125     Записывает в SkeletalMesh значение Cast<USkeletalMesh>(UE::Mutable::Private::LoadObject(MeshNode->GetMesh()))
127   Иначе
127     Если (const UCustomizableObjectNodeTable* TableNode = Cast< UCustomizableObjectNodeTable >(MeshNodePin->GetOwningNode()))
129       Записывает в SkeletalMesh значение TableNode->GetColumnDefaultAssetByType<USkeletalMesh>(MeshNodePin)
131     Иначе
133       Вызывает unimplemented()
136   Если (SkeletalMesh)
138     Цикл — for (int32 i = 0; i < SkeletalMesh->GetMorphTargets().Num(); ++i)
140       Вызывает MorphNames.Add(SkeletalMesh->GetMorphTargets()[i]->GetName())
145 Возвращает MorphNames
```

<a id="sym-522174"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522168)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522175"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 24 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeMeshMorphStackApplication::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522169)

<a id="sym-522176"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeMeshMorphStackApplication::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522170)

<a id="sym-522177"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 28 · prototype

```
UE_API void UCustomizableObjectNodeMeshMorphStackApplication::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522166)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522178"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeMeshMorphStackApplication::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522167)

<a id="sym-522179"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetMorphList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 33 · prototype

```
UE_API TArray<FString> UCustomizableObjectNodeMeshMorphStackApplication::GetMorphList() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522173)

Комментарий исходника

```
Fills the list with all the morphs
```

<a id="sym-522180"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 36 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeMeshMorphStackApplication::GetMeshPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522171)

Комментарий исходника

```
Returns the mesh pin.
```

<a id="sym-522181"></a>

## UCustomizableObjectNodeMeshMorphStackApplication::GetStackPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackApplication.h, строка 39 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeMeshMorphStackApplication::GetStackPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522172)

Комментарий исходника

```
Returns the stack pin.
```

<a id="sym-522182"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 20 · function

```
void UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 20–64

```
22 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
24 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MorphStackDefinition_RemovedMorphAutoPopulate)
28   Если (UEdGraphPin* MeshPin = FindPin(TEXT("Mesh")))
31     Вызывает Super::CustomRemovePin(*MeshPin)
34   Объявляет — auto RemappingFunctionToFixMorphStackPinName = [&](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Remapper) -> void { // Change the structure of the data in the Morph target pins so they no longer hold the name of the morph on the pinname but on its pindata check(MorphTargetPinReferences.IsEmpty()); for (int32 MorphNameIndex = 0; MorphNameIndex < MorphNames_DEPRECATED.Num(); ++MorphNameIndex) { UCONodeMeshMorphStackDefinitionPinData* MorphTargetPinData = NewObject<UCONodeMeshMorphStackDefinitionPinData>(this); MorphTargetPinData->TargetMorphName = *MorphNames_DEPRECATED[MorphNameIndex]; const FString PinName = FString("Target"); UEdGraphPin* MorphPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, FName(*PinName), FText::FromString(PinName), MorphTargetPinData); MorphTargetPinReferences.Add(MorphPin); } // Correct the name of the Mesh Morph pin from "Stack" to "Morph Stack" CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Stack); };
52   Вызывает FixupReconstructPins(CreateRemapPinsByPosition(), RemappingFunctionToFixMorphStackPinName)
56 Иначе
56   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MorphStackDefinition_RemoveOrphanMeshPin)
58     Если (UEdGraphPin* MeshPin = FindPin(TEXT("Mesh")))
61       Вызывает Super::CustomRemovePin(*MeshPin)
```

<a id="sym-522183"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup::__anon7aa84a5a0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 35 · function

```
void UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup::__anon7aa84a5a0102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Remapper)
```

Лямбда AST · строки 35–50

```
34 Захват лямбды — [&]
37 Вызывает check(MorphTargetPinReferences.IsEmpty())
38 Цикл — for (int32 MorphNameIndex = 0; MorphNameIndex < MorphNames_DEPRECATED.Num(); ++MorphNameIndex)
40   Объявляет — UCONodeMeshMorphStackDefinitionPinData* MorphTargetPinData = NewObject<UCONodeMeshMorphStackDefinitionPinData>(this);
41   Записывает в MorphTargetPinData->TargetMorphName значение *MorphNames_DEPRECATED[MorphNameIndex]
43   Объявляет — const FString PinName = FString("Target");
44   Объявляет — UEdGraphPin* MorphPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, FName(*PinName), FText::FromString(PinName), MorphTargetPinData);
45   Вызывает MorphTargetPinReferences.Add(MorphPin)
49 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Stack)
```

<a id="sym-522184"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 67 · function

```
void UCustomizableObjectNodeMeshMorphStackDefinition::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 67–99

```
70 Вызывает MorphTargetPinReferences.Empty()
71 Объявляет — TArray<UEdGraphPin*> NonOrphanPins = GetAllNonOrphanPins();
72 Перебор — for (const UEdGraphPin* NonOrphanPin : NonOrphanPins)
74   Если (!NonOrphanPin)
76     Переходит к следующей итерации — continue;
79   Если (!IsMorphTargetPin(*NonOrphanPin))
81     Переходит к следующей итерации — continue;
85   Объявляет — const UCONodeMeshMorphStackDefinitionPinData* OldMorphTargetPinData = CastChecked<UCONodeMeshMorphStackDefinitionPinData>(GetPinData(*NonOrphanPin));
88   Объявляет — UCONodeMeshMorphStackDefinitionPinData* NewMorphTargetPinData = NewObject<UCONodeMeshMorphStackDefinitionPinData>(this);
89   Записывает в NewMorphTargetPinData->TargetMorphName значение OldMorphTargetPinData->TargetMorphName
92   Объявляет — UEdGraphPin* NewPin = CreateMorphTargetPin(*NewMorphTargetPinData);
93   Вызывает check(NewPin)
94   Вызывает MorphTargetPinReferences.Add(NewPin)
98 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Stack)
```

<a id="sym-522185"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 102 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeMeshMorphStackDefinition::CreateRemapPinsDefault() const
```

Возвращает результат CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает CreateRemapPinsByPosition()
```

<a id="sym-522186"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::IsMorphTargetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 108 · function

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::IsMorphTargetPin(const UEdGraphPin & Pin) const
```

AST · строки 108–111

```
110 Возвращает Pin.Direction == EGPD_Input && Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Float
```

<a id="sym-522187"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CreateMorphTargetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 114 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshMorphStackDefinition::CreateMorphTargetPin(UCONodeMeshMorphStackDefinitionPinData & InPinData)
```

AST · строки 114–119

```
116 Объявляет — const FString PinName = FString("Target");
117 Объявляет — UEdGraphPin* MorphPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, FName(*PinName), FText::FromString(PinName), &InPinData);
118 Возвращает MorphPin
```

<a id="sym-522188"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 122 · function

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Morph_Stack_Definition", "Morph Stack Definition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает LOCTEXT("Mesh_Morph_Stack_Definition", "Morph Stack Definition")
```

<a id="sym-522189"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 128 · function

```
FLinearColor UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Stack)
```

<a id="sym-522190"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 134 · function

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Morph_Stack_Definition_Tooltip","Allows to stack morphs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает LOCTEXT("Morph_Stack_Definition_Tooltip","Allows to stack morphs")
```

<a id="sym-522191"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 140 · function

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 140–151

```
142 Если (ensure(IsMorphTargetPin(Pin)))
144   Если (const UCONodeMeshMorphStackDefinitionPinData* TypedMorphTargetPinData = Cast<UCONodeMeshMorphStackDefinitionPinData>(GetPinData(Pin)))
146     Возвращает FText::FromName(TypedMorphTargetPinData->TargetMorphName)
150 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-522192"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 154 · function

```
void UCustomizableObjectNodeMeshMorphStackDefinition::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 154–170

```
156 Если (ensure(IsMorphTargetPin(Pin)))
158   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("NodeMeshMorphStackDefinition_SetNamePinEditableNameTransaction", "Change Pin Name"));
160   Объявляет — UCONodeMeshMorphStackDefinitionPinData* TypedMorphTargetPinData = CastChecked<UCONodeMeshMorphStackDefinitionPinData>(GetPinData(Pin));
161   Вызывает TypedMorphTargetPinData->Modify()
163   Записывает в TypedMorphTargetPinData->TargetMorphName значение FName{Value.ToString()}
164   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
166 Иначе
168   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-522193"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 173 · function

```
EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNodeMeshMorphStackDefinition::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 173–176

```
175 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-522194"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 179 · function

```
EAddPinNodeButtonLocation UCustomizableObjectNodeMeshMorphStackDefinition::GetAddPinButtonNodeSide() const
```

AST · строки 179–182

```
181 Возвращает EAddPinNodeButtonLocation::INPUT
```

<a id="sym-522195"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 185 · function

```
void UCustomizableObjectNodeMeshMorphStackDefinition::AddPinFromUI()
```

AST · строки 185–201

```
187 Вызывает Super::AddPinFromUI()
189 Объявляет — FScopedTransaction Transaction(LOCTEXT("NodeMeshMorphStackDefinition_AddPinFromNodeUITransaction", "Add Pin from Node UI"));
190 Вызывает Modify()
193 Объявляет — UCONodeMeshMorphStackDefinitionPinData* NewMorphTargetPinData = NewObject<UCONodeMeshMorphStackDefinitionPinData>(this);
196 Если (const UEdGraphPin* NewPin = CreateMorphTargetPin(*NewMorphTargetPinData))
198   Вызывает MorphTargetPinReferences.Add(NewPin)
199   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-522196"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 204 · function

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

Возвращает результат IsMorphTargetPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает IsMorphTargetPin(Pin)
```

<a id="sym-522197"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 210 · function

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 210–218

```
212 Если (IsMorphTargetPin(Pin))
214   Вызывает MorphTargetPinReferences.Remove(FEdGraphPinReference(&Pin))
217 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-522198"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 221 · function

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CanRenamePin(const UEdGraphPin & Pin) const
```

Возвращает результат IsMorphTargetPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает IsMorphTargetPin(Pin)
```

<a id="sym-522199"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.cpp, строка 227 · function

```
FName UCustomizableObjectNodeMeshMorphStackDefinition::GetMorphTargetName(const UEdGraphPin & Pin) const
```

AST · строки 227–236

```
229 Если (ensure(IsMorphTargetPin(Pin)))
231   Объявляет — const UCONodeMeshMorphStackDefinitionPinData* TypedMorphTargetPinData = CastChecked<UCONodeMeshMorphStackDefinitionPinData>(GetPinData(Pin));
232   Возвращает TypedMorphTargetPinData->TargetMorphName
235 Возвращает NAME_None
```

<a id="sym-522200"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 34 · prototype

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522188)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522201"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 35 · prototype

```
FLinearColor UCustomizableObjectNodeMeshMorphStackDefinition::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522189)

<a id="sym-522202"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 36 · prototype

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522190)

<a id="sym-522203"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 39 · prototype

```
void UCustomizableObjectNodeMeshMorphStackDefinition::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522182)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522204"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 40 · prototype

```
FText UCustomizableObjectNodeMeshMorphStackDefinition::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522191)

<a id="sym-522205"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 41 · prototype

```
void UCustomizableObjectNodeMeshMorphStackDefinition::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522192)

<a id="sym-522206"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 42 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNodeMeshMorphStackDefinition::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522193)

<a id="sym-522207"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 43 · prototype

```
EAddPinNodeButtonLocation UCustomizableObjectNodeMeshMorphStackDefinition::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522194)

<a id="sym-522208"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 44 · prototype

```
void UCustomizableObjectNodeMeshMorphStackDefinition::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0523.md#sym-522195)

<a id="sym-522209"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 45 · prototype

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522196)

<a id="sym-522210"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 46 · prototype

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522197)

<a id="sym-522211"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 47 · prototype

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522198)

<a id="sym-522212"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 49 · prototype

```
FName UCustomizableObjectNodeMeshMorphStackDefinition::GetMorphTargetName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522199)

<a id="sym-522213"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 54 · prototype

```
void UCustomizableObjectNodeMeshMorphStackDefinition::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522184)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522214"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 55 · prototype

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeMeshMorphStackDefinition::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522185)

<a id="sym-522215"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::IsMorphTargetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 59 · prototype

```
bool UCustomizableObjectNodeMeshMorphStackDefinition::IsMorphTargetPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522186)

<a id="sym-522216"></a>

## UCustomizableObjectNodeMeshMorphStackDefinition::CreateMorphTargetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshMorphStackDefinition.h, строка 61 · prototype

```
UEdGraphPin * UCustomizableObjectNodeMeshMorphStackDefinition::CreateMorphTargetPin(UCONodeMeshMorphStackDefinitionPinData & InPinData)
```

[Разбор связанной реализации](symbols-0523.md#sym-522187)

<a id="sym-522217"></a>

## UCustomizableObjectNodeMeshReshape::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 17 · function

```
void UCustomizableObjectNodeMeshReshape::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 17–23

```
19 Вызывает CustomCreatePin(EGPD_Output,UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Mesh"), LOCTEXT("Mesh", "Mesh"))
20 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Base Mesh"), LOCTEXT("BaseMesh", "Base Mesh"))
21 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Base Shape"), LOCTEXT("BaseShape", "Base Shape"))
22 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Target Shape"), LOCTEXT("TargetShape", "Target Shape"))
```

<a id="sym-522218"></a>

## UCustomizableObjectNodeMeshReshape::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 26 · function

```
FText UCustomizableObjectNodeMeshReshape::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Reshape", "Mesh Reshape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("Mesh_Reshape", "Mesh Reshape")
```

<a id="sym-522219"></a>

## UCustomizableObjectNodeMeshReshape::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 32 · function

```
FLinearColor UCustomizableObjectNodeMeshReshape::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-522220"></a>

## UCustomizableObjectNodeMeshReshape::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 38 · function

```
FText UCustomizableObjectNodeMeshReshape::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Reshape_Tooltip", "Apply a mesh reshape on a mesh.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("Mesh_Reshape_Tooltip", "Apply a mesh reshape on a mesh.")
```

<a id="sym-522221"></a>

## UCustomizableObjectNodeMeshReshape::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 44 · function

```
FString UCustomizableObjectNodeMeshReshape::GetRefreshMessage() const
```

AST · строки 44–47

```
46 Возвращает "One or more bones selected to deform do not exist in the current reference mesh skeleton!"
```

<a id="sym-522222"></a>

## UCustomizableObjectNodeMeshReshape::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.cpp, строка 50 · function

```
void UCustomizableObjectNodeMeshReshape::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 50–90

```
52 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
54 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::DeformSkeletonOptionsAdded)
56   Если (bDeformAllBones_DEPRECATED)
58     Записывает в SelectionMethod значение EBoneDeformSelectionMethod::ALL_BUT_SELECTED
59     Вызывает BonesToDeform_V2.Empty()
63 Иначе
63   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MeshReshapeVertexColorUsageSelection)
65     Если (bEnableRigidParts_DEPRECATED)
67       Записывает в VertexColorUsage.R значение EMeshReshapeVertexColorChannelUsage::RigidClusterId
68       Записывает в VertexColorUsage.G значение EMeshReshapeVertexColorChannelUsage::RigidClusterId
69       Записывает в VertexColorUsage.B значение EMeshReshapeVertexColorChannelUsage::RigidClusterId
70       Записывает в VertexColorUsage.A значение EMeshReshapeVertexColorChannelUsage::RigidClusterId
74   Иначе
74     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MeshReshapeBonesToDeformAsFName)
76       Вызывает BonesToDeform_V2.Reserve(BonesToDeform_DEPRECATED.Num())
77       Перебор — for (const FMeshReshapeBoneReference& Old : BonesToDeform_DEPRECATED)
79         Вызывает BonesToDeform_V2.Add(Old.BoneName)
81       Вызывает BonesToDeform_DEPRECATED.Empty()
83       Вызывает PhysicsBodiesToDeform_V2.Reserve(PhysicsBodiesToDeform_DEPRECATED.Num())
84       Перебор — for (const FMeshReshapeBoneReference& Old : PhysicsBodiesToDeform_DEPRECATED)
86         Вызывает PhysicsBodiesToDeform_V2.Add(Old.BoneName)
88       Вызывает PhysicsBodiesToDeform_DEPRECATED.Empty()
```

<a id="sym-522223"></a>

## UCustomizableObjectNodeMeshReshape::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 51 · prototype

```
UE_API FText UCustomizableObjectNodeMeshReshape::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522218)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522224"></a>

## UCustomizableObjectNodeMeshReshape::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 52 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeMeshReshape::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522219)

<a id="sym-522225"></a>

## UCustomizableObjectNodeMeshReshape::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 53 · prototype

```
UE_API FText UCustomizableObjectNodeMeshReshape::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522220)

<a id="sym-522226"></a>

## UCustomizableObjectNodeMeshReshape::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 56 · prototype

```
UE_API void UCustomizableObjectNodeMeshReshape::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522217)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522227"></a>

## UCustomizableObjectNodeMeshReshape::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 57 · prototype

```
UE_API FString UCustomizableObjectNodeMeshReshape::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522221)

<a id="sym-522228"></a>

## UCustomizableObjectNodeMeshReshape::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 58 · prototype

```
void UCustomizableObjectNodeMeshReshape::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522222)

<a id="sym-522229"></a>

## UCustomizableObjectNodeMeshReshape::BaseMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 60 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshReshape::BaseMeshPin() const
```

AST · строки 60–63

```
62 Возвращает FindPin(TEXT("Base Mesh"), EGPD_Input)
```

<a id="sym-522230"></a>

## UCustomizableObjectNodeMeshReshape::BaseShapePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 65 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshReshape::BaseShapePin() const
```

AST · строки 65–68

```
67 Возвращает FindPin(TEXT("Base Shape"), EGPD_Input)
```

<a id="sym-522231"></a>

## UCustomizableObjectNodeMeshReshape::TargetShapePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshape.h, строка 70 · function

```
UEdGraphPin * UCustomizableObjectNodeMeshReshape::TargetShapePin() const
```

AST · строки 70–73

```
72 Возвращает FindPin(TEXT("Target Shape"), EGPD_Input)
```

<a id="sym-522232"></a>

## FMeshReshapeBoneReference::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeCommon.h, строка 22 · prototype

```
FMeshReshapeBoneReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-522233"></a>

## FCustomizableObjectNodeMeshReshapeDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMeshReshapeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeMeshReshapeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MakeShareable(new FCustomizableObjectNodeMeshReshapeDetails)
```

<a id="sym-522234"></a>

## FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.cpp, строка 17 · function

```
void FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-522235"></a>

## FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.cpp, строка 22 · function

```
void FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-522236"></a>

## FCustomizableObjectNodeMeshReshapeDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMeshReshapeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522233)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522237"></a>

## FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.h, строка 20 · prototype

```
void FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522234)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522238"></a>

## FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshReshapeDetails.h, строка 21 · prototype

```
void FCustomizableObjectNodeMeshReshapeDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522235)

<a id="sym-522239"></a>

## FCustomizableObjectNodeMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMeshSectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeMeshSectionDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable( new FCustomizableObjectNodeMeshSectionDetails )
```

<a id="sym-522240"></a>

## FCustomizableObjectNodeMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.cpp, строка 31 · function

```
void FCustomizableObjectNodeMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–88

```
33 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
35 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
36 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
38   Записывает в Node значение Cast<UCONodeSkeletalMeshSection>( DetailsView->GetSelectedObjects()[0].Get() )
41 Если (!Node)
43   Завершает вызов без значения
47 Объявляет — IDetailCategoryBuilder& TagsCategory = DetailBuilder.EditCategory("Tags");
48 Вызывает TagsCategory.SetSortOrder(-5000)
52 Записывает в TagsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSection, Tags), UCONodeSkeletalMeshSection::StaticClass())
53 Вызывает DetailBuilder.HideProperty(TagsPropertyHandle)
55 Вызывает TagsPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged))
56 Вызывает TagsPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged))
58 Операция — TagsCategory.AddCustomRow(FText::FromString(TEXT("Enable Tags"))) .PropertyHandleList({ TagsPropertyHandle }) .NameContent() .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0, 4.0f, 0, 4.0f)) [ SNew(STextBlock) .Text(LOCTEXT("MeshSectionDetails_Tags", "Enable Tags")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SAssignNew(this->TagListWidget, SMutableTagListWidget) .Node(Node) .TagArray(&Node->Tags) .AllowInternalTags(false) .EmptyListText(LOCTEXT("MeshSectionDetails_NoTags", "No tags enabled by this mesh section.")) .OnTagListChanged(this, &FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged) .IsEnabled(this, &FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip) ]
```

<a id="sym-522241"></a>

## FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.cpp, строка 91 · function

```
void FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged()
```

AST · строки 91–96

```
94 Вызывает TagListWidget->RefreshOptions()
95 Вызывает Node->Modify()
```

<a id="sym-522242"></a>

## FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.cpp, строка 99 · function

```
bool FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled() const
```

AST · строки 99–105

```
101 Объявляет — const UEdGraphPin* EnableTagsPin = Node->GetEnableTagsPin();
104 Возвращает !(EnableTagsPin && FollowInputPinArray(*EnableTagsPin).Num())
```

<a id="sym-522243"></a>

## FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.cpp, строка 108 · function

```
FText FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip() const
```

AST · строки 108–120

```
110 Объявляет — const UEdGraphPin* EnableTagsPin = Node->GetEnableTagsPin();
112 Если (EnableTagsPin && FollowInputPinArray(*EnableTagsPin).Num())
114   Возвращает LOCTEXT("EnableTagsWidgetTooltip_Ignored","Disabled. When there are string nodes linked to the Enable Tags pin, the tag list is ignored.")
116 Иначе
118   Возвращает LOCTEXT("EnableTagsWidgetTooltip", "List of Tags that this node will enable.")
```

<a id="sym-522244"></a>

## FCustomizableObjectNodeMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeMeshSectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522239)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522245"></a>

## FCustomizableObjectNodeMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.h, строка 27 · prototype

```
void FCustomizableObjectNodeMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522240)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522246"></a>

## FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.h, строка 32 · prototype

```
void FCustomizableObjectNodeMeshSectionDetails::OnEnableTagsPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522241)

<a id="sym-522247"></a>

## FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.h, строка 37 · prototype

```
bool FCustomizableObjectNodeMeshSectionDetails::IsTagsPropertyWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522242)

Комментарий исходника

```
Disables/Enables the tags property widget.
```

<a id="sym-522248"></a>

## FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSectionDetails.h, строка 40 · prototype

```
FText FCustomizableObjectNodeMeshSectionDetails::TagsPropertyWidgetTooltip() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522243)

Комментарий исходника

```
Set the widget tooltip.
```

<a id="sym-522249"></a>

## UCustomizableObjectNodeMeshSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSwitch.cpp, строка 13 · function

```
void UCustomizableObjectNodeMeshSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–18

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Mesh
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-522250"></a>

## UCustomizableObjectNodeMeshSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshSwitch.h, строка 20 · prototype

```
void UCustomizableObjectNodeMeshSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522249)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-522251"></a>

## UCustomizableObjectNodeMeshVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshVariation.cpp, строка 12 · function

```
void UCustomizableObjectNodeMeshVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 12–26

```
14 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
16 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeVariationSerializationIssue)
18   Перебор — for (const FCustomizableObjectMeshVariation& OldVariation : Variations_DEPRECATED)
20     Объявляет — FCustomizableObjectVariation Variation;
21     Записывает в Variation.Tag значение OldVariation.Tag
23     Вызывает VariationsData.Add(Variation)
```

<a id="sym-522252"></a>

## UCustomizableObjectNodeMeshVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshVariation.cpp, строка 29 · function

```
FName UCustomizableObjectNodeMeshVariation::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает UEdGraphSchema_CustomizableObject::PC_Mesh
```

<a id="sym-522253"></a>

## UCustomizableObjectNodeMeshVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshVariation.h, строка 25 · prototype

```
UE_API void UCustomizableObjectNodeMeshVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522251)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522254"></a>

## UCustomizableObjectNodeMeshVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeMeshVariation.h, строка 28 · prototype

```
UE_API FName UCustomizableObjectNodeMeshVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522252)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-522255"></a>

## UCustomizableObjectNodeModifierBase::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 19 · function

```
FLinearColor UCustomizableObjectNodeModifierBase::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Modifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Modifier)
```

<a id="sym-522256"></a>

## UCustomizableObjectNodeModifierBase::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 25 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierBase::GetOutputPin() const
```

AST · строки 25–28

```
27 Возвращает FindPin(TEXT("Modifier"))
```

<a id="sym-522257"></a>

## UCustomizableObjectNodeModifierBase::RequiredTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 31 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierBase::RequiredTagsPin() const
```

Возвращает результат RequiredTagsPinRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает RequiredTagsPinRef.Get()
```

<a id="sym-522258"></a>

## UCustomizableObjectNodeModifierBase::GetNodeRequiredTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 37 · function

```
TArray<FString> UCustomizableObjectNodeModifierBase::GetNodeRequiredTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 37–69

```
39 Объявляет — const UEdGraphPin* ReqTagsPin = RequiredTagsPin();
41 Если (!ReqTagsPin)
43   Возвращает RequiredTags
46 Объявляет — const TArray<UEdGraphPin*> ConnectedPins = FollowInputPinArray(*ReqTagsPin);
48 Если (ConnectedPins.Num())
50   Объявляет — TArray<FString> OutTags;
52   Перебор — for (const UEdGraphPin* StringPin : ConnectedPins)
54     Объявляет — const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*StringPin, MacroContext);
56     Если (SourceStringPin)
58       Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
60         Вызывает OutTags.Add(StringNode->Value)
65   Возвращает OutTags
68 Возвращает RequiredTags
```

<a id="sym-522259"></a>

## UCustomizableObjectNodeModifierBase::IsApplicableTo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 72 · function

```
bool UCustomizableObjectNodeModifierBase::IsApplicableTo(UCustomizableObjectNode * Candidate)
```

AST · строки 72–120

```
74 Если (!Candidate)
76   Возвращает false
79 Объявляет — const FString InternalTag = Candidate->GetInternalTag();
80 Вызывает ensure(!InternalTag.IsEmpty())
82 Объявляет — TArray<FString> EnabledTags = Candidate->GetEnableTags();
83 Вызывает EnabledTags.Add(InternalTag)
85 Если (EnabledTags.Num())
87   Выбор ветви — switch ( MultipleTagPolicy )
89     Ветка EMutableMultipleTagPolicy::OnlyOneRequired
91       Перебор — for (const FString& RequiredTag : RequiredTags)
93         Если (InternalTag==RequiredTag || EnabledTags.Contains(RequiredTag))
95           Возвращает true
98       Выходит из ближайшего цикла или switch — break;
101     Ветка EMutableMultipleTagPolicy::AllRequired
103       Перебор — for (const FString& RequiredTag : RequiredTags)
105         Если (InternalTag != RequiredTag && !EnabledTags.Contains(RequiredTag))
107           Возвращает false
110       Возвращает true
113     Ветка default
115       Вызывает check(false)
119 Возвращает false
```

<a id="sym-522260"></a>

## UCustomizableObjectNodeModifierBase::GetPossiblyModifiedNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 123 · function

```
void UCustomizableObjectNodeModifierBase::GetPossiblyModifiedNodes(TArray<UCustomizableObjectNode * > & CandidateNodes)
```

AST · строки 123–146

```
126 Объявляет — UCustomizableObject* ThisNodeObject = GraphTraversal::GetObject(*this);
127 Объявляет — UCustomizableObject* RootObject = GraphTraversal::GetRootObject(ThisNodeObject);
129 Объявляет — TSet<UCustomizableObject*> AllCustomizableObject;
130 Вызывает GraphTraversal::GetAllObjectsInGraph(RootObject, AllCustomizableObject)
132 Перебор — for (const UCustomizableObject* CustObject : AllCustomizableObject)
134   Если (CustObject)
136     Перебор — for (const TObjectPtr<UEdGraphNode>& CandidateNode : CustObject->GetPrivate()->GetSource()->Nodes)
138       Объявляет — UCustomizableObjectNode* Typed = Cast<UCustomizableObjectNode>(CandidateNode);
139       Если (IsApplicableTo(Typed))
141         Вызывает CandidateNodes.Add(Typed)
```

<a id="sym-522261"></a>

## UCustomizableObjectNodeModifierBase::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 148 · function

```
void UCustomizableObjectNodeModifierBase::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 148–282

```
150 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
152 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
155 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddModifierPin)
158   Объявляет — UEdGraphPin* OldPin = FindPin(TEXT("Material"));
159   Если (OldPin)
161     Объявляет — UEdGraphPin* NewPin = FindPin(TEXT("Modifier"));
162     Если (!NewPin)
164       Записывает в NewPin значение CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
167     Объявляет — FGuid PinId = NewPin->PinId;
168     Вызывает NewPin->CopyPersistentDataFromOldPin(*OldPin)
169     Записывает в NewPin->PinId значение PinId
170     Записывает в NewPin->bHidden значение OldPin->bHidden
172     Вызывает CustomRemovePin(*OldPin)
175     Объявляет — TArray<UEdGraphPin*> LinksToRemove;
176     Цикл — for (int32 LinkIndex = 0; LinkIndex < NewPin->LinkedTo.Num(); ++LinkIndex)
178       Объявляет — UEdGraphPin* LinkedToPin = NewPin->LinkedTo[LinkIndex];
180       Если (!LinkedToPin)
182         Переходит к следующей итерации — continue;
185       Объявляет — UEdGraphNode* ToNode = LinkedToPin->GetOwningNode();
186       Если (!ToNode)
188         Переходит к следующей итерации — continue;
191       Если (UCustomizableObjectNodeObject* ToObjectNode = Cast<UCustomizableObjectNodeObject>(ToNode))
193         Объявляет — UEdGraphPin* ToModifierPin = ToObjectNode->ModifiersPin();
194         Если (ToModifierPin == LinkedToPin)
197           Переходит к следующей итерации — continue;
200         Если (ToModifierPin)
202           Вызывает LinksToRemove.Add(LinkedToPin)
203           Вызывает NewPin->MakeLinkTo(ToModifierPin)
209     Перебор — for (UEdGraphPin* LinkToRemove : LinksToRemove)
211       Вызывает NewPin->BreakLinkTo(LinkToRemove)
217 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixModifierPin)
220   Объявляет — UEdGraphPin* ModifierPin = FindPin(TEXT("Modifier"));
221   Если (ModifierPin)
224     Объявляет — TArray<UEdGraphPin*> LinksToRemove;
225     Цикл — for (int32 LinkIndex = 0; LinkIndex < ModifierPin->LinkedTo.Num(); ++LinkIndex)
227       Объявляет — UEdGraphPin* LinkedToPin = ModifierPin->LinkedTo[LinkIndex];
229       Если (!LinkedToPin)
231         Переходит к следующей итерации — continue;
234       Объявляет — UEdGraphNode* ToNode = LinkedToPin->GetOwningNode();
235       Если (!ToNode)
237         Переходит к следующей итерации — continue;
240       Если (UCustomizableObjectNodeObject* ToObjectNode = Cast<UCustomizableObjectNodeObject>(ToNode))
242         Объявляет — UEdGraphPin* ToModifierPin = ToObjectNode->ModifiersPin();
243         Если (ToModifierPin == LinkedToPin)
246           Переходит к следующей итерации — continue;
249         Если (ToModifierPin)
251           Вызывает LinksToRemove.Add(LinkedToPin)
252           Вызывает ModifierPin->MakeLinkTo(ToModifierPin)
254         Иначе
256           Вызывает ensure(false)
259       Иначе
266     Перебор — for (UEdGraphPin* LinkToRemove : LinksToRemove)
268       Вызывает ModifierPin->BreakLinkTo(LinkToRemove)
273 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
275   Если (!RequiredTagsPinRef.Get())
277     Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Target Tags"), LOCTEXT("TargetTags", "Target Tags"));
278     Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
279     Записывает в RequiredTagsPinRef значение Pin
```

<a id="sym-522262"></a>

## UCustomizableObjectNodeModifierBase::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 284 · function

```
void UCustomizableObjectNodeModifierBase::PostBackwardsCompatibleFixup()
```

AST · строки 284–342

```
286 Вызывает Super::PostBackwardsCompatibleFixup()
288 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
292 Объявляет — UEdGraphPin* NewPin = FindPin(TEXT("Modifier"));
293 Если (NewPin)
295   Цикл — for (int32 LinkIndex = 0; LinkIndex < NewPin->LinkedTo.Num(); ++LinkIndex)
297     Объявляет — UEdGraphPin* LinkedToPin = NewPin->LinkedTo[LinkIndex];
299     Если (!LinkedToPin)
301       Переходит к следующей итерации — continue;
304     Объявляет — UEdGraphNode* ToNode = LinkedToPin->GetOwningNode();
305     Если (!ToNode)
307       Переходит к следующей итерации — continue;
310     Если (LinkedToPin->PinType.PinCategory != Schema->PC_Modifier)
313       Объявляет — FString Msg = FString::Printf(TEXT("A modifier node has a legacy connection to a node [%s] without automatic upgrade support. Manual update is probably needed."), *ToNode->GetName());
314       Вызывает FCustomizableObjectEditorLogger::CreateLog(FText::FromString(Msg)) .Severity(EMessageSeverity::Warning) .Context(*this) .BaseObject(true) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
326 Перебор — for (const FLegacyTag& Tag : LegacyBackportsRequiredTags)
329   Если (RequiredTags.Contains(Tag.Tag))
331     Объявляет — UCustomizableObjectNode* ParentNode = GetCustomizableObjectExternalNode<UCustomizableObjectNode>(Tag.ParentObject.Get(), Tag.ParentNode);
332     Если (ParentNode)
334       Объявляет — TArray<FString>* NodeEnableTags = ParentNode->GetEnableTagsArray();
335       Если (NodeEnableTags)
337         Вызывает NodeEnableTags->AddUnique(Tag.Tag)
```

<a id="sym-522263"></a>

## UCustomizableObjectNodeModifierBase::MakeNodeAutoTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 345 · function

```
FString UCustomizableObjectNodeModifierBase::MakeNodeAutoTag(UEdGraphNode * Node)
```

AST · строки 345–351

```
347 Объявляет — const FString PackageName = Node->GetOutermost()->GetPathName();
348 Объявляет — const FString ShortName = FPackageName::GetShortName(PackageName);
349 Объявляет — FString NewLegacyTag = FString::Printf(TEXT("%s_%s"), *ShortName, *Node->NodeGuid.ToString());
350 Возвращает NewLegacyTag
```

<a id="sym-522264"></a>

## UCustomizableObjectNodeModifierBase::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.cpp, строка 354 · function

```
void UCustomizableObjectNodeModifierBase::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 354–359

```
356 Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Target Tags"), LOCTEXT("TargetTags", "Target Tags"));
357 Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
358 Записывает в RequiredTagsPinRef значение Pin
```

<a id="sym-522265"></a>

## FLegacyTag::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 29 · prototype

```
bool FLegacyTag::operator ==(const FLegacyTag &) const
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-522266"></a>

## UCustomizableObjectNodeModifierBase::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 52 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeModifierBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522255)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522267"></a>

## UCustomizableObjectNodeModifierBase::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 55 · prototype

```
UE_API void UCustomizableObjectNodeModifierBase::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522261)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522268"></a>

## UCustomizableObjectNodeModifierBase::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 56 · prototype

```
UE_API void UCustomizableObjectNodeModifierBase::PostBackwardsCompatibleFixup()
```

[Разбор связанной реализации](symbols-0523.md#sym-522262)

<a id="sym-522269"></a>

## UCustomizableObjectNodeModifierBase::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 57 · prototype

```
UE_API void UCustomizableObjectNodeModifierBase::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522264)

<a id="sym-522270"></a>

## UCustomizableObjectNodeModifierBase::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 60 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierBase::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522256)

Комментарий исходника

```
Own interface
```

<a id="sym-522271"></a>

## UCustomizableObjectNodeModifierBase::RequiredTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 61 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierBase::RequiredTagsPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522257)

<a id="sym-522272"></a>

## UCustomizableObjectNodeModifierBase::GetNodeRequiredTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 62 · prototype

```
UE_API TArray<FString> UCustomizableObjectNodeModifierBase::GetNodeRequiredTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522258)

<a id="sym-522273"></a>

## UCustomizableObjectNodeModifierBase::IsApplicableTo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 65 · prototype

```
UE_API bool UCustomizableObjectNodeModifierBase::IsApplicableTo(UCustomizableObjectNode * Candidate)
```

[Разбор связанной реализации](symbols-0523.md#sym-522259)

Комментарий исходника

```
Return true if the tags and policy in this node would make this node modify the given parameter node.
```

<a id="sym-522274"></a>

## UCustomizableObjectNodeModifierBase::GetPossiblyModifiedNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 71 · prototype

```
UE_API void UCustomizableObjectNodeModifierBase::GetPossiblyModifiedNodes(TArray<UCustomizableObjectNode * > &)
```

[Разбор связанной реализации](symbols-0523.md#sym-522260)

Комментарий исходника

```
Get the list of all nodes of this object that may be affected by this modifier. This is an approximate
query: it includes all nodes that may be affected by this modifier but it may include nodes that will not 
be modified by this modifier because of other conditions.
```

<a id="sym-522275"></a>

## UCustomizableObjectNodeModifierBase::MakeNodeAutoTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBase.h, строка 74 · prototype

```
UE_API FString UCustomizableObjectNodeModifierBase::MakeNodeAutoTag(UEdGraphNode *)
```

[Разбор связанной реализации](symbols-0523.md#sym-522263)

Комментарий исходника

```
Generate a tag that is unique and stable for the given node.
```

<a id="sym-522276"></a>

## FCustomizableObjectNodeModifierBaseDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierBaseDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierBaseDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable( new FCustomizableObjectNodeModifierBaseDetails )
```

<a id="sym-522277"></a>

## FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.cpp, строка 31 · function

```
void FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–88

```
33 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
35 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
36 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
38   Записывает в Node значение Cast<UCustomizableObjectNodeModifierBase>( DetailsView->GetSelectedObjects()[0].Get() )
41 Если (!Node)
43   Завершает вызов без значения
47 Объявляет — IDetailCategoryBuilder& ModifierCategory = DetailBuilder.EditCategory("Modifier");
48 Вызывает ModifierCategory.SetSortOrder(-10000)
51 Записывает в RequiredTagsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierBase, RequiredTags), UCustomizableObjectNodeModifierBase::StaticClass())
52 Вызывает DetailBuilder.HideProperty(RequiredTagsPropertyHandle)
54 Вызывает RequiredTagsPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged))
55 Вызывает RequiredTagsPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged))
57 Записывает в TagsPolicyPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierBase, MultipleTagPolicy), UCustomizableObjectNodeModifierBase::StaticClass())
58 Вызывает TagsPolicyPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged))
60 Операция — ModifierCategory.AddCustomRow(FText::FromString(TEXT("Target Tags"))) .PropertyHandleList({ RequiredTagsPropertyHandle }) .NameContent() .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0,4.0f,0,4.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ModifierDetails_RequiredTags", "Target Tags")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SAssignNew(this->TagListWidget, SMutableTagListWidget) .Node(Node) .TagArray(&Node->RequiredTags) .EmptyListText(LOCTEXT("ModifierDetails_NoRequiredTagsWarning", "Warning: There are no required tags, so this modifier will not do anything.")) .OnTagListChanged( this, &FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged ) .IsEnabled(this, &FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip) ]
```

<a id="sym-522278"></a>

## FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.cpp, строка 91 · function

```
void FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged()
```

AST · строки 91–96

```
94 Вызывает TagListWidget->RefreshOptions()
95 Вызывает Node->Modify()
```

<a id="sym-522279"></a>

## FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.cpp, строка 99 · function

```
bool FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled() const
```

AST · строки 99–105

```
101 Объявляет — const UEdGraphPin* ReqTagsPin = Node->RequiredTagsPin();
104 Возвращает !(ReqTagsPin && FollowInputPinArray(*ReqTagsPin).Num())
```

<a id="sym-522280"></a>

## FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.cpp, строка 108 · function

```
FText FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip() const
```

AST · строки 108–120

```
110 Объявляет — const UEdGraphPin* ReqTagsPin = Node->RequiredTagsPin();
112 Если (ReqTagsPin && FollowInputPinArray(*ReqTagsPin).Num())
114   Возвращает LOCTEXT("RequiredTagsWidgetTooltip_Ignored", "Disabled. When there are string nodes linked to the Target Tags pin, the tag list is ignored.")
116 Иначе
118   Возвращает LOCTEXT("RequiredTagsWidgetTooltip", "Collection of tags to be used to decide which Mesh Sections will get the action of this Modifier.")
```

<a id="sym-522281"></a>

## FCustomizableObjectNodeModifierBaseDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierBaseDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522276)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522282"></a>

## FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.h, строка 27 · prototype

```
void FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522277)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522283"></a>

## FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.h, строка 32 · prototype

```
void FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522278)

Комментарий исходника

```
Called when a required tags or policy property has changed, potentially changing the modified nodes.
```

<a id="sym-522284"></a>

## FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.h, строка 37 · prototype

```
bool FCustomizableObjectNodeModifierBaseDetails::IsTagsPropertyWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522279)

Комментарий исходника

```
Disables/Enables the tags property widget.
```

<a id="sym-522285"></a>

## FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierBaseDetails.h, строка 40 · prototype

```
FText FCustomizableObjectNodeModifierBaseDetails::TagsPropertyWidgetTooltip() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522280)

Комментарий исходника

```
Set the widget tooltip.
```

<a id="sym-522286"></a>

## UCustomizableObjectNodeModifierClipDeform::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 44 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipDeform::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522104)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522287"></a>

## UCustomizableObjectNodeModifierClipDeform::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 45 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipDeform::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522105)

<a id="sym-522288"></a>

## UCustomizableObjectNodeModifierClipDeform::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 48 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipDeform::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522100)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522289"></a>

## UCustomizableObjectNodeModifierClipDeform::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 49 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipDeform::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522101)

<a id="sym-522290"></a>

## UCustomizableObjectNodeModifierClipDeform::IsExperimental

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 50 · prototype

```
UE_API bool UCustomizableObjectNodeModifierClipDeform::IsExperimental() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522102)

<a id="sym-522291"></a>

## UCustomizableObjectNodeModifierClipDeform::ClipShapePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipDeform.h, строка 55 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierClipDeform::ClipShapePin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522103)

Комментарий исходника

```
Input pins.
```

<a id="sym-522292"></a>

## UCustomizableObjectNodeModifierClipMorph::UCustomizableObjectNodeModifierClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 82 · prototype

```
UE_API UCustomizableObjectNodeModifierClipMorph::UCustomizableObjectNodeModifierClipMorph()
```

[Разбор связанной реализации](symbols-0523.md#sym-522106)

<a id="sym-522293"></a>

## UCustomizableObjectNodeModifierClipMorph::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 85 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522114)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522294"></a>

## UCustomizableObjectNodeModifierClipMorph::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 86 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0523.md#sym-522115)

<a id="sym-522295"></a>

## UCustomizableObjectNodeModifierClipMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 89 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522117)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522296"></a>

## UCustomizableObjectNodeModifierClipMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 90 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipMorph::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522120)

<a id="sym-522297"></a>

## UCustomizableObjectNodeModifierClipMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 93 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522116)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522298"></a>

## UCustomizableObjectNodeModifierClipMorph::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 94 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522118)

<a id="sym-522299"></a>

## UCustomizableObjectNodeModifierClipMorph::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 95 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522119)

<a id="sym-522300"></a>

## UCustomizableObjectNodeModifierClipMorph::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 98 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierClipMorph::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522113)

Комментарий исходника

```
Own interface
```

<a id="sym-522301"></a>

## UCustomizableObjectNodeModifierClipMorph::GetOriginWithOffset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 100 · prototype

```
UE_API FVector UCustomizableObjectNodeModifierClipMorph::GetOriginWithOffset() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522107)

<a id="sym-522302"></a>

## UCustomizableObjectNodeModifierClipMorph::FindLocalAxes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 101 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::FindLocalAxes(FVector & Right,FVector & Up,FVector & Forward) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522108)

<a id="sym-522303"></a>

## UCustomizableObjectNodeModifierClipMorph::ChangeStartOffsetTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 106 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::ChangeStartOffsetTransform()
```

[Разбор связанной реализации](symbols-0523.md#sym-522109)

Комментарий исходника

```
Change StartOffset from World to Local of the other way around
```

<a id="sym-522304"></a>

## UCustomizableObjectNodeModifierClipMorph::InvertNormals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 111 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::InvertNormals()
```

[Разбор связанной реализации](symbols-0523.md#sym-522110)

Комментарий исходника

```
Invert the normals of the Clipping plane
```

<a id="sym-522305"></a>

## UCustomizableObjectNodeModifierClipMorph::UpdateOriginAndNormal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 116 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipMorph::UpdateOriginAndNormal()
```

[Разбор связанной реализации](symbols-0523.md#sym-522111)

Комментарий исходника

```
Update the origin and normal based on the BoneName property
```

<a id="sym-522306"></a>

## UCustomizableObjectNodeModifierClipMorph::GetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorph.h, строка 123 · prototype

```
UE_API TStrongObjectPtr<USkeletalMesh> UCustomizableObjectNodeModifierClipMorph::GetReferenceSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522112)

Комментарий исходника

```
Get the reference skeletal mesh based on the ReferenceSkeletonComponent property
@return The skeletal mesh component used as reference for the ReferenceSkeletonComponent property.
Null if the ReferenceSkeletonComponent is not valid
```

<a id="sym-522307"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierClipMorphDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeModifierClipMorphDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable(new FCustomizableObjectNodeModifierClipMorphDetails)
```

<a id="sym-522308"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 29 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–92

```
31 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
33 Записывает в Node значение nullptr
34 Записывает в DetailBuilderPtr значение &DetailBuilder
36 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
37 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
39   Записывает в Node значение TStrongObjectPtr(Cast<UCustomizableObjectNodeModifierClipMorph>(DetailsView->GetSelectedObjects()[0].Get()))
43 Если (!Node)
45   Объявляет — IDetailCategoryBuilder& BlocksCategory = DetailBuilder.EditCategory("MeshToClipAndMorph");
46   Операция — BlocksCategory.AddCustomRow(LOCTEXT("Node", "Node")) [ SNew(STextBlock) .Text(LOCTEXT("ClipMorphDetails_InvertNormal_NodeNotFound", "Node not found")) ]
51   Завершает вызов без значения
55 Объявляет — const TSharedPtr<IPropertyHandle> ReferenceSkeletonIndexPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipMorph, ReferenceSkeletonComponent));
56 Объявляет — const FSimpleDelegate OnReferenceSkeletonComponentChangedDelegate = FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierClipMorphDetails::OnReferenceSkeletonComponentChanged);
58 Вызывает ReferenceSkeletonIndexPropertyHandle->SetOnPropertyValueChanged(OnReferenceSkeletonComponentChangedDelegate)
61 Объявляет — const TSharedRef<IPropertyHandle> BoneProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierClipMorph, BoneName));
62 Объявляет — const FSimpleDelegate OnBoneNamePropertyResetHandle = FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierClipMorphDetails::OnBoneNameReset);
64 Вызывает BoneProperty->SetOnPropertyResetToDefault(OnBoneNamePropertyResetHandle)
67 Вызывает CacheSkeletalMesh()
68 Если (SkeletalMesh)
70   Вызывает CacheSkeletalMeshBoneNames()
75 Операция — DetailBuilder.EditDefaultProperty(BoneProperty) ->CustomWidget() .Visibility(TAttribute<EVisibility>(this, &FCustomizableObjectNodeModifierClipMorphDetails::ShouldBoneDropdownBeVisible)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ClipMorphDetails_BoneName", "Bone Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(BoneSelectionComboBox,STextComboBox) .OptionsSource(&BoneComboOptions) .InitiallySelectedItem(InitiallySelectedBone) .OnSelectionChanged(this, &FCustomizableObjectNodeModifierClipMorphDetails::OnBoneComboBoxSelectionChanged, BoneProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-522309"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 95 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMesh()
```

AST · строки 95–103

```
97 Если (!Node)
99   Завершает вызов без значения
102 Записывает в SkeletalMesh значение Node->GetReferenceSkeletalMesh()
```

<a id="sym-522310"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMeshBoneNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 106 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMeshBoneNames()
```

AST · строки 106–132

```
108 Вызывает BoneComboOptions.Empty()
109 Вызывает InitiallySelectedBone.Reset()
111 Если (BoneSelectionComboBox)
114   Вызывает BoneSelectionComboBox->ClearSelection()
117 Если (SkeletalMesh)
119   Цикл — for (int32 i = 0; i < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
121     Объявляет — const FName BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(i);
122     Вызывает BoneComboOptions.Add(MakeShareable(new FString(BoneName.ToString())))
124     Если (BoneName == Node->BoneName)
126       Записывает в InitiallySelectedBone значение BoneComboOptions.Last()
130   Вызывает BoneComboOptions.Sort(CompareNames)
```

<a id="sym-522311"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnBoneNameReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 135 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnBoneNameReset()
```

AST · строки 135–142

```
137 Если (BoneSelectionComboBox)
140   Вызывает BoneSelectionComboBox->ClearSelection()
```

<a id="sym-522312"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnBoneComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 145 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnBoneComboBoxSelectionChanged(TSharedPtr<FString> InSelectedBoneName,ESelectInfo::Type InSelectInfo,TSharedRef<IPropertyHandle> BoneProperty)
```

AST · строки 145–156

```
148 Если (InSelectedBoneName.IsValid())
150   Вызывает BoneProperty->SetValue(*InSelectedBoneName)
152 Иначе
154   Вызывает BoneProperty->ResetToDefault()
```

<a id="sym-522313"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnReferenceSkeletonComponentChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 159 · function

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnReferenceSkeletonComponentChanged()
```

AST · строки 159–163

```
161 Вызывает CacheSkeletalMesh()
162 Вызывает CacheSkeletalMeshBoneNames()
```

<a id="sym-522314"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::ShouldBoneDropdownBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.cpp, строка 166 · function

```
EVisibility FCustomizableObjectNodeModifierClipMorphDetails::ShouldBoneDropdownBeVisible() const
```

AST · строки 166–174

```
168 Если (BoneComboOptions.Num() > 0)
170   Возвращает EVisibility::Visible
173 Возвращает EVisibility::Collapsed
```

<a id="sym-522315"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierClipMorphDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522307)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522316"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 25 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522308)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522317"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 30 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMesh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522309)

Комментарий исходника

```
Store the Skeletal Mesh of the current node for later access.
```

<a id="sym-522318"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMeshBoneNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 33 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::CacheSkeletalMeshBoneNames()
```

[Разбор связанной реализации](symbols-0523.md#sym-522310)

Комментарий исходника

```
If a skeletal mesh has been cached this method will cache the name of the bones part of the skeleton of the cached skeletal mesh
```

<a id="sym-522319"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnBoneNameReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 36 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnBoneNameReset()
```

[Разбор связанной реализации](symbols-0523.md#sym-522311)

Комментарий исходника

```
Method invoked each time the BoneName property gets reset from the UI
```

<a id="sym-522320"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnBoneComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 44 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnBoneComboBoxSelectionChanged(TSharedPtr<FString> InSelectedBoneName,ESelectInfo::Type InSelectInfo,TSharedRef<IPropertyHandle> BoneProperty)
```

[Разбор связанной реализации](symbols-0523.md#sym-522312)

Комментарий исходника

```
Method invoked each time the selected boneName in the exposed combobox is changed by the user
@param InSelectedBoneName The new selected bone name
@param InSelectInfo The type of selection (combobox selection)
@param BoneProperty The property to be updated with the string found in InSelection
```

<a id="sym-522321"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::OnReferenceSkeletonComponentChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 47 · prototype

```
void FCustomizableObjectNodeModifierClipMorphDetails::OnReferenceSkeletonComponentChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522313)

Комментарий исходника

```
Method invoked each time the component name property gets its value updated
```

<a id="sym-522322"></a>

## FCustomizableObjectNodeModifierClipMorphDetails::ShouldBoneDropdownBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipMorphDetails.h, строка 53 · prototype

```
EVisibility FCustomizableObjectNodeModifierClipMorphDetails::ShouldBoneDropdownBeVisible() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522314)

Комментарий исходника

```
Determines if the bone dropdown should be visible or not
@return The visibility state to use for the bone name dropdown.
```

<a id="sym-522323"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnTransformChanged,const FTransform &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (OnTransformChanged,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-522324"></a>

## UCustomizableObjectNodeModifierClipWithMesh::UCustomizableObjectNodeModifierClipWithMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 54 · prototype

```
UE_API UCustomizableObjectNodeModifierClipWithMesh::UCustomizableObjectNodeModifierClipWithMesh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522121)

<a id="sym-522325"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 57 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipWithMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522125)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522326"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 58 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipWithMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522128)

<a id="sym-522327"></a>

## UCustomizableObjectNodeModifierClipWithMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 61 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522122)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522328"></a>

## UCustomizableObjectNodeModifierClipWithMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 62 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522123)

<a id="sym-522329"></a>

## UCustomizableObjectNodeModifierClipWithMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 63 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522124)

<a id="sym-522330"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 66 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierClipWithMesh::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522126)

Комментарий исходника

```
Own interface
```

<a id="sym-522331"></a>

## UCustomizableObjectNodeModifierClipWithMesh::GetClipMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithMesh.h, строка 68 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierClipWithMesh::GetClipMeshPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522127)

<a id="sym-522332"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 17 · function

```
void UCustomizableObjectNodeModifierClipWithUVMask::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 17–26

```
19 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
21 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Texture, TEXT("Clip Mask"), LOCTEXT("ClipMask", "Clip Mask"))
22 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
25 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522333"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 29 · function

```
FText UCustomizableObjectNodeModifierClipWithUVMask::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Clip_With_UV_Mask", "Clip With UV Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("Clip_With_UV_Mask", "Clip With UV Mask")
```

<a id="sym-522334"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 35 · function

```
void UCustomizableObjectNodeModifierClipWithUVMask::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 35–45

```
37 Вызывает Super::PinConnectionListChanged(Pin)
39 Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = GetGraphEditor();
41 Если (Editor.IsValid())
43   Вызывает Editor->UpdateGraphNodeProperties()
```

<a id="sym-522335"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 48 · function

```
void UCustomizableObjectNodeModifierClipWithUVMask::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 48–59

```
50 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
52 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
54 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UnifyRequiredTags)
56   Записывает в RequiredTags значение Tags_DEPRECATED
57   Вызывает Tags_DEPRECATED.Empty()
```

<a id="sym-522336"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::ClipMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 62 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierClipWithUVMask::ClipMaskPin() const
```

AST · строки 62–65

```
64 Возвращает FindPin(TEXT("Clip Mask"))
```

<a id="sym-522337"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.cpp, строка 68 · function

```
FText UCustomizableObjectNodeModifierClipWithUVMask::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Clip_Mask_Tooltip", "Removes the part of a material that has a UV layout inside a mask defined with a texture.\nIt only removes the faces that fall completely inside the mask, along with the vertices and edges that define only faces that are deleted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("Clip_Mask_Tooltip", "Removes the part of a material that has a UV layout inside a mask defined with a texture.\nIt only removes the faces that fall completely inside the mask, along with the vertices and edges that define only faces that are deleted.")
```

<a id="sym-522338"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 39 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipWithUVMask::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522333)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522339"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 40 · prototype

```
UE_API FText UCustomizableObjectNodeModifierClipWithUVMask::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522337)

<a id="sym-522340"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 43 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithUVMask::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522332)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522341"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 44 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithUVMask::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522334)

<a id="sym-522342"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 45 · prototype

```
UE_API void UCustomizableObjectNodeModifierClipWithUVMask::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522335)

<a id="sym-522343"></a>

## UCustomizableObjectNodeModifierClipWithUVMask::ClipMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierClipWithUVMask.h, строка 51 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeModifierClipWithUVMask::ClipMaskPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522336)

Комментарий исходника

```
Access to input pins.
```

<a id="sym-522344"></a>

## UCustomizableObjectNodeModifierEditLayoutBlocks::UCustomizableObjectNodeModifierEditLayoutBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditLayoutBlocks.h, строка 19 · prototype

```
UE_API UCustomizableObjectNodeModifierEditLayoutBlocks::UCustomizableObjectNodeModifierEditLayoutBlocks()
```

[Разбор связанной реализации](symbols-0522.md#sym-521872)

<a id="sym-522345"></a>

## UCustomizableObjectNodeModifierEditMeshSectionBase::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionBase.cpp, строка 21 · function

```
void UCustomizableObjectNodeModifierEditMeshSectionBase::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 21–65

```
23 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
25 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ConvertEditAndExtendToModifiers)
28   Объявляет — UCustomizableObjectNode* ParentNode = GetCustomizableObjectExternalNode<UCustomizableObjectNode>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
30   Если (ParentNode)
33     Объявляет — FString NewLegacyTag = MakeNodeAutoTag(ParentNode);
34     Вызывает RequiredTags.Add(NewLegacyTag)
36     Объявляет — TArray<FString>* NodeEnableTags = ParentNode->GetEnableTagsArray();
37     Если (NodeEnableTags)
39       Вызывает NodeEnableTags->AddUnique(NewLegacyTag)
41     Иначе
44       Вызывает ensure(false)
45       Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierEditMeshSectionBase version upgrade failed.", *GetOutermost()->GetName())
50     Объявляет — UCustomizableObject* ThisNodeObject = GraphTraversal::GetObject(*this);
51     Если (ParentMaterialObject_DEPRECATED != ThisNodeObject)
53       Объявляет — FLegacyTag LegacyTag;
54       Записывает в LegacyTag.ParentObject значение ParentMaterialObject_DEPRECATED
55       Записывает в LegacyTag.ParentNode значение ParentMaterialNodeId_DEPRECATED
56       Записывает в LegacyTag.Tag значение NewLegacyTag
57       Вызывает LegacyBackportsRequiredTags.AddUnique(LegacyTag)
60   Иначе
62     Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCustomizableObjectNodeModifierEditMeshSectionBase has no parent. It will not be upgraded.", *GetOutermost()->GetName())
```

<a id="sym-522346"></a>

## UCustomizableObjectNodeModifierEditMeshSectionBase::GetPossibleParentLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionBase.cpp, строка 68 · function

```
UCustomizableObjectLayout * UCustomizableObjectNodeModifierEditMeshSectionBase::GetPossibleParentLayout()
```

AST · строки 68–105

```
70 Вызывает MUTABLE_CPUPROFILER_SCOPE(GetPossibleParentLayout)
73 Объявляет — UCustomizableObjectLayout* ParentLayout = nullptr;
75 Объявляет — TArray<UCustomizableObjectNode*> CandidateNodes;
76 Вызывает GetPossiblyModifiedNodes(CandidateNodes)
79 Перебор — for (UCustomizableObjectNode* Candidate : CandidateNodes)
81   Объявляет — TArray<UCustomizableObjectLayout*> AllLayouts;
83   Если (UCONodeSkeletalMeshSection* MeshSectionNode = Cast<UCONodeSkeletalMeshSection>(Candidate))
85     Записывает в AllLayouts значение MeshSectionNode->GetLayouts()
88   Иначе
88     Если (UCONodeModifierExtendSkeletalMeshSection* ExtendNode = Cast<UCONodeModifierExtendSkeletalMeshSection>(Candidate))
90       Записывает в AllLayouts значение ExtendNode->GetLayouts()
93   Если (AllLayouts.IsValidIndex(ParentLayoutIndex))
95     Записывает в ParentLayout значение AllLayouts[ParentLayoutIndex]
98   Если (ParentLayout)
100     Выходит из ближайшего цикла или switch — break;
104 Возвращает ParentLayout
```

<a id="sym-522347"></a>

## UCustomizableObjectNodeModifierEditMeshSectionBase::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionBase.h, строка 34 · prototype

```
void UCustomizableObjectNodeModifierEditMeshSectionBase::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522345)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522348"></a>

## UCustomizableObjectNodeModifierEditMeshSectionBase::GetPossibleParentLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionBase.h, строка 39 · prototype

```
UCustomizableObjectLayout * UCustomizableObjectNodeModifierEditMeshSectionBase::GetPossibleParentLayout()
```

[Разбор связанной реализации](symbols-0523.md#sym-522346)

Комментарий исходника

```
Scan all the related objects and find a candidate layout where this modifier can be applied.
```

<a id="sym-522349"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierEditMeshSectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierEditMeshSectionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable( new FCustomizableObjectNodeModifierEditMeshSectionDetails)
```

<a id="sym-522350"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.cpp, строка 31 · function

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–108

```
33 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
35 Записывает в Node значение nullptr
36 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
37 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
39   Записывает в Node значение Cast<UCONodeModifierEditSkeletalMeshSection>(DetailsView->GetSelectedObjects()[0].Get())
43 Объявляет — IDetailCategoryBuilder& LayoutCategory = DetailBuilder.EditCategory("Layout Editor");
45 Если (!Node)
47   Операция — LayoutCategory.AddCustomRow(LOCTEXT("BlocksDetails_NodeNotFound", "NodeNotFound")) [ SNew(STextBlock) .Text(LOCTEXT("Node not found", "Node not found")) ]
52   Завершает вызов без значения
57 Вызывает UVChannelOptions.Empty()
59 Объявляет — TSharedPtr<FString> CurrentUVChannel;
60 Цикл — for (int32 Index = 0; Index < 4; ++Index)
62   Вызывает UVChannelOptions.Add(MakeShareable(new FString(FString::Printf(TEXT("%d"), Index))))
64   Если (Node->ParentLayoutIndex == Index)
66     Записывает в CurrentUVChannel значение UVChannelOptions.Last()
70 Объявляет — IDetailGroup& LayoutOptionsGroup = LayoutCategory.AddGroup(TEXT("EditLayoutGroup"), LOCTEXT("EditMeshSection", "Edit Layout"), false, true);
71 Операция — LayoutOptionsGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("UVChannel", "Edit UV Channel")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(STextComboBox) .InitiallySelectedItem(CurrentUVChannel) .OptionsSource(&UVChannelOptions) .OnSelectionChanged(this, &FCustomizableObjectNodeModifierEditMeshSectionDetails::OnUVChannelChanged) .Font(DetailBuilder.GetDetailFont()) ]
89 Объявляет — TArray<FLayoutEditorMeshSection> MeshSectionsAndLayouts;
92 Объявляет — FLayoutEditorMeshSection& MeshSection = MeshSectionsAndLayouts.AddDefaulted_GetRef();
93 Записывает в MeshSection.MeshName значение MakeShareable(new FString("NameNone"))
94 Вызывает MeshSection.Layouts.Add(Node->Layout)
96 Записывает в LayoutBlocksEditor значение SNew(SCustomizableObjectLayoutEditor) .Node(Node) .MeshSections(MeshSectionsAndLayouts) .OnPreUpdateLayoutDelegate(this, &FCustomizableObjectNodeModifierEditMeshSectionDetails::OnPreUpdateLayout)
101 Объявляет — FCustomizableObjectLayoutEditorDetailsBuilder LayoutEditorBuilder;
102 Записывает в LayoutEditorBuilder.LayoutEditor значение LayoutBlocksEditor
103 Записывает в LayoutEditorBuilder.bShowGridSize значение true
105 Вызывает LayoutEditorBuilder.CustomizeDetails(DetailBuilder)
107 Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522351"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.cpp, строка 111 · function

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnRequiredTagsPropertyChanged()
```

AST · строки 111–119

```
113 Вызывает FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged()
115 Если (ensure(LayoutBlocksEditor))
117   Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522352"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnPreUpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.cpp, строка 122 · function

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnPreUpdateLayout()
```

AST · строки 122–132

```
124 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectNodeModifierEditMeshSectionDetails_UpdateLayout)
126 Если (ensure(LayoutBlocksEditor))
129   Объявляет — UCustomizableObjectLayout* ParentLayout = Node->GetPossibleParentLayout();
130   Вызывает LayoutBlocksEditor->SetUVsOverride(ParentLayout)
```

<a id="sym-522353"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.cpp, строка 135 · function

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnUVChannelChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 135–152

```
137 Если (!Node->Layout || !LayoutBlocksEditor)
139   Завершает вызов без значения
142 Объявляет — int32 Index = UVChannelOptions.Find(NewSelection);
144 Если (Node->ParentLayoutIndex != Index)
146   Записывает в Node->ParentLayoutIndex значение Index
148   Вызывает Node->Modify()
150   Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522354"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierEditMeshSectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522349)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522355"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.h, строка 23 · prototype

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522350)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522356"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.h, строка 26 · prototype

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnRequiredTagsPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522351)

Комментарий исходника

```
FCustomizableObjectNodeModifierBaseDetails interface.
```

<a id="sym-522357"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.h, строка 38 · prototype

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnUVChannelChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0523.md#sym-522353)

Комментарий исходника

```
Layout Options Callbacks
```

<a id="sym-522358"></a>

## FCustomizableObjectNodeModifierEditMeshSectionDetails::OnPreUpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierEditMeshSectionDetails.h, строка 41 · prototype

```
void FCustomizableObjectNodeModifierEditMeshSectionDetails::OnPreUpdateLayout()
```

[Разбор связанной реализации](symbols-0523.md#sym-522352)

Комментарий исходника

```
Reset the layout in the widget to force a refresh.
```

<a id="sym-522359"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierExtendMeshSectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierExtendMeshSectionDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable( new FCustomizableObjectNodeModifierExtendMeshSectionDetails )
```

<a id="sym-522360"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.cpp, строка 30 · function

```
void FCustomizableObjectNodeModifierExtendMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–87

```
32 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
34 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
35 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
37   Записывает в Node значение Cast<UCONodeModifierExtendSkeletalMeshSection>( DetailsView->GetSelectedObjects()[0].Get() )
40 Если (!Node)
42   Завершает вызов без значения
46 Объявляет — IDetailCategoryBuilder& TagsCategory = DetailBuilder.EditCategory("EnableTags");
47 Вызывает TagsCategory.SetSortOrder(-5000)
51 Записывает в EnableTagsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCONodeModifierExtendSkeletalMeshSection, Tags), UCONodeModifierExtendSkeletalMeshSection::StaticClass())
52 Вызывает DetailBuilder.HideProperty(EnableTagsPropertyHandle)
54 Вызывает EnableTagsPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnRequiredTagsPropertyChanged))
55 Вызывает EnableTagsPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnRequiredTagsPropertyChanged))
57 Операция — TagsCategory.AddCustomRow(FText::FromString(TEXT("Enable Tags"))) .PropertyHandleList({ EnableTagsPropertyHandle }) .NameContent() .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0, 4.0f, 0, 4.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ExtendMeshSectionDetails_Tags", "Tags enabled for extended data")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SAssignNew(this->EnableTagListWidget, SMutableTagListWidget) .Node(Node) .TagArray(&Node->Tags) .AllowInternalTags(false) .EmptyListText(LOCTEXT("ExtendMeshSectionDetails_NoTags", "No tags enabled by this extended mesh section.")) .OnTagListChanged(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnEnableTagsPropertyChanged) .IsEnabled(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled) .ToolTipText(this, &FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip) ]
```

<a id="sym-522361"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnEnableTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.cpp, строка 90 · function

```
void FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnEnableTagsPropertyChanged()
```

AST · строки 90–95

```
93 Вызывает EnableTagListWidget->RefreshOptions()
94 Вызывает Node->Modify()
```

<a id="sym-522362"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.cpp, строка 98 · function

```
bool FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled() const
```

AST · строки 98–104

```
100 Объявляет — const UEdGraphPin* EnableTagsPin = Node->GetEnableTagsPin();
103 Возвращает !(EnableTagsPin && FollowInputPinArray(*EnableTagsPin).Num())
```

<a id="sym-522363"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.cpp, строка 107 · function

```
FText FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip() const
```

AST · строки 107–119

```
109 Объявляет — const UEdGraphPin* EnableTagsPin = Node->GetEnableTagsPin();
111 Если (EnableTagsPin && FollowInputPinArray(*EnableTagsPin).Num())
113   Возвращает LOCTEXT("EnableTagsWidgetTooltip_Ignored", "Disabled. When there are string nodes linked to the Enable Tags pin, the tag list is ignored.")
115 Иначе
117   Возвращает LOCTEXT("EnableTagsWidgetTooltip", "List of Tags that this node will enable.")
```

<a id="sym-522364"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierExtendMeshSectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522359)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522365"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.h, строка 29 · prototype

```
void FCustomizableObjectNodeModifierExtendMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522360)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522366"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.h, строка 34 · prototype

```
bool FCustomizableObjectNodeModifierExtendMeshSectionDetails::IsTagsPropertyWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522362)

Комментарий исходника

```
Disables/Enables the tags property widget.
```

<a id="sym-522367"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.h, строка 37 · prototype

```
FText FCustomizableObjectNodeModifierExtendMeshSectionDetails::TagsPropertyWidgetTooltip() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522363)

Комментарий исходника

```
Set the widget tooltip.
```

<a id="sym-522368"></a>

## FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnEnableTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierExtendMeshSectionDetails.h, строка 50 · prototype

```
void FCustomizableObjectNodeModifierExtendMeshSectionDetails::OnEnableTagsPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522361)

<a id="sym-522369"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 20 · function

```
void UCustomizableObjectNodeModifierMorphMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 20–29

```
22 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
23 Записывает в FactorPinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Factor"), LOCTEXT("Factor", "Factor"))
25 Записывает в MorphTargetNamePinRef значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Morph Target Name"), LOCTEXT("MorphTargetName", "Morph Target Name"))
28 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522370"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 32 · function

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Morph_MeshSection", "Morph Mesh Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("Morph_MeshSection", "Morph Mesh Section")
```

<a id="sym-522371"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 38 · function

```
FString UCustomizableObjectNodeModifierMorphMeshSection::GetRefreshMessage() const
```

AST · строки 38–41

```
40 Возвращает "Morph Target not found in the SkeletalMesh. Please Refresh Node and select a valid morph option."
```

<a id="sym-522372"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 44 · function

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Morph_Material_Tooltip", "Fully activate one morph of a parent's material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LOCTEXT("Morph_Material_Tooltip", "Fully activate one morph of a parent's material.")
```

<a id="sym-522373"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 50 · function

```
bool UCustomizableObjectNodeModifierMorphMeshSection::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-522374"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::IsMorphTargetNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 56 · function

```
bool UCustomizableObjectNodeModifierMorphMeshSection::IsMorphTargetNamePin(const UEdGraphPin & Pin) const
```

AST · строки 56–59

```
58 Возвращает FEdGraphPinReference(&Pin) == MorphTargetNamePinRef
```

<a id="sym-522375"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 62 · function

```
void UCustomizableObjectNodeModifierMorphMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 62–79

```
64 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
66 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
68   Если (!MorphTargetNamePinRef.Get())
70     Записывает в MorphTargetNamePinRef значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Morph Target Name"), LOCTEXT("MorphTargetName", "Morph Target Name"))
74 Иначе
74   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ModifierMorphMeshSection_CacheFactorPin)
76     Записывает в FactorPinReference значение FindPin(TEXT("Factor"))
77     Вызывает check(FactorPinReference.Get())
```

<a id="sym-522376"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 82 · function

```
bool UCustomizableObjectNodeModifierMorphMeshSection::CanRenamePin(const UEdGraphPin & Pin) const
```

Возвращает результат IsMorphTargetNamePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает IsMorphTargetNamePin(Pin)
```

<a id="sym-522377"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 88 · function

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 88–96

```
90 Если (IsMorphTargetNamePin(Pin))
92   Возвращает FText::FromString(MorphTargetName)
95 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-522378"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 99 · function

```
void UCustomizableObjectNodeModifierMorphMeshSection::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 99–105

```
101 Если (IsMorphTargetNamePin(Pin))
103   Записывает в MorphTargetName значение Value.ToString()
```

<a id="sym-522379"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.cpp, строка 108 · function

```
FString UCustomizableObjectNodeModifierMorphMeshSection::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

AST · строки 108–130

```
110 Объявляет — FString OutputMorphTargetName = MorphTargetName;
112 Объявляет — const UEdGraphPin* MorphTargetNamePinPtr = MorphTargetNamePinRef.Get();
113 Вызывает check(MorphTargetNamePinPtr)
114 Если (const UEdGraphPin* ConnectedStringPin = FollowInputPin(*MorphTargetNamePinPtr))
116   Если (const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*ConnectedStringPin, &GenerationContext.MacroNodesStack))
118     Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
120       Записывает в OutputMorphTargetName значение StringNode->Value
123   Иначе
125     Вызывает GenerationContext.Log(LOCTEXT("NodeModifierMorphMeshSection_FailedToFindLinkedName", "Could not find a linked String node."), this)
129 Возвращает OutputMorphTargetName
```

<a id="sym-522380"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 24 · prototype

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522370)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522381"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 25 · prototype

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522372)

<a id="sym-522382"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 28 · prototype

```
void UCustomizableObjectNodeModifierMorphMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522369)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522383"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 29 · prototype

```
FString UCustomizableObjectNodeModifierMorphMeshSection::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522371)

<a id="sym-522384"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 30 · prototype

```
bool UCustomizableObjectNodeModifierMorphMeshSection::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522373)

<a id="sym-522385"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 31 · prototype

```
void UCustomizableObjectNodeModifierMorphMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522375)

<a id="sym-522386"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 33 · prototype

```
bool UCustomizableObjectNodeModifierMorphMeshSection::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522376)

<a id="sym-522387"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 34 · prototype

```
FText UCustomizableObjectNodeModifierMorphMeshSection::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522377)

<a id="sym-522388"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 35 · prototype

```
void UCustomizableObjectNodeModifierMorphMeshSection::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522378)

<a id="sym-522389"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 37 · prototype

```
FString UCustomizableObjectNodeModifierMorphMeshSection::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522379)

<a id="sym-522390"></a>

## UCustomizableObjectNodeModifierMorphMeshSection::IsMorphTargetNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSection.h, строка 41 · prototype

```
bool UCustomizableObjectNodeModifierMorphMeshSection::IsMorphTargetNamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522374)

<a id="sym-522391"></a>

## FCustomizableObjectNodeModifierMorphMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSectionDetails.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierMorphMeshSectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierMorphMeshSectionDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable( new FCustomizableObjectNodeModifierMorphMeshSectionDetails )
```

<a id="sym-522392"></a>

## FCustomizableObjectNodeModifierMorphMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSectionDetails.cpp, строка 26 · function

```
void FCustomizableObjectNodeModifierMorphMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–32

```
28 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
31 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UCONodeModifierSkeletalMeshSection, ReferenceMaterial), UCONodeModifierSkeletalMeshSection::StaticClass())
```

<a id="sym-522393"></a>

## FCustomizableObjectNodeModifierMorphMeshSectionDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSectionDetails.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierMorphMeshSectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522391)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522394"></a>

## FCustomizableObjectNodeModifierMorphMeshSectionDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierMorphMeshSectionDetails.h, строка 29 · prototype

```
void FCustomizableObjectNodeModifierMorphMeshSectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522392)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522395"></a>

## UCustomizableObjectNodeModifierRemoveMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.cpp, строка 16 · function

```
void UCustomizableObjectNodeModifierRemoveMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 16–25

```
18 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
20 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Mesh, TEXT("Remove Mesh"), LOCTEXT("RemoveMesh", "Remove Mesh"))
21 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
24 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522396"></a>

## UCustomizableObjectNodeModifierRemoveMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.cpp, строка 28 · function

```
FText UCustomizableObjectNodeModifierRemoveMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh_Modifier", "Remove Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Remove_Mesh_Modifier", "Remove Mesh")
```

<a id="sym-522397"></a>

## UCustomizableObjectNodeModifierRemoveMesh::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.cpp, строка 34 · function

```
void UCustomizableObjectNodeModifierRemoveMesh::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 34–47

```
36 Вызывает Super::PinConnectionListChanged(Pin)
38 Если (Pin == GetOutputPin())
40   Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = GetGraphEditor();
42   Если (Editor.IsValid())
44     Вызывает Editor->UpdateGraphNodeProperties()
```

<a id="sym-522398"></a>

## UCustomizableObjectNodeModifierRemoveMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.cpp, строка 49 · function

```
FText UCustomizableObjectNodeModifierRemoveMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh_Modifier_Tooltip", "Removes the faces of a mesh section that are defined only by the vertexes shared by said mesh section and the input mesh. \n" "It also removes any vertex and edge that only define deleted faces. \n" "If the removed mesh covers all the faces included in one or more layout blocks those blocks get removed, freeing layout space in the final texture.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–55

```
51 Возвращает LOCTEXT("Remove_Mesh_Modifier_Tooltip", "Removes the faces of a mesh section that are defined only by the vertexes shared by said mesh section and the input mesh. \n" "It also removes any vertex and edge that only define deleted faces. \n" "If the removed mesh covers all the faces included in one or more layout blocks those blocks get removed, freeing layout space in the final texture.")
```

<a id="sym-522399"></a>

## UCustomizableObjectNodeModifierRemoveMesh::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.cpp, строка 57 · function

```
bool UCustomizableObjectNodeModifierRemoveMesh::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-522400"></a>

## UCustomizableObjectNodeModifierRemoveMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 30 · prototype

```
UE_API FText UCustomizableObjectNodeModifierRemoveMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522396)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522401"></a>

## UCustomizableObjectNodeModifierRemoveMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 31 · prototype

```
UE_API FText UCustomizableObjectNodeModifierRemoveMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522398)

<a id="sym-522402"></a>

## UCustomizableObjectNodeModifierRemoveMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 34 · prototype

```
UE_API void UCustomizableObjectNodeModifierRemoveMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522395)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522403"></a>

## UCustomizableObjectNodeModifierRemoveMesh::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 35 · prototype

```
UE_API void UCustomizableObjectNodeModifierRemoveMesh::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522397)

<a id="sym-522404"></a>

## UCustomizableObjectNodeModifierRemoveMesh::RemoveMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 37 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierRemoveMesh::RemoveMeshPin() const
```

AST · строки 37–40

```
39 Возвращает FindPin(TEXT("Remove Mesh"))
```

<a id="sym-522405"></a>

## UCustomizableObjectNodeModifierRemoveMesh::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMesh.h, строка 42 · prototype

```
UE_API bool UCustomizableObjectNodeModifierRemoveMesh::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522399)

<a id="sym-522406"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 23 · function

```
void UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 23–215

```
25 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
28 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PostLoadToCustomVersion && BlockIds_DEPRECATED.Num() < Blocks_DEPRECATED.Num())
31   Объявляет — UCONodeSkeletalMeshSection* ParentMaterialNode = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
32   Если (ParentMaterialNode)
34     Объявляет — TArray<UCustomizableObjectLayout*> Layouts = ParentMaterialNode->GetLayouts();
36     Если (!Layouts.IsValidIndex(ParentLayoutIndex))
38       Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks refers to an invalid texture layout index %d. Parent node has %d layouts.", *GetOutermost()->GetName(), ParentLayoutIndex, Layouts.Num())
41     Иначе
41       Если (UCONodeSkeletalMeshSection* ParentMaterial = Cast<UCONodeSkeletalMeshSection>(ParentMaterialNode))
43         Объявляет — UCustomizableObjectLayout* ParentLayout = Layouts[ParentLayoutIndex];
45         Цикл — for (int IndexIndex = BlockIds_DEPRECATED.Num(); IndexIndex < Blocks_DEPRECATED.Num(); ++IndexIndex)
47           Объявляет — const int BlockIndex = Blocks_DEPRECATED[IndexIndex];
48           Если (!ParentLayout->Blocks.IsValidIndex(BlockIndex))
50             Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks refers to an invalid layout block index %d. Parent node has %d blocks.", *GetOutermost()->GetName(), BlockIndex, ParentLayout->Blocks.Num())
53             Переходит к следующей итерации — continue;
56           Объявляет — const FGuid Id = ParentLayout->Blocks[BlockIndex].Id;
57           Если (!Id.IsValid())
59             Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks refers to an valid layout block %d but that block doesn't have an id.", *GetOutermost()->GetName(), BlockIndex)
62             Переходит к следующей итерации — continue;
65           Вызывает BlockIds_DEPRECATED.Add(Id)
69   Иначе
71     Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks has no parent. It will not be upgraded.", *GetOutermost()->GetName())
76 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UseUVRects)
79   Вызывает check(Layout->Blocks.IsEmpty())
81   Объявляет — UCONodeSkeletalMeshSection* ParentMaterialNode = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
83   Объявляет — TArray<UCustomizableObjectLayout*> ParentLayouts;
85   Если (!ParentMaterialNode)
88     Вызывает ensure(false)
89     Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks version upgrade failed.", *GetOutermost()->GetName())
91   Иначе
93     Вызывает [&]() { UEdGraphPin* MeshPin = ParentMaterialNode->GetMeshPin(); if (!MeshPin) { return; } const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin); if (!ConnectedPin) { return; } const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false); if (!SourceMeshPin) { return; } if (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode())) { UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(MeshNode->GetPinData(*SourceMeshPin)); if (!MeshPinData) { return; } // The custom version of SkeletalMesh nodes may be up to date if it belongs to a different CO. ParentLayouts = MeshPinData->Layouts; if (ParentLayouts.IsEmpty()) { // Pre FCustomizableObjectCustomVersion::RemoveNodeLayout code. Get Layouts from NodeLayoutBlocks for (const UEdGraphPin* Pin : MeshNode->GetAllNonOrphanPins()) { if (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(MeshNode->GetPinData(*Pin))) { if (PinData->GetLODIndex() == MeshPinData->GetLODIndex() && PinData->GetSectionIndex() == MeshPinData->GetSectionIndex()) { if (const UEdGraphPin* SourceLayoutConnectedPin = FollowInputPin(*Pin)) { const UCustomizableObjectNodeLayoutBlocks* LayoutNode = Cast<UCustomizableObjectNodeLayoutBlocks>(SourceLayoutConnectedPin->GetOwningNode()); if (LayoutNode && LayoutNode->Layout) { ParentLayouts.Add(LayoutNode->Layout); } } } } } } } else if (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode())) { ParentLayouts = TableNode->GetLayouts(SourceMeshPin); } }()
155   Если (!ParentLayouts.IsValidIndex(ParentLayoutIndex))
157     Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks refers to an invalid texture layout index %d. Parent node has %d layouts.", *GetOutermost()->GetName(), ParentLayoutIndex, ParentLayouts.Num())
160   Иначе
162     Объявляет — UCustomizableObjectLayout* ParentLayout = ParentLayouts[ParentLayoutIndex];
163     Объявляет — FIntPoint GridSize = ParentLayout->GetGridSize();
165     Вызывает Layout->SetGridSize(GridSize)
167     Если (Cast<UCONodeSkeletalMeshSection>(ParentMaterialNode))
169       Перебор — for (const FGuid& BlockId : BlockIds_DEPRECATED)
171         Объявляет — bool bSkipBlock = false;
172         Перебор — for (const FCustomizableObjectLayoutBlock& ExistingBlock : Layout->Blocks)
174           Если (ExistingBlock.Id == BlockId)
176             Записывает в bSkipBlock значение true
177             Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks has a duplicated layout block id. One has been ignored during version upgrade.", *GetOutermost()->GetName())
178             Выходит из ближайшего цикла или switch — break;
182         Если (bSkipBlock)
184           Переходит к следующей итерации — continue;
187         Объявляет — bool bFoundInParent = false;
188         Перебор — for (const FCustomizableObjectLayoutBlock& ParentBlock : ParentLayout->Blocks)
190           Если (ParentBlock.Id == BlockId)
192             Записывает в bFoundInParent значение true
194             Объявляет — FCustomizableObjectLayoutBlock NewBlock;
195             Записывает в NewBlock значение ParentBlock
198             Записывает в NewBlock.bReduceBothAxes значение false
199             Записывает в NewBlock.bReduceByTwo значение false
200             Записывает в NewBlock.Priority значение 0
202             Вызывает Layout->Blocks.Add(NewBlock)
203             Выходит из ближайшего цикла или switch — break;
207         Если (!bFoundInParent)
209           Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCustomizableObjectNodeModifierRemoveMeshBlocks refers to and invalid layout block. It has been ignored during version upgrade.", *GetOutermost()->GetName())
```

<a id="sym-522407"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup::__anon3aaea7900102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 94 · function

```
UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup::__anon3aaea7900102()
```

Лямбда AST · строки 94–152

```
93 Захват лямбды — [&]
95 Объявляет — UEdGraphPin* MeshPin = ParentMaterialNode->GetMeshPin();
96 Если (!MeshPin)
98   Завершает вызов без значения
101 Объявляет — const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin);
102 Если (!ConnectedPin)
104   Завершает вызов без значения
107 Объявляет — const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false);
108 Если (!SourceMeshPin)
110   Завершает вызов без значения
113 Если (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode()))
115   Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(MeshNode->GetPinData(*SourceMeshPin));
117   Если (!MeshPinData)
119     Завершает вызов без значения
123   Записывает в ParentLayouts значение MeshPinData->Layouts
125   Если (ParentLayouts.IsEmpty())
128     Перебор — for (const UEdGraphPin* Pin : MeshNode->GetAllNonOrphanPins())
130       Если (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(MeshNode->GetPinData(*Pin)))
132         Если (PinData->GetLODIndex() == MeshPinData->GetLODIndex() && PinData->GetSectionIndex() == MeshPinData->GetSectionIndex())
135           Если (const UEdGraphPin* SourceLayoutConnectedPin = FollowInputPin(*Pin))
137             Объявляет — const UCustomizableObjectNodeLayoutBlocks* LayoutNode = Cast<UCustomizableObjectNodeLayoutBlocks>(SourceLayoutConnectedPin->GetOwningNode());
138             Если (LayoutNode && LayoutNode->Layout)
140               Вызывает ParentLayouts.Add(LayoutNode->Layout)
148 Иначе
148   Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode()))
150     Записывает в ParentLayouts значение TableNode->GetLayouts(SourceMeshPin)
```

<a id="sym-522408"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 218 · function

```
void UCustomizableObjectNodeModifierRemoveMeshBlocks::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 218–222

```
220 Вызывает Super::AllocateDefaultPins(RemapPins)
221 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
```

<a id="sym-522409"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 225 · function

```
FText UCustomizableObjectNodeModifierRemoveMeshBlocks::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh_Blocks", "Remove Mesh Blocks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает LOCTEXT("Remove_Mesh_Blocks", "Remove Mesh Blocks")
```

<a id="sym-522410"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 231 · function

```
FText UCustomizableObjectNodeModifierRemoveMeshBlocks::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh_Blocks_Tooltip", "Remove all the geometry in the chosen layout blocks from a material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает LOCTEXT("Remove_Mesh_Blocks_Tooltip", "Remove all the geometry in the chosen layout blocks from a material.")
```

<a id="sym-522411"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.cpp, строка 237 · function

```
bool UCustomizableObjectNodeModifierRemoveMeshBlocks::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-522412"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.h, строка 35 · prototype

```
UE_API FText UCustomizableObjectNodeModifierRemoveMeshBlocks::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522409)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522413"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.h, строка 36 · prototype

```
UE_API FText UCustomizableObjectNodeModifierRemoveMeshBlocks::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522410)

<a id="sym-522414"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.h, строка 39 · prototype

```
UE_API void UCustomizableObjectNodeModifierRemoveMeshBlocks::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522406)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522415"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.h, строка 40 · prototype

```
UE_API void UCustomizableObjectNodeModifierRemoveMeshBlocks::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522408)

<a id="sym-522416"></a>

## UCustomizableObjectNodeModifierRemoveMeshBlocks::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocks.h, строка 41 · prototype

```
UE_API bool UCustomizableObjectNodeModifierRemoveMeshBlocks::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522411)

<a id="sym-522417"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierRemoveMeshBlocksDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable( new FCustomizableObjectNodeModifierRemoveMeshBlocksDetails )
```

<a id="sym-522418"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.cpp, строка 29 · function

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–108

```
31 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
33 Записывает в Node значение nullptr
34 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
35 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
37   Записывает в Node значение Cast<UCustomizableObjectNodeModifierRemoveMeshBlocks>(DetailsView->GetSelectedObjects()[0].Get())
41 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UCONodeModifierSkeletalMeshSection, ReferenceMaterial), UCONodeModifierSkeletalMeshSection::StaticClass())
43 Объявляет — IDetailCategoryBuilder& LayoutCategory = DetailBuilder.EditCategory("Layout Editor");
44 Вызывает LayoutCategory.SetSortOrder(10000)
46 Если (!Node)
48   Операция — LayoutCategory.AddCustomRow(LOCTEXT("BlocksDetails_NodeNotFound", "NodeNotFound")) [ SNew(STextBlock) .Text(LOCTEXT("Node not found", "Node not found")) ]
53   Завершает вызов без значения
58 Объявляет — int32 MaxGridSize = 128;
59 Вызывает UVChannelOptions.Empty()
61 Объявляет — TSharedPtr<FString> CurrentUVChannel;
62 Цикл — for (int32 Index = 0; Index<4; ++Index)
64   Вызывает UVChannelOptions.Add(MakeShareable(new FString(FString::Printf(TEXT("%d"), Index))))
66   Если (Node->ParentLayoutIndex == Index)
68     Записывает в CurrentUVChannel значение UVChannelOptions.Last()
72 Объявляет — IDetailGroup& LayoutOptionsGroup = LayoutCategory.AddGroup(TEXT("LayoutOptionsGroup"), LOCTEXT("LayoutGroup", "Edit Layout"), false, true);
73 Операция — LayoutOptionsGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("UVChannel", "Edit UV Channel")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(STextComboBox) .InitiallySelectedItem(CurrentUVChannel) .OptionsSource(&UVChannelOptions) .OnSelectionChanged(this, &FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnUVChannelChanged) .Font(DetailBuilder.GetDetailFont()) ]
90 Объявляет — TArray<FLayoutEditorMeshSection> MeshLayoutsAndLayouts;
92 Объявляет — FLayoutEditorMeshSection& MeshSection = MeshLayoutsAndLayouts.AddDefaulted_GetRef();
93 Записывает в MeshSection.MeshName значение MakeShareable(new FString("NameNone"))
94 Вызывает MeshSection.Layouts.Add(Node->Layout)
96 Записывает в LayoutBlocksEditor значение SNew(SCustomizableObjectLayoutEditor) .Node(Node) .MeshSections(MeshLayoutsAndLayouts) .OnPreUpdateLayoutDelegate(this, &FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnPreUpdateLayout)
101 Объявляет — FCustomizableObjectLayoutEditorDetailsBuilder LayoutEditorBuilder;
102 Записывает в LayoutEditorBuilder.LayoutEditor значение LayoutBlocksEditor
103 Записывает в LayoutEditorBuilder.bShowGridSize значение true
105 Вызывает LayoutEditorBuilder.CustomizeDetails(DetailBuilder)
107 Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522419"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.cpp, строка 111 · function

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnRequiredTagsPropertyChanged()
```

AST · строки 111–119

```
113 Вызывает FCustomizableObjectNodeModifierBaseDetails::OnRequiredTagsPropertyChanged()
115 Если (ensure(LayoutBlocksEditor))
117   Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522420"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnPreUpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.cpp, строка 122 · function

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnPreUpdateLayout()
```

AST · строки 122–130

```
124 Если (ensure(LayoutBlocksEditor))
127   Объявляет — UCustomizableObjectLayout* ParentLayout = Node->GetPossibleParentLayout();
128   Вызывает LayoutBlocksEditor->SetUVsOverride(ParentLayout)
```

<a id="sym-522421"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.cpp, строка 133 · function

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnUVChannelChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 133–149

```
135 Если (!Node->Layout)
137   Завершает вызов без значения
140 Объявляет — int32 Index = UVChannelOptions.Find(NewSelection);
142 Если (Node->ParentLayoutIndex != Index)
144   Записывает в Node->ParentLayoutIndex значение Index
145   Вызывает Node->MarkPackageDirty()
147   Вызывает LayoutBlocksEditor->UpdateLayout(Node->Layout)
```

<a id="sym-522422"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522417)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522423"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.h, строка 23 · prototype

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522418)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522424"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnRequiredTagsPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.h, строка 26 · prototype

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnRequiredTagsPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522419)

Комментарий исходника

```
FCustomizableObjectNodeModifierBaseDetails interface.
```

<a id="sym-522425"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.h, строка 38 · prototype

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnUVChannelChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0523.md#sym-522421)

Комментарий исходника

```
Layout Options Callbacks
```

<a id="sym-522426"></a>

## FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnPreUpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshBlocksDetails.h, строка 41 · prototype

```
void FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::OnPreUpdateLayout()
```

[Разбор связанной реализации](symbols-0523.md#sym-522420)

Комментарий исходника

```
Reset the layout in the widget to force a refresh.
```

<a id="sym-522427"></a>

## FCustomizableObjectNodeModifierRemoveMeshDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshDetails.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierRemoveMeshDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeModifierRemoveMeshDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable( new FCustomizableObjectNodeModifierRemoveMeshDetails )
```

<a id="sym-522428"></a>

## FCustomizableObjectNodeModifierRemoveMeshDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshDetails.cpp, строка 26 · function

```
void FCustomizableObjectNodeModifierRemoveMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–33

```
28 Вызывает FCustomizableObjectNodeModifierBaseDetails::CustomizeDetails(DetailBuilder)
31 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UCONodeModifierSkeletalMeshSection, ReferenceMaterial), UCONodeModifierSkeletalMeshSection::StaticClass())
```

<a id="sym-522429"></a>

## FCustomizableObjectNodeModifierRemoveMeshDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeModifierRemoveMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522427)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522430"></a>

## FCustomizableObjectNodeModifierRemoveMeshDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierRemoveMeshDetails.h, строка 17 · prototype

```
void FCustomizableObjectNodeModifierRemoveMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522428)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522431"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 13 · function

```
FText UCustomizableObjectNodeModifierTransformInMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Modifier_Transform_Mesh_In_Mesh", "Mesh Transform In Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("Modifier_Transform_Mesh_In_Mesh", "Mesh Transform In Mesh")
```

<a id="sym-522432"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 19 · function

```
FText UCustomizableObjectNodeModifierTransformInMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Modifier_Transform_Mesh_In_Mesh_Tooltip", "Applies a transform to the vertices of a mesh that are contained within the given bounding mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("Modifier_Transform_Mesh_In_Mesh_Tooltip", "Applies a transform to the vertices of a mesh that are contained within the given bounding mesh")
```

<a id="sym-522433"></a>

## UCustomizableObjectNodeModifierTransformInMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 25 · function

```
void UCustomizableObjectNodeModifierTransformInMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 25–34

```
27 Записывает в BoundingMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Bounding Mesh"), LOCTEXT("BoundingMesh", "Bounding Mesh"))
28 Записывает в TransformMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Transform, TEXT("Transform"), LOCTEXT("Transform", "Transform"))
30 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
33 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-522434"></a>

## UCustomizableObjectNodeModifierTransformInMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 37 · function

```
void UCustomizableObjectNodeModifierTransformInMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 37–53

```
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
41 Если (PropertyChangedEvent.Property == nullptr)
43   Завершает вызов без значения
46 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeModifierTransformInMesh, BoundingMeshTransform))
48   Если (TransformChangedDelegate.IsBound())
50     Вызывает TransformChangedDelegate.Broadcast(BoundingMeshTransform)
```

<a id="sym-522435"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 56 · function

```
UEdGraphPin * UCustomizableObjectNodeModifierTransformInMesh::GetOutputPin() const
```

Возвращает результат OutputPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает OutputPin.Get()
```

<a id="sym-522436"></a>

## UCustomizableObjectNodeModifierTransformInMesh::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 62 · function

```
bool UCustomizableObjectNodeModifierTransformInMesh::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-522437"></a>

## UCustomizableObjectNodeModifierTransformInMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.cpp, строка 68 · function

```
void UCustomizableObjectNodeModifierTransformInMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 68–107

```
70 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
72 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeModifierTransformInMeshStorePinsAsReferences)
74   Объявляет — const FString OutputPinName = TEXT("Modifier");
75   Объявляет — const FString BoundingMeshPinName = TEXT("Bounding Mesh");
76   Объявляет — const FString TransformPinName = TEXT("Transform");
78   Перебор — for (UEdGraphPin* Pin : Pins)
80     Объявляет — const FString PinName = Pin->GetName();
81     Объявляет — const EEdGraphPinDirection PinDirection = Pin->Direction;
83     Если (PinDirection == EEdGraphPinDirection::EGPD_Input)
85       Если (PinName == BoundingMeshPinName)
87         Записывает в BoundingMeshPin значение Pin
89       Иначе
89         Если (PinName == TransformPinName)
91           Записывает в TransformMeshPin значение Pin
94     Иначе
96       Если (PinName == OutputPinName)
98         Записывает в OutputPin значение Pin
103   Вызывает check(BoundingMeshPin.Get())
104   Вызывает check(TransformMeshPin.Get())
105   Вызывает check(OutputPin.Get())
```

<a id="sym-522438"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnTransformChanged,const FTransform &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (OnTransformChanged,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-522439"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 26 · prototype

```
FText UCustomizableObjectNodeModifierTransformInMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522431)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522440"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 27 · prototype

```
FText UCustomizableObjectNodeModifierTransformInMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522432)

<a id="sym-522441"></a>

## UCustomizableObjectNodeModifierTransformInMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 30 · prototype

```
void UCustomizableObjectNodeModifierTransformInMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522433)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522442"></a>

## UCustomizableObjectNodeModifierTransformInMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 31 · prototype

```
void UCustomizableObjectNodeModifierTransformInMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522434)

<a id="sym-522443"></a>

## UCustomizableObjectNodeModifierTransformInMesh::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 34 · prototype

```
UEdGraphPin * UCustomizableObjectNodeModifierTransformInMesh::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522435)

Комментарий исходника

```
UCustomizableObjectNodeModifierBase interface
```

<a id="sym-522444"></a>

## UCustomizableObjectNodeModifierTransformInMesh::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 35 · prototype

```
bool UCustomizableObjectNodeModifierTransformInMesh::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522436)

<a id="sym-522445"></a>

## UCustomizableObjectNodeModifierTransformInMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeModifierTransformInMesh.h, строка 36 · prototype

```
void UCustomizableObjectNodeModifierTransformInMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522437)

<a id="sym-522446"></a>

## UCustomizableObjectNodeObject::UCustomizableObjectNodeObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 38 · function

```
UCustomizableObjectNodeObject::UCustomizableObjectNodeObject()
```

AST · строки 38–44

```
39 Инициализирует — : Super()
41 Записывает в bIsBase значение true
42 Записывает в ObjectName значение "Unnamed Object"
43 Записывает в Identifier значение FGuid::NewGuid()
```

<a id="sym-522447"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 47 · function

```
void UCustomizableObjectNodeObject::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 47–552

```
49 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
51 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::StateTextureCompressionStrategyEnum)
53   Перебор — for (FCustomizableObjectState& State : States)
55     Если (State.TextureCompressionStrategy == ETextureCompressionStrategy::None && State.bDontCompressRuntimeTextures_DEPRECATED)
59       Записывает в State.bDontCompressRuntimeTextures_DEPRECATED значение false
60       Записывает в State.TextureCompressionStrategy значение ETextureCompressionStrategy::DontCompressRuntime
65 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::RegenerateNodeObjectsIds)
69   Вызывает CreateNewGuid()
72   Объявляет — UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(GetCustomizableObjectGraph()->GetOuter());
73   Если (CustomizableObject)
75     Вызывает FMessageLog("Mutable").Message(EMessageSeverity::Info) ->AddToken(FTextToken::Create(LOCTEXT("Indeterministic Warning", "The object was saved with an old version and it may generate indeterministic packages. Resave it to fix the problem."))) ->AddToken(FUObjectToken::Create(CustomizableObject))
82 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::CustomizableObjectStateHasSeparateNeverStreamFlag)
84   Перебор — for (FCustomizableObjectState& s : States)
86     Записывает в s.bDisableTextureStreaming значение s.TextureCompressionStrategy != ETextureCompressionStrategy::None
90 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::StateUIMetadata)
92   Перебор — for (FCustomizableObjectState& State : States)
94     Записывает в State.UIMetadata.ObjectFriendlyName значение State.StateUIMetadata_DEPRECATED.ObjectFriendlyName
95     Записывает в State.UIMetadata.UISectionName значение State.StateUIMetadata_DEPRECATED.UISectionName
96     Записывает в State.UIMetadata.UIOrder значение State.StateUIMetadata_DEPRECATED.UIOrder
97     Записывает в State.UIMetadata.UIThumbnail значение State.StateUIMetadata_DEPRECATED.UIThumbnail
98     Записывает в State.UIMetadata.ExtraInformation значение State.StateUIMetadata_DEPRECATED.ExtraInformation
99     Записывает в State.UIMetadata.ExtraAssets значение State.StateUIMetadata_DEPRECATED.ExtraAssets
103 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NewComponentOptions)
106   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentSettings_DEPRECATED.Num(); ++ComponentIndex)
108     Записывает в ComponentSettings_DEPRECATED[ComponentIndex].ComponentName значение FString::FromInt(ComponentIndex)
112 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MovedCompatibilityFromPostBackwardsCompatibleFixup)
115   Если (ComponentSettings_DEPRECATED.IsEmpty() && bIsBase && !ParentObject)
117     Объявляет — FComponentSettings ComponentSettingsTemplate;
119     Если (UCustomizableObject* CurrentObject = Cast<UCustomizableObject>(GetOutermostObject()))
121       Вызывает ComponentSettings_DEPRECATED.Init(ComponentSettingsTemplate, CurrentObject->GetPrivate()->MutableMeshComponents_DEPRECATED.Num())
127 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddModifierPin)
129   Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
131   Объявляет — UEdGraphPin* OldPin = FindPin(TEXT("Modifiers"));
132   Если (!OldPin)
134     Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, Schema->PC_Modifier, ModifiersPinName, LOCTEXT("Modifiers", "Modifiers"));
135     Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
139 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeComponentMesh)
141   Объявляет — auto NodeComponentMeshBaseAllocateDefaultPins = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*) { UCustomizableObjectNodeComponentMesh* NodeComponentMesh = CastChecked<UCustomizableObjectNodeComponentMesh>(Node); NodeComponentMesh->LODPins_DEPRECATED.Empty(NodeComponentMesh->NumLODs_DEPRECATED); for (int32 NodeComponentLODIndex = 0; NodeComponentLODIndex < NodeComponentMesh->NumLODs_DEPRECATED; ++NodeComponentLODIndex) { FString LODName = FString::Printf(TEXT("LOD %d"), NodeComponentLODIndex); UEdGraphPin* Pin = Node->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName)); Pin->PinType.ContainerType = EPinContainerType::Array; NodeComponentMesh->LODPins_DEPRECATED.Add(Pin); } NodeComponentMesh->OutputPin = Node->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); };
158   Объявляет — auto NodeAddToComponentMeshBaseAllocateDefaultPins = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*) { UCONodeModifierMutableSkeletalMeshMerge* NodeAddSkeletalMesh = CastChecked<UCONodeModifierMutableSkeletalMeshMerge>(Node); NodeAddSkeletalMesh->LODPins_DEPRECATED.Empty(NodeAddSkeletalMesh->NumLODs_DEPRECATED); for (int32 NodeComponentLODIndex = 0; NodeComponentLODIndex < NodeAddSkeletalMesh->NumLODs_DEPRECATED; ++NodeComponentLODIndex) { FString LODName = FString::Printf(TEXT("LOD %d"), NodeComponentLODIndex); UEdGraphPin* Pin = Node->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName)); Pin->PinType.ContainerType = EPinContainerType::Array; NodeAddSkeletalMesh->LODPins_DEPRECATED.Add(Pin); } NodeAddSkeletalMesh->OutputPin = Node->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); };
175   Объявляет — auto NodeObjectAllocateDefaultPins = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*) { UCustomizableObjectNodeObject* NodeObject = CastChecked<UCustomizableObjectNodeObject>(Node); const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>(); UEdGraphPin* ComponentPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Component, ComponentsPinName, LOCTEXT("Components", "Components")); ComponentPin->PinType.ContainerType = EPinContainerType::Array; UEdGraphPin* ModifierPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Modifier, ModifiersPinName, LOCTEXT("Modifiers", "Modifiers")); ModifierPin->PinType.ContainerType = EPinContainerType::Array; UEdGraphPin* ChildrenPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Object, ChildrenPinName, LOCTEXT("Children", "Children")); ChildrenPin->PinType.ContainerType = EPinContainerType::Array; for (const FRegisteredObjectNodeInputPin& Pin : ICustomizableObjectModule::Get().GetAdditionalObjectNodePins()) { // Use the global pin name here to prevent extensions using the same pin names from // interfering with each other. // // This also prevents extension pins from clashing with the built-in pins from this node, // such as "Object". UEdGraphPin* GraphPin = NodeObject->CustomCreatePin(EGPD_Input, Pin.InputPin.PinType, Pin.GlobalPinName, Pin.InputPin.DisplayName); if (Pin.InputPin.bIsArray) { GraphPin->PinType.ContainerType = EPinContainerType::Array; } } UEdGraphPin* OutputPin = NodeObject->CustomCreatePin(EGPD_Output, Schema->PC_Object, OutputPinName, LOCTEXT("Output", "Output")); if (NodeObject->bIsBase) { OutputPin->bHidden = true; } };
212   Объявляет — auto CreateNewNode = [](class UEdGraph* ParentGraph, UEdGraphPin* FromPin, const FVector2D Location, class UEdGraphNode* InNodeTemplate) { // UE Code from FSchemaAction_NewNode::CreateNode(...). Overlap calculations performed before AutowireNewNode(...). constexpr int32 NodeDistance = 60; // Duplicate template node to create new node UEdGraphNode* ResultNode = DuplicateObject<UEdGraphNode>(InNodeTemplate, ParentGraph); ResultNode->SetFlags(RF_Transactional); ParentGraph->AddNode(ResultNode, true); ResultNode->CreateNewGuid(); ResultNode->PostPlacedNewNode(); if (UCustomizableObjectNode* TypedResultNode = Cast<UCustomizableObjectNode>(ResultNode)) { TypedResultNode->BeginConstruct(); TypedResultNode->PostBackwardsCompatibleFixup(); } ResultNode->ReconstructNode(); // Mutable node lifecycle always starts at ReconstructNode. // For input pins, new node will generally overlap node being dragged off // Work out if we want to visually push away from connected node int32 XLocation = Location.X; if (FromPin && FromPin->Direction == EGPD_Input) { UEdGraphNode* PinNode = FromPin->GetOwningNode(); const float XDelta = FMath::Abs(PinNode->NodePosX - Location.X); if (XDelta < NodeDistance) { // Set location to edge of current node minus the max move distance // to force node to push off from connect node enough to give selection handle XLocation = PinNode->NodePosX - NodeDistance; } } ResultNode->AutowireNewNode(FromPin); ResultNode->NodePosX = XLocation; ResultNode->NodePosY = Location.Y; ResultNode->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize); return ResultNode; };
259   Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
261   Объявляет — bool bMoved = false;
263   Объявляет — int32 NodesCreated = 0;
265   Если (!ComponentsPin())
267     Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, Schema->PC_Component, ComponentsPinName, LOCTEXT("Components", "Components"));
268     Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
271   Если (!ParentObject && // Is a root object bIsBase)
274     Если (!bMoved)
276       Записывает в bMoved значение true
277       Обновляет NodePosX операцией += с 400
280     Перебор — for (const FMutableMeshComponentData& MeshComponent : GraphTraversal::GetObject(*this)->GetPrivate()->MutableMeshComponents_DEPRECATED)
282       Объявляет — UCustomizableObjectNodeComponentMesh* NewNode = NewObject<UCustomizableObjectNodeComponentMesh>(this);
283       Объявляет — UEdGraphNode* Node = CreateNewNode(GetGraph(), ComponentsPin(), FVector2D(NodePosX - 300.0, NodePosY + 200.0 * NodesCreated), NewNode);
284       Объявляет — UCustomizableObjectNodeComponentMesh* NodeComponentMesh = CastChecked<UCustomizableObjectNodeComponentMesh>(Node);
286       Операция — ++NodesCreated
288       Вызывает NodeComponentMesh->SetComponentName(MeshComponent.Name)
289       Записывает в NodeComponentMesh->NumLODs_DEPRECATED значение NumLODs_DEPRECATED
291       Вызывает NodeComponentMesh->FixupReconstructPins(CreateRemapPinsByName(), NodeComponentMeshBaseAllocateDefaultPins)
293       Вызывает ComponentsPin()->MakeLinkTo(NodeComponentMesh->OutputPin.Get())
297   Объявляет — TMap<FName, UCONodeModifierMutableSkeletalMeshMerge*> ExistingNodeComponentMeshAddTo;
300   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs_DEPRECATED; ++LODIndex)
302     Объявляет — UEdGraphPin* OldLODPin = FindPin(FString::Printf(TEXT("%s%d "), TEXT("LOD "), LODIndex));
303     Если (!OldLODPin)
305       Переходит к следующей итерации — continue;
308     Объявляет — TArray<UEdGraphPin*> CopyLinkedPins = OldLODPin->LinkedTo;
309     Перебор — for (UEdGraphPin* LinkedPin : CopyLinkedPins) // Import/Exports/Reroute not supported.
311       Объявляет — UEdGraphNode* LinkedNode = LinkedPin->GetOwningNode();
313       Объявляет — auto CreateNodeComponent = [&, this](const FName& MeshComponentName) { if (UCONodeModifierMutableSkeletalMeshMerge** Result = ExistingNodeComponentMeshAddTo.Find(MeshComponentName)) { return *Result; } if (!bMoved) { bMoved = true; NodePosX += 400; // Move it a bit to make space for the new component nodes. } UCONodeModifierMutableSkeletalMeshMerge* NewNode = NewObject<UCONodeModifierMutableSkeletalMeshMerge>(this); UEdGraphNode* Node = CreateNewNode(GetGraph(), ComponentsPin(), FVector2D(NodePosX - 300.0, NodePosY + 200.0 * NodesCreated), NewNode); UCONodeModifierMutableSkeletalMeshMerge* NodeComponentMeshAddTo = CastChecked<UCONodeModifierMutableSkeletalMeshMerge>(Node); ++NodesCreated; NodeComponentMeshAddTo->SetParentSkeletalMeshName(MeshComponentName); NodeComponentMeshAddTo->NumLODs_DEPRECATED = NumLODs_DEPRECATED; // Create LOD pins. NodeComponentMeshAddTo->FixupReconstructPins(CreateRemapPinsByName(), NodeAddToComponentMeshBaseAllocateDefaultPins); ComponentsPin()->MakeLinkTo(NodeComponentMeshAddTo->OutputPin.Get()); ExistingNodeComponentMeshAddTo.Add(MeshComponentName, NodeComponentMeshAddTo); return NodeComponentMeshAddTo; };
346       Объявляет — UCONodeModifierMutableSkeletalMeshMerge* NodeComponentMeshAddTo = nullptr;
347       Объявляет — bool bFixNode = false;
349       Если (UCONodeSkeletalMeshSection* NodeMaterial = Cast<UCONodeSkeletalMeshSection>(LinkedNode))
351         Записывает в bFixNode значение true
353         Записывает в NodeComponentMeshAddTo значение CreateNodeComponent(NodeMaterial->MeshComponentName_DEPRECATED)
355       Иначе
355         Если (const UCONodeSwitch* NodeMaterialSwitch = CastSwitch(LinkedNode, UEdGraphSchema_CustomizableObject::PC_MeshSection))
357           Записывает в bFixNode значение true
359           Вызывает [&]() // Lambda to ease the control flow. { if (!NodeMaterialSwitch->SwitchPins.Num()) // We should at least have a component to know were to connect this material. If not, not supported. { return; } FName ComponentName; bool bFirst = true; for (int32 ElementIndex = 0; ElementIndex < NodeMaterialSwitch->SwitchPins.Num(); ++ElementIndex) { if (UEdGraphPin* ConnectedPin = FollowInputPin(*NodeMaterialSwitch->SwitchPins[ElementIndex].Get())) { if (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(ConnectedPin->GetOwningNode())) { if (bFirst) { bFirst = false; ComponentName = FirstNodeMaterialBase->MeshComponentName_DEPRECATED; } else { if (ComponentName != FirstNodeMaterialBase->MeshComponentName_DEPRECATED) // All components must match. If not, not supported. { return; } } } } } NodeComponentMeshAddTo = CreateNodeComponent(ComponentName); }()
393         Иначе
393           Если (UCONodeSkeletalMeshSectionVariation* NodeMaterialVariation = Cast<UCONodeSkeletalMeshSectionVariation>(LinkedNode))
395             Записывает в bFixNode значение true
397             Вызывает [&]() // Lambda to ease the control flow. { if (!NodeMaterialVariation->GetNumVariations()) // We should at least have a component to know were to connect this material. If not, not supported. { return; } FName ComponentName; bool bFirst = true; TArray<UEdGraphPin*> ConnectedDefaultPins = FollowInputPinArray(*NodeMaterialVariation->DefaultPin(), nullptr); if (ConnectedDefaultPins.Num() > 0) { UEdGraphPin* FirstDefaultPin = ConnectedDefaultPins[0]; if (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(FirstDefaultPin->GetOwningNode())) { ComponentName = FirstNodeMaterialBase->MeshComponentName_DEPRECATED; } } for (int32 ElementIndex = 0; ElementIndex < NodeMaterialVariation->GetNumVariations(); ++ElementIndex) { UEdGraphPin* VariationPin = NodeMaterialVariation->VariationPin(ElementIndex); if (VariationPin) { TArray<UEdGraphPin*> ConnectedPins = FollowInputPinArray(*VariationPin, nullptr); if (ConnectedPins.Num() > 0) { UEdGraphPin* ConnectedPin = ConnectedPins[0]; if (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(ConnectedPin->GetOwningNode())) { if (bFirst) { bFirst = false; ComponentName = FirstNodeMaterialBase->MeshComponentName_DEPRECATED; } else { if (ComponentName != FirstNodeMaterialBase->MeshComponentName_DEPRECATED) // All components must match. If not, not supported. { return; } } } } } } if (!bFirst) { NodeComponentMeshAddTo = CreateNodeComponent(ComponentName); } }()
453       Если (bFixNode && !NodeComponentMeshAddTo)
455         Объявляет — FString Msg = FString::Printf(TEXT("A Object node has a legacy connection to a node [%s] without automatic upgrade support. Manual update is probably needed."), *LinkedNode->GetName());
456         Вызывает FCustomizableObjectEditorLogger::CreateLog(FText::FromString(Msg)) .Severity(EMessageSeverity::Warning) .Context(*this) .BaseObject(true) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
464       Если (NodeComponentMeshAddTo)
466         Вызывает LinkedPin->MakeLinkTo(NodeComponentMeshAddTo->LODPins_DEPRECATED[LODIndex].Get())
467         Вызывает LinkedPin->BreakLinkTo(OldLODPin)
472   Вызывает FixupReconstructPins(CreateRemapPinsByName(), NodeObjectAllocateDefaultPins)
475 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MergeNodeComponents)
477   Если (UEdGraphPin* PinComponents = ComponentsPin())
480     Объявляет — TMap<FName, UCustomizableObjectNodeComponentMesh*> NodeComponentMeshes;
481     Перебор — for (UEdGraphPin* Pin : PinComponents->LinkedTo)
483       Если (UCustomizableObjectNodeComponentMesh* NodeComponentMesh = Cast<UCustomizableObjectNodeComponentMesh>(Pin->GetOwningNode()))
485         Вызывает NodeComponentMeshes.Emplace(NodeComponentMesh->GetComponentName(), NodeComponentMesh)
489     Объявляет — TArray<UCONodeModifierMutableSkeletalMeshMerge*> NodesToRemove;
492     Перебор — for (UEdGraphPin* Pin : PinComponents->LinkedTo)
494       Если (UCONodeModifierMutableSkeletalMeshMerge* NodeComponentMeshAddTo = Cast<UCONodeModifierMutableSkeletalMeshMerge>(Pin->GetOwningNode()))
496         Объявляет — UCustomizableObjectNodeComponentMesh** Result = NodeComponentMeshes.Find(NodeComponentMeshAddTo->GetParentSkeletalMeshName());
497         Если (!Result)
499           Переходит к следующей итерации — continue;
502         Объявляет — UCustomizableObjectNodeComponentMesh* NodeComponentMesh = *Result;
503         Если (NodeComponentMesh->NumLODs_DEPRECATED != NodeComponentMeshAddTo->NumLODs_DEPRECATED)
505           Переходит к следующей итерации — continue;
508         Цикл — for (int32 LODIndex = 0; LODIndex < NodeComponentMesh->NumLODs_DEPRECATED; ++LODIndex)
510           Перебор — for (UEdGraphPin* LinkedPin : NodeComponentMeshAddTo->LODPins_DEPRECATED[LODIndex].Get()->LinkedTo)
512             Вызывает LinkedPin->MakeLinkTo(NodeComponentMesh->LODPins_DEPRECATED[LODIndex].Get())
516         Вызывает NodesToRemove.Add(NodeComponentMeshAddTo)
520     Перебор — for (UCONodeModifierMutableSkeletalMeshMerge* Node : NodesToRemove)
522       Вызывает GetGraph()->RemoveNode(Node)
527 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::RealTimeMorphTargetOverrideDataStructureRework)
529   Перебор — for (FRealTimeMorphSelectionOverride& Override : RealTimeMorphSelectionOverrides)
531     Цикл — for (int32 SkeletalMeshIndex = 0; SkeletalMeshIndex < Override.SkeletalMeshesNames_DEPRECATED.Num(); ++SkeletalMeshIndex)
534       Если (Override.SelectionOverride == ECustomizableObjectSelectionOverride::NoOverride && Override.Override_DEPRECATED[SkeletalMeshIndex] != ECustomizableObjectSelectionOverride::NoOverride)
537         Объявляет — FSkeletalMeshMorphTargetOverride& SkeletalMeshOverride = Override.SkeletalMeshes.AddDefaulted_GetRef();
538         Записывает в SkeletalMeshOverride.SkeletalMeshName значение Override.SkeletalMeshesNames_DEPRECATED[SkeletalMeshIndex]
539         Записывает в SkeletalMeshOverride.SelectionOverride значение Override.Override_DEPRECATED[SkeletalMeshIndex]
545 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
547   Если (!NamePin.Get())
549     Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-522448"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 142 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*)
```

Лямбда AST · строки 142–156

```
141 Захват лямбды — []
143 Объявляет — UCustomizableObjectNodeComponentMesh* NodeComponentMesh = CastChecked<UCustomizableObjectNodeComponentMesh>(Node);
145 Вызывает NodeComponentMesh->LODPins_DEPRECATED.Empty(NodeComponentMesh->NumLODs_DEPRECATED)
146 Цикл — for (int32 NodeComponentLODIndex = 0; NodeComponentLODIndex < NodeComponentMesh->NumLODs_DEPRECATED; ++NodeComponentLODIndex)
148   Объявляет — FString LODName = FString::Printf(TEXT("LOD %d"), NodeComponentLODIndex);
150   Объявляет — UEdGraphPin* Pin = Node->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
151   Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
152   Вызывает NodeComponentMesh->LODPins_DEPRECATED.Add(Pin)
155 Записывает в NodeComponentMesh->OutputPin значение Node->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
```

<a id="sym-522449"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 159 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0202(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*)
```

Лямбда AST · строки 159–173

```
158 Захват лямбды — []
160 Объявляет — UCONodeModifierMutableSkeletalMeshMerge* NodeAddSkeletalMesh = CastChecked<UCONodeModifierMutableSkeletalMeshMerge>(Node);
162 Вызывает NodeAddSkeletalMesh->LODPins_DEPRECATED.Empty(NodeAddSkeletalMesh->NumLODs_DEPRECATED)
163 Цикл — for (int32 NodeComponentLODIndex = 0; NodeComponentLODIndex < NodeAddSkeletalMesh->NumLODs_DEPRECATED; ++NodeComponentLODIndex)
165   Объявляет — FString LODName = FString::Printf(TEXT("LOD %d"), NodeComponentLODIndex);
167   Объявляет — UEdGraphPin* Pin = Node->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
168   Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
169   Вызывает NodeAddSkeletalMesh->LODPins_DEPRECATED.Add(Pin)
172 Записывает в NodeAddSkeletalMesh->OutputPin значение Node->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
```

<a id="sym-522450"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 176 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0302(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins*)
```

Лямбда AST · строки 176–210

```
175 Захват лямбды — []
177 Объявляет — UCustomizableObjectNodeObject* NodeObject = CastChecked<UCustomizableObjectNodeObject>(Node);
179 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
181 Объявляет — UEdGraphPin* ComponentPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Component, ComponentsPinName, LOCTEXT("Components", "Components"));
182 Записывает в ComponentPin->PinType.ContainerType значение EPinContainerType::Array
184 Объявляет — UEdGraphPin* ModifierPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Modifier, ModifiersPinName, LOCTEXT("Modifiers", "Modifiers"));
185 Записывает в ModifierPin->PinType.ContainerType значение EPinContainerType::Array
187 Объявляет — UEdGraphPin* ChildrenPin = NodeObject->CustomCreatePin(EGPD_Input, Schema->PC_Object, ChildrenPinName, LOCTEXT("Children", "Children"));
188 Записывает в ChildrenPin->PinType.ContainerType значение EPinContainerType::Array
190 Перебор — for (const FRegisteredObjectNodeInputPin& Pin : ICustomizableObjectModule::Get().GetAdditionalObjectNodePins())
197   Объявляет — UEdGraphPin* GraphPin = NodeObject->CustomCreatePin(EGPD_Input, Pin.InputPin.PinType, Pin.GlobalPinName, Pin.InputPin.DisplayName);
198   Если (Pin.InputPin.bIsArray)
200     Записывает в GraphPin->PinType.ContainerType значение EPinContainerType::Array
204 Объявляет — UEdGraphPin* OutputPin = NodeObject->CustomCreatePin(EGPD_Output, Schema->PC_Object, OutputPinName, LOCTEXT("Output", "Output"));
206 Если (NodeObject->bIsBase)
208   Записывает в OutputPin->bHidden значение true
```

<a id="sym-522451"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 213 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0402(class UEdGraph* ParentGraph, UEdGraphPin* FromPin, const FVector2D Location, class UEdGraphNode* InNodeTemplate)
```

Лямбда AST · строки 213–257

```
212 Захват лямбды — []
216 Объявляет — constexpr int32 NodeDistance = 60;
219 Объявляет — UEdGraphNode* ResultNode = DuplicateObject<UEdGraphNode>(InNodeTemplate, ParentGraph);
221 Вызывает ResultNode->SetFlags(RF_Transactional)
223 Вызывает ParentGraph->AddNode(ResultNode, true)
225 Вызывает ResultNode->CreateNewGuid()
226 Вызывает ResultNode->PostPlacedNewNode()
227 Если (UCustomizableObjectNode* TypedResultNode = Cast<UCustomizableObjectNode>(ResultNode))
229   Вызывает TypedResultNode->BeginConstruct()
230   Вызывает TypedResultNode->PostBackwardsCompatibleFixup()
232 Вызывает ResultNode->ReconstructNode()
236 Объявляет — int32 XLocation = Location.X;
237 Если (FromPin && FromPin->Direction == EGPD_Input)
239   Объявляет — UEdGraphNode* PinNode = FromPin->GetOwningNode();
240   Объявляет — const float XDelta = FMath::Abs(PinNode->NodePosX - Location.X);
242   Если (XDelta < NodeDistance)
246     Записывает в XLocation значение PinNode->NodePosX - NodeDistance
250 Вызывает ResultNode->AutowireNewNode(FromPin)
252 Записывает в ResultNode->NodePosX значение XLocation
253 Записывает в ResultNode->NodePosY значение Location.Y
254 Вызывает ResultNode->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
256 Возвращает ResultNode
```

<a id="sym-522452"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 314 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0502(const FName& MeshComponentName)
```

Лямбда AST · строки 314–343

```
313 Захват лямбды — [&, this]
315 Если (UCONodeModifierMutableSkeletalMeshMerge** Result = ExistingNodeComponentMeshAddTo.Find(MeshComponentName))
317   Возвращает *Result
320 Если (!bMoved)
322   Записывает в bMoved значение true
323   Обновляет NodePosX операцией += с 400
326 Объявляет — UCONodeModifierMutableSkeletalMeshMerge* NewNode = NewObject<UCONodeModifierMutableSkeletalMeshMerge>(this);
327 Объявляет — UEdGraphNode* Node = CreateNewNode(GetGraph(), ComponentsPin(), FVector2D(NodePosX - 300.0, NodePosY + 200.0 * NodesCreated), NewNode);
328 Объявляет — UCONodeModifierMutableSkeletalMeshMerge* NodeComponentMeshAddTo = CastChecked<UCONodeModifierMutableSkeletalMeshMerge>(Node);
330 Операция — ++NodesCreated
332 Вызывает NodeComponentMeshAddTo->SetParentSkeletalMeshName(MeshComponentName)
333 Записывает в NodeComponentMeshAddTo->NumLODs_DEPRECATED значение NumLODs_DEPRECATED
336 Вызывает NodeComponentMeshAddTo->FixupReconstructPins(CreateRemapPinsByName(), NodeAddToComponentMeshBaseAllocateDefaultPins)
338 Вызывает ComponentsPin()->MakeLinkTo(NodeComponentMeshAddTo->OutputPin.Get())
340 Вызывает ExistingNodeComponentMeshAddTo.Add(MeshComponentName, NodeComponentMeshAddTo)
342 Возвращает NodeComponentMeshAddTo
```

<a id="sym-522453"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 360 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0602()
```

Лямбда AST · строки 360–391

```
359 Захват лямбды — [&]
361 Если (!NodeMaterialSwitch->SwitchPins.Num())
363   Завершает вызов без значения
366 Объявляет — FName ComponentName;
367 Объявляет — bool bFirst = true;
368 Цикл — for (int32 ElementIndex = 0; ElementIndex < NodeMaterialSwitch->SwitchPins.Num(); ++ElementIndex)
370   Если (UEdGraphPin* ConnectedPin = FollowInputPin(*NodeMaterialSwitch->SwitchPins[ElementIndex].Get()))
372     Если (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(ConnectedPin->GetOwningNode()))
374       Если (bFirst)
376         Записывает в bFirst значение false
377         Записывает в ComponentName значение FirstNodeMaterialBase->MeshComponentName_DEPRECATED
379       Иначе
381         Если (ComponentName != FirstNodeMaterialBase->MeshComponentName_DEPRECATED)
383           Завершает вызов без значения
390 Записывает в NodeComponentMeshAddTo значение CreateNodeComponent(ComponentName)
```

<a id="sym-522454"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 398 · function

```
UCustomizableObjectNodeObject::BackwardsCompatibleFixup::__anonbc0d3f3f0702()
```

Лямбда AST · строки 398–450

```
397 Захват лямбды — [&]
399 Если (!NodeMaterialVariation->GetNumVariations())
401   Завершает вызов без значения
404 Объявляет — FName ComponentName;
405 Объявляет — bool bFirst = true;
407 Объявляет — TArray<UEdGraphPin*> ConnectedDefaultPins = FollowInputPinArray(*NodeMaterialVariation->DefaultPin(), nullptr);
408 Если (ConnectedDefaultPins.Num() > 0)
410   Объявляет — UEdGraphPin* FirstDefaultPin = ConnectedDefaultPins[0];
411   Если (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(FirstDefaultPin->GetOwningNode()))
413     Записывает в ComponentName значение FirstNodeMaterialBase->MeshComponentName_DEPRECATED
418 Цикл — for (int32 ElementIndex = 0; ElementIndex < NodeMaterialVariation->GetNumVariations(); ++ElementIndex)
420   Объявляет — UEdGraphPin* VariationPin = NodeMaterialVariation->VariationPin(ElementIndex);
421   Если (VariationPin)
423     Объявляет — TArray<UEdGraphPin*> ConnectedPins = FollowInputPinArray(*VariationPin, nullptr);
424     Если (ConnectedPins.Num() > 0)
426       Объявляет — UEdGraphPin* ConnectedPin = ConnectedPins[0];
427       Если (UCONodeSkeletalMeshSection* FirstNodeMaterialBase = Cast<UCONodeSkeletalMeshSection>(ConnectedPin->GetOwningNode()))
429         Если (bFirst)
431           Записывает в bFirst значение false
432           Записывает в ComponentName значение FirstNodeMaterialBase->MeshComponentName_DEPRECATED
434         Иначе
436           Если (ComponentName != FirstNodeMaterialBase->MeshComponentName_DEPRECATED)
438             Завершает вызов без значения
446 Если (!bFirst)
448   Записывает в NodeComponentMeshAddTo значение CreateNodeComponent(ComponentName)
```

<a id="sym-522455"></a>

## UCustomizableObjectNodeObject::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 555 · function

```
void UCustomizableObjectNodeObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 555–578

```
557 Если (!Identifier.IsValid())
559   Записывает в Identifier значение FGuid::NewGuid()
563 Объявляет — UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>( GetCustomizableObjectGraph()->GetOuter() );
564 Если (CustomizableObject)
566   Вызывает CustomizableObject->GetPrivate()->SetIsChildObject(ParentObject != nullptr)
569 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
570 Если (PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("NumLODs"))
572   Записывает в NumLODs_DEPRECATED значение FMath::Clamp(NumLODs_DEPRECATED, 1, 64)
574   Вызывает ReconstructNode()
577 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522456"></a>

## UCustomizableObjectNodeObject::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 581 · function

```
void UCustomizableObjectNodeObject::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 581–617

```
583 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
585 Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
587 Объявляет — UEdGraphPin* ComponentsPin = CustomCreatePin(EGPD_Input, Schema->PC_Component, ComponentsPinName, LOCTEXT("Components", "Components"));
588 Записывает в ComponentsPin->PinType.ContainerType значение EPinContainerType::Array
590 Объявляет — UEdGraphPin* ModifiersPin = CustomCreatePin(EGPD_Input, Schema->PC_Modifier, ModifiersPinName, LOCTEXT("Modifiers", "Modifiers"));
591 Записывает в ModifiersPin->PinType.ContainerType значение EPinContainerType::Array
593 Объявляет — UEdGraphPin* ChildrenPin = CustomCreatePin(EGPD_Input, Schema->PC_Object, ChildrenPinName, LOCTEXT("Children", "Children"));
594 Записывает в ChildrenPin->PinType.ContainerType значение EPinContainerType::Array
596 Перебор — for (const FRegisteredObjectNodeInputPin& Pin : ICustomizableObjectModule::Get().GetAdditionalObjectNodePins())
603   Объявляет — UEdGraphPin* GraphPin = CustomCreatePin(EGPD_Input, Pin.InputPin.PinType, Pin.GlobalPinName, Pin.InputPin.DisplayName);
604   Если (Pin.InputPin.bIsArray)
606     Записывает в GraphPin->PinType.ContainerType значение EPinContainerType::Array
611 Объявляет — UEdGraphPin* OutputPin = CustomCreatePin(EGPD_Output, Schema->PC_Object, OutputPinName, LOCTEXT("Output", "Output"));
613 Если (bIsBase)
615   Записывает в OutputPin->bHidden значение true
```

<a id="sym-522457"></a>

## UCustomizableObjectNodeObject::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 620 · function

```
bool UCustomizableObjectNodeObject::IsNodeSupportedInMacros() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 620–623

```
622 Возвращает false
```

<a id="sym-522458"></a>

## UCustomizableObjectNodeObject::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 626 · function

```
bool UCustomizableObjectNodeObject::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 626–629

```
628 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-522459"></a>

## UCustomizableObjectNodeObject::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 632 · function

```
FText UCustomizableObjectNodeObject::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 632–642

```
634 Если (NamePin.Get()->PinId == Pin.PinId)
636   Возвращает FText::FromString(GetObjectName())
638 Иначе
640   Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-522460"></a>

## UCustomizableObjectNodeObject::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 645 · function

```
void UCustomizableObjectNodeObject::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 645–659

```
647 Если (NamePin.Get()->PinId == Pin.PinId)
649   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeObject_SetNamePinEditableNameTransaction", "Change NamePin PinName"));
650   Вызывает Modify()
652   Вызывает SetObjectName(InValue.ToString())
653   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
655 Иначе
657   Вызывает Super::SetPinEditableName(Pin, InValue)
```

<a id="sym-522461"></a>

## UCustomizableObjectNodeObject::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 662 · function

```
FText UCustomizableObjectNodeObject::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 662–672

```
664 Если (bIsBase)
666   Возвращает LOCTEXT("Base_Object", "Base Object")
668 Иначе
670   Возвращает LOCTEXT("Base_Object_Deprecated", "Base Object (Deprecated)")
```

<a id="sym-522462"></a>

## UCustomizableObjectNodeObject::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 675 · function

```
FLinearColor UCustomizableObjectNodeObject::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Object)
```

<a id="sym-522463"></a>

## UCustomizableObjectNodeObject::PrepareForCopying

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 681 · function

```
void UCustomizableObjectNodeObject::PrepareForCopying()
```

AST · строки 681–686

```
683 Объявляет — FText Msg(LOCTEXT("Cannot copy object node","There can only be one Customizable Object Node Object element per graph") );
684 Объявляет — FMessageLog MessageLog("Mutable");
685 Вызывает MessageLog.Notify(Msg, EMessageSeverity::Info, true)
```

<a id="sym-522464"></a>

## UCustomizableObjectNodeObject::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 689 · function

```
bool UCustomizableObjectNodeObject::CanUserDeleteNode() const
```

Возвращает результат применения оператора ! к bIsBase.

AST · строки 689–692

```
691 Возвращает !bIsBase
```

<a id="sym-522465"></a>

## UCustomizableObjectNodeObject::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 695 · function

```
bool UCustomizableObjectNodeObject::CanDuplicateNode() const
```

Возвращает результат применения оператора ! к bIsBase.

AST · строки 695–698

```
697 Возвращает !bIsBase
```

<a id="sym-522466"></a>

## UCustomizableObjectNodeObject::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 701 · function

```
void UCustomizableObjectNodeObject::PostBackwardsCompatibleFixup()
```

AST · строки 701–707

```
703 Вызывает Super::PostBackwardsCompatibleFixup()
706 Вызывает ReconstructNode()
```

<a id="sym-522467"></a>

## UCustomizableObjectNodeObject::PostPasteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 710 · function

```
void UCustomizableObjectNodeObject::PostPasteNode()
```

AST · строки 710–715

```
712 Вызывает Super::PostPasteNode()
714 Записывает в Identifier значение FGuid::NewGuid()
```

<a id="sym-522468"></a>

## UCustomizableObjectNodeObject::PostDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 717 · function

```
void UCustomizableObjectNodeObject::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 717–722

```
719 Вызывает Super::PostDuplicate(bDuplicateForPIE)
721 Записывает в Identifier значение FGuid::NewGuid()
```

<a id="sym-522469"></a>

## UCustomizableObjectNodeObject::SetParentObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 725 · function

```
void UCustomizableObjectNodeObject::SetParentObject(UCustomizableObject * CustomizableParentObject)
```

AST · строки 725–741

```
727 Если (TSharedPtr<FCustomizableObjectEditor> Editor = StaticCastSharedPtr<FCustomizableObjectEditor>(GetGraphEditor()))
729   Если (CustomizableParentObject != Editor->GetCustomizableObject())
731     Записывает в ParentObject значение CustomizableParentObject
734     Объявляет — UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(GetCustomizableObjectGraph()->GetOuter());
735     Если (CustomizableObject)
737       Вызывает CustomizableObject->GetPrivate()->SetIsChildObject(ParentObject != nullptr)
```

<a id="sym-522470"></a>

## UCustomizableObjectNodeObject::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 744 · function

```
FText UCustomizableObjectNodeObject::GetTooltipText() const
```

AST · строки 744–748

```
746 Возвращает LOCTEXT("Base_Object_Tooltip", "As root object: Defines a customizable object root, its basic properties and its relationship with descendant Customizable Objects.\n\nAs a child object: Defines a Customizable Object children outside of the parent asset, to ease organization of medium and large\nCustomizable Objects. (Functionally equivalent to the Child Object Node.)")
```

<a id="sym-522471"></a>

## UCustomizableObjectNodeObject::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 751 · function

```
bool UCustomizableObjectNodeObject::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 751–754

```
753 Возвращает true
```

<a id="sym-522472"></a>

## UCustomizableObjectNodeObject::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 757 · function

```
void UCustomizableObjectNodeObject::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 757–763

```
759 Если (Pin == NamePin.Get())
761   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-522473"></a>

## UCustomizableObjectNodeObject::GetObjectName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 766 · function

```
FString UCustomizableObjectNodeObject::GetObjectName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 766–782

```
768 Если (const UEdGraphPin* Pin = NamePin.Get())
770   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*Pin))
772     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
774     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
776       Возвращает StringNode->Value
781 Возвращает ObjectName
```

<a id="sym-522474"></a>

## UCustomizableObjectNodeObject::SetObjectName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.cpp, строка 785 · function

```
void UCustomizableObjectNodeObject::SetObjectName(const FString & Name)
```

Выполняет присваивание ObjectName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 785–788

```
787 Записывает в ObjectName значение Name
```

<a id="sym-522475"></a>

## UCustomizableObjectNodeObject::UCustomizableObjectNodeObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 112 · prototype

```
UE_API UCustomizableObjectNodeObject::UCustomizableObjectNodeObject()
```

[Разбор связанной реализации](symbols-0523.md#sym-522446)

<a id="sym-522476"></a>

## UCustomizableObjectNodeObject::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 154 · prototype

```
UE_API void UCustomizableObjectNodeObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522455)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522477"></a>

## UCustomizableObjectNodeObject::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 157 · prototype

```
UE_API FText UCustomizableObjectNodeObject::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522461)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522478"></a>

## UCustomizableObjectNodeObject::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 158 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeObject::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522462)

<a id="sym-522479"></a>

## UCustomizableObjectNodeObject::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 159 · prototype

```
UE_API FText UCustomizableObjectNodeObject::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522470)

<a id="sym-522480"></a>

## UCustomizableObjectNodeObject::PrepareForCopying

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 160 · prototype

```
UE_API void UCustomizableObjectNodeObject::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0523.md#sym-522463)

<a id="sym-522481"></a>

## UCustomizableObjectNodeObject::PostPasteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 161 · prototype

```
UE_API void UCustomizableObjectNodeObject::PostPasteNode()
```

[Разбор связанной реализации](symbols-0523.md#sym-522467)

<a id="sym-522482"></a>

## UCustomizableObjectNodeObject::PostDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 162 · prototype

```
UE_API void UCustomizableObjectNodeObject::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0523.md#sym-522468)

<a id="sym-522483"></a>

## UCustomizableObjectNodeObject::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 163 · prototype

```
UE_API void UCustomizableObjectNodeObject::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522472)

<a id="sym-522484"></a>

## UCustomizableObjectNodeObject::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 166 · prototype

```
UE_API void UCustomizableObjectNodeObject::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522447)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522485"></a>

## UCustomizableObjectNodeObject::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 167 · prototype

```
UE_API void UCustomizableObjectNodeObject::PostBackwardsCompatibleFixup()
```

[Разбор связанной реализации](symbols-0523.md#sym-522466)

<a id="sym-522486"></a>

## UCustomizableObjectNodeObject::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 168 · prototype

```
UE_API void UCustomizableObjectNodeObject::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522456)

<a id="sym-522487"></a>

## UCustomizableObjectNodeObject::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 169 · prototype

```
UE_API bool UCustomizableObjectNodeObject::IsNodeSupportedInMacros() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522457)

<a id="sym-522488"></a>

## UCustomizableObjectNodeObject::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 170 · prototype

```
UE_API bool UCustomizableObjectNodeObject::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522458)

<a id="sym-522489"></a>

## UCustomizableObjectNodeObject::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 171 · prototype

```
UE_API FText UCustomizableObjectNodeObject::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522459)

<a id="sym-522490"></a>

## UCustomizableObjectNodeObject::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 172 · prototype

```
UE_API void UCustomizableObjectNodeObject::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522460)

<a id="sym-522491"></a>

## UCustomizableObjectNodeObject::SetParentObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 175 · prototype

```
UE_API void UCustomizableObjectNodeObject::SetParentObject(UCustomizableObject * CustomizableParentObject)
```

[Разбор связанной реализации](symbols-0523.md#sym-522469)

Комментарий исходника

```
Own Interface
```

<a id="sym-522492"></a>

## UCustomizableObjectNodeObject::SetObjectName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 176 · prototype

```
UE_API void UCustomizableObjectNodeObject::SetObjectName(const FString & Name)
```

[Разбор связанной реализации](symbols-0523.md#sym-522474)

<a id="sym-522493"></a>

## UCustomizableObjectNodeObject::GetObjectName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 177 · prototype

```
UE_API FString UCustomizableObjectNodeObject::GetObjectName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522473)

<a id="sym-522494"></a>

## UCustomizableObjectNodeObject::ComponentsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 183 · function

```
UEdGraphPin * UCustomizableObjectNodeObject::ComponentsPin() const
```

Возвращает результат FindPin с аргументами ComponentsPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает FindPin(ComponentsPinName)
```

<a id="sym-522495"></a>

## UCustomizableObjectNodeObject::ModifiersPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 188 · function

```
UEdGraphPin * UCustomizableObjectNodeObject::ModifiersPin() const
```

Возвращает результат FindPin с аргументами ModifiersPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FindPin(ModifiersPinName)
```

<a id="sym-522496"></a>

## UCustomizableObjectNodeObject::ChildrenPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 193 · function

```
UEdGraphPin * UCustomizableObjectNodeObject::ChildrenPin() const
```

Возвращает результат FindPin с аргументами ChildrenPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает FindPin(ChildrenPinName)
```

<a id="sym-522497"></a>

## UCustomizableObjectNodeObject::OutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 198 · function

```
UEdGraphPin * UCustomizableObjectNodeObject::OutputPin() const
```

Возвращает результат FindPin с аргументами OutputPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FindPin(OutputPinName)
```

<a id="sym-522498"></a>

## UCustomizableObjectNodeObject::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 204 · prototype

```
UE_API bool UCustomizableObjectNodeObject::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522464)

<a id="sym-522499"></a>

## UCustomizableObjectNodeObject::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 205 · prototype

```
UE_API bool UCustomizableObjectNodeObject::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522465)

<a id="sym-522500"></a>

## UCustomizableObjectNodeObject::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObject.h, строка 207 · prototype

```
UE_API bool UCustomizableObjectNodeObject::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522471)

<a id="sym-522501"></a>

## UCustomizableObjectNodeObjectChild::UCustomizableObjectNodeObjectChild

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 16 · function

```
UCustomizableObjectNodeObjectChild::UCustomizableObjectNodeObjectChild()
```

AST · строки 16–20

```
17 Инициализирует — : Super()
19 Записывает в bIsBase значение false
```

<a id="sym-522502"></a>

## UCustomizableObjectNodeObjectChild::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 23 · function

```
FText UCustomizableObjectNodeObjectChild::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Child_Object_Title_List", "Child Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("Child_Object_Title_List", "Child Object")
```

<a id="sym-522503"></a>

## UCustomizableObjectNodeObjectChild::PrepareForCopying

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 29 · function

```
void UCustomizableObjectNodeObjectChild::PrepareForCopying()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-522504"></a>

## UCustomizableObjectNodeObjectChild::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 35 · function

```
bool UCustomizableObjectNodeObjectChild::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-522505"></a>

## UCustomizableObjectNodeObjectChild::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 41 · function

```
bool UCustomizableObjectNodeObjectChild::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-522506"></a>

## UCustomizableObjectNodeObjectChild::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 47 · function

```
FText UCustomizableObjectNodeObjectChild::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Child_Object_Tooltip", "Defines a customizable object children in the same asset as its parent, to ease the addition of small Customizable Objects directly into\ntheir parents asset. Functionally equivalent to the Base Object Node when it has a parent defined. It can be a children of the root\nobject or of any children, allowing arbitrary nesting of objects. Defines materials that can be added to its parent, modify it, remove\nparts of it or change any of its parameters. Also defines properties for others to use or modify.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
49 Возвращает LOCTEXT("Child_Object_Tooltip", "Defines a customizable object children in the same asset as its parent, to ease the addition of small Customizable Objects directly into\ntheir parents asset. Functionally equivalent to the Base Object Node when it has a parent defined. It can be a children of the root\nobject or of any children, allowing arbitrary nesting of objects. Defines materials that can be added to its parent, modify it, remove\nparts of it or change any of its parameters. Also defines properties for others to use or modify.")
```

<a id="sym-522507"></a>

## UCustomizableObjectNodeObjectChild::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.cpp, строка 54 · function

```
bool UCustomizableObjectNodeObjectChild::IsNodeSupportedInMacros() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-522508"></a>

## UCustomizableObjectNodeObjectChild::UCustomizableObjectNodeObjectChild

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 20 · prototype

```
UE_API UCustomizableObjectNodeObjectChild::UCustomizableObjectNodeObjectChild()
```

[Разбор связанной реализации](symbols-0523.md#sym-522501)

<a id="sym-522509"></a>

## UCustomizableObjectNodeObjectChild::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeObjectChild::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522502)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-522510"></a>

## UCustomizableObjectNodeObjectChild::PrepareForCopying

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 24 · prototype

```
UE_API void UCustomizableObjectNodeObjectChild::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0523.md#sym-522503)

<a id="sym-522511"></a>

## UCustomizableObjectNodeObjectChild::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeObjectChild::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522506)

<a id="sym-522512"></a>

## UCustomizableObjectNodeObjectChild::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 26 · prototype

```
UE_API bool UCustomizableObjectNodeObjectChild::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522504)

<a id="sym-522513"></a>

## UCustomizableObjectNodeObjectChild::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 27 · prototype

```
UE_API bool UCustomizableObjectNodeObjectChild::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522505)

<a id="sym-522514"></a>

## UCustomizableObjectNodeObjectChild::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectChild.h, строка 30 · prototype

```
UE_API bool UCustomizableObjectNodeObjectChild::IsNodeSupportedInMacros() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522507)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522515"></a>

## FCustomizableObjectStateParameterSelector::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FCustomizableObjectStateParameterSelector::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShared<FCustomizableObjectStateParameterSelector>()
```

<a id="sym-522516"></a>

## FCustomizableObjectStateParameterSelector::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 42 · function

```
void FCustomizableObjectStateParameterSelector::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 42–87

```
44 Объявляет — TArray<UObject*> OuterObjects;
45 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
46 Записывает в PropertyHandle значение InPropertyHandle
48 Если (OuterObjects.Num())
50   Записывает в BaseObjectNode значение Cast<UCustomizableObjectNodeObject>(OuterObjects[0])
52   Если (!BaseObjectNode.IsValid())
54     Завершает вызов без значения
58 Объявляет — FString SelectedParameterName;
60 Вызывает InPropertyHandle->GetValue(SelectedParameterName)
61 Вызывает GenerateParameterOptions(SelectedParameterName)
63 Вызывает InHeaderRow .NameContent().HAlign(EHorizontalAlignment::HAlign_Fill).VAlign(EVerticalAlignment::VAlign_Center) [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent().MinDesiredWidth(300.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Transparent) [ SNew(SSearchableComboBox) .InitiallySelectedItem(SelectedParameter) .OptionsSource(&ParameterOptions) .OnSelectionChanged(this, &FCustomizableObjectStateParameterSelector::OnParameterNameSelectionChanged) .OnGenerateWidget(this, &FCustomizableObjectStateParameterSelector::OnGenerateStateParameterSelectorComboBox) .Content() [ SNew(STextBlock) .Text(this, &FCustomizableObjectStateParameterSelector::GetSelectedParameterName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectStateParameterSelector::ResetSelectedParameterButtonClicked)))
```

<a id="sym-522517"></a>

## FCustomizableObjectStateParameterSelector::OnParameterNameSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 90 · function

```
void FCustomizableObjectStateParameterSelector::OnParameterNameSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 90–98

```
92 Если (Selection.IsValid())
94   Объявляет — FString Value = Selection == ParameterOptions[0] ? FString() : *Selection;
95   Вызывает PropertyHandle->SetValue(Value)
96   Записывает в SelectedParameter значение Selection
```

<a id="sym-522518"></a>

## FCustomizableObjectStateParameterSelector::GetSelectedParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 101 · function

```
FText FCustomizableObjectStateParameterSelector::GetSelectedParameterName() const
```

AST · строки 101–109

```
103 Если (SelectedParameter.IsValid())
105   Возвращает FText::FromString(*SelectedParameter)
108 Возвращает FText()
```

<a id="sym-522519"></a>

## FCustomizableObjectStateParameterSelector::GenerateParameterOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 112 · function

```
void FCustomizableObjectStateParameterSelector::GenerateParameterOptions(const FString & SelectedValue)
```

AST · строки 112–131

```
114 Вызывает ParameterOptions.Empty()
115 Вызывает ParameterOptions.Add(MakeShareable(new FString("- Nothing Selected -")))
117 Записывает в SelectedParameter значение ParameterOptions.Last()
119 Перебор — for (const FString& ParameterName : BaseObjectNode->ParameterNames)
121   Вызывает ParameterOptions.Add(MakeShareable(new FString(ParameterName)))
123   Если (ParameterName == SelectedValue)
125     Записывает в SelectedParameter значение ParameterOptions.Last()
130 Вызывает check(SelectedParameter.IsValid())
```

<a id="sym-522520"></a>

## FCustomizableObjectStateParameterSelector::OnGenerateStateParameterSelectorComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 134 · function

```
TSharedRef<SWidget> FCustomizableObjectStateParameterSelector::OnGenerateStateParameterSelectorComboBox(TSharedPtr<FString> InItem) const
```

AST · строки 134–137

```
136 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem.Get())).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-522521"></a>

## FCustomizableObjectStateParameterSelector::ResetSelectedParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 140 · function

```
void FCustomizableObjectStateParameterSelector::ResetSelectedParameterButtonClicked()
```

AST · строки 140–146

```
142 Вызывает check(ParameterOptions.Num() > 0)
144 Вызывает PropertyHandle->SetValue(FString())
145 Записывает в SelectedParameter значение ParameterOptions[0]
```

<a id="sym-522522"></a>

## FCustomizableObjectNodeObjectDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 152 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeObjectDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeObjectDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает MakeShareable( new FCustomizableObjectNodeObjectDetails )
```

<a id="sym-522523"></a>

## FCustomizableObjectNodeObjectDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 158 · function

```
void FCustomizableObjectNodeObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 158–312

```
160 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
162 Записывает в BaseObjectNode значение nullptr
164 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
165 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
167   Записывает в BaseObjectNode значение Cast<UCustomizableObjectNodeObject>( DetailsView->GetSelectedObjects()[0].Get() )
170 Объявляет — IDetailCategoryBuilder& StatesCategory = DetailBuilder.EditCategory("States");
171 Объявляет — IDetailCategoryBuilder& ExternalCategory = DetailBuilder.EditCategory("AttachedToExternalObject");
173 Если (BaseObjectNode.IsValid())
176   Объявляет — TSharedRef<IPropertyHandle> StatesProperty = DetailBuilder.GetProperty("States");
179   Объявляет — TSharedRef<IPropertyHandle> ParentObjectProperty = DetailBuilder.GetProperty("ParentObject");
180   Объявляет — TSharedRef<IPropertyHandle> LODsProperty = DetailBuilder.GetProperty("NumLODs");
183   Вызывает StatesProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeObjectDetails::OnStatesPropertyChanged))
186   Вызывает DetailBuilder.HideProperty("ParentObjectGroupId")
187   Вызывает DetailBuilder.HideProperty("ParentObject")
190   Если (!BaseObjectNode->bIsBase || BaseObjectNode->ParentObject)
192     Вызывает DetailBuilder.HideProperty(StatesProperty)
193     Вызывает DetailBuilder.HideProperty("RealTimeMorphSelectionOverrides")
196   Вызывает GroupNodeComboOptions.Empty()
198   Если (BaseObjectNode->bIsBase)
200     Вызывает FillParameterNamesArray()
202     Операция — ExternalCategory.AddCustomRow(LOCTEXT("FCustomizableObjectNodeObjectDetails", "Blocks")) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UCustomizableObject::StaticClass()) .OnObjectChanged(this, &FCustomizableObjectNodeObjectDetails::ParentObjectSelectionChanged) .ObjectPath(BaseObjectNode->ParentObject->GetPathName()) .ForceVolatile(true) ]
211     Если (BaseObjectNode->ParentObject)
213       Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
214       Вызывает BaseObjectNode->ParentObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObjectGroup>(GroupNodes)
216       Объявляет — TSharedPtr<FString> ItemToSelect;
218       Перебор — for (UCustomizableObjectNodeObjectGroup* GroupNode : GroupNodes)
220         Вызывает GroupNodeComboOptions.Add(MakeShareable(new FString(GroupNode->GetGroupName())))
222         Если (BaseObjectNode->ParentObjectGroupId == GroupNode->NodeGuid)
224           Записывает в ItemToSelect значение GroupNodeComboOptions.Last()
228       Если (!BaseObjectNode->ParentObjectGroupId.IsValid() && ParentComboOptions.Num() > 0)
230         Записывает в ItemToSelect значение GroupNodeComboOptions.Last()
233       Вызывает GroupNodeComboOptions.Sort(CompareNames)
235       Объявляет — TSharedRef<IPropertyHandle> ParentProperty = DetailBuilder.GetProperty("ParentObjectGroupId");
237       Операция — ExternalCategory.AddCustomRow(LOCTEXT("FCustomizableObjectNodeObjectDetails", "Blocks")) [ SNew(SProperty, ParentProperty) .ShouldDisplayName(false) .CustomWidget() [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SNew(STextComboBox) .OptionsSource(&GroupNodeComboOptions) .InitiallySelectedItem(ItemToSelect) .OnSelectionChanged(this, &FCustomizableObjectNodeObjectDetails::OnGroupNodeComboBoxSelectionChanged, ParentProperty) ] ] ]
255       Вызывает DetailBuilder.HideProperty(StatesProperty)
258   Иначе
260     Вызывает DetailBuilder.HideProperty("NumMeshComponents")
261     Вызывает DetailBuilder.HideProperty("ObjectName")
304 Иначе
306   Операция — StatesCategory.AddCustomRow( LOCTEXT("Node","Node") ) [ SNew( STextBlock ) .Text( LOCTEXT( "Node not found", "Node not found" ) ) ]
```

<a id="sym-522524"></a>

## FCustomizableObjectNodeObjectDetails::ParentObjectSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 315 · function

```
void FCustomizableObjectNodeObjectDetails::ParentObjectSelectionChanged(const FAssetData & AssetData)
```

AST · строки 315–330

```
317 Если (BaseObjectNode.IsValid())
319   Объявляет — UCustomizableObject* Parent = Cast<UCustomizableObject>(UE::Mutable::Private::LoadObject(AssetData));
320   Вызывает BaseObjectNode->SetParentObject(Parent)
323   Если (!Parent)
325     Вызывает BaseObjectNode->ParentObjectGroupId.Invalidate()
329 Вызывает RefreshDetails()
```

<a id="sym-522525"></a>

## FCustomizableObjectNodeObjectDetails::OnGroupNodeComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 333 · function

```
void FCustomizableObjectNodeObjectDetails::OnGroupNodeComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> ParentProperty)
```

AST · строки 333–350

```
335 Если (Selection.IsValid() && BaseObjectNode->ParentObject != nullptr)
337   Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
338   Вызывает BaseObjectNode->ParentObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObjectGroup>(GroupNodes)
340   Перебор — for (UCustomizableObjectNodeObjectGroup* GroupNode : GroupNodes)
342     Если (*Selection == GroupNode->GetGroupName())
344       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangedAttachedToExternalObjectTransaction", "Changed Attached to External Object"));
345       Вызывает BaseObjectNode->Modify()
346       Записывает в BaseObjectNode->ParentObjectGroupId значение GroupNode->NodeGuid
```

<a id="sym-522526"></a>

## FCustomizableObjectNodeObjectDetails::OnStatesPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 353 · function

```
void FCustomizableObjectNodeObjectDetails::OnStatesPropertyChanged()
```

Передаёт управление RefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает RefreshDetails()
```

<a id="sym-522527"></a>

## FCustomizableObjectNodeObjectDetails::FillParameterNamesArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.cpp, строка 359 · function

```
void FCustomizableObjectNodeObjectDetails::FillParameterNamesArray()
```

AST · строки 359–545

```
361 Вызывает BaseObjectNode->ParameterNames.Empty()
363 Объявляет — UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(BaseObjectNode->GetOutermostObject());
365 Если (!CustomizableObject)
367   Завершает вызов без значения
371 Объявляет — UCustomizableObject* RootObjet = GraphTraversal::GetRootObject(CustomizableObject);
374 Объявляет — TSet<UCustomizableObject*> CustomObjectTree;
377 Вызывает GraphTraversal::GetAllObjectsInGraph(RootObjet, CustomObjectTree)
380 Объявляет — TArray<FGuid> ToggleGroupObjectIds;
383 Объявляет — TArray<const UCustomizableObjectNodeObject*> AllObjectNodes;
387 Перебор — for (const UCustomizableObject* Object : CustomObjectTree)
390   Если (!Object || !Object->GetPrivate() || !Object->GetPrivate()->GetSource())
392     Переходит к следующей итерации — continue;
395   Объявляет — UEdGraph* Source = Object->GetPrivate()->GetSource();
398   Объявляет — TArray<UCustomizableObjectNodeColorParameter*> ColorParameterNodes;
399   Вызывает Source->GetNodesOfClass(ColorParameterNodes)
401   Перебор — for (const UCustomizableObjectNodeColorParameter* ColorParameterNode : ColorParameterNodes)
403     Если (ColorParameterNode)
405       Вызывает BaseObjectNode->ParameterNames.Add(ColorParameterNode->GetParameterName())
409   Объявляет — TArray<UCustomizableObjectNodeFloatParameter*> FloatParameterNodes;
410   Вызывает Source->GetNodesOfClass(FloatParameterNodes)
412   Перебор — for (const UCustomizableObjectNodeFloatParameter* FloatParameterNode : FloatParameterNodes)
414     Если (FloatParameterNode)
416       Вызывает BaseObjectNode->ParameterNames.Add(FloatParameterNode->GetParameterName())
420   Объявляет — TArray<UCustomizableObjectNodeEnumParameter*> EnumParameterNodes;
421   Вызывает Source->GetNodesOfClass(EnumParameterNodes)
423   Перебор — for (const UCustomizableObjectNodeEnumParameter* EnumParameterNode : EnumParameterNodes)
425     Если (EnumParameterNode)
427       Вызывает BaseObjectNode->ParameterNames.Add(EnumParameterNode->GetParameterName())
431   Объявляет — TArray<UCustomizableObjectNodeGroupProjectorParameter*>GroupProjectorParameterNodes;
432   Вызывает Source->GetNodesOfClass(GroupProjectorParameterNodes)
434   Перебор — for (const UCustomizableObjectNodeGroupProjectorParameter* GroupProjectorParameterNode : GroupProjectorParameterNodes)
436     Если (GroupProjectorParameterNode)
438       Вызывает BaseObjectNode->ParameterNames.Add(GroupProjectorParameterNode->GetParameterName())
442   Объявляет — TArray<UCustomizableObjectNodeProjectorParameter*> ProjectorParameterNodes;
443   Вызывает Source->GetNodesOfClass(ProjectorParameterNodes)
445   Перебор — for (const UCustomizableObjectNodeProjectorParameter* ProjectorParameterNode : ProjectorParameterNodes)
447     Если (ProjectorParameterNode)
449       Вызывает BaseObjectNode->ParameterNames.Add(ProjectorParameterNode->GetParameterName())
453   Объявляет — TArray<UCustomizableObjectNodeTextureParameter*> TextureParameterNodes;
454   Вызывает Source->GetNodesOfClass(TextureParameterNodes)
456   Перебор — for (const UCustomizableObjectNodeTextureParameter* TextureParameterNode : TextureParameterNodes)
458     Если (TextureParameterNode)
460       Вызывает BaseObjectNode->ParameterNames.Add(TextureParameterNode->GetParameterName())
464   Объявляет — TArray<UCustomizableObjectNodeSkeletalMeshParameter*> MeshParameterNodes;
465   Вызывает Source->GetNodesOfClass(MeshParameterNodes)
467   Перебор — for (const UCustomizableObjectNodeSkeletalMeshParameter* MeshParameterNode : MeshParameterNodes)
469     Если (MeshParameterNode)
471       Вызывает BaseObjectNode->ParameterNames.Add(MeshParameterNode->GetParameterName())
475   Объявляет — TArray<UCustomizableObjectNodeTable*> TableNodes;
476   Вызывает Source->GetNodesOfClass(TableNodes)
478   Перебор — for (const UCustomizableObjectNodeTable* TableNode : TableNodes)
480     Если (TableNode)
482       Вызывает BaseObjectNode->ParameterNames.Add(TableNode->ParameterName)
487   Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
488   Вызывает Source->GetNodesOfClass(GroupNodes)
490   Перебор — for (const UCustomizableObjectNodeObjectGroup* GroupNode : GroupNodes)
492     Если (GroupNode)
494       Если (GroupNode->GroupType == ECustomizableObjectGroupType::COGT_TOGGLE)
496         Вызывает ToggleGroupObjectIds.Add(GroupNode->NodeGuid)
498       Иначе
500         Вызывает BaseObjectNode->ParameterNames.Add(GroupNode->GetGroupName())
505   Объявляет — TArray<UCustomizableObjectNodeObject*> ObjectNodes;
506   Вызывает Source->GetNodesOfClass(ObjectNodes)
508   Перебор — for (const UCustomizableObjectNodeObject* ObjectNode : ObjectNodes)
510     Если (ObjectNode)
512       Вызывает AllObjectNodes.Add(ObjectNode)
518 Перебор — for (const UCustomizableObjectNodeObject* ObjectNode : AllObjectNodes)
520   Объявляет — FGuid ParentObjectGroupId = FGuid();
522   Если (ObjectNode->bIsBase)
524     Записывает в ParentObjectGroupId значение ObjectNode->ParentObjectGroupId
526   Иначе
528     Если (const UEdGraphPin* ObjectPin = ObjectNode->OutputPin())
530       Если (const UEdGraphPin* GroupPin = FollowOutputPin(*ObjectPin))
532         Если (const UCustomizableObjectNodeObjectGroup* GroupNode = Cast<UCustomizableObjectNodeObjectGroup>(GroupPin->GetOwningNode()))
534           Записывает в ParentObjectGroupId значение GroupNode->NodeGuid
540   Если (ToggleGroupObjectIds.Contains(ParentObjectGroupId))
542     Вызывает BaseObjectNode->ParameterNames.Add(ObjectNode->GetObjectName())
```

<a id="sym-522528"></a>

## FStatePropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 27 · function

```
bool FStatePropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 27–31

```
30 Возвращает InPropertyHandle.HasMetaData(TEXT("ShowParameterOptions"))
```

<a id="sym-522529"></a>

## FCustomizableObjectStateParameterSelector::FCustomizableObjectStateParameterSelector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 40 · function

```
FCustomizableObjectStateParameterSelector::FCustomizableObjectStateParameterSelector()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-522530"></a>

## FCustomizableObjectStateParameterSelector::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 42 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCustomizableObjectStateParameterSelector::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522515)

<a id="sym-522531"></a>

## FCustomizableObjectStateParameterSelector::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 45 · prototype

```
void FCustomizableObjectStateParameterSelector::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0523.md#sym-522516)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-522532"></a>

## FCustomizableObjectStateParameterSelector::CustomizeChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 47 · function

```
void FCustomizableObjectStateParameterSelector::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-522533"></a>

## FCustomizableObjectStateParameterSelector::GenerateParameterOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 53 · prototype

```
void FCustomizableObjectStateParameterSelector::GenerateParameterOptions(const FString & SelectedValue)
```

[Разбор связанной реализации](symbols-0523.md#sym-522519)

Комментарий исходника

```
Generates the option of the combobox
```

<a id="sym-522534"></a>

## FCustomizableObjectStateParameterSelector::OnGenerateStateParameterSelectorComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 56 · prototype

```
TSharedRef<SWidget> FCustomizableObjectStateParameterSelector::OnGenerateStateParameterSelectorComboBox(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522520)

Комментарий исходника

```
Generates the Text widget of the combobox
```

<a id="sym-522535"></a>

## FCustomizableObjectStateParameterSelector::OnParameterNameSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 59 · prototype

```
void FCustomizableObjectStateParameterSelector::OnParameterNameSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0523.md#sym-522517)

Комментарий исходника

```
Callback of OnSelectionChanged of the combobox
```

<a id="sym-522536"></a>

## FCustomizableObjectStateParameterSelector::GetSelectedParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 62 · prototype

```
FText FCustomizableObjectStateParameterSelector::GetSelectedParameterName() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522518)

Комментарий исходника

```
Returns the name of the current selected parameter
```

<a id="sym-522537"></a>

## FCustomizableObjectStateParameterSelector::ResetSelectedParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 65 · prototype

```
void FCustomizableObjectStateParameterSelector::ResetSelectedParameterButtonClicked()
```

[Разбор связанной реализации](symbols-0523.md#sym-522521)

Комментарий исходника

```
Callback of the function OverrideResetToDefault
```

<a id="sym-522538"></a>

## FCustomizableObjectNodeObjectDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 87 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeObjectDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522522)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522539"></a>

## FCustomizableObjectNodeObjectDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 90 · prototype

```
void FCustomizableObjectNodeObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522523)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522540"></a>

## FCustomizableObjectNodeObjectDetails::ParentObjectSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 92 · prototype

```
void FCustomizableObjectNodeObjectDetails::ParentObjectSelectionChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0523.md#sym-522524)

<a id="sym-522541"></a>

## FCustomizableObjectNodeObjectDetails::OnGroupNodeComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 102 · prototype

```
void FCustomizableObjectNodeObjectDetails::OnGroupNodeComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> ParentProperty)
```

[Разбор связанной реализации](symbols-0523.md#sym-522525)

<a id="sym-522542"></a>

## FCustomizableObjectNodeObjectDetails::OnStatesPropertyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 105 · prototype

```
void FCustomizableObjectNodeObjectDetails::OnStatesPropertyChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522526)

Комментарий исходника

```
Refreshes the Details View when the states variable has been updated
```

<a id="sym-522543"></a>

## FCustomizableObjectNodeObjectDetails::FillParameterNamesArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectDetails.h, строка 107 · prototype

```
void FCustomizableObjectNodeObjectDetails::FillParameterNamesArray()
```

[Разбор связанной реализации](symbols-0523.md#sym-522527)

<a id="sym-522544"></a>

## UCustomizableObjectNodeObjectGroup::UCustomizableObjectNodeObjectGroup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 20 · function

```
UCustomizableObjectNodeObjectGroup::UCustomizableObjectNodeObjectGroup()
```

AST · строки 20–24

```
21 Инициализирует — : Super()
23 Записывает в GroupName значение "Unnamed Group"
```

<a id="sym-522545"></a>

## UCustomizableObjectNodeObjectGroup::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 26 · function

```
void UCustomizableObjectNodeObjectGroup::Serialize(FArchive & Ar)
```

AST · строки 26–41

```
28 Вызывает Super::Serialize(Ar)
30 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
32 Объявляет — UEdGraphPin* groupPin = GroupProjectorsPin();
33 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::GroupProjectorPinTypeAdded && groupPin && groupPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Projector)
37   Записывает в groupPin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_GroupProjector
40 Записывает в LastGroupName значение GroupName
```

<a id="sym-522546"></a>

## UCustomizableObjectNodeObjectGroup::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 44 · function

```
void UCustomizableObjectNodeObjectGroup::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–89

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
49 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeObjectGroup, GroupName))
51   Перебор — for (UEdGraphPin* LinkedPin : FollowOutputPinArray(*GroupPin()))
53     Объявляет — UCustomizableObjectNode* Root = CastChecked<UCustomizableObjectNode>(LinkedPin->GetOwningNode());
55     Если (UCustomizableObjectNodeObject* CurrentRootNode = Cast<UCustomizableObjectNodeObject>(Root))
57       Если (CurrentRootNode->ParentObject)
59         Объявляет — TArray<const UCustomizableObject*> VisitedObjects;
60         Записывает в CurrentRootNode значение GraphTraversal::GetFullGraphRootNode(CurrentRootNode->ParentObject, VisitedObjects)
63       Если (CurrentRootNode && !CurrentRootNode->ParentObject)
65         Перебор — for (FCustomizableObjectState& State : CurrentRootNode->States)
67           Цикл — for (int32 p = 0; p < State.RuntimeParameters.Num(); ++p)
69             Если (State.RuntimeParameters[p].Equals(LastGroupName))
71               Записывает в State.RuntimeParameters[p] значение GroupName
74           Если (State.ForcedParameterValues.Contains(GroupName))
78           Иначе
78             Если (State.ForcedParameterValues.Contains(LastGroupName))
80               Объявляет — FString LastForcedValue = State.ForcedParameterValues.FindAndRemoveChecked(LastGroupName);
81               Вызывает State.ForcedParameterValues.Emplace(GroupName, LastForcedValue)
88 Записывает в LastGroupName значение GroupName
```

<a id="sym-522547"></a>

## UCustomizableObjectNodeObjectGroup::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 92 · function

```
FText UCustomizableObjectNodeObjectGroup::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 92–95

```
94 Возвращает LOCTEXT("Object_Group", "Object Group")
94 Операция — ;
```

<a id="sym-522548"></a>

## UCustomizableObjectNodeObjectGroup::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 98 · function

```
FLinearColor UCustomizableObjectNodeObjectGroup::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Object)
```

<a id="sym-522549"></a>

## UCustomizableObjectNodeObjectGroup::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 104 · function

```
FText UCustomizableObjectNodeObjectGroup::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Grpup_Object_Tooltip", "Define one or multiple parameters that are a collection of Customizable Objects that share a mutual relationship: they either are\nexclusive from each other, at most one of them can be active, or at least one of them has to be, or any combination of them can be\nenabled, or they define materials that will always be shown together.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–108

```
106 Возвращает LOCTEXT("Grpup_Object_Tooltip", "Define one or multiple parameters that are a collection of Customizable Objects that share a mutual relationship: they either are\nexclusive from each other, at most one of them can be active, or at least one of them has to be, or any combination of them can be\nenabled, or they define materials that will always be shown together.")
```

<a id="sym-522550"></a>

## UCustomizableObjectNodeObjectGroup::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 111 · function

```
void UCustomizableObjectNodeObjectGroup::OnRenameNode(const FString & NewName)
```

AST · строки 111–117

```
113 Если (!NewName.IsEmpty())
115   Записывает в GroupName значение NewName
```

<a id="sym-522551"></a>

## UCustomizableObjectNodeObjectGroup::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 120 · function

```
void UCustomizableObjectNodeObjectGroup::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 120–126

```
122 Если (Pin == NamePin.Get())
124   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-522552"></a>

## UCustomizableObjectNodeObjectGroup::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 129 · function

```
void UCustomizableObjectNodeObjectGroup::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 129–142

```
131 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
133 Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
135 Объявляет — UEdGraphPin* ObjectsPin = CustomCreatePin(EGPD_Input, Schema->PC_Object, TEXT("Objects"), LOCTEXT("Objects", "Objects"));
136 Записывает в ObjectsPin->PinType.ContainerType значение EPinContainerType::Array
138 Объявляет — UEdGraphPin* ProjectorsPin = CustomCreatePin(EGPD_Input, Schema->PC_GroupProjector, TEXT("Projectors"), LOCTEXT("Projectors", "Projectors"));
139 Записывает в ProjectorsPin->PinType.ContainerType значение EPinContainerType::Array
141 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Object, TEXT("Group"), LOCTEXT("Group", "Group"))
```

<a id="sym-522553"></a>

## UCustomizableObjectNodeObjectGroup::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 145 · function

```
bool UCustomizableObjectNodeObjectGroup::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–148

```
147 Возвращает true
```

<a id="sym-522554"></a>

## UCustomizableObjectNodeObjectGroup::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 151 · function

```
void UCustomizableObjectNodeObjectGroup::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 151–162

```
153 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
155 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
157   Если (!NamePin.Get())
159     Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-522555"></a>

## UCustomizableObjectNodeObjectGroup::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 165 · function

```
bool UCustomizableObjectNodeObjectGroup::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 165–168

```
167 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-522556"></a>

## UCustomizableObjectNodeObjectGroup::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 171 · function

```
FText UCustomizableObjectNodeObjectGroup::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 171–181

```
173 Если (NamePin.Get()->PinId == Pin.PinId)
175   Возвращает FText::FromString(GetGroupName())
177 Иначе
179   Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-522557"></a>

## UCustomizableObjectNodeObjectGroup::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 184 · function

```
void UCustomizableObjectNodeObjectGroup::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 184–198

```
186 Если (NamePin.Get()->PinId == Pin.PinId)
188   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeObjectGroup_SetGroupNamePinEditableNameTransaction", "Change Group Name PinName"));
189   Вызывает Modify()
191   Вызывает SetGroupName(InValue.ToString())
192   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
194 Иначе
196   Вызывает Super::SetPinEditableName(Pin, InValue)
```

<a id="sym-522558"></a>

## UCustomizableObjectNodeObjectGroup::ObjectsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 201 · function

```
UEdGraphPin * UCustomizableObjectNodeObjectGroup::ObjectsPin() const
```

AST · строки 201–204

```
203 Возвращает FindPin(TEXT("Objects"))
```

<a id="sym-522559"></a>

## UCustomizableObjectNodeObjectGroup::GroupProjectorsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 207 · function

```
UEdGraphPin * UCustomizableObjectNodeObjectGroup::GroupProjectorsPin() const
```

AST · строки 207–210

```
209 Возвращает FindPin(TEXT("Projectors"))
```

<a id="sym-522560"></a>

## UCustomizableObjectNodeObjectGroup::GroupPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 213 · function

```
UEdGraphPin * UCustomizableObjectNodeObjectGroup::GroupPin() const
```

AST · строки 213–216

```
215 Возвращает FindPin(TEXT("Group"))
```

<a id="sym-522561"></a>

## UCustomizableObjectNodeObjectGroup::GetGroupName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 219 · function

```
FString UCustomizableObjectNodeObjectGroup::GetGroupName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 219–235

```
221 Если (NamePin.Get())
223   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*NamePin.Get()))
225     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
227     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
229       Возвращает StringNode->Value
234 Возвращает GroupName
```

<a id="sym-522562"></a>

## UCustomizableObjectNodeObjectGroup::SetGroupName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.cpp, строка 238 · function

```
void UCustomizableObjectNodeObjectGroup::SetGroupName(const FString & Name)
```

Выполняет присваивание GroupName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в GroupName значение Name
```

<a id="sym-522563"></a>

## UCustomizableObjectNodeObjectGroup::UCustomizableObjectNodeObjectGroup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 27 · prototype

```
UE_API UCustomizableObjectNodeObjectGroup::UCustomizableObjectNodeObjectGroup()
```

[Разбор связанной реализации](symbols-0523.md#sym-522544)

<a id="sym-522564"></a>

## UCustomizableObjectNodeObjectGroup::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 52 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0523.md#sym-522545)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522565"></a>

## UCustomizableObjectNodeObjectGroup::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 53 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522546)

<a id="sym-522566"></a>

## UCustomizableObjectNodeObjectGroup::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 56 · prototype

```
UE_API FText UCustomizableObjectNodeObjectGroup::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522547)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522567"></a>

## UCustomizableObjectNodeObjectGroup::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 57 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeObjectGroup::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522548)

<a id="sym-522568"></a>

## UCustomizableObjectNodeObjectGroup::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 58 · prototype

```
UE_API FText UCustomizableObjectNodeObjectGroup::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522549)

<a id="sym-522569"></a>

## UCustomizableObjectNodeObjectGroup::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 59 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0523.md#sym-522550)

<a id="sym-522570"></a>

## UCustomizableObjectNodeObjectGroup::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 60 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522551)

<a id="sym-522571"></a>

## UCustomizableObjectNodeObjectGroup::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 63 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522552)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522572"></a>

## UCustomizableObjectNodeObjectGroup::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 64 · prototype

```
UE_API bool UCustomizableObjectNodeObjectGroup::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522553)

<a id="sym-522573"></a>

## UCustomizableObjectNodeObjectGroup::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 65 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522554)

<a id="sym-522574"></a>

## UCustomizableObjectNodeObjectGroup::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 66 · prototype

```
UE_API bool UCustomizableObjectNodeObjectGroup::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522555)

<a id="sym-522575"></a>

## UCustomizableObjectNodeObjectGroup::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 67 · prototype

```
UE_API FText UCustomizableObjectNodeObjectGroup::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522556)

<a id="sym-522576"></a>

## UCustomizableObjectNodeObjectGroup::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 68 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522557)

<a id="sym-522577"></a>

## UCustomizableObjectNodeObjectGroup::ObjectsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 71 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeObjectGroup::ObjectsPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522558)

Комментарий исходника

```
Own interface
```

<a id="sym-522578"></a>

## UCustomizableObjectNodeObjectGroup::GroupProjectorsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 72 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeObjectGroup::GroupProjectorsPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522559)

<a id="sym-522579"></a>

## UCustomizableObjectNodeObjectGroup::GroupPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 73 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeObjectGroup::GroupPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522560)

<a id="sym-522580"></a>

## UCustomizableObjectNodeObjectGroup::GetGroupName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 74 · prototype

```
UE_API FString UCustomizableObjectNodeObjectGroup::GetGroupName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522561)

<a id="sym-522581"></a>

## UCustomizableObjectNodeObjectGroup::SetGroupName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeObjectGroup.h, строка 75 · prototype

```
UE_API void UCustomizableObjectNodeObjectGroup::SetGroupName(const FString & Name)
```

[Разбор связанной реализации](symbols-0523.md#sym-522562)

<a id="sym-522582"></a>

## UCustomizableObjectNodeParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 19 · function

```
void UCustomizableObjectNodeParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 19–30

```
21 Объявляет — const FName Type = GetCategory();
22 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(Type);
23 Объявляет — const FText PinFriendlyName = GetCategoryFriendlyName();
25 Объявляет — UEdGraphPin* ValuePin = CustomCreatePin(EGPD_Output, Type, PinName, PinFriendlyName);
26 Записывает в ValuePin->PinFriendlyName значение PinFriendlyName
27 Записывает в ValuePin->bDefaultValueIsIgnored значение true
29 Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-522583"></a>

## UCustomizableObjectNodeParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 33 · function

```
bool UCustomizableObjectNodeParameter::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-522584"></a>

## UCustomizableObjectNodeParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 39 · function

```
void UCustomizableObjectNodeParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 39–50

```
41 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
43 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
45   Если (!NamePin.Get())
47     Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-522585"></a>

## UCustomizableObjectNodeParameter::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 53 · function

```
bool UCustomizableObjectNodeParameter::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 53–56

```
55 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-522586"></a>

## UCustomizableObjectNodeParameter::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 59 · function

```
FText UCustomizableObjectNodeParameter::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 59–69

```
61 Если (NamePin.Get()->PinId == Pin.PinId)
63   Возвращает FText::FromString(GetParameterName())
65 Иначе
67   Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-522587"></a>

## UCustomizableObjectNodeParameter::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 72 · function

```
void UCustomizableObjectNodeParameter::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 72–86

```
74 Если (NamePin.Get()->PinId == Pin.PinId)
76   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeParameter_SetParameterName", "Change ParameterName PinName"));
77   Вызывает Modify()
79   Вызывает SetParameterName(InValue.ToString())
80   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
82 Иначе
84   Вызывает Super::SetPinEditableName(Pin, InValue)
```

<a id="sym-522588"></a>

## UCustomizableObjectNodeParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 89 · function

```
FText UCustomizableObjectNodeParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 89–92

```
91 Возвращает FText::Format(LOCTEXT("ParameterTitle_ListView", "{0} Parameter"), GetCategoryFriendlyName())
```

<a id="sym-522589"></a>

## UCustomizableObjectNodeParameter::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 95 · function

```
FLinearColor UCustomizableObjectNodeParameter::GetNodeTitleColor() const
```

AST · строки 95–98

```
97 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(GetCategory())
```

<a id="sym-522590"></a>

## UCustomizableObjectNodeParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 101 · function

```
FText UCustomizableObjectNodeParameter::GetTooltipText() const
```

AST · строки 101–104

```
103 Возвращает FText::Format(LOCTEXT("Parameter_Tooltip", "Expose a runtime modifiable {0} parameter from the Customizable Object."), FText::FromName(GetCategory()))
```

<a id="sym-522591"></a>

## UCustomizableObjectNodeParameter::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 107 · function

```
void UCustomizableObjectNodeParameter::OnRenameNode(const FString & NewName)
```

AST · строки 107–113

```
109 Если (!NewName.IsEmpty())
111   Записывает в ParameterName значение NewName
```

<a id="sym-522592"></a>

## UCustomizableObjectNodeParameter::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 116 · function

```
void UCustomizableObjectNodeParameter::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 116–122

```
118 Если (Pin == NamePin.Get())
120   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-522593"></a>

## UCustomizableObjectNodeParameter::GetCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 125 · function

```
FText UCustomizableObjectNodeParameter::GetCategoryFriendlyName() const
```

AST · строки 125–128

```
127 Возвращает UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory())
```

<a id="sym-522594"></a>

## UCustomizableObjectNodeParameter::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 131 · function

```
FString UCustomizableObjectNodeParameter::GetParameterName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 131–147

```
133 Если (NamePin.Get())
135   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*NamePin.Get()))
137     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
139     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
141       Возвращает StringNode->Value
146 Возвращает ParameterName
```

<a id="sym-522595"></a>

## UCustomizableObjectNodeParameter::SetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.cpp, строка 150 · function

```
void UCustomizableObjectNodeParameter::SetParameterName(const FString & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в ParameterName значение Name
```

<a id="sym-522596"></a>

## UCustomizableObjectNodeParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 37 · prototype

```
UE_API FText UCustomizableObjectNodeParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522588)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522597"></a>

## UCustomizableObjectNodeParameter::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 38 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeParameter::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522589)

<a id="sym-522598"></a>

## UCustomizableObjectNodeParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 39 · prototype

```
UE_API FText UCustomizableObjectNodeParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522590)

<a id="sym-522599"></a>

## UCustomizableObjectNodeParameter::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 40 · prototype

```
UE_API void UCustomizableObjectNodeParameter::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0523.md#sym-522591)

<a id="sym-522600"></a>

## UCustomizableObjectNodeParameter::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 41 · prototype

```
UE_API void UCustomizableObjectNodeParameter::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522592)

<a id="sym-522601"></a>

## UCustomizableObjectNodeParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 44 · prototype

```
UE_API void UCustomizableObjectNodeParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522582)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522602"></a>

## UCustomizableObjectNodeParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 45 · prototype

```
UE_API bool UCustomizableObjectNodeParameter::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522583)

<a id="sym-522603"></a>

## UCustomizableObjectNodeParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 46 · prototype

```
UE_API void UCustomizableObjectNodeParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522584)

<a id="sym-522604"></a>

## UCustomizableObjectNodeParameter::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 47 · prototype

```
UE_API bool UCustomizableObjectNodeParameter::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522585)

<a id="sym-522605"></a>

## UCustomizableObjectNodeParameter::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 48 · prototype

```
UE_API FText UCustomizableObjectNodeParameter::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522586)

<a id="sym-522606"></a>

## UCustomizableObjectNodeParameter::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 49 · prototype

```
UE_API void UCustomizableObjectNodeParameter::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522587)

<a id="sym-522607"></a>

## UCustomizableObjectNodeParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 53 · prototype

```
FName UCustomizableObjectNodeParameter::GetCategory() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-522608"></a>

## UCustomizableObjectNodeParameter::GetCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 54 · prototype

```
FText UCustomizableObjectNodeParameter::GetCategoryFriendlyName() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522593)

<a id="sym-522609"></a>

## UCustomizableObjectNodeParameter::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 55 · prototype

```
UE_API FString UCustomizableObjectNodeParameter::GetParameterName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522594)

<a id="sym-522610"></a>

## UCustomizableObjectNodeParameter::SetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameter.h, строка 56 · prototype

```
UE_API void UCustomizableObjectNodeParameter::SetParameterName(const FString & Name)
```

[Разбор связанной реализации](symbols-0523.md#sym-522595)

<a id="sym-522611"></a>

## FCustomizableObjectNodeParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameterDetails.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeParameterDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeParameterDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MakeShareable(new FCustomizableObjectNodeParameterDetails)
```

<a id="sym-522612"></a>

## FCustomizableObjectNodeParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameterDetails.cpp, строка 15 · function

```
void FCustomizableObjectNodeParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–20

```
17 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
19 Вызывает DetailBuilder.HideProperty("ParameterName", UCustomizableObjectNodeParameter::StaticClass())
```

<a id="sym-522613"></a>

## FCustomizableObjectNodeParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameterDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeParameterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522611)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522614"></a>

## FCustomizableObjectNodeParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeParameterDetails.h, строка 15 · prototype

```
void FCustomizableObjectNodeParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522612)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522615"></a>

## UCustomizableObjectNodePassThroughTextureSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureSwitch.cpp, строка 13 · function

```
void UCustomizableObjectNodePassThroughTextureSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–18

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-522616"></a>

## UCustomizableObjectNodePassThroughTextureSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureSwitch.h, строка 19 · prototype

```
void UCustomizableObjectNodePassThroughTextureSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522615)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-522617"></a>

## UCustomizableObjectNodePassThroughTextureVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureVariation.cpp, строка 14 · function

```
FName UCustomizableObjectNodePassThroughTextureVariation::GetCategory() const
```

AST · строки 14–17

```
16 Возвращает UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
```

<a id="sym-522618"></a>

## UCustomizableObjectNodePassThroughTextureVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureVariation.cpp, строка 20 · function

```
void UCustomizableObjectNodePassThroughTextureVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 20–32

```
22 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
24 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
26   Если (UEdGraphPin* Pin = FindPin(TEXT("Texture")))
28     Записывает в Pin->PinName значение TEXT("PassThrough Texture")
29     Записывает в Pin->PinFriendlyName значение LOCTEXT("PassThrough_Image_Pin_Category", "PassThrough Texture")
```

<a id="sym-522619"></a>

## UCustomizableObjectNodePassThroughTextureVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureVariation.h, строка 19 · prototype

```
UE_API void UCustomizableObjectNodePassThroughTextureVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522618)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522620"></a>

## UCustomizableObjectNodePassThroughTextureVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodePassThroughTextureVariation.h, строка 22 · prototype

```
UE_API FName UCustomizableObjectNodePassThroughTextureVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522617)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-522621"></a>

## UCustomizableObjectNodeProjectorConstant::UCustomizableObjectNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 15 · function

```
UCustomizableObjectNodeProjectorConstant::UCustomizableObjectNodeProjectorConstant()
```

AST · строки 15–23

```
16 Инициализирует — : Super() , ProjectionAngle(360.0f) , BoneComboBoxLocation(FVector::ZeroVector) , BoneComboBoxForwardDirection(FVector::ZeroVector) , BoneComboBoxUpDirection(FVector::ZeroVector)
21 Пустое тело функции.
```

<a id="sym-522622"></a>

## UCustomizableObjectNodeProjectorConstant::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 26 · function

```
void UCustomizableObjectNodeProjectorConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–42

```
28 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
30 Если (PropertyName == "ProjectionAngle")
32   Записывает в Value.Angle значение FMath::DegreesToRadians(ProjectionAngle)
34 Иначе
34   Если (PropertyName == "ProjectorBone")
36     Записывает в Value.Position значение (FVector3f)BoneComboBoxLocation
37     Записывает в Value.Direction значение (FVector3f)BoneComboBoxForwardDirection
38     Записывает в Value.Up значение (FVector3f)BoneComboBoxUpDirection
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522623"></a>

## UCustomizableObjectNodeProjectorConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 45 · function

```
void UCustomizableObjectNodeProjectorConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

Передаёт управление CustomCreatePin с аргументами EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Projector. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Projector)
```

<a id="sym-522624"></a>

## UCustomizableObjectNodeProjectorConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 51 · function

```
void UCustomizableObjectNodeProjectorConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 51–71

```
53 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
55 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ProjectorNodesDefaultValueFix)
57   Записывает в Value.ProjectionType значение ProjectionType_DEPRECATED
59 Иначе
59   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SnapToBoneComponentIndexToName)
61     Записывает в ReferenceSkeletonComponent значение FName(FString::FromInt(ReferenceSkeletonIndex_DEPRECATED))
63   Иначе
63     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
65       Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
67         Записывает в Pin->PinName значение TEXT("Projector")
68         Записывает в Pin->PinFriendlyName значение LOCTEXT("Projector_Pin_Category", "Projector")
```

<a id="sym-522625"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 74 · function

```
ECustomizableObjectProjectorType UCustomizableObjectNodeProjectorConstant::GetProjectorType() const
```

AST · строки 74–77

```
76 Возвращает Value.ProjectionType
```

<a id="sym-522626"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 80 · function

```
FVector UCustomizableObjectNodeProjectorConstant::GetProjectorPosition() const
```

AST · строки 80–83

```
82 Возвращает static_cast<FVector>(Value.Position)
```

<a id="sym-522627"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 86 · function

```
void UCustomizableObjectNodeProjectorConstant::SetProjectorPosition(const FVector & Position)
```

AST · строки 86–89

```
88 Записывает в Value.Position значение static_cast<FVector3f>(Position)
```

<a id="sym-522628"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 92 · function

```
FVector UCustomizableObjectNodeProjectorConstant::GetProjectorDirection() const
```

AST · строки 92–95

```
94 Возвращает static_cast<FVector>(Value.Direction)
```

<a id="sym-522629"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 98 · function

```
void UCustomizableObjectNodeProjectorConstant::SetProjectorDirection(const FVector & Direction)
```

AST · строки 98–101

```
100 Записывает в Value.Direction значение static_cast<FVector3f>(Direction)
```

<a id="sym-522630"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 104 · function

```
FVector UCustomizableObjectNodeProjectorConstant::GetProjectorUp() const
```

AST · строки 104–107

```
106 Возвращает static_cast<FVector>(Value.Up)
```

<a id="sym-522631"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 110 · function

```
void UCustomizableObjectNodeProjectorConstant::SetProjectorUp(const FVector & Up)
```

AST · строки 110–113

```
112 Записывает в Value.Up значение static_cast<FVector3f>(Up)
```

<a id="sym-522632"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 116 · function

```
FVector UCustomizableObjectNodeProjectorConstant::GetProjectorScale() const
```

AST · строки 116–119

```
118 Возвращает static_cast<FVector>(Value.Scale)
```

<a id="sym-522633"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 122 · function

```
void UCustomizableObjectNodeProjectorConstant::SetProjectorScale(const FVector & Scale)
```

AST · строки 122–125

```
124 Записывает в Value.Scale значение static_cast<FVector3f>(Scale)
```

<a id="sym-522634"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 128 · function

```
float UCustomizableObjectNodeProjectorConstant::GetProjectorAngle() const
```

AST · строки 128–131

```
130 Возвращает ProjectionAngle
```

<a id="sym-522635"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 134 · function

```
void UCustomizableObjectNodeProjectorConstant::SetProjectorAngle(float Angle)
```

Выполняет присваивание ProjectionAngle из Angle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в ProjectionAngle значение Angle
```

<a id="sym-522636"></a>

## UCustomizableObjectNodeProjectorConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 140 · function

```
FText UCustomizableObjectNodeProjectorConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Projector_Constant", "Projector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает LOCTEXT("Projector_Constant", "Projector")
```

<a id="sym-522637"></a>

## UCustomizableObjectNodeProjectorConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 146 · function

```
FLinearColor UCustomizableObjectNodeProjectorConstant::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Projector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Projector)
```

<a id="sym-522638"></a>

## UCustomizableObjectNodeProjectorConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.cpp, строка 152 · function

```
FText UCustomizableObjectNodeProjectorConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Projector_Constant_Tooltip", "Defines a constant projector.It can't move, scale or rotate at runtime. The texture that is projected can still be changed, depending on the configuration of the other inputs of the texture project node that is connected to the projector constant.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–156

```
154 Возвращает LOCTEXT("Projector_Constant_Tooltip", "Defines a constant projector.It can't move, scale or rotate at runtime. The texture that is projected can still be changed, depending on the configuration of the other inputs of the texture project node that is connected to the projector constant.")
```

<a id="sym-522639"></a>

## UCustomizableObjectNodeProjectorConstant::UCustomizableObjectNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 25 · prototype

```
UE_API UCustomizableObjectNodeProjectorConstant::UCustomizableObjectNodeProjectorConstant()
```

[Разбор связанной реализации](symbols-0523.md#sym-522621)

<a id="sym-522640"></a>

## UCustomizableObjectNodeProjectorConstant::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 56 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522622)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522641"></a>

## UCustomizableObjectNodeProjectorConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 59 · prototype

```
UE_API FText UCustomizableObjectNodeProjectorConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522636)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-522642"></a>

## UCustomizableObjectNodeProjectorConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 60 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeProjectorConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522637)

<a id="sym-522643"></a>

## UCustomizableObjectNodeProjectorConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 61 · prototype

```
UE_API FText UCustomizableObjectNodeProjectorConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522638)

<a id="sym-522644"></a>

## UCustomizableObjectNodeProjectorConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 64 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522623)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522645"></a>

## UCustomizableObjectNodeProjectorConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 65 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522624)

<a id="sym-522646"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 69 · prototype

```
UE_API ECustomizableObjectProjectorType UCustomizableObjectNodeProjectorConstant::GetProjectorType() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522625)

<a id="sym-522647"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 71 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorConstant::GetProjectorPosition() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522626)

<a id="sym-522648"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 73 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::SetProjectorPosition(const FVector & Position)
```

[Разбор связанной реализации](symbols-0523.md#sym-522627)

<a id="sym-522649"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 75 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorConstant::GetProjectorDirection() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522628)

<a id="sym-522650"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 77 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::SetProjectorDirection(const FVector & Direction)
```

[Разбор связанной реализации](symbols-0523.md#sym-522629)

<a id="sym-522651"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 79 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorConstant::GetProjectorUp() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522630)

<a id="sym-522652"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 81 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::SetProjectorUp(const FVector & Up)
```

[Разбор связанной реализации](symbols-0523.md#sym-522631)

<a id="sym-522653"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 83 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorConstant::GetProjectorScale() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522632)

<a id="sym-522654"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 85 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::SetProjectorScale(const FVector & Scale)
```

[Разбор связанной реализации](symbols-0523.md#sym-522633)

<a id="sym-522655"></a>

## UCustomizableObjectNodeProjectorConstant::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 87 · prototype

```
UE_API float UCustomizableObjectNodeProjectorConstant::GetProjectorAngle() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522634)

<a id="sym-522656"></a>

## UCustomizableObjectNodeProjectorConstant::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorConstant.h, строка 89 · prototype

```
UE_API void UCustomizableObjectNodeProjectorConstant::SetProjectorAngle(float Angle)
```

[Разбор связанной реализации](symbols-0523.md#sym-522635)

<a id="sym-522657"></a>

## UCustomizableObjectNodeProjectorParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 16 · function

```
void UCustomizableObjectNodeProjectorParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16–32

```
18 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
20 Если (PropertyName == "ProjectionAngle")
22   Записывает в DefaultValue.Angle значение FMath::DegreesToRadians(ProjectionAngle)
24 Иначе
24   Если (PropertyName == "ProjectorBone")
26     Записывает в DefaultValue.Position значение (FVector3f)BoneComboBoxLocation
27     Записывает в DefaultValue.Direction значение (FVector3f)BoneComboBoxForwardDirection
28     Записывает в DefaultValue.Up значение (FVector3f)BoneComboBoxUpDirection
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522658"></a>

## UCustomizableObjectNodeProjectorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 35 · function

```
void UCustomizableObjectNodeProjectorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 35–55

```
37 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
39 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ProjectorNodesDefaultValueFix)
41   Записывает в DefaultValue.ProjectionType значение ProjectionType_DEPRECATED
43 Иначе
43   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SnapToBoneComponentIndexToName)
45     Записывает в ReferenceSkeletonComponent значение FName(FString::FromInt(ReferenceSkeletonIndex_DEPRECATED))
47   Иначе
47     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
49       Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
51         Записывает в Pin->PinName значение TEXT("Projector")
52         Записывает в Pin->PinFriendlyName значение LOCTEXT("Projector_Pin_Category", "Projector")
```

<a id="sym-522659"></a>

## UCustomizableObjectNodeProjectorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 58 · function

```
FName UCustomizableObjectNodeProjectorParameter::GetCategory() const
```

AST · строки 58–61

```
60 Возвращает UEdGraphSchema_CustomizableObject::PC_Projector
```

<a id="sym-522660"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 64 · function

```
ECustomizableObjectProjectorType UCustomizableObjectNodeProjectorParameter::GetProjectorType() const
```

AST · строки 64–67

```
66 Возвращает DefaultValue.ProjectionType
```

<a id="sym-522661"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 70 · function

```
FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultPosition() const
```

AST · строки 70–73

```
72 Возвращает static_cast<FVector>(DefaultValue.Position)
```

<a id="sym-522662"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 76 · function

```
void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultPosition(const FVector & Position)
```

AST · строки 76–79

```
78 Записывает в DefaultValue.Position значение static_cast<FVector3f>(Position)
```

<a id="sym-522663"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 82 · function

```
FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultDirection() const
```

AST · строки 82–85

```
84 Возвращает static_cast<FVector>(DefaultValue.Direction)
```

<a id="sym-522664"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 88 · function

```
void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultDirection(const FVector & Direction)
```

AST · строки 88–91

```
90 Записывает в DefaultValue.Direction значение static_cast<FVector3f>(Direction)
```

<a id="sym-522665"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 94 · function

```
FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultUp() const
```

AST · строки 94–97

```
96 Возвращает static_cast<FVector>(DefaultValue.Up)
```

<a id="sym-522666"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 100 · function

```
void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultUp(const FVector & Up)
```

AST · строки 100–103

```
102 Записывает в DefaultValue.Up значение static_cast<FVector3f>(Up)
```

<a id="sym-522667"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 106 · function

```
FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultScale() const
```

AST · строки 106–109

```
108 Возвращает static_cast<FVector>(DefaultValue.Scale)
```

<a id="sym-522668"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 112 · function

```
void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultScale(const FVector & Scale)
```

AST · строки 112–115

```
114 Записывает в DefaultValue.Scale значение static_cast<FVector3f>(Scale)
```

<a id="sym-522669"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 118 · function

```
float UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultAngle() const
```

AST · строки 118–121

```
120 Возвращает ProjectionAngle
```

<a id="sym-522670"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.cpp, строка 124 · function

```
void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultAngle(float Angle)
```

Выполняет присваивание ProjectionAngle из Angle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в ProjectionAngle значение Angle
```

<a id="sym-522671"></a>

## UCustomizableObjectNodeProjectorParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 50 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522657)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522672"></a>

## UCustomizableObjectNodeProjectorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 53 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522658)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522673"></a>

## UCustomizableObjectNodeProjectorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 56 · prototype

```
UE_API FName UCustomizableObjectNodeProjectorParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522659)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-522674"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 60 · prototype

```
UE_API ECustomizableObjectProjectorType UCustomizableObjectNodeProjectorParameter::GetProjectorType() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522660)

<a id="sym-522675"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 62 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultPosition() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522661)

<a id="sym-522676"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 64 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultPosition(const FVector & Position)
```

[Разбор связанной реализации](symbols-0523.md#sym-522662)

<a id="sym-522677"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 66 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultDirection() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522663)

<a id="sym-522678"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 68 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultDirection(const FVector & Direction)
```

[Разбор связанной реализации](symbols-0523.md#sym-522664)

<a id="sym-522679"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 70 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultUp() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522665)

<a id="sym-522680"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultUp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 72 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultUp(const FVector & Up)
```

[Разбор связанной реализации](symbols-0523.md#sym-522666)

<a id="sym-522681"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 74 · prototype

```
UE_API FVector UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultScale() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522667)

<a id="sym-522682"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 76 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultScale(const FVector & Scale)
```

[Разбор связанной реализации](symbols-0523.md#sym-522668)

<a id="sym-522683"></a>

## UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 78 · prototype

```
UE_API float UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultAngle() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522669)

<a id="sym-522684"></a>

## UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameter.h, строка 80 · prototype

```
UE_API void UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultAngle(float Angle)
```

[Разбор связанной реализации](symbols-0523.md#sym-522670)

<a id="sym-522685"></a>

## FCustomizableObjectNodeProjectorParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeProjectorParameterDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeProjectorParameterDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable( new FCustomizableObjectNodeProjectorParameterDetails )
```

<a id="sym-522686"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 29 · function

```
void FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–126

```
31 Вызывает FCustomizableObjectNodeParameterDetails::CustomizeDetails(DetailBuilder)
34 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { (*CategoryMap.FindChecked(FName("Clipboard"))).SetSortOrder(0); (*CategoryMap.FindChecked(FName("CustomizableObject"))).SetSortOrder(1); (*CategoryMap.FindChecked(FName("ProjectorSnapToBone"))).SetSortOrder(2); (*CategoryMap.FindChecked(FName("UI"))).SetSortOrder(3); })
42 Записывает в NodeConstant значение nullptr
43 Записывает в NodeParameter значение nullptr
45 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
46 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
48   Если (DetailsView->GetSelectedObjects()[0].Get()->IsA(UCustomizableObjectNodeProjectorConstant::StaticClass()))
50     Записывает в NodeConstant значение Cast<UCustomizableObjectNodeProjectorConstant>(DetailsView->GetSelectedObjects()[0].Get())
52   Иначе
52     Если (DetailsView->GetSelectedObjects()[0].Get()->IsA(UCustomizableObjectNodeProjectorParameter::StaticClass()))
54       Записывает в NodeParameter значение Cast<UCustomizableObjectNodeProjectorParameter>(DetailsView->GetSelectedObjects()[0].Get())
59 Объявляет — IDetailCategoryBuilder& BlocksCategory = DetailBuilder.EditCategory( "Clipboard" );
61 Если ((NodeConstant != nullptr) || (NodeParameter != nullptr))
63   Операция — BlocksCategory.AddCustomRow( LOCTEXT("FCustomizableObjectNodeProjectorParameterDetails", "Projector Data") ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew(SButton) .ToolTipText( LOCTEXT( "Copy_Projector", "Copy projector location to clipboard.") ) .OnClicked( this, &FCustomizableObjectNodeProjectorParameterDetails::OnProjectorCopyPressed ) [ SNew(STextBlock) .Text(LOCTEXT("Copy","Copy")) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ToolTipText( LOCTEXT( "Paste_Projector", "Paste projector location from clipboard.") ) .OnClicked( this, &FCustomizableObjectNodeProjectorParameterDetails::OnProjectorPastePressed ) [ SNew(STextBlock) .Text(LOCTEXT("Paste","Paste")) ] ] ]
88 Иначе
90   Операция — BlocksCategory.AddCustomRow( LOCTEXT("Node", "Node") ) [ SNew( STextBlock ) .Text( LOCTEXT( "Node not found", "Node not found" ) ) ]
97 Объявляет — TSharedPtr<IPropertyHandle> ReferenceSkeletonIndexPropertyHandle = DetailBuilder.GetProperty("ReferenceSkeletonComponent");
98 Объявляет — const FSimpleDelegate OnReferenceSkeletonComponentChangedDelegate = FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeProjectorParameterDetails::OnReferenceSkeletonComponentChanged);
100 Вызывает ReferenceSkeletonIndexPropertyHandle->SetOnPropertyValueChanged(OnReferenceSkeletonComponentChangedDelegate)
102 Вызывает CaptureContextData()
103 Вызывает CacheSkeletalMeshBoneNames()
106 Объявляет — TSharedRef<IPropertyHandle> BoneProperty = DetailBuilder.GetProperty("ProjectorBone");
108 Операция — DetailBuilder.EditDefaultProperty(BoneProperty) ->CustomWidget() .Visibility(TAttribute<EVisibility>(this, &FCustomizableObjectNodeProjectorParameterDetails::ShouldBoneDropdownBeVisible)) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("FCustomizableObjectNodeRemoveMeshDetails", "Projector Bone")) .Font(IDetailLayoutBuilder::GetDetailFont()) ].ValueContent() [ SAssignNew(BoneSelectionComboBox, STextComboBox) .OptionsSource(&BoneComboOptions) .InitiallySelectedItem(BoneToSelect) .OnSelectionChanged(this, &FCustomizableObjectNodeProjectorParameterDetails::OnBoneComboBoxSelectionChanged, BoneProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-522687"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails::__anonc661a7c70102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 35 · function

```
FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails::__anonc661a7c70102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 35–40

```
34 Захват лямбды — []
36 Вызывает (*CategoryMap.FindChecked(FName("Clipboard"))).SetSortOrder(0)
37 Вызывает (*CategoryMap.FindChecked(FName("CustomizableObject"))).SetSortOrder(1)
38 Вызывает (*CategoryMap.FindChecked(FName("ProjectorSnapToBone"))).SetSortOrder(2)
39 Вызывает (*CategoryMap.FindChecked(FName("UI"))).SetSortOrder(3)
```

<a id="sym-522688"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnProjectorCopyPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 129 · function

```
FReply FCustomizableObjectNodeProjectorParameterDetails::OnProjectorCopyPressed() const
```

AST · строки 129–147

```
131 Объявляет — FString ExportedText;
133 Если (NodeParameter)
135   Объявляет — UScriptStruct* Struct = NodeParameter->DefaultValue.StaticStruct();
136   Вызывает Struct->ExportText(ExportedText, &NodeParameter->DefaultValue, nullptr, nullptr, (PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited | PPF_IncludeTransient), nullptr)
138 Иначе
138   Если (NodeConstant)
140     Объявляет — UScriptStruct* Struct = NodeConstant->Value.StaticStruct();
141     Вызывает Struct->ExportText(ExportedText, &NodeConstant->Value, nullptr, nullptr, (PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited | PPF_IncludeTransient), nullptr)
144 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
146 Возвращает FReply::Handled()
```

<a id="sym-522689"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnProjectorPastePressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 150 · function

```
FReply FCustomizableObjectNodeProjectorParameterDetails::OnProjectorPastePressed() const
```

AST · строки 150–183

```
152 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteTransform", "Paste Transform"));
154 Объявляет — FString ClipText;
156 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipText)
158 Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = nullptr;
160 Если (NodeParameter)
162   Вызывает NodeParameter->Modify()
164   Объявляет — UScriptStruct* Struct = NodeParameter->DefaultValue.StaticStruct();
165   Вызывает Struct->ImportText(*ClipText, &NodeParameter->DefaultValue, nullptr, 0, GLog, GetPathNameSafe(Struct))
166   Записывает в Editor значение NodeParameter->GetGraphEditor()
168 Иначе
168   Если (NodeConstant)
170     Вызывает NodeConstant->Modify()
172     Объявляет — UScriptStruct* Struct = NodeConstant->Value.StaticStruct();
173     Вызывает Struct->ImportText(*ClipText, &NodeConstant->Value, nullptr, 0, GLog, GetPathNameSafe(Struct))
174     Записывает в Editor значение NodeConstant->GetGraphEditor()
177 Если (Editor.IsValid())
179   Вызывает Editor->UpdateGraphNodeProperties()
182 Возвращает FReply::Handled()
```

<a id="sym-522690"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CaptureContextData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 186 · function

```
void FCustomizableObjectNodeProjectorParameterDetails::CaptureContextData()
```

AST · строки 186–209

```
188 Объявляет — UCustomizableObject* CustomizableObject = nullptr;
189 Объявляет — FName ReferenceComponent;
191 Если (NodeConstant != nullptr)
193   Записывает в CustomizableObject значение Cast<UCustomizableObject>(NodeConstant->GetCustomizableObjectGraph()->GetOuter())
194   Записывает в ProjectorBoneName значение NodeConstant->ProjectorBone
195   Записывает в ReferenceComponent значение NodeConstant->ReferenceSkeletonComponent
197 Иначе
197   Если (NodeParameter != nullptr)
199     Записывает в CustomizableObject значение Cast<UCustomizableObject>(NodeParameter->GetCustomizableObjectGraph()->GetOuter())
200     Записывает в ProjectorBoneName значение NodeParameter->ProjectorBone
201     Записывает в ReferenceComponent значение NodeParameter->ReferenceSkeletonComponent
204 Записывает в SkeletalMesh значение nullptr
205 Если (CustomizableObject)
207   Записывает в SkeletalMesh значение CustomizableObject->GetComponentMeshReferenceSkeletalMesh(ReferenceComponent)
```

<a id="sym-522691"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CacheSkeletalMeshBoneNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 212 · function

```
void FCustomizableObjectNodeProjectorParameterDetails::CacheSkeletalMeshBoneNames()
```

AST · строки 212–238

```
214 Вызывает BoneComboOptions.Empty()
216 Вызывает BoneToSelect.Reset()
217 Если (BoneSelectionComboBox)
220   Вызывает BoneSelectionComboBox->ClearSelection()
223 Если (SkeletalMesh)
225   Цикл — for (int32 i = 0; i < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
227     Объявляет — FName BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(i);
228     Вызывает BoneComboOptions.Add(MakeShareable(new FString(BoneName.ToString())))
230     Если (BoneName == ProjectorBoneName)
232       Записывает в BoneToSelect значение BoneComboOptions.Last()
236   Вызывает BoneComboOptions.Sort(CompareNames)
```

<a id="sym-522692"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnBoneComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 241 · function

```
void FCustomizableObjectNodeProjectorParameterDetails::OnBoneComboBoxSelectionChanged(TSharedPtr<FString> InSelection,ESelectInfo::Type InSelectInfo,TSharedRef<IPropertyHandle> InBoneProperty)
```

AST · строки 241–301

```
243 Цикл — for (int OptionIndex = 0; OptionIndex < BoneComboOptions.Num(); ++OptionIndex)
245   Если (BoneComboOptions[OptionIndex] == InSelection)
247     Объявляет — FVector Location = FVector::ZeroVector;
248     Объявляет — FVector Direction = FVector::ForwardVector;
250     Если (SkeletalMesh)
252       Объявляет — const TArray<FTransform>& BoneArray = SkeletalMesh->GetRefSkeleton().GetRefBonePose();
253       Объявляет — int32 ParentIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(FName(**InSelection));
255       Объявляет — FVector ChildLocation = FVector::ForwardVector;
257       Цикл — for (int32 i = 0; i < SkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
259         Если (SkeletalMesh->GetRefSkeleton().GetParentIndex(i) == ParentIndex)
261           Записывает в ChildLocation значение BoneArray[i].TransformPosition(FVector::ZeroVector)
262           Выходит из ближайшего цикла или switch — break;
266       Цикл с условием — while (ParentIndex >= 0)
268         Записывает в Location значение BoneArray[ParentIndex].TransformPosition(Location)
269         Записывает в ChildLocation значение BoneArray[ParentIndex].TransformPosition(ChildLocation)
270         Записывает в ParentIndex значение SkeletalMesh->GetRefSkeleton().GetParentIndex(ParentIndex)
273       Записывает в Direction значение (ChildLocation - Location).GetSafeNormal()
275       Если ((Location != FVector::ZeroVector) && (Direction != FVector::ZeroVector))
277         Объявляет — FVector UpTemp = (FVector::DotProduct(Direction, FVector(0.0f, 0.0f, 1.0f)) > 0.99f) ? FVector(0.1f, 0.1f, 1.0f).GetSafeNormal() : FVector(0.0f, 0.0f, 1.0f);
278         Объявляет — FVector Right = FVector::CrossProduct(UpTemp, Direction);
279         Объявляет — FVector UpFinal = FVector::CrossProduct(Direction, Right);
281         Если (NodeConstant != nullptr)
283           Записывает в NodeConstant->BoneComboBoxLocation значение Location
284           Записывает в NodeConstant->BoneComboBoxForwardDirection значение Direction
285           Записывает в NodeConstant->BoneComboBoxUpDirection значение UpFinal.GetSafeNormal()
287         Иначе
287           Если (NodeParameter != nullptr)
289             Записывает в NodeParameter->BoneComboBoxLocation значение Location
290             Записывает в NodeParameter->BoneComboBoxForwardDirection значение Direction
291             Записывает в NodeParameter->BoneComboBoxUpDirection значение UpFinal.GetSafeNormal()
296     Вызывает InBoneProperty->SetValue(*BoneComboOptions[OptionIndex].Get())
298     Завершает вызов без значения
```

<a id="sym-522693"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnReferenceSkeletonComponentChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 304 · function

```
void FCustomizableObjectNodeProjectorParameterDetails::OnReferenceSkeletonComponentChanged()
```

AST · строки 304–317

```
306 Если (NodeConstant != nullptr)
308   Записывает в NodeConstant->ProjectorBone значение FName()
310 Иначе
310   Если (NodeParameter != nullptr)
312     Записывает в NodeParameter->ProjectorBone значение FName()
315 Вызывает CaptureContextData()
316 Вызывает CacheSkeletalMeshBoneNames()
```

<a id="sym-522694"></a>

## FCustomizableObjectNodeProjectorParameterDetails::ShouldBoneDropdownBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.cpp, строка 320 · function

```
EVisibility FCustomizableObjectNodeProjectorParameterDetails::ShouldBoneDropdownBeVisible() const
```

AST · строки 320–328

```
322 Если (BoneComboOptions.Num() > 0)
324   Возвращает EVisibility::Visible
327 Возвращает EVisibility::Collapsed
```

<a id="sym-522695"></a>

## FCustomizableObjectNodeProjectorParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 20 · prototype

```
TSharedRef<class IDetailCustomization> FCustomizableObjectNodeProjectorParameterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522685)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522696"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 23 · prototype

```
void FCustomizableObjectNodeProjectorParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522686)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522697"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnProjectorCopyPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 38 · prototype

```
FReply FCustomizableObjectNodeProjectorParameterDetails::OnProjectorCopyPressed() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522688)

<a id="sym-522698"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnProjectorPastePressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 39 · prototype

```
FReply FCustomizableObjectNodeProjectorParameterDetails::OnProjectorPastePressed() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522689)

<a id="sym-522699"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CaptureContextData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 44 · prototype

```
void FCustomizableObjectNodeProjectorParameterDetails::CaptureContextData()
```

[Разбор связанной реализации](symbols-0523.md#sym-522690)

Комментарий исходника

```
Cache the Skeletal Mesh of the component being pointed at and the Projector Parameter name of the node whose descriptor this class edits
```

<a id="sym-522700"></a>

## FCustomizableObjectNodeProjectorParameterDetails::CacheSkeletalMeshBoneNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 47 · prototype

```
void FCustomizableObjectNodeProjectorParameterDetails::CacheSkeletalMeshBoneNames()
```

[Разбор связанной реализации](symbols-0523.md#sym-522691)

Комментарий исходника

```
Cache the names of the bones present in the cached Skeletal Mesh
```

<a id="sym-522701"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnBoneComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 49 · prototype

```
void FCustomizableObjectNodeProjectorParameterDetails::OnBoneComboBoxSelectionChanged(TSharedPtr<FString> InSelection,ESelectInfo::Type InSelectInfo,TSharedRef<IPropertyHandle> InBoneProperty)
```

[Разбор связанной реализации](symbols-0523.md#sym-522692)

<a id="sym-522702"></a>

## FCustomizableObjectNodeProjectorParameterDetails::OnReferenceSkeletonComponentChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 50 · prototype

```
void FCustomizableObjectNodeProjectorParameterDetails::OnReferenceSkeletonComponentChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522693)

<a id="sym-522703"></a>

## FCustomizableObjectNodeProjectorParameterDetails::ShouldBoneDropdownBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeProjectorParameterDetails.h, строка 51 · prototype

```
EVisibility FCustomizableObjectNodeProjectorParameterDetails::ShouldBoneDropdownBeVisible() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522694)

<a id="sym-522704"></a>

## UCustomizableObjectNodeReroute::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 16 · function

```
void UCustomizableObjectNodeReroute::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 16–20

```
18 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Wildcard, TEXT("InputPin"))
19 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Wildcard, TEXT("OutputPin"))
```

<a id="sym-522705"></a>

## UCustomizableObjectNodeReroute::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 23 · function

```
void UCustomizableObjectNodeReroute::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

AST · строки 23–27

```
25 Вызывает Super::ReconstructNode(RemapPinsMode)
26 Вызывает PropagatePinType()
```

<a id="sym-522706"></a>

## UCustomizableObjectNodeReroute::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 30 · function

```
bool UCustomizableObjectNodeReroute::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-522707"></a>

## UCustomizableObjectNodeReroute::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 36 · function

```
FText UCustomizableObjectNodeReroute::GetTooltipText() const
```

AST · строки 36–39

```
38 Возвращает LOCTEXT("KnotTooltip", "Reroute Node (reroutes wires)")
```

<a id="sym-522708"></a>

## UCustomizableObjectNodeReroute::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 42 · function

```
FText UCustomizableObjectNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 42–56

```
44 Если (TitleType == ENodeTitleType::EditableTitle)
46   Возвращает FText::FromString(NodeComment)
48 Иначе
48   Если (TitleType == ENodeTitleType::MenuTitle)
50     Возвращает LOCTEXT("KnotListTitle", "Add Reroute...")
52   Иначе
54     Возвращает LOCTEXT("KnotTitle", "Reroute")
```

<a id="sym-522709"></a>

## UCustomizableObjectNodeReroute::ShouldOverridePinNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 59 · function

```
bool UCustomizableObjectNodeReroute::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-522710"></a>

## UCustomizableObjectNodeReroute::GetPinNameOverride

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 65 · function

```
FText UCustomizableObjectNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FText::GetEmpty()
```

<a id="sym-522711"></a>

## UCustomizableObjectNodeReroute::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 71 · function

```
void UCustomizableObjectNodeReroute::OnRenameNode(const FString & NewName)
```

Выполняет присваивание NodeComment из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в NodeComment значение NewName
```

<a id="sym-522712"></a>

## UCustomizableObjectNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 77 · function

```
bool UCustomizableObjectNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 77–82

```
79 Записывает в OutInputPinIndex значение 0
80 Записывает в OutOutputPinIndex значение 1
81 Возвращает true
```

<a id="sym-522713"></a>

## UCustomizableObjectNodeReroute::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 85 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeReroute::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SCustomizableObjectNodeReroute, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает SNew(SCustomizableObjectNodeReroute, this)
```

<a id="sym-522714"></a>

## UCustomizableObjectNodeReroute::NodeConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 91 · function

```
void UCustomizableObjectNodeReroute::NodeConnectionListChanged()
```

AST · строки 91–96

```
93 Вызывает Super::NodeConnectionListChanged()
95 Вызывает PropagatePinType()
```

<a id="sym-522715"></a>

## UCustomizableObjectNodeReroute::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 99 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeReroute::CreateRemapPinsDefault() const
```

AST · строки 99–102

```
101 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByPosition>()
```

<a id="sym-522716"></a>

## UCustomizableObjectNodeReroute::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 105 · function

```
void UCustomizableObjectNodeReroute::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 105–122

```
107 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
109 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixedNoPinsInRerouteNodes)
112   Если (Pins.IsEmpty())
116     Объявляет — UEdGraphPin* MyInputPin = CreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Wildcard, TEXT("InputPin"));
117     Записывает в MyInputPin->bDefaultValueIsIgnored значение true
119     Вызывает CreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Wildcard, TEXT("OutputPin"))
```

<a id="sym-522717"></a>

## UCustomizableObjectNodeReroute::GetInputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 125 · function

```
UEdGraphPin * UCustomizableObjectNodeReroute::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 125–128

```
127 Возвращает Pins[0]
```

<a id="sym-522718"></a>

## UCustomizableObjectNodeReroute::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 131 · function

```
UEdGraphPin * UCustomizableObjectNodeReroute::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 131–134

```
133 Возвращает Pins[1]
```

<a id="sym-522719"></a>

## UCustomizableObjectNodeReroute::PropagatePinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 137 · function

```
void UCustomizableObjectNodeReroute::PropagatePinType()
```

AST · строки 137–182

```
139 Объявляет — UEdGraphPin* MyInputPin = GetInputPin();
140 Объявляет — UEdGraphPin* MyOutputPin = GetOutputPin();
142 Перебор — for (const UEdGraphPin* Inputs : MyInputPin->LinkedTo)
144   Если (Inputs->PinType.PinCategory != UEdGraphSchema_CustomizableObject::PC_Wildcard)
146     Вызывает PropagatePinTypeFromDirection(true)
147     Завершает вызов без значения
151 Перебор — for (const UEdGraphPin* Outputs : MyOutputPin->LinkedTo)
153   Если (Outputs->PinType.PinCategory != UEdGraphSchema_CustomizableObject::PC_Wildcard)
155     Вызывает PropagatePinTypeFromDirection(false)
156     Завершает вызов без значения
161 Если (MyInputPin->LinkedTo.Num() > 0)
164   Вызывает PropagatePinTypeFromDirection(true)
166 Иначе
166   Если (MyOutputPin->LinkedTo.Num() > 0)
169     Вызывает PropagatePinTypeFromDirection(false)
171   Иначе
174     Вызывает MyInputPin->BreakAllPinLinks()
175     Вызывает MyInputPin->PinType.ResetToDefaults()
176     Записывает в MyInputPin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Wildcard
178     Вызывает MyOutputPin->BreakAllPinLinks()
179     Вызывает MyOutputPin->PinType.ResetToDefaults()
180     Записывает в MyOutputPin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Wildcard
```

<a id="sym-522720"></a>

## UCustomizableObjectNodeReroute::PropagatePinTypeFromDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.cpp, строка 185 · function

```
void UCustomizableObjectNodeReroute::PropagatePinTypeFromDirection(bool bFromInput)
```

AST · строки 185–236

```
187 Если (bRecursionGuard)
189   Завершает вызов без значения
194 Объявляет — UEdGraphPin* MySourcePin = bFromInput ? GetInputPin() : GetOutputPin();
195 Объявляет — UEdGraphPin* MyDestinationPin = bFromInput ? GetOutputPin() : GetInputPin();
197 Объявляет — TGuardValue<bool> RecursionGuard(bRecursionGuard, true);
201 Перебор — for (const UEdGraphPin* InPin : MySourcePin->LinkedTo)
203   Если (InPin)
205     Если (UCustomizableObjectNodeReroute * KnotNode = Cast<UCustomizableObjectNodeReroute>(InPin->GetOwningNode()))
207       Вызывает KnotNode->PropagatePinTypeFromDirection(bFromInput)
212 Если (const UEdGraphPin* TypeSource = MySourcePin->LinkedTo.Num() ? MySourcePin->LinkedTo[0] : nullptr)
214   Записывает в MySourcePin->PinType значение TypeSource->PinType
215   Записывает в MySourcePin->PinType.ContainerType значение EPinContainerType::None
217   Записывает в MyDestinationPin->PinType значение TypeSource->PinType
218   Записывает в MyDestinationPin->PinType.ContainerType значение EPinContainerType::None
220   Перебор — for (const UEdGraphPin* LinkPin : MyDestinationPin->LinkedTo)
224     Если (LinkPin)
226       Объявляет — UEdGraphNode* OwningNode = LinkPin->GetOwningNode();
229       Если (UCustomizableObjectNodeReroute* KnotNode = Cast<UCustomizableObjectNodeReroute>(OwningNode))
231         Вызывает KnotNode->PropagatePinTypeFromDirection(bFromInput)
```

<a id="sym-522721"></a>

## UCustomizableObjectNodeReroute::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 18 · prototype

```
FText UCustomizableObjectNodeReroute::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522707)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-522722"></a>

## UCustomizableObjectNodeReroute::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 19 · prototype

```
FText UCustomizableObjectNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522708)

<a id="sym-522723"></a>

## UCustomizableObjectNodeReroute::ShouldOverridePinNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 20 · prototype

```
bool UCustomizableObjectNodeReroute::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522709)

<a id="sym-522724"></a>

## UCustomizableObjectNodeReroute::GetPinNameOverride

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 21 · prototype

```
FText UCustomizableObjectNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522710)

<a id="sym-522725"></a>

## UCustomizableObjectNodeReroute::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 22 · prototype

```
void UCustomizableObjectNodeReroute::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0523.md#sym-522711)

<a id="sym-522726"></a>

## UCustomizableObjectNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 23 · prototype

```
bool UCustomizableObjectNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522712)

<a id="sym-522727"></a>

## UCustomizableObjectNodeReroute::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 24 · prototype

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeReroute::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0523.md#sym-522713)

<a id="sym-522728"></a>

## UCustomizableObjectNodeReroute::NodeConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 25 · prototype

```
void UCustomizableObjectNodeReroute::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0523.md#sym-522714)

<a id="sym-522729"></a>

## UCustomizableObjectNodeReroute::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 26 · prototype

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeReroute::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522715)

<a id="sym-522730"></a>

## UCustomizableObjectNodeReroute::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 27 · prototype

```
void UCustomizableObjectNodeReroute::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522716)

<a id="sym-522731"></a>

## UCustomizableObjectNodeReroute::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 30 · prototype

```
void UCustomizableObjectNodeReroute::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522704)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522732"></a>

## UCustomizableObjectNodeReroute::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 31 · prototype

```
void UCustomizableObjectNodeReroute::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

[Разбор связанной реализации](symbols-0523.md#sym-522705)

<a id="sym-522733"></a>

## UCustomizableObjectNodeReroute::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 32 · prototype

```
bool UCustomizableObjectNodeReroute::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522706)

<a id="sym-522734"></a>

## UCustomizableObjectNodeReroute::GetInputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 35 · prototype

```
UEdGraphPin * UCustomizableObjectNodeReroute::GetInputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522717)

Комментарий исходника

```
Own interface
```

<a id="sym-522735"></a>

## UCustomizableObjectNodeReroute::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 37 · prototype

```
UEdGraphPin * UCustomizableObjectNodeReroute::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522718)

<a id="sym-522736"></a>

## UCustomizableObjectNodeReroute::PropagatePinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 41 · prototype

```
void UCustomizableObjectNodeReroute::PropagatePinType()
```

[Разбор связанной реализации](symbols-0523.md#sym-522719)

Комментарий исходника

```
Code based on UK2Node_Knot::PropagatePinType.
```

<a id="sym-522737"></a>

## UCustomizableObjectNodeReroute::PropagatePinTypeFromDirection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeReroute.h, строка 44 · prototype

```
void UCustomizableObjectNodeReroute::PropagatePinTypeFromDirection(bool bFromInput)
```

[Разбор связанной реализации](symbols-0523.md#sym-522720)

Комментарий исходника

```
Code based on UK2Node_Knot::PropagatePinTypeFromDirection.
```

<a id="sym-522738"></a>

## UCustomizableObjectNodeSkeletalMesh::LoadObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 34 · function

```
void UCustomizableObjectNodeSkeletalMesh::LoadObjects()
```

AST · строки 34–48

```
36 Если (USkeletalMesh* LoadedMesh = UE::Mutable::Private::LoadObject(SkeletalMesh))
38   Вызывает ConditionalPostLoadReference(*LoadedMesh)
40   Перебор — for (const FSkeletalMaterial& SkeletalMaterial : LoadedMesh->GetMaterials())
42     Если (UMaterialInterface* Material = SkeletalMaterial.MaterialInterface)
44       Вызывает ConditionalPostLoadReference(*Material)
```

<a id="sym-522739"></a>

## UCustomizableObjectNodeSkeletalMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 51 · function

```
void UCustomizableObjectNodeSkeletalMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 51–60

```
53 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
55 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
56 Если (PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("SkeletalMesh"))
58   Вызывает ReconstructNode()
```

<a id="sym-522740"></a>

## UCustomizableObjectNodeSkeletalMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 63 · function

```
void UCustomizableObjectNodeSkeletalMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST с фрагментами · строки 63–152

```
66 Если (UCustomizableObjectNodeRemapPinsByNameDefaultPin* RemapPinsCustom = Cast<UCustomizableObjectNodeRemapPinsByNameDefaultPin>(RemapPins))
68   Записывает в RemapPinsCustom->DefaultPin значение DefaultPin.Get()
71 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
74 Объявляет — USkeletalMesh* LoadedMesh = UE::Mutable::Private::LoadObject(SkeletalMesh);
76 Если (!LoadedMesh)
78   Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(this);
79   Вызывает PinData->Init(-1, -1, -1)
81   Записывает в DefaultPin значение CustomCreatePin(EGPD_Output, Schema->PC_Mesh, TEXT("Mesh"), LOCTEXT("Mesh", "Mesh"), PinData)
82   Завершает вызов без значения
84 Иначе
86   Записывает в DefaultPin значение {}
89 Если (const FSkeletalMeshModel* ImportedModel = LoadedMesh->GetImportedModel())
91   Объявляет — const int32 NumLODs = LoadedMesh->GetLODNum();
92   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
94     Объявляет — const int32 NumSections = ImportedModel->LODModels[LODIndex].Sections.Num();
95     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
98       Если (ImportedModel->LODModels[LODIndex].Sections[SectionIndex].bDisabled)
100         Переходит к следующей итерации — continue;
103       Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterfaceFor(LODIndex, SectionIndex);
105       Объявляет — FString Section = FString::Printf(TEXT("Section %i"), SectionIndex);
106       Если (MaterialInterface)
108         Вызывает Section.Append(FString::Printf(TEXT(" : %s"), *MaterialInterface->GetName()))
113       Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(this);
114       Вызывает PinData->Init(LODIndex, SectionIndex, ImportedModel->LODModels[LODIndex].NumTexCoords)
116       Объявляет — const FString MeshPinName = FString::Printf(TEXT("LOD %i - Section %i - Mesh"), LODIndex, SectionIndex);
118       Объявляет — FText FriendlyName = FText::FromString(FString::Printf(TEXT("LOD %i - %s"), LODIndex, *Section));
119       Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Mesh, FName(*MeshPinName), FriendlyName, PinData)
124       Если (MaterialInterface)
126         Объявляет — const UMaterial* Material = MaterialInterface->GetMaterial();
128         Объявляет — TArray<FMaterialParameterInfo> ImageInfos;
129         Объявляет — TArray<FGuid> ImageIds;
130         Вызывает Material->GetAllTextureParameterInfo(ImageInfos, ImageIds)
132         Вызывает check(ImageInfos.Num() == ImageIds.Num())
133         Цикл — for (int32 Index = 0; Index < ImageInfos.Num(); ++Index)
135           Объявляет — FGuid& ImageId = ImageIds[Index];
137           Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataImage* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataImage>(this);
138           Вызывает PinData->Init(LODIndex, SectionIndex, ImageId)
140           Объявляет — const FMaterialParameterInfo& ImageInfo = ImageInfos[Index];
141           Объявляет — const FString ImageNameStr = *ImageInfo.Name.ToString();
142           Объявляет — const FString TexturePinName = FString::Printf(TEXT("LOD %i - Section %i - Texture Parameter %s"), LODIndex, SectionIndex, *ImageNameStr);
144           Объявляет — FText FriendlyName = FText::FromString(FString::Printf(TEXT("LOD %i - %s - %s"), LODIndex, *Section, *ImageNameStr));
145           Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Output, Schema->PC_Texture, FName(*TexturePinName), FriendlyName, PinData);
146           Записывает в Pin->bHidden значение true
```

<a id="sym-522741"></a>

## UCustomizableObjectNodeSkeletalMesh::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 155 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeSkeletalMesh::CreateRemapPinsDefault() const
```

AST · строки 155–158

```
157 Возвращает NewObject<UCustomizableObjectNodeSkeletalMeshRemapPinsBySection>()
```

<a id="sym-522742"></a>

## UCustomizableObjectNodeSkeletalMesh::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 161 · function

```
bool UCustomizableObjectNodeSkeletalMesh::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-522743"></a>

## UCustomizableObjectNodeSkeletalMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 167 · function

```
FText UCustomizableObjectNodeSkeletalMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 167–180

```
169 Если (!SkeletalMesh.IsNull())
171   Объявляет — FFormatNamedArguments Args;
172   Вызывает Args.Add(TEXT("MeshName"), FText::FromString(SkeletalMesh.GetAssetName()))
174   Возвращает FText::Format(LOCTEXT("SkeletalMesh_Title", "{MeshName}\nSkeletal Mesh"), Args)
176 Иначе
178   Возвращает LOCTEXT("Skeletal_Mesh", "Skeletal Mesh")
```

<a id="sym-522744"></a>

## UCustomizableObjectNodeSkeletalMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 183 · function

```
FLinearColor UCustomizableObjectNodeSkeletalMesh::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-522745"></a>

## UCustomizableObjectNodeSkeletalMesh::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 189 · function

```
UTexture2D * UCustomizableObjectNodeSkeletalMesh::FindTextureForPin(const UEdGraphPin * Pin) const
```

AST с фрагментами · строки 189–221

```
191 Если (!Pin)
193   Возвращает nullptr
196 Если (const UCustomizableObjectNodeSkeletalMeshPinDataImage* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataImage>(GetPinData(*Pin)))
198   Если (const UMaterialInterface* MaterialInterface = GetMaterialInterfaceFor(PinData->GetLODIndex(), PinData->GetSectionIndex()))
200     Объявляет — const UMaterialInterface* Material = GetMaterialFor(Pin);
202     Объявляет — TArray<FGuid> ParameterIds;
203     Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
204     Вызывает Material->GetAllParameterInfoOfType(EMaterialParameterType::Texture, ParameterInfo, ParameterIds)
206     Вызывает check(ParameterIds.Num() == ParameterInfo.Num())
207     Цикл — for (int32 Index = 0; Index < ParameterIds.Num(); ++Index)
209       Если (ParameterIds[Index] == PinData->GetTextureParameterId())
211         Объявляет — UTexture* Texture = nullptr;
212         Вызывает MaterialInterface->GetTextureParameterValue(ParameterInfo[Index].Name, Texture)
214         Возвращает Cast<UTexture2D>(Texture)
220 Возвращает nullptr
```

<a id="sym-522746"></a>

## UCustomizableObjectNodeSkeletalMesh::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 224 · function

```
TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeSkeletalMesh::GetLayouts(const UEdGraphPin & MeshPin) const
```

AST · строки 224–230

```
226 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(MeshPin));
227 Вызывает check(MeshPinData)
229 Возвращает MeshPinData->Layouts
```

<a id="sym-522747"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 233 · function

```
TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeSkeletalMesh::GetMesh() const
```

AST · строки 233–236

```
235 Возвращает SkeletalMesh
```

<a id="sym-522748"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 239 · function

```
UEdGraphPin * UCustomizableObjectNodeSkeletalMesh::GetMeshPin(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 239–254

```
241 Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
243   Если (const UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(*Pin)))
245     Если (PinData->GetLODIndex() == LODIndex && PinData->GetSectionIndex() == SectionIndex)
248       Возвращает Pin
253 Возвращает nullptr
```

<a id="sym-522749"></a>

## UCustomizableObjectNodeSkeletalMesh::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 257 · function

```
void UCustomizableObjectNodeSkeletalMesh::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

AST · строки 257–269

```
259 Если (const UCustomizableObjectNodeSkeletalMeshPinDataSection* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataSection>(GetPinData(Pin)))
261   Записывает в OutLODIndex значение PinData->GetLODIndex()
262   Записывает в OutSectionIndex значение PinData->GetSectionIndex()
264 Иначе
266   Записывает в OutLODIndex значение -1
267   Записывает в OutSectionIndex значение -1
```

<a id="sym-522750"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 272 · function

```
UMaterialInterface * UCustomizableObjectNodeSkeletalMesh::GetMaterialFor(const UEdGraphPin * Pin) const
```

AST · строки 272–280

```
274 Если (FSkeletalMaterial* SkeletalMaterial = GetSkeletalMaterialFor(*Pin))
276   Возвращает SkeletalMaterial->MaterialInterface
279 Возвращает nullptr
```

<a id="sym-522751"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 283 · function

```
FSkeletalMaterial * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor(const UEdGraphPin & Pin) const
```

AST · строки 283–290

```
285 Объявляет — int32 LODIndex;
286 Объявляет — int32 SectionIndex;
287 Вызывает GetPinSection(Pin, LODIndex, SectionIndex)
289 Возвращает GetSkeletalMaterialFor(LODIndex, SectionIndex)
```

<a id="sym-522752"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 293 · function

```
int32 UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor(const UEdGraphPin & Pin) const
```

AST · строки 293–300

```
295 Объявляет — int32 LODIndex;
296 Объявляет — int32 SectionIndex;
297 Вызывает GetPinSection(Pin, LODIndex, SectionIndex)
299 Возвращает GetSkeletalMaterialIndexFor(LODIndex, SectionIndex)
```

<a id="sym-522753"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 302 · function

```
const FSkelMeshSection * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor(const UEdGraphPin & Pin) const
```

AST · строки 302–309

```
304 Объявляет — int32 LODIndex;
305 Объявляет — int32 SectionIndex;
306 Вызывает GetPinSection(Pin, LODIndex, SectionIndex)
308 Возвращает GetSkeletalMeshSectionFor(LODIndex, SectionIndex)
```

<a id="sym-522754"></a>

## UCustomizableObjectNodeSkeletalMesh::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 311 · function

```
bool UCustomizableObjectNodeSkeletalMesh::IsPinRelevant(const UEdGraphPin * Pin) const
```

AST · строки 311–321

```
313 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
315 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
317   Возвращает Pin->PinType.PinCategory == Schema->PC_Mesh
320 Возвращает false
```

<a id="sym-522755"></a>

## UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 324 · function

```
bool UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 324–403

```
326 Объявляет — const bool bOutdated = [&]() { if (!SkeletalMesh) // TODO UE-312665: SkeletalMesh->IsNull(); { return false; } const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel(); if (!ImportedModel) { return false; } for (const UEdGraphPin* Pin : GetAllNonOrphanPins()) { auto Connected = [](const UEdGraphPin& Pin) { return Pin.Direction == EGPD_Input ? FollowInputPin(Pin) != nullptr : !FollowOutputPinArray(Pin).IsEmpty(); }; auto OutdatedSectionPinData = [&](const UCustomizableObjectNodeSkeletalMeshPinDataSection& PinData) -> bool { return !ImportedModel->LODModels.IsValidIndex(PinData.GetLODIndex()) || !ImportedModel->LODModels[PinData.GetLODIndex()].Sections.IsValidIndex(PinData.GetSectionIndex()) || ImportedModel->LODModels[PinData.GetLODIndex()].Sections[PinData.GetSectionIndex()].bDisabled; }; if (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* LayoutPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(GetPinData(*Pin))) { if (Connected(*Pin) && (OutdatedSectionPinData(*LayoutPinData) || LayoutPinData->GetUVIndex() < 0 || LayoutPinData->GetUVIndex() >= static_cast<int32>(ImportedModel->LODModels[LayoutPinData->GetLODIndex()].NumTexCoords))) { return true; } } else if (const UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(*Pin))) { if (Connected(*Pin) && OutdatedSectionPinData(*MeshPinData)) { return true; } } else if (const UCustomizableObjectNodeSkeletalMeshPinDataImage* ImagePinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataImage>(GetPinData(*Pin))) { const UMaterialInterface* MaterialInterface = GetMaterialInterfaceFor(ImagePinData->GetLODIndex(), ImagePinData->GetSectionIndex()); if (!MaterialInterface) // If we had an Image pin for sure we had a MaterialInstance. { return true; } TArray<FGuid> ParameterIds; TArray<FMaterialParameterInfo> ParameterInfo; MaterialInterface->GetAllParameterInfoOfType(EMaterialParameterType::Texture, ParameterInfo, ParameterIds); UTexture* Texture = nullptr; if (Connected(*Pin) && (OutdatedSectionPinData(*ImagePinData) || !ParameterIds.Contains(ImagePinData->GetTextureParameterId()))) // Check that the Texture Parameter still exists. { return true; } } } return false; }();
396 Если (!bOutdated && bHasCompilerMessage)
398   Вызывает RemoveWarnings()
399   Вызывает GetGraph()->NotifyGraphChanged()
402 Возвращает bOutdated
```

<a id="sym-522756"></a>

## UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 327 · function

```
UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102()
```

Лямбда AST · строки 327–393

```
326 Захват лямбды — [&]
328 Если (!SkeletalMesh)
330   Возвращает false
333 Объявляет — const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
334 Если (!ImportedModel)
336   Возвращает false
339 Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
341   Объявляет — auto Connected = [](const UEdGraphPin& Pin) { return Pin.Direction == EGPD_Input ? FollowInputPin(Pin) != nullptr : !FollowOutputPinArray(Pin).IsEmpty(); };
346   Объявляет — auto OutdatedSectionPinData = [&](const UCustomizableObjectNodeSkeletalMeshPinDataSection& PinData) -> bool { return !ImportedModel->LODModels.IsValidIndex(PinData.GetLODIndex()) || !ImportedModel->LODModels[PinData.GetLODIndex()].Sections.IsValidIndex(PinData.GetSectionIndex()) || ImportedModel->LODModels[PinData.GetLODIndex()].Sections[PinData.GetSectionIndex()].bDisabled; };
353   Если (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* LayoutPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(GetPinData(*Pin)))
355     Если (Connected(*Pin) && (OutdatedSectionPinData(*LayoutPinData) || LayoutPinData->GetUVIndex() < 0 || LayoutPinData->GetUVIndex() >= static_cast<int32>(ImportedModel->LODModels[LayoutPinData->GetLODIndex()].NumTexCoords)))
359       Возвращает true
362   Иначе
362     Если (const UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(*Pin)))
364       Если (Connected(*Pin) && OutdatedSectionPinData(*MeshPinData))
367         Возвращает true
370     Иначе
370       Если (const UCustomizableObjectNodeSkeletalMeshPinDataImage* ImagePinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataImage>(GetPinData(*Pin)))
372         Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterfaceFor(ImagePinData->GetLODIndex(), ImagePinData->GetSectionIndex());
373         Если (!MaterialInterface)
375           Возвращает true
378         Объявляет — TArray<FGuid> ParameterIds;
379         Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
380         Вызывает MaterialInterface->GetAllParameterInfoOfType(EMaterialParameterType::Texture, ParameterInfo, ParameterIds)
382         Объявляет — UTexture* Texture = nullptr;
383         Если (Connected(*Pin) && (OutdatedSectionPinData(*ImagePinData) || !ParameterIds.Contains(ImagePinData->GetTextureParameterId())))
387           Возвращает true
392 Возвращает false
```

<a id="sym-522757"></a>

## UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102::__anon0a5c10aa0202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 342 · function

```
UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102::__anon0a5c10aa0202(const UEdGraphPin& Pin)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — []
343 Возвращает Pin.Direction == EGPD_Input ? FollowInputPin(Pin) != nullptr : !FollowOutputPinArray(Pin).IsEmpty()
```

<a id="sym-522758"></a>

## UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102::__anon0a5c10aa0302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 347 · function

```
bool UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh::__anon0a5c10aa0102::__anon0a5c10aa0302(const UCustomizableObjectNodeSkeletalMeshPinDataSection& PinData)
```

Лямбда AST · строки 347–351

```
346 Захват лямбды — [&]
348 Возвращает !ImportedModel->LODModels.IsValidIndex(PinData.GetLODIndex()) || !ImportedModel->LODModels[PinData.GetLODIndex()].Sections.IsValidIndex(PinData.GetSectionIndex()) || ImportedModel->LODModels[PinData.GetLODIndex()].Sections[PinData.GetSectionIndex()].bDisabled
```

<a id="sym-522759"></a>

## UCustomizableObjectNodeSkeletalMesh::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 406 · function

```
FString UCustomizableObjectNodeSkeletalMesh::GetRefreshMessage() const
```

AST · строки 406–409

```
408 Возвращает "Node data outdated. Please refresh node."
```

<a id="sym-522760"></a>

## UCustomizableObjectNodeSkeletalMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 412 · function

```
FText UCustomizableObjectNodeSkeletalMesh::GetTooltipText() const
```

AST · строки 412–415

```
414 Возвращает LOCTEXT("Skeletal_Mesh_Tooltip", "Get access to the sections (also known as material slots) of a skeletal mesh and to each of the sections texture parameters.")
```

<a id="sym-522761"></a>

## UCustomizableObjectNodeSkeletalMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 418 · function

```
void UCustomizableObjectNodeSkeletalMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 418–687

```
420 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
422 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PostLoadToCustomVersion)
424   Вызывает LoadObjects()
426   Перебор — for (FCustomizableObjectNodeSkeletalMeshLOD& LOD : LODs_DEPRECATED)
428     Перебор — for(FCustomizableObjectNodeSkeletalMeshMaterial& Material : LOD.Materials)
430       Если (Material.MeshPin_DEPRECATED && !Material.MeshPinRef.Get())
432         Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(Material.MeshPin_DEPRECATED);
433         Вызывает Material.MeshPinRef.SetPin(AuxPin)
436       Если (!Material.LayoutPinsRef.Num())
438         Если (Material.LayoutPins_DEPRECATED.Num())
440           Перебор — for (UEdGraphPin_Deprecated* LayoutPin : Material.LayoutPins_DEPRECATED)
442             Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(LayoutPin);
443             Объявляет — FEdGraphPinReference AuxEdGraphPinReference(AuxPin);
444             Вызывает Material.LayoutPinsRef.Add(AuxEdGraphPinReference)
447         Иначе
449           Объявляет — FString MaterialLayoutName = Material.Name + " Layout";
450           Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
452             Если (Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Input && (MaterialLayoutName == Helper_GetPinName(Pin) || MaterialLayoutName == Pin->PinFriendlyName.ToString()))
457               Объявляет — FEdGraphPinReference AuxEdGraphPinReference(Pin);
458               Вызывает Material.LayoutPinsRef.Add(AuxEdGraphPinReference)
459               Выходит из ближайшего цикла или switch — break;
465       Если (!Material.ImagePinsRef.Num())
467         Перебор — for (UEdGraphPin_Deprecated* ImagePin : Material.ImagePins_DEPRECATED)
469           Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(ImagePin);
470           Объявляет — FEdGraphPinReference AuxEdGraphPinReference(AuxPin);
471           Вызывает Material.ImagePinsRef.Add(AuxEdGraphPinReference)
478 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ConvertAnimationSlotToFName)
480   Если (AnimBlueprintSlotName.IsNone() && AnimBlueprintSlot_DEPRECATED != -1)
482     Записывает в AnimBlueprintSlotName значение FName(FString::FromInt(AnimBlueprintSlot_DEPRECATED))
483     Записывает в AnimBlueprintSlot_DEPRECATED значение -1
487 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeSkeletalMesh)
489   Вызывает LoadObjects()
491   Цикл — for (int32 LODIndex = 0; LODIndex < LODs_DEPRECATED.Num(); ++LODIndex)
493     Объявляет — const FCustomizableObjectNodeSkeletalMeshLOD& LOD = LODs_DEPRECATED[LODIndex];
495     Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Materials.Num(); ++SectionIndex)
497       Объявляет — const FCustomizableObjectNodeSkeletalMeshMaterial& Section = LOD.Materials[SectionIndex];
500       Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(this);
501       Вызывает PinData->Init(LODIndex, SectionIndex, -1)
503       Вызывает AddPinData(*Section.MeshPinRef.Get(), *PinData)
506       Если (SkeletalMesh)
508         Если (const FSkeletalMaterial* SkeletalMaterial = GetSkeletalMaterialFor(LODIndex, SectionIndex))
510           Если (SkeletalMaterial && SkeletalMaterial->MaterialInterface)
512             Объявляет — TArray<FGuid> ParameterIds;
513             Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
514             Вызывает SkeletalMaterial->MaterialInterface->GetAllParameterInfoOfType(EMaterialParameterType::Texture, ParameterInfo, ParameterIds)
515             Вызывает check(ParameterIds.Num() == ParameterInfo.Num())
517             Цикл — for (int32 ImageIndex = 0; ImageIndex < Section.ImagePinsRef.Num(); ++ImageIndex)
519               Объявляет — const UEdGraphPin* ImagePin = Section.ImagePinsRef[ImageIndex].Get();
521               Объявляет — FGuid TextureParameterId;
523               Цикл — for (int32 Index = 0; Index < ParameterIds.Num(); ++Index)
525                 Если (ParameterInfo[Index].Name == ImagePin->PinFriendlyName.ToString())
527                   Записывает в TextureParameterId значение ParameterIds[Index]
528                   Выходит из ближайшего цикла или switch — break;
532               Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataImage* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataImage>(this);
533               Вызывает PinData->Init(LODIndex, SectionIndex, TextureParameterId)
535               Вызывает AddPinData(*ImagePin, *PinData)
541       Цикл — for (int32 LayoutIndex = 0; LayoutIndex < Section.LayoutPinsRef.Num(); ++LayoutIndex)
543         Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataLayout* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(this);
544         Вызывает PinData->Init(LODIndex, SectionIndex, LayoutIndex)
546         Вызывает AddPinData(*Section.LayoutPinsRef[LayoutIndex].Get(), *PinData)
551   Вызывает ReconstructNode()
554 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeSkeletalMeshPinDataOuter)
556   Вызывает LoadObjects()
558   Вызывает ReconstructNode()
561 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeSkeletalMeshPinDataUProperty)
563   Вызывает LoadObjects()
565   Вызывает ReconstructNode(CreateRemapPinsByName())
568 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::IgnoreDisabledSections)
570   Вызывает LoadObjects()
572   Вызывает ReconstructNode()
575 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SkeletalMeshNodeDefaultPinWithoutPinData)
577   Если (const UEdGraphPin* Pin = DefaultPin.Get())
579     Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(this);
580     Вызывает PinData->Init(-1, -1, -1)
582     Вызывает AddPinData(*Pin, *PinData)
586 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MoveLayoutToNodeSkeletalMesh)
588   Вызывает LoadObjects()
590   Если (const FSkeletalMeshModel* ImportedModel = SkeletalMesh ? SkeletalMesh->GetImportedModel() : nullptr)
592     Объявляет — TArray<UEdGraphPin*> PinsToDelete;
594     Объявляет — TArray<UEdGraphPin*> NonOrphanPins = GetAllNonOrphanPins();
595     Перебор — for (UEdGraphPin* Pin : NonOrphanPins)
597       Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(*Pin));
598       Если (!MeshPinData)
600         Переходит к следующей итерации — continue;
603       Объявляет — const int32 LODIndex = MeshPinData->GetLODIndex();
604       Объявляет — const int32 SectionIndex = MeshPinData->GetSectionIndex();
605       Если (!ImportedModel->LODModels.IsValidIndex(LODIndex))
607         Переходит к следующей итерации — continue;
610       Объявляет — const int32 NumTexCoords = ImportedModel->LODModels[LODIndex].NumTexCoords;
611       Вызывает MeshPinData->Layouts.SetNum(NumTexCoords)
613       Цикл — for (int32 UVIndex = 0; UVIndex < NumTexCoords; ++UVIndex)
615         Записывает в MeshPinData->Layouts[UVIndex] значение NewObject<UCustomizableObjectLayout>(this)
616         Вызывает MeshPinData->Layouts[UVIndex]->SetLayout(LODIndex, SectionIndex, UVIndex)
617         Вызывает MeshPinData->Layouts[UVIndex]->SetIgnoreWarningsLOD(0)
620       Перебор — for (UEdGraphPin* OtherPin : NonOrphanPins)
622         Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataLayout* LayoutPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(GetPinData(*OtherPin));
623         Если (!LayoutPinData || LayoutPinData->GetLODIndex() != LODIndex || LayoutPinData->GetSectionIndex() != SectionIndex || !MeshPinData->Layouts.IsValidIndex(LayoutPinData->GetUVIndex()))
628           Переходит к следующей итерации — continue;
631         Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*OtherPin))
633           Объявляет — const UCustomizableObjectNodeLayoutBlocks* LayoutNode = Cast<UCustomizableObjectNodeLayoutBlocks>(ConnectedPin->GetOwningNode());
634           Если (LayoutNode && LayoutNode->Layout)
636             Объявляет — UCustomizableObjectLayout* Layout = MeshPinData->Layouts[LayoutPinData->GetUVIndex()];
637             Записывает в Layout->Blocks значение LayoutNode->Layout->Blocks
638             Вызывает Layout->SetGridSize(LayoutNode->Layout->GetGridSize())
639             Вызывает Layout->SetMaxGridSize(LayoutNode->Layout->GetMaxGridSize())
640             Вызывает Layout->SetIgnoreVertexLayoutWarnings(LayoutNode->Layout->GetIgnoreVertexLayoutWarnings())
641             Вызывает Layout->SetIgnoreWarningsLOD(LayoutNode->Layout->GetFirstLODToIgnoreWarnings())
642             Записывает в Layout->PackingStrategy значение LayoutNode->Layout->PackingStrategy
643             Записывает в Layout->AutomaticBlocksStrategy значение LayoutNode->Layout->AutomaticBlocksStrategy
644             Записывает в Layout->AutomaticBlocksMergeStrategy значение LayoutNode->Layout->AutomaticBlocksMergeStrategy
645             Записывает в Layout->BlockReductionMethod значение LayoutNode->Layout->BlockReductionMethod
649         Вызывает PinsToDelete.Add(OtherPin)
653     Перебор — for (UEdGraphPin* Pin : PinsToDelete)
655       Вызывает CustomRemovePin(*Pin)
660 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixAutomaticBlocksStrategyLegacyNodes)
662   Перебор — for (UEdGraphPin* Pin : GetAllPins())
664     Если (UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(GetPinData(*Pin)))
666       Перебор — for (UCustomizableObjectLayout* Layout : MeshPinData->Layouts)
668         Если (Layout)
670           Записывает в Layout->AutomaticBlocksStrategy значение ECustomizableObjectLayoutAutomaticBlocksStrategy::Ignore
677 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughParameter)
679   Перебор — for (UEdGraphPin* Pin : Pins)
681     Если (Pin->PinName == TEXT("Skeletal Mesh"))
683       Записывает в Pin->PinName значение TEXT("Mesh")
```

<a id="sym-522762"></a>

## UCustomizableObjectNodeSkeletalMesh::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 690 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeSkeletalMesh::CreateVisualWidget()
```

AST · строки 690–698

```
692 Объявляет — TSharedPtr<SGraphNodeSkeletalMesh> GraphNode;
693 Вызывает SAssignNew(GraphNode, SGraphNodeSkeletalMesh,this)
695 Записывает в GraphNodeSkeletalMesh значение GraphNode
697 Возвращает GraphNode
```

<a id="sym-522763"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMaterialInterfaceFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 701 · function

```
UMaterialInterface * UCustomizableObjectNodeSkeletalMesh::GetMaterialInterfaceFor(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 701–709

```
703 Если (FSkeletalMaterial* SkeletalMaterial = GetSkeletalMaterialFor(LODIndex, SectionIndex))
705   Возвращает SkeletalMaterial->MaterialInterface
708 Возвращает nullptr
```

<a id="sym-522764"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 712 · function

```
FSkeletalMaterial * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 712–733

```
714 Если (SkeletalMesh.IsNull())
716   Возвращает nullptr
720 Объявляет — USkeletalMesh* LoadedMesh = UE::Mutable::Private::LoadObject(SkeletalMesh);
721 Если (!LoadedMesh)
723   Возвращает nullptr
726 Объявляет — const int32 SkeletalMeshMaterialIndex = GetSkeletalMaterialIndexFor(LODIndex, SectionIndex);
727 Если (LoadedMesh->GetMaterials().IsValidIndex(SkeletalMeshMaterialIndex))
729   Возвращает &LoadedMesh->GetMaterials()[SkeletalMeshMaterialIndex]
732 Возвращает nullptr
```

<a id="sym-522765"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 735 · function

```
const FSkelMeshSection * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 735–767

```
737 Если (SkeletalMesh.IsNull())
739   Возвращает nullptr
743 Объявляет — USkeletalMesh* LoadedMesh = UE::Mutable::Private::LoadObject(SkeletalMesh);
744 Если (!LoadedMesh)
746   Возвращает nullptr
749 Объявляет — const FSkeletalMeshModel* ImportedModel = LoadedMesh->GetImportedModel();
750 Если (!ImportedModel)
752   Возвращает nullptr
755 Если (!ImportedModel->LODModels.IsValidIndex(LODIndex))
757   Возвращает nullptr
760 Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
761 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
763   Возвращает nullptr
766 Возвращает &LODModel.Sections[SectionIndex]
```

<a id="sym-522766"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 769 · function

```
int32 UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 769–806

```
771 Если (SkeletalMesh.IsNull())
773   Возвращает INDEX_NONE
777 Объявляет — USkeletalMesh* LoadedMesh = UE::Mutable::Private::LoadObject(SkeletalMesh);
778 Если (!LoadedMesh)
780   Возвращает INDEX_NONE
784 Объявляет — int32 SkeletalMeshMaterialIndex = INDEX_NONE;
787 Если (const FSkeletalMeshLODInfo* LodInfo = LoadedMesh->GetLODInfo(LODIndex))
789   Если (LodInfo->LODMaterialMap.IsValidIndex(SectionIndex))
791     Записывает в SkeletalMeshMaterialIndex значение LodInfo->LODMaterialMap[SectionIndex]
796 Если (SkeletalMeshMaterialIndex == INDEX_NONE)
798   Объявляет — FSkeletalMeshModel* ImportedModel = LoadedMesh->GetImportedModel();
799   Если (ImportedModel && ImportedModel->LODModels.IsValidIndex(LODIndex) && ImportedModel->LODModels[LODIndex].Sections.IsValidIndex(SectionIndex))
801     Записывает в SkeletalMeshMaterialIndex значение ImportedModel->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex
805 Возвращает SkeletalMeshMaterialIndex
```

<a id="sym-522767"></a>

## SGraphNodeSkeletalMesh::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 811 · function

```
void SGraphNodeSkeletalMesh::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 811–839

```
813 Записывает в NodeSkeletalMesh значение Cast< UCustomizableObjectNodeSkeletalMesh >(InGraphNode)
815 Записывает в WidgetSize значение 128.0f
816 Записывает в ThumbnailSize значение 128
818 Объявляет — TSharedPtr<FCustomizableObjectEditor> Editor = StaticCastSharedPtr< FCustomizableObjectEditor >(NodeSkeletalMesh->GetGraphEditor());
821 Записывает в AssetThumbnailPool значение MakeShareable(new FAssetThumbnailPool(32))
823 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName);
825 Объявляет — FAssetData AssetData;
826 Вызывает AssetRegistryModule.TryGetAssetByObjectPath(NodeSkeletalMesh->SkeletalMesh.ToSoftObjectPath(), AssetData)
827 Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(AssetData, ThumbnailSize, ThumbnailSize, AssetThumbnailPool))
830 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
831 Объявляет — FSinglePropertyParams SingleDetails;
832 Записывает в SingleDetails.NamePlacement значение EPropertyNamePlacement::Hidden
833 Записывает в SingleDetails.NotifyHook значение Editor.Get()
834 Записывает в SingleDetails.bHideAssetThumbnail значение true
836 Записывает в SkeletalMeshSelector значение PropPlugin.CreateSingleProperty(NodeSkeletalMesh, "SkeletalMesh", SingleDetails)
838 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-522768"></a>

## SGraphNodeSkeletalMesh::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 842 · function

```
void SGraphNodeSkeletalMesh::UpdateGraphNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 842–845

```
844 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-522769"></a>

## SGraphNodeSkeletalMesh::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 848 · function

```
void SGraphNodeSkeletalMesh::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 848–871

```
850 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeSkeletalMesh::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-522770"></a>

## SGraphNodeSkeletalMesh::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 874 · function

```
void SGraphNodeSkeletalMesh::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 874–911

```
876 Операция — LeftNodeBox->AddSlot() .AutoHeight() .MaxHeight(WidgetSize) .Padding(10.0f,10.0f,0.0f,0.0f) [ SNew(SHorizontalBox) .Visibility(ExpressionPreviewVisibility()) +SHorizontalBox::Slot() .MaxWidth(WidgetSize) .Padding(5.0f,5.0f,5.0f,5.0f) [ AssetThumbnail->MakeThumbnailWidget() ] ]
892 Если (SkeletalMeshSelector.IsValid())
894   Операция — LeftNodeBox->AddSlot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(ExpressionPreviewVisibility()) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f,0.0f, 5.0f, 5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SkeletalMeshSelector.ToSharedRef() ] ]
```

<a id="sym-522771"></a>

## SGraphNodeSkeletalMesh::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 914 · function

```
void SGraphNodeSkeletalMesh::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 914–918

```
916 Записывает в NodeSkeletalMesh->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
917 Вызывает UpdateGraphNode()
```

<a id="sym-522772"></a>

## SGraphNodeSkeletalMesh::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 921 · function

```
ECheckBoxState SGraphNodeSkeletalMesh::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeSkeletalMesh->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 921–924

```
923 Возвращает NodeSkeletalMesh->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-522773"></a>

## SGraphNodeSkeletalMesh::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 927 · function

```
const FSlateBrush * SGraphNodeSkeletalMesh::GetExpressionPreviewArrow() const
```

AST · строки 927–930

```
929 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeSkeletalMesh->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-522774"></a>

## SGraphNodeSkeletalMesh::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 933 · function

```
EVisibility SGraphNodeSkeletalMesh::ExpressionPreviewVisibility() const
```

Выбирает возвращаемое выражение по условию NodeSkeletalMesh->bCollapsed. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 933–936

```
935 Возвращает NodeSkeletalMesh->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-522775"></a>

## UCustomizableObjectNodeSkeletalMeshRemapPinsBySection::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 939 · function

```
bool UCustomizableObjectNodeSkeletalMeshRemapPinsBySection::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 939–951

```
941 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataSection* PinDataOldPin = Cast<UCustomizableObjectNodeSkeletalMeshPinDataSection>(Node.GetPinData(OldPin));
942 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataSection* PinDataNewPin = Cast<UCustomizableObjectNodeSkeletalMeshPinDataSection>(Node.GetPinData(NewPin));
943 Если (PinDataOldPin && PinDataNewPin)
945   Возвращает *PinDataOldPin == *PinDataNewPin
947 Иначе
949   Возвращает Super::Equal(Node, OldPin, NewPin)
```

<a id="sym-522776"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 954 · function

```
void UCustomizableObjectNodeSkeletalMeshPinDataSection::Init(int32 InLODIndex,int32 InSectionIndex)
```

AST · строки 954–958

```
956 Записывает в LODIndex значение InLODIndex
957 Записывает в SectionIndex значение InSectionIndex
```

<a id="sym-522777"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::GetLODIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 961 · function

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataSection::GetLODIndex() const
```

AST · строки 961–964

```
963 Возвращает LODIndex
```

<a id="sym-522778"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::GetSectionIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 967 · function

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataSection::GetSectionIndex() const
```

AST · строки 967–970

```
969 Возвращает SectionIndex
```

<a id="sym-522779"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 973 · function

```
bool UCustomizableObjectNodeSkeletalMeshPinDataSection::Equals(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 973–988

```
975 Если (GetClass() != Other.GetClass())
977   Возвращает false
980 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataSection& OtherTyped = static_cast<const UCustomizableObjectNodeSkeletalMeshPinDataSection&>(Other);
981 Если (LODIndex != OtherTyped.LODIndex || SectionIndex != OtherTyped.SectionIndex)
984   Возвращает false
987 Возвращает Super::Equals(Other)
```

<a id="sym-522780"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataMesh::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 991 · function

```
void UCustomizableObjectNodeSkeletalMeshPinDataMesh::Copy(const UCustomizableObjectNodePinData & Other)
```

AST · строки 991–1009

```
993 Если (const UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinDataOldPin = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(&Other))
995   Перебор — for (UCustomizableObjectLayout* OldLayout : PinDataOldPin->Layouts)
997     Если (!OldLayout)
999       Переходит к следующей итерации — continue;
1002     Объявляет — const int32 UVChannel = OldLayout->GetUVChannel();
1003     Если (Layouts.IsValidIndex(UVChannel))
1005       Записывает в Layouts[UVChannel] значение OldLayout
```

<a id="sym-522781"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataMesh::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1011 · function

```
void UCustomizableObjectNodeSkeletalMeshPinDataMesh::Init(int32 InLODIndex,int32 InSectionIndex,int32 NumTexCoords)
```

AST · строки 1011–1027

```
1013 Вызывает Super::Init(InLODIndex, InSectionIndex)
1015 Если (NumTexCoords > 0)
1017   Объявляет — UObject* Outer = GetOuter();
1019   Вызывает Layouts.SetNum(NumTexCoords)
1021   Цикл — for (int32 Index = 0; Index < NumTexCoords; ++Index)
1023     Записывает в Layouts[Index] значение NewObject<UCustomizableObjectLayout>(Outer)
1024     Вызывает Layouts[Index]->SetLayout(InLODIndex, InSectionIndex, Index)
```

<a id="sym-522782"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1030 · function

```
void UCustomizableObjectNodeSkeletalMeshPinDataImage::Init(int32 InLODIndex,int32 InSectionIndex,FGuid InTextureParameterId)
```

AST · строки 1030–1035

```
1032 Вызывает Super::Init(InLODIndex, InSectionIndex)
1034 Записывает в TextureParameterId значение InTextureParameterId
```

<a id="sym-522783"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::GetTextureParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1038 · function

```
FGuid UCustomizableObjectNodeSkeletalMeshPinDataImage::GetTextureParameterId() const
```

AST · строки 1038–1041

```
1040 Возвращает TextureParameterId
```

<a id="sym-522784"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1044 · function

```
bool UCustomizableObjectNodeSkeletalMeshPinDataImage::Equals(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 1044–1058

```
1046 Если (GetClass() != Other.GetClass())
1048   Возвращает false
1051 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataImage& OtherTyped = static_cast<const UCustomizableObjectNodeSkeletalMeshPinDataImage&>(Other);
1052 Если (TextureParameterId != OtherTyped.TextureParameterId)
1054   Возвращает false
1057 Возвращает Super::Equals(Other)
```

<a id="sym-522785"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1061 · function

```
void UCustomizableObjectNodeSkeletalMeshPinDataLayout::Init(int32 InLODIndex,int32 InSectionIndex,int32 InUVIndex)
```

AST · строки 1061–1066

```
1063 Вызывает Super::Init(InLODIndex, InSectionIndex)
1065 Записывает в UVIndex значение InUVIndex
```

<a id="sym-522786"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::GetUVIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1069 · function

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataLayout::GetUVIndex() const
```

AST · строки 1069–1072

```
1071 Возвращает UVIndex
```

<a id="sym-522787"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.cpp, строка 1075 · function

```
bool UCustomizableObjectNodeSkeletalMeshPinDataLayout::Equals(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 1075–1089

```
1077 Если (GetClass() != Other.GetClass())
1079   Возвращает false
1082 Объявляет — const UCustomizableObjectNodeSkeletalMeshPinDataLayout& OtherTyped = static_cast<const UCustomizableObjectNodeSkeletalMeshPinDataLayout&>(Other);
1083 Если (UVIndex != OtherTyped.UVIndex)
1085   Возвращает false
1088 Возвращает Super::Equals(Other)
```

<a id="sym-522788"></a>

## SGraphNodeSkeletalMesh::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 42 · function

```
SGraphNodeSkeletalMesh::SLATE_BEGIN_ARGS(SGraphNodeSkeletalMesh)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-522789"></a>

## SGraphNodeSkeletalMesh::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 43 · prototype

```
SGraphNodeSkeletalMesh::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-522790"></a>

## SGraphNodeSkeletalMesh::SGraphNodeSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 45 · function

```
SGraphNodeSkeletalMesh::SGraphNodeSkeletalMesh()
```

AST · строки 45–45

```
45 Инициализирует — : SCustomizableObjectNode()
45 Пустое тело функции.
```

<a id="sym-522791"></a>

## SGraphNodeSkeletalMesh::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 48 · prototype

```
void SGraphNodeSkeletalMesh::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0523.md#sym-522767)

Комментарий исходника

```
Builds the SGraphNodeSkeletalMesh when needed
```

<a id="sym-522792"></a>

## SGraphNodeSkeletalMesh::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 51 · prototype

```
void SGraphNodeSkeletalMesh::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0523.md#sym-522768)

Комментарий исходника

```
Calls the needed functions to build the SGraphNode widgets
```

<a id="sym-522793"></a>

## SGraphNodeSkeletalMesh::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 54 · prototype

```
void SGraphNodeSkeletalMesh::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0523.md#sym-522769)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-522794"></a>

## SGraphNodeSkeletalMesh::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 55 · prototype

```
void SGraphNodeSkeletalMesh::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0523.md#sym-522770)

<a id="sym-522795"></a>

## SGraphNodeSkeletalMesh::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 56 · function

```
bool SGraphNodeSkeletalMesh::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-522796"></a>

## SGraphNodeSkeletalMesh::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 59 · prototype

```
void SGraphNodeSkeletalMesh::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0523.md#sym-522771)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-522797"></a>

## SGraphNodeSkeletalMesh::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 60 · prototype

```
ECheckBoxState SGraphNodeSkeletalMesh::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522772)

<a id="sym-522798"></a>

## SGraphNodeSkeletalMesh::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 61 · prototype

```
const FSlateBrush * SGraphNodeSkeletalMesh::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522773)

<a id="sym-522799"></a>

## SGraphNodeSkeletalMesh::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 62 · prototype

```
EVisibility SGraphNodeSkeletalMesh::ExpressionPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522774)

<a id="sym-522800"></a>

## UCustomizableObjectNodeSkeletalMeshRemapPinsBySection::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 91 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshRemapPinsBySection::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522775)

<a id="sym-522801"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 102 · prototype

```
void UCustomizableObjectNodeSkeletalMeshPinDataSection::Init(int32 InLODIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-0523.md#sym-522776)

<a id="sym-522802"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::GetLODIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 104 · prototype

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataSection::GetLODIndex() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522777)

<a id="sym-522803"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::GetSectionIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 106 · prototype

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataSection::GetSectionIndex() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522778)

<a id="sym-522804"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataSection::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 109 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshPinDataSection::Equals(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522779)

<a id="sym-522805"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataMesh::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 130 · prototype

```
void UCustomizableObjectNodeSkeletalMeshPinDataMesh::Copy(const UCustomizableObjectNodePinData & Other)
```

[Разбор связанной реализации](symbols-0523.md#sym-522780)

Комментарий исходника

```
Virtual function used to copy pin data when remapping pins.
```

<a id="sym-522806"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataMesh::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 132 · prototype

```
void UCustomizableObjectNodeSkeletalMeshPinDataMesh::Init(int32 InLODIndex,int32 InSectionIndex,int32 NumTexCoords)
```

[Разбор связанной реализации](symbols-0523.md#sym-522781)

<a id="sym-522807"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 147 · prototype

```
void UCustomizableObjectNodeSkeletalMeshPinDataImage::Init(int32 InLODIndex,int32 InSectionIndex,FGuid InTextureParameterId)
```

[Разбор связанной реализации](symbols-0523.md#sym-522782)

<a id="sym-522808"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::GetTextureParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 149 · prototype

```
FGuid UCustomizableObjectNodeSkeletalMeshPinDataImage::GetTextureParameterId() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522783)

<a id="sym-522809"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataImage::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 152 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshPinDataImage::Equals(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522784)

<a id="sym-522810"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 167 · prototype

```
void UCustomizableObjectNodeSkeletalMeshPinDataLayout::Init(int32 InLODIndex,int32 InSectionIndex,int32 InUVIndex)
```

[Разбор связанной реализации](symbols-0523.md#sym-522785)

<a id="sym-522811"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::GetUVIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 169 · prototype

```
int32 UCustomizableObjectNodeSkeletalMeshPinDataLayout::GetUVIndex() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522786)

<a id="sym-522812"></a>

## UCustomizableObjectNodeSkeletalMeshPinDataLayout::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 172 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshPinDataLayout::Equals(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522787)

<a id="sym-522813"></a>

## UCustomizableObjectNodeSkeletalMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 219 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522739)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522814"></a>

## UCustomizableObjectNodeSkeletalMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 222 · prototype

```
UE_API FText UCustomizableObjectNodeSkeletalMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522743)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-522815"></a>

## UCustomizableObjectNodeSkeletalMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 223 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeSkeletalMesh::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522744)

<a id="sym-522816"></a>

## UCustomizableObjectNodeSkeletalMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 224 · prototype

```
UE_API FText UCustomizableObjectNodeSkeletalMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522760)

<a id="sym-522817"></a>

## UCustomizableObjectNodeSkeletalMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 227 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522761)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522818"></a>

## UCustomizableObjectNodeSkeletalMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 228 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522740)

<a id="sym-522819"></a>

## UCustomizableObjectNodeSkeletalMesh::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 229 · prototype

```
UE_API UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeSkeletalMesh::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522741)

<a id="sym-522820"></a>

## UCustomizableObjectNodeSkeletalMesh::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 230 · prototype

```
UE_API bool UCustomizableObjectNodeSkeletalMesh::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522742)

<a id="sym-522821"></a>

## UCustomizableObjectNodeSkeletalMesh::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 233 · prototype

```
UE_API UTexture2D * UCustomizableObjectNodeSkeletalMesh::FindTextureForPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522745)

Комментарий исходника

```
UCustomizableObjectNodeMesh interface
```

<a id="sym-522822"></a>

## UCustomizableObjectNodeSkeletalMesh::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 234 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeSkeletalMesh::GetLayouts(const UEdGraphPin & MeshPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522746)

<a id="sym-522823"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 235 · prototype

```
UE_API TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeSkeletalMesh::GetMesh() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522747)

<a id="sym-522824"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 236 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeSkeletalMesh::GetMeshPin(int32 LOD,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522748)

<a id="sym-522825"></a>

## UCustomizableObjectNodeSkeletalMesh::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 237 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMesh::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522749)

<a id="sym-522826"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 242 · prototype

```
UE_API UMaterialInterface * UCustomizableObjectNodeSkeletalMesh::GetMaterialFor(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522750)

Комментарий исходника

```
Returns the material associated to the given output pin.
```

<a id="sym-522827"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 243 · prototype

```
UE_API FSkeletalMaterial * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522751)

<a id="sym-522828"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 244 · prototype

```
UE_API int32 UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522752)

<a id="sym-522829"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 246 · prototype

```
UE_API const FSkelMeshSection * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522753)

<a id="sym-522830"></a>

## UCustomizableObjectNodeSkeletalMesh::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 249 · function

```
bool UCustomizableObjectNodeSkeletalMesh::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-522831"></a>

## UCustomizableObjectNodeSkeletalMesh::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 250 · prototype

```
UE_API bool UCustomizableObjectNodeSkeletalMesh::IsPinRelevant(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522754)

<a id="sym-522832"></a>

## UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 252 · prototype

```
UE_API bool UCustomizableObjectNodeSkeletalMesh::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522755)

<a id="sym-522833"></a>

## UCustomizableObjectNodeSkeletalMesh::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 253 · prototype

```
UE_API FString UCustomizableObjectNodeSkeletalMesh::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522759)

<a id="sym-522834"></a>

## UCustomizableObjectNodeSkeletalMesh::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 256 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeSkeletalMesh::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0523.md#sym-522762)

Комментарий исходника

```
Creates the SGraph Node widget for the thumbnail
```

<a id="sym-522835"></a>

## UCustomizableObjectNodeSkeletalMesh::GetMaterialInterfaceFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 265 · prototype

```
UE_API UMaterialInterface * UCustomizableObjectNodeSkeletalMesh::GetMaterialInterfaceFor(const int32 LODIndex,const int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522763)

<a id="sym-522836"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 266 · prototype

```
UE_API FSkeletalMaterial * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialFor(const int32 LODIndex,const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522764)

<a id="sym-522837"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 267 · prototype

```
UE_API int32 UCustomizableObjectNodeSkeletalMesh::GetSkeletalMaterialIndexFor(const int32 LODIndex,const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522766)

<a id="sym-522838"></a>

## UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 269 · prototype

```
UE_API const FSkelMeshSection * UCustomizableObjectNodeSkeletalMesh::GetSkeletalMeshSectionFor(const int32 LODIndex,const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522765)

<a id="sym-522839"></a>

## UCustomizableObjectNodeSkeletalMesh::LoadObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMesh.h, строка 271 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMesh::LoadObjects()
```

[Разбор связанной реализации](symbols-0523.md#sym-522738)

<a id="sym-522840"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeSkeletalMeshDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeSkeletalMeshDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FCustomizableObjectNodeSkeletalMeshDetails)
```

<a id="sym-522841"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.cpp, строка 22 · function

```
void FCustomizableObjectNodeSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–76

```
24 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
26 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
28 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
30   Записывает в Node значение Cast<UCustomizableObjectNodeSkeletalMesh>(DetailsView->GetSelectedObjects()[0].Get())
33 Если (!Node)
35   Завершает вызов без значения
38 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeSkeletalMesh, UsedRealTimeMorphTargetNames))
39 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeSkeletalMesh, bUseAllRealTimeMorphs))
42 Объявляет — IDetailCategoryBuilder& CustomizableObject = DetailBuilder.EditCategory("CustomizableObject");
45 Объявляет — IDetailCategoryBuilder& MorphsCategory = DetailBuilder.EditCategory("RealTimeMorphTargets");
47 Объявляет — TSharedPtr<SCustomizableObjectNodeSkeletalMeshRTMorphSelector> MorphSelector;
48 Операция — MorphsCategory.AddCustomRow(LOCTEXT("MaterialLayerCategory", "RealTimeMorphTargets")) [ SAssignNew(MorphSelector, SCustomizableObjectNodeSkeletalMeshRTMorphSelector).Node(Node) ]
53 Объявляет — TSharedRef<IPropertyHandle> SkeletalMeshProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeSkeletalMesh, SkeletalMesh));
54 Вызывает SkeletalMeshProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(MorphSelector.Get(), &SCustomizableObjectNodeSkeletalMeshRTMorphSelector::UpdateWidget))
56 Объявляет — TArray<FLayoutEditorMeshSection> MeshSectionsAndLayouts;
57 Вызывает GenerateMeshSectionOptions(MeshSectionsAndLayouts)
59 Объявляет — TSharedPtr<SCustomizableObjectLayoutEditor> LayoutBlocksEditor = SNew(SCustomizableObjectLayoutEditor) .Node(Node) .MeshSections(MeshSectionsAndLayouts);
63 Объявляет — FCustomizableObjectLayoutEditorDetailsBuilder LayoutEditorBuilder;
64 Записывает в LayoutEditorBuilder.LayoutEditor значение LayoutBlocksEditor
65 Записывает в LayoutEditorBuilder.bShowLayoutSelector значение true
66 Записывает в LayoutEditorBuilder.bShowPackagingStrategy значение true
67 Записывает в LayoutEditorBuilder.bShowAutomaticGenerationSettings значение true
68 Записывает в LayoutEditorBuilder.bShowGridSize значение true
69 Записывает в LayoutEditorBuilder.bShowMaxGridSize значение true
70 Записывает в LayoutEditorBuilder.bShowReductionMethods значение true
71 Записывает в LayoutEditorBuilder.bShowWarningSettings значение true
73 Вызывает LayoutEditorBuilder.CustomizeDetails(DetailBuilder)
75 Вызывает LayoutBlocksEditor->UpdateLayout(nullptr)
```

<a id="sym-522842"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.cpp, строка 79 · function

```
void FCustomizableObjectNodeSkeletalMeshDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

AST · строки 79–101

```
81 Вызывает OutMeshSections.Empty()
83 Если (!Node)
85   Завершает вызов без значения
88 Перебор — for (const UEdGraphPin* Pin : Node->GetAllNonOrphanPins())
90   Если (const UCustomizableObjectNodeSkeletalMeshPinDataMesh* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(Node->GetPinData(*Pin)))
92     Объявляет — FLayoutEditorMeshSection& MeshSection = OutMeshSections.AddDefaulted_GetRef();
93     Записывает в MeshSection.MeshName значение MakeShareable(new FString(Pin->PinFriendlyName.ToString()))
95     Перебор — for (UCustomizableObjectLayout* Layout : PinData->Layouts)
97       Вызывает MeshSection.Layouts.Add(Layout)
```

<a id="sym-522843"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeSkeletalMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522840)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522844"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.h, строка 19 · prototype

```
void FCustomizableObjectNodeSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522841)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522845"></a>

## FCustomizableObjectNodeSkeletalMeshDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshDetails.h, строка 23 · prototype

```
void FCustomizableObjectNodeSkeletalMeshDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

[Разбор связанной реализации](symbols-0523.md#sym-522842)

<a id="sym-522846"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 17 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 17–62

```
19 Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
21 Записывает в MutableSkeletalMeshPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
22 Записывает в PassthroughPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
24 Объявляет — USkeletalMesh* SkeletalMesh = ReferenceValue.LoadSynchronous();
26 Если (!SkeletalMesh)
28   Завершает вызов без значения
31 Если (const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel())
33   Цикл — for (int32 LODIndex = 0; LODIndex < ImportedModel->LODModels.Num(); LODIndex++)
35     Объявляет — const int32 NumSections = ImportedModel->LODModels[LODIndex].Sections.Num();
36     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
39       Если (ImportedModel->LODModels[LODIndex].Sections[SectionIndex].bDisabled)
41         Переходит к следующей итерации — continue;
44       Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterfaceFor( SectionIndex);
46       Объявляет — const FName MaterialName = MaterialInterface ? MaterialInterface->GetFName() : NAME_None;
50       Объявляет — UCustomizableObjectNodeSkeletalMeshParameterPinDataSection* PinData = NewObject<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(this);
51       Вызывает PinData->Init(LODIndex, SectionIndex, ImportedModel->LODModels[LODIndex].NumTexCoords)
53       Объявляет — const FString MeshPinName = FString::Printf(TEXT("LOD %i - Section %i: %s"), LODIndex, SectionIndex, *MaterialName.ToString());
54       Объявляет — const FText MeshPinFriendlyName = FText::Format(LOCTEXT("SkeletalMeshParameterMeshPin", "LOD {0} - Section {1}: {2}"), LODIndex, SectionIndex, FText::FromString(*MaterialName.ToString()));
56       Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh, FName(*MeshPinName), MeshPinFriendlyName, PinData);
57       Записывает в Pin->bHidden значение true
```

<a id="sym-522847"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 65 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 65–74

```
67 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
69 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
70 Если (PropertyThatChanged && PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeSkeletalMeshParameter, ReferenceValue))
72   Вызывает ReconstructNode()
```

<a id="sym-522848"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 77 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 77–118

```
79 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
81 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
83   Если (!NamePin.Get())
85     Записывает в NamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
89 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PinSkeletalMesh)
91   Записывает в PassthroughPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
94 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughParameter)
96   Перебор — for (UEdGraphPin* Pin : Pins)
98     Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
100       Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object
105 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SkeletalMeshParameterMutableSkeletalMeshPin)
107   Записывает в MutableSkeletalMeshPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
109   Перебор — for (UEdGraphPin* Pin : Pins)
111     Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
113       Записывает в Pin->PinName значение UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
114       Записывает в Pin->PinFriendlyName значение UEdGraphSchema_CustomizableObject::GetPinFriendlyName(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
```

<a id="sym-522849"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 121 · function

```
bool UCustomizableObjectNodeSkeletalMeshParameter::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-522850"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 127 · function

```
bool UCustomizableObjectNodeSkeletalMeshParameter::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–130

```
129 Возвращает true
```

<a id="sym-522851"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 133 · function

```
FName UCustomizableObjectNodeSkeletalMeshParameter::GetCategory() const
```

AST · строки 133–136

```
135 Возвращает UEdGraphSchema_CustomizableObject::PC_Mesh
```

<a id="sym-522852"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 139 · function

```
FText UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Skeletal_Mesh_Parameter", "Skeletal Mesh Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает LOCTEXT("Skeletal_Mesh_Parameter", "Skeletal Mesh Parameter")
```

<a id="sym-522853"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 145 · function

```
FLinearColor UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-522854"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 151 · function

```
FText UCustomizableObjectNodeSkeletalMeshParameter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Mesh_Parameter_Tooltip", "Expose a runtime modifiable Mesh parameter from the Customizable Object.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает LOCTEXT("Mesh_Parameter_Tooltip", "Expose a runtime modifiable Mesh parameter from the Customizable Object.")
```

<a id="sym-522855"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 157 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 157–163

```
159 Если (Pin == NamePin.Get())
161   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-522856"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 166 · function

```
UTexture2D * UCustomizableObjectNodeSkeletalMeshParameter::FindTextureForPin(const UEdGraphPin * Pin) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 166–169

```
168 Возвращает nullptr
```

<a id="sym-522857"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 172 · function

```
TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeSkeletalMeshParameter::GetLayouts(const UEdGraphPin & MeshPin) const
```

AST · строки 172–176

```
174 Объявляет — const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection& MeshPinData = GetPinData<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(MeshPin);
175 Возвращает MeshPinData.Layouts
```

<a id="sym-522858"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 179 · function

```
TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeSkeletalMeshParameter::GetMesh() const
```

AST · строки 179–182

```
181 Возвращает ReferenceValue
```

<a id="sym-522859"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 185 · function

```
UEdGraphPin * UCustomizableObjectNodeSkeletalMeshParameter::GetMeshPin(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 185–200

```
187 Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
189   Если (const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection* PinData = Cast<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(GetPinData(*Pin)))
191     Если (PinData->GetLODIndex() == LODIndex && PinData->GetSectionIndex() == SectionIndex)
194       Возвращает Pin
199 Возвращает nullptr
```

<a id="sym-522860"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 203 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

AST · строки 203–213

```
205 Записывает в OutLODIndex значение -1
206 Записывает в OutSectionIndex значение -1
208 Если (const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection* PinData = Cast<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(GetPinData(Pin)))
210   Записывает в OutLODIndex значение PinData->GetLODIndex()
211   Записывает в OutSectionIndex значение PinData->GetSectionIndex()
```

<a id="sym-522861"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 216 · function

```
void UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection(const UEdGraphPin & Pin,int32 & OutSectionIndex) const
```

AST · строки 216–225

```
218 Если (const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection* PinData = Cast<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(GetPinData(Pin)))
220   Записывает в OutSectionIndex значение PinData->GetSectionIndex()
221   Завершает вызов без значения
224 Записывает в OutSectionIndex значение -1
```

<a id="sym-522862"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMaterialInterfaceFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 228 · function

```
UMaterialInterface * UCustomizableObjectNodeSkeletalMeshParameter::GetMaterialInterfaceFor(const int32 SectionIndex) const
```

AST · строки 228–236

```
230 Если (FSkeletalMaterial* SkeletalMaterial = GetSkeletalMaterialFor(SectionIndex))
232   Возвращает SkeletalMaterial->MaterialInterface
235 Возвращает nullptr
```

<a id="sym-522863"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 239 · function

```
FSkeletalMaterial * UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialFor(const int32 SectionIndex) const
```

AST · строки 239–255

```
241 Объявляет — USkeletalMesh* SkeletalMesh = ReferenceValue.LoadSynchronous();
243 Если (!SkeletalMesh)
245   Возвращает nullptr
248 Объявляет — const int32 SkeletalMeshMaterialIndex = GetSkeletalMaterialIndexFor(SectionIndex);
249 Если (SkeletalMesh->GetMaterials().IsValidIndex(SkeletalMeshMaterialIndex))
251   Возвращает &SkeletalMesh->GetMaterials()[SkeletalMeshMaterialIndex]
254 Возвращает nullptr
```

<a id="sym-522864"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 257 · function

```
int32 UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor(const int32 SectionIndex) const
```

AST · строки 257–291

```
259 Объявляет — USkeletalMesh* SkeletalMesh = ReferenceValue.LoadSynchronous();
261 Если (!SkeletalMesh)
263   Возвращает INDEX_NONE
266 Объявляет — int32 LODIndex = 0;
269 Объявляет — int32 SkeletalMeshMaterialIndex = INDEX_NONE;
272 Если (const FSkeletalMeshLODInfo* LodInfo = SkeletalMesh->GetLODInfo(LODIndex))
274   Если (LodInfo->LODMaterialMap.IsValidIndex(SectionIndex))
276     Записывает в SkeletalMeshMaterialIndex значение LodInfo->LODMaterialMap[SectionIndex]
281 Если (SkeletalMeshMaterialIndex == INDEX_NONE)
283   Объявляет — FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
284   Если (ImportedModel && ImportedModel->LODModels.IsValidIndex(LODIndex) && ImportedModel->LODModels[LODIndex].Sections.IsValidIndex(SectionIndex))
286     Записывает в SkeletalMeshMaterialIndex значение ImportedModel->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex
290 Возвращает SkeletalMeshMaterialIndex
```

<a id="sym-522865"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 294 · function

```
int32 UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor(const UEdGraphPin & Pin) const
```

AST · строки 294–300

```
296 Объявляет — int32 SectionIndex;
297 Вызывает GetPinSection(Pin, SectionIndex)
299 Возвращает GetSkeletalMaterialIndexFor(SectionIndex)
```

<a id="sym-522866"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 303 · function

```
void UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Init(int32 InLODIndex,int32 InSectionIndex,int32 NumTexCoords)
```

AST · строки 303–320

```
305 Записывает в LODIndex значение InLODIndex
306 Записывает в SectionIndex значение InSectionIndex
308 Если (NumTexCoords > 0)
310   Объявляет — UObject* Outer = GetOuter();
312   Вызывает Layouts.SetNum(NumTexCoords)
314   Цикл — for (int32 Index = 0; Index < NumTexCoords; ++Index)
316     Записывает в Layouts[Index] значение NewObject<UCustomizableObjectLayout>(Outer)
317     Вызывает Layouts[Index]->SetLayout(LODIndex, InSectionIndex, Index)
```

<a id="sym-522867"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetLODIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 323 · function

```
int32 UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetLODIndex() const
```

AST · строки 323–326

```
325 Возвращает LODIndex
```

<a id="sym-522868"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetSectionIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 329 · function

```
int32 UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetSectionIndex() const
```

AST · строки 329–332

```
331 Возвращает SectionIndex
```

<a id="sym-522869"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.cpp, строка 335 · function

```
bool UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Equals(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 335–349

```
337 Если (GetClass() != Other.GetClass())
339   Возвращает false
342 Объявляет — const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection& OtherTyped = static_cast<const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection&>(Other);
343 Если (SectionIndex != OtherTyped.SectionIndex)
345   Возвращает false
348 Возвращает Super::Equals(Other)
```

<a id="sym-522870"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 26 · prototype

```
void UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Init(int32 LODIndex,int32 InSectionIndex,int32 NumTexCoords)
```

[Разбор связанной реализации](symbols-0523.md#sym-522866)

<a id="sym-522871"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetLODIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 28 · prototype

```
int32 UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetLODIndex() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522867)

<a id="sym-522872"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetSectionIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 30 · prototype

```
int32 UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::GetSectionIndex() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522868)

<a id="sym-522873"></a>

## UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 38 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshParameterPinDataSection::Equals(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522869)

<a id="sym-522874"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 56 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522847)

Комментарий исходника

```
UObject interface
```

<a id="sym-522875"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 59 · prototype

```
UE_API FText UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522852)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522876"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 60 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeSkeletalMeshParameter::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522853)

<a id="sym-522877"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 61 · prototype

```
UE_API FText UCustomizableObjectNodeSkeletalMeshParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522854)

<a id="sym-522878"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 62 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0523.md#sym-522855)

<a id="sym-522879"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 65 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522846)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522880"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 66 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522848)

<a id="sym-522881"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 67 · prototype

```
bool UCustomizableObjectNodeSkeletalMeshParameter::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522849)

<a id="sym-522882"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 68 · prototype

```
UE_API bool UCustomizableObjectNodeSkeletalMeshParameter::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522850)

<a id="sym-522883"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 71 · prototype

```
FName UCustomizableObjectNodeSkeletalMeshParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522851)

Комментарий исходника

```
UCustomizableObjectNodeParameter interface
```

<a id="sym-522884"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 74 · prototype

```
UE_API UTexture2D * UCustomizableObjectNodeSkeletalMeshParameter::FindTextureForPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522856)

Комментарий исходника

```
ICustomizableObjectNodeMeshInterface interface
```

<a id="sym-522885"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 75 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeSkeletalMeshParameter::GetLayouts(const UEdGraphPin & MeshPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522857)

<a id="sym-522886"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 76 · prototype

```
UE_API TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeSkeletalMeshParameter::GetMesh() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522858)

<a id="sym-522887"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 77 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeSkeletalMeshParameter::GetMeshPin(int32 LOD,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522859)

<a id="sym-522888"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 78 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522860)

<a id="sym-522889"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 81 · prototype

```
UE_API void UCustomizableObjectNodeSkeletalMeshParameter::GetPinSection(const UEdGraphPin & Pin,int32 & OutSectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522861)

Комментарий исходника

```
Own interface
```

<a id="sym-522890"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetMaterialInterfaceFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 82 · prototype

```
UE_API UMaterialInterface * UCustomizableObjectNodeSkeletalMeshParameter::GetMaterialInterfaceFor(const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522862)

<a id="sym-522891"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 83 · prototype

```
UE_API FSkeletalMaterial * UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialFor(const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522863)

<a id="sym-522892"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 84 · prototype

```
UE_API int32 UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522865)

<a id="sym-522893"></a>

## UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameter.h, строка 85 · prototype

```
UE_API int32 UCustomizableObjectNodeSkeletalMeshParameter::GetSkeletalMaterialIndexFor(const int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522864)

<a id="sym-522894"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameterDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeSkeletalMeshParameterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0523.md#sym-522897)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-522895"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameterDetails.h, строка 20 · prototype

```
void FCustomizableObjectNodeSkeletalMeshParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0523.md#sym-522898)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-522896"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParameterDetails.h, строка 24 · prototype

```
void FCustomizableObjectNodeSkeletalMeshParameterDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

[Разбор связанной реализации](symbols-0523.md#sym-522899)

<a id="sym-522897"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParametersDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeSkeletalMeshParameterDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeSkeletalMeshParameterDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FCustomizableObjectNodeSkeletalMeshParameterDetails)
```

<a id="sym-522898"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParametersDetails.cpp, строка 21 · function

```
void FCustomizableObjectNodeSkeletalMeshParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–61

```
23 Вызывает FCustomizableObjectNodeParameterDetails::CustomizeDetails(DetailBuilder)
25 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
27 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
29   Записывает в Node значение Cast<UCustomizableObjectNodeSkeletalMeshParameter>(DetailsView->GetSelectedObjects()[0].Get())
32 Если (!Node)
34   Завершает вызов без значения
37 Объявляет — IDetailCategoryBuilder& CustomizableObject = DetailBuilder.EditCategory("CustomizableObject");
39 Объявляет — TSharedRef<IPropertyHandle> DefaultValueProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeSkeletalMeshParameter, ReferenceValue));
41 Объявляет — TArray<FLayoutEditorMeshSection> MeshSectionsAndLayouts;
42 Вызывает GenerateMeshSectionOptions(MeshSectionsAndLayouts)
44 Объявляет — TSharedPtr<SCustomizableObjectLayoutEditor> LayoutBlocksEditor = SNew(SCustomizableObjectLayoutEditor) .Node(Node) .MeshSections(MeshSectionsAndLayouts);
48 Объявляет — FCustomizableObjectLayoutEditorDetailsBuilder LayoutEditorBuilder;
49 Записывает в LayoutEditorBuilder.LayoutEditor значение LayoutBlocksEditor
50 Записывает в LayoutEditorBuilder.bShowLayoutSelector значение true
51 Записывает в LayoutEditorBuilder.bShowPackagingStrategy значение true
52 Записывает в LayoutEditorBuilder.bShowAutomaticGenerationSettings значение true
53 Записывает в LayoutEditorBuilder.bShowGridSize значение true
54 Записывает в LayoutEditorBuilder.bShowMaxGridSize значение true
55 Записывает в LayoutEditorBuilder.bShowReductionMethods значение true
56 Записывает в LayoutEditorBuilder.bShowWarningSettings значение true
58 Вызывает LayoutEditorBuilder.CustomizeDetails(DetailBuilder)
60 Вызывает LayoutBlocksEditor->UpdateLayout(nullptr)
```

<a id="sym-522899"></a>

## FCustomizableObjectNodeSkeletalMeshParameterDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeSkeletalMeshParametersDetails.cpp, строка 64 · function

```
void FCustomizableObjectNodeSkeletalMeshParameterDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

AST · строки 64–86

```
66 Вызывает OutMeshSections.Empty()
68 Если (!Node)
70   Завершает вызов без значения
73 Перебор — for (const UEdGraphPin* Pin : Node->GetAllNonOrphanPins())
75   Если (const UCustomizableObjectNodeSkeletalMeshParameterPinDataSection* PinData = Cast<UCustomizableObjectNodeSkeletalMeshParameterPinDataSection>(Node->GetPinData(*Pin)))
77     Объявляет — FLayoutEditorMeshSection& MeshSection = OutMeshSections.AddDefaulted_GetRef();
78     Записывает в MeshSection.MeshName значение MakeShareable(new FString(Pin->PinFriendlyName.ToString()))
80     Перебор — for (UCustomizableObjectLayout* Layout : PinData->Layouts)
82       Вызывает MeshSection.Layouts.Add(Layout)
```

<a id="sym-522900"></a>

## UCustomizableObjectNodeStaticMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 33 · function

```
void UCustomizableObjectNodeStaticMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–42

```
35 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
36 Если (PropertyThatChanged && PropertyThatChanged->GetName() == GET_MEMBER_NAME_STRING_CHECKED(UCustomizableObjectNodeStaticMesh, StaticMesh))
38   Вызывает ReconstructNode()
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-522901"></a>

## UCustomizableObjectNodeStaticMesh::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 45 · function

```
void UCustomizableObjectNodeStaticMesh::Serialize(FArchive & Ar)
```

AST · строки 45–81

```
47 Вызывает Super::Serialize(Ar)
49 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
51 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PostLoadToCustomVersion)
53   Перебор — for (FCustomizableObjectNodeStaticMeshLOD& LOD : LODs)
55     Перебор — for (FCustomizableObjectNodeStaticMeshMaterial& Material : LOD.Materials)
57       Если (Material.MeshPin_DEPRECATED && !Material.MeshPinRef.Get())
59         Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(Material.MeshPin_DEPRECATED);
60         Вызывает Material.MeshPinRef.SetPin(AuxPin)
63       Если (Material.LayoutPin_DEPRECATED && !Material.LayoutPinRef.Get())
65         Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(Material.LayoutPin_DEPRECATED);
66         Вызывает Material.LayoutPinRef.SetPin(AuxPin)
69       Если (Material.ImagePins_DEPRECATED.Num() && !Material.ImagePinsRef.Num())
71         Перебор — for (UEdGraphPin_Deprecated* DeprecatedPin : Material.ImagePins_DEPRECATED)
73           Объявляет — UEdGraphPin* AuxPin = UEdGraphPin::FindPinCreatedFromDeprecatedPin(DeprecatedPin);
74           Объявляет — FEdGraphPinReference AuxEdGraphPinReference(AuxPin);
75           Вызывает Material.ImagePinsRef.Add(AuxEdGraphPinReference)
```

<a id="sym-522902"></a>

## UCustomizableObjectNodeStaticMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 84 · function

```
void UCustomizableObjectNodeStaticMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 84–151

```
87 Если (UCustomizableObjectNodeRemapPinsByNameDefaultPin* RemapPinsCustom = Cast<UCustomizableObjectNodeRemapPinsByNameDefaultPin>(RemapPins))
89   Записывает в RemapPinsCustom->DefaultPin значение DefaultPin.Get()
92 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
94 Если (UE::Mutable::Private::LoadObject(StaticMesh))
96   Объявляет — const int32 NumLODs = StaticMesh->GetRenderData()->LODResources.Num();
98   Вызывает LODs.Reset(NumLODs)
99   Вызывает LODs.SetNum(NumLODs)
100   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
102     Объявляет — const int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections.Num();
104     Вызывает LODs[LODIndex].Materials.Reset(NumMaterials)
105     Вызывает LODs[LODIndex].Materials.SetNum(NumMaterials)
106     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
108       Объявляет — UMaterialInterface* MaterialInterface = 0;
109       Объявляет — int32 StaticMeshMaterialIndex = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[MaterialIndex].MaterialIndex;
110       Если (StaticMeshMaterialIndex >= 0 && StaticMeshMaterialIndex < StaticMesh->GetStaticMaterials().Num())
112         Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[StaticMeshMaterialIndex].MaterialInterface
115       Объявляет — FString MaterialName = TEXT("Unnamed Material");
116       Если (MaterialInterface)
118         Записывает в MaterialName значение MaterialInterface->GetName()
120       Записывает в LODs[LODIndex].Materials[MaterialIndex].Name значение MaterialName
123       Объявляет — const FString MeshName = MaterialName + TEXT(" Mesh");
124       Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Output, Schema->PC_Mesh, FName(*MeshName), FText::FromString(MeshName));
125       Вызывает LODs[LODIndex].Materials[MaterialIndex].MeshPinRef.SetPin(Pin)
128       Если (MaterialInterface)
130         Объявляет — UMaterial* Material = MaterialInterface->GetMaterial();
132         Объявляет — TArray<FMaterialParameterInfo> ImageNames;
133         Объявляет — TArray<FGuid> ImageIds;
134         Вызывает Material->GetAllTextureParameterInfo(ImageNames, ImageIds)
135         Цикл — for (int32 ImageIndex = 0; ImageIndex < ImageNames.Num(); ++ImageIndex)
137           Объявляет — FString ImageName = ImageNames[ImageIndex].Name.ToString();
138           Записывает в Pin значение CustomCreatePin(EGPD_Output, Schema->PC_Texture, *ImageName, FText::FromString(ImageName))
139           Вызывает LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef.Add(Pin)
145   Записывает в DefaultPin значение FEdGraphPinReference()
147 Иначе
149   Записывает в DefaultPin значение CustomCreatePin(EGPD_Output, Schema->PC_Mesh, FName(STATIC_MESH_PIN_NAME), FText::FromString(STATIC_MESH_PIN_NAME))
```

<a id="sym-522903"></a>

## UCustomizableObjectNodeStaticMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 154 · function

```
FText UCustomizableObjectNodeStaticMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 154–167

```
156 Если (UE::Mutable::Private::LoadObject(StaticMesh))
158   Объявляет — FFormatNamedArguments Args;
159   Вызывает Args.Add(TEXT("MeshName"), FText::FromString(StaticMesh->GetName()))
161   Возвращает FText::Format(LOCTEXT("StaticMesh_Title", "{MeshName}\nStatic Mesh"), Args)
163 Иначе
165   Возвращает LOCTEXT("Static_Mesh", "Static Mesh")
```

<a id="sym-522904"></a>

## UCustomizableObjectNodeStaticMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 170 · function

```
FLinearColor UCustomizableObjectNodeStaticMesh::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_StaticMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_StaticMesh)
```

<a id="sym-522905"></a>

## UCustomizableObjectNodeStaticMesh::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 176 · function

```
UTexture2D * UCustomizableObjectNodeStaticMesh::FindTextureForPin(const UEdGraphPin * Pin) const
```

AST · строки 176–215

```
178 Если (!UE::Mutable::Private::LoadObject(StaticMesh))
180   Возвращает 0
183 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
185   Цикл — for (int32 MaterialIndex = 0; MaterialIndex<LODs[LODIndex].Materials.Num(); ++MaterialIndex)
187     Объявляет — UMaterialInterface* MaterialInterface = 0;
188     Объявляет — int32 StaticMeshMaterialIndex = -1;
189     Если (StaticMesh->GetRenderData()->LODResources.Num() > LODIndex && StaticMesh->GetRenderData()->LODResources[LODIndex].Sections.Num()>MaterialIndex)
191       Записывает в StaticMeshMaterialIndex значение StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[MaterialIndex].MaterialIndex
194     Если (StaticMeshMaterialIndex >= 0 && StaticMeshMaterialIndex < StaticMesh->GetStaticMaterials().Num() )
196       Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[ StaticMeshMaterialIndex ].MaterialInterface
199     Если (MaterialInterface)
201       Цикл — for (int32 ImageIndex = 0; ImageIndex < LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef.Num(); ++ImageIndex)
203         Если (LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef[ImageIndex].Get() == Pin)
205           Объявляет — UTexture* Texture=nullptr;
206           Вызывает MaterialInterface->GetTextureParameterValue( Pin?Pin->PinName:FName(), Texture)
207           Возвращает Cast<UTexture2D>(Texture)
214 Возвращает 0
```

<a id="sym-522906"></a>

## UCustomizableObjectNodeStaticMesh::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 218 · function

```
TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeStaticMesh::GetLayouts(const UEdGraphPin & OutPin) const
```

AST · строки 218–222

```
220 Объявляет — TArray<UCustomizableObjectLayout*> Result;
221 Возвращает Result
```

<a id="sym-522907"></a>

## UCustomizableObjectNodeStaticMesh::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 225 · function

```
TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeStaticMesh::GetMesh() const
```

AST · строки 225–228

```
227 Возвращает StaticMesh
```

<a id="sym-522908"></a>

## UCustomizableObjectNodeStaticMesh::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 231 · function

```
UEdGraphPin * UCustomizableObjectNodeStaticMesh::GetMeshPin(const int32 LODIndex,const int32 SectionIndex) const
```

AST · строки 231–243

```
233 Если (LODIndex < LODs.Num())
235   Если (const FCustomizableObjectNodeStaticMeshLOD& LOD = LODs[LODIndex]; SectionIndex < LOD.Materials.Num())
238     Возвращает LOD.Materials[SectionIndex].MeshPinRef.Get()
242 Возвращает nullptr
```

<a id="sym-522909"></a>

## UCustomizableObjectNodeStaticMesh::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 246 · function

```
bool UCustomizableObjectNodeStaticMesh::IsPinRelevant(const UEdGraphPin * Pin) const
```

AST · строки 246–256

```
248 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
250 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
252   Возвращает Pin->PinType.PinCategory == Schema->PC_Mesh
255 Возвращает false
```

<a id="sym-522910"></a>

## UCustomizableObjectNodeStaticMesh::CreateRemapPinsByName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 259 · function

```
UCustomizableObjectNodeRemapPinsByName * UCustomizableObjectNodeStaticMesh::CreateRemapPinsByName() const
```

AST · строки 259–262

```
261 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByNameDefaultPin>()
```

<a id="sym-522911"></a>

## UCustomizableObjectNodeStaticMesh::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 265 · function

```
bool UCustomizableObjectNodeStaticMesh::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–268

```
267 Возвращает true
```

<a id="sym-522912"></a>

## UCustomizableObjectNodeStaticMesh::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 271 · function

```
bool UCustomizableObjectNodeStaticMesh::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 271–341

```
273 Объявляет — bool Result = false;
275 Если (UE::Mutable::Private::LoadObject(StaticMesh))
277   Объявляет — const int32 LODCount = StaticMesh->GetRenderData()->LODResources.Num();
278   Если (LODs.Num() != LODCount)
280     Записывает в Result значение true
283   Цикл — for (int32 LODIndex = 0; !Result && LODIndex < LODs.Num(); ++LODIndex)
285     Объявляет — const int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections.Num();
286     Если (LODs[LODIndex].Materials.Num() != NumMaterials)
288       Записывает в Result значение true
291     Цикл — for (int32 MaterialIndex = 0; !Result && MaterialIndex < NumMaterials; ++MaterialIndex)
293       Объявляет — UMaterialInterface* MaterialInterface = nullptr;
294       Объявляет — int32 SkeletalMeshMaterialIndex = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[MaterialIndex].MaterialIndex;
295       Если (SkeletalMeshMaterialIndex >= 0 && SkeletalMeshMaterialIndex < StaticMesh->GetStaticMaterials().Num())
297         Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[SkeletalMeshMaterialIndex].MaterialInterface
300       Если (MaterialInterface)
307         Объявляет — UMaterial* Material = MaterialInterface->GetMaterial();
309         Объявляет — TArray<FMaterialParameterInfo> ImageInfos;
310         Объявляет — TArray<FGuid> ImageIds;
311         Вызывает Material->GetAllTextureParameterInfo(ImageInfos, ImageIds)
313         Если (LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef.Num() != ImageInfos.Num())
315           Записывает в Result значение true
316           Выходит из ближайшего цикла или switch — break;
319         Цикл — for (int32 ImageIndex = 0; ImageIndex < ImageInfos.Num(); ++ImageIndex)
321           Объявляет — const FString ImagePinName = LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef[ImageIndex].Get()->GetName();
322           Если (!ImagePinName.Contains(ImageInfos[ImageIndex].Name.ToString()))
324             Записывает в Result значение true
325             Выходит из ближайшего цикла или switch — break;
334 Если (!Result && bHasCompilerMessage)
336   Вызывает RemoveWarnings()
337   Вызывает GetGraph()->NotifyGraphChanged()
340 Возвращает Result
```

<a id="sym-522913"></a>

## UCustomizableObjectNodeStaticMesh::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 344 · function

```
FString UCustomizableObjectNodeStaticMesh::GetRefreshMessage() const
```

AST · строки 344–347

```
346 Возвращает "Node data outdated. Please refresh node."
```

<a id="sym-522914"></a>

## UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 350 · function

```
void UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 350–449

```
352 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
354 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixStaticMeshNodeLODMaterialDataInvalidation2)
356   Если (!UE::Mutable::Private::LoadObject(StaticMesh))
358     Завершает вызов без значения
362   Если (DefaultPin.Get() == nullptr)
364     Объявляет — bool bInvalidMeshPinReferenceFound = false;
365     Перебор — for (const FCustomizableObjectNodeStaticMeshLOD& LODData : LODs)
368       Если (LODData.Materials.IsValidIndex(0) && LODData.Materials[0].MeshPinRef.Get() == nullptr)
370         Записывает в bInvalidMeshPinReferenceFound значение true
371         Выходит из ближайшего цикла или switch — break;
376     Если (!bInvalidMeshPinReferenceFound)
378       Завершает вызов без значения
385   Вызывает FixupReconstructPins(NewObject<UCustomizableObjectNodeRemapPinsByNameDefaultPin>(), [&](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action) { // Generate the pins again so we get non default pins and valid info into the LODs array if (StaticMesh->HasValidRenderData(false, INDEX_NONE)) { // Make the first mesh pin the default one if the DefaultPin was already set (no LOD pins were present before) if (UCustomizableObjectNodeRemapPinsByNameDefaultPin* RemapPinsCustom = Cast<UCustomizableObjectNodeRemapPinsByNameDefaultPin>(Action)) { RemapPinsCustom->DefaultPin = DefaultPin.Get(); } const int32 NumLODs = StaticMesh->GetRenderData()->LODResources.Num(); LODs.Reset(NumLODs); LODs.SetNum(NumLODs); for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex) { const int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections.Num(); LODs[LODIndex].Materials.Reset(NumMaterials); LODs[LODIndex].Materials.SetNum(NumMaterials); for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex) { UMaterialInterface* MaterialInterface = nullptr; const int32 StaticMeshMaterialIndex = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[MaterialIndex].MaterialIndex; if (StaticMeshMaterialIndex >= 0 && StaticMeshMaterialIndex < StaticMesh->GetStaticMaterials().Num()) { MaterialInterface = StaticMesh->GetStaticMaterials()[StaticMeshMaterialIndex].MaterialInterface; } FString MaterialName = TEXT("Unnamed Material"); if (MaterialInterface) { MaterialName = MaterialInterface->GetName(); } LODs[LODIndex].Materials[MaterialIndex].Name = MaterialName; // Mesh const FString MeshName = MaterialName + TEXT(" Mesh"); UEdGraphPin* Pin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh, FName(*MeshName), FText::FromString(MeshName)); LODs[LODIndex].Materials[MaterialIndex].MeshPinRef.SetPin(Pin); // Images if (MaterialInterface) { if (const UMaterial* Material = MaterialInterface->GetMaterial()) { TArray<FMaterialParameterInfo> ImageNames; TArray<FGuid> ImageIds; Material->GetAllTextureParameterInfo(ImageNames, ImageIds); for (int32 ImageIndex = 0; ImageIndex < ImageNames.Num(); ++ImageIndex) { FString ImageName = ImageNames[ImageIndex].Name.ToString(); Pin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, *ImageName, FText::FromString(ImageName)); LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef.Add(Pin); } } } } } } })
```

<a id="sym-522915"></a>

## UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup::__anona50b787d0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 386 · function

```
UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup::__anona50b787d0102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action)
```

Лямбда AST · строки 386–447

```
385 Захват лямбды — [&]
389 Если (StaticMesh->HasValidRenderData(false, INDEX_NONE))
392   Если (UCustomizableObjectNodeRemapPinsByNameDefaultPin* RemapPinsCustom = Cast<UCustomizableObjectNodeRemapPinsByNameDefaultPin>(Action))
394     Записывает в RemapPinsCustom->DefaultPin значение DefaultPin.Get()
397   Объявляет — const int32 NumLODs = StaticMesh->GetRenderData()->LODResources.Num();
398   Вызывает LODs.Reset(NumLODs)
399   Вызывает LODs.SetNum(NumLODs)
400   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
402     Объявляет — const int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections.Num();
404     Вызывает LODs[LODIndex].Materials.Reset(NumMaterials)
405     Вызывает LODs[LODIndex].Materials.SetNum(NumMaterials)
406     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
408       Объявляет — UMaterialInterface* MaterialInterface = nullptr;
409       Объявляет — const int32 StaticMeshMaterialIndex = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[MaterialIndex].MaterialIndex;
410       Если (StaticMeshMaterialIndex >= 0 && StaticMeshMaterialIndex < StaticMesh->GetStaticMaterials().Num())
412         Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[StaticMeshMaterialIndex].MaterialInterface
415       Объявляет — FString MaterialName = TEXT("Unnamed Material");
416       Если (MaterialInterface)
418         Записывает в MaterialName значение MaterialInterface->GetName()
420       Записывает в LODs[LODIndex].Materials[MaterialIndex].Name значение MaterialName
423       Объявляет — const FString MeshName = MaterialName + TEXT(" Mesh");
424       Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh, FName(*MeshName), FText::FromString(MeshName));
425       Вызывает LODs[LODIndex].Materials[MaterialIndex].MeshPinRef.SetPin(Pin)
428       Если (MaterialInterface)
430         Если (const UMaterial* Material = MaterialInterface->GetMaterial())
432           Объявляет — TArray<FMaterialParameterInfo> ImageNames;
433           Объявляет — TArray<FGuid> ImageIds;
435           Вызывает Material->GetAllTextureParameterInfo(ImageNames, ImageIds)
436           Цикл — for (int32 ImageIndex = 0; ImageIndex < ImageNames.Num(); ++ImageIndex)
438             Объявляет — FString ImageName = ImageNames[ImageIndex].Name.ToString();
439             Записывает в Pin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, *ImageName, FText::FromString(ImageName))
440             Вызывает LODs[LODIndex].Materials[MaterialIndex].ImagePinsRef.Add(Pin)
```

<a id="sym-522916"></a>

## UCustomizableObjectNodeStaticMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 453 · function

```
FText UCustomizableObjectNodeStaticMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Static_Mesh_Tooltip", "Static Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает LOCTEXT("Static_Mesh_Tooltip", "Static Mesh")
```

<a id="sym-522917"></a>

## UCustomizableObjectNodeStaticMesh::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 459 · function

```
void UCustomizableObjectNodeStaticMesh::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

AST · строки 459–500

```
461 Записывает в OutLODIndex значение INDEX_NONE
462 Записывает в OutSectionIndex значение INDEX_NONE
464 Если (UE::Mutable::Private::LoadObject(StaticMesh))
466   Цикл — for (OutLODIndex = 0; OutLODIndex < LODs.Num(); ++OutLODIndex)
468     Объявляет — const FCustomizableObjectNodeStaticMeshLOD& LOD = LODs[OutLODIndex];
470     Цикл — for (OutSectionIndex = 0; OutSectionIndex < LOD.Materials.Num(); ++OutSectionIndex)
472       Объявляет — const FCustomizableObjectNodeStaticMeshMaterial& Material = LOD.Materials[OutSectionIndex];
475       Если (Material.LayoutPinRef.Get() == &Pin)
477         Завершает вызов без значения
481       Если (Material.MeshPinRef.Get() == &Pin)
483         Завершает вызов без значения
487       Цикл — for (int32 ImageIndex = 0; ImageIndex < Material.ImagePinsRef.Num(); ++ImageIndex)
489         Если (Material.ImagePinsRef[ImageIndex].Get() == &Pin)
491           Завершает вызов без значения
497   Вызывает check(false)
```

<a id="sym-522918"></a>

## UCustomizableObjectNodeStaticMesh::GetMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 503 · function

```
UMaterialInterface * UCustomizableObjectNodeStaticMesh::GetMaterialFor(const UEdGraphPin * Pin) const
```

AST · строки 503–522

```
505 Если (UE::Mutable::Private::LoadObject(StaticMesh))
507   Вызывает check(Pin)
508   Объявляет — int32 LODIndex;
509   Объявляет — int32 SectionIndex;
510   Вызывает GetPinSection(*Pin, LODIndex, SectionIndex)
512   Объявляет — const int32 MaterialIndex = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections[SectionIndex].MaterialIndex;
514   Если (const TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials(); StaticMaterials.IsValidIndex(MaterialIndex))
517     Возвращает StaticMaterials[MaterialIndex].MaterialInterface
521 Возвращает nullptr
```

<a id="sym-522919"></a>

## UCustomizableObjectNodeStaticMesh::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 525 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeStaticMesh::CreateVisualWidget()
```

AST · строки 525–533

```
527 Объявляет — TSharedPtr<SGraphNodeStaticMesh> GraphNode;
528 Вызывает SAssignNew(GraphNode, SGraphNodeStaticMesh, this)
530 Записывает в GraphNodeStaticMesh значение GraphNode
532 Возвращает GraphNode
```

<a id="sym-522920"></a>

## SGraphNodeStaticMesh::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 536 · function

```
void SGraphNodeStaticMesh::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 536–559

```
538 Записывает в NodeStaticMesh значение Cast< UCustomizableObjectNodeStaticMesh >(InGraphNode)
539 Вызывает UE::Mutable::Private::LoadObject(NodeStaticMesh->StaticMesh)
541 Записывает в WidgetSize значение 128.0f
542 Записывает в ThumbnailSize значение 128
544 Объявляет — TSharedPtr<FCustomizableObjectEditor> Editor = StaticCastSharedPtr< FCustomizableObjectEditor >(NodeStaticMesh->GetGraphEditor());
547 Записывает в AssetThumbnailPool значение MakeShareable(new FAssetThumbnailPool(32))
548 Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(NodeStaticMesh->StaticMesh.Get(), ThumbnailSize, ThumbnailSize, AssetThumbnailPool))
550 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
551 Объявляет — FSinglePropertyParams SingleDetails;
552 Записывает в SingleDetails.NamePlacement значение EPropertyNamePlacement::Hidden
553 Записывает в SingleDetails.NotifyHook значение Editor.Get()
554 Записывает в SingleDetails.bHideAssetThumbnail значение true
556 Записывает в StaticMeshSelector значение PropPlugin.CreateSingleProperty(NodeStaticMesh, GET_MEMBER_NAME_STRING_CHECKED(UCustomizableObjectNodeStaticMesh, StaticMesh), SingleDetails)
558 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-522921"></a>

## SGraphNodeStaticMesh::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 562 · function

```
void SGraphNodeStaticMesh::UpdateGraphNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-522922"></a>

## SGraphNodeStaticMesh::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 568 · function

```
void SGraphNodeStaticMesh::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 568–591

```
570 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeStaticMesh::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-522923"></a>

## SGraphNodeStaticMesh::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 594 · function

```
void SGraphNodeStaticMesh::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 594–631

```
596 Операция — LeftNodeBox->AddSlot() .AutoHeight() .MaxHeight(WidgetSize) .Padding(10.0f, 10.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(ExpressionPreviewVisibility()) + SHorizontalBox::Slot() .MaxWidth(WidgetSize) .Padding(5.0f, 5.0f, 5.0f, 5.0f) [ AssetThumbnail->MakeThumbnailWidget() ] ]
612 Если (StaticMeshSelector.IsValid())
614   Операция — LeftNodeBox->AddSlot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(ExpressionPreviewVisibility()) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 5.0f, 5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ StaticMeshSelector.ToSharedRef() ] ]
```

<a id="sym-522924"></a>

## SGraphNodeStaticMesh::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 634 · function

```
void SGraphNodeStaticMesh::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 634–638

```
636 Записывает в NodeStaticMesh->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
637 Вызывает UpdateGraphNode()
```

<a id="sym-522925"></a>

## SGraphNodeStaticMesh::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 641 · function

```
ECheckBoxState SGraphNodeStaticMesh::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeStaticMesh->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 641–644

```
643 Возвращает NodeStaticMesh->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-522926"></a>

## SGraphNodeStaticMesh::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 647 · function

```
const FSlateBrush * SGraphNodeStaticMesh::GetExpressionPreviewArrow() const
```

AST · строки 647–650

```
649 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeStaticMesh->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-522927"></a>

## SGraphNodeStaticMesh::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.cpp, строка 653 · function

```
EVisibility SGraphNodeStaticMesh::ExpressionPreviewVisibility() const
```

Выбирает возвращаемое выражение по условию NodeStaticMesh->bCollapsed. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 653–656

```
655 Возвращает NodeStaticMesh->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-522928"></a>

## SGraphNodeStaticMesh::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 35 · function

```
SGraphNodeStaticMesh::SLATE_BEGIN_ARGS(SGraphNodeStaticMesh)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-522929"></a>

## SGraphNodeStaticMesh::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 36 · prototype

```
SGraphNodeStaticMesh::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-522930"></a>

## SGraphNodeStaticMesh::SGraphNodeStaticMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 38 · function

```
SGraphNodeStaticMesh::SGraphNodeStaticMesh()
```

AST · строки 38–38

```
38 Инициализирует — : SCustomizableObjectNode()
38 Пустое тело функции.
```

<a id="sym-522931"></a>

## SGraphNodeStaticMesh::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 41 · prototype

```
void SGraphNodeStaticMesh::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0523.md#sym-522920)

Комментарий исходника

```
Builds the SGraphNodeStaticMesh when needed
```

<a id="sym-522932"></a>

## SGraphNodeStaticMesh::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 44 · prototype

```
void SGraphNodeStaticMesh::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0523.md#sym-522921)

Комментарий исходника

```
Calls the needed functions to build the SGraphNode widgets
```

<a id="sym-522933"></a>

## SGraphNodeStaticMesh::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 47 · prototype

```
void SGraphNodeStaticMesh::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0523.md#sym-522922)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-522934"></a>

## SGraphNodeStaticMesh::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 48 · prototype

```
void SGraphNodeStaticMesh::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0523.md#sym-522923)

<a id="sym-522935"></a>

## SGraphNodeStaticMesh::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 49 · function

```
bool SGraphNodeStaticMesh::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-522936"></a>

## SGraphNodeStaticMesh::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 52 · prototype

```
void SGraphNodeStaticMesh::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0523.md#sym-522924)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-522937"></a>

## SGraphNodeStaticMesh::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 53 · prototype

```
ECheckBoxState SGraphNodeStaticMesh::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522925)

<a id="sym-522938"></a>

## SGraphNodeStaticMesh::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 54 · prototype

```
const FSlateBrush * SGraphNodeStaticMesh::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522926)

<a id="sym-522939"></a>

## SGraphNodeStaticMesh::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 55 · prototype

```
EVisibility SGraphNodeStaticMesh::ExpressionPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522927)

<a id="sym-522940"></a>

## FCustomizableObjectNodeStaticMeshMaterial::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 83 · prototype

```
FCustomizableObjectNodeStaticMeshMaterial::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-522941"></a>

## FCustomizableObjectNodeStaticMeshLOD::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 111 · prototype

```
FCustomizableObjectNodeStaticMeshLOD::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-522942"></a>

## UCustomizableObjectNodeStaticMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 136 · prototype

```
UE_API void UCustomizableObjectNodeStaticMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522900)

Комментарий исходника

```
UObject interface.
```

<a id="sym-522943"></a>

## UCustomizableObjectNodeStaticMesh::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 137 · prototype

```
UE_API void UCustomizableObjectNodeStaticMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0523.md#sym-522901)

<a id="sym-522944"></a>

## UCustomizableObjectNodeStaticMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 140 · prototype

```
UE_API FText UCustomizableObjectNodeStaticMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522903)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-522945"></a>

## UCustomizableObjectNodeStaticMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 141 · prototype

```
FLinearColor UCustomizableObjectNodeStaticMesh::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522904)

<a id="sym-522946"></a>

## UCustomizableObjectNodeStaticMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 142 · prototype

```
UE_API FText UCustomizableObjectNodeStaticMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522916)

<a id="sym-522947"></a>

## UCustomizableObjectNodeStaticMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 145 · prototype

```
UE_API void UCustomizableObjectNodeStaticMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522902)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522948"></a>

## UCustomizableObjectNodeStaticMesh::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 146 · function

```
bool UCustomizableObjectNodeStaticMesh::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–146

```
146 Возвращает true
```

<a id="sym-522949"></a>

## UCustomizableObjectNodeStaticMesh::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 147 · prototype

```
UE_API bool UCustomizableObjectNodeStaticMesh::IsPinRelevant(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522909)

<a id="sym-522950"></a>

## UCustomizableObjectNodeStaticMesh::CreateRemapPinsByName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 148 · prototype

```
UE_API UCustomizableObjectNodeRemapPinsByName * UCustomizableObjectNodeStaticMesh::CreateRemapPinsByName() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522910)

<a id="sym-522951"></a>

## UCustomizableObjectNodeStaticMesh::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 149 · prototype

```
UE_API bool UCustomizableObjectNodeStaticMesh::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522911)

<a id="sym-522952"></a>

## UCustomizableObjectNodeStaticMesh::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 150 · prototype

```
UE_API bool UCustomizableObjectNodeStaticMesh::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522912)

<a id="sym-522953"></a>

## UCustomizableObjectNodeStaticMesh::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 151 · prototype

```
UE_API FString UCustomizableObjectNodeStaticMesh::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522913)

<a id="sym-522954"></a>

## UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 152 · prototype

```
UE_API void UCustomizableObjectNodeStaticMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522914)

<a id="sym-522955"></a>

## UCustomizableObjectNodeStaticMesh::FindTextureForPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 155 · prototype

```
UE_API UTexture2D * UCustomizableObjectNodeStaticMesh::FindTextureForPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522905)

Комментарий исходника

```
UCustomizableObjectNodeMesh interface
```

<a id="sym-522956"></a>

## UCustomizableObjectNodeStaticMesh::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 156 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeStaticMesh::GetLayouts(const UEdGraphPin & OutPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522906)

<a id="sym-522957"></a>

## UCustomizableObjectNodeStaticMesh::GetMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 157 · prototype

```
UE_API TSoftObjectPtr<UStreamableRenderAsset> UCustomizableObjectNodeStaticMesh::GetMesh() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522907)

<a id="sym-522958"></a>

## UCustomizableObjectNodeStaticMesh::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 158 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeStaticMesh::GetMeshPin(int32 LOD,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522908)

<a id="sym-522959"></a>

## UCustomizableObjectNodeStaticMesh::GetPinSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 159 · prototype

```
UE_API void UCustomizableObjectNodeStaticMesh::GetPinSection(const UEdGraphPin & Pin,int32 & OutLODIndex,int32 & OutSectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522917)

<a id="sym-522960"></a>

## UCustomizableObjectNodeStaticMesh::GetMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 162 · prototype

```
UE_API UMaterialInterface * UCustomizableObjectNodeStaticMesh::GetMaterialFor(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522918)

Комментарий исходника

```
Returns the material associated to the given output pin.
```

<a id="sym-522961"></a>

## UCustomizableObjectNodeStaticMesh::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticMesh.h, строка 165 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeStaticMesh::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0523.md#sym-522919)

Комментарий исходника

```
Creates the SGraph Node widget for the thumbnail
```

<a id="sym-522962"></a>

## UCustomizableObjectNodeStaticString::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 15 · function

```
FText UCustomizableObjectNodeStaticString::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "StaticStringNodeTitle", "Static String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("StaticStringNodeTitle", "Static String")
```

<a id="sym-522963"></a>

## UCustomizableObjectNodeStaticString::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 21 · function

```
FText UCustomizableObjectNodeStaticString::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "StaticStringNodeTooltip", "Static String Node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("StaticStringNodeTooltip", "Static String Node")
```

<a id="sym-522964"></a>

## UCustomizableObjectNodeStaticString::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 27 · function

```
FLinearColor UCustomizableObjectNodeStaticString::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_String)
```

<a id="sym-522965"></a>

## UCustomizableObjectNodeStaticString::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 33 · function

```
void UCustomizableObjectNodeStaticString::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 33–36

```
35 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Value"), LOCTEXT("Value", "Value"))
```

<a id="sym-522966"></a>

## UCustomizableObjectNodeStaticString::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 39 · function

```
bool UCustomizableObjectNodeStaticString::CanRenamePin(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-522967"></a>

## UCustomizableObjectNodeStaticString::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 45 · function

```
FText UCustomizableObjectNodeStaticString::GetPinEditableName(const UEdGraphPin & Pin) const
```

Возвращает результат FText::FromString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FText::FromString(Value)
```

<a id="sym-522968"></a>

## UCustomizableObjectNodeStaticString::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 51 · function

```
void UCustomizableObjectNodeStaticString::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 51–58

```
53 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeStaticString_SetStringPinEditableNameTransaction", "Change Literal String PinName"));
54 Вызывает Modify()
56 Записывает в Value значение InValue.ToString()
57 Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
```

<a id="sym-522969"></a>

## UCustomizableObjectNodeStaticString::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 61 · function

```
void UCustomizableObjectNodeStaticString::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 61–72

```
63 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
65 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeStaticStringRemoveHiddenInputPin)
67   Если (UEdGraphPin* OldInputPin = FindPin(TEXT("String")))
69     Вызывает CustomRemovePin(*OldInputPin)
```

<a id="sym-522970"></a>

## UCustomizableObjectNodeStaticString::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.cpp, строка 75 · function

```
EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNodeStaticString::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 75–78

```
77 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-522971"></a>

## UCustomizableObjectNodeStaticString::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 18 · prototype

```
FText UCustomizableObjectNodeStaticString::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522962)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-522972"></a>

## UCustomizableObjectNodeStaticString::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 19 · prototype

```
FText UCustomizableObjectNodeStaticString::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522963)

<a id="sym-522973"></a>

## UCustomizableObjectNodeStaticString::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 20 · prototype

```
FLinearColor UCustomizableObjectNodeStaticString::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522964)

<a id="sym-522974"></a>

## UCustomizableObjectNodeStaticString::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 23 · prototype

```
void UCustomizableObjectNodeStaticString::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522965)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-522975"></a>

## UCustomizableObjectNodeStaticString::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 24 · prototype

```
bool UCustomizableObjectNodeStaticString::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522966)

<a id="sym-522976"></a>

## UCustomizableObjectNodeStaticString::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 25 · prototype

```
FText UCustomizableObjectNodeStaticString::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522967)

<a id="sym-522977"></a>

## UCustomizableObjectNodeStaticString::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 26 · prototype

```
void UCustomizableObjectNodeStaticString::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0523.md#sym-522968)

<a id="sym-522978"></a>

## UCustomizableObjectNodeStaticString::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 27 · prototype

```
void UCustomizableObjectNodeStaticString::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522969)

<a id="sym-522979"></a>

## UCustomizableObjectNodeStaticString::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeStaticString.h, строка 28 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNodeStaticString::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522970)

<a id="sym-522980"></a>

## UCustomizableObjectNodeTableRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 40 · function

```
bool UCustomizableObjectNodeTableRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 40–91

```
42 Объявляет — const UCustomizableObjectNodeTableObjectPinData& OldPinData = Node.GetPinData<UCustomizableObjectNodeTableObjectPinData>(OldPin);
43 Объявляет — const UCustomizableObjectNodeTableObjectPinData& NewPinData = Node.GetPinData<UCustomizableObjectNodeTableObjectPinData>(NewPin);
45 Если (OldPin.Direction != NewPin.Direction)
47   Возвращает false
51 Если (OldPinData.StructColumnId.IsValid() && NewPinData.StructColumnId.IsValid())
53   Если (OldPinData.StructColumnId != NewPinData.StructColumnId)
55     Возвращает false
58 Иначе
61   Если (OldPinData.ColumnPropertyName != NewPinData.ColumnPropertyName)
63     Возвращает false
68 Если (OldPin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture || OldPin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
71   Возвращает true
75 Если (OldPin.PinType != NewPin.PinType)
77   Возвращает false
80 Если (OldPin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Mesh)
82   Объявляет — const UCustomizableObjectNodeTableMeshPinData& OldMeshPinData = Node.GetPinData<UCustomizableObjectNodeTableMeshPinData>(OldPin);
83   Объявляет — const UCustomizableObjectNodeTableMeshPinData& NewMeshPinData = Node.GetPinData<UCustomizableObjectNodeTableMeshPinData>(NewPin);
86   Возвращает OldMeshPinData.LOD == NewMeshPinData.LOD && OldMeshPinData.Material == NewMeshPinData.Material
90 Возвращает true
```

<a id="sym-522981"></a>

## UCustomizableObjectNodeTableRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 94 · function

```
void UCustomizableObjectNodeTableRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 94–116

```
96 Перебор — for (UEdGraphPin* OldPin : OldPins)
98   Объявляет — bool bFound = false;
100   Перебор — for (UEdGraphPin* NewPin : NewPins)
102     Если (Equal(Node, *OldPin, *NewPin))
104       Записывает в bFound значение true
106       Вызывает PinsToRemap.Add(OldPin, NewPin)
107       Выходит из ближайшего цикла или switch — break;
111   Если (!bFound && OldPin->LinkedTo.Num())
113     Вызывает PinsToOrphan.Add(OldPin)
```

<a id="sym-522982"></a>

## UCustomizableObjectNodeTable::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 131 · function

```
void UCustomizableObjectNodeTable::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 131–339

```
133 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
135 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddedTableNodesTextureMode)
137   Перебор — for (UEdGraphPin* Pin : Pins)
139     Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
141       Объявляет — UCustomizableObjectNodeTableObjectPinData* OldPinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(*(Pin)));
142       Объявляет — UCustomizableObjectNodeTableImagePinData* NewPinData = NewObject<UCustomizableObjectNodeTableImagePinData>(this);
144       Если (OldPinData && NewPinData)
146         Записывает в NewPinData->ColumnName_DEPRECATED значение OldPinData->ColumnName_DEPRECATED
147         Записывает в NewPinData->ImageMode значение ETableTextureType::MUTABLE_TEXTURE
150       Вызывает AddPinData(*Pin, *NewPinData)
156 Если (CustomizableObjectCustomVersion < FCustomizableObjectCustomVersion::AddedColumnIdDataToTableNodePins)
158   Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
160   Если (TableStruct)
162     Перебор — for (UEdGraphPin* Pin : Pins)
164       Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(*(Pin)));
167       Если (!PinData)
169         Записывает в PinData значение NewObject<UCustomizableObjectNodeTableObjectPinData>(this)
170         Записывает в PinData->ColumnName_DEPRECATED значение Pin->PinFriendlyName.ToString()
172         Вызывает AddPinData(*Pin, *PinData)
175       Объявляет — FProperty* ColumnProperty = FindTableProperty(FName(*PinData->ColumnName_DEPRECATED));
177       Если (!ColumnProperty)
179         Переходит к следующей итерации — continue;
182       Объявляет — FGuid ColumnPropertyId = FStructureEditorUtils::GetGuidForProperty(ColumnProperty);
183       Записывает в PinData->StructColumnId значение ColumnPropertyId
186       Если (UCustomizableObjectNodeTableMeshPinData* MeshPinData = Cast<UCustomizableObjectNodeTableMeshPinData>(GetPinData(*(Pin))))
188         Если (!MeshPinData->AnimInstanceColumnName_DEPRECATED.IsEmpty())
190           Объявляет — FTableNodeColumnData NewColumnData;
191           Записывает в NewColumnData.AnimInstanceColumnName значение MeshPinData->AnimInstanceColumnName_DEPRECATED
192           Записывает в NewColumnData.AnimSlotColumnName значение MeshPinData->AnimSlotColumnName_DEPRECATED
193           Записывает в NewColumnData.AnimTagColumnName значение MeshPinData->AnimTagColumnName_DEPRECATED
195           Вызывает ColumnDataMap_DEPRECATED.Add(ColumnPropertyId, NewColumnData)
202 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeTablePinViewer)
204   Перебор — for (UEdGraphPin* Pin : GetAllPins())
206     Если (UCustomizableObjectNodeTableImagePinData* ImagePinData = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(*Pin)))
208       Записывает в ImagePinData->NodeTable значение this
213 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixAutomaticBlocksStrategyLegacyNodes)
215   Перебор — for (UEdGraphPin* Pin : GetAllPins())
217     Если (UCustomizableObjectNodeTableMeshPinData* MeshPinData = Cast<UCustomizableObjectNodeTableMeshPinData>(GetPinData(*Pin)))
219       Перебор — for (UCustomizableObjectLayout* Layout : MeshPinData->Layouts)
221         Если (Layout)
223           Записывает в Layout->AutomaticBlocksStrategy значение ECustomizableObjectLayoutAutomaticBlocksStrategy::Ignore
230 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SetDisplayNamePropertyAsPinNameOfTableNodes)
232   Объявляет — TObjectPtr<UScriptStruct> LoadedStructure = UE::Mutable::Private::LoadObject(Structure);
233   Если (LoadedStructure)
235     Вызывает ConditionalPostLoadReference(*LoadedStructure)
238   Объявляет — TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table);
239   Если (LoadedTable)
241     Вызывает ConditionalPostLoadReference(*LoadedTable)
245   Объявляет — const UUserDefinedStruct* UserStruct = Cast<UUserDefinedStruct>(GetTableNodeStruct());
247   Если (UserStruct)
249     Перебор — for (UEdGraphPin* Pin : Pins)
251       Если (!Pin)
253         Переходит к следующей итерации — continue;
256       Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(*Pin));
258       Если (!PinData)
260         Переходит к следующей итерации — continue;
263       Если (const FProperty* Property = FStructureEditorUtils::GetPropertyByGuid(UserStruct, PinData->StructColumnId))
266         Записывает в PinData->ColumnPropertyName значение Property->GetAuthoredName()
267         Записывает в PinData->ColumnDisplayName значение Property->GetDisplayNameText().ToString()
269         Если (ColumnDataMap_DEPRECATED.Contains(PinData->StructColumnId))
271           Объявляет — const FTableNodeColumnData* ColumnData = ColumnDataMap_DEPRECATED.Find(PinData->StructColumnId);
272           Вызывает PinColumnDataMap.Add(PinData->ColumnDisplayName, *ColumnData)
277       Иначе
279         Вызывает UE_LOGF(LogTemp, Warning, "BackwardCompatibleFixUp Problem: Property doesn't exist")
285 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TableNoneOptionsMovedToUnrealCode)
288   Записывает в bUseMaterialColor значение bAddNoneOption
291 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddedTableNodeCompilationFilters)
293   Если (bDisableCheckedRows_DEPRECATED)
295     Объявляет — TObjectPtr<UScriptStruct> LoadedStructure = UE::Mutable::Private::LoadObject(Structure);
296     Если (LoadedStructure)
298       Вызывает ConditionalPostLoadReference(*LoadedStructure)
301     Объявляет — TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table);
302     Если (LoadedTable)
304       Вызывает ConditionalPostLoadReference(*LoadedTable)
307     Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
308     Объявляет — FBoolProperty* BoolProperty = nullptr;
310     Цикл — for (TFieldIterator<FProperty> PropertyIt(TableStruct); PropertyIt; ++PropertyIt)
312       Записывает в BoolProperty значение CastField<FBoolProperty>(*PropertyIt)
314       Если (BoolProperty)
316         Записывает в CompilationFilterColumn_DEPRECATED значение FName(*BoolProperty->GetDisplayNameText().ToString())
317         Вызывает CompilationFilters_DEPRECATED.Add("false")
320         Выходит из ближайшего цикла или switch — break;
327 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TableNodeCompilationFilterArray)
329   Если (!CompilationFilterColumn_DEPRECATED.IsNone())
331     Вызывает CompilationFilterOptions.Add({ CompilationFilterColumn_DEPRECATED, CompilationFilters_DEPRECATED, FilterOperationType_DEPRECATED })
335 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SetDisplayNamePropertyAsPinNameOfTableNodes2)
337   Вызывает BackwardsCompatibleFixup(FCustomizableObjectCustomVersion::SetDisplayNamePropertyAsPinNameOfTableNodes)
```

<a id="sym-522983"></a>

## UCustomizableObjectNodeTable::PreEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 342 · function

```
void UCustomizableObjectNodeTable::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 342–353

```
344 Вызывает Super::PreEditChange(PropertyAboutToChange)
346 Объявляет — TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table);
348 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTable, Table) && LoadedTable)
351   Вызывает LoadedTable->OnDataTableChanged().Remove(OnTableChangedDelegateHandle)
```

<a id="sym-522984"></a>

## UCustomizableObjectNodeTable::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 356 · function

```
FText UCustomizableObjectNodeTable::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 356–384

```
358 Объявляет — FFormatNamedArguments Args;
359 Вызывает Args.Add(TEXT("ParamName"), FText::FromString(ParameterName))
361 Если (TitleType == ENodeTitleType::ListView)
363   Возвращает LOCTEXT("Mutable_Table_Title", "Table")
365 Иначе
365   Если (TitleType == ENodeTitleType::EditableTitle)
367     Возвращает FText::Format(LOCTEXT("TableNode_EditableTitle", "{ParamName}"), Args)
369   Иначе
371     Если (TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table))
373       Вызывает Args.Add(TEXT("TableName"), FText::FromString(LoadedTable->GetName()))
374       Возвращает FText::Format(LOCTEXT("TableNode_Title_DataTable", "{ParamName}\n{TableName} - Data Table"), Args)
376     Иначе
376       Если (TObjectPtr<UScriptStruct> LoadedStructure = UE::Mutable::Private::LoadObject(Structure))
378         Вызывает Args.Add(TEXT("StructureName"), FText::FromString(LoadedStructure->GetName()))
379         Возвращает FText::Format(LOCTEXT("TableNode_Title_ScriptedStruct", "{ParamName}\n{StructureName} - Script Struct"), Args)
383 Возвращает LOCTEXT("Mutable_Table", "Table")
```

<a id="sym-522985"></a>

## UCustomizableObjectNodeTable::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 387 · function

```
FLinearColor UCustomizableObjectNodeTable::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Object)
```

<a id="sym-522986"></a>

## UCustomizableObjectNodeTable::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 393 · function

```
FText UCustomizableObjectNodeTable::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Node_Table_Tooltip", "Represents all the columns of Data Table asset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает LOCTEXT("Node_Table_Tooltip", "Represents all the columns of Data Table asset.")
```

<a id="sym-522987"></a>

## UCustomizableObjectNodeTable::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 399 · function

```
void UCustomizableObjectNodeTable::OnRenameNode(const FString & NewName)
```

AST · строки 399–405

```
401 Если (!NewName.IsEmpty())
403   Записывает в ParameterName значение NewName
```

<a id="sym-522988"></a>

## UCustomizableObjectNodeTable::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 408 · function

```
void UCustomizableObjectNodeTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 408–437

```
410 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
412 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
414 Если (PropertyThatChanged)
416   Если (PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTable, Table) || PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTable, Structure))
418     Записывает в ParamUIMetadataColumn значение NAME_None
419     Записывает в VersionColumn значение NAME_None
420     Вызывает ReconstructNode()
422   Иначе
422     Если (PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTable, TableDataGatheringMode))
424       Если (TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table))
426         Вызывает LoadedTable->OnDataTableChanged().Remove(OnTableChangedDelegateHandle)
429       Записывает в Table значение nullptr
430       Записывает в Structure значение nullptr
432       Вызывает FilterPaths.Empty()
434       Вызывает ReconstructNode()
```

<a id="sym-522989"></a>

## UCustomizableObjectNodeTable::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 440 · function

```
void UCustomizableObjectNodeTable::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 440–755

```
443 Объявляет — TMap<FString, FTableNodeColumnData> AuxOldColumnData = PinColumnDataMap;
444 Вызывает PinColumnDataMap.Reset()
447 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
449 Если (!TableStruct)
451   Завершает вызов без значения
454 Записывает в NumProperties значение GetColumnTitles().Num()
458 Объявляет — TArray<int8> DefaultDataArray;
459 Вызывает DefaultDataArray.SetNumZeroed(TableStruct->GetStructureSize())
460 Вызывает TableStruct->InitializeStruct(DefaultDataArray.GetData())
462 Объявляет — static TArray<TObjectPtr<UClass>> SupportedSoftObjectTypes = { USkeletalMesh::StaticClass(), UStaticMesh::StaticClass(), UTexture2D::StaticClass(), UTexture::StaticClass(), UMaterialInterface::StaticClass(), UPoseAsset::StaticClass() };
471 Объявляет — TArray<UEdGraphPin*> OldPins(Pins);
472 Объявляет — TSet<FString> PinNames;
473 Объявляет — bool bHasRepeatedNames = false;
475 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
477   Объявляет — FProperty* ColumnProperty = *It;
479   Если (!ColumnProperty)
481     Переходит к следующей итерации — continue;
484   Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
486   Объявляет — UEdGraphPin* OutPin = nullptr;
487   Объявляет — FString PinName = ColumnProperty->GetDisplayNameText().ToString();
488   Объявляет — FString PropertyName = ColumnProperty->GetAuthoredName();
489   Объявляет — FGuid PropertyID = FStructureEditorUtils::GetGuidForProperty(ColumnProperty);
492   Если (PinNames.Contains(PinName))
494     Записывает в bHasRepeatedNames значение true
495     Переходит к следующей итерации — continue;
498   Вызывает PinNames.Add(PinName)
500   Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
503     Объявляет — const bool bPotentiallySupportedObject = SoftObjectProperty->PropertyClass && SupportedSoftObjectTypes.ContainsByPredicate([SoftObjectProperty](const TObjectPtr<UClass>& Type) { return SoftObjectProperty->PropertyClass->IsChildOf(Type) || Type->IsChildOf(SoftObjectProperty->PropertyClass); });
508     Если (bPotentiallySupportedObject)
510       Объявляет — UObject* Object = nullptr;
513       Объявляет — uint8* CellData = SoftObjectProperty->ContainerPtrToValuePtr<uint8>(DefaultDataArray.GetData());
515       Если (CellData)
517         Записывает в Object значение UE::Mutable::Private::LoadObject(SoftObjectProperty->GetPropertyValue(CellData))
520       Если (Object)
522         Если (Object->IsA(USkeletalMesh::StaticClass()) || Object->IsA(UStaticMesh::StaticClass()))
524           Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Object))
526             Объявляет — const int NumLODs = SkeletalMesh->GetLODNum();
528             Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
530               Объявляет — int32 NumMaterials = SkeletalMesh->GetImportedModel()->LODModels[LODIndex].Sections.Num();
532               Цикл — for (int32 MatIndex = 0; MatIndex < NumMaterials; ++MatIndex)
534                 Объявляет — FString TableMeshPinName = GenerateSkeletalMeshMutableColumName(PinName, LODIndex, MatIndex);
537                 Объявляет — UCustomizableObjectNodeTableMeshPinData* PinData = NewObject<UCustomizableObjectNodeTableMeshPinData>(this);
538                 Записывает в PinData->ColumnPropertyName значение PropertyName
539                 Записывает в PinData->ColumnDisplayName значение PinName
540                 Записывает в PinData->StructColumnId значение PropertyID
543                 Записывает в PinData->LOD значение LODIndex
544                 Записывает в PinData->Material значение MatIndex
547                 Объявляет — UEdGraphPin* MeshPin = CustomCreatePin(EGPD_Output, Schema->PC_Mesh, FName(*TableMeshPinName), FText::FromString(TableMeshPinName), PinData);
548                 Вызывает MeshPin->SafeSetHidden(false)
549                 Записывает в MeshPin->PinToolTip значение TableMeshPinName
551                 Объявляет — FSkeletalMeshModel* importModel = SkeletalMesh->GetImportedModel();
552                 Если (importModel && importModel->LODModels.Num() > LODIndex)
554                   Объявляет — const uint32 NumberOfUVLayouts = importModel->LODModels[LODIndex].NumTexCoords;
556                   Цикл — for (uint32 LayoutIndex = 0; LayoutIndex < NumberOfUVLayouts; ++LayoutIndex)
558                     Объявляет — UCustomizableObjectLayout* Layout = NewObject<UCustomizableObjectLayout>(this);
559                     Объявляет — FString LayoutName = TableMeshPinName;
561                     Если (NumberOfUVLayouts > 1)
563                       Обновляет LayoutName операцией += с FString::Printf(TEXT(" UV_%d"), LayoutIndex)
566                     Если (Layout)
568                       Вызывает PinData->Layouts.Add(Layout)
570                       Вызывает Layout->SetLayout(LODIndex, MatIndex, LayoutIndex)
571                       Вызывает Layout->SetLayoutName(LayoutName)
579           Иначе
579             Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
581               Если (StaticMesh->GetRenderData()->LODResources.Num())
583                 Объявляет — int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[0].Sections.Num();
585                 Цикл — for (int32 MatIndex = 0; MatIndex < NumMaterials; ++MatIndex)
587                   Объявляет — FString TableMeshPinName = GenerateStaticMeshMutableColumName(PinName, MatIndex);
589                   Объявляет — UCustomizableObjectNodeTableMeshPinData* PinData = NewObject<UCustomizableObjectNodeTableMeshPinData>(this);
590                   Записывает в PinData->ColumnPropertyName значение PropertyName
591                   Записывает в PinData->ColumnDisplayName значение PinName
592                   Записывает в PinData->StructColumnId значение PropertyID
595                   Записывает в PinData->LOD значение 0
596                   Записывает в PinData->Material значение MatIndex
599                   Объявляет — UEdGraphPin* MeshPin = CustomCreatePin(EGPD_Output, Schema->PC_Mesh, FName(*TableMeshPinName), FText::FromString(TableMeshPinName), PinData);
600                   Вызывает MeshPin->SafeSetHidden(false)
601                   Записывает в MeshPin->PinToolTip значение TableMeshPinName
606           Если (FTableNodeColumnData* ColumnData = AuxOldColumnData.Find(PinName))
608             Вызывает PinColumnDataMap.Add(PinName, *ColumnData)
612         Иначе
612           Если (Object->IsA(UTexture2D::StaticClass()))
614             Объявляет — UCustomizableObjectNodeTableImagePinData* PinData = NewObject<UCustomizableObjectNodeTableImagePinData>(this);
615             Записывает в PinData->ColumnPropertyName значение PropertyName
616             Записывает в PinData->ColumnDisplayName значение PinName
617             Записывает в PinData->StructColumnId значение PropertyID
620             Записывает в PinData->bIsNotTexture2D значение false
621             Записывает в PinData->NodeTable значение this
623             Объявляет — FName PinCategory = PinData->ImageMode == ETableTextureType::PASSTHROUGH_TEXTURE ? Schema->PC_Texture_Passthrough : Schema->PC_Texture;
625             Перебор — for (UEdGraphPin* OldPin : OldPins)
628               Если (UCustomizableObjectNodeTableImagePinData* OldPinData = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(*(OldPin))))
630                 Если (OldPinData->ColumnPropertyName == PropertyName)
632                   Записывает в PinCategory значение OldPinData->ImageMode == ETableTextureType::PASSTHROUGH_TEXTURE ? Schema->PC_Texture_Passthrough : Schema->PC_Texture
633                   Выходит из ближайшего цикла или switch — break;
638             Записывает в OutPin значение CustomCreatePin(EGPD_Output, PinCategory, FName(*PinName), FText::FromString(PinName), PinData)
641           Иначе
641             Если (Object->IsA(UTexture::StaticClass()))
643               Объявляет — UCustomizableObjectNodeTableImagePinData* PinData = NewObject<UCustomizableObjectNodeTableImagePinData>(this);
644               Записывает в PinData->ColumnPropertyName значение PropertyName
645               Записывает в PinData->ColumnDisplayName значение PinName
646               Записывает в PinData->StructColumnId значение PropertyID
649               Записывает в PinData->ImageMode значение ETableTextureType::PASSTHROUGH_TEXTURE
650               Записывает в PinData->bIsNotTexture2D значение true
651               Записывает в PinData->NodeTable значение this
653               Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_Texture_Passthrough, FName(*PinName), FText::FromString(PinName), PinData)
656             Иначе
656               Если (Object->IsA(UMaterialInterface::StaticClass()))
658                 Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = NewObject<UCustomizableObjectNodeTableObjectPinData>(this);
659                 Записывает в PinData->ColumnPropertyName значение PropertyName
660                 Записывает в PinData->ColumnDisplayName значение PinName
661                 Записывает в PinData->StructColumnId значение PropertyID
663                 Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_Material, FName(*PinName), FText::FromString(PinName), PinData)
666               Иначе
666                 Если (Object->IsA(UPoseAsset::StaticClass()))
668                   Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = NewObject<UCustomizableObjectNodeTableObjectPinData>(this);
669                   Записывает в PinData->ColumnPropertyName значение PropertyName
670                   Записывает в PinData->ColumnDisplayName значение PinName
671                   Записывает в PinData->StructColumnId значение PropertyID
673                   Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_PoseAsset, FName(*PinName), FText::FromString(PinName), PinData)
676       Иначе
678         Объявляет — const FText Text = FText::FromString(FString::Printf(TEXT("Could not find a Default Value in Structure member [%s]"), *PinName));
680         Вызывает FCustomizableObjectEditorLogger::CreateLog(Text) .Category(ELoggerCategory::General) .Severity(EMessageSeverity::Warning) .Context(*this) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
690   Иначе
690     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ColumnProperty))
692       Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
694         Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = NewObject<UCustomizableObjectNodeTableObjectPinData>(this);
695         Записывает в PinData->ColumnPropertyName значение PropertyName
696         Записывает в PinData->ColumnDisplayName значение PinName
697         Записывает в PinData->StructColumnId значение PropertyID
699         Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_Color, FName(*PinName), FText::FromString(PinName), PinData)
703     Иначе
703       Если (const FNumericProperty* NumFloatProperty = CastField<FFloatProperty>(ColumnProperty))
705         Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = NewObject<UCustomizableObjectNodeTableObjectPinData>(this);
706         Записывает в PinData->ColumnPropertyName значение PropertyName
707         Записывает в PinData->ColumnDisplayName значение PinName
708         Записывает в PinData->StructColumnId значение PropertyID
710         Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_Float, FName(*PinName), FText::FromString(PinName), PinData)
713       Иначе
713         Если (const FNumericProperty* NumDoubleProperty = CastField<FDoubleProperty>(ColumnProperty))
715           Объявляет — UCustomizableObjectNodeTableObjectPinData* PinData = NewObject<UCustomizableObjectNodeTableObjectPinData>(this);
716           Записывает в PinData->ColumnPropertyName значение PropertyName
717           Записывает в PinData->ColumnDisplayName значение PinName
718           Записывает в PinData->StructColumnId значение PropertyID
720           Записывает в OutPin значение CustomCreatePin(EGPD_Output, Schema->PC_Float, FName(*PinName), FText::FromString(PinName), PinData)
723         Иначе
723           Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ColumnProperty))
725             Объявляет — const FText Text = FText::FromString(FString::Printf(TEXT("Asset format not supported in Structure member [%s]. All assets should be Soft References."), *PinName));
727             Вызывает FCustomizableObjectEditorLogger::CreateLog(Text) .Category(ELoggerCategory::General) .Severity(EMessageSeverity::Warning) .Context(*this) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
735   Если (OutPin)
737     Записывает в OutPin->PinToolTip значение PinName
738     Вызывает OutPin->SafeSetHidden(false)
742 Вызывает TableStruct->DestroyStruct(DefaultDataArray.GetData())
745 Если (bHasRepeatedNames)
747   Вызывает FCustomizableObjectEditorLogger::CreateLog(FText::Format(LOCTEXT("ContainsRepeatedNamesWarning", "Table Node '{0}' contains 2 or more columns with repeated display names." "The pins of these columns will not be available"), FText::FromString(ParameterName))) .BaseObject() .Severity(EMessageSeverity::Warning) .Context(*this) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
```

<a id="sym-522990"></a>

## UCustomizableObjectNodeTable::AllocateDefaultPins::__anone19669100102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 504 · function

```
UCustomizableObjectNodeTable::AllocateDefaultPins::__anone19669100102(const TObjectPtr<UClass>& Type)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — [SoftObjectProperty]
505 Возвращает SoftObjectProperty->PropertyClass->IsChildOf(Type) || Type->IsChildOf(SoftObjectProperty->PropertyClass)
```

<a id="sym-522991"></a>

## UCustomizableObjectNodeTable::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 758 · function

```
bool UCustomizableObjectNodeTable::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 758–930

```
761 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
763 Если (!TableStruct)
765   Возвращает Pins.Num() > 0
768 Если (NumProperties != GetColumnTitles().Num())
770   Возвращает true
775 Объявляет — TArray<int8> DefaultDataArray;
776 Вызывает DefaultDataArray.SetNumZeroed(TableStruct->GetStructureSize())
777 Вызывает TableStruct->InitializeStruct(DefaultDataArray.GetData())
779 Объявляет — int32 NumPins = 0;
781 Объявляет — bool bNeedsUpdate = false;
783 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It && !bNeedsUpdate; ++It)
785   Объявляет — FProperty* ColumnProperty = *It;
787   Если (ColumnProperty)
789     Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
790     Объявляет — const FString& PinName = ColumnProperty->GetDisplayNameText().ToString();
792     Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
794       Объявляет — UObject* Object = nullptr;
797       Объявляет — uint8* CellData = SoftObjectProperty->ContainerPtrToValuePtr<uint8>(DefaultDataArray.GetData());
799       Если (CellData)
801         Записывает в Object значение UE::Mutable::Private::LoadObject(SoftObjectProperty->GetPropertyValue(CellData))
804       Если (!Object)
806         Переходит к следующей итерации — continue;
809       Если (Object->IsA(USkeletalMesh::StaticClass()) || Object->IsA(UStaticMesh::StaticClass()))
811         Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Object))
813           Объявляет — const int NumLODs = SkeletalMesh->GetLODNum();
815           Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
817             Объявляет — int32 NumMaterials = SkeletalMesh->GetImportedModel()->LODModels[LODIndex].Sections.Num();
819             Цикл — for (int32 MatIndex = 0; MatIndex < NumMaterials; ++MatIndex)
821               Объявляет — FString MeshPinName = GenerateSkeletalMeshMutableColumName(PinName, LODIndex, MatIndex);
823               Если (CheckPinUpdated(MeshPinName, Schema->PC_Mesh))
825                 Записывает в bNeedsUpdate значение true
828               Операция — NumPins++
832         Иначе
832           Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
834             Если (StaticMesh->GetRenderData()->LODResources.Num())
836               Объявляет — int32 NumMaterials = StaticMesh->GetRenderData()->LODResources[0].Sections.Num();
838               Цикл — for (int32 MatIndex = 0; MatIndex < NumMaterials; ++MatIndex)
840                 Объявляет — FString MeshPinName = GenerateStaticMeshMutableColumName(PinName, MatIndex);
842                 Если (CheckPinUpdated(MeshPinName, Schema->PC_Mesh))
844                   Записывает в bNeedsUpdate значение true
847                 Операция — NumPins++
852       Иначе
852         Если (Object->IsA(UTexture2D::StaticClass()))
854           Если (CheckPinUpdated(PinName, Schema->PC_Texture) && CheckPinUpdated(PinName, Schema->PC_Texture_Passthrough))
856             Записывает в bNeedsUpdate значение true
859           Операция — NumPins++
861         Иначе
861           Если (Object->IsA(UTexture2DArray::StaticClass()))
863             Если (CheckPinUpdated(PinName, Schema->PC_Texture_Passthrough))
865               Записывает в bNeedsUpdate значение true
868             Операция — NumPins++
870           Иначе
870             Если (Object->IsA(UMaterialInterface::StaticClass()))
872               Если (CheckPinUpdated(PinName, Schema->PC_Material))
874                 Записывает в bNeedsUpdate значение true
877               Операция — NumPins++
879             Иначе
879               Если (Object->IsA(UPoseAsset::StaticClass()))
881                 Если (CheckPinUpdated(PinName, Schema->PC_PoseAsset))
883                   Записывает в bNeedsUpdate значение true
886                 Операция — NumPins++
889     Иначе
889       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ColumnProperty))
891         Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
893           Если (CheckPinUpdated(PinName, Schema->PC_Color))
895             Записывает в bNeedsUpdate значение true
898           Операция — NumPins++
901       Иначе
901         Если (const FFloatProperty* FloatNumProperty = CastField<FFloatProperty>(ColumnProperty))
903           Если (CheckPinUpdated(PinName, Schema->PC_Float))
905             Записывает в bNeedsUpdate значение true
908           Операция — NumPins++
910         Иначе
910           Если (const FDoubleProperty* DoubleNumProperty = CastField<FDoubleProperty>(ColumnProperty))
912             Если (CheckPinUpdated(PinName, Schema->PC_Float))
914               Записывает в bNeedsUpdate значение true
917             Операция — NumPins++
922 Вызывает TableStruct->DestroyStruct(DefaultDataArray.GetData())
924 Если (Pins.Num() != NumPins)
926   Записывает в bNeedsUpdate значение true
929 Возвращает bNeedsUpdate
```

<a id="sym-522992"></a>

## UCustomizableObjectNodeTable::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 933 · function

```
FString UCustomizableObjectNodeTable::GetRefreshMessage() const
```

AST · строки 933–936

```
935 Возвращает "Node data outdated. Please refresh node."
```

<a id="sym-522993"></a>

## UCustomizableObjectNodeTable::RemapPinsData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 939 · function

```
void UCustomizableObjectNodeTable::RemapPinsData(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

AST · строки 939–989

```
941 Вызывает Super::RemapPinsData(PinsToRemap)
943 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
945 Перебор — for (const TTuple<UEdGraphPin*, UEdGraphPin*>& Pair : PinsToRemap)
947   Если (Pair.Key->PinType.PinCategory == Schema->PC_Mesh)
949     Объявляет — UCustomizableObjectNodeTableMeshPinData* PinDataOldPin = Cast<UCustomizableObjectNodeTableMeshPinData>(GetPinData(*(Pair.Key)));
950     Объявляет — UCustomizableObjectNodeTableMeshPinData* PinDataNewPin = Cast<UCustomizableObjectNodeTableMeshPinData>(GetPinData(*(Pair.Value)));
952     Объявляет — const UScriptStruct* ScriptStruct = GetTableNodeStruct();
954     Если (PinDataOldPin && PinDataNewPin && ScriptStruct && GetPinMeshType(Pair.Value) == ETableMeshPinType::SKELETAL_MESH)
957       Перебор — for (TObjectPtr<UCustomizableObjectLayout>& NewLayout : PinDataNewPin->Layouts)
959         Перебор — for (TObjectPtr<UCustomizableObjectLayout>& OldLayout : PinDataOldPin->Layouts)
961           Если (NewLayout->GetLayoutName() == OldLayout->GetLayoutName())
963             Записывает в NewLayout->Blocks значение OldLayout->Blocks
964             Вызывает NewLayout->SetGridSize(OldLayout->GetGridSize())
965             Вызывает NewLayout->SetMaxGridSize(OldLayout->GetMaxGridSize())
966             Записывает в NewLayout->PackingStrategy значение OldLayout->PackingStrategy
967             Записывает в NewLayout->AutomaticBlocksStrategy значение OldLayout->AutomaticBlocksStrategy
968             Записывает в NewLayout->AutomaticBlocksMergeStrategy значение OldLayout->AutomaticBlocksMergeStrategy
969             Записывает в NewLayout->BlockReductionMethod значение OldLayout->BlockReductionMethod
971             Выходит из ближайшего цикла или switch — break;
977   Иначе
977     Если (Pair.Key->PinType.PinCategory == Schema->PC_Texture || Pair.Key->PinType.PinCategory == Schema->PC_Texture_Passthrough)
979       Объявляет — UCustomizableObjectNodeTableImagePinData* PinDataOldPin = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(*(Pair.Key)));
980       Объявляет — UCustomizableObjectNodeTableImagePinData* PinDataNewPin = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(*(Pair.Value)));
982       Если (PinDataOldPin && PinDataNewPin)
984         Записывает в PinDataNewPin->ImageMode значение PinDataOldPin->ImageMode
985         Записывает в PinDataNewPin->bIsNotTexture2D значение PinDataOldPin->bIsNotTexture2D
```

<a id="sym-522994"></a>

## UCustomizableObjectNodeTable::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 992 · function

```
bool UCustomizableObjectNodeTable::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 992–995

```
994 Возвращает true
```

<a id="sym-522995"></a>

## UCustomizableObjectNodeTable::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 998 · function

```
bool UCustomizableObjectNodeTable::IsPinRelevant(const UEdGraphPin * Pin) const
```

AST · строки 998–1010

```
1000 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
1002 Возвращает Pin->Direction == EGPD_Input && (Pin->PinType.PinCategory == Schema->PC_Material || Pin->PinType.PinCategory == Schema->PC_Texture || Pin->PinType.PinCategory == Schema->PC_Texture_Passthrough || Pin->PinType.PinCategory == Schema->PC_Texture_Object || Pin->PinType.PinCategory == Schema->PC_Color || Pin->PinType.PinCategory == Schema->PC_Float || Pin->PinType.PinCategory == Schema->PC_Mesh)
```

<a id="sym-522996"></a>

## UCustomizableObjectNodeTable::FindReferenceTextureParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1013 · function

```
UTexture2D * UCustomizableObjectNodeTable::FindReferenceTextureParameter(const UEdGraphPin * Pin,FString ParameterImageName) const
```

AST · строки 1013–1032

```
1015 Объявляет — UMaterialInterface* Material = GetColumnDefaultAssetByType<UMaterialInterface>(Pin);
1017 Если (Material)
1019   Объявляет — UTexture* OutTexture = nullptr;
1020   Объявляет — bool bFound = Material->GetTextureParameterValue(FName(*ParameterImageName), OutTexture);
1022   Если (bFound)
1024     Если (UTexture2D* Texture = Cast<UTexture2D>(OutTexture))
1026       Возвращает Texture
1031 Возвращает nullptr
```

<a id="sym-522997"></a>

## UCustomizableObjectNodeTable::GetDefaultMeshForLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1035 · function

```
UStreamableRenderAsset * UCustomizableObjectNodeTable::GetDefaultMeshForLayout(const UCustomizableObjectLayout * InLayout) const
```

AST · строки 1035–1052

```
1037 Перебор — for (const UEdGraphPin* Pin : Pins)
1039   Если (const UCustomizableObjectNodeTableMeshPinData* MeshPinData = Cast<UCustomizableObjectNodeTableMeshPinData >(GetPinData(*Pin)))
1041     Перебор — for (const UCustomizableObjectLayout* Layout : MeshPinData->Layouts)
1043       Если (Layout == InLayout)
1045         Возвращает GetColumnDefaultAssetByType<UStreamableRenderAsset>(MeshPinData->ColumnPropertyName)
1051 Возвращает nullptr
```

<a id="sym-522998"></a>

## UCustomizableObjectNodeTable::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1055 · function

```
TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeTable::GetLayouts(const UEdGraphPin * Pin) const
```

AST · строки 1055–1070

```
1057 Объявляет — TArray<UCustomizableObjectLayout*> Result;
1059 Объявляет — const UCustomizableObjectNodeTableMeshPinData* PinData = Cast<UCustomizableObjectNodeTableMeshPinData >(GetPinData(*Pin));
1061 Если (PinData)
1063   Цикл — for (int32 LayoutIndex = 0; LayoutIndex < PinData->Layouts.Num(); ++LayoutIndex)
1065     Вызывает Result.Add(PinData->Layouts[LayoutIndex])
1069 Возвращает Result
```

<a id="sym-522999"></a>

## UCustomizableObjectNodeTable::GetPinColumnName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1073 · function

```
FString UCustomizableObjectNodeTable::GetPinColumnName(const UEdGraphPin * Pin) const
```

AST · строки 1073–1083

```
1075 Объявляет — const UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(*Pin));
1077 Если (PinData)
1079   Возвращает PinData->ColumnDisplayName
1082 Возвращает FString()
```

<a id="sym-523000"></a>

## UCustomizableObjectNodeTable::GetPinLODAndSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1086 · function

```
void UCustomizableObjectNodeTable::GetPinLODAndSection(const UEdGraphPin * Pin,int32 & LODIndex,int32 & SectionIndex) const
```

AST · строки 1086–1098

```
1088 Если (const UCustomizableObjectNodeTableMeshPinData* PinData = Cast<UCustomizableObjectNodeTableMeshPinData >(GetPinData(*Pin)))
1090   Записывает в LODIndex значение PinData->LOD
1091   Записывает в SectionIndex значение PinData->Material
1093 Иначе
1095   Записывает в LODIndex значение -1
1096   Записывает в SectionIndex значение -1
```

