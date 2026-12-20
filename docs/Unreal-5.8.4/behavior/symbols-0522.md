# Записи 521001–522000

[По модулям](README.md) · [Предыдущий том](symbols-0521.md) · [Следующий том](symbols-0523.md)

<a id="sym-521001"></a>

## FCONodeExternalOperationDetails::CustomizeDetails::__anon2a1755eb0402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalOperationDetails.cpp, строка 68 · function

```
FCONodeExternalOperationDetails::CustomizeDetails::__anon2a1755eb0402(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Вызывает GEditor->EndTransaction()
```

<a id="sym-521002"></a>

## FCONodeExternalOperationDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalOperationDetails.cpp, строка 75 · function

```
void FCONodeExternalOperationDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 75–80

```
77 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
79 Записывает в DetailBuilderPtr значение DetailBuilder
```

<a id="sym-521003"></a>

## FCONodeExternalOperationDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalOperationDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FCONodeExternalOperationDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0521.md#sym-520996)

<a id="sym-521004"></a>

## FCONodeExternalOperationDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalOperationDetails.h, строка 18 · prototype

```
void FCONodeExternalOperationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0521.md#sym-520997)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-521005"></a>

## FCONodeExternalOperationDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalOperationDetails.h, строка 19 · prototype

```
void FCONodeExternalOperationDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0522.md#sym-521002)

<a id="sym-521006"></a>

## UCONodeExternalTypeParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.cpp, строка 10 · function

```
FText UCONodeExternalTypeParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 10–22

```
12 Объявляет — const FText Title = Super::GetNodeTitle(TitleType);
14 Если (TitleType == ENodeTitleType::ListView)
16   Возвращает Title
18 Иначе
20   Возвращает FText::Format(LOCTEXT("ExternalParameter_NodeTitle", "{0}\nExternal"), Title)
```

<a id="sym-521007"></a>

## UCONodeExternalTypeParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.cpp, строка 25 · function

```
FName UCONodeExternalTypeParameter::GetCategory() const
```

AST · строки 25–33

```
27 Если (DefaultValue.IsValid())
29   Записывает в CachedType значение UEdGraphSchema_CustomizableObject::GetPinCategoryName(DefaultValue.GetScriptStruct())
32 Возвращает CachedType
```

<a id="sym-521008"></a>

## UCONodeExternalTypeParameter::GetCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.cpp, строка 36 · function

```
FText UCONodeExternalTypeParameter::GetCategoryFriendlyName() const
```

AST · строки 36–44

```
38 Если (DefaultValue.IsValid())
40   Записывает в CachedFriendlyName значение UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory())
43 Возвращает CachedFriendlyName
```

<a id="sym-521009"></a>

## UCONodeExternalTypeParameter::IsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.cpp, строка 47 · function

```
bool UCONodeExternalTypeParameter::IsLoaded() const
```

Возвращает результат DefaultValue.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает DefaultValue.IsValid()
```

<a id="sym-521010"></a>

## UCONodeExternalTypeParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.cpp, строка 53 · function

```
bool UCONodeExternalTypeParameter::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-521011"></a>

## UCONodeExternalTypeParameter::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.h, строка 21 · prototype

```
FText UCONodeExternalTypeParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521006)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521012"></a>

## UCONodeExternalTypeParameter::IsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.h, строка 24 · prototype

```
bool UCONodeExternalTypeParameter::IsLoaded() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521009)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521013"></a>

## UCONodeExternalTypeParameter::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.h, строка 25 · prototype

```
bool UCONodeExternalTypeParameter::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521010)

<a id="sym-521014"></a>

## UCONodeExternalTypeParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.h, строка 28 · prototype

```
FName UCONodeExternalTypeParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521007)

Комментарий исходника

```
UCustomizableObjectNodeParameter interface
```

<a id="sym-521015"></a>

## UCONodeExternalTypeParameter::GetCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeExternalTypeParameter.h, строка 29 · prototype

```
FText UCONodeExternalTypeParameter::GetCategoryFriendlyName() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521008)

<a id="sym-521016"></a>

## UCONodeMaterialBreak::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 25 · function

```
void UCONodeMaterialBreak::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 25–55

```
27 Записывает в MaterialPinRef значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material)
30 Объявляет — TArray<UEdGraphPin*> OldPins = GetAllNonOrphanPins();
33 Перебор — for (const UEdGraphPin* Pin : OldPins)
35   Если (Pin->Direction != EGPD_Output)
37     Переходит к следующей итерации — continue;
40   Если (UCONodeMaterialBreakParameterPinData* PinData = Cast<UCONodeMaterialBreakParameterPinData>(GetPinData(*Pin)))
43     Объявляет — UEdGraphPin* NewPin = CustomCreatePin(EGPD_Output, Pin->PinType.PinCategory, BreakMaterialMaterialParameterPinName, BreakMaterialMaterialParameterPinText, PinData);
45     Если (PinData->LayerIndex == 0)
47       Записывает в NewPin->PinFriendlyName значение FText::Format(LOCTEXT("BackgroundLayerText", "{0} - Background"), FText::FromName(BreakMaterialMaterialParameterPinName))
49     Иначе
49       Если (PinData->LayerIndex > 0)
51         Записывает в NewPin->PinFriendlyName значение FText::Format(LOCTEXT("LayerText", "{0} - Layer {1}"), FText::FromName(BreakMaterialMaterialParameterPinName), FText::FromString(FString::FromInt(PinData->LayerIndex)))
```

<a id="sym-521017"></a>

## UCONodeMaterialBreakParameterPinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 58 · function

```
void UCONodeMaterialBreakParameterPinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–69

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
62 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
64   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeMaterialBreakParameterPinData, LayerIndex))
66     Вызывает CastChecked<UCustomizableObjectNode>(GetOuter())->ReconstructNode()
```

<a id="sym-521018"></a>

## UCONodeMaterialBreak::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 72 · function

```
FText UCONodeMaterialBreak::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Material_Break", "Material Break". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("Material_Break", "Material Break")
```

<a id="sym-521019"></a>

## UCONodeMaterialBreak::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 78 · function

```
FLinearColor UCONodeMaterialBreak::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Material)
```

<a id="sym-521020"></a>

## UCONodeMaterialBreak::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 84 · function

```
FText UCONodeMaterialBreak::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Material_Break_Tooltip", "Allows to get the parameter value from the input material node.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LOCTEXT("Material_Break_Tooltip", "Allows to get the parameter value from the input material node.")
```

<a id="sym-521021"></a>

## UCONodeMaterialBreak::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 90 · function

```
TSharedPtr<IDetailsView> UCONodeMaterialBreak::CustomizePinDetails(const UEdGraphPin & Pin) const
```

AST · строки 90–109

```
92 Если (UCONodeMaterialBreakParameterPinData* PinData = Cast<UCONodeMaterialBreakParameterPinData>(GetPinData(Pin)))
94   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
96   Объявляет — FDetailsViewArgs DetailsViewArgs;
97   Записывает в DetailsViewArgs.bAllowSearch значение false
98   Записывает в DetailsViewArgs.bHideSelectionTip значение true
100   Объявляет — const TSharedRef<IDetailsView> SettingsView = EditModule.CreateDetailView(DetailsViewArgs);
101   Вызывает SettingsView->SetObject(PinData)
103   Возвращает SettingsView
105 Иначе
107   Возвращает nullptr
```

<a id="sym-521022"></a>

## UCONodeMaterialBreak::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 112 · function

```
bool UCONodeMaterialBreak::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–115

```
114 Возвращает true
```

<a id="sym-521023"></a>

## UCONodeMaterialBreak::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 118 · function

```
bool UCONodeMaterialBreak::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 118–127

```
120 Объявляет — const bool bCanPinBeRemoved = !Pin.LinkedTo.Num() && !Pin.bOrphanedPin;
121 Если (!bCanPinBeRemoved)
123   Возвращает false
126 Возвращает Pin.Direction == EGPD_Output
```

<a id="sym-521024"></a>

## UCONodeMaterialBreak::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 130 · function

```
EAddPinNodeButtonLocation UCONodeMaterialBreak::GetAddPinButtonNodeSide() const
```

AST · строки 130–133

```
132 Возвращает EAddPinNodeButtonLocation::OUTPUT
```

<a id="sym-521025"></a>

## UCONodeMaterialBreak::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 136 · function

```
UCustomizableObjectNodeRemapPins * UCONodeMaterialBreak::CreateRemapPinsDefault() const
```

AST · строки 136–139

```
138 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByPosition>()
```

<a id="sym-521026"></a>

## UCONodeMaterialBreak::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 142 · function

```
TArray<FName> UCONodeMaterialBreak::GetAllowedPinViewerCreationTypes() const
```

AST · строки 142–150

```
144 Возвращает { UEdGraphSchema_CustomizableObject::PC_Texture, UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough, UEdGraphSchema_CustomizableObject::PC_Color, UEdGraphSchema_CustomizableObject::PC_Float }
```

<a id="sym-521027"></a>

## UCONodeMaterialBreak::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 153 · function

```
TArray<FName> UCONodeMaterialBreak::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

AST · строки 153–166

```
155 Если (Pin.Direction == EGPD_Output)
157   Объявляет — const TArray<FName> PinAllowedTypes = GetAllowedPinViewerCreationTypes();
158   Вызывает check(PinAllowedTypes.Contains(Pin.PinType.PinCategory))
160   Возвращает PinAllowedTypes
162 Иначе
164   Возвращает Super::GetPinAllowedTypes(Pin)
```

<a id="sym-521028"></a>

## UCONodeMaterialBreak::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 169 · function

```
void UCONodeMaterialBreak::AddPinFromUI()
```

AST · строки 169–182

```
171 Вызывает Super::AddPinFromUI()
173 Объявляет — FScopedTransaction Transaction(LOCTEXT("CONodeMaterialBreak_AddPinFromNodeUITransaction", "Add Pin from Node UI"));
174 Вызывает Modify()
176 Объявляет — const FName NewPinCategory = UEdGraphSchema_CustomizableObject::PC_Float;
177 Объявляет — UCONodeMaterialBreakParameterPinData* PinData = NewObject<UCONodeMaterialBreakParameterPinData>(this);
178 Если (CustomCreatePin(EEdGraphPinDirection::EGPD_Output, NewPinCategory, BreakMaterialMaterialParameterPinName, BreakMaterialMaterialParameterPinText, PinData))
180   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521029"></a>

## UCONodeMaterialBreak::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 185 · function

```
bool UCONodeMaterialBreak::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.Direction и правого операнда EGPD_Output.

AST · строки 185–188

```
187 Возвращает Pin.Direction == EGPD_Output
```

<a id="sym-521030"></a>

## UCONodeMaterialBreak::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 191 · function

```
EEditablePinNameBoxVisibilityPolicy UCONodeMaterialBreak::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 191–194

```
193 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-521031"></a>

## UCONodeMaterialBreak::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 197 · function

```
void UCONodeMaterialBreak::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 197–212

```
199 Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
200 Если (UCONodeMaterialBreakParameterPinData* CastedPinData = Cast<UCONodeMaterialBreakParameterPinData>(PinData))
202   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeMaterialBreak_SetNamePinEditableNameTransaction", "Change Pin Name"));
203   Вызывает CastedPinData->Modify()
205   Записывает в CastedPinData->ParameterName значение FName{Value.ToString()}
206   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
208 Иначе
210   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-521032"></a>

## UCONodeMaterialBreak::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 215 · function

```
FText UCONodeMaterialBreak::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 215–224

```
217 Объявляет — const UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
218 Если (const UCONodeMaterialBreakParameterPinData* CastedPinData = Cast<UCONodeMaterialBreakParameterPinData>(PinData))
220   Возвращает FText::FromName(CastedPinData->ParameterName)
223 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521033"></a>

## UCONodeMaterialBreak::GetPinParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 227 · function

```
FName UCONodeMaterialBreak::GetPinParameterName(const UEdGraphPin & Pin) const
```

AST · строки 227–230

```
229 Возвращает GetPinData<UCONodeMaterialBreakParameterPinData>(Pin).ParameterName
```

<a id="sym-521034"></a>

## UCONodeMaterialBreak::GetPinParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.cpp, строка 233 · function

```
int32 UCONodeMaterialBreak::GetPinParameterLayerIndex(const UEdGraphPin & Pin) const
```

AST · строки 233–236

```
235 Возвращает GetPinData<UCONodeMaterialBreakParameterPinData>(Pin).LayerIndex
```

<a id="sym-521035"></a>

## UCONodeMaterialBreakParameterPinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 34 · prototype

```
void UCONodeMaterialBreakParameterPinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521017)

Комментарий исходника

```
Handle change in the LayerIndex property
@param PropertyChangedEvent The Property Change Event
```

<a id="sym-521036"></a>

## UCONodeMaterialBreak::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 46 · prototype

```
FText UCONodeMaterialBreak::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521018)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521037"></a>

## UCONodeMaterialBreak::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 47 · prototype

```
FLinearColor UCONodeMaterialBreak::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521019)

<a id="sym-521038"></a>

## UCONodeMaterialBreak::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 48 · prototype

```
FText UCONodeMaterialBreak::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521020)

<a id="sym-521039"></a>

## UCONodeMaterialBreak::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 51 · prototype

```
void UCONodeMaterialBreak::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521016)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521040"></a>

## UCONodeMaterialBreak::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 52 · prototype

```
TSharedPtr<IDetailsView> UCONodeMaterialBreak::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521021)

<a id="sym-521041"></a>

## UCONodeMaterialBreak::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 53 · prototype

```
bool UCONodeMaterialBreak::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521022)

<a id="sym-521042"></a>

## UCONodeMaterialBreak::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 54 · prototype

```
EAddPinNodeButtonLocation UCONodeMaterialBreak::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521024)

<a id="sym-521043"></a>

## UCONodeMaterialBreak::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 55 · prototype

```
void UCONodeMaterialBreak::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521028)

<a id="sym-521044"></a>

## UCONodeMaterialBreak::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 56 · prototype

```
bool UCONodeMaterialBreak::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521023)

<a id="sym-521045"></a>

## UCONodeMaterialBreak::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 57 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeMaterialBreak::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521025)

<a id="sym-521046"></a>

## UCONodeMaterialBreak::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 58 · prototype

```
TArray<FName> UCONodeMaterialBreak::GetAllowedPinViewerCreationTypes() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521026)

<a id="sym-521047"></a>

## UCONodeMaterialBreak::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 59 · prototype

```
TArray<FName> UCONodeMaterialBreak::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521027)

<a id="sym-521048"></a>

## UCONodeMaterialBreak::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 62 · prototype

```
bool UCONodeMaterialBreak::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521029)

Комментарий исходника

```
UCustomizableObjectNode Interface : Editable area of the pin name management
```

<a id="sym-521049"></a>

## UCONodeMaterialBreak::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 63 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCONodeMaterialBreak::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521030)

<a id="sym-521050"></a>

## UCONodeMaterialBreak::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 64 · prototype

```
void UCONodeMaterialBreak::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521031)

<a id="sym-521051"></a>

## UCONodeMaterialBreak::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 65 · prototype

```
FText UCONodeMaterialBreak::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521032)

<a id="sym-521052"></a>

## UCONodeMaterialBreak::GetPinParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 68 · prototype

```
FName UCONodeMaterialBreak::GetPinParameterName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521033)

Комментарий исходника

```
Own interface
```

<a id="sym-521053"></a>

## UCONodeMaterialBreak::GetPinParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialBreak.h, строка 69 · prototype

```
int32 UCONodeMaterialBreak::GetPinParameterLayerIndex(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521034)

<a id="sym-521054"></a>

## UCONodeMaterialConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.cpp, строка 17 · function

```
void UCONodeMaterialConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 17–20

```
19 Записывает в MaterialPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Material)
```

<a id="sym-521055"></a>

## UCONodeMaterialConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.cpp, строка 23 · function

```
void UCONodeMaterialConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 23–38

```
25 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
27 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::StoreMaterialPinReferenceFromConstantMaterialNode)
29   Перебор — for (const UEdGraphPin* NodePin : Pins)
31     Если (NodePin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Material)
33       Записывает в MaterialPin значение NodePin
34       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-521056"></a>

## UCONodeMaterialConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.cpp, строка 41 · function

```
FText UCONodeMaterialConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Material_Constant", "Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("Material_Constant", "Material")
```

<a id="sym-521057"></a>

## UCONodeMaterialConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.cpp, строка 47 · function

```
FLinearColor UCONodeMaterialConstant::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Material)
```

<a id="sym-521058"></a>

## UCONodeMaterialConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.cpp, строка 53 · function

```
FText UCONodeMaterialConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Material_Constant_Tooltip", "Define an Unreal Engine Material that does not change at runtime.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("Material_Constant_Tooltip", "Define an Unreal Engine Material that does not change at runtime.")
```

<a id="sym-521059"></a>

## UCONodeMaterialConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.h, строка 21 · prototype

```
void UCONodeMaterialConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521055)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521060"></a>

## UCONodeMaterialConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.h, строка 28 · prototype

```
UE_API FText UCONodeMaterialConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521056)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521061"></a>

## UCONodeMaterialConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.h, строка 29 · prototype

```
UE_API FLinearColor UCONodeMaterialConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521057)

<a id="sym-521062"></a>

## UCONodeMaterialConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.h, строка 30 · prototype

```
UE_API FText UCONodeMaterialConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521058)

<a id="sym-521063"></a>

## UCONodeMaterialConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialConstant.h, строка 33 · prototype

```
UE_API void UCONodeMaterialConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521054)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521064"></a>

## UCONodeMaterialModifyParameterPinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 19 · function

```
void UCONodeMaterialModifyParameterPinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–30

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
25   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeMaterialModifyParameterPinData, LayerIndex))
27     Вызывает CastChecked<UCustomizableObjectNode>(GetOuter())->ReconstructNode()
```

<a id="sym-521065"></a>

## UCONodeMaterialModify::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 33 · function

```
FText UCONodeMaterialModify::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "ModifyMaterialNodeTitle","Material Modify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("ModifyMaterialNodeTitle","Material Modify")
```

<a id="sym-521066"></a>

## UCONodeMaterialModify::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 39 · function

```
FLinearColor UCONodeMaterialModify::GetNodeTitleColor() const
```

AST · строки 39–42

```
41 Возвращает GetDefault<UEdGraphSchema_CustomizableObject>()->GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Material)
```

<a id="sym-521067"></a>

## UCONodeMaterialModify::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 45 · function

```
FText UCONodeMaterialModify::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "ModifyMaterialNodeTooltip","Modifies a new material instance from the Reference Material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("ModifyMaterialNodeTooltip","Modifies a new material instance from the Reference Material.")
```

<a id="sym-521068"></a>

## UCONodeMaterialModify::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 51 · function

```
void UCONodeMaterialModify::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST с фрагментами · строки 51–111

```
54 Объявляет — const FName Type = UEdGraphSchema_CustomizableObject::PC_Material;
55 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(Type);
56 Объявляет — const FText PinFriendlyName = UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(Type);
58 Записывает в MaterialPinRef значение CustomCreatePin(EGPD_Input, Type, PinName, PinFriendlyName)
61 Вызывает CustomCreatePin(EGPD_Output, Type, PinName, PinFriendlyName)
65 Объявляет — TArray<UEdGraphPin*> InputPins = GetAllNonOrphanPins();
68 Перебор — for (const UEdGraphPin* InputPin : InputPins)
70   Если (InputPin->Direction == EEdGraphPinDirection::EGPD_Input)
72     Если (UCONodeMaterialModifyParameterPinData* OldPinData = Cast<UCONodeMaterialModifyParameterPinData>(GetPinData(*InputPin)))
74       Объявляет — UCONodeMaterialModifyParameterPinData* NewPinData = nullptr;
76       Если (InputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Float )
78         Записывает в NewPinData значение NewObject<UCONodeMaterialModifyScalarParamPinData>(this)
80       Иначе
80         Если (InputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture )
82           Записывает в NewPinData значение NewObject<UCONodeMaterialModifyTextureParamPinData>(this)
84         Иначе
84           Если (InputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough )
86             Записывает в NewPinData значение NewObject<UCONodeMaterialModifyPassthroughTextureParamPinData>(this)
88           Иначе
88             Если (InputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Color )
90               Записывает в NewPinData значение NewObject<UCONodeMaterialModifyColorParamPinData>(this)
93       Вызывает check(NewPinData)
94       Если (NewPinData)
96         Объявляет — UEdGraphPin* NewPin = CustomCreatePin(EGPD_Input, InputPin->PinType.PinCategory, MaterialModifyMaterialParameterPinName, MaterialModifyMaterialParameterPinText, NewPinData);
97         Вызывает check(NewPin)
99         Если (OldPinData->LayerIndex == 0)
101           Записывает в NewPin->PinFriendlyName значение FText::Format(LOCTEXT("BackgroundLayerText","{0} - Background"), FText::FromName(MaterialModifyMaterialParameterPinName))
103         Иначе
103           Если (OldPinData->LayerIndex > 0)
105             Записывает в NewPin->PinFriendlyName значение FText::Format(LOCTEXT("LayerText", "{0} - Layer {1}"), FText::FromName(MaterialModifyMaterialParameterPinName), FText::FromString(FString::FromInt(OldPinData->LayerIndex)))
```

<a id="sym-521069"></a>

## UCONodeMaterialModify::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 114 · function

```
TSharedPtr<IDetailsView> UCONodeMaterialModify::CustomizePinDetails(const UEdGraphPin & Pin) const
```

AST · строки 114–133

```
116 Если (UCONodeMaterialModifyParameterPinData* PinData = Cast<UCONodeMaterialModifyParameterPinData>(GetPinData(Pin)))
118   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
120   Объявляет — FDetailsViewArgs DetailsViewArgs;
121   Записывает в DetailsViewArgs.bAllowSearch значение false
122   Записывает в DetailsViewArgs.bHideSelectionTip значение true
124   Объявляет — const TSharedRef<IDetailsView> SettingsView = EditModule.CreateDetailView(DetailsViewArgs);
125   Вызывает SettingsView->SetObject(PinData)
127   Возвращает SettingsView
129 Иначе
131   Возвращает nullptr
```

<a id="sym-521070"></a>

## UCONodeMaterialModify::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 136 · function

```
bool UCONodeMaterialModify::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-521071"></a>

## UCONodeMaterialModify::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 142 · function

```
EAddPinNodeButtonLocation UCONodeMaterialModify::GetAddPinButtonNodeSide() const
```

AST · строки 142–145

```
144 Возвращает EAddPinNodeButtonLocation::INPUT
```

<a id="sym-521072"></a>

## UCONodeMaterialModify::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 148 · function

```
UCustomizableObjectNodeRemapPins * UCONodeMaterialModify::CreateRemapPinsDefault() const
```

AST · строки 148–151

```
150 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByPosition>()
```

<a id="sym-521073"></a>

## UCONodeMaterialModify::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 154 · function

```
TArray<FName> UCONodeMaterialModify::GetAllowedPinViewerCreationTypes() const
```

AST · строки 154–160

```
156 Возвращает { GetDefault<UEdGraphSchema_CustomizableObject>()->PC_Texture, GetDefault<UEdGraphSchema_CustomizableObject>()->PC_Texture_Passthrough, GetDefault<UEdGraphSchema_CustomizableObject>()->PC_Color, GetDefault<UEdGraphSchema_CustomizableObject>()->PC_Float }
```

<a id="sym-521074"></a>

## UCONodeMaterialModify::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 163 · function

```
TArray<FName> UCONodeMaterialModify::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

AST · строки 163–176

```
165 Если (Pin.Direction == EGPD_Input && FEdGraphPinReference{&Pin} != MaterialPinRef)
167   Объявляет — const TArray<FName> PinAllowedTypes = GetAllowedPinViewerCreationTypes();
168   Вызывает check(PinAllowedTypes.Contains(Pin.PinType.PinCategory))
170   Возвращает PinAllowedTypes
172 Иначе
174   Возвращает Super::GetPinAllowedTypes(Pin)
```

<a id="sym-521075"></a>

## UCONodeMaterialModify::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 179 · function

```
void UCONodeMaterialModify::AddPinFromUI()
```

AST · строки 179–192

```
181 Вызывает Super::AddPinFromUI()
183 Объявляет — FScopedTransaction Transaction(LOCTEXT("CONodeMaterialModify_AddPinFromNodeUITransaction", "Add Pin from Node UI"));
184 Вызывает Modify()
186 Объявляет — UCONodeMaterialModifyScalarParamPinData* ScalarParameterPinData = NewObject<UCONodeMaterialModifyScalarParamPinData>(this);
187 Если (UEdGraphPin* NewPin = CustomCreatePin(EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, MaterialModifyMaterialParameterPinName, MaterialModifyMaterialParameterPinText, ScalarParameterPinData))
190   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521076"></a>

## UCONodeMaterialModify::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 195 · function

```
bool UCONodeMaterialModify::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 195–198

```
197 Возвращает Pin.Direction == EGPD_Input && !Pin.LinkedTo.Num() && !Pin.bOrphanedPin && &Pin != MaterialPinRef.Get()
```

<a id="sym-521077"></a>

## UCONodeMaterialModify::GetPinParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 201 · function

```
FName UCONodeMaterialModify::GetPinParameterName(const UEdGraphPin & Pin) const
```

AST · строки 201–204

```
203 Возвращает GetPinData<UCONodeMaterialModifyParameterPinData>(Pin).ParameterName
```

<a id="sym-521078"></a>

## UCONodeMaterialModify::GetPinParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 207 · function

```
int32 UCONodeMaterialModify::GetPinParameterLayerIndex(const UEdGraphPin & Pin) const
```

AST · строки 207–210

```
209 Возвращает GetPinData<UCONodeMaterialModifyParameterPinData>(Pin).LayerIndex
```

<a id="sym-521079"></a>

## UCONodeMaterialModify::GetTexturePinParameterReferenceTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 213 · function

```
TSoftObjectPtr<UTexture2D> UCONodeMaterialModify::GetTexturePinParameterReferenceTexture(const UEdGraphPin & Pin) const
```

AST · строки 213–217

```
215 Объявляет — const UCONodeMaterialModifyTextureParamPinData& TextureParameterPnData = GetPinData<UCONodeMaterialModifyTextureParamPinData>(Pin);
216 Возвращает TextureParameterPnData.ReferenceTexture
```

<a id="sym-521080"></a>

## UCONodeMaterialModify::GetImagePinParameterUVIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 220 · function

```
int32 UCONodeMaterialModify::GetImagePinParameterUVIndex(const UEdGraphPin & Pin) const
```

AST · строки 220–234

```
222 Объявляет — const UCONodeMaterialModifyTextureParamPinData& TextureParameterPnData = GetPinData<UCONodeMaterialModifyTextureParamPinData>(Pin);
223 Выбор ветви — switch(TextureParameterPnData.UVLayoutMode)
225   Ветка EMaterialModifyUVLayoutMode::Ignore
226     Возвращает UCONodeSkeletalMeshSectionPinDataImage::UV_LAYOUT_IGNORE
227   Ветка EMaterialModifyUVLayoutMode::Index
228     Возвращает TextureParameterPnData.UVLayout
229   Ветка default
230     Вызывает unimplemented()
233 Возвращает UCONodeSkeletalMeshSectionPinDataImage::UV_LAYOUT_IGNORE
```

<a id="sym-521081"></a>

## UCONodeMaterialModify::GetMaterialTextureParameterPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 237 · function

```
void UCONodeMaterialModify::GetMaterialTextureParameterPins(TArray<FEdGraphPinReference> & OutTextureParameterPins) const
```

AST · строки 237–251

```
239 Объявляет — TArray<UEdGraphPin*> AllNonOrphanPins = GetAllNonOrphanPins();
241 Перебор — for (UEdGraphPin* NonOrphanPin : AllNonOrphanPins)
243   Если (NonOrphanPin && NonOrphanPin->Direction == EGPD_Input && NonOrphanPin->PinType.PinCategory == GetDefault<UEdGraphSchema_CustomizableObject>()->PC_Texture)
247     Вызывает check(GetPinData(*NonOrphanPin)->IsA<UCONodeMaterialModifyTextureParamPinData>())
248     Вызывает OutTextureParameterPins.Add(NonOrphanPin)
```

<a id="sym-521082"></a>

## UCONodeMaterialModify::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 254 · function

```
bool UCONodeMaterialModify::CanRenamePin(const UEdGraphPin & Pin) const
```

AST · строки 254–257

```
256 Возвращает Pin.Direction == EGPD_Input && FEdGraphPinReference{&Pin} != MaterialPinRef
```

<a id="sym-521083"></a>

## UCONodeMaterialModify::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 260 · function

```
EEditablePinNameBoxVisibilityPolicy UCONodeMaterialModify::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 260–263

```
262 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-521084"></a>

## UCONodeMaterialModify::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 266 · function

```
void UCONodeMaterialModify::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 266–281

```
268 Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
269 Если (UCONodeMaterialModifyParameterPinData* CastedPinData = Cast<UCONodeMaterialModifyParameterPinData>(PinData))
271   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeMaterialModify_SetNamePinEditableNameTransaction", "Change Pin Name"));
272   Вызывает CastedPinData->Modify()
274   Записывает в CastedPinData->ParameterName значение FName{Value.ToString()}
275   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
277 Иначе
279   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-521085"></a>

## UCONodeMaterialModify::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.cpp, строка 284 · function

```
FText UCONodeMaterialModify::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 284–293

```
286 Объявляет — const UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
287 Если (const UCONodeMaterialModifyParameterPinData* CastedPinData = Cast<UCONodeMaterialModifyParameterPinData>(PinData))
289   Возвращает FText::FromName(CastedPinData->ParameterName)
292 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521086"></a>

## UCONodeMaterialModifyParameterPinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 47 · prototype

```
void UCONodeMaterialModifyParameterPinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521064)

Комментарий исходника

```
Handle change in the LayerIndex property
@param PropertyChangedEvent The Property Change Event
```

<a id="sym-521087"></a>

## UCONodeMaterialModifyParameterPinData::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 50 · function

```
void UCONodeMaterialModifyParameterPinData::Copy(const UCustomizableObjectNodePinData & Other)
```

AST · строки 50–57

```
52 Если (const UCONodeMaterialModifyParameterPinData* PinDataOldPin = Cast<UCONodeMaterialModifyParameterPinData>(&Other))
54   Записывает в LayerIndex значение PinDataOldPin->LayerIndex
55   Записывает в ParameterName значение PinDataOldPin->ParameterName
```

<a id="sym-521088"></a>

## UCONodeMaterialModifyTextureParamPinData::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 71 · function

```
void UCONodeMaterialModifyTextureParamPinData::Copy(const UCustomizableObjectNodePinData & Other)
```

AST · строки 71–81

```
73 Вызывает Super::Copy(Other)
75 Если (const UCONodeMaterialModifyTextureParamPinData* PinDataOldPin = Cast<UCONodeMaterialModifyTextureParamPinData>(&Other))
77   Записывает в UVLayoutMode значение PinDataOldPin->UVLayoutMode
78   Записывает в UVLayout значение PinDataOldPin->UVLayout
79   Записывает в ReferenceTexture значение PinDataOldPin->ReferenceTexture
```

<a id="sym-521089"></a>

## UCONodeMaterialModify::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 137 · prototype

```
FText UCONodeMaterialModify::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521065)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521090"></a>

## UCONodeMaterialModify::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 138 · prototype

```
FLinearColor UCONodeMaterialModify::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521066)

<a id="sym-521091"></a>

## UCONodeMaterialModify::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 139 · prototype

```
FText UCONodeMaterialModify::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521067)

<a id="sym-521092"></a>

## UCONodeMaterialModify::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 143 · prototype

```
void UCONodeMaterialModify::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521068)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521093"></a>

## UCONodeMaterialModify::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 144 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeMaterialModify::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521072)

<a id="sym-521094"></a>

## UCONodeMaterialModify::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 148 · prototype

```
TSharedPtr<IDetailsView> UCONodeMaterialModify::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521069)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521095"></a>

## UCONodeMaterialModify::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 149 · prototype

```
bool UCONodeMaterialModify::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521070)

<a id="sym-521096"></a>

## UCONodeMaterialModify::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 150 · prototype

```
EAddPinNodeButtonLocation UCONodeMaterialModify::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521071)

<a id="sym-521097"></a>

## UCONodeMaterialModify::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 151 · prototype

```
void UCONodeMaterialModify::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521075)

<a id="sym-521098"></a>

## UCONodeMaterialModify::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 152 · prototype

```
bool UCONodeMaterialModify::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521076)

<a id="sym-521099"></a>

## UCONodeMaterialModify::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 153 · prototype

```
TArray<FName> UCONodeMaterialModify::GetAllowedPinViewerCreationTypes() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521073)

<a id="sym-521100"></a>

## UCONodeMaterialModify::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 154 · prototype

```
TArray<FName> UCONodeMaterialModify::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521074)

<a id="sym-521101"></a>

## UCONodeMaterialModify::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 157 · prototype

```
bool UCONodeMaterialModify::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521082)

Комментарий исходника

```
Own Interface : Editable area of the pin name management
```

<a id="sym-521102"></a>

## UCONodeMaterialModify::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 158 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCONodeMaterialModify::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521083)

<a id="sym-521103"></a>

## UCONodeMaterialModify::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 159 · prototype

```
void UCONodeMaterialModify::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521084)

<a id="sym-521104"></a>

## UCONodeMaterialModify::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 160 · prototype

```
FText UCONodeMaterialModify::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521085)

<a id="sym-521105"></a>

## UCONodeMaterialModify::GetPinParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 163 · prototype

```
FName UCONodeMaterialModify::GetPinParameterName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521077)

Комментарий исходника

```
Own interface
```

<a id="sym-521106"></a>

## UCONodeMaterialModify::GetPinParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 164 · prototype

```
int32 UCONodeMaterialModify::GetPinParameterLayerIndex(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521078)

<a id="sym-521107"></a>

## UCONodeMaterialModify::GetTexturePinParameterReferenceTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 165 · prototype

```
TSoftObjectPtr<UTexture2D> UCONodeMaterialModify::GetTexturePinParameterReferenceTexture(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521079)

<a id="sym-521108"></a>

## UCONodeMaterialModify::GetImagePinParameterUVIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 166 · prototype

```
int32 UCONodeMaterialModify::GetImagePinParameterUVIndex(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521080)

<a id="sym-521109"></a>

## UCONodeMaterialModify::GetMaterialTextureParameterPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialModify.h, строка 167 · prototype

```
void UCONodeMaterialModify::GetMaterialTextureParameterPins(TArray<FEdGraphPinReference> & OutTextureParameterPins) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521081)

<a id="sym-521110"></a>

## UCONodeMaterialSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialSwitch.cpp, строка 13 · function

```
void UCONodeMaterialSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–18

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Material
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-521111"></a>

## UCONodeMaterialSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialSwitch.h, строка 20 · prototype

```
void UCONodeMaterialSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521110)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-521112"></a>

## UCONodeMaterialVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialVariation.cpp, строка 8 · function

```
FName UCONodeMaterialVariation::GetCategory() const
```

AST · строки 8–11

```
10 Возвращает UEdGraphSchema_CustomizableObject::PC_Material
```

<a id="sym-521113"></a>

## UCONodeMaterialVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeMaterialVariation.h, строка 17 · prototype

```
UE_API FName UCONodeMaterialVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521112)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-521114"></a>

## UCONodeModifierEditSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 25 · function

```
void UCONodeModifierEditSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 25–51

```
27 Объявляет — const int32 NumImages = GetNumParameters(EMaterialParameterType::Texture);
28 Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
31   Объявляет — UCustomizableObjectNodeEditMaterialPinEditImageData* PinEditImageData = NewObject<UCustomizableObjectNodeEditMaterialPinEditImageData>(this);
32   Записывает в PinEditImageData->ImageParamId значение GetParameterId(EMaterialParameterType::Texture, ImageIndex)
34   Объявляет — const FName ImageName = GetParameterName(EMaterialParameterType::Texture, ImageIndex);
35   Объявляет — UEdGraphPin* PinImage = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, ImageName, FText::FromName(ImageName), PinEditImageData);
36   Записывает в PinImage->bHidden значение true
38   Вызывает PinsParameterMap.Add(PinEditImageData->ImageParamId, FEdGraphPinReference(PinImage))
40   Объявляет — FString PinMaskName = ImageName.ToString() + FString(TEXT(" Mask"));
41   Объявляет — UEdGraphPin* PinMask = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, *PinMaskName, FText::FromString(PinMaskName));
42   Записывает в PinMask->bHidden значение true
44   Записывает в PinEditImageData->PinMask значение FEdGraphPinReference(PinMask)
48 Вызывает Super::AllocateDefaultPins(RemapPins)
50 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
```

<a id="sym-521115"></a>

## UCONodeModifierEditSkeletalMeshSection::GetUsedImageMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 54 · function

```
const UEdGraphPin * UCONodeModifierEditSkeletalMeshSection::GetUsedImageMaskPin(const FNodeMaterialParameterId & ImageId) const
```

AST · строки 54–63

```
56 Если (const UEdGraphPin* Pin = GetUsedImagePin(ImageId))
58   Объявляет — UCustomizableObjectNodeEditMaterialPinEditImageData& PinData = GetPinData<UCustomizableObjectNodeEditMaterialPinEditImageData>(*Pin);
59   Возвращает PinData.PinMask.Get()
62 Возвращает nullptr
```

<a id="sym-521116"></a>

## UCONodeModifierEditSkeletalMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 66 · function

```
bool UCONodeModifierEditSkeletalMeshSection::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-521117"></a>

## UCONodeModifierEditSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 72 · function

```
bool UCONodeModifierEditSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 72–84

```
74 Цикл — for (TMap<FNodeMaterialParameterId, FEdGraphPinReference>::TIterator It = PinsParameterMap.CreateIterator(); It; ++It)
76   Если (It.Value().Get() == &Pin)
78     Вызывает It.RemoveCurrent()
79     Выходит из ближайшего цикла или switch — break;
83 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521118"></a>

## UCONodeModifierEditSkeletalMeshSection::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 87 · function

```
bool UCONodeModifierEditSkeletalMeshSection::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-521119"></a>

## UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 93 · function

```
void UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 93–358

```
95 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
97 Объявляет — const auto GetLayouts = [](UCONodeSkeletalMeshSection& MeshSectionNode, TArray<UCustomizableObjectLayout*>& OutLayouts) { UEdGraphPin* MeshPin = MeshSectionNode.GetMeshPin(); if (!MeshPin) { return; } const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin); if (!ConnectedPin) { return; } const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false); if (!SourceMeshPin) { return; } if (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode())) { UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(MeshNode->GetPinData(*SourceMeshPin)); if (!MeshPinData) { return; } // The custom version of SkeletalMesh nodes may be up to date if they're in a different CO. OutLayouts = MeshPinData->Layouts; if (OutLayouts.IsEmpty()) { // Pre FCustomizableObjectCustomVersion::RemoveNodeLayout code. Get Layouts from NodeLayoutBlocks TArray<UEdGraphPin*> NonOrphanPins = MeshNode->GetAllNonOrphanPins(); for (const UEdGraphPin* Pin : NonOrphanPins) { if (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(MeshNode->GetPinData(*Pin))) { if (PinData->GetLODIndex() == MeshPinData->GetLODIndex() && PinData->GetSectionIndex() == MeshPinData->GetSectionIndex()) { if (const UEdGraphPin* SourceLayoutConnectedPin = FollowInputPin(*Pin)) { const UCustomizableObjectNodeLayoutBlocks* LayoutNode = Cast<UCustomizableObjectNodeLayoutBlocks>(SourceLayoutConnectedPin->GetOwningNode()); if (LayoutNode && LayoutNode->Layout) { OutLayouts.Add(LayoutNode->Layout); } } } } } } } else if (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode())) { OutLayouts = TableNode->GetLayouts(SourceMeshPin); } };
160 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PostLoadToCustomVersion && BlockIds_DEPRECATED.Num() < Blocks_DEPRECATED.Num())
163   Объявляет — UCONodeSkeletalMeshSection* ParentMaterialNode = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
165   Объявляет — TArray<UCustomizableObjectLayout*> Layouts;
166   Если (ParentMaterialNode)
168     Вызывает GetLayouts(*ParentMaterialNode, Layouts)
171   Если (!Layouts.IsValidIndex(ParentLayoutIndex))
173     Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierEditSkeletalMeshSection refers to an invalid texture layout index %d. Parent node has %d layouts.", *GetOutermost()->GetName(), ParentLayoutIndex, Layouts.Num())
176   Иначе
178     Объявляет — UCustomizableObjectLayout* ParentLayout = Layouts[ParentLayoutIndex];
180     Если (Cast<UCONodeSkeletalMeshSection>(ParentMaterialNode))
182       Цикл — for (int32 IndexIndex = BlockIds_DEPRECATED.Num(); IndexIndex < Blocks_DEPRECATED.Num(); ++IndexIndex)
184         Объявляет — int32 BlockIndex = Blocks_DEPRECATED[IndexIndex];
185         Если (ParentLayout->Blocks.IsValidIndex(BlockIndex) )
187           Объявляет — const FGuid Id = ParentLayout->Blocks[BlockIndex].Id;
188           Если (Id.IsValid())
190             Вызывает BlockIds_DEPRECATED.Add(Id)
192           Иначе
194             Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierEditSkeletalMeshSection refers to an valid layout block %d but that block doesn't have an id.", *GetOutermost()->GetName(), BlockIndex )
198         Иначе
200           Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierEditSkeletalMeshSection refers to an invalid layout block index %d. Parent node has %d blocks.", *GetOutermost()->GetName(), BlockIndex, ParentLayout->Blocks.Num())
209 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UseUVRects)
212   Вызывает check(Layout->Blocks.IsEmpty())
214   Объявляет — UCONodeSkeletalMeshSection* ParentMaterialNode = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
216   Объявляет — TArray<UCustomizableObjectLayout*> ParentLayouts;
217   Если (ParentMaterialNode)
219     Вызывает GetLayouts(*ParentMaterialNode, ParentLayouts)
222   Если (!ParentLayouts.IsValidIndex(ParentLayoutIndex))
224     Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierEditSkeletalMeshSection refers to an invalid texture layout index %d. Parent node has %d layouts.", *GetOutermost()->GetName(), ParentLayoutIndex, ParentLayouts.Num())
227   Иначе
229     Объявляет — UCustomizableObjectLayout* ParentLayout = ParentLayouts[ParentLayoutIndex];
230     Объявляет — FIntPoint GridSize = ParentLayout->GetGridSize();
232     Вызывает Layout->SetGridSize(GridSize)
234     Если (Cast<UCONodeSkeletalMeshSection>(ParentMaterialNode))
236       Перебор — for (const FGuid& BlockId : BlockIds_DEPRECATED)
238         Объявляет — bool bSkipBlock = false;
239         Перебор — for (const FCustomizableObjectLayoutBlock& ExistingBlock : Layout->Blocks)
241           Если (ExistingBlock.Id == BlockId)
243             Записывает в bSkipBlock значение true
244             Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCONodeModifierEditSkeletalMeshSection has a duplicated layout block id. One has been ignored during version upgrade.", *GetOutermost()->GetName())
245             Выходит из ближайшего цикла или switch — break;
249         Если (bSkipBlock)
251           Переходит к следующей итерации — continue;
254         Объявляет — bool bFoundInParent = false;
255         Перебор — for (const FCustomizableObjectLayoutBlock& ParentBlock : ParentLayout->Blocks)
257           Если (ParentBlock.Id == BlockId)
259             Записывает в bFoundInParent значение true
261             Объявляет — FCustomizableObjectLayoutBlock NewBlock;
262             Записывает в NewBlock значение ParentBlock
265             Записывает в NewBlock.bReduceBothAxes значение false
266             Записывает в NewBlock.bReduceByTwo значение false
267             Записывает в NewBlock.Priority значение 0
269             Вызывает Layout->Blocks.Add(NewBlock)
270             Выходит из ближайшего цикла или switch — break;
274         Если (!bFoundInParent)
276           Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierEditSkeletalMeshSection refers to and invalid layout block. It has been ignored during version upgrade.", *GetOutermost()->GetName())
283 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterial)
285   Объявляет — UCONodeSkeletalMeshSection* ParentMaterial = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
287   Если (ParentMaterial)
289     Перебор — for (const FCustomizableObjectNodeEditMaterialImage& Image : Images_DEPRECATED)
291       Объявляет — const UEdGraphPin* ImagePin = FindPin(Image.Name);
292       Объявляет — const UEdGraphPin* PinMask = FindPin(Image.Name + " Mask");
293       Если (!ImagePin || !PinMask)
295         Переходит к следующей итерации — continue;
298       Объявляет — UCustomizableObjectNodeEditMaterialPinEditImageData* PinEditImageData = NewObject<UCustomizableObjectNodeEditMaterialPinEditImageData>(this);
299       Записывает в PinEditImageData->ImageId_DEPRECATED значение FGuid::NewGuid()
300       Записывает в PinEditImageData->PinMask значение PinMask
303       Объявляет — const int32 NumImages = ParentMaterial->GetNumParameters(EMaterialParameterType::Texture);
304       Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
306         Если (ParentMaterial->GetParameterName(EMaterialParameterType::Texture, ImageIndex).ToString() == Image.Name)
308           Записывает в PinEditImageData->ImageId_DEPRECATED значение ParentMaterial->GetParameterId(EMaterialParameterType::Texture, ImageIndex).ParameterId
309           Выходит из ближайшего цикла или switch — break;
313       Вызывает AddPinData(*ImagePin, *PinEditImageData)
317   Вызывает Images_DEPRECATED.Empty()
321 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterialPerformanceBug)
323   Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
325     Если (const UCustomizableObjectNodeEditMaterialPinEditImageData* PinData = Cast<UCustomizableObjectNodeEditMaterialPinEditImageData>(GetPinData(*Pin)))
327       Вызывает PinsParameter_DEPRECATED.Add(PinData->ImageId_DEPRECATED, FEdGraphPinReference(Pin))
332 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ConvertEditAndExtendToModifiers)
336   Записывает в PinsParameterMap значение PinsParameterMap_DEPRECATED
337   Вызывает PinsParameterMap_DEPRECATED.Empty()
339   Объявляет — UCustomizableObjectNode* ParentNode = GetCustomizableObjectExternalNode<UCustomizableObjectNode>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
341   Если (UCONodeSkeletalMeshSection* MeshSectionNode = Cast<UCONodeSkeletalMeshSection>(ParentNode))
343     Записывает в ReferenceMaterial значение MeshSectionNode->GetMaterial()
345   Иначе
345     Если (UCONodeModifierExtendSkeletalMeshSection* ExtendParentNode = Cast<UCONodeModifierExtendSkeletalMeshSection>(ParentNode))
347       Записывает в ReferenceMaterial значение ExtendParentNode->ReferenceMaterial
349     Иначе
352       Вызывает ensure(false)
353       Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierExtendSkeletalMeshSection version upgrade failed.", *GetOutermost()->GetName())
356   Вызывает ReconstructNode()
```

<a id="sym-521120"></a>

## UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup::__anon9610ecdd0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 98 · function

```
UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup::__anon9610ecdd0102(UCONodeSkeletalMeshSection& MeshSectionNode, TArray<UCustomizableObjectLayout*>& OutLayouts)
```

Лямбда AST · строки 98–157

```
97 Захват лямбды — []
99 Объявляет — UEdGraphPin* MeshPin = MeshSectionNode.GetMeshPin();
100 Если (!MeshPin)
102   Завершает вызов без значения
105 Объявляет — const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin);
106 Если (!ConnectedPin)
108   Завершает вызов без значения
111 Объявляет — const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false);
112 Если (!SourceMeshPin)
114   Завершает вызов без значения
117 Если (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode()))
119   Объявляет — UCustomizableObjectNodeSkeletalMeshPinDataMesh* MeshPinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataMesh>(MeshNode->GetPinData(*SourceMeshPin));
121   Если (!MeshPinData)
123     Завершает вызов без значения
127   Записывает в OutLayouts значение MeshPinData->Layouts
129   Если (OutLayouts.IsEmpty())
132     Объявляет — TArray<UEdGraphPin*> NonOrphanPins = MeshNode->GetAllNonOrphanPins();
133     Перебор — for (const UEdGraphPin* Pin : NonOrphanPins)
135       Если (const UCustomizableObjectNodeSkeletalMeshPinDataLayout* PinData = Cast<UCustomizableObjectNodeSkeletalMeshPinDataLayout>(MeshNode->GetPinData(*Pin)))
137         Если (PinData->GetLODIndex() == MeshPinData->GetLODIndex() && PinData->GetSectionIndex() == MeshPinData->GetSectionIndex())
140           Если (const UEdGraphPin* SourceLayoutConnectedPin = FollowInputPin(*Pin))
142             Объявляет — const UCustomizableObjectNodeLayoutBlocks* LayoutNode = Cast<UCustomizableObjectNodeLayoutBlocks>(SourceLayoutConnectedPin->GetOwningNode());
143             Если (LayoutNode && LayoutNode->Layout)
145               Вызывает OutLayouts.Add(LayoutNode->Layout)
153 Иначе
153   Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode()))
155     Записывает в OutLayouts значение TableNode->GetLayouts(SourceMeshPin)
```

<a id="sym-521121"></a>

## UCONodeModifierEditSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 361 · function

```
FText UCONodeModifierEditSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Edit_MeshSection", "Edit Mesh Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает LOCTEXT("Edit_MeshSection", "Edit Mesh Section")
```

<a id="sym-521122"></a>

## UCONodeModifierEditSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 367 · function

```
FString UCONodeModifierEditSkeletalMeshSection::GetRefreshMessage() const
```

Возвращает результат TEXT с аргументами "Source material has changed, texture channels might have been added, removed or renamed. Please refresh the parent material node to reflect those changes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает TEXT("Source material has changed, texture channels might have been added, removed or renamed. Please refresh the parent material node to reflect those changes.")
```

<a id="sym-521123"></a>

## UCONodeModifierEditSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 373 · function

```
FText UCONodeModifierEditSkeletalMeshSection::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Edit_Material_Tooltip", "Modify the texture parameters of an ancestor's material partially or completely.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает LOCTEXT("Edit_Material_Tooltip", "Modify the texture parameters of an ancestor's material partially or completely.")
```

<a id="sym-521124"></a>

## UCONodeModifierEditSkeletalMeshSection::SetLayoutIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.cpp, строка 379 · function

```
void UCONodeModifierEditSkeletalMeshSection::SetLayoutIndex(const int32 LayoutIndex)
```

Выполняет присваивание ParentLayoutIndex из LayoutIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 379–382

```
381 Записывает в ParentLayoutIndex значение LayoutIndex
```

<a id="sym-521125"></a>

## UCONodeModifierEditSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 52 · prototype

```
UE_API FText UCONodeModifierEditSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521121)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521126"></a>

## UCONodeModifierEditSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 53 · prototype

```
UE_API FText UCONodeModifierEditSkeletalMeshSection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521123)

<a id="sym-521127"></a>

## UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 56 · prototype

```
UE_API void UCONodeModifierEditSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521119)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521128"></a>

## UCONodeModifierEditSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 57 · prototype

```
UE_API void UCONodeModifierEditSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521114)

<a id="sym-521129"></a>

## UCONodeModifierEditSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 58 · prototype

```
UE_API FString UCONodeModifierEditSkeletalMeshSection::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521122)

<a id="sym-521130"></a>

## UCONodeModifierEditSkeletalMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 59 · prototype

```
UE_API bool UCONodeModifierEditSkeletalMeshSection::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521116)

<a id="sym-521131"></a>

## UCONodeModifierEditSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 60 · prototype

```
UE_API bool UCONodeModifierEditSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521117)

<a id="sym-521132"></a>

## UCONodeModifierEditSkeletalMeshSection::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 61 · prototype

```
UE_API bool UCONodeModifierEditSkeletalMeshSection::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521118)

<a id="sym-521133"></a>

## UCONodeModifierEditSkeletalMeshSection::SetLayoutIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 66 · prototype

```
UE_API void UCONodeModifierEditSkeletalMeshSection::SetLayoutIndex(const int32 LayoutIndex)
```

[Разбор связанной реализации](symbols-0522.md#sym-521124)

<a id="sym-521134"></a>

## UCONodeModifierEditSkeletalMeshSection::GetUsedImageMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierEditSkeletalMeshSection.h, строка 71 · prototype

```
UE_API const UEdGraphPin * UCONodeModifierEditSkeletalMeshSection::GetUsedImageMaskPin(const FNodeMaterialParameterId & ImageId) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521115)

Комментарий исходника

```
Returns the Image mask pin of the given Image that will be edited.

@returns Always returns a valid pin if EditsImage(const FGuid&) returns true.
```

<a id="sym-521135"></a>

## UCONodeModifierExtendSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 27 · function

```
void UCONodeModifierExtendSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 27–125

```
29 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
31 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ExtendMaterialRemoveImages)
33   Объявляет — const UCONodeSkeletalMeshSection* ParentMaterial = GetCustomizableObjectExternalNode<UCONodeSkeletalMeshSection>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
34   Если (ParentMaterial)
36     Перебор — for (const FCustomizableObjectNodeExtendMaterialImage& Image : Images_DEPRECATED)
38       Объявляет — const UEdGraphPin* ImagePin = FindPin(Image.Name);
39       Если (!ImagePin)
41         Переходит к следующей итерации — continue;
44       Объявляет — FGuid ImageId = FGuid::NewGuid();
47       Объявляет — const int32 NumImages = ParentMaterial->GetNumParameters(EMaterialParameterType::Texture);
48       Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
50         Если (ParentMaterial->GetParameterName(EMaterialParameterType::Texture, ImageIndex).ToString() == Image.Name)
52           Записывает в ImageId значение ParentMaterial->GetParameterId(EMaterialParameterType::Texture, ImageIndex).ParameterId
53           Выходит из ближайшего цикла или switch — break;
57       Вызывает PinsParameter_DEPRECATED.Add(ImageId, FEdGraphPinReference(ImagePin))
61   Вызывает Images_DEPRECATED.Empty()
64 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ConvertEditAndExtendToModifiers)
67   Записывает в PinsParameterMap значение PinsParameterMap_DEPRECATED
68   Вызывает PinsParameterMap_DEPRECATED.Empty()
70   Объявляет — UCustomizableObjectNode* ParentNode = GetCustomizableObjectExternalNode<UCustomizableObjectNode>(ParentMaterialObject_DEPRECATED.Get(), ParentMaterialNodeId_DEPRECATED);
71   Если (ParentNode)
74     Объявляет — FString NewLegacyTag = MakeNodeAutoTag(ParentNode);
75     Вызывает RequiredTags.Add(NewLegacyTag)
77     Если (UCONodeSkeletalMeshSection* MeshSectionNode = Cast<UCONodeSkeletalMeshSection>(ParentNode))
79       Записывает в ReferenceMaterial значение MeshSectionNode->GetMaterial()
80       Вызывает MeshSectionNode->Tags.AddUnique(NewLegacyTag)
82     Иначе
82       Если (UCONodeModifierExtendSkeletalMeshSection* ExtendParentNode = Cast<UCONodeModifierExtendSkeletalMeshSection>(ParentNode))
84         Записывает в ReferenceMaterial значение ExtendParentNode->ReferenceMaterial
85         Вызывает ExtendParentNode->Tags.AddUnique(NewLegacyTag)
87       Иначе
90         Вызывает ensure(false)
91         Вызывает UE_LOGF(LogMutable, Warning, "[%ls] UCONodeModifierExtendSkeletalMeshSection version upgrade failed.", *GetOutermost()->GetName())
96     Объявляет — UCustomizableObject* ThisNodeObject = GraphTraversal::GetObject(*this);
97     Если (ParentMaterialObject_DEPRECATED != ThisNodeObject)
99       Объявляет — FLegacyTag LegacyTag;
100       Записывает в LegacyTag.ParentObject значение ParentMaterialObject_DEPRECATED
101       Записывает в LegacyTag.ParentNode значение ParentMaterialNodeId_DEPRECATED
102       Записывает в LegacyTag.Tag значение NewLegacyTag
103       Вызывает LegacyBackportsRequiredTags.AddUnique(LegacyTag)
106   Иначе
109     Вызывает UE_LOGF(LogMutable, Log, "[%ls] UCONodeModifierExtendSkeletalMeshSection has no parent. It will not be upgraded.", *GetOutermost()->GetName())
112   Вызывает ReconstructNode()
115 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
117   Если (!EnableTagsPinRef.Get())
119     Объявляет — UEdGraphPin* EnableTagsPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Enable Tags"), LOCTEXT("EnableTags", "Enable Tags"));
120     Записывает в EnableTagsPin->PinType.ContainerType значение EPinContainerType::Array
121     Записывает в EnableTagsPin->PinToolTip значение "List of Tags that this node will Enable"
122     Записывает в EnableTagsPinRef значение EnableTagsPin
```

<a id="sym-521136"></a>

## UCONodeModifierExtendSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 128 · function

```
void UCONodeModifierExtendSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 128–161

```
130 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
132 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Mesh, TEXT("Add Mesh"), LOCTEXT("AddMesh", "Add Mesh"))
135 Вызывает Super::AllocateDefaultPins(RemapPins)
139 Объявляет — UEdGraphPin* EnableTagsPin = CustomCreatePin(EGPD_Input, Schema->PC_String, TEXT("Enable Tags"), LOCTEXT("EnableTags", "Enable Tags"));
140 Записывает в EnableTagsPin->PinType.ContainerType значение EPinContainerType::Array
141 Записывает в EnableTagsPin->PinToolTip значение "List of Tags that this node will Enable"
142 Записывает в EnableTagsPinRef значение EnableTagsPin
147 Объявляет — const int32 NumImages = GetNumParameters(EMaterialParameterType::Texture);
148 Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
150   Объявляет — const FName ImageName = GetParameterName(EMaterialParameterType::Texture, ImageIndex);
151   Объявляет — UEdGraphPin* PinImage = CustomCreatePin(EGPD_Input, Schema->PC_Texture, ImageName, FText::FromName(ImageName));
153   Объявляет — const FNodeMaterialParameterId ImageId = GetParameterId(EMaterialParameterType::Texture, ImageIndex);
155   Вызывает PinsParameterMap.Add(ImageId, FEdGraphPinReference(PinImage))
160 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Modifier, TEXT("Modifier"), LOCTEXT("Modifier", "Modifier"))
```

<a id="sym-521137"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 164 · function

```
FText UCONodeModifierExtendSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Extend_MeshSection", "Extend Mesh Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LOCTEXT("Extend_MeshSection", "Extend Mesh Section")
```

<a id="sym-521138"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 170 · function

```
FString UCONodeModifierExtendSkeletalMeshSection::GetRefreshMessage() const
```

Возвращает результат TEXT с аргументами "The Reference Material has changed, texture channels might have been added, removed or renamed. Please refresh to reflect those changes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает TEXT("The Reference Material has changed, texture channels might have been added, removed or renamed. Please refresh to reflect those changes.")
```

<a id="sym-521139"></a>

## UCONodeModifierExtendSkeletalMeshSection::AddMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 176 · function

```
UEdGraphPin * UCONodeModifierExtendSkeletalMeshSection::AddMeshPin() const
```

AST · строки 176–179

```
178 Возвращает FindPin(TEXT("Add Mesh"))
```

<a id="sym-521140"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 182 · function

```
UEdGraphPin * UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsPin() const
```

Возвращает результат EnableTagsPinRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает EnableTagsPinRef.Get()
```

<a id="sym-521141"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 188 · function

```
TArray<UCustomizableObjectLayout * > UCONodeModifierExtendSkeletalMeshSection::GetLayouts() const
```

AST · строки 188–211

```
190 Объявляет — TArray<UCustomizableObjectLayout*> Result;
192 Если (UEdGraphPin* MeshPin = AddMeshPin())
194   Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin))
196     Если (const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false))
198       Если (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode()))
200         Записывает в Result значение MeshNode->GetLayouts(*SourceMeshPin)
202       Иначе
202         Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode()))
204           Записывает в Result значение TableNode->GetLayouts(SourceMeshPin)
210 Возвращает Result
```

<a id="sym-521142"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 214 · function

```
FText UCONodeModifierExtendSkeletalMeshSection::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Extend_Material_Tooltip", "Extend a mesh section: add a new mesh fragment, and add its corresponding texture to the modified material texture parameters.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает LOCTEXT("Extend_Material_Tooltip", "Extend a mesh section: add a new mesh fragment, and add its corresponding texture to the modified material texture parameters.")
```

<a id="sym-521143"></a>

## UCONodeModifierExtendSkeletalMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 220 · function

```
bool UCONodeModifierExtendSkeletalMeshSection::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–223

```
222 Возвращает true
```

<a id="sym-521144"></a>

## UCONodeModifierExtendSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 226 · function

```
bool UCONodeModifierExtendSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 226–238

```
228 Цикл — for (TMap<FNodeMaterialParameterId, FEdGraphPinReference>::TIterator It = PinsParameterMap.CreateIterator(); It; ++It)
230   Если (It.Value().Get() == &Pin)
232     Вызывает It.RemoveCurrent()
233     Выходит из ближайшего цикла или switch — break;
237 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521145"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 241 · function

```
TArray<FString> UCONodeModifierExtendSkeletalMeshSection::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext)
```

AST · строки 241–275

```
243 Объявляет — const UEdGraphPin* TagsPin = GetEnableTagsPin();
245 Если (!TagsPin)
247   Возвращает Tags
250 Объявляет — const TArray<UEdGraphPin*> ConnectedPins = FollowInputPinArray(*TagsPin);
253 Если (ConnectedPins.Num())
255   Объявляет — TArray<FString> OutTags;
257   Перебор — for (const UEdGraphPin* StringPin : ConnectedPins)
259     Объявляет — const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*StringPin, MacroContext);
261     Если (SourceStringPin)
263       Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
265         Вызывает OutTags.AddUnique(StringNode->Value)
271   Возвращает OutTags
274 Возвращает Tags
```

<a id="sym-521146"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 278 · function

```
TArray<FString> * UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsArray()
```

Применяет унарный оператор & к Tags и возвращает результат.

AST · строки 278–281

```
280 Возвращает &Tags
```

<a id="sym-521147"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.cpp, строка 284 · function

```
FString UCONodeModifierExtendSkeletalMeshSection::GetInternalTagDisplayName()
```

AST · строки 284–288

```
286 Объявляет — UMaterialInterface* Material = ReferenceMaterial;
287 Возвращает FString::Printf(TEXT("Extend Mesh [%s]"), Material ? *Material->GetName() : TEXT("no-material"))
```

<a id="sym-521148"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 42 · prototype

```
UE_API FText UCONodeModifierExtendSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521137)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521149"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 43 · prototype

```
UE_API FText UCONodeModifierExtendSkeletalMeshSection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521142)

<a id="sym-521150"></a>

## UCONodeModifierExtendSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 46 · prototype

```
UE_API void UCONodeModifierExtendSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521135)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521151"></a>

## UCONodeModifierExtendSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 47 · prototype

```
UE_API void UCONodeModifierExtendSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521136)

<a id="sym-521152"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 48 · prototype

```
UE_API FString UCONodeModifierExtendSkeletalMeshSection::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521138)

<a id="sym-521153"></a>

## UCONodeModifierExtendSkeletalMeshSection::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 49 · prototype

```
UE_API bool UCONodeModifierExtendSkeletalMeshSection::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521143)

<a id="sym-521154"></a>

## UCONodeModifierExtendSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 50 · prototype

```
UE_API bool UCONodeModifierExtendSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521144)

<a id="sym-521155"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 51 · prototype

```
UE_API TArray<FString> UCONodeModifierExtendSkeletalMeshSection::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr)
```

[Разбор связанной реализации](symbols-0522.md#sym-521145)

<a id="sym-521156"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 52 · prototype

```
UE_API TArray<FString> * UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsArray()
```

[Разбор связанной реализации](symbols-0522.md#sym-521146)

<a id="sym-521157"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 53 · prototype

```
UE_API FString UCONodeModifierExtendSkeletalMeshSection::GetInternalTagDisplayName()
```

[Разбор связанной реализации](symbols-0522.md#sym-521147)

<a id="sym-521158"></a>

## UCONodeModifierExtendSkeletalMeshSection::AddMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 56 · prototype

```
UE_API UEdGraphPin * UCONodeModifierExtendSkeletalMeshSection::AddMeshPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521139)

Комментарий исходника

```
Own interface
```

<a id="sym-521159"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 57 · prototype

```
UE_API UEdGraphPin * UCONodeModifierExtendSkeletalMeshSection::GetEnableTagsPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521140)

<a id="sym-521160"></a>

## UCONodeModifierExtendSkeletalMeshSection::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierExtendSkeletalMeshSection.h, строка 59 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCONodeModifierExtendSkeletalMeshSection::GetLayouts() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521141)

<a id="sym-521161"></a>

## UCONodeModifierMutableSkeletalMeshMerge::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 24 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 24–31

```
26 Вызывает Super::AllocateDefaultPins(RemapPins)
28 Записывает в ParentSkeletalMeshNamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Skeletal Mesh Name"), LOCTEXT("SkeletalMeshName", "Skeletal Mesh Name"))
29 Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Added"), LOCTEXT("CONodeModifierSkeletalMeshMerge_ToAddSkeletalMeshName", "Added"))
30 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
```

<a id="sym-521162"></a>

## UCONodeModifierMutableSkeletalMeshMerge::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 34 · function

```
bool UCONodeModifierMutableSkeletalMeshMerge::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-521163"></a>

## UCONodeModifierMutableSkeletalMeshMerge::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 40 · function

```
bool UCONodeModifierMutableSkeletalMeshMerge::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–45

```
44 Возвращает true
```

<a id="sym-521164"></a>

## UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 48 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 48–314

```
50 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
52 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
54   Если (!ParentSkeletalMeshNamePin.Get())
56     Записывает в ParentSkeletalMeshNamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Component Name"), LOCTEXT("ComponentName", "Component Name"))
60 Иначе
60   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeComponentMeshAddToNumLODs)
62     Объявляет — constexpr int32 NewNumLODs = 8;
64     Цикл — for (int32 LODIndex = NumLODs_DEPRECATED; LODIndex < NewNumLODs; ++LODIndex)
66       Объявляет — FString LODName = FString::Printf(TEXT("LOD %d"), LODIndex);
68       Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
69       Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
71       Вызывает LODPins_DEPRECATED.Add(Pin)
74     Записывает в NumLODs_DEPRECATED значение NewNumLODs
76     Объявляет — UEdGraphPin* NamePin = ParentSkeletalMeshNamePin.Get();
78     Объявляет — const int32 Index = Pins.IndexOfByPredicate([&](const UEdGraphPin* Pin) { return Pin == NamePin; });
79     Если (Index != INDEX_NONE)
81       Вызывает Pins.RemoveAt(Index)
82       Вызывает Pins.Add(NamePin)
86   Иначе
86     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ComponentAddSkeletalMeshChangedInputsOrder)
88       Объявляет — auto RemappingFunction = [&](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Remapper) -> void { ParentSkeletalMeshNamePin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Component Name"), LOCTEXT("ComponentName", "Component Name")); OutputPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component); LODPins_DEPRECATED.Empty(NumLODs_DEPRECATED); for (int32 LODIndex = 0; LODIndex < NumLODs_DEPRECATED; ++LODIndex) { FString LODName = FString::Printf(TEXT("LOD %d"), LODIndex); UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName)); Pin->PinType.ContainerType = EPinContainerType::Array; LODPins_DEPRECATED.Add(Pin); } };
105       Вызывает FixupReconstructPins(CreateRemapPinsByName(), RemappingFunction)
108     Иначе
108       Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ComponentAddNodeModifierOutputPin)
111         Вызывает check(ParentSkeletalMeshNamePin.Get())
113         Объявляет — UEdGraphPin* ParentComponentPinPointer = ParentSkeletalMeshNamePin.Get();
115         Объявляет — TArray<UEdGraphPin*> LinkedTo = ParentComponentPinPointer->LinkedTo;
116         Если (LinkedTo.Num())
118           Вызывает check (LinkedTo.Num() == 1)
121           Вызывает ParentComponentPinPointer->BreakAllPinLinks(true, false)
124         Вызывает RemovePin(ParentComponentPinPointer)
127         Записывает в ParentComponentPinPointer значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Skeletal Mesh Name"), LOCTEXT("SkeletalMeshName", "Skeletal Mesh Name"))
128         Вызывает Pins.Remove(ParentComponentPinPointer)
129         Вызывает Pins.Insert(ParentComponentPinPointer, 0)
131         Записывает в ParentSkeletalMeshNamePin значение ParentComponentPinPointer
133         Если (LinkedTo.Num())
135           Вызывает ParentSkeletalMeshNamePin.Get()->MakeLinkTo(LinkedTo[0])
140         Вызывает check(OutputPin.Get())
142         Объявляет — UCustomizableObjectNode* LinkedNode = nullptr;
145         Объявляет — const TArray<UEdGraphPin*> PinConnections = OutputPin.Get()->LinkedTo;
146         Если (PinConnections.Num())
149           Вызывает check(PinConnections.Num() == 1)
151           Объявляет — UEdGraphNode* OwningNode = PinConnections[0]->GetOwningNode();
152           Записывает в LinkedNode значение CastChecked<UCustomizableObjectNode>(OwningNode)
157         Если (LinkedNode)
159           Объявляет — auto ReplaceOutputPinLambda = [&]() -> void { UEdGraphPin* OutputPinPointer = OutputPin.Get(); // Remove component type output pin and create a replacement for it OutputPinPointer->BreakAllPinLinks(true, false); RemovePin(OutputPinPointer); OutputPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier); };
170           Объявляет — UEdGraph* Graph = GetGraph();
171           Вызывает check(Graph)
174           Если (UCustomizableObjectNodeObject* LinkedBaseObjectNode = Cast<UCustomizableObjectNodeObject>(LinkedNode))
176             Вызывает ReplaceOutputPinLambda()
178             Объявляет — UEdGraphPin* OtherNodeInputPin = LinkedBaseObjectNode->ModifiersPin();
179             Вызывает OutputPin.Get()->MakeLinkTo(OtherNodeInputPin)
181             Вызывает Graph->NotifyNodeChanged(LinkedBaseObjectNode)
183           Иначе
183             Если (UCustomizableObjectNodeObjectChild* LinkedChildObject = Cast<UCustomizableObjectNodeObjectChild>(LinkedNode))
185               Вызывает ReplaceOutputPinLambda()
187               Объявляет — UEdGraphPin* OtherNodeInputPin = LinkedChildObject->ModifiersPin();
188               Вызывает OutputPin.Get()->MakeLinkTo(OtherNodeInputPin)
190               Вызывает Graph->NotifyNodeChanged(LinkedChildObject)
192             Иначе
195               Записывает в OutputPin.Get()->bOrphanedPin значение true
196               Вызывает SetRefreshNodeWarning()
199               Объявляет — const FText Message = FText::Format(LOCTEXT("UCONodeSkeletalMeshAddTo_FailureToUpdateComponentPinMessage", "The node Component pin is connected to a [{0}] node which has no equivalent modifier based alternative. Manual update will be needed."), FText::FromString(LinkedNode->GetName()));
200               Вызывает FCustomizableObjectEditorLogger::CreateLog(Message) .Severity(EMessageSeverity::Warning) .Context(*this) .BaseObject(false) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
208               Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
213       Иначе
213         Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ModifierSkeletalMeshMergeUseSkeletalMeshPin)
216           Вызывает check(!SkeletalMeshPin.Get())
217           Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Skeletal Mesh"), LOCTEXT("SkeletalMesh", "Skeletal Mesh"))
220           Если (UEdGraphPin* SkeletalMeshPinPtr = SkeletalMeshPin.Get())
222             Вызывает Pins.Remove(SkeletalMeshPinPtr)
224             Объявляет — int32 InsertIndex = 0;
225             Если (UEdGraphPin* NamePinPtr = ParentSkeletalMeshNamePin.Get())
227               Объявляет — const int32 NameIndex = Pins.IndexOfByKey(NamePinPtr);
228               Если (NameIndex != INDEX_NONE)
230                 Записывает в InsertIndex значение NameIndex + 1
234             Вызывает Pins.Insert(SkeletalMeshPinPtr, InsertIndex)
238           Объявляет — bool bIsAtLeastOneLODPinConnected = false;
239           Перебор — for (const FEdGraphPinReference& LODPinRef : LODPins_DEPRECATED)
241             Объявляет — const UEdGraphPin* LODPin = LODPinRef.Get();
242             Вызывает check(LODPin)
243             Если (!LODPin->LinkedTo.IsEmpty())
245               Записывает в bIsAtLeastOneLODPinConnected значение true
246               Выходит из ближайшего цикла или switch — break;
251           Если (bIsAtLeastOneLODPinConnected)
253             Объявляет — UEdGraph* Graph = GetGraph();
254             Вызывает check(Graph)
256             Объявляет — constexpr float Separation = 400;
257             Объявляет — const FVector2D DefaultSpawnPosition = FVector2D(GetNodePosX(), GetNodePosY());
259             Объявляет — UCONodeSkeletalMeshMake_V2* MakeMutableMeshNode = Cast<UCONodeSkeletalMeshMake_V2>( FCustomizableObjectSchemaAction_NewNode::CreateNode(Graph, nullptr, DefaultSpawnPosition, Cast<UEdGraphNode>(NewObject<UCONodeSkeletalMeshMake_V2>())));
263             Вызывает MakeMutableMeshNode->SkeletalMeshPin.Get()->MakeLinkTo(SkeletalMeshPin.Get(), false)
266             Объявляет — const int32 NumDeprecatedLODPins = LODPins_DEPRECATED.Num();
267             Цикл — for (int32 LODIndex = MakeMutableMeshNode->LODPins.Num(); LODIndex < NumDeprecatedLODPins; ++LODIndex)
269               Объявляет — const FString LODName = FString::Printf(TEXT("LOD %d"), LODIndex);
271               Объявляет — UEdGraphPin* LODPin = MakeMutableMeshNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
272               Записывает в LODPin->PinType.ContainerType значение EPinContainerType::Array
274               Вызывает MakeMutableMeshNode->LODPins.Add(LODPin)
277             Вызывает check(MakeMutableMeshNode->LODPins.Num() >= NumDeprecatedLODPins)
280             Цикл — for (int32 LODIndex = 0; LODIndex < NumDeprecatedLODPins; ++LODIndex)
282               Объявляет — UEdGraphPin* MakeNodeLODPin = MakeMutableMeshNode->LODPins[LODIndex].Get();
283               Объявляет — UEdGraphPin* ThisNodeLODPin = LODPins_DEPRECATED[LODIndex].Get();
285               Перебор — for (UEdGraphPin* LinkedToPin : ThisNodeLODPin->LinkedTo)
287                 Вызывает MakeNodeLODPin->MakeLinkTo(LinkedToPin, false)
290               Вызывает ThisNodeLODPin->BreakAllPinLinks(false, false)
294             Вызывает SetNodePosX(DefaultSpawnPosition.X + MakeMutableMeshNode->GetWidth() + Separation)
296             Вызывает Graph->NotifyNodeChanged(MakeMutableMeshNode)
300           Перебор — for (const FEdGraphPinReference& LODPinRef : LODPins_DEPRECATED)
302             Если (UEdGraphPin* LODPin = LODPinRef.Get())
304               Вызывает CustomRemovePin(*LODPin)
307           Вызывает LODPins_DEPRECATED.Reset()
309           Если (UEdGraph* Graph = GetGraph())
311             Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-521165"></a>

## UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 78 · function

```
UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320102(const UEdGraphPin* Pin)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [&]
78 Возвращает Pin == NamePin
```

<a id="sym-521166"></a>

## UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 89 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320202(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Remapper)
```

Лямбда AST · строки 89–103

```
88 Захват лямбды — [&]
90 Записывает в ParentSkeletalMeshNamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Component Name"), LOCTEXT("ComponentName", "Component Name"))
91 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component)
93 Вызывает LODPins_DEPRECATED.Empty(NumLODs_DEPRECATED)
94 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs_DEPRECATED; ++LODIndex)
96   Объявляет — FString LODName = FString::Printf(TEXT("LOD %d"), LODIndex);
98   Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
99   Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
101   Вызывает LODPins_DEPRECATED.Add(Pin)
```

<a id="sym-521167"></a>

## UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 160 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup::__anon0c79ba320302()
```

Лямбда AST · строки 160–168

```
159 Захват лямбды — [&]
161 Объявляет — UEdGraphPin* OutputPinPointer = OutputPin.Get();
164 Вызывает OutputPinPointer->BreakAllPinLinks(true, false)
165 Вызывает RemovePin(OutputPinPointer)
167 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
```

<a id="sym-521168"></a>

## UCONodeModifierMutableSkeletalMeshMerge::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 317 · function

```
bool UCONodeModifierMutableSkeletalMeshMerge::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 317–320

```
319 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-521169"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 323 · function

```
FText UCONodeModifierMutableSkeletalMeshMerge::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 323–334

```
325 Объявляет — const UEdGraphPin* ParentCompNamePin = GetParentSkeletalMeshNamePin();
326 Если (ParentCompNamePin && ParentCompNamePin->PinId == Pin.PinId)
328   Возвращает FText::FromName(GetParentSkeletalMeshName())
330 Иначе
332   Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521170"></a>

## UCONodeModifierMutableSkeletalMeshMerge::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 337 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 337–352

```
339 Объявляет — const UEdGraphPin* ParentCompNamePin = GetParentSkeletalMeshNamePin();
340 Если (ParentCompNamePin && ParentCompNamePin->PinId == Pin.PinId)
342   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeComponent_SetParentComponentPinEditableNameTransaction", "Change ParentComponentName PinName"));
343   Вызывает Modify()
345   Вызывает SetParentSkeletalMeshName(FName(*InValue.ToString()))
346   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
348 Иначе
350   Вызывает Super::SetPinEditableName(Pin, InValue)
```

<a id="sym-521171"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 355 · function

```
FText UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "ModifierMutableSkeletalMeshMerge_NodeTitle", "Skeletal Mesh Merge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает LOCTEXT("ModifierMutableSkeletalMeshMerge_NodeTitle", "Skeletal Mesh Merge")
```

<a id="sym-521172"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 361 · function

```
FLinearColor UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Modifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Modifier)
```

<a id="sym-521173"></a>

## UCONodeModifierMutableSkeletalMeshMerge::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 367 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 367–373

```
369 Если (Pin == GetParentSkeletalMeshNamePin())
371   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-521174"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 376 · function

```
FName UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 376–392

```
378 Если (const UEdGraphPin* ParentNamePin = GetParentSkeletalMeshNamePin())
380   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*ParentNamePin))
382     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
384     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
386       Возвращает FName(StringNode->Value)
391 Возвращает ParentSkeletalMeshName
```

<a id="sym-521175"></a>

## UCONodeModifierMutableSkeletalMeshMerge::SetParentSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 395 · function

```
void UCONodeModifierMutableSkeletalMeshMerge::SetParentSkeletalMeshName(const FName & InSkeletalMeshName)
```

Выполняет присваивание ParentSkeletalMeshName из InSkeletalMeshName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в ParentSkeletalMeshName значение InSkeletalMeshName
```

<a id="sym-521176"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.cpp, строка 401 · function

```
UEdGraphPin * UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshNamePin() const
```

Возвращает результат ParentSkeletalMeshNamePin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает ParentSkeletalMeshNamePin.Get()
```

<a id="sym-521177"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 18 · prototype

```
FText UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521171)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-521178"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 19 · prototype

```
FLinearColor UCONodeModifierMutableSkeletalMeshMerge::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521172)

<a id="sym-521179"></a>

## UCONodeModifierMutableSkeletalMeshMerge::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 20 · prototype

```
void UCONodeModifierMutableSkeletalMeshMerge::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521173)

<a id="sym-521180"></a>

## UCONodeModifierMutableSkeletalMeshMerge::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 23 · prototype

```
bool UCONodeModifierMutableSkeletalMeshMerge::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521162)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521181"></a>

## UCONodeModifierMutableSkeletalMeshMerge::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 24 · prototype

```
bool UCONodeModifierMutableSkeletalMeshMerge::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521163)

<a id="sym-521182"></a>

## UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 25 · prototype

```
void UCONodeModifierMutableSkeletalMeshMerge::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521164)

<a id="sym-521183"></a>

## UCONodeModifierMutableSkeletalMeshMerge::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 26 · prototype

```
bool UCONodeModifierMutableSkeletalMeshMerge::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521168)

<a id="sym-521184"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 27 · prototype

```
FText UCONodeModifierMutableSkeletalMeshMerge::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521169)

<a id="sym-521185"></a>

## UCONodeModifierMutableSkeletalMeshMerge::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 28 · prototype

```
void UCONodeModifierMutableSkeletalMeshMerge::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521170)

<a id="sym-521186"></a>

## UCONodeModifierMutableSkeletalMeshMerge::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 33 · prototype

```
void UCONodeModifierMutableSkeletalMeshMerge::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521161)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521187"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 37 · prototype

```
FName UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521174)

Комментарий исходника

```
Own interface
```

<a id="sym-521188"></a>

## UCONodeModifierMutableSkeletalMeshMerge::SetParentSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 38 · prototype

```
void UCONodeModifierMutableSkeletalMeshMerge::SetParentSkeletalMeshName(const FName & InSkeletalMeshName)
```

[Разбор связанной реализации](symbols-0522.md#sym-521175)

<a id="sym-521189"></a>

## UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshMerge.h, строка 39 · prototype

```
UEdGraphPin * UCONodeModifierMutableSkeletalMeshMerge::GetParentSkeletalMeshNamePin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521176)

<a id="sym-521190"></a>

## UCONodeModifierSkeletalMeshSection::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 22 · function

```
void UCONodeModifierSkeletalMeshSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22–33

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
26 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
28   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeModifierSkeletalMeshSection, ReferenceMaterial))
30     Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-521191"></a>

## UCONodeModifierSkeletalMeshSection::UsesImage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 36 · function

```
bool UCONodeModifierSkeletalMeshSection::UsesImage(const FNodeMaterialParameterId & ImageId) const
```

AST · строки 36–46

```
38 Если (const UEdGraphPin* Pin = GetUsedImagePin(ImageId))
40   Возвращает FollowInputPin(*Pin) != nullptr
42 Иначе
44   Возвращает false
```

<a id="sym-521192"></a>

## UCONodeModifierSkeletalMeshSection::GetUsedImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 49 · function

```
const UEdGraphPin * UCONodeModifierSkeletalMeshSection::GetUsedImagePin(const FNodeMaterialParameterId & ImageId) const
```

AST · строки 49–60

```
51 Если (const FEdGraphPinReference* PinReference = PinsParameterMap.Find(ImageId))
53   Если (const UEdGraphPin& Pin = *PinReference->Get(); !IsPinOrphan(Pin))
55     Возвращает &Pin
59 Возвращает nullptr
```

<a id="sym-521193"></a>

## UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 63 · function

```
bool UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 63–91

```
65 Объявляет — const bool bOutdated = [&, this]() { for (const TTuple<FNodeMaterialParameterId, FEdGraphPinReference> Pair : PinsParameterMap) { const UEdGraphPin& Pin = *Pair.Value.Get(); if (!IsPinOrphan(Pin)) { bool bHas = UCONodeSkeletalMeshSection::HasParameter(ReferenceMaterial,Pair.Key); if (UsesImage(Pair.Key) && !bHas) { return true; } } } return false; }();
84 Если (!bOutdated && bHasCompilerMessage)
86   Вызывает RemoveWarnings()
87   Вызывает GetGraph()->NotifyGraphChanged()
90 Возвращает bOutdated
```

<a id="sym-521194"></a>

## UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh::__anon2a3576970102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 66 · function

```
UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh::__anon2a3576970102()
```

Лямбда AST · строки 66–81

```
65 Захват лямбды — [&, this]
67 Перебор — for (const TTuple<FNodeMaterialParameterId, FEdGraphPinReference> Pair : PinsParameterMap)
69   Объявляет — const UEdGraphPin& Pin = *Pair.Value.Get();
70   Если (!IsPinOrphan(Pin))
72     Объявляет — bool bHas = UCONodeSkeletalMeshSection::HasParameter(ReferenceMaterial,Pair.Key);
73     Если (UsesImage(Pair.Key) && !bHas)
75       Возвращает true
80 Возвращает false
```

<a id="sym-521195"></a>

## UCONodeModifierSkeletalMeshSection::GetNumParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 94 · function

```
int32 UCONodeModifierSkeletalMeshSection::GetNumParameters(const EMaterialParameterType Type) const
```

AST · строки 94–104

```
96 Если (ReferenceMaterial)
98   Возвращает ReferenceMaterial->GetCachedExpressionData().GetParameterTypeEntry(Type).ParameterInfoSet.Num()
100 Иначе
102   Возвращает 0
```

<a id="sym-521196"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 107 · function

```
FNodeMaterialParameterId UCONodeModifierSkeletalMeshSection::GetParameterId(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 107–123

```
109 Объявляет — const FMaterialCachedExpressionData& Data = ReferenceMaterial->GetCachedExpressionData();
111 Если (Data.EditorOnlyData)
113   Если (Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo.Num() != 0)
115     Объявляет — const FGuid ParameterId = Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo[ParameterIndex].ExpressionGuid;
116     Объявляет — const int32 LayerIndex = GetParameterLayerIndex(Type, ParameterIndex);
118     Возвращает { ParameterId, LayerIndex }
122 Возвращает FNodeMaterialParameterId()
```

<a id="sym-521197"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 126 · function

```
FName UCONodeModifierSkeletalMeshSection::GetParameterName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 126–146

```
128 Вызывает check(ReferenceMaterial)
130 Объявляет — const FMaterialCachedParameterEntry& Entry = ReferenceMaterial->GetCachedExpressionData().GetParameterTypeEntry(Type);
132 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
134   Объявляет — const int32 IteratorIndex = It.GetId().AsInteger();
136   Если (IteratorIndex == ParameterIndex)
138     Возвращает (*It).Name
143 Вызывает check(false)
145 Возвращает FName()
```

<a id="sym-521198"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 149 · function

```
int32 UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex(const UMaterialInterface * InMaterial,const EMaterialParameterType Type,const int32 ParameterIndex)
```

AST · строки 149–169

```
151 Вызывает check(InMaterial)
153 Объявляет — const FMaterialCachedParameterEntry& Entry = InMaterial->GetCachedExpressionData().GetParameterTypeEntry(Type);
155 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
157   Объявляет — const int32 IteratorIndex = It.GetId().AsInteger();
159   Если (IteratorIndex == ParameterIndex)
161     Возвращает (*It).Index
166 Вызывает check(false)
168 Возвращает -1
```

<a id="sym-521199"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 172 · function

```
int32 UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 172–175

```
174 Возвращает GetParameterLayerIndex(ReferenceMaterial.Get(), Type, ParameterIndex)
```

<a id="sym-521200"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.cpp, строка 178 · function

```
FText UCONodeModifierSkeletalMeshSection::GetParameterLayerName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST с фрагментами · строки 178–189

```
180 Вызывает check(ReferenceMaterial)
182 Объявляет — int32 LayerIndex = GetParameterLayerIndex(Type, ParameterIndex);
184 Объявляет — FMaterialLayersFunctions LayersValue;
185 Вызывает ReferenceMaterial->GetMaterialLayers(LayersValue)
188 Возвращает LayersValue.EditorOnly.LayerNames.IsValidIndex(LayerIndex) ? LayersValue.EditorOnly.LayerNames[LayerIndex] : FText()
```

<a id="sym-521201"></a>

## UCONodeModifierSkeletalMeshSection::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 37 · prototype

```
UE_API void UCONodeModifierSkeletalMeshSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521190)

<a id="sym-521202"></a>

## UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 40 · prototype

```
UE_API bool UCONodeModifierSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0522.md#sym-521193)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521203"></a>

## UCONodeModifierSkeletalMeshSection::UsesImage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 45 · prototype

```
UE_API bool UCONodeModifierSkeletalMeshSection::UsesImage(const FNodeMaterialParameterId & ImageId) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521191)

<a id="sym-521204"></a>

## UCONodeModifierSkeletalMeshSection::GetUsedImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 48 · prototype

```
UE_API const UEdGraphPin * UCONodeModifierSkeletalMeshSection::GetUsedImagePin(const FNodeMaterialParameterId & ImageId) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521192)

<a id="sym-521205"></a>

## UCONodeModifierSkeletalMeshSection::GetNumParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 51 · prototype

```
UE_API int32 UCONodeModifierSkeletalMeshSection::GetNumParameters(const EMaterialParameterType Type) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521195)

<a id="sym-521206"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 52 · prototype

```
UE_API FNodeMaterialParameterId UCONodeModifierSkeletalMeshSection::GetParameterId(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521196)

<a id="sym-521207"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 53 · prototype

```
UE_API FName UCONodeModifierSkeletalMeshSection::GetParameterName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521197)

<a id="sym-521208"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 54 · prototype

```
UE_API int32 UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex(const UMaterialInterface * InMaterial,const EMaterialParameterType Type,const int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-0522.md#sym-521198)

<a id="sym-521209"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 55 · prototype

```
UE_API int32 UCONodeModifierSkeletalMeshSection::GetParameterLayerIndex(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521199)

<a id="sym-521210"></a>

## UCONodeModifierSkeletalMeshSection::GetParameterLayerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierSkeletalMeshSection.h, строка 56 · prototype

```
UE_API FText UCONodeModifierSkeletalMeshSection::GetParameterLayerName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521200)

<a id="sym-521211"></a>

## UCONodeModifierTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.cpp, строка 12 · function

```
FText UCONodeModifierTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Bone_Hierarchy_Modifier", "Mesh Transform In Bone Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("Transform_Mesh_In_Bone_Hierarchy_Modifier", "Mesh Transform In Bone Hierarchy")
```

<a id="sym-521212"></a>

## UCONodeModifierTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.cpp, строка 18 · function

```
FText UCONodeModifierTransformWithBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Bone_Hierarchy_Modifier_Tooltip", "Applies a transform to the vertices of a mesh that are skinned to the target bone or its child bones". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("Transform_Mesh_In_Bone_Hierarchy_Modifier_Tooltip", "Applies a transform to the vertices of a mesh that are skinned to the target bone or its child bones")
```

<a id="sym-521213"></a>

## UCONodeModifierTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.cpp, строка 24 · function

```
void UCONodeModifierTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 24–32

```
26 Записывает в TransformPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Transform)
28 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Modifier)
31 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-521214"></a>

## UCONodeModifierTransformWithBone::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.cpp, строка 35 · function

```
UEdGraphPin * UCONodeModifierTransformWithBone::GetOutputPin() const
```

Возвращает результат OutputPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает OutputPin.Get()
```

<a id="sym-521215"></a>

## UCONodeModifierTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.h, строка 25 · prototype

```
FText UCONodeModifierTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521211)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521216"></a>

## UCONodeModifierTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.h, строка 26 · prototype

```
FText UCONodeModifierTransformWithBone::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521212)

<a id="sym-521217"></a>

## UCONodeModifierTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.h, строка 29 · prototype

```
void UCONodeModifierTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521213)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521218"></a>

## UCONodeModifierTransformWithBone::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeModifierTransformWithBone.h, строка 32 · prototype

```
UEdGraphPin * UCONodeModifierTransformWithBone::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521214)

Комментарий исходника

```
UCustomizableObjectNodeModifierBase interface
```

<a id="sym-521219"></a>

## UCONodeRemoveMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.cpp, строка 14 · function

```
void UCONodeRemoveMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 14–20

```
16 Записывает в BaseMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Base Mesh"), LOCTEXT("BaseMesh", "Base Mesh"))
17 Записывает в RemoveMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Remove Mesh"), LOCTEXT("RemoveMesh", "Remove Mesh"))
19 Записывает в OutputMeshPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521220"></a>

## UCONodeRemoveMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.cpp, строка 23 · function

```
FText UCONodeRemoveMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh", "Mesh Remove". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("Remove_Mesh", "Mesh Remove")
```

<a id="sym-521221"></a>

## UCONodeRemoveMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.cpp, строка 29 · function

```
FText UCONodeRemoveMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Remove_Mesh_Tooltip", "Removes the faces of a mesh section that are defined only by the vertexes shared by said mesh section and the input mesh. \n" "It also removes any vertex and edge that only define deleted faces. \n" "If the removed mesh covers all the faces included in one or more layout blocks those blocks get removed, freeing layout space in the final texture.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–35

```
31 Возвращает LOCTEXT("Remove_Mesh_Tooltip", "Removes the faces of a mesh section that are defined only by the vertexes shared by said mesh section and the input mesh. \n" "It also removes any vertex and edge that only define deleted faces. \n" "If the removed mesh covers all the faces included in one or more layout blocks those blocks get removed, freeing layout space in the final texture.")
```

<a id="sym-521222"></a>

## UCONodeRemoveMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.cpp, строка 38 · function

```
FLinearColor UCONodeRemoveMesh::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521223"></a>

## UCONodeRemoveMesh::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.cpp, строка 44 · function

```
bool UCONodeRemoveMesh::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-521224"></a>

## UCONodeRemoveMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.h, строка 22 · prototype

```
FText UCONodeRemoveMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521220)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521225"></a>

## UCONodeRemoveMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.h, строка 23 · prototype

```
FText UCONodeRemoveMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521221)

<a id="sym-521226"></a>

## UCONodeRemoveMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.h, строка 24 · prototype

```
FLinearColor UCONodeRemoveMesh::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521222)

<a id="sym-521227"></a>

## UCONodeRemoveMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.h, строка 27 · prototype

```
void UCONodeRemoveMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521219)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521228"></a>

## UCONodeRemoveMesh::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeRemoveMesh.h, строка 28 · prototype

```
bool UCONodeRemoveMesh::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521223)

<a id="sym-521229"></a>

## UCONodeSkeletalMeshBreak_V2::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 12 · function

```
FText UCONodeSkeletalMeshBreak_V2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UCONodeSkeletalMeshBreak_NodeTitle","Skeletal Mesh Break". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("UCONodeSkeletalMeshBreak_NodeTitle","Skeletal Mesh Break")
```

<a id="sym-521230"></a>

## UCONodeSkeletalMeshBreak_V2::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 18 · function

```
FText UCONodeSkeletalMeshBreak_V2::GetTooltipText() const
```

Возвращает результат Super::GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Super::GetTooltipText()
```

<a id="sym-521231"></a>

## UCONodeSkeletalMeshBreak_V2::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 24 · function

```
FLinearColor UCONodeSkeletalMeshBreak_V2::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521232"></a>

## UCONodeSkeletalMeshBreak_V2::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 30 · function

```
void UCONodeSkeletalMeshBreak_V2::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 30–52

```
33 Записывает в InputPassthroughMesh значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
36 Вызывает OutputMaterialPins.Reset()
39 Объявляет — TArray<UEdGraphPin*> AllNonOrphanPins = GetAllNonOrphanPins();
40 Перебор — for (const UEdGraphPin* Pin : AllNonOrphanPins)
42   Если (!IsMaterialOutputPin(*Pin))
44     Переходит к следующей итерации — continue;
47   Если (UCONodeSkeletalMeshBreakPinData_V2* PinData = Cast<UCONodeSkeletalMeshBreakPinData_V2>(GetPinData(*Pin)))
49     Вызывает CreateMaterialOutputPin(PinData)
```

<a id="sym-521233"></a>

## UCONodeSkeletalMeshBreak_V2::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 55 · function

```
FText UCONodeSkeletalMeshBreak_V2::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 55–64

```
57 Объявляет — const UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
58 Если (const UCONodeSkeletalMeshBreakPinData_V2* CastedPinData = Cast<UCONodeSkeletalMeshBreakPinData_V2>(PinData))
60   Возвращает FText::FromName(CastedPinData->TargetMaterialSlotName)
63 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521234"></a>

## UCONodeSkeletalMeshBreak_V2::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 67 · function

```
void UCONodeSkeletalMeshBreak_V2::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 67–82

```
69 Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
70 Если (UCONodeSkeletalMeshBreakPinData_V2* CastedPinData = Cast<UCONodeSkeletalMeshBreakPinData_V2>(PinData))
72   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeSkeletalMeshBreak_SetNamePinEditableNameTransaction", "Change Pin Name"));
73   Вызывает CastedPinData->Modify()
75   Записывает в CastedPinData->TargetMaterialSlotName значение FName{Value.ToString()}
76   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
78 Иначе
80   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-521235"></a>

## UCONodeSkeletalMeshBreak_V2::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 85 · function

```
bool UCONodeSkeletalMeshBreak_V2::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-521236"></a>

## UCONodeSkeletalMeshBreak_V2::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 91 · function

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshBreak_V2::GetAddPinButtonNodeSide() const
```

AST · строки 91–94

```
93 Возвращает EAddPinNodeButtonLocation::OUTPUT
```

<a id="sym-521237"></a>

## UCONodeSkeletalMeshBreak_V2::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 97 · function

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshBreak_V2::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 97–100

```
99 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-521238"></a>

## UCONodeSkeletalMeshBreak_V2::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 103 · function

```
void UCONodeSkeletalMeshBreak_V2::AddPinFromUI()
```

AST · строки 103–113

```
105 Объявляет — FScopedTransaction Transaction(LOCTEXT("UCONodeSkeletalMeshBreak_AddPinFromNodeUITransaction", "Add Material Output Pin from Node UI"));
106 Вызывает Modify()
108 Объявляет — UCONodeSkeletalMeshBreakPinData_V2* PinData = NewObject<UCONodeSkeletalMeshBreakPinData_V2>(this);
109 Если (CreateMaterialOutputPin(PinData))
111   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521239"></a>

## UCONodeSkeletalMeshBreak_V2::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 116 · function

```
bool UCONodeSkeletalMeshBreak_V2::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 116–125

```
118 Объявляет — const bool bCanPinBeRemoved = !Pin.LinkedTo.Num() && !Pin.bOrphanedPin;
119 Если (!bCanPinBeRemoved)
121   Возвращает false
124 Возвращает IsMaterialOutputPin(Pin)
```

<a id="sym-521240"></a>

## UCONodeSkeletalMeshBreak_V2::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 128 · function

```
bool UCONodeSkeletalMeshBreak_V2::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 128–132

```
130 Вызывает OutputMaterialPins.Remove(&Pin)
131 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521241"></a>

## UCONodeSkeletalMeshBreak_V2::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 135 · function

```
bool UCONodeSkeletalMeshBreak_V2::CanRenamePin(const UEdGraphPin & Pin) const
```

Возвращает результат IsMaterialOutputPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает IsMaterialOutputPin(Pin)
```

<a id="sym-521242"></a>

## UCONodeSkeletalMeshBreak_V2::CreateMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 141 · function

```
bool UCONodeSkeletalMeshBreak_V2::CreateMaterialOutputPin(UCONodeSkeletalMeshBreakPinData_V2 * InPinData)
```

AST · строки 141–151

```
143 Объявляет — UEdGraphPin* NewPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Material Slot"), LOCTEXT("MaterialSlot", "Material Slot"), InPinData);
144 Если (NewPin)
146   Вызывает OutputMaterialPins.Add(NewPin)
147   Возвращает true
150 Возвращает false
```

<a id="sym-521243"></a>

## UCONodeSkeletalMeshBreak_V2::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 154 · function

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshBreak_V2::CreateRemapPinsDefault() const
```

Возвращает результат Super::CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Super::CreateRemapPinsByPosition()
```

<a id="sym-521244"></a>

## UCONodeSkeletalMeshBreak_V2::IsMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.cpp, строка 160 · function

```
bool UCONodeSkeletalMeshBreak_V2::IsMaterialOutputPin(const UEdGraphPin & Pin) const
```

AST · строки 160–163

```
162 Возвращает Pin.Direction == EEdGraphPinDirection::EGPD_Output && Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Material
```

<a id="sym-521245"></a>

## UCONodeSkeletalMeshBreak_V2::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 29 · prototype

```
void UCONodeSkeletalMeshBreak_V2::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521232)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521246"></a>

## UCONodeSkeletalMeshBreak_V2::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 32 · prototype

```
FText UCONodeSkeletalMeshBreak_V2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521229)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-521247"></a>

## UCONodeSkeletalMeshBreak_V2::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 33 · prototype

```
FText UCONodeSkeletalMeshBreak_V2::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521230)

<a id="sym-521248"></a>

## UCONodeSkeletalMeshBreak_V2::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 34 · prototype

```
FLinearColor UCONodeSkeletalMeshBreak_V2::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521231)

<a id="sym-521249"></a>

## UCONodeSkeletalMeshBreak_V2::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 36 · prototype

```
FText UCONodeSkeletalMeshBreak_V2::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521233)

<a id="sym-521250"></a>

## UCONodeSkeletalMeshBreak_V2::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 37 · prototype

```
void UCONodeSkeletalMeshBreak_V2::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521234)

<a id="sym-521251"></a>

## UCONodeSkeletalMeshBreak_V2::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 38 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521235)

<a id="sym-521252"></a>

## UCONodeSkeletalMeshBreak_V2::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 39 · prototype

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshBreak_V2::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521236)

<a id="sym-521253"></a>

## UCONodeSkeletalMeshBreak_V2::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 40 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshBreak_V2::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521237)

<a id="sym-521254"></a>

## UCONodeSkeletalMeshBreak_V2::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 41 · prototype

```
void UCONodeSkeletalMeshBreak_V2::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521238)

<a id="sym-521255"></a>

## UCONodeSkeletalMeshBreak_V2::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 42 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521239)

<a id="sym-521256"></a>

## UCONodeSkeletalMeshBreak_V2::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 43 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521240)

<a id="sym-521257"></a>

## UCONodeSkeletalMeshBreak_V2::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 44 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521241)

<a id="sym-521258"></a>

## UCONodeSkeletalMeshBreak_V2::IsMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 54 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::IsMaterialOutputPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521244)

<a id="sym-521259"></a>

## UCONodeSkeletalMeshBreak_V2::CreateMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 56 · prototype

```
bool UCONodeSkeletalMeshBreak_V2::CreateMaterialOutputPin(UCONodeSkeletalMeshBreakPinData_V2 * InPinData)
```

[Разбор связанной реализации](symbols-0522.md#sym-521242)

<a id="sym-521260"></a>

## UCONodeSkeletalMeshBreak_V2::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshBreak_V2.h, строка 60 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshBreak_V2::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521243)

<a id="sym-521261"></a>

## UCONodeSkeletalMeshMake_V2::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 15 · function

```
void UCONodeSkeletalMeshMake_V2::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–31

```
18 Объявляет — const int32 NumLODs = !LODPins.IsEmpty() ? LODPins.Num() : 1;
19 Вызывает LODPins.Empty(NumLODs)
20 Цикл — for (uint16 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
22   Объявляет — const FString LODName = GetNameForLODPin(LODIndex);
23   Объявляет — UEdGraphPin* LODPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
24   Записывает в LODPin->PinType.ContainerType значение EPinContainerType::Array
26   Вызывает LODPins.Add(LODPin)
30 Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521262"></a>

## UCONodeSkeletalMeshMake_V2::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 34 · function

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshMake_V2::CreateRemapPinsDefault() const
```

Возвращает результат CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает CreateRemapPinsByPosition()
```

<a id="sym-521263"></a>

## UCONodeSkeletalMeshMake_V2::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 40 · function

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshMake_V2::GetAddPinButtonNodeSide() const
```

AST · строки 40–43

```
42 Возвращает EAddPinNodeButtonLocation::INPUT
```

<a id="sym-521264"></a>

## UCONodeSkeletalMeshMake_V2::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 46 · function

```
void UCONodeSkeletalMeshMake_V2::AddPinFromUI()
```

AST · строки 46–60

```
48 Вызывает Super::AddPinFromUI()
50 Объявляет — FScopedTransaction Transaction(LOCTEXT("CONodeMutableSkeletalMeshMake_AddPinFromNodeUITransaction", "Add Pin from Node UI"));
51 Вызывает Modify()
53 Объявляет — const FString LODName = GetNameForLODPin(LODPins.Num());
54 Объявляет — UEdGraphPin* LODPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
55 Записывает в LODPin->PinType.ContainerType значение EPinContainerType::Array
57 Вызывает LODPins.Add(LODPin)
59 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521265"></a>

## UCONodeSkeletalMeshMake_V2::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 63 · function

```
bool UCONodeSkeletalMeshMake_V2::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 63–68

```
67 Возвращает Pin.Direction == EGPD_Input && LODPins.Num() > 1 && !Pin.LinkedTo.Num() && !Pin.bOrphanedPin && LODPins.Contains(&Pin)
```

<a id="sym-521266"></a>

## UCONodeSkeletalMeshMake_V2::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 71 · function

```
bool UCONodeSkeletalMeshMake_V2::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 71–86

```
73 Если (LODPins.Remove(&Pin))
75   Объявляет — const bool bWasRemovalSuccessful = Super::CustomRemovePin(Pin);
76   Вызывает check(bWasRemovalSuccessful)
78   Вызывает ReconstructNode()
80   Возвращает bWasRemovalSuccessful
82 Иначе
84   Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521267"></a>

## UCONodeSkeletalMeshMake_V2::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 89 · function

```
FText UCONodeSkeletalMeshMake_V2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "CONodeMutableSkeletalMeshMake_NodeTitle", "Skeletal Mesh Make". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("CONodeMutableSkeletalMeshMake_NodeTitle", "Skeletal Mesh Make")
```

<a id="sym-521268"></a>

## UCONodeSkeletalMeshMake_V2::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.cpp, строка 95 · function

```
FLinearColor UCONodeSkeletalMeshMake_V2::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521269"></a>

## UCONodeSkeletalMeshMake_V2::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 19 · prototype

```
FText UCONodeSkeletalMeshMake_V2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521267)

Комментарий исходника

```
UEdGraphNode
```

<a id="sym-521270"></a>

## UCONodeSkeletalMeshMake_V2::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 20 · prototype

```
FLinearColor UCONodeSkeletalMeshMake_V2::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521268)

<a id="sym-521271"></a>

## UCONodeSkeletalMeshMake_V2::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 23 · prototype

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshMake_V2::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521263)

Комментарий исходника

```
UCustomizableObjectNode
```

<a id="sym-521272"></a>

## UCONodeSkeletalMeshMake_V2::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 24 · prototype

```
void UCONodeSkeletalMeshMake_V2::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521264)

<a id="sym-521273"></a>

## UCONodeSkeletalMeshMake_V2::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 25 · prototype

```
bool UCONodeSkeletalMeshMake_V2::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521265)

<a id="sym-521274"></a>

## UCONodeSkeletalMeshMake_V2::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 26 · prototype

```
bool UCONodeSkeletalMeshMake_V2::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521266)

<a id="sym-521275"></a>

## UCONodeSkeletalMeshMake_V2::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 31 · prototype

```
void UCONodeSkeletalMeshMake_V2::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521261)

Комментарий исходника

```
UCustomizableObjectNode
```

<a id="sym-521276"></a>

## UCONodeSkeletalMeshMake_V2::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 32 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshMake_V2::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521262)

<a id="sym-521277"></a>

## UCONodeSkeletalMeshMake_V2::GetNameForLODPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMake_V2.h, строка 36 · function

```
FString UCONodeSkeletalMeshMake_V2::GetNameForLODPin(const int32 & InIndex) const
```

AST · строки 36–39

```
38 Возвращает FString::Printf(TEXT("LOD %d"), InIndex)
```

<a id="sym-521278"></a>

## UCONodeSkeletalMeshMerge::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.cpp, строка 12 · function

```
FText UCONodeSkeletalMeshMerge::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "CONodeSkeletalMeshMerge_NodeTitle", "Skeletal Mesh Merge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("CONodeSkeletalMeshMerge_NodeTitle", "Skeletal Mesh Merge")
```

<a id="sym-521279"></a>

## UCONodeSkeletalMeshMerge::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.cpp, строка 18 · function

```
FLinearColor UCONodeSkeletalMeshMerge::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521280"></a>

## UCONodeSkeletalMeshMerge::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.cpp, строка 24 · function

```
void UCONodeSkeletalMeshMerge::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 24–32

```
27 Записывает в BaseSkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Base"), LOCTEXT("CONodeSkeletalMeshMerge_BaseSkeletalMeshName", "Base"))
28 Записывает в ToAddSkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Added"), LOCTEXT("CONodeSkeletalMeshMerge_ToAddSkeletalMeshName", "Added"))
31 Записывает в SkeletalMeshOutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521281"></a>

## UCONodeSkeletalMeshMerge::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.h, строка 18 · prototype

```
FText UCONodeSkeletalMeshMerge::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521278)

Комментарий исходника

```
UEdGraphNode
```

<a id="sym-521282"></a>

## UCONodeSkeletalMeshMerge::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.h, строка 19 · prototype

```
FLinearColor UCONodeSkeletalMeshMerge::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521279)

<a id="sym-521283"></a>

## UCONodeSkeletalMeshMerge::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMerge.h, строка 23 · prototype

```
void UCONodeSkeletalMeshMerge::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521280)

<a id="sym-521284"></a>

## UCONodeSkeletalMeshModify::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 19 · function

```
FText UCONodeSkeletalMeshModify::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "MutableSkeletalMeshModify_NodeTitle","Skeletal Mesh Modify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("MutableSkeletalMeshModify_NodeTitle","Skeletal Mesh Modify")
```

<a id="sym-521285"></a>

## UCONodeSkeletalMeshModify::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 25 · function

```
FLinearColor UCONodeSkeletalMeshModify::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521286"></a>

## UCONodeSkeletalMeshModify::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 31 · function

```
FText UCONodeSkeletalMeshModify::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MutableSkeletalMeshModify_NodeTooltip","Override the material being used in a given slot of the provided skeletal mesh.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("MutableSkeletalMeshModify_NodeTooltip","Override the material being used in a given slot of the provided skeletal mesh.")
```

<a id="sym-521287"></a>

## UCONodeSkeletalMeshModify::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 37 · function

```
TSharedPtr<IDetailsView> UCONodeSkeletalMeshModify::CustomizePinDetails(const UEdGraphPin & Pin) const
```

AST · строки 37–54

```
39 Если (UCONodeMutableSkeletalMeshModifySlotPinData* PinData = Cast<UCONodeMutableSkeletalMeshModifySlotPinData>(GetPinData(Pin)))
41   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
43   Объявляет — FDetailsViewArgs DetailsViewArgs;
44   Записывает в DetailsViewArgs.bAllowSearch значение false
45   Записывает в DetailsViewArgs.bHideSelectionTip значение true
47   Объявляет — const TSharedRef<IDetailsView> SettingsView = EditModule.CreateDetailView(DetailsViewArgs);
48   Вызывает SettingsView->SetObject(PinData)
50   Возвращает SettingsView
53 Возвращает nullptr
```

<a id="sym-521288"></a>

## UCONodeSkeletalMeshModify::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 57 · function

```
bool UCONodeSkeletalMeshModify::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-521289"></a>

## UCONodeSkeletalMeshModify::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 63 · function

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshModify::GetAddPinButtonNodeSide() const
```

AST · строки 63–66

```
65 Возвращает EAddPinNodeButtonLocation::INPUT
```

<a id="sym-521290"></a>

## UCONodeSkeletalMeshModify::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 68 · function

```
void UCONodeSkeletalMeshModify::AddPinFromUI()
```

AST · строки 68–81

```
70 Вызывает Super::AddPinFromUI()
72 Объявляет — FScopedTransaction Transaction(LOCTEXT("CONodeMutableSkeletalMeshModify_AddPinFromNodeUITransaction", "Add Pin from Node UI"));
73 Вызывает Modify()
75 Объявляет — UCONodeMutableSkeletalMeshModifySlotPinData* PinData = NewObject<UCONodeMutableSkeletalMeshModifySlotPinData>(this);
76 Если (CustomCreatePin(EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, SkeletalMeshModifySlotPinName, SkeletalMeshModifySlotPinText, PinData))
79   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521291"></a>

## UCONodeSkeletalMeshModify::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 84 · function

```
bool UCONodeSkeletalMeshModify::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 84–87

```
86 Возвращает IsSlotPin(Pin) && !Pin.bOrphanedPin && !Pin.LinkedTo.Num()
```

<a id="sym-521292"></a>

## UCONodeSkeletalMeshModify::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 90 · function

```
bool UCONodeSkeletalMeshModify::CanPinBeHidden(const UEdGraphPin & Pin) const
```

AST · строки 90–93

```
92 Возвращает Super::CanPinBeHidden(Pin) && IsSlotPin(Pin)
```

<a id="sym-521293"></a>

## UCONodeSkeletalMeshModify::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 96 · function

```
bool UCONodeSkeletalMeshModify::CanRenamePin(const UEdGraphPin & Pin) const
```

Возвращает результат IsSlotPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает IsSlotPin(Pin)
```

<a id="sym-521294"></a>

## UCONodeSkeletalMeshModify::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 102 · function

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshModify::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 102–105

```
104 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-521295"></a>

## UCONodeSkeletalMeshModify::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 108 · function

```
void UCONodeSkeletalMeshModify::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 108–123

```
110 Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
111 Если (UCONodeMutableSkeletalMeshModifySlotPinData* CastedPinData = Cast<UCONodeMutableSkeletalMeshModifySlotPinData>(PinData))
113   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeMutableSkeletalMeshModify_SetNamePinEditableNameTransaction", "Change Pin Name"));
114   Вызывает CastedPinData->Modify()
116   Записывает в CastedPinData->SlotName значение FName{Value.ToString()}
117   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
119 Иначе
121   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-521296"></a>

## UCONodeSkeletalMeshModify::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 125 · function

```
FText UCONodeSkeletalMeshModify::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 125–134

```
127 Объявляет — const UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
128 Если (const UCONodeMutableSkeletalMeshModifySlotPinData* CastedPinData = Cast<UCONodeMutableSkeletalMeshModifySlotPinData>(PinData))
130   Возвращает FText::FromName(CastedPinData->SlotName)
133 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521297"></a>

## UCONodeSkeletalMeshModify::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 137 · function

```
void UCONodeSkeletalMeshModify::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 137–160

```
140 Записывает в MutableSkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
143 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
147 Объявляет — const TArray<UEdGraphPin*> NonOrphanPins = GetAllNonOrphanPins();
150 Перебор — for (const UEdGraphPin* Pin : NonOrphanPins)
152   Вызывает check(Pin)
153   Если (IsSlotPin(*Pin))
155     Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(*Pin);
156     Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, SkeletalMeshModifySlotPinName, SkeletalMeshModifySlotPinText, PinData)
```

<a id="sym-521298"></a>

## UCONodeSkeletalMeshModify::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 163 · function

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshModify::CreateRemapPinsDefault() const
```

Возвращает результат CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает CreateRemapPinsByPosition()
```

<a id="sym-521299"></a>

## UCONodeSkeletalMeshModify::IsSlotPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 169 · function

```
bool UCONodeSkeletalMeshModify::IsSlotPin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinName и правого операнда SkeletalMeshModifySlotPinName.

AST · строки 169–172

```
171 Возвращает Pin.PinName == SkeletalMeshModifySlotPinName
```

<a id="sym-521300"></a>

## UCONodeSkeletalMeshModify::GetTargetSlotName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.cpp, строка 175 · function

```
FName UCONodeSkeletalMeshModify::GetTargetSlotName(const UEdGraphPin & Pin) const
```

AST · строки 175–181

```
177 Вызывает check(IsSlotPin(Pin))
179 Объявляет — const UCONodeMutableSkeletalMeshModifySlotPinData* PinData = CastChecked<UCONodeMutableSkeletalMeshModifySlotPinData>(GetPinData(Pin));
180 Возвращает PinData->SlotName
```

<a id="sym-521301"></a>

## UCONodeSkeletalMeshModify::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 30 · prototype

```
FText UCONodeSkeletalMeshModify::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521284)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-521302"></a>

## UCONodeSkeletalMeshModify::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 31 · prototype

```
FLinearColor UCONodeSkeletalMeshModify::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521285)

<a id="sym-521303"></a>

## UCONodeSkeletalMeshModify::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 32 · prototype

```
FText UCONodeSkeletalMeshModify::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521286)

<a id="sym-521304"></a>

## UCONodeSkeletalMeshModify::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 35 · prototype

```
TSharedPtr<IDetailsView> UCONodeSkeletalMeshModify::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521287)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521305"></a>

## UCONodeSkeletalMeshModify::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 36 · prototype

```
bool UCONodeSkeletalMeshModify::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521288)

<a id="sym-521306"></a>

## UCONodeSkeletalMeshModify::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 37 · prototype

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshModify::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521289)

<a id="sym-521307"></a>

## UCONodeSkeletalMeshModify::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 38 · prototype

```
void UCONodeSkeletalMeshModify::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521290)

<a id="sym-521308"></a>

## UCONodeSkeletalMeshModify::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 39 · prototype

```
bool UCONodeSkeletalMeshModify::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521291)

<a id="sym-521309"></a>

## UCONodeSkeletalMeshModify::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 40 · prototype

```
bool UCONodeSkeletalMeshModify::CanPinBeHidden(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521292)

<a id="sym-521310"></a>

## UCONodeSkeletalMeshModify::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 43 · prototype

```
void UCONodeSkeletalMeshModify::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521297)

<a id="sym-521311"></a>

## UCONodeSkeletalMeshModify::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 44 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshModify::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521298)

<a id="sym-521312"></a>

## UCONodeSkeletalMeshModify::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 48 · prototype

```
bool UCONodeSkeletalMeshModify::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521293)

Комментарий исходника

```
Own Interface : Editable area of the pin name management
```

<a id="sym-521313"></a>

## UCONodeSkeletalMeshModify::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 49 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshModify::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521294)

<a id="sym-521314"></a>

## UCONodeSkeletalMeshModify::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 50 · prototype

```
void UCONodeSkeletalMeshModify::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521295)

<a id="sym-521315"></a>

## UCONodeSkeletalMeshModify::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 51 · prototype

```
FText UCONodeSkeletalMeshModify::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521296)

<a id="sym-521316"></a>

## UCONodeSkeletalMeshModify::IsSlotPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 53 · prototype

```
bool UCONodeSkeletalMeshModify::IsSlotPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521299)

<a id="sym-521317"></a>

## UCONodeSkeletalMeshModify::GetTargetSlotName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshModify.h, строка 54 · prototype

```
FName UCONodeSkeletalMeshModify::GetTargetSlotName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521300)

<a id="sym-521318"></a>

## UCONodeSkeletalMeshMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 12 · function

```
FText UCONodeSkeletalMeshMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "CONodeMutableSkeletalMeshMorph_NodeTitle", "Skeletal Mesh Morph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("CONodeMutableSkeletalMeshMorph_NodeTitle", "Skeletal Mesh Morph")
```

<a id="sym-521319"></a>

## UCONodeSkeletalMeshMorph::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 18 · function

```
FLinearColor UCONodeSkeletalMeshMorph::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521320"></a>

## UCONodeSkeletalMeshMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 24 · function

```
FText UCONodeSkeletalMeshMorph::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "CONodeMutableSkeletalMeshMorph_Tooltip", "Changes the weight of a skeletal mesh morph target.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("CONodeMutableSkeletalMeshMorph_Tooltip", "Changes the weight of a skeletal mesh morph target.")
```

<a id="sym-521321"></a>

## UCONodeSkeletalMeshMorph::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 30 · function

```
bool UCONodeSkeletalMeshMorph::CanRenamePin(const UEdGraphPin & Pin) const
```

AST · строки 30–33

```
32 Возвращает FEdGraphPinReference(&Pin) == MorphTargetNamePinReference
```

<a id="sym-521322"></a>

## UCONodeSkeletalMeshMorph::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 36 · function

```
FText UCONodeSkeletalMeshMorph::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 36–39

```
38 Возвращает CanRenamePin(Pin) == true ? FText::FromString(MorphTargetName) : FText()
```

<a id="sym-521323"></a>

## UCONodeSkeletalMeshMorph::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 42 · function

```
void UCONodeSkeletalMeshMorph::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 42–48

```
44 Если (CanRenamePin(Pin))
46   Записывает в MorphTargetName значение Value.ToString()
```

<a id="sym-521324"></a>

## UCONodeSkeletalMeshMorph::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 51 · function

```
FName UCONodeSkeletalMeshMorph::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

AST · строки 51–81

```
53 Объявляет — const UEdGraphPin* InputMorphNamePin = MorphTargetNamePinReference.Get();
54 Вызывает check(InputMorphNamePin)
55 Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*InputMorphNamePin))
57   Если (const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*ConnectedPin, &GenerationContext.MacroNodesStack))
59     Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
62       Возвращает FName(StringNode->Value)
64     Иначе
66       Вызывает GenerationContext.Log(LOCTEXT("MorphStringNodeTypeNotHandled", "Could not extract the target name from the connected string providing node."), this, EMessageSeverity::Error)
67       Возвращает NAME_None
70   Иначе
72     Вызывает GenerationContext.Log(LOCTEXT("MorphStringNodeFailed", "Could not find a linked String node."), this, EMessageSeverity::Error)
73     Возвращает NAME_None
76 Иначе
79   Возвращает FName(MorphTargetName)
```

<a id="sym-521325"></a>

## UCONodeSkeletalMeshMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.cpp, строка 84 · function

```
void UCONodeSkeletalMeshMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 84–95

```
86 Записывает в MeshPinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
88 Объявляет — const FText MorphFactorPinName = LOCTEXT("CONodeMutableSkeletalMeshMorph_MorphFactorPinName", "Factor");
89 Записывает в MorphFactorPinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, *MorphFactorPinName.ToString(), MorphFactorPinName)
91 Объявляет — const FText MorphTargetPinName = LOCTEXT("CONodeMutableSkeletalMeshMorph_MorphTargetPinName", "Morph Target Name");
92 Записывает в MorphTargetNamePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, *MorphTargetPinName.ToString(), MorphTargetPinName)
94 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521326"></a>

## UCONodeSkeletalMeshMorph::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 20 · prototype

```
FText UCONodeSkeletalMeshMorph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521318)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521327"></a>

## UCONodeSkeletalMeshMorph::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 21 · prototype

```
FLinearColor UCONodeSkeletalMeshMorph::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521319)

<a id="sym-521328"></a>

## UCONodeSkeletalMeshMorph::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 22 · prototype

```
FText UCONodeSkeletalMeshMorph::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521320)

<a id="sym-521329"></a>

## UCONodeSkeletalMeshMorph::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 25 · prototype

```
bool UCONodeSkeletalMeshMorph::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521321)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521330"></a>

## UCONodeSkeletalMeshMorph::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 26 · prototype

```
FText UCONodeSkeletalMeshMorph::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521322)

<a id="sym-521331"></a>

## UCONodeSkeletalMeshMorph::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 27 · prototype

```
void UCONodeSkeletalMeshMorph::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521323)

<a id="sym-521332"></a>

## UCONodeSkeletalMeshMorph::GetMorphTargetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 35 · prototype

```
FName UCONodeSkeletalMeshMorph::GetMorphTargetName(FMutableGraphGenerationContext & GenerationContext) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521324)

Комментарий исходника

```
Based on if something is connected to the input string pin for the Morph target name returns or the value from the connected string node or the value
stored locally (used to store the value set when the target morph pin is not connected)
@param GenerationContext The compilation generation context.
@return The name of the target morph. May come from the locally stored value or the connected string node.
```

<a id="sym-521333"></a>

## UCONodeSkeletalMeshMorph::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshMorph.h, строка 40 · prototype

```
void UCONodeSkeletalMeshMorph::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521325)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521334"></a>

## UCONodeSkeletalMeshObjectBreak::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 13 · function

```
FText UCONodeSkeletalMeshObjectBreak::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UCONodeSkeletalMeshObjectBreak_NodeTitle","Skeletal Mesh Object Break". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("UCONodeSkeletalMeshObjectBreak_NodeTitle","Skeletal Mesh Object Break")
```

<a id="sym-521335"></a>

## UCONodeSkeletalMeshObjectBreak::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 19 · function

```
FText UCONodeSkeletalMeshObjectBreak::GetTooltipText() const
```

Возвращает результат Super::GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Super::GetTooltipText()
```

<a id="sym-521336"></a>

## UCONodeSkeletalMeshObjectBreak::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 25 · function

```
FLinearColor UCONodeSkeletalMeshObjectBreak::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
```

<a id="sym-521337"></a>

## UCONodeSkeletalMeshObjectBreak::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 31 · function

```
void UCONodeSkeletalMeshObjectBreak::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 31–53

```
34 Записывает в InputPassthroughMesh значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object)
37 Вызывает OutputMaterialPins.Reset()
40 Объявляет — TArray<UEdGraphPin*> AllNonOrphanPins = GetAllNonOrphanPins();
41 Перебор — for (const UEdGraphPin* Pin : AllNonOrphanPins)
43   Если (!IsMaterialOutputPin(*Pin))
45     Переходит к следующей итерации — continue;
48   Если (UCONodeSkeletalMeshObjectBreakPinData* PinData = Cast<UCONodeSkeletalMeshObjectBreakPinData>(GetPinData(*Pin)))
50     Вызывает CreateMaterialOutputPin(PinData)
```

<a id="sym-521338"></a>

## UCONodeSkeletalMeshObjectBreak::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 55 · function

```
void UCONodeSkeletalMeshObjectBreak::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 55–63

```
57 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
59 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SkeletalMeshBreakMaterialPinType)
61   Записывает в InputPassthroughMesh.Get()->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object
```

<a id="sym-521339"></a>

## UCONodeSkeletalMeshObjectBreak::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 66 · function

```
FText UCONodeSkeletalMeshObjectBreak::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 66–75

```
68 Объявляет — const UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
69 Если (const UCONodeSkeletalMeshObjectBreakPinData* CastedPinData = Cast<UCONodeSkeletalMeshObjectBreakPinData>(PinData))
71   Возвращает FText::FromName(CastedPinData->TargetMaterialSlotName)
74 Возвращает Super::GetPinEditableName(Pin)
```

<a id="sym-521340"></a>

## UCONodeSkeletalMeshObjectBreak::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 78 · function

```
void UCONodeSkeletalMeshObjectBreak::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 78–93

```
80 Объявляет — UCustomizableObjectNodePinData* PinData = GetPinData(Pin);
81 Если (UCONodeSkeletalMeshObjectBreakPinData* CastedPinData = Cast<UCONodeSkeletalMeshObjectBreakPinData>(PinData))
83   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeSkeletalMeshBreak_SetNamePinEditableNameTransaction", "Change Pin Name"));
84   Вызывает CastedPinData->Modify()
86   Записывает в CastedPinData->TargetMaterialSlotName значение FName{Value.ToString()}
87   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, Value)
89 Иначе
91   Вызывает Super::SetPinEditableName(Pin, Value)
```

<a id="sym-521341"></a>

## UCONodeSkeletalMeshObjectBreak::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 96 · function

```
bool UCONodeSkeletalMeshObjectBreak::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–99

```
98 Возвращает true
```

<a id="sym-521342"></a>

## UCONodeSkeletalMeshObjectBreak::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 102 · function

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshObjectBreak::GetAddPinButtonNodeSide() const
```

AST · строки 102–105

```
104 Возвращает EAddPinNodeButtonLocation::OUTPUT
```

<a id="sym-521343"></a>

## UCONodeSkeletalMeshObjectBreak::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 108 · function

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshObjectBreak::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 108–111

```
110 Возвращает EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
```

<a id="sym-521344"></a>

## UCONodeSkeletalMeshObjectBreak::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 114 · function

```
void UCONodeSkeletalMeshObjectBreak::AddPinFromUI()
```

AST · строки 114–124

```
116 Объявляет — FScopedTransaction Transaction(LOCTEXT("UCONodeSkeletalMeshBreak_AddPinFromNodeUITransaction", "Add Material Output Pin from Node UI"));
117 Вызывает Modify()
119 Объявляет — UCONodeSkeletalMeshObjectBreakPinData* PinData = NewObject<UCONodeSkeletalMeshObjectBreakPinData>(this);
120 Если (CreateMaterialOutputPin(PinData))
122   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-521345"></a>

## UCONodeSkeletalMeshObjectBreak::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 127 · function

```
bool UCONodeSkeletalMeshObjectBreak::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

AST · строки 127–136

```
129 Объявляет — const bool bCanPinBeRemoved = !Pin.LinkedTo.Num() && !Pin.bOrphanedPin;
130 Если (!bCanPinBeRemoved)
132   Возвращает false
135 Возвращает IsMaterialOutputPin(Pin)
```

<a id="sym-521346"></a>

## UCONodeSkeletalMeshObjectBreak::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 139 · function

```
bool UCONodeSkeletalMeshObjectBreak::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 139–143

```
141 Вызывает OutputMaterialPins.Remove(&Pin)
142 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521347"></a>

## UCONodeSkeletalMeshObjectBreak::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 146 · function

```
bool UCONodeSkeletalMeshObjectBreak::CanRenamePin(const UEdGraphPin & Pin) const
```

Возвращает результат IsMaterialOutputPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает IsMaterialOutputPin(Pin)
```

<a id="sym-521348"></a>

## UCONodeSkeletalMeshObjectBreak::CreateMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 152 · function

```
bool UCONodeSkeletalMeshObjectBreak::CreateMaterialOutputPin(UCONodeSkeletalMeshObjectBreakPinData * InPinData)
```

AST · строки 152–162

```
154 Объявляет — UEdGraphPin* NewPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Material Slot"), LOCTEXT("MaterialSlot", "Material Slot"), InPinData);
155 Если (NewPin)
157   Вызывает OutputMaterialPins.Add(NewPin)
158   Возвращает true
161 Возвращает false
```

<a id="sym-521349"></a>

## UCONodeSkeletalMeshObjectBreak::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 165 · function

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshObjectBreak::CreateRemapPinsDefault() const
```

Возвращает результат Super::CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Super::CreateRemapPinsByPosition()
```

<a id="sym-521350"></a>

## UCONodeSkeletalMeshObjectBreak::IsMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.cpp, строка 171 · function

```
bool UCONodeSkeletalMeshObjectBreak::IsMaterialOutputPin(const UEdGraphPin & Pin) const
```

AST · строки 171–174

```
173 Возвращает Pin.Direction == EEdGraphPinDirection::EGPD_Output && Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Material
```

<a id="sym-521351"></a>

## UCONodeSkeletalMeshObjectBreak::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 29 · prototype

```
void UCONodeSkeletalMeshObjectBreak::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521337)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521352"></a>

## UCONodeSkeletalMeshObjectBreak::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 30 · prototype

```
void UCONodeSkeletalMeshObjectBreak::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521338)

<a id="sym-521353"></a>

## UCONodeSkeletalMeshObjectBreak::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 33 · prototype

```
FText UCONodeSkeletalMeshObjectBreak::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521334)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-521354"></a>

## UCONodeSkeletalMeshObjectBreak::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 34 · prototype

```
FText UCONodeSkeletalMeshObjectBreak::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521335)

<a id="sym-521355"></a>

## UCONodeSkeletalMeshObjectBreak::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 35 · prototype

```
FLinearColor UCONodeSkeletalMeshObjectBreak::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521336)

<a id="sym-521356"></a>

## UCONodeSkeletalMeshObjectBreak::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 37 · prototype

```
FText UCONodeSkeletalMeshObjectBreak::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521339)

<a id="sym-521357"></a>

## UCONodeSkeletalMeshObjectBreak::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 38 · prototype

```
void UCONodeSkeletalMeshObjectBreak::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521340)

<a id="sym-521358"></a>

## UCONodeSkeletalMeshObjectBreak::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 39 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521341)

<a id="sym-521359"></a>

## UCONodeSkeletalMeshObjectBreak::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 40 · prototype

```
EAddPinNodeButtonLocation UCONodeSkeletalMeshObjectBreak::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521342)

<a id="sym-521360"></a>

## UCONodeSkeletalMeshObjectBreak::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 41 · prototype

```
EEditablePinNameBoxVisibilityPolicy UCONodeSkeletalMeshObjectBreak::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521343)

<a id="sym-521361"></a>

## UCONodeSkeletalMeshObjectBreak::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 42 · prototype

```
void UCONodeSkeletalMeshObjectBreak::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521344)

<a id="sym-521362"></a>

## UCONodeSkeletalMeshObjectBreak::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 43 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521345)

<a id="sym-521363"></a>

## UCONodeSkeletalMeshObjectBreak::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 44 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521346)

<a id="sym-521364"></a>

## UCONodeSkeletalMeshObjectBreak::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 45 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521347)

<a id="sym-521365"></a>

## UCONodeSkeletalMeshObjectBreak::IsMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 55 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::IsMaterialOutputPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521350)

<a id="sym-521366"></a>

## UCONodeSkeletalMeshObjectBreak::CreateMaterialOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 57 · prototype

```
bool UCONodeSkeletalMeshObjectBreak::CreateMaterialOutputPin(UCONodeSkeletalMeshObjectBreakPinData * InPinData)
```

[Разбор связанной реализации](symbols-0522.md#sym-521348)

<a id="sym-521367"></a>

## UCONodeSkeletalMeshObjectBreak::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectBreak.h, строка 61 · prototype

```
UCustomizableObjectNodeRemapPins * UCONodeSkeletalMeshObjectBreak::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521349)

<a id="sym-521368"></a>

## UCONodeSkeletalMeshObjectMake::UCONodeSkeletalMeshObjectMake

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 18 · function

```
UCONodeSkeletalMeshObjectMake::UCONodeSkeletalMeshObjectMake()
```

AST · строки 18–23

```
20 Объявляет — const FString CVarName = TEXT("r.SkeletalMesh.MinLodQualityLevel");
21 Объявляет — const FString ScalabilitySectionName = TEXT("ViewDistanceQuality");
22 Вызывает LODSettings.MinQualityLevelLOD.SetQualityLevelCVarForCooking(*CVarName, *ScalabilitySectionName)
```

<a id="sym-521369"></a>

## UCONodeSkeletalMeshObjectMake::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 26 · function

```
FText UCONodeSkeletalMeshObjectMake::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Skeletal_Mesh_Make_Node_Title", "Skeletal Mesh Object Make". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("Skeletal_Mesh_Make_Node_Title", "Skeletal Mesh Object Make")
```

<a id="sym-521370"></a>

## UCONodeSkeletalMeshObjectMake::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 32 · function

```
FLinearColor UCONodeSkeletalMeshObjectMake::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521371"></a>

## UCONodeSkeletalMeshObjectMake::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 38 · function

```
void UCONodeSkeletalMeshObjectMake::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 38–44

```
40 Записывает в MeshNamePin значение CustomCreatePin(EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
41 Записывает в SkeletalMeshPin значение CustomCreatePin(EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
43 Записывает в PassthroughSkeletalMeshPin значение CustomCreatePin(EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
```

<a id="sym-521372"></a>

## UCONodeSkeletalMeshObjectMake::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 47 · function

```
bool UCONodeSkeletalMeshObjectMake::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 47–50

```
49 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-521373"></a>

## UCONodeSkeletalMeshObjectMake::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 53 · function

```
FText UCONodeSkeletalMeshObjectMake::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 53–62

```
55 Объявляет — const UEdGraphPin* ComponentPin = MeshNamePin.Get();
56 Если (ComponentPin && ComponentPin->PinId == Pin.PinId)
58   Возвращает FText::FromString(GetSkeletalMeshName())
61 Возвращает FText::GetEmpty()
```

<a id="sym-521374"></a>

## UCONodeSkeletalMeshObjectMake::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 65 · function

```
void UCONodeSkeletalMeshObjectMake::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 65–76

```
67 Объявляет — const UEdGraphPin* ComponentPin = MeshNamePin.Get();
68 Если (ComponentPin && ComponentPin->PinId == Pin.PinId)
70   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCONodeSkeletalMeshMake_SetSKMPinEditableNameTransaction", "Change SKMName PinName"));
71   Вызывает Modify()
73   Записывает в SkeletalMeshName значение InValue.ToString()
74   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
```

<a id="sym-521375"></a>

## UCONodeSkeletalMeshObjectMake::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 79 · function

```
void UCONodeSkeletalMeshObjectMake::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 79–118

```
81 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
83 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::CopySKMComponentNameToMakeSKMNode)
85   Объявляет — const UEdGraphPin* OutputPin = PassthroughSkeletalMeshPin.Get();
86   Вызывает check(OutputPin)
89   Если (const UEdGraphPin* ConnectedPin = FollowOutputPin(*OutputPin))
91     Объявляет — const UEdGraphNode* OwningNode = ConnectedPin->GetOwningNode();
92     Если (const UCustomizableObjectNodeComponent* SkeletalMeshComponentNode = Cast<UCustomizableObjectNodeComponent>(OwningNode))
94       Объявляет — const UEdGraphPin* MeshNamePinPtr = MeshNamePin.Get();
95       Вызывает check(MeshNamePinPtr)
98       Объявляет — const FString ComponentName = SkeletalMeshComponentNode->GetComponentName(nullptr).ToString();
100       Объявляет — const UEdGraphPin* ConnectedNamePin = FollowInputPin(*MeshNamePinPtr);
103       Если (!ConnectedNamePin)
105         Записывает в SkeletalMeshName значение ComponentName
108       Иначе
110         Если (UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(ConnectedNamePin->GetOwningNode()))
112           Записывает в StringNode->Value значение ComponentName
```

<a id="sym-521376"></a>

## UCONodeSkeletalMeshObjectMake::GetConnectedMutableSkeletalMeshMakeNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 121 · function

```
const UCONodeSkeletalMeshMake_V2 * UCONodeSkeletalMeshObjectMake::GetConnectedMutableSkeletalMeshMakeNode(TArray<const UCustomizableObjectNodeMacroInstance * > & MacroContext) const
```

AST · строки 121–138

```
124 Если (const UEdGraphPin* MeshPin = SkeletalMeshPin.Get())
126   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*MeshPin))
128     Объявляет — const UEdGraphPin* SkeletalMeshMakeOutputPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, &MacroContext);
130     Если (const UCONodeSkeletalMeshMake_V2* MutableMakeNode = SkeletalMeshMakeOutputPin ? Cast<UCONodeSkeletalMeshMake_V2>(SkeletalMeshMakeOutputPin->GetOwningNode()) : nullptr)
132       Возвращает MutableMakeNode
137 Возвращает nullptr
```

<a id="sym-521377"></a>

## UCONodeSkeletalMeshObjectMake::GetSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.cpp, строка 141 · function

```
FString UCONodeSkeletalMeshObjectMake::GetSkeletalMeshName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 141–156

```
143 Если (const UEdGraphPin* NamePin = MeshNamePin.Get())
145   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*NamePin))
147     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
148     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
150       Возвращает StringNode->Value
155 Возвращает SkeletalMeshName
```

<a id="sym-521378"></a>

## UCONodeSkeletalMeshObjectMake::UCONodeSkeletalMeshObjectMake

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 18 · prototype

```
UCONodeSkeletalMeshObjectMake::UCONodeSkeletalMeshObjectMake()
```

[Разбор связанной реализации](symbols-0522.md#sym-521368)

<a id="sym-521379"></a>

## UCONodeSkeletalMeshObjectMake::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 21 · prototype

```
FText UCONodeSkeletalMeshObjectMake::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521369)

Комментарий исходника

```
UEdGraphNode
```

<a id="sym-521380"></a>

## UCONodeSkeletalMeshObjectMake::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 22 · prototype

```
FLinearColor UCONodeSkeletalMeshObjectMake::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521370)

<a id="sym-521381"></a>

## UCONodeSkeletalMeshObjectMake::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 25 · prototype

```
void UCONodeSkeletalMeshObjectMake::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521371)

Комментарий исходника

```
UCustomizableObjectNode
```

<a id="sym-521382"></a>

## UCONodeSkeletalMeshObjectMake::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 26 · prototype

```
bool UCONodeSkeletalMeshObjectMake::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521372)

<a id="sym-521383"></a>

## UCONodeSkeletalMeshObjectMake::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 27 · prototype

```
FText UCONodeSkeletalMeshObjectMake::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521373)

<a id="sym-521384"></a>

## UCONodeSkeletalMeshObjectMake::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 28 · prototype

```
void UCONodeSkeletalMeshObjectMake::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

[Разбор связанной реализации](symbols-0522.md#sym-521374)

<a id="sym-521385"></a>

## UCONodeSkeletalMeshObjectMake::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 29 · prototype

```
void UCONodeSkeletalMeshObjectMake::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521375)

<a id="sym-521386"></a>

## UCONodeSkeletalMeshObjectMake::GetConnectedMutableSkeletalMeshMakeNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 36 · prototype

```
const UCONodeSkeletalMeshMake_V2 * UCONodeSkeletalMeshObjectMake::GetConnectedMutableSkeletalMeshMakeNode(TArray<const UCustomizableObjectNodeMacroInstance * > & MacroContext) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521376)

Комментарий исходника

```
Get a pointer to the connected UCONodeMutableSkeletalMeshMake node.
@param MacroContext The current macro stack
@return A valid pointer if the node is connected, a null pointer otherwise.
```

<a id="sym-521387"></a>

## UCONodeSkeletalMeshObjectMake::GetSkeletalMeshName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshObjectMake.h, строка 38 · prototype

```
FString UCONodeSkeletalMeshObjectMake::GetSkeletalMeshName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521377)

<a id="sym-521388"></a>

## UCONodeSkeletalMeshReshape::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.cpp, строка 10 · function

```
FText UCONodeSkeletalMeshReshape::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "CONodeSkeletalMeshReshape_NodeTitle", "Skeletal Mesh Reshape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("CONodeSkeletalMeshReshape_NodeTitle", "Skeletal Mesh Reshape")
```

<a id="sym-521389"></a>

## UCONodeSkeletalMeshReshape::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.cpp, строка 16 · function

```
FLinearColor UCONodeSkeletalMeshReshape::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521390"></a>

## UCONodeSkeletalMeshReshape::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.cpp, строка 22 · function

```
FText UCONodeSkeletalMeshReshape::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "CONodeSkeletalMeshReshape_Tooltip", "Reshape a skeletal mesh using a base shape and a target shape.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("CONodeSkeletalMeshReshape_Tooltip", "Reshape a skeletal mesh using a base shape and a target shape.")
```

<a id="sym-521391"></a>

## UCONodeSkeletalMeshReshape::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.cpp, строка 28 · function

```
void UCONodeSkeletalMeshReshape::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 28–34

```
30 Вызывает CustomCreatePin(EGPD_Output,UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
31 Записывает в BasePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Base Skeletal Mesh"), LOCTEXT("BaseSkeletalMesh", "Base Skeletal Mesh"))
32 Записывает в BaseShapePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Base Shape"), LOCTEXT("BaseShape", "Base Shape"))
33 Записывает в TargetShapePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh, TEXT("Target Shape"), LOCTEXT("TargetShape", "Target Shape"))
```

<a id="sym-521392"></a>

## UCONodeSkeletalMeshReshape::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.h, строка 21 · prototype

```
FText UCONodeSkeletalMeshReshape::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521388)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521393"></a>

## UCONodeSkeletalMeshReshape::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.h, строка 22 · prototype

```
FLinearColor UCONodeSkeletalMeshReshape::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521389)

<a id="sym-521394"></a>

## UCONodeSkeletalMeshReshape::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.h, строка 23 · prototype

```
FText UCONodeSkeletalMeshReshape::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521390)

<a id="sym-521395"></a>

## UCONodeSkeletalMeshReshape::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshReshape.h, строка 28 · prototype

```
void UCONodeSkeletalMeshReshape::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521391)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521396"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 45 · function

```
bool UCustomizableObjectNodeMaterialRemapPinsByName::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 45–57

```
47 Объявляет — const UCONodeSkeletalMeshSectionPinDataParameter* PinDataOldPin = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(Node.GetPinData(OldPin));
48 Объявляет — const UCONodeSkeletalMeshSectionPinDataParameter* PinDataNewPin = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(Node.GetPinData(NewPin));
49 Если (PinDataOldPin && PinDataNewPin)
51   Возвращает PinDataOldPin->MaterialParameterId == PinDataNewPin->MaterialParameterId && (!OldPin.LinkedTo.Num() || OldPin.PinType == NewPin.PinType)
53 Иначе
55   Возвращает Super::Equal(Node, OldPin, NewPin)
```

<a id="sym-521397"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 60 · function

```
void UCustomizableObjectNodeMaterialRemapPinsByName::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 60–91

```
62 Перебор — for (UEdGraphPin* OldPin : OldPins)
64   Объявляет — bool bFound = false;
66   Перебор — for (UEdGraphPin* NewPin : NewPins)
68     Если (Equal(Node, *OldPin, *NewPin))
70       Записывает в bFound значение true
72       Если (UEdGraphPin** Result = PinsToRemap.Find(OldPin))
74         Если ((*Result)->bOrphanedPin)
76           Записывает в *Result значение NewPin
79       Иначе
81         Вызывает PinsToRemap.Add(OldPin, NewPin)
86   Если (!bFound && (OldPin->LinkedTo.Num() || HasSavedPinData(Node, *OldPin)))
88     Вызывает PinsToOrphan.Add(OldPin)
```

<a id="sym-521398"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::HasSavedPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 94 · function

```
bool UCustomizableObjectNodeMaterialRemapPinsByName::HasSavedPinData(const UCustomizableObjectNode & Node,const UEdGraphPin & Pin) const
```

AST · строки 94–104

```
96 Если (const UCONodeSkeletalMeshSectionPinDataParameter* PinData = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(Node.GetPinData(Pin)))
98   Возвращает !PinData->IsDefault()
100 Иначе
102   Возвращает false
```

<a id="sym-521399"></a>

## UCONodeSkeletalMeshSectionPinDataImage::IsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 107 · function

```
bool UCONodeSkeletalMeshSectionPinDataImage::IsDefault() const
```

AST · строки 107–114

```
109 Объявляет — const UCONodeSkeletalMeshSectionPinDataImage* Default = Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetClass()->GetDefaultObject(false));
111 Возвращает PinMode == Default->PinMode && UVLayoutMode == Default->UVLayoutMode && ReferenceTexture == Default->ReferenceTexture
```

<a id="sym-521400"></a>

## UCONodeSkeletalMeshSectionPinDataImage::GetPinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 117 · function

```
EPinMode UCONodeSkeletalMeshSectionPinDataImage::GetPinMode() const
```

AST · строки 117–120

```
119 Возвращает PinMode
```

<a id="sym-521401"></a>

## UCONodeSkeletalMeshSectionPinDataImage::SetPinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 123 · function

```
void UCONodeSkeletalMeshSectionPinDataImage::SetPinMode(const EPinMode InPinMode)
```

AST · строки 123–127

```
125 Вызывает FObjectEditorUtils::SetPropertyValue(this, GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSectionPinDataImage, PinMode), InPinMode)
126 Вызывает NodeMaterial->GetPostImagePinModeChangedDelegate()->Broadcast()
```

<a id="sym-521402"></a>

## UCONodeSkeletalMeshSectionPinDataImage::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 130 · function

```
void UCONodeSkeletalMeshSectionPinDataImage::Init(UCONodeSkeletalMeshSection & InMeshSectionNode)
```

AST · строки 130–133

```
132 Записывает в NodeMaterial значение &InMeshSectionNode
```

<a id="sym-521403"></a>

## UCONodeSkeletalMeshSectionPinDataImage::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 136 · function

```
void UCONodeSkeletalMeshSectionPinDataImage::Copy(const UCustomizableObjectNodePinData & Other)
```

AST · строки 136–145

```
138 Если (const UCONodeSkeletalMeshSectionPinDataImage* PinDataOldPin = Cast<UCONodeSkeletalMeshSectionPinDataImage>(&Other))
140   Записывает в PinMode значение PinDataOldPin->PinMode
141   Записывает в UVLayoutMode значение PinDataOldPin->UVLayoutMode
142   Записывает в UVLayout значение PinDataOldPin->UVLayout
143   Записывает в ReferenceTexture значение PinDataOldPin->ReferenceTexture
```

<a id="sym-521404"></a>

## UCONodeSkeletalMeshSection::GetPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 148 · function

```
FName UCONodeSkeletalMeshSection::GetPinName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 148–152

```
150 Объявляет — const FString ParameterName = GetParameterName(Type, ParameterIndex).ToString();
151 Возвращает FName(GetParameterLayerIndex(Type, ParameterIndex) != INDEX_NONE ? GetParameterLayerName(Type, ParameterIndex).ToString() + " - " + ParameterName : ParameterName)
```

<a id="sym-521405"></a>

## UCONodeSkeletalMeshSection::GetExpressionTextureCoordinate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 155 · function

```
int32 UCONodeSkeletalMeshSection::GetExpressionTextureCoordinate(UMaterial * Material,const FGuid & ImageId)
```

AST · строки 155–170

```
157 Если (const UMaterialExpressionTextureSample* TextureSample = Material->FindExpressionByGUID<UMaterialExpressionTextureSample>(ImageId))
159   Если (!TextureSample->Coordinates.Expression)
161     Возвращает TextureSample->ConstCoordinate
163   Иначе
163     Если (const UMaterialExpressionTextureCoordinate* TextureCoords = Cast<UMaterialExpressionTextureCoordinate>(TextureSample->Coordinates.Expression))
165       Возвращает TextureCoords->CoordinateIndex
169 Возвращает -1
```

<a id="sym-521406"></a>

## UCONodeSkeletalMeshSection::NodePinModeToImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 173 · function

```
FName UCONodeSkeletalMeshSection::NodePinModeToImagePinMode(const ENodePinMode NodePinMode)
```

AST · строки 173–185

```
175 Выбор ветви — switch (NodePinMode)
177   Ветка ENodePinMode::Mutable
178     Возвращает UEdGraphSchema_CustomizableObject::PC_Texture
179   Ветка ENodePinMode::Passthrough
180     Возвращает UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
181   Ветка default
182     Вызывает unimplemented()
183     Возвращает {}
```

<a id="sym-521407"></a>

## UCONodeSkeletalMeshSection::GetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 188 · function

```
FName UCONodeSkeletalMeshSection::GetImagePinMode(const EPinMode PinMode) const
```

AST · строки 188–202

```
190 Выбор ветви — switch (PinMode)
192   Ветка EPinMode::Default
193     Возвращает NodePinModeToImagePinMode(TextureParametersMode)
194   Ветка EPinMode::Mutable
195     Возвращает UEdGraphSchema_CustomizableObject::PC_Texture
196   Ветка EPinMode::Passthrough
197     Возвращает UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
198   Ветка default
199     Вызывает unimplemented()
200     Возвращает {}
```

<a id="sym-521408"></a>

## UCONodeSkeletalMeshSection::GetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 205 · function

```
FName UCONodeSkeletalMeshSection::GetImagePinMode(const UEdGraphPin & Pin) const
```

AST · строки 205–208

```
207 Возвращает GetImagePinMode(GetPinData<UCONodeSkeletalMeshSectionPinDataImage>(Pin).GetPinMode())
```

<a id="sym-521409"></a>

## UCONodeSkeletalMeshSection::GetImageUVLayoutFromMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 211 · function

```
int32 UCONodeSkeletalMeshSection::GetImageUVLayoutFromMaterial(const int32 ImageIndex) const
```

AST · строки 211–241

```
213 Объявляет — const FNodeMaterialParameterId ImageId = GetParameterId(EMaterialParameterType::Texture, ImageIndex);
215 Если (const int32 TextureCoordinate = GetExpressionTextureCoordinate(Material->GetMaterial(), ImageId.ParameterId); TextureCoordinate >= 0)
218   Возвращает TextureCoordinate
221 Объявляет — FMaterialLayersFunctions Layers;
222 Вызывает Material->GetMaterialLayers(Layers)
224 Объявляет — TArray<TArray<TObjectPtr<UMaterialFunctionInterface>>*> MaterialFunctionInterfaces;
225 Вызывает MaterialFunctionInterfaces.SetNumUninitialized(2)
226 Записывает в MaterialFunctionInterfaces[0] значение &Layers.Layers
227 Записывает в MaterialFunctionInterfaces[1] значение &Layers.Blends
229 Перебор — for (const TArray<TObjectPtr<UMaterialFunctionInterface>>* MaterialFunctionInterface : MaterialFunctionInterfaces)
231   Перебор — for (const TObjectPtr<UMaterialFunctionInterface>& Layer : *MaterialFunctionInterface)
233     Если (const int32 TextureCoordinate = GetExpressionTextureCoordinate(Layer->GetPreviewMaterial()->GetMaterial(), ImageId.ParameterId); TextureCoordinate >= 0)
235       Возвращает TextureCoordinate
240 Возвращает -1
```

<a id="sym-521410"></a>

## UCONodeSkeletalMeshSectionPinDataParameter::IsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 244 · function

```
bool UCONodeSkeletalMeshSectionPinDataParameter::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–247

```
246 Возвращает true
```

<a id="sym-521411"></a>

## EPinModeToText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 251 · function

```
FText EPinModeToText(const EPinMode PinMode)
```

AST · строки 251–268

```
253 Выбор ветви — switch (PinMode)
255   Ветка EPinMode::Default
256     Возвращает LOCTEXT("EPinModeDefault", "Node Defined")
258   Ветка EPinMode::Mutable
259     Возвращает LOCTEXT("EPinModeMutable", "Mutable")
261   Ветка EPinMode::Passthrough
262     Возвращает LOCTEXT("EPinModePassthrough", "Object")
264   Ветка default
265     Вызывает check(false)
266     Возвращает FText()
```

<a id="sym-521412"></a>

## UCONodeSkeletalMeshSectionPinDataImage::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 271 · function

```
void UCONodeSkeletalMeshSectionPinDataImage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 271–282

```
273 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
275 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
277   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSectionPinDataImage, PinMode))
279     Вызывает NodeMaterial->UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-521413"></a>

## UCONodeSkeletalMeshSectionPinDataImage::CanEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 285 · function

```
bool UCONodeSkeletalMeshSectionPinDataImage::CanEditChange(const FProperty * InProperty) const
```

AST · строки 285–293

```
287 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSectionPinDataImage, PinMode))
289   Возвращает !NodeMaterial->GetPin(*this)->LinkedTo.Num()
292 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-521414"></a>

## UCONodeSkeletalMeshSectionPinDataImage::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 296 · function

```
void UCONodeSkeletalMeshSectionPinDataImage::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 296–317

```
298 Вызывает Super::PostLoad()
300 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeMaterialPinDataImageDetails)
302   Если (UVLayout == UV_LAYOUT_IGNORE)
304     Записывает в UVLayoutMode значение EUVLayoutMode::Ignore
305     Записывает в UVLayout значение 0
307   Иначе
307     Если (UVLayout == UV_LAYOUT_DEFAULT)
309       Записывает в UVLayoutMode значение EUVLayoutMode::FromMaterial
310       Записывает в UVLayout значение 0
312     Иначе
314       Записывает в UVLayoutMode значение EUVLayoutMode::Index
```

<a id="sym-521415"></a>

## UCONodeSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 320 · function

```
void UCONodeSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 320–356

```
322 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
325 Объявляет — const FString PinFriendlyName = TEXT("Mesh");
326 Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
327 Записывает в InputMeshPin значение CustomCreatePin(EGPD_Input, Schema->PC_Mesh, FName(*PinName), FText::FromString(PinFriendlyName))
331 Объявляет — const FString PinFriendlyName = UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(Schema->PC_Material).ToString();
332 Объявляет — const FString PinName = FString(TEXT("Material_Input_Pin"));
333 Записывает в InputMaterialPin значение CustomCreatePin(EGPD_Input, Schema->PC_Material, FName(*PinName), FText::FromString(PinFriendlyName))
334 Записывает в InputMaterialPin.Get()->PinToolTip значение "Pin for a Material from a Table Node"
338 Объявляет — const FString PinFriendlyName = "Enable Tags";
339 Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
340 Объявляет — UEdGraphPin* TagsPin = CustomCreatePin(EGPD_Input, Schema->PC_String, FName(PinName), FText::FromString(PinFriendlyName));
341 Записывает в TagsPin->PinType.ContainerType значение EPinContainerType::Array
342 Записывает в TagsPin->PinToolTip значение "List of Tags that this node will Enable"
343 Записывает в EnableTagsPinRef значение TagsPin
346 Перебор — for (const EMaterialParameterType Type : ParameterTypes)
348   Вызывает AllocateDefaultParameterPins(Type)
352 Объявляет — const FString PinFriendlyName = TEXT("Mesh Section");
353 Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Output_Pin"));
354 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_MeshSection, FName(*PinName), FText::FromString(PinFriendlyName))
```

<a id="sym-521416"></a>

## UCONodeSkeletalMeshSection::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 359 · function

```
bool UCONodeSkeletalMeshSection::CanPinBeHidden(const UEdGraphPin & Pin) const
```

AST · строки 359–364

```
361 Возвращает Super::CanPinBeHidden(Pin) && Pin.Direction == EGPD_Input && Pin.PinType.PinCategory != UEdGraphSchema_CustomizableObject::PC_Mesh
```

<a id="sym-521417"></a>

## UCONodeSkeletalMeshSection::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 367 · function

```
bool UCONodeSkeletalMeshSection::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 367–370

```
369 Возвращает true
```

<a id="sym-521418"></a>

## UCONodeSkeletalMeshSection::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 373 · function

```
FString UCONodeSkeletalMeshSection::GetInternalTagDisplayName()
```

AST · строки 373–376

```
375 Возвращает FString::Printf(TEXT("Mesh Section [%s]"), Material ? *Material->GetName() : TEXT("no-material"))
```

<a id="sym-521419"></a>

## UCONodeSkeletalMeshSection::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 379 · function

```
UCustomizableObjectNodeRemapPinsByName * UCONodeSkeletalMeshSection::CreateRemapPinsDefault() const
```

AST · строки 379–382

```
381 Возвращает NewObject<UCustomizableObjectNodeMaterialRemapPinsByName>()
```

<a id="sym-521420"></a>

## UCONodeSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 385 · function

```
void UCONodeSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST с фрагментами · строки 385–863

```
387 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
389 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterial)
391   Если (Material)
393     Вызывает ConditionalPostLoadReference(*Material)
396   Перебор — for (const FCustomizableObjectNodeMaterialImage& Image : Images_DEPRECATED)
398     Объявляет — const FString OldPinName = (Image.LayerIndex == -1 ? Image.Name : Image.PinName) + FString(TEXT("_Input_Image"));
399     Объявляет — UEdGraphPin* OldPin = FindPin(OldPinName);
400     Если (!OldPin)
402       Переходит к следующей итерации — continue;
405     Объявляет — UCONodeSkeletalMeshSectionPinDataImage* PinData = NewObject<UCONodeSkeletalMeshSectionPinDataImage>(this);
406     Записывает в PinData->ParameterId_DEPRECATED значение FGuid::NewGuid()
407     Записывает в PinData->ReferenceTexture значение Image.ReferenceTexture
410     Объявляет — const int32 NumParameters = GetNumParameters(EMaterialParameterType::Texture);
411     Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
413       Если (GetParameterName(EMaterialParameterType::Texture, ParameterIndex).ToString() == Image.Name)
415         Записывает в PinData->ParameterId_DEPRECATED значение GetParameterId(EMaterialParameterType::Texture, ParameterIndex).ParameterId
417         Если (Image.UVLayout == -1)
419           Записывает в PinData->UVLayout значение Image.UVLayout
421         Иначе
423           Объявляет — const int32 UVLayout = GetImageUVLayoutFromMaterial(ParameterIndex);
424           Если (UVLayout < 0)
426             Записывает в PinData->UVLayout значение Image.UVLayout
428           Иначе
428             Если (UVLayout == Image.UVLayout)
430               Записывает в PinData->UVLayout значение UV_LAYOUT_DEFAULT
432             Иначе
434               Записывает в PinData->UVLayout значение UVLayout
438         Выходит из ближайшего цикла или switch — break;
442     Вызывает AddPinData(*OldPin, *PinData)
445   Перебор — for (const FCustomizableObjectNodeMaterialVector& Vector : VectorParams_DEPRECATED)
447     Объявляет — const FString OldPinName = (Vector.LayerIndex == -1 ? Vector.Name : Vector.PinName) + FString(TEXT("_Input_Vector"));
448     Объявляет — const UEdGraphPin* OldPin = FindPin(OldPinName);
449     Если (!OldPin)
451       Переходит к следующей итерации — continue;
454     Объявляет — UCONodeSkeletalMeshSectionPinDataVector* PinData = NewObject<UCONodeSkeletalMeshSectionPinDataVector>(this);
455     Записывает в PinData->ParameterId_DEPRECATED значение FGuid::NewGuid()
458     Объявляет — const int32 NumParameters = GetNumParameters(EMaterialParameterType::Vector);
459     Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
461       Если (GetParameterName(EMaterialParameterType::Vector, ParameterIndex).ToString() == Vector.Name)
463         Записывает в PinData->ParameterId_DEPRECATED значение GetParameterId(EMaterialParameterType::Vector, ParameterIndex).ParameterId
464         Выходит из ближайшего цикла или switch — break;
468     Вызывает AddPinData(*OldPin, *PinData)
471   Перебор — for (const FCustomizableObjectNodeMaterialScalar& Scalar : ScalarParams_DEPRECATED)
473     Объявляет — const FString OldPinName = (Scalar.LayerIndex == -1 ? Scalar.Name : Scalar.PinName) + FString(TEXT("_Input_Scalar"));
474     Объявляет — const UEdGraphPin* OldPin = FindPin(OldPinName);
475     Если (!OldPin)
477       Переходит к следующей итерации — continue;
480     Объявляет — UCONodeSkeletalMeshSectionPinDataScalar* PinData = NewObject<UCONodeSkeletalMeshSectionPinDataScalar>(this);
481     Записывает в PinData->ParameterId_DEPRECATED значение FGuid::NewGuid()
484     Объявляет — const int32 NumParameters = GetNumParameters(EMaterialParameterType::Scalar);
485     Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
487       Если (GetParameterName(EMaterialParameterType::Scalar, ParameterIndex).ToString() == Scalar.Name)
489         Записывает в PinData->ParameterId_DEPRECATED значение GetParameterId(EMaterialParameterType::Scalar, ParameterIndex).ParameterId
490         Выходит из ближайшего цикла или switch — break;
494     Вызывает AddPinData(*OldPin, *PinData)
498   Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
500     Если ((Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture || Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Color || Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Float) && !GetPinData(*Pin))
505       Объявляет — UCONodeSkeletalMeshSectionPinDataParameter* PinData = [&](UObject* Outer) -> UCONodeSkeletalMeshSectionPinDataParameter* { if (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture) { return NewObject<UCONodeSkeletalMeshSectionPinDataImage>(Outer); } else if (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Color) { return NewObject<UCONodeSkeletalMeshSectionPinDataVector>(Outer); } else if (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Float) { return NewObject<UCONodeSkeletalMeshSectionPinDataScalar>(Outer); } else { check(false); // Parameter type not contemplated. return nullptr; } }(this);
526       Записывает в PinData->ParameterId_DEPRECATED значение FGuid::NewGuid()
528       Вызывает AddPinData(*Pin, *PinData)
532   Вызывает Images_DEPRECATED.Empty()
533   Вызывает VectorParams_DEPRECATED.Empty()
534   Вызывает ScalarParams_DEPRECATED.Empty()
536   Вызывает Super::ReconstructNode()
540 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterialPerformanceBug)
542   Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
544     Если (const UCONodeSkeletalMeshSectionPinDataParameter* PinData = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(GetPinData(*Pin)))
546       Вызывает PinsParameter_DEPRECATED.Add(PinData->ParameterId_DEPRECATED, FEdGraphPinReference(Pin))
551 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterialUXImprovements)
553   Записывает в TextureParametersMode значение bDefaultPinModeMutable_DEPRECATED ? ENodePinMode::Mutable : ENodePinMode::Passthrough
558 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ExtendMaterialOnlyMutableModeParameters)
560   Объявляет — const uint32 NumTextureParameters = GetNumParameters(EMaterialParameterType::Texture);
561   Цикл — for (uint32 ImageIndex = 0; ImageIndex < NumTextureParameters; ++ImageIndex)
563     Если (const UEdGraphPin* Pin = GetParameterPin(EMaterialParameterType::Texture, ImageIndex))
565       Объявляет — UCONodeSkeletalMeshSectionPinDataImage* PinDataImage = Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetPinData(*Pin));
566       Записывает в PinDataImage->NodeMaterial значение this
571 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ExtendMaterialOnlyMutableModeParametersBug)
573   Перебор — for (const UEdGraphPin* Pin : GetAllPins())
575     Если (UCONodeSkeletalMeshSectionPinDataImage* const PinDataImage = Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetPinData(*Pin)))
577       Записывает в PinDataImage->NodeMaterial значение this
582 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeMaterialAddTablePin)
584   Если (Material)
586     Вызывает ConditionalPostLoadReference(*Material)
589   Вызывает Super::ReconstructNode()
592 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddedTableMaterialSwitch)
594   Если (Material)
596     Вызывает ConditionalPostLoadReference(*Material)
599   Объявляет — UMaterialInstance* DefaultPinValue = nullptr;
601   Если (const UEdGraphPin* MaterialAssetPin = GetMaterialAssetPin())
603     Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*MaterialAssetPin))
605       Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(ConnectedPin->GetOwningNode()))
607         Записывает в DefaultPinValue значение TableNode->GetColumnDefaultAssetByType<UMaterialInstance>(ConnectedPin)
612   Если (DefaultPinValue && DefaultPinValue->TextureParameterValues.Num())
614     Объявляет — const uint32 NumTextureParameters = GetNumParameters(EMaterialParameterType::Texture);
615     Цикл — for (uint32 ImageIndex = 0; ImageIndex < NumTextureParameters; ++ImageIndex)
617       Если (const UEdGraphPin* ImagePin = GetParameterPin(EMaterialParameterType::Texture, ImageIndex))
619         Объявляет — FGuid ParameterId = GetParameterId(EMaterialParameterType::Texture, ImageIndex).ParameterId;
621         Объявляет — TArray<FMaterialParameterInfo> TextureParameterInfo;
622         Объявляет — TArray<FGuid> TextureGuids;
625         Вызывает DefaultPinValue->GetMaterial()->GetAllTextureParameterInfo(TextureParameterInfo, TextureGuids)
627         Объявляет — int32 TextureIndex = TextureGuids.Find(ParameterId);
629         Если (TextureIndex == INDEX_NONE)
631           Переходит к следующей итерации — continue;
634         Объявляет — FName TextureName = TextureParameterInfo[TextureIndex].Name;
637         Перебор — for (const FTextureParameterValue& Texture : DefaultPinValue->TextureParameterValues)
639           Если (TextureName == Texture.ParameterInfo.Name)
641             Если (UCONodeSkeletalMeshSectionPinDataImage* PinDataImage = Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetPinData(*ImagePin)))
643               Записывает в PinDataImage->PinMode значение EPinMode::Mutable
652 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NewComponentOptions)
654   Записывает в MeshComponentName_DEPRECATED значение FName(FString::FromInt(MeshComponentIndex_DEPRECATED))
657 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeMaterialTypedImagePins)
659   Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
661   Перебор — for (UEdGraphPin* Pin : GetAllPins())
663     Если (Pin->PinType.PinCategory != UEdGraphSchema_CustomizableObject::PC_Texture)
665       Переходит к следующей итерации — continue;
668     Если (Pin->LinkedTo.Num())
670       Объявляет — const UEdGraphPin* LinkedPin = Pin->LinkedTo[0];
672       Объявляет — UCONodeSkeletalMeshSectionPinDataImage& PinData = GetPinData<UCONodeSkeletalMeshSectionPinDataImage>(*Pin);
674       Если (LinkedPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
676         Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture
678         Если (PinData.PinMode == EPinMode::Default && TextureParametersMode == ENodePinMode::Passthrough)
681           Записывает в PinData.PinMode значение EPinMode::Mutable
683         Иначе
683           Если (PinData.PinMode == EPinMode::Passthrough)
685             Записывает в PinData.PinMode значение EPinMode::Mutable
688       Иначе
688         Если (LinkedPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
690           Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
692           Если (PinData.PinMode == EPinMode::Default && TextureParametersMode == ENodePinMode::Mutable)
695             Записывает в PinData.PinMode значение EPinMode::Passthrough
697           Иначе
697             Если (PinData.PinMode == EPinMode::Mutable)
699               Записывает в PinData.PinMode значение EPinMode::Passthrough
703     Иначе
705       Если (!IsImageMutableMode(*Pin))
707         Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
713 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixedMultilayerMaterialIds)
715   Если (Material && Material->GetCachedExpressionData().bHasMaterialLayers)
717     Вызывает ConditionalPostLoadReference(*Material)
720     Вызывает Super::ReconstructNode()
722   Иначе
724     Цикл — for (TMap<FGuid, FEdGraphPinReference>::TIterator It = PinsParameter_DEPRECATED.CreateIterator(); It; ++It)
726       Вызывает PinsParameterMap.Add({ It.Key(), -1 }, It.Value())
729       Объявляет — UEdGraphPin* GraphPin = It.Value().Get();
730       Если (!GraphPin)
732         Переходит к следующей итерации — continue;
735       Объявляет — UCustomizableObjectNodePinData* GenericPinData = GetPinData(*GraphPin);
736       Если (!GenericPinData)
738         Переходит к следующей итерации — continue;
741       Если (UCONodeSkeletalMeshSectionPinDataParameter* PinData = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(GenericPinData))
743         Записывает в PinData->MaterialParameterId.LayerIndex значение INDEX_NONE
744         Записывает в PinData->MaterialParameterId.ParameterId значение PinData->ParameterId_DEPRECATED
750 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MaterialPinsRename)
752   Объявляет — UEdGraphPin* MaterialPin = FindPin(TEXT("Material_Output_Pin"), EEdGraphPinDirection::EGPD_Output);
753   Если (MaterialPin)
755     Объявляет — const FString PinFriendlyName = TEXT("Mesh Section");
756     Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Output_Pin"));
757     Записывает в MaterialPin->PinName значение FName(PinName)
758     Записывает в MaterialPin->PinFriendlyName значение FText::FromString(PinFriendlyName)
762 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName)
764   Объявляет — const FString ExpectedPinFriendlyName = "Table Material";
765   Объявляет — const FString ExpectedPinName = ExpectedPinFriendlyName + FString(TEXT("_Input_Pin"));
767   Если (UEdGraphPin* FoundPin = FindPin(ExpectedPinName,EGPD_Input))
769     Объявляет — const FString TargetPinFriendlyName = "Material";
770     Объявляет — const FString TargetPinName = TargetPinFriendlyName + FString(TEXT("_Input_Pin"));
772     Записывает в FoundPin->PinFriendlyName значение FText::FromString(TargetPinFriendlyName)
773     Записывает в FoundPin->PinName значение FName(TargetPinName)
777 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
779   Если (!EnableTagsPinRef.Get())
781     Объявляет — const FString PinFriendlyName = "Enable Tags";
782     Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
783     Объявляет — UEdGraphPin* TagsPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, FName(PinName), FText::FromString(PinFriendlyName));
784     Записывает в TagsPin->PinType.ContainerType значение EPinContainerType::Array
785     Записывает в TagsPin->PinToolTip значение "List of Tags that this node will Enable"
786     Записывает в EnableTagsPinRef значение TagsPin
790 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixMaterialNodeMaterialPinIncorrectLocalization)
792   Перебор — for (UEdGraphPin* Pin : GetAllPins())
794     Если (Pin)
796       Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Material && Pin->Direction == EGPD_Input && Pin->PinName.ToString().EndsWith(TEXT("_Input_Pin")) && Pin->PinName != FString(TEXT("Material_Input_Pin")))
800         Объявляет — FString PinName = FString(TEXT("Material_Input_Pin"));
801         Записывает в Pin->PinName значение FName(*PinName)
806 Иначе
806   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MeshSectionNodeInputPinsAsReferences)
808     Если (!InputMeshPin.Get())
814       Объявляет — const FString PinFriendlyName = TEXT("Mesh");
815       Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
817       Если (UEdGraphPin* Pin = FindPin(PinName))
819         Записывает в InputMeshPin значение Pin
821       Иначе
823         Записывает в InputMeshPin значение FindPin(PinFriendlyName)
826       Вызывает check(InputMeshPin.Get())
829     Если (!InputMaterialPin.Get())
836       Объявляет — const FString PinFriendlyName = UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(UEdGraphSchema_CustomizableObject::PC_Material).ToString();
837       Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
839       Объявляет — UEdGraphPin* Pin = FindPin(PinName);
840       Если (Pin)
842         Записывает в InputMaterialPin значение Pin
844       Иначе
848         Записывает в Pin значение FindPin(PinFriendlyName)
850         Если (Pin)
852           Записывает в InputMaterialPin значение Pin
854         Иначе
856           Записывает в InputMaterialPin значение FindPin(FString("Material_Input_Pin"))
860       Вызывает check(InputMaterialPin.Get())
```

<a id="sym-521421"></a>

## UCONodeSkeletalMeshSection::BackwardsCompatibleFixup::__anon760955880102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 506 · function

```
UCONodeSkeletalMeshSectionPinDataParameter * UCONodeSkeletalMeshSection::BackwardsCompatibleFixup::__anon760955880102(UObject* Outer)
```

Лямбда AST · строки 506–524

```
505 Захват лямбды — [&]
507 Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
509   Возвращает NewObject<UCONodeSkeletalMeshSectionPinDataImage>(Outer)
511 Иначе
511   Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Color)
513     Возвращает NewObject<UCONodeSkeletalMeshSectionPinDataVector>(Outer)
515   Иначе
515     Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Float)
517       Возвращает NewObject<UCONodeSkeletalMeshSectionPinDataScalar>(Outer)
519     Иначе
521       Вызывает check(false)
522       Возвращает nullptr
```

<a id="sym-521422"></a>

## UCONodeSkeletalMeshSection::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 866 · function

```
void UCONodeSkeletalMeshSection::Serialize(FArchive & Ar)
```

AST · строки 866–871

```
868 Вызывает Super::Serialize(Ar)
870 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
```

<a id="sym-521423"></a>

## UCONodeSkeletalMeshSection::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 874 · function

```
void UCONodeSkeletalMeshSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 874–890

```
876 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
878 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
880   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSection, Material))
882     Вызывает Super::ReconstructNode()
884   Иначе
884     Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeSkeletalMeshSection, TextureParametersMode))
886       Вызывает Super::ReconstructNode()
887       Вызывает PostImagePinModeChangedDelegate.Broadcast()
```

<a id="sym-521424"></a>

## UCONodeSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 893 · function

```
FText UCONodeSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 893–906

```
895 Если (TitleType == ENodeTitleType::ListView || !Material)
897   Возвращает LOCTEXT("Mesh Section", "Mesh Section")
899 Иначе
901   Объявляет — FFormatNamedArguments Args;
902   Вызывает Args.Add(TEXT("MeshSectionName"), FText::FromString(Material->GetName()))
904   Возвращает FText::Format(LOCTEXT("MeshSection_Title", "{MeshSectionName}\nMesh Section"), Args)
```

<a id="sym-521425"></a>

## UCONodeSkeletalMeshSection::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 909 · function

```
FLinearColor UCONodeSkeletalMeshSection::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_MeshSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_MeshSection)
```

<a id="sym-521426"></a>

## UCONodeSkeletalMeshSection::OutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 915 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::OutputPin() const
```

AST · строки 915–940

```
917 Объявляет — FString PinFriendlyName = TEXT("Mesh Section");
918 Объявляет — FString PinName = PinFriendlyName + FString(TEXT("_Output_Pin"));
920 Объявляет — UEdGraphPin* Pin = FindPin(PinName, EEdGraphPinDirection::EGPD_Output);
921 Если (!Pin)
923   Записывает в Pin значение FindPin(TEXT("Mesh Section"), EEdGraphPinDirection::EGPD_Output)
927 Если (!Pin)
929   Записывает в PinFriendlyName значение TEXT("Material")
930   Записывает в PinName значение PinFriendlyName + FString(TEXT("_Output_Pin"))
932   Записывает в Pin значение FindPin(PinName, EEdGraphPinDirection::EGPD_Output)
933   Если (!Pin)
935     Записывает в Pin значение FindPin(TEXT("Material"), EEdGraphPinDirection::EGPD_Output)
939 Возвращает Pin
```

<a id="sym-521427"></a>

## UCONodeSkeletalMeshSection::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 943 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::GetMeshPin() const
```

Возвращает результат InputMeshPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает InputMeshPin.Get()
```

<a id="sym-521428"></a>

## UCONodeSkeletalMeshSection::GetMaterialAssetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 949 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::GetMaterialAssetPin() const
```

Возвращает результат InputMaterialPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает InputMaterialPin.Get()
```

<a id="sym-521429"></a>

## UCONodeSkeletalMeshSection::GetEnableTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 955 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::GetEnableTagsPin() const
```

Возвращает результат EnableTagsPinRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает EnableTagsPinRef.Get()
```

<a id="sym-521430"></a>

## UCONodeSkeletalMeshSection::IsImageMutableMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 961 · function

```
bool UCONodeSkeletalMeshSection::IsImageMutableMode(const int32 ImageIndex) const
```

AST · строки 961–971

```
963 Если (const UEdGraphPin* Pin = GetParameterPin(EMaterialParameterType::Texture, ImageIndex))
965   Возвращает IsImageMutableMode(*Pin)
967 Иначе
969   Возвращает NodePinModeToImagePinMode(TextureParametersMode) == UEdGraphSchema_CustomizableObject::PC_Texture
```

<a id="sym-521431"></a>

## UCONodeSkeletalMeshSection::IsImageMutableMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 974 · function

```
bool UCONodeSkeletalMeshSection::IsImageMutableMode(const UEdGraphPin & Pin) const
```

AST · строки 974–977

```
976 Возвращает GetImagePinMode(Pin) == UEdGraphSchema_CustomizableObject::PC_Texture
```

<a id="sym-521432"></a>

## UCONodeSkeletalMeshSection::SetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 980 · function

```
void UCONodeSkeletalMeshSection::SetImagePinMode(UEdGraphPin & Pin,const EPinMode PinMode) const
```

AST · строки 980–987

```
982 Объявляет — UCONodeSkeletalMeshSectionPinDataImage& PinData = GetPinData<UCONodeSkeletalMeshSectionPinDataImage>(Pin);
984 Записывает в Pin.PinType.PinCategory значение GetImagePinMode(PinMode)
986 Вызывает PinData.SetPinMode(PinMode)
```

<a id="sym-521433"></a>

## UCONodeSkeletalMeshSection::GetImageReferenceTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 990 · function

```
UTexture2D * UCONodeSkeletalMeshSection::GetImageReferenceTexture(const int32 ImageIndex) const
```

AST · строки 990–1000

```
992 Если (const UEdGraphPin* Pin = GetParameterPin(EMaterialParameterType::Texture, ImageIndex))
994   Возвращает GetPinData<UCONodeSkeletalMeshSectionPinDataImage>(*Pin).ReferenceTexture
996 Иначе
998   Возвращает nullptr
```

<a id="sym-521434"></a>

## UCONodeSkeletalMeshSection::GetImageValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1003 · function

```
UTexture2D * UCONodeSkeletalMeshSection::GetImageValue(const int32 ImageIndex) const
```

AST · строки 1003–1017

```
1005 Объявляет — FName TextureName = GetParameterName(EMaterialParameterType::Texture, ImageIndex);
1006 Объявляет — int32 LayerIndex = GetParameterLayerIndex(EMaterialParameterType::Texture, ImageIndex);
1008 Объявляет — FHashedMaterialParameterInfo TextureInfo;
1009 Записывает в TextureInfo.Name значение FScriptName(TextureName)
1010 Записывает в TextureInfo.Index значение LayerIndex
1011 Записывает в TextureInfo.Association значение LayerIndex == INDEX_NONE ? GlobalParameter : LayerParameter
1013 Объявляет — UTexture* Texture = nullptr;
1014 Вызывает Material->GetTextureParameterValue(TextureInfo, Texture)
1016 Возвращает Cast<UTexture2D>(Texture)
```

<a id="sym-521435"></a>

## UCONodeSkeletalMeshSection::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1020 · function

```
TArray<UCustomizableObjectLayout * > UCONodeSkeletalMeshSection::GetLayouts() const
```

AST · строки 1020–1043

```
1022 Объявляет — TArray<UCustomizableObjectLayout*> Result;
1024 Если (UEdGraphPin* MeshPin = GetMeshPin())
1026   Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*MeshPin))
1028     Если (const UEdGraphPin* SourceMeshPin = FindMeshBaseSource(*ConnectedPin, false))
1030       Если (const UCustomizableObjectNodeSkeletalMesh* MeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(SourceMeshPin->GetOwningNode()))
1032         Записывает в Result значение MeshNode->GetLayouts(*SourceMeshPin)
1034       Иначе
1034         Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(SourceMeshPin->GetOwningNode()))
1036           Записывает в Result значение TableNode->GetLayouts(SourceMeshPin)
1042 Возвращает Result
```

<a id="sym-521436"></a>

## UCONodeSkeletalMeshSection::GetImageUVLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1046 · function

```
int32 UCONodeSkeletalMeshSection::GetImageUVLayout(const int32 ImageIndex) const
```

AST · строки 1046–1079

```
1048 Если (const UEdGraphPin* Pin = GetParameterPin(EMaterialParameterType::Texture, ImageIndex))
1050   Объявляет — const UCONodeSkeletalMeshSectionPinDataImage& PinData = GetPinData<UCONodeSkeletalMeshSectionPinDataImage>(*Pin);
1051   Выбор ветви — switch(PinData.UVLayoutMode)
1053     Ветка EUVLayoutMode::FromMaterial
1054       Выходит из ближайшего цикла или switch — break;
1055     Ветка EUVLayoutMode::Ignore
1056       Возвращает UCONodeSkeletalMeshSectionPinDataImage::UV_LAYOUT_IGNORE
1057     Ветка EUVLayoutMode::Index
1058       Возвращает PinData.UVLayout
1059     Ветка default
1060       Вызывает unimplemented()
1064 Объявляет — const int32 UVIndex = GetImageUVLayoutFromMaterial(ImageIndex);
1065 Если (UVIndex == -1)
1067   Объявляет — const FText ParamName = FText::FromName(GetParameterName(EMaterialParameterType::Texture, ImageIndex));
1068   Объявляет — const FText Msg = FText::Format(LOCTEXT("UVLayoutMaterialError", "Could not deduce the UV Layout Index in [{0}]. Use [Index] UV Layout Mode or, in the UMaterial, remove any nodes connected to the [UVs] pin in [{0}] node ."), ParamName);
1069   Вызывает FCustomizableObjectEditorLogger::CreateLog(Msg) .Severity(EMessageSeverity::Warning) .Context(*this) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
1075   Возвращает 0
1078 Возвращает UVIndex
```

<a id="sym-521437"></a>

## UCONodeSkeletalMeshSection::GetNumParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1082 · function

```
int32 UCONodeSkeletalMeshSection::GetNumParameters(const EMaterialParameterType Type) const
```

AST · строки 1082–1092

```
1084 Если (Material)
1086   Возвращает Material->GetCachedExpressionData().GetParameterTypeEntry(Type).ParameterInfoSet.Num()
1088 Иначе
1090   Возвращает 0
```

<a id="sym-521438"></a>

## UCONodeSkeletalMeshSection::GetParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1095 · function

```
FNodeMaterialParameterId UCONodeSkeletalMeshSection::GetParameterId(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 1095–1111

```
1097 Объявляет — const FMaterialCachedExpressionData& Data = Material->GetCachedExpressionData();
1099 Если (Data.EditorOnlyData)
1101   Если (Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo.Num() != 0)
1103     Объявляет — const FGuid ParameterId = Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo[ParameterIndex].ExpressionGuid;
1104     Объявляет — const int32 LayerIndex = GetParameterLayerIndex(Type, ParameterIndex);
1106     Возвращает { ParameterId, LayerIndex }
1110 Возвращает FNodeMaterialParameterId()
```

<a id="sym-521439"></a>

## UCONodeSkeletalMeshSection::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1114 · function

```
FName UCONodeSkeletalMeshSection::GetParameterName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 1114–1134

```
1116 Вызывает check(Material)
1118 Объявляет — const FMaterialCachedParameterEntry& Entry = Material->GetCachedExpressionData().GetParameterTypeEntry(Type);
1120 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
1122   Объявляет — const int32 IteratorIndex = It.GetId().AsInteger();
1124   Если (IteratorIndex == ParameterIndex)
1126     Возвращает (*It).Name
1131 Вызывает check(false)
1133 Возвращает FName()
```

<a id="sym-521440"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1137 · function

```
int32 UCONodeSkeletalMeshSection::GetParameterLayerIndex(const UMaterialInterface * InMaterial,const EMaterialParameterType Type,const int32 ParameterIndex)
```

AST · строки 1137–1157

```
1139 Вызывает check(InMaterial)
1141 Объявляет — const FMaterialCachedParameterEntry& Entry = InMaterial->GetCachedExpressionData().GetParameterTypeEntry(Type);
1143 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
1145   Объявляет — const int32 IteratorIndex = It.GetId().AsInteger();
1147   Если (IteratorIndex == ParameterIndex)
1149     Возвращает (*It).Index
1154 Вызывает check(false)
1156 Возвращает -1
```

<a id="sym-521441"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1160 · function

```
int32 UCONodeSkeletalMeshSection::GetParameterLayerIndex(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 1160–1163

```
1162 Возвращает GetParameterLayerIndex(Material.Get(), Type, ParameterIndex)
```

<a id="sym-521442"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1166 · function

```
FText UCONodeSkeletalMeshSection::GetParameterLayerName(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST с фрагментами · строки 1166–1177

```
1168 Вызывает check(Material)
1170 Объявляет — int32 LayerIndex = GetParameterLayerIndex(Type,ParameterIndex);
1172 Объявляет — FMaterialLayersFunctions LayersValue;
1173 Вызывает Material->GetMaterialLayers(LayersValue)
1176 Возвращает LayersValue.EditorOnly.LayerNames.IsValidIndex(LayerIndex) ? LayersValue.EditorOnly.LayerNames[LayerIndex] : FText()
```

<a id="sym-521443"></a>

## UCONodeSkeletalMeshSection::HasParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1180 · function

```
bool UCONodeSkeletalMeshSection::HasParameter(const UMaterialInterface * InMaterial,const FNodeMaterialParameterId & ParameterId)
```

AST · строки 1180–1213

```
1182 Если (!InMaterial)
1184   Возвращает false
1187 Перебор — for (const EMaterialParameterType Type : ParameterTypes)
1189   Объявляет — const FMaterialCachedExpressionData& Data = InMaterial->GetCachedExpressionData();
1190   Объявляет — const FMaterialCachedParameterEntry& Entry = Data.GetParameterTypeEntry(Type);
1192   Если (!Data.EditorOnlyData || Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo.IsEmpty())
1194     Переходит к следующей итерации — continue;
1197   Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
1199     Объявляет — const int32 IteratorIndex = It.GetId().AsInteger();
1201     Объявляет — const FGuid& ParamGuid = Data.EditorOnlyData->EditorEntries[(int32)Type].EditorInfo[IteratorIndex].ExpressionGuid;
1202     Объявляет — const int32 LayerIndex = GetParameterLayerIndex(InMaterial, Type, IteratorIndex);
1203     Объявляет — const FNodeMaterialParameterId ParamId = { ParamGuid, LayerIndex };
1205     Если (ParamId == ParameterId)
1207       Возвращает true
1212 Возвращает false
```

<a id="sym-521444"></a>

## UCONodeSkeletalMeshSection::HasParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1216 · function

```
bool UCONodeSkeletalMeshSection::HasParameter(const FNodeMaterialParameterId & ParameterId) const
```

AST · строки 1216–1219

```
1218 Возвращает HasParameter( Material.Get(), ParameterId )
```

<a id="sym-521445"></a>

## UCONodeSkeletalMeshSection::GetParameterPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1222 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::GetParameterPin(const EMaterialParameterType Type,const int32 ParameterIndex) const
```

AST · строки 1222–1227

```
1224 Объявляет — const FNodeMaterialParameterId ParameterId = GetParameterId(Type, ParameterIndex);
1226 Возвращает GetParameterPin(ParameterId)
```

<a id="sym-521446"></a>

## UCONodeSkeletalMeshSection::GetParameterPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1230 · function

```
UEdGraphPin * UCONodeSkeletalMeshSection::GetParameterPin(const FNodeMaterialParameterId & ParameterId) const
```

AST · строки 1230–1240

```
1232 Если (const FEdGraphPinReference* Result = PinsParameterMap.Find(ParameterId))
1234   Возвращает Result->Get()
1236 Иначе
1238   Возвращает nullptr
```

<a id="sym-521447"></a>

## UCONodeSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1243 · function

```
bool UCONodeSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh()
```

AST · строки 1243–1255

```
1245 Объявляет — const bool bOutdated = RealMaterialDataHasChanged();
1248 Если (!bOutdated && bHasCompilerMessage)
1250   Вызывает RemoveWarnings()
1251   Вызывает GetGraph()->NotifyGraphChanged()
1254 Возвращает bOutdated
```

<a id="sym-521448"></a>

## UCONodeSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1258 · function

```
FString UCONodeSkeletalMeshSection::GetRefreshMessage() const
```

AST · строки 1258–1261

```
1260 Возвращает "Referenced material has changed, texture channels might have been added, removed or renamed. Please refresh the node material to reflect those changes."
```

<a id="sym-521449"></a>

## UCONodeSkeletalMeshSection::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1264 · function

```
TSharedPtr<IDetailsView> UCONodeSkeletalMeshSection::CustomizePinDetails(const UEdGraphPin & Pin) const
```

AST · строки 1264–1283

```
1266 Если (UCONodeSkeletalMeshSectionPinDataImage* PinData = Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetPinData(Pin)))
1268   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1270   Объявляет — FDetailsViewArgs DetailsViewArgs;
1271   Записывает в DetailsViewArgs.bAllowSearch значение false
1272   Записывает в DetailsViewArgs.bHideSelectionTip значение true
1274   Объявляет — const TSharedRef<IDetailsView> SettingsView = EditModule.CreateDetailView(DetailsViewArgs);
1275   Вызывает SettingsView->SetObject(PinData)
1277   Возвращает SettingsView
1279 Иначе
1281   Возвращает nullptr
```

<a id="sym-521450"></a>

## UCONodeSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1286 · function

```
bool UCONodeSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 1286–1298

```
1288 Цикл — for (TMap<FNodeMaterialParameterId, FEdGraphPinReference>::TIterator Iterator = PinsParameterMap.CreateIterator(); Iterator; ++Iterator)
1290   Если (Iterator->Value.Get() == &Pin)
1292     Вызывает Iterator.RemoveCurrent()
1293     Выходит из ближайшего цикла или switch — break;
1297 Возвращает Super::CustomRemovePin(Pin)
```

<a id="sym-521451"></a>

## UCONodeSkeletalMeshSection::SetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1301 · function

```
void UCONodeSkeletalMeshSection::SetMaterial(UMaterialInterface * InMaterial)
```

Выполняет присваивание Material из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1301–1304

```
1303 Записывает в Material значение InMaterial
```

<a id="sym-521452"></a>

## UCONodeSkeletalMeshSection::GetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1307 · function

```
UMaterialInterface * UCONodeSkeletalMeshSection::GetMaterial() const
```

AST · строки 1307–1310

```
1309 Возвращает Material
```

<a id="sym-521453"></a>

## UCONodeSkeletalMeshSection::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1313 · function

```
TArray<FString> UCONodeSkeletalMeshSection::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext)
```

AST · строки 1313–1346

```
1316 Объявляет — const UEdGraphPin* EnableTagsPin = GetEnableTagsPin();
1318 Если (!EnableTagsPin)
1320   Возвращает Tags
1323 Объявляет — const TArray<UEdGraphPin*> ConnectedPins = FollowInputPinArray(*EnableTagsPin);
1325 Если (ConnectedPins.Num())
1327   Объявляет — TArray<FString> OutTags;
1329   Перебор — for (const UEdGraphPin* StringPin : ConnectedPins)
1331     Объявляет — const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*StringPin, MacroContext);
1333     Если (SourceStringPin)
1335       Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
1337         Вызывает OutTags.AddUnique(StringNode->Value)
1342   Возвращает OutTags
1345 Возвращает Tags
```

<a id="sym-521454"></a>

## UCONodeSkeletalMeshSection::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1349 · function

```
TArray<FString> * UCONodeSkeletalMeshSection::GetEnableTagsArray()
```

Применяет унарный оператор & к Tags и возвращает результат.

AST · строки 1349–1352

```
1351 Возвращает &Tags
```

<a id="sym-521455"></a>

## UCONodeSkeletalMeshSection::RealMaterialDataHasChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1355 · function

```
bool UCONodeSkeletalMeshSection::RealMaterialDataHasChanged() const
```

AST · строки 1355–1370

```
1357 Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
1359   Если (const UCONodeSkeletalMeshSectionPinDataParameter* PinData = Cast<UCONodeSkeletalMeshSectionPinDataParameter>(GetPinData(*Pin)))
1361     Если (!HasParameter(PinData->MaterialParameterId) && (FollowInputPin(*Pin) || !PinData->IsDefault()))
1364       Возвращает true
1369 Возвращает false
```

<a id="sym-521456"></a>

## UCONodeSkeletalMeshSection::GetPostImagePinModeChangedDelegate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1373 · function

```
FPostImagePinModeChangedDelegate * UCONodeSkeletalMeshSection::GetPostImagePinModeChangedDelegate()
```

Применяет унарный оператор & к PostImagePinModeChangedDelegate и возвращает результат.

AST · строки 1373–1376

```
1375 Возвращает &PostImagePinModeChangedDelegate
```

<a id="sym-521457"></a>

## UCONodeSkeletalMeshSection::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1379 · function

```
bool UCONodeSkeletalMeshSection::IsPinRelevant(const UEdGraphPin * Pin) const
```

AST · строки 1379–1395

```
1381 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
1383 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
1385   Возвращает Pin->PinType.PinCategory == Schema->PC_Mesh
1387 Иначе
1387   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
1389     Возвращает Pin->PinType.PinCategory == Schema->PC_MeshSection
1391   Иначе
1393     Возвращает false
```

<a id="sym-521458"></a>

## UCONodeSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1398 · function

```
FText UCONodeSkeletalMeshSection::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MeshSection_Tooltip", "Defines a Customizable Object mesh section.\nIt has a mesh section, a material assigned to it and the runtime modifiable inputs to the material asset parameters.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1398–1401

```
1400 Возвращает LOCTEXT("MeshSection_Tooltip", "Defines a Customizable Object mesh section.\nIt has a mesh section, a material assigned to it and the runtime modifiable inputs to the material asset parameters.")
```

<a id="sym-521459"></a>

## UCONodeSkeletalMeshSection::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1404 · function

```
TSharedPtr<SGraphNode> UCONodeSkeletalMeshSection::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SCONodeSkeletalMeshSection, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1404–1407

```
1406 Возвращает SNew(SCONodeSkeletalMeshSection, this)
```

<a id="sym-521460"></a>

## UCONodeSkeletalMeshSection::CreatePinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1410 · function

```
UCONodeSkeletalMeshSectionPinDataParameter * UCONodeSkeletalMeshSection::CreatePinData(const EMaterialParameterType Type,const int32 ParameterIndex)
```

AST · строки 1410–1443

```
1412 Объявляет — UCONodeSkeletalMeshSectionPinDataParameter* PinData = nullptr;
1414 Выбор ветви — switch (Type)
1416   Ветка EMaterialParameterType::Texture
1418     Объявляет — UCONodeSkeletalMeshSectionPinDataImage* PinDataImage = NewObject<UCONodeSkeletalMeshSectionPinDataImage>(this);
1419     Вызывает PinDataImage->Init(*this)
1421     Записывает в PinData значение PinDataImage
1422     Выходит из ближайшего цикла или switch — break;
1424   Ветка EMaterialParameterType::Vector
1426     Записывает в PinData значение NewObject<UCONodeSkeletalMeshSectionPinDataVector>(this)
1427     Выходит из ближайшего цикла или switch — break;
1430   Ветка EMaterialParameterType::Scalar
1432     Записывает в PinData значение NewObject<UCONodeSkeletalMeshSectionPinDataScalar>(this)
1433     Выходит из ближайшего цикла или switch — break;
1436   Ветка default
1437     Вызывает check(false)
1440 Записывает в PinData->MaterialParameterId значение GetParameterId(Type, ParameterIndex)
1442 Возвращает PinData
```

<a id="sym-521461"></a>

## UCONodeSkeletalMeshSection::AllocateDefaultParameterPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1445 · function

```
void UCONodeSkeletalMeshSection::AllocateDefaultParameterPins(const EMaterialParameterType Type)
```

AST · строки 1445–1485

```
1447 Объявляет — const int32 NumParameters = GetNumParameters(Type);
1448 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
1450   Объявляет — UCONodeSkeletalMeshSectionPinDataParameter* PinData = CreatePinData(Type, ParameterIndex);
1452   Объявляет — const FName PinName = GetPinName(Type, ParameterIndex);
1454   Объявляет — FName PinCategory;
1455   Выбор ветви — switch(Type)
1457     Ветка EMaterialParameterType::Texture
1458       Если (IsImageMutableMode(ParameterIndex))
1460         Записывает в PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture
1462       Иначе
1464         Записывает в PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough
1466       Выходит из ближайшего цикла или switch — break;
1468     Ветка EMaterialParameterType::Vector
1469       Записывает в PinCategory значение UEdGraphSchema_CustomizableObject::PC_Color
1470       Выходит из ближайшего цикла или switch — break;
1472     Ветка EMaterialParameterType::Scalar
1473       Записывает в PinCategory значение UEdGraphSchema_CustomizableObject::PC_Float
1474       Выходит из ближайшего цикла или switch — break;
1476     Ветка default
1477       Вызывает check(false)
1480   Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, PinCategory, PinName, FText::FromName(PinName), PinData);
1481   Записывает в Pin->bHidden значение true
1483   Вызывает PinsParameterMap.Add(PinData->MaterialParameterId, FEdGraphPinReference(Pin))
```

<a id="sym-521462"></a>

## UCONodeSkeletalMeshSection::SetDefaultMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1488 · function

```
void UCONodeSkeletalMeshSection::SetDefaultMaterial()
```

AST · строки 1488–1515

```
1490 Если (const UEdGraphPin* MeshPin = GetMeshPin(); !Material && MeshPin)
1493   Если (const UEdGraphPin* LinkedMeshPin = FollowInputPin(*MeshPin))
1495     Объявляет — UEdGraphNode* LinkedMeshNode = LinkedMeshPin->GetOwningNode();
1497     Если (const UCustomizableObjectNodeSkeletalMesh* NodeSkeletalMesh = Cast<UCustomizableObjectNodeSkeletalMesh>(LinkedMeshNode))
1499       Записывает в Material значение NodeSkeletalMesh->GetMaterialFor(LinkedMeshPin)
1500       Если (Material)
1502         Вызывает Super::ReconstructNode()
1505     Иначе
1505       Если (const UCustomizableObjectNodeStaticMesh* NodeStaticMesh = Cast<UCustomizableObjectNodeStaticMesh>(LinkedMeshNode))
1507         Записывает в Material значение NodeStaticMesh->GetMaterialFor(LinkedMeshPin)
1508         Если (Material)
1510           Вызывает Super::ReconstructNode()
```

<a id="sym-521463"></a>

## UCONodeSkeletalMeshSection::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1518 · function

```
void UCONodeSkeletalMeshSection::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST с фрагментами · строки 1518–1552

```
1520 Вызывает Super::PinConnectionListChanged(Pin)
1522 Если (Pin == GetMeshPin())
1524   Вызывает SetDefaultMaterial()
1526 Иначе
1526   Если (Cast<UCONodeSkeletalMeshSectionPinDataImage>(GetPinData(*Pin)))
1529     Если (Pin->LinkedTo.Num())
1531       Если (UEdGraphPin* LinkedPin = Pin->LinkedTo[0])
1533         Объявляет — EPinMode PinMode = EPinMode::Default;
1535         Если (LinkedPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
1537           Записывает в PinMode значение EPinMode::Mutable
1539         Иначе
1539           Если (LinkedPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough || LinkedPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Object)
1541             Записывает в PinMode значение EPinMode::Passthrough
1543           Иначе
1545             Вызывает unimplemented()
1548         Вызывает SetImagePinMode(*Pin, PinMode)
```

<a id="sym-521464"></a>

## UCONodeSkeletalMeshSection::PostPasteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1555 · function

```
void UCONodeSkeletalMeshSection::PostPasteNode()
```

AST · строки 1555–1559

```
1557 Вызывает Super::PostPasteNode()
1558 Вызывает SetDefaultMaterial()
```

<a id="sym-521465"></a>

## UCONodeSkeletalMeshSection::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.cpp, строка 1562 · function

```
bool UCONodeSkeletalMeshSection::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

AST · строки 1562–1576

```
1564 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
1566 Если (InOwnedInputPin && InOutputPin)
1568   Если ((InOwnedInputPin->PinType.PinCategory == Schema->PC_Texture && (InOutputPin->PinType.PinCategory == Schema->PC_Texture_Passthrough || InOutputPin->PinType.PinCategory == Schema->PC_Texture_Object)) || (InOwnedInputPin->PinType.PinCategory == Schema->PC_Texture_Passthrough && InOutputPin->PinType.PinCategory == Schema->PC_Texture))
1571     Возвращает true
1575 Возвращает Super::CanConnect(InOwnedInputPin, InOutputPin, bOutIsOtherNodeBlocklisted, bOutArePinsCompatible)
```

<a id="sym-521466"></a>

## FNodeMaterialParameterId::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 55 · prototype

```
bool FNodeMaterialParameterId::operator ==(const FNodeMaterialParameterId & Other) const
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-521467"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 59 · function

```
uint32 GetTypeHash(const FNodeMaterialParameterId & Key)
```

AST · строки 59–65

```
61 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterId);
62 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.LayerIndex))
64 Возвращает Hash
```

<a id="sym-521468"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 76 · prototype

```
bool UCustomizableObjectNodeMaterialRemapPinsByName::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521396)

<a id="sym-521469"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 78 · prototype

```
void UCustomizableObjectNodeMaterialRemapPinsByName::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0522.md#sym-521397)

<a id="sym-521470"></a>

## UCustomizableObjectNodeMaterialRemapPinsByName::HasSavedPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 80 · prototype

```
bool UCustomizableObjectNodeMaterialRemapPinsByName::HasSavedPinData(const UCustomizableObjectNode & Node,const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521398)

<a id="sym-521471"></a>

## UCONodeSkeletalMeshSectionPinDataParameter::IsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 101 · prototype

```
UE_API bool UCONodeSkeletalMeshSectionPinDataParameter::IsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521410)

Комментарий исходника

```
Returns true if all properties are in its default state.
```

<a id="sym-521472"></a>

## EPinModeToText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 138 · prototype

```
FText EPinModeToText(EPinMode PinMode)
```

Комментарий исходника

```
Enum to FText.
```

<a id="sym-521473"></a>

## UCONodeSkeletalMeshSection::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 148 · prototype

```
UE_API void UCONodeSkeletalMeshSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0522.md#sym-521422)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521474"></a>

## UCONodeSkeletalMeshSection::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 149 · prototype

```
UE_API void UCONodeSkeletalMeshSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521423)

<a id="sym-521475"></a>

## UCONodeSkeletalMeshSection::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 152 · prototype

```
UE_API FText UCONodeSkeletalMeshSection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521424)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521476"></a>

## UCONodeSkeletalMeshSection::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 153 · prototype

```
FLinearColor UCONodeSkeletalMeshSection::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521425)

<a id="sym-521477"></a>

## UCONodeSkeletalMeshSection::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 154 · prototype

```
UE_API FText UCONodeSkeletalMeshSection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521458)

<a id="sym-521478"></a>

## UCONodeSkeletalMeshSection::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 155 · prototype

```
UE_API TSharedPtr<SGraphNode> UCONodeSkeletalMeshSection::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0522.md#sym-521459)

<a id="sym-521479"></a>

## UCONodeSkeletalMeshSection::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 156 · prototype

```
UE_API void UCONodeSkeletalMeshSection::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521463)

<a id="sym-521480"></a>

## UCONodeSkeletalMeshSection::PostPasteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 157 · prototype

```
UE_API void UCONodeSkeletalMeshSection::PostPasteNode()
```

[Разбор связанной реализации](symbols-0522.md#sym-521464)

<a id="sym-521481"></a>

## UCONodeSkeletalMeshSection::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 158 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521465)

<a id="sym-521482"></a>

## UCONodeSkeletalMeshSection::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 161 · prototype

```
UE_API void UCONodeSkeletalMeshSection::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521420)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521483"></a>

## UCONodeSkeletalMeshSection::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 162 · prototype

```
UE_API void UCONodeSkeletalMeshSection::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521415)

<a id="sym-521484"></a>

## UCONodeSkeletalMeshSection::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 163 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::CanPinBeHidden(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521416)

<a id="sym-521485"></a>

## UCONodeSkeletalMeshSection::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 164 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521417)

<a id="sym-521486"></a>

## UCONodeSkeletalMeshSection::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 165 · prototype

```
UE_API UCustomizableObjectNodeRemapPinsByName * UCONodeSkeletalMeshSection::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521419)

<a id="sym-521487"></a>

## UCONodeSkeletalMeshSection::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 166 · function

```
bool UCONodeSkeletalMeshSection::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–166

```
166 Возвращает true
```

<a id="sym-521488"></a>

## UCONodeSkeletalMeshSection::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 167 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::IsPinRelevant(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521457)

<a id="sym-521489"></a>

## UCONodeSkeletalMeshSection::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 168 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521450)

<a id="sym-521490"></a>

## UCONodeSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 169 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0522.md#sym-521447)

<a id="sym-521491"></a>

## UCONodeSkeletalMeshSection::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 170 · prototype

```
UE_API FString UCONodeSkeletalMeshSection::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521448)

<a id="sym-521492"></a>

## UCONodeSkeletalMeshSection::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 171 · prototype

```
UE_API TSharedPtr<IDetailsView> UCONodeSkeletalMeshSection::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521449)

<a id="sym-521493"></a>

## UCONodeSkeletalMeshSection::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 172 · prototype

```
UE_API TArray<FString> UCONodeSkeletalMeshSection::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr)
```

[Разбор связанной реализации](symbols-0522.md#sym-521453)

<a id="sym-521494"></a>

## UCONodeSkeletalMeshSection::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 173 · prototype

```
UE_API TArray<FString> * UCONodeSkeletalMeshSection::GetEnableTagsArray()
```

[Разбор связанной реализации](symbols-0522.md#sym-521454)

<a id="sym-521495"></a>

## UCONodeSkeletalMeshSection::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 174 · prototype

```
UE_API FString UCONodeSkeletalMeshSection::GetInternalTagDisplayName()
```

[Разбор связанной реализации](symbols-0522.md#sym-521418)

<a id="sym-521496"></a>

## UCONodeSkeletalMeshSection::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 175 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCONodeSkeletalMeshSection::GetLayouts() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521435)

<a id="sym-521497"></a>

## UCONodeSkeletalMeshSection::OutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 176 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::OutputPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521426)

<a id="sym-521498"></a>

## UCONodeSkeletalMeshSection::GetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 177 · prototype

```
UE_API UMaterialInterface * UCONodeSkeletalMeshSection::GetMaterial() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521452)

<a id="sym-521499"></a>

## UCONodeSkeletalMeshSection::GetNumParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 178 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetNumParameters(EMaterialParameterType Type) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521437)

<a id="sym-521500"></a>

## UCONodeSkeletalMeshSection::GetParameterId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 179 · prototype

```
UE_API FNodeMaterialParameterId UCONodeSkeletalMeshSection::GetParameterId(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521438)

<a id="sym-521501"></a>

## UCONodeSkeletalMeshSection::GetParameterName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 180 · prototype

```
UE_API FName UCONodeSkeletalMeshSection::GetParameterName(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521439)

<a id="sym-521502"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 181 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetParameterLayerIndex(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521441)

<a id="sym-521503"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 182 · prototype

```
UE_API FText UCONodeSkeletalMeshSection::GetParameterLayerName(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521442)

<a id="sym-521504"></a>

## UCONodeSkeletalMeshSection::HasParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 183 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::HasParameter(const FNodeMaterialParameterId & ParameterId) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521444)

<a id="sym-521505"></a>

## UCONodeSkeletalMeshSection::GetParameterPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 184 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::GetParameterPin(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521445)

<a id="sym-521506"></a>

## UCONodeSkeletalMeshSection::GetParameterPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 185 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::GetParameterPin(const FNodeMaterialParameterId & ParameterId) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521446)

<a id="sym-521507"></a>

## UCONodeSkeletalMeshSection::IsImageMutableMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 186 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::IsImageMutableMode(int32 ImageIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521430)

<a id="sym-521508"></a>

## UCONodeSkeletalMeshSection::IsImageMutableMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 187 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::IsImageMutableMode(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521431)

<a id="sym-521509"></a>

## UCONodeSkeletalMeshSection::GetImageReferenceTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 188 · prototype

```
UE_API UTexture2D * UCONodeSkeletalMeshSection::GetImageReferenceTexture(int32 ImageIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521433)

<a id="sym-521510"></a>

## UCONodeSkeletalMeshSection::GetImageValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 189 · prototype

```
UE_API UTexture2D * UCONodeSkeletalMeshSection::GetImageValue(int32 ImageIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521434)

<a id="sym-521511"></a>

## UCONodeSkeletalMeshSection::GetImageUVLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 190 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetImageUVLayout(int32 ImageIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521436)

<a id="sym-521512"></a>

## UCONodeSkeletalMeshSection::GetMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 191 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::GetMeshPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521427)

<a id="sym-521513"></a>

## UCONodeSkeletalMeshSection::GetMaterialAssetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 192 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::GetMaterialAssetPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521428)

<a id="sym-521514"></a>

## UCONodeSkeletalMeshSection::GetEnableTagsPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 193 · prototype

```
UE_API UEdGraphPin * UCONodeSkeletalMeshSection::GetEnableTagsPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521429)

<a id="sym-521515"></a>

## UCONodeSkeletalMeshSection::RealMaterialDataHasChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 194 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::RealMaterialDataHasChanged() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521455)

<a id="sym-521516"></a>

## UCONodeSkeletalMeshSection::GetPostImagePinModeChangedDelegate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 195 · prototype

```
UE_API FPostImagePinModeChangedDelegate * UCONodeSkeletalMeshSection::GetPostImagePinModeChangedDelegate()
```

[Разбор связанной реализации](symbols-0522.md#sym-521456)

<a id="sym-521517"></a>

## UCONodeSkeletalMeshSection::SetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 199 · prototype

```
UE_API void UCONodeSkeletalMeshSection::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0522.md#sym-521451)

<a id="sym-521518"></a>

## UCONodeSkeletalMeshSection::HasParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 201 · prototype

```
UE_API bool UCONodeSkeletalMeshSection::HasParameter(const UMaterialInterface * InMaterial,const FNodeMaterialParameterId & ParameterId)
```

[Разбор связанной реализации](symbols-0522.md#sym-521443)

<a id="sym-521519"></a>

## UCONodeSkeletalMeshSection::GetParameterLayerIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 202 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetParameterLayerIndex(const UMaterialInterface * InMaterial,EMaterialParameterType Type,int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-0522.md#sym-521440)

<a id="sym-521520"></a>

## UCONodeSkeletalMeshSection::SetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 213 · prototype

```
UE_API void UCONodeSkeletalMeshSection::SetImagePinMode(UEdGraphPin & Pin,EPinMode PinMode) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521432)

Комментарий исходника

```
Set the Pin Mode of a Texture Parameter Pin.
```

<a id="sym-521521"></a>

## UCONodeSkeletalMeshSection::CreatePinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 255 · prototype

```
UE_API UCONodeSkeletalMeshSectionPinDataParameter * UCONodeSkeletalMeshSection::CreatePinData(EMaterialParameterType Type,int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-0522.md#sym-521460)

Комментарий исходника

```
Create the pin data of the given parameter type.
```

<a id="sym-521522"></a>

## UCONodeSkeletalMeshSection::AllocateDefaultParameterPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 258 · prototype

```
UE_API void UCONodeSkeletalMeshSection::AllocateDefaultParameterPins(EMaterialParameterType Type)
```

[Разбор связанной реализации](symbols-0522.md#sym-521461)

Комментарий исходника

```
Allocate a pin for each parameter of the given type.
```

<a id="sym-521523"></a>

## UCONodeSkeletalMeshSection::SetDefaultMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 261 · prototype

```
UE_API void UCONodeSkeletalMeshSection::SetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0522.md#sym-521462)

Комментарий исходника

```
Set the default Material from the connected static or skeletal mesh.
```

<a id="sym-521524"></a>

## UCONodeSkeletalMeshSection::GetPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 264 · prototype

```
UE_API FName UCONodeSkeletalMeshSection::GetPinName(EMaterialParameterType Type,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521404)

Комментарий исходника

```
Format pin name.
```

<a id="sym-521525"></a>

## UCONodeSkeletalMeshSection::GetExpressionTextureCoordinate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 267 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetExpressionTextureCoordinate(UMaterial * Material,const FGuid & ImageId)
```

[Разбор связанной реализации](symbols-0522.md#sym-521405)

Комментарий исходника

```
Returns the texture coordinate of the given Material Expression. Returns -1 if not found.
```

<a id="sym-521526"></a>

## UCONodeSkeletalMeshSection::NodePinModeToImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 270 · prototype

```
UE_API FName UCONodeSkeletalMeshSection::NodePinModeToImagePinMode(ENodePinMode NodePinMode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521406)

Комментарий исходника

```
Return the Pin Category given the node NodePinMode.
```

<a id="sym-521527"></a>

## UCONodeSkeletalMeshSection::GetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 273 · prototype

```
UE_API FName UCONodeSkeletalMeshSection::GetImagePinMode(EPinMode PinMode) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521407)

Комментарий исходника

```
Return the Pin Category given a PinMode.
```

<a id="sym-521528"></a>

## UCONodeSkeletalMeshSection::GetImagePinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 276 · prototype

```
UE_API FName UCONodeSkeletalMeshSection::GetImagePinMode(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521408)

Комментарий исходника

```
Return the Pin Category given a Pin.
```

<a id="sym-521529"></a>

## UCONodeSkeletalMeshSection::GetImageUVLayoutFromMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 279 · prototype

```
UE_API int32 UCONodeSkeletalMeshSection::GetImageUVLayoutFromMaterial(int32 ImageIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521409)

Комментарий исходника

```
Get the UV Layout Index defined in the Material.
```

<a id="sym-521530"></a>

## UCONodeSkeletalMeshSectionPinDataImage::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 319 · prototype

```
UE_API void UCONodeSkeletalMeshSectionPinDataImage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521412)

Комментарий исходника

```
UObject interface
```

<a id="sym-521531"></a>

## UCONodeSkeletalMeshSectionPinDataImage::CanEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 320 · prototype

```
UE_API bool UCONodeSkeletalMeshSectionPinDataImage::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521413)

<a id="sym-521532"></a>

## UCONodeSkeletalMeshSectionPinDataImage::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 323 · prototype

```
UE_API void UCONodeSkeletalMeshSectionPinDataImage::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521414)

Комментарий исходника

```
UCustomizableObjectNodePinData interface
```

<a id="sym-521533"></a>

## UCONodeSkeletalMeshSectionPinDataImage::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 327 · prototype

```
UE_API void UCONodeSkeletalMeshSectionPinDataImage::Copy(const UCustomizableObjectNodePinData & Other)
```

[Разбор связанной реализации](symbols-0522.md#sym-521403)

Комментарий исходника

```
Virtual function used to copy pin data when remapping pins.
```

<a id="sym-521534"></a>

## UCONodeSkeletalMeshSectionPinDataImage::IsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 330 · prototype

```
UE_API bool UCONodeSkeletalMeshSectionPinDataImage::IsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521399)

Комментарий исходника

```
UCustomizableObjectNodeMaterialPinParameter interface
```

<a id="sym-521535"></a>

## UCONodeSkeletalMeshSectionPinDataImage::Init

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 334 · prototype

```
UE_API void UCONodeSkeletalMeshSectionPinDataImage::Init(UCONodeSkeletalMeshSection & InMeshSectionNode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521402)

Комментарий исходника

```
Constructor parameters. Should always be called after a NewObject.
```

<a id="sym-521536"></a>

## UCONodeSkeletalMeshSectionPinDataImage::GetPinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 336 · prototype

```
UE_API EPinMode UCONodeSkeletalMeshSectionPinDataImage::GetPinMode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521400)

<a id="sym-521537"></a>

## UCONodeSkeletalMeshSectionPinDataImage::SetPinMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSection.h, строка 338 · prototype

```
UE_API void UCONodeSkeletalMeshSectionPinDataImage::SetPinMode(EPinMode InPinMode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521401)

<a id="sym-521538"></a>

## ICONodeSkeletalMeshSectionInterface::GetMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionInterface.h, строка 27 · prototype

```
TSoftObjectPtr<UMaterialInterface> ICONodeSkeletalMeshSectionInterface::GetMaterial() const
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-521539"></a>

## ICONodeSkeletalMeshSectionInterface::GetMaterialPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionInterface.h, строка 30 · prototype

```
UEdGraphPin * ICONodeSkeletalMeshSectionInterface::GetMaterialPin() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-521540"></a>

## UCONodeSkeletalMeshSectionSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionSwitch.cpp, строка 13 · function

```
void UCONodeSkeletalMeshSectionSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–77

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_MeshSection
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
19 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixMaterialPinsRename)
21   Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
29   Объявляет — UEdGraphPin* OldPin = FindPin(TEXT("Mesh Section"),EEdGraphPinDirection::EGPD_Output);
30   Если (OldPin)
32     Объявляет — UEdGraphPin* NewPin = FindPin(TEXT("Material"), EEdGraphPinDirection::EGPD_Output);
33     Если (!NewPin)
35       Записывает в NewPin значение CustomCreatePin(EGPD_Output, Schema->PC_MeshSection, TEXT("Material"), LOCTEXT("Material", "Material"))
38     Объявляет — FGuid PinId = NewPin->PinId;
39     Вызывает NewPin->CopyPersistentDataFromOldPin(*OldPin)
40     Записывает в NewPin->PinId значение PinId
41     Записывает в NewPin->bHidden значение OldPin->bHidden
43     Вызывает CustomRemovePin(*OldPin)
47   Объявляет — int32 InputCount = -1;
48   Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
50     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
52       Операция — InputCount++
56   Цикл — for (int32 InputIndex=0; InputIndex < InputCount; ++InputIndex)
58     Записывает в OldPin значение FindPin(FString::Printf(TEXT("Mesh Section %d "),InputIndex), EEdGraphPinDirection::EGPD_Input)
59     Если (OldPin)
61       Объявляет — FString NewName = FString::Printf(TEXT("Material %d "), InputIndex);
62       Объявляет — UEdGraphPin* NewPin = FindPin(NewName, EEdGraphPinDirection::EGPD_Input);
63       Если (!NewPin)
65         Записывает в NewPin значение CustomCreatePin(EEdGraphPinDirection::EGPD_Input, Schema->PC_MeshSection, FName(*NewName), FText::FromString(NewName))
68       Объявляет — FGuid PinId = NewPin->PinId;
69       Вызывает NewPin->CopyPersistentDataFromOldPin(*OldPin)
70       Записывает в NewPin->PinId значение PinId
71       Записывает в NewPin->bHidden значение OldPin->bHidden
73       Вызывает CustomRemovePin(*OldPin)
```

<a id="sym-521541"></a>

## UCONodeSkeletalMeshSectionSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionSwitch.h, строка 20 · prototype

```
void UCONodeSkeletalMeshSectionSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521540)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521542"></a>

## UCONodeSkeletalMeshSectionVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.cpp, строка 12 · function

```
void UCONodeSkeletalMeshSectionVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 12–26

```
14 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
16 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeVariationSerializationIssue)
18   Перебор — for (const FCustomizableObjectMaterialVariation& OldVariation : Variations_DEPRECATED)
20     Объявляет — FCustomizableObjectVariation Variation;
21     Записывает в Variation.Tag значение OldVariation.Tag
23     Вызывает VariationsData.Add(Variation)
```

<a id="sym-521543"></a>

## UCONodeSkeletalMeshSectionVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.cpp, строка 29 · function

```
FName UCONodeSkeletalMeshSectionVariation::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает UEdGraphSchema_CustomizableObject::PC_MeshSection
```

<a id="sym-521544"></a>

## UCONodeSkeletalMeshSectionVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.cpp, строка 35 · function

```
bool UCONodeSkeletalMeshSectionVariation::IsInputPinArray() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-521545"></a>

## UCONodeSkeletalMeshSectionVariation::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.cpp, строка 41 · function

```
bool UCONodeSkeletalMeshSectionVariation::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-521546"></a>

## UCONodeSkeletalMeshSectionVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.h, строка 38 · prototype

```
UE_API void UCONodeSkeletalMeshSectionVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521542)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521547"></a>

## UCONodeSkeletalMeshSectionVariation::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.h, строка 39 · prototype

```
UE_API bool UCONodeSkeletalMeshSectionVariation::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521545)

<a id="sym-521548"></a>

## UCONodeSkeletalMeshSectionVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.h, строка 42 · prototype

```
UE_API FName UCONodeSkeletalMeshSectionVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521543)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-521549"></a>

## UCONodeSkeletalMeshSectionVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshSectionVariation.h, строка 43 · prototype

```
UE_API bool UCONodeSkeletalMeshSectionVariation::IsInputPinArray() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521544)

<a id="sym-521550"></a>

## UCONodeSkeletalMeshTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.cpp, строка 12 · function

```
FText UCONodeSkeletalMeshTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Transform_SkeletalMesh_In_Bone_Hierarchy_Modifier", "Skeletal Mesh Transform In Bone Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("Transform_SkeletalMesh_In_Bone_Hierarchy_Modifier", "Skeletal Mesh Transform In Bone Hierarchy")
```

<a id="sym-521551"></a>

## UCONodeSkeletalMeshTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.cpp, строка 18 · function

```
FText UCONodeSkeletalMeshTransformWithBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Transform_SkeletalMesh_In_Bone_Hierarchy_Modifier_Tooltip", "Applies a transform to the vertices of a Skeletal Mesh that are skinned to the target bone or its child bones". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("Transform_SkeletalMesh_In_Bone_Hierarchy_Modifier_Tooltip", "Applies a transform to the vertices of a Skeletal Mesh that are skinned to the target bone or its child bones")
```

<a id="sym-521552"></a>

## UCONodeSkeletalMeshTransformWithBone::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.cpp, строка 24 · function

```
FLinearColor UCONodeSkeletalMeshTransformWithBone::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
```

<a id="sym-521553"></a>

## UCONodeSkeletalMeshTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.cpp, строка 30 · function

```
void UCONodeSkeletalMeshTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 30–39

```
32 Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
33 Записывает в TransformPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Transform)
35 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh)
38 Вызывает Super::AllocateDefaultPins(RemapPins)
```

<a id="sym-521554"></a>

## UCONodeSkeletalMeshTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.h, строка 23 · prototype

```
FText UCONodeSkeletalMeshTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521550)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521555"></a>

## UCONodeSkeletalMeshTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.h, строка 24 · prototype

```
FText UCONodeSkeletalMeshTransformWithBone::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521551)

<a id="sym-521556"></a>

## UCONodeSkeletalMeshTransformWithBone::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.h, строка 25 · prototype

```
FLinearColor UCONodeSkeletalMeshTransformWithBone::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521552)

<a id="sym-521557"></a>

## UCONodeSkeletalMeshTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshTransformWithBone.h, строка 28 · prototype

```
void UCONodeSkeletalMeshTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521553)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521558"></a>

## UCONodeSkeletalMeshVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshVariation.cpp, строка 8 · function

```
FName UCONodeSkeletalMeshVariation::GetCategory() const
```

AST · строки 8–11

```
10 Возвращает UEdGraphSchema_CustomizableObject::PC_SkeletalMesh
```

<a id="sym-521559"></a>

## UCONodeSkeletalMeshVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSkeletalMeshVariation.h, строка 17 · prototype

```
FName UCONodeSkeletalMeshVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521558)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-521560"></a>

## UCONodeSwitch::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 19 · function

```
void UCONodeSwitch::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 19–27

```
21 Если (Pin == SwitchParameterPinReference.Get())
23   Вызывает Super::ReconstructNode()
26 Вызывает Super::PinConnectionListChanged(Pin)
```

<a id="sym-521561"></a>

## UCONodeSwitch::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 30 · function

```
void UCONodeSwitch::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 30–54

```
32 Вызывает CustomCreatePin(EGPD_Output, GetCategory())
34 Объявляет — UEdGraphPin* OldEnumPin = SwitchParameterPinReference.Get();
35 Записывает в SwitchParameterPinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Enum, TEXT("Switch Parameter"), LOCTEXT("SwitchParameter", "Parameter"))
37 Вызывает SwitchPins.Empty()
38 Если (OldEnumPin)
42   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*OldEnumPin))
44     Если (UCustomizableObjectNodeEnumParameter* EnumNode = Cast<UCustomizableObjectNodeEnumParameter>(LinkedPin->GetOwningNode()))
46       Цикл — for (int32 EnumValueIndex = 0; EnumValueIndex < EnumNode->Values.Num(); ++EnumValueIndex)
48         Объявляет — const FString OptionName = EnumNode->Values[EnumValueIndex].Name;
49         Вызывает SwitchPins.Add(CustomCreatePin(EGPD_Input, GetCategory(), FName(*OptionName), FText::FromString(OptionName)))
```

<a id="sym-521562"></a>

## UCONodeSwitch::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 57 · function

```
FName UCONodeSwitch::GetCategory() const
```

AST · строки 57–60

```
59 Возвращает PinType
```

<a id="sym-521563"></a>

## UCONodeSwitch::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 63 · function

```
FText UCONodeSwitch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 63–66

```
65 Возвращает FText::Format(LOCTEXT("Switch_Title", "{0} Switch"), UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory()))
```

<a id="sym-521564"></a>

## UCONodeSwitch::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 69 · function

```
FLinearColor UCONodeSwitch::GetNodeTitleColor() const
```

AST · строки 69–72

```
71 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(GetCategory())
```

<a id="sym-521565"></a>

## UCONodeSwitch::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 75 · function

```
FText UCONodeSwitch::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Switch_Tooltip", "Change the resulting value depending on what is currently chosen among a predefined amount of sources.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("Switch_Tooltip", "Change the resulting value depending on what is currently chosen among a predefined amount of sources.")
```

<a id="sym-521566"></a>

## UCONodeSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 81 · function

```
void UCONodeSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 81–155

```
83 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
85 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::BugPinsSwitch)
87   Записывает в SwitchParameterPinReference значение FindPin(TEXT("Switch Parameter"))
90 Иначе
90   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ChangedSwitchNodesInputPinsFriendlyNames)
92     Объявляет — const FString CategoryFriendlyName = UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory()).ToString();
93     Объявляет — const FString PinPrefix = UEdGraphSchema_CustomizableObject::GetPinCategoryName(GetCategory()).ToString() + " ";
95     Объявляет — int32 NumOptions = 0;
96     Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
98       Если (Pin->GetName().StartsWith(PinPrefix))
100         Операция — NumOptions++
104     Цикл — for (int32 ElementIndex = 0; ElementIndex < NumOptions; ++ElementIndex)
106       Объявляет — UEdGraphPin* ElementPin = FindPin(PinPrefix + FString::FromInt(ElementIndex) + TEXT(" "));
108       Если (ElementPin->PinFriendlyName.ToString().StartsWith(TEXT("Material")))
110         Записывает в ElementPin->PinFriendlyName значение FText::FromString(CategoryFriendlyName + TEXT(" ") + FString::FromInt(ElementIndex))
115   Иначе
115     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughParameter)
117       Объявляет — const FString PinPrefix = UEdGraphSchema_CustomizableObject::GetPinCategoryName(GetCategory()).ToString() + " ";
119       Объявляет — int32 NumOptions = 0;
120       Перебор — for (const UEdGraphPin* Pin : GetAllNonOrphanPins())
122         Если (Pin->GetName().StartsWith(PinPrefix))
124           Операция — NumOptions++
128       Объявляет — TArray<FString> OptionNames;
129       Если (const UEdGraphPin* LinkedPin = FollowInputPin(*SwitchParameterPinReference.Get()))
131         Если (UCustomizableObjectNodeEnumParameter* EnumNode = Cast<UCustomizableObjectNodeEnumParameter>(LinkedPin->GetOwningNode()))
133           Цикл — for (int32 ValueIndex = 0; ValueIndex < EnumNode->Values.Num(); ++ValueIndex)
135             Вызывает OptionNames.Add(EnumNode->Values[ValueIndex].Name)
140       Цикл — for (int32 ElementIndex = 0; ElementIndex < NumOptions; ++ElementIndex)
142         Объявляет — UEdGraphPin* ElementPin = FindPin(PinPrefix + FString::FromInt(ElementIndex) + TEXT(" "));
143         Если (OptionNames.IsValidIndex(ElementIndex))
145           Записывает в ElementPin->PinName значение FName(OptionNames[ElementIndex])
146           Записывает в ElementPin->PinFriendlyName значение FText::FromName(ElementPin->PinName)
147           Вызывает SwitchPins.Add(ElementPin)
149         Иначе
151           Записывает в ElementPin->bOrphanedPin значение true
```

<a id="sym-521567"></a>

## UCONodeSwitch::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 158 · function

```
void UCONodeSwitch::PostBackwardsCompatibleFixup()
```

AST · строки 158–162

```
160 Вызывает Super::PostBackwardsCompatibleFixup()
161 Вызывает Super::ReconstructNode()
```

<a id="sym-521568"></a>

## UCONodeSwitch::GetOutputPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 165 · function

```
FString UCONodeSwitch::GetOutputPinName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FString()
```

<a id="sym-521569"></a>

## CastSwitch

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 171 · function

```
const UCONodeSwitch * CastSwitch(const UEdGraphNode * Node,FName Type)
```

AST · строки 171–175

```
173 Объявляет — const UCONodeSwitch* NodeSwitch = Cast<const UCONodeSwitch>(Node);
174 Возвращает NodeSwitch && NodeSwitch->PinType == Type ? NodeSwitch : nullptr
```

<a id="sym-521570"></a>

## CastSwitch

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.cpp, строка 178 · function

```
UCONodeSwitch * CastSwitch(UEdGraphNode * Node,FName Type)
```

AST · строки 178–182

```
180 Объявляет — UCONodeSwitch* NodeSwitch = Cast<UCONodeSwitch>(Node);
181 Возвращает NodeSwitch && NodeSwitch->PinType == Type ? NodeSwitch : nullptr
```

<a id="sym-521571"></a>

## UCONodeSwitch::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 30 · prototype

```
FText UCONodeSwitch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521563)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521572"></a>

## UCONodeSwitch::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 31 · prototype

```
FLinearColor UCONodeSwitch::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521564)

<a id="sym-521573"></a>

## UCONodeSwitch::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 32 · prototype

```
FText UCONodeSwitch::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521565)

<a id="sym-521574"></a>

## UCONodeSwitch::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 33 · prototype

```
void UCONodeSwitch::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521560)

<a id="sym-521575"></a>

## UCONodeSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 36 · prototype

```
void UCONodeSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521566)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521576"></a>

## UCONodeSwitch::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 37 · prototype

```
void UCONodeSwitch::PostBackwardsCompatibleFixup()
```

[Разбор связанной реализации](symbols-0522.md#sym-521567)

<a id="sym-521577"></a>

## UCONodeSwitch::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 40 · prototype

```
FName UCONodeSwitch::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521562)

Комментарий исходника

```
Get the output pin category. Override.
```

<a id="sym-521578"></a>

## UCONodeSwitch::GetOutputPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 43 · prototype

```
FString UCONodeSwitch::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521568)

Комментарий исходника

```
Get the output pin name. Override.
```

<a id="sym-521579"></a>

## UCONodeSwitch::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 48 · prototype

```
void UCONodeSwitch::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521561)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521580"></a>

## CastSwitch

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 67 · prototype

```
const UCONodeSwitch * CastSwitch(const UEdGraphNode * Node,FName Type)
```

[Разбор связанной реализации](symbols-0522.md#sym-521569)

<a id="sym-521581"></a>

## CastSwitch

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeSwitch.h, строка 68 · prototype

```
UCONodeSwitch * CastSwitch(UEdGraphNode * Node,FName Type)
```

[Разбор связанной реализации](symbols-0522.md#sym-521570)

<a id="sym-521582"></a>

## UCONodeTransformInMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 12 · function

```
FText UCONodeTransformInMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Mesh", "Mesh Transform In Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("Transform_Mesh_In_Mesh", "Mesh Transform In Mesh")
```

<a id="sym-521583"></a>

## UCONodeTransformInMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 18 · function

```
FText UCONodeTransformInMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Mesh_Tooltip", "Applies a transform to the vertices of a mesh that are contained within the given bounding mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("Transform_Mesh_In_Mesh_Tooltip", "Applies a transform to the vertices of a mesh that are contained within the given bounding mesh")
```

<a id="sym-521584"></a>

## UCONodeTransformInMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 24 · function

```
FLinearColor UCONodeTransformInMesh::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521585"></a>

## UCONodeTransformInMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 30 · function

```
void UCONodeTransformInMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 30–37

```
32 Записывает в BaseMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Base Mesh"), LOCTEXT("BaseMesh", "Base Mesh"))
33 Записывает в BoundingMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh, TEXT("Bounding Mesh"), LOCTEXT("BoundingMesh", "Bounding Mesh"))
34 Записывает в TransformMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Transform, TEXT("Transform"), LOCTEXT("Transform", "Transform"))
36 Записывает в OutputMeshPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521586"></a>

## UCONodeTransformInMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 40 · function

```
void UCONodeTransformInMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–56

```
42 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Если (PropertyChangedEvent.Property == nullptr)
46   Завершает вызов без значения
49 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCONodeTransformInMesh, BoundingMeshTransform))
51   Если (TransformChangedDelegate.IsBound())
53     Вызывает TransformChangedDelegate.Broadcast(BoundingMeshTransform)
```

<a id="sym-521587"></a>

## UCONodeTransformInMesh::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.cpp, строка 59 · function

```
bool UCONodeTransformInMesh::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-521588"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnTransformChanged,const FTransform &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (OnTransformChanged,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-521589"></a>

## UCONodeTransformInMesh::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 26 · prototype

```
FText UCONodeTransformInMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521582)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521590"></a>

## UCONodeTransformInMesh::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 27 · prototype

```
FText UCONodeTransformInMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521583)

<a id="sym-521591"></a>

## UCONodeTransformInMesh::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 28 · prototype

```
FLinearColor UCONodeTransformInMesh::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521584)

<a id="sym-521592"></a>

## UCONodeTransformInMesh::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 31 · prototype

```
void UCONodeTransformInMesh::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521585)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521593"></a>

## UCONodeTransformInMesh::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 32 · prototype

```
void UCONodeTransformInMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521586)

<a id="sym-521594"></a>

## UCONodeTransformInMesh::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformInMesh.h, строка 33 · prototype

```
bool UCONodeTransformInMesh::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521587)

<a id="sym-521595"></a>

## UCONodeTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.cpp, строка 12 · function

```
FText UCONodeTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Bone_Hierarchy", "Mesh Transform In Bone Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("Transform_Mesh_In_Bone_Hierarchy", "Mesh Transform In Bone Hierarchy")
```

<a id="sym-521596"></a>

## UCONodeTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.cpp, строка 18 · function

```
FText UCONodeTransformWithBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Transform_Mesh_In_Bone_Hierarchy_Tooltip", "Applies a transform to the vertices of a mesh that are skinned to the target bone or its child bones". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("Transform_Mesh_In_Bone_Hierarchy_Tooltip", "Applies a transform to the vertices of a mesh that are skinned to the target bone or its child bones")
```

<a id="sym-521597"></a>

## UCONodeTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.cpp, строка 24 · function

```
void UCONodeTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 24–30

```
26 Записывает в BaseMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh)
27 Записывает в TransformPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Transform)
29 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521598"></a>

## UCONodeTransformWithBone::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.cpp, строка 33 · function

```
FLinearColor UCONodeTransformWithBone::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521599"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnTransformChanged,const FTransform &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (OnTransformChanged,const FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-521600"></a>

## UCONodeTransformWithBone::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.h, строка 27 · prototype

```
FText UCONodeTransformWithBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521595)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521601"></a>

## UCONodeTransformWithBone::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.h, строка 28 · prototype

```
FText UCONodeTransformWithBone::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521596)

<a id="sym-521602"></a>

## UCONodeTransformWithBone::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.h, строка 31 · prototype

```
void UCONodeTransformWithBone::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521597)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521603"></a>

## UCONodeTransformWithBone::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CONodeTransformWithBone.h, строка 32 · prototype

```
FLinearColor UCONodeTransformWithBone::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521598)

<a id="sym-521604"></a>

## UCustomizableObjectNode::GetCustomizableObjectGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 31 · function

```
UCustomizableObjectGraph * UCustomizableObjectNode::GetCustomizableObjectGraph() const
```

AST · строки 31–34

```
33 Возвращает Cast<UCustomizableObjectGraph>(GetOuter())
```

<a id="sym-521605"></a>

## UCustomizableObjectNode::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 37 · function

```
bool UCustomizableObjectNode::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-521606"></a>

## UCustomizableObjectNode::CustomCreatePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 43 · function

```
UEdGraphPin * UCustomizableObjectNode::CustomCreatePin(EEdGraphPinDirection Direction,const FName & Category,UCustomizableObjectNodePinData * PinData)
```

AST · строки 43–49

```
45 Объявляет — const FName NewPinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(Category);
46 Объявляет — const FText NewPinFriendlyName = UEdGraphSchema_CustomizableObject::GetPinFriendlyName(Category);
48 Возвращает CustomCreatePin(Direction, Category, NewPinName, NewPinFriendlyName, PinData)
```

<a id="sym-521607"></a>

## UCustomizableObjectNode::CustomCreatePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 52 · function

```
UEdGraphPin * UCustomizableObjectNode::CustomCreatePin(EEdGraphPinDirection Direction,const FName & Category,const FName & Name,const FText & FriendlyName,UCustomizableObjectNodePinData * PinData)
```

AST · строки 52–64

```
54 Объявляет — UEdGraphPin* Pin = CreatePin(Direction, Category, Name);
56 Записывает в Pin->PinFriendlyName значение FriendlyName
58 Если (PinData)
60   Вызывает AddPinData(*Pin, *PinData)
63 Возвращает Pin
```

<a id="sym-521608"></a>

## UCustomizableObjectNode::ShouldBreakExistingConnections

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 67 · function

```
bool UCustomizableObjectNode::ShouldBreakExistingConnections(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

Возвращает результат IsSingleOutputNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает IsSingleOutputNode()
```

<a id="sym-521609"></a>

## UCustomizableObjectNode::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 73 · function

```
void UCustomizableObjectNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–77

```
75 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
76 Вызывает PostEditChangePropertyDelegate.Broadcast(this, PropertyChangedEvent)
```

<a id="sym-521610"></a>

## UCustomizableObjectNode::GetGraphEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 80 · function

```
TSharedPtr<FCustomizableObjectGraphEditorToolkit> UCustomizableObjectNode::GetGraphEditor() const
```

AST · строки 80–95

```
82 Объявляет — const UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(GetCustomizableObjectGraph()->GetOuter());
84 Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> CustomizableObjectEditor;
85 Если (CustomizableObject)
87   Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(CustomizableObject);
88   Если (FoundAssetEditor.IsValid())
90     Возвращает StaticCastSharedPtr<FCustomizableObjectGraphEditorToolkit>(FoundAssetEditor)
94 Возвращает TSharedPtr<FCustomizableObjectGraphEditorToolkit>()
```

<a id="sym-521611"></a>

## UCustomizableObjectNode::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 98 · function

```
bool UCustomizableObjectNode::CustomRemovePin(UEdGraphPin & Pin)
```

AST · строки 98–103

```
100 Вызывает PinsDataId.Remove(Pin.PinId)
102 Возвращает RemovePin(&Pin)
```

<a id="sym-521612"></a>

## UCustomizableObjectNode::ShouldAddToContextMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 106 · function

```
bool UCustomizableObjectNode::ShouldAddToContextMenu(FText & OutCategory) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-521613"></a>

## UCustomizableObjectNode::SetRefreshNodeWarning

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 112 · function

```
void UCustomizableObjectNode::SetRefreshNodeWarning()
```

AST · строки 112–122

```
114 Если (!bHasCompilerMessage && ErrorType < EMessageSeverity::Warning)
116   Вызывает GetGraph()->NotifyGraphChanged()
118   Записывает в bHasCompilerMessage значение true
119   Записывает в ErrorType значение EMessageSeverity::Warning
120   Записывает в ErrorMsg значение GetRefreshMessage()
```

<a id="sym-521614"></a>

## UCustomizableObjectNode::RemoveWarnings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 125 · function

```
void UCustomizableObjectNode::RemoveWarnings()
```

AST · строки 125–130

```
127 Записывает в bHasCompilerMessage значение false
128 Записывает в ErrorType значение 0
129 Вызывает ErrorMsg.Empty()
```

<a id="sym-521615"></a>

## UCustomizableObjectNode::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 133 · function

```
void UCustomizableObjectNode::AllocateDefaultPins()
```

Передаёт управление AllocateDefaultPins с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает AllocateDefaultPins(nullptr)
```

<a id="sym-521616"></a>

## UCustomizableObjectNode::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 139 · function

```
void UCustomizableObjectNode::ReconstructNode()
```

AST · строки 139–142

```
141 Вызывает ReconstructNode(CreateRemapPinsDefault())
```

<a id="sym-521617"></a>

## UCustomizableObjectNode::FixupReconstructPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 145 · function

```
void UCustomizableObjectNode::FixupReconstructPins(UCustomizableObjectNodeRemapPins * RemapPinsAction,TFunction<void (UCustomizableObjectNode *,UCustomizableObjectNodeRemapPins *)> FuncAllocateDefaultPins)
```

AST · строки 145–251

```
147 Вызывает Modify()
150 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
152   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
153   Объявляет — TArray<class UEdGraphPin*>& LinkedToRef = Pin->LinkedTo;
154   Цикл — for (int32 LinkIdx=0; LinkIdx < LinkedToRef.Num(); LinkIdx++)
156     Объявляет — UEdGraphPin* OtherPin = LinkedToRef[LinkIdx];
158     Если (OtherPin && !OtherPin->GetOwningNode()->Pins.Contains(OtherPin))
160       Вызывает Pin->LinkedTo.Remove(OtherPin)
165 Вызывает RemoveWarnings()
168 Объявляет — TArray<UEdGraphPin*> OldPins(Pins);
171 Вызывает FuncAllocateDefaultPins(this, RemapPinsAction)
174 Объявляет — TArray<UEdGraphPin*> NewPins;
175 Вызывает NewPins.Reset(Pins.Num() - OldPins.Num())
176 Перебор — for (UEdGraphPin* Pin : Pins)
178   Если (!OldPins.Contains(Pin))
180     Вызывает NewPins.Add(Pin)
184 Объявляет — TMap<UEdGraphPin*, UEdGraphPin*> PinsToRemap;
185 Объявляет — TArray<UEdGraphPin*> PinsToOrphan;
186 Вызывает RemapPinsAction->RemapPins(*this, OldPins, NewPins, PinsToRemap, PinsToOrphan)
189 Перебор — for (const TTuple<UEdGraphPin*, UEdGraphPin*>& Pair : PinsToRemap)
191   Вызывает check(NewPins.Contains(Pair.Value))
192   Вызывает check(OldPins.Contains(Pair.Key))
195 Вызывает RemapPins(PinsToRemap)
196 Вызывает RemapPinsData(PinsToRemap)
199 Перебор — for (UEdGraphPin* Pin : PinsToOrphan)
201   Вызывает check(OldPins.Contains(Pin))
204 Объявляет — bool bOrphanedPin = false;
205 Объявляет — FName FirstOldPin;
206 Перебор — for (UEdGraphPin* OldPin : OldPins)
208   Вызывает OldPin->Modify()
210   Если (PinsToOrphan.Contains(OldPin))
212     Если (!bOrphanedPin)
214       Записывает в bOrphanedPin значение !OldPin->bOrphanedPin
215       Если (bOrphanedPin)
217         Записывает в FirstOldPin значение OldPin->GetFName()
220     Вызывает OrphanPin(*OldPin)
223     Вызывает Pins.RemoveSingle(OldPin)
224     Вызывает Pins.Add(OldPin)
226   Иначе
229     Вызывает OldPin->BreakAllPinLinks()
231     Вызывает CustomRemovePin(*OldPin)
235 Если (UEdGraph* Graph = GetCustomizableObjectGraph())
237   Если (bOrphanedPin)
239     Вызывает FCustomizableObjectEditorLogger::CreateLog(FText::Format(LOCTEXT("OrphanPinsWarningReconstruct", "Failed to remap old pins. First old pin: {0}"), FText::FromName(FirstOldPin))) .BaseObject() .Severity(EMessageSeverity::Warning) .Context(*this) .CustomizableObject(GraphTraversal::GetObject(*this)) .Log()
247   Вызывает Graph->NotifyNodeChanged(this)
250 Вызывает PostReconstructNodeDelegate.Broadcast()
```

<a id="sym-521618"></a>

## UCustomizableObjectNode::DestroyNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 254 · function

```
void UCustomizableObjectNode::DestroyNode()
```

AST · строки 254–258

```
256 Вызывает Super::DestroyNode()
257 Вызывает DestroyNodeDelegate.Broadcast()
```

<a id="sym-521619"></a>

## UCustomizableObjectNode::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 261 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNode::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SCustomizableObjectNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает SNew(SCustomizableObjectNode, this)
```

<a id="sym-521620"></a>

## UCustomizableObjectNode::GetCanRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 267 · function

```
bool UCustomizableObjectNode::GetCanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–270

```
269 Возвращает false
```

<a id="sym-521621"></a>

## UCustomizableObjectNode::AutowireNewNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 273 · function

```
void UCustomizableObjectNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 273–289

```
275 Если (!FromPin)
277   Завершает вызов без значения
280 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
282 Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
284   Если (Schema->TryCreateConnection(FromPin, Pin))
286     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-521622"></a>

## UCustomizableObjectNode::NodeConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 292 · function

```
void UCustomizableObjectNode::NodeConnectionListChanged()
```

AST · строки 292–296

```
294 Вызывает Super::NodeConnectionListChanged()
295 Вызывает NodeConnectionListChangedDelegate.Broadcast()
```

<a id="sym-521623"></a>

## UCustomizableObjectNode::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 299 · function

```
void UCustomizableObjectNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 299–303

```
301 Вызывает Super::PinConnectionListChanged(Pin)
302 Вызывает PinConnectionListChangedDelegate.Broadcast(Pin)
```

<a id="sym-521624"></a>

## UCustomizableObjectNode::PostInitProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 306 · function

```
void UCustomizableObjectNode::PostInitProperties()
```

AST · строки 306–311

```
308 Вызывает Super::PostInitProperties()
310 Вызывает RemoveWarnings()
```

<a id="sym-521625"></a>

## UCustomizableObjectNode::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 314 · function

```
void UCustomizableObjectNode::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 314–355

```
318 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixBlueprintPinsUseRealNumbers)
320   Перебор — for (UEdGraphPin* Pin : Pins)
322     Объявляет — FEdGraphPinType* const PinType = &Pin->PinType;
324     Если (PinType->PinCategory == TEXT("real") && PinType->PinSubCategory == TEXT("double"))
326       Записывает в PinType->PinCategory значение TEXT("float")
327       Записывает в PinType->PinSubCategory значение FName()
332 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AutomaticNodeMaterialPerformance)
334   Перебор — for (TTuple<FEdGraphPinReference, UCustomizableObjectNodePinData*> Pair : PinsData_DEPRECATED)
336     Вызывает PinsDataId.Add(Pair.Key.Get()->PinId, Pair.Value)
339   Вызывает PinsData_DEPRECATED.Empty()
342 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixBlueprintPinsUseRealNumbersAgain)
344   Перебор — for (UEdGraphPin* Pin : Pins)
346     Объявляет — FEdGraphPinType* const PinType = &Pin->PinType;
348     Если (PinType->PinCategory == TEXT("real") && PinType->PinSubCategory == TEXT("double"))
350       Записывает в PinType->PinCategory значение TEXT("float")
351       Записывает в PinType->PinSubCategory значение FName()
```

<a id="sym-521626"></a>

## UCustomizableObjectNode::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 358 · function

```
void UCustomizableObjectNode::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

AST · строки 358–361

```
360 Вызывает FixupReconstructPins(RemapPinsMode, [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action){ Node->AllocateDefaultPins(Action); })
```

<a id="sym-521627"></a>

## UCustomizableObjectNode::ReconstructNode::__anon495528680102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 360 · function

```
UCustomizableObjectNode::ReconstructNode::__anon495528680102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — []
360 Вызывает Node->AllocateDefaultPins(Action)
```

<a id="sym-521628"></a>

## UCustomizableObjectNode::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 364 · function

```
bool UCustomizableObjectNode::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

AST · строки 364–376

```
366 Записывает в bOutIsOtherNodeBlocklisted значение false
368 Записывает в bOutArePinsCompatible значение InOwnedInputPin->PinType.PinCategory == InOutputPin->PinType.PinCategory || InOwnedInputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Wildcard || InOutputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Wildcard || (InOutputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Object && InOwnedInputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough) || (InOutputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Object && InOwnedInputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
375 Возвращает bOutArePinsCompatible
```

<a id="sym-521629"></a>

## UCustomizableObjectNode::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 379 · function

```
bool UCustomizableObjectNode::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 379–382

```
381 Возвращает true
```

<a id="sym-521630"></a>

## UCustomizableObjectNode::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 385 · function

```
TArray<FString> UCustomizableObjectNode::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext)
```

AST · строки 385–388

```
387 Возвращает TArray<FString>()
```

<a id="sym-521631"></a>

## UCustomizableObjectNode::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 391 · function

```
TArray<FString> * UCustomizableObjectNode::GetEnableTagsArray()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 391–394

```
393 Возвращает nullptr
```

<a id="sym-521632"></a>

## UCustomizableObjectNode::GetInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 397 · function

```
FString UCustomizableObjectNode::GetInternalTag() const
```

AST · строки 397–400

```
399 Возвращает FString::Printf(TEXT("%s%s"), TEXT(MUTABLE_INTERNAL_TAG_PREFIX), *NodeGuid.ToString())
```

<a id="sym-521633"></a>

## UCustomizableObjectNode::GetInternalTagNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 403 · function

```
FGuid UCustomizableObjectNode::GetInternalTagNodeId(const FString & Tag)
```

AST · строки 403–416

```
405 Объявляет — FGuid TempId;
407 Объявляет — bool bCorrect = Tag.StartsWith(TEXT(MUTABLE_INTERNAL_TAG_PREFIX));
408 Если (bCorrect)
410   Объявляет — int32 PrefixSize = FString(TEXT(MUTABLE_INTERNAL_TAG_PREFIX)).Len();
411   Объявляет — FString IdString = Tag.RightChop(PrefixSize);
412   Записывает в bCorrect значение FGuid::Parse(IdString, TempId)
415 Возвращает bCorrect ? TempId : FGuid()
```

<a id="sym-521634"></a>

## UCustomizableObjectNode::IsInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 419 · function

```
bool UCustomizableObjectNode::IsInternalTag(const FString & Tag)
```

AST · строки 419–422

```
421 Возвращает GetInternalTagNodeId(Tag).IsValid()
```

<a id="sym-521635"></a>

## UCustomizableObjectNode::FindNodeForInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 425 · function

```
bool UCustomizableObjectNode::FindNodeForInternalTag(const FString & Tag,UCustomizableObjectNode * & OutNode,UCustomizableObject * & OutObject)
```

AST · строки 425–460

```
427 Записывает в OutNode значение nullptr
428 Записывает в OutObject значение nullptr
430 Объявляет — FGuid NodeId = GetInternalTagNodeId(Tag);
431 Если (!NodeId.IsValid())
433   Возвращает false
437 Объявляет — UCustomizableObject* ThisNodeObject = GraphTraversal::GetObject(*this);
438 Объявляет — UCustomizableObject* RootObject = GraphTraversal::GetRootObject(ThisNodeObject);
440 Объявляет — TSet<UCustomizableObject*> AllCustomizableObject;
441 Вызывает GraphTraversal::GetAllObjectsInGraph(RootObject, AllCustomizableObject)
443 Перебор — for (UCustomizableObject* CustObject : AllCustomizableObject)
445   Если (CustObject)
447     Перебор — for (const TObjectPtr<UEdGraphNode>& CandidateNode : CustObject->GetPrivate()->GetSource()->Nodes)
449       Если (CandidateNode->NodeGuid == NodeId)
451         Записывает в OutNode значение Cast<UCustomizableObjectNode>(CandidateNode)
452         Записывает в OutObject значение CustObject
453         Возвращает true
459 Возвращает false
```

<a id="sym-521636"></a>

## UCustomizableObjectNode::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 463 · function

```
FString UCustomizableObjectNode::GetInternalTagDisplayName()
```

AST · строки 463–467

```
465 Вызывает ensure(false)
466 Возвращает FString()
```

<a id="sym-521637"></a>

## UCustomizableObjectNode::GetTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 470 · function

```
FString UCustomizableObjectNode::GetTagDisplayName(const FString & InTag)
```

AST · строки 470–481

```
472 Объявляет — UCustomizableObjectNode* InternalTagNode = nullptr;
473 Объявляет — UCustomizableObject* InternalTagObject = nullptr;
474 Объявляет — bool bIsInternal = FindNodeForInternalTag(InTag, InternalTagNode, InternalTagObject);
475 Если (bIsInternal && InternalTagNode)
477   Возвращает InternalTagNode->GetInternalTagDisplayName()
480 Возвращает InTag
```

<a id="sym-521638"></a>

## UCustomizableObjectNode::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 484 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNode::CreateRemapPinsDefault() const
```

Возвращает результат CreateRemapPinsByName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает CreateRemapPinsByName()
```

<a id="sym-521639"></a>

## UCustomizableObjectNode::CreateRemapPinsByName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 490 · function

```
UCustomizableObjectNodeRemapPinsByName * UCustomizableObjectNode::CreateRemapPinsByName() const
```

AST · строки 490–493

```
492 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByName>()
```

<a id="sym-521640"></a>

## UCustomizableObjectNode::RemapPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 496 · function

```
void UCustomizableObjectNode::RemapPin(UEdGraphPin & NewPin,const UEdGraphPin & OldPin)
```

AST · строки 496–503

```
498 Объявляет — FGuid PinId = NewPin.PinId;
500 Вызывает NewPin.CopyPersistentDataFromOldPin(OldPin)
501 Записывает в NewPin.PinId значение PinId
502 Записывает в NewPin.bHidden значение OldPin.bHidden
```

<a id="sym-521641"></a>

## UCustomizableObjectNode::CreateRemapPinsByPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 506 · function

```
UCustomizableObjectNodeRemapPinsByPosition * UCustomizableObjectNode::CreateRemapPinsByPosition() const
```

AST · строки 506–509

```
508 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByPosition>()
```

<a id="sym-521642"></a>

## UCustomizableObjectNode::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 512 · function

```
void UCustomizableObjectNode::RemapPins(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

AST · строки 512–520

```
514 Перебор — for (const TTuple<UEdGraphPin*, UEdGraphPin*>& Pair : PinsToRemap)
516   Вызывает RemapPin(*Pair.Value, *Pair.Key)
519 Вызывает RemapPinsDelegate.Broadcast(PinsToRemap)
```

<a id="sym-521643"></a>

## UCustomizableObjectNode::RemapPinsData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 523 · function

```
void UCustomizableObjectNode::RemapPinsData(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

AST · строки 523–533

```
525 Перебор — for (const TTuple<UEdGraphPin*, UEdGraphPin*>& Pair : PinsToRemap)
528   Если (const TObjectPtr<UCustomizableObjectNodePinData>* PinDataOldPin = PinsDataId.Find(Pair.Key->PinId))
530     Вызывает PinsDataId[Pair.Value->PinId]->Copy(**PinDataOldPin)
```

<a id="sym-521644"></a>

## UCustomizableObjectNode::AddPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 536 · function

```
void UCustomizableObjectNode::AddPinData(const UEdGraphPin & Pin,UCustomizableObjectNodePinData & PinData)
```

AST с фрагментами · строки 536–540

```
538 Вызывает check(PinData.GetOuter() != GetTransientPackage())
539 Вызывает PinsDataId.Add(Pin.PinId, &PinData)
```

<a id="sym-521645"></a>

## UCustomizableObjectNode::IsExperimental

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 543 · function

```
bool UCustomizableObjectNode::IsExperimental() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 543–546

```
545 Возвращает false
```

<a id="sym-521646"></a>

## UCustomizableObjectNode::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 549 · function

```
bool UCustomizableObjectNode::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–552

```
551 Возвращает false
```

<a id="sym-521647"></a>

## UCustomizableObjectNode::IsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 555 · function

```
bool UCustomizableObjectNode::IsLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–558

```
557 Возвращает true
```

<a id="sym-521648"></a>

## UCustomizableObjectNode::GetAllOrphanPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 561 · function

```
TArray<UEdGraphPin * > UCustomizableObjectNode::GetAllOrphanPins() const
```

AST · строки 561–574

```
563 Объявляет — TArray<UEdGraphPin*> OrphanPins;
565 Перебор — for (UEdGraphPin* Pin : Pins)
567   Если (Pin->bOrphanedPin)
569     Вызывает OrphanPins.Add(Pin)
573 Возвращает OrphanPins
```

<a id="sym-521649"></a>

## UCustomizableObjectNode::GetAllNonOrphanPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 577 · function

```
TArray<UEdGraphPin * > UCustomizableObjectNode::GetAllNonOrphanPins() const
```

AST · строки 577–591

```
579 Объявляет — TArray<UEdGraphPin*> NonOrphanPins;
580 Вызывает NonOrphanPins.Reserve(Pins.Num())
582 Перебор — for (UEdGraphPin* Pin : Pins)
584   Если (!Pin->bOrphanedPin)
586     Вызывает NonOrphanPins.Add(Pin)
590 Возвращает NonOrphanPins
```

<a id="sym-521650"></a>

## UCustomizableObjectNodePinData::UCustomizableObjectNodePinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 594 · function

```
UCustomizableObjectNodePinData::UCustomizableObjectNodePinData()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-521651"></a>

## UCustomizableObjectNodePinData::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 600 · function

```
bool UCustomizableObjectNodePinData::operator ==(const UCustomizableObjectNodePinData & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает Equals(Other)
```

<a id="sym-521652"></a>

## UCustomizableObjectNodePinData::operator !=

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 606 · function

```
bool UCustomizableObjectNodePinData::operator !=(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 606–609

```
608 Возвращает !operator==(Other)
```

<a id="sym-521653"></a>

## UCustomizableObjectNodePinData::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 612 · function

```
bool UCustomizableObjectNodePinData::Equals(const UCustomizableObjectNodePinData & Other) const
```

AST · строки 612–615

```
614 Возвращает GetClass() == Other.GetClass()
```

<a id="sym-521654"></a>

## UCustomizableObjectNode::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 618 · function

```
void UCustomizableObjectNode::Serialize(FArchive & Ar)
```

AST · строки 618–623

```
620 Вызывает Super::Serialize(Ar)
622 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
```

<a id="sym-521655"></a>

## UCustomizableObjectNode::PostLoad

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 626 · function

```
void UCustomizableObjectNode::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 626–630

```
629 Вызывает Super::PostLoad()
```

<a id="sym-521656"></a>

## UCustomizableObjectNode::SetPinHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 633 · function

```
void UCustomizableObjectNode::SetPinHidden(UEdGraphPin & InPin,bool bHidden)
```

AST · строки 633–641

```
635 Объявляет — const FText TransactionName = bHidden ? (LOCTEXT("HidePinTransaction", "Hide Pin")) : LOCTEXT("ShowPinTransaction", "Show Pin");
636 Объявляет — FScopedTransaction Transaction(TransactionName);
637 Вызывает Modify()
639 Вызывает InPin.SafeSetHidden(bHidden && CanPinBeHidden(InPin))
640 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-521657"></a>

## UCustomizableObjectNode::SetPinHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 644 · function

```
void UCustomizableObjectNode::SetPinHidden(const TArray<UEdGraphPin * > & InPins,bool bHidden)
```

AST · строки 644–656

```
646 Объявляет — const FText TransactionName = bHidden ? (LOCTEXT("HideAllPinsTransaction", "Hide All Pins")) : LOCTEXT("ShowAllPinsTransaction", "Show All Pins");
647 Объявляет — FScopedTransaction Transaction(TransactionName);
648 Вызывает Modify()
650 Перебор — for (UEdGraphPin* Pin : InPins)
652   Вызывает Pin->SafeSetHidden(bHidden && CanPinBeHidden(*Pin))
655 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-521658"></a>

## UCustomizableObjectNode::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 659 · function

```
bool UCustomizableObjectNode::CanPinBeHidden(const UEdGraphPin & Pin) const
```

AST · строки 659–662

```
661 Возвращает !Pin.LinkedTo.Num() && !Pin.bOrphanedPin && HasPinViewer()
```

<a id="sym-521659"></a>

## UCustomizableObjectNode::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 665 · function

```
bool UCustomizableObjectNode::CanRenamePin(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 665–668

```
667 Возвращает false
```

<a id="sym-521660"></a>

## UCustomizableObjectNode::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 671 · function

```
EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNode::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

AST · строки 671–674

```
673 Возвращает EEditablePinNameBoxVisibilityPolicy::HIDE_IF_LINKED
```

<a id="sym-521661"></a>

## UCustomizableObjectNode::ShouldPinViewerShowPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 677 · function

```
bool UCustomizableObjectNode::ShouldPinViewerShowPinEditableName(const UEdGraphPin & Pin) const
```

Возвращает результат CanRenamePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает CanRenamePin(Pin)
```

<a id="sym-521662"></a>

## UCustomizableObjectNode::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 683 · function

```
FText UCustomizableObjectNode::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 683–686

```
685 Возвращает {}
```

<a id="sym-521663"></a>

## UCustomizableObjectNode::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 689 · function

```
void UCustomizableObjectNode::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

AST · строки 689–692

```
690 Пустое тело функции.
```

<a id="sym-521664"></a>

## UCustomizableObjectNode::GetPinColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 695 · function

```
FLinearColor UCustomizableObjectNode::GetPinColor(const UEdGraphPin & Pin) const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами Pin.PinType.PinCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(Pin.PinType.PinCategory)
```

<a id="sym-521665"></a>

## UCustomizableObjectNode::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 701 · function

```
bool UCustomizableObjectNode::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 701–704

```
703 Возвращает false
```

<a id="sym-521666"></a>

## UCustomizableObjectNode::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 707 · function

```
EAddPinNodeButtonLocation UCustomizableObjectNode::GetAddPinButtonNodeSide() const
```

AST · строки 707–710

```
709 Возвращает EAddPinNodeButtonLocation::NONE
```

<a id="sym-521667"></a>

## UCustomizableObjectNode::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 713 · function

```
void UCustomizableObjectNode::AddPinFromUI()
```

AST · строки 713–717

```
716 Вызывает ensure(GetAddPinButtonNodeSide() != EAddPinNodeButtonLocation::NONE)
```

<a id="sym-521668"></a>

## UCustomizableObjectNode::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 720 · function

```
bool UCustomizableObjectNode::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 720–723

```
722 Возвращает false
```

<a id="sym-521669"></a>

## UCustomizableObjectNode::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 726 · function

```
TSharedPtr<IDetailsView> UCustomizableObjectNode::CustomizePinDetails(const UEdGraphPin & Pin) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 726–729

```
728 Возвращает nullptr
```

<a id="sym-521670"></a>

## UCustomizableObjectNode::GetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 732 · function

```
UEdGraphPin * UCustomizableObjectNode::GetPin(const UCustomizableObjectNodePinData & PinData)
```

AST · строки 732–743

```
734 Перебор — for (const TTuple<FGuid, TObjectPtr<UCustomizableObjectNodePinData>>& Pair : PinsDataId)
736   Если (Pair.Value == &PinData)
738     Возвращает FindPinById(Pair.Key)
742 Возвращает nullptr
```

<a id="sym-521671"></a>

## UCustomizableObjectNode::GetPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 746 · function

```
UCustomizableObjectNodePinData * UCustomizableObjectNode::GetPinData(const UEdGraphPin & Pin) const
```

AST · строки 746–756

```
748 Если (TObjectPtr<UCustomizableObjectNodePinData> const* Result = PinsDataId.Find(Pin.PinId))
750   Возвращает *Result
752 Иначе
754   Возвращает nullptr
```

<a id="sym-521672"></a>

## UCustomizableObjectNode::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 759 · function

```
bool UCustomizableObjectNode::IsNodeSupportedInMacros() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 759–762

```
761 Возвращает true
```

<a id="sym-521673"></a>

## UCustomizableObjectNode::IsInMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 765 · function

```
bool UCustomizableObjectNode::IsInMacro() const
```

AST · строки 765–773

```
767 Если (const UCustomizableObjectGraph* Graph = Cast<UCustomizableObjectGraph>(GetGraph()))
769   Возвращает Graph->IsMacro()
772 Возвращает false
```

<a id="sym-521674"></a>

## UCustomizableObjectNode::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 776 · function

```
TArray<FName> UCustomizableObjectNode::GetAllowedPinViewerCreationTypes() const
```

AST · строки 776–779

```
778 Возвращает UEdGraphSchema_CustomizableObject::SupportedMacroPinTypes
```

<a id="sym-521675"></a>

## UCustomizableObjectNode::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 782 · function

```
TArray<FName> UCustomizableObjectNode::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

AST · строки 782–785

```
784 Возвращает {}
```

<a id="sym-521676"></a>

## UCustomizableObjectNode::GetPinAllowedSubTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 787 · function

```
TArray<FName> UCustomizableObjectNode::GetPinAllowedSubTypes(const UEdGraphPin & Pin) const
```

AST · строки 787–790

```
789 Возвращает {}
```

<a id="sym-521677"></a>

## UCustomizableObjectNode::IsCompatibleWithGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNode.cpp, строка 793 · function

```
bool UCustomizableObjectNode::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 793–806

```
795 Если (const UCustomizableObjectGraph* CurrentGraph = Cast<UCustomizableObjectGraph>(TargetGraph))
797   Если (CurrentGraph->IsMacro())
799     Возвращает IsNodeSupportedInMacros()
802   Возвращает true
805 Возвращает false
```

<a id="sym-521678"></a>

## UCustomizableObjectNodeAnimationPose::UCustomizableObjectNodeAnimationPose

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 20 · function

```
UCustomizableObjectNodeAnimationPose::UCustomizableObjectNodeAnimationPose()
```

AST · строки 20–23

```
20 Инициализирует — : Super() , PoseAsset(nullptr)
22 Пустое тело функции.
```

<a id="sym-521679"></a>

## UCustomizableObjectNodeAnimationPose::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 26 · function

```
void UCustomizableObjectNodeAnimationPose::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 26–31

```
28 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Mesh)
29 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_PoseAsset)
30 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521680"></a>

## UCustomizableObjectNodeAnimationPose::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 33 · function

```
void UCustomizableObjectNodeAnimationPose::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 33–57

```
35 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
37 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
39   Если (UEdGraphPin* InputMesh = FindPin(TEXT("Input Mesh"), EGPD_Input))
41     Записывает в InputMesh->PinName значение TEXT("Mesh")
42     Записывает в InputMesh->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
45   Если (UEdGraphPin* OutputMesh = FindPin(TEXT("Table Pose"), EGPD_Input))
47     Записывает в OutputMesh->PinName значение TEXT("PoseAsset")
48     Записывает в OutputMesh->PinFriendlyName значение LOCTEXT("Pose_Pin_Category", "PoseAsset")
51   Если (UEdGraphPin* OutputMesh = FindPin(TEXT("Output Mesh"), EGPD_Output))
53     Записывает в OutputMesh->PinName значение TEXT("Mesh")
54     Записывает в OutputMesh->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
```

<a id="sym-521681"></a>

## UCustomizableObjectNodeAnimationPose::GetInputMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 60 · function

```
UEdGraphPin * UCustomizableObjectNodeAnimationPose::GetInputMeshPin() const
```

AST · строки 60–65

```
62 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Mesh);
63 Объявляет — UEdGraphPin* Pin = FindPin(PinName, EGPD_Input);
64 Возвращает Pin
```

<a id="sym-521682"></a>

## UCustomizableObjectNodeAnimationPose::GetTablePosePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 68 · function

```
UEdGraphPin * UCustomizableObjectNodeAnimationPose::GetTablePosePin() const
```

AST · строки 68–73

```
70 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_PoseAsset);
71 Объявляет — UEdGraphPin* Pin = FindPin(PinName, EGPD_Input);
72 Возвращает Pin
```

<a id="sym-521683"></a>

## UCustomizableObjectNodeAnimationPose::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 76 · function

```
FText UCustomizableObjectNodeAnimationPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 76–89

```
78 Если (PoseAsset)
80   Объявляет — FFormatNamedArguments Args;
81   Вызывает Args.Add(TEXT("SkeletalMeshName"), FText::FromString(PoseAsset->GetName()))
83   Возвращает FText::Format(LOCTEXT("AnimationPose_Title", "{SkeletalMeshName}\nAnimation Pose"), Args)
85 Иначе
87   Возвращает LOCTEXT("PoseMesh", "Mesh Pose")
```

<a id="sym-521684"></a>

## UCustomizableObjectNodeAnimationPose::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 92 · function

```
FLinearColor UCustomizableObjectNodeAnimationPose::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Mesh)
```

<a id="sym-521685"></a>

## UCustomizableObjectNodeAnimationPose::StaticRetrievePoseInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.cpp, строка 98 · function

```
void UCustomizableObjectNodeAnimationPose::StaticRetrievePoseInformation(UPoseAsset * PoseAsset,USkeletalMesh * RefSkeletalMesh,TArray<FName> & OutArrayBoneName,TArray<FTransform> & OutArrayTransform)
```

AST · строки 98–188

```
100 Если (PoseAsset && RefSkeletalMesh)
103   Объявляет — FMemMark Mark(FMemStack::Get());
105   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = NewObject<UDebugSkelMeshComponent>();
106   Вызывает SkeletalMeshComponent->SetSkeletalMesh(RefSkeletalMesh)
107   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationBlueprint)
108   Вызывает SkeletalMeshComponent->AllocateTransformData()
109   Вызывает SkeletalMeshComponent->SetAnimation(PoseAsset)
110   Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
111   Вызывает SkeletalMeshComponent->InitAnim(false)
114   Объявляет — USkeleton* PoseSkeleton = PoseAsset->GetSkeleton();
115   Объявляет — const FReferenceSkeleton& PoseRefSkeleton = PoseSkeleton->GetReferenceSkeleton();
118   Объявляет — TArray<FBoneIndexType> RequiredBones;
119   Вызывает RequiredBones.SetNumUninitialized(PoseRefSkeleton.GetRawBoneNum())
121   Цикл — for (uint16 BoneIndex = 0; BoneIndex < PoseRefSkeleton.GetRawBoneNum(); ++BoneIndex)
123     Записывает в RequiredBones[BoneIndex] значение BoneIndex
126   Объявляет — FBoneContainer BoneContainer;
127   Вызывает BoneContainer.InitializeTo(RequiredBones, SkeletalMeshComponent->GetCurveFilterSettings(), *PoseSkeleton)
130   Объявляет — FCompactPose OutPose;
131   Вызывает OutPose.SetBoneContainer(&BoneContainer)
133   Объявляет — FBlendedCurve OutCurve;
134   Объявляет — UE::Anim::FStackAttributeContainer OutAttributes;
135   Объявляет — FAnimationPoseData OutAnimData(OutPose, OutCurve, OutAttributes);
136   Вызывает PoseAsset->GetBaseAnimationPose(OutAnimData)
137   Записывает в OutPose значение OutAnimData.GetPose()
138   Записывает в OutCurve значение OutAnimData.GetCurve()
140   Вызывает OutCurve.CopyFrom(SkeletalMeshComponent->GetAnimCurves())
143   Объявляет — FAnimExtractContext ExtractionContext;
144   Записывает в ExtractionContext.bExtractRootMotion значение false
145   Записывает в ExtractionContext.CurrentTime значение 0.0f
147   Объявляет — const TArray<FName>& PoseNames = PoseAsset->GetPoseFNames();
148   Вызывает ExtractionContext.PoseCurves.Add(FPoseCurve(0, PoseNames[0], 1.0f))
149   Объявляет — FAnimationPoseData SecondOutAnimData(OutPose, OutCurve, OutAttributes);
150   Вызывает PoseAsset->GetAnimationPose(SecondOutAnimData, ExtractionContext)
151   Записывает в OutPose значение OutAnimData.GetPose()
152   Записывает в OutCurve значение OutAnimData.GetCurve()
154   Объявляет — const TArray<FTransform, FAnimStackAllocator>& ArrayPoseBoneTransform = OutPose.GetBones();
157   Объявляет — const FReferenceSkeleton& RefSkeleton = RefSkeletalMesh->GetRefSkeleton();
158   Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
160     Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
162     Объявляет — FTransform CumulativePoseTransform;
164     Объявляет — int32 ParentIndex = BoneIndex;
165     Цикл с условием — while (ParentIndex >= 0)
167       Объявляет — FName ParentName = RefSkeleton.GetBoneName(ParentIndex);
168       Если (int32 PoseBoneIndex = PoseRefSkeleton.FindBoneIndex(ParentName); PoseBoneIndex >= 0)
170         Обновляет CumulativePoseTransform операцией *= с ArrayPoseBoneTransform[PoseBoneIndex]
172       Иначе
175         Обновляет CumulativePoseTransform операцией *= с RefSkeleton.GetRefBonePose()[ParentIndex]
178       Записывает в ParentIndex значение RefSkeleton.GetParentIndex(ParentIndex)
181     Объявляет — const FTransform BoneToComponentTransform = SkeletalMeshComponent->GetEditableComponentSpaceTransforms()[BoneIndex];
182     Объявляет — FTransform TransformToAdd = BoneToComponentTransform.Inverse() * CumulativePoseTransform;
184     Вызывает OutArrayBoneName.Add(BoneName)
185     Вызывает OutArrayTransform.Add(TransformToAdd)
```

<a id="sym-521686"></a>

## UCustomizableObjectNodeAnimationPose::UCustomizableObjectNodeAnimationPose

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 27 · prototype

```
UE_API UCustomizableObjectNodeAnimationPose::UCustomizableObjectNodeAnimationPose()
```

[Разбор связанной реализации](symbols-0522.md#sym-521678)

<a id="sym-521687"></a>

## UCustomizableObjectNodeAnimationPose::GetInputMeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 37 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeAnimationPose::GetInputMeshPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521681)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521688"></a>

## UCustomizableObjectNodeAnimationPose::GetTablePosePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 38 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeAnimationPose::GetTablePosePin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521682)

<a id="sym-521689"></a>

## UCustomizableObjectNodeAnimationPose::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 39 · prototype

```
UE_API FText UCustomizableObjectNodeAnimationPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521683)

<a id="sym-521690"></a>

## UCustomizableObjectNodeAnimationPose::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 40 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeAnimationPose::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521684)

<a id="sym-521691"></a>

## UCustomizableObjectNodeAnimationPose::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 44 · prototype

```
UE_API void UCustomizableObjectNodeAnimationPose::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521679)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521692"></a>

## UCustomizableObjectNodeAnimationPose::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 45 · prototype

```
UE_API void UCustomizableObjectNodeAnimationPose::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521680)

<a id="sym-521693"></a>

## UCustomizableObjectNodeAnimationPose::StaticRetrievePoseInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeAnimationPose.h, строка 48 · prototype

```
UE_API void UCustomizableObjectNodeAnimationPose::StaticRetrievePoseInformation(UPoseAsset * PoseAsset,class USkeletalMesh * RefSkeletalMesh,TArray<FName> & OutArrayBoneName,TArray<FTransform> & OutArrayTransform)
```

[Разбор связанной реализации](symbols-0522.md#sym-521685)

Комментарий исходника

```
Retrieve the pose information from the PoseAsset
```

<a id="sym-521694"></a>

## UCustomizableObjectNodeColorArithmeticOp::UCustomizableObjectNodeColorArithmeticOp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 15 · function

```
UCustomizableObjectNodeColorArithmeticOp::UCustomizableObjectNodeColorArithmeticOp()
```

AST · строки 15–19

```
16 Инициализирует — : Super()
18 Записывает в Operation значение EColorArithmeticOperation::E_Add
```

<a id="sym-521695"></a>

## UCustomizableObjectNodeColorArithmeticOp::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 22 · function

```
void UCustomizableObjectNodeColorArithmeticOp::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 22–30

```
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-521696"></a>

## UCustomizableObjectNodeColorArithmeticOp::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 33 · function

```
void UCustomizableObjectNodeColorArithmeticOp::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 33–38

```
35 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("A"), LOCTEXT("A", "A"))
36 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("B"), LOCTEXT("B", "B"))
37 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("Result"), LOCTEXT("Result", "Result"))
```

<a id="sym-521697"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 41 · function

```
FText UCustomizableObjectNodeColorArithmeticOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 41–57

```
43 Если (TitleType == ENodeTitleType::ListView)
45   Возвращает LOCTEXT("Color_Arithmetic_Operation", "Color Arithmetic Operation")
48 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/CustomizableObjectEditor.EColorArithmeticOperation"), EFindObjectFlags::ExactClass);
50 Если (!EnumPtr)
52   Возвращает FText::FromString(FString("Color Operation"))
55 Объявляет — const int32 index = EnumPtr->GetIndexByValue((int32)Operation);
56 Возвращает EnumPtr->GetDisplayNameTextByIndex(index)
```

<a id="sym-521698"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 60 · function

```
FLinearColor UCustomizableObjectNodeColorArithmeticOp::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-521699"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.cpp, строка 66 · function

```
FText UCustomizableObjectNodeColorArithmeticOp::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Color_Arithmetic_Tooltip", "Perform an arithmetic operation between two colors on a per-component basis.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("Color_Arithmetic_Tooltip", "Perform an arithmetic operation between two colors on a per-component basis.")
```

<a id="sym-521700"></a>

## UCustomizableObjectNodeColorArithmeticOp::UCustomizableObjectNodeColorArithmeticOp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 34 · prototype

```
UE_API UCustomizableObjectNodeColorArithmeticOp::UCustomizableObjectNodeColorArithmeticOp()
```

[Разбор связанной реализации](symbols-0522.md#sym-521694)

<a id="sym-521701"></a>

## UCustomizableObjectNodeColorArithmeticOp::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 37 · prototype

```
UE_API void UCustomizableObjectNodeColorArithmeticOp::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521695)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521702"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 40 · prototype

```
UE_API FText UCustomizableObjectNodeColorArithmeticOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521697)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521703"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 41 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeColorArithmeticOp::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521698)

<a id="sym-521704"></a>

## UCustomizableObjectNodeColorArithmeticOp::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 42 · prototype

```
UE_API FText UCustomizableObjectNodeColorArithmeticOp::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521699)

<a id="sym-521705"></a>

## UCustomizableObjectNodeColorArithmeticOp::ShouldOverridePinNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 43 · function

```
bool UCustomizableObjectNodeColorArithmeticOp::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-521706"></a>

## UCustomizableObjectNodeColorArithmeticOp::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 46 · prototype

```
UE_API void UCustomizableObjectNodeColorArithmeticOp::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521696)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521707"></a>

## UCustomizableObjectNodeColorArithmeticOp::XPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 49 · function

```
UEdGraphPin * UCustomizableObjectNodeColorArithmeticOp::XPin() const
```

AST · строки 49–52

```
51 Возвращает FindPin(TEXT("A"))
```

<a id="sym-521708"></a>

## UCustomizableObjectNodeColorArithmeticOp::YPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 55 · function

```
UEdGraphPin * UCustomizableObjectNodeColorArithmeticOp::YPin() const
```

AST · строки 55–58

```
57 Возвращает FindPin(TEXT("B"))
```

<a id="sym-521709"></a>

## UCustomizableObjectNodeColorArithmeticOp::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorArithmeticOp.h, строка 64 · function

```
bool UCustomizableObjectNodeColorArithmeticOp::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-521710"></a>

## UCustomizableObjectNodeColorConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 24 · function

```
void UCustomizableObjectNodeColorConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

Передаёт управление CustomCreatePin с аргументами EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-521711"></a>

## UCustomizableObjectNodeColorConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 30 · function

```
FText UCustomizableObjectNodeColorConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Color_Constant", "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("Color_Constant", "Color")
```

<a id="sym-521712"></a>

## UCustomizableObjectNodeColorConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 36 · function

```
FLinearColor UCustomizableObjectNodeColorConstant::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-521713"></a>

## UCustomizableObjectNodeColorConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 42 · function

```
FText UCustomizableObjectNodeColorConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Color_Constant_Tooltip", "Define a constant color value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("Color_Constant_Tooltip", "Define a constant color value.")
```

<a id="sym-521714"></a>

## UCustomizableObjectNodeColorConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 48 · function

```
void UCustomizableObjectNodeColorConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 48–60

```
50 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
52 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
54   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
56     Записывает в Pin->PinName значение TEXT("Color")
57     Записывает в Pin->PinFriendlyName значение LOCTEXT("Color_Pin_Category", "Color")
57     Операция — ;
```

<a id="sym-521715"></a>

## UCustomizableObjectNodeColorConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 63 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeColorConstant::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeColorConstant, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает SNew(SGraphNodeColorConstant, this)
```

<a id="sym-521716"></a>

## SGraphNodeColorConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 71 · function

```
void SGraphNodeColorConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 71–78

```
73 Записывает в NodeColorConstant значение Cast< UCustomizableObjectNodeColorConstant >(InGraphNode)
75 Записывает в WidgetStyle значение FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")
77 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-521717"></a>

## SGraphNodeColorConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 81 · function

```
void SGraphNodeColorConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 81–105

```
84 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeColorConstant::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-521718"></a>

## SGraphNodeColorConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 108 · function

```
void SGraphNodeColorConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 108–112

```
110 Записывает в NodeColorConstant->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
111 Вызывает UpdateGraphNode()
```

<a id="sym-521719"></a>

## SGraphNodeColorConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 115 · function

```
ECheckBoxState SGraphNodeColorConstant::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeColorConstant->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 115–118

```
117 Возвращает NodeColorConstant->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-521720"></a>

## SGraphNodeColorConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 121 · function

```
const FSlateBrush * SGraphNodeColorConstant::GetExpressionPreviewArrow() const
```

AST · строки 121–124

```
123 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeColorConstant->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-521721"></a>

## SGraphNodeColorConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 127 · function

```
void SGraphNodeColorConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 127–277

```
129 Операция — LeftNodeBox->AddSlot() [ SNew(SVerticalBox) .Visibility(NodeColorConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f,0.0f,0.0f,5.0f) [ SNew(SColorBlock) .Color_Lambda([&]() { return NodeColorConstant->Value; }) .ShowBackgroundForAlpha(true) //.IgnoreAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(50.0f,50.0f)) .OnMouseButtonDown(this, &SGraphNodeColorConstant::OnColorPreviewClicked) ] ]
148 Операция — MainBox->AddSlot() [ SAssignNew(ColorEditor,SVerticalBox) .Visibility(EVisibility::Collapsed) +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.0f, 10.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(NodeColorConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("RedText", "R:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .MinDesiredWidth(100.0f) .Value_Lambda([this]() {return NodeColorConstant->Value.R; }) .OnValueChanged(this, &SGraphNodeColorConstant::OnSpinBoxValueChanged,ColorChannel::RED) .OnValueCommitted(this, &SGraphNodeColorConstant::OnSpinBoxValueCommitted, ColorChannel::RED) .Style(&WidgetStyle) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 10.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(NodeColorConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("GreenText", "G:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .MinDesiredWidth(100.0f) .Value_Lambda([this]() {return NodeColorConstant->Value.G; }) .OnValueChanged(this, &SGraphNodeColorConstant::OnSpinBoxValueChanged, ColorChannel::GREEN) .OnValueCommitted(this, &SGraphNodeColorConstant::OnSpinBoxValueCommitted, ColorChannel::GREEN) .Style(&WidgetStyle) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 10.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(NodeColorConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("BlueText", "B:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .MinDesiredWidth(100.0f) .Value_Lambda([this]() {return NodeColorConstant->Value.B; }) .OnValueChanged(this, &SGraphNodeColorConstant::OnSpinBoxValueChanged, ColorChannel::BLUE) .OnValueCommitted(this, &SGraphNodeColorConstant::OnSpinBoxValueCommitted, ColorChannel::BLUE) .Style(&WidgetStyle) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 10.0f, 10.0f) [ SNew(SHorizontalBox) .Visibility(NodeColorConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("AlphaText", "A:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .MinDesiredWidth(100.0f) .Value_Lambda([this]() {return NodeColorConstant->Value.A; }) .OnValueChanged(this, &SGraphNodeColorConstant::OnSpinBoxValueChanged, ColorChannel::ALPHA) .OnValueCommitted(this, &SGraphNodeColorConstant::OnSpinBoxValueCommitted, ColorChannel::ALPHA) .Style(&WidgetStyle) .MinValue(0.0f) .MaxValue(1.0f) .Delta(0.01f) ] ] ]
```

<a id="sym-521722"></a>

## SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 139 · function

```
SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310102()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [&]
139 Возвращает NodeColorConstant->Value
```

<a id="sym-521723"></a>

## SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 174 · function

```
SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310202()
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Возвращает NodeColorConstant->Value.R
```

<a id="sym-521724"></a>

## SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 205 · function

```
SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310302()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает NodeColorConstant->Value.G
```

<a id="sym-521725"></a>

## SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 236 · function

```
SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310402()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает NodeColorConstant->Value.B
```

<a id="sym-521726"></a>

## SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 267 · function

```
SGraphNodeColorConstant::CreateBelowPinControls::__anon49bf4c310502()
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [this]
267 Возвращает NodeColorConstant->Value.A
```

<a id="sym-521727"></a>

## SGraphNodeColorConstant::OnSpinBoxValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 280 · function

```
void SGraphNodeColorConstant::OnSpinBoxValueChanged(float Value,ColorChannel channel)
```

AST · строки 280–301

```
282 Выбор ветви — switch (channel)
284   Ветка ColorChannel::RED
285     Записывает в NodeColorConstant->Value.R значение Value
286     Выходит из ближайшего цикла или switch — break;
287   Ветка ColorChannel::GREEN
288     Записывает в NodeColorConstant->Value.G значение Value
289     Выходит из ближайшего цикла или switch — break;
290   Ветка ColorChannel::BLUE
291     Записывает в NodeColorConstant->Value.B значение Value
292     Выходит из ближайшего цикла или switch — break;
293   Ветка ColorChannel::ALPHA
294     Записывает в NodeColorConstant->Value.A значение Value
295     Выходит из ближайшего цикла или switch — break;
296   Ветка default
297     Выходит из ближайшего цикла или switch — break;
300 Вызывает NodeColorConstant->GetCustomizableObjectGraph()->GetOuter()->MarkPackageDirty()
```

<a id="sym-521728"></a>

## SGraphNodeColorConstant::OnSpinBoxValueCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 304 · function

```
void SGraphNodeColorConstant::OnSpinBoxValueCommitted(float Value,ETextCommit::Type,ColorChannel channel)
```

AST · строки 304–325

```
306 Выбор ветви — switch (channel)
308   Ветка ColorChannel::RED
309     Записывает в NodeColorConstant->Value.R значение Value
310     Выходит из ближайшего цикла или switch — break;
311   Ветка ColorChannel::GREEN
312     Записывает в NodeColorConstant->Value.G значение Value
313     Выходит из ближайшего цикла или switch — break;
314   Ветка ColorChannel::BLUE
315     Записывает в NodeColorConstant->Value.B значение Value
316     Выходит из ближайшего цикла или switch — break;
317   Ветка ColorChannel::ALPHA
318     Записывает в NodeColorConstant->Value.A значение Value
319     Выходит из ближайшего цикла или switch — break;
320   Ветка default
321     Выходит из ближайшего цикла или switch — break;
324 Вызывает NodeColorConstant->GetCustomizableObjectGraph()->GetOuter()->MarkPackageDirty()
```

<a id="sym-521729"></a>

## SGraphNodeColorConstant::OnColorPreviewClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.cpp, строка 328 · function

```
FReply SGraphNodeColorConstant::OnColorPreviewClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 328–343

```
330 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
332   Если (ColorEditor->GetVisibility() == EVisibility::Collapsed)
334     Вызывает ColorEditor->SetVisibility(EVisibility::Visible)
336   Иначе
338     Вызывает ColorEditor->SetVisibility(EVisibility::Collapsed)
342 Возвращает FReply::Handled()
```

<a id="sym-521730"></a>

## SGraphNodeColorConstant::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 38 · function

```
SGraphNodeColorConstant::SLATE_BEGIN_ARGS(SGraphNodeColorConstant)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-521731"></a>

## SGraphNodeColorConstant::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 39 · prototype

```
SGraphNodeColorConstant::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-521732"></a>

## SGraphNodeColorConstant::SGraphNodeColorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 41 · function

```
SGraphNodeColorConstant::SGraphNodeColorConstant()
```

AST · строки 41–41

```
41 Инициализирует — : SCustomizableObjectNode()
41 Пустое тело функции.
```

<a id="sym-521733"></a>

## SGraphNodeColorConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 44 · prototype

```
void SGraphNodeColorConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521716)

Комментарий исходника

```
Builds the SGraphNodeFloatConstant when needed
```

<a id="sym-521734"></a>

## SGraphNodeColorConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 47 · prototype

```
void SGraphNodeColorConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0522.md#sym-521717)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-521735"></a>

## SGraphNodeColorConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 48 · prototype

```
void SGraphNodeColorConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0522.md#sym-521721)

<a id="sym-521736"></a>

## SGraphNodeColorConstant::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 49 · function

```
bool SGraphNodeColorConstant::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-521737"></a>

## SGraphNodeColorConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 52 · prototype

```
void SGraphNodeColorConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0522.md#sym-521718)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-521738"></a>

## SGraphNodeColorConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 53 · prototype

```
ECheckBoxState SGraphNodeColorConstant::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521719)

<a id="sym-521739"></a>

## SGraphNodeColorConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 54 · prototype

```
const FSlateBrush * SGraphNodeColorConstant::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521720)

<a id="sym-521740"></a>

## SGraphNodeColorConstant::OnSpinBoxValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 59 · prototype

```
void SGraphNodeColorConstant::OnSpinBoxValueChanged(float Value,ColorChannel channel)
```

[Разбор связанной реализации](symbols-0522.md#sym-521727)

Комментарий исходника

```
Callback for the OnValueChanged of the SpinBox
```

<a id="sym-521741"></a>

## SGraphNodeColorConstant::OnSpinBoxValueCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 62 · prototype

```
void SGraphNodeColorConstant::OnSpinBoxValueCommitted(float Value,ETextCommit::Type,ColorChannel channel)
```

[Разбор связанной реализации](symbols-0522.md#sym-521728)

Комментарий исходника

```
Callback for the OnValueCommited of the SpinBox
```

<a id="sym-521742"></a>

## SGraphNodeColorConstant::OnColorPreviewClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 65 · prototype

```
FReply SGraphNodeColorConstant::OnColorPreviewClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521729)

Комментарий исходника

```
Callback for the OnClicked of the ColorBox
```

<a id="sym-521743"></a>

## UCustomizableObjectNodeColorConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 86 · prototype

```
UE_API FText UCustomizableObjectNodeColorConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521711)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521744"></a>

## UCustomizableObjectNodeColorConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 87 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeColorConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521712)

<a id="sym-521745"></a>

## UCustomizableObjectNodeColorConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 88 · prototype

```
UE_API FText UCustomizableObjectNodeColorConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521713)

<a id="sym-521746"></a>

## UCustomizableObjectNodeColorConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 92 · prototype

```
UE_API void UCustomizableObjectNodeColorConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521710)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521747"></a>

## UCustomizableObjectNodeColorConstant::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 93 · function

```
bool UCustomizableObjectNodeColorConstant::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-521748"></a>

## UCustomizableObjectNodeColorConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 94 · prototype

```
UE_API void UCustomizableObjectNodeColorConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521714)

<a id="sym-521749"></a>

## UCustomizableObjectNodeColorConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorConstant.h, строка 97 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeColorConstant::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0522.md#sym-521715)

Комментарий исходника

```
Creates the SGraph Node widget for the Color Editor
```

<a id="sym-521750"></a>

## UCustomizableObjectNodeColorFromFloats::UCustomizableObjectNodeColorFromFloats

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 15 · function

```
UCustomizableObjectNodeColorFromFloats::UCustomizableObjectNodeColorFromFloats()
```

AST · строки 15–19

```
16 Инициализирует — : Super()
17 Пустое тело функции.
```

<a id="sym-521751"></a>

## UCustomizableObjectNodeColorFromFloats::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 22 · function

```
void UCustomizableObjectNodeColorFromFloats::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-521752"></a>

## UCustomizableObjectNodeColorFromFloats::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 28 · function

```
void UCustomizableObjectNodeColorFromFloats::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 28–35

```
30 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("R"), LOCTEXT("R", "R"))
31 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("G"), LOCTEXT("G", "G"))
32 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("B"), LOCTEXT("B", "B"))
33 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("A"), LOCTEXT("A", "A"))
34 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("Color"), LOCTEXT("Color", "Color"))
```

<a id="sym-521753"></a>

## UCustomizableObjectNodeColorFromFloats::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 38 · function

```
FText UCustomizableObjectNodeColorFromFloats::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Color_From_Floats", "Color From Floats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("Color_From_Floats", "Color From Floats")
```

<a id="sym-521754"></a>

## UCustomizableObjectNodeColorFromFloats::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 44 · function

```
FLinearColor UCustomizableObjectNodeColorFromFloats::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-521755"></a>

## UCustomizableObjectNodeColorFromFloats::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.cpp, строка 50 · function

```
FText UCustomizableObjectNodeColorFromFloats::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Color_From_Floats_Tooltip", "Defines a color from its four RGBA components.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("Color_From_Floats_Tooltip", "Defines a color from its four RGBA components.")
```

<a id="sym-521756"></a>

## UCustomizableObjectNodeColorFromFloats::UCustomizableObjectNodeColorFromFloats

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 25 · prototype

```
UE_API UCustomizableObjectNodeColorFromFloats::UCustomizableObjectNodeColorFromFloats()
```

[Разбор связанной реализации](symbols-0522.md#sym-521750)

<a id="sym-521757"></a>

## UCustomizableObjectNodeColorFromFloats::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 28 · prototype

```
UE_API void UCustomizableObjectNodeColorFromFloats::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521751)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521758"></a>

## UCustomizableObjectNodeColorFromFloats::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 31 · prototype

```
UE_API FText UCustomizableObjectNodeColorFromFloats::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521753)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521759"></a>

## UCustomizableObjectNodeColorFromFloats::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 32 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeColorFromFloats::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521754)

<a id="sym-521760"></a>

## UCustomizableObjectNodeColorFromFloats::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 33 · prototype

```
UE_API FText UCustomizableObjectNodeColorFromFloats::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521755)

<a id="sym-521761"></a>

## UCustomizableObjectNodeColorFromFloats::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 36 · prototype

```
UE_API void UCustomizableObjectNodeColorFromFloats::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521752)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521762"></a>

## UCustomizableObjectNodeColorFromFloats::RPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 38 · function

```
UEdGraphPin * UCustomizableObjectNodeColorFromFloats::RPin() const
```

AST · строки 38–41

```
40 Возвращает FindPin(TEXT("R"))
```

<a id="sym-521763"></a>

## UCustomizableObjectNodeColorFromFloats::GPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 43 · function

```
UEdGraphPin * UCustomizableObjectNodeColorFromFloats::GPin() const
```

AST · строки 43–46

```
45 Возвращает FindPin(TEXT("G"))
```

<a id="sym-521764"></a>

## UCustomizableObjectNodeColorFromFloats::BPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 48 · function

```
UEdGraphPin * UCustomizableObjectNodeColorFromFloats::BPin() const
```

AST · строки 48–51

```
50 Возвращает FindPin(TEXT("B"))
```

<a id="sym-521765"></a>

## UCustomizableObjectNodeColorFromFloats::APin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 53 · function

```
UEdGraphPin * UCustomizableObjectNodeColorFromFloats::APin() const
```

AST · строки 53–56

```
55 Возвращает FindPin(TEXT("A"))
```

<a id="sym-521766"></a>

## UCustomizableObjectNodeColorFromFloats::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorFromFloats.h, строка 59 · function

```
bool UCustomizableObjectNodeColorFromFloats::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-521767"></a>

## UCustomizableObjectNodeColorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorParameter.cpp, строка 16 · function

```
void UCustomizableObjectNodeColorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 16–28

```
18 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
20 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
22   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
24     Записывает в Pin->PinName значение TEXT("Color")
25     Записывает в Pin->PinFriendlyName значение LOCTEXT("Color_Pin_Category", "Color")
25     Операция — ;
```

<a id="sym-521768"></a>

## UCustomizableObjectNodeColorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorParameter.cpp, строка 31 · function

```
FName UCustomizableObjectNodeColorParameter::GetCategory() const
```

AST · строки 31–34

```
33 Возвращает UEdGraphSchema_CustomizableObject::PC_Color
```

<a id="sym-521769"></a>

## UCustomizableObjectNodeColorParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorParameter.h, строка 27 · prototype

```
UE_API void UCustomizableObjectNodeColorParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521767)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521770"></a>

## UCustomizableObjectNodeColorParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorParameter.h, строка 30 · prototype

```
UE_API FName UCustomizableObjectNodeColorParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521768)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-521771"></a>

## UCustomizableObjectNodeColorSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorSwitch.cpp, строка 11 · function

```
void UCustomizableObjectNodeColorSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 11–16

```
13 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Color
15 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-521772"></a>

## UCustomizableObjectNodeColorSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorSwitch.h, строка 20 · prototype

```
void UCustomizableObjectNodeColorSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521771)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-521773"></a>

## UCustomizableObjectNodeColorToSRGB::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 14 · function

```
void UCustomizableObjectNodeColorToSRGB::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 14–18

```
16 Записывает в InputPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("Linear"), LOCTEXT("Linear", "Linear"))
17 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color, TEXT("sRGB"), LOCTEXT("sRGB", "sRGB"))
```

<a id="sym-521774"></a>

## UCustomizableObjectNodeColorToSRGB::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 21 · function

```
FText UCustomizableObjectNodeColorToSRGB::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "LinearColor_To_sRGB", "Color Linear To sRGB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("LinearColor_To_sRGB", "Color Linear To sRGB")
```

<a id="sym-521775"></a>

## UCustomizableObjectNodeColorToSRGB::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 27 · function

```
FLinearColor UCustomizableObjectNodeColorToSRGB::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-521776"></a>

## UCustomizableObjectNodeColorToSRGB::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 33 · function

```
FText UCustomizableObjectNodeColorToSRGB::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Color_TO_SRGB_Tooltip", "Converts a linear color to sRGB.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("Color_TO_SRGB_Tooltip", "Converts a linear color to sRGB.")
```

<a id="sym-521777"></a>

## UCustomizableObjectNodeColorToSRGB::GetInputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 39 · function

```
UEdGraphPin * UCustomizableObjectNodeColorToSRGB::GetInputPin() const
```

Возвращает результат InputPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InputPin.Get()
```

<a id="sym-521778"></a>

## UCustomizableObjectNodeColorToSRGB::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.cpp, строка 45 · function

```
UEdGraphPin * UCustomizableObjectNodeColorToSRGB::GetOutputPin() const
```

Возвращает результат OutputPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает OutputPin.Get()
```

<a id="sym-521779"></a>

## UCustomizableObjectNodeColorToSRGB::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeColorToSRGB::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521774)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521780"></a>

## UCustomizableObjectNodeColorToSRGB::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 24 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeColorToSRGB::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521775)

<a id="sym-521781"></a>

## UCustomizableObjectNodeColorToSRGB::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeColorToSRGB::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521776)

<a id="sym-521782"></a>

## UCustomizableObjectNodeColorToSRGB::ShouldOverridePinNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 26 · function

```
bool UCustomizableObjectNodeColorToSRGB::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-521783"></a>

## UCustomizableObjectNodeColorToSRGB::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeColorToSRGB::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521773)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521784"></a>

## UCustomizableObjectNodeColorToSRGB::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 31 · function

```
bool UCustomizableObjectNodeColorToSRGB::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-521785"></a>

## UCustomizableObjectNodeColorToSRGB::GetInputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 34 · prototype

```
UEdGraphPin * UCustomizableObjectNodeColorToSRGB::GetInputPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521777)

Комментарий исходника

```
Own interface
```

<a id="sym-521786"></a>

## UCustomizableObjectNodeColorToSRGB::GetOutputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorToSRGB.h, строка 35 · prototype

```
UEdGraphPin * UCustomizableObjectNodeColorToSRGB::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521778)

<a id="sym-521787"></a>

## UCustomizableObjectNodeColorVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorVariation.cpp, строка 12 · function

```
void UCustomizableObjectNodeColorVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 12–26

```
14 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
16 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeVariationSerializationIssue)
18   Перебор — for (const FCustomizableObjectColorVariation& OldVariation : Variations_DEPRECATED)
20     Объявляет — FCustomizableObjectVariation Variation;
21     Записывает в Variation.Tag значение OldVariation.Tag
23     Вызывает VariationsData.Add(Variation)
```

<a id="sym-521788"></a>

## UCustomizableObjectNodeColorVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorVariation.cpp, строка 29 · function

```
FName UCustomizableObjectNodeColorVariation::GetCategory() const
```

AST · строки 29–32

```
31 Возвращает UEdGraphSchema_CustomizableObject::PC_Color
```

<a id="sym-521789"></a>

## UCustomizableObjectNodeColorVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorVariation.h, строка 25 · prototype

```
UE_API void UCustomizableObjectNodeColorVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521787)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521790"></a>

## UCustomizableObjectNodeColorVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeColorVariation.h, строка 28 · prototype

```
UE_API FName UCustomizableObjectNodeColorVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521788)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-521791"></a>

## UCustomizableObjectNodeComponent::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 16 · function

```
void UCustomizableObjectNodeComponent::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 16–20

```
18 Записывает в OutputPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
19 Записывает в ComponentNamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-521792"></a>

## UCustomizableObjectNodeComponent::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 23 · function

```
FLinearColor UCustomizableObjectNodeComponent::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Component)
```

<a id="sym-521793"></a>

## UCustomizableObjectNodeComponent::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 29 · function

```
bool UCustomizableObjectNodeComponent::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-521794"></a>

## UCustomizableObjectNodeComponent::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 35 · function

```
void UCustomizableObjectNodeComponent::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 35–46

```
37 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
39 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
41   Если (!ComponentNamePin.Get())
43     Записывает в ComponentNamePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
```

<a id="sym-521795"></a>

## UCustomizableObjectNodeComponent::ShouldPinViewerShowPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 49 · function

```
bool UCustomizableObjectNodeComponent::ShouldPinViewerShowPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 49–59

```
52 Объявляет — const UEdGraphPin* ComponentPin = GetComponentNamePin();
53 Если (ComponentPin && ComponentPin->PinId == Pin.PinId)
55   Возвращает ComponentPin->LinkedTo.IsEmpty() && Super::ShouldPinViewerShowPinEditableName(Pin)
58 Возвращает Super::ShouldPinViewerShowPinEditableName(Pin)
```

<a id="sym-521796"></a>

## UCustomizableObjectNodeComponent::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 62 · function

```
bool UCustomizableObjectNodeComponent::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 62–65

```
64 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-521797"></a>

## UCustomizableObjectNodeComponent::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 68 · function

```
FText UCustomizableObjectNodeComponent::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 68–77

```
70 Объявляет — const UEdGraphPin* ComponentPin = GetComponentNamePin();
71 Если (ComponentPin && ComponentPin->PinId == Pin.PinId)
73   Возвращает FText::FromName(GetComponentName())
76 Возвращает FText::GetEmpty()
```

<a id="sym-521798"></a>

## UCustomizableObjectNodeComponent::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 80 · function

```
void UCustomizableObjectNodeComponent::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 80–95

```
82 Объявляет — const UEdGraphPin* ComponentPin = GetComponentNamePin();
83 Если (ComponentPin && ComponentPin->PinId == Pin.PinId)
85   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeComponent_SetComponentPinEditableNameTransaction", "Change ComponentName PinName"));
86   Вызывает Modify()
88   Вызывает SetComponentName(FName(*InValue.ToString()))
89   Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
91 Иначе
93   Вызывает Super::SetPinEditableName(Pin, InValue)
```

<a id="sym-521799"></a>

## UCustomizableObjectNodeComponent::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 98 · function

```
void UCustomizableObjectNodeComponent::OnRenameNode(const FString & NewName)
```

AST · строки 98–104

```
100 Если (!NewName.IsEmpty())
102   Вызывает SetComponentName(FName(*NewName))
```

<a id="sym-521800"></a>

## UCustomizableObjectNodeComponent::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 107 · function

```
void UCustomizableObjectNodeComponent::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 107–113

```
109 Если (Pin == GetComponentNamePin())
111   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-521801"></a>

## UCustomizableObjectNodeComponent::GetComponentName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 116 · function

```
FName UCustomizableObjectNodeComponent::GetComponentName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 116–132

```
118 Если (const UEdGraphPin* NamePin = GetComponentNamePin())
120   Если (const UEdGraphPin* LinkedPin = FollowInputPin(*NamePin))
122     Объявляет — const UEdGraphPin* StringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*LinkedPin, MacroContext);
124     Если (const UCustomizableObjectNodeStaticString* StringNode = StringPin ? Cast<UCustomizableObjectNodeStaticString>(StringPin->GetOwningNode()) : nullptr)
126       Возвращает FName(StringNode->Value)
131 Возвращает ComponentName
```

<a id="sym-521802"></a>

## UCustomizableObjectNodeComponent::SetComponentName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 135 · function

```
void UCustomizableObjectNodeComponent::SetComponentName(const FName & InComponentName)
```

Выполняет присваивание ComponentName из InComponentName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в ComponentName значение InComponentName
```

<a id="sym-521803"></a>

## UCustomizableObjectNodeComponent::GetComponentNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.cpp, строка 141 · function

```
UEdGraphPin * UCustomizableObjectNodeComponent::GetComponentNamePin() const
```

Возвращает результат ComponentNamePin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ComponentNamePin.Get()
```

<a id="sym-521804"></a>

## UCustomizableObjectNodeComponent::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 22 · prototype

```
UE_API void UCustomizableObjectNodeComponent::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521791)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-521805"></a>

## UCustomizableObjectNodeComponent::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 23 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeComponent::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521792)

<a id="sym-521806"></a>

## UCustomizableObjectNodeComponent::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 24 · prototype

```
UE_API void UCustomizableObjectNodeComponent::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521800)

<a id="sym-521807"></a>

## UCustomizableObjectNodeComponent::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 25 · prototype

```
UE_API void UCustomizableObjectNodeComponent::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0522.md#sym-521799)

<a id="sym-521808"></a>

## UCustomizableObjectNodeComponent::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 28 · prototype

```
UE_API bool UCustomizableObjectNodeComponent::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521793)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521809"></a>

## UCustomizableObjectNodeComponent::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeComponent::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521794)

<a id="sym-521810"></a>

## UCustomizableObjectNodeComponent::ShouldPinViewerShowPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 30 · prototype

```
UE_API bool UCustomizableObjectNodeComponent::ShouldPinViewerShowPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521795)

<a id="sym-521811"></a>

## UCustomizableObjectNodeComponent::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 31 · prototype

```
UE_API bool UCustomizableObjectNodeComponent::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521796)

<a id="sym-521812"></a>

## UCustomizableObjectNodeComponent::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 32 · prototype

```
UE_API FText UCustomizableObjectNodeComponent::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521797)

<a id="sym-521813"></a>

## UCustomizableObjectNodeComponent::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 33 · prototype

```
UE_API void UCustomizableObjectNodeComponent::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521798)

<a id="sym-521814"></a>

## UCustomizableObjectNodeComponent::GetComponentName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 36 · prototype

```
UE_API FName UCustomizableObjectNodeComponent::GetComponentName(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521801)

Комментарий исходника

```
Own Interface
```

<a id="sym-521815"></a>

## UCustomizableObjectNodeComponent::SetComponentName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 37 · prototype

```
UE_API void UCustomizableObjectNodeComponent::SetComponentName(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0522.md#sym-521802)

<a id="sym-521816"></a>

## UCustomizableObjectNodeComponent::GetComponentNamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponent.h, строка 38 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeComponent::GetComponentNamePin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521803)

<a id="sym-521817"></a>

## UCustomizableObjectNodeComponentMesh::UCustomizableObjectNodeComponentMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 21 · function

```
UCustomizableObjectNodeComponentMesh::UCustomizableObjectNodeComponentMesh()
```

AST · строки 21–26

```
23 Объявляет — const FString CVarName = TEXT("r.SkeletalMesh.MinLodQualityLevel");
24 Объявляет — const FString ScalabilitySectionName = TEXT("ViewDistanceQuality");
25 Вызывает LODSettings_DEPRECATED.MinQualityLevelLOD.SetQualityLevelCVarForCooking(*CVarName, *ScalabilitySectionName)
```

<a id="sym-521818"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 29 · function

```
void UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST с фрагментами · строки 29–274

```
31 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
33 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::ComponentsArray)
35   Объявляет — UCustomizableObject* Object = GraphTraversal::GetObject(*this);
37   Если (FMutableMeshComponentData* Result = Object->GetPrivate()->MutableMeshComponents_DEPRECATED.FindByPredicate([&](const FMutableMeshComponentData& ComponentData) { return ComponentData.Name == ComponentName; }))
42     Записывает в ReferenceSkeletalMesh значение Result->ReferenceSkeletalMesh
45 Иначе
45   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::StoreOverlayMaterialPinAsReference)
47     Объявляет — const FString PinFriendlyName = TEXT("Overlay Material");
48     Объявляет — const FString PinName = PinFriendlyName + FString(TEXT("_Input_Pin"));
50     Записывает в OverlayMaterialPin значение FindPin(PinName)
51     Если (!OverlayMaterialPin.Get())
53       Записывает в OverlayMaterialPin значение FindPin(PinFriendlyName)
56   Иначе
56     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::RemovedOverlayMaterialUpropertyFromSkeletalMeshComponentNode)
58       Объявляет — UEdGraphPin* OverlayMaterialPinPtr = OverlayMaterialPin.Get();
60       Если (OverlayMaterialPinPtr && !OverlayMaterialPinPtr->LinkedTo.IsEmpty())
62         Завершает вызов без значения
65       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
89     Иначе
89       Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::SkeletalMeshMakeNodeDeprecations)
95         Вызывает check(!SkeletalMeshPin.Get())
96         Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
99         Объявляет — UEdGraph* Graph = GetGraph();
100         Вызывает check(Graph)
102         Объявляет — constexpr float Separation = 400;
103         Объявляет — const FVector2D DefaultSpawnPosition = FVector2D(GetNodePosX(), GetNodePosY());
107         Объявляет — UCONodeSkeletalMeshObjectMake* MakeMeshNode = nullptr;
109         Записывает в MakeMeshNode значение Cast<UCONodeSkeletalMeshObjectMake>(FCustomizableObjectSchemaAction_NewNode::CreateNode(Graph, nullptr, DefaultSpawnPosition, Cast<UEdGraphNode>(NewObject<UCONodeSkeletalMeshObjectMake>())))
110         Записывает в MakeMeshNode->LODSettings значение LODSettings_DEPRECATED
111         Записывает в MakeMeshNode->NumLODs значение NumLODs_DEPRECATED
112         Вызывает MakeMeshNode->PassthroughSkeletalMeshPin.Get()->MakeLinkTo(SkeletalMeshPin.Get(), false)
116         Вызывает SetNodePosX( DefaultSpawnPosition.X + MakeMeshNode->GetWidth() + Separation)
119         Объявляет — bool bIsAtLeastOneLODPinConnected = false;
120         Перебор — for (FEdGraphPinReference& LODArrayPin : LODPins_DEPRECATED)
122           Вызывает check(LODArrayPin.Get())
125           Объявляет — const TArray<UEdGraphPin*> LinkedToPins = LODArrayPin.Get()->LinkedTo;
126           Если (!LinkedToPins.IsEmpty())
128             Записывает в bIsAtLeastOneLODPinConnected значение true
129             Выходит из ближайшего цикла или switch — break;
134         Если (bIsAtLeastOneLODPinConnected)
138           Объявляет — UCONodeSkeletalMeshMake_V2* MakeMutableMeshNode = Cast<UCONodeSkeletalMeshMake_V2>(FCustomizableObjectSchemaAction_NewNode::CreateNode(Graph, nullptr, DefaultSpawnPosition, Cast<UEdGraphNode>(NewObject<UCONodeSkeletalMeshMake_V2>())));
141           Вызывает MakeMutableMeshNode->SkeletalMeshPin.Get()->MakeLinkTo(MakeMeshNode->SkeletalMeshPin.Get(), false)
144           Объявляет — const uint16 DefaultAmountOfLodPins = MakeMutableMeshNode->LODPins.Num();
145           Цикл — for (uint16 LODIndex = DefaultAmountOfLodPins; LODIndex < NumLODs_DEPRECATED; ++LODIndex)
147             Объявляет — const FString LODName = FString::Printf(TEXT("LOD %d"), LODIndex);
149             Объявляет — UEdGraphPin* LODPin = MakeMutableMeshNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_MeshSection, FName(*LODName), FText::FromString(LODName));
150             Записывает в LODPin->PinType.ContainerType значение EPinContainerType::Array
152             Вызывает MakeMutableMeshNode->LODPins.Add(LODPin)
155           Вызывает check(MakeMutableMeshNode->LODPins.Num() == LODPins_DEPRECATED.Num())
158           Цикл — for (uint16 LODIndex = 0; LODIndex < NumLODs_DEPRECATED; ++LODIndex)
160             Объявляет — UEdGraphPin* MakeNodeLODPin = MakeMutableMeshNode->LODPins[LODIndex].Get();
161             Объявляет — UEdGraphPin* ThisNodeLODPin = LODPins_DEPRECATED[LODIndex].Get();
164             Перебор — for (UEdGraphPin* LinkedToPin : ThisNodeLODPin->LinkedTo)
166               Вызывает MakeNodeLODPin->MakeLinkTo(LinkedToPin, false)
169             Вызывает ThisNodeLODPin->BreakAllPinLinks(false, false)
172           Вызывает Graph->NotifyNodeChanged(MakeMutableMeshNode)
175           Вызывает SetNodePosX(DefaultSpawnPosition.X + Separation * 2)
176           Вызывает MakeMeshNode->SetNodePosX(DefaultSpawnPosition.X + Separation)
180         Перебор — for (FEdGraphPinReference LODPinRef : LODPins_DEPRECATED)
182           Объявляет — UEdGraphPin* LodPin = LODPinRef.Get();
183           Вызывает check(LodPin)
184           Вызывает CustomRemovePin(*LodPin)
187         Вызывает Graph->NotifyNodeChanged(MakeMeshNode)
188         Вызывает Graph->NotifyNodeChanged(this)
191       Иначе
191         Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MergedSkeletalMeshComponentNodes)
195           Объявляет — auto PinAllocationLambdaExpr = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins) -> void { UCustomizableObjectNodeComponentMesh* CastedNode = CastChecked<UCustomizableObjectNodeComponentMesh>(Node); // From parent CastedNode->OutputPin = CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); CastedNode->ComponentNamePin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name")); // From this CastedNode->OverlayMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material_Input_Pin"), LOCTEXT("OverlayMaterial", "Overlay Material")); CastedNode->OverlayMaterialPin.Get()->PinToolTip = "Pin for an Overlay Material from a Table Node"; CastedNode->SkeletalMeshPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough); };
210           Вызывает FixupReconstructPins(CreateRemapPinsByName(), PinAllocationLambdaExpr)
217           Объявляет — const TObjectPtr<UCONodeComponentSkeletalMesh> NewComponentNode = Cast<UCONodeComponentSkeletalMesh>( FCustomizableObjectSchemaAction_NewNode::CreateNode( GetGraph(), nullptr, FVector2D(GetNodePosX(), GetNodePosY()), Cast<UEdGraphNode>(NewObject<UCONodeComponentSkeletalMesh>())));
223           Записывает в NewComponentNode->ReferenceSkeletalMesh значение ReferenceSkeletalMesh
224           Вызывает NewComponentNode->SetComponentName(GetComponentName())
228           Объявляет — auto PinAllocationLambdaExpr = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins) -> void { UCONodeComponentSkeletalMesh* CastedNode = CastChecked<UCONodeComponentSkeletalMesh>(Node); CastedNode->OutputPin = CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); CastedNode->ComponentNamePin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name")); CastedNode->SkeletalMeshPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough); CastedNode->OverlayMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material"), LOCTEXT("OverlayMaterial", "Overlay Material")); };
242           Вызывает NewComponentNode->FixupReconstructPins(CreateRemapPinsByName(), PinAllocationLambdaExpr)
245           Объявляет — auto RemapLinks = [](UEdGraphPin* FromPin, UEdGraphPin* ToPin)->void { check(FromPin); check(ToPin); if (FromPin->LinkedTo.IsValidIndex(0)) { check(FromPin->LinkedTo.Num() == 1); ToPin->MakeLinkTo(FromPin->LinkedTo[0], false); FromPin->BreakAllPinLinks(true, false); } };
260           Вызывает RemapLinks( OutputPin.Get(), NewComponentNode->OutputPin.Get())
263           Вызывает RemapLinks( ComponentNamePin.Get(), NewComponentNode->ComponentNamePin.Get())
266           Вызывает RemapLinks( SkeletalMeshPin.Get(), NewComponentNode->SkeletalMeshPin.Get())
269           Вызывает RemapLinks( OverlayMaterialPin.Get(), NewComponentNode->OverlayMaterialPin.Get())
272           Вызывает GetGraph()->RemoveNode(this, true, false)
```

<a id="sym-521819"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 38 · function

```
UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80102(const FMutableMeshComponentData& ComponentData)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&]
39 Возвращает ComponentData.Name == ComponentName
```

<a id="sym-521820"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 196 · function

```
void UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80202(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins)
```

Лямбда AST · строки 196–208

```
195 Захват лямбды — []
197 Объявляет — UCustomizableObjectNodeComponentMesh* CastedNode = CastChecked<UCustomizableObjectNodeComponentMesh>(Node);
200 Записывает в CastedNode->OutputPin значение CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
201 Записывает в CastedNode->ComponentNamePin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
204 Записывает в CastedNode->OverlayMaterialPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material_Input_Pin"), LOCTEXT("OverlayMaterial", "Overlay Material"))
205 Записывает в CastedNode->OverlayMaterialPin.Get()->PinToolTip значение "Pin for an Overlay Material from a Table Node"
207 Записывает в CastedNode->SkeletalMeshPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
```

<a id="sym-521821"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 229 · function

```
void UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80302(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins)
```

Лямбда AST · строки 229–240

```
228 Захват лямбды — []
230 Объявляет — UCONodeComponentSkeletalMesh* CastedNode = CastChecked<UCONodeComponentSkeletalMesh>(Node);
232 Записывает в CastedNode->OutputPin значение CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
234 Записывает в CastedNode->ComponentNamePin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
237 Записывает в CastedNode->SkeletalMeshPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
238 Записывает в CastedNode->OverlayMaterialPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material"), LOCTEXT("OverlayMaterial", "Overlay Material"))
```

<a id="sym-521822"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.cpp, строка 246 · function

```
void UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup::__anonf29a0ca80402(UEdGraphPin* FromPin, UEdGraphPin* ToPin)
```

Лямбда AST · строки 246–257

```
245 Захват лямбды — []
247 Вызывает check(FromPin)
248 Вызывает check(ToPin)
250 Если (FromPin->LinkedTo.IsValidIndex(0))
252   Вызывает check(FromPin->LinkedTo.Num() == 1)
253   Вызывает ToPin->MakeLinkTo(FromPin->LinkedTo[0], false)
255   Вызывает FromPin->BreakAllPinLinks(true, false)
```

<a id="sym-521823"></a>

## UCustomizableObjectNodeComponentMesh::UCustomizableObjectNodeComponentMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.h, строка 21 · prototype

```
UCustomizableObjectNodeComponentMesh::UCustomizableObjectNodeComponentMesh()
```

[Разбор связанной реализации](symbols-0522.md#sym-521817)

<a id="sym-521824"></a>

## UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentMesh.h, строка 24 · prototype

```
void UCustomizableObjectNodeComponentMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521818)

Комментарий исходника

```
UObject interface
```

<a id="sym-521825"></a>

## UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentPassthroughMesh.cpp, строка 26 · function

```
void UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST с фрагментами · строки 26–287

```
28 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
30 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PinSkeletalMesh)
32   Объявляет — TArray<UEdGraphPin*> OldPins = Pins;
33   Перебор — for (UEdGraphPin* Pin : OldPins)
35     Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_MeshSection)
37       Вызывает CustomRemovePin(*Pin)
41   Если (!SkeletalMeshPin.Get())
43     Записывает в SkeletalMeshPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
46 Иначе
46   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughSkeletalMeshComponentOverrideSubtypeFix)
49     Перебор — for (FEdGraphPinReference MaterialPinReference : MaterialSlotPins)
51       Объявляет — UEdGraphPin* MaterialPin = MaterialPinReference.Get();
52       Если (!MaterialPin)
54         Вызывает checkNoEntry()
55         Переходит к следующей итерации — continue;
58       Записывает в MaterialPin->PinType.PinSubCategory значение UEdGraphSchema_CustomizableObject::PSC_Material_Override
59       Записывает в MaterialPin->PinFriendlyName значение FText::FromString("Override Material")
60       Записывает в MaterialPin->PinName значение FName("Override Material")
63   Иначе
63     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughSkeletalMeshComponentComponentMaterialOverride)
67       Объявляет — const UEdGraphPin* PassthroughSkeletalMeshPin = SkeletalMeshPin.Get();
68       Объявляет — const int32 PassthroughMeshPinIndex = Pins.IndexOfByKey(PassthroughSkeletalMeshPin);
70       Вызывает check(PassthroughMeshPinIndex != INDEX_NONE)
72       Объявляет — UEdGraphPin* NewMaterialOverlayPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, "Overlay Material" , FText::FromString("Overlay Material"));
73       Вызывает Pins.Remove(NewMaterialOverlayPin)
74       Вызывает Pins.Insert(NewMaterialOverlayPin, PassthroughMeshPinIndex + 1)
76       Записывает в OverlayMaterialPin значение NewMaterialOverlayPin
79     Иначе
79       Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixOverrideAndOverlayMaterialPinNames)
83         Объявляет — const UEdGraphPin* OverlayMaterialPinPointer = OverlayMaterialPin.Get();
84         Вызывает check(OverlayMaterialPinPointer)
87         Объявляет — const TArray<UEdGraphPin*> AllPins = GetAllNonOrphanPins();
88         Перебор — for (UEdGraphPin* ScannedPin : AllPins)
90           Если (ScannedPin->Direction != OverlayMaterialPinPointer->Direction)
92             Переходит к следующей итерации — continue;
95           Если (ScannedPin->PinType.PinCategory != OverlayMaterialPinPointer->PinType.PinCategory)
97             Переходит к следующей итерации — continue;
101           Если (MaterialSlotPins.Contains(ScannedPin))
103             Переходит к следующей итерации — continue;
107           Если (OverlayMaterialPin.Get() != ScannedPin)
109             Вызывает CustomRemovePin(*ScannedPin)
116         Объявляет — auto PinAllocationLambdaExpr = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins) -> void { UCustomizableObjectNodeComponentPassthroughMesh* CastedNode = CastChecked<UCustomizableObjectNodeComponentPassthroughMesh>(Node); CastedNode->OutputPin = CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); CastedNode->ComponentNamePin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name")); CastedNode->SkeletalMeshPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough); CastedNode->OverlayMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, "Overlay Material" , FText::FromString("Overlay Material"), nullptr); // Get old pins const TArray<UEdGraphPin*> AllPins = CastedNode->GetAllNonOrphanPins(); // Regenerate the new pins from the old pins CastedNode->MaterialSlotPins.Reset(); for (const UEdGraphPin* OldPin : AllPins) { check(OldPin) if (OldPin->Direction != EEdGraphPinDirection::EGPD_Input) { continue; } if (UCONodeComponentSkeletalMeshMaterialPinData* OldPinData = Cast<UCONodeComponentSkeletalMeshMaterialPinData>(CastedNode->GetPinData(*OldPin))) { UCONodeComponentSkeletalMeshMaterialPinData* PinData = NewObject<UCONodeComponentSkeletalMeshMaterialPinData>(CastedNode); PinData->TargetMaterialSlotName = OldPinData->TargetMaterialSlotName; // The SubCategory could have changed after a node refresh const FName OldPinSubCategory = OldPin->PinType.PinSubCategory; // Use the same pin data as the old pin since the new one is a copy const FName NewPinName = TEXT("Overlay-or-Override"); const FText NewPinFriendlyName = FText::FromString( UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(OldPinSubCategory).ToString() + " Material"); UEdGraphPin* NewMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, NewPinName, NewPinFriendlyName, OldPinData); NewMaterialPin->PinType.PinSubCategory = OldPinSubCategory; CastedNode->MaterialSlotPins.Add(NewMaterialPin); } } };
159         Вызывает FixupReconstructPins(NewObject<UCustomizableObjectNodeRemapPinsByPosition>(), PinAllocationLambdaExpr)
162       Иначе
162         Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MergedSkeletalMeshComponentNodes)
165           Объявляет — const TObjectPtr<UCONodeComponentSkeletalMesh> NewComponentNode = Cast<UCONodeComponentSkeletalMesh>( FCustomizableObjectSchemaAction_NewNode::CreateNode( GetGraph(), nullptr, FVector2D(GetNodePosX(), GetNodePosY()), Cast<UEdGraphNode>(NewObject<UCONodeComponentSkeletalMesh>())));
171           Вызывает NewComponentNode->SetComponentName(GetComponentName())
175           Объявляет — auto PinAllocationLambdaExpr = [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins) -> void { UCONodeComponentSkeletalMesh* CastedNode = CastChecked<UCONodeComponentSkeletalMesh>(Node); CastedNode->OutputPin = CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component")); CastedNode->ComponentNamePin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name")); CastedNode->SkeletalMeshPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough); CastedNode->OverlayMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material"), LOCTEXT("OverlayMaterial", "Overlay Material")); };
189           Вызывает NewComponentNode->FixupReconstructPins(CreateRemapPinsByName(), PinAllocationLambdaExpr)
195           Объявляет — const UEdGraphPin* SkeletalMeshPinPointer = SkeletalMeshPin.Get();
196           Вызывает check(SkeletalMeshPinPointer)
198           Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*SkeletalMeshPinPointer))
200             Объявляет — const UEdGraphNode* OtherNode = ConnectedPin->GetOwningNode();
201             Если (const UCustomizableObjectNodeSkeletalMeshParameter* ConnectedParameterNode = Cast<UCustomizableObjectNodeSkeletalMeshParameter>(OtherNode))
203               Записывает в NewComponentNode->ReferenceSkeletalMesh значение ConnectedParameterNode->ReferenceValue.LoadSynchronous()
209           Объявляет — auto RemapLinks = [](UEdGraphPin* FromPin, UEdGraphPin* ToPin)->void { check(FromPin); check(ToPin); if (FromPin->LinkedTo.IsValidIndex(0)) { check(FromPin->LinkedTo.Num() == 1); ToPin->MakeLinkTo(FromPin->LinkedTo[0], false); FromPin->BreakAllPinLinks(true, false); } };
226           Перебор — for (FEdGraphPinReference& OurMaterialSlotPin : MaterialSlotPins)
228             Объявляет — const UEdGraphPin* OurMaterialSlotPinPointer = OurMaterialSlotPin.Get();
229             Вызывает check(OurMaterialSlotPinPointer)
233             Объявляет — const FName PinSubCategory = OurMaterialSlotPinPointer->PinType.PinSubCategory;
234             Объявляет — const FName NewPinName = TEXT("Overlay-or-Override");
235             Объявляет — const FText NewPinFriendlyName = FText::FromString( UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(PinSubCategory).ToString() + " Material");
238             Объявляет — UCONodeComponentSkeletalMeshMaterialPinData* OurMaterialSlotPinData = CastChecked<UCONodeComponentSkeletalMeshMaterialPinData>(GetPinData(*OurMaterialSlotPinPointer));
239             Объявляет — UEdGraphPin* NewMaterialPin = NewComponentNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, NewPinName, NewPinFriendlyName, OurMaterialSlotPinData);
241             Записывает в NewMaterialPin->PinType.PinSubCategory значение PinSubCategory
243             Вызывает NewComponentNode->MaterialSlotPins.Add(NewMaterialPin)
248           Объявляет — const uint32 MaterialSLotPinsCount = MaterialSlotPins.Num();
249           Цикл — for (uint32 MaterialSlotIndex = 0; MaterialSlotIndex < MaterialSLotPinsCount; ++MaterialSlotIndex)
251             Объявляет — UEdGraphPin* OurMaterialSlotPin = MaterialSlotPins[MaterialSlotIndex].Get();
252             Объявляет — UEdGraphPin* NewNodeMaterialSlotPin = NewComponentNode->MaterialSlotPins[MaterialSlotIndex].Get();
254             Вызывает RemapLinks(OurMaterialSlotPin, NewNodeMaterialSlotPin)
260           Объявляет — UEdGraphPin* OutputPinPointer = OutputPin.Get();
261           Объявляет — UEdGraphPin* NewNodeOutputPinPointer = NewComponentNode->OutputPin.Get();
263           Вызывает check(OutputPinPointer)
264           Вызывает check(NewNodeOutputPinPointer)
266           Объявляет — const int32 LinkedPinCount = OutputPinPointer->LinkedTo.Num();
267           Цикл — for (int32 LinkedPinIndex = 0; LinkedPinIndex < LinkedPinCount; LinkedPinIndex++)
269             Объявляет — UEdGraphPin* LinkedToPin = OutputPinPointer->LinkedTo[LinkedPinIndex];
270             Вызывает NewNodeOutputPinPointer->MakeLinkTo(LinkedToPin, false)
271             Вызывает OutputPinPointer->BreakLinkTo(LinkedToPin, false)
276           Вызывает RemapLinks( ComponentNamePin.Get(), NewComponentNode->ComponentNamePin.Get())
279           Вызывает RemapLinks( SkeletalMeshPin.Get(), NewComponentNode->SkeletalMeshPin.Get())
282           Вызывает RemapLinks( OverlayMaterialPin.Get(), NewComponentNode->OverlayMaterialPin.Get())
285           Вызывает GetGraph()->RemoveNode(this, true, false)
```

<a id="sym-521826"></a>

## UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentPassthroughMesh.cpp, строка 117 · function

```
void UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins)
```

Лямбда AST с фрагментами · строки 117–157

```
116 Захват лямбды — []
118 Объявляет — UCustomizableObjectNodeComponentPassthroughMesh* CastedNode = CastChecked<UCustomizableObjectNodeComponentPassthroughMesh>(Node);
120 Записывает в CastedNode->OutputPin значение CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
121 Записывает в CastedNode->ComponentNamePin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
122 Записывает в CastedNode->SkeletalMeshPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
123 Записывает в CastedNode->OverlayMaterialPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, "Overlay Material" , FText::FromString("Overlay Material"), nullptr)
126 Объявляет — const TArray<UEdGraphPin*> AllPins = CastedNode->GetAllNonOrphanPins();
129 Вызывает CastedNode->MaterialSlotPins.Reset()
130 Перебор — for (const UEdGraphPin* OldPin : AllPins)
132   Вызывает check(OldPin)
134   Если (OldPin->Direction != EEdGraphPinDirection::EGPD_Input)
136     Переходит к следующей итерации — continue;
139   Если (UCONodeComponentSkeletalMeshMaterialPinData* OldPinData = Cast<UCONodeComponentSkeletalMeshMaterialPinData>(CastedNode->GetPinData(*OldPin)))
141     Объявляет — UCONodeComponentSkeletalMeshMaterialPinData* PinData = NewObject<UCONodeComponentSkeletalMeshMaterialPinData>(CastedNode);
142     Записывает в PinData->TargetMaterialSlotName значение OldPinData->TargetMaterialSlotName
145     Объявляет — const FName OldPinSubCategory = OldPin->PinType.PinSubCategory;
148     Объявляет — const FName NewPinName = TEXT("Overlay-or-Override");
149     Объявляет — const FText NewPinFriendlyName = FText::FromString( UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(OldPinSubCategory).ToString() + " Material");
151     Объявляет — UEdGraphPin* NewMaterialPin = CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, NewPinName, NewPinFriendlyName, OldPinData);
152     Записывает в NewMaterialPin->PinType.PinSubCategory значение OldPinSubCategory
154     Вызывает CastedNode->MaterialSlotPins.Add(NewMaterialPin)
```

<a id="sym-521827"></a>

## UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentPassthroughMesh.cpp, строка 176 · function

```
void UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800202(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* RemapPins)
```

Лямбда AST · строки 176–187

```
175 Захват лямбды — []
177 Объявляет — UCONodeComponentSkeletalMesh* CastedNode = CastChecked<UCONodeComponentSkeletalMesh>(Node);
179 Записывает в CastedNode->OutputPin значение CastedNode->CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Component, TEXT("Component"), LOCTEXT("Component", "Component"))
181 Записывает в CastedNode->ComponentNamePin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TEXT("Name"), LOCTEXT("Name", "Name"))
184 Записывает в CastedNode->SkeletalMeshPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_SkeletalMesh_Passthrough)
185 Записывает в CastedNode->OverlayMaterialPin значение CastedNode->CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Material, TEXT("Overlay Material"), LOCTEXT("OverlayMaterial", "Overlay Material"))
```

<a id="sym-521828"></a>

## UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentPassthroughMesh.cpp, строка 210 · function

```
void UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup::__anoneaed3c800302(UEdGraphPin* FromPin, UEdGraphPin* ToPin)
```

Лямбда AST · строки 210–221

```
209 Захват лямбды — []
211 Вызывает check(FromPin)
212 Вызывает check(ToPin)
214 Если (FromPin->LinkedTo.IsValidIndex(0))
216   Вызывает check(FromPin->LinkedTo.Num() == 1)
217   Вызывает ToPin->MakeLinkTo(FromPin->LinkedTo[0], false)
219   Вызывает FromPin->BreakAllPinLinks(true, false)
```

<a id="sym-521829"></a>

## UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentPassthroughMesh.h, строка 38 · prototype

```
void UCustomizableObjectNodeComponentPassthroughMesh::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521825)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521830"></a>

## UCustomizableObjectNodeComponentSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentSwitch.cpp, строка 13 · function

```
void UCustomizableObjectNodeComponentSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–18

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Component
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-521831"></a>

## UCustomizableObjectNodeComponentSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentSwitch.h, строка 20 · prototype

```
void UCustomizableObjectNodeComponentSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521830)

Комментарий исходника

```
UCustomizableObjectNodeSwitch interface
```

<a id="sym-521832"></a>

## UCustomizableObjectNodeComponentVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.cpp, строка 13 · function

```
FName UCustomizableObjectNodeComponentVariation::GetCategory() const
```

AST · строки 13–16

```
15 Возвращает UEdGraphSchema_CustomizableObject::PC_Component
```

<a id="sym-521833"></a>

## UCustomizableObjectNodeComponentVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.cpp, строка 19 · function

```
bool UCustomizableObjectNodeComponentVariation::IsInputPinArray() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-521834"></a>

## UCustomizableObjectNodeComponentVariation::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.cpp, строка 25 · function

```
bool UCustomizableObjectNodeComponentVariation::IsSingleOutputNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-521835"></a>

## UCustomizableObjectNodeComponentVariation::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.h, строка 33 · prototype

```
UE_API bool UCustomizableObjectNodeComponentVariation::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521834)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521836"></a>

## UCustomizableObjectNodeComponentVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.h, строка 36 · prototype

```
UE_API FName UCustomizableObjectNodeComponentVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521832)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-521837"></a>

## UCustomizableObjectNodeComponentVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeComponentVariation.h, строка 37 · prototype

```
UE_API bool UCustomizableObjectNodeComponentVariation::IsInputPinArray() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521833)

<a id="sym-521838"></a>

## UCustomizableObjectNodeCurve::UCustomizableObjectNodeCurve

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 18 · function

```
UCustomizableObjectNodeCurve::UCustomizableObjectNodeCurve()
```

AST · строки 18–22

```
19 Инициализирует — : Super()
20 Пустое тело функции.
```

<a id="sym-521839"></a>

## UCustomizableObjectNodeCurve::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 25 · function

```
void UCustomizableObjectNodeCurve::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 25–35

```
27 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
31 Если (PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("CurveAsset"))
33   Вызывает ReconstructNode()
```

<a id="sym-521840"></a>

## UCustomizableObjectNodeCurve::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 38 · function

```
void UCustomizableObjectNodeCurve::Serialize(FArchive & Ar)
```

AST · строки 38–75

```
40 Вызывает Super::Serialize(Ar)
42 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
44 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PostLoadToCustomVersion && CurveAsset)
47   Объявляет — TArray<FRichCurveEditInfo> Curves = CurveAsset->GetCurves();
49   Объявляет — TArray<UEdGraphPin*> OutputPins;
50   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
52     Если (Pins[PinIndex]->Direction == EGPD_Output)
54       Вызывает OutputPins.Add(Pins[PinIndex])
58   Цикл — for (int32 i = 0; i < Curves.Num(); ++i)
60     Если (UEdGraphPin* CurvePin = FindPin(FString::Printf(TEXT("Curve %d"), i)))
62       Объявляет — FString NewPinName = *(FString("Curve ") + Curves[i].CurveName.ToString());
63       Записывает в CurvePin->PinName значение FName(NewPinName)
64       Вызывает CurvePin->Modify(true)
66     Иначе
66       Если (OutputPins.IsValidIndex(i) && OutputPins[i] && Helper_GetPinName(OutputPins[i]) != (FString("Curve ") + Curves[i].CurveName.ToString()))
68         Записывает в CurvePin значение OutputPins[i]
69         Объявляет — FString NewPinName = *(FString("Curve ") + Curves[i].CurveName.ToString());
70         Записывает в CurvePin->PinName значение FName(NewPinName)
71         Вызывает CurvePin->Modify(true)
```

<a id="sym-521841"></a>

## UCustomizableObjectNodeCurve::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 78 · function

```
void UCustomizableObjectNodeCurve::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 78–96

```
80 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
82 Объявляет — FString RemapIndex = Helper_GetPinName(InputPin());
84 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Float, TEXT("Input"), LOCTEXT("Input", "Input"))
86 Если (CurveAsset)
88   Объявляет — TArray<FRichCurveEditInfo> Curves = CurveAsset->GetCurves();
90   Цикл — for (int32 i = 0; i < Curves.Num(); ++i)
92     Объявляет — FString PinName = *(FString("Curve ") + Curves[i].CurveName.ToString());
93     Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Float, FName(*PinName), FText::FromString(PinName))
```

<a id="sym-521842"></a>

## UCustomizableObjectNodeCurve::InputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 99 · function

```
UEdGraphPin * UCustomizableObjectNodeCurve::InputPin() const
```

AST · строки 99–102

```
101 Возвращает FindPin(TEXT("Input"))
```

<a id="sym-521843"></a>

## UCustomizableObjectNodeCurve::CurvePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 105 · function

```
UEdGraphPin * UCustomizableObjectNodeCurve::CurvePins(int32 Index) const
```

AST · строки 105–117

```
107 Если (CurveAsset && Index >= 0)
109   Объявляет — TArray<FRichCurveEditInfo> Curves = CurveAsset->GetCurves();
111   Если (Index < Curves.Num())
113     Возвращает FindPin(FString("Curve ") + Curves[Index].CurveName.ToString())
116 Возвращает nullptr
```

<a id="sym-521844"></a>

## UCustomizableObjectNodeCurve::GetNumCurvePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 120 · function

```
int32 UCustomizableObjectNodeCurve::GetNumCurvePins() const
```

AST · строки 120–133

```
122 Объявляет — int32 NumCurvePins = 0;
124 Перебор — for (UEdGraphPin* Pin : Pins)
126   Если (Pin->GetName().StartsWith(TEXT("Curve ")))
128     Операция — NumCurvePins++
132 Возвращает NumCurvePins
```

<a id="sym-521845"></a>

## UCustomizableObjectNodeCurve::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 136 · function

```
FText UCustomizableObjectNodeCurve::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Curve_Node", "Float Sample Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает LOCTEXT("Curve_Node", "Float Sample Curve")
```

<a id="sym-521846"></a>

## UCustomizableObjectNodeCurve::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 142 · function

```
FLinearColor UCustomizableObjectNodeCurve::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Float)
```

<a id="sym-521847"></a>

## UCustomizableObjectNodeCurve::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 148 · function

```
bool UCustomizableObjectNodeCurve::IsPinRelevant(const UEdGraphPin * Pin) const
```

AST · строки 148–153

```
150 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
152 Возвращает Pin->PinType.PinCategory == Schema->PC_Float
```

<a id="sym-521848"></a>

## UCustomizableObjectNodeCurve::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 156 · function

```
FText UCustomizableObjectNodeCurve::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Curve_Tooltip", "Get the values from curve asset channels at a sample point.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает LOCTEXT("Curve_Tooltip", "Get the values from curve asset channels at a sample point.")
```

<a id="sym-521849"></a>

## UCustomizableObjectNodeCurve::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.cpp, строка 162 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeCurve::CreateRemapPinsDefault() const
```

Возвращает результат CreateRemapPinsByPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает CreateRemapPinsByPosition()
```

<a id="sym-521850"></a>

## UCustomizableObjectNodeCurve::UCustomizableObjectNodeCurve

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 27 · prototype

```
UE_API UCustomizableObjectNodeCurve::UCustomizableObjectNodeCurve()
```

[Разбор связанной реализации](symbols-0522.md#sym-521838)

<a id="sym-521851"></a>

## UCustomizableObjectNodeCurve::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 30 · prototype

```
UE_API void UCustomizableObjectNodeCurve::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521839)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521852"></a>

## UCustomizableObjectNodeCurve::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 31 · prototype

```
UE_API void UCustomizableObjectNodeCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0522.md#sym-521840)

<a id="sym-521853"></a>

## UCustomizableObjectNodeCurve::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 34 · prototype

```
UE_API FText UCustomizableObjectNodeCurve::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521845)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521854"></a>

## UCustomizableObjectNodeCurve::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 35 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeCurve::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521846)

<a id="sym-521855"></a>

## UCustomizableObjectNodeCurve::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 36 · prototype

```
UE_API FText UCustomizableObjectNodeCurve::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521848)

<a id="sym-521856"></a>

## UCustomizableObjectNodeCurve::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 39 · prototype

```
UE_API void UCustomizableObjectNodeCurve::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521841)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521857"></a>

## UCustomizableObjectNodeCurve::InputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 41 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeCurve::InputPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521842)

<a id="sym-521858"></a>

## UCustomizableObjectNodeCurve::CurvePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 42 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeCurve::CurvePins(int32 Index) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521843)

<a id="sym-521859"></a>

## UCustomizableObjectNodeCurve::GetNumCurvePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 43 · prototype

```
UE_API int32 UCustomizableObjectNodeCurve::GetNumCurvePins() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521844)

<a id="sym-521860"></a>

## UCustomizableObjectNodeCurve::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 49 · function

```
bool UCustomizableObjectNodeCurve::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-521861"></a>

## UCustomizableObjectNodeCurve::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 51 · function

```
bool UCustomizableObjectNodeCurve::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-521862"></a>

## UCustomizableObjectNodeCurve::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 52 · prototype

```
UE_API bool UCustomizableObjectNodeCurve::IsPinRelevant(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521847)

<a id="sym-521863"></a>

## UCustomizableObjectNodeCurve::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeCurve.h, строка 55 · prototype

```
UE_API UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeCurve::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521849)

Комментарий исходника

```
Override the default behaivour of remap pins. Use remap pins by position by default.
```

<a id="sym-521864"></a>

## FCustomizableObjectNodeDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FCustomizableObjectNodeDetails)
```

<a id="sym-521865"></a>

## FCustomizableObjectNodeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.cpp, строка 22 · function

```
void FCustomizableObjectNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–41

```
24 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
25 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
27   Если (UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(DetailsView->GetSelectedObjects()[0]))
29     Если (!Node->HasPinViewer())
31       Завершает вызов без значения
34     Объявляет — IDetailCategoryBuilder& PinViewerCategoryBuilder = DetailBuilder.EditCategory("PinViewer", LOCTEXT("PinViewer", "Pins"), ECategoryPriority::Uncommon);
35     Операция — PinViewerCategoryBuilder.AddCustomRow(LOCTEXT("PinViewerDetailsCategory", "PinViewer")).ShouldAutoExpand(true) [ SNew(SPinViewer).Node(Node) ]
```

<a id="sym-521866"></a>

## FCustomizableObjectNodeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.cpp, строка 45 · function

```
void FCustomizableObjectNodeDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 45–50

```
47 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
49 Записывает в DetailBuilderPtr значение DetailBuilder
```

<a id="sym-521867"></a>

## FCustomizableObjectNodeDetails::RefreshDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.cpp, строка 53 · function

```
void FCustomizableObjectNodeDetails::RefreshDetails()
```

AST · строки 53–60

```
55 Объявляет — TSharedPtr<IDetailLayoutBuilder> DetailBuilder = DetailBuilderPtr.Pin();
56 Если (DetailBuilder.IsValid())
58   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-521868"></a>

## FCustomizableObjectNodeDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0522.md#sym-521864)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-521869"></a>

## FCustomizableObjectNodeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.h, строка 20 · prototype

```
void FCustomizableObjectNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0522.md#sym-521865)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-521870"></a>

## FCustomizableObjectNodeDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.h, строка 21 · prototype

```
void FCustomizableObjectNodeDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0522.md#sym-521866)

<a id="sym-521871"></a>

## FCustomizableObjectNodeDetails::RefreshDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeDetails.h, строка 26 · prototype

```
void FCustomizableObjectNodeDetails::RefreshDetails()
```

[Разбор связанной реализации](symbols-0522.md#sym-521867)

Комментарий исходника

```
Force the refreshing of this details view. Only use if you are sure this will not pose a performance issue.
```

<a id="sym-521872"></a>

## UCustomizableObjectNodeModifierEditLayoutBlocks::UCustomizableObjectNodeModifierEditLayoutBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEditLayoutBlocks.cpp, строка 9 · function

```
UCustomizableObjectNodeModifierEditLayoutBlocks::UCustomizableObjectNodeModifierEditLayoutBlocks()
```

AST · строки 9–14

```
10 Инициализирует — : Super()
12 Записывает в Layout значение CreateDefaultSubobject<UCustomizableObjectLayout>(FName("CustomizableObjectLayout"))
13 Вызывает Layout->Blocks.Empty()
```

<a id="sym-521873"></a>

## UCustomizableObjectNodeEnumParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.cpp, строка 17 · function

```
void UCustomizableObjectNodeEnumParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–26

```
19 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
20 Если ( PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("Values") )
22   Вызывает ReconstructNode()
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-521874"></a>

## UCustomizableObjectNodeEnumParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.cpp, строка 29 · function

```
void UCustomizableObjectNodeEnumParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 29–41

```
31 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
33 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
35   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
37     Записывает в Pin->PinName значение TEXT("Enum")
38     Записывает в Pin->PinFriendlyName значение LOCTEXT("Enum_Pin_Category", "Enum")
```

<a id="sym-521875"></a>

## UCustomizableObjectNodeEnumParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.cpp, строка 44 · function

```
FText UCustomizableObjectNodeEnumParameter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Enum_Parameter_Tooltip", "Exposes and defines a parameter offering multiple choices to modify the Customizable Object.\nAlso defines a default one among them. \nIt's abstract, does not define what type those options refer to.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
46 Возвращает LOCTEXT("Enum_Parameter_Tooltip", "Exposes and defines a parameter offering multiple choices to modify the Customizable Object.\nAlso defines a default one among them. \nIt's abstract, does not define what type those options refer to.")
```

<a id="sym-521876"></a>

## UCustomizableObjectNodeEnumParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.cpp, строка 51 · function

```
FName UCustomizableObjectNodeEnumParameter::GetCategory() const
```

AST · строки 51–54

```
53 Возвращает UEdGraphSchema_CustomizableObject::PC_Enum
```

<a id="sym-521877"></a>

## FCustomizableObjectNodeEnumValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.h, строка 21 · prototype

```
FCustomizableObjectNodeEnumValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-521878"></a>

## UCustomizableObjectNodeEnumParameter::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.h, строка 45 · prototype

```
UE_API void UCustomizableObjectNodeEnumParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521873)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521879"></a>

## UCustomizableObjectNodeEnumParameter::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.h, строка 48 · prototype

```
UE_API FText UCustomizableObjectNodeEnumParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521875)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521880"></a>

## UCustomizableObjectNodeEnumParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.h, строка 49 · prototype

```
UE_API void UCustomizableObjectNodeEnumParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521874)

<a id="sym-521881"></a>

## UCustomizableObjectNodeEnumParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeEnumParameter.h, строка 52 · prototype

```
UE_API FName UCustomizableObjectNodeEnumParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521876)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-521882"></a>

## UCustomizableObjectNodeExposePin::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 18 · function

```
void UCustomizableObjectNodeExposePin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–27

```
20 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
22 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
23 Если (PropertyThatChanged && PropertyThatChanged->GetName() == GET_MEMBER_NAME_STRING_CHECKED(UCustomizableObjectNodeExposePin, Name))
25   Вызывает OnNameChangedDelegate.Broadcast()
```

<a id="sym-521883"></a>

## UCustomizableObjectNodeExposePin::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 30 · function

```
void UCustomizableObjectNodeExposePin::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 30–38

```
32 Объявляет — UEdGraphPin* InputPin = CustomCreatePin(EGPD_Input, PinType);
33 Объявляет — const bool bIsArrayPinCategory = PinType == UEdGraphSchema_CustomizableObject::PC_GroupProjector;
34 Если (bIsArrayPinCategory)
36   Записывает в InputPin->PinType.ContainerType значение EPinContainerType::Array
```

<a id="sym-521884"></a>

## UCustomizableObjectNodeExposePin::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 41 · function

```
bool UCustomizableObjectNodeExposePin::IsNodeSupportedInMacros() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-521885"></a>

## UCustomizableObjectNodeExposePin::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 47 · function

```
FText UCustomizableObjectNodeExposePin::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 47–68

```
49 Объявляет — FText NodeTitle;
50 Объявляет — FFormatNamedArguments Args;
51 Вызывает Args.Add(TEXT("NodeName"), FText::FromString(Name))
52 Вызывает Args.Add(TEXT("PinType"), UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(PinType))
54 Если (TitleType == ENodeTitleType::ListView)
56   Записывает в NodeTitle значение LOCTEXT("Expose_Pin_Title_ListView", "{PinType} Export")
58 Иначе
58   Если (TitleType == ENodeTitleType::EditableTitle)
60     Записывает в NodeTitle значение LOCTEXT("Expose_Pin_Title_Edit", "{NodeName}")
62   Иначе
64     Записывает в NodeTitle значение LOCTEXT("Expose_Pin_Title", "{NodeName}\n{PinType} Export")
67 Возвращает FText::Format(NodeTitle, Args)
```

<a id="sym-521886"></a>

## UCustomizableObjectNodeExposePin::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 71 · function

```
FLinearColor UCustomizableObjectNodeExposePin::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами PinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(PinType)
```

<a id="sym-521887"></a>

## UCustomizableObjectNodeExposePin::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 77 · function

```
FText UCustomizableObjectNodeExposePin::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Expose_Pin_Tooltip", "Exposes a value to the rest of its Customizable Object hierarchy.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("Expose_Pin_Tooltip", "Exposes a value to the rest of its Customizable Object hierarchy.")
```

<a id="sym-521888"></a>

## UCustomizableObjectNodeExposePin::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 83 · function

```
void UCustomizableObjectNodeExposePin::OnRenameNode(const FString & NewName)
```

AST · строки 83–89

```
85 Если (!NewName.IsEmpty())
87   Вызывает FObjectEditorUtils::SetPropertyValue(this, GET_MEMBER_NAME_STRING_CHECKED(UCustomizableObjectNodeExposePin, Name), NewName)
```

<a id="sym-521889"></a>

## UCustomizableObjectNodeExposePin::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 92 · function

```
void UCustomizableObjectNodeExposePin::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 92–217

```
94 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
97 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName)
99   Если (UEdGraphPin* Pin = FindPin(TEXT("Object")))
103     Если (PinType == UEdGraphSchema_CustomizableObject::PC_Object)
105       Записывает в Pin->PinName значение TEXT("Object")
106       Записывает в Pin->PinFriendlyName значение LOCTEXT("Object_Pin_Category", "Object")
108     Иначе
108       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Component)
110         Записывает в Pin->PinName значение TEXT("Component")
111         Записывает в Pin->PinFriendlyName значение LOCTEXT("Component_Pin_Category", "Component")
113       Иначе
113         Если (PinType == UEdGraphSchema_CustomizableObject::PC_MeshSection)
115           Записывает в Pin->PinName значение TEXT("Material")
116           Записывает в Pin->PinFriendlyName значение LOCTEXT("MeshSection_Pin_Category", "Mesh Section")
118         Иначе
118           Если (PinType == UEdGraphSchema_CustomizableObject::PC_Modifier)
120             Записывает в Pin->PinName значение TEXT("Modifier")
121             Записывает в Pin->PinFriendlyName значение LOCTEXT("Modifier_Pin_Category", "Modifier")
123           Иначе
123             Если (PinType == UEdGraphSchema_CustomizableObject::PC_Mesh)
125               Записывает в Pin->PinName значение TEXT("Mesh")
126               Записывает в Pin->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
128             Иначе
128               Если (PinType == UEdGraphSchema_CustomizableObject::PC_Texture)
130                 Записывает в Pin->PinName значение TEXT("Texture")
131                 Записывает в Pin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
133               Иначе
133                 Если (PinType == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
135                   Записывает в Pin->PinName значение TEXT("PassThrough Texture")
136                   Записывает в Pin->PinFriendlyName значение LOCTEXT("PassThrough_Image_Pin_Category", "PassThrough Texture")
138                 Иначе
138                   Если (PinType == UEdGraphSchema_CustomizableObject::PC_Projector)
140                     Записывает в Pin->PinName значение TEXT("Projector")
141                     Записывает в Pin->PinFriendlyName значение LOCTEXT("Projector_Pin_Category", "Projector")
143                   Иначе
143                     Если (PinType == UEdGraphSchema_CustomizableObject::PC_GroupProjector)
145                       Записывает в Pin->PinName значение TEXT("Group Projector")
146                       Записывает в Pin->PinFriendlyName значение LOCTEXT("Group_Projector_Pin_Category", "Group Projector")
148                     Иначе
148                       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Color)
150                         Записывает в Pin->PinName значение TEXT("Color")
151                         Записывает в Pin->PinFriendlyName значение LOCTEXT("Color_Pin_Category", "Color")
153                       Иначе
153                         Если (PinType == UEdGraphSchema_CustomizableObject::PC_Float)
155                           Записывает в Pin->PinName значение TEXT("Float")
156                           Записывает в Pin->PinFriendlyName значение LOCTEXT("Float_Pin_Category", "Float")
158                         Иначе
158                           Если (PinType == UEdGraphSchema_CustomizableObject::PC_Bool)
160                             Записывает в Pin->PinName значение TEXT("Bool")
161                             Записывает в Pin->PinFriendlyName значение LOCTEXT("Bool_Pin_Category", "Bool")
163                           Иначе
163                             Если (PinType == UEdGraphSchema_CustomizableObject::PC_Enum)
165                               Записывает в Pin->PinName значение TEXT("Enum")
166                               Записывает в Pin->PinFriendlyName значение LOCTEXT("Enum_Pin_Category", "Enum")
168                             Иначе
168                               Если (PinType == UEdGraphSchema_CustomizableObject::PC_Stack)
170                                 Записывает в Pin->PinName значение TEXT("Stack")
171                                 Записывает в Pin->PinFriendlyName значение LOCTEXT("Stack_Pin_Category", "Stack")
173                               Иначе
173                                 Если (PinType == UEdGraphSchema_CustomizableObject::PC_Material)
175                                   Записывает в Pin->PinName значение TEXT("Material")
176                                   Записывает в Pin->PinFriendlyName значение LOCTEXT("Material_Asset_Pin_Category", "Material")
178                                 Иначе
178                                   Если (PinType == UEdGraphSchema_CustomizableObject::PC_Wildcard)
180                                     Записывает в Pin->PinName значение TEXT("Wildcard")
181                                     Записывает в Pin->PinFriendlyName значение LOCTEXT("Wildcard_Pin_Category", "Wildcard")
183                                   Иначе
183                                     Если (PinType == UEdGraphSchema_CustomizableObject::PC_PoseAsset)
185                                       Записывает в Pin->PinName значение TEXT("PoseAsset")
186                                       Записывает в Pin->PinFriendlyName значение LOCTEXT("Pose_Pin_Category", "PoseAsset")
188                                     Иначе
188                                       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Transform)
190                                         Записывает в Pin->PinName значение TEXT("Transform")
191                                         Записывает в Pin->PinFriendlyName значение LOCTEXT("Transform_Pin_Category", "Transform")
193                                       Иначе
195                                         Объявляет — bool bPinTypeWasFound = false;
196                                         Перебор — for (const FRegisteredCustomizableObjectPinType& RegisteredCustomizableObjectPin : ICustomizableObjectModule::Get().GetExtendedPinTypes())
198                                           Если (RegisteredCustomizableObjectPin.PinType.Name == PinType)
200                                             Записывает в Pin->PinName значение RegisteredCustomizableObjectPin.PinType.Name
201                                             Записывает в Pin->PinFriendlyName значение RegisteredCustomizableObjectPin.PinType.DisplayName
202                                             Записывает в bPinTypeWasFound значение true
203                                             Выходит из ближайшего цикла или switch — break;
209                                         Если (!bPinTypeWasFound)
211                                           Записывает в Pin->PinName значение TEXT("Unknown")
212                                           Записывает в Pin->PinFriendlyName значение LOCTEXT("Unknown_Pin_Category", "Unknown")
```

<a id="sym-521890"></a>

## UCustomizableObjectNodeExposePin::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 220 · function

```
bool UCustomizableObjectNodeExposePin::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

AST · строки 220–229

```
223 Записывает в bOutArePinsCompatible значение Super::CanConnect(InOwnedInputPin, InOutputPin, bOutIsOtherNodeBlocklisted, bOutArePinsCompatible)
226 Записывает в bOutIsOtherNodeBlocklisted значение Cast<UCustomizableObjectNodeExternalPin>(InOutputPin->GetOwningNode()) != nullptr
228 Возвращает bOutArePinsCompatible && !bOutIsOtherNodeBlocklisted
```

<a id="sym-521891"></a>

## UCustomizableObjectNodeExposePin::GetNodeName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.cpp, строка 232 · function

```
FString UCustomizableObjectNodeExposePin::GetNodeName() const
```

AST · строки 232–235

```
234 Возвращает Name
```

<a id="sym-521892"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnNameChangedDelegate)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-521893"></a>

## UCustomizableObjectNodeExposePin::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 29 · prototype

```
FText UCustomizableObjectNodeExposePin::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521885)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521894"></a>

## UCustomizableObjectNodeExposePin::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 30 · prototype

```
FLinearColor UCustomizableObjectNodeExposePin::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521886)

<a id="sym-521895"></a>

## UCustomizableObjectNodeExposePin::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 31 · prototype

```
FText UCustomizableObjectNodeExposePin::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521887)

<a id="sym-521896"></a>

## UCustomizableObjectNodeExposePin::GetCanRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 32 · function

```
bool UCustomizableObjectNodeExposePin::GetCanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-521897"></a>

## UCustomizableObjectNodeExposePin::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 33 · prototype

```
void UCustomizableObjectNodeExposePin::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0522.md#sym-521888)

<a id="sym-521898"></a>

## UCustomizableObjectNodeExposePin::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 36 · prototype

```
void UCustomizableObjectNodeExposePin::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521889)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521899"></a>

## UCustomizableObjectNodeExposePin::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 37 · prototype

```
bool UCustomizableObjectNodeExposePin::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521890)

<a id="sym-521900"></a>

## UCustomizableObjectNodeExposePin::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 38 · prototype

```
bool UCustomizableObjectNodeExposePin::IsNodeSupportedInMacros() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521884)

<a id="sym-521901"></a>

## UCustomizableObjectNodeExposePin::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 39 · prototype

```
void UCustomizableObjectNodeExposePin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521882)

<a id="sym-521902"></a>

## UCustomizableObjectNodeExposePin::GetNodeName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 42 · prototype

```
FString UCustomizableObjectNodeExposePin::GetNodeName() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521891)

Комментарий исходника

```
Return the Expose Pin Node expose pin name.
```

<a id="sym-521903"></a>

## UCustomizableObjectNodeExposePin::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 47 · prototype

```
void UCustomizableObjectNodeExposePin::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521883)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521904"></a>

## UCustomizableObjectNodeExposePin::InputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExposePin.h, строка 55 · function

```
UEdGraphPin * UCustomizableObjectNodeExposePin::InputPin() const
```

AST · строки 55–59

```
57 Объявляет — const FName InputPinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(PinType);
58 Возвращает FindPin(InputPinName)
```

<a id="sym-521905"></a>

## UCustomizableObjectNodeExtensionDataVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 14 · function

```
void UCustomizableObjectNodeExtensionDataVariation::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 14–22

```
16 Если (FProperty* PropertyThatChanged = InPropertyChangedEvent.Property)
18   Вызывает ReconstructNode()
21 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-521906"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 24 · function

```
FLinearColor UCustomizableObjectNodeExtensionDataVariation::GetNodeTitleColor() const
```

AST · строки 24–27

```
26 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(GetCategory())
```

<a id="sym-521907"></a>

## UCustomizableObjectNodeExtensionDataVariation::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 29 · function

```
bool UCustomizableObjectNodeExtensionDataVariation::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-521908"></a>

## UCustomizableObjectNodeExtensionDataVariation::ShouldAddToContextMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 34 · function

```
bool UCustomizableObjectNodeExtensionDataVariation::ShouldAddToContextMenu(FText & OutCategory) const
```

AST · строки 34–38

```
36 Записывает в OutCategory значение FText::FromName(GetCategory())
37 Возвращает true
```

<a id="sym-521909"></a>

## UCustomizableObjectNodeExtensionDataVariation::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 40 · function

```
void UCustomizableObjectNodeExtensionDataVariation::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * InRemapPins)
```

AST · строки 40–53

```
42 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
44 Вызывает CustomCreatePin(EGPD_Output, GetCategory(), GetOutputPinName(), FText::FromName(GetDefaultPinName()))
46 Цикл — for (int32 VariationIndex = Variations.Num() - 1; VariationIndex >= 0; --VariationIndex)
48   Объявляет — FText FriendlyName = FText::Format(LOCTEXT("VariationPinFriendlyName", "Variation {0} [{1}]"), { VariationIndex, FText::FromString(Variations[VariationIndex].Tag) });
49   Вызывает CustomCreatePin(EGPD_Input, GetCategory(), GetVariationPinName(VariationIndex), FriendlyName)
52 Вызывает CustomCreatePin(EGPD_Input, GetCategory(), GetDefaultPinName(), FText::FromName(GetDefaultPinName()))
```

<a id="sym-521910"></a>

## UCustomizableObjectNodeExtensionDataVariation::GenerateMutableNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 55 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> UCustomizableObjectNodeExtensionDataVariation::GenerateMutableNode(FExtensionDataCompilerInterface & InCompilerInterface) const
```

AST · строки 55–96

```
57 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionDataVariation> VariationNode = new UE::Mutable::Private::NodeExtensionDataVariation;
59 Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*GetDefaultPin()))
61   Если (const ICustomizableObjectExtensionNode* ExtensionNode = Cast<ICustomizableObjectExtensionNode>(ConnectedPin->GetOwningNode()))
63     Если (UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> DefaultValueExtensionData = ExtensionNode->GenerateMutableNode(InCompilerInterface))
65       Вызывает VariationNode->SetDefaultValue(DefaultValueExtensionData)
67     Иначе
69       Вызывает InCompilerInterface.CompilerLog(LOCTEXT("ExtensionDataVariationFailed", "Extension Data Variation failed"), this)
74 Вызывает VariationNode->SetVariationCount(Variations.Num())
75 Цикл — for (int32 VariationIndex = 0; VariationIndex < Variations.Num(); ++VariationIndex)
77   Если (const UEdGraphPin* VariationPin = GetVariationPin(VariationIndex))
79     Вызывает VariationNode->SetVariationTag(VariationIndex, Variations[VariationIndex].Tag)
80     Если (const UEdGraphPin* ConnectedPin = FollowInputPin(*VariationPin))
82       Если (const ICustomizableObjectExtensionNode* ExtensionNode = Cast<ICustomizableObjectExtensionNode>(ConnectedPin->GetOwningNode()))
84         Если (UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> VariationExtensionData = ExtensionNode->GenerateMutableNode(InCompilerInterface))
86           Вызывает VariationNode->SetVariationValue(VariationIndex, VariationExtensionData)
93 Вызывает InCompilerInterface.AddGeneratedNode(this)
95 Возвращает VariationNode
```

<a id="sym-521911"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetDefaultPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 98 · function

```
FName UCustomizableObjectNodeExtensionDataVariation::GetDefaultPinName() const
```

Возвращает результат TEXT с аргументами "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TEXT("Default")
```

<a id="sym-521912"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetVariationPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 103 · function

```
FName UCustomizableObjectNodeExtensionDataVariation::GetVariationPinName(int32 InIndex) const
```

AST · строки 103–106

```
105 Возвращает FName{ *FString::Format(TEXT("Variation {0}"), { InIndex }) }
```

<a id="sym-521913"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetDefaultPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 108 · function

```
UEdGraphPin * UCustomizableObjectNodeExtensionDataVariation::GetDefaultPin() const
```

AST · строки 108–111

```
110 Возвращает FindPin(GetDefaultPinName())
```

<a id="sym-521914"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetVariationPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 113 · function

```
UEdGraphPin * UCustomizableObjectNodeExtensionDataVariation::GetVariationPin(int32 InIndex) const
```

AST · строки 113–116

```
115 Возвращает FindPin(GetVariationPinName(InIndex))
```

<a id="sym-521915"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetNumVariations

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.cpp, строка 118 · function

```
int32 UCustomizableObjectNodeExtensionDataVariation::GetNumVariations() const
```

Возвращает результат Variations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Variations.Num()
```

<a id="sym-521916"></a>

## UCustomizableObjectNodeExtensionDataVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 31 · prototype

```
UE_API void UCustomizableObjectNodeExtensionDataVariation::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521905)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-521917"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 35 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeExtensionDataVariation::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521906)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-521918"></a>

## UCustomizableObjectNodeExtensionDataVariation::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 39 · prototype

```
UE_API bool UCustomizableObjectNodeExtensionDataVariation::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521907)

Комментарий исходника

```
~Begin UCustomizableObjectNode interface
```

<a id="sym-521919"></a>

## UCustomizableObjectNodeExtensionDataVariation::ShouldAddToContextMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 40 · prototype

```
UE_API bool UCustomizableObjectNodeExtensionDataVariation::ShouldAddToContextMenu(FText & OutCategory) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521908)

<a id="sym-521920"></a>

## UCustomizableObjectNodeExtensionDataVariation::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 41 · prototype

```
UE_API void UCustomizableObjectNodeExtensionDataVariation::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * InRemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521909)

<a id="sym-521921"></a>

## UCustomizableObjectNodeExtensionDataVariation::GenerateMutableNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 45 · prototype

```
UE_API UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> UCustomizableObjectNodeExtensionDataVariation::GenerateMutableNode(FExtensionDataCompilerInterface & InCompilerInterface) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521910)

Комментарий исходника

```
~Begin ICustomizableObjectExtensionNode interface
```

<a id="sym-521922"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 48 · prototype

```
FName UCustomizableObjectNodeExtensionDataVariation::GetCategory() const
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-521923"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetVariationPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 52 · prototype

```
UE_API FName UCustomizableObjectNodeExtensionDataVariation::GetVariationPinName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521912)

<a id="sym-521924"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetDefaultPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 53 · prototype

```
UE_API class UEdGraphPin * UCustomizableObjectNodeExtensionDataVariation::GetDefaultPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521913)

<a id="sym-521925"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetVariationPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 54 · prototype

```
UE_API class UEdGraphPin * UCustomizableObjectNodeExtensionDataVariation::GetVariationPin(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521914)

<a id="sym-521926"></a>

## UCustomizableObjectNodeExtensionDataVariation::GetNumVariations

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExtensionDataVariation.h, строка 56 · prototype

```
UE_API int32 UCustomizableObjectNodeExtensionDataVariation::GetNumVariations() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521915)

<a id="sym-521927"></a>

## UCustomizableObjectNodeExternalPin::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 19 · function

```
void UCustomizableObjectNodeExternalPin::Serialize(FArchive & Ar)
```

AST · строки 19–24

```
21 Вызывает Super::Serialize(Ar)
23 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
```

<a id="sym-521928"></a>

## UCustomizableObjectNodeExternalPin::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 27 · function

```
void UCustomizableObjectNodeExternalPin::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 27–161

```
29 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
32 Если (GetLinkerCustomVersion(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::BeforeCustomVersionWasAdded)
34   Если (PinType.IsNone())
36     Записывает в PinType значение Pins[0]->PinType.PinCategory
41 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName)
43   Если (UEdGraphPin* Pin = FindPin(TEXT("Object")))
47     Если (PinType == UEdGraphSchema_CustomizableObject::PC_Object)
49       Записывает в Pin->PinName значение TEXT("Object")
50       Записывает в Pin->PinFriendlyName значение LOCTEXT("Object_Pin_Category", "Object")
52     Иначе
52       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Component)
54         Записывает в Pin->PinName значение TEXT("Component")
55         Записывает в Pin->PinFriendlyName значение LOCTEXT("Component_Pin_Category", "Component")
57       Иначе
57         Если (PinType == UEdGraphSchema_CustomizableObject::PC_MeshSection)
59           Записывает в Pin->PinName значение TEXT("Material")
60           Записывает в Pin->PinFriendlyName значение LOCTEXT("MeshSection_Pin_Category", "Mesh Section")
62         Иначе
62           Если (PinType == UEdGraphSchema_CustomizableObject::PC_Modifier)
64             Записывает в Pin->PinName значение TEXT("Modifier")
65             Записывает в Pin->PinFriendlyName значение LOCTEXT("Modifier_Pin_Category", "Modifier")
67           Иначе
67             Если (PinType == UEdGraphSchema_CustomizableObject::PC_Mesh)
69               Записывает в Pin->PinName значение TEXT("Mesh")
70               Записывает в Pin->PinFriendlyName значение LOCTEXT("Mesh_Pin_Category", "Mesh")
72             Иначе
72               Если (PinType == UEdGraphSchema_CustomizableObject::PC_Texture)
74                 Записывает в Pin->PinName значение TEXT("Texture")
75                 Записывает в Pin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
77               Иначе
77                 Если (PinType == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
79                   Записывает в Pin->PinName значение TEXT("PassThrough Texture")
80                   Записывает в Pin->PinFriendlyName значение LOCTEXT("PassThrough_Image_Pin_Category", "PassThrough Texture")
82                 Иначе
82                   Если (PinType == UEdGraphSchema_CustomizableObject::PC_Projector)
84                     Записывает в Pin->PinName значение TEXT("Projector")
85                     Записывает в Pin->PinFriendlyName значение LOCTEXT("Projector_Pin_Category", "Projector")
87                   Иначе
87                     Если (PinType == UEdGraphSchema_CustomizableObject::PC_GroupProjector)
89                       Записывает в Pin->PinName значение TEXT("Group Projector")
90                       Записывает в Pin->PinFriendlyName значение LOCTEXT("Group_Projector_Pin_Category", "Group Projector")
92                     Иначе
92                       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Color)
94                         Записывает в Pin->PinName значение TEXT("Color")
95                         Записывает в Pin->PinFriendlyName значение LOCTEXT("Color_Pin_Category", "Color")
97                       Иначе
97                         Если (PinType == UEdGraphSchema_CustomizableObject::PC_Float)
99                           Записывает в Pin->PinName значение TEXT("Float")
100                           Записывает в Pin->PinFriendlyName значение LOCTEXT("Float_Pin_Category", "Float")
102                         Иначе
102                           Если (PinType == UEdGraphSchema_CustomizableObject::PC_Bool)
104                             Записывает в Pin->PinName значение TEXT("Bool")
105                             Записывает в Pin->PinFriendlyName значение LOCTEXT("Bool_Pin_Category", "Bool")
107                           Иначе
107                             Если (PinType == UEdGraphSchema_CustomizableObject::PC_Enum)
109                               Записывает в Pin->PinName значение TEXT("Enum")
110                               Записывает в Pin->PinFriendlyName значение LOCTEXT("Enum_Pin_Category", "Enum")
112                             Иначе
112                               Если (PinType == UEdGraphSchema_CustomizableObject::PC_Stack)
114                                 Записывает в Pin->PinName значение TEXT("Stack")
115                                 Записывает в Pin->PinFriendlyName значение LOCTEXT("Stack_Pin_Category", "Stack")
117                               Иначе
117                                 Если (PinType == UEdGraphSchema_CustomizableObject::PC_Material)
119                                   Записывает в Pin->PinName значение TEXT("Material")
120                                   Записывает в Pin->PinFriendlyName значение LOCTEXT("Material_Asset_Pin_Category", "Material")
122                                 Иначе
122                                   Если (PinType == UEdGraphSchema_CustomizableObject::PC_Wildcard)
124                                     Записывает в Pin->PinName значение TEXT("Wildcard")
125                                     Записывает в Pin->PinFriendlyName значение LOCTEXT("Wildcard_Pin_Category", "Wildcard")
127                                   Иначе
127                                     Если (PinType == UEdGraphSchema_CustomizableObject::PC_PoseAsset)
129                                       Записывает в Pin->PinName значение TEXT("PoseAsset")
130                                       Записывает в Pin->PinFriendlyName значение LOCTEXT("Pose_Pin_Category", "PoseAsset")
132                                     Иначе
132                                       Если (PinType == UEdGraphSchema_CustomizableObject::PC_Transform)
134                                         Записывает в Pin->PinName значение TEXT("Transform")
135                                         Записывает в Pin->PinFriendlyName значение LOCTEXT("Transform_Pin_Category", "Transform")
137                                       Иначе
139                                         Объявляет — bool bPinTypeWasFound = false;
140                                         Перебор — for (const FRegisteredCustomizableObjectPinType& RegisteredCustomizableObjectPin : ICustomizableObjectModule::Get().GetExtendedPinTypes())
142                                           Если (RegisteredCustomizableObjectPin.PinType.Name == PinType)
144                                             Записывает в Pin->PinName значение RegisteredCustomizableObjectPin.PinType.Name
145                                             Записывает в Pin->PinFriendlyName значение RegisteredCustomizableObjectPin.PinType.DisplayName
146                                             Записывает в bPinTypeWasFound значение true
147                                             Выходит из ближайшего цикла или switch — break;
153                                         Если (!bPinTypeWasFound)
155                                           Записывает в Pin->PinName значение TEXT("Unknown")
156                                           Записывает в Pin->PinFriendlyName значение LOCTEXT("Unknown_Pin_Category", "Unknown")
```

<a id="sym-521929"></a>

## UCustomizableObjectNodeExternalPin::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 164 · function

```
void UCustomizableObjectNodeExternalPin::PostBackwardsCompatibleFixup()
```

AST · строки 164–176

```
166 Вызывает Super::PostBackwardsCompatibleFixup()
168 Если (UCustomizableObjectNodeExposePin* NodeExposePin = GetNodeExposePin())
170   Записывает в OnNameChangedDelegateHandle значение NodeExposePin->OnNameChangedDelegate.AddUObject(this, &Super::ReconstructNode)
171   Записывает в DestroyNodeDelegateHandle значение NodeExposePin->DestroyNodeDelegate.AddUObject(this, &Super::ReconstructNode)
175 Вызывает Super::ReconstructNode()
```

<a id="sym-521930"></a>

## UCustomizableObjectNodeExternalPin::SetExternalObjectNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 179 · function

```
void UCustomizableObjectNodeExternalPin::SetExternalObjectNodeId(FGuid Guid)
```

AST · строки 179–200

```
181 Вызывает PrePropagateConnectionChanged()
183 Если (UCustomizableObjectNodeExposePin* NodeExposePin = GetNodeExposePin())
185   Вызывает NodeExposePin->OnNameChangedDelegate.Remove(OnNameChangedDelegateHandle)
186   Вызывает NodeExposePin->DestroyNodeDelegate.Remove(DestroyNodeDelegateHandle)
189 Записывает в ExternalObjectNodeId значение Guid
191 Если (UCustomizableObjectNodeExposePin* NodeExposePin = GetNodeExposePin())
193   Записывает в OnNameChangedDelegateHandle значение NodeExposePin->OnNameChangedDelegate.AddUObject(this, &Super::ReconstructNode)
194   Записывает в DestroyNodeDelegateHandle значение NodeExposePin->DestroyNodeDelegate.AddUObject(this, &Super::ReconstructNode)
197 Вызывает Super::ReconstructNode()
199 Вызывает PropagateConnectionChanged()
```

<a id="sym-521931"></a>

## UCustomizableObjectNodeExternalPin::GetExternalPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 203 · function

```
UEdGraphPin * UCustomizableObjectNodeExternalPin::GetExternalPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 203–206

```
205 Возвращает Pins[0]
```

<a id="sym-521932"></a>

## UCustomizableObjectNodeExternalPin::GetNodeExposePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 209 · function

```
UCustomizableObjectNodeExposePin * UCustomizableObjectNodeExternalPin::GetNodeExposePin() const
```

AST · строки 209–212

```
211 Возвращает GetCustomizableObjectExternalNode<UCustomizableObjectNodeExposePin>(ExternalObject, ExternalObjectNodeId)
```

<a id="sym-521933"></a>

## UCustomizableObjectNodeExternalPin::PrePropagateConnectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 215 · function

```
void UCustomizableObjectNodeExternalPin::PrePropagateConnectionChanged()
```

AST · строки 215–218

```
217 Записывает в PropagatePreviousPin значение ReverseFollowPinArray(*GetExternalPin())
```

<a id="sym-521934"></a>

## UCustomizableObjectNodeExternalPin::PropagateConnectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 221 · function

```
void UCustomizableObjectNodeExternalPin::PropagateConnectionChanged()
```

AST · строки 221–229

```
224 Вызывает PropagatePreviousPin.Append(ReverseFollowPinArray(*GetExternalPin()))
225 Вызывает NodePinConnectionListChanged(PropagatePreviousPin)
228 Вызывает NodePinConnectionListChanged(FollowOutputPinArray(*GetExternalPin()))
```

<a id="sym-521935"></a>

## UCustomizableObjectNodeExternalPin::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 232 · function

```
void UCustomizableObjectNodeExternalPin::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 232–241

```
234 Объявляет — UEdGraphPin* OutputPin = CustomCreatePin(EGPD_Output, PinType);
235 Объявляет — const bool bIsArrayPinCategory = PinType == UEdGraphSchema_CustomizableObject::PC_GroupProjector;
236 Если (bIsArrayPinCategory)
238   Записывает в OutputPin->PinType.ContainerType значение EPinContainerType::Array
```

<a id="sym-521936"></a>

## UCustomizableObjectNodeExternalPin::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 244 · function

```
FText UCustomizableObjectNodeExternalPin::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 244–263

```
246 Объявляет — const FText PinTypeName = UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(PinType);
248 Если (TitleType == ENodeTitleType::ListView || !ExternalObject)
250   Возвращает FText::Format(LOCTEXT("External_Pin_Title", "{0} Import"), PinTypeName)
252 Иначе
254   Если (const UCustomizableObjectNodeExposePin* ExportNode = GetNodeExposePin())
256     Возвращает FText::Format(LOCTEXT("External_Pin_ExportNode_Title", "{0}\n{1} Import"), FText::FromString(*ExportNode->GetNodeName()), PinTypeName)
258   Иначе
260     Возвращает FText::Format(LOCTEXT("External_Pin_ExternalObject_Title", "{0}\n{1} Import"), FText::FromString(ExternalObject->GetName()), PinTypeName)
```

<a id="sym-521937"></a>

## UCustomizableObjectNodeExternalPin::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 266 · function

```
FLinearColor UCustomizableObjectNodeExternalPin::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами PinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(PinType)
```

<a id="sym-521938"></a>

## UCustomizableObjectNodeExternalPin::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 272 · function

```
FText UCustomizableObjectNodeExternalPin::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Import_Pin_Tooltip", "Make use of a value defined elsewhere in this Customizable Object hierarchy.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает LOCTEXT("Import_Pin_Tooltip", "Make use of a value defined elsewhere in this Customizable Object hierarchy.")
```

<a id="sym-521939"></a>

## UCustomizableObjectNodeExternalPin::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 277 · function

```
bool UCustomizableObjectNodeExternalPin::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

AST · строки 277–286

```
280 Записывает в bOutArePinsCompatible значение Super::CanConnect(InOwnedInputPin, InOutputPin, bOutIsOtherNodeBlocklisted, bOutArePinsCompatible)
283 Записывает в bOutIsOtherNodeBlocklisted значение Cast<UCustomizableObjectNodeExposePin>(InOutputPin->GetOwningNode()) != nullptr
285 Возвращает bOutArePinsCompatible && !bOutIsOtherNodeBlocklisted
```

<a id="sym-521940"></a>

## UCustomizableObjectNodeExternalPin::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 289 · function

```
void UCustomizableObjectNodeExternalPin::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

AST · строки 289–298

```
291 Вызывает Super::ReconstructNode(RemapPinsMode)
293 Если (!ExternalObject)
295   Записывает в ExternalObject значение Cast<UCustomizableObject>(GetOutermostObject())
296   Записывает в ExternalObjectNodeId значение FGuid()
```

<a id="sym-521941"></a>

## UCustomizableObjectNodeExternalPin::BeginPostDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 301 · function

```
void UCustomizableObjectNodeExternalPin::BeginPostDuplicate(bool bDuplicateForPIE)
```

AST · строки 301–312

```
303 Вызывает Super::BeginPostDuplicate(bDuplicateForPIE)
305 Если (ExternalObjectNodeId.IsValid())
307   Если (UCustomizableObjectGraph* CEdGraph = Cast<UCustomizableObjectGraph>(GetGraph()))
309     Записывает в ExternalObjectNodeId значение CEdGraph->RequestNotificationForNodeIdChange(ExternalObjectNodeId, NodeGuid)
```

<a id="sym-521942"></a>

## UCustomizableObjectNodeExternalPin::UpdateReferencedNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 315 · function

```
void UCustomizableObjectNodeExternalPin::UpdateReferencedNodeId(const FGuid & NewGuid)
```

Выполняет присваивание ExternalObjectNodeId из NewGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в ExternalObjectNodeId значение NewGuid
```

<a id="sym-521943"></a>

## UCustomizableObjectNodeExternalPin::PreEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 321 · function

```
void UCustomizableObjectNodeExternalPin::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 321–332

```
323 Вызывает Super::PreEditChange(PropertyAboutToChange)
325 Если (PropertyAboutToChange)
327   Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeExternalPin, ExternalObject))
329     Вызывает PrePropagateConnectionChanged()
```

<a id="sym-521944"></a>

## UCustomizableObjectNodeExternalPin::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 335 · function

```
void UCustomizableObjectNodeExternalPin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 335–346

```
337 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
339 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
341   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeExternalPin, ExternalObject))
343     Вызывает PropagateConnectionChanged()
```

<a id="sym-521945"></a>

## UCustomizableObjectNodeExternalPin::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.cpp, строка 349 · function

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeExternalPin::CreateRemapPinsDefault() const
```

AST · строки 349–352

```
351 Возвращает NewObject<UCustomizableObjectNodeRemapPinsByPosition>()
```

<a id="sym-521946"></a>

## UCustomizableObjectNodeExternalPin::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 27 · prototype

```
void UCustomizableObjectNodeExternalPin::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0522.md#sym-521927)

Комментарий исходника

```
UObject interface.
```

<a id="sym-521947"></a>

## UCustomizableObjectNodeExternalPin::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 30 · prototype

```
FText UCustomizableObjectNodeExternalPin::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521936)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-521948"></a>

## UCustomizableObjectNodeExternalPin::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 31 · prototype

```
FLinearColor UCustomizableObjectNodeExternalPin::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521937)

<a id="sym-521949"></a>

## UCustomizableObjectNodeExternalPin::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 32 · prototype

```
FText UCustomizableObjectNodeExternalPin::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521938)

<a id="sym-521950"></a>

## UCustomizableObjectNodeExternalPin::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 35 · prototype

```
void UCustomizableObjectNodeExternalPin::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521928)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521951"></a>

## UCustomizableObjectNodeExternalPin::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 36 · prototype

```
void UCustomizableObjectNodeExternalPin::PostBackwardsCompatibleFixup()
```

[Разбор связанной реализации](symbols-0522.md#sym-521929)

<a id="sym-521952"></a>

## UCustomizableObjectNodeExternalPin::BeginPostDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 37 · prototype

```
void UCustomizableObjectNodeExternalPin::BeginPostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0522.md#sym-521941)

<a id="sym-521953"></a>

## UCustomizableObjectNodeExternalPin::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 38 · prototype

```
bool UCustomizableObjectNodeExternalPin::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521939)

<a id="sym-521954"></a>

## UCustomizableObjectNodeExternalPin::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 39 · prototype

```
void UCustomizableObjectNodeExternalPin::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521940)

<a id="sym-521955"></a>

## UCustomizableObjectNodeExternalPin::UpdateReferencedNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 40 · prototype

```
void UCustomizableObjectNodeExternalPin::UpdateReferencedNodeId(const FGuid & NewGuid)
```

[Разбор связанной реализации](symbols-0522.md#sym-521942)

<a id="sym-521956"></a>

## UCustomizableObjectNodeExternalPin::PreEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 41 · prototype

```
void UCustomizableObjectNodeExternalPin::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0522.md#sym-521943)

<a id="sym-521957"></a>

## UCustomizableObjectNodeExternalPin::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 42 · prototype

```
void UCustomizableObjectNodeExternalPin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521944)

<a id="sym-521958"></a>

## UCustomizableObjectNodeExternalPin::SetExternalObjectNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 47 · prototype

```
void UCustomizableObjectNodeExternalPin::SetExternalObjectNodeId(FGuid Guid)
```

[Разбор связанной реализации](symbols-0522.md#sym-521930)

Комментарий исходника

```
Set the linked Node Expose Pin node guid.
```

<a id="sym-521959"></a>

## UCustomizableObjectNodeExternalPin::GetExternalPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 50 · prototype

```
UEdGraphPin * UCustomizableObjectNodeExternalPin::GetExternalPin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521931)

Комментарий исходника

```
Return the external pin. Can return nullptr.
```

<a id="sym-521960"></a>

## UCustomizableObjectNodeExternalPin::GetNodeExposePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 53 · prototype

```
UCustomizableObjectNodeExposePin * UCustomizableObjectNodeExternalPin::GetNodeExposePin() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521932)

Комментарий исходника

```
Return the linked Expose Pin node. Return nullptr if not set.
```

<a id="sym-521961"></a>

## UCustomizableObjectNodeExternalPin::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 57 · prototype

```
void UCustomizableObjectNodeExternalPin::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521935)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521962"></a>

## UCustomizableObjectNodeExternalPin::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 58 · prototype

```
UCustomizableObjectNodeRemapPins * UCustomizableObjectNodeExternalPin::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521945)

<a id="sym-521963"></a>

## UCustomizableObjectNodeExternalPin::PrePropagateConnectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 61 · prototype

```
void UCustomizableObjectNodeExternalPin::PrePropagateConnectionChanged()
```

[Разбор связанной реализации](symbols-0522.md#sym-521933)

<a id="sym-521964"></a>

## UCustomizableObjectNodeExternalPin::PropagateConnectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPin.h, строка 62 · prototype

```
void UCustomizableObjectNodeExternalPin::PropagateConnectionChanged()
```

[Разбор связанной реализации](symbols-0522.md#sym-521934)

<a id="sym-521965"></a>

## FCustomizableObjectNodeExternalPinDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeExternalPinDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectNodeExternalPinDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable( new FCustomizableObjectNodeExternalPinDetails )
```

<a id="sym-521966"></a>

## FCustomizableObjectNodeExternalPinDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.cpp, строка 26 · function

```
void FCustomizableObjectNodeExternalPinDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–102

```
28 Вызывает FCustomizableObjectNodeDetails::CustomizeDetails(DetailBuilder)
30 Записывает в Node значение nullptr
32 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
33 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
35   Записывает в Node значение Cast<UCustomizableObjectNodeExternalPin>(DetailsView->GetSelectedObjects()[0].Get())
38 Объявляет — IDetailCategoryBuilder& StatesCategory = DetailBuilder.EditCategory("States");
39 Объявляет — IDetailCategoryBuilder& ExternalCategory = DetailBuilder.EditCategory("ExternalObject");
41 Если (Node)
43   Вызывает DetailBuilder.HideProperty("ExternalObjectNodeId")
44   Вызывает DetailBuilder.HideProperty("ExternalObject")
45   Вызывает GroupNodeComboBoxOptions.Empty()
47   Операция — ExternalCategory.AddCustomRow(LOCTEXT("FCustomizableObjectNodeExternalPinDetails", "Blocks")) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UCustomizableObject::StaticClass()) .OnObjectChanged(this, &FCustomizableObjectNodeExternalPinDetails::ParentObjectSelectionChanged) .ObjectPath(Node->ExternalObject->GetPathName()) .ForceVolatile(true) ]
56   Если (Node->ExternalObject)
58     Объявляет — const UCustomizableObjectNodeExposePin* SelectedNodeExposePin = Node->GetNodeExposePin();
60     Объявляет — TArray<UCustomizableObjectNodeExposePin*> GroupNodes;
61     Вызывает Node->ExternalObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeExposePin>(GroupNodes)
63     Объявляет — TSharedPtr<FString> ItemToSelect;
65     Перебор — for (const UCustomizableObjectNodeExposePin* GroupNode : GroupNodes)
67       Если (Node->PinType == GroupNode->PinType)
69         Вызывает GroupNodeComboBoxOptions.Add(MakeShareable(new FString(GroupNode->GetNodeName())))
71         Если (SelectedNodeExposePin == GroupNode)
73           Записывает в ItemToSelect значение GroupNodeComboBoxOptions.Last()
78     Вызывает GroupNodeComboBoxOptions.Sort(CompareNames)
80     Операция — ExternalCategory.AddCustomRow(LOCTEXT("FCustomizableObjectNodeExternalPinDetails", "Blocks")) [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SNew(STextComboBox) .OptionsSource(&GroupNodeComboBoxOptions) .InitiallySelectedItem(ItemToSelect) .OnSelectionChanged(this, &FCustomizableObjectNodeExternalPinDetails::OnGroupNodeComboBoxSelectionChanged) ] ]
94 Иначе
96   Операция — StatesCategory.AddCustomRow( LOCTEXT("Node","Node") ) [ SNew( STextBlock ) .Text( LOCTEXT( "Node not found", "Node not found" ) ) ]
```

<a id="sym-521967"></a>

## FCustomizableObjectNodeExternalPinDetails::ParentObjectSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.cpp, строка 105 · function

```
void FCustomizableObjectNodeExternalPinDetails::ParentObjectSelectionChanged(const FAssetData & AssetData)
```

AST · строки 105–113

```
107 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangedImportPinCustomizableObjectTransaction", "Changed Import Pin Customizable Object"));
108 Вызывает Node->Modify()
109 Записывает в Node->ExternalObject значение Cast<UCustomizableObject>(UE::Mutable::Private::LoadObject(AssetData))
110 Вызывает Node->SetExternalObjectNodeId(FGuid())
112 Вызывает RefreshDetails()
```

<a id="sym-521968"></a>

## FCustomizableObjectNodeExternalPinDetails::OnGroupNodeComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.cpp, строка 116 · function

```
void FCustomizableObjectNodeExternalPinDetails::OnGroupNodeComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 116–135

```
118 Если (Node->ExternalObject)
120   Объявляет — TArray<UCustomizableObjectNodeExposePin*> GroupNodes;
121   Вызывает Node->ExternalObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeExposePin>(GroupNodes)
123   Перебор — for (UCustomizableObjectNodeExposePin* NodeExposePin: GroupNodes)
125     Если (Node->PinType == NodeExposePin->PinType && *Selection == NodeExposePin->GetNodeName())
128       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangedImportPinNodeTransaction", "Changed Import Pin Node"));
129       Вызывает Node->Modify()
130       Вызывает Node->SetExternalObjectNodeId(NodeExposePin->NodeGuid)
131       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-521969"></a>

## FCustomizableObjectNodeExternalPinDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeExternalPinDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0522.md#sym-521965)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-521970"></a>

## FCustomizableObjectNodeExternalPinDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.h, строка 23 · prototype

```
void FCustomizableObjectNodeExternalPinDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0522.md#sym-521966)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-521971"></a>

## FCustomizableObjectNodeExternalPinDetails::ParentObjectSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.h, строка 31 · prototype

```
void FCustomizableObjectNodeExternalPinDetails::ParentObjectSelectionChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0522.md#sym-521967)

<a id="sym-521972"></a>

## FCustomizableObjectNodeExternalPinDetails::OnGroupNodeComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeExternalPinDetails.h, строка 33 · prototype

```
void FCustomizableObjectNodeExternalPinDetails::OnGroupNodeComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0522.md#sym-521968)

<a id="sym-521973"></a>

## UCustomizableObjectNodeFloatArithmeticOp::UCustomizableObjectNodeFloatArithmeticOp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.cpp, строка 15 · function

```
UCustomizableObjectNodeFloatArithmeticOp::UCustomizableObjectNodeFloatArithmeticOp()
```

AST · строки 15–19

```
16 Инициализирует — : Super()
18 Записывает в Operation значение EFloatArithmeticOperation::E_Add
```

<a id="sym-521974"></a>

## UCustomizableObjectNodeFloatArithmeticOp::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.cpp, строка 22 · function

```
void UCustomizableObjectNodeFloatArithmeticOp::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 22–27

```
24 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("A"), LOCTEXT("A", "A"))
25 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("B"), LOCTEXT("B", "B"))
26 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Result"), LOCTEXT("Result", "Result"))
```

<a id="sym-521975"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.cpp, строка 30 · function

```
FText UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 30–46

```
32 Если (TitleType == ENodeTitleType::ListView)
34   Возвращает LOCTEXT("Float_Arithmetic_Operation", "Float Arithmetic Operation")
37 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/CustomizableObjectEditor.EFloatArithmeticOperation"), EFindObjectFlags::ExactClass);
39 Если (!EnumPtr)
41   Возвращает FText::FromString(FString("Float Operation"))
44 Объявляет — const int32 index = EnumPtr->GetIndexByValue((int32)Operation);
45 Возвращает EnumPtr->GetDisplayNameTextByIndex(index)
```

<a id="sym-521976"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.cpp, строка 49 · function

```
FLinearColor UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Float)
```

<a id="sym-521977"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.cpp, строка 55 · function

```
FText UCustomizableObjectNodeFloatArithmeticOp::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Float_Arithmetic_Tooltip", "Perform an arithmetic operation between two floats.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("Float_Arithmetic_Tooltip", "Perform an arithmetic operation between two floats.")
```

<a id="sym-521978"></a>

## UCustomizableObjectNodeFloatArithmeticOp::UCustomizableObjectNodeFloatArithmeticOp

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 34 · prototype

```
UE_API UCustomizableObjectNodeFloatArithmeticOp::UCustomizableObjectNodeFloatArithmeticOp()
```

[Разбор связанной реализации](symbols-0522.md#sym-521973)

<a id="sym-521979"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 37 · prototype

```
UE_API FText UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521975)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-521980"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 38 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeFloatArithmeticOp::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521976)

<a id="sym-521981"></a>

## UCustomizableObjectNodeFloatArithmeticOp::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 39 · prototype

```
UE_API FText UCustomizableObjectNodeFloatArithmeticOp::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521977)

<a id="sym-521982"></a>

## UCustomizableObjectNodeFloatArithmeticOp::ShouldOverridePinNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 40 · function

```
bool UCustomizableObjectNodeFloatArithmeticOp::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-521983"></a>

## UCustomizableObjectNodeFloatArithmeticOp::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 43 · prototype

```
UE_API void UCustomizableObjectNodeFloatArithmeticOp::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521974)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-521984"></a>

## UCustomizableObjectNodeFloatArithmeticOp::XPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 46 · function

```
UEdGraphPin * UCustomizableObjectNodeFloatArithmeticOp::XPin() const
```

AST · строки 46–49

```
48 Возвращает FindPin(TEXT("A"))
```

<a id="sym-521985"></a>

## UCustomizableObjectNodeFloatArithmeticOp::YPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 52 · function

```
UEdGraphPin * UCustomizableObjectNodeFloatArithmeticOp::YPin() const
```

AST · строки 52–55

```
54 Возвращает FindPin(TEXT("B"))
```

<a id="sym-521986"></a>

## UCustomizableObjectNodeFloatArithmeticOp::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatArithmeticOp.h, строка 61 · function

```
bool UCustomizableObjectNodeFloatArithmeticOp::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-521987"></a>

## UCustomizableObjectNodeFloatConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 22 · function

```
void UCustomizableObjectNodeFloatConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

Передаёт управление CustomCreatePin с аргументами EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Float. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Float)
```

<a id="sym-521988"></a>

## UCustomizableObjectNodeFloatConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 28 · function

```
FText UCustomizableObjectNodeFloatConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Float_Constant", "Float". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Float_Constant", "Float")
```

<a id="sym-521989"></a>

## UCustomizableObjectNodeFloatConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 34 · function

```
FLinearColor UCustomizableObjectNodeFloatConstant::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Float)
```

<a id="sym-521990"></a>

## UCustomizableObjectNodeFloatConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 40 · function

```
FText UCustomizableObjectNodeFloatConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Float_Constant_Tooltip", "Define a rational number that does not change at runtime.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("Float_Constant_Tooltip", "Define a rational number that does not change at runtime.")
```

<a id="sym-521991"></a>

## UCustomizableObjectNodeFloatConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 46 · function

```
void UCustomizableObjectNodeFloatConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 46–58

```
48 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
50 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
52   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
54     Записывает в Pin->PinName значение TEXT("Float")
55     Записывает в Pin->PinFriendlyName значение LOCTEXT("Float_Pin_Category", "Float")
```

<a id="sym-521992"></a>

## UCustomizableObjectNodeFloatConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 60 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeFloatConstant::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeFloatConstant, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SNew(SGraphNodeFloatConstant, this)
```

<a id="sym-521993"></a>

## SGraphNodeFloatConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 68 · function

```
void SGraphNodeFloatConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 68–75

```
70 Записывает в NodeFloatConstant значение Cast< UCustomizableObjectNodeFloatConstant >(InGraphNode)
72 Записывает в WidgetStyle значение FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")
74 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-521994"></a>

## SGraphNodeFloatConstant::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 78 · function

```
void SGraphNodeFloatConstant::UpdateGraphNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-521995"></a>

## SGraphNodeFloatConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 84 · function

```
void SGraphNodeFloatConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 84–108

```
87 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeFloatConstant::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-521996"></a>

## SGraphNodeFloatConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 111 · function

```
void SGraphNodeFloatConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 111–115

```
113 Записывает в NodeFloatConstant->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
114 Вызывает UpdateGraphNode()
```

<a id="sym-521997"></a>

## SGraphNodeFloatConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 118 · function

```
ECheckBoxState SGraphNodeFloatConstant::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeFloatConstant->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 118–121

```
120 Возвращает NodeFloatConstant->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-521998"></a>

## SGraphNodeFloatConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 124 · function

```
const FSlateBrush * SGraphNodeFloatConstant::GetExpressionPreviewArrow() const
```

AST · строки 124–127

```
126 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeFloatConstant->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-521999"></a>

## SGraphNodeFloatConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 130 · function

```
void SGraphNodeFloatConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 130–160

```
132 Операция — MainBox->AddSlot() .AutoHeight() .Padding(10.0f, 0.0f, 10.0f, 10.0f) [ SNew(SHorizontalBox) .Visibility(NodeFloatConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FloatValueText", "Float Value:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f,0.0f,0.0f,0.0f) [ SNew(SSpinBox<float>) .MinDesiredWidth(60.0f) .Value_Lambda([this]() {return NodeFloatConstant->Value; }) .OnValueChanged(this,&SGraphNodeFloatConstant::OnSpinBoxValueChanged) .OnValueCommitted(this,&SGraphNodeFloatConstant::OnSpinBoxValueCommitted) .Style(&WidgetStyle) .Delta(0.001f) ] ]
```

<a id="sym-522000"></a>

## SGraphNodeFloatConstant::CreateBelowPinControls::__anon28beb6080102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeFloatConstant.cpp, строка 153 · function

```
SGraphNodeFloatConstant::CreateBelowPinControls::__anon28beb6080102()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает NodeFloatConstant->Value
```

