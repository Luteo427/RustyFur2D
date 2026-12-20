# Записи 895001–896000

[По модулям](README.md) · [Предыдущий том](symbols-0895.md) · [Следующий том](symbols-0897.md)

<a id="sym-895001"></a>

## SRCProtocolMaskButton::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 79 · prototype

```
ECheckBoxState SRCProtocolMaskButton::IsMaskEnabled() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894991)

Комментарий исходника

```
Retrieves the state of the mask.
```

<a id="sym-895002"></a>

## SRCProtocolMaskButton::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskButton.h, строка 84 · prototype

```
void SRCProtocolMaskButton::SetMaskEnabled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0895.md#sym-894992)

Комментарий исходника

```
Handles masked state.
```

<a id="sym-895003"></a>

## FRemoteControlProtocolMasking::GetStructsToMaskingTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskTriplet.cpp, строка 14 · function

```
const TMap<UScriptStruct *,EMaskingType> & FRemoteControlProtocolMasking::GetStructsToMaskingTypes()
```

Границы Ctags · строки 14–27

```
16 Объявляет — static TMap<UScriptStruct*, EMaskingType> StructsToMaskingTypes = { { TBaseStructure<FColor>::Get(), EMaskingType::Color } , { TBaseStructure<FLinearColor>::Get(), EMaskingType::Color } , { TBaseStructure<FRotator>::Get(), EMaskingType::Rotator } , { TBaseStructure<FVector>::Get(), EMaskingType::Vector } , { TBaseStructure<FIntVector>::Get(), EMaskingType::Vector } , { TBaseStructure<FVector4>::Get(), EMaskingType::Quat } , { TBaseStructure<FIntVector4>::Get(), EMaskingType::Quat } , { TBaseStructure<FQuat>::Get(), EMaskingType::Quat } };
26 Возвращает StructsToMaskingTypes
```

<a id="sym-895004"></a>

## FRemoteControlProtocolMasking::GetOptionalMaskStructs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskTriplet.cpp, строка 29 · function

```
const TSet<UScriptStruct * > & FRemoteControlProtocolMasking::GetOptionalMaskStructs()
```

Границы Ctags · строки 29–40

```
31 Объявляет — static TSet<UScriptStruct*> OptionalMaskStructs = { TBaseStructure<FLinearColor>::Get(), TBaseStructure<FColor>::Get(), TBaseStructure<FVector4>::Get(), TBaseStructure<FQuat>::Get(), TBaseStructure<FIntVector4>::Get() };
39 Возвращает OptionalMaskStructs
```

<a id="sym-895005"></a>

## SRCProtocolMaskTriplet::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskTriplet.cpp, строка 42 · function

```
void SRCProtocolMaskTriplet::Construct(const FArguments & InArgs)
```

AST · строки 42–157

```
44 Записывает в WidgetStyle значение &FProtocolPanelStyle::Get()->GetWidgetStyle<FProtocolWidgetStyle>("ProtocolsPanel.Widgets.Mask")
46 Записывает в MaskingType значение InArgs._MaskingType
48 Объявляет — const bool bCanBeMasked = InArgs._CanBeMasked.Get(false);
50 Объявляет — TSharedPtr<SWidget> ContentWidget = SNullWidget::NullWidget;
52 Если (bCanBeMasked)
54   Объявляет — TSharedPtr<SHorizontalBox> ContentHBox;
56   Объявляет — const FText MaskALabel = GetMaskLabel(EMasking::Bits::ETM_A);
57   Объявляет — const FText MaskBLabel = GetMaskLabel(EMasking::Bits::ETM_B);
58   Объявляет — const FText MaskCLabel = GetMaskLabel(EMasking::Bits::ETM_C);
60   Записывает в ContentWidget значение SNew(SBorder) // Foreground Border .BorderImage(&WidgetStyle->ContentAreaBrushDark) [ SAssignNew(ContentHBox, SHorizontalBox) // Mask A +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SAssignNew(MaskA, SRCProtocolMaskButton) .MaskBit(InArgs._MaskA) .MaskColor(FLinearColor::Red) .DefaultLabel(MaskALabel) .IsMasked(this, &SRCProtocolMaskTriplet::IsMaskEnabled) .OnMasked(this, &SRCProtocolMaskTriplet::SetMaskEnabled) ] // Spacer +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] // Mask B +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SAssignNew(MaskB, SRCProtocolMaskButton) .MaskBit(InArgs._MaskB) .MaskColor(FLinearColor::Green) .DefaultLabel(MaskBLabel) .IsMasked(this, &SRCProtocolMaskTriplet::IsMaskEnabled) .OnMasked(this, &SRCProtocolMaskTriplet::SetMaskEnabled) ] // Spacer +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] // Mask C +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SAssignNew(MaskC, SRCProtocolMaskButton) .MaskBit(InArgs._MaskC) .MaskColor(FLinearColor::Blue) .DefaultLabel(MaskCLabel) .IsMasked(this, &SRCProtocolMaskTriplet::IsMaskEnabled) .OnMasked(this, &SRCProtocolMaskTriplet::SetMaskEnabled) ] ]
119   Если (InArgs._EnableOptionalMask && ContentHBox.IsValid())
121     Объявляет — const FText MaskDLabel = GetMaskLabel(EMasking::Bits::ETM_D);
124     Операция — ContentHBox->AddSlot() .FillWidth(1.f) [ SNew(SSpacer) ]
131     Операция — ContentHBox->AddSlot() .AutoWidth() .Padding(2.f, 0.f) [ SAssignNew(MaskD, SRCProtocolMaskButton) .MaskBit(InArgs._OptionalMask) .MaskColor(FLinearColor::White) .DefaultLabel(MaskDLabel) .IsMasked(this, &SRCProtocolMaskTriplet::IsMaskEnabled) .OnMasked(this, &SRCProtocolMaskTriplet::SetMaskEnabled) ]
146 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(bCanBeMasked ? &WidgetStyle->ContentAreaBrush : FAppStyle::Get().GetBrush("NoBorder")) .HAlign(HAlign_Center) .Padding(2.f) .Content() [ ContentWidget.ToSharedRef() ] )
156 Вызывает LoadMasks()
```

<a id="sym-895006"></a>

## SRCProtocolMaskTriplet::GetMaskLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskTriplet.cpp, строка 159 · function

```
FText SRCProtocolMaskTriplet::GetMaskLabel(EMasking::Bits InMaskBitName) const
```

AST · строки 159–227

```
161 Объявляет — FText MaskLabel = FText::GetEmpty();
163 Выбор ветви — switch (MaskingType)
165   Ветка EMaskingType::Rotator
166   Ветка EMaskingType::Vector
167   Ветка EMaskingType::Quat
169     Выбор ветви — switch (InMaskBitName)
171       Ветка EMasking::Bits::ETM_A
172         Записывает в MaskLabel значение LOCTEXT("MaskXLabel", "X")
173         Выходит из ближайшего цикла или switch — break;
174       Ветка EMasking::Bits::ETM_B
175         Записывает в MaskLabel значение LOCTEXT("MaskYLabel", "Y")
176         Выходит из ближайшего цикла или switch — break;
177       Ветка EMasking::Bits::ETM_C
178         Записывает в MaskLabel значение LOCTEXT("MaskZLabel", "Z")
179         Выходит из ближайшего цикла или switch — break;
180       Ветка EMasking::Bits::ETM_D
181         Записывает в MaskLabel значение LOCTEXT("MaskWLabel", "W")
182         Выходит из ближайшего цикла или switch — break;
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EMaskingType::Polar
188     Выбор ветви — switch (InMaskBitName)
190       Ветка EMasking::Bits::ETM_A
191         Записывает в MaskLabel значение LOCTEXT("MaskILabel", "U")
192         Выходит из ближайшего цикла или switch — break;
193       Ветка EMasking::Bits::ETM_B
194         Записывает в MaskLabel значение LOCTEXT("MaskJLabel", "V")
195         Выходит из ближайшего цикла или switch — break;
196       Ветка EMasking::Bits::ETM_C
197         Записывает в MaskLabel значение LOCTEXT("MaskKLabel", "W")
198         Выходит из ближайшего цикла или switch — break;
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EMaskingType::Color
204     Выбор ветви — switch (InMaskBitName)
206       Ветка EMasking::Bits::ETM_A
207         Записывает в MaskLabel значение LOCTEXT("MaskRLabel", "R")
208         Выходит из ближайшего цикла или switch — break;
209       Ветка EMasking::Bits::ETM_B
210         Записывает в MaskLabel значение LOCTEXT("MaskGLabel", "G")
211         Выходит из ближайшего цикла или switch — break;
212       Ветка EMasking::Bits::ETM_C
213         Записывает в MaskLabel значение LOCTEXT("MaskBLabel", "B")
214         Выходит из ближайшего цикла или switch — break;
215       Ветка EMasking::Bits::ETM_D
216         Записывает в MaskLabel значение LOCTEXT("MaskALabel", "A")
217         Выходит из ближайшего цикла или switch — break;
220     Выходит из ближайшего цикла или switch — break;
221   Ветка EMaskingType::Unsupported
222     Вызывает check(false)
223     Выходит из ближайшего цикла или switch — break;
226 Возвращает MaskLabel
```

<a id="sym-895007"></a>

## SRCProtocolMaskTriplet::LoadMasks

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCProtocolMaskTriplet.cpp, строка 229 · function

```
void SRCProtocolMaskTriplet::LoadMasks()
```

AST · строки 229–253

```
232 Объявляет — constexpr bool bSoftToggle = true;
234 Если (MaskA.IsValid() && MaskA->IsMasked())
236   Вызывает MaskA->ToggleMaskedState(bSoftToggle)
239 Если (MaskB.IsValid() && MaskB->IsMasked())
241   Вызывает MaskB->ToggleMaskedState(bSoftToggle)
244 Если (MaskC.IsValid() && MaskC->IsMasked())
246   Вызывает MaskC->ToggleMaskedState(bSoftToggle)
249 Если (MaskD.IsValid() && MaskD->IsMasked())
251   Вызывает MaskD->ToggleMaskedState(bSoftToggle)
```

<a id="sym-895008"></a>

## UE::RemoteControlProtocolWidgets::Private::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.cpp, строка 11 · function

```
EMaskingType UE::RemoteControlProtocolWidgets::Private::GetMaskingType(const UScriptStruct * InPropertyStruct)
```

AST · строки 11–18

```
13 Если (const EMaskingType* FoundMaskingType = FRemoteControlProtocolMasking::GetStructsToMaskingTypes().Find(InPropertyStruct))
15   Возвращает *FoundMaskingType
17 Возвращает EMaskingType::Unsupported
```

<a id="sym-895009"></a>

## SRCSignatureProtocolMaskProperty::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.cpp, строка 21 · function

```
void SRCSignatureProtocolMaskProperty::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InMaskPropertyHandle,TConstArrayView<const FRCSignatureProtocolAction * > InProtocolActions)
```

AST · строки 21–65

```
25 Объявляет — using namespace UE::RemoteControlProtocolWidgets;
27 Записывает в MaskPropertyHandle значение InMaskPropertyHandle
31 Объявляет — const UScriptStruct* PropertyStruct = nullptr;
32 Перебор — for (const FRCSignatureProtocolAction* Action : InProtocolActions)
34   Если (!Action)
36     Переходит к следующей итерации — continue;
39   Объявляет — const UScriptStruct* CurrentStruct = Action->GetPropertyStruct();
40   Если (!PropertyStruct)
42     Записывает в PropertyStruct значение CurrentStruct
46   Если (PropertyStruct != CurrentStruct)
48     Записывает в PropertyStruct значение nullptr
49     Выходит из ближайшего цикла или switch — break;
53 Если (PropertyStruct)
55   Вызывает SRCProtocolMaskTriplet::Construct(SRCProtocolMaskTriplet::FArguments() .MaskA(ERCMask::MaskA) .MaskB(ERCMask::MaskB) .MaskC(ERCMask::MaskC) .OptionalMask(ERCMask::MaskD) .MaskingType(Private::GetMaskingType(PropertyStruct)) .CanBeMasked(IRemoteControlModule::Get().SupportsMasking(PropertyStruct)) .EnableOptionalMask(FRemoteControlProtocolMasking::GetOptionalMaskStructs().Contains(PropertyStruct)) )
```

<a id="sym-895010"></a>

## SRCSignatureProtocolMaskProperty::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.cpp, строка 67 · function

```
ECheckBoxState SRCSignatureProtocolMaskProperty::IsMaskEnabled(ERCMask InMaskBit) const
```

AST · строки 67–81

```
69 Если (!MaskPropertyHandle.IsValid())
71   Возвращает ECheckBoxState::Unchecked
74 Объявляет — uint8 MaskValue = 0;
75 Если (MaskPropertyHandle->GetValue(MaskValue) != FPropertyAccess::Success)
77   Возвращает ECheckBoxState::Unchecked
80 Возвращает MaskValue & static_cast<uint8>(InMaskBit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-895011"></a>

## SRCSignatureProtocolMaskProperty::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.cpp, строка 83 · function

```
void SRCSignatureProtocolMaskProperty::SetMaskEnabled(ECheckBoxState InNewState,ERCMask InNewMaskBit)
```

AST · строки 83–106

```
85 Если (InNewState == ECheckBoxState::Undetermined || !MaskPropertyHandle.IsValid())
87   Завершает вызов без значения
90 Объявляет — uint8 MaskValue = 0;
91 Если (MaskPropertyHandle->GetValue(MaskValue) != FPropertyAccess::Success)
93   Завершает вызов без значения
96 Если (InNewState == ECheckBoxState::Checked)
98   Обновляет MaskValue операцией |= с static_cast<uint8>(InNewMaskBit)
100 Иначе
102   Обновляет MaskValue операцией &= с ~static_cast<uint8>(InNewMaskBit)
105 Вызывает MaskPropertyHandle->SetValue(MaskValue)
```

<a id="sym-895012"></a>

## SRCSignatureProtocolMaskProperty::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.h, строка 13 · function

```
SRCSignatureProtocolMaskProperty::SLATE_BEGIN_ARGS(SRCSignatureProtocolMaskProperty)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-895013"></a>

## SRCSignatureProtocolMaskProperty::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.h, строка 14 · prototype

```
SRCSignatureProtocolMaskProperty::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895014"></a>

## SRCSignatureProtocolMaskProperty::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.h, строка 22 · prototype

```
ECheckBoxState SRCSignatureProtocolMaskProperty::IsMaskEnabled(ERCMask InMaskBit) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895010)

Комментарий исходника

```
~ Begin SRCProtocolMaskTriplet
```

<a id="sym-895015"></a>

## SRCSignatureProtocolMaskProperty::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/Masks/SRCSignatureProtocolMaskProperty.h, строка 23 · prototype

```
void SRCSignatureProtocolMaskProperty::SetMaskEnabled(ECheckBoxState InNewState,ERCMask InNewMaskBit)
```

[Разбор связанной реализации](symbols-0896.md#sym-895011)

<a id="sym-895016"></a>

## Internal::FindWidgetsByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 22 · function

```
bool Internal::FindWidgetsByName(const TSharedRef<SWidget> & InParent,const FString & InWidgetTypeName,TArray<TSharedRef<SWidget>> & OutFoundWidgets)
```

AST · строки 22–43

```
24 Объявляет — FChildren* PanelChildren = InParent->GetChildren();
25 Цикл — for (int ChildIdx = 0; ChildIdx < PanelChildren->Num(); ++ChildIdx)
27   Объявляет — TSharedRef<SWidget> ChildWidget = PanelChildren->GetChildAt(ChildIdx);
28   Объявляет — FString ChildType = ChildWidget->GetTypeAsString();
29   Если (ChildType.Contains(InWidgetTypeName))
31     Вызывает OutFoundWidgets.Add(ChildWidget)
33   Иначе
33     Если (InParent->GetChildren()->Num() > 0)
35       Если (FindWidgetsByName(ChildWidget, InWidgetTypeName, OutFoundWidgets))
37         Возвращает true
42 Возвращает OutFoundWidgets.Num() > 0
```

<a id="sym-895017"></a>

## Internal::FindWidgetByType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 47 · function

```
TSharedPtr<WidgetType> Internal::FindWidgetByType(const TSharedRef<SWidget> & InParent)
```

AST · строки 47–70

```
49 Объявляет — FChildren* PanelChildren = InParent->GetChildren();
50 Цикл — for (int ChildIdx = 0; ChildIdx < PanelChildren->Num(); ++ChildIdx)
52   Объявляет — TSharedRef<SWidget> ChildWidget = PanelChildren->GetChildAt(ChildIdx);
53   Если (ChildWidget != SNullWidget::NullWidget)
55     Если (WidgetType* ChildWidgetAsType = Cast<WidgetType>(ChildWidget.Get()))
57       Возвращает ChildWidgetAsType
59     Иначе
59       Если (InParent->GetChildren()->Num() > 0)
61         Если (const TSharedPtr<WidgetType>& FoundWidget = FindWidgetByType<WidgetType>(ChildWidget))
63           Возвращает FoundWidget
69 Возвращает nullptr
```

<a id="sym-895018"></a>

## SPropertyView::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 75 · function

```
void SPropertyView::Construct(const FArguments & InArgs)
```

AST · строки 75–122

```
77 Записывает в Object значение TStrongObjectPtr<UObject>(InArgs._Object)
78 Записывает в RootPropertyName значение InArgs._RootPropertyName
79 Записывает в NameVisibility значение InArgs._NameVisibility
80 Записывает в DisplayNameOverride значение InArgs._DisplayName
81 Записывает в Struct значение InArgs._Struct
82 Записывает в Spacing значение InArgs._Spacing
83 Записывает в bResizableColumn значение InArgs._ResizableColumn
85 Если (InArgs._ColumnSizeData.IsValid())
87   Записывает в ColumnSizeData значение InArgs._ColumnSizeData
89 Иначе
91   Записывает в ColumnWidth значение 0.7f
92   Записывает в ColumnSizeData значение MakeShared<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>()
93   Записывает в ColumnSizeData->LeftColumnWidth значение TAttribute<float>(this, &SPropertyView::OnGetLeftColumnWidth)
94   Записывает в ColumnSizeData->RightColumnWidth значение TAttribute<float>(this, &SPropertyView::OnGetRightColumnWidth)
95   Записывает в ColumnSizeData->OnWidthChanged значение SSplitter::FOnSlotResized::CreateSP(this, &SPropertyView::OnSetColumnWidth)
98 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
100 Объявляет — const FPropertyRowGeneratorArgs Args;
101 Записывает в Generator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
103 Если (Object.IsValid())
105   Вызывает Generator->SetObjects({Object.Get()})
107 Иначе
107   Если (Struct.IsValid())
109     Вызывает Generator->SetStructure(Struct)
112 Записывает в OnPropertyChangedHandle значение Generator->OnFinishedChangingProperties().AddSP(this, &SPropertyView::OnPropertyChanged)
114 Если (GEditor)
116   Записывает в OnObjectReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SPropertyView::OnObjectReplaced)
117   Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SPropertyView::OnObjectPropertyChanged)
118   Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &SPropertyView::OnObjectTransacted)
121 Вызывает ConstructInternal()
```

<a id="sym-895019"></a>

## SPropertyView::ConstructInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 124 · function

```
void SPropertyView::ConstructInternal()
```

AST · строки 124–172

```
126 Если (Object.IsValid() || Struct.IsValid())
128   Записывает в GridPanel значение SNew(SGridPanel).FillColumn(0.0f, 1.0f)
130   Объявляет — TArray<TSharedRef<IDetailTreeNode>> RootNodes = Generator->GetRootTreeNodes();
131   Если (FindRootPropertyHandle(RootNodes))
133     Объявляет — int32 Index = 0;
134     Вызывает AddWidgets(RootNodes, Index, 0.0f)
137   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(1.f, 5.0f) [ GridPanel.ToSharedRef() ] ]
147 Иначе
149   Объявляет — const FText ErrorText = LOCTEXT("InvalidObject", "Error: Not a valid Object");
150   Вызывает IRemoteControlModule::BroadcastError(ErrorText.ToString())
151   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(ErrorText) .Margin(FMargin(5.0f, 5.0f, 0.0f, 0.0f)) .ColorAndOpacity(FLinearColor(1, 0, 0, 1)) ] ] ]
```

<a id="sym-895020"></a>

## SPropertyView::~SPropertyView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 174 · function

```
SPropertyView::~SPropertyView()
```

AST · строки 174–184

```
176 Вызывает Generator->OnFinishedChangingProperties().Remove(OnPropertyChangedHandle)
178 Если (GEditor)
180   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectReplacedHandle)
181   Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
182   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
```

<a id="sym-895021"></a>

## SPropertyView::SetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 186 · function

```
void SPropertyView::SetProperty(UObject * InNewObject,const FName InPropertyName)
```

AST · строки 186–195

```
188 Если (!Object.IsValid() || Object.Get() != InNewObject)
190   Вызывает Object.Reset(InNewObject)
191   Записывает в RootPropertyName значение InPropertyName
192   Вызывает Struct.Reset()
193   Вызывает Refresh()
```

<a id="sym-895022"></a>

## SPropertyView::SetStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 197 · function

```
void SPropertyView::SetStruct(UObject * InNewObject,TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 197–206

```
199 Если (!Object.IsValid() || Object.Get() != InNewObject)
201   Вызывает Object.Reset(InNewObject)
202   Записывает в Struct значение InStruct
203   Записывает в Property значение nullptr
204   Вызывает Refresh()
```

<a id="sym-895023"></a>

## SPropertyView::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 208 · function

```
TSharedPtr<IPropertyHandle> SPropertyView::GetPropertyHandle() const
```

AST · строки 208–211

```
210 Возвращает Property
```

<a id="sym-895024"></a>

## SPropertyView::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 213 · function

```
void SPropertyView::Refresh()
```

Передаёт управление MarkPrepassAsDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает MarkPrepassAsDirty()
```

<a id="sym-895025"></a>

## SPropertyView::AddWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 218 · function

```
void SPropertyView::AddWidgets(const TArray<TSharedRef<IDetailTreeNode>> & InDetailTree,int32 & InIndex,float InLeftPadding)
```

AST · строки 218–356

```
221 Объявляет — auto IsDisplayable = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { if (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle() && InPropertyHandle->IsEditable()) { FProperty* PropertyToVerify = InPropertyHandle->GetProperty(); if (PropertyToVerify) { if (const FFieldVariant Outer = PropertyToVerify->GetOwnerVariant()) { // if the outer is a container property (array,set or map) it's editable even without the proper flags. if (Outer.IsA<FArrayProperty>() || Outer.IsA<FSetProperty>() || Outer.IsA<FMapProperty>()) { return true; } } return PropertyToVerify && !PropertyToVerify->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && PropertyToVerify->HasAnyPropertyFlags(CPF_Edit); } } // Ok to display DetailNode without property because at this stage the parent property was displayable return true; };
247 Объявляет — auto IsContainer = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { if (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle() && InPropertyHandle->IsEditable()) { if (FProperty* PropertyToVerify = InPropertyHandle->GetProperty()) { FFieldClass* PropertyClass = PropertyToVerify->GetClass(); if (PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass()) { return !PropertyToVerify->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && PropertyToVerify->HasAnyPropertyFlags(CPF_Edit); } } } return false; };
266 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : InDetailTree)
268   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ChildNode->CreatePropertyHandle();
269   Если (ChildNode->GetNodeType() == EDetailNodeType::Category)
271     Вызывает AddCategoryWidget(ChildNode, InIndex, InLeftPadding)
273   Иначе
273     Если (IsContainer(PropertyHandle))
275       Вызывает AddContainerWidget(ChildNode, InIndex, InLeftPadding)
277     Иначе
277       Если (IsDisplayable(PropertyHandle))
279         Объявляет — TSharedPtr<SWidget> NameWidget;
280         Объявляет — TSharedPtr<SWidget> ValueWidget;
281         Объявляет — EHorizontalAlignment HAlign;
282         Объявляет — EVerticalAlignment VAlign;
283         Объявляет — TOptional<float> MinWidth;
284         Объявляет — TOptional<float> MaxWidth;
286         Объявляет — TSharedPtr<IDetailPropertyRow> DetailPropertyRow = ChildNode->GetRow();
288         Если (InIndex == 0 && DisplayNameOverride.IsSet())
290           Вызывает DetailPropertyRow->DisplayName(DisplayNameOverride.GetValue())
293         Если (DetailPropertyRow.IsValid())
295           Объявляет — FDetailWidgetRow Row;
296           Вызывает DetailPropertyRow->GetDefaultWidgets(NameWidget, ValueWidget, Row, true)
297           Записывает в HAlign значение Row.ValueWidget.HorizontalAlignment
298           Записывает в VAlign значение Row.ValueWidget.VerticalAlignment
299           Записывает в MinWidth значение Row.ValueWidget.MinWidth
300           Записывает в MaxWidth значение Row.ValueWidget.MaxWidth
302         Иначе
304           Объявляет — FNodeWidgets NodeWidgets = ChildNode->CreateNodeWidgets();
306           Записывает в NameWidget значение NodeWidgets.NameWidget
307           Записывает в ValueWidget значение NodeWidgets.ValueWidget
308           Записывает в HAlign значение NodeWidgets.ValueWidgetLayoutData.HorizontalAlignment
309           Записывает в VAlign значение NodeWidgets.ValueWidgetLayoutData.VerticalAlignment
310           Записывает в MinWidth значение NodeWidgets.ValueWidgetLayoutData.MinWidth
311           Записывает в MaxWidth значение NodeWidgets.ValueWidgetLayoutData.MaxWidth
314         Если (NameWidget.IsValid() && ValueWidget.IsValid())
316           Операция — InIndex++
319           Если ((InIndex <= 1 && NameVisibility != EPropertyNameVisibility::Show) // Or if forcibly hidden || NameVisibility == EPropertyNameVisibility::Hide)
323             Вызывает NameWidget.Reset()
326           Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
327           Вызывает ChildNode->GetChildren(Children)
330           Объявляет — bool bHasHeaderContent = RowHasInputContent(ValueWidget);
333           Объявляет — bool bIsColorGrading = GetPropertyHandle()->HasMetaData(TEXT("ColorGradingMode"));
335           Если ((!bHasHeaderContent && Children.Num() > 0) || (bIsColorGrading && Children.Num() > 0))
338             Вызывает AddWidgets(Children, InIndex, InLeftPadding + 10.f)
340           Иначе
343             Если ((InIndex <= 1 && NameVisibility != EPropertyNameVisibility::Show) // Or if forcibly hidden || NameVisibility == EPropertyNameVisibility::Hide)
347               Вызывает NameWidget.Reset()
351             Вызывает CreateDefaultWidget(FPropertyWidgetCreationArgs(InIndex - 1, NameWidget, ValueWidget, InLeftPadding, MinWidth, MaxWidth))
```

<a id="sym-895026"></a>

## SPropertyView::AddWidgets::__anonee7bb9e80102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 222 · function

```
SPropertyView::AddWidgets::__anonee7bb9e80102(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 222–244

```
221 Захват лямбды — []
223 Если (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle() && InPropertyHandle->IsEditable())
225   Объявляет — FProperty* PropertyToVerify = InPropertyHandle->GetProperty();
227   Если (PropertyToVerify)
229     Если (const FFieldVariant Outer = PropertyToVerify->GetOwnerVariant())
232       Если (Outer.IsA<FArrayProperty>() || Outer.IsA<FSetProperty>() || Outer.IsA<FMapProperty>())
234         Возвращает true
238     Возвращает PropertyToVerify && !PropertyToVerify->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && PropertyToVerify->HasAnyPropertyFlags(CPF_Edit)
243 Возвращает true
```

<a id="sym-895027"></a>

## SPropertyView::AddWidgets::__anonee7bb9e80202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 248 · function

```
SPropertyView::AddWidgets::__anonee7bb9e80202(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 248–264

```
247 Захват лямбды — []
249 Если (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle() && InPropertyHandle->IsEditable())
251   Если (FProperty* PropertyToVerify = InPropertyHandle->GetProperty())
253     Объявляет — FFieldClass* PropertyClass = PropertyToVerify->GetClass();
254     Если (PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass())
258       Возвращает !PropertyToVerify->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && PropertyToVerify->HasAnyPropertyFlags(CPF_Edit)
263 Возвращает false
```

<a id="sym-895028"></a>

## SPropertyView::AddCategoryWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 358 · function

```
void SPropertyView::AddCategoryWidget(const TSharedRef<IDetailTreeNode> & InDetailTree,int32 & InOutIndex,float InLeftPadding)
```

AST · строки 358–379

```
360 Если (InOutIndex > 0)
362   Операция — GridPanel->AddSlot(0, InOutIndex) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SSpacer) .Size(FVector2D(0.f, 10.f)) ] ]
373   Операция — InOutIndex++
376 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
377 Вызывает InDetailTree->GetChildren(Children)
378 Вызывает AddWidgets(Children, InOutIndex, InLeftPadding)
```

<a id="sym-895029"></a>

## SPropertyView::AddContainerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 381 · function

```
void SPropertyView::AddContainerWidget(const TSharedRef<IDetailTreeNode> & InDetailTree,int32 & InOutIndex,float InLeftPadding)
```

AST · строки 381–402

```
383 Объявляет — TSharedPtr<IDetailPropertyRow> DetailPropertyRow = InDetailTree->GetRow();
384 Если (DetailPropertyRow.IsValid())
386   Объявляет — FDetailWidgetRow Row;
387   Объявляет — TSharedPtr<SWidget> NameWidget;
388   Объявляет — TSharedPtr<SWidget> ValueWidget;
389   Вызывает DetailPropertyRow->GetDefaultWidgets(NameWidget, ValueWidget, Row, true)
391   Вызывает CreateDefaultWidget(FPropertyWidgetCreationArgs(InOutIndex, NameWidget, ValueWidget, InLeftPadding))
392   Операция — InOutIndex++
394   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
395   Вызывает InDetailTree->GetChildren(Children)
396   Если (Children.Num() > 0)
399     Вызывает AddWidgets(Children, InOutIndex, InLeftPadding + 10.f)
```

<a id="sym-895030"></a>

## SPropertyView::CreatePropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 404 · function

```
TSharedRef<SWidget> SPropertyView::CreatePropertyWidget(const FPropertyWidgetCreationArgs & InCreationArgs)
```

AST · строки 404–464

```
406 Если (InCreationArgs.HasNameWidget() && InCreationArgs.bResizableColumn)
408   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, InCreationArgs.Spacing) [ SNew(RemoteControlProtocolWidgetUtils::SCustomSplitter) .LeftWidget(InCreationArgs.NameWidget) .RightWidget(InCreationArgs.ValueWidget) .ColumnSizeData(InCreationArgs.ColumnSizeData) ]
421 Иначе
423   Объявляет — TSharedRef<SHorizontalBox> NameValuePairWidget = SNew(SHorizontalBox);
426   Если (InCreationArgs.NameWidget.IsValid())
428     Операция — NameValuePairWidget ->AddSlot() .Padding(0.0f, 0.0f, 12.0f, 0.0f) .AutoWidth() [ InCreationArgs.NameWidget.ToSharedRef() ]
437   Операция — NameValuePairWidget ->AddSlot() .AutoWidth() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() [ SNew(RemoteControlProtocolWidgetUtils::SConstrainedBox) .MinWidth(InCreationArgs.ValueMinWidth) .MaxWidth(InCreationArgs.ValueMaxWidth) [ InCreationArgs.ValueWidget.ToSharedRef() ] ] ]
454   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, InCreationArgs.Spacing) [ NameValuePairWidget ]
```

<a id="sym-895031"></a>

## SPropertyView::CreateDefaultWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 466 · function

```
void SPropertyView::CreateDefaultWidget(const FPropertyWidgetCreationArgs & InCreationArgs)
```

AST · строки 466–490

```
468 Объявляет — TSharedPtr<SHorizontalBox> NameColumn = nullptr;
469 Если (InCreationArgs.NameWidget.IsValid())
471   Записывает в NameColumn значение SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand)
474   Вызывает InCreationArgs.NameWidget->SetClipping(EWidgetClipping::OnDemand)
477   Операция — NameColumn->AddSlot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .Padding(FMargin(InCreationArgs.LeftPadding, 0.f, 0.f, 0.f)) [ InCreationArgs.NameWidget.ToSharedRef() ]
486 Операция — GridPanel->AddSlot(0, InCreationArgs.Index) [ CreatePropertyWidget(FPropertyWidgetCreationArgs(InCreationArgs, NameColumn, ColumnSizeData, Spacing, bResizableColumn)) ]
```

<a id="sym-895032"></a>

## SPropertyView::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 493 · function

```
void SPropertyView::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 493–499

```
495 Если (IsValid(InObject) && InObject == Object.Get())
497   Вызывает OnFinishedChangingProperties().Broadcast(InEvent)
```

<a id="sym-895033"></a>

## SPropertyView::OnPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 501 · function

```
void SPropertyView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 501–507

```
503 Если (Property.IsValid() && Property->GetProperty() == InEvent.Property)
505   Вызывает Refresh()
```

<a id="sym-895034"></a>

## SPropertyView::OnObjectReplaced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 509 · function

```
void SPropertyView::OnObjectReplaced(const TMap<UObject *,UObject * > & InReplacementObjectMap)
```

AST · строки 509–519

```
511 Если (Object.IsValid())
513   Если (UObject* const* ObjectPtr = InReplacementObjectMap.Find(Object.Get()))
515     Вызывает Object.Reset(*ObjectPtr)
516     Вызывает Refresh()
```

<a id="sym-895035"></a>

## SPropertyView::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 521 · function

```
void SPropertyView::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionObjectEvent)
```

AST · строки 521–527

```
523 Если ((Object.IsValid() && Object.Get() == InObject) || (Object.IsValid() && Object->GetOuter() == InObject))
525   Вызывает Refresh()
```

<a id="sym-895036"></a>

## SPropertyView::RowHasInputContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 529 · function

```
bool SPropertyView::RowHasInputContent(const TSharedPtr<SWidget> & InValueWidget) const
```

AST · строки 529–546

```
531 Если (const TSharedPtr<SPanel> PanelWidget = StaticCastSharedPtr<SPanel>(InValueWidget))
533   Объявляет — TArray<TSharedRef<SWidget>> FoundWidgets;
534   Если (Internal::FindWidgetsByName(PanelWidget.ToSharedRef(), TEXT("SNumericEntryBox"), FoundWidgets))
536     Возвращает true
539   Если (Internal::FindWidgetsByName(PanelWidget.ToSharedRef(), TEXT("SColorBlock"), FoundWidgets))
541     Возвращает true
545 Возвращает false
```

<a id="sym-895037"></a>

## SPropertyView::FindRootPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 548 · function

```
bool SPropertyView::FindRootPropertyHandle(TArray<TSharedRef<IDetailTreeNode>> & InOutNodes)
```

AST · строки 548–605

```
550 Если (InOutNodes.Num() > 0)
552   Объявляет — TFunction<TSharedPtr<IDetailTreeNode>(const TSharedRef<IDetailTreeNode>)> FindNodeRecursive;
553   Записывает в FindNodeRecursive значение [&](const TSharedRef<IDetailTreeNode>& InNode) -> TSharedPtr<IDetailTreeNode> { // check input node if (const TSharedPtr<IPropertyHandle> PropertyHandle = InNode->CreatePropertyHandle()) { if (PropertyHandle->GetProperty()->GetFName() == RootPropertyName) { return InNode; } } TSharedPtr<IDetailTreeNode> FoundNode = nullptr; TArray<TSharedRef<IDetailTreeNode>> ChildNodes; InNode->GetChildren(ChildNodes); // search children for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes) { FoundNode = FindNodeRecursive(ChildNode); if (FoundNode) { return FoundNode; } } // return found or nullptr return FoundNode; }
583   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = nullptr;
584   Перебор — for (const TSharedRef<IDetailTreeNode>& RootNode : InOutNodes)
586     Записывает в FoundNode значение FindNodeRecursive(RootNode)
587     Если (FoundNode)
589       Выходит из ближайшего цикла или switch — break;
593   Если (FoundNode)
595     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = FoundNode->CreatePropertyHandle();
596     Вызывает Swap(Property, PropertyHandle)
598     Вызывает InOutNodes.Empty()
599     Вызывает InOutNodes.Add(FoundNode.ToSharedRef())
600     Возвращает true
604 Возвращает false
```

<a id="sym-895038"></a>

## SPropertyView::FindRootPropertyHandle::__anonee7bb9e80302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.cpp, строка 554 · function

```
TSharedPtr<IDetailTreeNode> SPropertyView::FindRootPropertyHandle::__anonee7bb9e80302(const TSharedRef<IDetailTreeNode>& InNode)
```

Лямбда AST · строки 554–581

```
553 Захват лямбды — [&]
556 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = InNode->CreatePropertyHandle())
558   Если (PropertyHandle->GetProperty()->GetFName() == RootPropertyName)
560     Возвращает InNode
564 Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = nullptr;
566 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
567 Вызывает InNode->GetChildren(ChildNodes)
570 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
572   Записывает в FoundNode значение FindNodeRecursive(ChildNode)
573   Если (FoundNode)
575     Возвращает FoundNode
580 Возвращает FoundNode
```

<a id="sym-895039"></a>

## SPropertyView::FPropertyWidgetCreationArgs::FPropertyWidgetCreationArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 31 · function

```
SPropertyView::FPropertyWidgetCreationArgs::FPropertyWidgetCreationArgs(const int32 InIndex,const TSharedPtr<SWidget> & InNameWidget,const TSharedPtr<SWidget> & InValueWidget,const float InLeftPadding,const TOptional<float> & InValueMinWidth={},const TOptional<float> & InValueMaxWidth={})
```

AST · строки 31–47

```
38 Инициализирует — : Index(InIndex) , NameWidget(InNameWidget) , ValueWidget(InValueWidget) , LeftPadding(InLeftPadding) , ValueMinWidth(InValueMinWidth) , ValueMaxWidth(InValueMaxWidth) , ColumnSizeData(nullptr) , Spacing(0.0f) , bResizableColumn(false)
47 Пустое тело функции.
```

<a id="sym-895040"></a>

## SPropertyView::FPropertyWidgetCreationArgs::FPropertyWidgetCreationArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 49 · function

```
SPropertyView::FPropertyWidgetCreationArgs::FPropertyWidgetCreationArgs(const FPropertyWidgetCreationArgs & InOther,const TSharedPtr<SWidget> & InNameWidget,const TSharedPtr<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData> & InColumnSizeData,const float InSpacing,const bool bInResizeableColumn)
```

AST · строки 49–64

```
55 Инициализирует — : Index(InOther.Index) , NameWidget(InNameWidget ? InNameWidget : InOther.NameWidget) , ValueWidget(InOther.ValueWidget) , LeftPadding(InOther.LeftPadding) , ValueMinWidth(InOther.ValueMinWidth) , ValueMaxWidth(InOther.ValueMaxWidth) , ColumnSizeData(InColumnSizeData) , Spacing(InSpacing) , bResizableColumn(bInResizeableColumn)
64 Пустое тело функции.
```

<a id="sym-895041"></a>

## SPropertyView::FPropertyWidgetCreationArgs::HasNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 76 · function

```
bool SPropertyView::FPropertyWidgetCreationArgs::HasNameWidget() const
```

Возвращает результат NameWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает NameWidget.IsValid()
```

<a id="sym-895042"></a>

## SPropertyView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 80 · function

```
SPropertyView::SLATE_BEGIN_ARGS(SPropertyView)
```

AST · строки 80–89

```
81 Инициализирует — : _Object(nullptr) , _Struct(nullptr) , _RootPropertyName(NAME_None) , _NameVisibility(EPropertyNameVisibility::HideTopLevel) , _DisplayName({}) , _Spacing(0) , _ColumnPadding(false) , _ResizableColumn(true)
89 Пустое тело функции.
```

<a id="sym-895043"></a>

## SPropertyView::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 90 · prototype

```
SPropertyView::SLATE_ARGUMENT(TSharedPtr<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>,ColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895044"></a>

## SPropertyView::SetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 107 · prototype

```
void SPropertyView::SetProperty(UObject * InNewObject,const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0896.md#sym-895021)

Комментарий исходника

```
Set's the object/property pair
```

<a id="sym-895045"></a>

## SPropertyView::SetStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 110 · prototype

```
void SPropertyView::SetStruct(UObject * InNewObject,TSharedPtr<FStructOnScope> & InStruct)
```

[Разбор связанной реализации](symbols-0896.md#sym-895022)

Комментарий исходника

```
Set's the object/struct pair
```

<a id="sym-895046"></a>

## SPropertyView::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 113 · prototype

```
void SPropertyView::Refresh()
```

[Разбор связанной реализации](symbols-0896.md#sym-895024)

Комментарий исходника

```
Force a refresh/rebuild
```

<a id="sym-895047"></a>

## SPropertyView::GetDesiredWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 115 · function

```
int32 SPropertyView::GetDesiredWidth()
```

AST · строки 115–115

```
115 Возвращает DesiredWidth
```

<a id="sym-895048"></a>

## SPropertyView::SetDesiredWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 116 · function

```
void SPropertyView::SetDesiredWidth(int32 InDesiredWidth)
```

Выполняет присваивание DesiredWidth из InDesiredWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в DesiredWidth значение InDesiredWidth
```

<a id="sym-895049"></a>

## SPropertyView::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 119 · prototype

```
TSharedPtr<IPropertyHandle> SPropertyView::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895023)

Комментарий исходника

```
Get the property handle for the property on this view
```

<a id="sym-895050"></a>

## SPropertyView::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 122 · function

```
FOnFinishedChangingProperties & SPropertyView::OnFinishedChangingProperties() const
```

Возвращает результат Generator->OnFinishedChangingProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–122

```
122 Возвращает Generator->OnFinishedChangingProperties()
```

<a id="sym-895051"></a>

## SPropertyView::ComputeDesiredSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 128 · function

```
FVector2D SPropertyView::ComputeDesiredSize(float) const
```

AST · строки 128–132

```
130 Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
131 Возвращает FVector2D( DesiredWidth, ChildSize.Y )
```

<a id="sym-895052"></a>

## SPropertyView::ConstructInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 137 · prototype

```
void SPropertyView::ConstructInternal()
```

[Разбор связанной реализации](symbols-0896.md#sym-895019)

Комментарий исходника

```
Fills up the details view with the detail nodes created by the property row manager
```

<a id="sym-895053"></a>

## SPropertyView::AddWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 140 · prototype

```
void SPropertyView::AddWidgets(const TArray<TSharedRef<class IDetailTreeNode>> & InDetailTree,int32 & InIndex,float InLeftPadding)
```

[Разбор связанной реализации](symbols-0896.md#sym-895025)

Комментарий исходника

```
Add widgets held by array of DetailTreeNode objects
```

<a id="sym-895054"></a>

## SPropertyView::AddCategoryWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 143 · prototype

```
void SPropertyView::AddCategoryWidget(const TSharedRef<IDetailTreeNode> & InDetailTree,int32 & InOutIndex,float InLeftPadding)
```

[Разбор связанной реализации](symbols-0896.md#sym-895028)

Комментарий исходника

```
Add widget for a category node
```

<a id="sym-895055"></a>

## SPropertyView::AddContainerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 146 · prototype

```
void SPropertyView::AddContainerWidget(const TSharedRef<IDetailTreeNode> & InDetailTree,int32 & InOutIndex,float InLeftPadding)
```

[Разбор связанной реализации](symbols-0896.md#sym-895029)

Комментарий исходника

```
Add widget for a container node (array, etc.)
```

<a id="sym-895056"></a>

## SPropertyView::CreatePropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 149 · prototype

```
TSharedRef<SWidget> SPropertyView::CreatePropertyWidget(const FPropertyWidgetCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895030)

Комментарий исходника

```
Creates a layout for the supplied Name/Value widgets according to the supplied creation options.
```

<a id="sym-895057"></a>

## SPropertyView::CreateDefaultWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 152 · prototype

```
void SPropertyView::CreateDefaultWidget(const FPropertyWidgetCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895031)

Комментарий исходника

```
Inserts a generic widget for a property row into the grid panel
```

<a id="sym-895058"></a>

## SPropertyView::OnLeftColumnResized

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 155 · function

```
void SPropertyView::OnLeftColumnResized(float InNewWidth)
```

AST · строки 155–159

```
156 Пустое тело функции.
```

<a id="sym-895059"></a>

## SPropertyView::OnGetLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 161 · function

```
float SPropertyView::OnGetLeftColumnWidth() const
```

AST · строки 161–161

```
161 Возвращает 1.0f - ColumnWidth
```

<a id="sym-895060"></a>

## SPropertyView::OnGetRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 162 · function

```
float SPropertyView::OnGetRightColumnWidth() const
```

AST · строки 162–162

```
162 Возвращает ColumnWidth
```

<a id="sym-895061"></a>

## SPropertyView::OnSetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 163 · function

```
void SPropertyView::OnSetColumnWidth(float InWidth)
```

AST · строки 163–163

```
163 Записывает в ColumnWidth значение InWidth < 0.5f ? 0.5f : InWidth
```

<a id="sym-895062"></a>

## SPropertyView::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 166 · prototype

```
void SPropertyView::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895032)

Комментарий исходника

```
Callback to track property changes
```

<a id="sym-895063"></a>

## SPropertyView::OnPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 169 · prototype

```
void SPropertyView::OnPropertyChanged(const struct FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895033)

Комментарий исходника

```
Callback to track property changes
```

<a id="sym-895064"></a>

## SPropertyView::OnObjectReplaced

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 172 · prototype

```
void SPropertyView::OnObjectReplaced(const TMap<UObject *,UObject * > & InReplacementObjectMap)
```

[Разбор связанной реализации](symbols-0896.md#sym-895034)

Комментарий исходника

```
Callback used to detect the existence of a new object to display after a re-instancing process
```

<a id="sym-895065"></a>

## SPropertyView::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 175 · prototype

```
void SPropertyView::OnObjectTransacted(UObject * InObject,const class FTransactionObjectEvent & InTransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895035)

Комментарий исходника

```
Callback to track object transactions (undo/redo)
```

<a id="sym-895066"></a>

## SPropertyView::RowHasInputContent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 178 · prototype

```
bool SPropertyView::RowHasInputContent(const TSharedPtr<SWidget> & InValueWidget) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895036)

Комментарий исходника

```
Semi-reliable check to see if a row is an empty header row or not (customized).
```

<a id="sym-895067"></a>

## SPropertyView::FindRootPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SPropertyView.h, строка 181 · prototype

```
bool SPropertyView::FindRootPropertyHandle(TArray<TSharedRef<class IDetailTreeNode>> & InOutNodes)
```

[Разбор связанной реализации](symbols-0896.md#sym-895037)

Комментарий исходника

```
Attempts to find the property specified by RootPropertyName, returns true if found.
```

<a id="sym-895068"></a>

## SRCBindingWarning::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCBindingWarning.cpp, строка 11 · function

```
void SRCBindingWarning::Construct(const FArguments & InArgs)
```

AST · строки 11–60

```
13 Записывает в Status значение InArgs._Status
14 Записывает в StatusMessage значение InArgs._StatusMessage
16 Операция — ChildSlot [ // Switches between warning and info SNew(SWidgetSwitcher) .Visibility_Lambda([this]() { return Status.Get() != ERCBindingWarningStatus::Ok ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(StatusMessage) .WidgetIndex_Lambda([&] { // For now everything is a warning return 0; }) // Warning ((will at one point) disable binding) + SWidgetSwitcher::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Warning").Normal.TintColor.GetSpecifiedColor()) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] // Info (doesn't disable binding) + SWidgetSwitcher::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Info").Normal.TintColor.GetSpecifiedColor()) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ]
```

<a id="sym-895069"></a>

## SRCBindingWarning::Construct::__anon07bda88e0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCBindingWarning.cpp, строка 20 · function

```
SRCBindingWarning::Construct::__anon07bda88e0102()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [this]
20 Возвращает Status.Get() != ERCBindingWarningStatus::Ok ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-895070"></a>

## SRCBindingWarning::Construct::__anon07bda88e0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCBindingWarning.cpp, строка 23 · function

```
SRCBindingWarning::Construct::__anon07bda88e0202
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [&]
25 Возвращает 0
```

<a id="sym-895071"></a>

## SRCBindingWarning::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCBindingWarning.h, строка 23 · function

```
SRCBindingWarning::SLATE_BEGIN_ARGS(SRCBindingWarning)
```

AST · строки 23–26

```
24 Инициализирует — : _Status(ERCBindingWarningStatus::Ok) , _StatusMessage(FText::GetEmpty())
26 Пустое тело функции.
```

<a id="sym-895072"></a>

## SRCBindingWarning::SLATE_ATTRIBUTE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCBindingWarning.h, строка 28 · prototype

```
SRCBindingWarning::SLATE_ATTRIBUTE(ERCBindingWarningStatus,Status)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current status and severity.
```

<a id="sym-895073"></a>

## SRCProtocolBinding::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 19 · function

```
void SRCProtocolBinding::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FProtocolBindingViewModel> & InViewModel)
```

AST · строки 19–158

```
21 Объявляет — constexpr float Padding = 2.0f;
22 Записывает в ViewModel значение InViewModel
23 Записывает в PrimaryColumnSizeData значение InArgs._PrimaryColumnSizeData
24 Записывает в SecondaryColumnSizeData значение InArgs._SecondaryColumnSizeData
25 Записывает в OnStartRecording значение InArgs._OnStartRecording
26 Записывает в OnStopRecording значение InArgs._OnStopRecording
28 Объявляет — TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
30 Операция — RowBox->AddSlot() .Padding(Padding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ViewModel->GetProtocolName()) .TextStyle(FAppStyle::Get(), "LargeText") ]
40 Операция — RowBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SRCBindingWarning) .Status_Lambda([this]() { FText StatusMessage; return ViewModel->IsValid(StatusMessage) ? ERCBindingWarningStatus::Ok : ERCBindingWarningStatus::Warning; }) .StatusMessage_Lambda([this]() { FText StatusMessage; ViewModel->IsValid(StatusMessage); return StatusMessage; }) ]
60 Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked(this, &SRCProtocolBinding::OnDelete) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.X")) ] ]
79 Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("RecordingButtonToolTip", "Status of the protocol entity binding")) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &SRCProtocolBinding::ToggleRecording) .Content() [ SNew(SImage) .ColorAndOpacity_Raw(this, &SRCProtocolBinding::GetRecordingButtonColor) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.FilledCircle"))) ] ]
97 Вызывает STableRow::Construct( STableRow::FArguments() .Padding(Padding) .ShowSelection(false) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(Padding) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(Padding) .VAlign(VAlign_Fill) .AutoHeight() [ RowBox ] + SVerticalBox::Slot() .Padding(Padding) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SRCProtocolEntity, ViewModel.ToSharedRef()) ] + SVerticalBox::Slot() .Padding(Padding) .VAlign(VAlign_Center) .AutoHeight() [ ConstructMaskingWidget() ] + SVerticalBox::Slot() .Padding(Padding) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(RangeList, SRCProtocolRangeList, ViewModel.ToSharedRef()) .PrimaryColumnSizeData(PrimaryColumnSizeData) .SecondaryColumnSizeData(SecondaryColumnSizeData) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) [ SNullWidget::NullWidget ] ] ] ] ], InOwnerTableView)
```

<a id="sym-895074"></a>

## SRCProtocolBinding::Construct::__anond2a9b7aa0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 47 · function

```
SRCProtocolBinding::Construct::__anond2a9b7aa0102()
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — [this]
48 Объявляет — FText StatusMessage;
49 Возвращает ViewModel->IsValid(StatusMessage) ? ERCBindingWarningStatus::Ok : ERCBindingWarningStatus::Warning
```

<a id="sym-895075"></a>

## SRCProtocolBinding::Construct::__anond2a9b7aa0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 52 · function

```
SRCProtocolBinding::Construct::__anond2a9b7aa0202()
```

Лямбда AST · строки 52–56

```
51 Захват лямбды — [this]
53 Объявляет — FText StatusMessage;
54 Вызывает ViewModel->IsValid(StatusMessage)
55 Возвращает StatusMessage
```

<a id="sym-895076"></a>

## SRCProtocolBinding::ConstructMaskingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 160 · function

```
TSharedRef<SWidget> SRCProtocolBinding::ConstructMaskingWidget()
```

AST · строки 160–207

```
162 Объявляет — const TSharedPtr<SWidget> LeftWidget = SNew(SHorizontalBox) // Masking Label + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 2.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("OverrideMaskingLabel", "Override Masks")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.f, 1.f)) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ];
183 Объявляет — const TSharedPtr<SWidget> RightWidget = SNew(SHorizontalBox) // Masking Widget + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.f, 2.f) .AutoWidth() [ SNew(SRCProtocolBindingMask, ViewModel.ToSharedRef()) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ];
201 Объявляет — TSharedRef<SWidget> Widget = SNew(RemoteControlProtocolWidgetUtils::SCustomSplitter) .LeftWidget(LeftWidget.ToSharedRef()) .RightWidget(RightWidget.ToSharedRef()) .ColumnSizeData(PrimaryColumnSizeData);
206 Возвращает Widget
```

<a id="sym-895077"></a>

## SRCProtocolBinding::OnDelete

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 209 · function

```
FReply SRCProtocolBinding::OnDelete()
```

AST · строки 209–214

```
211 Вызывает ViewModel->Remove()
212 Вызывает SetVisibility(EVisibility::Collapsed)
213 Возвращает FReply::Handled()
```

<a id="sym-895078"></a>

## SRCProtocolBinding::ToggleRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 216 · function

```
FReply SRCProtocolBinding::ToggleRecording() const
```

AST · строки 216–239

```
219 Объявляет — FRemoteControlProtocolBinding* Binding = ViewModel->GetBinding();
220 Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntity = Binding ? Binding->GetRemoteControlProtocolEntityPtr() : nullptr;
221 Если (ensureMsgf(ProtocolEntity && ProtocolEntity->IsValid(), TEXT("Unexpected invalid binding or entity, cannot toggle recording.")))
223   Объявляет — const ERCBindingStatus BindingStatus = (*ProtocolEntity)->ToggleBindingStatus();
224   Если (BindingStatus == ERCBindingStatus::Awaiting)
226     Вызывает OnStartRecording.ExecuteIfBound(ProtocolEntity)
228   Иначе
228     Если (BindingStatus == ERCBindingStatus::Bound)
230       Вызывает OnStopRecording.ExecuteIfBound(ProtocolEntity)
232     Иначе
234       Вызывает checkNoEntry()
238 Возвращает FReply::Handled()
```

<a id="sym-895079"></a>

## SRCProtocolBinding::GetRecordingButtonColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.cpp, строка 241 · function

```
FSlateColor SRCProtocolBinding::GetRecordingButtonColor() const
```

AST · строки 241–263

```
243 Объявляет — FRemoteControlProtocolBinding* Binding = ViewModel->GetBinding();
244 Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntity = Binding ? Binding->GetRemoteControlProtocolEntityPtr() : nullptr;
245 Если (ProtocolEntity && ProtocolEntity->IsValid())
247   Объявляет — const ERCBindingStatus BindingStatus = (*ProtocolEntity)->GetBindingStatus();
249   Выбор ветви — switch (BindingStatus)
251     Ветка ERCBindingStatus::Awaiting
252       Возвращает FLinearColor::Red
253     Ветка ERCBindingStatus::Bound
254       Возвращает FLinearColor::Green
255     Ветка ERCBindingStatus::Unassigned
256       Возвращает FLinearColor::Gray
257     Ветка default
258       Вызывает checkNoEntry()
262 Возвращает FLinearColor::Black
```

<a id="sym-895080"></a>

## SRCProtocolBinding::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 27 · function

```
SRCProtocolBinding::DECLARE_DELEGATE_OneParam(FOnStartRecording,TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> ProtocolEntity)
```

Границы Ctags · строки 27–33

```
33 Пустое тело функции.
```

<a id="sym-895081"></a>

## SRCProtocolBinding::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 34 · prototype

```
SRCProtocolBinding::SLATE_ARGUMENT(TSharedPtr<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>,PrimaryColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895082"></a>

## SRCProtocolBinding::ConstructMaskingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 44 · prototype

```
TSharedRef<SWidget> SRCProtocolBinding::ConstructMaskingWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895076)

Комментарий исходника

```
Constructs the masking widget.
```

<a id="sym-895083"></a>

## SRCProtocolBinding::OnDelete

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 47 · prototype

```
FReply SRCProtocolBinding::OnDelete()
```

[Разбор связанной реализации](symbols-0896.md#sym-895077)

Комментарий исходника

```
Called when Delete button pressed.
```

<a id="sym-895084"></a>

## SRCProtocolBinding::ToggleRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 50 · prototype

```
FReply SRCProtocolBinding::ToggleRecording() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895078)

Комментарий исходника

```
Toggle recording button handler
```

<a id="sym-895085"></a>

## SRCProtocolBinding::GetRecordingButtonColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBinding.h, строка 53 · prototype

```
FSlateColor SRCProtocolBinding::GetRecordingButtonColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895079)

Комментарий исходника

```
Get Recording button color based on binding status of protocol entity
```

<a id="sym-895086"></a>

## SRCProtocolBindingList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 26 · function

```
void SRCProtocolBindingList::Construct(const FArguments & InArgs,TSharedRef<FProtocolEntityViewModel> InViewModel)
```

AST · строки 26–168

```
28 Объявляет — constexpr float Padding = 2.0f;
29 Записывает в ViewModel значение InViewModel
30 Вызывает Refresh()
32 Записывает в PrimaryColumnWidth значение 0.7f
33 Записывает в PrimaryColumnSizeData значение MakeShared<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>()
34 Записывает в PrimaryColumnSizeData->LeftColumnWidth значение TAttribute<float>(this, &SRCProtocolBindingList::OnGetPrimaryLeftColumnWidth)
35 Записывает в PrimaryColumnSizeData->RightColumnWidth значение TAttribute<float>(this, &SRCProtocolBindingList::OnGetPrimaryRightColumnWidth)
36 Записывает в PrimaryColumnSizeData->OnWidthChanged значение SSplitter::FOnSlotResized::CreateSP(this, &SRCProtocolBindingList::OnSetPrimaryColumnWidth)
38 Записывает в SecondaryColumnWidth значение 0.7f
39 Записывает в SecondaryColumnSizeData значение MakeShared<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>()
40 Записывает в SecondaryColumnSizeData->LeftColumnWidth значение TAttribute<float>(this, &SRCProtocolBindingList::OnGetSecondaryLeftColumnWidth)
41 Записывает в SecondaryColumnSizeData->RightColumnWidth значение TAttribute<float>(this, &SRCProtocolBindingList::OnGetSecondaryRightColumnWidth)
42 Записывает в SecondaryColumnSizeData->OnWidthChanged значение SSplitter::FOnSlotResized::CreateSP(this, &SRCProtocolBindingList::OnSetSecondaryColumnWidth)
44 Вызывает ViewModel->OnBindingAdded().AddLambda([&](const TSharedPtr<FProtocolBindingViewModel> InBindingViewModel) { if(Refresh()) { Refresh(true); BindingList->RequestNavigateToItem(InBindingViewModel); } })
53 Вызывает ViewModel->OnBindingRemoved().AddLambda([&](FGuid) { Refresh(); })
58 Вызывает ViewModel->OnChanged().AddLambda([&]() { Refresh(); })
63 Вызывает SAssignNew(BindingList, SListView<TSharedPtr<IRCTreeNodeViewModel>>) .ListItemsSource(&FilteredBindings) .OnGenerateRow(this, &SRCProtocolBindingList::ConstructBindingWidget) .SelectionMode(ESelectionMode::None)
68 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(1, 1, 1, Padding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(Padding) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(Padding) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(this, &SRCProtocolBindingList::HandleAddBindingToolTipText) .IsEnabled_Lambda([this]() { return CanAddProtocol(); }) .OnClicked_Lambda([this]() { IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get(); const FName& ProtocolName = RCProtocolWidgetsModule.GetSelectedProtocolName(); ViewModel->AddBinding(ProtocolName); Refresh(false); return FReply::Handled(); } ) .ContentPadding(FMargin(4.f, 2.f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Plus")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Text(LOCTEXT("AddBindingText", "Add Binding")) ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(3,0)) [ SNew(STextBlock) .ColorAndOpacity(FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")) .IsEnabled_Lambda([&](){ return !StatusMessage.IsEmpty(); }) .Text_Lambda([&]() { return StatusMessage; }) ] ] + SHorizontalBox::Slot() .Padding(Padding) [ SNullWidget::NullWidget ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(5.0f) [ BindingList.ToSharedRef() ] ] ] ]
```

<a id="sym-895087"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 45 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60102(const TSharedPtr<FProtocolBindingViewModel> InBindingViewModel)
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — [&]
46 Если (Refresh())
48   Вызывает Refresh(true)
49   Вызывает BindingList->RequestNavigateToItem(InBindingViewModel)
```

<a id="sym-895088"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 54 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60202(FGuid)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&]
55 Вызывает Refresh()
```

<a id="sym-895089"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 59 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60302()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&]
60 Вызывает Refresh()
```

<a id="sym-895090"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 90 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60402()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Возвращает CanAddProtocol()
```

<a id="sym-895091"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 92 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60502()
```

Лямбда AST · строки 92–102

```
91 Захват лямбды — [this]
93 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
95 Объявляет — const FName& ProtocolName = RCProtocolWidgetsModule.GetSelectedProtocolName();
97 Вызывает ViewModel->AddBinding(ProtocolName)
99 Вызывает Refresh(false)
101 Возвращает FReply::Handled()
```

<a id="sym-895092"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 139 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60602()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [&]
139 Возвращает !StatusMessage.IsEmpty()
```

<a id="sym-895093"></a>

## SRCProtocolBindingList::Construct::__anon7fa8a4e60702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 140 · function

```
SRCProtocolBindingList::Construct::__anon7fa8a4e60702()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&]
140 Возвращает StatusMessage
```

<a id="sym-895094"></a>

## SRCProtocolBindingList::~SRCProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 170 · function

```
SRCProtocolBindingList::~SRCProtocolBindingList()
```

AST · строки 170–184

```
172 Перебор — for (const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>& RemoteControlProtocolEntity : AwaitingProtocolEntities)
174   Если (FRemoteControlProtocolEntity* RemoteControlProtocolEntityPtr = RemoteControlProtocolEntity->Get())
176     Если (RemoteControlProtocolEntityPtr->GetBindingStatus() == ERCBindingStatus::Awaiting)
178       Вызывает RemoteControlProtocolEntityPtr->ResetDefaultBindingState()
183 Вызывает AwaitingProtocolEntities.Empty()
```

<a id="sym-895095"></a>

## SRCProtocolBindingList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 186 · function

```
URemoteControlPreset * SRCProtocolBindingList::GetPreset() const
```

AST · строки 186–189

```
188 Возвращает ViewModel.IsValid() ? ViewModel->GetPreset() : nullptr
```

<a id="sym-895096"></a>

## SRCProtocolBindingList::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 191 · function

```
void SRCProtocolBindingList::AddProtocolBinding(const FName InProtocolName)
```

AST · строки 191–208

```
193 Если (!ViewModel.IsValid())
195   Завершает вызов без значения
198 Объявляет — FText CannotAddBinding;
200 Если (!ViewModel->CanAddBinding(InProtocolName, CannotAddBinding))
202   Вызывает FMessageDialog::Open(EAppMsgType::Ok, CannotAddBinding)
204   Завершает вызов без значения
207 Вызывает ViewModel->AddBinding(InProtocolName)
```

<a id="sym-895097"></a>

## SRCProtocolBindingList::ConstructBindingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 210 · function

```
TSharedRef<ITableRow> SRCProtocolBindingList::ConstructBindingWidget(TSharedPtr<IRCTreeNodeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 210–219

```
212 Вызывает check(InViewModel.IsValid())
214 Возвращает SNew(SRCProtocolBinding, InOwnerTable, StaticCastSharedPtr<FProtocolBindingViewModel>(InViewModel).ToSharedRef()) .PrimaryColumnSizeData(PrimaryColumnSizeData) .SecondaryColumnSizeData(SecondaryColumnSizeData) .OnStartRecording(this, &SRCProtocolBindingList::OnStartRecording) .OnStopRecording(this, &SRCProtocolBindingList::OnStopRecording)
```

<a id="sym-895098"></a>

## SRCProtocolBindingList::CanAddProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 221 · function

```
bool SRCProtocolBindingList::CanAddProtocol()
```

AST · строки 221–238

```
223 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
224 Объявляет — const FName& SelectedProtocolName = RCProtocolWidgetsModule.GetSelectedProtocolName();
225 Если (!ViewModel->IsBound())
227   Записывает в StatusMessage значение FText::GetEmpty()
228   Возвращает false
231 Если (ViewModel->CanAddBinding(SelectedProtocolName, StatusMessage))
233   Записывает в StatusMessage значение FText::GetEmpty()
234   Возвращает true
237 Возвращает false
```

<a id="sym-895099"></a>

## SRCProtocolBindingList::HandleAddBindingToolTipText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 240 · function

```
FText SRCProtocolBindingList::HandleAddBindingToolTipText() const
```

AST · строки 240–252

```
242 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
244 Объявляет — const FName& SelectedProtocolName = RCProtocolWidgetsModule.GetSelectedProtocolName();
246 Если (!SelectedProtocolName.IsNone())
248   Возвращает FText::Format(LOCTEXT("AddBindingToolTip", "Add {0} protocol binding."), { FText::FromName(SelectedProtocolName) })
251 Возвращает FText::GetEmpty()
```

<a id="sym-895100"></a>

## SRCProtocolBindingList::OnStartRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 254 · function

```
void SRCProtocolBindingList::OnStartRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

Передаёт управление AwaitingProtocolEntities.Add с аргументами InEntity. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает AwaitingProtocolEntities.Add(InEntity)
```

<a id="sym-895101"></a>

## SRCProtocolBindingList::OnStopRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 259 · function

```
void SRCProtocolBindingList::OnStopRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

Передаёт управление AwaitingProtocolEntities.Remove с аргументами InEntity. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает AwaitingProtocolEntities.Remove(InEntity)
```

<a id="sym-895102"></a>

## SRCProtocolBindingList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 264 · function

```
bool SRCProtocolBindingList::Refresh(bool bNavigateToEnd)
```

AST · строки 264–303

```
266 Вызывает FilteredBindings.Empty(FilteredBindings.Num())
268 Объявляет — IRemoteControlProtocolWidgetsModule& RCProtocolWidgetsModule = IRemoteControlProtocolWidgetsModule::Get();
269 Объявляет — const FName& SelectedProtocolName = RCProtocolWidgetsModule.GetSelectedProtocolName();
271 Перебор — for (const TSharedPtr<FProtocolBindingViewModel>& ProtocolBinding : ViewModel->GetBindings())
273   Если (ProtocolBinding->GetBinding()->GetProtocolName() == SelectedProtocolName)
275     Вызывает FilteredBindings.Add(ProtocolBinding)
279 Если (BindingList.IsValid())
282   Если (!CanAddProtocol())
284     Возвращает false
287   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([bNavigateToEnd, WeakListPtr = TWeakPtr<SRCProtocolBindingList>(StaticCastSharedRef<SRCProtocolBindingList>(AsShared()))]() { if (TSharedPtr<SRCProtocolBindingList> ListPtr = WeakListPtr.Pin()) { ListPtr->BindingList->RequestListRefresh(); if(bNavigateToEnd) { ListPtr->BindingList->ScrollToBottom(); } } }))
299   Возвращает true
302 Возвращает false
```

<a id="sym-895103"></a>

## SRCProtocolBindingList::Refresh::__anon7fa8a4e60802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.cpp, строка 288 · function

```
SRCProtocolBindingList::Refresh::__anon7fa8a4e60802()
```

Лямбда AST · строки 288–297

```
287 Захват лямбды — [bNavigateToEnd, WeakListPtr = TWeakPtr<SRCProtocolBindingList>(StaticCastSharedRef<SRCProtocolBindingList>(AsShared()))]
289 Если (TSharedPtr<SRCProtocolBindingList> ListPtr = WeakListPtr.Pin())
291   Вызывает ListPtr->BindingList->RequestListRefresh()
292   Если (bNavigateToEnd)
294     Вызывает ListPtr->BindingList->ScrollToBottom()
```

<a id="sym-895104"></a>

## SRCProtocolBindingList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 23 · function

```
SRCProtocolBindingList::SLATE_BEGIN_ARGS(SRCProtocolBindingList)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-895105"></a>

## SRCProtocolBindingList::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 25 · prototype

```
SRCProtocolBindingList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895106"></a>

## SRCProtocolBindingList::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 31 · prototype

```
void SRCProtocolBindingList::AddProtocolBinding(const FName InProtocolName)
```

[Разбор связанной реализации](symbols-0896.md#sym-895096)

Комментарий исходника

```
~ Begin IRCProtocolBindingList Interface
```

<a id="sym-895107"></a>

## SRCProtocolBindingList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 32 · prototype

```
URemoteControlPreset * SRCProtocolBindingList::GetPreset() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895095)

<a id="sym-895108"></a>

## SRCProtocolBindingList::GetAwaitingProtocolEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 35 · function

```
FRemoteControlProtocolEntitySet SRCProtocolBindingList::GetAwaitingProtocolEntities() const
```

AST · строки 35–38

```
37 Возвращает AwaitingProtocolEntities
```

<a id="sym-895109"></a>

## SRCProtocolBindingList::OnStartRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 43 · prototype

```
void SRCProtocolBindingList::OnStartRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

[Разбор связанной реализации](symbols-0896.md#sym-895100)

Комментарий исходника

```
Start recording incoming protocol message handler
```

<a id="sym-895110"></a>

## SRCProtocolBindingList::OnStopRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 46 · prototype

```
void SRCProtocolBindingList::OnStopRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

[Разбор связанной реализации](symbols-0896.md#sym-895101)

Комментарий исходника

```
Stop recording incoming protocol message handler
```

<a id="sym-895111"></a>

## SRCProtocolBindingList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 49 · prototype

```
bool SRCProtocolBindingList::Refresh(bool bNavigateToEnd=false)
```

[Разбор связанной реализации](symbols-0896.md#sym-895102)

Комментарий исходника

```
Refresh protocol binding list. Returns false if the backing widget wasn't valid.
```

<a id="sym-895112"></a>

## SRCProtocolBindingList::ConstructBindingWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 55 · prototype

```
TSharedRef<ITableRow> SRCProtocolBindingList::ConstructBindingWidget(TSharedPtr<IRCTreeNodeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895097)

Комментарий исходника

```
Constructs a single item in the list.
```

<a id="sym-895113"></a>

## SRCProtocolBindingList::CanAddProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 58 · prototype

```
bool SRCProtocolBindingList::CanAddProtocol()
```

[Разбор связанной реализации](symbols-0896.md#sym-895098)

Комментарий исходника

```
Check if the bound entity type is supported by Protocol.
```

<a id="sym-895114"></a>

## SRCProtocolBindingList::HandleAddBindingToolTipText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 61 · prototype

```
FText SRCProtocolBindingList::HandleAddBindingToolTipText() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895099)

Комментарий исходника

```
Retrieves the appropriate tooltip based on the active protocol.
```

<a id="sym-895115"></a>

## SRCProtocolBindingList::OnGetPrimaryLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 64 · function

```
float SRCProtocolBindingList::OnGetPrimaryLeftColumnWidth() const
```

AST · строки 64–67

```
66 Возвращает 1.0f - PrimaryColumnWidth
```

<a id="sym-895116"></a>

## SRCProtocolBindingList::OnGetPrimaryRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 69 · function

```
float SRCProtocolBindingList::OnGetPrimaryRightColumnWidth() const
```

AST · строки 69–72

```
71 Возвращает PrimaryColumnWidth
```

<a id="sym-895117"></a>

## SRCProtocolBindingList::OnSetPrimaryColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 74 · function

```
void SRCProtocolBindingList::OnSetPrimaryColumnWidth(float InWidth)
```

Выполняет присваивание PrimaryColumnWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в PrimaryColumnWidth значение InWidth
```

<a id="sym-895118"></a>

## SRCProtocolBindingList::OnGetSecondaryLeftColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 80 · function

```
float SRCProtocolBindingList::OnGetSecondaryLeftColumnWidth() const
```

AST · строки 80–83

```
82 Возвращает 1.0f - SecondaryColumnWidth
```

<a id="sym-895119"></a>

## SRCProtocolBindingList::OnGetSecondaryRightColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 85 · function

```
float SRCProtocolBindingList::OnGetSecondaryRightColumnWidth() const
```

AST · строки 85–88

```
87 Возвращает SecondaryColumnWidth
```

<a id="sym-895120"></a>

## SRCProtocolBindingList::OnSetSecondaryColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolBindingList.h, строка 90 · function

```
void SRCProtocolBindingList::OnSetSecondaryColumnWidth(float InWidth)
```

Выполняет присваивание SecondaryColumnWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в SecondaryColumnWidth значение InWidth
```

<a id="sym-895121"></a>

## SRCProtocolEntity::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.cpp, строка 18 · function

```
void SRCProtocolEntity::Construct(const FArguments & InArgs,const TSharedRef<FProtocolBindingViewModel> & InViewModel)
```

AST · строки 18–36

```
20 Записывает в ViewModel значение InViewModel
22 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 5.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ CreateStructureDetailView() ] ] ]
```

<a id="sym-895122"></a>

## SRCProtocolEntity::CreateStructureDetailView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.cpp, строка 38 · function

```
TSharedRef<SWidget> SRCProtocolEntity::CreateStructureDetailView()
```

AST · строки 38–95

```
40 Объявляет — const TSharedPtr<FStructOnScope> StructOnScope = ViewModel->GetBinding()->GetStructOnScope();
41 Если (!StructOnScope || !StructOnScope->IsValid())
43   Возвращает SNew(STextBlock).Text(LOCTEXT("MappingItemError", "Mapping Item Error"))
46 Объявляет — FStructureDetailsViewArgs StructViewArgs;
47 Объявляет — FDetailsViewArgs ViewArgs;
50 Записывает в StructViewArgs.bShowObjects значение true
51 Записывает в StructViewArgs.bShowAssets значение true
52 Записывает в StructViewArgs.bShowClasses значение true
53 Записывает в StructViewArgs.bShowInterfaces значение true
55 Записывает в ViewArgs.bAllowSearch значение false
56 Записывает в ViewArgs.bHideSelectionTip значение false
57 Записывает в ViewArgs.bShowObjectLabel значение false
59 Объявляет — static FName PropertyEditorModuleName = "PropertyEditor";
60 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
62 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView(ViewArgs, StructViewArgs, StructOnScope, LOCTEXT("Struct", "Struct View"));
63 Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().AddLambda([this](const FPropertyChangedEvent& PropertyChangedEvent) { // Ignore temporary interaction (dropdown opened, etc.) if(PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet) { ViewModel->NotifyChanged(); } FRemoteControlProtocolBinding* Binding = ViewModel->GetBinding(); TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(Binding->GetProtocolName()); if (Protocol.IsValid()) { // Re-bound to update channel, etc. // Unbind in case already bound const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> EntityPtr = Binding->GetRemoteControlProtocolEntityPtr(); Protocol->Unbind(EntityPtr); // Bind/Rebind Protocol->Bind(EntityPtr); } const TWeakObjectPtr<URemoteControlPreset> Preset = ViewModel->GetPreset(); if (Preset.IsValid()) { // Have to mark dirty when changed by this widget, it's not automatically propagated for StructOnScope Preset->MarkPackageDirty(); } })
94 Возвращает StructureDetailsView->GetWidget().ToSharedRef()
```

<a id="sym-895123"></a>

## SRCProtocolEntity::CreateStructureDetailView::__anon3fa03b6c0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.cpp, строка 64 · function

```
SRCProtocolEntity::CreateStructureDetailView::__anon3fa03b6c0102(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 64–92

```
63 Захват лямбды — [this]
66 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
68   Вызывает ViewModel->NotifyChanged()
71 Объявляет — FRemoteControlProtocolBinding* Binding = ViewModel->GetBinding();
73 Объявляет — TSharedPtr<IRemoteControlProtocol> Protocol = IRemoteControlProtocolModule::Get().GetProtocolByName(Binding->GetProtocolName());
74 Если (Protocol.IsValid())
79   Объявляет — const TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> EntityPtr = Binding->GetRemoteControlProtocolEntityPtr();
80   Вызывает Protocol->Unbind(EntityPtr)
83   Вызывает Protocol->Bind(EntityPtr)
86 Объявляет — const TWeakObjectPtr<URemoteControlPreset> Preset = ViewModel->GetPreset();
87 Если (Preset.IsValid())
90   Вызывает Preset->MarkPackageDirty()
```

<a id="sym-895124"></a>

## SRCProtocolEntity::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.h, строка 16 · function

```
SRCProtocolEntity::SLATE_BEGIN_ARGS(SRCProtocolEntity)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-895125"></a>

## SRCProtocolEntity::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.h, строка 18 · prototype

```
SRCProtocolEntity::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895126"></a>

## SRCProtocolEntity::CreateStructureDetailView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolEntity.h, строка 27 · prototype

```
TSharedRef<SWidget> SRCProtocolEntity::CreateStructureDetailView()
```

[Разбор связанной реализации](symbols-0896.md#sym-895122)

Комментарий исходника

```
Creates the widget for the current Protocol Binding implementation struct.
```

<a id="sym-895127"></a>

## SRCProtocolRange::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 17 · function

```
void SRCProtocolRange::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FProtocolRangeViewModel> & InViewModel)
```

AST · строки 17–140

```
19 Объявляет — constexpr float Padding = 2.0f;
20 Объявляет — static FLinearColor BackgroundColor = FLinearColor::FromSRGBColor({83, 83, 83});
22 Записывает в ViewModel значение InViewModel
23 Записывает в PrimaryColumnSizeData значение InArgs._PrimaryColumnSizeData
24 Записывает в SecondaryColumnSizeData значение InArgs._SecondaryColumnSizeData
26 Вызывает ViewModel->OnChanged().AddSP(this, &SRCProtocolRange::OnViewModelChanged)
28 Объявляет — const TSharedPtr<SWidget> LeftWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.f, 4.f, 0.f, 0.f) .AutoWidth() [ MakeInput() ];
39 Объявляет — const TSharedPtr<SWidget> RightWidget = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 4.f, 0.f, 0.f) .FillWidth(1.0f) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ MakeOutput() ] ] // Copies current property value + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SRCProtocolRange::CopyFromCurrentPropertyValue) .ToolTipText(LOCTEXT("UsePropertyValue", "Use current property value.")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Use")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Validation warning + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SRCBindingWarning) .Status_Lambda([this]() { FText StatusMessage; return ViewModel->IsValid(StatusMessage) ? ERCBindingWarningStatus::Ok : ERCBindingWarningStatus::Warning; }) .StatusMessage_Lambda([this]() { FText StatusMessage; ViewModel->IsValid(StatusMessage); return StatusMessage; }) ] // Delete button container + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f, 0.f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked(this, &SRCProtocolRange::OnDelete) .ContentPadding(2.f) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.X")) ] ];
120 Вызывает STableRow::Construct( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.f) [ SNew(RemoteControlProtocolWidgetUtils::SCustomSplitter) .LeftWidget(LeftWidget.ToSharedRef()) .RightWidget(RightWidget.ToSharedRef()) .ColumnSizeData(PrimaryColumnSizeData) ] ], InOwnerTableView)
```

<a id="sym-895128"></a>

## SRCProtocolRange::Construct::__anon7e014e7c0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 87 · function

```
SRCProtocolRange::Construct::__anon7e014e7c0102()
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — [this]
88 Объявляет — FText StatusMessage;
89 Возвращает ViewModel->IsValid(StatusMessage) ? ERCBindingWarningStatus::Ok : ERCBindingWarningStatus::Warning
```

<a id="sym-895129"></a>

## SRCProtocolRange::Construct::__anon7e014e7c0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 92 · function

```
SRCProtocolRange::Construct::__anon7e014e7c0202()
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — [this]
93 Объявляет — FText StatusMessage;
94 Вызывает ViewModel->IsValid(StatusMessage)
95 Возвращает StatusMessage
```

<a id="sym-895130"></a>

## SRCProtocolRange::MakeInput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 142 · function

```
TSharedRef<SWidget> SRCProtocolRange::MakeInput()
```

AST · строки 142–174

```
144 Объявляет — TSharedPtr<SWidget> Widget;
146 Если (UObject* InputContainer = ViewModel->GetInputContainer())
148   Записывает в InputPropertyView значение SNew(SPropertyView) .Object(InputContainer) .RootPropertyName("Value") .NameVisibility(EPropertyNameVisibility::Show) .DisplayName(LOCTEXT("ProtocolRangeInput", "Input")) .ResizableColumn(false) .Spacing(10.0f) .ColumnPadding(true)
157   Вызывает ViewModel->CopyInputValue(GetInputPropertyHandle())
158   Записывает в OnInputProxyPropertyChangedHandle значение InputPropertyView->OnFinishedChangingProperties().AddSP(this, &SRCProtocolRange::OnInputProxyChanged)
160   Записывает в Widget значение InputPropertyView
163 Если (!Widget.IsValid())
165   Объявляет — const FProperty* Property = ViewModel->GetInputProperty();
166   Записывает в Widget значение SNew(SBox) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Unsupported Type: %s"), (Property ? *Property->GetClass()->GetName() : TEXT("Unknown"))))) ]
173 Возвращает Widget.ToSharedRef()
```

<a id="sym-895131"></a>

## SRCProtocolRange::MakeOutput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 176 · function

```
TSharedRef<SWidget> SRCProtocolRange::MakeOutput()
```

AST · строки 176–206

```
178 Объявляет — TSharedPtr<SWidget> Widget;
180 Если (UObject* OutputContainer = ViewModel->GetOutputContainer())
182   Записывает в OutputPropertyView значение SNew(SPropertyView) .Object(OutputContainer) .RootPropertyName("Value") .ColumnSizeData(SecondaryColumnSizeData) .Spacing(10.0f) .ColumnPadding(true)
189   Вызывает ViewModel->CopyOutputValue(GetOutputPropertyHandle())
190   Вызывает OutputPropertyView->Refresh()
191   Записывает в OnOutputProxyPropertyChangedHandle значение OutputPropertyView->OnFinishedChangingProperties().AddSP(this, &SRCProtocolRange::OnOutputProxyChanged)
193   Записывает в Widget значение OutputPropertyView
196 Если (!Widget.IsValid())
198   Объявляет — const FProperty* Property = ViewModel->GetProperty().Get();
199   Записывает в Widget значение SNew(SBox) [ SNew(STextBlock).Text(FText::FromString(FString::Printf(TEXT("Unsupported Type: %s"), (Property ? *Property->GetClass()->GetName() : TEXT("Unknown"))))) ]
205 Возвращает Widget.ToSharedRef()
```

<a id="sym-895132"></a>

## SRCProtocolRange::CopyFromCurrentPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 208 · function

```
FReply SRCProtocolRange::CopyFromCurrentPropertyValue() const
```

AST · строки 208–212

```
210 Вызывает ViewModel->CopyFromCurrentPropertyValue()
211 Возвращает FReply::Handled()
```

<a id="sym-895133"></a>

## SRCProtocolRange::OnDelete

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 214 · function

```
FReply SRCProtocolRange::OnDelete() const
```

AST · строки 214–218

```
216 Вызывает ViewModel->Remove()
217 Возвращает FReply::Handled()
```

<a id="sym-895134"></a>

## OnProxyPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 220 · function

```
void OnProxyPropertyChanged(const FPropertyChangedEvent & InEvent,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TFunction<void (const TSharedPtr<IPropertyHandle> &)> & InSetter)
```

AST · строки 220–227

```
223 Если (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle())
225   Вызывает InSetter(InPropertyHandle)
```

<a id="sym-895135"></a>

## SRCProtocolRange::GetInputPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 229 · function

```
TSharedPtr<IPropertyHandle> SRCProtocolRange::GetInputPropertyHandle() const
```

AST · строки 229–237

```
231 Если (InputPropertyView.IsValid())
233   Возвращает InputPropertyView->GetPropertyHandle()
236 Возвращает nullptr
```

<a id="sym-895136"></a>

## SRCProtocolRange::GetOutputPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 239 · function

```
TSharedPtr<IPropertyHandle> SRCProtocolRange::GetOutputPropertyHandle() const
```

AST · строки 239–247

```
241 Если (OutputPropertyView.IsValid())
243   Возвращает OutputPropertyView->GetPropertyHandle()
246 Возвращает nullptr
```

<a id="sym-895137"></a>

## SRCProtocolRange::OnInputProxyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 249 · function

```
void SRCProtocolRange::OnInputProxyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 249–256

```
251 Вызывает OnProxyPropertyChanged(InEvent, GetInputPropertyHandle(), [&](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { ViewModel->SetInputData(InPropertyHandle); })
255 Вызывает InputPropertyView->Refresh()
```

<a id="sym-895138"></a>

## SRCProtocolRange::OnInputProxyChanged::__anon7e014e7c0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 252 · function

```
SRCProtocolRange::OnInputProxyChanged::__anon7e014e7c0302(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&]
253 Вызывает ViewModel->SetInputData(InPropertyHandle)
```

<a id="sym-895139"></a>

## SRCProtocolRange::OnOutputProxyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 258 · function

```
void SRCProtocolRange::OnOutputProxyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 258–265

```
260 Вызывает OnProxyPropertyChanged(InEvent, GetOutputPropertyHandle(), [&](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { ViewModel->SetOutputData(InPropertyHandle); })
264 Вызывает OutputPropertyView->Refresh()
```

<a id="sym-895140"></a>

## SRCProtocolRange::OnOutputProxyChanged::__anon7e014e7c0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 261 · function

```
SRCProtocolRange::OnOutputProxyChanged::__anon7e014e7c0402(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&]
262 Вызывает ViewModel->SetOutputData(InPropertyHandle)
```

<a id="sym-895141"></a>

## SRCProtocolRange::OnViewModelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.cpp, строка 267 · function

```
void SRCProtocolRange::OnViewModelChanged() const
```

AST · строки 267–274

```
270 Если (InputPropertyView.IsValid())
272   Вызывает InputPropertyView->Refresh()
```

<a id="sym-895142"></a>

## SRCProtocolRange::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 25 · function

```
SRCProtocolRange::SLATE_BEGIN_ARGS(SRCProtocolRange)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-895143"></a>

## SRCProtocolRange::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 27 · prototype

```
SRCProtocolRange::SLATE_ARGUMENT(TSharedPtr<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>,PrimaryColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895144"></a>

## SRCProtocolRange::MakeInput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 35 · prototype

```
TSharedRef<SWidget> SRCProtocolRange::MakeInput()
```

[Разбор связанной реализации](symbols-0896.md#sym-895130)

Комментарий исходника

```
Resolve the input widget.
```

<a id="sym-895145"></a>

## SRCProtocolRange::MakeOutput

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 38 · prototype

```
TSharedRef<SWidget> SRCProtocolRange::MakeOutput()
```

[Разбор связанной реализации](symbols-0896.md#sym-895131)

Комментарий исходника

```
Resolve the output widget.
```

<a id="sym-895146"></a>

## SRCProtocolRange::CopyFromCurrentPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 41 · prototype

```
FReply SRCProtocolRange::CopyFromCurrentPropertyValue() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895132)

Комментарий исходника

```
Copies current property value to this range's output value.
```

<a id="sym-895147"></a>

## SRCProtocolRange::OnDelete

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 44 · prototype

```
FReply SRCProtocolRange::OnDelete() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895133)

Комментарий исходника

```
Called when this ProtocolRange is deleted.
```

<a id="sym-895148"></a>

## SRCProtocolRange::GetInputPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 50 · prototype

```
TSharedPtr<IPropertyHandle> SRCProtocolRange::GetInputPropertyHandle() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895135)

<a id="sym-895149"></a>

## SRCProtocolRange::GetOutputPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 51 · prototype

```
TSharedPtr<IPropertyHandle> SRCProtocolRange::GetOutputPropertyHandle() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895136)

<a id="sym-895150"></a>

## SRCProtocolRange::OnInputProxyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 54 · prototype

```
void SRCProtocolRange::OnInputProxyChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895137)

Комментарий исходника

```
Applies proxy data to actual.
```

<a id="sym-895151"></a>

## SRCProtocolRange::OnOutputProxyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 57 · prototype

```
void SRCProtocolRange::OnOutputProxyChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895139)

Комментарий исходника

```
Applies proxy data to actual.
```

<a id="sym-895152"></a>

## SRCProtocolRange::OnViewModelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRange.h, строка 60 · prototype

```
void SRCProtocolRange::OnViewModelChanged() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895141)

Комментарий исходника

```
Called whenever the viewmodel changes.
```

<a id="sym-895153"></a>

## SRCProtocolRangeList::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 16 · function

```
void SRCProtocolRangeList::Construct(const FArguments & InArgs,const TSharedRef<FProtocolBindingViewModel> & InViewModel)
```

AST · строки 16–80

```
18 Объявляет — constexpr float Padding = 2.0f;
19 Записывает в ViewModel значение InViewModel
20 Записывает в PrimaryColumnSizeData значение InArgs._PrimaryColumnSizeData
21 Записывает в SecondaryColumnSizeData значение InArgs._SecondaryColumnSizeData
23 Записывает в ListView значение SNew(SListView<TSharedPtr<FProtocolRangeViewModel>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&ViewModel->GetRanges()) .OnGenerateRow(this, &SRCProtocolRangeList::OnGenerateRow) .AllowOverscroll(EAllowOverscroll::No)
29 Вызывает ViewModel->OnRangeMappingAdded().AddSP(this, &SRCProtocolRangeList::OnRangeMappingAdded)
30 Вызывает ViewModel->OnRangeMappingRemoved().AddSP(this, &SRCProtocolRangeList::OnRangeMappingRemoved)
31 Вызывает ViewModel->OnChanged().AddSP(this, &SRCProtocolRangeList::OnViewModelChanged)
33 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(1, 1, 1, Padding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(0.0f, 4.0f, 4.0f, 4.0f)) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .HAlign(HAlign_Fill) [ ConstructHeader() ] ] // Channel muting /* + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight(1.0f) [ ConstructChannelMuter() ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ] ] */ + SVerticalBox::Slot() .Padding(Padding) [ ListView.ToSharedRef() ] ]
```

<a id="sym-895154"></a>

## SRCProtocolRangeList::GetDesiredWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 82 · function

```
void SRCProtocolRangeList::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 82–86

```
84 Записывает в OutMinDesiredWidth значение 170.0f
85 Записывает в OutMaxDesiredWidth значение 170.0f
```

<a id="sym-895155"></a>

## SRCProtocolRangeList::ConstructHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 88 · function

```
TSharedRef<SWidget> SRCProtocolRangeList::ConstructHeader()
```

AST · строки 88–176

```
90 Объявляет — const TSharedPtr<SWidget> LeftWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f) .AutoWidth() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Ranges", "Ranges")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ];
111 Объявляет — const TSharedPtr<SWidget> RightWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] // Add new range button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("AddRangeTooltip", "Add a new range")) .OnClicked_Lambda([this]() { ViewModel->AddRangeMapping(); return FReply::Handled(); }) .ContentPadding(FMargin(4.0f, 2.0f)) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Plus")) ] ] // Delete *all* ranges button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("DeleteRangesTooltip", "Delete all ranges")) .OnClicked_Lambda([this]() { ViewModel->RemoveAllRangeMappings(); return FReply::Handled(); }) .ContentPadding(FMargin(4.0f, 2.0f)) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.X")) ] ];
165 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(RemoteControlProtocolWidgetUtils::SCustomSplitter) .LeftWidget(LeftWidget.ToSharedRef()) .RightWidget(RightWidget.ToSharedRef()) .ColumnSizeData(PrimaryColumnSizeData) ];
175 Возвращает Widget
```

<a id="sym-895156"></a>

## SRCProtocolRangeList::ConstructHeader::__anona7b354b80102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 129 · function

```
SRCProtocolRangeList::ConstructHeader::__anona7b354b80102()
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [this]
130 Вызывает ViewModel->AddRangeMapping()
131 Возвращает FReply::Handled()
```

<a id="sym-895157"></a>

## SRCProtocolRangeList::ConstructHeader::__anona7b354b80202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 152 · function

```
SRCProtocolRangeList::ConstructHeader::__anona7b354b80202()
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this]
153 Вызывает ViewModel->RemoveAllRangeMappings()
154 Возвращает FReply::Handled()
```

<a id="sym-895158"></a>

## SRCProtocolRangeList::ConstructChannelMuter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 178 · function

```
TSharedRef<SWidget> SRCProtocolRangeList::ConstructChannelMuter()
```

AST · строки 178–219

```
180 Объявляет — const TSharedPtr<SWidget> LeftWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f) .AutoWidth() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("Channels", "Channels")) ];
200 Объявляет — const TSharedPtr<SWidget> RightWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) ];
208 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(RemoteControlProtocolWidgetUtils::SCustomSplitter) .LeftWidget(LeftWidget.ToSharedRef()) .RightWidget(RightWidget.ToSharedRef()) .ColumnSizeData(PrimaryColumnSizeData) ];
218 Возвращает Widget
```

<a id="sym-895159"></a>

## SRCProtocolRangeList::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 221 · function

```
TSharedRef<ITableRow> SRCProtocolRangeList::OnGenerateRow(TSharedPtr<FProtocolRangeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 221–227

```
223 Вызывает check(InViewModel.IsValid())
224 Возвращает SNew(SRCProtocolRange, InOwnerTable, InViewModel.ToSharedRef()) .PrimaryColumnSizeData(PrimaryColumnSizeData) .SecondaryColumnSizeData(SecondaryColumnSizeData)
```

<a id="sym-895160"></a>

## SRCProtocolRangeList::OnRangeMappingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 229 · function

```
void SRCProtocolRangeList::OnRangeMappingAdded(TSharedRef<FProtocolRangeViewModel> InRangeViewModel) const
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает Refresh()
```

<a id="sym-895161"></a>

## SRCProtocolRangeList::OnRangeMappingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 234 · function

```
void SRCProtocolRangeList::OnRangeMappingRemoved(FGuid InRangeId) const
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает Refresh()
```

<a id="sym-895162"></a>

## SRCProtocolRangeList::OnViewModelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 239 · function

```
void SRCProtocolRangeList::OnViewModelChanged() const
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает Refresh()
```

<a id="sym-895163"></a>

## SRCProtocolRangeList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.cpp, строка 244 · function

```
void SRCProtocolRangeList::Refresh() const
```

AST · строки 244–250

```
246 Если (ListView.IsValid())
248   Вызывает ListView->RequestListRefresh()
```

<a id="sym-895164"></a>

## SRCProtocolRangeList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 22 · function

```
SRCProtocolRangeList::SLATE_BEGIN_ARGS(SRCProtocolRangeList)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-895165"></a>

## SRCProtocolRangeList::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 24 · prototype

```
SRCProtocolRangeList::SLATE_ARGUMENT(TSharedPtr<RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData>,PrimaryColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895166"></a>

## SRCProtocolRangeList::GetDesiredWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 29 · prototype

```
void SRCProtocolRangeList::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-0896.md#sym-895154)

<a id="sym-895167"></a>

## SRCProtocolRangeList::ConstructHeader

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 33 · prototype

```
TSharedRef<SWidget> SRCProtocolRangeList::ConstructHeader()
```

[Разбор связанной реализации](symbols-0896.md#sym-895155)

Комментарий исходника

```
Constructs the header widget with array controls.
```

<a id="sym-895168"></a>

## SRCProtocolRangeList::ConstructChannelMuter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 36 · prototype

```
TSharedRef<SWidget> SRCProtocolRangeList::ConstructChannelMuter()
```

[Разбор связанной реализации](symbols-0896.md#sym-895158)

Комментарий исходника

```
Constructs  the channel muting widget (if supported for type).
```

<a id="sym-895169"></a>

## SRCProtocolRangeList::OnGenerateRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 39 · prototype

```
TSharedRef<ITableRow> SRCProtocolRangeList::OnGenerateRow(TSharedPtr<FProtocolRangeViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895159)

Комментарий исходника

```
Constructs an individual widget per range binding.
```

<a id="sym-895170"></a>

## SRCProtocolRangeList::OnRangeMappingAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 42 · prototype

```
void SRCProtocolRangeList::OnRangeMappingAdded(TSharedRef<FProtocolRangeViewModel> InRangeViewModel) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895160)

Комментарий исходника

```
Called when a range mapping is added.
```

<a id="sym-895171"></a>

## SRCProtocolRangeList::OnRangeMappingRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 45 · prototype

```
void SRCProtocolRangeList::OnRangeMappingRemoved(FGuid InRangeId) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895161)

Комментарий исходника

```
Called when a range mapping is removed.
```

<a id="sym-895172"></a>

## SRCProtocolRangeList::OnViewModelChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 48 · prototype

```
void SRCProtocolRangeList::OnViewModelChanged() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895162)

Комментарий исходника

```
Called whenever the viewmodel changes.
```

<a id="sym-895173"></a>

## SRCProtocolRangeList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolRangeList.h, строка 51 · prototype

```
void SRCProtocolRangeList::Refresh() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895163)

Комментарий исходника

```
Refresh ListView.
```

<a id="sym-895174"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.cpp, строка 10 · function

```
void RemoteControlProtocolWidgetUtils::SConstrainedBox::Construct(const FArguments & InArgs)
```

AST · строки 10–19

```
12 Записывает в MinWidth значение InArgs._MinWidth
13 Записывает в MaxWidth значение InArgs._MaxWidth
15 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-895175"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::ComputeDesiredSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.cpp, строка 21 · function

```
FVector2D RemoteControlProtocolWidgetUtils::SConstrainedBox::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

AST · строки 21–42

```
23 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
24 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
26 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f)
28   Возвращает SCompoundWidget::ComputeDesiredSize(InLayoutScaleMultiplier)
30 Иначе
32   Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
34   Объявляет — float XVal = FMath::Max(MinWidthVal, ChildSize.X);
35   Если (MaxWidthVal >= MinWidthVal)
37     Записывает в XVal значение FMath::Min(MaxWidthVal, XVal)
40   Возвращает FVector2D(XVal, ChildSize.Y)
```

<a id="sym-895176"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.cpp, строка 44 · function

```
void RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct(const FArguments & InArgs)
```

AST · строки 44–89

```
46 Объявляет — SSplitter::FArguments Args;
47 Вызывает SSplitter::Construct(Args .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .ResizeMode(ESplitterResizeMode::Fill))
53 Записывает в ColumnSizeData значение InArgs._ColumnSizeData
55 Операция — AddSlot() .Value(ColumnSizeData->LeftColumnWidth) .OnSlotResized(FOnSlotResized::CreateLambda([](float InNewWidth) -> void { // This has to be bound or the splitter will take it upon itself to determine the size // We do nothing here because it is handled by the column size data })) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 5.0f, 0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.f) [ InArgs._LeftWidget.ToSharedRef() ] ]
75 Операция — AddSlot() .Value(InArgs._ColumnSizeData->RightColumnWidth) .OnSlotResized(ColumnSizeData->OnWidthChanged) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.f) [ InArgs._RightWidget.ToSharedRef() ] ]
```

<a id="sym-895177"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct::__anonc4b977460102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.cpp, строка 58 · function

```
void RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct::__anonc4b977460102(float InNewWidth)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — []
58 Пустое тело функции.
```

<a id="sym-895178"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::OnArrangeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.cpp, строка 91 · function

```
void RemoteControlProtocolWidgetUtils::SCustomSplitter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 91–111

```
93 Если (Children.Num() > 1)
95   Объявляет — const FSlot& LeftChild = Children[0];
97   Объявляет — const FVector2D AllottedSize = AllottedGeometry.GetLocalSize();
99   Объявляет — FVector2D LocalPosition = FVector2D::ZeroVector;
100   Объявляет — FVector2D LocalSize(AllottedSize.X * ColumnSizeData->LeftColumnWidth.Get(0.f), AllottedSize.Y);
102   Вызывает ArrangedChildren.AddWidget(EVisibility::Visible, AllottedGeometry.MakeChild(LeftChild.GetWidget(), LocalPosition, LocalSize))
104   Объявляет — const FSlot& RightChild = Children[1];
106   Записывает в LocalPosition значение FVector2D(LocalSize.X, 0.f)
107   Записывает в LocalSize.X значение AllottedSize.X * ColumnSizeData->RightColumnWidth.Get(0.f)
109   Вызывает ArrangedChildren.AddWidget(EVisibility::Visible, AllottedGeometry.MakeChild(RightChild.GetWidget(), LocalPosition, LocalSize))
```

<a id="sym-895179"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 16 · function

```
RemoteControlProtocolWidgetUtils::SConstrainedBox::SLATE_BEGIN_ARGS(SConstrainedBox)
```

AST · строки 16–19

```
17 Инициализирует — : _MinWidth() , _MaxWidth()
19 Пустое тело функции.
```

<a id="sym-895180"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 20 · prototype

```
RemoteControlProtocolWidgetUtils::SConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-895181"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 27 · prototype

```
void RemoteControlProtocolWidgetUtils::SConstrainedBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895174)

<a id="sym-895182"></a>

## RemoteControlProtocolWidgetUtils::SConstrainedBox::ComputeDesiredSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 28 · prototype

```
FVector2D RemoteControlProtocolWidgetUtils::SConstrainedBox::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895175)

<a id="sym-895183"></a>

## RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData::SetColumnWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 42 · function

```
void RemoteControlProtocolWidgetUtils::FPropertyViewColumnSizeData::SetColumnWidth(float InWidth)
```

Передаёт управление OnWidthChanged.ExecuteIfBound с аргументами InWidth. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnWidthChanged.ExecuteIfBound(InWidth)
```

<a id="sym-895184"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 51 · function

```
RemoteControlProtocolWidgetUtils::SCustomSplitter::SLATE_BEGIN_ARGS(SCustomSplitter)
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-895185"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 53 · prototype

```
RemoteControlProtocolWidgetUtils::SCustomSplitter::SLATE_ARGUMENT(TSharedPtr<SWidget>,LeftWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895186"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::~SCustomSplitter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 58 · prototype

```
RemoteControlProtocolWidgetUtils::SCustomSplitter::~SCustomSplitter()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-895187"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 60 · prototype

```
void RemoteControlProtocolWidgetUtils::SCustomSplitter::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895176)

<a id="sym-895188"></a>

## RemoteControlProtocolWidgetUtils::SCustomSplitter::OnArrangeChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Private/Widgets/SRCProtocolShared.h, строка 62 · prototype

```
void RemoteControlProtocolWidgetUtils::SCustomSplitter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895178)

<a id="sym-895189"></a>

## IRCProtocolBindingList::~IRCProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 20 · prototype

```
IRCProtocolBindingList::~IRCProtocolBindingList()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-895190"></a>

## IRCProtocolBindingList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 23 · prototype

```
URemoteControlPreset * IRCProtocolBindingList::GetPreset() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895191"></a>

## IRCProtocolBindingList::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 26 · prototype

```
void IRCProtocolBindingList::AddProtocolBinding(const FName InProtocolName)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895192"></a>

## IRCProtocolBindingList::GetAwaitingProtocolEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 29 · prototype

```
FRemoteControlProtocolEntitySet IRCProtocolBindingList::GetAwaitingProtocolEntities() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895193"></a>

## IRCProtocolBindingList::OnStartRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 32 · prototype

```
void IRCProtocolBindingList::OnStartRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895194"></a>

## IRCProtocolBindingList::OnStopRecording

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 35 · prototype

```
void IRCProtocolBindingList::OnStopRecording(TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InEntity)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895195"></a>

## IRCProtocolBindingList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRCProtocolBindingList.h, строка 38 · prototype

```
bool IRCProtocolBindingList::Refresh(bool bNavigateToEnd=false)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895196"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnProtocolBindingAddedOrRemoved,ERCProtocolBinding::Op)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProtocolBindingAddedOrRemoved,ERCProtocolBinding::Op). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-895197"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActiveProtocolChanged,const FName)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveProtocolChanged,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-895198"></a>

## IRemoteControlProtocolWidgetsModule::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 28 · function

```
IRemoteControlProtocolWidgetsModule & IRemoteControlProtocolWidgetsModule::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FName ModuleName = "RemoteControlProtocolWidgets";
31 Возвращает FModuleManager::LoadModuleChecked<IRemoteControlProtocolWidgetsModule>(ModuleName)
```

<a id="sym-895199"></a>

## IRemoteControlProtocolWidgetsModule::AddProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 35 · prototype

```
void IRemoteControlProtocolWidgetsModule::AddProtocolBinding(const FName InProtocolName)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895200"></a>

## IRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 38 · prototype

```
TSharedRef<SWidget> IRemoteControlProtocolWidgetsModule::GenerateDetailsForEntity(URemoteControlPreset * InPreset,const FGuid & InFieldId,const EExposedFieldType & InFieldType=EExposedFieldType::Invalid)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895201"></a>

## IRemoteControlProtocolWidgetsModule::ResetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 41 · prototype

```
void IRemoteControlProtocolWidgetsModule::ResetProtocolBindingList()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895202"></a>

## IRemoteControlProtocolWidgetsModule::GetProtocolBindingList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 44 · prototype

```
TSharedPtr<IRCProtocolBindingList> IRemoteControlProtocolWidgetsModule::GetProtocolBindingList() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895203"></a>

## IRemoteControlProtocolWidgetsModule::GetSelectedProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 47 · prototype

```
const FName IRemoteControlProtocolWidgetsModule::GetSelectedProtocolName() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895204"></a>

## IRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 50 · prototype

```
FOnProtocolBindingAddedOrRemoved & IRemoteControlProtocolWidgetsModule::OnProtocolBindingAddedOrRemoved()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895205"></a>

## IRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/IRemoteControlProtocolWidgetsModule.h, строка 53 · prototype

```
FOnActiveProtocolChanged & IRemoteControlProtocolWidgetsModule::OnActiveProtocolChanged()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895206"></a>

## SRCProtocolMask::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 18 · function

```
SRCProtocolMask::SLATE_BEGIN_ARGS(SRCProtocolMask)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-895207"></a>

## SRCProtocolMask::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 21 · prototype

```
SRCProtocolMask::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895208"></a>

## SRCProtocolMask::CanBeMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 29 · prototype

```
bool SRCProtocolMask::CanBeMasked() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894982)

Комментарий исходника

```
~ Begin : IHasMaskExtensibility Interface
```

<a id="sym-895209"></a>

## SRCProtocolMask::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 30 · prototype

```
EMaskingType SRCProtocolMask::GetMaskingType()
```

[Разбор связанной реализации](symbols-0895.md#sym-894983)

<a id="sym-895210"></a>

## SRCProtocolMask::HasOptionalMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 31 · prototype

```
bool SRCProtocolMask::HasOptionalMask() const
```

[Разбор связанной реализации](symbols-0895.md#sym-894984)

<a id="sym-895211"></a>

## SRCProtocolMask::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 35 · prototype

```
ECheckBoxState SRCProtocolMask::IsMaskEnabled(ERCMask InMaskBit) const
```

[Разбор связанной реализации](symbols-0895.md#sym-894985)

Комментарий исходника

```
~ Begin : SRCProtocolMaskTriplet Interface
```

<a id="sym-895212"></a>

## SRCProtocolMask::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMask.h, строка 36 · prototype

```
void SRCProtocolMask::SetMaskEnabled(ECheckBoxState NewState,ERCMask NewMaskBit)
```

[Разбор связанной реализации](symbols-0895.md#sym-894986)

<a id="sym-895213"></a>

## FRemoteControlProtocolMasking::GetStructsToMaskingTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 44 · prototype

```
const TMap<UScriptStruct *,EMaskingType> & FRemoteControlProtocolMasking::GetStructsToMaskingTypes()
```

[Разбор связанной реализации](symbols-0896.md#sym-895003)

<a id="sym-895214"></a>

## FRemoteControlProtocolMasking::GetOptionalMaskStructs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 45 · prototype

```
const TSet<UScriptStruct * > & FRemoteControlProtocolMasking::GetOptionalMaskStructs()
```

[Разбор связанной реализации](symbols-0896.md#sym-895004)

<a id="sym-895215"></a>

## SRCProtocolMaskTriplet::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 54 · function

```
SRCProtocolMaskTriplet::SLATE_BEGIN_ARGS(SRCProtocolMaskTriplet)
```

AST · строки 54–60

```
55 Инициализирует — : _MaskA() , _MaskB() , _MaskC() , _OptionalMask() , _EnableOptionalMask(false)
60 Пустое тело функции.
```

<a id="sym-895216"></a>

## SRCProtocolMaskTriplet::SLATE_ARGUMENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 61 · prototype

```
SRCProtocolMaskTriplet::SLATE_ARGUMENT(ERCMask,MaskA)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-895217"></a>

## SRCProtocolMaskTriplet::GetMaskLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 81 · prototype

```
FText SRCProtocolMaskTriplet::GetMaskLabel(EMasking::Bits InMaskBitName) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895006)

Комментарий исходника

```
Retrieves the label of the mask button based on type.
```

<a id="sym-895218"></a>

## SRCProtocolMaskTriplet::IsMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 88 · function

```
ECheckBoxState SRCProtocolMaskTriplet::IsMaskEnabled(ERCMask InMaskBit) const
```

AST · строки 88–88

```
88 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-895219"></a>

## SRCProtocolMaskTriplet::LoadMasks

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 91 · prototype

```
void SRCProtocolMaskTriplet::LoadMasks()
```

[Разбор связанной реализации](symbols-0896.md#sym-895007)

Комментарий исходника

```
Soft toggles masks based on active masks.
```

<a id="sym-895220"></a>

## SRCProtocolMaskTriplet::SetMaskEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 96 · function

```
void SRCProtocolMaskTriplet::SetMaskEnabled(ECheckBoxState NewState,ERCMask NewMaskBit)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-895221"></a>

## IHasMaskExtensibility::CanBeMasked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 129 · prototype

```
bool IHasMaskExtensibility::CanBeMasked() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895222"></a>

## IHasMaskExtensibility::GetMaskingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 134 · prototype

```
EMaskingType IHasMaskExtensibility::GetMaskingType()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895223"></a>

## IHasMaskExtensibility::HasOptionalMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/Public/Widgets/Masks/SRCProtocolMaskTriplet.h, строка 139 · prototype

```
bool IHasMaskExtensibility::HasOptionalMask() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895224"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 10 · function

```
FText UAssetDefinition_RemoteControlPreset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "RemoteControlPreset_AssetName", "Remote Control Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("RemoteControlPreset_AssetName", "Remote Control Preset")
```

<a id="sym-895225"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_RemoteControlPreset::GetAssetClass() const
```

Возвращает результат URemoteControlPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает URemoteControlPreset::StaticClass()
```

<a id="sym-895226"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_RemoteControlPreset::GetAssetColor() const
```

Возвращает результат FColor с аргументами 200, 80, 80. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(200, 80, 80)
```

<a id="sym-895227"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RemoteControlPreset::GetAssetCategories() const
```

AST · строки 25–33

```
27 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("RemoteControlPreset_AssetCategory", "Virtual Production")), LOCTEXT("RemoteControlPreset_CategorySection", "Remote Control"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-895228"></a>

## UAssetDefinition_RemoteControlPreset::OpenAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 35 · function

```
EAssetCommandResult UAssetDefinition_RemoteControlPreset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 35–47

```
37 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
38 Перебор — for (UObject* Obj : Objects)
40   Если (URemoteControlPreset* Asset = Cast<URemoteControlPreset>(Obj))
42     Вызывает FRemoteControlPresetEditorToolkit::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset)
46 Возвращает EAssetCommandResult::Handled
```

<a id="sym-895229"></a>

## UAssetDefinition_RemoteControlPreset::CanLocalize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 49 · function

```
FAssetSupportResponse UAssetDefinition_RemoteControlPreset::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-895230"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetOpenSupport

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.cpp, строка 54 · function

```
FAssetOpenSupport UAssetDefinition_RemoteControlPreset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

AST · строки 54–59

```
56 Объявляет — FAssetOpenSupport Support(OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit);
57 Записывает в Support.RequiredToolkitMode значение EToolkitMode::WorldCentric
58 Возвращает Support
```

<a id="sym-895231"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 15 · prototype

```
FText UAssetDefinition_RemoteControlPreset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895224)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-895232"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_RemoteControlPreset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895225)

<a id="sym-895233"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_RemoteControlPreset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895226)

<a id="sym-895234"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RemoteControlPreset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895227)

<a id="sym-895235"></a>

## UAssetDefinition_RemoteControlPreset::OpenAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_RemoteControlPreset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895228)

<a id="sym-895236"></a>

## UAssetDefinition_RemoteControlPreset::CanLocalize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 20 · prototype

```
FAssetSupportResponse UAssetDefinition_RemoteControlPreset::CanLocalize(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895229)

<a id="sym-895237"></a>

## UAssetDefinition_RemoteControlPreset::GetAssetOpenSupport

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetDefinition/AssetDefinition_RemoteControlPreset.h, строка 21 · prototype

```
FAssetOpenSupport UAssetDefinition_RemoteControlPreset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895230)

<a id="sym-895238"></a>

## FRemoteControlPresetEditorToolkit::CreateEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 21 · function

```
TSharedRef<FRemoteControlPresetEditorToolkit> FRemoteControlPresetEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,URemoteControlPreset * InPreset)
```

AST · строки 21–28

```
23 Объявляет — TSharedRef<FRemoteControlPresetEditorToolkit> NewEditor = MakeShared<FRemoteControlPresetEditorToolkit>();
25 Вызывает NewEditor->InitRemoteControlPresetEditor(Mode, InitToolkitHost, InPreset)
27 Возвращает NewEditor
```

<a id="sym-895239"></a>

## FRemoteControlPresetEditorToolkit::InitRemoteControlPresetEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 30 · function

```
void FRemoteControlPresetEditorToolkit::InitRemoteControlPresetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,URemoteControlPreset * InPreset)
```

AST · строки 30–74

```
32 Записывает в Preset значение InPreset
34 Записывает в PanelTab значение FRemoteControlUIModule::Get().CreateRemoteControlPanel(InPreset, InitToolkitHost)
39 Объявляет — TSharedPtr<FTabManager> HostTabManager;
41 Если (InitToolkitHost.IsValid())
43   Записывает в HostTabManager значение InitToolkitHost->GetTabManager()
45 Иначе
47   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
48   Записывает в HostTabManager значение LevelEditorModule.GetLevelEditorTabManager()
51 Если (HostTabManager.IsValid() && HostTabManager->FindExistingLiveTab(FRemoteControlUIModule::RemoteControlPanelTabName).IsValid())
53   Вызывает HostTabManager->TryInvokeTab(FRemoteControlUIModule::RemoteControlPanelTabName)->RequestCloseTab()
56 Вызывает RegisterTabSpawners(InitToolkitHost->GetTabManager().ToSharedRef())
58 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_RemoteControlPresetEditor") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(FRemoteControlUIModule::RemoteControlPanelTabName, ETabState::OpenedTab) ) );
69 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
70 Объявляет — constexpr bool bCreateDefaultToolbar = true;
71 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, RemoteControlPanelAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultStandaloneMenu, InPreset)
73 Вызывает InvokePanelTab()
```

<a id="sym-895240"></a>

## FRemoteControlPresetEditorToolkit::~FRemoteControlPresetEditorToolkit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 76 · function

```
FRemoteControlPresetEditorToolkit::~FRemoteControlPresetEditorToolkit()
```

AST · строки 76–90

```
78 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
80   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
81   Если (TSharedPtr<FTabManager> EditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
83     Вызывает UnregisterTabSpawners(EditorTabManager.ToSharedRef())
84     Если (TSharedPtr<SDockTab> Tab = EditorTabManager->FindExistingLiveTab(FRemoteControlUIModule::RemoteControlPanelTabName))
86       Вызывает Tab->RequestCloseTab()
```

<a id="sym-895241"></a>

## FRemoteControlPresetEditorToolkit::RegisterTabSpawners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 92 · function

```
void FRemoteControlPresetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 92–102

```
95 Если (!InTabManager->HasTabSpawner(FRemoteControlUIModule::RemoteControlPanelTabName))
97   Вызывает InTabManager->RegisterTabSpawner(FRemoteControlUIModule::RemoteControlPanelTabName, FOnSpawnTab::CreateSP(this, &FRemoteControlPresetEditorToolkit::HandleTabManagerSpawnPanelTab)) .SetDisplayName(LOCTEXT("RemoteControlPanelMainTab", "Remote Control Panel")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()) .SetIcon(FSlateIcon(FRemoteControlPanelStyle::GetStyleSetName(), "Icons.RemoteControlPanel"))
```

<a id="sym-895242"></a>

## FRemoteControlPresetEditorToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 104 · function

```
void FRemoteControlPresetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами FRemoteControlUIModule::RemoteControlPanelTabName. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает InTabManager->UnregisterTabSpawner(FRemoteControlUIModule::RemoteControlPanelTabName)
```

<a id="sym-895243"></a>

## FRemoteControlPresetEditorToolkit::OnRequestClose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 109 · function

```
bool FRemoteControlPresetEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-895244"></a>

## FRemoteControlPresetEditorToolkit::FocusWindow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 114 · function

```
void FRemoteControlPresetEditorToolkit::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 114–118

```
116 Вызывает InvokePanelTab()
117 Вызывает BringToolkitToFront()
```

<a id="sym-895245"></a>

## FRemoteControlPresetEditorToolkit::GetBaseToolkitName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 120 · function

```
FText FRemoteControlPresetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PanelToolkitName", "Remote Control Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает LOCTEXT("PanelToolkitName", "Remote Control Panel")
```

<a id="sym-895246"></a>

## FRemoteControlPresetEditorToolkit::GetToolkitFName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 125 · function

```
FName FRemoteControlPresetEditorToolkit::GetToolkitFName() const
```

AST · строки 125–129

```
127 Объявляет — static const FName RemoteControlPanelName("RemoteControlPanel");
128 Возвращает RemoteControlPanelName
```

<a id="sym-895247"></a>

## FRemoteControlPresetEditorToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 131 · function

```
FLinearColor FRemoteControlPresetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-895248"></a>

## FRemoteControlPresetEditorToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 136 · function

```
FString FRemoteControlPresetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 136–139

```
138 Возвращает LOCTEXT("RemoteControlTabPrefix", "RemoteControl ").ToString()
```

<a id="sym-895249"></a>

## FRemoteControlPresetEditorToolkit::HandleTabManagerSpawnPanelTab

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 141 · function

```
TSharedRef<SDockTab> FRemoteControlPresetEditorToolkit::HandleTabManagerSpawnPanelTab(const FSpawnTabArgs & Args)
```

AST · строки 141–164

```
143 Вызывает check(Args.GetTabId() == FRemoteControlUIModule::RemoteControlPanelTabName)
158 Возвращает SNew(SDockTab) .Label(LOCTEXT("RCPanelTabName", "Remote Control")) .TabColorScale(GetTabColorScale()) [ PanelTab.ToSharedRef() ]
```

<a id="sym-895250"></a>

## FRemoteControlPresetEditorToolkit::InvokePanelTab

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 166 · function

```
void FRemoteControlPresetEditorToolkit::InvokePanelTab()
```

AST · строки 166–209

```
168 Операция — struct Local { static void OnRemoteControlPresetClosed(TSharedRef<SDockTab> DockTab, TWeakPtr<IAssetEditorInstance> InRemoteControlPreset) { if (const TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InRemoteControlPreset.Pin()) { InRemoteControlPreset.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed); } } }
179 Объявляет — TSharedPtr<FTabManager> HostTabManager;
181 Если (ToolkitHost.IsValid())
183   Записывает в HostTabManager значение ToolkitHost.Pin()->GetTabManager()
185 Иначе
187   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
188   Записывает в HostTabManager значение LevelEditorModule.GetLevelEditorTabManager()
192 Если (HostTabManager.IsValid())
194   Если (TSharedPtr<SDockTab> Tab = HostTabManager->TryInvokeTab(FRemoteControlUIModule::RemoteControlPanelTabName))
196     Вызывает Tab->SetContent(PanelTab.ToSharedRef())
197     Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic(&Local::OnRemoteControlPresetClosed, TWeakPtr<IAssetEditorInstance>(SharedThis(this))))
200     Объявляет — TSharedPtr<SWindow> Window = Tab->GetParentWindow();
201     Если (Window.IsValid())
203       Объявляет — FWindowSizeLimits SizeLimits = Window->GetSizeLimits();
204       Вызывает SizeLimits.SetMinWidth(SRemoteControlPanel::MinimumPanelWidth)
205       Вызывает Window->SetSizeLimits(SizeLimits)
```

<a id="sym-895251"></a>

## FRemoteControlPresetEditorToolkit::InvokePanelTab::Local::OnRemoteControlPresetClosed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.cpp, строка 170 · function

```
void FRemoteControlPresetEditorToolkit::InvokePanelTab::Local::OnRemoteControlPresetClosed(TSharedRef<SDockTab> DockTab,TWeakPtr<IAssetEditorInstance> InRemoteControlPreset)
```

AST · строки 170–176

```
172 Если (const TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InRemoteControlPreset.Pin())
174   Вызывает InRemoteControlPreset.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-895252"></a>

## FRemoteControlPresetEditorToolkit::CreateEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 20 · prototype

```
TSharedRef<FRemoteControlPresetEditorToolkit> FRemoteControlPresetEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0896.md#sym-895238)

Комментарий исходника

```
Create an editor for a remote control preset asset.
```

<a id="sym-895253"></a>

## FRemoteControlPresetEditorToolkit::InitRemoteControlPresetEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 25 · prototype

```
void FRemoteControlPresetEditorToolkit::InitRemoteControlPresetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0896.md#sym-895239)

Комментарий исходника

```
Initialize a remote control preset editor module.
```

<a id="sym-895254"></a>

## FRemoteControlPresetEditorToolkit::~FRemoteControlPresetEditorToolkit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 26 · prototype

```
FRemoteControlPresetEditorToolkit::~FRemoteControlPresetEditorToolkit()
```

[Разбор связанной реализации](symbols-0896.md#sym-895240)

<a id="sym-895255"></a>

## FRemoteControlPresetEditorToolkit::GetBaseToolkitName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 29 · prototype

```
FText FRemoteControlPresetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895245)

Комментарий исходника

```
~ Begin IToolkit interface
```

<a id="sym-895256"></a>

## FRemoteControlPresetEditorToolkit::GetToolkitFName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 30 · prototype

```
FName FRemoteControlPresetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895246)

<a id="sym-895257"></a>

## FRemoteControlPresetEditorToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 31 · prototype

```
FLinearColor FRemoteControlPresetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895247)

<a id="sym-895258"></a>

## FRemoteControlPresetEditorToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 32 · prototype

```
FString FRemoteControlPresetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895248)

<a id="sym-895259"></a>

## FRemoteControlPresetEditorToolkit::RegisterTabSpawners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 33 · prototype

```
void FRemoteControlPresetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0896.md#sym-895241)

<a id="sym-895260"></a>

## FRemoteControlPresetEditorToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 34 · prototype

```
void FRemoteControlPresetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0896.md#sym-895242)

<a id="sym-895261"></a>

## FRemoteControlPresetEditorToolkit::OnRequestClose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 35 · prototype

```
bool FRemoteControlPresetEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0896.md#sym-895243)

<a id="sym-895262"></a>

## FRemoteControlPresetEditorToolkit::FocusWindow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 40 · prototype

```
void FRemoteControlPresetEditorToolkit::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

[Разбор связанной реализации](symbols-0896.md#sym-895244)

Комментарий исходника

```
Begin IAssetEditorInstance interface
```

<a id="sym-895263"></a>

## FRemoteControlPresetEditorToolkit::HandleTabManagerSpawnPanelTab

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 45 · prototype

```
TSharedRef<SDockTab> FRemoteControlPresetEditorToolkit::HandleTabManagerSpawnPanelTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0896.md#sym-895249)

Комментарий исходника

```
~ Handlers that spawn remote control tabs.
```

<a id="sym-895264"></a>

## FRemoteControlPresetEditorToolkit::InvokePanelTab

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/AssetEditor/RemoteControlPresetEditorToolkit.h, строка 48 · prototype

```
void FRemoteControlPresetEditorToolkit::InvokePanelTab()
```

[Разбор связанной реализации](symbols-0896.md#sym-895250)

Комментарий исходника

```
Handle invoking the remote control tab.
```

<a id="sym-895265"></a>

## FRemoteControlCommands::FRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Commands/RemoteControlCommands.cpp, строка 9 · function

```
FRemoteControlCommands::FRemoteControlCommands()
```

AST · строки 9–18

```
10 Инициализирует — : TCommands<FRemoteControlCommands> ( TEXT("RemoteControl"), LOCTEXT("RemoteControl", "Remote Control API"), NAME_None, FRemoteControlPanelStyle::GetStyleSetName() )
17 Пустое тело функции.
```

<a id="sym-895266"></a>

## FRemoteControlCommands::RegisterCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Commands/RemoteControlCommands.cpp, строка 20 · function

```
void FRemoteControlCommands::RegisterCommands()
```

AST · строки 20–126

```
23 Вызывает UI_COMMAND(SavePreset, "Save", "Saves this preset", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S))
29 Вызывает UI_COMMAND(ActivateProtocolsMode, "Protocols", "View list of protocols mapped to active selection.", EUserInterfaceActionType::RadioButton, FInputChord())
35 Вызывает UI_COMMAND(ActivateDetailsMode, "Details", "Activate the Entity Details Panel Mode", EUserInterfaceActionType::RadioButton, FInputChord())
41 Вызывает UI_COMMAND(ActivateLogicMode, "Logic", "View the logic applied to active selection.", EUserInterfaceActionType::RadioButton, FInputChord())
47 Вызывает UI_COMMAND(ActivateSignatureMode, "Signature", "View the current signatures available", EUserInterfaceActionType::RadioButton, FInputChord())
54 Вызывает UI_COMMAND(ActivateOutputLogMode, "Output Log", "View the output log", EUserInterfaceActionType::RadioButton, FInputChord())
61 Вызывает UI_COMMAND(DeleteEntity, "Delete", "Delete the selected group/exposed entity from the list.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
68 Вызывает UI_COMMAND(RenameEntity, "Rename", "Rename the selected group/exposed entity.", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
74 Вызывает UI_COMMAND(ChangePropId, "Change Property ID", "Change the selected property Ids", EUserInterfaceActionType::Button, FInputChord(EKeys::F3, EModifierKey::Control))
80 Вызывает UI_COMMAND(CopyItem, "Copy", "Copy the selected UI item", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
87 Вызывает UI_COMMAND(PasteItem, "Paste", "Paste the selected UI item", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
93 Вызывает UI_COMMAND(DuplicateItem, "Duplicate", "Duplicate the selected UI item", EUserInterfaceActionType::Button, FInputChord(EKeys::D, EModifierKey::Control))
100 Вызывает UI_COMMAND(UpdateValue, "Update Value", "Update the selected UI item value with the one in the fields list", EUserInterfaceActionType::Button, FInputChord(EKeys::U, EModifierKey::Control))
107 Вызывает UI_COMMAND(SelectSource, "Select Source", "Selects the source of the bound value", EUserInterfaceActionType::Button, FInputChord())
114 Вызывает UI_COMMAND(ProtocolsGeneratePropertyChangeEvents, "Protocols Generate Property Change Events", "When checked, protocols generate Property change events whenever they change a property.\nEnabling this option may impact performance significantly, but may be required for certain editor controls.", EUserInterfaceActionType::ToggleButton, FInputChord())
121 Вызывает UI_COMMAND(ProtocolsGenerateTransactions, "Protocols Generate Transactions", "When checked, protocols generate Undo Redo events whenever they change a property.\nEnabling this option is not recommended as protocols will raise many transactions and impact performance significantly.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-895267"></a>

## FRemoteControlCommands::FRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Commands/RemoteControlCommands.h, строка 16 · prototype

```
FRemoteControlCommands::FRemoteControlCommands()
```

[Разбор связанной реализации](symbols-0896.md#sym-895265)

<a id="sym-895268"></a>

## FRemoteControlCommands::RegisterCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Commands/RemoteControlCommands.h, строка 20 · prototype

```
void FRemoteControlCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0896.md#sym-895266)

<a id="sym-895269"></a>

## URemoteControlPresetActorFactory::URemoteControlPresetActorFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.cpp, строка 15 · function

```
URemoteControlPresetActorFactory::URemoteControlPresetActorFactory()
```

AST · строки 15–19

```
17 Записывает в DisplayName значение NSLOCTEXT("RemoteControlPresetActorFactory", "RemoteControlPresetDisplayName", "RemoteControlPreset")
18 Записывает в NewActorClass значение ARemoteControlPresetActor::StaticClass()
```

<a id="sym-895270"></a>

## URemoteControlPresetActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.cpp, строка 21 · function

```
bool URemoteControlPresetActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 21–31

```
23 Если (AssetData.IsValid() && !AssetData.GetClass()->IsChildOf(URemoteControlPreset::StaticClass()))
25   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoRemoteControlPresetAsset", "A valid remote control preset asset must be specified.")
26   Вызывает IRemoteControlModule::BroadcastError(OutErrorMsg.ToString())
27   Возвращает false
30 Возвращает true
```

<a id="sym-895271"></a>

## URemoteControlPresetActorFactory::SpawnActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.cpp, строка 33 · function

```
AActor * URemoteControlPresetActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 33–46

```
35 Объявляет — ARemoteControlPresetActor* NewActor = Cast<ARemoteControlPresetActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
37 Если (NewActor)
39   Если (URemoteControlPreset* Preset = Cast<URemoteControlPreset>(InAsset))
41     Записывает в NewActor->Preset значение Preset
45 Возвращает NewActor
```

<a id="sym-895272"></a>

## URemoteControlPresetActorFactory::GetAssetFromActorInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.cpp, строка 48 · function

```
UObject * URemoteControlPresetActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 48–55

```
50 Если (ARemoteControlPresetActor* RemoteControlPresetActor = Cast<ARemoteControlPresetActor>(ActorInstance))
52   Возвращает RemoteControlPresetActor->Preset
54 Возвращает nullptr
```

<a id="sym-895273"></a>

## URemoteControlPresetActorFactory::URemoteControlPresetActorFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.h, строка 20 · prototype

```
URemoteControlPresetActorFactory::URemoteControlPresetActorFactory()
```

[Разбор связанной реализации](symbols-0896.md#sym-895269)

<a id="sym-895274"></a>

## URemoteControlPresetActorFactory::SpawnActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.h, строка 23 · prototype

```
AActor * URemoteControlPresetActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0896.md#sym-895271)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-895275"></a>

## URemoteControlPresetActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.h, строка 24 · prototype

```
bool URemoteControlPresetActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0896.md#sym-895270)

<a id="sym-895276"></a>

## URemoteControlPresetActorFactory::GetAssetFromActorInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetActorFactory.h, строка 25 · prototype

```
UObject * URemoteControlPresetActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0896.md#sym-895272)

<a id="sym-895277"></a>

## URemoteControlPresetFactory::URemoteControlPresetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.cpp, строка 12 · function

```
URemoteControlPresetFactory::URemoteControlPresetFactory()
```

AST · строки 12–17

```
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение URemoteControlPreset::StaticClass()
```

<a id="sym-895278"></a>

## URemoteControlPresetFactory::FactoryCreateNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.cpp, строка 19 · function

```
UObject * URemoteControlPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–26

```
21 Если (FEngineAnalytics::IsAvailable())
23   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("RemoteControl.CreateRemoteControlPreset"))
25 Возвращает NewObject<URemoteControlPreset>(InParent, Name, Flags)
```

<a id="sym-895279"></a>

## URemoteControlPresetFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.cpp, строка 28 · function

```
bool URemoteControlPresetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-895280"></a>

## URemoteControlPresetFactory::GetMenuCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.cpp, строка 33 · function

```
uint32 URemoteControlPresetFactory::GetMenuCategories() const
```

AST · строки 33–37

```
35 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
36 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-895281"></a>

## URemoteControlPresetFactory::URemoteControlPresetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.h, строка 19 · prototype

```
URemoteControlPresetFactory::URemoteControlPresetFactory()
```

[Разбор связанной реализации](symbols-0896.md#sym-895277)

<a id="sym-895282"></a>

## URemoteControlPresetFactory::FactoryCreateNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.h, строка 22 · prototype

```
UObject * URemoteControlPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0896.md#sym-895278)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-895283"></a>

## URemoteControlPresetFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.h, строка 23 · prototype

```
bool URemoteControlPresetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895279)

<a id="sym-895284"></a>

## URemoteControlPresetFactory::GetMenuCategories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Factories/RemoteControlPresetFactory.h, строка 24 · prototype

```
uint32 URemoteControlPresetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895280)

<a id="sym-895285"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 79 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs()
```

AST · строки 79–82

```
80 Инициализирует — : Id(FGuid::NewGuid())
81 Пустое тело функции.
```

<a id="sym-895286"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 84 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(const FOnGenerateGlobalRowExtensionArgs & InExtensionArgs)
```

AST · строки 84–91

```
85 Инициализирует — : PropertyHandle(InExtensionArgs.PropertyHandle) , OwnerObject(InExtensionArgs.OwnerObject) , PropertyPath(InExtensionArgs.PropertyPath) , Property(InExtensionArgs.Property) , Id(FGuid::NewGuid())
90 Пустое тело функции.
```

<a id="sym-895287"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 93 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(FOnGenerateGlobalRowExtensionArgs && InExtensionArgs)
```

AST · строки 93–100

```
94 Инициализирует — : PropertyHandle(InExtensionArgs.PropertyHandle) , OwnerObject(InExtensionArgs.OwnerObject) , PropertyPath(InExtensionArgs.PropertyPath) , Property(InExtensionArgs.Property) , Id(FGuid::NewGuid())
99 Пустое тело функции.
```

<a id="sym-895288"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 102 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 102–106

```
103 Инициализирует — : PropertyHandle(InPropertyHandle) , Id(FGuid::NewGuid())
105 Пустое тело функции.
```

<a id="sym-895289"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 108 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 108–112

```
109 Инициализирует — : PropertyHandle(InPropertyHandle) , Id(FGuid::NewGuid())
111 Пустое тело функции.
```

<a id="sym-895290"></a>

## FRCExposesPropertyArgs::FRCExposesPropertyArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 114 · function

```
FRCExposesPropertyArgs::FRCExposesPropertyArgs(UObject * InOwnerObject,const FString & InPropertyPath,FProperty * InProperty)
```

AST · строки 114–120

```
115 Инициализирует — : OwnerObject(InOwnerObject) , PropertyPath(InPropertyPath) , Property(InProperty) , Id(FGuid::NewGuid())
119 Пустое тело функции.
```

<a id="sym-895291"></a>

## FRCExposesPropertyArgs::GetType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 122 · function

```
FRCExposesPropertyArgs::EType FRCExposesPropertyArgs::GetType() const
```

AST · строки 122–134

```
124 Если (PropertyHandle.IsValid())
126   Возвращает EType::E_Handle
128 Если (OwnerObject.IsValid() && !PropertyPath.IsEmpty() && Property.IsValid())
130   Возвращает EType::E_OwnerObject
133 Возвращает EType::E_None
```

<a id="sym-895292"></a>

## FRCExposesPropertyArgs::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 136 · function

```
bool FRCExposesPropertyArgs::IsValid() const
```

AST · строки 136–140

```
138 Объявляет — const EType Type = GetType();
139 Возвращает Type == EType::E_Handle || Type == EType::E_OwnerObject
```

<a id="sym-895293"></a>

## FRCExposesPropertyArgs::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 143 · function

```
FProperty * FRCExposesPropertyArgs::GetProperty() const
```

AST · строки 143–151

```
145 Объявляет — const EType Type = GetType();
146 Если (Type == EType::E_Handle)
148   Возвращает PropertyHandle->GetProperty()
150 Возвращает Property.Get()
```

<a id="sym-895294"></a>

## FRCExposesPropertyArgs::GetPropertyChecked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 153 · function

```
FProperty * FRCExposesPropertyArgs::GetPropertyChecked() const
```

AST · строки 153–158

```
155 Объявляет — FProperty* PropertyChecked = GetProperty();
156 Вызывает check(PropertyChecked)
157 Возвращает PropertyChecked
```

<a id="sym-895295"></a>

## RemoteControlUIModule::GetCustomizedStructNames

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 162 · function

```
const TArray<FName> & RemoteControlUIModule::GetCustomizedStructNames()
```

Границы Ctags · строки 162–172

```
164 Объявляет — static TArray<FName> CustomizedStructNames = { FRemoteControlProperty::StaticStruct()->GetFName(), FRemoteControlFunction::StaticStruct()->GetFName(), FRemoteControlActor::StaticStruct()->GetFName(), };
171 Возвращает CustomizedStructNames
```

<a id="sym-895296"></a>

## RemoteControlUIModule::OnOpenRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 174 · function

```
void RemoteControlUIModule::OnOpenRemoteControlPanel(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & EditWithinLevelEditor,class URemoteControlPreset * Preset)
```

AST · строки 174–178

```
176 Объявляет — TSharedRef<FRemoteControlPresetEditorToolkit> Toolkit = FRemoteControlPresetEditorToolkit::CreateEditor(Mode, EditWithinLevelEditor, Preset);
177 Вызывает Toolkit->InitRemoteControlPresetEditor(Mode, EditWithinLevelEditor, Preset)
```

<a id="sym-895297"></a>

## RemoteControlUIModule::GetNumStaticMaterials

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 180 · function

```
int32 RemoteControlUIModule::GetNumStaticMaterials(UObject * InOuterObject)
```

AST · строки 180–192

```
182 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(InOuterObject))
184   Возвращает StaticMesh->GetStaticMaterials().Num()
186 Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InOuterObject))
188   Возвращает SkeletalMesh->GetMaterials().Num()
191 Возвращает 0
```

<a id="sym-895298"></a>

## RemoteControlUIModule::GetObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 194 · function

```
FObjectProperty * RemoteControlUIModule::GetObjectProperty(const FRCExposesPropertyArgs & InPropertyArgs)
```

AST · строки 194–205

```
196 Если (!ensureMsgf(InPropertyArgs.IsValid(), TEXT("Extension Property Args not valid")))
198   Возвращает nullptr
201 Объявляет — FRCFieldPathInfo RCFieldPathInfo(InPropertyArgs.PropertyPath);
202 Вызывает RCFieldPathInfo.Resolve(InPropertyArgs.OwnerObject.Get())
203 Объявляет — FRCFieldResolvedData ResolvedData = RCFieldPathInfo.GetResolvedData();
204 Возвращает CastField<FObjectProperty>(InPropertyArgs.GetProperty())
```

<a id="sym-895299"></a>

## RemoteControlUIModule::IsStaticOrSkeletalMaterial

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 207 · function

```
bool RemoteControlUIModule::IsStaticOrSkeletalMaterial(const FRCExposesPropertyArgs & InPropertyArgs)
```

AST · строки 207–237

```
209 Если (!InPropertyArgs.IsValid())
211   Возвращает false
214 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
217 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
219   Объявляет — FProperty* Property = InPropertyArgs.GetProperty();
221   Если (!ensure(Property))
223     Возвращает false
226   Объявляет — FObjectProperty* ObjectProperty = GetObjectProperty(InPropertyArgs);
228   Если (!ObjectProperty)
230     Возвращает false
233   Возвращает Property->GetFName() == UMaterialInterface::StaticClass()->GetFName() && (InPropertyArgs.OwnerObject->GetClass()->IsChildOf(UStaticMesh::StaticClass()) || InPropertyArgs.OwnerObject->GetClass()->IsChildOf(USkeletalMesh::StaticClass()))
236 Возвращает false
```

<a id="sym-895300"></a>

## RemoteControlUIModule::IsTransientObjectAllowListed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 240 · function

```
bool RemoteControlUIModule::IsTransientObjectAllowListed(UObject * Object)
```

AST · строки 240–269

```
242 Если (!Object)
244   Возвращает false
247 Если (Object->IsA<UDEditorParameterValue>())
249   Возвращает true
253 Если (UWorld* ObjectWorld = Object->GetWorld())
255   Объявляет — IRemoteControlModule& RCModule = IRemoteControlModule::Get();
256   Объявляет — TArray<TWeakObjectPtr<URemoteControlPreset>> EmbeddedPresets;
257   Вызывает RCModule.GetEmbeddedPresets(EmbeddedPresets)
259   Перебор — for (TWeakObjectPtr<URemoteControlPreset> RCPreset : EmbeddedPresets)
261     Если (RCPreset.IsValid() && RCPreset->GetEmbeddedWorld() == ObjectWorld)
263       Возвращает true
268 Возвращает false
```

<a id="sym-895301"></a>

## RemoteControlUIModule::UpdateDetailViewExtensionWidth

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 271 · function

```
void RemoteControlUIModule::UpdateDetailViewExtensionWidth(const TSharedPtr<IDetailsView> & InDetailsView,bool bInOnOpen)
```

AST · строки 271–276

```
273 Объявляет — const float DeltaWidth = bInOnOpen ? 22.0f : -22.0f;
274 Вызывает InDetailsView->SetRightColumnMinWidth(InDetailsView->GetRightColumnMinWidth() + DeltaWidth)
275 Вызывает InDetailsView->ForceRefresh()
```

<a id="sym-895302"></a>

## FRemoteControlUIModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 279 · function

```
void FRemoteControlUIModule::StartupModule()
```

AST · строки 279–296

```
281 Вызывает FRemoteControlPanelStyle::Initialize()
282 Вызывает FRemoteControlExposeMenuStyle::Initialize()
283 Вызывает BindRemoteControlCommands()
284 Вызывает RegisterDetailRowExtension()
285 Вызывает RegisterContextMenuExtender()
286 Вызывает RegisterEvents()
287 Вызывает RegisterStructCustomizations()
288 Вызывает RegisterSettings()
289 Вызывает RegisterWidgetFactories()
290 Вызывает RegisterDefaultPropertyResolvers()
292 Если (FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
294   Записывает в RemoteControlAssetCategoryBit значение AssetToolsModule->Get().RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
```

<a id="sym-895303"></a>

## FRemoteControlUIModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 298 · function

```
void FRemoteControlUIModule::ShutdownModule()
```

AST · строки 298–308

```
300 Вызывает UnregisterSettings()
301 Вызывает UnregisterStructCustomizations()
302 Вызывает UnregisterEvents()
303 Вызывает UnregisterContextMenuExtender()
304 Вызывает UnregisterDetailRowExtension()
305 Вызывает UnbindRemoteControlCommands()
306 Вызывает FRemoteControlPanelStyle::Shutdown()
307 Вызывает FRemoteControlExposeMenuStyle::Shutdown()
```

<a id="sym-895304"></a>

## FRemoteControlUIModule::AddPropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 310 · function

```
FDelegateHandle FRemoteControlUIModule::AddPropertyFilter(FOnDisplayExposeIcon OnDisplayExposeIcon)
```

AST · строки 310–315

```
312 Объявляет — FDelegateHandle Handle = OnDisplayExposeIcon.GetHandle();
313 Вызывает ExternalFilterDelegates.Add(Handle, MoveTemp(OnDisplayExposeIcon))
314 Возвращает Handle
```

<a id="sym-895305"></a>

## FRemoteControlUIModule::RemovePropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 317 · function

```
void FRemoteControlUIModule::RemovePropertyFilter(const FDelegateHandle & Handle)
```

Передаёт управление ExternalFilterDelegates.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает ExternalFilterDelegates.Remove(Handle)
```

<a id="sym-895306"></a>

## FRemoteControlUIModule::RegisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 322 · function

```
void FRemoteControlUIModule::RegisterMetadataCustomization(FName MetadataKey,FOnCustomizeMetadataEntry OnCustomizeCallback)
```

AST · строки 322–325

```
324 Записывает в ExternalEntityMetadataCustomizations.FindOrAdd(MetadataKey) значение MoveTemp(OnCustomizeCallback)
```

<a id="sym-895307"></a>

## FRemoteControlUIModule::UnregisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 327 · function

```
void FRemoteControlUIModule::UnregisterMetadataCustomization(FName MetadataKey)
```

Передаёт управление ExternalEntityMetadataCustomizations.Remove с аргументами MetadataKey. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает ExternalEntityMetadataCustomizations.Remove(MetadataKey)
```

<a id="sym-895308"></a>

## FRemoteControlUIModule::CreateRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 332 · function

```
TSharedRef<SRemoteControlPanel> FRemoteControlUIModule::CreateRemoteControlPanel(URemoteControlPreset * Preset,const TSharedPtr<IToolkitHost> & ToolkitHost)
```

AST · строки 332–374

```
334 Объявляет — constexpr bool bIsInLiveMode = true;
336 Если (TSharedPtr<SRemoteControlPanel> Panel = WeakActivePanel.Pin())
338   Вызывает Panel->SetActiveMode(ERCPanelMode::Live)
341 Объявляет — TSharedRef<SRemoteControlPanel> PanelRef = SNew(SRemoteControlPanel, Preset, ToolkitHost) .OnLiveModeChange_Lambda( [this](TSharedPtr<SRemoteControlPanel> InPanel, bool bInLiveMode) { // Activating the live mode on a panel sets it as the active panel if (bInLiveMode) { if (const TSharedPtr<SRemoteControlPanel> ActivePanel = WeakActivePanel.Pin()) { if (ActivePanel != InPanel) { ActivePanel->SetActiveMode(ERCPanelMode::Live); } } WeakActivePanel = MoveTemp(InPanel); } });
359 Записывает в WeakActivePanel значение PanelRef
361 Вызывает RegisteredRemoteControlPanels.Add(TWeakPtr<SRemoteControlPanel>(PanelRef))
365 Объявляет — constexpr bool bResolveIfInvalid = true;
366 Если (TSharedPtr<IDetailsView> DetailsPanel = GetDetailsView(bResolveIfInvalid, Preset->GetDetailsTabIdentifierOverrides()))
368   Вызывает RemoteControlUIModule::UpdateDetailViewExtensionWidth(DetailsPanel, /*bInOnOpen*/ true)
371 Вызывает OnRemoteControlPresetOpened().Broadcast(Preset)
373 Возвращает PanelRef
```

<a id="sym-895309"></a>

## FRemoteControlUIModule::CreateRemoteControlPanel::__anona57dd2b50102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 344 · function

```
FRemoteControlUIModule::CreateRemoteControlPanel::__anona57dd2b50102(TSharedPtr<SRemoteControlPanel> InPanel, bool bInLiveMode)
```

Лямбда AST · строки 344–357

```
343 Захват лямбды — [this]
346 Если (bInLiveMode)
348   Если (const TSharedPtr<SRemoteControlPanel> ActivePanel = WeakActivePanel.Pin())
350     Если (ActivePanel != InPanel)
352       Вызывает ActivePanel->SetActiveMode(ERCPanelMode::Live)
355   Записывает в WeakActivePanel значение MoveTemp(InPanel)
```

<a id="sym-895310"></a>

## FRemoteControlUIModule::RegisterContextMenuExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 376 · function

```
void FRemoteControlUIModule::RegisterContextMenuExtender()
```

AST · строки 376–389

```
378 Если (IsRunningGame())
380   Завершает вызов без значения
384 Записывает в LevelViewportContextMenuRemoteControlExtender значение FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FRemoteControlUIModule::ExtendLevelViewportContextMenuForRemoteControl)
385 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
386 Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
387 Вызывает MenuExtenders.Add(LevelViewportContextMenuRemoteControlExtender)
388 Записывает в MenuExtenderDelegateHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-895311"></a>

## FRemoteControlUIModule::UnregisterContextMenuExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 391 · function

```
void FRemoteControlUIModule::UnregisterContextMenuExtender()
```

AST · строки 391–402

```
393 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
395   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
396   Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll( [&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == MenuExtenderDelegateHandle; })
```

<a id="sym-895312"></a>

## FRemoteControlUIModule::UnregisterContextMenuExtender::__anona57dd2b50202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 398 · function

```
FRemoteControlUIModule::UnregisterContextMenuExtender::__anona57dd2b50202(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [&]
399 Возвращает Delegate.GetHandle() == MenuExtenderDelegateHandle
```

<a id="sym-895313"></a>

## FRemoteControlUIModule::RegisterDetailRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 404 · function

```
void FRemoteControlUIModule::RegisterDetailRowExtension()
```

AST · строки 404–409

```
406 Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
407 Объявляет — FOnGenerateGlobalRowExtension& RowExtensionDelegate = Module.GetGlobalRowExtensionDelegate();
408 Вызывает RowExtensionDelegate.AddRaw(this, &FRemoteControlUIModule::HandleCreatePropertyRowExtension)
```

<a id="sym-895314"></a>

## FRemoteControlUIModule::UnregisterDetailRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 411 · function

```
void FRemoteControlUIModule::UnregisterDetailRowExtension()
```

AST · строки 411–418

```
413 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
415   Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
416   Вызывает Module.GetGlobalRowExtensionDelegate().RemoveAll(this)
```

<a id="sym-895315"></a>

## FRemoteControlUIModule::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 420 · function

```
void FRemoteControlUIModule::RegisterEvents()
```

Передаёт управление FEditorDelegates::PostUndoRedo.AddRaw с аргументами this, &FRemoteControlUIModule::RefreshPanels. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает FEditorDelegates::PostUndoRedo.AddRaw(this, &FRemoteControlUIModule::RefreshPanels)
```

<a id="sym-895316"></a>

## FRemoteControlUIModule::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 425 · function

```
void FRemoteControlUIModule::UnregisterEvents()
```

Передаёт управление FEditorDelegates::PostUndoRedo.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает FEditorDelegates::PostUndoRedo.RemoveAll(this)
```

<a id="sym-895317"></a>

## FRemoteControlUIModule::GetDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 430 · function

```
TSharedPtr<IDetailsView> FRemoteControlUIModule::GetDetailsView(bool bInResolveIfInvalid,TConstArrayView<FName> InDetailsTabIdentifierOverrides) const
```

AST · строки 430–460

```
432 Если (TSharedPtr<IDetailsView> ExistingDetailsView = DetailsPanelWeak.Pin())
434   Возвращает ExistingDetailsView
437 Если (!bInResolveIfInvalid)
440   Возвращает nullptr
443 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
445 Если (InDetailsTabIdentifierOverrides.IsEmpty())
447   Записывает в InDetailsTabIdentifierOverrides значение MakeArrayView(DetailsTabIdentifiers_LevelEditor, DetailsTabIdentifiers_LevelEditor_Count)
450 Перебор — for (FName DetailsTabIdentifier : InDetailsTabIdentifierOverrides)
452   Если (TSharedPtr<IDetailsView> DetailsPanel = PropertyEditor.FindDetailView(DetailsTabIdentifier))
454     Записывает в DetailsPanelWeak значение DetailsPanel
455     Возвращает DetailsPanel
459 Возвращает nullptr
```

<a id="sym-895318"></a>

## FRemoteControlUIModule::ExtendPropertyRowContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 462 · function

```
void FRemoteControlUIModule::ExtendPropertyRowContextMenu() const
```

AST · строки 462–474

```
464 Объявляет — UToolMenus* Menus = UToolMenus::Get();
466 Вызывает check(Menus)
468 Если (UToolMenu* ContextMenu = Menus->FindMenu(UE::PropertyEditor::RowContextMenuName))
470   Вызывает ContextMenu->AddDynamicSection( TEXT("FillRemoteControlRowContextSection") , FNewToolMenuDelegate::CreateRaw(this, &FRemoteControlUIModule::FillRemoteControlRowContextSection))
```

<a id="sym-895319"></a>

## FRemoteControlUIModule::FillRemoteControlRowContextSection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 476 · function

```
void FRemoteControlUIModule::FillRemoteControlRowContextSection(UToolMenu * InToolMenu) const
```

AST · строки 476–559

```
478 Если (!InToolMenu)
480   Завершает вызов без значения
484 Объявляет — const UDetailRowMenuContext* Context = InToolMenu->FindContext<UDetailRowMenuContext>();
486 Если (!Context || Context->PropertyHandles.IsEmpty())
488   Завершает вызов без значения
491 Если (!Context->PropertyHandles[0].IsValid())
493   Завершает вызов без значения
496 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandleToUse = Context->PropertyHandles[0];
499 Если (Context->PropertyHandles.Num() > 1)
501   Если (const TSharedPtr<IPropertyHandle>& ParentHandle = PropertyHandleToUse->GetParentHandle())
503     Если (const FProperty* ParentProperty = ParentHandle->GetProperty())
505       Если (ParentProperty->IsA<FStructProperty>())
507         Записывает в PropertyHandleToUse значение ParentHandle
513 Объявляет — FRCExposesPropertyArgs ExposesPropertyArgs(PropertyHandleToUse);
515 Если (!ExposesPropertyArgs.IsValid())
517   Завершает вызов без значения
520 Объявляет — static const FName RemoteControlSectionName("ContextRemoteControlActions");
522 Если (!GetActivePreset())
524   Завершает вызов без значения
527 Объявляет — FToolMenuSection* RemoteControlSection = nullptr;
528 Записывает в RemoteControlSection значение InToolMenu->FindSection(RemoteControlSectionName)
529 Если (!RemoteControlSection)
531   Записывает в RemoteControlSection значение &InToolMenu->AddSection(RemoteControlSectionName , LOCTEXT("ContextRemoteControlActions", "Remote Control Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
537 Вызывает RemoteControlSection->AddMenuEntry( TEXT("RemoteControlExposeUnexposeEntry") , TAttribute<FText>::CreateRaw(this, &FRemoteControlUIModule::GetPropertyActionText, ExposesPropertyArgs) , TAttribute<FText>::CreateRaw(this, &FRemoteControlUIModule::GetPropertyActionTooltip, ExposesPropertyArgs) , TAttribute<FSlateIcon>::CreateRaw(this, &FRemoteControlUIModule::OnGetPropertyActionIcon, ExposesPropertyArgs) , FUIAction( FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::ExecutePropertyAction, ExposesPropertyArgs), FCanExecuteAction::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, ExposesPropertyArgs), FGetActionCheckState(), FIsActionButtonVisible::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, ExposesPropertyArgs) ) )
551 Если (ExposesPropertyArgs.PropertyHandle.IsValid() && HasChildProperties(ExposesPropertyArgs.PropertyHandle->GetProperty()))
553   Вызывает RemoteControlSection->AddSubMenu( TEXT("ExposeUnexposeSubPropertyMenu") , LOCTEXT("ExposeUnexposeSubPropertyMenu_Label", "Toggle Sub Property of this field") , LOCTEXT("ExposeUnexposeSubPropertyMenu_Tooltip", "Let you toggle Sub Property of the given field if any") , FNewToolMenuDelegate::CreateRaw(this, &FRemoteControlUIModule::GetSubPropertySubMenu, ExposesPropertyArgs))
```

<a id="sym-895320"></a>

## FRemoteControlUIModule::GetSubPropertySubMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 561 · function

```
void FRemoteControlUIModule::GetSubPropertySubMenu(UToolMenu * InToolMenu,FRCExposesPropertyArgs InExposesPropertyArgs) const
```

AST · строки 561–623

```
563 Если (!InToolMenu || !InExposesPropertyArgs.IsValid())
565   Завершает вызов без значения
567 Объявляет — TArray<FRCExposesAllPropertiesArgs> ExposeAllArgs;
568 Вызывает GetAllExposableSubPropertyFromStruct(InExposesPropertyArgs, ExposeAllArgs)
570 Объявляет — FToolMenuSection* RemoteControlExposeUnexposeAllSubMenuSection = nullptr;
571 Объявляет — const FName RemoteControlExposeUnexposeAllSubMenuSectionName(InExposesPropertyArgs.GetProperty()->GetDisplayNameText().ToString());
572 Записывает в RemoteControlExposeUnexposeAllSubMenuSection значение InToolMenu->FindSection(RemoteControlExposeUnexposeAllSubMenuSectionName)
573 Если (!RemoteControlExposeUnexposeAllSubMenuSection)
575   Записывает в RemoteControlExposeUnexposeAllSubMenuSection значение &InToolMenu->AddSection(RemoteControlExposeUnexposeAllSubMenuSectionName , InExposesPropertyArgs.GetProperty()->GetDisplayNameText() , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
581 Вызывает RemoteControlExposeUnexposeAllSubMenuSection->AddMenuEntry( TEXT("SubMenuExposeAllEntry") , LOCTEXT("RCExposeAll", "Expose All") , LOCTEXT("RCExposeAllTooltip", "Expose all sub-properties") , FSlateIcon() , FUIAction(FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnExposeAll, ExposeAllArgs)) , EUserInterfaceActionType::CollapsedButton)
589 Вызывает RemoteControlExposeUnexposeAllSubMenuSection->AddMenuEntry( TEXT("SubMenuUnexposeAllEntry") , LOCTEXT("RCUnexposeAll", "Unexpose All") , LOCTEXT("RCUnexposeAllToolTip", "Unexpose all sub-properties") , FSlateIcon() , FUIAction(FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnUnexposeAll, ExposeAllArgs)) , EUserInterfaceActionType::CollapsedButton)
597 Объявляет — FToolMenuSection* RemoteControlSubMenuSection = nullptr;
598 Объявляет — const FName RemoteControlSubMenuSectionName("EXPOSE");
599 Записывает в RemoteControlSubMenuSection значение InToolMenu->FindSection(RemoteControlSubMenuSectionName)
600 Если (!RemoteControlSubMenuSection)
602   Записывает в RemoteControlSubMenuSection значение &InToolMenu->AddSection(RemoteControlSubMenuSectionName , LOCTEXT("ContextRemoteControlActionsSubProperties", "EXPOSE") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
608 Перебор — for (FRCExposesAllPropertiesArgs PropArgs : ExposeAllArgs)
610   Объявляет — const FName SubPropertyName = FName("ExposeUnexposeSingleEntry_" + PropArgs.PropName.ToString());
611   Вызывает RemoteControlSubMenuSection->AddMenuEntry( SubPropertyName, PropArgs.ExposedPropertyLabel, PropArgs.ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnToggleExposeSubProperty, PropArgs.PropertyArgs, PropArgs.DesiredName), FCanExecuteAction::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, PropArgs.PropertyArgs), FGetActionCheckState::CreateRaw(this, &FRemoteControlUIModule::GetPropertyExposedCheckState, PropArgs.PropertyArgs), FIsActionButtonVisible::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, PropArgs.PropertyArgs)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-895321"></a>

## FRemoteControlUIModule::GetActivePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 625 · function

```
URemoteControlPreset * FRemoteControlUIModule::GetActivePreset() const
```

AST · строки 625–632

```
627 Если (const TSharedPtr<SRemoteControlPanel> Panel = GetPanelForObject(nullptr))
629   Возвращает Panel->GetPreset()
631 Возвращает nullptr
```

<a id="sym-895322"></a>

## FRemoteControlUIModule::GetRemoteControlAssetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 634 · function

```
uint32 FRemoteControlUIModule::GetRemoteControlAssetCategory() const
```

AST · строки 634–637

```
636 Возвращает RemoteControlAssetCategoryBit
```

<a id="sym-895323"></a>

## FRemoteControlUIModule::RegisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 639 · function

```
void FRemoteControlUIModule::RegisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

AST · строки 639–645

```
641 Если (InCustomization.IsValid())
643   Вызывает SignatureCustomizations.AddUnique(InCustomization.ToSharedRef())
```

<a id="sym-895324"></a>

## FRemoteControlUIModule::UnregisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 647 · function

```
void FRemoteControlUIModule::UnregisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

AST · строки 647–653

```
649 Если (InCustomization.IsValid())
651   Вызывает SignatureCustomizations.Remove(InCustomization.ToSharedRef())
```

<a id="sym-895325"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 655 · function

```
void FRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

Передаёт управление ExposedEntitiesListSettingsForProtocols.AddUnique с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает ExposedEntitiesListSettingsForProtocols.AddUnique(InSettings)
```

<a id="sym-895326"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 660 · function

```
void FRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

Передаёт управление ExposedEntitiesListSettingsForProtocols.RemoveSingle с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает ExposedEntitiesListSettingsForProtocols.RemoveSingle(InSettings)
```

<a id="sym-895327"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 665 · function

```
void FRemoteControlUIModule::RegisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

Передаёт управление ExposedEntitiesPanelExtenders.AddUnique с аргументами InExtender. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает ExposedEntitiesPanelExtenders.AddUnique(InExtender)
```

<a id="sym-895328"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 670 · function

```
void FRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

Передаёт управление ExposedEntitiesPanelExtenders.RemoveSingle с аргументами InExtender. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает ExposedEntitiesPanelExtenders.RemoveSingle(InExtender)
```

<a id="sym-895329"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 675 · function

```
void FRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

Передаёт управление ExposedEntitiesGroupWidgetFactories.AddUnique с аргументами InFactory. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает ExposedEntitiesGroupWidgetFactories.AddUnique(InFactory)
```

<a id="sym-895330"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 680 · function

```
void FRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

Передаёт управление ExposedEntitiesGroupWidgetFactories.RemoveSingle с аргументами InFactory. Сам вызов записан как отдельная инструкция.

AST · строки 680–683

```
682 Вызывает ExposedEntitiesGroupWidgetFactories.RemoveSingle(InFactory)
```

<a id="sym-895331"></a>

## FRemoteControlUIModule::RegisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 685 · function

```
void FRemoteControlUIModule::RegisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

Передаёт управление ExposedEntityWidgetFactories.AddUnique с аргументами InFactory. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает ExposedEntityWidgetFactories.AddUnique(InFactory)
```

<a id="sym-895332"></a>

## FRemoteControlUIModule::UnregisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 690 · function

```
void FRemoteControlUIModule::UnregisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

Передаёт управление ExposedEntityWidgetFactories.RemoveSingle с аргументами InFactory. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает ExposedEntityWidgetFactories.RemoveSingle(InFactory)
```

<a id="sym-895333"></a>

## FRemoteControlUIModule::BindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 695 · function

```
void FRemoteControlUIModule::BindRemoteControlCommands()
```

Передаёт управление FRemoteControlCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает FRemoteControlCommands::Register()
```

<a id="sym-895334"></a>

## FRemoteControlUIModule::UnbindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 700 · function

```
void FRemoteControlUIModule::UnbindRemoteControlCommands()
```

Передаёт управление FRemoteControlCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает FRemoteControlCommands::Unregister()
```

<a id="sym-895335"></a>

## FRemoteControlUIModule::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 705 · function

```
void FRemoteControlUIModule::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

AST · строки 705–741

```
707 Объявляет — const FRCExposesPropertyArgs ExposesPropertyArgs(InArgs);
709 Вызывает WeakDetailsTreeNode.Reset()
710 Если (ExposesPropertyArgs.IsValid())
713   Вызывает ExtendPropertyRowContextMenu()
716   Объявляет — FPropertyRowExtensionButton& ExposeButton = OutExtensions.AddDefaulted_GetRef();
717   Записывает в ExposeButton.Icon значение TAttribute<FSlateIcon>::CreateRaw(this, &FRemoteControlUIModule::OnGetPropertyActionIcon, ExposesPropertyArgs)
718   Записывает в ExposeButton.Label значение TAttribute<FText>::CreateRaw(this, &FRemoteControlUIModule::GetPropertyActionText, ExposesPropertyArgs)
719   Записывает в ExposeButton.ToolTip значение TAttribute<FText>::CreateRaw(this, &FRemoteControlUIModule::GetPropertyActionTooltip, ExposesPropertyArgs)
720   Записывает в ExposeButton.UIAction значение FUIAction( FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::ExecutePropertyAction, ExposesPropertyArgs), FCanExecuteAction::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, ExposesPropertyArgs), FGetActionCheckState(), FIsActionButtonVisible::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, ExposesPropertyArgs) )
728   Объявляет — FPropertyRowExtensionButton& OverrideMaterialButton = OutExtensions.AddDefaulted_GetRef();
729   Записывает в OverrideMaterialButton.Icon значение TAttribute<FSlateIcon>::CreateRaw(this, &FRemoteControlUIModule::OnGetOverrideMaterialsIcon, ExposesPropertyArgs)
730   Записывает в OverrideMaterialButton.Label значение LOCTEXT("OverrideMaterial", "Override Material")
731   Записывает в OverrideMaterialButton.ToolTip значение LOCTEXT("OverrideMaterialToolTip", "Click to override this material in order to expose this property to Remote Control.")
732   Записывает в OverrideMaterialButton.UIAction значение FUIAction( FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::TryOverridingMaterials, ExposesPropertyArgs), FCanExecuteAction::CreateRaw(this, &FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty, ExposesPropertyArgs), FGetActionCheckState(), FIsActionButtonVisible::CreateRaw(this, &FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty, ExposesPropertyArgs) )
739   Записывает в WeakDetailsTreeNode значение InArgs.OwnerTreeNode
```

<a id="sym-895336"></a>

## FRemoteControlUIModule::GetPanelForObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 743 · function

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForObject(const UObject * Object) const
```

AST · строки 743–766

```
745 Если (Object)
747   Если (UWorld* OwnerWorld = Object->GetWorld())
749     Перебор — for (const TWeakPtr<SRemoteControlPanel>& RegisteredPanelWeak : RegisteredRemoteControlPanels)
751       Если (RegisteredPanelWeak.IsValid())
753         Объявляет — TSharedPtr<SRemoteControlPanel> RegisteredPanel = RegisteredPanelWeak.Pin();
754         Объявляет — const URemoteControlPreset* Preset = RegisteredPanel->GetPreset();
756         Если (Preset && Preset->IsEmbeddedPreset() && Preset->GetEmbeddedWorld() == OwnerWorld)
758           Возвращает RegisteredPanel
765 Возвращает WeakActivePanel.Pin()
```

<a id="sym-895337"></a>

## FRemoteControlUIModule::GetPanelForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 768 · function

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForProperty(const FRCExposesPropertyArgs & InPropertyArgs) const
```

AST · строки 768–793

```
770 Если (!InPropertyArgs.IsValid())
772   Возвращает nullptr
775 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
777 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
779   Объявляет — TArray<UObject*> OuterObjects;
780   Вызывает InPropertyArgs.PropertyHandle->GetOuterObjects(OuterObjects)
782   Если (OuterObjects.Num() > 0)
784     Возвращает GetPanelForObject(OuterObjects[0])
787 Иначе
787   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
789     Возвращает GetPanelForObject(InPropertyArgs.OwnerObject.Get())
792 Возвращает GetPanelForObject(nullptr)
```

<a id="sym-895338"></a>

## FRemoteControlUIModule::GetPanelForPropertyChangeEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 795 · function

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForPropertyChangeEvent(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

AST · строки 795–803

```
797 Если (InPropertyChangeEvent.GetNumObjectsBeingEdited() > 0)
799   Возвращает GetPanelForObject(InPropertyChangeEvent.GetObjectBeingEdited(0))
802 Возвращает GetPanelForObject(nullptr)
```

<a id="sym-895339"></a>

## FRemoteControlUIModule::OnGetPropertyActionIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 805 · function

```
FSlateIcon FRemoteControlUIModule::OnGetPropertyActionIcon(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 805–829

```
807 Объявляет — FName BrushName("RemoteControlExposeMenu.NoBrush");
809 Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs);
811 Если (Panel.IsValid() && Panel->GetPreset())
813   Если (Panel->IsModeActive(ERCPanelMode::Signature))
815     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("BlueprintEditor.AddNewFunction"))
818   Если (Panel->IsExposed(InPropertyArgs))
820     Записывает в BrushName значение HasChildPropertiesExposed(InPropertyArgs) ? "RemoteControlExposeMenu.VisibleAndVisibleChildren" : "RemoteControlExposeMenu.Visible"
822   Иначе
824     Записывает в BrushName значение HasChildPropertiesExposed(InPropertyArgs) ? "RemoteControlExposeMenu.HiddenAndVisibleChildren" : "RemoteControlExposeMenu.Hidden"
828 Возвращает FSlateIcon(FRemoteControlExposeMenuStyle::GetStyleSetName(), BrushName)
```

<a id="sym-895340"></a>

## FRemoteControlUIModule::CanExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 831 · function

```
bool FRemoteControlUIModule::CanExecutePropertyAction(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 831–839

```
833 Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs))
835   Возвращает InPropertyArgs.IsValid() && ShouldDisplayExposeIcon(InPropertyArgs)
838 Возвращает false
```

<a id="sym-895341"></a>

## FRemoteControlUIModule::GetPropertyExposedCheckState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 842 · function

```
ECheckBoxState FRemoteControlUIModule::GetPropertyExposedCheckState(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 842–850

```
844 Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs);
845 Если (Panel.IsValid() && Panel->GetPreset() && Panel->IsExposed(InPropertyArgs))
847   Возвращает ECheckBoxState::Checked
849 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-895342"></a>

## FRemoteControlUIModule::ExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 852 · function

```
void FRemoteControlUIModule::ExecutePropertyAction(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 852–873

```
854 Если (!ensureMsgf(InPropertyArgs.IsValid(), TEXT("Property could not be exposed because the extension args was invalid.")))
856   Завершает вызов без значения
859 Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs);
860 Если (!Panel.IsValid())
862   Завершает вызов без значения
865 Если (ShouldCreateSubMenuForChildProperties(Panel, InPropertyArgs))
867   Вызывает CreateSubMenuForChildProperties(InPropertyArgs)
869 Иначе
871   Вызывает Panel->ExecutePropertyAction(InPropertyArgs)
```

<a id="sym-895343"></a>

## FRemoteControlUIModule::OnToggleExposeSubProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 875 · function

```
void FRemoteControlUIModule::OnToggleExposeSubProperty(const FRCExposesPropertyArgs InPropertyArgs,const FString InDesiredName) const
```

AST · строки 875–885

```
877 Если (!ensureMsgf(InPropertyArgs.IsValid(), TEXT("Property could not be exposed because the extension args was invalid.")))
879   Завершает вызов без значения
881 Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs))
883   Вызывает Panel->ExecutePropertyAction(InPropertyArgs, InDesiredName)
```

<a id="sym-895344"></a>

## FRemoteControlUIModule::OnToggleExposePropertyWithChild

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 887 · function

```
void FRemoteControlUIModule::OnToggleExposePropertyWithChild(const FRCExposesPropertyArgs InPropertyArgs)
```

AST · строки 887–894

```
889 Если (!ensureMsgf(InPropertyArgs.IsValid(), TEXT("Property could not be exposed because the extension args was invalid.")))
891   Завершает вызов без значения
893 Вызывает CreateSubMenuForChildProperties(InPropertyArgs)
```

<a id="sym-895345"></a>

## FRemoteControlUIModule::OnExposeAll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 896 · function

```
void FRemoteControlUIModule::OnExposeAll(const TArray<FRCExposesAllPropertiesArgs> InExposeAllArgs) const
```

AST · строки 896–906

```
898 Перебор — for (const FRCExposesAllPropertiesArgs& PropInfo : InExposeAllArgs)
900   Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(PropInfo.PropertyArgs);
901   Если (Panel.IsValid() && !Panel->IsExposed(PropInfo.PropertyArgs))
903     Вызывает OnToggleExposeSubProperty(PropInfo.PropertyArgs, PropInfo.DesiredName)
```

<a id="sym-895346"></a>

## FRemoteControlUIModule::OnUnexposeAll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 908 · function

```
void FRemoteControlUIModule::OnUnexposeAll(const TArray<FRCExposesAllPropertiesArgs> InExposeAllArgs) const
```

AST · строки 908–918

```
910 Перебор — for (const FRCExposesAllPropertiesArgs& PropInfo : InExposeAllArgs)
912   Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(PropInfo.PropertyArgs);
913   Если (Panel.IsValid() && Panel->IsExposed(PropInfo.PropertyArgs))
915     Вызывает OnToggleExposeSubProperty(PropInfo.PropertyArgs, PropInfo.DesiredName)
```

<a id="sym-895347"></a>

## FRemoteControlUIModule::GetPropertyExposeStatus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 920 · function

```
FRemoteControlUIModule::EPropertyExposeStatus FRemoteControlUIModule::GetPropertyExposeStatus(const FRCExposesPropertyArgs & InPropertyArgs) const
```

AST · строки 920–931

```
922 Если (InPropertyArgs.IsValid())
924   Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs))
926     Возвращает Panel->IsExposed(InPropertyArgs) ? EPropertyExposeStatus::Exposed : EPropertyExposeStatus::Unexposed
930 Возвращает EPropertyExposeStatus::Unexposable
```

<a id="sym-895348"></a>

## FRemoteControlUIModule::OnGetOverrideMaterialsIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 934 · function

```
FSlateIcon FRemoteControlUIModule::OnGetOverrideMaterialsIcon(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 934–944

```
936 Объявляет — FName BrushName("NoBrush");
938 Если (IsStaticOrSkeletalMaterialProperty(InPropertyArgs))
940   Записывает в BrushName значение "Icons.Warning"
943 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), BrushName)
```

<a id="sym-895349"></a>

## FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 947 · function

```
bool FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 947–958

```
949 Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs))
951   Если (Panel->GetPreset() && InPropertyArgs.IsValid())
953     Возвращает RemoteControlUIModule::IsStaticOrSkeletalMaterial(InPropertyArgs)
957 Возвращает false
```

<a id="sym-895350"></a>

## FRemoteControlUIModule::AddGetPathOption

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 961 · function

```
void FRemoteControlUIModule::AddGetPathOption(FMenuBuilder & MenuBuilder,AActor * SelectedActor)
```

AST · строки 961–976

```
963 Объявляет — auto CopyLambda = [SelectedActor]() { if (SelectedActor) { FPlatformApplicationMisc::ClipboardCopy(*(SelectedActor->GetPathName())); } };
971 Объявляет — FUIAction CopyObjectPathAction(FExecuteAction::CreateLambda(MoveTemp(CopyLambda)));
972 Вызывает MenuBuilder.BeginSection("RemoteControl", LOCTEXT("RemoteControlHeading", "Remote Control"))
973 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CopyObjectPath", "Copy path"), LOCTEXT("CopyObjectPath_Tooltip", "Copy the actor's path."), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyObjectPathAction)
975 Вызывает MenuBuilder.EndSection()
```

<a id="sym-895351"></a>

## FRemoteControlUIModule::AddGetPathOption::__anona57dd2b50302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 964 · function

```
FRemoteControlUIModule::AddGetPathOption::__anona57dd2b50302()
```

Лямбда AST · строки 964–969

```
963 Захват лямбды — [SelectedActor]
965 Если (SelectedActor)
967   Вызывает FPlatformApplicationMisc::ClipboardCopy(*(SelectedActor->GetPathName()))
```

<a id="sym-895352"></a>

## FRemoteControlUIModule::ExtendLevelViewportContextMenuForRemoteControl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 978 · function

```
TSharedRef<FExtender> FRemoteControlUIModule::ExtendLevelViewportContextMenuForRemoteControl(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

AST · строки 978–989

```
980 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
982 Если (SelectedActors.Num() == 1)
984   Вызывает Extender->AddMenuExtension("ActorTypeTools", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FRemoteControlUIModule::AddGetPathOption, SelectedActors[0]))
988 Возвращает Extender.ToSharedRef()
```

<a id="sym-895353"></a>

## FRemoteControlUIModule::ShouldDisplayExposeIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 991 · function

```
bool FRemoteControlUIModule::ShouldDisplayExposeIcon(const FRCExposesPropertyArgs & InPropertyArgs) const
```

AST · строки 991–1043

```
993 Если (!InPropertyArgs.IsValid())
995   Возвращает false
999 Если (RemoteControlUIModule::IsStaticOrSkeletalMaterial(InPropertyArgs))
1001   Возвращает false
1004 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
1006 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
1008   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyArgs.PropertyHandle;
1010   Если (PropertyHandle->GetNumOuterObjects() == 1)
1012     Объявляет — TArray<UObject*> OuterObjects;
1013     Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
1015     Если (!IsAllowedOwnerObjects(OuterObjects))
1017       Возвращает false
1021 Иначе
1021   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
1023     Если (!IsAllowedOwnerObjects({ InPropertyArgs.OwnerObject.Get()}))
1025       Возвращает false
1030 Перебор — for (const TPair<FDelegateHandle, FOnDisplayExposeIcon>& DelegatePair : ExternalFilterDelegates)
1032   Если (DelegatePair.Value.IsBound())
1034     Если (!DelegatePair.Value.Execute(InPropertyArgs))
1036       Возвращает false
1042 Возвращает true
```

<a id="sym-895354"></a>

## FRemoteControlUIModule::ShouldSkipOwnPanelProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1045 · function

```
bool FRemoteControlUIModule::ShouldSkipOwnPanelProperty(const FRCExposesPropertyArgs & InPropertyArgs) const
```

AST · строки 1045–1083

```
1047 Если (!InPropertyArgs.IsValid())
1049   Возвращает false
1052 Объявляет — auto CheckOwnProperty = [](FProperty* InProp) { if (!InProp) { return false; } // Don't display an expose icon for RCEntities since they're only displayed in the Remote Control Panel. if (InProp->GetOwnerStruct() && InProp->GetOwnerStruct()->IsChildOf(FRemoteControlEntity::StaticStruct())) { return true; } return false; };
1068 Объявляет — const FRCExposesPropertyArgs::EType ArgsType = InPropertyArgs.GetType();
1070 Если (ArgsType == FRCExposesPropertyArgs::EType::E_Handle)
1072   Если (TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyArgs.PropertyHandle)
1074     Вызывает CheckOwnProperty(PropertyHandle->GetProperty())
1077 Иначе
1077   Если (ArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
1079     Возвращает CheckOwnProperty(InPropertyArgs.Property.Get())
1082 Возвращает false
```

<a id="sym-895355"></a>

## FRemoteControlUIModule::ShouldSkipOwnPanelProperty::__anona57dd2b50402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1053 · function

```
FRemoteControlUIModule::ShouldSkipOwnPanelProperty::__anona57dd2b50402(FProperty* InProp)
```

Лямбда AST · строки 1053–1066

```
1052 Захват лямбды — []
1054 Если (!InProp)
1056   Возвращает false
1060 Если (InProp->GetOwnerStruct() && InProp->GetOwnerStruct()->IsChildOf(FRemoteControlEntity::StaticStruct()))
1062   Возвращает true
1065 Возвращает false
```

<a id="sym-895356"></a>

## FRemoteControlUIModule::IsAllowedOwnerObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1085 · function

```
bool FRemoteControlUIModule::IsAllowedOwnerObjects(TArray<UObject * > InOuterObjects) const
```

AST · строки 1085–1109

```
1087 Если (InOuterObjects[0])
1090   Если (InOuterObjects[0]->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1092     Возвращает false
1096   Если (InOuterObjects[0]->GetOutermost()->HasAnyFlags(RF_Transient) && !RemoteControlUIModule::IsTransientObjectAllowListed(InOuterObjects[0]))
1098     Возвращает false
1102   Если (InOuterObjects[0]->IsA<URCBehaviourNode>() || InOuterObjects[0]->GetTypedOuter<URCBehaviourNode>())
1104     Возвращает false
1108 Возвращает true
```

<a id="sym-895357"></a>

## FRemoteControlUIModule::RegisterStructCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1112 · function

```
void FRemoteControlUIModule::RegisterStructCustomizations()
```

AST · строки 1112–1124

```
1114 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1116 Перебор — for (FName Name : RemoteControlUIModule::GetCustomizedStructNames())
1118   Вызывает PropertyEditorModule.RegisterCustomClassLayout(Name, FOnGetDetailCustomizationInstance::CreateStatic(&FRemoteControlEntityCustomization::MakeInstance))
1121 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FRCAssetPathElement::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRCAssetPathElementCustomization::MakeInstance))
1122 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FRCNetworkAddress::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNetworkAddressCustomization::MakeInstance))
1123 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FRCPassphrase::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPassphraseCustomization::MakeInstance))
```

<a id="sym-895358"></a>

## FRemoteControlUIModule::UnregisterStructCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1126 · function

```
void FRemoteControlUIModule::UnregisterStructCustomizations()
```

AST · строки 1126–1143

```
1128 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1131 Цикл — for (int8 NameIndex = RemoteControlUIModule::GetCustomizedStructNames().Num() - 1; NameIndex >= 0; NameIndex--)
1133   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(RemoteControlUIModule::GetCustomizedStructNames()[NameIndex])
1136 Если (UObjectInitialized())
1138   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FRCAssetPathElement::StaticStruct()->GetFName())
1139   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FRCAssetPathElementNew::StaticStruct()->GetFName())
1140   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FRCNetworkAddress::StaticStruct()->GetFName())
1141   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FRCPassphrase::StaticStruct()->GetFName())
```

<a id="sym-895359"></a>

## FRemoteControlUIModule::RegisterSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1145 · function

```
void FRemoteControlUIModule::RegisterSettings()
```

AST · строки 1145–1148

```
1147 Вызывает GetMutableDefault<URemoteControlSettings>()->OnSettingChanged().AddRaw(this, &FRemoteControlUIModule::OnSettingsModified)
```

<a id="sym-895360"></a>

## FRemoteControlUIModule::UnregisterSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1150 · function

```
void FRemoteControlUIModule::UnregisterSettings()
```

AST · строки 1150–1156

```
1152 Если (UObjectInitialized())
1154   Вызывает GetMutableDefault<URemoteControlSettings>()->OnSettingChanged().RemoveAll(this)
```

<a id="sym-895361"></a>

## FRemoteControlUIModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1158 · function

```
void FRemoteControlUIModule::OnSettingsModified(UObject *,FPropertyChangedEvent & InPropertyChangeEvent)
```

AST · строки 1158–1167

```
1160 Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForPropertyChangeEvent(InPropertyChangeEvent))
1162   Если (TSharedPtr<SRCPanelExposedEntitiesList> EntityList = Panel->GetEntityList())
1164     Вызывает EntityList->Refresh()
```

<a id="sym-895362"></a>

## FRemoteControlUIModule::RegisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1169 · function

```
void FRemoteControlUIModule::RegisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType,const FOnGenerateRCWidget & OnGenerateRCWidgetDelegate)
```

AST · строки 1169–1175

```
1171 Если (!GenerateWidgetDelegates.Contains(RemoteControlEntityType))
1173   Вызывает GenerateWidgetDelegates.Add(RemoteControlEntityType, OnGenerateRCWidgetDelegate)
```

<a id="sym-895363"></a>

## FRemoteControlUIModule::UnregisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1177 · function

```
void FRemoteControlUIModule::UnregisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType)
```

Передаёт управление GenerateWidgetDelegates.Remove с аргументами RemoteControlEntityType. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает GenerateWidgetDelegates.Remove(RemoteControlEntityType)
```

<a id="sym-895364"></a>

## FRemoteControlUIModule::HighlightPropertyInDetailsPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1182 · function

```
void FRemoteControlUIModule::HighlightPropertyInDetailsPanel(const FPropertyPath & Path) const
```

AST · строки 1182–1188

```
1184 Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
1186   Вызывает DetailsView->HighlightProperty(Path)
```

<a id="sym-895365"></a>

## FRemoteControlUIModule::SelectObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1190 · function

```
void FRemoteControlUIModule::SelectObjects(const TArray<UObject * > & Objects) const
```

AST · строки 1190–1216

```
1192 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
1194   Объявляет — FTypedElementListRef ElementHandles = UTypedElementRegistry::GetInstance()->CreateElementList();
1195   Перебор — for (UObject* Object : Objects)
1197     Если (UActorComponent* Component = Cast<UActorComponent>(Object))
1199       Если (FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component))
1201         Вызывает ElementHandles->Add(Handle)
1204     Иначе
1204       Если (AActor* Actor = Cast<AActor>(Object))
1206         Если (FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
1208           Вызывает ElementHandles->Add(Handle)
1213   Объявляет — UTypedElementSelectionSet* SelectionSet = LevelEditorSubsystem->GetSelectionSet();
1214   Вызывает SelectionSet->SetSelection(ElementHandles->GetElementHandles(), FTypedElementSelectionOptions())
```

<a id="sym-895366"></a>

## FRemoteControlUIModule::CreateCustomControllerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1218 · function

```
TSharedPtr<SWidget> FRemoteControlUIModule::CreateCustomControllerWidget(URCVirtualPropertyBase * InController,TSharedPtr<IPropertyHandle> InOriginalPropertyHandle) const
```

AST · строки 1218–1237

```
1220 Объявляет — TSharedPtr<SWidget> CustomControllerWidget;
1221 Объявляет — const FString& CustomName = UE::RCCustomControllers::GetCustomControllerTypeName(InController);
1223 Если (CustomName == UE::RCCustomControllers::CustomTextureControllerName)
1225   Записывает в CustomControllerWidget значение SNew(SCustomTextureControllerWidget, Cast<URCController>(InController), InOriginalPropertyHandle)
1227 Иначе
1227   Если (CustomName == UE::RCCustomControllers::CustomStringListControllerName)
1229     Записывает в CustomControllerWidget значение SNew(SCustomStringListControllerWidget, Cast<URCController>(InController), InOriginalPropertyHandle)
1231   Иначе
1231     Если (CustomName == UE::RCCustomControllers::CustomStatelessEventControllerName)
1233       Записывает в CustomControllerWidget значение SNew(SCustomStatelessEventControllerWidget, Cast<URCController>(InController), InOriginalPropertyHandle)
1236 Возвращает CustomControllerWidget
```

<a id="sym-895367"></a>

## FRemoteControlUIModule::RegisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1239 · function

```
void FRemoteControlUIModule::RegisterPropertyResolver(FName InResolverId,const FRCPropertyResolver & InResolver)
```

Передаёт управление PropertyResolvers.FindOrAdd с аргументами InResolverId, InResolver. Сам вызов записан как отдельная инструкция.

AST · строки 1239–1242

```
1241 Вызывает PropertyResolvers.FindOrAdd(InResolverId, InResolver)
```

<a id="sym-895368"></a>

## FRemoteControlUIModule::UnregisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1244 · function

```
void FRemoteControlUIModule::UnregisterPropertyResolver(FName InResolverId)
```

Передаёт управление PropertyResolvers.Remove с аргументами InResolverId. Сам вызов записан как отдельная инструкция.

AST · строки 1244–1247

```
1246 Вызывает PropertyResolvers.Remove(InResolverId)
```

<a id="sym-895369"></a>

## FRemoteControlUIModule::RegisterDefaultPropertyResolvers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1249 · function

```
void FRemoteControlUIModule::RegisterDefaultPropertyResolvers()
```

AST · строки 1249–1257

```
1251 Объявляет — using namespace UE::RemoteControlUI::Private;
1253 Вызывает PropertyResolvers.Add( DisplayClusterConfigDataClassName, FRCPropertyResolver::CreateStatic(&FRemoteControlUIModule::ResolveDisplayClusterConfigurationDataProperty) )
```

<a id="sym-895370"></a>

## FRemoteControlUIModule::ResolveDisplayClusterConfigurationDataProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1259 · function

```
bool FRemoteControlUIModule::ResolveDisplayClusterConfigurationDataProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects,TSharedPtr<FPropertyPath> & OutPropertyPath)
```

AST · строки 1259–1301

```
1261 Цикл — for (auto It = InOutBoundObjects.CreateIterator(); It; ++It)
1263   Объявляет — const UObject* BindingObject = *It;
1265   Объявляет — AActor* OwnerActor = BindingObject->GetTypedOuter<AActor>();
1267   Если (!OwnerActor)
1269     Переходит к следующей итерации — continue;
1274   Объявляет — using namespace UE::RemoteControlUI::Private;
1276   Если (BindingObject->GetClass()->GetFName() != DisplayClusterConfigDataClassName)
1278     Переходит к следующей итерации — continue;
1281   Объявляет — FProperty* Property = OwnerActor->GetClass()->FindPropertyByName("CurrentConfigData");
1283   Если (!Property)
1285     Переходит к следующей итерации — continue;
1289   Объявляет — TSharedRef<FPropertyPath> CurrentPropertyPath = InProperty->FieldPathInfo.ToPropertyPath();
1290   Записывает в OutPropertyPath значение FPropertyPath::Create(Property)
1292   Цикл — for (int32 Index = 0; Index < CurrentPropertyPath->GetNumProperties(); Index++)
1294     Вызывает OutPropertyPath->AddProperty(CurrentPropertyPath->GetPropertyInfo(Index))
1297   Возвращает true
1300 Возвращает false
```

<a id="sym-895371"></a>

## FRemoteControlUIModule::ResolveProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1303 · function

```
TSharedPtr<FPropertyPath> FRemoteControlUIModule::ResolveProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects)
```

AST · строки 1303–1351

```
1306 Вызывает InProperty->FieldPathInfo.Resolve(InProperty->GetBoundObject())
1308 Если (!InProperty->FieldPathInfo.IsResolved())
1310   Возвращает nullptr
1313 Объявляет — TSharedPtr<FPropertyPath> ResolvedPath;
1315 Перебор — for (const TPair<FName, FRCPropertyResolver>& ResolverPair : PropertyResolvers)
1317   Объявляет — const bool bIsResolved = ResolverPair.Value.Execute(InProperty, InOutBoundObjects, ResolvedPath);
1319   Если (bIsResolved)
1321     Выходит из ближайшего цикла или switch — break;
1325 Объявляет — TArray<UObject*> AdditionalObjects;
1328 Цикл — for (auto It = InOutBoundObjects.CreateIterator(); It; ++It)
1330   Объявляет — const UObject* BindingObject = *It;
1332   Объявляет — AActor* OwnerActor = BindingObject->GetTypedOuter<AActor>();
1334   Если (!OwnerActor)
1336     Переходит к следующей итерации — continue;
1340   Если (!BindingObject->IsA<UActorComponent>())
1342     Вызывает AdditionalObjects.Add(OwnerActor)
1343     Вызывает It.RemoveCurrent()
1347 Вызывает InOutBoundObjects.Append(AdditionalObjects)
1350 Возвращает InProperty->FieldPathInfo.ToPropertyPath()
```

<a id="sym-895372"></a>

## FRemoteControlUIModule::SelectSource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1353 · function

```
void FRemoteControlUIModule::SelectSource(TSharedPtr<FRemoteControlEntity> InEntity)
```

AST · строки 1353–1382

```
1355 Объявляет — const TSharedPtr<FRemoteControlField> RCField = StaticCastSharedPtr<FRemoteControlField>(InEntity);
1357 Если (!RCField.IsValid() || RCField->GetStruct() != FRemoteControlProperty::StaticStruct())
1359   Завершает вызов без значения
1362 Объявляет — const TSharedPtr<FRemoteControlProperty> RCProp = StaticCastSharedPtr<FRemoteControlProperty>(RCField);
1364 Объявляет — TArray<UObject*> BoundObjects = RCProp->GetBoundObjects();
1365 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = ResolveProperty(RCProp.ToSharedRef(), BoundObjects);
1367 Вызывает SelectObjects(BoundObjects)
1369 Если (!PropertyPath.IsValid())
1371   Завершает вызов без значения
1374 Объявляет — FTimerHandle Handle;
1375 Объявляет — const FTimerDelegate Delegate = FTimerDelegate::CreateLambda(([PropertyPath]() { FRemoteControlUIModule::Get().HighlightPropertyInDetailsPanel(*PropertyPath); }));
1381 Вызывает GEditor->GetTimerManager()->SetTimer(Handle, Delegate, 0.1f, false, -1)
```

<a id="sym-895373"></a>

## FRemoteControlUIModule::SelectSource::__anona57dd2b50502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1376 · function

```
FRemoteControlUIModule::SelectSource::__anona57dd2b50502()
```

Лямбда AST · строки 1376–1378

```
1375 Захват лямбды — [PropertyPath]
1377 Вызывает FRemoteControlUIModule::Get().HighlightPropertyInDetailsPanel(*PropertyPath)
```

<a id="sym-895374"></a>

## FRemoteControlUIModule::RegisterWidgetFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1384 · function

```
void FRemoteControlUIModule::RegisterWidgetFactories()
```

AST · строки 1384–1390

```
1386 Вызывает RegisterWidgetFactoryForType(FRemoteControlActor::StaticStruct(), FOnGenerateRCWidget::CreateStatic(&SRCPanelExposedActor::MakeInstance))
1387 Вызывает RegisterWidgetFactoryForType(FRemoteControlProperty::StaticStruct(), FOnGenerateRCWidget::CreateStatic(&SRCPanelExposedField::MakeInstance))
1388 Вызывает RegisterWidgetFactoryForType(FRemoteControlFunction::StaticStruct(), FOnGenerateRCWidget::CreateStatic(&SRCPanelExposedField::MakeInstance))
1389 Вызывает RegisterWidgetFactoryForType(FRemoteControlInstanceMaterial::StaticStruct(), FOnGenerateRCWidget::CreateStatic(&SRCPanelExposedField::MakeInstance))
```

<a id="sym-895375"></a>

## FRemoteControlUIModule::GetPropertyActionTooltip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1392 · function

```
FText FRemoteControlUIModule::GetPropertyActionTooltip(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 1392–1415

```
1394 Если (const TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs))
1396   Если (const URemoteControlPreset* Preset = Panel->GetPreset())
1398     Объявляет — const FText PresetName = FText::FromString(Preset->GetName());
1400     Если (Panel->IsModeActive(ERCPanelMode::Signature))
1402       Возвращает FText::Format(LOCTEXT("SignaturePropertyToolTip", "Add this property to the selected or a new signature in RemoteControl Preset '{0}'."), PresetName)
1405     Если (Panel->IsExposed(InPropertyArgs))
1407       Возвращает FText::Format(LOCTEXT("ExposePropertyToolTip", "Unexpose this property from RemoteControl Preset '{0}'."), PresetName)
1410     Возвращает FText::Format(LOCTEXT("UnexposePropertyToolTip", "Expose this property in RemoteControl Preset '{0}'."), PresetName)
1414 Возвращает LOCTEXT("InvalidExposePropertyTooltip", "Invalid Preset")
```

<a id="sym-895376"></a>

## FRemoteControlUIModule::GetPropertyActionText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1417 · function

```
FText FRemoteControlUIModule::GetPropertyActionText(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 1417–1437

```
1419 Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs);
1420 Если (Panel.IsValid() && Panel->GetPreset())
1422   Если (Panel->IsModeActive(ERCPanelMode::Signature))
1424     Возвращает LOCTEXT("AddSignaturePropertyText", "Add to Signature")
1427   Если (Panel->IsExposed(InPropertyArgs))
1429     Возвращает LOCTEXT("ExposePropertyText", "Unexpose property")
1431   Иначе
1433     Возвращает LOCTEXT("UnexposePropertyText", "Expose property")
1436 Возвращает FText::GetEmpty()
```

<a id="sym-895377"></a>

## FRemoteControlUIModule::TryOverridingMaterials

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1439 · function

```
void FRemoteControlUIModule::TryOverridingMaterials(const FRCExposesPropertyArgs InPropertyArgs)
```

AST · строки 1439–1485

```
1441 Если (!ensureMsgf(InPropertyArgs.IsValid(), TEXT("Property could not be exposed because the handle was invalid.")))
1443   Завершает вызов без значения
1446 Объявляет — const FRCExposesPropertyArgs::EType ExtensionArgsType = InPropertyArgs.GetType();
1448 Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_Handle)
1450   Вызывает ensureMsgf(false, TEXT("Override materials can't be done with property handle arguments type"))
1453 Иначе
1453   Если (ExtensionArgsType == FRCExposesPropertyArgs::EType::E_OwnerObject)
1455     Объявляет — FRCFieldPathInfo RCFieldPathInfo(InPropertyArgs.PropertyPath);
1456     Вызывает RCFieldPathInfo.Resolve(InPropertyArgs.OwnerObject.Get())
1457     Объявляет — const FRCFieldResolvedData ResolvedData = RCFieldPathInfo.GetResolvedData();
1458     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InPropertyArgs.Property.Get());
1460     Если (!ObjectProperty)
1462       Завершает вызов без значения
1466     Объявляет — UMaterialInterface* OriginalMaterial = Cast<UMaterialInterface>(ObjectProperty->GetObjectPropertyValue(ResolvedData.ContainerAddress));
1467     Записывает в OriginalMaterial значение OriginalMaterial ? OriginalMaterial : UMaterial::GetDefaultMaterial(MD_Surface)
1468     Если (OriginalMaterial)
1470       Если (UMeshComponent* MeshComponentToBeModified = GetSelectedMeshComponentToBeModified(InPropertyArgs.OwnerObject.Get(), OriginalMaterial))
1472         Объявляет — const int32 NumStaticMaterials = RemoteControlUIModule::GetNumStaticMaterials(InPropertyArgs.OwnerObject.Get());
1473         Если (NumStaticMaterials > 0)
1475           Объявляет — FScopedTransaction Transaction(LOCTEXT("OverrideMaterial", "Override Material"));
1477           Если (FComponentEditorUtils::AttemptApplyMaterialToComponent(MeshComponentToBeModified, OriginalMaterial, NumStaticMaterials - 1))
1479             Вызывает RefreshPanels()
```

<a id="sym-895378"></a>

## FRemoteControlUIModule::GetSelectedMeshComponentToBeModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1487 · function

```
UMeshComponent * FRemoteControlUIModule::GetSelectedMeshComponentToBeModified(UObject * InOwnerObject,UMaterialInterface * InOriginalMaterial)
```

AST · строки 1487–1573

```
1491 Объявляет — TArray<TWeakObjectPtr<AActor>> SelectedActors;
1493 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
1495 Если (TSharedPtr<IDetailTreeNode> OwnerTreeNode = WeakDetailsTreeNode.Pin())
1497   Если (TSharedPtr<IDetailsView> DetailsView = OwnerTreeNode->GetNodeDetailsViewSharedPtr())
1499     Записывает в SelectedActors значение DetailsView->GetSelectedActors()
1501     Записывает в SelectedObjects значение DetailsView->GetSelectedObjects()
1504 Иначе
1504   Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
1506     Записывает в SelectedActors значение DetailsView->GetSelectedActors()
1507     Записывает в SelectedObjects значение DetailsView->GetSelectedObjects()
1510 Объявляет — UMeshComponent* MeshComponentToBeModified = nullptr;
1512 Объявляет — auto GetComponentToBeModified = [InOwnerObject](UMeshComponent* InMeshComponent) { UMeshComponent* ModifinedComponent = nullptr; if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InMeshComponent)) { if (StaticMeshComponent->GetStaticMesh() == InOwnerObject) { ModifinedComponent = InMeshComponent; } } else if (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InMeshComponent)) { if (SkeletalMeshComponent->GetSkeletalMeshAsset() == InOwnerObject) { ModifinedComponent = InMeshComponent; } } return ModifinedComponent; };
1534 Если (SelectedActors.Num())
1538   Если (!ensureMsgf(SelectedActors.Num() == 1, TEXT("Property could not be exposed as multiple actor(s) are selected.")))
1540     Возвращает nullptr
1543   Перебор — for (TWeakObjectPtr<AActor> SelectedActor : SelectedActors)
1545     Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(SelectedActor.Get());
1549     Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
1551       Записывает в MeshComponentToBeModified значение GetComponentToBeModified(MeshComponent)
1555 Иначе
1555   Если (SelectedObjects.Num())
1558     Если (!ensureMsgf(SelectedObjects.Num() == 1, TEXT("Property could not be exposed as multiple component(s) are selected.")))
1560       Возвращает nullptr
1563     Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
1565       Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(SelectedObject))
1567         Записывает в MeshComponentToBeModified значение GetComponentToBeModified(MeshComponent)
1572 Возвращает MeshComponentToBeModified
```

<a id="sym-895379"></a>

## FRemoteControlUIModule::GetSelectedMeshComponentToBeModified::__anona57dd2b50602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1513 · function

```
FRemoteControlUIModule::GetSelectedMeshComponentToBeModified::__anona57dd2b50602(UMeshComponent* InMeshComponent)
```

Лямбда AST · строки 1513–1532

```
1512 Захват лямбды — [InOwnerObject]
1514 Объявляет — UMeshComponent* ModifinedComponent = nullptr;
1516 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InMeshComponent))
1518   Если (StaticMeshComponent->GetStaticMesh() == InOwnerObject)
1520     Записывает в ModifinedComponent значение InMeshComponent
1523 Иначе
1523   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InMeshComponent))
1525     Если (SkeletalMeshComponent->GetSkeletalMeshAsset() == InOwnerObject)
1527       Записывает в ModifinedComponent значение InMeshComponent
1531 Возвращает ModifinedComponent
```

<a id="sym-895380"></a>

## FRemoteControlUIModule::RefreshPanels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1576 · function

```
void FRemoteControlUIModule::RefreshPanels()
```

AST · строки 1576–1599

```
1578 Если (TSharedPtr<IDetailTreeNode> OwnerTreeNode = WeakDetailsTreeNode.Pin())
1580   Если (TSharedPtr<IDetailsView> DetailsView = OwnerTreeNode->GetNodeDetailsViewSharedPtr())
1582     Вызывает DetailsView->ForceRefresh()
1585 Иначе
1585   Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
1587     Вызывает DetailsView->ForceRefresh()
1590 Если (TSharedPtr<SRemoteControlPanel> Panel = GetPanelForObject(nullptr))
1592   Вызывает Panel->Refresh()
1594   Если (Panel->GetPreset() && Panel->GetPreset()->GetPropertyIdRegistry())
1596     Вызывает Panel->GetPreset()->GetPropertyIdRegistry()->OnPropertyIdUpdated().Broadcast()
```

<a id="sym-895381"></a>

## FRemoteControlUIModule::ShouldCreateSubMenuForChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1601 · function

```
bool FRemoteControlUIModule::ShouldCreateSubMenuForChildProperties(const TSharedPtr<SRemoteControlPanel> & InPanel,const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 1601–1608

```
1603 Если (!InPanel->IsModeActive(ERCPanelMode::Signature) && InPropertyArgs.PropertyHandle.IsValid() && FSlateApplication::Get().GetModifierKeys().IsControlDown())
1605   Возвращает HasChildProperties(InPropertyArgs.GetProperty())
1607 Возвращает false
```

<a id="sym-895382"></a>

## FRemoteControlUIModule::HasChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1610 · function

```
bool FRemoteControlUIModule::HasChildProperties(const FProperty * InProperty) const
```

AST · строки 1610–1636

```
1612 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
1614   Если (const TObjectPtr<UScriptStruct>& ScriptStruct = StructProperty->Struct)
1618     Если (const TObjectPtr<UField>& StructChildren = ScriptStruct->Children)
1620       Если (StructChildren->IsValidLowLevel())
1622         Возвращает true
1626     Если (const FField* ChildProperties = StructProperty->Struct->ChildProperties)
1628       Если (ChildProperties->IsValidLowLevel())
1630         Возвращает true
1635 Возвращает false
```

<a id="sym-895383"></a>

## FRemoteControlUIModule::CreateSubMenuForChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1638 · function

```
void FRemoteControlUIModule::CreateSubMenuForChildProperties(const FRCExposesPropertyArgs InPropertyArgs) const
```

AST · строки 1638–1690

```
1640 Объявляет — FMenuBuilder MenuBuilder(false, nullptr, nullptr, true );
1641 Вызывает MenuBuilder.SetStyle(FRemoteControlExposeMenuStyle::Get().Get(), FRemoteControlExposeMenuStyle::GetStyleSetName())
1643 Объявляет — TArray<FRCExposesAllPropertiesArgs> ExposeAllArgs;
1644 Вызывает GetAllExposableSubPropertyFromStruct(InPropertyArgs, ExposeAllArgs)
1645 Вызывает MenuBuilder.BeginSection(NAME_None, FText::Format(LOCTEXT("ExposeUnexposeExpansion", "{0}"), InPropertyArgs.GetProperty()->GetDisplayNameText()))
1648 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCExposeAll", "Expose All"), LOCTEXT("RCExposeAllTooltip", "Expose all sub-properties"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnExposeAll, ExposeAllArgs)), NAME_None, EUserInterfaceActionType::CollapsedButton)
1656 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RCUnexposeAll", "Unexpose All"), LOCTEXT("RCUnexposeAllToolTip", "Unexpose all sub-properties"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnUnexposeAll, ExposeAllArgs)), NAME_None, EUserInterfaceActionType::CollapsedButton)
1664 Вызывает MenuBuilder.EndSection()
1667 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ExposeUnexposeExpansionSection", "EXPOSE"))
1669 Перебор — for (FRCExposesAllPropertiesArgs PropArgs : ExposeAllArgs)
1671   Вызывает MenuBuilder.AddMenuEntry( PropArgs.ExposedPropertyLabel, PropArgs.ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRemoteControlUIModule::OnToggleExposeSubProperty, PropArgs.PropertyArgs, PropArgs.DesiredName), FCanExecuteAction::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, PropArgs.PropertyArgs), FGetActionCheckState::CreateRaw(this, &FRemoteControlUIModule::GetPropertyExposedCheckState, PropArgs.PropertyArgs), FIsActionButtonVisible::CreateRaw(this, &FRemoteControlUIModule::CanExecutePropertyAction, PropArgs.PropertyArgs)), NAME_None, EUserInterfaceActionType::ToggleButton)
1684 Вызывает MenuBuilder.EndSection()
1686 Объявляет — UE::Slate::FDeprecateVector2DParameter MousePos = FSlateApplication::Get().GetCursorPos();
1687 Объявляет — FWidgetPath WindowPath = FSlateApplication::Get().LocateWindowUnderMouse(MousePos, FSlateApplication::Get().GetInteractiveTopLevelWindows(), false, 0);
1689 Вызывает FSlateApplication::Get().PushMenu(WindowPath.GetLastWidget(), WindowPath, MenuBuilder.MakeWidget(), MousePos, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-895384"></a>

## FRemoteControlUIModule::HasChildPropertiesExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1692 · function

```
bool FRemoteControlUIModule::HasChildPropertiesExposed(const FRCExposesPropertyArgs & InPropertyArgs) const
```

AST · строки 1692–1722

```
1694 Объявляет — TSharedPtr<SRemoteControlPanel> Panel = GetPanelForProperty(InPropertyArgs);
1696 Если (Panel.IsValid() && InPropertyArgs.PropertyHandle.IsValid())
1698   Если (FProperty* Property = InPropertyArgs.PropertyHandle->GetProperty())
1700     Если (Property->IsA<FStructProperty>())
1703       Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
1704       Объявляет — int32 ChildHandleIndex = 0;
1705       Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
1707         Объявляет — FRCExposesPropertyArgs ChildArgs;
1708         Записывает в ChildArgs.OwnerObject значение InPropertyArgs.OwnerObject.Get()
1709         Записывает в ChildArgs.Property значение *It
1710         Записывает в ChildArgs.PropertyPath значение (*It)->GetPathName(nullptr)
1711         Записывает в ChildArgs.PropertyHandle значение InPropertyArgs.PropertyHandle->GetChildHandle(ChildHandleIndex++)
1713         Если (ChildArgs.IsValid() && Panel->IsExposed(ChildArgs))
1715           Возвращает true
1721 Возвращает false
```

<a id="sym-895385"></a>

## FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1724 · function

```
void FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct(const FRCExposesPropertyArgs InPropertyArgs,TArray<FRCExposesAllPropertiesArgs> & OutAllProperty) const
```

AST · строки 1724–1786

```
1726 Если (FProperty* PropertyHandleProperty = InPropertyArgs.PropertyHandle->GetProperty())
1728   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandleProperty);
1729   Объявляет — int32 ChildHandleIndex = 0;
1730   Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
1732     Объявляет — FRCExposesPropertyArgs ChildArgs;
1733     Записывает в ChildArgs.OwnerObject значение InPropertyArgs.OwnerObject.Get()
1734     Записывает в ChildArgs.Property значение *It
1735     Записывает в ChildArgs.PropertyPath значение (*It)->GetPathName(nullptr)
1736     Записывает в ChildArgs.PropertyHandle значение InPropertyArgs.PropertyHandle->GetChildHandle(ChildHandleIndex++)
1739     Если (!ChildArgs.IsValid())
1741       Переходит к следующей итерации — continue;
1745     Если (const FProperty* Property = InPropertyArgs.GetProperty())
1747       Если (Property->HasMetaData("HideAlphaChannel"))
1749         Объявляет — TWeakFieldPtr<FProperty> ChildProperty = ChildArgs.Property;
1751         Если (ChildProperty.IsValid())
1753           Если (ChildProperty->GetFName() == FName("A"))
1755             Переходит к следующей итерации — continue;
1761     Объявляет — FText PropertyName = It->GetDisplayNameText();
1762     Если (StructProperty->GetFName() == USceneComponent::GetRelativeRotationPropertyName() || StructProperty->GetFName() == USceneComponent::GetAbsoluteRotationPropertyName())
1764       Записывает в PropertyName значение FText::FromString(It->GetName())
1766     Объявляет — FText ExposedPropertyLabel = FText::Format(LOCTEXT("RC_ChildProperty", "{0}"), PropertyName);
1767     Объявляет — TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([this, ChildArgs, PropertyName]() { const EPropertyExposeStatus ChildStatus = GetPropertyExposeStatus(ChildArgs); switch (ChildStatus) { case EPropertyExposeStatus::Exposed: return FText::Format(LOCTEXT("RCUnexpose", "Unexpose {0}"), PropertyName); case EPropertyExposeStatus::Unexposed: return FText::Format(LOCTEXT("RCExpose", "Expose {0}"), PropertyName); case EPropertyExposeStatus::Unexposable: default: return FText::Format(LOCTEXT("RCUnexposable", "Property {0} cannot be exposed"), PropertyName); } });
1783     Вызывает OutAllProperty.Add(FRCExposesAllPropertiesArgs({ChildArgs, PropertyName, PropertyName.ToString(), ExposedPropertyLabel, ToolTip}))
```

<a id="sym-895386"></a>

## FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct::__anona57dd2b50702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1768 · function

```
FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct::__anona57dd2b50702()
```

Лямбда AST · строки 1768–1782

```
1767 Захват лямбды — [this, ChildArgs, PropertyName]
1769 Объявляет — const EPropertyExposeStatus ChildStatus = GetPropertyExposeStatus(ChildArgs);
1770 Выбор ветви — switch (ChildStatus)
1772   Ветка EPropertyExposeStatus::Exposed
1773     Возвращает FText::Format(LOCTEXT("RCUnexpose", "Unexpose {0}"), PropertyName)
1775   Ветка EPropertyExposeStatus::Unexposed
1776     Возвращает FText::Format(LOCTEXT("RCExpose", "Expose {0}"), PropertyName)
1778   Ветка EPropertyExposeStatus::Unexposable
1779   Ветка default
1780     Возвращает FText::Format(LOCTEXT("RCUnexposable", "Property {0} cannot be exposed"), PropertyName)
```

<a id="sym-895387"></a>

## FRemoteControlUIModule::GenerateEntityWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1788 · function

```
TSharedPtr<SRCPanelTreeNode> FRemoteControlUIModule::GenerateEntityWidget(const FGenerateWidgetArgs & Args)
```

AST · строки 1788–1803

```
1790 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlUIModule::GenerateEntityWidget)
1792 Если (Args.Preset && Args.Entity)
1794   Объявляет — const UScriptStruct* EntityType = Args.Preset->GetExposedEntityType(Args.Entity->GetId());
1796   Если (FOnGenerateRCWidget* OnGenerateWidget = GenerateWidgetDelegates.Find(const_cast<UScriptStruct*>(EntityType)))
1798     Возвращает OnGenerateWidget->Execute(Args)
1802 Возвращает nullptr
```

<a id="sym-895388"></a>

## FRemoteControlUIModule::UnregisterRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1805 · function

```
void FRemoteControlUIModule::UnregisterRemoteControlPanel(SRemoteControlPanel * Panel)
```

AST · строки 1805–1828

```
1808 Объявляет — constexpr bool bResolveIfInvalid = false;
1809 Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView(bResolveIfInvalid))
1812   Вызывает RemoteControlUIModule::UpdateDetailViewExtensionWidth(DetailsView, /*bInOnOpen*/ false)
1815 Если (!Panel)
1817   Завершает вызов без значения
1820 Цикл — for (int32 PanelIndex = 0; PanelIndex < RegisteredRemoteControlPanels.Num(); ++PanelIndex)
1822   Если (RegisteredRemoteControlPanels[PanelIndex].HasSameObject(Panel))
1824     Вызывает RegisteredRemoteControlPanels.RemoveAt(PanelIndex)
1825     Завершает вызов без значения
```

<a id="sym-895389"></a>

## FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1830 · function

```
const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> * FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol(const FName & ProtocolName) const
```

AST · строки 1830–1836

```
1832 Возвращает Algo::FindByPredicate(ExposedEntitiesListSettingsForProtocols, [&ProtocolName, this](const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol>& Settings) { return Settings->GetProtocolName() == ProtocolName; })
```

<a id="sym-895390"></a>

## FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol::__anona57dd2b50802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1833 · function

```
FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol::__anona57dd2b50802(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol>& Settings)
```

Лямбда AST · строки 1833–1835

```
1832 Захват лямбды — [&ProtocolName, this]
1834 Возвращает Settings->GetProtocolName() == ProtocolName
```

<a id="sym-895391"></a>

## FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1838 · function

```
const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> * FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory(const FName & ForColumnName,const FName & InActiveProtocol) const
```

AST · строки 1838–1854

```
1840 Возвращает Algo::FindByPredicate(ExposedEntitiesGroupWidgetFactories, [&ForColumnName, &InActiveProtocol](const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory>& WidgetFactory) { if (WidgetFactory->GetColumnName() == ForColumnName) { const FName ProtocolName = WidgetFactory->GetProtocolName(); // Customize the column for any protcol if the protocol name is none return ProtocolName == InActiveProtocol || ProtocolName == NAME_None; } return false; })
```

<a id="sym-895392"></a>

## FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory::__anona57dd2b50902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1841 · function

```
FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory::__anona57dd2b50902(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory>& WidgetFactory)
```

Лямбда AST · строки 1841–1853

```
1840 Захват лямбды — [&ForColumnName, &InActiveProtocol]
1842 Если (WidgetFactory->GetColumnName() == ForColumnName)
1844   Объявляет — const FName ProtocolName = WidgetFactory->GetProtocolName();
1847   Возвращает ProtocolName == InActiveProtocol || ProtocolName == NAME_None
1852 Возвращает false
```

<a id="sym-895393"></a>

## FRemoteControlUIModule::GetExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1856 · function

```
const TSharedRef<IRCPanelExposedEntityWidgetFactory> * FRemoteControlUIModule::GetExposedEntityWidgetFactory(const FName & ForColumnName,const FName & InActiveProtocol) const
```

AST · строки 1856–1872

```
1858 Возвращает Algo::FindByPredicate(ExposedEntityWidgetFactories, [&ForColumnName, &InActiveProtocol](const TSharedRef<IRCPanelExposedEntityWidgetFactory>& ExposedEntityCustomization) { if (ExposedEntityCustomization->GetColumnName() == ForColumnName) { const FName ProtocolName = ExposedEntityCustomization->GetProtocolName(); // Customize the column for any protcol if the protocol name is none return ProtocolName == InActiveProtocol || ProtocolName == NAME_None; } return false; })
```

<a id="sym-895394"></a>

## FRemoteControlUIModule::GetExposedEntityWidgetFactory::__anona57dd2b50a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1859 · function

```
FRemoteControlUIModule::GetExposedEntityWidgetFactory::__anona57dd2b50a02(const TSharedRef<IRCPanelExposedEntityWidgetFactory>& ExposedEntityCustomization)
```

Лямбда AST · строки 1859–1871

```
1858 Захват лямбды — [&ForColumnName, &InActiveProtocol]
1860 Если (ExposedEntityCustomization->GetColumnName() == ForColumnName)
1862   Объявляет — const FName ProtocolName = ExposedEntityCustomization->GetProtocolName();
1865   Возвращает ProtocolName == InActiveProtocol || ProtocolName == NAME_None
1870 Возвращает false
```

<a id="sym-895395"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.cpp, строка 1874 · prototype

```
IMPLEMENT_MODULE(FRemoteControlUIModule,RemoteControlUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-895396"></a>

## FRemoteControlUIModule::FRemoteControlUIModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 28 · function

```
FRemoteControlUIModule::FRemoteControlUIModule()
```

AST · строки 28–31

```
29 Инициализирует — : RemoteControlAssetCategoryBit(EAssetTypeCategories::Misc)
30 Пустое тело функции.
```

<a id="sym-895397"></a>

## FRemoteControlUIModule::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 39 · function

```
FRemoteControlUIModule & FRemoteControlUIModule::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const FName ModuleName = "RemoteControlUI";
42 Возвращает FModuleManager::LoadModuleChecked<FRemoteControlUIModule>(ModuleName)
```

<a id="sym-895398"></a>

## FRemoteControlUIModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 46 · prototype

```
void FRemoteControlUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0896.md#sym-895302)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-895399"></a>

## FRemoteControlUIModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 47 · prototype

```
void FRemoteControlUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0896.md#sym-895303)

<a id="sym-895400"></a>

## FRemoteControlUIModule::GetExtensionGenerators

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 51 · function

```
FOnGenerateExtensions & FRemoteControlUIModule::GetExtensionGenerators()
```

Границы Ctags · строки 51–51

```
51 Возвращает ExtensionsGenerator
```

<a id="sym-895401"></a>

## FRemoteControlUIModule::OnRemoteControlPresetOpened

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 52 · function

```
FOnRemoteControlPresetOpened & FRemoteControlUIModule::OnRemoteControlPresetOpened()
```

Границы Ctags · строки 52–52

```
52 Возвращает RemoteControlPresetOpenedDelegate
```

<a id="sym-895402"></a>

## FRemoteControlUIModule::OnGenerateControllerExtensionsWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 53 · function

```
FOnGenerateControllerExtensionsWidgets & FRemoteControlUIModule::OnGenerateControllerExtensionsWidgets()
```

Границы Ctags · строки 53–53

```
53 Возвращает GenerateControllerExtensionsWidgetsDelegate
```

<a id="sym-895403"></a>

## FRemoteControlUIModule::OnAddControllerExtensionColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 54 · function

```
FOnAddControllerExtensionColumn & FRemoteControlUIModule::OnAddControllerExtensionColumn()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnAddControllerExtensionColumnDelegate
```

<a id="sym-895404"></a>

## FRemoteControlUIModule::AddPropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 55 · prototype

```
FDelegateHandle FRemoteControlUIModule::AddPropertyFilter(FOnDisplayExposeIcon OnDisplayExposeIcon)
```

[Разбор связанной реализации](symbols-0896.md#sym-895304)

<a id="sym-895405"></a>

## FRemoteControlUIModule::RemovePropertyFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 56 · prototype

```
void FRemoteControlUIModule::RemovePropertyFilter(const FDelegateHandle & FilterDelegateHandle)
```

[Разбор связанной реализации](symbols-0896.md#sym-895305)

<a id="sym-895406"></a>

## FRemoteControlUIModule::RegisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 57 · prototype

```
void FRemoteControlUIModule::RegisterMetadataCustomization(FName MetadataKey,FOnCustomizeMetadataEntry OnCustomizeCallback)
```

[Разбор связанной реализации](symbols-0896.md#sym-895306)

<a id="sym-895407"></a>

## FRemoteControlUIModule::UnregisterMetadataCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 58 · prototype

```
void FRemoteControlUIModule::UnregisterMetadataCustomization(FName MetadataKey)
```

[Разбор связанной реализации](symbols-0896.md#sym-895307)

<a id="sym-895408"></a>

## FRemoteControlUIModule::GetActivePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 59 · prototype

```
URemoteControlPreset * FRemoteControlUIModule::GetActivePreset() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895321)

<a id="sym-895409"></a>

## FRemoteControlUIModule::GetRemoteControlAssetCategory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 60 · prototype

```
uint32 FRemoteControlUIModule::GetRemoteControlAssetCategory() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895322)

<a id="sym-895410"></a>

## FRemoteControlUIModule::RegisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 61 · prototype

```
void FRemoteControlUIModule::RegisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

[Разбор связанной реализации](symbols-0896.md#sym-895323)

<a id="sym-895411"></a>

## FRemoteControlUIModule::UnregisterSignatureCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 62 · prototype

```
void FRemoteControlUIModule::UnregisterSignatureCustomization(const TSharedPtr<IRCSignatureCustomization> & InCustomization)
```

[Разбор связанной реализации](symbols-0896.md#sym-895324)

<a id="sym-895412"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 63 · prototype

```
void FRemoteControlUIModule::RegisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

[Разбор связанной реализации](symbols-0896.md#sym-895325)

<a id="sym-895413"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 64 · prototype

```
void FRemoteControlUIModule::UnregisterExposedEntitiesListSettingsForProtocol(const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> & InSettings)
```

[Разбор связанной реализации](symbols-0896.md#sym-895326)

<a id="sym-895414"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 65 · prototype

```
void FRemoteControlUIModule::RegisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

[Разбор связанной реализации](symbols-0896.md#sym-895327)

<a id="sym-895415"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 66 · prototype

```
void FRemoteControlUIModule::UnregisterExposedEntitiesPanelExtender(const TSharedRef<IRCExposedEntitiesPanelExtender> & InExtender)
```

[Разбор связанной реализации](symbols-0896.md#sym-895328)

<a id="sym-895416"></a>

## FRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 67 · prototype

```
void FRemoteControlUIModule::RegisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0896.md#sym-895329)

<a id="sym-895417"></a>

## FRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 68 · prototype

```
void FRemoteControlUIModule::UnregisterExposedEntitiesGroupWidgetFactory(const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0896.md#sym-895330)

<a id="sym-895418"></a>

## FRemoteControlUIModule::RegisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 69 · prototype

```
void FRemoteControlUIModule::RegisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0896.md#sym-895331)

<a id="sym-895419"></a>

## FRemoteControlUIModule::UnregisterExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 70 · prototype

```
void FRemoteControlUIModule::UnregisterExposedEntityWidgetFactory(const TSharedRef<IRCPanelExposedEntityWidgetFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0896.md#sym-895332)

<a id="sym-895420"></a>

## FRemoteControlUIModule::RegisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 71 · prototype

```
void FRemoteControlUIModule::RegisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType,const FOnGenerateRCWidget & OnGenerateRCWidgetDelegate)
```

[Разбор связанной реализации](symbols-0896.md#sym-895362)

<a id="sym-895421"></a>

## FRemoteControlUIModule::UnregisterWidgetFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 72 · prototype

```
void FRemoteControlUIModule::UnregisterWidgetFactoryForType(UScriptStruct * RemoteControlEntityType)
```

[Разбор связанной реализации](symbols-0896.md#sym-895363)

<a id="sym-895422"></a>

## FRemoteControlUIModule::HighlightPropertyInDetailsPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 73 · prototype

```
void FRemoteControlUIModule::HighlightPropertyInDetailsPanel(const FPropertyPath & Path) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895364)

<a id="sym-895423"></a>

## FRemoteControlUIModule::SelectObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 74 · prototype

```
void FRemoteControlUIModule::SelectObjects(const TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895365)

<a id="sym-895424"></a>

## FRemoteControlUIModule::CreateCustomControllerWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 75 · prototype

```
TSharedPtr<SWidget> FRemoteControlUIModule::CreateCustomControllerWidget(URCVirtualPropertyBase * InController,TSharedPtr<IPropertyHandle> InOriginalPropertyHandle) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895366)

<a id="sym-895425"></a>

## FRemoteControlUIModule::RegisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 76 · prototype

```
void FRemoteControlUIModule::RegisterPropertyResolver(FName InResolverId,const FRCPropertyResolver & InResolver)
```

[Разбор связанной реализации](symbols-0896.md#sym-895367)

<a id="sym-895426"></a>

## FRemoteControlUIModule::UnregisterPropertyResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 77 · prototype

```
void FRemoteControlUIModule::UnregisterPropertyResolver(FName InResolverId)
```

[Разбор связанной реализации](symbols-0896.md#sym-895368)

<a id="sym-895427"></a>

## FRemoteControlUIModule::SelectSource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 80 · prototype

```
void FRemoteControlUIModule::SelectSource(TSharedPtr<FRemoteControlEntity> InEntity)
```

[Разбор связанной реализации](symbols-0896.md#sym-895372)

<a id="sym-895428"></a>

## FRemoteControlUIModule::CreateRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 87 · prototype

```
TSharedRef<SRemoteControlPanel> FRemoteControlUIModule::CreateRemoteControlPanel(URemoteControlPreset * Preset,const TSharedPtr<IToolkitHost> & ToolkitHost=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0896.md#sym-895308)

Комментарий исходника

```
Create a remote control panel to display a given preset.
@param The preset to display.
@return The remote control widget.
```

<a id="sym-895429"></a>

## FRemoteControlUIModule::UnregisterRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 89 · prototype

```
void FRemoteControlUIModule::UnregisterRemoteControlPanel(SRemoteControlPanel * Panel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895388)

<a id="sym-895430"></a>

## FRemoteControlUIModule::GetEntityMetadataCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 94 · function

```
const TMap<FName,FOnCustomizeMetadataEntry> & FRemoteControlUIModule::GetEntityMetadataCustomizations() const
```

Границы Ctags · строки 94–97

```
96 Возвращает ExternalEntityMetadataCustomizations
```

<a id="sym-895431"></a>

## FRemoteControlUIModule::GetSignatureCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 99 · function

```
TConstArrayView<TSharedRef<IRCSignatureCustomization>> FRemoteControlUIModule::GetSignatureCustomizations() const
```

AST · строки 99–102

```
101 Возвращает SignatureCustomizations
```

<a id="sym-895432"></a>

## FRemoteControlUIModule::GetExposedEntitiesPanelExtenders

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 104 · function

```
TConstArrayView<TSharedRef<IRCExposedEntitiesPanelExtender>> FRemoteControlUIModule::GetExposedEntitiesPanelExtenders() const
```

AST · строки 104–107

```
106 Возвращает ExposedEntitiesPanelExtenders
```

<a id="sym-895433"></a>

## FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 110 · prototype

```
const TSharedRef<IRCPanelExposedEntitiesListSettingsForProtocol> * FRemoteControlUIModule::GetExposedEntitiesListSettingsForProtocol(const FName & ProtocolName) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895389)

Комментарий исходника

```
Returns the exposed entity list settings for a protocol, or nullptr if no entities list settings could be found
```

<a id="sym-895434"></a>

## FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 113 · prototype

```
const TSharedRef<IRCPanelExposedEntitiesGroupWidgetFactory> * FRemoteControlUIModule::GetExposedEntitiesGroupWidgetFactory(const FName & ForColumnName,const FName & InActiveProtocol) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895391)

Комментарий исходника

```
Returns the exposed entities group widget factory, or nullptr if no widget factory is registered for the specified protocol and column name.
```

<a id="sym-895435"></a>

## FRemoteControlUIModule::GetExposedEntityWidgetFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 116 · prototype

```
const TSharedRef<IRCPanelExposedEntityWidgetFactory> * FRemoteControlUIModule::GetExposedEntityWidgetFactory(const FName & ForColumnName,const FName & InActiveProtocol) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895393)

Комментарий исходника

```
Returns the exposed entity widget factory, or nullptr if no widget factory is registered for the specified protocol and column name.
```

<a id="sym-895436"></a>

## FRemoteControlUIModule::GenerateEntityWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 121 · prototype

```
TSharedPtr<SRCPanelTreeNode> FRemoteControlUIModule::GenerateEntityWidget(const FGenerateWidgetArgs & Args)
```

[Разбор связанной реализации](symbols-0896.md#sym-895387)

<a id="sym-895437"></a>

## FRemoteControlUIModule::BindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 136 · prototype

```
void FRemoteControlUIModule::BindRemoteControlCommands()
```

[Разбор связанной реализации](symbols-0896.md#sym-895333)

Комментарий исходника

```
~ Remote Control Commands
```

<a id="sym-895438"></a>

## FRemoteControlUIModule::UnbindRemoteControlCommands

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 137 · prototype

```
void FRemoteControlUIModule::UnbindRemoteControlCommands()
```

[Разбор связанной реализации](symbols-0896.md#sym-895334)

<a id="sym-895439"></a>

## FRemoteControlUIModule::RegisterContextMenuExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 140 · prototype

```
void FRemoteControlUIModule::RegisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0896.md#sym-895310)

Комментарий исходника

```
~ Context menu extenders
```

<a id="sym-895440"></a>

## FRemoteControlUIModule::UnregisterContextMenuExtender

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 141 · prototype

```
void FRemoteControlUIModule::UnregisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0896.md#sym-895311)

<a id="sym-895441"></a>

## FRemoteControlUIModule::RegisterDetailRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 144 · prototype

```
void FRemoteControlUIModule::RegisterDetailRowExtension()
```

[Разбор связанной реализации](symbols-0896.md#sym-895313)

Комментарий исходника

```
~ Detail row extensions
```

<a id="sym-895442"></a>

## FRemoteControlUIModule::UnregisterDetailRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 145 · prototype

```
void FRemoteControlUIModule::UnregisterDetailRowExtension()
```

[Разбор связанной реализации](symbols-0896.md#sym-895314)

<a id="sym-895443"></a>

## FRemoteControlUIModule::RegisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 148 · prototype

```
void FRemoteControlUIModule::RegisterEvents()
```

[Разбор связанной реализации](symbols-0896.md#sym-895315)

Комментарий исходника

```
~ Common Events
```

<a id="sym-895444"></a>

## FRemoteControlUIModule::UnregisterEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 149 · prototype

```
void FRemoteControlUIModule::UnregisterEvents()
```

[Разбор связанной реализации](symbols-0896.md#sym-895316)

<a id="sym-895445"></a>

## FRemoteControlUIModule::GetDetailsView

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 152 · prototype

```
TSharedPtr<IDetailsView> FRemoteControlUIModule::GetDetailsView(bool bInResolveIfInvalid=true,TConstArrayView<FName> InDetailsTabIdentifierOverrides={}) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895317)

Комментарий исходника

```
Retrieves the saved details view. If invalid, optionally resolve by finding a new details panel to store in DetailsPanelWeak and return that
```

<a id="sym-895446"></a>

## FRemoteControlUIModule::ExtendPropertyRowContextMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 155 · prototype

```
void FRemoteControlUIModule::ExtendPropertyRowContextMenu() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895318)

Комментарий исходника

```
Extend context row menu
```

<a id="sym-895447"></a>

## FRemoteControlUIModule::FillRemoteControlRowContextSection

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 158 · prototype

```
void FRemoteControlUIModule::FillRemoteControlRowContextSection(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895319)

Комментарий исходника

```
Fills the RemoteControl details view row context menu
```

<a id="sym-895448"></a>

## FRemoteControlUIModule::GetSubPropertySubMenu

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 161 · prototype

```
void FRemoteControlUIModule::GetSubPropertySubMenu(UToolMenu * InToolMenu,FRCExposesPropertyArgs InExposesPropertyArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895320)

Комментарий исходника

```
Create the SubProperty expose/unexpose sub menu for the details view row context menu
```

<a id="sym-895449"></a>

## FRemoteControlUIModule::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 164 · prototype

```
void FRemoteControlUIModule::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

[Разбор связанной реализации](symbols-0896.md#sym-895335)

Комментарий исходника

```
Handle creating the row extensions.
```

<a id="sym-895450"></a>

## FRemoteControlUIModule::GetPanelForObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 170 · prototype

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895336)

Комментарий исходника

```
Returns the Panel widget associated with an property by, in the case of embedded presets, examining the
world that the property's owning object belongs to. In the case of assets, just returns the Panel ref in this module.
```

<a id="sym-895451"></a>

## FRemoteControlUIModule::GetPanelForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 171 · prototype

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForProperty(const FRCExposesPropertyArgs & InPropertyArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895337)

<a id="sym-895452"></a>

## FRemoteControlUIModule::GetPanelForPropertyChangeEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 172 · prototype

```
TSharedPtr<SRemoteControlPanel> FRemoteControlUIModule::GetPanelForPropertyChangeEvent(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895338)

<a id="sym-895453"></a>

## FRemoteControlUIModule::OnGetPropertyActionIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 175 · prototype

```
FSlateIcon FRemoteControlUIModule::OnGetPropertyActionIcon(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895339)

Комментарий исходника

```
Handle getting the icon displayed in the row extension.
```

<a id="sym-895454"></a>

## FRemoteControlUIModule::CanExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 178 · prototype

```
bool FRemoteControlUIModule::CanExecutePropertyAction(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895340)

Комментарий исходника

```
Handle getting the expose button visibility.
```

<a id="sym-895455"></a>

## FRemoteControlUIModule::GetPropertyExposedCheckState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 181 · prototype

```
ECheckBoxState FRemoteControlUIModule::GetPropertyExposedCheckState(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895341)

Комментарий исходника

```
Is the property currently exposed?
```

<a id="sym-895456"></a>

## FRemoteControlUIModule::ExecutePropertyAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 184 · prototype

```
void FRemoteControlUIModule::ExecutePropertyAction(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895342)

Комментарий исходника

```
Handle clicking the expose button.
```

<a id="sym-895457"></a>

## FRemoteControlUIModule::OnToggleExposeSubProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 187 · prototype

```
void FRemoteControlUIModule::OnToggleExposeSubProperty(const FRCExposesPropertyArgs InArgs,const FString InDesiredName=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895343)

Комментарий исходника

```
Handle clicking the expose SubProperty button.
```

<a id="sym-895458"></a>

## FRemoteControlUIModule::OnToggleExposePropertyWithChild

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 189 · prototype

```
void FRemoteControlUIModule::OnToggleExposePropertyWithChild(const FRCExposesPropertyArgs InArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895344)

<a id="sym-895459"></a>

## FRemoteControlUIModule::OnExposeAll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 201 · prototype

```
void FRemoteControlUIModule::OnExposeAll(const TArray<FRCExposesAllPropertiesArgs> InExposeAllArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895345)

Комментарий исходника

```
Handle clicking the expose all in the SubProperty menu
```

<a id="sym-895460"></a>

## FRemoteControlUIModule::OnUnexposeAll

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 204 · prototype

```
void FRemoteControlUIModule::OnUnexposeAll(const TArray<FRCExposesAllPropertiesArgs> InExposeAllArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895346)

Комментарий исходника

```
Handle clicking the expose all in the SubProperty menu
```

<a id="sym-895461"></a>

## FRemoteControlUIModule::GetPropertyExposeStatus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 207 · prototype

```
EPropertyExposeStatus FRemoteControlUIModule::GetPropertyExposeStatus(const FRCExposesPropertyArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895347)

Комментарий исходника

```
Returns whether a property is exposed, unexposed or unexposable.
```

<a id="sym-895462"></a>

## FRemoteControlUIModule::OnGetOverrideMaterialsIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 210 · prototype

```
FSlateIcon FRemoteControlUIModule::OnGetOverrideMaterialsIcon(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895348)

Комментарий исходника

```
Handle getting the icon displayed in the row extension.
```

<a id="sym-895463"></a>

## FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 213 · prototype

```
bool FRemoteControlUIModule::IsStaticOrSkeletalMaterialProperty(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895349)

Комментарий исходника

```
Handle getting the override materials button visibility.
```

<a id="sym-895464"></a>

## FRemoteControlUIModule::AddGetPathOption

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 216 · prototype

```
void FRemoteControlUIModule::AddGetPathOption(class FMenuBuilder & MenuBuilder,AActor * SelectedActor)
```

[Разбор связанной реализации](symbols-0896.md#sym-895350)

Комментарий исходника

```
Handle adding an option to get the object path in the actors' context menu.
```

<a id="sym-895465"></a>

## FRemoteControlUIModule::ExtendLevelViewportContextMenuForRemoteControl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 219 · prototype

```
TSharedRef<FExtender> FRemoteControlUIModule::ExtendLevelViewportContextMenuForRemoteControl(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0896.md#sym-895352)

Комментарий исходника

```
Handle adding the menu extender for the actors.
```

<a id="sym-895466"></a>

## FRemoteControlUIModule::ShouldDisplayExposeIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 222 · prototype

```
bool FRemoteControlUIModule::ShouldDisplayExposeIcon(const FRCExposesPropertyArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895353)

Комментарий исходника

```
Returns whether a given extension args should have an exposed icon.
```

<a id="sym-895467"></a>

## FRemoteControlUIModule::ShouldSkipOwnPanelProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 225 · prototype

```
bool FRemoteControlUIModule::ShouldSkipOwnPanelProperty(const FRCExposesPropertyArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895354)

Комментарий исходника

```
Return true if the extension args from remote control panel
```

<a id="sym-895468"></a>

## FRemoteControlUIModule::IsAllowedOwnerObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 227 · prototype

```
bool FRemoteControlUIModule::IsAllowedOwnerObjects(TArray<UObject * > InOuterObjects) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895356)

<a id="sym-895469"></a>

## FRemoteControlUIModule::RegisterStructCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 230 · prototype

```
void FRemoteControlUIModule::RegisterStructCustomizations()
```

[Разбор связанной реализации](symbols-0896.md#sym-895357)

Комментарий исходника

```
~ Handle struct details customizations for common RC types.
```

<a id="sym-895470"></a>

## FRemoteControlUIModule::UnregisterStructCustomizations

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 231 · prototype

```
void FRemoteControlUIModule::UnregisterStructCustomizations()
```

[Разбор связанной реализации](symbols-0896.md#sym-895358)

<a id="sym-895471"></a>

## FRemoteControlUIModule::RegisterSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 234 · prototype

```
void FRemoteControlUIModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0896.md#sym-895359)

Комментарий исходника

```
~ Handle registering settings and reacting to setting changes.
```

<a id="sym-895472"></a>

## FRemoteControlUIModule::UnregisterSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 235 · prototype

```
void FRemoteControlUIModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0896.md#sym-895360)

<a id="sym-895473"></a>

## FRemoteControlUIModule::OnSettingsModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 236 · prototype

```
void FRemoteControlUIModule::OnSettingsModified(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0896.md#sym-895361)

<a id="sym-895474"></a>

## FRemoteControlUIModule::RegisterWidgetFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 238 · prototype

```
void FRemoteControlUIModule::RegisterWidgetFactories()
```

[Разбор связанной реализации](symbols-0896.md#sym-895374)

<a id="sym-895475"></a>

## FRemoteControlUIModule::GetPropertyActionTooltip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 241 · prototype

```
FText FRemoteControlUIModule::GetPropertyActionTooltip(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895375)

Комментарий исходника

```
Returns expose button tooltip based on exposed state
```

<a id="sym-895476"></a>

## FRemoteControlUIModule::GetPropertyActionText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 244 · prototype

```
FText FRemoteControlUIModule::GetPropertyActionText(const FRCExposesPropertyArgs InArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895376)

Комментарий исходника

```
Returns expose button text based on exposed state
```

<a id="sym-895477"></a>

## FRemoteControlUIModule::TryOverridingMaterials

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 247 · prototype

```
void FRemoteControlUIModule::TryOverridingMaterials(const FRCExposesPropertyArgs InArgs)
```

[Разбор связанной реализации](symbols-0896.md#sym-895377)

Комментарий исходника

```
Attempts to replace the static or skeletal materials with their corressponding overrides.
```

<a id="sym-895478"></a>

## FRemoteControlUIModule::GetSelectedMeshComponentToBeModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 250 · prototype

```
UMeshComponent * FRemoteControlUIModule::GetSelectedMeshComponentToBeModified(UObject * InOwnerObject,UMaterialInterface * InOriginalMaterial)
```

[Разбор связанной реализации](symbols-0896.md#sym-895378)

Комментарий исходника

```
Return Selected Mesh Component by given OwnerObject and MaterialInterface
```

<a id="sym-895479"></a>

## FRemoteControlUIModule::RefreshPanels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 253 · prototype

```
void FRemoteControlUIModule::RefreshPanels()
```

[Разбор связанной реализации](symbols-0896.md#sym-895380)

Комментарий исходника

```
Attempts to refresh the details panel.
```

<a id="sym-895480"></a>

## FRemoteControlUIModule::ShouldCreateSubMenuForChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 256 · prototype

```
bool FRemoteControlUIModule::ShouldCreateSubMenuForChildProperties(const TSharedPtr<SRemoteControlPanel> & InPanel,const FRCExposesPropertyArgs InPropertyArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895381)

Комментарий исходника

```
Check if a sub menu should be created when ctrl+click on the eyeball icon in the details view
```

<a id="sym-895481"></a>

## FRemoteControlUIModule::HasChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 259 · prototype

```
bool FRemoteControlUIModule::HasChildProperties(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895382)

Комментарий исходника

```
Check if the property has child properties that can be exposed
```

<a id="sym-895482"></a>

## FRemoteControlUIModule::CreateSubMenuForChildProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 262 · prototype

```
void FRemoteControlUIModule::CreateSubMenuForChildProperties(const FRCExposesPropertyArgs InPropertyArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895383)

Комментарий исходника

```
Create a sub menu for each sub property
```

<a id="sym-895483"></a>

## FRemoteControlUIModule::HasChildPropertiesExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 265 · prototype

```
bool FRemoteControlUIModule::HasChildPropertiesExposed(const FRCExposesPropertyArgs & InPropertyArgs) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895384)

Комментарий исходника

```
Check if any sub-property is exposed
```

<a id="sym-895484"></a>

## FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 267 · prototype

```
void FRemoteControlUIModule::GetAllExposableSubPropertyFromStruct(const FRCExposesPropertyArgs InPropertyArgs,TArray<FRCExposesAllPropertiesArgs> & OutAllProperty) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895385)

<a id="sym-895485"></a>

## FRemoteControlUIModule::RegisterDefaultPropertyResolvers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 269 · prototype

```
void FRemoteControlUIModule::RegisterDefaultPropertyResolvers()
```

[Разбор связанной реализации](symbols-0896.md#sym-895369)

<a id="sym-895486"></a>

## FRemoteControlUIModule::ResolveDisplayClusterConfigurationDataProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 271 · prototype

```
bool FRemoteControlUIModule::ResolveDisplayClusterConfigurationDataProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects,TSharedPtr<FPropertyPath> & OutPropertyPath)
```

[Разбор связанной реализации](symbols-0896.md#sym-895370)

<a id="sym-895487"></a>

## FRemoteControlUIModule::ResolveProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/RemoteControlUIModule.h, строка 273 · prototype

```
TSharedPtr<FPropertyPath> FRemoteControlUIModule::ResolveProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects)
```

[Разбор связанной реализации](symbols-0896.md#sym-895371)

<a id="sym-895488"></a>

## FRCPanelStyle::FRCPanelStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.cpp, строка 5 · function

```
FRCPanelStyle::FRCPanelStyle()
```

AST · строки 5–14

```
6 Инициализирует — : HeaderRowPadding(4.f, 2.f) , HeaderTextStyle(FTextBlockStyle::GetDefault()) , IconSize(FVector2D(20.f)) , PanelPadding(0.f) , PanelTextStyle(FTextBlockStyle::GetDefault()) , SectionHeaderTextStyle(FTextBlockStyle::GetDefault()) , SplitterHandleSize(4.f)
13 Пустое тело функции.
```

<a id="sym-895489"></a>

## FRCPanelStyle::GetDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.cpp, строка 18 · function

```
const FRCPanelStyle & FRCPanelStyle::GetDefault()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FRCPanelStyle Default;
21 Возвращает Default
```

<a id="sym-895490"></a>

## FRCPanelStyle::GetResources

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.cpp, строка 24 · function

```
void FRCPanelStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 24–36

```
26 Вызывает HeaderRowStyle.GetResources(OutBrushes)
27 Вызывает FlatButtonStyle.GetResources(OutBrushes)
28 Вызывает TableRowStyle.GetResources(OutBrushes)
29 Вызывает TableViewStyle.GetResources(OutBrushes)
30 Вызывает SwitchButtonStyle.GetResources(OutBrushes)
31 Вызывает ToggleButtonStyle.GetResources(OutBrushes)
32 Вызывает OutBrushes.Add(&ContentAreaBrush)
33 Вызывает OutBrushes.Add(&ContentAreaBrushDark)
34 Вызывает OutBrushes.Add(&ContentAreaBrushLight)
35 Вызывает OutBrushes.Add(&SectionHeaderBrush)
```

<a id="sym-895491"></a>

## FRCPanelStyle::FRCPanelStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 23 · prototype

```
FRCPanelStyle::FRCPanelStyle()
```

[Разбор связанной реализации](symbols-0896.md#sym-895488)

<a id="sym-895492"></a>

## FRCPanelStyle::~FRCPanelStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 25 · function

```
FRCPanelStyle::~FRCPanelStyle()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-895493"></a>

## FRCPanelStyle::GetResources

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 28 · prototype

```
void FRCPanelStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895490)

Комментарий исходника

```
~ Begin : FSlateWidgetStyle
```

<a id="sym-895494"></a>

## FRCPanelStyle::GetTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 31 · function

```
const FName FRCPanelStyle::GetTypeName() const
```

AST · строки 31–31

```
31 Возвращает TypeName
```

<a id="sym-895495"></a>

## FRCPanelStyle::GetDefault

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 33 · prototype

```
const FRCPanelStyle & FRCPanelStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0896.md#sym-895489)

<a id="sym-895496"></a>

## FRCPanelStyle::SetContentAreaBrush

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 39 · function

```
FRCPanelStyle & FRCPanelStyle::SetContentAreaBrush(const FSlateBrush & InContentAreaBrush)
```

Границы Ctags · строки 39–39

```
39 Записывает в ContentAreaBrush значение InContentAreaBrush
39 Возвращает *this
```

<a id="sym-895497"></a>

## FRCPanelStyle::SetContentAreaBrushDark

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 44 · function

```
FRCPanelStyle & FRCPanelStyle::SetContentAreaBrushDark(const FSlateBrush & InContentAreaBrushDark)
```

Границы Ctags · строки 44–44

```
44 Записывает в ContentAreaBrushDark значение InContentAreaBrushDark
44 Возвращает *this
```

<a id="sym-895498"></a>

## FRCPanelStyle::SetContentAreaBrushLight

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 49 · function

```
FRCPanelStyle & FRCPanelStyle::SetContentAreaBrushLight(const FSlateBrush & InContentAreaBrushLight)
```

Границы Ctags · строки 49–49

```
49 Записывает в ContentAreaBrushLight значение InContentAreaBrushLight
49 Возвращает *this
```

<a id="sym-895499"></a>

## FRCPanelStyle::SetFlatButtonStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 54 · function

```
FRCPanelStyle & FRCPanelStyle::SetFlatButtonStyle(const FButtonStyle & InFlatButtonStyle)
```

Границы Ctags · строки 54–54

```
54 Записывает в FlatButtonStyle значение InFlatButtonStyle
54 Возвращает *this
```

<a id="sym-895500"></a>

## FRCPanelStyle::SetHeaderRowPadding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 59 · function

```
FRCPanelStyle & FRCPanelStyle::SetHeaderRowPadding(const FMargin & InHeaderRowPadding)
```

Границы Ctags · строки 59–59

```
59 Записывает в HeaderRowPadding значение InHeaderRowPadding
59 Возвращает *this
```

<a id="sym-895501"></a>

## FRCPanelStyle::SetHeaderRowStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 64 · function

```
FRCPanelStyle & FRCPanelStyle::SetHeaderRowStyle(const FHeaderRowStyle & InHeaderRowStyle)
```

Границы Ctags · строки 64–64

```
64 Записывает в HeaderRowStyle значение InHeaderRowStyle
64 Возвращает *this
```

<a id="sym-895502"></a>

## FRCPanelStyle::SetHeaderTextStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 69 · function

```
FRCPanelStyle & FRCPanelStyle::SetHeaderTextStyle(const FTextBlockStyle & InHeaderTextStyle)
```

Границы Ctags · строки 69–69

```
69 Записывает в HeaderTextStyle значение InHeaderTextStyle
69 Возвращает *this
```

<a id="sym-895503"></a>

## FRCPanelStyle::SetIconSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 74 · function

```
FRCPanelStyle & FRCPanelStyle::SetIconSize(const FVector2D & InIconSize)
```

Границы Ctags · строки 74–74

```
74 Записывает в IconSize значение InIconSize
74 Возвращает *this
```

<a id="sym-895504"></a>

## FRCPanelStyle::SetPanelPadding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 79 · function

```
FRCPanelStyle & FRCPanelStyle::SetPanelPadding(const FMargin & InPanelPadding)
```

Границы Ctags · строки 79–79

```
79 Записывает в PanelPadding значение InPanelPadding
79 Возвращает *this
```

<a id="sym-895505"></a>

## FRCPanelStyle::SetPanelTextStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 84 · function

```
FRCPanelStyle & FRCPanelStyle::SetPanelTextStyle(const FTextBlockStyle & InPanelTextStyle)
```

Границы Ctags · строки 84–84

```
84 Записывает в PanelTextStyle значение InPanelTextStyle
84 Возвращает *this
```

<a id="sym-895506"></a>

## FRCPanelStyle::SetSectionHeaderTextStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 89 · function

```
FRCPanelStyle & FRCPanelStyle::SetSectionHeaderTextStyle(const FTextBlockStyle & InSectionHeaderTextStyle)
```

Границы Ctags · строки 89–89

```
89 Записывает в SectionHeaderTextStyle значение InSectionHeaderTextStyle
89 Возвращает *this
```

<a id="sym-895507"></a>

## FRCPanelStyle::SetSectionHeaderBrush

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 94 · function

```
FRCPanelStyle & FRCPanelStyle::SetSectionHeaderBrush(const FSlateBrush & InSectionHeaderBrush)
```

Границы Ctags · строки 94–94

```
94 Записывает в SectionHeaderBrush значение InSectionHeaderBrush
94 Возвращает *this
```

<a id="sym-895508"></a>

## FRCPanelStyle::SetTableRowStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 99 · function

```
FRCPanelStyle & FRCPanelStyle::SetTableRowStyle(const FTableRowStyle & InTableRowStyle)
```

Границы Ctags · строки 99–99

```
99 Записывает в TableRowStyle значение InTableRowStyle
99 Возвращает *this
```

<a id="sym-895509"></a>

## FRCPanelStyle::SetTableViewStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 104 · function

```
FRCPanelStyle & FRCPanelStyle::SetTableViewStyle(const FTableViewStyle & InTableViewStyle)
```

Границы Ctags · строки 104–104

```
104 Записывает в TableViewStyle значение InTableViewStyle
104 Возвращает *this
```

<a id="sym-895510"></a>

## FRCPanelStyle::SetSwitchButtonStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 109 · function

```
FRCPanelStyle & FRCPanelStyle::SetSwitchButtonStyle(const FCheckBoxStyle & InSwitchButtonStyle)
```

Границы Ctags · строки 109–109

```
109 Записывает в SwitchButtonStyle значение InSwitchButtonStyle
109 Возвращает *this
```

<a id="sym-895511"></a>

## FRCPanelStyle::SetToggleButtonStyle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 114 · function

```
FRCPanelStyle & FRCPanelStyle::SetToggleButtonStyle(const FCheckBoxStyle & InToggleButtonStyle)
```

Границы Ctags · строки 114–114

```
114 Записывает в ToggleButtonStyle значение InToggleButtonStyle
114 Возвращает *this
```

<a id="sym-895512"></a>

## FRCPanelStyle::SetSplitterHandleSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/Styling/RemoteControlStyles.h, строка 119 · function

```
FRCPanelStyle & FRCPanelStyle::SetSplitterHandleSize(const float InSplitterHandleSize)
```

Границы Ctags · строки 119–119

```
119 Записывает в SplitterHandleSize значение InSplitterHandleSize
119 Возвращает *this
```

<a id="sym-895513"></a>

## UE::RCActionPanelBindList::SBindActionRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 33 · function

```
void UE::RCActionPanelBindList::SBindActionRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TSharedRef<FRCActionBindModel> InActionItem)
```

AST · строки 33–37

```
35 Записывает в ActionItem значение InActionItem
36 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-895514"></a>

## UE::RCActionPanelBindList::SBindActionRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 39 · function

```
TSharedRef<SWidget> UE::RCActionPanelBindList::SBindActionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 39–73

```
41 Если (!ensure(ActionItem.IsValid()))
43   Возвращает SNullWidget::NullWidget
46 Если (ColumnName == UE::RCActionPanelBindList::Columns::VariableColor)
48   Возвращает ActionItem->GetTypeColorTagWidget()
50 Иначе
50   Если (ColumnName == UE::RCActionPanelBindList::Columns::Description)
52     Возвращает ActionItem->GetNameWidget()
54   Иначе
54     Если (ColumnName == UE::RCActionPanelBindList::Columns::Controller)
56       Если (URCPropertyBindAction* BindAction = Cast< URCPropertyBindAction>(ActionItem->GetAction()))
58         Если (ensure(BindAction->Controller))
60           Объявляет — const FText ControllerName = FText::FromName(BindAction->Controller->DisplayName);
62           Возвращает SNew(SBox) .Padding(FMargin(6.f)) [ SNew(STextBlock).Text(ControllerName) ]
72 Возвращает SNullWidget::NullWidget
```

<a id="sym-895515"></a>

## FRCActionBindModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 80 · function

```
TSharedPtr<SHeaderRow> FRCActionBindModel::GetHeaderRow()
```

AST · строки 80–101

```
82 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
84 Возвращает SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(UE::RCActionPanelBindList::Columns::VariableColor) .DefaultLabel(FText()) .FixedWidth(5.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelBindList::Columns::Description) .DefaultLabel(LOCTEXT("DescriptionColumnHeader", "Description")) .FillWidth(0.4f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelBindList::Columns::Controller) .DefaultLabel(LOCTEXT("ControllerColumnHeader", "Controller")) .FillWidth(0.4f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding)
```

<a id="sym-895516"></a>

## FRCActionBindModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 103 · function

```
TSharedPtr<FRCActionBindModel> FRCActionBindModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 103–111

```
105 Если (URCPropertyBindAction* PropertyBindAction = Cast<URCPropertyBindAction>(InAction))
107   Возвращает MakeShared<FRCPropertyActionBindModel>(PropertyBindAction, InBehaviourItem, InRemoteControlPanel)
110 Возвращает nullptr
```

<a id="sym-895517"></a>

## FRCActionBindModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 113 · function

```
TSharedRef<ITableRow> FRCActionBindModel::OnGenerateWidgetForList(TSharedPtr<FRCActionBindModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 113–120

```
115 Операция — typedef UE::RCActionPanelBindList::SBindActionRow ActionRowType;
117 Возвращает SNew(ActionRowType, OwnerTable, InItem.ToSharedRef()) .Style(&RCPanelStyle->TableRowStyle) .Padding(FMargin(3.f))
```

<a id="sym-895518"></a>

## FRCPropertyActionBindModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.cpp, строка 122 · function

```
FLinearColor FRCPropertyActionBindModel::GetActionTypeColor() const
```

AST · строки 122–136

```
124 Если (const URCPropertyBindAction* PropertyAction = Cast< URCPropertyBindAction>(ActionWeakPtr.Get()))
126   Если (TSharedPtr<FRemoteControlProperty> RemoteControlProperty = PropertyAction->GetRemoteControlProperty())
128     Если (RemoteControlProperty->IsBound())
130       Возвращает UE::RCUIHelpers::GetFieldClassTypeColor(RemoteControlProperty->GetProperty())
135 Возвращает FLinearColor::White
```

<a id="sym-895519"></a>

## FRCActionBindModel::FRCActionBindModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 20 · function

```
FRCActionBindModel::FRCActionBindModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 20–23

```
21 Инициализирует — : FRCActionModel(InAction, InBehaviourItem, InRemoteControlPanel)
22 Пустое тело функции.
```

<a id="sym-895520"></a>

## FRCActionBindModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 26 · prototype

```
TSharedRef<ITableRow> FRCActionBindModel::OnGenerateWidgetForList(TSharedPtr<FRCActionBindModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895517)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-895521"></a>

## FRCActionBindModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 29 · prototype

```
TSharedPtr<SHeaderRow> FRCActionBindModel::GetHeaderRow()
```

[Разбор связанной реализации](symbols-0896.md#sym-895515)

Комментарий исходника

```
Get the Header Row appropriate for this particular Action model
```

<a id="sym-895522"></a>

## FRCActionBindModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 32 · prototype

```
TSharedPtr<FRCActionBindModel> FRCActionBindModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895516)

Комментарий исходника

```
Chooses the appropriate Action model for the current class and field type
```

<a id="sym-895523"></a>

## FRCPropertyActionBindModel::FRCPropertyActionBindModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 43 · function

```
FRCPropertyActionBindModel::FRCPropertyActionBindModel(URCPropertyBindAction * InPropertyAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 43–46

```
44 Инициализирует — : FRCActionBindModel(InPropertyAction, InBehaviourItem, InRemoteControlPanel)
45 Пустое тело функции.
```

<a id="sym-895524"></a>

## FRCPropertyActionBindModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 49 · prototype

```
FLinearColor FRCPropertyActionBindModel::GetActionTypeColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895518)

Комментарий исходника

```
Color code for this Action
```

<a id="sym-895525"></a>

## FRCPropertyIdActionBindModel::FRCPropertyIdActionBindModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 60 · function

```
FRCPropertyIdActionBindModel::FRCPropertyIdActionBindModel(URCPropertyIdAction * InPropertyIdAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 60–64

```
61 Инициализирует — : FRCActionBindModel(InPropertyIdAction, InBehaviourItem, InRemoteControlPanel) , FRCPropertyIdActionType(InPropertyIdAction)
63 Пустое тело функции.
```

<a id="sym-895526"></a>

## FRCPropertyIdActionBindModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 66 · function

```
FLinearColor FRCPropertyIdActionBindModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyIdTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GetPropertyIdTypeColor()
```

<a id="sym-895527"></a>

## FRCPropertyIdActionBindModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 71 · function

```
TSharedRef<SWidget> FRCPropertyIdActionBindModel::GetNameWidget() const
```

Возвращает результат GetPropertyIdNameWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GetPropertyIdNameWidget()
```

<a id="sym-895528"></a>

## FRCPropertyIdActionBindModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Bind/RCActionBindModel.h, строка 76 · function

```
TSharedRef<SWidget> FRCPropertyIdActionBindModel::GetWidget() const
```

Возвращает результат GetPropertyIdValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetPropertyIdValueWidget()
```

<a id="sym-895529"></a>

## UE::RCActionPanelConditionalList::SActionItemListRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 44 · function

```
void UE::RCActionPanelConditionalList::SActionItemListRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TSharedRef<FRCActionConditionalModel> InActionItem)
```

AST · строки 44–48

```
46 Записывает в ActionItem значение InActionItem
47 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-895530"></a>

## UE::RCActionPanelConditionalList::SActionItemListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::RCActionPanelConditionalList::SActionItemListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 50–75

```
52 Если (!ensure(ActionItem.IsValid()))
53   Возвращает SNullWidget::NullWidget
55 Если (ColumnName == UE::RCActionPanelConditionalList::Columns::TypeColorTag)
57   Возвращает ActionItem->GetTypeColorTagWidget()
59 Иначе
59   Если (ColumnName == UE::RCActionPanelConditionalList::Columns::Condition)
61     Возвращает ActionItem->GetConditionWidget()
63   Иначе
63     Если (ColumnName == UE::RCActionPanelConditionalList::Columns::Description)
65       Возвращает ActionItem->GetNameWidget()
67     Иначе
67       Если (ColumnName == UE::RCActionPanelConditionalList::Columns::Value)
69         Возвращает ActionItem->GetWidget()
74 Возвращает SNullWidget::NullWidget
```

<a id="sym-895531"></a>

## FRCActionConditionalModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 82 · function

```
TSharedPtr<SHeaderRow> FRCActionConditionalModel::GetHeaderRow()
```

AST · строки 82–113

```
84 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
86 Возвращает SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(UE::RCActionPanelConditionalList::Columns::TypeColorTag) .DefaultLabel(FText()) .FixedWidth(5.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelConditionalList::Columns::DragDropHandle) .DefaultLabel(FText()) .FixedWidth(25.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelConditionalList::Columns::Condition) .DefaultLabel(LOCTEXT("RCActionConditionColumnHeader", "Condition")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelConditionalList::Columns::Description) .DefaultLabel(LOCTEXT("RCActionDescColumnHeader", "PropertyID")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelConditionalList::Columns::Value) .DefaultLabel(LOCTEXT("RCActionValueColumnHeader", "Value")) .FillWidth(0.6f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding)
```

<a id="sym-895532"></a>

## FRCActionConditionalModel::FRCActionConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 115 · function

```
FRCActionConditionalModel::FRCActionConditionalModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 115–119

```
116 Инициализирует — : FRCActionModel(InAction, InBehaviourItem, InRemoteControlPanel)
118 Вызывает SAssignNew(ConditionWidget, STextBlock)
```

<a id="sym-895533"></a>

## FRCActionConditionalModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 121 · function

```
TSharedPtr<FRCActionConditionalModel> FRCActionConditionalModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 121–137

```
123 Если (URCPropertyAction* PropertyAction = Cast<URCPropertyAction>(InAction))
125   Возвращает MakeShared<FRCPropertyActionConditionalModel>(PropertyAction, InBehaviourItem, InRemoteControlPanel)
127 Иначе
127   Если (URCFunctionAction* FunctionAction = Cast<URCFunctionAction>(InAction))
129     Возвращает MakeShared<FRCFunctionActionConditionalModel>(FunctionAction, InBehaviourItem, InRemoteControlPanel)
131   Иначе
131     Если (URCPropertyIdAction* PropertyIdAction = Cast<URCPropertyIdAction>(InAction))
133       Возвращает MakeShared<FRCPropertyIdActionConditionalModel>(PropertyIdAction, InBehaviourItem, InRemoteControlPanel)
136 Возвращает nullptr
```

<a id="sym-895534"></a>

## FRCActionConditionalModel::CreateConditionComparandText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 139 · function

```
FText FRCActionConditionalModel::CreateConditionComparandText(const URCBehaviourConditional * InBehaviour,const FRCBehaviourCondition * InCondition)
```

AST · строки 139–161

```
141 Если (!InBehaviour || !InCondition)
143   Возвращает FText::GetEmpty()
146 Объявляет — const FText ConditionText = InBehaviour->GetConditionTypeAsText(InCondition->ConditionType);
148 Если (InCondition->ConditionType == ERCBehaviourConditionType::Else)
150   Возвращает ConditionText
153 Если (!InCondition->Comparand)
155   Возвращает FText::GetEmpty()
158 Объявляет — const FText ComparandValueText = FText::FromString(InCondition->Comparand->GetDisplayValueAsString());
160 Возвращает FText::Format(INVTEXT("{0} {1}"), ConditionText, ComparandValueText)
```

<a id="sym-895535"></a>

## FRCActionConditionalModel::UpdateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 163 · function

```
void FRCActionConditionalModel::UpdateConditionWidget(const FText & InNewText) const
```

AST · строки 163–169

```
165 Если (ConditionWidget.IsValid())
167   Вызывает ConditionWidget->SetText(InNewText)
```

<a id="sym-895536"></a>

## FRCActionConditionalModel::GetConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 171 · function

```
TSharedRef<SWidget> FRCActionConditionalModel::GetConditionWidget()
```

AST · строки 171–190

```
173 Если (TSharedPtr<FRCBehaviourConditionalModel> BehaviourItem = StaticCastSharedPtr<FRCBehaviourConditionalModel>(BehaviourItemWeakPtr.Pin()))
175   Если (URCBehaviourConditional* Behaviour = Cast<URCBehaviourConditional>(BehaviourItem->GetBehaviour()))
177     Если (FRCBehaviourCondition* Condition = Behaviour->Conditions.Find(GetAction()))
179       Если (ensure(Condition->Comparand))
181         Возвращает SAssignNew(EditableVirtualPropertyWidget, SRCVirtualPropertyWidget, Condition->Comparand) .OnGenerateWidget(this, &FRCActionConditionalModel::OnGenerateConditionWidget) .OnExitingEditMode(this, &FRCActionConditionalModel::OnExitingEditingMode)
189 Возвращает SNullWidget::NullWidget
```

<a id="sym-895537"></a>

## FRCActionConditionalModel::OnGenerateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 192 · function

```
TSharedRef<SWidget> FRCActionConditionalModel::OnGenerateConditionWidget(URCVirtualPropertySelfContainer * InComparand)
```

AST · строки 192–220

```
194 Если (!ensure(InComparand))
196   Возвращает SNullWidget::NullWidget
199 Если (const TSharedPtr<FRCBehaviourConditionalModel> BehaviourItem = StaticCastSharedPtr<FRCBehaviourConditionalModel>(BehaviourItemWeakPtr.Pin()))
201   Если (URCBehaviourConditional* Behaviour = Cast<URCBehaviourConditional>(BehaviourItem->GetBehaviour()))
203     Если (const FRCBehaviourCondition* Condition = Behaviour->Conditions.Find(GetAction()))
205       Объявляет — const FText ConditionText = Behaviour->GetConditionTypeAsText(Condition->ConditionType);
207       Объявляет — FText ConditionComparandText = CreateConditionComparandText(Behaviour, Condition);
209       Вызывает UpdateConditionWidget(ConditionComparandText)
211       Если (ConditionWidget.IsValid())
213         Возвращает ConditionWidget.ToSharedRef()
219 Возвращает SNullWidget::NullWidget
```

<a id="sym-895538"></a>

## FRCActionConditionalModel::OnExitingEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 222 · function

```
void FRCActionConditionalModel::OnExitingEditingMode()
```

AST · строки 222–238

```
224 Если (const TSharedPtr<FRCBehaviourConditionalModel> BehaviourItem = StaticCastSharedPtr<FRCBehaviourConditionalModel>(BehaviourItemWeakPtr.Pin()))
226   Если (URCBehaviourConditional* Behaviour = Cast<URCBehaviourConditional>(BehaviourItem->GetBehaviour()))
228     Если (const FRCBehaviourCondition* Condition = Behaviour->Conditions.Find(GetAction()))
230       Объявляет — const FText ConditionText = Behaviour->GetConditionTypeAsText(Condition->ConditionType);
232       Объявляет — const FText ConditionComparandText = CreateConditionComparandText(Behaviour, Condition);
234       Вызывает UpdateSelectedConditionalActionModel(Condition, ConditionComparandText)
```

<a id="sym-895539"></a>

## FRCActionConditionalModel::UpdateSelectedConditionalActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 240 · function

```
void FRCActionConditionalModel::UpdateSelectedConditionalActionModel(const FRCBehaviourCondition * InConditionToCopy,const FText & InNewConditionText) const
```

AST · строки 240–280

```
242 Если (!InConditionToCopy || !InConditionToCopy->Comparand)
244   Завершает вызов без значения
248 Если (const TSharedPtr<SRemoteControlPanel> RCPanel = GetRemoteControlPanel())
250   Если (const TSharedPtr<SRCActionPanel> LogicPanel = RCPanel->GetLogicActionPanel())
252     Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>> SelectedLogicItems = LogicPanel->GetSelectedLogicItems();
255     Если (SelectedLogicItems.Contains(SharedThis(this)))
257       Перебор — for (const TSharedPtr<FRCLogicModeBase>& SelectedLogicItem : SelectedLogicItems)
259         Если (const TSharedPtr<FRCActionConditionalModel> SelectedConditionalActionModel = StaticCastSharedPtr<FRCActionConditionalModel>(SelectedLogicItem))
261           Если (const TSharedPtr<FRCBehaviourModel> SelectedBehaviourModel = SelectedConditionalActionModel->GetParentBehaviour())
263             Если (URCBehaviourConditional* SelectedBehaviour = Cast<URCBehaviourConditional>(SelectedBehaviourModel->GetBehaviour()))
265               Если (const FRCBehaviourCondition* SelectedCondition = SelectedBehaviour->Conditions.Find(SelectedConditionalActionModel->GetAction()))
267                 Если (SelectedCondition->Comparand)
269                   Вызывает SelectedCondition->Comparand->UpdateValueWithProperty(InConditionToCopy->Comparand)
270                   Вызывает SelectedConditionalActionModel->UpdateConditionWidget(InNewConditionText)
```

<a id="sym-895540"></a>

## FRCActionConditionalModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.cpp, строка 282 · function

```
TSharedRef<ITableRow> FRCActionConditionalModel::OnGenerateWidgetForList(TSharedPtr<FRCActionConditionalModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 282–289

```
284 Операция — typedef UE::RCActionPanelConditionalList::SActionItemListRow ActionRowType;
286 Возвращает SNew(ActionRowType, OwnerTable, InItem.ToSharedRef()) .Style(&RCPanelStyle->TableRowStyle) .Padding(FMargin(3.f))
```

<a id="sym-895541"></a>

## FRCActionConditionalModel::FRCActionConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 30 · prototype

```
FRCActionConditionalModel::FRCActionConditionalModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895532)

<a id="sym-895542"></a>

## FRCActionConditionalModel::GetConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 35 · prototype

```
TSharedRef<SWidget> FRCActionConditionalModel::GetConditionWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895536)

Комментарий исходника

```
Widget representing the Condition (Comparator|Comparand) used
to trigger the corresponding action
```

<a id="sym-895543"></a>

## FRCActionConditionalModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 38 · prototype

```
TSharedRef<ITableRow> FRCActionConditionalModel::OnGenerateWidgetForList(TSharedPtr<FRCActionConditionalModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895540)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-895544"></a>

## FRCActionConditionalModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 41 · prototype

```
TSharedPtr<SHeaderRow> FRCActionConditionalModel::GetHeaderRow()
```

[Разбор связанной реализации](symbols-0896.md#sym-895531)

Комментарий исходника

```
Get the Header Row appropriate for this particular Action model
```

<a id="sym-895545"></a>

## FRCActionConditionalModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 44 · prototype

```
TSharedPtr<FRCActionConditionalModel> FRCActionConditionalModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895533)

Комментарий исходника

```
Chooses the appropriate Action model for the current class and field type
```

<a id="sym-895546"></a>

## FRCActionConditionalModel::CreateConditionComparandText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 48 · prototype

```
FText FRCActionConditionalModel::CreateConditionComparandText(const URCBehaviourConditional * InBehaviour,const FRCBehaviourCondition * InCondition)
```

[Разбор связанной реализации](symbols-0896.md#sym-895534)

Комментарий исходника

```
Create the text to be assigned to the ConditionWidget
```

<a id="sym-895547"></a>

## FRCActionConditionalModel::UpdateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 51 · prototype

```
void FRCActionConditionalModel::UpdateConditionWidget(const FText & InNewText) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895535)

Комментарий исходника

```
Update the condition widget text with the new text given
```

<a id="sym-895548"></a>

## FRCActionConditionalModel::OnGenerateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 54 · prototype

```
TSharedRef<SWidget> FRCActionConditionalModel::OnGenerateConditionWidget(class URCVirtualPropertySelfContainer * InComparand)
```

[Разбор связанной реализации](symbols-0896.md#sym-895537)

Комментарий исходника

```
Called when constructing the widget or after editing the condition value
```

<a id="sym-895549"></a>

## FRCActionConditionalModel::OnExitingEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 57 · prototype

```
void FRCActionConditionalModel::OnExitingEditingMode()
```

[Разбор связанной реализации](symbols-0896.md#sym-895538)

Комментарий исходника

```
Called when exiting edit mode to update other selected actions
```

<a id="sym-895550"></a>

## FRCActionConditionalModel::UpdateSelectedConditionalActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 60 · prototype

```
void FRCActionConditionalModel::UpdateSelectedConditionalActionModel(const FRCBehaviourCondition * InConditionToCopy,const FText & InNewConditionText) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895539)

Комментарий исходника

```
Called when updating the condition to update every other actions currently selected with the new condition
```

<a id="sym-895551"></a>

## FRCPropertyActionConditionalModel::FRCPropertyActionConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 74 · function

```
FRCPropertyActionConditionalModel::FRCPropertyActionConditionalModel(URCPropertyAction * InPropertyAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 74–76

```
75 Инициализирует — : FRCActionConditionalModel(InPropertyAction, InBehaviourItem, InRemoteControlPanel), FRCPropertyActionType(InPropertyAction)
76 Пустое тело функции.
```

<a id="sym-895552"></a>

## FRCPropertyActionConditionalModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 78 · function

```
TSharedRef<SWidget> FRCPropertyActionConditionalModel::GetWidget() const
```

Возвращает результат GetPropertyWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetPropertyWidget()
```

<a id="sym-895553"></a>

## FRCPropertyActionConditionalModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 84 · function

```
FLinearColor FRCPropertyActionConditionalModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает GetPropertyTypeColor()
```

<a id="sym-895554"></a>

## FRCFunctionActionConditionalModel::FRCFunctionActionConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 98 · function

```
FRCFunctionActionConditionalModel::FRCFunctionActionConditionalModel(URCFunctionAction * InFunctionAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 98–100

```
99 Инициализирует — : FRCActionConditionalModel(InFunctionAction, InBehaviourItem, InRemoteControlPanel) , FRCFunctionActionType(InFunctionAction)
100 Пустое тело функции.
```

<a id="sym-895555"></a>

## FRCFunctionActionConditionalModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 103 · function

```
FLinearColor FRCFunctionActionConditionalModel::GetActionTypeColor() const
```

Возвращает результат GetFunctionTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает GetFunctionTypeColor()
```

<a id="sym-895556"></a>

## FRCPropertyIdActionConditionalModel::FRCPropertyIdActionConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 117 · function

```
FRCPropertyIdActionConditionalModel::FRCPropertyIdActionConditionalModel(URCPropertyIdAction * InPropertyIdAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 117–120

```
118 Инициализирует — : FRCActionConditionalModel(InPropertyIdAction, InBehaviourItem, InRemoteControlPanel) , FRCPropertyIdActionType(InPropertyIdAction)
120 Пустое тело функции.
```

<a id="sym-895557"></a>

## FRCPropertyIdActionConditionalModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 123 · function

```
FLinearColor FRCPropertyIdActionConditionalModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyIdTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает GetPropertyIdTypeColor()
```

<a id="sym-895558"></a>

## FRCPropertyIdActionConditionalModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 129 · function

```
TSharedRef<SWidget> FRCPropertyIdActionConditionalModel::GetNameWidget() const
```

Возвращает результат GetPropertyIdNameWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает GetPropertyIdNameWidget()
```

<a id="sym-895559"></a>

## FRCPropertyIdActionConditionalModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Conditional/RCActionConditionalModel.h, строка 135 · function

```
TSharedRef<SWidget> FRCPropertyIdActionConditionalModel::GetWidget() const
```

Возвращает результат GetPropertyIdValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает GetPropertyIdValueWidget()
```

<a id="sym-895560"></a>

## UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew::SActionSetAssetByPathModelNewRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 28 · function

```
void UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew::SActionSetAssetByPathModelNewRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<FRCActionSetAssetByPathModelNew> InActionItem)
```

AST · строки 28–32

```
30 Записывает в ActionItem значение InActionItem
31 Вызывает FSuperRowType::Construct(InArgs, InOwnerTableView)
```

<a id="sym-895561"></a>

## UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew::SActionSetAssetByPathModelNewRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 34 · function

```
TSharedRef<SWidget> UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew::SActionSetAssetByPathModelNewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 34–53

```
36 Если (!ensure(ActionItem.IsValid()))
38   Возвращает SNullWidget::NullWidget
41 Объявляет — using namespace UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew;
43 Если (ColumnName == Columns::VariableColor)
45   Возвращает ActionItem->GetTypeColorTagWidget()
47 Иначе
47   Если (ColumnName == Columns::Description)
49     Возвращает ActionItem->GetNameWidget()
52 Возвращает SNullWidget::NullWidget
```

<a id="sym-895562"></a>

## FRCActionSetAssetByPathModelNew::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 60 · function

```
TSharedRef<ITableRow> FRCActionSetAssetByPathModelNew::OnGenerateWidgetForList(TSharedPtr<FRCActionSetAssetByPathModelNew> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 60–67

```
62 Операция — using SActionRow = UE::RemoteControl::UI::Private::ActionSetAssetByPathModelNew::SActionSetAssetByPathModelNewRow;
64 Возвращает SNew(SActionRow, OwnerTable, InItem.ToSharedRef()) .Style(&RCPanelStyle->TableRowStyle) .Padding(FMargin(3.f))
```

<a id="sym-895563"></a>

## FRCActionSetAssetByPathModelNew::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 69 · function

```
TSharedPtr<SHeaderRow> FRCActionSetAssetByPathModelNew::GetHeaderRow()
```

AST · строки 69–87

```
71 Объявляет — using namespace UE::RemoteControl::UI::Private;
73 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
75 Возвращает SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(ActionSetAssetByPathModelNew::Columns::VariableColor) .DefaultLabel(FText()) .FixedWidth(5.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(ActionSetAssetByPathModelNew::Columns::Description) .DefaultLabel(LOCTEXT("RCActionDescColumnHeader", "Description")) .FillWidth(0.5f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding)
```

<a id="sym-895564"></a>

## FRCActionSetAssetByPathModelNew::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 89 · function

```
TSharedPtr<FRCActionSetAssetByPathModelNew> FRCActionSetAssetByPathModelNew::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 89–97

```
91 Если (URCSetAssetByPathActionNew* PropertyBindAction = Cast<URCSetAssetByPathActionNew>(InAction))
93   Возвращает MakeShared<FRCPropertyActionSetAssetByPathModelNew>(PropertyBindAction, InBehaviourItem, InRemoteControlPanel)
96 Возвращает nullptr
```

<a id="sym-895565"></a>

## FRCPropertyActionSetAssetByPathModelNew::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.cpp, строка 99 · function

```
FLinearColor FRCPropertyActionSetAssetByPathModelNew::GetActionTypeColor() const
```

AST · строки 99–113

```
101 Если (const URCSetAssetByPathActionNew* PropertyAction = Cast<URCSetAssetByPathActionNew>(ActionWeakPtr.Get()))
103   Если (TSharedPtr<FRemoteControlProperty> RemoteControlProperty = PropertyAction->GetRemoteControlProperty())
105     Если (RemoteControlProperty->IsBound())
107       Возвращает UE::RCUIHelpers::GetFieldClassTypeColor(RemoteControlProperty->GetProperty())
112 Возвращает FLinearColor::White
```

<a id="sym-895566"></a>

## FRCActionSetAssetByPathModelNew::FRCActionSetAssetByPathModelNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 21 · function

```
FRCActionSetAssetByPathModelNew::FRCActionSetAssetByPathModelNew(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 21–24

```
22 Инициализирует — : FRCActionModel(InAction, InBehaviourItem, InRemoteControlPanel)
23 Пустое тело функции.
```

<a id="sym-895567"></a>

## FRCActionSetAssetByPathModelNew::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 27 · prototype

```
TSharedRef<ITableRow> FRCActionSetAssetByPathModelNew::OnGenerateWidgetForList(TSharedPtr<FRCActionSetAssetByPathModelNew> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895562)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-895568"></a>

## FRCActionSetAssetByPathModelNew::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 30 · prototype

```
TSharedPtr<SHeaderRow> FRCActionSetAssetByPathModelNew::GetHeaderRow()
```

[Разбор связанной реализации](symbols-0896.md#sym-895563)

Комментарий исходника

```
Get the Header Row appropriate for this particular Action model
```

<a id="sym-895569"></a>

## FRCActionSetAssetByPathModelNew::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 33 · prototype

```
TSharedPtr<FRCActionSetAssetByPathModelNew> FRCActionSetAssetByPathModelNew::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895564)

Комментарий исходника

```
Chooses the appropriate Action model for the current class and field type
```

<a id="sym-895570"></a>

## FRCPropertyActionSetAssetByPathModelNew::FRCPropertyActionSetAssetByPathModelNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 44 · function

```
FRCPropertyActionSetAssetByPathModelNew::FRCPropertyActionSetAssetByPathModelNew(URCSetAssetByPathActionNew * InPropertyAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 44–47

```
45 Инициализирует — : FRCActionSetAssetByPathModelNew(InPropertyAction, InBehaviourItem, InRemoteControlPanel)
46 Пустое тело функции.
```

<a id="sym-895571"></a>

## FRCPropertyActionSetAssetByPathModelNew::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/Path/RCActionSetAssetByPathModelNew.h, строка 50 · prototype

```
FLinearColor FRCPropertyActionSetAssetByPathModelNew::GetActionTypeColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895565)

Комментарий исходника

```
Color code for this Action
```

<a id="sym-895572"></a>

## UE::RCActionPanelList::SActionItemListRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 42 · function

```
void UE::RCActionPanelList::SActionItemListRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TSharedRef<FRCActionModel> InActionItem)
```

AST · строки 42–46

```
44 Записывает в ActionItem значение InActionItem
45 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-895573"></a>

## UE::RCActionPanelList::SActionItemListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 48 · function

```
TSharedRef<SWidget> UE::RCActionPanelList::SActionItemListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–69

```
50 Если (!ensure(ActionItem.IsValid()))
51   Возвращает SNullWidget::NullWidget
53 Если (ColumnName == UE::RCActionPanelList::Columns::VariableColor)
55   Возвращает ActionItem->GetTypeColorTagWidget()
57 Иначе
57   Если (ColumnName == UE::RCActionPanelList::Columns::Description)
59     Возвращает ActionItem->GetNameWidget()
61   Иначе
61     Если (ColumnName == UE::RCActionPanelList::Columns::Value)
63       Возвращает ActionItem->GetWidget()
68 Возвращает SNullWidget::NullWidget
```

<a id="sym-895574"></a>

## FRCActionModel::FRCActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 78 · function

```
FRCActionModel::FRCActionModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 78–85

```
79 Инициализирует — : FRCLogicModeBase(InRemoteControlPanel), ActionWeakPtr(InAction)
82 Записывает в BehaviourItemWeakPtr значение InBehaviourItem
84 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.LogicControllersPanel")
```

<a id="sym-895575"></a>

## FRCActionModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 87 · function

```
TSharedRef<SWidget> FRCActionModel::GetNameWidget() const
```

AST · строки 87–106

```
89 Если (URCAction* Action = GetAction())
91   Если (URemoteControlPreset* Preset = GetPreset())
93     Если (const TSharedPtr<FRemoteControlField> RemoteControlField = Preset->GetExposedEntity<FRemoteControlField>(Action->ExposedFieldId).Pin())
95       Возвращает SNew(SBox) .Padding(FMargin(8.f)) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock).Text(FText::FromName(RemoteControlField->GetLabel())) ]
105 Возвращает SNullWidget::NullWidget
```

<a id="sym-895576"></a>

## FRCActionModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 108 · function

```
TSharedRef<SWidget> FRCActionModel::GetWidget() const
```

AST · строки 108–111

```
110 Возвращает SNullWidget::NullWidget
```

<a id="sym-895577"></a>

## FRCActionModel::GetTypeColorTagWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 113 · function

```
TSharedRef<SWidget> FRCActionModel::GetTypeColorTagWidget() const
```

AST · строки 113–127

```
115 Объявляет — const FLinearColor TypeColor = GetActionTypeColor();
118 Возвращает SNew(SBox) .HeightOverride(5.f) [ SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FAppStyle::Get().GetBrush("NumericEntrySpinBox.Decorator")) .BorderBackgroundColor(TypeColor) .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.f)) ]
```

<a id="sym-895578"></a>

## FRCActionModel::GetAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 129 · function

```
URCAction * FRCActionModel::GetAction() const
```

Возвращает результат ActionWeakPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает ActionWeakPtr.Get()
```

<a id="sym-895579"></a>

## FRCActionModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 134 · function

```
TSharedRef<ITableRow> FRCActionModel::OnGenerateWidgetForList(TSharedPtr<FRCActionModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 134–141

```
136 Операция — typedef UE::RCActionPanelList::SActionItemListRow ActionRowType;
138 Возвращает SNew(ActionRowType, OwnerTable, InItem.ToSharedRef()) .Style(&RCPanelStyle->TableRowStyle) .Padding(FMargin(3.f))
```

<a id="sym-895580"></a>

## FRCActionModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 143 · function

```
TSharedPtr<SHeaderRow> FRCActionModel::GetHeaderRow()
```

AST · строки 143–169

```
145 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
147 Возвращает SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(UE::RCActionPanelList::Columns::VariableColor) .DefaultLabel(FText()) .FixedWidth(5.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelList::Columns::DragDropHandle) .DefaultLabel(FText()) .FixedWidth(25.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelList::Columns::Description) .DefaultLabel(LOCTEXT("RCActionDescColumnHeader", "Description")) .FillWidth(0.5f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelList::Columns::Value) .DefaultLabel(LOCTEXT("RCActionValueColumnHeader", "Value")) .FillWidth(0.5f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding)
```

<a id="sym-895581"></a>

## FRCActionModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 171 · function

```
TSharedPtr<FRCActionModel> FRCActionModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 171–187

```
173 Если (URCPropertyAction* PropertyAction = Cast<URCPropertyAction>(InAction))
175   Возвращает MakeShared<FRCPropertyActionModel>(PropertyAction, InBehaviourItem, InRemoteControlPanel)
177 Иначе
177   Если (URCFunctionAction* FunctionAction = Cast<URCFunctionAction>(InAction))
179     Возвращает MakeShared<FRCFunctionActionModel>(FunctionAction, InBehaviourItem, InRemoteControlPanel)
181   Иначе
181     Если (URCPropertyIdAction* PropertyIdAction = Cast<URCPropertyIdAction>(InAction))
183       Возвращает MakeShared<FRCPropertyIdActionModel>(PropertyIdAction, InBehaviourItem, InRemoteControlPanel)
185     Иначе
186       Возвращает nullptr
```

<a id="sym-895582"></a>

## FRCPropertyActionType::FRCPropertyActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 189 · function

```
FRCPropertyActionType::FRCPropertyActionType(URCPropertyAction * InPropertyAction)
```

AST · строки 189–253

```
191 Записывает в PropertyActionWeakPtr значение InPropertyAction
193 Объявляет — FPropertyRowGeneratorArgs Args;
194 Записывает в Args.bShouldShowHiddenProperties значение true
195 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
197 Если (InPropertyAction)
200   Если (FProperty* ActionProperty = InPropertyAction->GetProperty())
202     Вызывает ActionProperty->RemoveMetaData(TEXT("AllowPreserveRatio"))
206   Если (const TSharedPtr<FStructOnScope> StructOnScope = InPropertyAction->PropertySelfContainer->CreateStructOnScope())
208     Вызывает PropertyRowGenerator->SetStructure(StructOnScope)
209     Вызывает PropertyRowGenerator->OnFinishedChangingProperties().AddRaw(this, &FRCPropertyActionType::OnFinishedChangingProperties)
211     Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGenerator->GetRootTreeNodes())
213       Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
214       Вызывает CategoryNode->GetChildren(Children)
216       Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
221         Если (TSharedPtr<FRemoteControlProperty> RemoteControlProperty = InPropertyAction->GetRemoteControlProperty())
223           Если (ensure(RemoteControlProperty->FieldPathInfo.GetSegmentCount() > 0))
225             Объявляет — const FRCFieldPathSegment& LastSegment = RemoteControlProperty->FieldPathInfo.Segments.Last();
226             Объявляет — const int32 ArrayIndex = LastSegment.ArrayIndex;
229             Если (ArrayIndex != INDEX_NONE)
231               Объявляет — TArray<TSharedRef<IDetailTreeNode>> InnerChildren;
232               Вызывает Child->GetChildren(InnerChildren)
235               Если (ensure(InnerChildren.IsValidIndex(ArrayIndex)))
237                 Записывает в DetailTreeNodeWeakPtr значение InnerChildren[ArrayIndex]
244         Если (!DetailTreeNodeWeakPtr.IsValid())
246           Записывает в DetailTreeNodeWeakPtr значение Child
247           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-895583"></a>

## FRCPropertyActionType::~FRCPropertyActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 255 · function

```
FRCPropertyActionType::~FRCPropertyActionType()
```

AST · строки 255–261

```
257 Если (PropertyRowGenerator.IsValid())
259   Вызывает PropertyRowGenerator->OnFinishedChangingProperties().RemoveAll(this)
```

<a id="sym-895584"></a>

## FRCPropertyActionType::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 263 · function

```
const FName & FRCPropertyActionType::GetPropertyName() const
```

Границы Ctags · строки 263–266

```
265 Возвращает PropertyActionWeakPtr.Get()->PropertySelfContainer->PropertyName
```

<a id="sym-895585"></a>

## FRCPropertyActionType::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 268 · function

```
TSharedRef<SWidget> FRCPropertyActionType::GetPropertyWidget() const
```

AST · строки 268–271

```
270 Возвращает UE::RCUIHelpers::GetGenericFieldWidget(DetailTreeNodeWeakPtr.Pin())
```

<a id="sym-895586"></a>

## FRCPropertyActionType::GetPropertyTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 273 · function

```
FLinearColor FRCPropertyActionType::GetPropertyTypeColor() const
```

AST · строки 273–291

```
275 Объявляет — FLinearColor TypeColor = FLinearColor::White;
277 Если (!ensure(PropertyActionWeakPtr.IsValid()))
279   Возвращает TypeColor
282 Если (const URCPropertyAction* PropertyAction = PropertyActionWeakPtr.Get())
284   Если (const FProperty* Property = PropertyAction->PropertySelfContainer->GetProperty())
286     Записывает в TypeColor значение UE::RCUIHelpers::GetFieldClassTypeColor(Property)
290 Возвращает TypeColor
```

<a id="sym-895587"></a>

## FRCPropertyActionType::OnActionValueChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 293 · function

```
void FRCPropertyActionType::OnActionValueChange() const
```

AST · строки 293–299

```
295 Если (PropertyActionWeakPtr.IsValid())
297   Вызывает PropertyActionWeakPtr->NotifyActionValueChanged()
```

<a id="sym-895588"></a>

## FRCPropertyActionType::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 301 · function

```
void FRCPropertyActionType::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

AST · строки 301–307

```
303 Если (InPropertyChangeEvent.ChangeType == EPropertyChangeType::ValueSet)
305   Вызывает OnActionValueChange()
```

<a id="sym-895589"></a>

## FRCActionModel::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 309 · function

```
void FRCActionModel::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 309–324

```
311 Если (TSharedPtr<SRemoteControlPanel> RemoteControlPanel = PanelWeakPtr.Pin())
314   Если (EditableVirtualPropertyWidget)
316     Вызывает EditableVirtualPropertyWidget->AddEditContextMenuOption(MenuBuilder)
319   Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
322   Вызывает MenuBuilder.AddMenuEntry(Commands.SelectSource)
```

<a id="sym-895590"></a>

## FRCActionModel::OnSelectionExit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 326 · function

```
void FRCActionModel::OnSelectionExit()
```

AST · строки 326–332

```
328 Если (EditableVirtualPropertyWidget)
330   Вызывает EditableVirtualPropertyWidget->ExitEditMode()
```

<a id="sym-895591"></a>

## FRCActionModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 334 · function

```
int32 FRCActionModel::RemoveModel()
```

AST · строки 334–358

```
336 Объявляет — URCAction* Action = GetAction();
338 Если (!Action)
340   Возвращает 0
343 Объявляет — TSharedPtr<FRCBehaviourModel> BehaviorModel = GetParentBehaviour();
345 Если (!BehaviorModel.IsValid())
347   Возвращает 0
350 Объявляет — URCBehaviour* Behavior = BehaviorModel->GetBehaviour();
352 Если (!Behavior || !Behavior->ActionContainer)
354   Возвращает 0
357 Возвращает Behavior->ActionContainer->RemoveAction(Action)
```

<a id="sym-895592"></a>

## FRCPropertyIdActionType::FRCPropertyIdActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 360 · function

```
FRCPropertyIdActionType::FRCPropertyIdActionType(URCPropertyIdAction * InPropertyIdAction)
```

AST · строки 360–378

```
361 Инициализирует — : PropertyIdActionWeakPtr(InPropertyIdAction)
363 Объявляет — FPropertyRowGeneratorArgs Args;
364 Записывает в Args.bShouldShowHiddenProperties значение true
366 Записывает в PropertyIdNameRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
367 Если (InPropertyIdAction)
369   Вызывает RefreshNameWidget()
370   Вызывает RefreshValueWidget()
371   Ветка препроцессора — #if WITH_EDITOR
372     Если (const URemoteControlPreset* Preset = InPropertyIdAction->PresetWeakPtr.Get())
374       Вызывает Preset->GetPropertyIdRegistry()->OnPropertyIdActionNeedsRefresh().AddRaw(this, &FRCPropertyIdActionType::RefreshValueWidget)
```

<a id="sym-895593"></a>

## FRCPropertyIdActionType::~FRCPropertyIdActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 380 · function

```
FRCPropertyIdActionType::~FRCPropertyIdActionType()
```

AST · строки 380–400

```
382 Ветка препроцессора — #if WITH_EDITOR
383   Если (const URCPropertyIdAction* PropertyIdAction = PropertyIdActionWeakPtr.Get())
385     Если (const URemoteControlPreset* Preset = PropertyIdAction->PresetWeakPtr.Get())
387       Вызывает Preset->GetPropertyIdRegistry()->OnPropertyIdActionNeedsRefresh().RemoveAll(this)
392 Перебор — for (const TPair<FPropertyIdContainerKey, TSharedPtr<IPropertyRowGenerator>>& CachedGenerator : CachedPropertyIdValueRowGenerator)
394   Если (CachedGenerator.Value.IsValid())
396     Вызывает CachedGenerator.Value->OnFinishedChangingProperties().RemoveAll(this)
399 Вызывает PropertyIdValueRowGenerator.Reset()
```

<a id="sym-895594"></a>

## FRCPropertyIdActionType::GetPropertyIdTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 402 · function

```
FLinearColor FRCPropertyIdActionType::GetPropertyIdTypeColor() const
```

AST · строки 402–406

```
405 Возвращает FLinearColor(FColor(32, 191, 107))
```

<a id="sym-895595"></a>

## FRCPropertyIdActionType::GetPropertyIdNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 408 · function

```
TSharedRef<SWidget> FRCPropertyIdActionType::GetPropertyIdNameWidget() const
```

AST · строки 408–429

```
410 Если (!FieldIdTreeNodeWeakPtr.IsValid())
412   Возвращает SNullWidget::NullWidget
415 Объявляет — const FNodeWidgets FieldIdNodeWidgets = FieldIdTreeNodeWeakPtr.Pin()->CreateNodeWidgets();
416 Объявляет — const TSharedRef<SHorizontalBox> NameWidget = SNew(SHorizontalBox);
418 Если (FieldIdNodeWidgets.ValueWidget)
420   Операция — NameWidget->AddSlot() .Padding(10.f, 2.f) .VAlign(VAlign_Center) [ FieldIdNodeWidgets.ValueWidget.ToSharedRef() ]
428 Возвращает NameWidget
```

<a id="sym-895596"></a>

## FRCPropertyIdActionType::GetPropertyIdValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 431 · function

```
TSharedRef<SWidget> FRCPropertyIdActionType::GetPropertyIdValueWidget() const
```

AST · строки 431–506

```
433 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
435 Объявляет — TArray<FPropertyIdContainerKey> SortedTreeNodesKeys;
436 Вызывает ValueTreeNodeWeakPtr.GetKeys(SortedTreeNodesKeys)
437 Вызывает SortedTreeNodesKeys.Sort()
439 Объявляет — FName LastPropId = NAME_None;
440 Объявляет — constexpr float Offset = 5.f;
442 Объявляет — FMargin TitlePadding = FMargin(0.f);
443 Объявляет — FMargin ValuePadding = FMargin(0.f);
444 Записывает в ValuePadding.Right значение Offset
446 Объявляет — int32 OriginalPropIdLength = 0;
447 Объявляет — int32 OriginalDotCount = 0;
449 Если (const URCPropertyIdAction* PropIdAction = PropertyIdActionWeakPtr.Get())
451   Объявляет — const FString PropIdAsString = PropIdAction->PropertyId.ToString();
452   Записывает в OriginalDotCount значение Algo::Count(PropIdAsString, '.')
453   Записывает в OriginalPropIdLength значение PropIdAction->PropertyId.GetStringLength()
456 Перебор — for (const FPropertyIdContainerKey& TreeNodeKey : SortedTreeNodesKeys)
458   Объявляет — FString PropIdAsString = TEXT("");
460   Если (LastPropId != TreeNodeKey.PropertyId)
462     Если (LastPropId != NAME_None)
464       Записывает в TitlePadding.Top значение Offset
467     Записывает в LastPropId значение TreeNodeKey.PropertyId
468     Записывает в PropIdAsString значение LastPropId.ToString()
469     Если (PropIdAsString.Len() != OriginalPropIdLength)
471       Объявляет — FString LabelToUse = PropIdAsString.RightChop(OriginalPropIdLength);
472       Объявляет — const int32 CurrentDotCount = Algo::Count(LabelToUse, '.');
473       Записывает в TitlePadding.Left значение Offset * (CurrentDotCount - OriginalDotCount)
474       Записывает в ValuePadding.Left значение TitlePadding.Left + 2.f
476       Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(TitlePadding) [ SNew(STextBlock) .Text(FText::FromString(LabelToUse)) ]
486   Если (const TWeakPtr<IDetailTreeNode>* Node = ValueTreeNodeWeakPtr.Find(TreeNodeKey))
488     Если (Node->IsValid())
490       Операция — VerticalBox->AddSlot() .Padding(ValuePadding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.7f) [ UE::RCUIHelpers::GetGenericFieldWidget(Node->Pin()) ] ]
505 Возвращает VerticalBox
```

<a id="sym-895597"></a>

## FRCPropertyIdActionType::OnActionValueChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 508 · function

```
void FRCPropertyIdActionType::OnActionValueChange() const
```

AST · строки 508–514

```
510 Если (PropertyIdActionWeakPtr.IsValid())
512   Вызывает PropertyIdActionWeakPtr->NotifyActionValueChanged()
```

<a id="sym-895598"></a>

## FRCPropertyIdActionType::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 516 · function

```
void FRCPropertyIdActionType::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

AST · строки 516–522

```
518 Если (InPropertyChangeEvent.ChangeType == EPropertyChangeType::ValueSet)
520   Вызывает OnActionValueChange()
```

<a id="sym-895599"></a>

## FRCPropertyIdActionType::RefreshNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 524 · function

```
void FRCPropertyIdActionType::RefreshNameWidget()
```

AST · строки 524–559

```
526 Если (URCPropertyIdAction* PropertyIdAction = PropertyIdActionWeakPtr.Get())
530   Объявляет — auto ValidationLambda = ([](const FRootPropertyNodeList& PropertyNodeList) { return true; });
531   Вызывает PropertyIdNameRowGenerator->SetObjects({ PropertyIdAction })
532   Вызывает PropertyIdNameRowGenerator->SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes::CreateLambda(MoveTemp(ValidationLambda)))
533   Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyIdNameRowGenerator->GetRootTreeNodes())
535     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
536     Вызывает CategoryNode->GetChildren(Children)
537     Объявляет — bool bFoundFieldId = false;
538     Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
540       Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = Child->CreatePropertyHandle();
541       Если (PropertyHandle && PropertyHandle->IsValidHandle())
543         Если (const FProperty* Property = PropertyHandle->GetProperty())
545           Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(URCPropertyIdAction, PropertyId))
547             Записывает в FieldIdTreeNodeWeakPtr значение Child
548             Записывает в bFoundFieldId значение true
550           Если (bFoundFieldId)
552             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-895600"></a>

## FRCPropertyIdActionType::RefreshNameWidget::__anon74cba2e20102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 530 · function

```
FRCPropertyIdActionType::RefreshNameWidget::__anon74cba2e20102(const FRootPropertyNodeList& PropertyNodeList)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает true
```

<a id="sym-895601"></a>

## FRCPropertyIdActionType::RefreshValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 561 · function

```
void FRCPropertyIdActionType::RefreshValueWidget()
```

AST · строки 561–619

```
563 Если (URCPropertyIdAction* PropertyIdAction = PropertyIdActionWeakPtr.Get())
566   Вызывает PropertyIdValueRowGenerator.Reset()
567   Вызывает ValueTreeNodeWeakPtr.Reset()
568   Вызывает PropertyIdAction->PropertySelfContainer.KeySort([] (const FPropertyIdContainerKey& InFirst, const FPropertyIdContainerKey& InSecond) { return InSecond < InFirst; })
574   Перебор — for (const TPair<FPropertyIdContainerKey, TObjectPtr<URCVirtualPropertySelfContainer>>& PropertyContainer : PropertyIdAction->PropertySelfContainer)
576     Если (IsValid(PropertyContainer.Value))
578       Если (const TSharedPtr<FStructOnScope> StructOnScope = PropertyContainer.Value->CreateStructOnScope())
580         Если (const TSharedPtr<IPropertyRowGenerator>* Generator = CachedPropertyIdValueRowGenerator.Find(PropertyContainer.Key))
582           Вызывает PropertyIdValueRowGenerator.Add(PropertyContainer.Key, (*Generator))
584         Иначе
586           Объявляет — FPropertyRowGeneratorArgs Args;
587           Записывает в Args.bShouldShowHiddenProperties значение true
589           Вызывает CachedPropertyIdValueRowGenerator.Add(PropertyContainer.Key, FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args))
590           Вызывает CachedPropertyIdValueRowGenerator[PropertyContainer.Key]->SetStructure(StructOnScope)
591           Вызывает CachedPropertyIdValueRowGenerator[PropertyContainer.Key]->OnFinishedChangingProperties().AddRaw(this, &FRCPropertyIdActionType::OnFinishedChangingProperties)
593           Вызывает PropertyIdValueRowGenerator.Add(PropertyContainer.Key, CachedPropertyIdValueRowGenerator[PropertyContainer.Key])
596         Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyIdValueRowGenerator[PropertyContainer.Key]->GetRootTreeNodes())
598           Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
599           Вызывает CategoryNode->GetChildren(Children)
600           Если (Children.Num() > 0)
602             Объявляет — const TSharedRef<IDetailTreeNode>& Child = Children[0];
604             Если (const TWeakPtr<IDetailTreeNode>* ValueTreeNode = CachedValueTreeNodeWeakPtr.Find(PropertyContainer.Key))
606               Вызывает ValueTreeNodeWeakPtr.Add(PropertyContainer.Key, (*ValueTreeNode))
608             Иначе
610               Вызывает CachedValueTreeNodeWeakPtr.Add(PropertyContainer.Key, Child)
611               Вызывает ValueTreeNodeWeakPtr.Add(PropertyContainer.Key, CachedValueTreeNodeWeakPtr[PropertyContainer.Key])
```

<a id="sym-895602"></a>

## FRCPropertyIdActionType::RefreshValueWidget::__anon74cba2e20202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.cpp, строка 569 · function

```
FRCPropertyIdActionType::RefreshValueWidget::__anon74cba2e20202(const FPropertyIdContainerKey& InFirst, const FPropertyIdContainerKey& InSecond)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — []
570 Возвращает InSecond < InFirst
```

<a id="sym-895603"></a>

## FRCActionModel::FRCActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 39 · prototype

```
FRCActionModel::FRCActionModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895574)

<a id="sym-895604"></a>

## FRCActionModel::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 41 · function

```
FName FRCActionModel::GetModelType() const
```

AST · строки 41–44

```
43 Возвращает ActionModelName
```

<a id="sym-895605"></a>

## FRCActionModel::GetAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 47 · prototype

```
URCAction * FRCActionModel::GetAction() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895578)

Комментарий исходника

```
Fetch the Action (data model) associated with us
```

<a id="sym-895606"></a>

## FRCActionModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 50 · prototype

```
TSharedRef<SWidget> FRCActionModel::GetNameWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895575)

Комментарий исходника

```
Widget representing Action Name field
```

<a id="sym-895607"></a>

## FRCActionModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 53 · prototype

```
TSharedRef<SWidget> FRCActionModel::GetWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895576)

Комментарий исходника

```
Widget representing the Value field
```

<a id="sym-895608"></a>

## FRCActionModel::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 55 · prototype

```
int32 FRCActionModel::RemoveModel()
```

[Разбор связанной реализации](symbols-0896.md#sym-895591)

<a id="sym-895609"></a>

## FRCActionModel::GetTypeColorTagWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 58 · prototype

```
TSharedRef<SWidget> FRCActionModel::GetTypeColorTagWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895577)

Комментарий исходника

```
Widget representing Color Coding for the Action Type
```

<a id="sym-895610"></a>

## FRCActionModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 61 · prototype

```
FLinearColor FRCActionModel::GetActionTypeColor() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895611"></a>

## FRCActionModel::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 64 · prototype

```
void FRCActionModel::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0896.md#sym-895589)

Комментарий исходника

```
Allows Logic panels to add special functionality to the Context Menu based on context
```

<a id="sym-895612"></a>

## FRCActionModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 67 · prototype

```
TSharedRef<ITableRow> FRCActionModel::OnGenerateWidgetForList(TSharedPtr<FRCActionModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895579)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-895613"></a>

## FRCActionModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 70 · prototype

```
TSharedPtr<SHeaderRow> FRCActionModel::GetHeaderRow()
```

[Разбор связанной реализации](symbols-0896.md#sym-895580)

Комментарий исходника

```
Get the Header Row appropriate for this particular Action model
```

<a id="sym-895614"></a>

## FRCActionModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 73 · prototype

```
TSharedPtr<FRCActionModel> FRCActionModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895581)

Комментарий исходника

```
Chooses the appropriate Action model for the current class and field type
```

<a id="sym-895615"></a>

## FRCActionModel::OnSelectionExit

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 76 · prototype

```
void FRCActionModel::OnSelectionExit()
```

[Разбор связанной реализации](symbols-0896.md#sym-895590)

Комментарий исходника

```
Invoked when this Action item no longer has focus
```

<a id="sym-895616"></a>

## FRCActionModel::GetParentBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 79 · function

```
TSharedPtr<FRCBehaviourModel> FRCActionModel::GetParentBehaviour()
```

Возвращает результат BehaviourItemWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает BehaviourItemWeakPtr.Pin()
```

<a id="sym-895617"></a>

## FRCPropertyActionType::FRCPropertyActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 107 · prototype

```
FRCPropertyActionType::FRCPropertyActionType(URCPropertyAction * InPropertyAction)
```

[Разбор связанной реализации](symbols-0896.md#sym-895582)

<a id="sym-895618"></a>

## FRCPropertyActionType::~FRCPropertyActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 109 · prototype

```
FRCPropertyActionType::~FRCPropertyActionType()
```

[Разбор связанной реализации](symbols-0896.md#sym-895583)

<a id="sym-895619"></a>

## FRCPropertyActionType::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 112 · prototype

```
const FName & FRCPropertyActionType::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895584)

Комментарий исходника

```
Property Name associated with this Action
```

<a id="sym-895620"></a>

## FRCPropertyActionType::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 117 · prototype

```
TSharedRef<SWidget> FRCPropertyActionType::GetPropertyWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895585)

Комментарий исходника

```
The widget to be rendered for this Property
Represents the input field which the user will use to set a value for this Action
```

<a id="sym-895621"></a>

## FRCPropertyActionType::GetPropertyTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 119 · prototype

```
FLinearColor FRCPropertyActionType::GetPropertyTypeColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895586)

<a id="sym-895622"></a>

## FRCPropertyActionType::OnActionValueChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 123 · prototype

```
void FRCPropertyActionType::OnActionValueChange() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895587)

Комментарий исходника

```
Callback for when the ChangeProperty type is ValueSet
```

<a id="sym-895623"></a>

## FRCPropertyActionType::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 126 · prototype

```
void FRCPropertyActionType::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895588)

Комментарий исходника

```
Callback when the action value change
```

<a id="sym-895624"></a>

## FRCFunctionActionType::FRCFunctionActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 146 · function

```
FRCFunctionActionType::FRCFunctionActionType(URCFunctionAction * InFunctionAction)
```

AST · строки 146–146

```
146 Инициализирует — : FunctionActionWeakPtr(InFunctionAction)
146 Пустое тело функции.
```

<a id="sym-895625"></a>

## FRCFunctionActionType::GetFunctionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 149 · function

```
FLinearColor FRCFunctionActionType::GetFunctionTypeColor() const
```

AST · строки 149–153

```
152 Возвращает FLinearColor::Blue
```

<a id="sym-895626"></a>

## FRCPropertyIdActionType::FRCPropertyIdActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 168 · prototype

```
FRCPropertyIdActionType::FRCPropertyIdActionType(URCPropertyIdAction * InPropertyIdAction)
```

[Разбор связанной реализации](symbols-0896.md#sym-895592)

<a id="sym-895627"></a>

## FRCPropertyIdActionType::~FRCPropertyIdActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 170 · prototype

```
FRCPropertyIdActionType::~FRCPropertyIdActionType()
```

[Разбор связанной реализации](symbols-0896.md#sym-895593)

<a id="sym-895628"></a>

## FRCPropertyIdActionType::GetPropertyIdTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 173 · prototype

```
FLinearColor FRCPropertyIdActionType::GetPropertyIdTypeColor() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895594)

Комментарий исходника

```
Color code for function actions in the Actions table
```

<a id="sym-895629"></a>

## FRCPropertyIdActionType::GetPropertyIdNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 176 · prototype

```
TSharedRef<SWidget> FRCPropertyIdActionType::GetPropertyIdNameWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895595)

Комментарий исходника

```
Widget representing Action Name field
```

<a id="sym-895630"></a>

## FRCPropertyIdActionType::GetPropertyIdValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 181 · prototype

```
TSharedRef<SWidget> FRCPropertyIdActionType::GetPropertyIdValueWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895596)

Комментарий исходника

```
The widget to be rendered for this PropertyId
Represents the input field which the user will use to set a value for this Action
```

<a id="sym-895631"></a>

## FRCPropertyIdActionType::OnActionValueChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 185 · prototype

```
void FRCPropertyIdActionType::OnActionValueChange() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895597)

Комментарий исходника

```
Callback for when the ChangeProperty type is ValueSet
```

<a id="sym-895632"></a>

## FRCPropertyIdActionType::OnFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 188 · prototype

```
void FRCPropertyIdActionType::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangeEvent) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895598)

Комментарий исходника

```
Callback when the action value change
```

<a id="sym-895633"></a>

## FRCPropertyIdActionType::RefreshNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 191 · prototype

```
void FRCPropertyIdActionType::RefreshNameWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895599)

Комментарий исходника

```
Recreates the name section of this row widget.
```

<a id="sym-895634"></a>

## FRCPropertyIdActionType::RefreshValueWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 194 · prototype

```
void FRCPropertyIdActionType::RefreshValueWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895601)

Комментарий исходника

```
Recreates the value section of this row widget.
```

<a id="sym-895635"></a>

## FRCPropertyActionModel::FRCPropertyActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 227 · function

```
FRCPropertyActionModel::FRCPropertyActionModel(URCPropertyAction * InPropertyAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 227–229

```
228 Инициализирует — : FRCActionModel(InPropertyAction, InBehaviourItem, InRemoteControlPanel), FRCPropertyActionType(InPropertyAction)
229 Пустое тело функции.
```

<a id="sym-895636"></a>

## FRCPropertyActionModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 231 · function

```
TSharedRef<SWidget> FRCPropertyActionModel::GetWidget() const
```

Возвращает результат GetPropertyWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает GetPropertyWidget()
```

<a id="sym-895637"></a>

## FRCPropertyActionModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 237 · function

```
FLinearColor FRCPropertyActionModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает GetPropertyTypeColor()
```

<a id="sym-895638"></a>

## FRCFunctionActionModel::FRCFunctionActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 251 · function

```
FRCFunctionActionModel::FRCFunctionActionModel(URCFunctionAction * InFunctionAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 251–253

```
252 Инициализирует — : FRCActionModel(InFunctionAction, InBehaviourItem, InRemoteControlPanel) , FRCFunctionActionType(InFunctionAction)
253 Пустое тело функции.
```

<a id="sym-895639"></a>

## FRCFunctionActionModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 256 · function

```
FLinearColor FRCFunctionActionModel::GetActionTypeColor() const
```

Возвращает результат GetFunctionTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает GetFunctionTypeColor()
```

<a id="sym-895640"></a>

## FRCPropertyIdActionModel::FRCPropertyIdActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 270 · function

```
FRCPropertyIdActionModel::FRCPropertyIdActionModel(URCPropertyIdAction * InPropertyIdAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 270–273

```
271 Инициализирует — : FRCActionModel(InPropertyIdAction, InBehaviourItem, InRemoteControlPanel) , FRCPropertyIdActionType(InPropertyIdAction)
273 Пустое тело функции.
```

<a id="sym-895641"></a>

## FRCPropertyIdActionModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 276 · function

```
FLinearColor FRCPropertyIdActionModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyIdTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает GetPropertyIdTypeColor()
```

<a id="sym-895642"></a>

## FRCPropertyIdActionModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 282 · function

```
TSharedRef<SWidget> FRCPropertyIdActionModel::GetNameWidget() const
```

Возвращает результат GetPropertyIdNameWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает GetPropertyIdNameWidget()
```

<a id="sym-895643"></a>

## FRCPropertyIdActionModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RCActionModel.h, строка 288 · function

```
TSharedRef<SWidget> FRCPropertyIdActionModel::GetWidget() const
```

Возвращает результат GetPropertyIdValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает GetPropertyIdValueWidget()
```

<a id="sym-895644"></a>

## UE::RCActionPanelRangeMapList::SActionItemListRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 44 · function

```
void UE::RCActionPanelRangeMapList::SActionItemListRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,TSharedRef<FRCActionRangeMapModel> InActionItem)
```

AST · строки 44–48

```
46 Записывает в ActionItem значение InActionItem
47 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-895645"></a>

## UE::RCActionPanelRangeMapList::SActionItemListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::RCActionPanelRangeMapList::SActionItemListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 50–75

```
52 Если (!ensure(ActionItem.IsValid()))
53   Возвращает SNullWidget::NullWidget
55 Если (ColumnName == UE::RCActionPanelRangeMapList::Columns::TypeColorTag)
57   Возвращает ActionItem->GetTypeColorTagWidget()
59 Иначе
59   Если (ColumnName == UE::RCActionPanelRangeMapList::Columns::Input)
61     Возвращает ActionItem->GetInputWidget()
63   Иначе
63     Если (ColumnName == UE::RCActionPanelRangeMapList::Columns::Name)
65       Возвращает ActionItem->GetNameWidget()
67     Иначе
67       Если (ColumnName == UE::RCActionPanelRangeMapList::Columns::Value)
69         Возвращает ActionItem->GetWidget()
74 Возвращает SNullWidget::NullWidget
```

<a id="sym-895646"></a>

## FRCActionRangeMapModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 82 · function

```
TSharedPtr<SHeaderRow> FRCActionRangeMapModel::GetHeaderRow()
```

AST · строки 82–113

```
84 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
86 Возвращает SNew(SHeaderRow) .Style(&RCPanelStyle->HeaderRowStyle) + SHeaderRow::Column(UE::RCActionPanelRangeMapList::Columns::TypeColorTag) .DefaultLabel(FText()) .FixedWidth(5.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelRangeMapList::Columns::DragDropHandle) .DefaultLabel(FText()) .FixedWidth(25.f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelRangeMapList::Columns::Input) .DefaultLabel(LOCTEXT("RCActionInputColumnHeader", "Input")) .FillWidth(0.2f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelRangeMapList::Columns::Name) .DefaultLabel(LOCTEXT("RCActionDescColumnHeader", "Description")) .FillWidth(0.4f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding) + SHeaderRow::Column(UE::RCActionPanelRangeMapList::Columns::Value) .DefaultLabel(LOCTEXT("RCActionValueColumnHeader", "Value")) .FillWidth(0.4f) .HeaderContentPadding(RCPanelStyle->HeaderRowPadding)
```

<a id="sym-895647"></a>

## FRCActionRangeMapModel::FRCActionRangeMapModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 115 · function

```
FRCActionRangeMapModel::FRCActionRangeMapModel(URCAction * InAction,const TSharedPtr<FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 115–119

```
116 Инициализирует — : FRCActionModel(InAction, InBehaviourItem, InRemoteControlPanel)
118 Вызывает SAssignNew(ConditionWidget, STextBlock)
```

<a id="sym-895648"></a>

## FRCActionRangeMapModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 121 · function

```
TSharedPtr<FRCActionRangeMapModel> FRCActionRangeMapModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 121–133

```
123 Если (URCPropertyAction* PropertyAction = Cast<URCPropertyAction>(InAction))
125   Возвращает MakeShared<FRCPropertyActionRangeMapModel>(PropertyAction, InBehaviourItem, InRemoteControlPanel)
127 Иначе
127   Если (URCFunctionAction* FunctionAction = Cast<URCFunctionAction>(InAction))
129     Возвращает MakeShared<FRCFunctionActionRangeMapModel>(FunctionAction, InBehaviourItem, InRemoteControlPanel)
132 Возвращает nullptr
```

<a id="sym-895649"></a>

## FRCActionRangeMapModel::GetInputWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 135 · function

```
TSharedRef<SWidget> FRCActionRangeMapModel::GetInputWidget()
```

AST · строки 135–154

```
137 Если (const TSharedPtr<FRCRangeMapBehaviourModel> BehaviourItem = StaticCastSharedPtr<FRCRangeMapBehaviourModel>(BehaviourItemWeakPtr.Pin()))
139   Если (URCRangeMapBehaviour* Behaviour = Cast<URCRangeMapBehaviour>(BehaviourItem->GetBehaviour()))
141     Если (const FRCRangeMapInput* RangeMapInput = Behaviour->RangeMapActionContainer.Find(GetAction()))
143       Если (ensure(RangeMapInput->InputProperty))
145         Возвращает SAssignNew(EditableVirtualPropertyWidget, SRCVirtualPropertyWidget, RangeMapInput->InputProperty) .OnGenerateWidget(this, &FRCActionRangeMapModel::OnGenerateInputWidget) .OnExitingEditMode(this, &FRCActionRangeMapModel::OnExitingEditingMode)
153 Возвращает SNullWidget::NullWidget
```

<a id="sym-895650"></a>

## FRCActionRangeMapModel::OnGenerateInputWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 156 · function

```
TSharedRef<SWidget> FRCActionRangeMapModel::OnGenerateInputWidget(class URCVirtualPropertySelfContainer * StepValueProperty) const
```

AST · строки 156–186

```
158 Если (!ensure(StepValueProperty))
160   Возвращает SNullWidget::NullWidget
163 Если (const TSharedPtr<FRCRangeMapBehaviourModel> BehaviourItem = StaticCastSharedPtr<FRCRangeMapBehaviourModel>(BehaviourItemWeakPtr.Pin()))
165   Если (URCRangeMapBehaviour* Behaviour = Cast<URCRangeMapBehaviour>(BehaviourItem->GetBehaviour()))
167     Если (const FRCRangeMapInput* RangeInput = Behaviour->RangeMapActionContainer.Find(GetAction()))
169       Объявляет — double Value;
170       Если (RangeInput->GetInputValue(Value))
172         Объявляет — const FText StepAsText = FText::FromString(FString::SanitizeFloat(Value));
174         Вызывает UpdateConditionWidget(StepAsText)
176         Если (ConditionWidget.IsValid())
178           Возвращает ConditionWidget.ToSharedRef()
185 Возвращает SNullWidget::NullWidget
```

<a id="sym-895651"></a>

## FRCActionRangeMapModel::OnExitingEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 188 · function

```
void FRCActionRangeMapModel::OnExitingEditingMode() const
```

AST · строки 188–206

```
190 Если (const TSharedPtr<FRCRangeMapBehaviourModel> BehaviourItem = StaticCastSharedPtr<FRCRangeMapBehaviourModel>(BehaviourItemWeakPtr.Pin()))
192   Если (URCRangeMapBehaviour* Behaviour = Cast<URCRangeMapBehaviour>(BehaviourItem->GetBehaviour()))
194     Если (const FRCRangeMapInput* RangeInput = Behaviour->RangeMapActionContainer.Find(GetAction()))
196       Объявляет — double Value;
197       Если (RangeInput->GetInputValue(Value))
199         Объявляет — const FText StepAsText = FText::FromString(FString::SanitizeFloat(Value));
201         Вызывает UpdateSelectedRangeMapActionModel(Value, StepAsText)
```

<a id="sym-895652"></a>

## FRCActionRangeMapModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 208 · function

```
TSharedRef<ITableRow> FRCActionRangeMapModel::OnGenerateWidgetForList(TSharedPtr<FRCActionRangeMapModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 208–215

```
210 Операция — typedef UE::RCActionPanelRangeMapList::SActionItemListRow ActionRowType;
212 Возвращает SNew(ActionRowType, OwnerTable, InItem.ToSharedRef()) .Style(&RCPanelStyle->TableRowStyle) .Padding(3.f)
```

<a id="sym-895653"></a>

## FRCActionRangeMapModel::UpdateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 217 · function

```
void FRCActionRangeMapModel::UpdateConditionWidget(const FText & InNewText) const
```

AST · строки 217–223

```
219 Если (ConditionWidget.IsValid())
221   Вызывает ConditionWidget->SetText(InNewText)
```

<a id="sym-895654"></a>

## FRCActionRangeMapModel::UpdateSelectedRangeMapActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.cpp, строка 225 · function

```
void FRCActionRangeMapModel::UpdateSelectedRangeMapActionModel(double InNewValue,const FText & InNewConditionText) const
```

AST · строки 225–259

```
228 Если (const TSharedPtr<SRemoteControlPanel> RCPanel = GetRemoteControlPanel())
230   Если (const TSharedPtr<SRCActionPanel> LogicPanel = RCPanel->GetLogicActionPanel())
232     Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>> SelectedLogicItems = LogicPanel->GetSelectedLogicItems();
235     Если (SelectedLogicItems.Contains(SharedThis(this)))
237       Перебор — for (const TSharedPtr<FRCLogicModeBase>& SelectedLogicItem : SelectedLogicItems)
239         Если (const TSharedPtr<FRCActionRangeMapModel> SelectedRangeMapActionModel = StaticCastSharedPtr<FRCActionRangeMapModel>(SelectedLogicItem))
241           Если (const TSharedPtr<FRCBehaviourModel> SelectedBehaviourModel = SelectedRangeMapActionModel->GetParentBehaviour())
243             Если (URCRangeMapBehaviour* SelectedBehaviour = Cast<URCRangeMapBehaviour>(SelectedBehaviourModel->GetBehaviour()))
245               Если (const FRCRangeMapInput* SelectedRangeInput = SelectedBehaviour->RangeMapActionContainer.Find(SelectedRangeMapActionModel->GetAction()))
247                 Если (SelectedRangeInput->SetInputValue(InNewValue))
249                   Вызывает SelectedRangeMapActionModel->UpdateConditionWidget(InNewConditionText)
```

<a id="sym-895655"></a>

## FRCActionRangeMapModel::FRCActionRangeMapModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 23 · prototype

```
FRCActionRangeMapModel::FRCActionRangeMapModel(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895647)

<a id="sym-895656"></a>

## FRCActionRangeMapModel::GetInputWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 28 · prototype

```
TSharedRef<SWidget> FRCActionRangeMapModel::GetInputWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895649)

Комментарий исходника

```
Simple Widget representing the Normalized Value or Input Value for the Range and this particular Value.
```

<a id="sym-895657"></a>

## FRCActionRangeMapModel::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 31 · prototype

```
TSharedRef<ITableRow> FRCActionRangeMapModel::OnGenerateWidgetForList(TSharedPtr<FRCActionRangeMapModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895652)

Комментарий исходника

```
OnGenerateRow delegate for the Actions List View
```

<a id="sym-895658"></a>

## FRCActionRangeMapModel::GetHeaderRow

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 34 · prototype

```
TSharedPtr<SHeaderRow> FRCActionRangeMapModel::GetHeaderRow()
```

[Разбор связанной реализации](symbols-0896.md#sym-895646)

Комментарий исходника

```
Get the Header Row appropriate for this particular Action model
```

<a id="sym-895659"></a>

## FRCActionRangeMapModel::GetModelByActionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 37 · prototype

```
TSharedPtr<FRCActionRangeMapModel> FRCActionRangeMapModel::GetModelByActionType(URCAction * InAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895648)

Комментарий исходника

```
Chooses the appropriate Action model for the current class and field type
```

<a id="sym-895660"></a>

## FRCActionRangeMapModel::UpdateConditionWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 41 · prototype

```
void FRCActionRangeMapModel::UpdateConditionWidget(const FText & InNewText) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895653)

Комментарий исходника

```
Update the condition widget text with the new text given
```

<a id="sym-895661"></a>

## FRCActionRangeMapModel::UpdateSelectedRangeMapActionModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 44 · prototype

```
void FRCActionRangeMapModel::UpdateSelectedRangeMapActionModel(double InNewValue,const FText & InNewConditionText) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895654)

Комментарий исходника

```
Called when updating the condition to update every other actions currently selected with the new condition
```

<a id="sym-895662"></a>

## FRCActionRangeMapModel::OnGenerateInputWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 47 · prototype

```
TSharedRef<SWidget> FRCActionRangeMapModel::OnGenerateInputWidget(class URCVirtualPropertySelfContainer * InComparand) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895650)

Комментарий исходника

```
Called when constructing the widget or after editing the condition value
```

<a id="sym-895663"></a>

## FRCActionRangeMapModel::OnExitingEditingMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 50 · prototype

```
void FRCActionRangeMapModel::OnExitingEditingMode() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895651)

Комментарий исходника

```
Called when exiting edit mode to update other selected actions
```

<a id="sym-895664"></a>

## FRCPropertyActionRangeMapModel::FRCPropertyActionRangeMapModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 64 · function

```
FRCPropertyActionRangeMapModel::FRCPropertyActionRangeMapModel(URCPropertyAction * InPropertyAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 64–66

```
65 Инициализирует — : FRCActionRangeMapModel(InPropertyAction, InBehaviourItem, InRemoteControlPanel), FRCPropertyActionType(InPropertyAction)
66 Пустое тело функции.
```

<a id="sym-895665"></a>

## FRCPropertyActionRangeMapModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 68 · function

```
TSharedRef<SWidget> FRCPropertyActionRangeMapModel::GetWidget() const
```

Возвращает результат GetPropertyWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает GetPropertyWidget()
```

<a id="sym-895666"></a>

## FRCPropertyActionRangeMapModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 74 · function

```
FLinearColor FRCPropertyActionRangeMapModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает GetPropertyTypeColor()
```

<a id="sym-895667"></a>

## FRCFunctionActionRangeMapModel::FRCFunctionActionRangeMapModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 88 · function

```
FRCFunctionActionRangeMapModel::FRCFunctionActionRangeMapModel(URCFunctionAction * InFunctionAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 88–90

```
89 Инициализирует — : FRCActionRangeMapModel(InFunctionAction, InBehaviourItem, InRemoteControlPanel) , FRCFunctionActionType(InFunctionAction)
90 Пустое тело функции.
```

<a id="sym-895668"></a>

## FRCFunctionActionRangeMapModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 93 · function

```
FLinearColor FRCFunctionActionRangeMapModel::GetActionTypeColor() const
```

Возвращает результат GetFunctionTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает GetFunctionTypeColor()
```

<a id="sym-895669"></a>

## FRCPropertyIdActionRangeMapModel::FRCPropertyIdActionRangeMapModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 107 · function

```
FRCPropertyIdActionRangeMapModel::FRCPropertyIdActionRangeMapModel(URCPropertyIdAction * InPropertyIdAction,const TSharedPtr<class FRCBehaviourModel> InBehaviourItem,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 107–110

```
108 Инициализирует — : FRCActionRangeMapModel(InPropertyIdAction, InBehaviourItem, InRemoteControlPanel) , FRCPropertyIdActionType(InPropertyIdAction)
110 Пустое тело функции.
```

<a id="sym-895670"></a>

## FRCPropertyIdActionRangeMapModel::GetActionTypeColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 112 · function

```
FLinearColor FRCPropertyIdActionRangeMapModel::GetActionTypeColor() const
```

Возвращает результат GetPropertyIdTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает GetPropertyIdTypeColor()
```

<a id="sym-895671"></a>

## FRCPropertyIdActionRangeMapModel::GetNameWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 117 · function

```
TSharedRef<SWidget> FRCPropertyIdActionRangeMapModel::GetNameWidget() const
```

Возвращает результат GetPropertyIdNameWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает GetPropertyIdNameWidget()
```

<a id="sym-895672"></a>

## FRCPropertyIdActionRangeMapModel::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/RangeMap/RCActionRangeMapModel.h, строка 122 · function

```
TSharedRef<SWidget> FRCPropertyIdActionRangeMapModel::GetWidget() const
```

Возвращает результат GetPropertyIdValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает GetPropertyIdValueWidget()
```

<a id="sym-895673"></a>

## SRCActionPanel::GetNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 45 · function

```
TSharedRef<SBox> SRCActionPanel::GetNoneSelectedWidget()
```

AST · строки 45–57

```
47 Возвращает SNew(SBox) .Padding(0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoneSelected", "Select a behavior to view its actions.")) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .Justification(ETextJustify::Center) ]
```

<a id="sym-895674"></a>

## SRCActionPanel::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 61 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCActionPanel::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

AST · строки 61–77

```
63 Вызывает SRCLogicPanelBase::Construct(SRCLogicPanelBase::FArguments(), InPanel)
65 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
67 Вызывает UpdateWrappedWidget()
69 Операция — ChildSlot .Padding(RCPanelStyle->PanelPadding) [ WrappedBoxWidget.ToSharedRef() ]
76 Вызывает InPanel->OnBehaviourSelectionChanged.AddSP(this, &SRCActionPanel::OnBehaviourSelectionChanged)
```

<a id="sym-895675"></a>

## SRCActionPanel::OnBehaviourSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 81 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCActionPanel::OnBehaviourSelectionChanged(TSharedPtr<FRCBehaviourModel> InBehaviourItem)
```

AST · строки 81–85

```
83 Записывает в SelectedBehaviourItemWeakPtr значение InBehaviourItem
84 Вызывает UpdateWrappedWidget(InBehaviourItem)
```

<a id="sym-895676"></a>

## SRCActionPanel::UpdateWrappedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 87 · function

```
void SRCActionPanel::UpdateWrappedWidget(TSharedPtr<FRCBehaviourModel> InBehaviourItem)
```

AST · строки 87–107

```
89 Если (!AreActionPanelWidgetsValid())
91   Вызывает CreateActionPanelWidgets()
95 Вызывает BehaviourDetailsWidget->SetNewBehavior(InBehaviourItem)
97 Если (InBehaviourItem.IsValid())
100   Записывает в ActionPanelList значение InBehaviourItem->GetActionsListWidget(SharedThis(this))
101   Вызывает ActionDockPanel->SetContent(ActionPanelList.ToSharedRef())
103   Объявляет — const bool bIsBehaviourEnabled = InBehaviourItem->IsBehaviourEnabled();
104   Вызывает InBehaviourItem->RefreshIsBehaviourEnabled(bIsBehaviourEnabled)
105   Вызывает RefreshIsBehaviourEnabled(bIsBehaviourEnabled)
```

<a id="sym-895677"></a>

## SRCActionPanel::OnClickOverrideBlueprintButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 109 · function

```
FReply SRCActionPanel::OnClickOverrideBlueprintButton()
```

AST · строки 109–122

```
111 Если (!SelectedBehaviourItemWeakPtr.IsValid())
113   Возвращает FReply::Unhandled()
116 Если (TSharedPtr<FRCBehaviourModel> Behaviour = SelectedBehaviourItemWeakPtr.Pin())
118   Вызывает Behaviour->OnOverrideBlueprint()
121 Возвращает FReply::Handled()
```

<a id="sym-895678"></a>

## SRCActionPanel::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 124 · function

```
void SRCActionPanel::SetIsBehaviourEnabled(const bool bIsEnabled)
```

AST · строки 124–130

```
126 Если (BehaviourDetailsWidget)
128   Вызывает BehaviourDetailsWidget->SetIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-895679"></a>

## SRCActionPanel::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 132 · function

```
void SRCActionPanel::RefreshIsBehaviourEnabled(const bool bIsEnabled)
```

AST · строки 132–138

```
134 Если (ActionPanelList)
136   Вызывает ActionPanelList->SetEnabled(bIsEnabled)
```

<a id="sym-895680"></a>

## SRCActionPanel::GetActionMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 140 · function

```
TSharedRef<SWidget> SRCActionPanel::GetActionMenuContentWidget()
```

AST · строки 140–225

```
142 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
143 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
145 Если (!SelectedBehaviourItemWeakPtr.IsValid())
147   Возвращает MenuBuilder.MakeWidget()
150 Если (const URCBehaviour* Behaviour = SelectedBehaviourItemWeakPtr.Pin()->GetBehaviour())
152   Если (Behaviour->IsA<URCBehaviourConditional>() || Behaviour->IsA<URCBehaviourOnValueChangedNode>())
154     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PropertyIdTitle", "PropertyId"))
156     Объявляет — FUIAction PropertyIdAction(FExecuteAction::CreateSP(this, &SRCActionPanel::OnAddActionClicked));
157     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddPropertyIdAction", "Add PropertyId (Property)"), LOCTEXT("AddPropertyIdAction_Tooltip", "Add a PropertyId action."), FSlateIcon(), MoveTemp(PropertyIdAction))
163     Если (URemoteControlPreset* Preset = GetPreset())
165       Если (Preset->GetPropertyIdRegistry())
167         Объявляет — TSet<FName> IdList = Preset->GetPropertyIdRegistry().Get()->GetFullPropertyIdsNamePossibilitiesList();
168         Если (!IdList.IsEmpty())
170           Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddActionSubMenu", "Add specific ID action"), LOCTEXT("AddActionSubMenu_ToolTip", "Choose the ID based on the current list of different you have"), FNewMenuDelegate::CreateLambda([this, IdList](FMenuBuilder& InMenuBuilder) { for (FName Id : IdList) { FText LabelName = FText::FromString(TEXT("ID: ") + Id.ToString()); const FText ToolTipName = LOCTEXT("AddAction_SpecificToolTip", "Create an action widget with this Id"); FUIAction PropertyIdAction(FExecuteAction::CreateSP(this, &SRCActionPanel::OnAddActionClicked, Id)); InMenuBuilder.AddMenuEntry(LabelName, ToolTipName, FSlateIcon(), PropertyIdAction); } }))
186     Вызывает MenuBuilder.EndSection()
191 Если (URemoteControlPreset* Preset = GetPreset())
193   Объявляет — const TArray<TWeakPtr<FRemoteControlField>>& RemoteControlFields = Preset->GetExposedEntities<FRemoteControlField>();
195   Если (!RemoteControlFields.IsEmpty())
197     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FieldsTitle", "Fields"))
200   Перебор — for (const TWeakPtr<FRemoteControlField>& RemoteControlFieldWeakPtr : RemoteControlFields)
202     Если (const TSharedPtr<FRemoteControlField> RemoteControlField = RemoteControlFieldWeakPtr.Pin())
204       Если (const URCBehaviour* Behaviour = SelectedBehaviourItemWeakPtr.Pin()->GetBehaviour())
207         Если (!Behaviour->CanHaveActionForField(RemoteControlField))
209           Переходит к следующей итерации — continue;
213         Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCActionPanel::OnAddActionClicked, RemoteControlField));
214         Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("AddAction", "{0}"), FText::FromName(RemoteControlField->GetLabel())), FText::Format(LOCTEXT("AddActionTooltip", "Add {0}"), FText::FromName(RemoteControlField->GetLabel())), FSlateIcon(), MoveTemp(Action))
224 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-895681"></a>

## SRCActionPanel::GetActionMenuContentWidget::__anon27c467740102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 174 · function

```
SRCActionPanel::GetActionMenuContentWidget::__anon27c467740102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 174–182

```
173 Захват лямбды — [this, IdList]
175 Перебор — for (FName Id : IdList)
177   Объявляет — FText LabelName = FText::FromString(TEXT("ID: ") + Id.ToString());
178   Объявляет — const FText ToolTipName = LOCTEXT("AddAction_SpecificToolTip", "Create an action widget with this Id");
179   Объявляет — FUIAction PropertyIdAction(FExecuteAction::CreateSP(this, &SRCActionPanel::OnAddActionClicked, Id));
180   Вызывает InMenuBuilder.AddMenuEntry(LabelName, ToolTipName, FSlateIcon(), PropertyIdAction)
```

<a id="sym-895682"></a>

## SRCActionPanel::CreateActionPanelWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 227 · function

```
void SRCActionPanel::CreateActionPanelWidgets()
```

AST · строки 227–421

```
230 Если (!ActionDockPanel.IsValid())
232   Записывает в ActionDockPanel значение SNew(SRCMinorPanel) .HeaderLabel(LOCTEXT("ActionsLabel", "Actions")) .EnableHeader(true) .EnableFooter(false)
238 Объявляет — bool bIsAnyToolbarItemCreated = false;
241 Если (!AddNewActionButton.IsValid())
243   Записывает в bIsAnyToolbarItemCreated значение true
245   Записывает в AddNewActionButton значение SNew(SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Action"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] .MenuContent() [ GetActionMenuContentWidget() ]
269   Вызывает AddNewActionButton->SetOnGetMenuContent(FOnGetContent::CreateSP(this, &SRCActionPanel::GetActionMenuContentWidget))
273 Если (!AddAllActionsButton.IsValid())
275   Записывает в bIsAnyToolbarItemCreated значение true
277   Записывает в AddAllActionsButton значение SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add All Actions"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ToolTipText(LOCTEXT("AddAllToolTip", "Adds all the available actions.")) .OnClicked(this, &SRCActionPanel::OnAddAllFields) .Visibility(this, &SRCActionPanel::HandleAddAllButtonVisibility) [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Duplicate")) ] ]
299 Если (!AddAllSelectedActionsButton.IsValid())
301   Записывает в bIsAnyToolbarItemCreated значение true
303   Записывает в AddAllSelectedActionsButton значение SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add All Selected Fields"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ToolTipText(LOCTEXT("RCAddAllSelectedToolTip", "Adds all the selected fields.")) .OnClicked(this, &SRCActionPanel::OnAddAllSelectedFields) .Visibility(this, &SRCActionPanel::HandleAddAllButtonVisibility) [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("DataLayerBrowser.AddSelection")) ] ]
325 Если (!SelectSourceButton.IsValid())
327   Записывает в bIsAnyToolbarItemCreated значение true
329   Записывает в SelectSourceButton значение SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Select Action Property Source"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(&RCPanelStyle->FlatButtonStyle) .ToolTipText(LOCTEXT("RCSelectSourceToolTip", "Select the source of the property this action is bound to.")) .OnClicked(this, &SRCActionPanel::OnSelectSource) .Visibility(this, &SRCActionPanel::HandleSelectSourceVisibility) [ SNew(SBox) .WidthOverride(RCPanelStyle->IconSize.X) .HeightOverride(RCPanelStyle->IconSize.Y) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.SelectInViewport")) ] ]
351 Если (bIsAnyToolbarItemCreated)
353   Вызывает ActionDockPanel->ClearHeaderToolbarItems()
354   Вызывает ActionDockPanel->AddHeaderToolbarItem(EToolbar::Left, AddNewActionButton.ToSharedRef())
355   Вызывает ActionDockPanel->AddHeaderToolbarItem(EToolbar::Right, SelectSourceButton.ToSharedRef())
356   Вызывает ActionDockPanel->AddHeaderToolbarItem(EToolbar::Right, AddAllSelectedActionsButton.ToSharedRef())
357   Вызывает ActionDockPanel->AddHeaderToolbarItem(EToolbar::Right, AddAllActionsButton.ToSharedRef())
361 Если (!BehaviourDetailsWidget.IsValid())
363   Записывает в BehaviourDetailsWidget значение SNew(SRCBehaviourDetails, SharedThis(this), nullptr)
367 Если (!BehaviorDetailsPanel.IsValid())
369   Записывает в BehaviorDetailsPanel значение SNew(SRCMinorPanel) .EnableHeader(false) .Visibility_Lambda([this] () { if (const TSharedPtr<FRCBehaviourModel>& Behavior = SelectedBehaviourItemWeakPtr.Pin()) { return Behavior->HasBehaviourDetailsWidget()? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ BehaviourDetailsWidget.ToSharedRef() ]
385 Если (!ActionsPanel.IsValid())
387   Записывает в ActionsPanel значение SNew(SRCMajorPanel) .EnableFooter(false) .EnableHeader(false) .ChildOrientation(Orient_Vertical)
392   Если (BehaviorDetailsPanel.IsValid())
395     Вызывает ActionsPanel->AddPanel(BehaviorDetailsPanel.ToSharedRef(), 0.f)
397   Вызывает ActionsPanel->AddPanel(ActionDockPanel.ToSharedRef(), 0.5f)
401 Если (!WrappedBoxWidget.IsValid())
403   Записывает в WrappedBoxWidget значение SNew(SBox) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] () { return SelectedBehaviourItemWeakPtr.IsValid()? 0 : 1; }) // Index 0 is for valid behavior + SWidgetSwitcher::Slot() [ ActionsPanel.ToSharedRef() ] // Index 1 is for invalid behavior + SWidgetSwitcher::Slot() [ GetNoneSelectedWidget() ] ]
```

<a id="sym-895683"></a>

## SRCActionPanel::CreateActionPanelWidgets::__anon27c467740202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 372 · function

```
SRCActionPanel::CreateActionPanelWidgets::__anon27c467740202()
```

Лямбда AST · строки 372–378

```
371 Захват лямбды — [this]
373 Если (const TSharedPtr<FRCBehaviourModel>& Behavior = SelectedBehaviourItemWeakPtr.Pin())
375   Возвращает Behavior->HasBehaviourDetailsWidget()? EVisibility::Visible : EVisibility::Collapsed
377 Возвращает EVisibility::Collapsed
```

<a id="sym-895684"></a>

## SRCActionPanel::CreateActionPanelWidgets::__anon27c467740302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 406 · function

```
SRCActionPanel::CreateActionPanelWidgets::__anon27c467740302()
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [this]
406 Возвращает SelectedBehaviourItemWeakPtr.IsValid()? 0 : 1
```

<a id="sym-895685"></a>

## SRCActionPanel::AreActionPanelWidgetsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 423 · function

```
bool SRCActionPanel::AreActionPanelWidgetsValid() const
```

AST · строки 423–432

```
425 Возвращает WrappedBoxWidget.IsValid() && ActionDockPanel.IsValid() && AddNewActionButton.IsValid() && AddAllActionsButton.IsValid() && AddAllSelectedActionsButton.IsValid() && BehaviorDetailsPanel.IsValid() && ActionsPanel.IsValid()
```

<a id="sym-895686"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 434 · function

```
URCAction * SRCActionPanel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 434–460

```
436 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
438   Если (const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour())
440     Вызывает Behaviour->ActionContainer->Modify()
442     Объявляет — URCAction* NewAction = BehaviourItem->AddAction(InRemoteControlField);
444     Если (NewAction)
446       Вызывает AddNewActionToList(NewAction)
449       Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
451         Вызывает RemoteControlPanel->OnActionAdded.Broadcast(NewAction)
454       Возвращает NewAction
459 Возвращает nullptr
```

<a id="sym-895687"></a>

## SRCActionPanel::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 462 · function

```
bool SRCActionPanel::CanHaveActionForField(const FGuid & InRemoteControlFieldId)
```

AST · строки 462–479

```
464 Если (URemoteControlPreset* Preset = GetPreset())
466   Если (TSharedPtr<FRemoteControlField> RemoteControlField = Preset->GetExposedEntity<FRemoteControlField>(InRemoteControlFieldId).Pin())
468     Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
470       Если (const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour())
472         Возвращает Behaviour->CanHaveActionForField(RemoteControlField)
478 Возвращает false
```

<a id="sym-895688"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 481 · function

```
void SRCActionPanel::OnAddActionClicked(TSharedPtr<FRemoteControlField> InRemoteControlField)
```

AST · строки 481–491

```
483 Если (!SelectedBehaviourItemWeakPtr.IsValid() || !InRemoteControlField)
485   Завершает вызов без значения
488 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddActionTransaction", "Add Action"));
490 Вызывает AddAction(InRemoteControlField.ToSharedRef())
```

<a id="sym-895689"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 493 · function

```
void SRCActionPanel::OnAddActionClicked()
```

AST · строки 493–501

```
495 Если (!SelectedBehaviourItemWeakPtr.IsValid())
497   Завершает вызов без значения
499 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddActionTransaction", "Add Action"));
500 Вызывает AddAction()
```

<a id="sym-895690"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 503 · function

```
void SRCActionPanel::OnAddActionClicked(FName InFieldId)
```

AST · строки 503–511

```
505 Если (!SelectedBehaviourItemWeakPtr.IsValid())
507   Завершает вызов без значения
509 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddActionTransaction", "Add Action"));
510 Вызывает AddAction(InFieldId)
```

<a id="sym-895691"></a>

## SRCActionPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 513 · function

```
FReply SRCActionPanel::OnClickEmptyButton()
```

AST · строки 513–532

```
515 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
517   Если (const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour())
519     Объявляет — FScopedTransaction Transaction(LOCTEXT("EmptyActionsTransaction", "Empty Actions"));
520     Вызывает Behaviour->ActionContainer->Modify()
522     Вызывает Behaviour->ActionContainer->EmptyActions()
526 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
528   Вызывает RemoteControlPanel->OnEmptyActions.Broadcast()
531 Возвращает FReply::Handled()
```

<a id="sym-895692"></a>

## SRCActionPanel::OnAddAllFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 534 · function

```
FReply SRCActionPanel::OnAddAllFields()
```

AST · строки 534–567

```
536 Если (!SelectedBehaviourItemWeakPtr.IsValid())
538   Возвращает FReply::Handled()
541 Если (URemoteControlPreset* Preset = GetPreset())
543   Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
545     Объявляет — const TArray<TWeakPtr<FRemoteControlField>>& RemoteControlFields = Preset->GetExposedEntities<FRemoteControlField>();
547     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAllActionsTransaction", "Add All Actions"));
550     Перебор — for (const TWeakPtr<FRemoteControlField>& RemoteControlFieldWeakPtr : RemoteControlFields)
552       Если (const TSharedPtr<FRemoteControlField> RemoteControlField = RemoteControlFieldWeakPtr.Pin())
554         Объявляет — URCBehaviour* Behaviour = BehaviourItem->GetBehaviour();
557         Если (Behaviour && Behaviour->CanHaveActionForField(RemoteControlField))
559           Вызывает AddAction(RemoteControlField.ToSharedRef())
566 Возвращает FReply::Handled()
```

<a id="sym-895693"></a>

## SRCActionPanel::OnAddAllSelectedFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 569 · function

```
FReply SRCActionPanel::OnAddAllSelectedFields()
```

AST · строки 569–638

```
571 Если (!SelectedBehaviourItemWeakPtr.IsValid() || !PanelWeakPtr.IsValid())
573   Возвращает FReply::Handled()
576 Объявляет — const TSharedPtr<SRemoteControlPanel> RCPanel = PanelWeakPtr.Pin();
577 Если (const TSharedPtr<SRCPanelExposedEntitiesList> RCEntitiesList = RCPanel->GetEntityList())
579   Если (const TSharedPtr<FRCBehaviourModel>& BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
581     Объявляет — FScopedTransaction Transaction(LOCTEXT("RCAddAllSelectedActionsTransaction", "Add All Selected Fields"));
583     Объявляет — auto AddSelectedActionLambda = [this, BehaviourItem] (const TSharedPtr<SRCPanelTreeNode>& RCEntity) { if (URemoteControlPreset* Preset = GetPreset()) { const TWeakPtr<FRemoteControlField> RCWeakField = Preset->GetExposedEntity<FRemoteControlField>(RCEntity->GetRCId()); if (const TSharedPtr<FRemoteControlField> RCField = RCWeakField.Pin()) { const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour(); if (Behaviour && Behaviour->CanHaveActionForField(RCField)) { AddAction(RCField.ToSharedRef()); } } } };
600     Перебор — for (const TSharedPtr<SRCPanelTreeNode>& RCEntity : RCEntitiesList->GetSelectedEntities())
602       Если (RCEntity->GetRCId().IsValid())
604         Вызывает AddSelectedActionLambda(RCEntity)
606       Иначе
606         Если (RCEntity->GetRCType() == SRCPanelTreeNode::FieldGroup)
608           Если (const TSharedPtr<SRCPanelExposedEntitiesGroup> RCFieldGroup = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(RCEntity))
610             Если (RCFieldGroup->GetGroupType() == ERCFieldGroupType::PropertyId)
612               Объявляет — const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour();
613               Если (Behaviour && Behaviour->SupportPropertyId())
615                 Вызывает AddAction(RCFieldGroup->GetFieldKey())
618             Иначе
620               Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> RCFieldGroupEntities;
621               Вызывает RCFieldGroup->GetNodeChildren(RCFieldGroupEntities)
623               Перебор — for (const TSharedPtr<SRCPanelTreeNode>& RCFieldGroupEntity : RCFieldGroupEntities)
625                 Если (RCFieldGroupEntity->GetRCId().IsValid())
627                   Вызывает AddSelectedActionLambda(RCFieldGroupEntity)
637 Возвращает FReply::Handled()
```

<a id="sym-895694"></a>

## SRCActionPanel::OnAddAllSelectedFields::__anon27c467740402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 584 · function

```
SRCActionPanel::OnAddAllSelectedFields::__anon27c467740402(const TSharedPtr<SRCPanelTreeNode>& RCEntity)
```

Лямбда AST · строки 584–598

```
583 Захват лямбды — [this, BehaviourItem]
585 Если (URemoteControlPreset* Preset = GetPreset())
587   Объявляет — const TWeakPtr<FRemoteControlField> RCWeakField = Preset->GetExposedEntity<FRemoteControlField>(RCEntity->GetRCId());
588   Если (const TSharedPtr<FRemoteControlField> RCField = RCWeakField.Pin())
590     Объявляет — const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour();
592     Если (Behaviour && Behaviour->CanHaveActionForField(RCField))
594       Вызывает AddAction(RCField.ToSharedRef())
```

<a id="sym-895695"></a>

## SRCActionPanel::OnSelectSource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 640 · function

```
FReply SRCActionPanel::OnSelectSource()
```

AST · строки 640–648

```
642 Если (ActionPanelList.IsValid())
644   Вызывает ActionPanelList->SelectSource_Execute()
647 Возвращает FReply::Handled()
```

<a id="sym-895696"></a>

## SRCActionPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 650 · function

```
bool SRCActionPanel::IsListFocused() const
```

AST · строки 650–653

```
652 Возвращает ActionPanelList.IsValid() && ActionPanelList->IsListFocused()
```

<a id="sym-895697"></a>

## SRCActionPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 655 · function

```
void SRCActionPanel::DeleteSelectedPanelItems()
```

Передаёт управление ActionPanelList->DeleteSelectedPanelItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает ActionPanelList->DeleteSelectedPanelItems()
```

<a id="sym-895698"></a>

## SRCActionPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 660 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCActionPanel::GetSelectedLogicItems() const
```

AST · строки 660–668

```
662 Если (ActionPanelList)
664   Возвращает ActionPanelList->GetSelectedLogicItems()
667 Возвращает {}
```

<a id="sym-895699"></a>

## SRCActionPanel::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 670 · function

```
void SRCActionPanel::DuplicateAction(URCAction * InAction)
```

AST · строки 670–704

```
672 Объявляет — URCBehaviour* BehaviourTarget = nullptr;
673 Объявляет — URCBehaviour* BehaviourSource = nullptr;
676 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
678   Записывает в BehaviourTarget значение BehaviourItem->GetBehaviour()
679   Если (!ensure(BehaviourTarget))
681     Завершает вызов без значения
686 Если (InAction)
688   Записывает в BehaviourSource значение InAction->GetParentBehaviour()
689   Если (!ensure(BehaviourSource))
691     Завершает вызов без значения
695 Объявляет — URCAction* NewAction = BehaviourSource->DuplicateAction(InAction, BehaviourTarget);
697 Вызывает AddNewActionToList(NewAction)
700 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
702   Вызывает RemoteControlPanel->OnActionAdded.Broadcast(NewAction)
```

<a id="sym-895700"></a>

## SRCActionPanel::AddNewActionToList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 706 · function

```
void SRCActionPanel::AddNewActionToList(URCAction * NewAction)
```

AST · строки 706–712

```
708 Если (ActionPanelList.IsValid())
710   Вызывает ActionPanelList->AddNewLogicItem(NewAction)
```

<a id="sym-895701"></a>

## SRCActionPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 714 · function

```
void SRCActionPanel::DuplicateSelectedPanelItems()
```

AST · строки 714–728

```
716 Если (!ensure(ActionPanelList.IsValid()))
718   Завершает вызов без значения
721 Перебор — for (const TSharedPtr<FRCLogicModeBase>& Action : GetSelectedLogicItems())
723   Если (const TSharedPtr<FRCActionModel> ActionItem = StaticCastSharedPtr<FRCActionModel>(Action))
725     Вызывает DuplicateAction(ActionItem->GetAction())
```

<a id="sym-895702"></a>

## SRCActionPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 730 · function

```
void SRCActionPanel::CopySelectedPanelItems()
```

AST · строки 730–748

```
732 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
734   Объявляет — TArray<UObject*> ItemsToCopy;
735   Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>> LogicItems = GetSelectedLogicItems();
736   Вызывает ItemsToCopy.Reserve(LogicItems.Num())
738   Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : LogicItems)
740     Если (const TSharedPtr<FRCActionModel> ActionItem = StaticCastSharedPtr<FRCActionModel>(LogicItem))
742       Вызывает ItemsToCopy.Add(ActionItem->GetAction())
746   Вызывает RemoteControlPanel->SetLogicClipboardItems(ItemsToCopy, SharedThis(this))
```

<a id="sym-895703"></a>

## SRCActionPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 750 · function

```
void SRCActionPanel::PasteItemsFromClipboard()
```

AST · строки 750–765

```
752 Если (const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = GetRemoteControlPanel())
754   Если (RemoteControlPanel->LogicClipboardItemSource == SharedThis(this))
756     Перебор — for (UObject* LogicClipboardItem : RemoteControlPanel->GetLogicClipboardItems())
758       Если (URCAction* Action = Cast<URCAction>(LogicClipboardItem))
760         Вызывает DuplicateAction(Action)
```

<a id="sym-895704"></a>

## SRCActionPanel::CanPasteClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 767 · function

```
bool SRCActionPanel::CanPasteClipboardItems(const TArrayView<const TObjectPtr<UObject>> InLogicClipboardItems) const
```

AST · строки 767–792

```
769 Перебор — for (const UObject* LogicClipboardItem : InLogicClipboardItems)
771   Объявляет — const URCAction* LogicClipboardAction = Cast<URCAction>(LogicClipboardItem);
772   Если (!LogicClipboardAction)
774     Возвращает false
777   Если (const URCBehaviour* BehaviourSource = LogicClipboardAction->GetParentBehaviour())
779     Если (const TSharedPtr<FRCBehaviourModel>& BehaviourItemTarget = SelectedBehaviourItemWeakPtr.Pin())
781       Если (const URCBehaviour* BehaviourTarget = BehaviourItemTarget->GetBehaviour())
785         Возвращает BehaviourSource->GetClass() == BehaviourTarget->GetClass()
791 Возвращает false
```

<a id="sym-895705"></a>

## SRCActionPanel::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 794 · function

```
void SRCActionPanel::UpdateValue()
```

AST · строки 794–806

```
796 Перебор — for (const TSharedPtr<FRCLogicModeBase>& LogicItem : GetSelectedLogicItems())
798   Если (const TSharedPtr<FRCActionModel>& ActionLogicItem = StaticCastSharedPtr<FRCActionModel>(LogicItem))
800     Если (const URCPropertyAction* RCPropertyAction = Cast<URCPropertyAction>(ActionLogicItem->GetAction()))
802       Вызывает RCPropertyAction->UpdateValueBasedOnRCProperty()
```

<a id="sym-895706"></a>

## SRCActionPanel::CanUpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 808 · function

```
bool SRCActionPanel::CanUpdateValue() const
```

AST · строки 808–850

```
810 Объявляет — const TArray<TSharedPtr<FRCLogicModeBase>>& LogicItems = GetSelectedLogicItems();
812 Если (LogicItems.IsEmpty())
814   Возвращает false
817 Если (const TSharedPtr<FRCActionModel> ActionLogicItem = StaticCastSharedPtr<FRCActionModel>(LogicItems[0]))
819   Если (const TSharedPtr<FRCBehaviourModel> ParentBehaviour = ActionLogicItem->GetParentBehaviour())
821     Если (const URCBehaviour* Behaviour = ParentBehaviour->GetBehaviour())
823       Если (Behaviour->IsA<URCBehaviourBind>())
825         Возвращает false
831 Перебор — for (const TSharedPtr<FRCLogicModeBase>& ActionItem : LogicItems)
833   Если (const TSharedPtr<FRCActionModel> ActionLogicItem = StaticCastSharedPtr<FRCActionModel>(ActionItem))
835     Если (const URCAction* RCAction = ActionLogicItem->GetAction())
837       Если (const URemoteControlPreset* RCPreset = GetPreset())
839         Если (RCAction->IsA<URCPropertyAction>() && RCPreset->GetExposedEntity(RCAction->ExposedFieldId).IsValid())
843           Возвращает true
849 Возвращает false
```

<a id="sym-895707"></a>

## SRCActionPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 852 · function

```
FText SRCActionPanel::GetPasteItemMenuEntrySuffix()
```

AST · строки 852–879

```
854 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
857   Если (ensure(RemoteControlPanel->LogicClipboardItemSource == SharedThis(this)))
859     Объявляет — TArray<UObject*> LogicClipboardItems = RemoteControlPanel->GetLogicClipboardItems();
861     Если (LogicClipboardItems.Num() > 0)
863       Если (const URCAction* Action = Cast<URCAction>(LogicClipboardItems[0]))
865         Если (URCBehaviour* Behaviour = Action->GetParentBehaviour())
867           Если (LogicClipboardItems.Num() > 1)
869             Возвращает FText::Format(LOCTEXT("ActionPanelPasteMenuMultiEntrySuffix", "Action {0} and {1} other(s)"), Behaviour->GetDisplayName(), (LogicClipboardItems.Num() - 1))
871           Возвращает FText::Format(LOCTEXT("ActionPanelPasteMenuEntrySuffix", "Action {0}"), Behaviour->GetDisplayName())
878 Возвращает FText::GetEmpty()
```

<a id="sym-895708"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 881 · function

```
URCAction * SRCActionPanel::AddAction()
```

AST · строки 881–899

```
883 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
885   Если (const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour())
887     Вызывает Behaviour->ActionContainer->Modify()
888     Объявляет — URCAction* NewAction = BehaviourItem->AddAction();
889     Вызывает AddNewActionToList(NewAction)
891     Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
893       Вызывает RemoteControlPanel->OnActionAdded.Broadcast(NewAction)
895     Возвращает NewAction
898 Возвращает nullptr
```

<a id="sym-895709"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 901 · function

```
URCAction * SRCActionPanel::AddAction(FName InFieldId)
```

AST · строки 901–919

```
903 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = SelectedBehaviourItemWeakPtr.Pin())
905   Если (const URCBehaviour* Behaviour = BehaviourItem->GetBehaviour())
907     Вызывает Behaviour->ActionContainer->Modify()
908     Объявляет — URCAction* NewAction = BehaviourItem->AddAction(InFieldId);
909     Вызывает AddNewActionToList(NewAction)
911     Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
913       Вызывает RemoteControlPanel->OnActionAdded.Broadcast(NewAction)
915     Возвращает NewAction
918 Возвращает nullptr
```

<a id="sym-895710"></a>

## SRCActionPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 921 · function

```
FReply SRCActionPanel::RequestDeleteSelectedItem()
```

AST · строки 921–938

```
923 Если (!ActionPanelList.IsValid())
925   Возвращает FReply::Unhandled()
928 Объявляет — const FText WarningMessage = LOCTEXT("DeleteActionWarning", "Delete the selected Actions?");
930 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
932 Если (UserResponse == EAppReturnType::Yes)
934   Вызывает DeleteSelectedPanelItems()
937 Возвращает FReply::Handled()
```

<a id="sym-895711"></a>

## SRCActionPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 940 · function

```
FReply SRCActionPanel::RequestDeleteAllItems()
```

AST · строки 940–957

```
942 Если (!ActionPanelList.IsValid())
944   Возвращает FReply::Unhandled()
947 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("DeleteAllWarning", "You are about to delete {0} actions. Are you sure you want to proceed?"), ActionPanelList->Num());
949 Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage);
951 Если (UserResponse == EAppReturnType::Yes)
953   Возвращает OnClickEmptyButton()
956 Возвращает FReply::Handled()
```

<a id="sym-895712"></a>

## SRCActionPanel::HandleAddAllButtonVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 959 · function

```
EVisibility SRCActionPanel::HandleAddAllButtonVisibility() const
```

AST · строки 959–967

```
961 Если (URemoteControlPreset* Preset = GetPreset())
963   Возвращает Preset->HasEntities() ? EVisibility::Visible : EVisibility::Collapsed
966 Возвращает EVisibility::Collapsed
```

<a id="sym-895713"></a>

## SRCActionPanel::HandleSelectSourceVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.cpp, строка 969 · function

```
EVisibility SRCActionPanel::HandleSelectSourceVisibility() const
```

AST · строки 969–980

```
971 Если (ActionPanelList.IsValid())
973   Если (ActionPanelList->NumSelectedLogicItems() > 0)
975     Возвращает EVisibility::Visible
979 Возвращает EVisibility::Hidden
```

<a id="sym-895714"></a>

## SRCActionPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 34 · function

```
SRCActionPanel::SLATE_BEGIN_ARGS(SRCActionPanel)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-895715"></a>

## SRCActionPanel::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 38 · prototype

```
SRCActionPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895716"></a>

## SRCActionPanel::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 44 · prototype

```
bool SRCActionPanel::IsListFocused() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895696)

Комментарий исходника

```
Whether the Actions list widget currently has focus.
```

<a id="sym-895717"></a>

## SRCActionPanel::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 47 · prototype

```
void SRCActionPanel::DeleteSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0896.md#sym-895697)

Комментарий исходника

```
Delete Items UI command implementation for this panel
```

<a id="sym-895718"></a>

## SRCActionPanel::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 50 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCActionPanel::GetSelectedLogicItems() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895698)

Комментарий исходника

```
Returns the UI items currently selected by the user (if any). To be implemented per child panel
```

<a id="sym-895719"></a>

## SRCActionPanel::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 53 · prototype

```
void SRCActionPanel::DuplicateSelectedPanelItems()
```

[Разбор связанной реализации](symbols-0896.md#sym-895701)

Комментарий исходника

```
"Duplicate Items" UI command implementation for Action panel
```

<a id="sym-895720"></a>

## SRCActionPanel::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 56 · prototype

```
void SRCActionPanel::CopySelectedPanelItems()
```

[Разбор связанной реализации](symbols-0896.md#sym-895702)

Комментарий исходника

```
"Copy Items" UI command implementation for Action panel
```

<a id="sym-895721"></a>

## SRCActionPanel::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 59 · prototype

```
void SRCActionPanel::PasteItemsFromClipboard()
```

[Разбор связанной реализации](symbols-0896.md#sym-895703)

Комментарий исходника

```
"Paste Items" UI command implementation for Action panel
```

<a id="sym-895722"></a>

## SRCActionPanel::CanPasteClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 62 · prototype

```
bool SRCActionPanel::CanPasteClipboardItems(const TArrayView<const TObjectPtr<UObject>> InLogicClipboardItems) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895704)

Комментарий исходника

```
Whether clipboard items can be successfully pasted into this panel
```

<a id="sym-895723"></a>

## SRCActionPanel::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 65 · prototype

```
void SRCActionPanel::UpdateValue()
```

[Разбор связанной реализации](symbols-0896.md#sym-895705)

Комментарий исходника

```
"Update Value" UI command implementation for panels
```

<a id="sym-895724"></a>

## SRCActionPanel::CanUpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 68 · prototype

```
bool SRCActionPanel::CanUpdateValue() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895706)

Комментарий исходника

```
Whether this panel can call the UpdateValue command
```

<a id="sym-895725"></a>

## SRCActionPanel::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 71 · prototype

```
FText SRCActionPanel::GetPasteItemMenuEntrySuffix()
```

[Разбор связанной реализации](symbols-0896.md#sym-895707)

Комментарий исходника

```
Provides an item suffix for the Paste context menu to provide users with useful context on the nature of the item being pasted
```

<a id="sym-895726"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 74 · prototype

```
URCAction * SRCActionPanel::AddAction()
```

[Разбор связанной реализации](symbols-0896.md#sym-895708)

Комментарий исходника

```
Adds an PropertyId Action for the currently active Behaviour and broadcasts to parent panels
```

<a id="sym-895727"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 77 · prototype

```
URCAction * SRCActionPanel::AddAction(FName InFieldId)
```

[Разбор связанной реализации](symbols-0896.md#sym-895709)

Комментарий исходника

```
Adds an PropertyId Action for the currently active Behaviour and broadcasts to parent panels
```

<a id="sym-895728"></a>

## SRCActionPanel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 80 · prototype

```
URCAction * SRCActionPanel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0896.md#sym-895686)

Комментарий исходника

```
Adds an Action for the currently active Behaviour and broadcasts to parent panels
```

<a id="sym-895729"></a>

## SRCActionPanel::CanHaveActionForField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 83 · prototype

```
bool SRCActionPanel::CanHaveActionForField(const FGuid & InRemoteControlFieldId)
```

[Разбор связанной реализации](symbols-0896.md#sym-895687)

Комментарий исходника

```
Whether this Actions panel can create an action for the given remote control field
```

<a id="sym-895730"></a>

## SRCActionPanel::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 86 · prototype

```
void SRCActionPanel::SetIsBehaviourEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0896.md#sym-895678)

Комментарий исходника

```
Set the Enabled state of our parent Behaviour
```

<a id="sym-895731"></a>

## SRCActionPanel::GetSelectedBehaviourItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 89 · function

```
TSharedPtr<FRCBehaviourModel> SRCActionPanel::GetSelectedBehaviourItem()
```

Возвращает результат SelectedBehaviourItemWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает SelectedBehaviourItemWeakPtr.Pin()
```

<a id="sym-895732"></a>

## SRCActionPanel::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 95 · prototype

```
void SRCActionPanel::RefreshIsBehaviourEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0896.md#sym-895679)

Комментарий исходника

```
Refreshes the UI widgets enabled state depending on whether the parent behaviour is currently enabled
```

<a id="sym-895733"></a>

## SRCActionPanel::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 99 · prototype

```
FReply SRCActionPanel::RequestDeleteSelectedItem()
```

[Разбор связанной реализации](symbols-0896.md#sym-895710)

Комментарий исходника

```
Warns user before deleting a selected panel item.
```

<a id="sym-895734"></a>

## SRCActionPanel::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 102 · prototype

```
FReply SRCActionPanel::RequestDeleteAllItems()
```

[Разбор связанной реализации](symbols-0896.md#sym-895711)

Комментарий исходника

```
Warns user before deleting all items in a panel.
```

<a id="sym-895735"></a>

## SRCActionPanel::HandleAddAllButtonVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 106 · prototype

```
EVisibility SRCActionPanel::HandleAddAllButtonVisibility() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895712)

Комментарий исходника

```
Determines the visibility Add All Button.
```

<a id="sym-895736"></a>

## SRCActionPanel::HandleSelectSourceVisibility

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 109 · prototype

```
EVisibility SRCActionPanel::HandleSelectSourceVisibility() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895713)

Комментарий исходника

```
Determines the visibility Select Source Button.
```

<a id="sym-895737"></a>

## SRCActionPanel::OnBehaviourSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 115 · prototype

```
void SRCActionPanel::OnBehaviourSelectionChanged(TSharedPtr<FRCBehaviourModel> InBehaviourItem)
```

Комментарий исходника

```
Behaviour selection change listener.
Updates the list of actions from newly selected Behaviour
```

<a id="sym-895738"></a>

## SRCActionPanel::UpdateWrappedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 118 · prototype

```
void SRCActionPanel::UpdateWrappedWidget(TSharedPtr<FRCBehaviourModel> InBehaviourItem=nullptr)
```

[Разбор связанной реализации](symbols-0896.md#sym-895676)

Комментарий исходника

```
Rebuilds the Action Panel for a newly selected Behaviour
```

<a id="sym-895739"></a>

## SRCActionPanel::OnClickOverrideBlueprintButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 121 · prototype

```
FReply SRCActionPanel::OnClickOverrideBlueprintButton()
```

[Разбор связанной реализации](symbols-0896.md#sym-895677)

Комментарий исходника

```
Handles click event for Open Behaviour Blueprint button
```

<a id="sym-895740"></a>

## SRCActionPanel::GetActionMenuContentWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 127 · prototype

```
TSharedRef<SWidget> SRCActionPanel::GetActionMenuContentWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895680)

Комментарий исходника

```
Builds a menu containing the list of all possible Actions
These are derived from the list of Exposed entities of the Remote Control Preset associated with us.
```

<a id="sym-895741"></a>

## SRCActionPanel::CreateActionPanelWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 130 · prototype

```
void SRCActionPanel::CreateActionPanelWidgets()
```

[Разбор связанной реализации](symbols-0896.md#sym-895682)

Комментарий исходника

```
Check the validity of the panel widgets and if not valid will create them
```

<a id="sym-895742"></a>

## SRCActionPanel::AreActionPanelWidgetsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 133 · prototype

```
bool SRCActionPanel::AreActionPanelWidgetsValid() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895685)

Комментарий исходника

```
Return whether or not all panel widgets are valid
```

<a id="sym-895743"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 136 · prototype

```
void SRCActionPanel::OnAddActionClicked(TSharedPtr<FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0896.md#sym-895688)

Комментарий исходника

```
Handles click event for Add Action button
```

<a id="sym-895744"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 139 · prototype

```
void SRCActionPanel::OnAddActionClicked()
```

[Разбор связанной реализации](symbols-0896.md#sym-895689)

Комментарий исходника

```
Handles click event for Add Action (PropertyId) button
```

<a id="sym-895745"></a>

## SRCActionPanel::OnAddActionClicked

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 142 · prototype

```
void SRCActionPanel::OnAddActionClicked(FName InFieldId)
```

[Разбор связанной реализации](symbols-0896.md#sym-895690)

Комментарий исходника

```
Handles click event for Add specific PropertyId Action buttons
```

<a id="sym-895746"></a>

## SRCActionPanel::OnClickEmptyButton

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 145 · prototype

```
FReply SRCActionPanel::OnClickEmptyButton()
```

[Разбор связанной реализации](symbols-0896.md#sym-895691)

Комментарий исходника

```
Handles click event for Empty button; clear all Actions from the panel
```

<a id="sym-895747"></a>

## SRCActionPanel::OnAddAllFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 148 · prototype

```
FReply SRCActionPanel::OnAddAllFields()
```

[Разбор связанной реализации](symbols-0896.md#sym-895692)

Комментарий исходника

```
Handles click event for Add All button; Adds all possible actions for the active Remote Control Preset
```

<a id="sym-895748"></a>

## SRCActionPanel::OnAddAllSelectedFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 151 · prototype

```
FReply SRCActionPanel::OnAddAllSelectedFields()
```

[Разбор связанной реализации](symbols-0896.md#sym-895693)

Комментарий исходника

```
Handles click event for Add All Selected button; Adds all selected actions for the active Remote Control Preset
```

<a id="sym-895749"></a>

## SRCActionPanel::OnSelectSource

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 154 · prototype

```
FReply SRCActionPanel::OnSelectSource()
```

[Разбор связанной реализации](symbols-0896.md#sym-895695)

Комментарий исходника

```
Handles click event for Select Source button; Selects the actor/component in the scene whose properties are bound in this action
```

<a id="sym-895750"></a>

## SRCActionPanel::GetNoneSelectedWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 158 · prototype

```
TSharedRef<SBox> SRCActionPanel::GetNoneSelectedWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895673)

Комментарий исходника

```
Helper widget for behavior details.
```

<a id="sym-895751"></a>

## SRCActionPanel::DuplicateAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 160 · prototype

```
void SRCActionPanel::DuplicateAction(URCAction * InAction)
```

[Разбор связанной реализации](symbols-0896.md#sym-895699)

<a id="sym-895752"></a>

## SRCActionPanel::AddNewActionToList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanel.h, строка 162 · prototype

```
void SRCActionPanel::AddNewActionToList(URCAction * NewAction)
```

[Разбор связанной реализации](symbols-0896.md#sym-895700)

<a id="sym-895753"></a>

## SRCActionPanelList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 53 · function

```
SRCActionPanelList::SLATE_BEGIN_ARGS(SRCActionPanelList<ActionType>)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-895754"></a>

## SRCActionPanelList::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 57 · function

```
SRCActionPanelList::SLATE_END_ARGS()
```

Границы Ctags · строки 57–118

```
62 Объявляет — const TSharedPtr<SRemoteControlPanel>& RemoteControlPanel = InActionPanel->GetRemoteControlPanel();
63 Вызывает check(RemoteControlPanel)
65 Вызывает SRCLogicPanelListBase::Construct(SRCLogicPanelListBase::FArguments(), InActionPanel, RemoteControlPanel.ToSharedRef())
67 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
69 Вызывает CommandList->MapAction( Commands.SelectSource, FUIAction(FExecuteAction::CreateSP(this, &SRCActionPanelList::SelectSource_Execute)) )
74 Записывает в ActionPanelWeakPtr значение InActionPanel
75 Записывает в BehaviourItemWeakPtr значение InBehaviourItem
77 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
79 Записывает в ListView значение SNew(SListView<TSharedPtr<ActionType>>) .ListItemsSource(&ActionItems) .SelectionMode(ESelectionMode::Multi) .HeaderRow(ActionType::GetHeaderRow()) .OnGenerateRow(this, &SRCActionPanelList::OnGenerateWidgetForList) .OnSelectionChanged(this, &SRCActionPanelList::OnSelectionChanged) .OnContextMenuOpening(this, &SRCLogicPanelListBase::GetContextMenuWidget)
87 Операция — ChildSlot [ SNew(SDropTarget) .VerticalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.VerticalDash")) .HorizontalImage(FRemoteControlPanelStyle::Get()->GetBrush("RemoteControlPanel.HorizontalDash")) .OnDropped_Lambda([this](const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent) { return SRCActionPanelList::OnExposedFieldDrop(InDragDropEvent.GetOperation()); }) .OnAllowDrop(this, &SRCActionPanelList::OnAllowDrop) .OnIsRecognized(this, &SRCActionPanelList::OnAllowDrop) [ ListView.ToSharedRef() ] ]
101 Вызывает RemoteControlPanel->OnActionAdded.AddSP(this, &SRCActionPanelList::OnActionAdded)
102 Вызывает RemoteControlPanel->OnEmptyActions.AddSP(this, &SRCActionPanelList::OnEmptyActions)
104 Если (URCBehaviour* Behaviour = InBehaviourItem->GetBehaviour())
106   Если (Behaviour->ActionContainer)
108     Вызывает Behaviour->ActionContainer->OnActionsListModified.AddSP(this, &SRCActionPanelList::OnActionsListModified)
112 Вызывает Reset()
114 Если (URemoteControlPreset* Preset = RemoteControlPanel->GetPreset())
116   Вызывает Preset->GetPropertyIdRegistry()->OnPropertyIdActionNeedsRefresh().AddSP(this, &SRCActionPanelList::Refresh)
```

<a id="sym-895755"></a>

## SRCActionPanelList::SLATE_END_ARGS::__anon70e526d50102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 92 · function

```
SRCActionPanelList::SLATE_END_ARGS::__anon70e526d50102(const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает SRCActionPanelList::OnExposedFieldDrop(InDragDropEvent.GetOperation())
```

<a id="sym-895756"></a>

## SRCActionPanelList::~SRCActionPanelList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 120 · function

```
SRCActionPanelList::~SRCActionPanelList()
```

AST · строки 120–129

```
122 Если (ActionPanelWeakPtr.IsValid())
124   Если (URemoteControlPreset* Preset = ActionPanelWeakPtr.Pin()->GetPreset())
126     Вызывает Preset->GetPropertyIdRegistry()->OnPropertyIdActionNeedsRefresh().RemoveAll(this)
```

<a id="sym-895757"></a>

## SRCActionPanelList::OnActionsListModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 131 · function

```
void SRCActionPanelList::OnActionsListModified()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает Reset()
```

<a id="sym-895758"></a>

## SRCActionPanelList::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 137 · function

```
bool SRCActionPanelList::IsEmpty() const
```

Возвращает результат ActionItems.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает ActionItems.IsEmpty()
```

<a id="sym-895759"></a>

## SRCActionPanelList::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 143 · function

```
int32 SRCActionPanelList::Num() const
```

Возвращает результат ActionItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает ActionItems.Num()
```

<a id="sym-895760"></a>

## SRCActionPanelList::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 149 · function

```
int32 SRCActionPanelList::NumSelectedLogicItems() const
```

Возвращает результат ListView->GetNumItemsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает ListView->GetNumItemsSelected()
```

<a id="sym-895761"></a>

## SRCActionPanelList::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 155 · function

```
bool SRCActionPanelList::IsListFocused() const
```

AST · строки 155–158

```
157 Возвращает ListView->HasAnyUserFocus().IsSet() || ContextMenuWidgetCached.IsValid()
```

<a id="sym-895762"></a>

## SRCActionPanelList::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 161 · function

```
void SRCActionPanelList::DeleteSelectedPanelItems()
```

AST · строки 161–168

```
163 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteSelectedItems", "Delete Selected Items"));
164 Если (!DeleteItemsFromLogicPanel<ActionType>(ActionItems, ListView->GetSelectedItems()))
166   Вызывает Transaction.Cancel()
```

<a id="sym-895763"></a>

## SRCActionPanelList::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 171 · function

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCActionPanelList::GetSelectedLogicItems()
```

AST · строки 171–188

```
173 Объявляет — TArray<TSharedPtr<FRCLogicModeBase>> SelectedValidLogicItems;
174 Если (ListView.IsValid())
176   Объявляет — TArray<TSharedPtr<ActionType>> AllSelectedLogicItems = ListView->GetSelectedItems();
177   Вызывает SelectedValidLogicItems.Reserve(AllSelectedLogicItems.Num())
179   Перебор — for (const TSharedPtr<ActionType>& LogicItem : AllSelectedLogicItems)
181     Если (LogicItem.IsValid())
183       Вызывает SelectedValidLogicItems.Add(LogicItem)
187 Возвращает SelectedValidLogicItems
```

<a id="sym-895764"></a>

## SRCActionPanelList::GetSelectedActionItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 191 · function

```
TSharedPtr<FRCActionModel> SRCActionPanelList::GetSelectedActionItem()
```

AST · строки 191–194

```
193 Возвращает SelectedActionItem
```

<a id="sym-895765"></a>

## SRCActionPanelList::GetActionPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 197 · function

```
TSharedPtr<SRCActionPanel> SRCActionPanelList::GetActionPanel()
```

Возвращает результат ActionPanelWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает ActionPanelWeakPtr.Pin()
```

<a id="sym-895766"></a>

## SRCActionPanelList::GetBehaviourItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 203 · function

```
TSharedPtr<FRCBehaviourModel> SRCActionPanelList::GetBehaviourItem()
```

Возвращает результат BehaviourItemWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает BehaviourItemWeakPtr.Pin()
```

<a id="sym-895767"></a>

## SRCActionPanelList::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 209 · function

```
URCAction * SRCActionPanelList::AddAction(const FGuid & InRemoteControlFieldId)
```

AST · строки 209–223

```
211 Если (const URemoteControlPreset* Preset = GetPreset())
213   Если (TSharedPtr<const FRemoteControlField> RemoteControlField = Preset->GetExposedEntity<FRemoteControlField>(InRemoteControlFieldId).Pin())
215     Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
217       Возвращает ActionPanel->AddAction(RemoteControlField.ToSharedRef())
222 Возвращает nullptr
```

<a id="sym-895768"></a>

## SRCActionPanelList::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 226 · function

```
URCAction * SRCActionPanelList::AddAction(const FName InPropertyId)
```

AST · строки 226–233

```
228 Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
230   Возвращает ActionPanel->AddAction(InPropertyId)
232 Возвращает nullptr
```

<a id="sym-895769"></a>

## SRCActionPanelList::AddNewLogicItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 235 · function

```
void SRCActionPanelList::AddNewLogicItem(UObject * InLogicItem)
```

AST · строки 235–240

```
237 Вызывает AddRowToList(Cast<URCAction>(InLogicItem))
239 Вызывает RequestRefresh()
```

<a id="sym-895770"></a>

## SRCActionPanelList::AddRowToList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 242 · function

```
void SRCActionPanelList::AddRowToList(URCAction * InAction)
```

AST · строки 242–265

```
244 Если (!ensure(InAction))
246   Завершает вызов без значения
249 Если (TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
251   Если (TSharedPtr<SRemoteControlPanel> RemoteControlPanel = ActionPanel->GetRemoteControlPanel())
253     Если (TSharedPtr<FRCBehaviourModel> BehaviourItem = BehaviourItemWeakPtr.Pin())
255       Объявляет — TSharedPtr<ActionType> ActionItem = ActionType::GetModelByActionType(InAction, BehaviourItem, RemoteControlPanel);
257       Если (ensure(ActionItem.IsValid()))
259         Вызывает ActionItems.Add(ActionItem)
260         Вызывает UpdateEntityUsage()
```

<a id="sym-895771"></a>

## SRCActionPanelList::RequestRefresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 267 · function

```
void SRCActionPanelList::RequestRefresh()
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает ListView->RequestListRefresh()
```

<a id="sym-895772"></a>

## SRCActionPanelList::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 273 · function

```
void SRCActionPanelList::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 273–279

```
275 Если (SelectedActionItem)
277   Вызывает SelectedActionItem->AddSpecialContextMenuOptions(MenuBuilder)
```

<a id="sym-895773"></a>

## SRCActionPanelList::SelectSource_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 281 · function

```
void SRCActionPanelList::SelectSource_Execute()
```

AST · строки 281–303

```
283 Объявляет — TArray<TSharedPtr<ActionType>> SelectedItems = ListView->GetSelectedItems();
284 Объявляет — TArray<UObject*> ObjectsToSelect;
286 Перебор — for (const TSharedPtr<ActionType>& SelectedAction : SelectedItems)
288   Если (SelectedAction.IsValid())
290     Если (URCAction* Action = SelectedAction->GetAction())
292       Если (URemoteControlPreset* Preset = Action->PresetWeakPtr.Get())
294         Если (TSharedPtr<FRemoteControlEntity> Entity = Preset->GetExposedEntity(Action->ExposedFieldId).Pin())
296           Вызывает FRemoteControlUIModule::Get().SelectSource(Entity)
297           Завершает вызов без значения
```

<a id="sym-895774"></a>

## SRCActionPanelList::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 308 · function

```
TSharedRef<ITableRow> SRCActionPanelList::OnGenerateWidgetForList(TSharedPtr<ActionType> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 308–319

```
310 Если (ensure(InItem))
312   Возвращает InItem->OnGenerateWidgetForList(InItem, OwnerTable)
315 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNullWidget::NullWidget ]
```

<a id="sym-895775"></a>

## SRCActionPanelList::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 322 · function

```
void SRCActionPanelList::OnActionAdded(URCAction * InAction)
```

AST · строки 322–327

```
323 Пустое тело функции.
```

<a id="sym-895776"></a>

## SRCActionPanelList::OnEmptyActions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 330 · function

```
void SRCActionPanelList::OnEmptyActions()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает Reset()
```

<a id="sym-895777"></a>

## SRCActionPanelList::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 336 · function

```
void SRCActionPanelList::Reset()
```

AST · строки 336–354

```
338 Вызывает ActionItems.Empty()
340 Если (TSharedPtr<FRCBehaviourModel> BehaviourItem = BehaviourItemWeakPtr.Pin())
342   Если (URCBehaviour* Behaviour = Cast<URCBehaviour>(BehaviourItem->GetBehaviour()))
344     Перебор — for (URCAction* Action : Behaviour->ActionContainer->GetActions())
346       Вызывает AddRowToList(Action)
351 Вызывает ListView->RebuildList()
353 Вызывает UpdateEntityUsage()
```

<a id="sym-895778"></a>

## SRCActionPanelList::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 357 · function

```
void SRCActionPanelList::Refresh()
```

Передаёт управление ListView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает ListView->RebuildList()
```

<a id="sym-895779"></a>

## SRCActionPanelList::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 363 · function

```
void SRCActionPanelList::BroadcastOnItemRemoved()
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-895780"></a>

## SRCActionPanelList::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 366 · function

```
URemoteControlPreset * SRCActionPanelList::GetPreset()
```

AST · строки 366–374

```
368 Если (ActionPanelWeakPtr.IsValid())
370   Возвращает ActionPanelWeakPtr.Pin()->GetPreset()
373 Возвращает nullptr
```

<a id="sym-895781"></a>

## SRCActionPanelList::OnExposedFieldDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 377 · function

```
FReply SRCActionPanelList::OnExposedFieldDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 377–480

```
379 Если (DragDropOperation)
381   Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>())
383     Если (const TSharedPtr<FExposedEntityDragDrop> DragDropOp = StaticCastSharedPtr<FExposedEntityDragDrop>(DragDropOperation))
386       Объявляет — bool bBehaviorSupportPropertyId = false;
387       Если (const TSharedPtr<FRCBehaviourModel>& BehaviorModel = GetBehaviourItem())
389         Если (const URCBehaviour* Behavior = BehaviorModel->GetBehaviour())
391           Записывает в bBehaviorSupportPropertyId значение Behavior->SupportPropertyId()
396       Перебор — for (const TSharedPtr<SRCPanelTreeNode>& ExposedEntity : DragDropOp->GetSelectedEntities())
398         Объявляет — const SRCPanelTreeNode::ENodeType NodeType = ExposedEntity->GetRCType();
399         Если (NodeType == SRCPanelTreeNode::FieldGroup)
401           Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroup = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(ExposedEntity))
403             Объявляет — const ERCFieldGroupType GroupType = FieldGroup->GetGroupType();
405             Если (GroupType == ERCFieldGroupType::PropertyId)
407               Если (bBehaviorSupportPropertyId)
409                 Вызывает AddAction(FieldGroup->GetFieldKey())
413             Иначе
413               Если (GroupType == ERCFieldGroupType::Owner)
415                 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> OwnerGroupChildren;
416                 Вызывает FieldGroup->GetNodeChildren(OwnerGroupChildren)
417                 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Child : OwnerGroupChildren)
419                   Если (Child->GetRCType() == SRCPanelTreeNode::Field)
421                     Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
423                       Если (ActionPanel->CanHaveActionForField(Child->GetRCId()))
425                         Вызывает AddAction(Child->GetRCId())
434         Иначе
434           Если (NodeType == SRCPanelTreeNode::Field)
436             Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
438               Если (ActionPanel->CanHaveActionForField(ExposedEntity->GetRCId()))
440                 Вызывает AddAction(ExposedEntity->GetRCId())
447   Иначе
447     Если (DragDropOperation->IsOfType<FFieldGroupDragDropOp>())
449       Если (TSharedPtr<FFieldGroupDragDropOp> DragDropOp = StaticCastSharedPtr<FFieldGroupDragDropOp>(DragDropOperation))
451         Если (URemoteControlPreset* Preset = GetPreset())
454           Объявляет — const FGuid GroupId = DragDropOp->GetGroupId();
455           Объявляет — const FRemoteControlPresetGroup* Group = Preset->Layout.GetGroup(GroupId);
457           Если (ensure(Group))
459             Объявляет — const TArray<FGuid> GroupFields = Group->GetFields();
462             Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
464               Перебор — for (const FGuid RemoteControlFieldId : GroupFields)
467                 Если (ActionPanel->CanHaveActionForField(RemoteControlFieldId))
469                   Вызывает AddAction(RemoteControlFieldId)
479 Возвращает FReply::Handled()
```

<a id="sym-895782"></a>

## SRCActionPanelList::OnAllowDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 483 · function

```
bool SRCActionPanelList::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 483–587

```
485 Если (DragDropOperation)
487   Если (DragDropOperation->IsOfType<FExposedEntityDragDrop>())
489     Если (const TSharedPtr<FExposedEntityDragDrop> DragDropOp = StaticCastSharedPtr<FExposedEntityDragDrop>(DragDropOperation))
492       Объявляет — bool bBehaviorSupportPropertyId = false;
493       Если (const TSharedPtr<FRCBehaviourModel>& BehaviorModel = GetBehaviourItem())
495         Если (const URCBehaviour* Behavior = BehaviorModel->GetBehaviour())
497           Записывает в bBehaviorSupportPropertyId значение Behavior->SupportPropertyId()
502       Перебор — for (const TSharedPtr<SRCPanelTreeNode>& ExposedEntity : DragDropOp->GetSelectedEntities())
504         Объявляет — const SRCPanelTreeNode::ENodeType NodeType = ExposedEntity->GetRCType();
505         Если (NodeType == SRCPanelTreeNode::FieldGroup)
507           Если (const TSharedPtr<SRCPanelExposedEntitiesGroup>& FieldGroup = StaticCastSharedPtr<SRCPanelExposedEntitiesGroup>(ExposedEntity))
509             Объявляет — const ERCFieldGroupType GroupType = FieldGroup->GetGroupType();
511             Если (GroupType == ERCFieldGroupType::PropertyId)
513               Если (bBehaviorSupportPropertyId)
515                 Возвращает true
519             Иначе
519               Если (GroupType == ERCFieldGroupType::Owner)
521                 Объявляет — TArray<TSharedPtr<SRCPanelTreeNode>> OwnerGroupChildren;
522                 Вызывает FieldGroup->GetNodeChildren(OwnerGroupChildren)
523                 Перебор — for (const TSharedPtr<SRCPanelTreeNode>& Child : OwnerGroupChildren)
525                   Если (Child->GetRCType() == SRCPanelTreeNode::Field)
527                     Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
530                       Если (ActionPanel->CanHaveActionForField(Child->GetRCId()))
532                         Возвращает true
541         Иначе
541           Если (NodeType == SRCPanelTreeNode::Field)
543             Если (const TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
546               Если (ActionPanel->CanHaveActionForField(ExposedEntity->GetRCId()))
548                 Возвращает true
555   Иначе
555     Если (DragDropOperation->IsOfType<FFieldGroupDragDropOp>())
557       Если (TSharedPtr<FFieldGroupDragDropOp> DragDropOp = StaticCastSharedPtr<FFieldGroupDragDropOp>(DragDropOperation))
559         Если (URemoteControlPreset* Preset = GetPreset())
562           Объявляет — const FGuid GroupId = DragDropOp->GetGroupId();
563           Объявляет — const FRemoteControlPresetGroup* Group = Preset->Layout.GetGroup(GroupId);
565           Если (ensure(Group))
567             Объявляет — const TArray<FGuid> GroupFields = Group->GetFields();
570             Перебор — for (const FGuid RemoteControlFieldId : GroupFields)
572               Если (TSharedPtr<SRCActionPanel> ActionPanel = GetActionPanel())
574                 Если (ActionPanel->CanHaveActionForField(RemoteControlFieldId))
576                   Возвращает true
586 Возвращает false
```

<a id="sym-895783"></a>

## SRCActionPanelList::OnSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCActionPanelList.h, строка 590 · function

```
void SRCActionPanelList::OnSelectionChanged(TSharedPtr<ActionType> InItem,ESelectInfo::Type)
```

AST · строки 590–598

```
592 Если (SelectedActionItem)
594   Вызывает SelectedActionItem->OnSelectionExit()
597 Записывает в SelectedActionItem значение InItem
```

<a id="sym-895784"></a>

## SRCBehaviourDetails::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 26 · function

```
void SRCBehaviourDetails::Construct(const FArguments & InArgs,TSharedRef<SRCActionPanel> InActionPanel,TSharedPtr<FRCBehaviourModel> InBehaviourItem)
```

AST · строки 26–91

```
28 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
30 Записывает в ActionPanelWeakPtr значение InActionPanel
31 Записывает в BehaviourItemWeakPtr значение InBehaviourItem
33 Объявляет — bool bIsEnabled = false;
35 Записывает в BehaviourDetailsBox значение SNew(SBox)
37 Если (InBehaviourItem.IsValid())
39   Записывает в BehaviourDetailsWidget значение InBehaviourItem->GetBehaviourDetailsWidget()
40   Записывает в bIsEnabled значение InBehaviourItem->IsBehaviourEnabled()
42 Иначе
44   Записывает в BehaviourDetailsWidget значение SNullWidget::NullWidget
47 Вызывает BehaviourDetailsBox->SetContent(BehaviourDetailsWidget.ToSharedRef())
49 Операция — ChildSlot .Padding(RCPanelStyle->PanelPadding) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] () { if (const TSharedPtr<FRCBehaviourModel>& Behavior = BehaviourItemWeakPtr.Pin()) { return Behavior->HasBehaviourDetailsWidget()? 0 : 1; } return 1; }) // Index 0 is for valid behavior + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) // Behaviour Specific Details Panel + SVerticalBox::Slot() .AutoHeight() [ BehaviourDetailsBox.ToSharedRef() ] // Spacer to fill the gap. + SVerticalBox::Slot() .Padding(0) .FillHeight(1.f) [ SNew(SSpacer) ] ] // Index 1 is for invalid behavior + SWidgetSwitcher::Slot() [ SNullWidget::NullWidget ] ]
90 Вызывает RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-895785"></a>

## SRCBehaviourDetails::Construct::__anon439c1e910102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 54 · function

```
SRCBehaviourDetails::Construct::__anon439c1e910102()
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — [this]
55 Если (const TSharedPtr<FRCBehaviourModel>& Behavior = BehaviourItemWeakPtr.Pin())
57   Возвращает Behavior->HasBehaviourDetailsWidget()? 0 : 1
59 Возвращает 1
```

<a id="sym-895786"></a>

## SRCBehaviourDetails::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 93 · function

```
void SRCBehaviourDetails::SetIsBehaviourEnabled(const bool bIsEnabled) const
```

AST · строки 93–101

```
95 Если (const TSharedPtr<FRCBehaviourModel> BehaviourItem = BehaviourItemWeakPtr.Pin())
97   Вызывает BehaviourItem->SetIsBehaviourEnabled(bIsEnabled)
99   Вызывает RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-895787"></a>

## SRCBehaviourDetails::SetNewBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 103 · function

```
void SRCBehaviourDetails::SetNewBehavior(const TSharedPtr<FRCBehaviourModel> & InBehaviourItem)
```

AST · строки 103–112

```
106 Объявляет — const TSharedPtr<FRCBehaviourModel>& CurrentBehavior = GetCurrentBehavior();
107 Если (CurrentBehavior != InBehaviourItem)
109   Записывает в BehaviourItemWeakPtr значение InBehaviourItem
110   Вызывает Refresh()
```

<a id="sym-895788"></a>

## SRCBehaviourDetails::GetCurrentBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 114 · function

```
TSharedPtr<FRCBehaviourModel> SRCBehaviourDetails::GetCurrentBehavior() const
```

AST · строки 114–121

```
116 Если (BehaviourItemWeakPtr.IsValid())
118   Возвращает BehaviourItemWeakPtr.Pin()
120 Возвращает nullptr
```

<a id="sym-895789"></a>

## SRCBehaviourDetails::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 123 · function

```
void SRCBehaviourDetails::RefreshIsBehaviourEnabled(const bool bIsEnabled) const
```

AST · строки 123–135

```
125 Если (BehaviourDetailsWidget && BehaviourTitleWidget)
127   Вызывает BehaviourDetailsWidget->SetEnabled(bIsEnabled)
128   Вызывает BehaviourTitleWidget->SetEnabled(bIsEnabled)
131 Если (const TSharedPtr<SRCActionPanel> ActionPanel = ActionPanelWeakPtr.Pin())
133   Вызывает ActionPanel->RefreshIsBehaviourEnabled(bIsEnabled)
```

<a id="sym-895790"></a>

## SRCBehaviourDetails::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.cpp, строка 137 · function

```
void SRCBehaviourDetails::Refresh()
```

AST · строки 137–161

```
139 Объявляет — const TSharedPtr<FRCBehaviourModel>& CurrentBehavior = GetCurrentBehavior();
141 Если (CurrentBehavior.IsValid() && CurrentBehavior->HasBehaviourDetailsWidget())
143   Записывает в BehaviourDetailsWidget значение CurrentBehavior->GetBehaviourDetailsWidget()
144   Объявляет — const bool bIsEnabled = CurrentBehavior->IsBehaviourEnabled();
146   Если (BehaviourDetailsWidget.IsValid() && BehaviourDetailsBox.IsValid())
148     Вызывает BehaviourDetailsBox->SetContent(BehaviourDetailsWidget.ToSharedRef())
151   Вызывает RefreshIsBehaviourEnabled(bIsEnabled)
153 Иначе
155   Записывает в BehaviourDetailsWidget значение SNullWidget::NullWidget
156   Если (BehaviourDetailsBox.IsValid())
158     Вызывает BehaviourDetailsBox->SetContent(BehaviourDetailsWidget.ToSharedRef())
```

<a id="sym-895791"></a>

## SRCBehaviourDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 19 · function

```
SRCBehaviourDetails::SLATE_BEGIN_ARGS(SRCBehaviourDetails)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-895792"></a>

## SRCBehaviourDetails::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 23 · prototype

```
SRCBehaviourDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895793"></a>

## SRCBehaviourDetails::SetIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 29 · prototype

```
void SRCBehaviourDetails::SetIsBehaviourEnabled(const bool bIsEnabled) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895786)

Комментарий исходника

```
Set the Enabled state of our parent Behaviour
```

<a id="sym-895794"></a>

## SRCBehaviourDetails::SetNewBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 32 · prototype

```
void SRCBehaviourDetails::SetNewBehavior(const TSharedPtr<FRCBehaviourModel> & InBehaviourItem)
```

[Разбор связанной реализации](symbols-0896.md#sym-895787)

Комментарий исходника

```
Set a new behavior for this Details widget
```

<a id="sym-895795"></a>

## SRCBehaviourDetails::GetCurrentBehavior

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 35 · prototype

```
TSharedPtr<FRCBehaviourModel> SRCBehaviourDetails::GetCurrentBehavior() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895788)

Комментарий исходника

```
Get the current Behavior used for this details
```

<a id="sym-895796"></a>

## SRCBehaviourDetails::RefreshIsBehaviourEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 39 · prototype

```
void SRCBehaviourDetails::RefreshIsBehaviourEnabled(const bool bIsEnabled) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895789)

Комментарий исходника

```
Refreshes the UI widgets enabled state depending on whether the parent behaviour is currently enabled
```

<a id="sym-895797"></a>

## SRCBehaviourDetails::Refresh

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCBehaviourDetails.h, строка 42 · prototype

```
void SRCBehaviourDetails::Refresh()
```

[Разбор связанной реализации](symbols-0896.md#sym-895790)

Комментарий исходника

```
Refresh the behaviour widgets
```

<a id="sym-895798"></a>

## SRCVirtualPropertyWidget::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 15 · function

```
void SRCVirtualPropertyWidget::Construct(const FArguments & InArgs,URCVirtualPropertySelfContainer * InVirtualProperty)
```

AST · строки 15–48

```
17 Если (!ensure(InVirtualProperty))
19   Завершает вызов без значения
22 Записывает в OnGenerateWidget значение InArgs._OnGenerateWidget
23 Записывает в OnExitingEditModeDelegate значение InArgs._OnExitingEditMode
25 Записывает в VirtualPropertyWeakPtr значение InVirtualProperty
27 Объявляет — TSharedRef<SWidget> VirtualPropertyDisplayWidget = SNullWidget::NullWidget;
29 Если (ensureMsgf(OnGenerateWidget.IsBound(), TEXT("OnGenerateWidget must be implemented for read-only display of the virtual property")))
31   Записывает в VirtualPropertyDisplayWidget значение OnGenerateWidget.Execute(InVirtualProperty)
34 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseDoubleClick(this, &SRCVirtualPropertyWidget::OnMouseDoubleClick) [ SAssignNew(VirtualPropertyWidgetBox, SBox) .VAlign(VAlign_Center) .Padding(FMargin(6.f)) [ VirtualPropertyDisplayWidget ] ] ]
```

<a id="sym-895799"></a>

## SRCVirtualPropertyWidget::OnMouseDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 50 · function

```
FReply SRCVirtualPropertyWidget::OnMouseDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 50–55

```
52 Вызывает EnterEditMode()
54 Возвращает FReply::Handled()
```

<a id="sym-895800"></a>

## SRCVirtualPropertyWidget::EnterEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 57 · function

```
void SRCVirtualPropertyWidget::EnterEditMode()
```

AST · строки 57–85

```
59 Если (bIsEditMode)
61   Завершает вызов без значения
64 Если (URCVirtualPropertySelfContainer* VirtualProperty = VirtualPropertyWeakPtr.Get())
66   Записывает в DetailTreeNodeWeakPtr значение UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty(VirtualProperty, PropertyRowGenerator)
68   Если (ensure(DetailTreeNodeWeakPtr.IsValid()))
70     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
72     Объявляет — TSharedRef<SWidget> Widget = UE::RCUIHelpers::GetGenericFieldWidget(DetailTreeNodeWeakPtr.Pin(), &PropertyHandle, true);
75     Вызывает VirtualPropertyWidgetBox->SetContent(Widget)
77     Если (ensure(PropertyHandle.IsValid()))
79       Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SRCVirtualPropertyWidget::OnPropertyValueChanged))
82     Записывает в bIsEditMode значение true
```

<a id="sym-895801"></a>

## SRCVirtualPropertyWidget::ExitEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 87 · function

```
void SRCVirtualPropertyWidget::ExitEditMode()
```

AST · строки 87–106

```
89 Если (!bIsEditMode)
91   Завершает вызов без значения
94 Если (ensure(OnGenerateWidget.IsBound()))
96   Объявляет — TSharedRef<SWidget> VirtualPropertyDisplayWidget = OnGenerateWidget.Execute(VirtualPropertyWeakPtr.Get());
99   Вызывает OnExitingEditModeDelegate.ExecuteIfBound()
102   Вызывает VirtualPropertyWidgetBox->SetContent(VirtualPropertyDisplayWidget)
105 Записывает в bIsEditMode значение false
```

<a id="sym-895802"></a>

## SRCVirtualPropertyWidget::OnPropertyValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 108 · function

```
void SRCVirtualPropertyWidget::OnPropertyValueChanged()
```

Передаёт управление ExitEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ExitEditMode()
```

<a id="sym-895803"></a>

## SRCVirtualPropertyWidget::AddEditContextMenuOption

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.cpp, строка 113 · function

```
void SRCVirtualPropertyWidget::AddEditContextMenuOption(FMenuBuilder & MenuBuilder)
```

AST · строки 113–120

```
115 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SRCVirtualPropertyWidget::EnterEditMode));
117 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ContextMenuEdit", "Edit"), LOCTEXT("ContextMenuEditTooltip", "Edit the selected value"), FSlateIcon(), Action)
```

<a id="sym-895804"></a>

## SRCVirtualPropertyWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 33 · function

```
SRCVirtualPropertyWidget::SLATE_BEGIN_ARGS(SRCVirtualPropertyWidget)
```

AST · строки 33–36

```
34 Инициализирует — : _OnGenerateWidget()
35 Пустое тело функции.
```

<a id="sym-895805"></a>

## SRCVirtualPropertyWidget::SLATE_EVENT

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 38 · prototype

```
SRCVirtualPropertyWidget::SLATE_EVENT(FOnGenerateWidget,OnGenerateWidget)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-895806"></a>

## SRCVirtualPropertyWidget::EnterEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 48 · prototype

```
void SRCVirtualPropertyWidget::EnterEditMode()
```

[Разбор связанной реализации](symbols-0896.md#sym-895800)

Комментарий исходника

```
Activates Edit Mode, generates a generic field widget for the virtual property to facilitate user entry
```

<a id="sym-895807"></a>

## SRCVirtualPropertyWidget::ExitEditMode

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 51 · prototype

```
void SRCVirtualPropertyWidget::ExitEditMode()
```

[Разбор связанной реализации](symbols-0896.md#sym-895801)

Комментарий исходника

```
Exits Edit Mode, restores the original read-only widget view as defined by the caller (via OnGenerateWidget)
```

<a id="sym-895808"></a>

## SRCVirtualPropertyWidget::AddEditContextMenuOption

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 54 · prototype

```
void SRCVirtualPropertyWidget::AddEditContextMenuOption(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0896.md#sym-895803)

Комментарий исходника

```
Automatically provides Right-click Edit support (invoked from FRCActionModel's GetContextMenuWidget function
```

<a id="sym-895809"></a>

## SRCVirtualPropertyWidget::OnMouseDoubleClick

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 62 · prototype

```
FReply SRCVirtualPropertyWidget::OnMouseDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895799)

Комментарий исходника

```
Double-click event for the border wrapping the Virtual Property widget. Provides Edit mode entry
```

<a id="sym-895810"></a>

## SRCVirtualPropertyWidget::OnPropertyValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Action/SRCVirtualPropertyWidget.h, строка 66 · prototype

```
void SRCVirtualPropertyWidget::OnPropertyValueChanged()
```

[Разбор связанной реализации](symbols-0896.md#sym-895802)

Комментарий исходника

```
Property value change listener for the generic field widget. Used to exit edit mode. 
This is used in lieu of regular commit events as we don't have access to the generic field widget's internals
```

<a id="sym-895811"></a>

## UE::RCLogicHelpers::CreateBlueprintWithDialog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicHelpers.cpp, строка 15 · function

```
UBlueprint * UE::RCLogicHelpers::CreateBlueprintWithDialog(UClass * InBlueprintParentClass,const UPackage * InSourcePackage,TSubclassOf<UBlueprint> InBlueprintClassType,TSubclassOf<UBlueprintGeneratedClass> InBlueprintGeneratedClassType)
```

Границы Ctags · строки 15–63

```
17 Объявляет — UBlueprint* NewBlueprint = nullptr;
19 Если (!InBlueprintParentClass)
21   Возвращает NewBlueprint
25 Объявляет — const FString ClassName = FBlueprintEditorUtils::GetClassNameWithoutSuffix(InBlueprintParentClass);
27 Объявляет — FString PathName = InSourcePackage->GetPathName();
28 Записывает в PathName значение FPaths::GetPath(PathName)
32 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
33 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
34 Записывает в SaveAssetDialogConfig.DefaultPath значение PathName
35 Записывает в SaveAssetDialogConfig.DefaultAssetName значение ClassName + TEXT("_New")
36 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
38 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
39 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
40 Если (!SaveObjectPath.IsEmpty())
42   Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
43   Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
44   Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
46   Объявляет — UPackage* Package = CreatePackage(*SavePackageName);
47   Если (ensure(Package))
49     Записывает в NewBlueprint значение FKismetEditorUtilities::CreateBlueprint(InBlueprintParentClass, Package, FName(*SaveAssetName), BPTYPE_Normal, InBlueprintClassType, InBlueprintGeneratedClassType)
51     Если (NewBlueprint)
54       Вызывает FAssetRegistryModule::AssetCreated(NewBlueprint)
57       Вызывает Package->MarkPackageDirty()
62 Возвращает NewBlueprint
```

<a id="sym-895812"></a>

## UE::RCLogicHelpers::OpenBlueprintEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicHelpers.cpp, строка 65 · function

```
bool UE::RCLogicHelpers::OpenBlueprintEditor(UBlueprint * InBlueprint)
```

Границы Ctags · строки 65–75

```
67 Если (InBlueprint)
69   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
70   Вызывает BlueprintEditorModule.CreateBlueprintEditor( EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), InBlueprint, false )
71   Возвращает true
74 Возвращает false
```

<a id="sym-895813"></a>

## UE::RCLogicHelpers::CreateBlueprintWithDialog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicHelpers.h, строка 16 · prototype

```
UBlueprint * UE::RCLogicHelpers::CreateBlueprintWithDialog(UClass * InBlueprintParentClass,const UPackage * InSourcePackage,TSubclassOf<UBlueprint> InBlueprintClassType,TSubclassOf<UBlueprintGeneratedClass> InBlueprintGeneratedCClassType)
```

[Разбор связанной реализации](symbols-0896.md#sym-895811)

Комментарий исходника

```
Launches the Create Blueprint dialog for creating custom Behaviour blueprints
```

<a id="sym-895814"></a>

## UE::RCLogicHelpers::OpenBlueprintEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicHelpers.h, строка 19 · prototype

```
bool UE::RCLogicHelpers::OpenBlueprintEditor(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0896.md#sym-895812)

Комментарий исходника

```
Opens the Blueprint Editor for a given custom Behaviour blueprint
```

<a id="sym-895815"></a>

## FRCLogicModeBase::FRCLogicModeBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.cpp, строка 8 · function

```
FRCLogicModeBase::FRCLogicModeBase(const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 8–10

```
8 Инициализирует — : PanelWeakPtr(InRemoteControlPanel)
9 Пустое тело функции.
```

<a id="sym-895816"></a>

## FRCLogicModeBase::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.cpp, строка 12 · function

```
TSharedRef<SWidget> FRCLogicModeBase::GetWidget() const
```

AST · строки 12–15

```
14 Возвращает SNew(STextBlock).Text(LOCTEXT("NotImplemented", "Not Implemented"))
```

<a id="sym-895817"></a>

## FRCLogicModeBase::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.cpp, строка 17 · function

```
URemoteControlPreset * FRCLogicModeBase::GetPreset() const
```

AST · строки 17–25

```
19 Если (!PanelWeakPtr.IsValid())
21   Возвращает nullptr
24 Возвращает PanelWeakPtr.Pin()->GetPreset()
```

<a id="sym-895818"></a>

## FRCLogicModeBase::GetRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.cpp, строка 27 · function

```
TSharedPtr<SRemoteControlPanel> FRCLogicModeBase::GetRemoteControlPanel() const
```

Возвращает результат PanelWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает PanelWeakPtr.Pin()
```

<a id="sym-895819"></a>

## FRCLogicModeBase::FRCLogicModeBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 21 · function

```
FRCLogicModeBase::FRCLogicModeBase()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-895820"></a>

## FRCLogicModeBase::FRCLogicModeBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 22 · prototype

```
FRCLogicModeBase::FRCLogicModeBase(const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895815)

<a id="sym-895821"></a>

## FRCLogicModeBase::~FRCLogicModeBase

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 24 · prototype

```
FRCLogicModeBase::~FRCLogicModeBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-895822"></a>

## FRCLogicModeBase::GetModelType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 27 · prototype

```
FName FRCLogicModeBase::GetModelType() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895823"></a>

## FRCLogicModeBase::GetWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 32 · prototype

```
TSharedRef<SWidget> FRCLogicModeBase::GetWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895816)

Комментарий исходника

```
Represents the widget to be rendered for associated UI Model.
Implemented by child classes to supply the row widget for various panel lists
```

<a id="sym-895824"></a>

## FRCLogicModeBase::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 35 · prototype

```
URemoteControlPreset * FRCLogicModeBase::GetPreset() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895817)

Комментарий исходника

```
Returns the Remote Control Preset object associated with us
```

<a id="sym-895825"></a>

## FRCLogicModeBase::GetRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 38 · prototype

```
TSharedPtr<SRemoteControlPanel> FRCLogicModeBase::GetRemoteControlPanel() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895818)

Комментарий исходника

```
Returns the Remote Control Preset object associated with us
```

<a id="sym-895826"></a>

## FRCLogicModeBase::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/RCLogicModeBase.h, строка 41 · prototype

```
int32 FRCLogicModeBase::RemoveModel()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895827"></a>

## SRCLogicPanelBase::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.cpp, строка 10 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCLogicPanelBase::Construct(const FArguments & InArgs,const TSharedRef<SRemoteControlPanel> & InPanel)
```

Выполняет присваивание PanelWeakPtr из InPanel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в PanelWeakPtr значение InPanel
```

<a id="sym-895828"></a>

## SRCLogicPanelBase::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.cpp, строка 17 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION URemoteControlPreset * SRCLogicPanelBase::GetPreset() const
```

AST · строки 17–25

```
19 Если (const TSharedPtr<SRemoteControlPanel> RemoteControlPanel = GetRemoteControlPanel())
21   Возвращает RemoteControlPanel->GetPreset()
24 Возвращает nullptr
```

<a id="sym-895829"></a>

## SRCLogicPanelBase::GetRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.cpp, строка 27 · function

```
TSharedPtr<SRemoteControlPanel> SRCLogicPanelBase::GetRemoteControlPanel() const
```

Возвращает результат PanelWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает PanelWeakPtr.Pin()
```

<a id="sym-895830"></a>

## SRCLogicPanelBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 23 · function

```
SRCLogicPanelBase::SLATE_BEGIN_ARGS(SRCLogicPanelBase)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-895831"></a>

## SRCLogicPanelBase::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 27 · prototype

```
SRCLogicPanelBase::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895832"></a>

## SRCLogicPanelBase::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 33 · prototype

```
URemoteControlPreset * SRCLogicPanelBase::GetPreset() const
```

Комментарий исходника

```
Returns the Remote Control Preset object associated with us
```

<a id="sym-895833"></a>

## SRCLogicPanelBase::GetRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 37 · prototype

```
TSharedPtr<SRemoteControlPanel> SRCLogicPanelBase::GetRemoteControlPanel() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895829)

Комментарий исходника

```
Returns the parent Remote Control Panel widget,
This is the main container holding all the Remote Control panels including Logic and Exposed Properties
```

<a id="sym-895834"></a>

## SRCLogicPanelBase::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 40 · prototype

```
void SRCLogicPanelBase::DeleteSelectedPanelItems()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895835"></a>

## SRCLogicPanelBase::CanDuplicateItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 43 · function

```
bool SRCLogicPanelBase::CanDuplicateItems() const
```

AST · строки 43–43

```
43 Возвращает !GetSelectedLogicItems().IsEmpty()
```

<a id="sym-895836"></a>

## SRCLogicPanelBase::DuplicateSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 46 · function

```
void SRCLogicPanelBase::DuplicateSelectedPanelItems()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-895837"></a>

## SRCLogicPanelBase::CanCopyItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 49 · function

```
bool SRCLogicPanelBase::CanCopyItems() const
```

AST · строки 49–49

```
49 Возвращает !GetSelectedLogicItems().IsEmpty()
```

<a id="sym-895838"></a>

## SRCLogicPanelBase::CopySelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 52 · function

```
void SRCLogicPanelBase::CopySelectedPanelItems()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-895839"></a>

## SRCLogicPanelBase::PasteItemsFromClipboard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 55 · function

```
void SRCLogicPanelBase::PasteItemsFromClipboard()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-895840"></a>

## SRCLogicPanelBase::CanPasteClipboardItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 58 · function

```
bool SRCLogicPanelBase::CanPasteClipboardItems(const TArrayView<const TObjectPtr<UObject>> InLogicClipboardItems) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-895841"></a>

## SRCLogicPanelBase::UpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 61 · function

```
void SRCLogicPanelBase::UpdateValue()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-895842"></a>

## SRCLogicPanelBase::CanUpdateValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 64 · function

```
bool SRCLogicPanelBase::CanUpdateValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-895843"></a>

## SRCLogicPanelBase::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 67 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCLogicPanelBase::GetSelectedLogicItems() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895844"></a>

## SRCLogicPanelBase::GetPasteItemMenuEntrySuffix

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 70 · function

```
FText SRCLogicPanelBase::GetPasteItemMenuEntrySuffix()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает FText::GetEmpty()
```

<a id="sym-895845"></a>

## SRCLogicPanelBase::RequestDeleteSelectedItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 73 · prototype

```
FReply SRCLogicPanelBase::RequestDeleteSelectedItem()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895846"></a>

## SRCLogicPanelBase::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelBase.h, строка 76 · prototype

```
FReply SRCLogicPanelBase::RequestDeleteAllItems()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895847"></a>

## SRCLogicPanelListBase::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 13 · function

```
void SRCLogicPanelListBase::Construct(const FArguments & InArgs,const TSharedRef<SRCLogicPanelBase> & InLogicParentPanel,const TSharedRef<SRemoteControlPanel> & InPanel)
```

AST · строки 13–18

```
15 Записывает в LogicPanelWeakPtr значение InLogicParentPanel
16 Записывает в RemoteControlPanelWeakPtr значение InPanel
17 Записывает в CommandList значение InPanel->GetCommandList()
```

<a id="sym-895848"></a>

## SRCLogicPanelListBase::GetContextMenuWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 20 · function

```
TSharedPtr<SWidget> SRCLogicPanelListBase::GetContextMenuWidget()
```

AST · строки 20–64

```
22 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection*/true, CommandList);
25 Вызывает MenuBuilder.BeginSection("Advanced")
26 Вызывает AddSpecialContextMenuOptions(MenuBuilder)
27 Вызывает MenuBuilder.EndSection()
30 Вызывает MenuBuilder.BeginSection("Common")
32 Объявляет — const FRemoteControlCommands& Commands = FRemoteControlCommands::Get();
34 Вызывает MenuBuilder.AddMenuEntry(Commands.CopyItem)
36 Объявляет — FText PasteItemLabel = LOCTEXT("Paste", "Paste");
37 Если (TSharedPtr<SRemoteControlPanel> RemoteControlPanel = RemoteControlPanelWeakPtr.Pin())
39   Если (TSharedPtr<SRCLogicPanelBase> LogicPanel = RemoteControlPanel->LogicClipboardItemSource)
41     Объявляет — const FText Suffix = LogicPanel->GetPasteItemMenuEntrySuffix();
42     Если (!Suffix.IsEmpty())
44       Записывает в PasteItemLabel значение FText::Format(FText::FromString("{0} ({1})"), PasteItemLabel, Suffix)
48 Вызывает MenuBuilder.AddMenuEntry(Commands.PasteItem, NAME_None, PasteItemLabel)
49 Вызывает MenuBuilder.AddMenuEntry(Commands.DuplicateItem)
50 Вызывает MenuBuilder.AddMenuEntry(Commands.UpdateValue)
51 Вызывает MenuBuilder.AddMenuEntry(Commands.DeleteEntity)
52 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DeleteAll", "Delete All"), LOCTEXT("ContextMenuEditTooltip", "Delete all the rows in this list"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SRCLogicPanelListBase::RequestDeleteAllItems), FCanExecuteAction::CreateSP(this, &SRCLogicPanelListBase::CanDeleteAllItems)))
58 Вызывает MenuBuilder.EndSection()
60 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
61 Записывает в ContextMenuWidgetCached значение MenuWidget
63 Возвращает MenuWidget
```

<a id="sym-895849"></a>

## SRCLogicPanelListBase::CanDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 66 · function

```
bool SRCLogicPanelListBase::CanDeleteAllItems() const
```

AST · строки 66–74

```
68 Если (TSharedPtr<SRemoteControlPanel> RemoteControlPanel = RemoteControlPanelWeakPtr.Pin())
70   Возвращает !RemoteControlPanel->IsModeActive(ERCPanelMode::Live)
73 Возвращает false
```

<a id="sym-895850"></a>

## SRCLogicPanelListBase::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 76 · function

```
void SRCLogicPanelListBase::RequestDeleteAllItems()
```

AST · строки 76–82

```
78 Если (TSharedPtr<SRCLogicPanelBase> LogicParentPanel = LogicPanelWeakPtr.Pin())
80   Вызывает LogicParentPanel->RequestDeleteAllItems()
```

<a id="sym-895851"></a>

## SRCLogicPanelListBase::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 84 · function

```
int32 SRCLogicPanelListBase::RemoveModel(const TSharedPtr<FRCLogicModeBase> InModel)
```

AST · строки 84–104

```
86 Если (!InModel.IsValid())
88   Возвращает 0
91 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveModel", "Remove Model"));
93 Объявляет — const int32 RemovedCount = InModel->RemoveModel();
95 Если (RemovedCount == 0)
97   Вызывает Transaction.Cancel()
98   Возвращает 0
101 Вызывает UpdateEntityUsage()
103 Возвращает RemovedCount
```

<a id="sym-895852"></a>

## SRCLogicPanelListBase::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.cpp, строка 106 · function

```
void SRCLogicPanelListBase::UpdateEntityUsage()
```

AST · строки 106–115

```
108 Если (TSharedPtr<SRemoteControlPanel> RCPanel = GetRemoteControlPanel())
110   Если (TSharedPtr<SRCPanelExposedEntitiesList> EntitiesList = RCPanel->GetEntityList())
112     Вызывает EntitiesList->UpdateEntityUsage()
```

<a id="sym-895853"></a>

## SRCLogicPanelListBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 28 · function

```
SRCLogicPanelListBase::SLATE_BEGIN_ARGS(SRCLogicPanelListBase)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-895854"></a>

## SRCLogicPanelListBase::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 32 · prototype

```
SRCLogicPanelListBase::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895855"></a>

## SRCLogicPanelListBase::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 38 · prototype

```
bool SRCLogicPanelListBase::IsEmpty() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895856"></a>

## SRCLogicPanelListBase::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 41 · prototype

```
int32 SRCLogicPanelListBase::Num() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895857"></a>

## SRCLogicPanelListBase::NumSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 44 · prototype

```
int32 SRCLogicPanelListBase::NumSelectedLogicItems() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895858"></a>

## SRCLogicPanelListBase::IsListFocused

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 47 · prototype

```
bool SRCLogicPanelListBase::IsListFocused() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895859"></a>

## SRCLogicPanelListBase::DeleteSelectedPanelItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 50 · prototype

```
void SRCLogicPanelListBase::DeleteSelectedPanelItems()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895860"></a>

## SRCLogicPanelListBase::GetSelectedLogicItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 53 · prototype

```
TArray<TSharedPtr<FRCLogicModeBase>> SRCLogicPanelListBase::GetSelectedLogicItems()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895861"></a>

## SRCLogicPanelListBase::AddNewLogicItem

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 56 · function

```
void SRCLogicPanelListBase::AddNewLogicItem(UObject * InLogicItem)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-895862"></a>

## SRCLogicPanelListBase::GetContextMenuWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 59 · prototype

```
TSharedPtr<SWidget> SRCLogicPanelListBase::GetContextMenuWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895848)

Комментарий исходника

```
Builds the right-click context menu populated with generic actions (based on UI Commands)
```

<a id="sym-895863"></a>

## SRCLogicPanelListBase::AddSpecialContextMenuOptions

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 62 · function

```
void SRCLogicPanelListBase::AddSpecialContextMenuOptions(FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-895864"></a>

## SRCLogicPanelListBase::GetRemoteControlPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 64 · function

```
TSharedPtr<SRemoteControlPanel> SRCLogicPanelListBase::GetRemoteControlPanel()
```

Возвращает результат RemoteControlPanelWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает RemoteControlPanelWeakPtr.Pin()
```

<a id="sym-895865"></a>

## SRCLogicPanelListBase::SelectSource_Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 69 · function

```
void SRCLogicPanelListBase::SelectSource_Execute()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-895866"></a>

## SRCLogicPanelListBase::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 74 · prototype

```
void SRCLogicPanelListBase::Reset()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895867"></a>

## SRCLogicPanelListBase::BroadcastOnItemRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 78 · prototype

```
void SRCLogicPanelListBase::BroadcastOnItemRemoved()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895868"></a>

## SRCLogicPanelListBase::GetPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 81 · prototype

```
URemoteControlPreset * SRCLogicPanelListBase::GetPreset()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-895869"></a>

## SRCLogicPanelListBase::RemoveModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 84 · prototype

```
int32 SRCLogicPanelListBase::RemoveModel(const TSharedPtr<FRCLogicModeBase> InModel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895851)

Комментарий исходника

```
Removes the given UI model item from the list of UI models for this panel list
```

<a id="sym-895870"></a>

## SRCLogicPanelListBase::CanDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 87 · prototype

```
bool SRCLogicPanelListBase::CanDeleteAllItems() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895849)

Комментарий исходника

```
Returns true when we can delete all items.
```

<a id="sym-895871"></a>

## SRCLogicPanelListBase::RequestDeleteAllItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 90 · prototype

```
void SRCLogicPanelListBase::RequestDeleteAllItems()
```

[Разбор связанной реализации](symbols-0896.md#sym-895850)

Комментарий исходника

```
Requests the parent logic panel to delete all items in this list
```

<a id="sym-895872"></a>

## SRCLogicPanelListBase::DeleteItemsFromLogicPanel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 101 · function

```
bool SRCLogicPanelListBase::DeleteItemsFromLogicPanel(TArray<TSharedPtr<T>> & ItemsSource,const TArray<TSharedPtr<T>> & SelectedItems)
```

AST · строки 101–134

```
103 Объявляет — bool bIsDeleted = false;
104 Перебор — for (const TSharedPtr<T> SelectedItem : SelectedItems)
106   Если (SelectedItem.IsValid())
109     Объявляет — const int32 RemoveCount = RemoveModel(SelectedItem);
110     Если (RemoveCount > 0)
112       Записывает в bIsDeleted значение true
115       Объявляет — const int32 RemoveModelItemIndex = ItemsSource.IndexOfByPredicate([SelectedItem](TSharedPtr<T> InModel) { return SelectedItem == InModel; });
120       Если (RemoveModelItemIndex > INDEX_NONE)
122         Вызывает ItemsSource.RemoveAt(RemoveModelItemIndex)
128 Если (bIsDeleted)
130   Вызывает BroadcastOnItemRemoved()
131   Вызывает Reset()
133 Возвращает bIsDeleted
```

<a id="sym-895873"></a>

## SRCLogicPanelListBase::DeleteItemsFromLogicPanel::__anond7b3e4290102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 116 · function

```
SRCLogicPanelListBase::DeleteItemsFromLogicPanel::__anond7b3e4290102(TSharedPtr<T> InModel)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [SelectedItem]
117 Возвращает SelectedItem == InModel
```

<a id="sym-895874"></a>

## SRCLogicPanelListBase::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/BaseLogicUI/SRCLogicPanelListBase.h, строка 145 · prototype

```
void SRCLogicPanelListBase::UpdateEntityUsage()
```

[Разбор связанной реализации](symbols-0896.md#sym-895852)

<a id="sym-895875"></a>

## FRCBehaviourBindModel::FRCBehaviourBindModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.cpp, строка 13 · function

```
FRCBehaviourBindModel::FRCBehaviourBindModel(URCBehaviourBind * BindBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 13–17

```
14 Инициализирует — : FRCBehaviourModel(BindBehaviour, InRemoteControlPanel) , BindBehaviourWeakPtr(BindBehaviour)
16 Пустое тело функции.
```

<a id="sym-895876"></a>

## FRCBehaviourBindModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.cpp, строка 19 · function

```
bool FRCBehaviourBindModel::HasBehaviourDetailsWidget()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-895877"></a>

## FRCBehaviourBindModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.cpp, строка 24 · function

```
TSharedRef<SWidget> FRCBehaviourBindModel::GetBehaviourDetailsWidget()
```

AST · строки 24–27

```
26 Возвращает SAssignNew(BehaviourDetailsWidget, SRCBehaviourBind, SharedThis(this))
```

<a id="sym-895878"></a>

## FRCBehaviourBindModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.cpp, строка 29 · function

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourBindModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

AST · строки 29–32

```
31 Возвращает SNew(SRCActionPanelList<FRCActionBindModel>, InActionPanel, SharedThis(this))
```

<a id="sym-895879"></a>

## FRCBehaviourBindModel::GetBindBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.cpp, строка 34 · function

```
URCBehaviourBind * FRCBehaviourBindModel::GetBindBehaviour() const
```

AST · строки 34–37

```
36 Возвращает Cast<URCBehaviourBind>(GetBehaviour())
```

<a id="sym-895880"></a>

## FRCBehaviourBindModel::FRCBehaviourBindModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.h, строка 21 · prototype

```
FRCBehaviourBindModel::FRCBehaviourBindModel(URCBehaviourBind * BindBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895875)

<a id="sym-895881"></a>

## FRCBehaviourBindModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.h, строка 24 · prototype

```
bool FRCBehaviourBindModel::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895876)

Комментарий исходника

```
Returns true if this behaviour have a details widget or false if not
```

<a id="sym-895882"></a>

## FRCBehaviourBindModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.h, строка 27 · prototype

```
TSharedRef<SWidget> FRCBehaviourBindModel::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895877)

Комментарий исходника

```
Builds a Behaviour specific details widget for Bind Behaviour
```

<a id="sym-895883"></a>

## FRCBehaviourBindModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.h, строка 30 · prototype

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourBindModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895878)

Комментарий исходника

```
The Actions List widget to be used for Bind Behaviour
```

<a id="sym-895884"></a>

## FRCBehaviourBindModel::GetBindBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/RCBehaviourBindModel.h, строка 33 · prototype

```
URCBehaviourBind * FRCBehaviourBindModel::GetBindBehaviour() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895879)

Комментарий исходника

```
Fetches the Bind Behaviour UObject model
```

<a id="sym-895885"></a>

## SRCBehaviourBind::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/SRCBehaviourBind.cpp, строка 13 · function

```
void SRCBehaviourBind::Construct(const FArguments & InArgs,TSharedRef<FRCBehaviourBindModel> InBehaviourItem)
```

AST · строки 13–47

```
15 Записывает в BindBehaviourItemWeakPtr значение InBehaviourItem
17 Операция — ChildSlot .Padding(8.f, 4.f) [ SNew(SHorizontalBox) // Label + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AllowNumericInputLabel", "Allow numeric inputs as strings")) ] // Checkbox + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(FMargin(10.f)) [ SAssignNew(CheckboxAllowNumericInput, SCheckBox) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SRCBehaviourBind::OnAllowNumericCheckboxChanged) ] ]
43 Если (const URCBehaviourBind* BindBehaviour = InBehaviourItem->GetBindBehaviour())
45   Вызывает CheckboxAllowNumericInput->SetIsChecked(BindBehaviour->AreNumericInputsAllowedAsStrings() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-895886"></a>

## SRCBehaviourBind::OnAllowNumericCheckboxChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/SRCBehaviourBind.cpp, строка 49 · function

```
void SRCBehaviourBind::OnAllowNumericCheckboxChanged(ECheckBoxState NewState)
```

AST · строки 49–60

```
51 Если (TSharedPtr<const FRCBehaviourBindModel> BehaviourItem = BindBehaviourItemWeakPtr.Pin())
53   Если (URCBehaviourBind* BindBehaviour = BehaviourItem->GetBindBehaviour())
56     Вызывает BindBehaviour->SetAllowNumericInputAsStrings((NewState == ECheckBoxState::Checked))
```

<a id="sym-895887"></a>

## SRCBehaviourBind::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/SRCBehaviourBind.h, строка 23 · function

```
SRCBehaviourBind::SLATE_BEGIN_ARGS(SRCBehaviourBind)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-895888"></a>

## SRCBehaviourBind::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/SRCBehaviourBind.h, строка 27 · prototype

```
SRCBehaviourBind::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895889"></a>

## SRCBehaviourBind::OnAllowNumericCheckboxChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Bind/SRCBehaviourBind.h, строка 35 · prototype

```
void SRCBehaviourBind::OnAllowNumericCheckboxChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0896.md#sym-895886)

Комментарий исходника

```
Called when the checkbox state changes for "Allow Numeric Input As Strings"
```

<a id="sym-895890"></a>

## FRCBehaviourConditionalModel::FRCBehaviourConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 21 · function

```
FRCBehaviourConditionalModel::FRCBehaviourConditionalModel(URCBehaviourConditional * ConditionalBehaviour)
```

AST · строки 21–26

```
22 Инициализирует — : FRCBehaviourModel(ConditionalBehaviour) , ConditionalBehaviourWeakPtr(ConditionalBehaviour)
25 Вызывает CreateComparandInputField()
```

<a id="sym-895891"></a>

## FRCBehaviourConditionalModel::GetConditionalBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 28 · function

```
URCBehaviourConditional * FRCBehaviourConditionalModel::GetConditionalBehaviour()
```

AST · строки 28–31

```
30 Возвращает Cast<URCBehaviourConditional>(GetBehaviour())
```

<a id="sym-895892"></a>

## FRCBehaviourConditionalModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 33 · function

```
URCAction * FRCBehaviourConditionalModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

AST · строки 33–45

```
35 Объявляет — URCAction* NewAction = nullptr;
37 Если (URCBehaviourConditional* ConditionalBehaviour = GetConditionalBehaviour())
39   Записывает в NewAction значение ConditionalBehaviour->AddConditionalAction(InRemoteControlField, Condition, ConditionalBehaviour->Comparand)
41   Вызывает OnActionAdded(NewAction)
44 Возвращает NewAction
```

<a id="sym-895893"></a>

## FRCBehaviourConditionalModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 47 · function

```
bool FRCBehaviourConditionalModel::HasBehaviourDetailsWidget()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-895894"></a>

## FRCBehaviourConditionalModel::CreateComparandInputField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 52 · function

```
void FRCBehaviourConditionalModel::CreateComparandInputField()
```

AST · строки 52–84

```
54 Если (URCBehaviourConditional* ConditionalBehaviour = GetConditionalBehaviour())
56   Если (URCController* Controller = ConditionalBehaviour->ControllerWeakPtr.Get())
58     Объявляет — TObjectPtr<URCVirtualPropertySelfContainer>& Comparand = ConditionalBehaviour->Comparand;
59     Объявляет — URCVirtualPropertySelfContainer* PreviousComparand = Comparand;
62     Записывает в Comparand значение NewObject<URCVirtualPropertySelfContainer>(ConditionalBehaviour)
64     Если (PreviousComparand)
67       Вызывает Comparand->DuplicatePropertyWithCopy(PreviousComparand)
69     Иначе
71       Вызывает Comparand->DuplicateProperty(FName("Comparand"), Controller->GetProperty())
75     Если (FProperty* ComparandProperty = Comparand->GetProperty())
77       Вызывает ComparandProperty->RemoveMetaData(TEXT("AllowPreserveRatio"))
81     Записывает в DetailTreeNodeWeakPtr значение UE::RCUIHelpers::GetDetailTreeNodeForVirtualProperty(Comparand, PropertyRowGenerator)
```

<a id="sym-895895"></a>

## FRCBehaviourConditionalModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 86 · function

```
TSharedRef<SWidget> FRCBehaviourConditionalModel::GetBehaviourDetailsWidget()
```

AST · строки 86–89

```
88 Возвращает SAssignNew(BehaviourDetailsWidget, SRCBehaviourConditional, SharedThis(this))
```

<a id="sym-895896"></a>

## FRCBehaviourConditionalModel::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 91 · function

```
void FRCBehaviourConditionalModel::OnActionAdded(URCAction * Action)
```

AST · строки 91–102

```
93 Если (URCBehaviourConditional* ConditionalBehaviour = GetConditionalBehaviour())
95   Вызывает ConditionalBehaviour->OnActionAdded(Action, Condition, ConditionalBehaviour->Comparand)
98   Вызывает CreateComparandInputField()
100   Вызывает BehaviourDetailsWidget->RefreshPropertyWidget()
```

<a id="sym-895897"></a>

## FRCBehaviourConditionalModel::GetComparandFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 104 · function

```
TSharedRef<SWidget> FRCBehaviourConditionalModel::GetComparandFieldWidget() const
```

AST · строки 104–126

```
106 Если (const TSharedPtr<IDetailTreeNode> DetailTreeNode = DetailTreeNodeWeakPtr.Pin())
108   Если (TSharedPtr<IPropertyHandle> PropertyHandle = DetailTreeNode->CreatePropertyHandle())
110     Если (URCBehaviour* Behaviour = GetBehaviour())
112       Если (URCVirtualPropertyBase* Controller = Behaviour->ControllerWeakPtr.Get())
114         Если (const TSharedPtr<SWidget>& CustomControllerWidget = IRemoteControlUIModule::Get().CreateCustomControllerWidget(Controller, PropertyHandle.ToSharedRef()))
116           Возвращает CustomControllerWidget.ToSharedRef()
122   Возвращает UE::RCUIHelpers::GetGenericFieldWidget(DetailTreeNode)
125 Возвращает SNullWidget::NullWidget
```

<a id="sym-895898"></a>

## FRCBehaviourConditionalModel::SetSelectedConditionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 128 · function

```
void FRCBehaviourConditionalModel::SetSelectedConditionType(const ERCBehaviourConditionType InCondition)
```

Выполняет присваивание Condition из InCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в Condition значение InCondition
```

<a id="sym-895899"></a>

## FRCBehaviourConditionalModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.cpp, строка 133 · function

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourConditionalModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

AST · строки 133–136

```
135 Возвращает SNew(SRCActionPanelList<FRCActionConditionalModel>, InActionPanel, SharedThis(this))
```

<a id="sym-895900"></a>

## FRCBehaviourConditionalModel::FRCBehaviourConditionalModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 25 · prototype

```
FRCBehaviourConditionalModel::FRCBehaviourConditionalModel(URCBehaviourConditional * IsEqualBehaviour)
```

[Разбор связанной реализации](symbols-0896.md#sym-895890)

<a id="sym-895901"></a>

## FRCBehaviourConditionalModel::GetConditionalBehaviour

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 28 · prototype

```
URCBehaviourConditional * FRCBehaviourConditionalModel::GetConditionalBehaviour()
```

[Разбор связанной реализации](symbols-0896.md#sym-895891)

Комментарий исходника

```
Fetches the Conditional Behaviour UObject
```

<a id="sym-895902"></a>

## FRCBehaviourConditionalModel::AddAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 31 · prototype

```
URCAction * FRCBehaviourConditionalModel::AddAction(const TSharedRef<const FRemoteControlField> InRemoteControlField)
```

[Разбор связанной реализации](symbols-0896.md#sym-895892)

Комментарий исходника

```
Add a Logic Action using a remote control field as input
```

<a id="sym-895903"></a>

## FRCBehaviourConditionalModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 34 · prototype

```
bool FRCBehaviourConditionalModel::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895893)

Комментарий исходника

```
Returns true if this behaviour have a details widget or false if not
```

<a id="sym-895904"></a>

## FRCBehaviourConditionalModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 37 · prototype

```
TSharedRef<SWidget> FRCBehaviourConditionalModel::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895895)

Комментарий исходника

```
Builds a Behaviour specific details widget enabling the user to define Conditions
```

<a id="sym-895905"></a>

## FRCBehaviourConditionalModel::GetComparandFieldWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 40 · prototype

```
TSharedRef<SWidget> FRCBehaviourConditionalModel::GetComparandFieldWidget() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895897)

Комментарий исходника

```
Builds the Comparand input field's widget which enables the user to enter values to compare with
```

<a id="sym-895906"></a>

## FRCBehaviourConditionalModel::SetSelectedConditionType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 43 · prototype

```
void FRCBehaviourConditionalModel::SetSelectedConditionType(const ERCBehaviourConditionType InCondition)
```

[Разбор связанной реализации](symbols-0896.md#sym-895898)

Комментарий исходника

```
Updates the condition type selected by the user for Conditional Behaviour
```

<a id="sym-895907"></a>

## FRCBehaviourConditionalModel::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 46 · prototype

```
TSharedPtr<SRCLogicPanelListBase> FRCBehaviourConditionalModel::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895899)

Комментарий исходника

```
The Actions List widget to be used for Conditional Behaviour
```

<a id="sym-895908"></a>

## FRCBehaviourConditionalModel::OnActionAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 53 · prototype

```
void FRCBehaviourConditionalModel::OnActionAdded(URCAction * Action)
```

[Разбор связанной реализации](symbols-0896.md#sym-895896)

Комментарий исходника

```
Invoked by parent class after an action has been added from UI
```

<a id="sym-895909"></a>

## FRCBehaviourConditionalModel::CreateComparandInputField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/RCBehaviourConditionalModel.h, строка 58 · prototype

```
void FRCBehaviourConditionalModel::CreateComparandInputField()
```

[Разбор связанной реализации](symbols-0896.md#sym-895894)

Комментарий исходника

```
Builds a generic value widget of the Controller's type
This is used to store the Comparand's value as entered by the user
```

<a id="sym-895910"></a>

## SRCBehaviourConditional::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.cpp, строка 27 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCBehaviourConditional::Construct(const FArguments & InArgs,TSharedRef<FRCBehaviourConditionalModel> InBehaviourItem)
```

AST · строки 27–136

```
29 Записывает в ConditionalBehaviourItemWeakPtr значение InBehaviourItem
31 Записывает в RCPanelStyle значение &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel")
33 Если (URCBehaviourConditional* Behaviour = Cast<URCBehaviourConditional>(InBehaviourItem->GetBehaviour()))
35   Если (URCController* Controller = Behaviour->ControllerWeakPtr.Get())
37     Объявляет — auto AddCondition = [this](ERCBehaviourConditionType InConditionType) { Conditions.Add(MakeShared<ERCBehaviourConditionType>(InConditionType)); };
42     Вызывает AddCondition(ERCBehaviourConditionType::IsEqual)
44     Если (Controller->IsNumericType())
46       Вызывает AddCondition(ERCBehaviourConditionType::IsLesserThan)
47       Вызывает AddCondition(ERCBehaviourConditionType::IsGreaterThan)
48       Вызывает AddCondition(ERCBehaviourConditionType::IsLesserThanOrEqualTo)
49       Вызывает AddCondition(ERCBehaviourConditionType::IsGreaterThanOrEqualTo)
52     Вызывает AddCondition(ERCBehaviourConditionType::Else)
56 Операция — ChildSlot .Padding(8.f, 4.f) [ SNew(SHorizontalBox) // Conditions Panel + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.5f) [ SNew(SVerticalBox) // Conditions Panel Title + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(FMargin(3.f)) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ConditionsPanelTitle", "Condition")) .Font(FRemoteControlPanelStyle::Get()->GetFontStyle("RemoteControlPanel.Actions.ValuePanelHeader")) ] // Conditions List + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(FMargin(3.f)) .AutoHeight() [ SAssignNew(ListViewConditions, SListView<TSharedPtr<ERCBehaviourConditionType>>) .ListItemsSource(&Conditions) .Orientation(Orient_Horizontal) // Horizontal List .OnSelectionChanged(this, &SRCBehaviourConditional::OnConditionsListSelectionChanged) .OnGenerateRow(this, &SRCBehaviourConditional::OnGenerateWidgetForConditionsList) // @todo: Add dark background for list as per Figma ] ] // Vertical Separator + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0.f)) .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) .SeparatorImage(FAppStyle::Get().GetBrush("Separator")) .Thickness(2.5f) ] // Comparand Panel + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.5f) [ SNew(SVerticalBox) // Comparand Label + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(FMargin(3.f)) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ConditionsPanelComparandLabel", "Input Value")) .Font(FRemoteControlPanelStyle::Get()->GetFontStyle("RemoteControlPanel.Actions.ValuePanelHeader")) ] // Comparand Value Widget + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(FMargin(3.f)) .AutoHeight() [ SAssignNew(ComparandFieldBoxWidget, SBox) [ InBehaviourItem->GetComparandFieldWidget() ] ] ] ]
135 Вызывает ListViewConditions->SetSelection(Conditions[0], ESelectInfo::Direct)
```

<a id="sym-895911"></a>

## SRCBehaviourConditional::Construct::__anonde12382f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.cpp, строка 38 · function

```
SRCBehaviourConditional::Construct::__anonde12382f0102(ERCBehaviourConditionType InConditionType)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Вызывает Conditions.Add(MakeShared<ERCBehaviourConditionType>(InConditionType))
```

<a id="sym-895912"></a>

## SRCBehaviourConditional::RefreshPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.cpp, строка 140 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCBehaviourConditional::RefreshPropertyWidget()
```

AST · строки 140–149

```
142 Если (ComparandFieldBoxWidget)
144   Если (TSharedPtr<const FRCBehaviourConditionalModel> BehaviourItem = ConditionalBehaviourItemWeakPtr.Pin())
146     Вызывает ComparandFieldBoxWidget->SetContent(BehaviourItem->GetComparandFieldWidget())
```

<a id="sym-895913"></a>

## SRCBehaviourConditional::OnGenerateWidgetForConditionsList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.cpp, строка 151 · function

```
TSharedRef<ITableRow> SRCBehaviourConditional::OnGenerateWidgetForConditionsList(TSharedPtr<ERCBehaviourConditionType> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 151–176

```
153 Объявляет — FText ConditionDisplayText;
155 Если (TSharedPtr<const FRCBehaviourConditionalModel> BehaviourItem = ConditionalBehaviourItemWeakPtr.Pin())
157   Если (URCBehaviourConditional* ConditionalBehaviour = Cast<URCBehaviourConditional>(BehaviourItem->GetBehaviour()))
159     Если (InItem.IsValid())
161       Записывает в ConditionDisplayText значение ConditionalBehaviour->GetConditionTypeAsText(*InItem.Get())
166 Возвращает SNew(STableRow<TSharedPtr<FText>>, OwnerTable) .Style(&RCPanelStyle->TableRowStyle) [ SNew(SBox) .Padding(FMargin(6.f)) [ SNew(STextBlock).Text(ConditionDisplayText) ] ]
```

<a id="sym-895914"></a>

## SRCBehaviourConditional::OnConditionsListSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.cpp, строка 178 · function

```
void SRCBehaviourConditional::OnConditionsListSelectionChanged(TSharedPtr<ERCBehaviourConditionType> InItem,ESelectInfo::Type)
```

AST · строки 178–195

```
180 Если (!ensure(InItem.IsValid()))
182   Завершает вызов без значения
185 Объявляет — const ERCBehaviourConditionType ConditionType = *InItem.Get();
187 Если (TSharedPtr<FRCBehaviourConditionalModel> BehaviourItem = ConditionalBehaviourItemWeakPtr.Pin())
189   Записывает в BehaviourItem->Condition значение ConditionType
193 Объявляет — const EVisibility bComparandFieldVisibility = (ConditionType == ERCBehaviourConditionType::Else) ? EVisibility::Hidden : EVisibility::Visible;
194 Вызывает ComparandFieldBoxWidget->SetVisibility(bComparandFieldVisibility)
```

<a id="sym-895915"></a>

## SRCBehaviourConditional::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.h, строка 28 · function

```
SRCBehaviourConditional::SLATE_BEGIN_ARGS(SRCBehaviourConditional)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-895916"></a>

## SRCBehaviourConditional::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.h, строка 32 · prototype

```
SRCBehaviourConditional::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895917"></a>

## SRCBehaviourConditional::RefreshPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.h, строка 40 · prototype

```
void SRCBehaviourConditional::RefreshPropertyWidget()
```

Комментарий исходника

```
Refreshes the Comparand input field.
This needs to be performed each time the user creates a new Action, because the previous Comparand field has been consumed
and so we create a new virtual property Comparand with whose memory the UI widget needs to be rebound.
```

<a id="sym-895918"></a>

## SRCBehaviourConditional::OnGenerateWidgetForConditionsList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.h, строка 44 · prototype

```
TSharedRef<ITableRow> SRCBehaviourConditional::OnGenerateWidgetForConditionsList(TSharedPtr<ERCBehaviourConditionType> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895913)

Комментарий исходника

```
OnGenerateRow delegate for the Conditions List
```

<a id="sym-895919"></a>

## SRCBehaviourConditional::OnConditionsListSelectionChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Conditional/SRCBehaviourConditional.h, строка 47 · prototype

```
void SRCBehaviourConditional::OnConditionsListSelectionChanged(TSharedPtr<ERCBehaviourConditionType> InItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0896.md#sym-895914)

Комментарий исходника

```
OnSelectionChanged delegate for the Conditions List
```

<a id="sym-895920"></a>

## FRCSetAssetByPathBehaviorModelNew::FRCSetAssetByPathBehaviorModelNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 40 · function

```
FRCSetAssetByPathBehaviorModelNew::FRCSetAssetByPathBehaviorModelNew(URCSetAssetByPathBehaviorNew * InSetAssetByPathBehavior,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 40–44

```
41 Инициализирует — : FRCBehaviourModel(InSetAssetByPathBehavior, InRemoteControlPanel)
43 Записывает в SetAssetByPathBehaviorWeakPtr значение InSetAssetByPathBehavior
```

<a id="sym-895921"></a>

## FRCSetAssetByPathBehaviorModelNew::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 46 · function

```
void FRCSetAssetByPathBehaviorModelNew::Initialize()
```

AST · строки 46–102

```
48 Записывает в PreviewPathWidget значение SNew(SHorizontalBox)
49 Записывает в PathArrayWidget значение SNew(SBox)
51 Записывает в ElementsView значение SNew(SListView<TSharedPtr<FRCPathBehaviorElementRow>>) .ListItemsSource(&ElementItems) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &FRCSetAssetByPathBehaviorModelNew::OnGenerateWidgetForList)
56 Записывает в ValidationImage значение SNew(SImage) .DesiredSizeOverride(FVector2D(12))
59 Объявляет — FPropertyRowGeneratorArgs ArgsRowGeneratorArray;
60 Записывает в ArgsRowGeneratorArray.NotifyHook значение this
61 Записывает в PropertyRowGeneratorArray значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(ArgsRowGeneratorArray)
63 Вызывает PropertyRowGeneratorArray->RegisterInstancedCustomPropertyTypeLayout( FRCAssetPathElementNew::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda( [ThisWeak = SharedThis(this).ToWeakPtr()]() { return FRCAssetPathElementCustomization::MakeInstance(ThisWeak.Pin()); } ) )
73 Если (URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = SetAssetByPathBehaviorWeakPtr.Get())
75   Вызывает PropertyRowGeneratorArray->SetStructure(MakeShareable(new FStructOnScope(FRCSetAssetPathNew::StaticStruct(), (uint8*)&SetAssetByPathBehavior->PathStruct)))
77   Вызывает PropertyRowGeneratorArray->OnFinishedChangingProperties().AddLambda([this](const FPropertyChangedEvent& InEvent) { OnAssetPathFinishedChangingProperties(InEvent); })
82   Вызывает PropertyRowGeneratorArray->OnRowsRefreshed().AddLambda([this]() { RefreshPathAndPreview(); })
87   Вызывает DetailTreeNodeWeakPtrArray.Empty()
89   Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGeneratorArray->GetRootTreeNodes())
91     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
92     Вызывает CategoryNode->GetChildren(Children)
94     Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
96       Вызывает DetailTreeNodeWeakPtrArray.Add(Child)
101 Вызывает RefreshPathAndPreview()
```

<a id="sym-895922"></a>

## FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 67 · function

```
FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0102()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [ThisWeak = SharedThis(this).ToWeakPtr()]
68 Возвращает FRCAssetPathElementCustomization::MakeInstance(ThisWeak.Pin())
```

<a id="sym-895923"></a>

## FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 78 · function

```
FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0202(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Вызывает OnAssetPathFinishedChangingProperties(InEvent)
```

<a id="sym-895924"></a>

## FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 83 · function

```
FRCSetAssetByPathBehaviorModelNew::Initialize::__anonc6fc587b0302()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает RefreshPathAndPreview()
```

<a id="sym-895925"></a>

## FRCSetAssetByPathBehaviorModelNew::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 104 · function

```
bool FRCSetAssetByPathBehaviorModelNew::HasBehaviourDetailsWidget()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–107

```
106 Возвращает true
```

<a id="sym-895926"></a>

## FRCSetAssetByPathBehaviorModelNew::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 109 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviorModelNew::GetBehaviourDetailsWidget()
```

AST · строки 109–112

```
111 Возвращает SNew(SRCBehaviorSetAssetByPathNew, SharedThis(this))
```

<a id="sym-895927"></a>

## FRCSetAssetByPathBehaviorModelNew::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 114 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviorModelNew::GetPropertyWidget()
```

AST · строки 114–167

```
116 Объявляет — TSharedRef<SVerticalBox> FieldWidget = SNew(SVerticalBox);
118 Операция — FieldWidget->AddSlot() .Padding(FMargin(3.f, 3.f)) .AutoHeight() [ PathArrayWidget->AsShared() ]
125 Операция — FieldWidget->AddSlot() .Padding(FMargin(3.f, 8.f)) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PathPreview", "Path Preview")) .Font(DEFAULT_FONT("Regular", 8)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) [ ValidationImage.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f, 0.f, 0.f) [ PreviewPathWidget->AsShared() ] ]
158 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .FillWidth(1.0f) [ FieldWidget ]
```

<a id="sym-895928"></a>

## FRCSetAssetByPathBehaviorModelNew::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 169 · function

```
void FRCSetAssetByPathBehaviorModelNew::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel)
```

AST · строки 169–174

```
172 Вызывает RefreshPreview()
173 Вызывает RefreshValidity()
```

<a id="sym-895929"></a>

## FRCSetAssetByPathBehaviorModelNew::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 176 · function

```
TSharedPtr<SRCLogicPanelListBase> FRCSetAssetByPathBehaviorModelNew::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

AST · строки 176–179

```
178 Возвращает SNew(SRCActionPanelList<FRCActionSetAssetByPathModelNew>, InActionPanel, SharedThis(this))
```

<a id="sym-895930"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 181 · function

```
void FRCSetAssetByPathBehaviorModelNew::RefreshPreview() const
```

AST · строки 181–336

```
183 Вызывает PreviewPathWidget->ClearChildren()
185 Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = SetAssetByPathBehaviorWeakPtr.Get();
187 Если (!SetAssetByPathBehavior)
189   Операция — PreviewPathWidget->AddSlot() .AutoWidth() [ SNew(STextBlock) .AutoWrapText(true) .Font(DEFAULT_FONT("Regular", 10)) .Text(LOCTEXT("InvalidPath", "Invalid Path!")) ]
198   Вызывает ValidationImage->SetImage(FAppStyle::Get().GetBrush(UE::RemoteControl::UI::Private::SetAssetByPathBehaviorModelNew::ErrorImage))
199   Вызывает ValidationImage->SetToolTipText(LOCTEXT("InvalidImageTooltip", "Path does not point to a valid asset!"))
201   Завершает вызов без значения
204 Объявляет — bool bIsValidPath = false;
206 Объявляет — const TArray<FRCSetAssetByPathBehaviorNewPathElement> PathElements = SetAssetByPathBehavior->GetPathElements();
207 Объявляет — const bool bInternal = SetAssetByPathBehavior->bInternal;
209 Объявляет — FString Path;
211 Если (bInternal)
213   Операция — PreviewPathWidget->AddSlot() .AutoWidth() [ SNew(STextBlock) .AutoWrapText(true) .Font(DEFAULT_FONT("Regular", 10)) .Text(FText::FromString(UE::RemoteControl::Logic::SetAssetByPathNew::ContentFolder)) ]
223 Объявляет — TArray<TTuple<FName, FString>> ControllerValues;
225 Перебор — for (const FRCSetAssetByPathBehaviorNewPathElement& PathElement : PathElements)
227   Если (!PathElement.ControllerName.IsNone())
229     Если (PathElement.Controller)
231       Вызывает ControllerValues.Add({PathElement.Controller->DisplayName, PathElement.Path})
233     Иначе
235       Вызывает ControllerValues.Add({PathElement.ControllerName, PathElement.Path})
239   Если (PathElement.bIsError)
241     Если (PathElement.Path.IsEmpty())
243       Операция — PreviewPathWidget->AddSlot() .AutoWidth() [ SNew(STextBlock) .AutoWrapText(true) .Font(DEFAULT_FONT("Regular", 10)) .Text(LOCTEXT("NoControllerValue", "{Missing_Value}")) .ColorAndOpacity(FStyleColors::AccentGray.GetSpecifiedColor()) ]
253     Иначе
255       Операция — PreviewPathWidget->AddSlot() .AutoWidth() [ SNew(STextBlock) .AutoWrapText(true) .Font(DEFAULT_FONT("Regular", 10)) .Text(FText::FromString(FString(TEXT("{")) + PathElement.Path + FString(TEXT("}")))) .ColorAndOpacity(FStyleColors::AccentGray.GetSpecifiedColor()) ]
266   Иначе
268     Обновляет Path операцией += с PathElement.Path
270     Операция — PreviewPathWidget->AddSlot() .AutoWidth() [ SNew(STextBlock) .AutoWrapText(true) .Font(DEFAULT_FONT("Regular", 10)) .Text(FText::FromString(PathElement.Path)) ]
281 Если (!bInternal)
283   Записывает в bIsValidPath значение FPaths::FileExists(Path)
285 Иначе
289   Объявляет — FAssetData AssetData;
290   Объявляет — FString CorrectedPath = UE::RemoteControl::Logic::SetAssetByPathNew::ContentFolder + Path;
292   Если (!CorrectedPath.EndsWith(TEXT("/")))
294     Объявляет — const FString Filename = FPaths::GetCleanFilename(CorrectedPath);
295     Объявляет — int32 DotIndex;
297     Если (!Filename.FindChar(TEXT('.'), DotIndex))
299       Обновляет CorrectedPath операцией += с TEXT(".") + Filename
303   Записывает в bIsValidPath значение IAssetRegistry::Get()->TryGetAssetByObjectPath(CorrectedPath, AssetData) == UE::AssetRegistry::EExists::Exists
306 Вызывает ValidationImage->SetImage(FAppStyle::Get().GetBrush( bIsValidPath ? UE::RemoteControl::UI::Private::SetAssetByPathBehaviorModelNew::ValidImage : UE::RemoteControl::UI::Private::SetAssetByPathBehaviorModelNew::ErrorImage ))
312 Объявляет — FText Tooltip = bIsValidPath ? LOCTEXT("ValidImageTooltip", "Path points to a valid asset.") : LOCTEXT("InvalidImageTooltip", "Path does not point to a valid asset!");
316 Если (!ControllerValues.IsEmpty())
318   Объявляет — const FText ControllerValueFormat = LOCTEXT("ControllerValueFormat", "- {0}: {1}");
319   Объявляет — TArray<FText> ControllerValueTexts;
321   Перебор — for (const TTuple<FName, FString>& ControllerValue : ControllerValues)
323     Вызывает ControllerValueTexts.Add( FText::Format(ControllerValueFormat, FText::FromName(ControllerValue.Key), FText::FromString(ControllerValue.Value)) )
328   Записывает в Tooltip значение FText::Format( LOCTEXT("ControllerValuesTooltipFormat", "{0}\n\nController Values:\n{1}"), Tooltip, FText::Join(INVTEXT("\n"), ControllerValueTexts) )
335 Вызывает ValidationImage->SetToolTipText(Tooltip)
```

<a id="sym-895931"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 338 · function

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity()
```

AST · строки 338–395

```
340 Объявляет — bool bInternal = true;
341 Объявляет — TArray<FRCSetAssetByPathBehaviorNewPathElement> PathStack;
342 Объявляет — URemoteControlPreset* Preset = nullptr;
344 Если (URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = SetAssetByPathBehaviorWeakPtr.Get())
346   Записывает в bInternal значение SetAssetByPathBehavior->bInternal
347   Записывает в PathStack значение SetAssetByPathBehavior->GetPathElements()
350 Если (const TSharedPtr<SRemoteControlPanel>& RCPanel = GetRemoteControlPanel())
352   Записывает в Preset значение RCPanel->GetPreset()
355 Перебор — for (const TSharedPtr<FRCPathBehaviorElementRow>& ElementItem : ElementItems)
357   Записывает в ElementItem->Validity значение ERCPathBehaviorElementValidty::Unchecked
360 Если (PathStack.Num() != ElementItems.Num())
362   Завершает вызов без значения
365 Если (bInternal)
367   Вызывает RefreshValidity_Internal(PathStack)
369 Иначе
371   Вызывает RefreshValidity_External(PathStack)
374 Цикл — for (int32 Index = 0; Index < PathStack.Num(); ++Index)
376   Если (!PathStack[Index].ControllerName.IsNone() && !PathStack[Index].Controller)
378     Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidController
380   Иначе
380     Если (PathStack[Index].Controller)
382       Объявляет — FString Value;
383       Объявляет — const bool bIsStringController = PathStack[Index].Controller->GetValueString(Value);
385       Если (!bIsStringController)
387         Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidController
389       Иначе
389         Если (Value.IsEmpty())
391           Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::EmptyControllerValue
```

<a id="sym-895932"></a>

## FRCSetAssetByPathBehaviorModelNew::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 397 · function

```
void FRCSetAssetByPathBehaviorModelNew::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 397–403

```
399 Если (URCSetAssetByPathBehaviorNew* SetAssetByPath = SetAssetByPathBehaviorWeakPtr.Get())
401   Вызывает SetAssetByPath->Execute()
```

<a id="sym-895933"></a>

## FRCSetAssetByPathBehaviorModelNew::ReorderElementItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 405 · function

```
void FRCSetAssetByPathBehaviorModelNew::ReorderElementItems(int32 InDroppedOnIndex,EItemDropZone InDropZone,int32 InDroppedIndex)
```

AST · строки 405–453

```
407 Если (InDroppedOnIndex == InDroppedIndex)
409   Завершает вызов без значения
412 Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = SetAssetByPathBehaviorWeakPtr.Get();
414 Если (!SetAssetByPathBehavior)
416   Завершает вызов без значения
419 Если (!SetAssetByPathBehavior->PathStruct.AssetPath.IsValidIndex(InDroppedOnIndex) || !SetAssetByPathBehavior->PathStruct.AssetPath.IsValidIndex(InDroppedIndex))
422   Завершает вызов без значения
425 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderPath", "Reorder Path"));
426 Вызывает SetAssetByPathBehavior->Modify()
428 Объявляет — const bool bIsAbove = InDropZone == EItemDropZone::AboveItem;
429 Объявляет — TArray<FRCAssetPathElementNew> NewAssetPath;
431 Цикл — for (int32 Index = 0; Index < SetAssetByPathBehavior->PathStruct.AssetPath.Num(); ++Index)
433   Если (Index == InDroppedOnIndex && bIsAbove)
435     Вызывает NewAssetPath.Add(SetAssetByPathBehavior->PathStruct.AssetPath[InDroppedIndex])
438   Если (Index != InDroppedIndex)
440     Вызывает NewAssetPath.Add(SetAssetByPathBehavior->PathStruct.AssetPath[Index])
443   Если (Index == InDroppedOnIndex && !bIsAbove)
445     Вызывает NewAssetPath.Add(SetAssetByPathBehavior->PathStruct.AssetPath[InDroppedIndex])
449 Записывает в SetAssetByPathBehavior->PathStruct.AssetPath значение NewAssetPath
450 Вызывает SetAssetByPathBehavior->Execute()
452 Вызывает RefreshPathAndPreview()
```

<a id="sym-895934"></a>

## FRCSetAssetByPathBehaviorModelNew::OnAssetPathFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 455 · function

```
void FRCSetAssetByPathBehaviorModelNew::OnAssetPathFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

AST · строки 455–529

```
457 Если (InEvent.ChangeType == EPropertyChangeType::ValueSet)
460   Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FRCSetAssetPathNew, AssetPath))
462     Объявляет — const int32 Index = InEvent.GetArrayIndex(InEvent.GetMemberPropertyName().ToString());
464     Если (Index == INDEX_NONE)
466       Завершает вызов без значения
469     Объявляет — URCSetAssetByPathBehaviorNew* SetAssetByPathBehavior = SetAssetByPathBehaviorWeakPtr.Get();
471     Если (!SetAssetByPathBehavior)
473       Завершает вызов без значения
476     Объявляет — TArray<FRCAssetPathElementNew>& AssetPath = SetAssetByPathBehavior->PathStruct.AssetPath;
478     Если (!AssetPath.IsValidIndex(Index))
480       Завершает вызов без значения
483     Объявляет — FRCAssetPathElementNew& CurrentElement = AssetPath[Index];
485     Если (const TSharedPtr<SRemoteControlPanel>& RCPanel = GetRemoteControlPanel())
487       Если (URemoteControlPreset* Preset = RCPanel->GetPreset())
489         Объявляет — URCVirtualPropertyInContainer* NewController = Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::String);
491         Если (NewController)
493           Записывает в NewController->DisplayIndex значение Preset->GetNextControllerDisplayIndex()
495           Объявляет — FName NewControllerName = TEXT("DefaultInput");
496           Если (!CurrentElement.Path.IsEmpty())
498             Записывает в NewControllerName значение FName(CurrentElement.Path)
501           Объявляет — const FName NewUniqueName = Preset->SetControllerDisplayName(NewController->Id, NewControllerName);
502           Если (CurrentElement.Path != NewUniqueName.ToString())
505             Записывает в CurrentElement.Path значение NewUniqueName.ToString()
508           Если (!Preset->NewControllerCategory.IsEmpty())
510             Объявляет — using namespace UE::RemoteControl::UI::Private;
512             Вызывает NewController->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, Preset->NewControllerCategory)
515           Вызывает RCPanel->OnControllerAdded.Broadcast(NewController->PropertyName)
522   Вызывает RefreshPreview()
523   Вызывает RefreshValidity()
525 Иначе
527   Вызывает RefreshPathAndPreview()
```

<a id="sym-895935"></a>

## FRCSetAssetByPathBehaviorModelNew::RegenerateWeakPtrInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 531 · function

```
void FRCSetAssetByPathBehaviorModelNew::RegenerateWeakPtrInternal()
```

AST · строки 531–545

```
533 Вызывает DetailTreeNodeWeakPtrArray.Empty()
535 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGeneratorArray->GetRootTreeNodes())
537   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
538   Вызывает CategoryNode->GetChildren(Children)
540   Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
542     Вызывает DetailTreeNodeWeakPtrArray.Add(Child)
```

<a id="sym-895936"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshPathAndPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 547 · function

```
void FRCSetAssetByPathBehaviorModelNew::RefreshPathAndPreview()
```

AST · строки 547–632

```
549 Объявляет — const TSharedPtr<SVerticalBox> FieldArrayWidget = SNew(SVerticalBox);
551 Вызывает RegenerateWeakPtrInternal()
553 Если (URCSetAssetByPathBehaviorNew* Behavior = Cast<URCSetAssetByPathBehaviorNew>(GetBehaviour()))
555   Вызывает Behavior->RefreshPathArray()
558 Объявляет — TSharedPtr<SBox> Header;
559 Объявляет — TSharedPtr<SVerticalBox> Rows;
561 Объявляет — TSharedRef<SVerticalBox> Content = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(Header, SBox) .Padding(FMargin(3.0f, 2.0f)) ] + SVerticalBox::Slot() .MaxHeight(150.f) [ ElementsView.ToSharedRef() ];
574 Вызывает ElementItems.Empty()
576 Перебор — for (const TSharedPtr<IDetailTreeNode>& DetailTreeNodeArray : DetailTreeNodeWeakPtrArray)
578   Объявляет — const TSharedPtr<IDetailTreeNode> PinnedNode = DetailTreeNodeArray;
580   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
581   Вызывает PinnedNode->GetChildren(Children)
582   Вызывает Children.Insert(PinnedNode.ToSharedRef(), 0)
584   Цикл — for (int32 Counter = 0; Counter < Children.Num(); Counter++)
586     Объявляет — const FNodeWidgets NodeWidgets = Children[Counter]->CreateNodeWidgets();
588     Если (NodeWidgets.ValueWidget)
590       Объявляет — TSharedRef<SHorizontalBox> CurrentHorizontalBox = SNew(SHorizontalBox);
593       Если (Counter == 0)
596         Операция — CurrentHorizontalBox->AddSlot() [ NodeWidgets.NameWidget.ToSharedRef() ]
601         Операция — CurrentHorizontalBox->AddSlot() .FillWidth(1.f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
607         Вызывает Header->SetContent(CurrentHorizontalBox)
608         Переходит к следующей итерации — continue;
611       Операция — CurrentHorizontalBox->AddSlot() .FillWidth(1.f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
617       Вызывает ElementItems.Add(MakeShared<FRCPathBehaviorElementRow>(Counter - 1, CurrentHorizontalBox))
619     Иначе
619       Если (NodeWidgets.WholeRowWidget)
621         Вызывает ElementItems.Add(MakeShared<FRCPathBehaviorElementRow>(Counter - 1, NodeWidgets.WholeRowWidget.ToSharedRef()))
626 Вызывает ElementsView->RequestListRefresh()
628 Вызывает RefreshPreview()
629 Вызывает PathArrayWidget->SetContent(Content)
631 Вызывает RefreshValidity()
```

<a id="sym-895937"></a>

## FRCSetAssetByPathBehaviorModelNew::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 634 · function

```
TSharedRef<ITableRow> FRCSetAssetByPathBehaviorModelNew::OnGenerateWidgetForList(TSharedPtr<FRCPathBehaviorElementRow> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 634–637

```
636 Возвращает SNew(SRCBehaviorSetAssetByPathNewElementRow, InOwnerTable, SharedThis(this), InItem)
```

<a id="sym-895938"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 639 · function

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity_Internal(TConstArrayView<FRCSetAssetByPathBehaviorNewPathElement> InPathStack)
```

AST · строки 639–726

```
641 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
642 Объявляет — FAssetData AssetData;
643 Объявляет — FString Path;
645 Объявляет — TArray<FString> FullPaths;
647 Перебор — for (const FRCSetAssetByPathBehaviorNewPathElement& PathElement : InPathStack)
649   Если (FullPaths.IsEmpty())
651     Вызывает FullPaths.Add(UE::RemoteControl::Logic::SetAssetByPathNew::ContentFolder + PathElement.Path)
653   Иначе
655     Вызывает FullPaths.Add(FullPaths.Last() + PathElement.Path)
659 Объявляет — const int32 LastElement = InPathStack.Num() - 1;
661 Цикл — for (int32 Index = LastElement; Index >= 0; --Index)
663   Записывает в Path значение FullPaths[Index]
665   Объявляет — bool bValid = false;
667   Если (!Path.EndsWith(TEXT("/")))
671     Объявляет — const FString Filename = FPaths::GetCleanFilename(Path);
672     Объявляет — int32 DotIndex;
674     Если (!Filename.FindChar(TEXT('.'), DotIndex))
676       Обновляет Path операцией += с TEXT(".") + Filename
679     Если (AssetRegistry->TryGetAssetByObjectPath(Path, AssetData) == UE::AssetRegistry::EExists::Exists)
681       Записывает в bValid значение true
682       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::ValidAsset
686   Если (!bValid)
688     Если (AssetRegistry->PathExists(Path))
690       Записывает в bValid значение true
691       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::ValidPath
696   Если (!bValid)
698     Если (Index == LastElement)
700       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidAsset
702     Иначе
704       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidPath
705       Записывает в ElementItems[Index + 1]->Validity значение ERCPathBehaviorElementValidty::Unknown
708     Переходит к следующей итерации — continue;
712   Цикл — for (int32 UpdateIndex = 0; UpdateIndex < Index; ++UpdateIndex)
714     Если (UpdateIndex == LastElement)
716       Записывает в ElementItems[UpdateIndex]->Validity значение ERCPathBehaviorElementValidty::ValidAsset
718     Иначе
720       Записывает в ElementItems[UpdateIndex]->Validity значение ERCPathBehaviorElementValidty::ValidPath
724   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-895939"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity_External

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.cpp, строка 728 · function

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity_External(TConstArrayView<FRCSetAssetByPathBehaviorNewPathElement> InPathStack)
```

AST · строки 728–791

```
730 Объявляет — FString Path;
732 Объявляет — TArray<FString> FullPaths;
734 Перебор — for (const FRCSetAssetByPathBehaviorNewPathElement& PathElement : InPathStack)
736   Если (FullPaths.IsEmpty())
738     Вызывает FullPaths.Add(PathElement.Path)
740   Иначе
742     Вызывает FullPaths.Add(FullPaths.Last() + PathElement.Path)
746 Объявляет — const int32 LastElement = InPathStack.Num() - 1;
748 Цикл — for (int32 Index = LastElement; Index >= 0; --Index)
750   Записывает в Path значение FullPaths[Index]
753   Объявляет — bool bValid = (Index == LastElement) && FPaths::FileExists(Path);
755   Если (!bValid)
757     Записывает в bValid значение FPaths::DirectoryExists(Path)
761   Если (!bValid)
763     Если (Index == LastElement)
765       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidAsset
767     Иначе
769       Записывает в ElementItems[Index]->Validity значение ERCPathBehaviorElementValidty::InvalidPath
770       Записывает в ElementItems[Index + 1]->Validity значение ERCPathBehaviorElementValidty::Unknown
773     Переходит к следующей итерации — continue;
777   Цикл — for (int32 UpdateIndex = 0; UpdateIndex <= Index; ++UpdateIndex)
779     Если (UpdateIndex == LastElement)
781       Записывает в ElementItems[UpdateIndex]->Validity значение ERCPathBehaviorElementValidty::ValidAsset
783     Иначе
785       Записывает в ElementItems[UpdateIndex]->Validity значение ERCPathBehaviorElementValidty::ValidPath
789   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-895940"></a>

## FRCSetAssetByPathBehaviorModelNew::FRCSetAssetByPathBehaviorModelNew

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 33 · prototype

```
FRCSetAssetByPathBehaviorModelNew::FRCSetAssetByPathBehaviorModelNew(URCSetAssetByPathBehaviorNew * InSetAssetByPathBehavior,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895920)

<a id="sym-895941"></a>

## FRCSetAssetByPathBehaviorModelNew::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 35 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::Initialize()
```

[Разбор связанной реализации](symbols-0896.md#sym-895921)

<a id="sym-895942"></a>

## FRCSetAssetByPathBehaviorModelNew::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 38 · prototype

```
bool FRCSetAssetByPathBehaviorModelNew::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895925)

Комментарий исходника

```
Returns true if this behavior have a details widget or false if not
```

<a id="sym-895943"></a>

## FRCSetAssetByPathBehaviorModelNew::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 41 · prototype

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviorModelNew::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895926)

Комментарий исходника

```
Builds a Behavior specific widget as required for the Set Asset By Path Behavior
```

<a id="sym-895944"></a>

## FRCSetAssetByPathBehaviorModelNew::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 48 · prototype

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviorModelNew::GetPropertyWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895927)

Комментарий исходника

```
Builds the Property Details Widget, including a generic expendable Array Widget and
further two Text Widgets representing elements needed for the Path Behavior.
All of them store the user input and use them to perform the SetAssetByPath Behavior.
```

<a id="sym-895945"></a>

## FRCSetAssetByPathBehaviorModelNew::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 51 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895928)

Комментарий исходника

```
Called when a controller value changed
```

<a id="sym-895946"></a>

## FRCSetAssetByPathBehaviorModelNew::GetActionsListWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 53 · prototype

```
TSharedPtr<SRCLogicPanelListBase> FRCSetAssetByPathBehaviorModelNew::GetActionsListWidget(TSharedRef<SRCActionPanel> InActionPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895929)

<a id="sym-895947"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 56 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RefreshPreview() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895930)

Комментарий исходника

```
Refresh the PreviewPath
```

<a id="sym-895948"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 59 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity()
```

[Разбор связанной реализации](symbols-0896.md#sym-895931)

Комментарий исходника

```
Refresh the validity state of the path elements.
```

<a id="sym-895949"></a>

## FRCSetAssetByPathBehaviorModelNew::NotifyPostChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 61 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0896.md#sym-895932)

<a id="sym-895950"></a>

## FRCSetAssetByPathBehaviorModelNew::ReorderElementItems

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 63 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::ReorderElementItems(int32 InDroppedOnIndex,EItemDropZone InDropZone,int32 InDroppedIndex)
```

[Разбор связанной реализации](symbols-0896.md#sym-895933)

<a id="sym-895951"></a>

## FRCSetAssetByPathBehaviorModelNew::OnAssetPathFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 67 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::OnAssetPathFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895934)

Комментарий исходника

```
Callback called when the AssetPath properties change to either refresh or reconstruct it updating the path values
```

<a id="sym-895952"></a>

## FRCSetAssetByPathBehaviorModelNew::RegenerateWeakPtrInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 70 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RegenerateWeakPtrInternal()
```

[Разбор связанной реализации](symbols-0896.md#sym-895935)

Комментарий исходника

```
Reconstruct the PropertyRow Generator
```

<a id="sym-895953"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshPathAndPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 73 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RefreshPathAndPreview()
```

[Разбор связанной реализации](symbols-0896.md#sym-895936)

Комментарий исходника

```
Regenerates and creates a new PathArray Widget if changed
```

<a id="sym-895954"></a>

## FRCSetAssetByPathBehaviorModelNew::OnGenerateWidgetForList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 76 · prototype

```
TSharedRef<ITableRow> FRCSetAssetByPathBehaviorModelNew::OnGenerateWidgetForList(TSharedPtr<FRCPathBehaviorElementRow> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0896.md#sym-895937)

Комментарий исходника

```
Creates a row for the elements view.
```

<a id="sym-895955"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity_Internal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 78 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity_Internal(TConstArrayView<FRCSetAssetByPathBehaviorNewPathElement> InPathStack)
```

[Разбор связанной реализации](symbols-0896.md#sym-895938)

<a id="sym-895956"></a>

## FRCSetAssetByPathBehaviorModelNew::RefreshValidity_External

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviorSetAssetByPathModelNew.h, строка 80 · prototype

```
void FRCSetAssetByPathBehaviorModelNew::RefreshValidity_External(TConstArrayView<FRCSetAssetByPathBehaviorNewPathElement> InPathStack)
```

[Разбор связанной реализации](symbols-0896.md#sym-895939)

<a id="sym-895957"></a>

## FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 26 · function

```
FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel(URCSetAssetByPathBehaviour * InSetAssetByPathBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

AST · строки 26–82

```
27 Инициализирует — : FRCBehaviourModel(InSetAssetByPathBehaviour, InRemoteControlPanel) , SetAssetByPathBehaviourWeakPtr(InSetAssetByPathBehaviour)
30 Объявляет — FPropertyRowGeneratorArgs ArgsRowGenerator;
31 Записывает в ArgsRowGenerator.bShouldShowHiddenProperties значение true
32 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(ArgsRowGenerator)
34 Объявляет — const FPropertyRowGeneratorArgs ArgsRowGeneratorArray;
35 Записывает в PropertyRowGeneratorArray значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(ArgsRowGeneratorArray)
37 Если (InSetAssetByPathBehaviour)
39   Вызывает PropertyRowGenerator->SetStructure(InSetAssetByPathBehaviour->PropertyInContainer->CreateStructOnScope())
40   Вызывает DetailTreeNodeWeakPtr.Empty()
41   Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGenerator->GetRootTreeNodes())
43     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
44     Вызывает CategoryNode->GetChildren(Children)
45     Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
47       Вызывает DetailTreeNodeWeakPtr.Add(Child)
52   Вызывает PropertyRowGeneratorArray->SetStructure(MakeShareable(new FStructOnScope(FRCSetAssetPath::StaticStruct(), (uint8*) &InSetAssetByPathBehaviour->PathStruct)))
53   Вызывает PropertyRowGeneratorArray->OnFinishedChangingProperties().AddLambda([this] (const FPropertyChangedEvent& InEvent) { OnAssetPathFinishedChangingProperties(InEvent); })
57   Вызывает PropertyRowGeneratorArray->OnRowsRefreshed().AddLambda([this]() { RefreshPathAndPreview(); })
61   Вызывает DetailTreeNodeWeakPtrArray.Empty()
62   Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGeneratorArray->GetRootTreeNodes())
64     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
65     Вызывает CategoryNode->GetChildren(Children)
66     Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
68       Вызывает DetailTreeNodeWeakPtrArray.Add(Child)
73 Записывает в PreviewPathWidget значение SNew(STextBlock) .AutoWrapText(true)
75 Записывает в PathArrayWidget значение SNew(SBox)
77 Вызывает Cast<URCSetAssetByPathBehaviour>(GetBehaviour())->UpdateTargetEntity()
78 Объявляет — TWeakPtr<const FRemoteControlEntity> InitialSelected = Cast<URCSetAssetByPathBehaviour>(GetBehaviour())->GetTargetEntity();
80 Вызывает RefreshPathAndPreview()
81 Записывает в SelectorBox значение GetSelectorWidget(InitialSelected)
```

<a id="sym-895958"></a>

## FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel::__anon200ff2c60102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 54 · function

```
FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel::__anon200ff2c60102(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [this]
55 Вызывает OnAssetPathFinishedChangingProperties(InEvent)
```

<a id="sym-895959"></a>

## FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel::__anon200ff2c60202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 58 · function

```
FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel::__anon200ff2c60202()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Вызывает RefreshPathAndPreview()
```

<a id="sym-895960"></a>

## FRCSetAssetByPathBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 84 · function

```
bool FRCSetAssetByPathBehaviourModel::HasBehaviourDetailsWidget()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-895961"></a>

## FRCSetAssetByPathBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 89 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetBehaviourDetailsWidget()
```

AST · строки 89–92

```
91 Возвращает SNew(SRCBehaviourSetAssetByPath, SharedThis(this))
```

<a id="sym-895962"></a>

## FRCSetAssetByPathBehaviourModel::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 94 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetPropertyWidget()
```

AST · строки 94–186

```
96 Объявляет — TSharedRef<SVerticalBox> FieldWidget = SNew(SVerticalBox);
98 Объявляет — const TSharedPtr<IDetailTreeNode> PinnedNodeDefault = DetailTreeNodeWeakPtr[0];
100 Объявляет — const FNodeWidgets NodeWidgetsDefault = PinnedNodeDefault->CreateNodeWidgets();
101 Если (NodeWidgetsDefault.ValueWidget)
103   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString("Target Exposed Property")) ] + SHorizontalBox::Slot() [ NodeWidgetsDefault.NameWidget.ToSharedRef() ] ]
119   Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SelectorBox.ToSharedRef() ] + SHorizontalBox::Slot() [ NodeWidgetsDefault.ValueWidget.ToSharedRef() ] ]
134 Иначе
134   Если (NodeWidgetsDefault.WholeRowWidget)
136     Операция — FieldWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .AutoHeight() [ NodeWidgetsDefault.WholeRowWidget.ToSharedRef() ]
144 Операция — FieldWidget->AddSlot() .Padding(FMargin(3.f, 3.f)) .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(150.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ PathArrayWidget->AsShared() ] ] ]
159 Операция — FieldWidget->AddSlot() .Padding(FMargin(3.f, 3.f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString("Preview Path: ")) ] + SHorizontalBox::Slot() [ PreviewPathWidget->AsShared() ] ]
177 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .FillWidth(1.0f) [ FieldWidget ]
```

<a id="sym-895963"></a>

## FRCSetAssetByPathBehaviourModel::RegenerateWeakPtrInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 188 · function

```
void FRCSetAssetByPathBehaviourModel::RegenerateWeakPtrInternal()
```

AST · строки 188–220

```
190 Вызывает DetailTreeNodeWeakPtrArray.Empty()
191 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : PropertyRowGeneratorArray->GetRootTreeNodes())
193   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
194   Вызывает CategoryNode->GetChildren(Children)
195   Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
197     Вызывает DetailTreeNodeWeakPtrArray.Add(Child)
201 Объявляет — URCSetAssetByPathBehaviour* SetAssetByPathBehaviour = SetAssetByPathBehaviourWeakPtr.Get();
202 Если (!SetAssetByPathBehaviour)
204   Завершает вызов без значения
207 Объявляет — URCController* RCController = SetAssetByPathBehaviour->ControllerWeakPtr.Get();
208 Если (!RCController)
210   Завершает вызов без значения
213 Объявляет — URemoteControlPreset* RemoteControlPreset = RCController->PresetWeakPtr.Get();
214 Если (!RemoteControlPreset)
216   Завершает вызов без значения
219 Записывает в ExposedEntities значение RemoteControlPreset->GetExposedEntities<const FRemoteControlEntity>()
```

<a id="sym-895964"></a>

## FRCSetAssetByPathBehaviourModel::RefreshPathAndPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 222 · function

```
void FRCSetAssetByPathBehaviourModel::RefreshPathAndPreview()
```

AST · строки 222–282

```
224 Объявляет — const TSharedPtr<SVerticalBox> FieldArrayWidget = SNew(SVerticalBox);
226 Вызывает RegenerateWeakPtrInternal()
227 Если (URCSetAssetByPathBehaviour* Behaviour = Cast<URCSetAssetByPathBehaviour>(GetBehaviour()))
229   Вызывает Behaviour->RefreshPathArray()
232 Перебор — for (const TSharedPtr<IDetailTreeNode>& DetailTreeNodeArray : DetailTreeNodeWeakPtrArray)
234   Объявляет — const TSharedPtr<IDetailTreeNode> PinnedNode = DetailTreeNodeArray;
236   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
237   Вызывает PinnedNode->GetChildren(Children)
238   Вызывает Children.Insert(PinnedNode.ToSharedRef(), 0)
240   Цикл — for (uint8 Counter = 0; Counter < Children.Num(); Counter++)
242     Объявляет — const FNodeWidgets NodeWidgets = Children[Counter]->CreateNodeWidgets();
243     Если (NodeWidgets.ValueWidget)
245       Объявляет — TSharedPtr<SHorizontalBox> CurrentHorizontalBox = SNew(SHorizontalBox);
246       Если (Counter == 0)
249         Операция — CurrentHorizontalBox->AddSlot() [ NodeWidgets.NameWidget.ToSharedRef() ]
254       Операция — CurrentHorizontalBox->AddSlot() .FillWidth(1.f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
260       Операция — FieldArrayWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .AutoHeight() .VAlign(VAlign_Center) [ CurrentHorizontalBox.ToSharedRef() ]
268     Иначе
268       Если (NodeWidgets.WholeRowWidget)
270         Операция — FieldArrayWidget->AddSlot() .Padding(FMargin(3.0f, 2.0f)) .AutoHeight() [ NodeWidgets.WholeRowWidget.ToSharedRef() ]
280 Вызывает RefreshPreview()
281 Вызывает PathArrayWidget->SetContent(FieldArrayWidget.ToSharedRef())
```

<a id="sym-895965"></a>

## FRCSetAssetByPathBehaviourModel::RefreshPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 284 · function

```
void FRCSetAssetByPathBehaviourModel::RefreshPreview() const
```

AST · строки 284–292

```
286 Объявляет — FString PreviewText = TEXT("Path is invalid!");
287 Если (URCSetAssetByPathBehaviour* SetAssetByPathBehaviour = SetAssetByPathBehaviourWeakPtr.Get())
289   Записывает в PreviewText значение SetAssetByPathBehaviour->GetCurrentPath()
291 Вызывает PreviewPathWidget->SetText(FText::FromString(PreviewText))
```

<a id="sym-895966"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 294 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetSelectorWidget(TWeakPtr<const FRemoteControlEntity> InInitialSelected)
```

AST · строки 294–346

```
296 Возвращает SNew(SComboBox<TWeakPtr<const FRemoteControlEntity>>) .OptionsSource(&ExposedEntities) .OnGenerateWidget_Lambda([this](TWeakPtr<const FRemoteControlEntity> InItem) -> TSharedRef<SWidget> { TSharedPtr<const FRemoteControlEntity> PinnedItem = InItem.Pin(); if (!PinnedItem) { return SNullWidget::NullWidget; } return SNew(STextBlock).Text(FText::FromString(*PinnedItem->GetLabel().ToString())); }) .OnComboBoxOpening_Lambda([this]() { const URCSetAssetByPathBehaviour* PathBehaviour = Cast<URCSetAssetByPathBehaviour>(GetBehaviour()); if (!PathBehaviour) { return; } const URCController* Controller = PathBehaviour->ControllerWeakPtr.Get(); if (!Controller) { return; } const URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get(); if (!Preset) { return; } ExposedEntities = Preset->GetExposedEntities<const FRemoteControlEntity>(); }) .OnSelectionChanged_Lambda([this](TWeakPtr<const FRemoteControlEntity> InItem, ESelectInfo::Type SelectType) { if (TSharedPtr<const FRemoteControlEntity> Entity = InItem.Pin()) { if (URCSetAssetByPathBehaviour* PathBehaviour = Cast<URCSetAssetByPathBehaviour>(GetBehaviour())) { PathBehaviour->SetTargetEntity(Entity); } } }) .InitiallySelectedItem(InInitialSelected) .Content() [ SNew(STextBlock) .Text_Raw(this, &FRCSetAssetByPathBehaviourModel::GetSelectedEntityText) ]
```

<a id="sym-895967"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 299 · function

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60302(TWeakPtr<const FRemoteControlEntity> InItem)
```

Лямбда AST · строки 299–307

```
298 Захват лямбды — [this]
300 Объявляет — TSharedPtr<const FRemoteControlEntity> PinnedItem = InItem.Pin();
301 Если (!PinnedItem)
303   Возвращает SNullWidget::NullWidget
306 Возвращает SNew(STextBlock).Text(FText::FromString(*PinnedItem->GetLabel().ToString()))
```

<a id="sym-895968"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 309 · function

```
FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60402()
```

Лямбда AST · строки 309–329

```
308 Захват лямбды — [this]
310 Объявляет — const URCSetAssetByPathBehaviour* PathBehaviour = Cast<URCSetAssetByPathBehaviour>(GetBehaviour());
311 Если (!PathBehaviour)
313   Завершает вызов без значения
316 Объявляет — const URCController* Controller = PathBehaviour->ControllerWeakPtr.Get();
317 Если (!Controller)
319   Завершает вызов без значения
322 Объявляет — const URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get();
323 Если (!Preset)
325   Завершает вызов без значения
328 Записывает в ExposedEntities значение Preset->GetExposedEntities<const FRemoteControlEntity>()
```

<a id="sym-895969"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 331 · function

```
FRCSetAssetByPathBehaviourModel::GetSelectorWidget::__anon200ff2c60502(TWeakPtr<const FRemoteControlEntity> InItem, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [this]
332 Если (TSharedPtr<const FRemoteControlEntity> Entity = InItem.Pin())
334   Если (URCSetAssetByPathBehaviour* PathBehaviour = Cast<URCSetAssetByPathBehaviour>(GetBehaviour()))
336     Вызывает PathBehaviour->SetTargetEntity(Entity)
```

<a id="sym-895970"></a>

## FRCSetAssetByPathBehaviourModel::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 348 · function

```
void FRCSetAssetByPathBehaviourModel::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel)
```

Передаёт управление RefreshPreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–352

```
351 Вызывает RefreshPreview()
```

<a id="sym-895971"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectedEntityText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 354 · function

```
FText FRCSetAssetByPathBehaviourModel::GetSelectedEntityText() const
```

AST · строки 354–366

```
356 Объявляет — FText ReturnText = FText::FromString(*FString("Nothing selected yet"));
358 Если (URCSetAssetByPathBehaviour* Behaviour = SetAssetByPathBehaviourWeakPtr.Get())
360   Если (Behaviour->GetTargetEntity().Pin())
362     Записывает в ReturnText значение FText::FromString(*Behaviour->GetTargetEntity().Pin()->GetLabel().ToString())
365 Возвращает ReturnText
```

<a id="sym-895972"></a>

## FRCSetAssetByPathBehaviourModel::OnAssetPathFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.cpp, строка 368 · function

```
void FRCSetAssetByPathBehaviourModel::OnAssetPathFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

AST · строки 368–432

```
370 Если (InEvent.ChangeType == EPropertyChangeType::ValueSet)
373   Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FRCSetAssetPath, AssetPath))
375     Объявляет — const int32 Index = InEvent.GetArrayIndex(InEvent.GetMemberPropertyName().ToString());
377     Объявляет — URCSetAssetByPathBehaviour* SetAssetByPathBehaviour = SetAssetByPathBehaviourWeakPtr.Get();
378     Если (!SetAssetByPathBehaviour || Index == INDEX_NONE)
380       Завершает вызов без значения
383     Объявляет — TArray<FRCAssetPathElement>& AssetPath = SetAssetByPathBehaviour->PathStruct.AssetPath;
384     Если (!AssetPath.IsValidIndex(Index))
386       Завершает вызов без значения
389     Объявляет — FRCAssetPathElement& CurrentElement = AssetPath[Index];
390     Если (const TSharedPtr<SRemoteControlPanel>& RCPanel = GetRemoteControlPanel())
392       Если (URemoteControlPreset* Preset = RCPanel->GetPreset())
394         Объявляет — URCVirtualPropertyInContainer* NewController = Preset->AddController(URCController::StaticClass(), EPropertyBagPropertyType::String);
396         Если (NewController)
398           Записывает в NewController->DisplayIndex значение Preset->GetNextControllerDisplayIndex()
400           Объявляет — FName NewControllerName = TEXT("DefaultInput");
401           Если (!CurrentElement.Path.IsEmpty())
403             Записывает в NewControllerName значение FName(CurrentElement.Path)
406           Объявляет — const FName NewUniqueName = Preset->SetControllerDisplayName(NewController->Id, NewControllerName);
407           Если (CurrentElement.Path != NewUniqueName.ToString())
410             Записывает в CurrentElement.Path значение NewUniqueName.ToString()
413           Если (!Preset->NewControllerCategory.IsEmpty())
415             Объявляет — using namespace UE::RemoteControl::UI::Private;
417             Вызывает NewController->SetMetadataValue(FRCControllerPropertyInfo::CategoryName, Preset->NewControllerCategory)
420           Вызывает RCPanel->OnControllerAdded.Broadcast(NewController->PropertyName)
426   Вызывает RefreshPreview()
428 Иначе
430   Вызывает RefreshPathAndPreview()
```

<a id="sym-895973"></a>

## FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 27 · prototype

```
FRCSetAssetByPathBehaviourModel::FRCSetAssetByPathBehaviourModel(URCSetAssetByPathBehaviour * SetAssetByPathBehaviour,const TSharedPtr<SRemoteControlPanel> InRemoteControlPanel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895957)

<a id="sym-895974"></a>

## FRCSetAssetByPathBehaviourModel::HasBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 30 · prototype

```
bool FRCSetAssetByPathBehaviourModel::HasBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895960)

Комментарий исходника

```
Returns true if this behaviour have a details widget or false if not
```

<a id="sym-895975"></a>

## FRCSetAssetByPathBehaviourModel::GetBehaviourDetailsWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 33 · prototype

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetBehaviourDetailsWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895961)

Комментарий исходника

```
Builds a Behaviour specific widget as required for the Set Asset By Path Behaviour
```

<a id="sym-895976"></a>

## FRCSetAssetByPathBehaviourModel::GetPropertyWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 40 · prototype

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetPropertyWidget()
```

[Разбор связанной реализации](symbols-0896.md#sym-895962)

Комментарий исходника

```
Builds the Property Details Widget, including a generic expendable Array Widget and
further two Text Widgets representing elements needed for the Path Behaviour.
All of them store the user input and use them to perform the SetAssetByPath Behaviour.
```

<a id="sym-895977"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectorWidget

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 43 · prototype

```
TSharedRef<SWidget> FRCSetAssetByPathBehaviourModel::GetSelectorWidget(TWeakPtr<const FRemoteControlEntity> InInitialSelected)
```

[Разбор связанной реализации](symbols-0896.md#sym-895966)

Комментарий исходника

```
Builds the Combobox which the Behaviour will use to select and and apply it's Asset Setting on.
```

<a id="sym-895978"></a>

## FRCSetAssetByPathBehaviourModel::NotifyControllerValueChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 46 · prototype

```
void FRCSetAssetByPathBehaviourModel::NotifyControllerValueChanged(TSharedPtr<FRCControllerModel> InControllerModel)
```

[Разбор связанной реализации](symbols-0896.md#sym-895970)

Комментарий исходника

```
Called when a controller value changed
```

<a id="sym-895979"></a>

## FRCSetAssetByPathBehaviourModel::RefreshPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 49 · prototype

```
void FRCSetAssetByPathBehaviourModel::RefreshPreview() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895965)

Комментарий исходника

```
Refresh the PreviewPath
```

<a id="sym-895980"></a>

## FRCSetAssetByPathBehaviourModel::GetSelectedEntityText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 53 · prototype

```
FText FRCSetAssetByPathBehaviourModel::GetSelectedEntityText() const
```

[Разбор связанной реализации](symbols-0896.md#sym-895971)

Комментарий исходника

```
Gets the currently selected Entities Name, or a failure Text in case it fails.
```

<a id="sym-895981"></a>

## FRCSetAssetByPathBehaviourModel::OnAssetPathFinishedChangingProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 57 · prototype

```
void FRCSetAssetByPathBehaviourModel::OnAssetPathFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0896.md#sym-895972)

Комментарий исходника

```
Callback called when the AssetPath properties change to either refresh or reconstruct it updating the path values
```

<a id="sym-895982"></a>

## FRCSetAssetByPathBehaviourModel::RegenerateWeakPtrInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 60 · prototype

```
void FRCSetAssetByPathBehaviourModel::RegenerateWeakPtrInternal()
```

[Разбор связанной реализации](symbols-0896.md#sym-895963)

Комментарий исходника

```
Reconstruct the PropertyRow Generator
```

<a id="sym-895983"></a>

## FRCSetAssetByPathBehaviourModel::RefreshPathAndPreview

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/RCBehaviourSetAssetByPathModel.h, строка 63 · prototype

```
void FRCSetAssetByPathBehaviourModel::RefreshPathAndPreview()
```

[Разбор связанной реализации](symbols-0896.md#sym-895964)

Комментарий исходника

```
Regenerates and creates a new PathArray Widget if changed
```

<a id="sym-895984"></a>

## SRCBehaviorSetAssetByPathNew::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.cpp, строка 24 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRCBehaviorSetAssetByPathNew::Construct(const FArguments & InArgs,TSharedRef<FRCSetAssetByPathBehaviorModelNew> InBehaviourItem)
```

AST · строки 24–93

```
26 Записывает в SetAssetByPathWeakPtr значение InBehaviourItem
27 Записывает в PathBehaviour значение Cast<URCSetAssetByPathBehaviorNew>(InBehaviourItem->GetBehaviour())
28 Если (!PathBehaviour.IsValid())
30   Операция — ChildSlot [ SNullWidget::NullWidget ]
34   Завершает вызов без значения
37 Объявляет — const FText TooltipText = LOCTEXT("OnlyAffectsTextures", "Only affects texture assets.");
39 Объявляет — const TSharedRef<SHorizontalBox> InternalExternalSwitchWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(3.0f,0.0f)) .FillWidth(1.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked(this, &SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState, /* Internal */ true) .OnCheckStateChanged(this, &SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged, /* Internal */ true) .ToolTipText(TooltipText) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Internal", "Internal")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(3.0f,0.0f)) .FillWidth(1.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked(this, &SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState, /* Internal */ false) .OnCheckStateChanged(this, &SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged, /* Internal */ false) .ToolTipText(TooltipText) .Content() [ SNew(STextBlock) .Text(LOCTEXT("External", "External")) ] ];
79 Операция — ChildSlot .Padding(8.f, 4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ InternalExternalSwitchWidget ] + SVerticalBox::Slot() .AutoHeight() [ InBehaviourItem->GetPropertyWidget() ] ]
```

<a id="sym-895985"></a>

## SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.cpp, строка 95 · function

```
ECheckBoxState SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState(bool bInIsInternal) const
```

AST · строки 95–105

```
97 Если (!PathBehaviour.IsValid())
99   Возвращает ECheckBoxState::Undetermined
102 Возвращает PathBehaviour->bInternal == bInIsInternal ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-895986"></a>

## SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.cpp, строка 107 · function

```
void SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged(ECheckBoxState InState,bool bInIsInternal)
```

AST · строки 107–128

```
109 Если (!PathBehaviour.IsValid())
111   Завершает вызов без значения
114 Если (InState != ECheckBoxState::Checked)
116   Завершает вызов без значения
119 Объявляет — FScopedTransaction Transaction(LOCTEXT("PathBehaviorInternalToggle", "Toggled Path Behavior Internal/External."));
120 Вызывает PathBehaviour->Modify()
121 Записывает в PathBehaviour->bInternal значение bInIsInternal
123 Если (const TSharedPtr<FRCSetAssetByPathBehaviorModelNew>& SetAssetPath = SetAssetByPathWeakPtr.Pin())
125   Вызывает SetAssetPath->RefreshPreview()
126   Вызывает SetAssetPath->RefreshValidity()
```

<a id="sym-895987"></a>

## SRCBehaviorSetAssetByPathNew::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.h, строка 18 · function

```
SRCBehaviorSetAssetByPathNew::SLATE_BEGIN_ARGS(SRCBehaviorSetAssetByPathNew)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-895988"></a>

## SRCBehaviorSetAssetByPathNew::SLATE_END_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.h, строка 20 · prototype

```
SRCBehaviorSetAssetByPathNew::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-895989"></a>

## SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.h, строка 27 · prototype

```
ECheckBoxState SRCBehaviorSetAssetByPathNew::GetInternalExternalSwitchState(bool bInIsInternal) const
```

[Разбор связанной реализации](symbols-0896.md#sym-895985)

Комментарий исходника

```
Determines the state of the internal/external buttons.
```

<a id="sym-895990"></a>

## SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNew.h, строка 30 · prototype

```
void SRCBehaviorSetAssetByPathNew::OnInternalExternalSwitchStateChanged(ECheckBoxState InState,bool bInIsInternal)
```

[Разбор связанной реализации](symbols-0896.md#sym-895986)

Комментарий исходника

```
Called when the Internal/External button are pressed
```

<a id="sym-895991"></a>

## FRCBehaviorSetAssetByPathNewElementDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 31 · function

```
FRCBehaviorSetAssetByPathNewElementDragDrop::DRAG_DROP_OPERATOR_TYPE(FRCBehaviorSetAssetByPathNewElementDragDrop,FDecoratedDragDropOp)
```

Выполняет присваивание MouseCursor из EMouseCursor::GrabHandClosed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 31–37

```
36 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-895992"></a>

## FRCBehaviorSetAssetByPathNewElementDragDrop::GetIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 39 · function

```
int32 FRCBehaviorSetAssetByPathNewElementDragDrop::GetIndex() const
```

AST · строки 39–42

```
41 Возвращает Index
```

<a id="sym-895993"></a>

## SRCBehaviorSetAssetByPathNewElementRow::Construct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 48 · function

```
void SRCBehaviorSetAssetByPathNewElementRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<FRCSetAssetByPathBehaviorModelNew> InSetAssetByPathBehaviorModelNew,RCBehaviorSetAssetByPathNewElementListItem InElementItem)
```

AST · строки 48–97

```
50 Записывает в ElementItem значение InElementItem
51 Записывает в SetAssetByPathBehaviorModelNewWeak значение InSetAssetByPathBehaviorModelNew
53 Вызывает SetCursor(EMouseCursor::GrabHand)
55 Объявляет — const FRCPanelStyle* RCPanelStyle = &FRemoteControlPanelStyle::Get()->GetWidgetStyle<FRCPanelStyle>("RemoteControlPanel.MinorPanel");
57 Вызывает STableRow::Construct( STableRow::FArguments() .Padding(0.f) .OnDragDetected(this, &SRCBehaviorSetAssetByPathNewElementRow::OnRowDragDetected) .OnCanAcceptDrop(this, &SRCBehaviorSetAssetByPathNewElementRow::CanAcceptDrop) .OnAcceptDrop(this, &SRCBehaviorSetAssetByPathNewElementRow::OnAcceptDrop) .ShowWires(false) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("VerticalBoxDragIndicatorShort")) ] + SHorizontalBox::Slot() [ InElementItem->Widget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .Image(this, &SRCBehaviorSetAssetByPathNewElementRow::GetValidityImage) .ToolTipText(this, &SRCBehaviorSetAssetByPathNewElementRow::GetValidityToolTip) .DesiredSizeOverride(FVector2D(12)) ] ] ], InOwnerTableView )
```

<a id="sym-895994"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetElementIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 99 · function

```
int32 SRCBehaviorSetAssetByPathNewElementRow::GetElementIndex() const
```

AST · строки 99–102

```
101 Возвращает ElementItem->Index
```

<a id="sym-895995"></a>

## SRCBehaviorSetAssetByPathNewElementRow::CanAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 104 · function

```
TOptional<EItemDropZone> SRCBehaviorSetAssetByPathNewElementRow::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,RCBehaviorSetAssetByPathNewElementListItem InItem)
```

AST · строки 104–124

```
106 Если (!SetAssetByPathBehaviorModelNewWeak.IsValid() || !ElementItem.IsValid())
108   Возвращает {}
111 Объявляет — TSharedPtr<FRCBehaviorSetAssetByPathNewElementDragDrop> PathBehaviorElementDragDrop = InDragDropEvent.GetOperationAs<FRCBehaviorSetAssetByPathNewElementDragDrop>();
113 Если (!PathBehaviorElementDragDrop.IsValid())
115   Возвращает {}
118 Если (ElementItem->Index == PathBehaviorElementDragDrop->GetIndex())
120   Возвращает {}
123 Возвращает InDropZone
```

<a id="sym-895996"></a>

## SRCBehaviorSetAssetByPathNewElementRow::OnAcceptDrop

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 126 · function

```
FReply SRCBehaviorSetAssetByPathNewElementRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,RCBehaviorSetAssetByPathNewElementListItem InItem)
```

AST · строки 126–155

```
128 Если (!ElementItem.IsValid())
130   Возвращает FReply::Handled()
133 Объявляет — TSharedPtr<FRCSetAssetByPathBehaviorModelNew> SetAssetByPathBehaviorModelNew = SetAssetByPathBehaviorModelNewWeak.Pin();
135 Если (!SetAssetByPathBehaviorModelNew.IsValid())
137   Возвращает FReply::Handled()
140 Объявляет — TSharedPtr<FRCBehaviorSetAssetByPathNewElementDragDrop> PathBehaviorElementDragDrop = InDragDropEvent.GetOperationAs<FRCBehaviorSetAssetByPathNewElementDragDrop>();
142 Если (!PathBehaviorElementDragDrop.IsValid())
144   Возвращает FReply::Handled()
147 Если (ElementItem->Index == PathBehaviorElementDragDrop->GetIndex())
149   Возвращает FReply::Handled()
152 Вызывает SetAssetByPathBehaviorModelNew->ReorderElementItems(ElementItem->Index, InDropZone, PathBehaviorElementDragDrop->GetIndex())
154 Возвращает FReply::Handled()
```

<a id="sym-895997"></a>

## SRCBehaviorSetAssetByPathNewElementRow::OnRowDragDetected

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 157 · function

```
FReply SRCBehaviorSetAssetByPathNewElementRow::OnRowDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 157–173

```
159 Объявляет — TSharedPtr<FRCSetAssetByPathBehaviorModelNew> SetAssetByPathBehaviorModelNew = SetAssetByPathBehaviorModelNewWeak.Pin();
161 Если (!SetAssetByPathBehaviorModelNew.IsValid())
163   Возвращает FReply::Unhandled()
166 Если (!InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
168   Возвращает FReply::Unhandled()
171 Объявляет — TSharedRef<FRCBehaviorSetAssetByPathNewElementDragDrop> PathBehaviorElementDragDrop = MakeShared<FRCBehaviorSetAssetByPathNewElementDragDrop>(ElementItem->Index);
172 Возвращает FReply::Handled().BeginDragDrop(PathBehaviorElementDragDrop)
```

<a id="sym-895998"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetValidityImage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 175 · function

```
const FSlateBrush * SRCBehaviorSetAssetByPathNewElementRow::GetValidityImage() const
```

AST · строки 175–202

```
177 Объявляет — using namespace UE::RemoteControl::UI::Private::BehaviorSetAssetByPathNewElementRow;
179 Если (ElementItem.IsValid())
181   Выбор ветви — switch (ElementItem->Validity)
183     Ветка ERCPathBehaviorElementValidty::ValidPath
184     Ветка ERCPathBehaviorElementValidty::ValidAsset
185       Возвращает FAppStyle::Get().GetBrush(ValidImage)
187     Ветка ERCPathBehaviorElementValidty::InvalidPath
188     Ветка ERCPathBehaviorElementValidty::InvalidAsset
189     Ветка ERCPathBehaviorElementValidty::InvalidController
190       Возвращает FAppStyle::Get().GetBrush(ErrorImage)
192     Ветка ERCPathBehaviorElementValidty::Unknown
193       Возвращает FAppStyle::Get().GetBrush(NoImage)
195     Ветка ERCPathBehaviorElementValidty::Unchecked
196     Ветка ERCPathBehaviorElementValidty::EmptyControllerValue
197       Возвращает FAppStyle::Get().GetBrush(WarningImage)
201 Возвращает FAppStyle::Get().GetBrush(ErrorImage)
```

<a id="sym-895999"></a>

## SRCBehaviorSetAssetByPathNewElementRow::GetValidityToolTip

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.cpp, строка 204 · function

```
FText SRCBehaviorSetAssetByPathNewElementRow::GetValidityToolTip() const
```

AST · строки 204–234

```
206 Если (!ElementItem.IsValid())
208   Возвращает LOCTEXT("Error", "Error")
211 Выбор ветви — switch (ElementItem->Validity)
213   Ветка ERCPathBehaviorElementValidty::ValidPath
214     Возвращает LOCTEXT("ValidPathElement", "Points to a valid folder.")
216   Ветка ERCPathBehaviorElementValidty::ValidAsset
217     Возвращает LOCTEXT("ValidAssetElement", "Points to a valid asset.")
219   Ветка ERCPathBehaviorElementValidty::InvalidPath
220     Возвращает LOCTEXT("InvalidPathElement", "Does not point to a valid folder!")
222   Ветка ERCPathBehaviorElementValidty::InvalidAsset
223     Возвращает LOCTEXT("InvalidAssetElement", "Does not point to a valid asset!")
225   Ветка ERCPathBehaviorElementValidty::InvalidController
226     Возвращает LOCTEXT("InvalidControllerElement", "Invalid controller!")
228   Ветка ERCPathBehaviorElementValidty::EmptyControllerValue
229     Возвращает LOCTEXT("EmptyControllerValueElement", "Empty controller value!")
231   Ветка default
232     Возвращает LOCTEXT("UnknownPathElement", "Unknown.")
```

<a id="sym-896000"></a>

## SRCBehaviorSetAssetByPathNewElementRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/Private/UI/Behaviour/Builtin/Path/SRCBehaviorSetAssetByPathNewElementRow.h, строка 40 · function

```
SRCBehaviorSetAssetByPathNewElementRow::SLATE_BEGIN_ARGS(SRCBehaviorSetAssetByPathNewElementRow)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

