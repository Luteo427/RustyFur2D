# Записи 1029001–1030000

[По модулям](README.md) · [Предыдущий том](symbols-1029.md) · [Следующий том](symbols-1031.md)

<a id="sym-1029001"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 78 · function

```
void FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget(IDetailCategoryBuilder & SkinWeightCategory)
```

AST · строки 78–137

```
80 Операция — SkinWeightCategory.AddCustomRow(LOCTEXT("SkinWeightProfileLabel", "Skin Weight Profile")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CurrentSkinWeightProfile", "Skin Weight Profile")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(SkinWeightCombo, SNameComboBox) .OptionsSource(&SkinWeightProfileNames) .InitiallySelectedItem([this]() { // Make sure we check whether or not a profile has previously been set up to profile, and if so set the default selected combobox item accordingly const USkinnedMeshComponent* MeshComponent = WeakSkinnedMeshComponent.Get(); if (MeshComponent) { const int32 Index = SkinWeightProfileNames.IndexOfByPredicate([MeshComponent](TSharedPtr<FName> Name) { return *Name == MeshComponent->GetCurrentSkinWeightProfileName(); }); if (Index != INDEX_NONE) { return SkinWeightProfileNames[Index]; } } // This always return first item which is Name_None return SkinWeightProfileNames[0]; }()) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnComboBoxOpening(FOnComboBoxOpening::CreateLambda([this]() { // Retrieve currently selected value, and check whether or not it is still valid, it could be that a profile has been renamed or removed without updating the entries FName Name = SkinWeightCombo->GetSelectedItem().IsValid() ? *SkinWeightCombo->GetSelectedItem().Get() : NAME_None; PopulateSkinWeightProfileNames(); const int32 Index = SkinWeightProfileNames.IndexOfByPredicate([Name](TSharedPtr<FName> SearchName) { return Name == *SearchName; }); if (Index != INDEX_NONE) { SkinWeightCombo->SetSelectedItem(SkinWeightProfileNames[Index]); } })) .OnSelectionChanged(SNameComboBox::FOnNameSelectionChanged::CreateLambda([this](TSharedPtr<FName> SelectedProfile, ESelectInfo::Type SelectInfo) { // Apply the skin weight profile to the component, according to the selected the name, if (WeakSkinnedMeshComponent.IsValid() && SelectedProfile.IsValid()) { USkinnedMeshComponent* MeshComponent = WeakSkinnedMeshComponent.Get(); if (MeshComponent) { MeshComponent->ClearSkinWeightProfile(); if (*SelectedProfile != NAME_None) { MeshComponent->SetSkinWeightProfile(*SelectedProfile); } } } })) ]
```

<a id="sym-1029002"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160102

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 92 · function

```
FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160102()
```

Лямбда AST · строки 92–105

```
91 Захват лямбды — [this]
94 Объявляет — const USkinnedMeshComponent* MeshComponent = WeakSkinnedMeshComponent.Get();
95 Если (MeshComponent)
97   Объявляет — const int32 Index = SkinWeightProfileNames.IndexOfByPredicate([MeshComponent](TSharedPtr<FName> Name) { return *Name == MeshComponent->GetCurrentSkinWeightProfileName(); });
98   Если (Index != INDEX_NONE)
100     Возвращает SkinWeightProfileNames[Index]
104 Возвращает SkinWeightProfileNames[0]
```

<a id="sym-1029003"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160102::__anone000f5160202

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 97 · function

```
FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160102::__anone000f5160202(TSharedPtr<FName> Name)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [MeshComponent]
97 Возвращает *Name == MeshComponent->GetCurrentSkinWeightProfileName()
```

<a id="sym-1029004"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160302

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 108 · function

```
FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160302()
```

Лямбда AST · строки 108–118

```
107 Захват лямбды — [this]
110 Объявляет — FName Name = SkinWeightCombo->GetSelectedItem().IsValid() ? *SkinWeightCombo->GetSelectedItem().Get() : NAME_None;
111 Вызывает PopulateSkinWeightProfileNames()
113 Объявляет — const int32 Index = SkinWeightProfileNames.IndexOfByPredicate([Name](TSharedPtr<FName> SearchName) { return Name == *SearchName; });
114 Если (Index != INDEX_NONE)
116   Вызывает SkinWeightCombo->SetSelectedItem(SkinWeightProfileNames[Index])
```

<a id="sym-1029005"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160302::__anone000f5160402

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 113 · function

```
FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160302::__anone000f5160402(TSharedPtr<FName> SearchName)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [Name]
113 Возвращает Name == *SearchName
```

<a id="sym-1029006"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160502

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 120 · function

```
FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget::__anone000f5160502(TSharedPtr<FName> SelectedProfile, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 120–135

```
119 Захват лямбды — [this]
122 Если (WeakSkinnedMeshComponent.IsValid() && SelectedProfile.IsValid())
124   Объявляет — USkinnedMeshComponent* MeshComponent = WeakSkinnedMeshComponent.Get();
125   Если (MeshComponent)
127     Вызывает MeshComponent->ClearSkinWeightProfile()
129     Если (*SelectedProfile != NAME_None)
131       Вызывает MeshComponent->SetSkinWeightProfile(*SelectedProfile)
```

<a id="sym-1029007"></a>

## FSkinnedMeshComponentDetails::CreateActuallyUsedPhysicsAssetWidget

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 139 · function

```
void FSkinnedMeshComponentDetails::CreateActuallyUsedPhysicsAssetWidget(FDetailWidgetRow & OutWidgetRow,IDetailLayoutBuilder * DetailBuilder) const
```

AST · строки 139–168

```
141 Операция — OutWidgetRow .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CurrentPhysicsAsset", "Currently used Physics Asset")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth( 1 ) [ SNew(SEditableTextBox) .Text(this, &FSkinnedMeshComponentDetails::GetUsedPhysicsAssetAsText, DetailBuilder) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly(true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 2.0f, 1.0f ) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FSkinnedMeshComponentDetails::BrowseUsedPhysicsAsset, DetailBuilder)) ] ]
```

<a id="sym-1029008"></a>

## FSkinnedMeshComponentDetails::FindUniqueUsedPhysicsAsset

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 170 · function

```
bool FSkinnedMeshComponentDetails::FindUniqueUsedPhysicsAsset(IDetailLayoutBuilder * DetailBuilder,UPhysicsAsset * & OutFoundPhysicsAsset) const
```

AST · строки 170–195

```
172 Объявляет — int32 UsedPhysicsAssetCount = 0;
173 Записывает в OutFoundPhysicsAsset значение nullptr
175 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : DetailBuilder->GetSelectedObjects())
177   Если (AActor* Actor = Cast<AActor>(SelectedObject.Get()))
179     Перебор — for (UActorComponent* Component : Actor->GetComponents())
181       Если (USkinnedMeshComponent* SkinnedMeshComp = Cast<USkinnedMeshComponent>(Component))
184         Если (UsedPhysicsAssetCount > 0)
186           Возвращает false
188         Операция — ++UsedPhysicsAssetCount
189         Записывает в OutFoundPhysicsAsset значение SkinnedMeshComp->GetPhysicsAsset()
194 Возвращает true
```

<a id="sym-1029009"></a>

## FSkinnedMeshComponentDetails::PopulateSkinWeightProfileNames

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 197 · function

```
void FSkinnedMeshComponentDetails::PopulateSkinWeightProfileNames()
```

AST · строки 197–216

```
199 Вызывает SkinWeightProfileNames.Empty()
202 Объявляет — const FName DefaultProfileName = NAME_None;
203 Вызывает SkinWeightProfileNames.Add(MakeShared<FName>(DefaultProfileName))
206 Если (USkinnedMeshComponent* Component = WeakSkinnedMeshComponent.Get())
208   Если (USkeletalMesh* Mesh = Cast<USkeletalMesh>(Component->GetSkinnedAsset()))
210     Перебор — for (const FSkinWeightProfileInfo& Profile : Mesh->GetSkinWeightProfiles())
212       Вызывает SkinWeightProfileNames.AddUnique(MakeShared<FName>(Profile.Name))
```

<a id="sym-1029010"></a>

## FSkinnedMeshComponentDetails::GetUsedPhysicsAssetAsText

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 218 · function

```
FText FSkinnedMeshComponentDetails::GetUsedPhysicsAssetAsText(IDetailLayoutBuilder * DetailBuilder) const
```

AST · строки 218–233

```
220 Объявляет — UPhysicsAsset* UsedPhysicsAsset = NULL;
221 Если (! FindUniqueUsedPhysicsAsset(DetailBuilder, UsedPhysicsAsset))
223   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
225 Если (UsedPhysicsAsset)
227   Возвращает FText::FromString(UsedPhysicsAsset->GetName())
229 Иначе
231   Возвращает FText::GetEmpty()
```

<a id="sym-1029011"></a>

## FSkinnedMeshComponentDetails::BrowseUsedPhysicsAsset

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.cpp, строка 235 · function

```
void FSkinnedMeshComponentDetails::BrowseUsedPhysicsAsset(IDetailLayoutBuilder * DetailBuilder) const
```

AST · строки 235–245

```
237 Объявляет — UPhysicsAsset* UsedPhysicsAsset = NULL;
238 Если (FindUniqueUsedPhysicsAsset(DetailBuilder, UsedPhysicsAsset) && UsedPhysicsAsset != NULL)
241   Объявляет — TArray<UObject*> Objects;
242   Вызывает Objects.Add(UsedPhysicsAsset)
243   Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1029012"></a>

## FSkinnedMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FSkinnedMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028999)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029013"></a>

## FSkinnedMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 28 · prototype

```
void FSkinnedMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1029000)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029014"></a>

## FSkinnedMeshComponentDetails::CreateActuallyUsedPhysicsAssetWidget

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 31 · prototype

```
void FSkinnedMeshComponentDetails::CreateActuallyUsedPhysicsAssetWidget(FDetailWidgetRow & OutWidgetRow,IDetailLayoutBuilder * DetailBuilder) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029007)

<a id="sym-1029015"></a>

## FSkinnedMeshComponentDetails::GetUsedPhysicsAssetAsText

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 33 · prototype

```
FText FSkinnedMeshComponentDetails::GetUsedPhysicsAssetAsText(IDetailLayoutBuilder * DetailBuilder) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029010)

<a id="sym-1029016"></a>

## FSkinnedMeshComponentDetails::BrowseUsedPhysicsAsset

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 34 · prototype

```
void FSkinnedMeshComponentDetails::BrowseUsedPhysicsAsset(IDetailLayoutBuilder * DetailBuilder) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029011)

<a id="sym-1029017"></a>

## FSkinnedMeshComponentDetails::FindUniqueUsedPhysicsAsset

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 36 · prototype

```
bool FSkinnedMeshComponentDetails::FindUniqueUsedPhysicsAsset(IDetailLayoutBuilder * DetailBuilder,UPhysicsAsset * & OutFoundPhysicsAsset) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029008)

<a id="sym-1029018"></a>

## FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 38 · prototype

```
void FSkinnedMeshComponentDetails::CreateSkinWeightProfileSelectionWidget(IDetailCategoryBuilder & SkinWeightCategory)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029001)

<a id="sym-1029019"></a>

## FSkinnedMeshComponentDetails::PopulateSkinWeightProfileNames

Source/Editor/DetailCustomizations/Private/SkinnedMeshComponentDetails.h, строка 39 · prototype

```
void FSkinnedMeshComponentDetails::PopulateSkinWeightProfileNames()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029009)

<a id="sym-1029020"></a>

## FSkyLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FSkyLightComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FSkyLightComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable( new FSkyLightComponentDetails )
```

<a id="sym-1029021"></a>

## FSkyLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.cpp, строка 42 · function

```
void FSkyLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 42–118

```
44 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout.GetSelectedObjects();
45 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
47   Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[ObjectIndex];
48   Если (CurrentObject.IsValid())
50     Объявляет — ASkyLight* CurrentCaptureActor = Cast<ASkyLight>(CurrentObject.Get());
51     Если (CurrentCaptureActor != NULL)
53       Записывает в SkyLight значение CurrentCaptureActor
54       Выходит из ближайшего цикла или switch — break;
59 Объявляет — USkyLightComponent* SkyLightComponent = SkyLight.IsValid() ? SkyLight->GetLightComponent() : nullptr;
62 Объявляет — TSharedRef<IPropertyHandle> MobilityHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USkyLightComponent, Mobility), USceneComponent::StaticClass());
64 Вызывает MobilityHandle->SetToolTipText(LOCTEXT("SkyLightMobilityTooltip", "Mobility for sky light components determines what rendering methods will be used.  A Stationary sky light has its shadowing baked into Bent Normal AO by Lightmass, but its lighting can be changed in game."))
66 Объявляет — TSharedPtr<IPropertyHandle> LightIntensityProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USkyLightComponent, Intensity), ULightComponentBase::StaticClass());
68 Если ( LightIntensityProperty->IsValidHandle() )
71   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMin", TEXT("0.0f"))
72   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMax", TEXT("50000.0f"))
73   Вызывает LightIntensityProperty->SetInstanceMetaData("SliderExponent", TEXT("10.0f"))
75   Если (!SkyLightComponent || (SkyLightComponent->SourceType != SLS_CapturedScene && SkyLightComponent->IsRealTimeCaptureEnabled()))
77     Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("CandelaPerMeter2"))
79   Иначе
81     Вызывает LightIntensityProperty->SetPropertyDisplayName(LOCTEXT("LightIntensityScaleDisplayName", "Intensity Scale"))
85 Вызывает DetailLayout.EditCategory("Light", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
89 Вызывает DetailLayout.EditCategory("Rendering", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
91 Объявляет — TSharedPtr<IPropertyHandle> SourceTypeProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USkyLightComponent, SourceType), USkyLightComponent::StaticClass());
92 Вызывает SourceTypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FSkyLightComponentDetails::OnSourceTypeChanged))
95 Операция — DetailLayout.EditCategory( "SkyLight" ) .AddCustomRow( NSLOCTEXT("SkyLightDetails", "UpdateSkyLight", "Recapture Scene") ) .NameContent() [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( NSLOCTEXT("SkyLightDetails", "UpdateSkyLight", "Recapture Scene") ) ] .ValueContent() .MaxDesiredWidth(125.f) .MinDesiredWidth(125.f) [ SNew(SButton) .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked( this, &FSkyLightComponentDetails::OnUpdateSkyCapture ) [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( NSLOCTEXT("SkyLightDetails", "UpdateSkyCapture", "Recapture") ) ] ]
```

<a id="sym-1029022"></a>

## FSkyLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.cpp, строка 120 · function

```
void FSkyLightComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 120–124

```
122 Записывает в CachedDetailBuilder значение DetailBuilder
123 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-1029023"></a>

## FSkyLightComponentDetails::OnUpdateSkyCapture

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.cpp, строка 126 · function

```
FReply FSkyLightComponentDetails::OnUpdateSkyCapture()
```

AST · строки 126–137

```
128 Если (SkyLight.IsValid())
130   Если (UWorld* SkyLightWorld = SkyLight->GetWorld())
132     Вызывает SkyLightWorld->UpdateAllSkyCaptures()
136 Возвращает FReply::Handled()
```

<a id="sym-1029024"></a>

## FSkyLightComponentDetails::OnSourceTypeChanged

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.cpp, строка 139 · function

```
void FSkyLightComponentDetails::OnSourceTypeChanged()
```

AST · строки 139–146

```
141 Объявляет — IDetailLayoutBuilder* DetailBuilder = CachedDetailBuilder.Pin().Get();
142 Если (DetailBuilder)
144   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1029025"></a>

## FSkyLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSkyLightComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029020)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029026"></a>

## FSkyLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.h, строка 22 · prototype

```
void FSkyLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029021)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029027"></a>

## FSkyLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.h, строка 23 · prototype

```
void FSkyLightComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029022)

<a id="sym-1029028"></a>

## FSkyLightComponentDetails::OnUpdateSkyCapture

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.h, строка 25 · prototype

```
FReply FSkyLightComponentDetails::OnUpdateSkyCapture()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029023)

<a id="sym-1029029"></a>

## FSkyLightComponentDetails::OnSourceTypeChanged

Source/Editor/DetailCustomizations/Private/SkyLightComponentDetails.h, строка 27 · prototype

```
void FSkyLightComponentDetails::OnSourceTypeChanged()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029024)

<a id="sym-1029030"></a>

## SSlateBrushPreview::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 92 · function

```
SSlateBrushPreview::SLATE_BEGIN_ARGS(SSlateBrushPreview)
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-1029031"></a>

## SSlateBrushPreview::SLATE_ARGUMENT

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 94 · function

```
SSlateBrushPreview::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,DrawAsProperty)
```

Границы Ctags · строки 94–258

```
108 Записывает в DrawAsProperty значение InArgs._DrawAsProperty
109 Записывает в TilingProperty значение InArgs._TilingProperty
110 Записывает в ImageSizeProperty значение InArgs._ImageSizeProperty
111 Записывает в MarginProperty значение InArgs._MarginProperty
112 Записывает в ResourceObjectProperty значение InArgs._ResourceObjectProperty
113 Записывает в ImageTypeProperty значение InArgs._ImageTypeProperty
115 Объявляет — FSimpleDelegate OnDrawAsChangedDelegate = FSimpleDelegate::CreateSP( this, &SSlateBrushPreview::OnDrawAsChanged );
116 Вызывает DrawAsProperty->SetOnPropertyValueChanged( OnDrawAsChangedDelegate )
118 Объявляет — FSimpleDelegate OnTilingChangedDelegate = FSimpleDelegate::CreateSP( this, &SSlateBrushPreview::OnTilingChanged );
119 Вызывает TilingProperty->SetOnPropertyValueChanged( OnTilingChangedDelegate )
121 Объявляет — FSimpleDelegate OnBrushResourceChangedDelegate = FSimpleDelegate::CreateSP( this, &SSlateBrushPreview::OnBrushResourceChanged );
122 Вызывает ResourceObjectProperty->SetOnPropertyValueChanged( OnBrushResourceChangedDelegate )
124 Объявляет — FSimpleDelegate OnImageSizeChangedDelegate = FSimpleDelegate::CreateSP( this, &SSlateBrushPreview::OnImageSizeChanged );
125 Вызывает ImageSizeProperty->SetOnPropertyValueChanged( OnImageSizeChangedDelegate )
127 Объявляет — uint32 NumChildren = 0;
128 Вызывает ImageSizeProperty->GetNumChildren( NumChildren )
129 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
131   Объявляет — TSharedPtr<IPropertyHandle> Child = ImageSizeProperty->GetChildHandle( ChildIndex );
132   Вызывает Child->SetOnPropertyValueChanged( OnImageSizeChangedDelegate )
135 Объявляет — FSimpleDelegate OnMarginChangedDelegate = FSimpleDelegate::CreateSP( this, &SSlateBrushPreview::OnMarginChanged );
136 Вызывает MarginProperty->SetOnPropertyValueChanged( OnMarginChangedDelegate )
138 Вызывает MarginProperty->GetNumChildren( NumChildren )
139 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
141   Объявляет — TSharedPtr<IPropertyHandle> Child = MarginProperty->GetChildHandle( ChildIndex );
142   Вызывает Child->SetOnPropertyValueChanged( OnMarginChangedDelegate )
145 Записывает в HorizontalAlignment значение EHorizontalAlignment::HAlign_Fill
146 Записывает в VerticalAlignment значение EVerticalAlignment::VAlign_Fill
147 Записывает в bUserIsResizing значение false
148 Записывает в MouseZone значение WZ_NotInWidget
150 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush( "PropertyEditor.SlateBrushPreview" ) ) .Padding( FMargin( 4.0f, 4.0f, 4.0f, 14.0f ) ) [ SNew( SBox ) .WidthOverride( this, &SSlateBrushPreview::GetPreviewWidth ) .HeightOverride( this, &SSlateBrushPreview::GetPreviewHeight ) [ SNew( SOverlay ) +SOverlay::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "Checkerboard" ) ) ] +SOverlay::Slot() .Padding( FMargin( ImagePadding ) ) .Expose( OverlaySlot ) [ SNew( SImage ) .Image( InArgs._SlateBrush ) ] +SOverlay::Slot() .HAlign( HAlign_Left ) .VAlign( VAlign_Fill ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SSpacer ) .Size( this, &SSlateBrushPreview::GetLeftMarginLinePosition ) ] +SHorizontalBox::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "PropertyEditor.VerticalDottedLine" ) ) .Visibility( this, &SSlateBrushPreview::GetMarginLineVisibility ) ] ] +SOverlay::Slot() .HAlign( HAlign_Left ) .VAlign( VAlign_Fill ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SSpacer ) .Size( this, &SSlateBrushPreview::GetRightMarginLinePosition ) ] +SHorizontalBox::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "PropertyEditor.VerticalDottedLine" ) ) .Visibility( this, &SSlateBrushPreview::GetMarginLineVisibility ) ] ] +SOverlay::Slot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SSpacer ) .Size( this, &SSlateBrushPreview::GetTopMarginLinePosition ) ] +SVerticalBox::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "PropertyEditor.HorizontalDottedLine" ) ) .Visibility( this, &SSlateBrushPreview::GetMarginLineVisibility ) ] ] +SOverlay::Slot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SSpacer ) .Size( this, &SSlateBrushPreview::GetBottomMarginLinePosition ) ] +SVerticalBox::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "PropertyEditor.HorizontalDottedLine" ) ) .Visibility( this, &SSlateBrushPreview::GetMarginLineVisibility ) ] ] ] ] )
253 Записывает в CachedTextureSize значение FVector2f::ZeroVector
254 Вызывает CachePropertyValues()
255 Вызывает SetDefaultAlignment()
256 Вызывает UpdatePreviewImageSize()
257 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029032"></a>

## SSlateBrushPreview::GenerateAlignmentComboBoxes

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 263 · function

```
TSharedRef<SWidget> SSlateBrushPreview::GenerateAlignmentComboBoxes()
```

AST · строки 263–328

```
265 Вызывает HorizontalAlignmentComboItems.Add( MakeShareable( new EHorizontalAlignment( EHorizontalAlignment::HAlign_Fill ) ) )
266 Вызывает HorizontalAlignmentComboItems.Add( MakeShareable( new EHorizontalAlignment( EHorizontalAlignment::HAlign_Left ) ) )
267 Вызывает HorizontalAlignmentComboItems.Add( MakeShareable( new EHorizontalAlignment( EHorizontalAlignment::HAlign_Center ) ) )
268 Вызывает HorizontalAlignmentComboItems.Add( MakeShareable( new EHorizontalAlignment( EHorizontalAlignment::HAlign_Right ) ) )
269 Вызывает VerticalAlignmentComboItems.Add( MakeShareable( new EVerticalAlignment( EVerticalAlignment::VAlign_Fill ) ) )
270 Вызывает VerticalAlignmentComboItems.Add( MakeShareable( new EVerticalAlignment( EVerticalAlignment::VAlign_Top ) ) )
271 Вызывает VerticalAlignmentComboItems.Add( MakeShareable( new EVerticalAlignment( EVerticalAlignment::VAlign_Center ) ) )
272 Вызывает VerticalAlignmentComboItems.Add( MakeShareable( new EVerticalAlignment( EVerticalAlignment::VAlign_Bottom ) ) )
274 Возвращает SNew( SUniformGridPanel ) .SlotPadding( FAppStyle::GetMargin( "StandardDialog.SlotPadding" ) ) +SUniformGridPanel::Slot( 0, 0 ) .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( NSLOCTEXT( "UnrealEd", "HorizontalAlignment", "Horizontal Alignment" ) ) .ToolTipText( NSLOCTEXT( "UnrealEd", "PreviewHorizontalAlignment", "Horizontal alignment for the preview" ) ) ] +SUniformGridPanel::Slot( 1, 0 ) [ SAssignNew( HorizontalAlignmentCombo, SComboBox< TSharedPtr<EHorizontalAlignment> > ) .OptionsSource( &HorizontalAlignmentComboItems ) .OnGenerateWidget( this, &SSlateBrushPreview::MakeHorizontalAlignmentComboButtonItemWidget ) .InitiallySelectedItem( HorizontalAlignmentComboItems[ 0 ] ) .OnSelectionChanged( this, &SSlateBrushPreview::OnHorizontalAlignmentComboSelectionChanged ) .Content() [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( this, &SSlateBrushPreview::GetHorizontalAlignmentComboBoxContent ) .ToolTipText( this, &SSlateBrushPreview::GetHorizontalAlignmentComboBoxContentToolTip ) ] ] +SUniformGridPanel::Slot( 2, 0 ) .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( NSLOCTEXT( "UnrealEd", "VerticalAlignment", "Vertical Alignment" ) ) .ToolTipText( NSLOCTEXT( "UnrealEd", "PreviewVerticalAlignment", "Vertical alignment for the preview" ) ) ] +SUniformGridPanel::Slot( 3, 0 ) [ SAssignNew( VerticalAlignmentCombo, SComboBox< TSharedPtr<EVerticalAlignment> > ) .OptionsSource( &VerticalAlignmentComboItems ) .OnGenerateWidget( this, &SSlateBrushPreview::MakeVerticalAlignmentComboButtonItemWidget ) .InitiallySelectedItem( VerticalAlignmentComboItems[ 0 ] ) .OnSelectionChanged( this, &SSlateBrushPreview::OnVerticalAlignmentComboSelectionChanged ) .Content() [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( this, &SSlateBrushPreview::GetVerticalAlignmentComboBoxContent ) .ToolTipText( this, &SSlateBrushPreview::GetVerticalAlignmentComboBoxContentToolTip ) ] ]
```

<a id="sym-1029033"></a>

## SSlateBrushPreview::OnMouseButtonDown

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 345 · function

```
FReply SSlateBrushPreview::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 345–358

```
347 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
349   Записывает в bUserIsResizing значение true
350   Записывает в ResizeAnchorPosition значение MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() )
351   Записывает в ResizeAnchorSize значение PreviewImageSize
352   Возвращает FReply::Handled().CaptureMouse( SharedThis( this ) )
354 Иначе
356   Возвращает FReply::Unhandled()
```

<a id="sym-1029034"></a>

## SSlateBrushPreview::OnMouseButtonUp

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 360 · function

```
FReply SSlateBrushPreview::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 360–371

```
362 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bUserIsResizing )
364   Записывает в bUserIsResizing значение false
365   Возвращает FReply::Handled().ReleaseMouseCapture()
367 Иначе
369   Возвращает FReply::Unhandled()
```

<a id="sym-1029035"></a>

## SSlateBrushPreview::OnMouseMove

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 373 · function

```
FReply SSlateBrushPreview::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 373–402

```
375 Объявляет — const FVector2f LocalMouseCoordinates( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
377 Если ( bUserIsResizing )
379   Если ( MouseZone >= WZ_RightBorder && MouseZone <= WZ_BottomRightBorder )
381     Объявляет — FVector2f Delta( LocalMouseCoordinates - ResizeAnchorPosition );
383     Если ( MouseZone == WZ_RightBorder )
385       Записывает в Delta.Y значение 0.0f
387     Иначе
387       Если ( MouseZone == WZ_BottomBorder )
389         Записывает в Delta.X значение 0.0f
392     Вызывает PreviewImageSize.Set( FMath::Max( ResizeAnchorSize.X + Delta.X, 16.0f ), FMath::Max( ResizeAnchorSize.Y + Delta.Y, 16.0f ) )
393     Вызывает UpdateMarginLinePositions()
396 Иначе
398   Записывает в MouseZone значение FindMouseZone( LocalMouseCoordinates )
401 Возвращает FReply::Unhandled()
```

<a id="sym-1029036"></a>

## SSlateBrushPreview::OnMouseEnter

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 404 · function

```
void SSlateBrushPreview::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 404–409

```
406 Объявляет — const FVector2f LocalMouseCoordinates( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
407 Записывает в MouseZone значение FindMouseZone( LocalMouseCoordinates )
408 Вызывает SBorder::OnMouseEnter( MyGeometry, MouseEvent )
```

<a id="sym-1029037"></a>

## SSlateBrushPreview::OnMouseLeave

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 411 · function

```
void SSlateBrushPreview::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 411–418

```
413 Если ( !bUserIsResizing )
415   Записывает в MouseZone значение WZ_NotInWidget
416   Вызывает SBorder::OnMouseLeave( MouseEvent )
```

<a id="sym-1029038"></a>

## SSlateBrushPreview::OnCursorQuery

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 420 · function

```
FCursorReply SSlateBrushPreview::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 420–438

```
422 Если ( MouseZone == WZ_RightBorder )
424   Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
426 Иначе
426   Если ( MouseZone == WZ_BottomBorder)
428     Возвращает FCursorReply::Cursor( EMouseCursor::ResizeUpDown )
430   Иначе
430     Если ( MouseZone == WZ_BottomRightBorder )
432       Возвращает FCursorReply::Cursor( EMouseCursor::ResizeSouthEast )
434     Иначе
436       Возвращает FCursorReply::Unhandled()
```

<a id="sym-1029039"></a>

## SSlateBrushPreview::FindMouseZone

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 447 · function

```
EWidgetZone SSlateBrushPreview::FindMouseZone(const FVector2f & LocalMouseCoordinates) const
```

AST · строки 447–466

```
449 Объявляет — EWidgetZone InMouseZone = WZ_NotInWidget;
450 Объявляет — const FVector2f DesiredZoneSize( GetDesiredSize() );
452 Если ( LocalMouseCoordinates.X > DesiredZoneSize.X - BorderHitSize )
454   Записывает в InMouseZone значение LocalMouseCoordinates.Y > DesiredZoneSize.Y - BorderHitSize ? WZ_BottomRightBorder : WZ_RightBorder
456 Иначе
456   Если ( LocalMouseCoordinates.Y > DesiredZoneSize.Y - BorderHitSize )
458     Записывает в InMouseZone значение WZ_BottomBorder
460   Иначе
460     Если ( LocalMouseCoordinates.X >= BorderHitSize && LocalMouseCoordinates.Y >= BorderHitSize )
462       Записывает в InMouseZone значение WZ_InWidget
465 Возвращает InMouseZone
```

<a id="sym-1029040"></a>

## SSlateBrushPreview::MakeHorizontalAlignmentComboText

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 471 · function

```
FText SSlateBrushPreview::MakeHorizontalAlignmentComboText(EHorizontalAlignment Alignment) const
```

AST · строки 471–495

```
473 Объявляет — FText AlignmentText;
475 Выбор ветви — switch( Alignment )
477   Ветка EHorizontalAlignment::HAlign_Fill
478     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentFill", "Fill" )
479     Выходит из ближайшего цикла или switch — break;
481   Ветка EHorizontalAlignment::HAlign_Left
482     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentLeft", "Left" )
483     Выходит из ближайшего цикла или switch — break;
485   Ветка EHorizontalAlignment::HAlign_Center
486     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentCenter", "Center" )
487     Выходит из ближайшего цикла или switch — break;
489   Ветка EHorizontalAlignment::HAlign_Right
490     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentRight", "Right" )
491     Выходит из ближайшего цикла или switch — break;
494 Возвращает AlignmentText
```

<a id="sym-1029041"></a>

## SSlateBrushPreview::MakeVerticalAlignmentComboText

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 500 · function

```
FText SSlateBrushPreview::MakeVerticalAlignmentComboText(EVerticalAlignment Alignment) const
```

AST · строки 500–524

```
502 Объявляет — FText AlignmentText;
504 Выбор ветви — switch( Alignment )
506   Ветка EVerticalAlignment::VAlign_Fill
507     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentFill", "Fill" )
508     Выходит из ближайшего цикла или switch — break;
510   Ветка EVerticalAlignment::VAlign_Top
511     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentTop", "Top" )
512     Выходит из ближайшего цикла или switch — break;
514   Ветка EVerticalAlignment::VAlign_Center
515     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentCenter", "Center" )
516     Выходит из ближайшего цикла или switch — break;
518   Ветка EVerticalAlignment::VAlign_Bottom
519     Записывает в AlignmentText значение NSLOCTEXT( "UnrealEd", "AlignmentBottom", "Bottom" )
520     Выходит из ближайшего цикла или switch — break;
523 Возвращает AlignmentText
```

<a id="sym-1029042"></a>

## SSlateBrushPreview::MakeHorizontalAlignmentComboToolTipText

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 529 · function

```
FText SSlateBrushPreview::MakeHorizontalAlignmentComboToolTipText(EHorizontalAlignment Alignment) const
```

AST · строки 529–553

```
531 Объявляет — FText ToolTipText;
533 Выбор ветви — switch( Alignment )
535   Ветка EHorizontalAlignment::HAlign_Fill
536     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentFillToolTip", "The image will fill the preview" )
537     Выходит из ближайшего цикла или switch — break;
539   Ветка EHorizontalAlignment::HAlign_Left
540     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentLeftToolTip", "The image will be aligned to the left of the preview" )
541     Выходит из ближайшего цикла или switch — break;
543   Ветка EHorizontalAlignment::HAlign_Center
544     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentCenterToolTip", "The image will be positioned in the centre of the preview" )
545     Выходит из ближайшего цикла или switch — break;
547   Ветка EHorizontalAlignment::HAlign_Right
548     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentRightToolTip", "The image will be aligned from the right of the preview" )
549     Выходит из ближайшего цикла или switch — break;
552 Возвращает ToolTipText
```

<a id="sym-1029043"></a>

## SSlateBrushPreview::MakeVerticalAlignmentComboToolTipText

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 558 · function

```
FText SSlateBrushPreview::MakeVerticalAlignmentComboToolTipText(EVerticalAlignment Alignment) const
```

AST · строки 558–582

```
560 Объявляет — FText ToolTipText;
562 Выбор ветви — switch( Alignment )
564   Ветка EVerticalAlignment::VAlign_Fill
565     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentFillToolTip", "The image will fill the preview" )
566     Выходит из ближайшего цикла или switch — break;
568   Ветка EVerticalAlignment::VAlign_Top
569     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentTopToolTip", "The image will be aligned to the top of the preview" )
570     Выходит из ближайшего цикла или switch — break;
572   Ветка EVerticalAlignment::VAlign_Center
573     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentCenterToolTip", "The image will be positioned in the centre of the preview" )
574     Выходит из ближайшего цикла или switch — break;
576   Ветка EVerticalAlignment::VAlign_Bottom
577     Записывает в ToolTipText значение NSLOCTEXT( "UnrealEd", "AlignmentBottomToolTip", "The image will be aligned from the bottom of the preview" )
578     Выходит из ближайшего цикла или switch — break;
581 Возвращает ToolTipText
```

<a id="sym-1029044"></a>

## SSlateBrushPreview::MakeHorizontalAlignmentComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 587 · function

```
TSharedRef<SWidget> SSlateBrushPreview::MakeHorizontalAlignmentComboButtonItemWidget(TSharedPtr<EHorizontalAlignment> Alignment)
```

AST · строки 587–594

```
589 Возвращает SNew( STextBlock ) .Text( MakeHorizontalAlignmentComboText( *Alignment ) ) .ToolTipText( MakeHorizontalAlignmentComboToolTipText( *Alignment ) ) .Font( IDetailLayoutBuilder::GetDetailFont() )
```

<a id="sym-1029045"></a>

## SSlateBrushPreview::MakeVerticalAlignmentComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 599 · function

```
TSharedRef<SWidget> SSlateBrushPreview::MakeVerticalAlignmentComboButtonItemWidget(TSharedPtr<EVerticalAlignment> Alignment)
```

AST · строки 599–606

```
601 Возвращает SNew( STextBlock ) .Text( MakeVerticalAlignmentComboText( *Alignment ) ) .ToolTipText( MakeVerticalAlignmentComboToolTipText( *Alignment ) ) .Font( IDetailLayoutBuilder::GetDetailFont() )
```

<a id="sym-1029046"></a>

## SSlateBrushPreview::GetHorizontalAlignmentComboBoxContent

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 611 · function

```
FText SSlateBrushPreview::GetHorizontalAlignmentComboBoxContent() const
```

Возвращает результат MakeHorizontalAlignmentComboText с аргументами  HorizontalAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает MakeHorizontalAlignmentComboText( HorizontalAlignment )
```

<a id="sym-1029047"></a>

## SSlateBrushPreview::GetVerticalAlignmentComboBoxContent

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 619 · function

```
FText SSlateBrushPreview::GetVerticalAlignmentComboBoxContent() const
```

Возвращает результат MakeVerticalAlignmentComboText с аргументами  VerticalAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает MakeVerticalAlignmentComboText( VerticalAlignment )
```

<a id="sym-1029048"></a>

## SSlateBrushPreview::GetHorizontalAlignmentComboBoxContentToolTip

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 627 · function

```
FText SSlateBrushPreview::GetHorizontalAlignmentComboBoxContentToolTip() const
```

Возвращает результат MakeHorizontalAlignmentComboToolTipText с аргументами  HorizontalAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает MakeHorizontalAlignmentComboToolTipText( HorizontalAlignment )
```

<a id="sym-1029049"></a>

## SSlateBrushPreview::GetVerticalAlignmentComboBoxContentToolTip

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 635 · function

```
FText SSlateBrushPreview::GetVerticalAlignmentComboBoxContentToolTip() const
```

Возвращает результат MakeVerticalAlignmentComboToolTipText с аргументами  VerticalAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает MakeVerticalAlignmentComboToolTipText( VerticalAlignment )
```

<a id="sym-1029050"></a>

## SSlateBrushPreview::CachePropertyValues

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 643 · function

```
void SSlateBrushPreview::CachePropertyValues()
```

AST · строки 643–699

```
645 Объявляет — UObject* ResourceObject;
646 Объявляет — FPropertyAccess::Result Result = ResourceObjectProperty->GetValue( ResourceObject );
647 Если ( Result == FPropertyAccess::Success )
649   Операция — using ImageSizeType = decltype(FSlateBrush::ImageSize);
651   Объявляет — TArray<void*> RawData;
652   Вызывает ImageSizeProperty->AccessRawData(RawData)
653   Если (RawData.Num() > 0 && RawData[0] != NULL)
655     Записывает в CachedImageSizeValue значение *static_cast<ImageSizeType*>(RawData[0])
658   Объявляет — UTexture2D* BrushTexture = Cast<UTexture2D>(ResourceObject);
659   Если ( BrushTexture )
661     Если ( BrushTexture->IsDefaultTexture() )
664       Объявляет — UTexture* const BaseTexture = BrushTexture;
665       Вызывает FTextureCompilingManager::Get().FinishCompilation( MakeArrayView(&BaseTexture, 1) )
667     Записывает в CachedTextureSize значение FVector2f( static_cast<float>(BrushTexture->GetSizeX()), static_cast<float>(BrushTexture->GetSizeY()) )
669   Иначе
669     Если ( ISlateTextureAtlasInterface* AtlasedTextureObject = Cast<ISlateTextureAtlasInterface>(ResourceObject) )
671       Записывает в CachedTextureSize значение UE::Slate::CastToVector2f(AtlasedTextureObject->GetSlateAtlasData().GetSourceDimensions())
673     Иначе
673       Если ( CachedTextureSize == FVector2f::ZeroVector )
676         Записывает в CachedTextureSize значение CachedImageSizeValue
679   Объявляет — uint8 DrawAsType;
680   Записывает в Result значение DrawAsProperty->GetValue( DrawAsType )
681   Если ( Result == FPropertyAccess::Success )
683     Записывает в CachedDrawAsType значение static_cast<ESlateBrushDrawType::Type>(DrawAsType)
686   Объявляет — uint8 TilingType;
687   Записывает в Result значение TilingProperty->GetValue( TilingType )
688   Если ( Result == FPropertyAccess::Success )
690     Записывает в CachedTilingType значение static_cast<ESlateBrushTileType::Type>(TilingType)
693   Вызывает MarginProperty->AccessRawData( RawData )
694   Если ( RawData.Num() > 0 && RawData[ 0 ] != NULL )
696     Записывает в CachedMarginPropertyValue значение *static_cast<FMargin*>(RawData[ 0 ])
```

<a id="sym-1029051"></a>

## SSlateBrushPreview::OnHorizontalAlignmentComboSelectionChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 704 · function

```
void SSlateBrushPreview::OnHorizontalAlignmentComboSelectionChanged(TSharedPtr<EHorizontalAlignment> NewSelection,ESelectInfo::Type)
```

AST · строки 704–709

```
706 Записывает в HorizontalAlignment значение *NewSelection
707 Вызывает UpdateOverlayAlignment()
708 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029052"></a>

## SSlateBrushPreview::OnVerticalAlignmentComboSelectionChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 714 · function

```
void SSlateBrushPreview::OnVerticalAlignmentComboSelectionChanged(TSharedPtr<EVerticalAlignment> NewSelection,ESelectInfo::Type)
```

AST · строки 714–719

```
716 Записывает в VerticalAlignment значение *NewSelection
717 Вызывает UpdateOverlayAlignment()
718 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029053"></a>

## SSlateBrushPreview::GetHorizontalAlignment

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 724 · function

```
EHorizontalAlignment SSlateBrushPreview::GetHorizontalAlignment() const
```

AST · строки 724–727

```
726 Возвращает HorizontalAlignment
```

<a id="sym-1029054"></a>

## SSlateBrushPreview::GetVerticalAlignment

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 732 · function

```
EVerticalAlignment SSlateBrushPreview::GetVerticalAlignment() const
```

AST · строки 732–735

```
734 Возвращает VerticalAlignment
```

<a id="sym-1029055"></a>

## SSlateBrushPreview::UpdateMarginLinePositions

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 740 · function

```
void SSlateBrushPreview::UpdateMarginLinePositions()
```

AST · строки 740–792

```
742 Объявляет — const FVector2f DrawSize( (HorizontalAlignment == EHorizontalAlignment::HAlign_Fill || PreviewImageSize.X < CachedImageSizeValue.X) ? PreviewImageSize.X : CachedImageSizeValue.X, (VerticalAlignment == EVerticalAlignment::VAlign_Fill || PreviewImageSize.Y < CachedImageSizeValue.Y) ? PreviewImageSize.Y : CachedImageSizeValue.Y );
745 Объявляет — FVector2f Position( 0.0f, 0.0f );
747 Если ( PreviewImageSize.X > DrawSize.X )
749   Если ( HorizontalAlignment == EHorizontalAlignment::HAlign_Center )
751     Записывает в Position.X значение (PreviewImageSize.X - DrawSize.X) * 0.5f
753   Иначе
753     Если ( HorizontalAlignment == EHorizontalAlignment::HAlign_Right )
755       Записывает в Position.X значение PreviewImageSize.X - DrawSize.X
759 Если ( PreviewImageSize.Y > DrawSize.Y )
761   Если ( VerticalAlignment == EVerticalAlignment::VAlign_Center )
763     Записывает в Position.Y значение (PreviewImageSize.Y - DrawSize.Y) * 0.5f
765   Иначе
765     Если ( VerticalAlignment == EVerticalAlignment::VAlign_Bottom )
767       Записывает в Position.Y значение PreviewImageSize.Y - DrawSize.Y
771 Объявляет — float LeftMargin = CachedTextureSize.X * CachedMarginPropertyValue.Left;
772 Объявляет — float RightMargin = DrawSize.X - CachedTextureSize.X * CachedMarginPropertyValue.Right;
773 Объявляет — float TopMargin = CachedTextureSize.Y * CachedMarginPropertyValue.Top;
774 Объявляет — float BottomMargin = DrawSize.Y - CachedTextureSize.Y * CachedMarginPropertyValue.Bottom;
776 Если ( RightMargin < LeftMargin )
778   Записывает в LeftMargin значение DrawSize.X * 0.5f
779   Записывает в RightMargin значение LeftMargin
782 Если ( BottomMargin < TopMargin )
784   Записывает в TopMargin значение DrawSize.Y * 0.5f
785   Записывает в BottomMargin значение TopMargin
788 Записывает в MarginLinePositions[ MarginLine_Left ] значение FVector2f( ImagePadding + Position.X + LeftMargin, 1.0f )
789 Записывает в MarginLinePositions[ MarginLine_Right ] значение FVector2f( ImagePadding + Position.X + RightMargin, 1.0f )
790 Записывает в MarginLinePositions[ MarginLine_Top ] значение FVector2f( 1.0f, ImagePadding + Position.Y + TopMargin )
791 Записывает в MarginLinePositions[ MarginLine_Bottom ] значение FVector2f( 1.0f, ImagePadding + Position.Y + BottomMargin )
```

<a id="sym-1029056"></a>

## SSlateBrushPreview::SetDefaultAlignment

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 797 · function

```
void SSlateBrushPreview::SetDefaultAlignment()
```

AST · строки 797–832

```
799 Записывает в HorizontalAlignment значение EHorizontalAlignment::HAlign_Fill
800 Записывает в VerticalAlignment значение EVerticalAlignment::VAlign_Fill
802 Если ( CachedDrawAsType == ESlateBrushDrawType::Image )
804   Выбор ветви — switch( CachedTilingType )
806     Ветка ESlateBrushTileType::NoTile
807       Записывает в HorizontalAlignment значение EHorizontalAlignment::HAlign_Center
808       Записывает в VerticalAlignment значение EVerticalAlignment::VAlign_Center
809       Выходит из ближайшего цикла или switch — break;
811     Ветка ESlateBrushTileType::Horizontal
812       Записывает в VerticalAlignment значение EVerticalAlignment::VAlign_Center
813       Выходит из ближайшего цикла или switch — break;
815     Ветка ESlateBrushTileType::Vertical
816       Записывает в HorizontalAlignment значение EHorizontalAlignment::HAlign_Center
817       Выходит из ближайшего цикла или switch — break;
818     Ветка ESlateBrushTileType::Both
819       Выходит из ближайшего цикла или switch — break;
823 Вызывает UpdateOverlayAlignment()
825 Если ( HorizontalAlignmentCombo.IsValid() )
827   Вызывает HorizontalAlignmentCombo->SetSelectedItem( HorizontalAlignmentComboItems[ HorizontalAlignment ] )
828   Вызывает HorizontalAlignmentCombo->RefreshOptions()
829   Вызывает VerticalAlignmentCombo->SetSelectedItem( VerticalAlignmentComboItems[ VerticalAlignment ] )
830   Вызывает VerticalAlignmentCombo->RefreshOptions()
```

<a id="sym-1029057"></a>

## SSlateBrushPreview::UpdateOverlayAlignment

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 837 · function

```
void SSlateBrushPreview::UpdateOverlayAlignment()
```

AST · строки 837–841

```
839 Вызывает OverlaySlot->SetHorizontalAlignment( HorizontalAlignment )
840 Вызывает OverlaySlot->SetVerticalAlignment( VerticalAlignment )
```

<a id="sym-1029058"></a>

## SSlateBrushPreview::UpdatePreviewImageSize

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 846 · function

```
void SSlateBrushPreview::UpdatePreviewImageSize()
```

Выполняет присваивание PreviewImageSize из CachedTextureSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 846–849

```
848 Записывает в PreviewImageSize значение CachedTextureSize
```

<a id="sym-1029059"></a>

## SSlateBrushPreview::OnDrawAsChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 854 · function

```
void SSlateBrushPreview::OnDrawAsChanged()
```

AST · строки 854–878

```
856 Вызывает CachePropertyValues()
858 Если ( CachedDrawAsType != ESlateBrushDrawType::Box && CachedDrawAsType != ESlateBrushDrawType::Border )
860   Объявляет — TArray<void*> RawData;
862   Если ( MarginProperty.IsValid() && MarginProperty->GetProperty() )
864     Вызывает MarginProperty->AccessRawData( RawData )
865     Вызывает check( RawData[ 0 ] != NULL )
866     Записывает в *static_cast<FMargin*>(RawData[ 0 ]) значение FMargin()
869 Иначе
871   Записывает в CachedTilingType значение ESlateBrushTileType::NoTile
872   Объявляет — FPropertyAccess::Result Result = TilingProperty->SetValue( static_cast<uint8>(ESlateBrushTileType::NoTile) );
873   Вызывает check( Result == FPropertyAccess::Success )
876 Вызывает SetDefaultAlignment()
877 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029060"></a>

## SSlateBrushPreview::OnTilingChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 883 · function

```
void SSlateBrushPreview::OnTilingChanged()
```

AST · строки 883–888

```
885 Вызывает CachePropertyValues()
886 Вызывает SetDefaultAlignment()
887 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029061"></a>

## SSlateBrushPreview::OnBrushResourceChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 893 · function

```
void SSlateBrushPreview::OnBrushResourceChanged()
```

AST · строки 893–898

```
895 Вызывает CachePropertyValues()
896 Вызывает UpdatePreviewImageSize()
897 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029062"></a>

## SSlateBrushPreview::OnImageSizeChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 903 · function

```
void SSlateBrushPreview::OnImageSizeChanged()
```

AST · строки 903–907

```
905 Вызывает CachePropertyValues()
906 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029063"></a>

## SSlateBrushPreview::OnMarginChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 912 · function

```
void SSlateBrushPreview::OnMarginChanged()
```

AST · строки 912–916

```
914 Вызывает CachePropertyValues()
915 Вызывает UpdateMarginLinePositions()
```

<a id="sym-1029064"></a>

## SSlateBrushPreview::GetPreviewWidth

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 921 · function

```
FOptionalSize SSlateBrushPreview::GetPreviewWidth() const
```

AST · строки 921–924

```
923 Возвращает PreviewImageSize.X + ImagePadding * 2.0f
```

<a id="sym-1029065"></a>

## SSlateBrushPreview::GetPreviewHeight

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 929 · function

```
FOptionalSize SSlateBrushPreview::GetPreviewHeight() const
```

AST · строки 929–932

```
931 Возвращает PreviewImageSize.Y + ImagePadding * 2.0f
```

<a id="sym-1029066"></a>

## SSlateBrushPreview::GetMarginLineVisibility

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 937 · function

```
EVisibility SSlateBrushPreview::GetMarginLineVisibility() const
```

AST · строки 937–940

```
939 Возвращает (CachedDrawAsType == ESlateBrushDrawType::Box || CachedDrawAsType == ESlateBrushDrawType::Border) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1029067"></a>

## SSlateBrushPreview::GetLeftMarginLinePosition

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 945 · function

```
FVector2D SSlateBrushPreview::GetLeftMarginLinePosition() const
```

Возвращает результат FVector2D с аргументами MarginLinePositions[ MarginLine_Left ]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–948

```
947 Возвращает FVector2D(MarginLinePositions[ MarginLine_Left ])
```

<a id="sym-1029068"></a>

## SSlateBrushPreview::GetRightMarginLinePosition

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 953 · function

```
FVector2D SSlateBrushPreview::GetRightMarginLinePosition() const
```

Возвращает результат FVector2D с аргументами MarginLinePositions[ MarginLine_Right ]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–956

```
955 Возвращает FVector2D(MarginLinePositions[ MarginLine_Right ])
```

<a id="sym-1029069"></a>

## SSlateBrushPreview::GetTopMarginLinePosition

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 961 · function

```
FVector2D SSlateBrushPreview::GetTopMarginLinePosition() const
```

Возвращает результат FVector2D с аргументами MarginLinePositions[ MarginLine_Top ]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает FVector2D(MarginLinePositions[ MarginLine_Top ])
```

<a id="sym-1029070"></a>

## SSlateBrushPreview::GetBottomMarginLinePosition

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 969 · function

```
FVector2D SSlateBrushPreview::GetBottomMarginLinePosition() const
```

Возвращает результат FVector2D с аргументами MarginLinePositions[ MarginLine_Bottom ]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает FVector2D(MarginLinePositions[ MarginLine_Bottom ])
```

<a id="sym-1029071"></a>

## SSlateBrushStaticPreview::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1037 · function

```
SSlateBrushStaticPreview::SLATE_BEGIN_ARGS(SSlateBrushStaticPreview)
```

AST · строки 1037–1037

```
1037 Пустое тело функции.
```

<a id="sym-1029072"></a>

## SSlateBrushStaticPreview::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1039 · function

```
SSlateBrushStaticPreview::SLATE_END_ARGS()
```

Границы Ctags · строки 1039–1076

```
1043 Записывает в ResourceObjectProperty значение InResourceObjectProperty
1045 Вызывает UpdateBrush()
1047 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBorder) .Visibility(this, &SSlateBrushStaticPreview::GetPreviewVisibilityBorder) .BorderImage(this, &SSlateBrushStaticPreview::GetPropertyBrush) [ SNew(SSpacer) .Size(FVector2f(1.f, 1.f)) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(this, &SSlateBrushStaticPreview::GetScaledImageBrushWidth) .HeightOverride(TargetHeight) [ SNew(SImage) .Visibility(this, &SSlateBrushStaticPreview::GetPreviewVisibilityImage) .Image(this, &SSlateBrushStaticPreview::GetPropertyBrush) ] ] ]
```

<a id="sym-1029073"></a>

## SSlateBrushStaticPreview::Tick

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1078 · function

```
void SSlateBrushStaticPreview::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateBrush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1078–1081

```
1080 Вызывает UpdateBrush()
```

<a id="sym-1029074"></a>

## SSlateBrushStaticPreview::GetPropertyBrush

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1085 · function

```
const FSlateBrush * SSlateBrushStaticPreview::GetPropertyBrush() const
```

Применяет унарный оператор & к TemporaryBrush и возвращает результат.

AST · строки 1085–1088

```
1087 Возвращает &TemporaryBrush
```

<a id="sym-1029075"></a>

## SSlateBrushStaticPreview::GetScaledImageBrushWidth

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1090 · function

```
FOptionalSize SSlateBrushStaticPreview::GetScaledImageBrushWidth() const
```

AST · строки 1090–1103

```
1092 Если (TemporaryBrush.DrawAs == ESlateBrushDrawType::Image)
1094   Объявляет — const FVector2f& Size = TemporaryBrush.ImageSize;
1095   Если (Size.X > 0 && Size.Y > 0)
1097     Возвращает Size.X * TargetHeight / Size.Y
1102 Возвращает TargetHeight
```

<a id="sym-1029076"></a>

## SSlateBrushStaticPreview::GetPreviewVisibilityBorder

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1105 · function

```
EVisibility SSlateBrushStaticPreview::GetPreviewVisibilityBorder() const
```

AST · строки 1105–1108

```
1107 Возвращает TemporaryBrush.DrawAs == ESlateBrushDrawType::Image ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1029077"></a>

## SSlateBrushStaticPreview::GetPreviewVisibilityImage

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1110 · function

```
EVisibility SSlateBrushStaticPreview::GetPreviewVisibilityImage() const
```

AST · строки 1110–1113

```
1112 Возвращает TemporaryBrush.DrawAs == ESlateBrushDrawType::Image ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029078"></a>

## SSlateBrushStaticPreview::UpdateBrush

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1115 · function

```
void SSlateBrushStaticPreview::UpdateBrush()
```

AST · строки 1115–1133

```
1117 Если (ResourceObjectProperty.IsValid() && ResourceObjectProperty->GetProperty())
1119   Объявляет — TArray<void*> RawData;
1120   Вызывает ResourceObjectProperty->AccessRawData(RawData)
1124   Если (RawData.Num() > 0)
1126     Объявляет — FSlateBrush* SlateBrush = static_cast<FSlateBrush*>(RawData[0]);
1127     Если (SlateBrush)
1129       Записывает в TemporaryBrush значение *SlateBrush
```

<a id="sym-1029079"></a>

## SBrushResourceError::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1153 · function

```
SBrushResourceError::SLATE_BEGIN_ARGS(SBrushResourceError)
```

AST · строки 1153–1153

```
1153 Пустое тело функции.
```

<a id="sym-1029080"></a>

## SBrushResourceError::SLATE_DEFAULT_SLOT

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1154 · function

```
SBrushResourceError::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 1154–1169

```
1159 Вызывает SBorder::Construct( SBorder::FArguments() .BorderBackgroundColor( FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor") ) .BorderImage( FCoreStyle::Get().GetBrush("ErrorReporting.Box") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( FMargin(3,0) ) [ InArgs._Content.Widget ] )
```

<a id="sym-1029081"></a>

## SBrushResourceObjectBox::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1177 · function

```
SBrushResourceObjectBox::SLATE_BEGIN_ARGS(SBrushResourceObjectBox)
```

AST · строки 1177–1177

```
1177 Пустое тело функции.
```

<a id="sym-1029082"></a>

## SBrushResourceObjectBox::Construct

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1190 · function

```
void SBrushResourceObjectBox::Construct(const FArguments & InArgs,IStructCustomizationUtils * StructCustomizationUtils,FPropertyParams InParams)
```

AST · строки 1190–1244

```
1194 Записывает в ResourceObjectProperty значение InParams.ResourceObjectProperty
1195 Записывает в ResourceNameProperty значение InParams.ResourceNameProperty
1196 Записывает в ImageSizeProperty значение InParams.ImageSizeProperty
1197 Записывает в ImageTypeProperty значение InParams.ImageTypeProperty
1198 Записывает в DrawAsProperty значение InParams.DrawAsProperty
1200 Объявляет — FSimpleDelegate OnBrushResourceChangedDelegate = FSimpleDelegate::CreateSP(this, &SBrushResourceObjectBox::OnBrushResourceChanged);
1201 Вызывает ResourceObjectProperty->SetOnPropertyValueChanged(OnBrushResourceChangedDelegate)
1203 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(InParams.ResourceObjectProperty) .ThumbnailPool(StructCustomizationUtils->GetThumbnailPool()) ] + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 3.0f ) [ SAssignNew(ResourceError, SBrushResourceError ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .HAlign( HAlign_Left ) [ SNew( STextBlock ) .Text( NSLOCTEXT("FSlateBrushStructCustomization", "ResourceErrorText", "This material does not use the UI material domain" ) ) ] + SVerticalBox::Slot() .HAlign( HAlign_Left ) [ SAssignNew(ChangeDomainLink, SHyperlink ) .Text( NSLOCTEXT("FSlateBrushStructCustomization", "ChangeMaterialDomain_ErrorMessage", "Change the Material Domain?" ) ) .OnNavigate( this, &SBrushResourceObjectBox::OnErrorLinkClicked ) ] + SVerticalBox::Slot() .HAlign( HAlign_Left ) [ SAssignNew(IsEngineMaterialError, STextBlock) .Text( NSLOCTEXT("FSlateBrushStructCustomization", "IsEngineMaterialErrorText", "Assign a parent UI Material" ) ) ] ] ] ]
1243 Вызывает UpdateResourceError()
```

<a id="sym-1029083"></a>

## SBrushResourceObjectBox::Tick

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1246 · function

```
void SBrushResourceObjectBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateResourceError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1249

```
1248 Вызывает UpdateResourceError()
```

<a id="sym-1029084"></a>

## SBrushResourceObjectBox::OnBrushResourceChanged

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1252 · function

```
void SBrushResourceObjectBox::OnBrushResourceChanged()
```

AST · строки 1252–1325

```
1254 Объявляет — UObject* ResourceObject;
1255 Объявляет — FPropertyAccess::Result Result = ResourceObjectProperty->GetValue(ResourceObject);
1256 Если ( Result == FPropertyAccess::Success )
1258   Объявляет — TSharedPtr<IPropertyHandle> BrushHandle = ResourceObjectProperty->GetParentHandle();
1260   Объявляет — TArray<void*> RawBrushData;
1261   Вызывает BrushHandle->AccessRawData(RawBrushData)
1262   Цикл — for (int32 BrushIndex = 0; BrushIndex < RawBrushData.Num(); BrushIndex++)
1264     Объявляет — FSlateBrush* TemporaryBrush = static_cast<FSlateBrush*>(RawBrushData[BrushIndex]);
1265     Если (TemporaryBrush)
1267       Вызывает TemporaryBrush->InvalidateResourceHandle()
1271   Операция — using ImageSizeType = decltype(FSlateBrush::ImageSize);
1272   Объявляет — ImageSizeType CachedTextureSize = {};
1274   Объявляет — TArray<void*> RawData;
1275   Вызывает ImageSizeProperty->AccessRawData(RawData)
1276   Если ( RawData.Num() > 0 && RawData[0] != NULL )
1278     Записывает в CachedTextureSize значение *static_cast<ImageSizeType*>( RawData[0] )
1281   Объявляет — UTexture2D* BrushTexture = Cast<UTexture2D>(ResourceObject);
1282   Если ( BrushTexture )
1284     Если ( BrushTexture->IsDefaultTexture() )
1286       Объявляет — UTexture* const BaseTexture = BrushTexture;
1288       Вызывает FTextureCompilingManager::Get().FinishCompilation( MakeArrayView(&BaseTexture, 1) )
1290     Записывает в CachedTextureSize значение ImageSizeType(static_cast<float>(BrushTexture->GetSizeX()), static_cast<float>(BrushTexture->GetSizeY()))
1292   Иначе
1292     Если ( ISlateTextureAtlasInterface* AtlasedTextureObject = Cast<ISlateTextureAtlasInterface>(ResourceObject) )
1294       Записывает в CachedTextureSize значение AtlasedTextureObject->GetSlateAtlasData().GetSourceDimensions()
1300   Вызывает ImageSizeProperty->SetValue(CachedTextureSize)
1304   Если (ResourceObject)
1306     Объявляет — TArray<FString> OutPerObjectValues;
1307     Вызывает DrawAsProperty->GetPerObjectValues(OutPerObjectValues)
1309     Объявляет — TArray<FString> NewPerObjectValues;
1310     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < OutPerObjectValues.Num(); ObjectIndex++)
1312       Объявляет — FString& ExistingValue = OutPerObjectValues[ObjectIndex];
1313       Вызывает NewPerObjectValues.Add(ExistingValue == TEXT("NoDrawType") ? TEXT("Image") : ExistingValue)
1316     Вызывает DrawAsProperty->SetPerObjectValues(NewPerObjectValues)
1318     Вызывает ResourceNameProperty->SetValue(NAME_None)
1320     Операция — static_assert(sizeof(decltype(FSlateBrush::ImageType)) == sizeof(uint8));
1321     Объявляет — uint8 Value = ESlateBrushImageType::FullColor;
1322     Вызывает ImageTypeProperty->SetValue(Value)
```

<a id="sym-1029085"></a>

## SBrushResourceObjectBox::OnErrorLinkClicked

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1327 · function

```
void SBrushResourceObjectBox::OnErrorLinkClicked()
```

AST · строки 1327–1350

```
1329 Объявляет — UObject* Resource = nullptr;
1331 Если ( ResourceObjectProperty->GetValue(Resource) == FPropertyAccess::Success && Resource && Resource->IsA<UMaterialInterface>() )
1333   Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>( Resource );
1334   Объявляет — UMaterial* BaseMaterial = MaterialInterface->GetBaseMaterial();
1335   Если ( BaseMaterial && !BaseMaterial->IsUIMaterial() )
1337     Объявляет — FProperty* MaterialDomainProp = FindFProperty<FProperty>(UMaterial::StaticClass(), GET_MEMBER_NAME_CHECKED(UMaterial,MaterialDomain) );
1339     Объявляет — FScopedTransaction Transaction( FText::Format( NSLOCTEXT("FSlateBrushStructCustomization", "ChangeMaterialDomainTransaction", "Changed {0} to use the UI material domain"), FText::FromString( BaseMaterial->GetName() ) ) );
1340     Объявляет — FMaterialUpdateContext MaterialUpdateContext;
1341     Вызывает MaterialUpdateContext.AddMaterial(BaseMaterial)
1342     Вызывает BaseMaterial->PreEditChange( MaterialDomainProp )
1344     Записывает в BaseMaterial->MaterialDomain значение MD_UI
1346     Объявляет — FPropertyChangedEvent ChangeEvent( MaterialDomainProp );
1347     Вызывает BaseMaterial->PostEditChangeProperty( ChangeEvent )
```

<a id="sym-1029086"></a>

## SBrushResourceObjectBox::UpdateResourceError

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1352 · function

```
void SBrushResourceObjectBox::UpdateResourceError()
```

AST · строки 1352–1387

```
1354 Объявляет — UObject* Resource = nullptr;
1356 Если ( ResourceObjectProperty->GetValue(Resource) == FPropertyAccess::Success && Resource && Resource->IsA<UMaterialInterface>() )
1358   Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>( Resource );
1359   Объявляет — UMaterial* BaseMaterial = MaterialInterface->GetBaseMaterial();
1360   Если ( BaseMaterial && !BaseMaterial->IsUIMaterial() )
1362     Вызывает ResourceError->SetVisibility( EVisibility::Visible )
1367     Если (BaseMaterial->bUsedAsSpecialEngineMaterial)
1369       Вызывает ChangeDomainLink->SetVisibility( EVisibility::Collapsed )
1370       Вызывает IsEngineMaterialError->SetVisibility( EVisibility::Visible )
1372     Иначе
1374       Вызывает ChangeDomainLink->SetVisibility( EVisibility::Visible )
1375       Вызывает IsEngineMaterialError->SetVisibility( EVisibility::Collapsed )
1378   Иначе
1380     Вызывает ResourceError->SetVisibility( EVisibility::Collapsed )
1383 Иначе
1383   Если ( ResourceError->GetVisibility() != EVisibility::Collapsed )
1385     Вызывает ResourceError->SetVisibility( EVisibility::Collapsed )
```

<a id="sym-1029087"></a>

## FSlateBrushStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1403 · function

```
TSharedRef<IPropertyTypeCustomization> FSlateBrushStructCustomization::MakeInstance(bool bIncludePreview)
```

AST · строки 1403–1406

```
1405 Возвращает MakeShareable( new FSlateBrushStructCustomization(bIncludePreview) )
```

<a id="sym-1029088"></a>

## FSlateBrushStructCustomization::FSlateBrushStructCustomization

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1408 · function

```
FSlateBrushStructCustomization::FSlateBrushStructCustomization(bool bInIncludePreview)
```

AST · строки 1408–1411

```
1409 Инициализирует — : bIncludePreview(bInIncludePreview)
1410 Пустое тело функции.
```

<a id="sym-1029089"></a>

## FSlateBrushStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1413 · function

```
void FSlateBrushStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1413–1429

```
1415 Объявляет — bool ShowOnlyInnerProperties = StructPropertyHandle->GetProperty()->HasMetaData(TEXT("ShowOnlyInnerProperties"));
1417 Если ( !ShowOnlyInnerProperties )
1419   Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SSlateBrushStaticPreview, StructPropertyHandle) ]
```

<a id="sym-1029090"></a>

## FSlateBrushStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1431 · function

```
void FSlateBrushStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1431–1528

```
1434 Записывает в ImageSizeProperty значение StructPropertyHandle->GetChildHandle( TEXT("ImageSize") )
1435 Записывает в DrawAsProperty значение StructPropertyHandle->GetChildHandle( TEXT("DrawAs") )
1436 Объявляет — TSharedPtr<IPropertyHandle> TilingProperty = StructPropertyHandle->GetChildHandle( TEXT("Tiling") );
1437 Объявляет — TSharedPtr<IPropertyHandle> MarginProperty = StructPropertyHandle->GetChildHandle( TEXT("Margin") );
1438 Объявляет — TSharedPtr<IPropertyHandle> TintProperty = StructPropertyHandle->GetChildHandle( TEXT("TintColor") );
1439 Объявляет — TSharedPtr<IPropertyHandle> OutlineSettingsProperty = StructPropertyHandle->GetChildHandle(TEXT("OutlineSettings"));
1440 Записывает в ResourceObjectProperty значение StructPropertyHandle->GetChildHandle( TEXT("ResourceObject") )
1441 Записывает в ResourceNameProperty значение StructPropertyHandle->GetChildHandle(TEXT("ResourceName"))
1442 Записывает в ImageTypeProperty значение StructPropertyHandle->GetChildHandle(TEXT("ImageType"))
1444 Объявляет — FDetailWidgetRow& ResourceObjectRow = StructBuilder.AddProperty(ResourceObjectProperty.ToSharedRef()).CustomWidget();
1446 Объявляет — SBrushResourceObjectBox::FPropertyParams Params;
1447 Записывает в Params.ResourceObjectProperty значение ResourceObjectProperty
1448 Записывает в Params.ResourceNameProperty значение ResourceNameProperty
1449 Записывает в Params.ImageSizeProperty значение ImageSizeProperty
1450 Записывает в Params.ImageTypeProperty значение ImageTypeProperty
1451 Записывает в Params.DrawAsProperty значение DrawAsProperty
1453 Операция — ResourceObjectRow .NameContent() [ ResourceObjectProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SBrushResourceObjectBox, &StructCustomizationUtils, Params) ]
1466 Объявляет — const bool bOverrideDefaultOnVectorChildren = true;
1467 Вызывает StructBuilder.AddProperty( ImageSizeProperty.ToSharedRef() ) .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FSlateBrushStructCustomization::IsImageSizeResetToDefaultVisible), FResetToDefaultHandler::CreateSP(this, &FSlateBrushStructCustomization::OnImageSizeResetToDefault), bOverrideDefaultOnVectorChildren))
1473 Вызывает StructBuilder.AddProperty( TintProperty.ToSharedRef() )
1474 Вызывает StructBuilder.AddProperty( DrawAsProperty.ToSharedRef() )
1475 Вызывает StructBuilder.AddProperty( OutlineSettingsProperty.ToSharedRef() ) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP( this, &FSlateBrushStructCustomization::GetOutlineSettingsPropertyVisibility ) ) )
1477 Вызывает StructBuilder.AddProperty( TilingProperty.ToSharedRef() ) .Visibility( TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateSP( this, &FSlateBrushStructCustomization::GetTilingPropertyVisibility ) ) )
1479 Вызывает StructBuilder.AddProperty( MarginProperty.ToSharedRef() ) .Visibility( TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateSP( this, &FSlateBrushStructCustomization::GetMarginPropertyVisibility ) ) )
1483 Если ( bIncludePreview )
1486   Объявляет — TArray<void*> RawData;
1487   Вызывает StructPropertyHandle->AccessRawData(RawData)
1490   Если ( RawData.Num() == 1 )
1492     Объявляет — FSlateBrush* Brush = static_cast<FSlateBrush*>( RawData[0] );
1494     Объявляет — TSharedRef<SSlateBrushPreview> Preview = SNew(SSlateBrushPreview) .DrawAsProperty(DrawAsProperty) .TilingProperty(TilingProperty) .ImageSizeProperty(ImageSizeProperty) .MarginProperty(MarginProperty) .ResourceObjectProperty(ResourceObjectProperty) .ImageTypeProperty(ImageTypeProperty) .SlateBrush(Brush);
1503     Объявляет — IDetailGroup& PreviewGroup = StructBuilder.AddGroup(TEXT("Preview"), FText::GetEmpty());
1505     Операция — PreviewGroup .HeaderRow() .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(NSLOCTEXT("UnrealEd", "Preview", "Preview")) ] .ValueContent() .MinDesiredWidth(1) .MaxDesiredWidth(4096) [ Preview->GenerateAlignmentComboBoxes() ]
1518     Операция — PreviewGroup .AddWidgetRow() .ValueContent() .MinDesiredWidth(1) .MaxDesiredWidth(4096) [ Preview ]
```

<a id="sym-1029091"></a>

## FSlateBrushStructCustomization::GetOutlineSettingsPropertyVisibility

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1530 · function

```
EVisibility FSlateBrushStructCustomization::GetOutlineSettingsPropertyVisibility() const
```

AST · строки 1530–1536

```
1532 Объявляет — uint8 DrawAsType;
1533 Объявляет — FPropertyAccess::Result Result = DrawAsProperty->GetValue(DrawAsType);
1535 Возвращает (Result == FPropertyAccess::MultipleValues || DrawAsType == ESlateBrushDrawType::RoundedBox) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029092"></a>

## FSlateBrushStructCustomization::GetTilingPropertyVisibility

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1538 · function

```
EVisibility FSlateBrushStructCustomization::GetTilingPropertyVisibility() const
```

AST · строки 1538–1544

```
1540 Объявляет — uint8 DrawAsType;
1541 Объявляет — FPropertyAccess::Result Result = DrawAsProperty->GetValue( DrawAsType );
1543 Возвращает (Result == FPropertyAccess::MultipleValues || DrawAsType == ESlateBrushDrawType::Image) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029093"></a>

## FSlateBrushStructCustomization::GetMarginPropertyVisibility

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1546 · function

```
EVisibility FSlateBrushStructCustomization::GetMarginPropertyVisibility() const
```

AST · строки 1546–1552

```
1548 Объявляет — uint8 DrawAsType;
1549 Объявляет — FPropertyAccess::Result Result = DrawAsProperty->GetValue( DrawAsType );
1551 Возвращает (Result == FPropertyAccess::MultipleValues || DrawAsType == ESlateBrushDrawType::Box || DrawAsType == ESlateBrushDrawType::Border) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029094"></a>

## FSlateBrushStructCustomization::IsImageSizeResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1554 · function

```
bool FSlateBrushStructCustomization::IsImageSizeResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 1554–1591

```
1556 Объявляет — UObject* ResourceObject;
1557 Если (FPropertyAccess::Success == ResourceObjectProperty->GetValue(ResourceObject) && ResourceObject)
1560   Объявляет — const FVector2f SizeDefault = GetDefaultImageSize();
1562   Объявляет — FVector2f Size;
1564   Объявляет — FVector2D SizeAsDouble;
1565   Вызывает ImageSizeProperty->GetValue(SizeAsDouble)
1566   Записывает в Size значение UE::Slate::CastToVector2f(SizeAsDouble)
1569   Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetProperty())
1572     Возвращает SizeDefault != Size
1574   Иначе
1574     Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetChildHandle(0)->GetProperty())
1577       Возвращает SizeDefault.X != Size.X
1579     Иначе
1579       Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetChildHandle(1)->GetProperty())
1582         Возвращает SizeDefault.Y != Size.Y
1585   Вызывает ensureMsgf(false, TEXT("Property handle mismatch in brush size FVector2D struct"))
1586   Возвращает false
1590 Возвращает PropertyHandle->DiffersFromDefault()
```

<a id="sym-1029095"></a>

## FSlateBrushStructCustomization::OnImageSizeResetToDefault

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1593 · function

```
void FSlateBrushStructCustomization::OnImageSizeResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 1593–1626

```
1595 Объявляет — UObject* ResourceObject;
1596 Если (FPropertyAccess::Success == ResourceObjectProperty->GetValue(ResourceObject) && ResourceObject)
1599   Объявляет — const FVector2f SizeDefault = GetDefaultImageSize();
1601   Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetProperty())
1604     Вызывает PropertyHandle->SetValue(FVector2D(SizeDefault))
1606   Иначе
1606     Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetChildHandle(0)->GetProperty())
1609       Вызывает PropertyHandle->SetValue(SizeDefault.X)
1611     Иначе
1611       Если (PropertyHandle->GetProperty() == ImageSizeProperty->GetChildHandle(1)->GetProperty())
1614         Вызывает PropertyHandle->SetValue(SizeDefault.Y)
1616       Иначе
1618         Вызывает ensureMsgf(false, TEXT("Property handle mismatch in brush size FVector2D struct"))
1621 Иначе
1624   Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1029096"></a>

## FSlateBrushStructCustomization::GetDefaultImageSize

Source/Editor/DetailCustomizations/Private/SlateBrushCustomization.cpp, строка 1628 · function

```
FVector2f FSlateBrushStructCustomization::GetDefaultImageSize() const
```

AST · строки 1628–1652

```
1631 Объявляет — UObject* ResourceObject;
1632 Если (FPropertyAccess::Success == ResourceObjectProperty->GetValue(ResourceObject))
1634   Если ( UTexture2D* Texture = Cast<UTexture2D>(ResourceObject) )
1636     Если ( Texture->IsDefaultTexture() )
1639       Объявляет — UTexture* const BaseTexture = Texture;
1640       Вызывает FTextureCompilingManager::Get().FinishCompilation(MakeArrayView(&BaseTexture, 1))
1642     Возвращает FVector2f(static_cast<float>(Texture->GetSizeX()), static_cast<float>(Texture->GetSizeY()))
1644   Иначе
1644     Если ( ISlateTextureAtlasInterface* AtlasedTextureObject = Cast<ISlateTextureAtlasInterface>(ResourceObject) )
1646       Возвращает UE::Slate::CastToVector2f(AtlasedTextureObject->GetSlateAtlasData().GetSourceDimensions())
1651 Возвращает FVector2f(SlateBrushDefs::DefaultImageSize, SlateBrushDefs::DefaultImageSize)
```

<a id="sym-1029097"></a>

## FSlateColorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 28 · function

```
TSharedRef<IPropertyTypeCustomization> FSlateColorCustomization::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShareable( new FSlateColorCustomization() )
```

<a id="sym-1029098"></a>

## FSlateColorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 33 · function

```
void FSlateColorCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 33–53

```
35 Объявляет — static const FName ColorUseRuleKey(TEXT("ColorUseRule"));
36 Объявляет — static const FName SpecifiedColorKey(TEXT("SpecifiedColor"));
38 Записывает в StructPropertyHandle значение InStructPropertyHandle
40 Записывает в ColorRuleHandle значение InStructPropertyHandle->GetChildHandle(ColorUseRuleKey)
41 Записывает в SpecifiedColorHandle значение InStructPropertyHandle->GetChildHandle(SpecifiedColorKey)
43 Вызывает check(ColorRuleHandle.IsValid())
44 Вызывает check(SpecifiedColorHandle.IsValid())
46 Вызывает ColorRuleHandle->MarkHiddenByCustomization()
47 Вызывает SpecifiedColorHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(SharedThis(this), &FSlateColorCustomization::OnValueChanged))
49 Вызывает FColorStructCustomization::CustomizeHeader(SpecifiedColorHandle.ToSharedRef(), InHeaderRow, StructCustomizationUtils)
52 Записывает в sRGBOverride значение true
```

<a id="sym-1029099"></a>

## FSlateColorCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 55 · function

```
void FSlateColorCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 55–94

```
59 Операция — Row .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(StructPropertyHandle->GetPropertyDisplayName()) .ToolTipText(StructPropertyHandle->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ CreateColorWidget(StructPropertyHandle) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FSlateColorCustomization::GetForegroundCheckState) .OnCheckStateChanged(this, &FSlateColorCustomization::HandleForegroundChanged) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(NSLOCTEXT("SlateColorCustomization", "Inherit", "Inherit")) .ToolTipText(NSLOCTEXT("SlateColorCustomization", "InheritToolTip", "Uses the foreground color inherited down the widget hierarchy")) ] ] ]
```

<a id="sym-1029100"></a>

## FSlateColorCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 96 · function

```
void FSlateColorCustomization::OnValueChanged()
```

AST · строки 96–99

```
98 Вызывает ColorRuleHandle->SetValueFromFormattedString(TEXT("UseColor_Specified"))
```

<a id="sym-1029101"></a>

## FSlateColorCustomization::GetForegroundCheckState

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 101 · function

```
ECheckBoxState FSlateColorCustomization::GetForegroundCheckState() const
```

AST · строки 101–112

```
103 Объявляет — FString ColorRuleValue;
104 Вызывает ColorRuleHandle->GetValueAsFormattedString(ColorRuleValue)
106 Если ( ColorRuleValue == TEXT("UseColor_Foreground") )
108   Возвращает ECheckBoxState::Checked
111 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1029102"></a>

## FSlateColorCustomization::HandleForegroundChanged

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.cpp, строка 114 · function

```
void FSlateColorCustomization::HandleForegroundChanged(ECheckBoxState CheckedState)
```

AST · строки 114–124

```
116 Если ( CheckedState == ECheckBoxState::Checked )
118   Вызывает ColorRuleHandle->SetValueFromFormattedString(TEXT("UseColor_Foreground"))
120 Иначе
122   Вызывает ColorRuleHandle->SetValueFromFormattedString(TEXT("UseColor_Specified"))
```

<a id="sym-1029103"></a>

## FSlateColorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSlateColorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029097)

<a id="sym-1029104"></a>

## FSlateColorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 25 · prototype

```
void FSlateColorCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029098)

<a id="sym-1029105"></a>

## FSlateColorCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 26 · prototype

```
void FSlateColorCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029099)

<a id="sym-1029106"></a>

## FSlateColorCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 31 · prototype

```
void FSlateColorCustomization::OnValueChanged()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029100)

Комментарий исходника

```
Called when the value is changed in the property editor.
```

<a id="sym-1029107"></a>

## FSlateColorCustomization::GetForegroundCheckState

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 33 · prototype

```
ECheckBoxState FSlateColorCustomization::GetForegroundCheckState() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029101)

<a id="sym-1029108"></a>

## FSlateColorCustomization::HandleForegroundChanged

Source/Editor/DetailCustomizations/Private/SlateColorCustomization.h, строка 35 · prototype

```
void FSlateColorCustomization::HandleForegroundChanged(ECheckBoxState CheckedState)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029102)

<a id="sym-1029109"></a>

## FSlateFontInfoStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 41 · function

```
TSharedRef<IPropertyTypeCustomization> FSlateFontInfoStructCustomization::MakeInstance()
```

AST · строки 41–44

```
43 Возвращает MakeShareable(new FSlateFontInfoStructCustomization())
```

<a id="sym-1029110"></a>

## FSlateFontInfoStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 46 · function

```
void FSlateFontInfoStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 46–74

```
48 Записывает в StructPropertyHandle значение InStructPropertyHandle
50 Объявляет — static const FName FontObjectPropertyName = GET_MEMBER_NAME_CHECKED(FSlateFontInfo, FontObject);
51 Объявляет — static const FName TypefaceFontNamePropertyName = GET_MEMBER_NAME_CHECKED(FSlateFontInfo, TypefaceFontName);
52 Объявляет — static const FName SizePropertyName = GET_MEMBER_NAME_CHECKED(FSlateFontInfo, Size);
54 Записывает в FontObjectProperty значение StructPropertyHandle->GetChildHandle(FontObjectPropertyName)
55 Вызывает check(FontObjectProperty.IsValid())
57 Записывает в TypefaceFontNameProperty значение StructPropertyHandle->GetChildHandle(TypefaceFontNamePropertyName)
58 Вызывает check(TypefaceFontNameProperty.IsValid())
60 Записывает в FontSizeProperty значение StructPropertyHandle->GetChildHandle(SizePropertyName)
61 Вызывает check(FontSizeProperty.IsValid())
63 Операция — InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(0) .MaxDesiredWidth(0) [ InStructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1029111"></a>

## FSlateFontInfoStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 76 · function

```
void FSlateFontInfoStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 76–149

```
78 Объявляет — IDetailPropertyRow& FontObjectRow = InStructBuilder.AddProperty(FontObjectProperty.ToSharedRef());
80 Операция — FontObjectRow.CustomWidget() .NameContent() [ FontObjectProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) .MaxDesiredWidth(300.f) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(FontObjectProperty) .AllowedClass(UFont::StaticClass()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FSlateFontInfoStructCustomization::OnFilterFontAsset)) .OnObjectChanged(this, &FSlateFontInfoStructCustomization::OnFontChanged) .DisplayUseSelected(true) .DisplayBrowse(true) ]
98 Объявляет — IDetailPropertyRow& TypefaceRow = InStructBuilder.AddProperty(TypefaceFontNameProperty.ToSharedRef());
100 Операция — TypefaceRow.CustomWidget() .NameContent() [ TypefaceFontNameProperty->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(FontEntryCombo, SComboBox<TSharedPtr<FName>>) .OptionsSource(&FontEntryComboData) .IsEnabled(this, &FSlateFontInfoStructCustomization::IsFontEntryComboEnabled) .OnComboBoxOpening(this, &FSlateFontInfoStructCustomization::OnFontEntryComboOpening) .OnSelectionChanged(this, &FSlateFontInfoStructCustomization::OnFontEntrySelectionChanged) .OnGenerateWidget(this, &FSlateFontInfoStructCustomization::MakeFontEntryWidget) [ SNew(STextBlock) .Text(this, &FSlateFontInfoStructCustomization::GetFontEntryComboText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
120 Вызывает AddFontSizeProperty(InStructBuilder)
122 Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, LetterSpacing)).ToSharedRef())
124 Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, SkewAmount)).ToSharedRef())
126 Объявляет — const TSharedRef<IPropertyHandle> MonospacingHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, bForceMonospaced)).ToSharedRef();
127 Вызывает InStructBuilder.AddProperty(MonospacingHandle)
129 Объявляет — const TSharedRef<IPropertyHandle> MonospacingWidthHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, MonospacedWidth)).ToSharedRef();
130 Вызывает InStructBuilder.AddProperty(MonospacingWidthHandle)
133 Вызывает MonospacingHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, MonospacingWidthHandle]() { if (!MonospacingWidthHandle->DiffersFromDefault()) { float FontSizeValue; FontSizeProperty->GetValue(FontSizeValue); MonospacingWidthHandle->SetValue(static_cast<int32>(FontSizeValue)); } }))
144 Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, FontMaterial)).ToSharedRef())
146 Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, bMaterialIsStencil)).ToSharedRef())
148 Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateFontInfo, OutlineSettings)).ToSharedRef())
```

<a id="sym-1029112"></a>

## FSlateFontInfoStructCustomization::CustomizeChildren::__anon7623e7390102

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 134 · function

```
FSlateFontInfoStructCustomization::CustomizeChildren::__anon7623e7390102()
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — [this, MonospacingWidthHandle]
135 Если (!MonospacingWidthHandle->DiffersFromDefault())
137   Объявляет — float FontSizeValue;
138   Вызывает FontSizeProperty->GetValue(FontSizeValue)
140   Вызывает MonospacingWidthHandle->SetValue(static_cast<int32>(FontSizeValue))
```

<a id="sym-1029113"></a>

## FSlateFontInfoStructCustomization::AddFontSizeProperty

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 151 · function

```
void FSlateFontInfoStructCustomization::AddFontSizeProperty(IDetailChildrenBuilder & InStructBuilder)
```

AST · строки 151–204

```
153 Объявляет — TSharedRef<IPropertyHandle> FontSizePropertyRef = FontSizeProperty.ToSharedRef();
155 Объявляет — auto GetFloatMetaDataFromKey = [FontSizePropertyRef](const FName& Key) -> const TOptional<float> { const FString* InstanceValue = FontSizePropertyRef->GetInstanceMetaData(Key); const FString MetaDataValueString = (InstanceValue != nullptr) ? *InstanceValue : FontSizePropertyRef->GetMetaData(Key); if (MetaDataValueString.Len()) { float FloatValue; LexFromString(FloatValue, *MetaDataValueString); return FloatValue; } return TOptional<float>(); };
169 Объявляет — TOptional<float> MinValue = GetFloatMetaDataFromKey("ClampMin");
170 Объявляет — TOptional<float> MaxValue = GetFloatMetaDataFromKey("ClampMax");
172 Объявляет — IDetailPropertyRow& FontSizeRow = InStructBuilder.AddProperty(FontSizePropertyRef);
173 Операция — FontSizeRow.CustomWidget() .NameContent() [ FontSizePropertyRef->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Value(this, &FSlateFontInfoStructCustomization::OnFontSizeGetValue) .OnValueChanged(this, &FSlateFontInfoStructCustomization::OnFontSizeValueChanged) .OnValueCommitted(this, &FSlateFontInfoStructCustomization::OnFontSizeValueCommitted) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnBeginSliderMovement(this, &FSlateFontInfoStructCustomization::OnFontSizeBeginSliderMovement) .OnEndSliderMovement(this, &FSlateFontInfoStructCustomization::OnFontSizeEndSliderMovement) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .MinFractionalDigits(0) .MaxFractionalDigits(2) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .Delta(1.0f) .AllowWheel(true) .WheelStep(1.0f) .AllowSpin(FontSizePropertyRef->GetNumPerObjectValues() == 1) //Don't allow spin for multiple value select. Allowing it would result in the widget background not being displayed. .IsEnabled(this, &FSlateFontInfoStructCustomization::IsFontSizeEnabled) .ToolTip(IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &FSlateFontInfoStructCustomization::GetFontSizeTooltipText), nullptr, TEXT("Shared/Types/FSlateFontInfo"), TEXT("Size"))) ]
```

<a id="sym-1029114"></a>

## FSlateFontInfoStructCustomization::AddFontSizeProperty::__anon7623e7390202

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 156 · function

```
const TOptional<float> FSlateFontInfoStructCustomization::AddFontSizeProperty::__anon7623e7390202(const FName& Key)
```

Лямбда AST · строки 156–167

```
155 Захват лямбды — [FontSizePropertyRef]
157 Объявляет — const FString* InstanceValue = FontSizePropertyRef->GetInstanceMetaData(Key);
158 Объявляет — const FString MetaDataValueString = (InstanceValue != nullptr) ? *InstanceValue : FontSizePropertyRef->GetMetaData(Key);
159 Если (MetaDataValueString.Len())
161   Объявляет — float FloatValue;
162   Вызывает LexFromString(FloatValue, *MetaDataValueString)
163   Возвращает FloatValue
166 Возвращает TOptional<float>()
```

<a id="sym-1029115"></a>

## FSlateFontInfoStructCustomization::IsFontSizeEnabled

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 206 · function

```
bool FSlateFontInfoStructCustomization::IsFontSizeEnabled() const
```

AST · строки 206–209

```
208 Возвращает FontSizeProperty && !FontSizeProperty->IsEditConst()
```

<a id="sym-1029116"></a>

## FSlateFontInfoStructCustomization::GetFontSizeTooltipText

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 211 · function

```
FText FSlateFontInfoStructCustomization::GetFontSizeTooltipText() const
```

AST · строки 211–218

```
213 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
215 Объявляет — FFormatNamedArguments Args;
216 Вызывает Args.Add(TEXT("DPI"), UISettings->GetFontDPIDisplayString())
217 Возвращает FText::Format(LOCTEXT("FontSizeToolTip", "Size of the font in points.\nCurrent font resolution : {DPI}"), Args)
```

<a id="sym-1029117"></a>

## FSlateFontInfoStructCustomization::ConvertFontSizeFromNativeToDisplay

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 220 · function

```
float FSlateFontInfoStructCustomization::ConvertFontSizeFromNativeToDisplay(float NativeFontSize)
```

AST · строки 220–229

```
222 Объявляет — float DisplaySize = 0.0f;
223 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
224 Если (UISettings)
226   Записывает в DisplaySize значение UISettings->ConvertFontSizeFromNativeToDisplay(NativeFontSize)
228 Возвращает DisplaySize
```

<a id="sym-1029118"></a>

## FSlateFontInfoStructCustomization::ConvertFontSizeFromDisplayToNative

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 231 · function

```
float FSlateFontInfoStructCustomization::ConvertFontSizeFromDisplayToNative(float DisplayFontSize)
```

AST · строки 231–240

```
233 Объявляет — float NativeSize = 0.0f;
234 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
235 Если (UISettings)
237   Записывает в NativeSize значение UISettings->ConvertFontSizeFromDisplayToNative(DisplayFontSize)
239 Возвращает NativeSize
```

<a id="sym-1029119"></a>

## FSlateFontInfoStructCustomization::OnFontSizeGetValue

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 242 · function

```
TOptional<float> FSlateFontInfoStructCustomization::OnFontSizeGetValue() const
```

AST · строки 242–254

```
244 Объявляет — float value(0.0f);
245 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = FontSizeProperty.ToSharedRef();
247 Если (PropertyHandle->GetValue(value) == FPropertyAccess::Success)
249   Возвращает ConvertFontSizeFromNativeToDisplay(value)
253 Возвращает TOptional<float>()
```

<a id="sym-1029120"></a>

## FSlateFontInfoStructCustomization::OnFontSizeValueChanged

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 256 · function

```
void FSlateFontInfoStructCustomization::OnFontSizeValueChanged(float NewDisplayValue)
```

AST · строки 256–278

```
258 Если (!bIsUsingSlider)
259   Завершает вызов без значения
261 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = FontSizeProperty.ToSharedRef();
263 Объявляет — float OrgValue(0.0f);
264 Объявляет — const float NativeFontSize = ConvertFontSizeFromDisplayToNative(NewDisplayValue);
266 Если (PropertyHandle->GetValue(OrgValue) != FPropertyAccess::Fail)
269   Если (OrgValue == NativeFontSize)
271     Завершает вызов без значения
276 Объявляет — EPropertyValueSetFlags::Type Flags = (EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable);
277 Вызывает PropertyHandle->SetValue(NativeFontSize, Flags)
```

<a id="sym-1029121"></a>

## FSlateFontInfoStructCustomization::OnFontSizeValueCommitted

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 280 · function

```
void FSlateFontInfoStructCustomization::OnFontSizeValueCommitted(float NewDisplayValue,ETextCommit::Type CommitInfo)
```

AST · строки 280–292

```
282 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = FontSizeProperty.ToSharedRef();
283 Объявляет — const float NativeFontSize = ConvertFontSizeFromDisplayToNative(NewDisplayValue);
285 Объявляет — float OrgValue(0.0f);
286 Если (bIsUsingSlider || (PropertyHandle->GetValue(OrgValue) == FPropertyAccess::Fail || OrgValue != NativeFontSize))
289   Вызывает PropertyHandle->SetValue(NativeFontSize)
290   Записывает в LastSliderFontSizeCommittedValue значение NativeFontSize
```

<a id="sym-1029122"></a>

## FSlateFontInfoStructCustomization::OnFontSizeBeginSliderMovement

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 294 · function

```
void FSlateFontInfoStructCustomization::OnFontSizeBeginSliderMovement()
```

AST · строки 294–302

```
296 Записывает в bIsUsingSlider значение true
298 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = FontSizeProperty.ToSharedRef();
299 Вызывает PropertyHandle->GetValue(LastSliderFontSizeCommittedValue)
301 Вызывает GEditor->BeginTransaction(LOCTEXT("UpdateFontSizeTransaction", "Edit font size"))
```

<a id="sym-1029123"></a>

## FSlateFontInfoStructCustomization::OnFontSizeEndSliderMovement

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 304 · function

```
void FSlateFontInfoStructCustomization::OnFontSizeEndSliderMovement(float NewDisplayValue)
```

AST · строки 304–320

```
306 Объявляет — const float NativeFontSize = ConvertFontSizeFromDisplayToNative(NewDisplayValue);
307 Записывает в bIsUsingSlider значение false
311 Если (LastSliderFontSizeCommittedValue != NativeFontSize)
313   Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = FontSizeProperty.ToSharedRef();
314   Вызывает PropertyHandle->SetValue(NativeFontSize)
316 Иначе
318   Вызывает GEditor->EndTransaction()
```

<a id="sym-1029124"></a>

## FSlateFontInfoStructCustomization::OnFilterFontAsset

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 322 · function

```
bool FSlateFontInfoStructCustomization::OnFilterFontAsset(const FAssetData & InAssetData)
```

AST · строки 322–326

```
325 Возвращает Cast<const UFont>(InAssetData.GetAsset())->FontCacheType != EFontCacheType::Runtime
```

<a id="sym-1029125"></a>

## FSlateFontInfoStructCustomization::OnFontChanged

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 328 · function

```
void FSlateFontInfoStructCustomization::OnFontChanged(const FAssetData & InAssetData)
```

AST · строки 328–354

```
330 Объявляет — const UFont* const FontAsset = Cast<const UFont>(InAssetData.GetAsset());
331 Объявляет — const FCompositeFont* CompositeFont = FontAsset ? FontAsset->GetCompositeFont() : nullptr;
332 Объявляет — const FName FirstFontName = (CompositeFont && CompositeFont->DefaultTypeface.Fonts.Num()) ? CompositeFont->DefaultTypeface.Fonts[0].Name : NAME_None;
334 Объявляет — TArray<FSlateFontInfo*> SlateFontInfoStructs = GetFontInfoBeingEdited();
335 Перебор — for(FSlateFontInfo* FontInfo : SlateFontInfoStructs)
338   Вызывает FontInfo->CompositeFont.Reset()
341   Вызывает TypefaceFontNameProperty->SetValue(FirstFontName)
344 Если (!FontAsset)
346   Объявляет — const FString PropertyPath = FontObjectProperty->GeneratePathToProperty();
347   Объявляет — TArray<UObject*> PropertyOuterObjects;
348   Вызывает FontObjectProperty->GetOuterObjects(PropertyOuterObjects)
349   Перебор — for(const UObject* OuterObject : PropertyOuterObjects)
351     Вызывает UE_LOGF(LogSlate, Warning, "FSlateFontInfo property '%ls' on object '%ls' was set to use a null UFont. Slate will be forced to use the fallback font path which may be slower.", *PropertyPath, *OuterObject->GetPathName())
```

<a id="sym-1029126"></a>

## FSlateFontInfoStructCustomization::IsFontEntryComboEnabled

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 356 · function

```
bool FSlateFontInfoStructCustomization::IsFontEntryComboEnabled() const
```

AST · строки 356–388

```
358 Если (TypefaceFontNameProperty->IsEditConst())
360   Возвращает false
363 Объявляет — TArray<const FSlateFontInfo*> SlateFontInfoStructs = GetFontInfoBeingEdited();
364 Если (SlateFontInfoStructs.Num() == 0)
366   Возвращает false
369 Объявляет — const FSlateFontInfo* const FirstSlateFontInfo = SlateFontInfoStructs[0];
370 Объявляет — const UFont* const FontObject = Cast<const UFont>(FirstSlateFontInfo->FontObject);
371 Если (!FontObject)
373   Возвращает false
377 Цикл — for(int32 FontInfoIndex = 1; FontInfoIndex < SlateFontInfoStructs.Num(); ++FontInfoIndex)
379   Объявляет — const FSlateFontInfo* const OtherSlateFontInfo = SlateFontInfoStructs[FontInfoIndex];
380   Объявляет — const UFont* const OtherFontObject = Cast<const UFont>(OtherSlateFontInfo->FontObject);
381   Если (FontObject != OtherFontObject)
383     Возвращает false
387 Возвращает true
```

<a id="sym-1029127"></a>

## FSlateFontInfoStructCustomization::OnFontEntryComboOpening

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 390 · function

```
void FSlateFontInfoStructCustomization::OnFontEntryComboOpening()
```

AST · строки 390–433

```
392 Объявляет — TArray<FSlateFontInfo*> SlateFontInfoStructs = GetFontInfoBeingEdited();
394 Вызывает FontEntryComboData.Empty()
396 Если (SlateFontInfoStructs.Num() > 0)
398   Объявляет — const FSlateFontInfo* const FirstSlateFontInfo = SlateFontInfoStructs[0];
399   Объявляет — const UFont* const FontObject = Cast<const UFont>(FirstSlateFontInfo->FontObject);
400   Вызывает check(FontObject)
402   Объявляет — const FName ActiveFontEntry = GetActiveFontEntry();
403   Объявляет — TSharedPtr<FName> SelectedNamePtr;
405   Если (const FCompositeFont* CompositeFont = FontObject->GetCompositeFont())
407     Перебор — for (const FTypefaceEntry& TypefaceEntry : CompositeFont->DefaultTypeface.Fonts)
409       Объявляет — TSharedPtr<FName> NameEntryPtr = MakeShareable(new FName(TypefaceEntry.Name));
410       Вызывает FontEntryComboData.Add(NameEntryPtr)
412       Если (!TypefaceEntry.Name.IsNone() && TypefaceEntry.Name == ActiveFontEntry)
414         Записывает в SelectedNamePtr значение NameEntryPtr
419   Вызывает FontEntryComboData.Sort([](const TSharedPtr<FName>& One, const TSharedPtr<FName>& Two) -> bool { return One->ToString() < Two->ToString(); })
424   Вызывает FontEntryCombo->ClearSelection()
425   Вызывает FontEntryCombo->RefreshOptions()
426   Вызывает FontEntryCombo->SetSelectedItem(SelectedNamePtr)
428 Иначе
430   Вызывает FontEntryCombo->ClearSelection()
431   Вызывает FontEntryCombo->RefreshOptions()
```

<a id="sym-1029128"></a>

## FSlateFontInfoStructCustomization::OnFontEntryComboOpening::__anon7623e7390302

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 420 · function

```
bool FSlateFontInfoStructCustomization::OnFontEntryComboOpening::__anon7623e7390302(const TSharedPtr<FName>& One, const TSharedPtr<FName>& Two)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — []
421 Возвращает One->ToString() < Two->ToString()
```

<a id="sym-1029129"></a>

## FSlateFontInfoStructCustomization::OnFontEntrySelectionChanged

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 435 · function

```
void FSlateFontInfoStructCustomization::OnFontEntrySelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type)
```

AST · строки 435–449

```
437 Если (InNewSelection.IsValid())
439   Объявляет — TArray<FSlateFontInfo*> SlateFontInfoStructs = GetFontInfoBeingEdited();
440   Если (SlateFontInfoStructs.Num() > 0)
442     Объявляет — const FSlateFontInfo* const FirstSlateFontInfo = SlateFontInfoStructs[0];
443     Если (FirstSlateFontInfo->TypefaceFontName != *InNewSelection)
445       Вызывает TypefaceFontNameProperty->SetValue(*InNewSelection)
```

<a id="sym-1029130"></a>

## FSlateFontInfoStructCustomization::MakeFontEntryWidget

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 451 · function

```
TSharedRef<SWidget> FSlateFontInfoStructCustomization::MakeFontEntryWidget(TSharedPtr<FName> InFontEntry)
```

AST · строки 451–457

```
453 Возвращает SNew(STextBlock) .Text(FText::FromName(*InFontEntry)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-1029131"></a>

## FSlateFontInfoStructCustomization::GetFontEntryComboText

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 459 · function

```
FText FSlateFontInfoStructCustomization::GetFontEntryComboText() const
```

AST · строки 459–462

```
461 Возвращает FText::FromName(GetActiveFontEntry())
```

<a id="sym-1029132"></a>

## FSlateFontInfoStructCustomization::GetActiveFontEntry

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 464 · function

```
FName FSlateFontInfoStructCustomization::GetActiveFontEntry() const
```

AST · строки 464–483

```
466 Объявляет — TArray<const FSlateFontInfo*> SlateFontInfoStructs = GetFontInfoBeingEdited();
467 Если (SlateFontInfoStructs.Num() > 0)
469   Объявляет — const FSlateFontInfo* const FirstSlateFontInfo = SlateFontInfoStructs[0];
470   Объявляет — const UFont* const FontObject = Cast<const UFont>(FirstSlateFontInfo->FontObject);
471   Если (FontObject)
473     Если (const FCompositeFont* CompositeFont = FontObject->GetCompositeFont())
475       Возвращает (FirstSlateFontInfo->TypefaceFontName.IsNone() && CompositeFont->DefaultTypeface.Fonts.Num()) ? CompositeFont->DefaultTypeface.Fonts[0].Name : FirstSlateFontInfo->TypefaceFontName
482 Возвращает NAME_None
```

<a id="sym-1029133"></a>

## FSlateFontInfoStructCustomization::GetFontInfoBeingEdited

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 485 · function

```
TArray<FSlateFontInfo * > FSlateFontInfoStructCustomization::GetFontInfoBeingEdited()
```

AST · строки 485–507

```
487 Объявляет — TArray<FSlateFontInfo*> SlateFontInfoStructs;
489 Если (StructPropertyHandle->IsValidHandle())
491   Объявляет — TArray<void*> StructPtrs;
492   Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
493   Вызывает SlateFontInfoStructs.Reserve(StructPtrs.Num())
495   Цикл — for(auto It = StructPtrs.CreateConstIterator(); It; ++It)
497     Объявляет — void* RawPtr = *It;
498     Если (RawPtr)
500       Объявляет — FSlateFontInfo* const SlateFontInfo = reinterpret_cast<FSlateFontInfo*>(RawPtr);
501       Вызывает SlateFontInfoStructs.Add(SlateFontInfo)
506 Возвращает SlateFontInfoStructs
```

<a id="sym-1029134"></a>

## FSlateFontInfoStructCustomization::GetFontInfoBeingEdited

Source/Editor/DetailCustomizations/Private/SlateFontInfoCustomization.cpp, строка 509 · function

```
TArray<const FSlateFontInfo * > FSlateFontInfoStructCustomization::GetFontInfoBeingEdited() const
```

AST · строки 509–531

```
511 Объявляет — TArray<const FSlateFontInfo*> SlateFontInfoStructs;
513 Если (StructPropertyHandle->IsValidHandle())
515   Объявляет — TArray<const void*> StructPtrs;
516   Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
517   Вызывает SlateFontInfoStructs.Reserve(StructPtrs.Num())
519   Цикл — for(auto It = StructPtrs.CreateConstIterator(); It; ++It)
521     Объявляет — const void* RawPtr = *It;
522     Если (RawPtr)
524       Объявляет — const FSlateFontInfo* const SlateFontInfo = reinterpret_cast<const FSlateFontInfo*>(RawPtr);
525       Вызывает SlateFontInfoStructs.Add(SlateFontInfo)
530 Возвращает SlateFontInfoStructs
```

<a id="sym-1029135"></a>

## FSlateSoundStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FSlateSoundStructCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FSlateSoundStructCustomization())
```

<a id="sym-1029136"></a>

## FSlateSoundStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.cpp, строка 22 · function

```
void FSlateSoundStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–48

```
24 Объявляет — TSharedPtr<IPropertyHandle> ResourceObjectProperty = StructPropertyHandle->GetChildHandle(TEXT("ResourceObject"));
25 Вызывает check(ResourceObjectProperty.IsValid())
27 Объявляет — TArray<void*> StructPtrs;
28 Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
29 Цикл — for(auto It = StructPtrs.CreateConstIterator(); It; ++It)
31   Объявляет — FSlateSound* const SlateSound = reinterpret_cast<FSlateSound*>(*It);
32   Вызывает SlateSoundStructs.Add(SlateSound)
35 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(ResourceObjectProperty) .AllowedClass(USoundBase::StaticClass()) .OnObjectChanged(this, &FSlateSoundStructCustomization::OnObjectChanged) ]
```

<a id="sym-1029137"></a>

## FSlateSoundStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.cpp, строка 50 · function

```
void FSlateSoundStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1029138"></a>

## FSlateSoundStructCustomization::OnObjectChanged

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.cpp, строка 54 · function

```
void FSlateSoundStructCustomization::OnObjectChanged(const FAssetData &)
```

AST · строки 54–62

```
57 Цикл — for(auto It = SlateSoundStructs.CreateConstIterator(); It; ++It)
59   Объявляет — FSlateSound* const SlateSound = *It;
60   Вызывает SlateSound->StripLegacyData_DEPRECATED()
```

<a id="sym-1029139"></a>

## FSlateSoundStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSlateSoundStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029135)

<a id="sym-1029140"></a>

## FSlateSoundStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.h, строка 19 · prototype

```
void FSlateSoundStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029136)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029141"></a>

## FSlateSoundStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.h, строка 20 · prototype

```
void FSlateSoundStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029137)

<a id="sym-1029142"></a>

## FSlateSoundStructCustomization::OnObjectChanged

Source/Editor/DetailCustomizations/Private/SlateSoundCustomization.h, строка 24 · prototype

```
void FSlateSoundStructCustomization::OnObjectChanged(const FAssetData &)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029138)

Комментарий исходника

```
Called when the resource object used by this FSlateSound has been changed
```

<a id="sym-1029143"></a>

## FSoftClassPathCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.cpp, строка 19 · function

```
void FSoftClassPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–66

```
21 Записывает в PropertyHandle значение InPropertyHandle
23 Объявляет — const FString& MetaClassName = PropertyHandle->GetMetaData("MetaClass");
24 Объявляет — const FString& RequiredInterfaceName = PropertyHandle->GetMetaData("RequiredInterface");
25 Объявляет — const FString& MustImplementName = PropertyHandle->GetMetaData("MustImplement");
26 Объявляет — TArray<const UClass*> AllowedClasses = PropertyCustomizationHelpers::GetClassesFromMetadataString(PropertyHandle->GetMetaData("AllowedClasses"));
27 Объявляет — TArray<const UClass*> DisallowedClasses = PropertyCustomizationHelpers::GetClassesFromMetadataString(PropertyHandle->GetMetaData("DisallowedClasses"));
28 Объявляет — const bool bAllowAbstract = PropertyHandle->HasMetaData("AllowAbstract");
29 Объявляет — const bool bIsBlueprintBaseOnly = PropertyHandle->HasMetaData("IsBlueprintBaseOnly") || PropertyHandle->HasMetaData("BlueprintBaseOnly");
30 Объявляет — const bool bAllowNone = !(PropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear);
31 Объявляет — const bool bShowTreeView = PropertyHandle->HasMetaData("ShowTreeView");
32 Объявляет — const bool bHideViewOptions = PropertyHandle->HasMetaData("HideViewOptions");
33 Объявляет — const bool bShowDisplayNames = PropertyHandle->HasMetaData("ShowDisplayNames");
35 Объявляет — const UClass* const MetaClass = !MetaClassName.IsEmpty() ? FEditorClassUtils::GetClassFromString(MetaClassName) : UObject::StaticClass();
38 Объявляет — const UClass* const RequiredInterface = !RequiredInterfaceName.IsEmpty() ? FEditorClassUtils::GetClassFromString(RequiredInterfaceName) : FEditorClassUtils::GetClassFromString(MustImplementName);
42 Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ // Add a class entry box. Even though this isn't an class entry, we will simulate one SNew(SClassPropertyEntryBox) .MetaClass(MetaClass) .RequiredInterface(RequiredInterface) .AllowedClasses(MoveTemp(AllowedClasses)) .DisallowedClasses(MoveTemp(DisallowedClasses)) .AllowAbstract(bAllowAbstract) .IsBlueprintBaseOnly(bIsBlueprintBaseOnly) .AllowNone(bAllowNone) .ShowTreeView(bShowTreeView) .HideViewOptions(bHideViewOptions) .ShowDisplayNames(bShowDisplayNames) .SelectedClass(this, &FSoftClassPathCustomization::OnGetClass) .OnSetClass(this, &FSoftClassPathCustomization::OnSetClass) ]
```

<a id="sym-1029144"></a>

## FSoftClassPathCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.cpp, строка 68 · function

```
void FSoftClassPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1029145"></a>

## FSoftClassPathCustomization::OnGetClass

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.cpp, строка 72 · function

```
const UClass * FSoftClassPathCustomization::OnGetClass() const
```

AST · строки 72–85

```
74 Объявляет — FString ClassName;
75 Вызывает PropertyHandle->GetValueAsFormattedString(ClassName)
78 Объявляет — const UClass* Class = CachedClassPtr.Get();
79 Если (!Class || Class->GetPathName() != ClassName)
81   Записывает в Class значение FEditorClassUtils::GetClassFromString(ClassName)
82   Записывает в CachedClassPtr значение MakeWeakObjectPtr(const_cast<UClass*>(Class))
84 Возвращает Class
```

<a id="sym-1029146"></a>

## FSoftClassPathCustomization::OnSetClass

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.cpp, строка 87 · function

```
void FSoftClassPathCustomization::OnSetClass(const UClass * NewClass)
```

AST · строки 87–93

```
89 Если (PropertyHandle->SetValueFromFormattedString((NewClass) ? NewClass->GetPathName() : "None") == FPropertyAccess::Result::Success)
91   Записывает в CachedClassPtr значение MakeWeakObjectPtr(const_cast<UClass*>(NewClass))
```

<a id="sym-1029147"></a>

## FSoftClassPathCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FSoftClassPathCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoftClassPathCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FSoftClassPathCustomization)
```

<a id="sym-1029148"></a>

## FSoftClassPathCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 26 · prototype

```
void FSoftClassPathCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029143)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029149"></a>

## FSoftClassPathCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 27 · prototype

```
void FSoftClassPathCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029144)

<a id="sym-1029150"></a>

## FSoftClassPathCustomization::OnGetClass

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 31 · prototype

```
const UClass * FSoftClassPathCustomization::OnGetClass() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029145)

Комментарий исходника

```
@return The class currently set on this reference
```

<a id="sym-1029151"></a>

## FSoftClassPathCustomization::OnSetClass

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 33 · prototype

```
void FSoftClassPathCustomization::OnSetClass(const UClass * NewClass)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029146)

Комментарий исходника

```
Set the class used by this reference
```

<a id="sym-1029152"></a>

## FSoftClassPathCustomization::StringToClass

Source/Editor/DetailCustomizations/Private/SoftClassPathCustomization.h, строка 36 · prototype

```
const UClass * FSoftClassPathCustomization::StringToClass(const FString & ClassName)
```

Комментарий исходника

```
Find or load the class associated with the given string
```

<a id="sym-1029153"></a>

## FSoftObjectPathCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoftObjectPathCustomization.cpp, строка 17 · function

```
void FSoftObjectPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 17–49

```
19 Записывает в StructPropertyHandle значение InStructPropertyHandle
21 Объявляет — const FString& MetaClassName = InStructPropertyHandle->GetMetaData("MetaClass");
22 Объявляет — UClass* MetaClass = !MetaClassName.IsEmpty() ? FEditorClassUtils::GetClassFromString(MetaClassName) : UObject::StaticClass();
26 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectPropertyEntryBox = SNew(SObjectPropertyEntryBox) .AllowedClass(MetaClass) .PropertyHandle(InStructPropertyHandle) .ThumbnailPool(StructCustomizationUtils.GetThumbnailPool());
31 Объявляет — float MinDesiredWidth, MaxDesiredWidth;
32 Вызывает ObjectPropertyEntryBox->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
34 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ // Add an object entry box. Even though this isn't an object entry, we will simulate one ObjectPropertyEntryBox ]
48 Вызывает StructPropertyHandle->MarkResetToDefaultCustomized()
```

<a id="sym-1029154"></a>

## FSoftObjectPathCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoftObjectPathCustomization.cpp, строка 51 · function

```
void FSoftObjectPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1029155"></a>

## FSoftObjectPathCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SoftObjectPathCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FSoftObjectPathCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FSoftObjectPathCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable( new FSoftObjectPathCustomization )
```

<a id="sym-1029156"></a>

## FSoftObjectPathCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoftObjectPathCustomization.h, строка 22 · prototype

```
void FSoftObjectPathCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029153)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029157"></a>

## FSoftObjectPathCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoftObjectPathCustomization.h, строка 23 · prototype

```
void FSoftObjectPathCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029154)

<a id="sym-1029158"></a>

## FSoundBaseDetailsUtils::SortSoundCategories

Source/Editor/DetailCustomizations/Private/SoundBaseDetailsUtils.cpp, строка 22 · function

```
void FSoundBaseDetailsUtils::SortSoundCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

Передаёт управление FSoundBaseDetailsUtils::SortSoundCategories с аргументами AllCategoryMap, SoundBaseDetailsUtils::DefaultCategoryOrder. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает FSoundBaseDetailsUtils::SortSoundCategories(AllCategoryMap, SoundBaseDetailsUtils::DefaultCategoryOrder)
```

<a id="sym-1029159"></a>

## FSoundBaseDetailsUtils::SortSoundCategories

Source/Editor/DetailCustomizations/Private/SoundBaseDetailsUtils.cpp, строка 28 · function

```
void FSoundBaseDetailsUtils::SortSoundCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap,const TArray<FName> CategoryOrder)
```

AST · строки 28–67

```
31 Объявляет — int32 TopSortOrder = SoundBaseDetailsUtils::DefaultTopSortOrder;
32 Объявляет — const IDetailCategoryBuilder* FirstCategory = AllCategoryMap.FindRef(CategoryOrder[0]);
33 Если (FirstCategory)
35   Записывает в TopSortOrder значение FirstCategory->GetSortOrder()
39 Объявляет — int32 NumCategoriesNotFound = 0;
40 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : AllCategoryMap)
42   Объявляет — const FName CategoryName = Pair.Key;
43   Объявляет — int32 SortOffset = 1;
45   Объявляет — bool CategoryFound = false;
46   Перебор — for (const FName& OrderedName : CategoryOrder)
48     Если (OrderedName == CategoryName)
50       Записывает в CategoryFound значение true
51       Выходит из ближайшего цикла или switch — break;
53     Операция — SortOffset++
56   Объявляет — int32 SortOrder = TopSortOrder + SortOffset;
57   Если (!CategoryFound)
59     Операция — NumCategoriesNotFound++
60     Обновляет SortOrder операцией += с NumCategoriesNotFound
63   Вызывает Pair.Value->SetSortOrder(SortOrder)
66 Завершает вызов без значения
```

<a id="sym-1029160"></a>

## FSoundBaseDetailsUtils::SortSoundCategories

Source/Editor/DetailCustomizations/Private/SoundBaseDetailsUtils.h, строка 10 · prototype

```
void FSoundBaseDetailsUtils::SortSoundCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029158)

<a id="sym-1029161"></a>

## FSoundBaseDetailsUtils::SortSoundCategories

Source/Editor/DetailCustomizations/Private/SoundBaseDetailsUtils.h, строка 11 · prototype

```
void FSoundBaseDetailsUtils::SortSoundCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap,const TArray<FName> CategoryOrder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029159)

<a id="sym-1029162"></a>

## SoundCueDetailsUtils::SortCategories

Source/Editor/DetailCustomizations/Private/SoundCueDetails.cpp, строка 23 · function

```
void SoundCueDetailsUtils::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

Передаёт управление FSoundBaseDetailsUtils::SortSoundCategories с аргументами AllCategoryMap, SoundCueDetailsUtils::CategoryOrder. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FSoundBaseDetailsUtils::SortSoundCategories(AllCategoryMap, SoundCueDetailsUtils::CategoryOrder)
```

<a id="sym-1029163"></a>

## FSoundCueDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundCueDetails.cpp, строка 29 · function

```
TSharedRef<IDetailCustomization> FSoundCueDetails::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FSoundCueDetails>()
```

<a id="sym-1029164"></a>

## FSoundCueDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundCueDetails.cpp, строка 34 · function

```
void FSoundCueDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 34–38

```
36 Вызывает DetailBuilder.SortCategories(SoundCueDetailsUtils::SortCategories)
37 Вызывает DetailBuilder.HideCategory("Info")
```

<a id="sym-1029165"></a>

## FSoundCueDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundCueDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FSoundCueDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029163)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029166"></a>

## FSoundCueDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundCueDetails.h, строка 18 · prototype

```
void FSoundCueDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029164)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

private:
//~ Begin IDetailCustomization interface
```

<a id="sym-1029167"></a>

## FSoundSourceBusDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundSourceBusDetails.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FSoundSourceBusDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoundSourceBusDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MakeShareable(new FSoundSourceBusDetails)
```

<a id="sym-1029168"></a>

## FSoundSourceBusDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundSourceBusDetails.cpp, строка 15 · function

```
void FSoundSourceBusDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–20

```
18 Вызывает DetailBuilder.HideCategory("Waveform Processing")
19 Вызывает DetailBuilder.HideProperty("Pitch", USoundWave::StaticClass())
```

<a id="sym-1029169"></a>

## FSoundSourceBusDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundSourceBusDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FSoundSourceBusDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029167)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029170"></a>

## FSoundSourceBusDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundSourceBusDetails.h, строка 18 · prototype

```
void FSoundSourceBusDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029168)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

private:
//~ Begin IDetailCustomization interface
```

<a id="sym-1029171"></a>

## FSoundSourceBusDetails::CustomizeCurveDetails

Source/Editor/DetailCustomizations/Private/SoundSourceBusDetails.h, строка 21 · prototype

```
void FSoundSourceBusDetails::CustomizeCurveDetails(IDetailLayoutBuilder & DetailBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1029172"></a>

## UE::SoundSubmixSendFilterCustomization::Private::IsCutoffPropertyName

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 13 · function

```
bool UE::SoundSubmixSendFilterCustomization::Private::IsCutoffPropertyName(FName PropertyName)
```

AST · строки 13–16

```
15 Возвращает PropertyName == FName("LPFCutoff") || PropertyName == FName("HPFCutoff")
```

<a id="sym-1029173"></a>

## UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 18 · function

```
TSharedRef<SWidget> UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget(TSharedRef<IPropertyHandle> CutoffHandle)
```

AST · строки 18–52

```
20 Объявляет — TSharedRef<TNumericUnitTypeInterface<float>> TypeInterface = MakeShared<TNumericUnitTypeInterface<float>>(EUnit::Hertz);
24 Возвращает SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinValue(20.0f) .MaxValue(20000.0f) .MinSliderValue(20.0f) .MaxSliderValue(20000.0f) .SliderExponent(5.0f) .MinFractionalDigits(1) .MaxFractionalDigits(1) .Delta(0.1f) .TypeInterface(TypeInterface) .IsEnabled_Lambda([CutoffHandle]() { return CutoffHandle->IsEditable() && !CutoffHandle->IsEditConst(); }) .Value_Lambda([CutoffHandle]() -> TOptional<float> { float V = 0.0f; return CutoffHandle->GetValue(V) == FPropertyAccess::Success ? TOptional<float>(V) : TOptional<float>(); }) .OnValueChanged_Lambda([CutoffHandle](float NewValue) { CutoffHandle->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .OnValueCommitted_Lambda([CutoffHandle](float NewValue, ETextCommit::Type) { CutoffHandle->SetValue(NewValue); })
```

<a id="sym-1029174"></a>

## UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0102

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 36 · function

```
UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0102()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [CutoffHandle]
37 Возвращает CutoffHandle->IsEditable() && !CutoffHandle->IsEditConst()
```

<a id="sym-1029175"></a>

## UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0202

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 40 · function

```
TOptional<float> UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0202()
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [CutoffHandle]
41 Объявляет — float V = 0.0f;
42 Возвращает CutoffHandle->GetValue(V) == FPropertyAccess::Success ? TOptional<float>(V) : TOptional<float>()
```

<a id="sym-1029176"></a>

## UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0302

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 45 · function

```
UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0302(float NewValue)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [CutoffHandle]
46 Вызывает CutoffHandle->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1029177"></a>

## UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0402

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 49 · function

```
UE::SoundSubmixSendFilterCustomization::Private::BuildCutoffValueWidget::__anon4b507f2e0402(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [CutoffHandle]
50 Вызывает CutoffHandle->SetValue(NewValue)
```

<a id="sym-1029178"></a>

## FSoundSubmixSendFilterCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 55 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundSubmixSendFilterCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoundSubmixSendFilterCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает MakeShareable(new FSoundSubmixSendFilterCustomization)
```

<a id="sym-1029179"></a>

## FSoundSubmixSendFilterCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 60 · function

```
void FSoundSubmixSendFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 60–68

```
65 Операция — HeaderRow .NameContent() [ StructHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1029180"></a>

## FSoundSubmixSendFilterCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.cpp, строка 70 · function

```
void FSoundSubmixSendFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 70–100

```
75 Объявляет — using namespace UE::SoundSubmixSendFilterCustomization::Private;
77 Объявляет — uint32 NumChildren = 0;
78 Вызывает StructHandle->GetNumChildren(NumChildren)
80 Цикл — for (uint32 i = 0; i < NumChildren; ++i)
82   Объявляет — TSharedPtr<IPropertyHandle> Child = StructHandle->GetChildHandle(i);
83   Если (!Child.IsValid() || !Child->GetProperty())
85     Переходит к следующей итерации — continue;
88   Если (IsCutoffPropertyName(Child->GetProperty()->GetFName()))
90     Операция — ChildBuilder.AddProperty(Child.ToSharedRef()) .CustomWidget(/*bShowChildren*/ true) .NameContent() [ Child->CreatePropertyNameWidget() ] .ValueContent() [ BuildCutoffValueWidget(Child.ToSharedRef()) ]
95   Иначе
97     Вызывает ChildBuilder.AddProperty(Child.ToSharedRef())
```

<a id="sym-1029181"></a>

## FSoundSubmixSendFilterCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSoundSubmixSendFilterCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029178)

<a id="sym-1029182"></a>

## FSoundSubmixSendFilterCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.h, строка 19 · prototype

```
void FSoundSubmixSendFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029179)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1029183"></a>

## FSoundSubmixSendFilterCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SoundSubmixSendFilterCustomization.h, строка 20 · prototype

```
void FSoundSubmixSendFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029180)

<a id="sym-1029184"></a>

## SoundWaveDetailsUtils::SortCategories

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 59 · function

```
void SoundWaveDetailsUtils::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

Передаёт управление FSoundBaseDetailsUtils::SortSoundCategories с аргументами AllCategoryMap, SoundWaveDetailsUtils::CategoryOrder. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FSoundBaseDetailsUtils::SortSoundCategories(AllCategoryMap, SoundWaveDetailsUtils::CategoryOrder)
```

<a id="sym-1029185"></a>

## FSoundWaveDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 65 · function

```
TSharedRef<IDetailCustomization> FSoundWaveDetails::MakeInstance()
```

AST · строки 65–68

```
67 Возвращает MakeShared<FSoundWaveDetails>()
```

<a id="sym-1029186"></a>

## FSoundWaveDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 70 · function

```
void FSoundWaveDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 70–81

```
72 Вызывает DetailBuilder.SortCategories(SoundWaveDetailsUtils::SortCategories)
74 Вызывает CustomizeCurveDetails(DetailBuilder)
75 Вызывает CustomizeCloudStreamingPlatformDetails(DetailBuilder)
77 Если (!FModuleManager::Get().IsModuleLoaded("WaveformTransformations"))
79   Вызывает DetailBuilder.HideCategory("Waveform Processing")
```

<a id="sym-1029187"></a>

## FSoundWaveDetails::CustomizeCurveDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 83 · function

```
void FSoundWaveDetails::CustomizeCurveDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 83–144

```
85 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
86 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
87 Если (Objects.Num() == 1 && Objects[0].IsValid())
89   Объявляет — USoundWave* SoundWave = CastChecked<USoundWave>(Objects[0].Get());
91   Объявляет — TSharedRef<IPropertyHandle> CurvePropertyHandle = DetailBuilder.GetProperty(USoundWave::GetCurvePropertyName());
92   Если (CurvePropertyHandle->IsValidHandle())
94     Объявляет — IDetailPropertyRow& CurvePropertyRow = DetailBuilder.EditCategory(TEXT("Curves")).AddProperty(CurvePropertyHandle);
95     Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
96     Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
97     Вызывает CurvePropertyRow.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget)
99     Операция — CurvePropertyRow.CustomWidget() .NameContent() [ DefaultNameWidget.ToSharedRef() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ DefaultValueWidget.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &FSoundWaveDetails::GetMakeInternalCurvesVisibility, SoundWave, CurvePropertyHandle) .OnClicked(this, &FSoundWaveDetails::HandleMakeInternalCurves, SoundWave) [ SNew(STextBlock) .Text(LOCTEXT("MakeInternal", "Copy To Internal")) .ToolTipText(LOCTEXT("MakeInternalTooltip", "Convert the currently selected curve table to an internal curve table.")) .Font(DetailBuilder.GetDetailFont()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &FSoundWaveDetails::GetUseInternalCurvesVisibility, SoundWave, CurvePropertyHandle) .OnClicked(this, &FSoundWaveDetails::HandleUseInternalCurves, SoundWave, CurvePropertyHandle) [ SNew(STextBlock) .Text(LOCTEXT("UseInternal", "Use Internal")) .ToolTipText(LOCTEXT("UseInternalTooltip", "Use the curve table internal to this sound wave.")) .Font(DetailBuilder.GetDetailFont()) ] ] ]
```

<a id="sym-1029188"></a>

## FSoundWaveDetails::GetMakeInternalCurvesVisibility

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 146 · function

```
EVisibility FSoundWaveDetails::GetMakeInternalCurvesVisibility(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle) const
```

AST · строки 146–158

```
148 Объявляет — UObject* CurrentCurveTable = nullptr;
149 Если (CurvePropertyHandle->GetValue(CurrentCurveTable) == FPropertyAccess::Success)
151   Если (CurrentCurveTable != nullptr && CurrentCurveTable->HasAnyFlags(RF_Public) && CurrentCurveTable->GetOutermost() != SoundWave->GetOutermost())
153     Возвращает EVisibility::Visible
157 Возвращает EVisibility::Collapsed
```

<a id="sym-1029189"></a>

## FSoundWaveDetails::GetUseInternalCurvesVisibility

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 160 · function

```
EVisibility FSoundWaveDetails::GetUseInternalCurvesVisibility(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle) const
```

AST · строки 160–174

```
162 Объявляет — UCurveTable* InternalCurveTable = SoundWave->GetInternalCurveData();
164 Объявляет — UObject* CurrentCurveTable = nullptr;
165 Если (CurvePropertyHandle->GetValue(CurrentCurveTable) == FPropertyAccess::Success)
167   Если (InternalCurveTable != nullptr && InternalCurveTable->HasAnyFlags(RF_Standalone) && CurrentCurveTable != InternalCurveTable)
169     Возвращает EVisibility::Visible
173 Возвращает EVisibility::Collapsed
```

<a id="sym-1029190"></a>

## FSoundWaveDetails::HandleMakeInternalCurves

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 176 · function

```
FReply FSoundWaveDetails::HandleMakeInternalCurves(USoundWave * SoundWave)
```

AST · строки 176–192

```
178 Объявляет — UCurveTable* ExistingCurves = SoundWave->GetCurveData();
179 Если (ExistingCurves != nullptr)
181   Объявляет — FScopedTransaction Transaction(LOCTEXT("MakeInternalCurve", "Copy Curve to Internal"));
182   Вызывает SoundWave->Modify()
184   Объявляет — UCurveTable* DuplicatedCurves = DuplicateObject<UCurveTable>(ExistingCurves, SoundWave, InternalCurveTableName);
185   Вызывает DuplicatedCurves->ClearFlags(RF_Public)
186   Вызывает DuplicatedCurves->SetFlags(ExistingCurves->GetFlags() | RF_Standalone | RF_Transactional)
187   Вызывает SoundWave->SetCurveData(DuplicatedCurves)
188   Вызывает SoundWave->SetInternalCurveData(DuplicatedCurves)
191 Возвращает FReply::Handled()
```

<a id="sym-1029191"></a>

## FSoundWaveDetails::HandleUseInternalCurves

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 194 · function

```
FReply FSoundWaveDetails::HandleUseInternalCurves(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

AST · строки 194–203

```
196 Объявляет — UCurveTable* InternalCurveTable = SoundWave->GetInternalCurveData();
197 Если (InternalCurveTable != nullptr)
199   Вызывает CurvePropertyHandle->SetValue(InternalCurveTable)
202 Возвращает FReply::Handled()
```

<a id="sym-1029192"></a>

## FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 205 · function

```
void FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 205–244

```
207 Ветка препроцессора — #if WITH_EDITOR
208   Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
209   Объявляет — TArray<Audio::ISoundWaveCloudStreamingFeature*> Features = IModularFeatures::Get().GetModularFeatureImplementations<Audio::ISoundWaveCloudStreamingFeature>(Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName());
210   Объявляет — bool bEnabled = false;
211   Цикл — for(int32 i=0; i<Features.Num(); ++i)
213     Если (Features[i]->AddCustomizationCloudStreamingPlatformDetails(DetailBuilder))
215       Записывает в bEnabled значение true
216       Выходит из ближайшего цикла или switch — break;
219   Если (!bEnabled)
221     Вызывает DetailBuilder.HideProperty("PlatformSettings")
225     Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
226     Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
227     Записывает в Objects значение Objects.FilterByPredicate([](const TWeakObjectPtr<UObject>& ObjectPtr) { return ObjectPtr.IsValid() && ObjectPtr->IsA<USoundWave>() && Cast<USoundWave>(ObjectPtr)->IsCloudStreamingEnabled(); })
228     Объявляет — TSharedPtr<IPropertyHandle> CloudStreamingProperty = DetailBuilder.GetProperty(USoundWave::GetCloudStreamingEnabledPropertyName());
229     Если (CloudStreamingProperty.IsValid())
231       Если (Objects.Num() == 0)
233         Вызывает DetailBuilder.HideProperty(CloudStreamingProperty)
235       Иначе
237         Объявляет — FText CurrentToolTipText = CloudStreamingProperty->GetToolTipText();
238         Объявляет — FText NewToolTipText = FText::FromString(FString::Printf(TEXT("%s\n\nNo suitable plugin has been found. You can disable this flag to get back to non-cloud streaming settings."), *CurrentToolTipText.ToString()));
239         Вызывает CloudStreamingProperty->SetToolTipText(NewToolTipText)
```

<a id="sym-1029193"></a>

## FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails::__anon9f55ad860102

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.cpp, строка 227 · function

```
FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails::__anon9f55ad860102(const TWeakObjectPtr<UObject>& ObjectPtr)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает ObjectPtr.IsValid() && ObjectPtr->IsA<USoundWave>() && Cast<USoundWave>(ObjectPtr)->IsCloudStreamingEnabled()
```

<a id="sym-1029194"></a>

## FSoundWaveDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSoundWaveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029185)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029195"></a>

## FSoundWaveDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 22 · prototype

```
void FSoundWaveDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029186)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029196"></a>

## FSoundWaveDetails::CustomizeCurveDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 24 · prototype

```
void FSoundWaveDetails::CustomizeCurveDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029187)

<a id="sym-1029197"></a>

## FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 26 · prototype

```
void FSoundWaveDetails::CustomizeCloudStreamingPlatformDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029192)

<a id="sym-1029198"></a>

## FSoundWaveDetails::GetMakeInternalCurvesVisibility

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 28 · prototype

```
EVisibility FSoundWaveDetails::GetMakeInternalCurvesVisibility(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029188)

<a id="sym-1029199"></a>

## FSoundWaveDetails::GetUseInternalCurvesVisibility

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 30 · prototype

```
EVisibility FSoundWaveDetails::GetUseInternalCurvesVisibility(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029189)

<a id="sym-1029200"></a>

## FSoundWaveDetails::HandleMakeInternalCurves

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 32 · prototype

```
FReply FSoundWaveDetails::HandleMakeInternalCurves(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029190)

<a id="sym-1029201"></a>

## FSoundWaveDetails::HandleUseInternalCurves

Source/Editor/DetailCustomizations/Private/SoundWaveDetails.h, строка 34 · prototype

```
FReply FSoundWaveDetails::HandleUseInternalCurves(USoundWave * SoundWave,TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029191)

<a id="sym-1029202"></a>

## FSourceCodeAccessSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.cpp, строка 36 · function

```
TSharedRef<IDetailCustomization> FSourceCodeAccessSettingsDetails::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShareable(new FSourceCodeAccessSettingsDetails())
```

<a id="sym-1029203"></a>

## FSourceCodeAccessSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.cpp, строка 41 · function

```
void FSourceCodeAccessSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 41–85

```
43 Объявляет — TSharedRef<IPropertyHandle> PreferredProviderPropertyHandle = DetailLayout.GetProperty("PreferredAccessor");
44 Вызывает DetailLayout.HideProperty("PreferredAccessor")
47 Вызывает Accessors.Empty()
49 Объявляет — const int32 FeatureCount = IModularFeatures::Get().GetModularFeatureImplementationCount("SourceCodeAccessor");
50 Цикл — for(int32 FeatureIndex = 0; FeatureIndex < FeatureCount; FeatureIndex++)
52   Объявляет — IModularFeature* Feature = IModularFeatures::Get().GetModularFeatureImplementation("SourceCodeAccessor", FeatureIndex);
53   Вызывает check(Feature)
55   Объявляет — ISourceCodeAccessor& Accessor = *static_cast<ISourceCodeAccessor*>(Feature);
56   Если (Accessor.GetFName() != FName("None"))
58     Вызывает Accessors.Add(MakeShareable(new FAccessorItem(Accessor.GetNameText(), Accessor.GetFName())))
62 Объявляет — IDetailCategoryBuilder& AccessorCategory = DetailLayout.EditCategory( "Accessor" );
63 Операция — AccessorCategory.AddCustomRow( LOCTEXT("PreferredAccessorFilterString", "Source Code Editor") ) .NameContent() [ PreferredProviderPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(113.f) .MaxDesiredWidth(113.f) [ SNew(SComboBox< TSharedPtr<FAccessorItem>>) .ToolTipText(LOCTEXT("PreferredAccessorToolTip", "Choose the way to access source code.")) .OptionsSource(&Accessors) .OnSelectionChanged(this, &FSourceCodeAccessSettingsDetails::OnSelectionChanged, PreferredProviderPropertyHandle) .ContentPadding(2.f) .OnGenerateWidget(this, &FSourceCodeAccessSettingsDetails::OnGenerateWidget) .Content() [ SNew(STextBlock) .Text(this, &FSourceCodeAccessSettingsDetails::GetAccessorText) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
```

<a id="sym-1029204"></a>

## FSourceCodeAccessSettingsDetails::OnGenerateWidget

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.cpp, строка 87 · function

```
TSharedRef<SWidget> FSourceCodeAccessSettingsDetails::OnGenerateWidget(TSharedPtr<FAccessorItem> InItem)
```

AST · строки 87–91

```
89 Возвращает SNew(STextBlock) .Text(InItem->Text)
```

<a id="sym-1029205"></a>

## FSourceCodeAccessSettingsDetails::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.cpp, строка 93 · function

```
void FSourceCodeAccessSettingsDetails::OnSelectionChanged(TSharedPtr<FAccessorItem> InItem,ESelectInfo::Type InSeletionInfo,TSharedRef<IPropertyHandle> PreferredProviderPropertyHandle)
```

AST · строки 93–98

```
95 Вызывает PreferredProviderPropertyHandle->SetValue(InItem->Name.ToString())
96 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
97 Вызывает SourceCodeAccessModule.SetAccessor(InItem->Name)
```

<a id="sym-1029206"></a>

## FSourceCodeAccessSettingsDetails::GetAccessorText

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.cpp, строка 100 · function

```
FText FSourceCodeAccessSettingsDetails::GetAccessorText() const
```

AST · строки 100–104

```
102 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
103 Возвращает SourceCodeAccessModule.GetAccessor().GetNameText()
```

<a id="sym-1029207"></a>

## FAccessorItem::FAccessorItem

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 19 · function

```
FAccessorItem::FAccessorItem(const FText & InText,const FName & InName)
```

AST · строки 19–23

```
20 Инициализирует — : Text(InText) , Name(InName)
22 Пустое тело функции.
```

<a id="sym-1029208"></a>

## FSourceCodeAccessSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 36 · prototype

```
TSharedRef<IDetailCustomization> FSourceCodeAccessSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029202)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029209"></a>

## FSourceCodeAccessSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 39 · prototype

```
void FSourceCodeAccessSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029203)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029210"></a>

## FSourceCodeAccessSettingsDetails::OnGenerateWidget

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 43 · prototype

```
TSharedRef<SWidget> FSourceCodeAccessSettingsDetails::OnGenerateWidget(TSharedPtr<FAccessorItem> InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029204)

Комментарий исходника

```
Generate a row widget for display in the list view
```

<a id="sym-1029211"></a>

## FSourceCodeAccessSettingsDetails::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 46 · prototype

```
void FSourceCodeAccessSettingsDetails::OnSelectionChanged(TSharedPtr<FAccessorItem> InItem,ESelectInfo::Type InSeletionInfo,TSharedRef<IPropertyHandle> PreferredProviderPropertyHandle)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029205)

Комментарий исходника

```
Set the accessor when we change selection
```

<a id="sym-1029212"></a>

## FSourceCodeAccessSettingsDetails::GetAccessorText

Source/Editor/DetailCustomizations/Private/SourceCodeAccessSettingsDetails.h, строка 49 · prototype

```
FText FSourceCodeAccessSettingsDetails::GetAccessorText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029206)

Комментарий исходника

```
Get the text to display on the accessor drop-down
```

<a id="sym-1029213"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 105 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogSplineComponentDetails,Log,All)
```

Границы Ctags · строки 105–111

```
109 Пустое тело функции.
```

<a id="sym-1029214"></a>

## FSplinePointDetails::FSplinePointDetails

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 116 · prototype

```
FSplinePointDetails::FSplinePointDetails(USplineComponent * InOwningSplineComponent)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029293)

<a id="sym-1029215"></a>

## FSplinePointDetails::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 119 · prototype

```
void FSplinePointDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029296)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-1029216"></a>

## FSplinePointDetails::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 120 · prototype

```
void FSplinePointDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029297)

<a id="sym-1029217"></a>

## FSplinePointDetails::GenerateChildContent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 121 · prototype

```
void FSplinePointDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029299)

<a id="sym-1029218"></a>

## FSplinePointDetails::Tick

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 122 · prototype

```
void FSplinePointDetails::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029300)

<a id="sym-1029219"></a>

## FSplinePointDetails::RequiresTick

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 123 · function

```
bool FSplinePointDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-1029220"></a>

## FSplinePointDetails::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 124 · function

```
bool FSplinePointDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1029221"></a>

## FSplinePointDetails::GetName

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 125 · prototype

```
FName FSplinePointDetails::GetName() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029302)

<a id="sym-1029222"></a>

## FSplinePointDetails::TSharedValue::TSharedValue

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 135 · function

```
FSplinePointDetails::TSharedValue::TSharedValue()
```

AST · строки 135–135

```
135 Инициализирует — : bInitialized(false)
135 Пустое тело функции.
```

<a id="sym-1029223"></a>

## FSplinePointDetails::TSharedValue::Reset

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 137 · function

```
void FSplinePointDetails::TSharedValue::Reset()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bInitialized значение false
```

<a id="sym-1029224"></a>

## FSplinePointDetails::TSharedValue::IsValid

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 142 · function

```
bool FSplinePointDetails::TSharedValue::IsValid() const
```

AST · строки 142–142

```
142 Возвращает bInitialized
```

<a id="sym-1029225"></a>

## FSplinePointDetails::TSharedValue::Add

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 144 · function

```
void FSplinePointDetails::TSharedValue::Add(T InValue)
```

AST · строки 144–155

```
146 Если (!bInitialized)
148   Записывает в Value значение InValue
149   Записывает в bInitialized значение true
151 Иначе
153   Если (Value.IsSet() && InValue != Value.GetValue())
153     Вызывает Value.Reset()
```

<a id="sym-1029226"></a>

## FSplinePointDetails::TSharedValue::HasMultipleValues

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 157 · function

```
bool FSplinePointDetails::TSharedValue::HasMultipleValues() const
```

AST · строки 157–160

```
159 Возвращает !Value.IsSet()
```

<a id="sym-1029227"></a>

## FSplinePointDetails::FSharedVectorValue::FSharedVectorValue

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 168 · function

```
FSplinePointDetails::FSharedVectorValue::FSharedVectorValue()
```

AST · строки 168–168

```
168 Инициализирует — : bInitialized(false)
168 Пустое тело функции.
```

<a id="sym-1029228"></a>

## FSplinePointDetails::FSharedVectorValue::Reset

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 170 · function

```
void FSplinePointDetails::FSharedVectorValue::Reset()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в bInitialized значение false
```

<a id="sym-1029229"></a>

## FSplinePointDetails::FSharedVectorValue::IsValid

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 175 · function

```
bool FSplinePointDetails::FSharedVectorValue::IsValid() const
```

AST · строки 175–175

```
175 Возвращает bInitialized
```

<a id="sym-1029230"></a>

## FSplinePointDetails::FSharedVectorValue::Add

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 177 · function

```
void FSplinePointDetails::FSharedVectorValue::Add(const FVector & V)
```

AST · строки 177–192

```
179 Если (!bInitialized)
181   Записывает в X значение V.X
182   Записывает в Y значение V.Y
183   Записывает в Z значение V.Z
184   Записывает в bInitialized значение true
186 Иначе
188   Если (X.IsSet() && V.X != X.GetValue())
188     Вызывает X.Reset()
189   Если (Y.IsSet() && V.Y != Y.GetValue())
189     Вызывает Y.Reset()
190   Если (Z.IsSet() && V.Z != Z.GetValue())
190     Вызывает Z.Reset()
```

<a id="sym-1029231"></a>

## FSplinePointDetails::FSharedVectorValue::HasMultipleValues

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 194 · function

```
bool FSplinePointDetails::FSharedVectorValue::HasMultipleValues() const
```

AST · строки 194–197

```
196 Возвращает !X.IsSet() || !Y.IsSet() || !Z.IsSet()
```

<a id="sym-1029232"></a>

## FSplinePointDetails::FSharedRotatorValue::FSharedRotatorValue

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 207 · function

```
FSplinePointDetails::FSharedRotatorValue::FSharedRotatorValue()
```

AST · строки 207–207

```
207 Инициализирует — : bInitialized(false)
207 Пустое тело функции.
```

<a id="sym-1029233"></a>

## FSplinePointDetails::FSharedRotatorValue::Reset

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 209 · function

```
void FSplinePointDetails::FSharedRotatorValue::Reset()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в bInitialized значение false
```

<a id="sym-1029234"></a>

## FSplinePointDetails::FSharedRotatorValue::IsValid

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 214 · function

```
bool FSplinePointDetails::FSharedRotatorValue::IsValid() const
```

AST · строки 214–214

```
214 Возвращает bInitialized
```

<a id="sym-1029235"></a>

## FSplinePointDetails::FSharedRotatorValue::Add

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 216 · function

```
void FSplinePointDetails::FSharedRotatorValue::Add(const FRotator & R)
```

AST · строки 216–231

```
218 Если (!bInitialized)
220   Записывает в Roll значение R.Roll
221   Записывает в Pitch значение R.Pitch
222   Записывает в Yaw значение R.Yaw
223   Записывает в bInitialized значение true
225 Иначе
227   Если (Roll.IsSet() && R.Roll != Roll.GetValue())
227     Вызывает Roll.Reset()
228   Если (Pitch.IsSet() && R.Pitch != Pitch.GetValue())
228     Вызывает Pitch.Reset()
229   Если (Yaw.IsSet() && R.Yaw != Yaw.GetValue())
229     Вызывает Yaw.Reset()
```

<a id="sym-1029236"></a>

## FSplinePointDetails::FSharedRotatorValue::HasMultipleValues

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 233 · function

```
bool FSplinePointDetails::FSharedRotatorValue::HasMultipleValues() const
```

AST · строки 233–236

```
235 Возвращает !Roll.IsSet() || !Pitch.IsSet() || !Yaw.IsSet()
```

<a id="sym-1029237"></a>

## FSplinePointDetails::IsEnabled

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 244 · function

```
EVisibility FSplinePointDetails::IsEnabled() const
```

AST · строки 244–244

```
244 Возвращает (SelectedKeys.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029238"></a>

## FSplinePointDetails::IsDisabled

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 245 · function

```
EVisibility FSplinePointDetails::IsDisabled() const
```

AST · строки 245–245

```
245 Возвращает (SelectedKeys.Num() == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1029239"></a>

## FSplinePointDetails::IsOnePointSelected

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 246 · function

```
bool FSplinePointDetails::IsOnePointSelected() const
```

AST · строки 246–246

```
246 Возвращает SelectedKeys.Num() == 1
```

<a id="sym-1029240"></a>

## FSplinePointDetails::ArePointsSelected

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 247 · function

```
bool FSplinePointDetails::ArePointsSelected() const
```

AST · строки 247–247

```
247 Возвращает (SelectedKeys.Num() > 0)
```

<a id="sym-1029241"></a>

## FSplinePointDetails::AreNoPointsSelected

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 248 · function

```
bool FSplinePointDetails::AreNoPointsSelected() const
```

AST · строки 248–248

```
248 Возвращает (SelectedKeys.Num() == 0)
```

<a id="sym-1029242"></a>

## FSplinePointDetails::CanSetInputKey

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 249 · prototype

```
bool FSplinePointDetails::CanSetInputKey() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029303)

<a id="sym-1029243"></a>

## FSplinePointDetails::GetInputKey

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 250 · function

```
TOptional<float> FSplinePointDetails::GetInputKey() const
```

AST · строки 250–250

```
250 Возвращает InputKey.Value
```

<a id="sym-1029244"></a>

## FSplinePointDetails::GetPositionX

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 251 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetPositionX() const
```

AST · строки 251–251

```
251 Возвращает Position.X
```

<a id="sym-1029245"></a>

## FSplinePointDetails::GetPositionY

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 252 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetPositionY() const
```

AST · строки 252–252

```
252 Возвращает Position.Y
```

<a id="sym-1029246"></a>

## FSplinePointDetails::GetPositionZ

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 253 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetPositionZ() const
```

AST · строки 253–253

```
253 Возвращает Position.Z
```

<a id="sym-1029247"></a>

## FSplinePointDetails::GetArriveTangentX

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 254 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetArriveTangentX() const
```

AST · строки 254–254

```
254 Возвращает ArriveTangent.X
```

<a id="sym-1029248"></a>

## FSplinePointDetails::GetArriveTangentY

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 255 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetArriveTangentY() const
```

AST · строки 255–255

```
255 Возвращает ArriveTangent.Y
```

<a id="sym-1029249"></a>

## FSplinePointDetails::GetArriveTangentZ

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 256 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetArriveTangentZ() const
```

AST · строки 256–256

```
256 Возвращает ArriveTangent.Z
```

<a id="sym-1029250"></a>

## FSplinePointDetails::GetLeaveTangentX

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 257 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetLeaveTangentX() const
```

AST · строки 257–257

```
257 Возвращает LeaveTangent.X
```

<a id="sym-1029251"></a>

## FSplinePointDetails::GetLeaveTangentY

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 258 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetLeaveTangentY() const
```

AST · строки 258–258

```
258 Возвращает LeaveTangent.Y
```

<a id="sym-1029252"></a>

## FSplinePointDetails::GetLeaveTangentZ

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 259 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetLeaveTangentZ() const
```

AST · строки 259–259

```
259 Возвращает LeaveTangent.Z
```

<a id="sym-1029253"></a>

## FSplinePointDetails::GetRotationRoll

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 260 · function

```
TOptional<FRotator::FReal> FSplinePointDetails::GetRotationRoll() const
```

AST · строки 260–260

```
260 Возвращает Rotation.Roll
```

<a id="sym-1029254"></a>

## FSplinePointDetails::GetRotationPitch

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 261 · function

```
TOptional<FRotator::FReal> FSplinePointDetails::GetRotationPitch() const
```

AST · строки 261–261

```
261 Возвращает Rotation.Pitch
```

<a id="sym-1029255"></a>

## FSplinePointDetails::GetRotationYaw

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 262 · function

```
TOptional<FRotator::FReal> FSplinePointDetails::GetRotationYaw() const
```

AST · строки 262–262

```
262 Возвращает Rotation.Yaw
```

<a id="sym-1029256"></a>

## FSplinePointDetails::GetScaleX

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 263 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetScaleX() const
```

AST · строки 263–263

```
263 Возвращает Scale.X
```

<a id="sym-1029257"></a>

## FSplinePointDetails::GetScaleY

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 264 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetScaleY() const
```

AST · строки 264–264

```
264 Возвращает Scale.Y
```

<a id="sym-1029258"></a>

## FSplinePointDetails::GetScaleZ

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 265 · function

```
TOptional<FVector::FReal> FSplinePointDetails::GetScaleZ() const
```

AST · строки 265–265

```
265 Возвращает Scale.Z
```

<a id="sym-1029259"></a>

## FSplinePointDetails::OnSetInputKey

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 266 · prototype

```
void FSplinePointDetails::OnSetInputKey(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029304)

<a id="sym-1029260"></a>

## FSplinePointDetails::OnSetPosition

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 267 · prototype

```
void FSplinePointDetails::OnSetPosition(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029305)

<a id="sym-1029261"></a>

## FSplinePointDetails::OnSetArriveTangent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 268 · prototype

```
void FSplinePointDetails::OnSetArriveTangent(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029306)

<a id="sym-1029262"></a>

## FSplinePointDetails::OnSetLeaveTangent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 269 · prototype

```
void FSplinePointDetails::OnSetLeaveTangent(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029307)

<a id="sym-1029263"></a>

## FSplinePointDetails::OnSetRotation

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 270 · prototype

```
void FSplinePointDetails::OnSetRotation(FRotator::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029308)

<a id="sym-1029264"></a>

## FSplinePointDetails::OnSetScale

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 271 · prototype

```
void FSplinePointDetails::OnSetScale(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029309)

<a id="sym-1029265"></a>

## FSplinePointDetails::GetPointType

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 272 · prototype

```
FText FSplinePointDetails::GetPointType() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029310)

<a id="sym-1029266"></a>

## FSplinePointDetails::OnSplinePointTypeChanged

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 273 · prototype

```
void FSplinePointDetails::OnSplinePointTypeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029311)

<a id="sym-1029267"></a>

## FSplinePointDetails::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 274 · prototype

```
TSharedRef<SWidget> FSplinePointDetails::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029317)

<a id="sym-1029268"></a>

## FSplinePointDetails::GenerateSplinePointSelectionControls

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 276 · prototype

```
void FSplinePointDetails::GenerateSplinePointSelectionControls(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029298)

<a id="sym-1029269"></a>

## FSplinePointDetails::OnSelectFirstLastSplinePoint

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 277 · prototype

```
FReply FSplinePointDetails::OnSelectFirstLastSplinePoint(bool bFirst)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029314)

<a id="sym-1029270"></a>

## FSplinePointDetails::OnSelectPrevNextSplinePoint

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 278 · prototype

```
FReply FSplinePointDetails::OnSelectPrevNextSplinePoint(bool bNext,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029315)

<a id="sym-1029271"></a>

## FSplinePointDetails::OnSelectAllSplinePoints

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 279 · prototype

```
FReply FSplinePointDetails::OnSelectAllSplinePoints()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029316)

<a id="sym-1029272"></a>

## FSplinePointDetails::GetSplineComponentToVisualize

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 281 · prototype

```
USplineComponent * FSplinePointDetails::GetSplineComponentToVisualize() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029313)

<a id="sym-1029273"></a>

## FSplinePointDetails::UpdateValues

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 283 · prototype

```
void FSplinePointDetails::UpdateValues()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029301)

<a id="sym-1029274"></a>

## FSplinePointDetails::BuildSplinePointPropertyLabel

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 295 · prototype

```
TSharedRef<SWidget> FSplinePointDetails::BuildSplinePointPropertyLabel(ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029318)

<a id="sym-1029275"></a>

## FSplinePointDetails::OnSetTransformEditingAbsolute

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 296 · prototype

```
void FSplinePointDetails::OnSetTransformEditingAbsolute(ESplinePointProperty SplinePointProp,bool bIsAbsolute)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029319)

<a id="sym-1029276"></a>

## FSplinePointDetails::IsTransformEditingAbsolute

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 297 · prototype

```
bool FSplinePointDetails::IsTransformEditingAbsolute(ESplinePointProperty SplinePointProperty) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029320)

<a id="sym-1029277"></a>

## FSplinePointDetails::IsTransformEditingRelative

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 298 · prototype

```
bool FSplinePointDetails::IsTransformEditingRelative(ESplinePointProperty SplinePointProperty) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029321)

<a id="sym-1029278"></a>

## FSplinePointDetails::GetSplinePointPropertyText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 299 · prototype

```
FText FSplinePointDetails::GetSplinePointPropertyText(ESplinePointProperty SplinePointProp) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029322)

<a id="sym-1029279"></a>

## FSplinePointDetails::SetSplinePointProperty

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 300 · prototype

```
void FSplinePointDetails::SetSplinePointProperty(ESplinePointProperty SplinePointProp,FVector3f NewValue,EAxisList::Type Axis,bool bCommitted)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029323)

<a id="sym-1029280"></a>

## FSplinePointDetails::CreateCopyAction

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 302 · prototype

```
FUIAction FSplinePointDetails::CreateCopyAction(ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029324)

<a id="sym-1029281"></a>

## FSplinePointDetails::CreatePasteAction

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 303 · prototype

```
FUIAction FSplinePointDetails::CreatePasteAction(ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029325)

<a id="sym-1029282"></a>

## FSplinePointDetails::OnCanCopy

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 305 · prototype

```
bool FSplinePointDetails::OnCanCopy(ESplinePointProperty SplinePointProp) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029326)

<a id="sym-1029283"></a>

## FSplinePointDetails::OnCopy

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 306 · prototype

```
void FSplinePointDetails::OnCopy(ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029327)

<a id="sym-1029284"></a>

## FSplinePointDetails::OnPaste

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 307 · prototype

```
void FSplinePointDetails::OnPaste(ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029328)

<a id="sym-1029285"></a>

## FSplinePointDetails::OnPasteFromText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 309 · prototype

```
void FSplinePointDetails::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029329)

<a id="sym-1029286"></a>

## FSplinePointDetails::PasteFromText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 310 · prototype

```
void FSplinePointDetails::PasteFromText(const FString & InTag,const FString & InText,ESplinePointProperty SplinePointProp)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029330)

<a id="sym-1029287"></a>

## FSplinePointDetails::OnBeginPositionSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 312 · prototype

```
void FSplinePointDetails::OnBeginPositionSlider()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029331)

<a id="sym-1029288"></a>

## FSplinePointDetails::OnBeginScaleSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 313 · prototype

```
void FSplinePointDetails::OnBeginScaleSlider()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029332)

<a id="sym-1029289"></a>

## FSplinePointDetails::OnEndSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 314 · prototype

```
void FSplinePointDetails::OnEndSlider(FVector::FReal)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029333)

<a id="sym-1029290"></a>

## FSplinePointDetails::ConvertToLUFEuler

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 316 · prototype

```
FVector FSplinePointDetails::ConvertToLUFEuler(const FQuat & RotationQuaternion) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029334)

<a id="sym-1029291"></a>

## FSplinePointDetails::ConvertFromLUFEuler

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 317 · prototype

```
FQuat FSplinePointDetails::ConvertFromLUFEuler(const FVector & RotationEuler) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029336)

<a id="sym-1029292"></a>

## FSplinePointDetails::TryAcquireDetailsInterface

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 331 · prototype

```
void FSplinePointDetails::TryAcquireDetailsInterface()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029294)

<a id="sym-1029293"></a>

## FSplinePointDetails::FSplinePointDetails

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 347 · function

```
FSplinePointDetails::FSplinePointDetails(USplineComponent * InOwningSplineComponent)
```

AST · строки 347–382

```
348 Инициализирует — : SplineComp(nullptr)
350 Перебор — for (const FName& Property : USplineComponent::GetSplinePropertyNames())
352   Вызывает SplineProperties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), Property))
355 Объявляет — const TArray<ESplinePointType::Type> EnabledSplinePointTypes = InOwningSplineComponent->GetEnabledSplinePointTypes();
357 Объявляет — UEnum* SplinePointTypeEnum = StaticEnum<ESplinePointType::Type>();
358 Вызывает check(SplinePointTypeEnum)
359 Цикл — for (int32 EnumIndex = 0; EnumIndex < SplinePointTypeEnum->NumEnums() - 1; ++EnumIndex)
361   Объявляет — const ESplinePointType::Type Value = static_cast<ESplinePointType::Type>(SplinePointTypeEnum->GetValueByIndex(EnumIndex));
362   Если (EnabledSplinePointTypes.Contains(Value))
364     Вызывает SplinePointTypes.Add(MakeShareable(new FString(SplinePointTypeEnum->GetNameStringByIndex(EnumIndex))))
368 Вызывает check(InOwningSplineComponent)
369 Если (InOwningSplineComponent->IsTemplate())
372   Записывает в SplineComp значение nullptr
373   Записывает в SplineCompArchetype значение InOwningSplineComponent
375 Иначе
377   Записывает в SplineComp значение InOwningSplineComponent
378   Записывает в SplineCompArchetype значение nullptr
381 Записывает в bAlreadyWarnedInvalidIndex значение false
```

<a id="sym-1029294"></a>

## FSplinePointDetails::TryAcquireDetailsInterface

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 384 · function

```
void FSplinePointDetails::TryAcquireDetailsInterface()
```

AST · строки 384–417

```
386 Если (!SplineComp && !SplineCompArchetype)
388   Завершает вызов без значения
391 Если (!SplineDetailsInterface)
393   Объявляет — ISplineDetailsProvider* FoundInterface = nullptr;
394   Перебор — for (ISplineDetailsProvider* Interface : IModularFeatures::Get().GetModularFeatureImplementations<ISplineDetailsProvider>( ISplineDetailsProvider::GetModularFeatureName()))
397     Если (Interface && Interface->ShouldUseForSpline(SplineComp ? SplineComp : SplineCompArchetype))
399       Записывает в FoundInterface значение Interface
403   Если (FoundInterface)
405     Записывает в SplineDetailsInterface значение FoundInterface
407     Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddSPLambda(this, [this](const FName& Type, class IModularFeature* ModularFeature) { if (SplineDetailsInterface == ModularFeature) { SplineDetailsInterface = nullptr; IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this); } })
```

<a id="sym-1029295"></a>

## FSplinePointDetails::TryAcquireDetailsInterface::__anon9ad1d3280102

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 408 · function

```
FSplinePointDetails::TryAcquireDetailsInterface::__anon9ad1d3280102(const FName& Type, class IModularFeature* ModularFeature)
```

Лямбда AST · строки 408–414

```
407 Захват лямбды — [this]
409 Если (SplineDetailsInterface == ModularFeature)
411   Записывает в SplineDetailsInterface значение nullptr
412   Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-1029296"></a>

## FSplinePointDetails::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 419 · function

```
void FSplinePointDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 419–422

```
421 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1029297"></a>

## FSplinePointDetails::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 424 · function

```
void FSplinePointDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-1029298"></a>

## FSplinePointDetails::GenerateSplinePointSelectionControls

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 428 · function

```
void FSplinePointDetails::GenerateSplinePointSelectionControls(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 428–540

```
430 Объявляет — FMargin ButtonPadding(2.f, 0.f);
432 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("SelectSplinePoints", "Select Spline Points")) .RowTag("SelectSplinePoints") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SelectSplinePoints", "Select Spline Points")) ] .ValueContent() .VAlign(VAlign_Fill) .MaxDesiredWidth(170.f) .MinDesiredWidth(170.f) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectFirst") .ContentPadding(2.0f) .ToolTipText(LOCTEXT("SelectFirstSplinePointToolTip", "Select first spline point.")) .OnClicked(this, &FSplinePointDetails::OnSelectFirstLastSplinePoint, true) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.AddPrev") .ContentPadding(2.f) .ToolTipText(LOCTEXT("SelectAddPrevSplinePointToolTip", "Add previous spline point to current selection.")) .OnClicked(this, &FSplinePointDetails::OnSelectPrevNextSplinePoint, false, true) .IsEnabled(this, &FSplinePointDetails::ArePointsSelected) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectPrev") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SelectPrevSplinePointToolTip", "Select previous spline point.")) .OnClicked(this, &FSplinePointDetails::OnSelectPrevNextSplinePoint, false, false) .IsEnabled(this, &FSplinePointDetails::ArePointsSelected) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectAll") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SelectAllSplinePointToolTip", "Select all spline points.")) .OnClicked(this, &FSplinePointDetails::OnSelectAllSplinePoints) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectNext") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SelectNextSplinePointToolTip", "Select next spline point.")) .OnClicked(this, &FSplinePointDetails::OnSelectPrevNextSplinePoint, true, false) .IsEnabled(this, &FSplinePointDetails::ArePointsSelected) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.AddNext") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SelectAddNextSplinePointToolTip", "Add next spline point to current selection.")) .OnClicked(this, &FSplinePointDetails::OnSelectPrevNextSplinePoint, true, true) .IsEnabled(this, &FSplinePointDetails::ArePointsSelected) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectLast") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("SelectLastSplinePointToolTip", "Select last spline point.")) .OnClicked(this, &FSplinePointDetails::OnSelectFirstLastSplinePoint, false) ] ]
```

<a id="sym-1029299"></a>

## FSplinePointDetails::GenerateChildContent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 542 · function

```
void FSplinePointDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 542–871

```
545 Вызывает GenerateSplinePointSelectionControls(ChildrenBuilder)
548 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("NoneSelected", "None selected")) .RowTag(TEXT("NoneSelected")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsDisabled)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoPointsSelected", "No spline points are selected.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
562 Если (!SplineComp)
564   Завершает вызов без значения
567 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("InputKey", "Input Key")) .RowTag(TEXT("InputKey")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InputKey", "Input Key")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .IsEnabled(TAttribute<bool>(this, &FSplinePointDetails::CanSetInputKey)) .Value(this, &FSplinePointDetails::GetInputKey) .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FSplinePointDetails::OnSetInputKey) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
590 Объявляет — IDetailCategoryBuilder& ParentCategory = ChildrenBuilder.GetParentCategory();
591 Объявляет — TSharedPtr<FOnPasteFromText> PasteFromTextDelegate = ParentCategory.OnPasteFromText();
592 Объявляет — const bool bUsePasteFromText = PasteFromTextDelegate.IsValid();
595 Если (SplineComp->AllowsSpinePointLocationEditing())
597   Вызывает PasteFromTextDelegate->AddSP(this, &FSplinePointDetails::OnPasteFromText, ESplinePointProperty::Location)
599   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Location", "Location")) .RowTag(TEXT("Location")) .CopyAction(CreateCopyAction(ESplinePointProperty::Location)) .PasteAction(CreatePasteAction(ESplinePointProperty::Location)) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ BuildSplinePointPropertyLabel(ESplinePointProperty::Location) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FSplinePointDetails::GetPositionX) .Y(this, &FSplinePointDetails::GetPositionY) .Z(this, &FSplinePointDetails::GetPositionZ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .AllowSpin(true) .bColorAxisLabels(true) .SpinDelta(1.f) .OnXChanged(this, &FSplinePointDetails::OnSetPosition, ETextCommit::Default, EAxis::X) .OnYChanged(this, &FSplinePointDetails::OnSetPosition, ETextCommit::Default, EAxis::Y) .OnZChanged(this, &FSplinePointDetails::OnSetPosition, ETextCommit::Default, EAxis::Z) .OnXCommitted(this, &FSplinePointDetails::OnSetPosition, EAxis::X) .OnYCommitted(this, &FSplinePointDetails::OnSetPosition, EAxis::Y) .OnZCommitted(this, &FSplinePointDetails::OnSetPosition, EAxis::Z) .OnBeginSliderMovement(this, &FSplinePointDetails::OnBeginPositionSlider) .OnEndSliderMovement(this, &FSplinePointDetails::OnEndSlider) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
638 Если (SplineComp->AllowsSplinePointRotationEditing())
640   Объявляет — TSharedPtr<INumericTypeInterface<FRotator::FReal>> TypeInterface = MakeShareable(FUnitConversion::Settings().ShouldDisplayUnits() ? new TNumericUnitTypeInterface<FRotator::FReal>(EUnit::Degrees) : new TDefaultNumericTypeInterface<FRotator::FReal>());
641   Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
643     Вызывает TypeInterface->SetMaxFractionalDigits(3)
644     Вызывает TypeInterface->SetIndicateNearlyInteger(false)
647   Вызывает PasteFromTextDelegate->AddSP(this, &FSplinePointDetails::OnPasteFromText, ESplinePointProperty::Rotation)
649   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Rotation", "Rotation")) .RowTag(TEXT("Rotation")) .CopyAction(CreateCopyAction(ESplinePointProperty::Rotation)) .PasteAction(CreatePasteAction(ESplinePointProperty::Rotation)) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ BuildSplinePointPropertyLabel(ESplinePointProperty::Rotation) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericRotatorInputBox<FRotator::FReal>) .AllowSpin(false) .Roll(this, &FSplinePointDetails::GetRotationRoll) .Pitch(this, &FSplinePointDetails::GetRotationPitch) .Yaw(this, &FSplinePointDetails::GetRotationYaw) .RollDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Forward)) .PitchDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Left)) .YawDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Up)) .bColorAxisLabels(true) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .OnRollCommitted(this, &FSplinePointDetails::OnSetRotation, EAxis::X) .OnPitchCommitted(this, &FSplinePointDetails::OnSetRotation, EAxis::Y) .OnYawCommitted(this, &FSplinePointDetails::OnSetRotation, EAxis::Z) .Font(IDetailLayoutBuilder::GetDetailFont()) .TypeInterface(TypeInterface) ]
683 Если (SplineComp->AllowsSplinePointScaleEditing())
685   Вызывает PasteFromTextDelegate->AddSP(this, &FSplinePointDetails::OnPasteFromText, ESplinePointProperty::Scale)
687   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Scale", "Scale")) .RowTag(TEXT("Scale")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .CopyAction(CreateCopyAction(ESplinePointProperty::Scale)) .PasteAction(CreatePasteAction(ESplinePointProperty::Scale)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ScaleLabel", "Scale")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FSplinePointDetails::GetScaleX) .Y(this, &FSplinePointDetails::GetScaleY) .Z(this, &FSplinePointDetails::GetScaleZ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .AllowSpin(true) .bColorAxisLabels(true) .OnXChanged(this, &FSplinePointDetails::OnSetScale, ETextCommit::Default, EAxis::X) .OnYChanged(this, &FSplinePointDetails::OnSetScale, ETextCommit::Default, EAxis::Y) .OnZChanged(this, &FSplinePointDetails::OnSetScale, ETextCommit::Default, EAxis::Z) .OnXCommitted(this, &FSplinePointDetails::OnSetScale, EAxis::X) .OnYCommitted(this, &FSplinePointDetails::OnSetScale, EAxis::Y) .OnZCommitted(this, &FSplinePointDetails::OnSetScale, EAxis::Z) .OnBeginSliderMovement(this, &FSplinePointDetails::OnBeginScaleSlider) .OnEndSliderMovement(this, &FSplinePointDetails::OnEndSlider) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
727 Объявляет — TSharedPtr<INumericTypeInterface<FRotator::FReal>> TypeInterface = MakeShareable(new TDefaultNumericTypeInterface<FRotator::FReal>());
728 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
730   Вызывает TypeInterface->SetMaxFractionalDigits(3)
731   Вызывает TypeInterface->SetIndicateNearlyInteger(false)
735 Если (SplineComp->AllowsSplinePointArriveTangentEditing())
737   Вызывает PasteFromTextDelegate->AddSP(this, &FSplinePointDetails::OnPasteFromText, ESplinePointProperty::ArriveTangent)
739   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("ArriveTangent", "Arrive Tangent")) .RowTag(TEXT("ArriveTangent")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .CopyAction(CreateCopyAction(ESplinePointProperty::ArriveTangent)) .PasteAction(CreatePasteAction(ESplinePointProperty::ArriveTangent)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ArriveTangent", "Arrive Tangent")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("ArriveTangent_Tooltip", "Incoming tangent. Note that the size shown in viewport " "is controlled by Spline Tangent Scale in editor preferences (and hidden if 0). Only allowed to " "differ from Leave Tangent if Allow Discontinuous Spline is true.")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FSplinePointDetails::GetArriveTangentX) .Y(this, &FSplinePointDetails::GetArriveTangentY) .Z(this, &FSplinePointDetails::GetArriveTangentZ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .AllowSpin(false) .bColorAxisLabels(false) .OnXCommitted(this, &FSplinePointDetails::OnSetArriveTangent, EAxis::X) .OnYCommitted(this, &FSplinePointDetails::OnSetArriveTangent, EAxis::Y) .OnZCommitted(this, &FSplinePointDetails::OnSetArriveTangent, EAxis::Z) .TypeInterface(TypeInterface) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
778 Если (SplineComp->AllowsSplinePointLeaveTangentEditing())
780   Вызывает PasteFromTextDelegate->AddSP(this, &FSplinePointDetails::OnPasteFromText, ESplinePointProperty::LeaveTangent)
782   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LeaveTangent", "Leave Tangent")) .RowTag(TEXT("LeaveTangent")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .CopyAction(CreateCopyAction(ESplinePointProperty::LeaveTangent)) .PasteAction(CreatePasteAction(ESplinePointProperty::LeaveTangent)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LeaveTangent", "Leave Tangent")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("LeaveTangent_Tooltip", "Outgoing tangent. Note that the size shown in viewport " "is controlled by Spline Tangent Scale in editor preferences (and hidden if 0).")) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FSplinePointDetails::GetLeaveTangentX) .Y(this, &FSplinePointDetails::GetLeaveTangentY) .Z(this, &FSplinePointDetails::GetLeaveTangentZ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .AllowSpin(false) .bColorAxisLabels(false) .OnXCommitted(this, &FSplinePointDetails::OnSetLeaveTangent, EAxis::X) .OnYCommitted(this, &FSplinePointDetails::OnSetLeaveTangent, EAxis::Y) .OnZCommitted(this, &FSplinePointDetails::OnSetLeaveTangent, EAxis::Z) .TypeInterface(TypeInterface) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
821 Если (SplineComp->GetEnabledSplinePointTypes().Num() > 1)
823   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Type", "Type")) .RowTag(TEXT("Type")) .Visibility(TAttribute<EVisibility>(this, &FSplinePointDetails::IsEnabled)) .CopyAction(CreateCopyAction(ESplinePointProperty::Type)) .PasteAction(CreatePasteAction(ESplinePointProperty::Type)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Type", "Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&SplinePointTypes) .OnGenerateWidget(this, &FSplinePointDetails::OnGenerateComboWidget) .OnSelectionChanged(this, &FSplinePointDetails::OnSplinePointTypeChanged) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSplinePointDetails::GetPointType) ] ]
852 Вызывает TryAcquireDetailsInterface()
853 Если (SplineDetailsInterface && SplineDetailsInterface->GetSelectedKeys().Num() > 0)
855   Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
857     Если (ClassIterator->IsChildOf(USplineMetadataDetailsFactoryBase::StaticClass()) && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
859       Объявляет — USplineMetadataDetailsFactoryBase* Factory = ClassIterator->GetDefaultObject<USplineMetadataDetailsFactoryBase>();
860       Объявляет — const USplineMetadata* SplineMetadata = SplineComp->GetSplinePointsMetadata();
861       Если (SplineMetadata && SplineMetadata->GetClass() == Factory->GetMetadataClass())
863         Записывает в SplineMetaDataDetails значение Factory->Create()
864         Объявляет — IDetailGroup& Group = ChildrenBuilder.AddGroup(SplineMetaDataDetails->GetName(), SplineMetaDataDetails->GetDisplayName());
865         Вызывает SplineMetaDataDetails->GenerateChildContent(Group)
866         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1029300"></a>

## FSplinePointDetails::Tick

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 873 · function

```
void FSplinePointDetails::Tick(float DeltaTime)
```

Передаёт управление UpdateValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 873–876

```
875 Вызывает UpdateValues()
```

<a id="sym-1029301"></a>

## FSplinePointDetails::UpdateValues

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 878 · function

```
void FSplinePointDetails::UpdateValues()
```

AST · строки 878–992

```
880 Вызывает TryAcquireDetailsInterface()
884 Если (SplineCompArchetype)
886   Объявляет — USplineComponent* EditedSplineComp = SplineDetailsInterface ? SplineDetailsInterface->GetEditedSplineComponent() : nullptr;
888   Если (!EditedSplineComp || (EditedSplineComp->GetArchetype() != SplineCompArchetype))
890     Завершает вызов без значения
893   Записывает в SplineComp значение EditedSplineComp
896 Если (!SplineComp || !SplineDetailsInterface)
898   Завершает вызов без значения
901 Объявляет — bool bNeedsRebuild = false;
902 Объявляет — const TSet<int32>& NewSelectedKeys = SplineDetailsInterface->GetSelectedKeys();
904 Если (NewSelectedKeys.Num() != SelectedKeys.Num())
906   Записывает в bNeedsRebuild значение true
908 Записывает в SelectedKeys значение NewSelectedKeys
912 Вызывает InputKey.Reset()
913 Вызывает Position.Reset()
914 Вызывает ArriveTangent.Reset()
915 Вызывает LeaveTangent.Reset()
916 Вызывает Rotation.Reset()
917 Вызывает Scale.Reset()
918 Вызывает PointType.Reset()
921 Если (SelectedKeys.Num() > 0)
923   Объявляет — bool bValidIndices = true;
924   Перебор — for (int32 Index : SelectedKeys)
926     Если (Index < 0 || Index >= SplineComp->GetNumberOfSplinePoints())
928       Записывает в bValidIndices значение false
929       Если (!bAlreadyWarnedInvalidIndex)
931         Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Spline component details selected keys contains invalid index %d for spline %ls with %d points", Index, *SplineComp->GetPathName(), SplineComp->GetNumberOfSplinePoints())
935         Записывает в bAlreadyWarnedInvalidIndex значение true
937       Выходит из ближайшего цикла или switch — break;
941   Если (bValidIndices)
943     Перебор — for (int32 Index : SelectedKeys)
947       Вызывает InputKey.Add(SplineComp->GetInputKeyValueAtSplinePoint(Index))
949       Объявляет — FVector SelectedSplinePointLocation = SplineComp->GetLocationAtSplinePoint(Index, bEditingLocationAbsolute ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local);
951       Объявляет — FQuat SelectedSplinePointQuaternion = SplineComp->GetQuaternionAtSplinePoint(Index, bEditingRotationAbsolute ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local);
953       Вызывает Scale.Add(SplineComp->GetScaleAtSplinePoint(Index))
955       Объявляет — FVector SelectedPointArriveTangent = SplineComp->GetArriveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local);
956       Объявляет — FVector SelectedPointLeaveTangent = SplineComp->GetLeaveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local);
958       Вызывает PointType.Add(SplineComp->GetSplinePointType(Index))
960       Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
962         Записывает в SelectedSplinePointLocation.Y значение -SelectedSplinePointLocation.Y
964         Записывает в SelectedPointArriveTangent.Y значение -SelectedPointArriveTangent.Y
966         Записывает в SelectedPointLeaveTangent.Y значение -SelectedPointLeaveTangent.Y
968         Объявляет — FVector SelectedSplinePointEuler = ConvertToLUFEuler(SelectedSplinePointQuaternion);
969         Вызывает Rotation.Add(FRotator(SelectedSplinePointEuler.X, SelectedSplinePointEuler.Y, SelectedSplinePointEuler.Z))
971       Иначе
973         Вызывает Rotation.Add(SelectedSplinePointQuaternion.Rotator())
976       Вызывает Position.Add(SelectedSplinePointLocation)
977       Вызывает ArriveTangent.Add(SelectedPointArriveTangent)
978       Вызывает LeaveTangent.Add(SelectedPointLeaveTangent)
981     Если (SplineMetaDataDetails)
983       Вызывает SplineMetaDataDetails->Update(SplineComp, SelectedKeys)
988 Если (bNeedsRebuild)
990   Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1029302"></a>

## FSplinePointDetails::GetName

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 994 · function

```
FName FSplinePointDetails::GetName() const
```

AST · строки 994–998

```
996 Объявляет — static const FName Name("SplinePointDetails");
997 Возвращает Name
```

<a id="sym-1029303"></a>

## FSplinePointDetails::CanSetInputKey

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1000 · function

```
bool FSplinePointDetails::CanSetInputKey() const
```

AST · строки 1000–1008

```
1002 Если (!SplineComp)
1004   Возвращает false
1007 Возвращает IsOnePointSelected()
```

<a id="sym-1029304"></a>

## FSplinePointDetails::OnSetInputKey

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1010 · function

```
void FSplinePointDetails::OnSetInputKey(float NewValue,ETextCommit::Type CommitInfo)
```

AST с фрагментами · строки 1010–1083

```
1012 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TryAcquireDetailsInterface();
1015 Если ((CommitInfo != ETextCommit::OnEnter && CommitInfo != ETextCommit::OnUserMovedFocus) || !SplineComp || !SplineDetailsInterface)
1017   Завершает вызов без значения
1020 Вызывает check(SelectedKeys.Num() == 1)
1021 Объявляет — const int32 Index = *SelectedKeys.CreateConstIterator();
1023 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1025 Объявляет — bool bModifyOtherPoints = false;
1026 Если ((Index > 0 && NewValue <= SplineComp->GetInputKeyValueAtSplinePoint(Index - 1)) || (Index < NumPoints - 1 && NewValue >= SplineComp->GetInputKeyValueAtSplinePoint(Index + 1)))
1029   Объявляет — const FText Title(LOCTEXT("InputKeyTitle", "Input key out of range"));
1030   Объявляет — const FText Message(LOCTEXT("InputKeyMessage", "Spline input keys must be numerically ascending. Would you like to modify other input keys in the spline in order to be able to set this value?"));
1033   Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Title) == EAppReturnType::No)
1035     Завершает вызов без значения
1038   Записывает в bModifyOtherPoints значение true
1043 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointInputKey", "Set spline point input key"));
1045 Вызывает SplineComp->Modify()
1047 Если (bModifyOtherPoints)
1050   Если (Index > 0 && NewValue <= SplineComp->GetInputKeyValueAtSplinePoint(Index - 1))
1052     Объявляет — float Delta = (NewValue - SplineComp->GetInputKeyValueAtSplinePoint(Index));
1053     Цикл — for (int32 PrevIndex = 0; PrevIndex < Index; PrevIndex++)
1055       Вызывает SplineComp->SetInputKeyValueAtSplinePoint(PrevIndex, SplineComp->GetInputKeyValueAtSplinePoint(PrevIndex) + Delta, false)
1058   Иначе
1058     Если (Index < NumPoints - 1 && NewValue >= SplineComp->GetInputKeyValueAtSplinePoint(Index + 1))
1060       Объявляет — float Delta = (NewValue - SplineComp->GetInputKeyValueAtSplinePoint(Index));
1061       Цикл — for (int32 NextIndex = NumPoints - 1; NextIndex >= Index + 1; NextIndex--)
1063         Вызывает SplineComp->SetInputKeyValueAtSplinePoint(NextIndex, SplineComp->GetInputKeyValueAtSplinePoint(NextIndex) + Delta, false)
1068 Вызывает SplineComp->SetInputKeyValueAtSplinePoint(Index, NewValue, false)
1071 Вызывает SplineComp->UpdateSpline()
1072 Записывает в SplineComp->bSplineHasBeenEdited значение true
1073 Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties)
1074 Если (AActor* Owner = SplineComp->GetOwner())
1076   Вызывает Owner->PostEditMove(true)
1078 Вызывает UpdateValues()
1080 Вызывает GEditor->RedrawLevelEditingViewports(true)
1082 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1029305"></a>

## FSplinePointDetails::OnSetPosition

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1085 · function

```
void FSplinePointDetails::OnSetPosition(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 1085–1130

```
1087 Вызывает TryAcquireDetailsInterface()
1089 Если (!SplineComp || !SplineDetailsInterface)
1091   Завершает вызов без значения
1096 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointPosition", "Set spline point position"), !bInSliderTransaction);
1097 Вызывает SplineComp->Modify()
1099 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1101 Перебор — for (int32 Index : SelectedKeys)
1103   Если (Index < 0 || Index >= NumPoints)
1105     Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point location: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1107     Переходит к следующей итерации — continue;
1110   Объявляет — const ESplineCoordinateSpace::Type SplineCoordinateSpace = bEditingLocationAbsolute ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local;
1111   Объявляет — FVector PointPosition = SplineComp->GetLocationAtSplinePoint(Index, SplineCoordinateSpace);
1112   Вызывает PointPosition.SetComponentForAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && Axis == EAxis::Type::Y ? -NewValue : NewValue)
1113   Вызывает SplineComp->SetLocationAtSplinePoint(Index, PointPosition, SplineCoordinateSpace, false)
1117 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
1119   Вызывает SplineComp->UpdateSpline()
1120   Записывает в SplineComp->bSplineHasBeenEdited значение true
1121   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
1122   Если (AActor* Owner = SplineComp->GetOwner())
1124     Вызывает Owner->PostEditMove(true)
1126   Вызывает UpdateValues()
1129 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029306"></a>

## FSplinePointDetails::OnSetArriveTangent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1132 · function

```
void FSplinePointDetails::OnSetArriveTangent(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 1132–1179

```
1134 Вызывает TryAcquireDetailsInterface()
1136 Если (!SplineComp || !SplineDetailsInterface)
1138   Завершает вызов без значения
1143 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointTangent", "Set spline point tangent"));
1144 Вызывает SplineComp->Modify()
1146 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1148 Перебор — for (int32 Index : SelectedKeys)
1150   Если (Index < 0 || Index >= NumPoints)
1152     Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point arrive tangent: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1154     Переходит к следующей итерации — continue;
1157   Объявляет — FVector LocalArriveTangent = SplineComp->GetArriveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local);
1158   Вызывает LocalArriveTangent.SetComponentForAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && Axis == EAxis::Type::Y ? -NewValue : NewValue)
1159   Объявляет — FVector LocalLeaveTangent = SplineComp->bAllowDiscontinuousSpline ? SplineComp->GetLeaveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local) : LocalArriveTangent;
1161   Вызывает SplineComp->SetTangentsAtSplinePoint(Index, LocalArriveTangent, LocalLeaveTangent, ESplineCoordinateSpace::Local, false)
1166 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
1168   Вызывает SplineComp->UpdateSpline()
1169   Записывает в SplineComp->bSplineHasBeenEdited значение true
1170   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
1171   Если (AActor* Owner = SplineComp->GetOwner())
1173     Вызывает Owner->PostEditMove(true)
1175   Вызывает UpdateValues()
1178 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029307"></a>

## FSplinePointDetails::OnSetLeaveTangent

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1181 · function

```
void FSplinePointDetails::OnSetLeaveTangent(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 1181–1227

```
1183 Вызывает TryAcquireDetailsInterface()
1185 Если (!SplineComp || !SplineDetailsInterface)
1187   Завершает вызов без значения
1192 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointTangent", "Set spline point tangent"));
1193 Вызывает SplineComp->Modify()
1195 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1197 Перебор — for (int32 Index : SelectedKeys)
1199   Если (Index < 0 || Index >= NumPoints)
1201     Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point leave tangent: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1203     Переходит к следующей итерации — continue;
1206   Объявляет — FVector LocalLeaveTangent = SplineComp->GetLeaveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local);
1207   Вызывает LocalLeaveTangent.SetComponentForAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && Axis == EAxis::Type::Y ? -NewValue : NewValue)
1208   Объявляет — FVector LocalArriveTangent = SplineComp->bAllowDiscontinuousSpline ? SplineComp->GetArriveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local) : LocalLeaveTangent;
1210   Вызывает SplineComp->SetTangentsAtSplinePoint(Index, LocalArriveTangent, LocalLeaveTangent, ESplineCoordinateSpace::Local, false)
1214 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
1216   Вызывает SplineComp->UpdateSpline()
1217   Записывает в SplineComp->bSplineHasBeenEdited значение true
1218   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
1219   Если (AActor* Owner = SplineComp->GetOwner())
1221     Вызывает Owner->PostEditMove(true)
1223   Вызывает UpdateValues()
1226 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029308"></a>

## FSplinePointDetails::OnSetRotation

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1229 · function

```
void FSplinePointDetails::OnSetRotation(FRotator::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 1229–1340

```
1231 Вызывает TryAcquireDetailsInterface()
1233 Если (!SplineComp || !SplineDetailsInterface)
1235   Завершает вызов без значения
1238 Объявляет — FQuat NewRotationRelative;
1241 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointRotation", "Set spline point rotation"));
1242 Вызывает SplineComp->Modify()
1244 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1246 Объявляет — FQuat SplineComponentRotation = SplineComp->GetComponentQuat();
1247 Перебор — for (int32 Index : SelectedKeys)
1249   Если (Index < 0 || Index >= NumPoints)
1251     Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point rotation: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1253     Переходит к следующей итерации — continue;
1256   Объявляет — const FQuat CurrentRotationRelative = SplineComp->GetQuaternionAtSplinePoint(Index, ESplineCoordinateSpace::Local);
1258   Если (bEditingRotationAbsolute)
1260     Объявляет — FQuat CurrentAbsoluteRot = SplineComponentRotation * CurrentRotationRelative;
1262     Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
1264       Объявляет — FVector CurrentComponentValue = ConvertToLUFEuler(CurrentAbsoluteRot);
1266       Выбор ветви — switch (Axis)
1268         Ветка EAxis::X
1268           Записывает в CurrentComponentValue.Z значение NewValue
1268           Выходит из ближайшего цикла или switch — break;
1269         Ветка EAxis::Y
1269           Записывает в CurrentComponentValue.X значение NewValue
1269           Выходит из ближайшего цикла или switch — break;
1270         Ветка EAxis::Z
1270           Записывает в CurrentComponentValue.Y значение NewValue
1270           Выходит из ближайшего цикла или switch — break;
1273       Записывает в CurrentAbsoluteRot значение ConvertFromLUFEuler(CurrentComponentValue)
1275     Иначе
1277       Объявляет — FRotator CurrentComponentValue = (SplineComponentRotation * CurrentRotationRelative).Rotator();
1279       Выбор ветви — switch (Axis)
1281         Ветка EAxis::X
1281           Записывает в CurrentComponentValue.Roll значение NewValue
1281           Выходит из ближайшего цикла или switch — break;
1282         Ветка EAxis::Y
1282           Записывает в CurrentComponentValue.Pitch значение NewValue
1282           Выходит из ближайшего цикла или switch — break;
1283         Ветка EAxis::Z
1283           Записывает в CurrentComponentValue.Yaw значение NewValue
1283           Выходит из ближайшего цикла или switch — break;
1286       Записывает в CurrentAbsoluteRot значение CurrentComponentValue.Quaternion()
1289     Записывает в NewRotationRelative значение SplineComponentRotation.Inverse() * CurrentAbsoluteRot
1291   Иначе
1294     Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
1296       Объявляет — FVector CurrentComponentValue = ConvertToLUFEuler(CurrentRotationRelative);
1298       Выбор ветви — switch (Axis)
1300         Ветка EAxis::X
1300           Записывает в CurrentComponentValue.Z значение NewValue
1300           Выходит из ближайшего цикла или switch — break;
1301         Ветка EAxis::Y
1301           Записывает в CurrentComponentValue.X значение NewValue
1301           Выходит из ближайшего цикла или switch — break;
1302         Ветка EAxis::Z
1302           Записывает в CurrentComponentValue.Y значение NewValue
1302           Выходит из ближайшего цикла или switch — break;
1305       Записывает в NewRotationRelative значение ConvertFromLUFEuler(CurrentComponentValue)
1307     Иначе
1309       Объявляет — FRotator NewRotationRotator(CurrentRotationRelative);
1311       Выбор ветви — switch (Axis)
1313         Ветка EAxis::X
1313           Записывает в NewRotationRotator.Roll значение NewValue
1313           Выходит из ближайшего цикла или switch — break;
1314         Ветка EAxis::Y
1314           Записывает в NewRotationRotator.Pitch значение NewValue
1314           Выходит из ближайшего цикла или switch — break;
1315         Ветка EAxis::Z
1315           Записывает в NewRotationRotator.Yaw значение NewValue
1315           Выходит из ближайшего цикла или switch — break;
1318       Записывает в NewRotationRelative значение NewRotationRotator.Quaternion()
1322   Вызывает SplineComp->SetQuaternionAtSplinePoint(Index, NewRotationRelative, ESplineCoordinateSpace::Local)
1326 Вызывает SplineDetailsInterface->SetCachedRotation(NewRotationRelative)
1328 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
1330   Вызывает SplineComp->UpdateSpline()
1331   Записывает в SplineComp->bSplineHasBeenEdited значение true
1332   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
1333   Если (AActor* Owner = SplineComp->GetOwner())
1335     Вызывает Owner->PostEditMove(true)
1337   Вызывает UpdateValues()
1339 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029309"></a>

## FSplinePointDetails::OnSetScale

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1342 · function

```
void FSplinePointDetails::OnSetScale(FVector::FReal NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 1342–1386

```
1344 Вызывает TryAcquireDetailsInterface()
1346 Если (!SplineComp || !SplineDetailsInterface)
1348   Завершает вызов без значения
1353 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointScale", "Set spline point scale"));
1354 Вызывает SplineComp->Modify()
1356 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1358 Перебор — for (int32 Index : SelectedKeys)
1360   Если (Index < 0 || Index >= NumPoints)
1362     Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point scale: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1364     Переходит к следующей итерации — continue;
1367   Объявляет — FVector PointScale = SplineComp->GetScaleAtSplinePoint(Index);
1368   Вызывает PointScale.SetComponentForAxis(Axis, NewValue)
1369   Вызывает SplineComp->SetScaleAtSplinePoint(Index, PointScale, false)
1373 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
1375   Вызывает SplineComp->UpdateSpline()
1376   Записывает в SplineComp->bSplineHasBeenEdited значение true
1377   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
1378   Если (AActor* Owner = SplineComp->GetOwner())
1380     Вызывает Owner->PostEditMove(true)
1382   Вызывает UpdateValues()
1385 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029310"></a>

## FSplinePointDetails::GetPointType

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1388 · function

```
FText FSplinePointDetails::GetPointType() const
```

AST · строки 1388–1398

```
1390 Если (PointType.Value.IsSet())
1392   Объявляет — const UEnum* SplinePointTypeEnum = StaticEnum<ESplinePointType::Type>();
1393   Вызывает check(SplinePointTypeEnum)
1394   Возвращает SplinePointTypeEnum->GetDisplayNameTextByValue(PointType.Value.GetValue())
1397 Возвращает LOCTEXT("MultipleTypes", "Multiple Types")
```

<a id="sym-1029311"></a>

## FSplinePointDetails::OnSplinePointTypeChanged

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1400 · function

```
void FSplinePointDetails::OnSplinePointTypeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1400–1458

```
1402 Вызывает TryAcquireDetailsInterface()
1404 Если (!SplineComp || !SplineDetailsInterface)
1406   Завершает вызов без значения
1409 Объявляет — bool bWasModified = false;
1412 Объявляет — EInterpCurveMode Mode = CIM_Unknown;
1413 Если (NewValue.IsValid() && SplinePointTypes.ContainsByPredicate([&NewValue](const TSharedPtr<FString>& InSplinePointType) { return (*InSplinePointType == *NewValue); }))
1415   Объявляет — const UEnum* SplinePointTypeEnum = StaticEnum<ESplinePointType::Type>();
1416   Вызывает check(SplinePointTypeEnum)
1417   Объявляет — const int64 SplinePointType = SplinePointTypeEnum->GetValueByNameString(*NewValue);
1419   Записывает в Mode значение ConvertSplinePointTypeToInterpCurveMode(static_cast<ESplinePointType::Type>(SplinePointType))
1420   Вызывает check(Mode != CIM_Unknown)
1422   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointType", "Set spline point type"));
1423   Вызывает SplineComp->Modify()
1425   Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1427   Перебор — for (int32 Index : SelectedKeys)
1429     Если (Index < 0 || Index >= NumPoints)
1431       Вызывает UE_LOGF(LogSplineComponentDetails, Error, "Set spline point type: invalid index %d in selected points for spline component %ls which contains %d spline points.", Index, *SplineComp->GetPathName(), NumPoints)
1433       Переходит к следующей итерации — continue;
1436     Если (SplineComp->GetSplinePointType(Index) != ConvertInterpCurveModeToSplinePointType(Mode))
1438       Вызывает SplineComp->SetSplinePointType(Index, ConvertInterpCurveModeToSplinePointType(Mode), false)
1439       Записывает в bWasModified значение true
1445 Если (bWasModified)
1447   Вызывает SplineComp->UpdateSpline()
1448   Записывает в SplineComp->bSplineHasBeenEdited значение true
1449   Вызывает FComponentVisualizer::NotifyPropertiesModified(SplineComp, SplineProperties)
1450   Если (AActor* Owner = SplineComp->GetOwner())
1452     Вызывает Owner->PostEditMove(true)
1454   Вызывает UpdateValues()
1456   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1029312"></a>

## FSplinePointDetails::OnSplinePointTypeChanged::__anon9ad1d3280202

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1413 · function

```
FSplinePointDetails::OnSplinePointTypeChanged::__anon9ad1d3280202(const TSharedPtr<FString>& InSplinePointType)
```

Лямбда AST · строки 1413–1413

```
1413 Захват лямбды — [&NewValue]
1413 Возвращает (*InSplinePointType == *NewValue)
```

<a id="sym-1029313"></a>

## FSplinePointDetails::GetSplineComponentToVisualize

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1460 · function

```
USplineComponent * FSplinePointDetails::GetSplineComponentToVisualize() const
```

AST · строки 1460–1508

```
1462 Если (SplineCompArchetype)
1464   Вызывает check(SplineCompArchetype->IsTemplate())
1466   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
1468   Объявляет — const UClass* BPClass;
1469   Если (const AActor* OwningCDO = SplineCompArchetype->GetOwner())
1472     Записывает в BPClass значение OwningCDO->GetClass()
1474   Иначе
1477     Записывает в BPClass значение Cast<UClass>(SplineCompArchetype->GetOuter())
1480   Если (BPClass)
1482     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(BPClass))
1484       Если (FBlueprintEditor* BlueprintEditor = StaticCast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, false)))
1486         Объявляет — const AActor* PreviewActor = BlueprintEditor->GetPreviewActor();
1487         Объявляет — TArray<UObject*> Instances;
1488         Вызывает SplineCompArchetype->GetArchetypeInstances(Instances)
1490         Перебор — for (UObject* Instance : Instances)
1492           Объявляет — USplineComponent* SplineCompInstance = Cast<USplineComponent>(Instance);
1493           Если (SplineCompInstance->GetOwner() == PreviewActor)
1495             Возвращает SplineCompInstance
1504   Возвращает nullptr
1507 Возвращает SplineComp
```

<a id="sym-1029314"></a>

## FSplinePointDetails::OnSelectFirstLastSplinePoint

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1510 · function

```
FReply FSplinePointDetails::OnSelectFirstLastSplinePoint(bool bFirst)
```

AST · строки 1510–1532

```
1512 Вызывает TryAcquireDetailsInterface()
1514 Если (SplineDetailsInterface)
1516   Если (!SplineComp)
1518     Записывает в SplineComp значение GetSplineComponentToVisualize()
1521   Если (SplineComp)
1523     Если (SplineDetailsInterface->HandleSelectFirstLastSplinePoint(SplineComp, bFirst))
1527       Вызывает SplineDetailsInterface->ActivateVisualization()
1531 Возвращает FReply::Handled()
```

<a id="sym-1029315"></a>

## FSplinePointDetails::OnSelectPrevNextSplinePoint

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1534 · function

```
FReply FSplinePointDetails::OnSelectPrevNextSplinePoint(bool bNext,bool bAddToSelection)
```

AST · строки 1534–1543

```
1536 Вызывает TryAcquireDetailsInterface()
1538 Если (SplineDetailsInterface)
1540   Вызывает SplineDetailsInterface->HandleSelectPrevNextSplinePoint(bNext, bAddToSelection)
1542 Возвращает FReply::Handled()
```

<a id="sym-1029316"></a>

## FSplinePointDetails::OnSelectAllSplinePoints

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1545 · function

```
FReply FSplinePointDetails::OnSelectAllSplinePoints()
```

AST · строки 1545–1565

```
1547 Вызывает TryAcquireDetailsInterface()
1549 Если (SplineDetailsInterface)
1551   Если (!SplineComp)
1553     Записывает в SplineComp значение GetSplineComponentToVisualize()
1556   Если (SplineComp)
1558     Если (SplineDetailsInterface->HandleSelectAllSplinePoints(SplineComp))
1560       Вызывает SplineDetailsInterface->ActivateVisualization()
1564 Возвращает FReply::Handled()
```

<a id="sym-1029317"></a>

## FSplinePointDetails::OnGenerateComboWidget

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1567 · function

```
TSharedRef<SWidget> FSplinePointDetails::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 1567–1572

```
1569 Возвращает SNew(STextBlock) .Text(FText::FromString(*InComboString)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1029318"></a>

## FSplinePointDetails::BuildSplinePointPropertyLabel

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1574 · function

```
TSharedRef<SWidget> FSplinePointDetails::BuildSplinePointPropertyLabel(ESplinePointProperty SplinePointProp)
```

AST · строки 1574–1649

```
1576 Объявляет — FText Label;
1577 Выбор ветви — switch (SplinePointProp)
1579   Ветка ESplinePointProperty::Rotation
1580     Записывает в Label значение LOCTEXT("RotationLabel", "Rotation")
1581     Выходит из ближайшего цикла или switch — break;
1582   Ветка ESplinePointProperty::Location
1583     Записывает в Label значение LOCTEXT("LocationLabel", "Location")
1584     Выходит из ближайшего цикла или switch — break;
1585   Ветка default
1586     Возвращает SNullWidget::NullWidget
1589 Объявляет — FMenuBuilder MenuBuilder(true, NULL, NULL);
1591 Объявляет — FUIAction SetRelativeLocationAction ( FExecuteAction::CreateSP(this, &FSplinePointDetails::OnSetTransformEditingAbsolute, SplinePointProp, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplinePointDetails::IsTransformEditingRelative, SplinePointProp) );
1598 Объявляет — FUIAction SetWorldLocationAction ( FExecuteAction::CreateSP(this, &FSplinePointDetails::OnSetTransformEditingAbsolute, SplinePointProp, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplinePointDetails::IsTransformEditingAbsolute, SplinePointProp) );
1605 Вызывает MenuBuilder.BeginSection(TEXT("TransformType"), FText::Format(LOCTEXT("TransformType", "{0} Type"), Label))
1607 Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("RelativeLabel", "Relative"), Label), FText::Format(LOCTEXT("RelativeLabel_ToolTip", "{0} is relative to its parent"), Label), FSlateIcon(), SetRelativeLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
1617 Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("WorldLabel", "World"), Label), FText::Format(LOCTEXT("WorldLabel_ToolTip", "{0} is relative to the world"), Label), FSlateIcon(), SetWorldLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
1627 Вызывает MenuBuilder.EndSection()
1630 Возвращает SNew(SComboButton) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .MenuContent() [ MenuBuilder.MakeWidget() ] .ButtonContent() [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &FSplinePointDetails::GetSplinePointPropertyText, SplinePointProp) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1029319"></a>

## FSplinePointDetails::OnSetTransformEditingAbsolute

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1651 · function

```
void FSplinePointDetails::OnSetTransformEditingAbsolute(ESplinePointProperty SplinePointProp,bool bIsAbsolute)
```

AST · строки 1651–1667

```
1653 Если (SplinePointProp == ESplinePointProperty::Location)
1655   Записывает в bEditingLocationAbsolute значение bIsAbsolute
1657 Иначе
1657   Если (SplinePointProp == ESplinePointProperty::Rotation)
1659     Записывает в bEditingRotationAbsolute значение bIsAbsolute
1661   Иначе
1663     Завершает вызов без значения
1666 Вызывает UpdateValues()
```

<a id="sym-1029320"></a>

## FSplinePointDetails::IsTransformEditingAbsolute

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1669 · function

```
bool FSplinePointDetails::IsTransformEditingAbsolute(ESplinePointProperty SplinePointProp) const
```

AST · строки 1669–1681

```
1671 Если (SplinePointProp == ESplinePointProperty::Location)
1673   Возвращает bEditingLocationAbsolute
1675 Иначе
1675   Если (SplinePointProp == ESplinePointProperty::Rotation)
1677     Возвращает bEditingRotationAbsolute
1680 Возвращает false
```

<a id="sym-1029321"></a>

## FSplinePointDetails::IsTransformEditingRelative

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1683 · function

```
bool FSplinePointDetails::IsTransformEditingRelative(ESplinePointProperty SplinePointProp) const
```

AST · строки 1683–1695

```
1685 Если (SplinePointProp == ESplinePointProperty::Location)
1687   Возвращает !bEditingLocationAbsolute
1689 Иначе
1689   Если (SplinePointProp == ESplinePointProperty::Rotation)
1691     Возвращает !bEditingRotationAbsolute
1694 Возвращает false
```

<a id="sym-1029322"></a>

## FSplinePointDetails::GetSplinePointPropertyText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1698 · function

```
FText FSplinePointDetails::GetSplinePointPropertyText(ESplinePointProperty SplinePointProp) const
```

AST · строки 1698–1710

```
1700 Если (SplinePointProp == ESplinePointProperty::Location)
1702   Возвращает bEditingLocationAbsolute ? LOCTEXT("AbsoluteLocation", "Absolute Location") : LOCTEXT("Location", "Location")
1704 Иначе
1704   Если (SplinePointProp == ESplinePointProperty::Rotation)
1706     Возвращает bEditingRotationAbsolute ? LOCTEXT("AbsoluteRotation", "Absolute Rotation") : LOCTEXT("Rotation", "Rotation")
1709 Возвращает FText::GetEmpty()
```

<a id="sym-1029323"></a>

## FSplinePointDetails::SetSplinePointProperty

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1712 · function

```
void FSplinePointDetails::SetSplinePointProperty(ESplinePointProperty SplinePointProp,FVector3f NewValue,EAxisList::Type Axis,bool bCommitted)
```

AST · строки 1712–1747

```
1714 Выбор ветви — switch (SplinePointProp)
1716   Ветка ESplinePointProperty::Location
1717     Вызывает OnSetPosition(NewValue.X, ETextCommit::Default, EAxis::X)
1718     Вызывает OnSetPosition(NewValue.Y, ETextCommit::Default, EAxis::Y)
1719     Вызывает OnSetPosition(NewValue.Z, ETextCommit::OnEnter, EAxis::Z)
1720     Выходит из ближайшего цикла или switch — break;
1721   Ветка ESplinePointProperty::Rotation
1722     Вызывает OnSetRotation(NewValue.X, ETextCommit::Default, EAxis::X)
1723     Вызывает OnSetRotation(NewValue.Y, ETextCommit::Default, EAxis::Y)
1724     Вызывает OnSetRotation(NewValue.Z, ETextCommit::OnEnter, EAxis::Z)
1725     Выходит из ближайшего цикла или switch — break;
1726   Ветка ESplinePointProperty::Scale
1727     Вызывает OnSetScale(NewValue.X, ETextCommit::Default, EAxis::X)
1728     Вызывает OnSetScale(NewValue.Y, ETextCommit::Default, EAxis::Y)
1729     Вызывает OnSetScale(NewValue.Z, ETextCommit::OnEnter, EAxis::Z)
1730     Выходит из ближайшего цикла или switch — break;
1731   Ветка ESplinePointProperty::ArriveTangent
1732     Вызывает OnSetArriveTangent(NewValue.X, ETextCommit::Default, EAxis::X)
1733     Вызывает OnSetArriveTangent(NewValue.Y, ETextCommit::Default, EAxis::Y)
1734     Вызывает OnSetArriveTangent(NewValue.Z, ETextCommit::OnEnter, EAxis::Z)
1735     Выходит из ближайшего цикла или switch — break;
1736   Ветка ESplinePointProperty::LeaveTangent
1737     Вызывает OnSetLeaveTangent(NewValue.X, ETextCommit::Default, EAxis::X)
1738     Вызывает OnSetLeaveTangent(NewValue.Y, ETextCommit::Default, EAxis::Y)
1739     Вызывает OnSetLeaveTangent(NewValue.Z, ETextCommit::OnEnter, EAxis::Z)
1740     Выходит из ближайшего цикла или switch — break;
1741   Ветка ESplinePointProperty::Type
1742     Вызывает checkf(false, TEXT("SetSplinePointProperty shouldn't be called for non-vector types"))
1743     Выходит из ближайшего цикла или switch — break;
1744   Ветка default
1745     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1029324"></a>

## FSplinePointDetails::CreateCopyAction

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1749 · function

```
FUIAction FSplinePointDetails::CreateCopyAction(ESplinePointProperty SplinePointProp)
```

AST · строки 1749–1757

```
1751 Возвращает FUIAction ( FExecuteAction::CreateSP(this, &FSplinePointDetails::OnCopy, SplinePointProp), FCanExecuteAction::CreateSP(this, &FSplinePointDetails::OnCanCopy, SplinePointProp) )
```

<a id="sym-1029325"></a>

## FSplinePointDetails::CreatePasteAction

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1759 · function

```
FUIAction FSplinePointDetails::CreatePasteAction(ESplinePointProperty SplinePointProp)
```

AST · строки 1759–1763

```
1761 Возвращает FUIAction(FExecuteAction::CreateSP(this, &FSplinePointDetails::OnPaste, SplinePointProp))
```

<a id="sym-1029326"></a>

## FSplinePointDetails::OnCanCopy

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1765 · function

```
bool FSplinePointDetails::OnCanCopy(ESplinePointProperty SplinePointProp) const
```

AST · строки 1765–1785

```
1768 Выбор ветви — switch (SplinePointProp)
1770   Ветка ESplinePointProperty::Location
1771     Возвращает Position.IsValid() && !Position.HasMultipleValues()
1772   Ветка ESplinePointProperty::Rotation
1773     Возвращает Rotation.IsValid() && !Rotation.HasMultipleValues()
1774   Ветка ESplinePointProperty::Scale
1775     Возвращает Scale.IsValid() && !Scale.HasMultipleValues()
1776   Ветка ESplinePointProperty::ArriveTangent
1777     Возвращает ArriveTangent.IsValid() && !ArriveTangent.HasMultipleValues()
1778   Ветка ESplinePointProperty::LeaveTangent
1779     Возвращает LeaveTangent.IsValid() && !LeaveTangent.HasMultipleValues()
1780   Ветка ESplinePointProperty::Type
1781     Возвращает PointType.IsValid() && !PointType.HasMultipleValues()
1782   Ветка default
1783     Возвращает false
```

<a id="sym-1029327"></a>

## FSplinePointDetails::OnCopy

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1787 · function

```
void FSplinePointDetails::OnCopy(ESplinePointProperty SplinePointProp)
```

AST · строки 1787–1826

```
1789 Объявляет — FString CopyStr;
1790 Выбор ветви — switch (SplinePointProp)
1792   Ветка ESplinePointProperty::Location
1793     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), Position.X.GetValue(), Position.Y.GetValue(), Position.Z.GetValue())
1794     Выходит из ближайшего цикла или switch — break;
1795   Ветка ESplinePointProperty::Rotation
1796     Записывает в CopyStr значение FString::Printf(TEXT("(Pitch=%f,Yaw=%f,Roll=%f)"), Rotation.Pitch.GetValue(), Rotation.Yaw.GetValue(), Rotation.Roll.GetValue())
1797     Выходит из ближайшего цикла или switch — break;
1798   Ветка ESplinePointProperty::Scale
1799     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), Scale.X.GetValue(), Scale.Y.GetValue(), Scale.Z.GetValue())
1800     Выходит из ближайшего цикла или switch — break;
1801   Ветка ESplinePointProperty::ArriveTangent
1802     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), ArriveTangent.X.GetValue(), ArriveTangent.Y.GetValue(), ArriveTangent.Z.GetValue())
1803     Выходит из ближайшего цикла или switch — break;
1804   Ветка ESplinePointProperty::LeaveTangent
1805     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), LeaveTangent.X.GetValue(), LeaveTangent.Y.GetValue(), LeaveTangent.Z.GetValue())
1806     Выходит из ближайшего цикла или switch — break;
1807   Ветка ESplinePointProperty::Type
1809     Объявляет — FString TypeString = UEnum::GetValueAsString(PointType.Value.GetValue());
1810     Объявляет — int32 LastColonPos;
1811     Если (TypeString.FindLastChar(':', LastColonPos))
1813       Вызывает check((LastColonPos + 1) < TypeString.Len())
1814       Записывает в CopyStr значение TypeString.RightChop(LastColonPos + 1)
1816     Выходит из ближайшего цикла или switch — break;
1818   Ветка default
1819     Выходит из ближайшего цикла или switch — break;
1822 Если (!CopyStr.IsEmpty())
1824   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1029328"></a>

## FSplinePointDetails::OnPaste

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1828 · function

```
void FSplinePointDetails::OnPaste(ESplinePointProperty SplinePointProp)
```

AST · строки 1828–1834

```
1830 Объявляет — FString PastedText;
1831 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
1833 Вызывает PasteFromText(TEXT(""), PastedText, SplinePointProp)
```

<a id="sym-1029329"></a>

## FSplinePointDetails::OnPasteFromText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1836 · function

```
void FSplinePointDetails::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,ESplinePointProperty SplinePointProp)
```

Передаёт управление PasteFromText с аргументами InTag, InText, SplinePointProp. Сам вызов записан как отдельная инструкция.

AST · строки 1836–1843

```
1842 Вызывает PasteFromText(InTag, InText, SplinePointProp)
```

<a id="sym-1029330"></a>

## FSplinePointDetails::PasteFromText

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1845 · function

```
void FSplinePointDetails::PasteFromText(const FString & InTag,const FString & InText,ESplinePointProperty SplinePointProp)
```

AST · строки 1845–1915

```
1850 Объявляет — FString PastedText = InText;
1851 Выбор ветви — switch (SplinePointProp)
1853   Ветка ESplinePointProperty::Location
1855     Объявляет — FVector3f NewLocation;
1856     Если (NewLocation.InitFromString(PastedText))
1858       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteLocation", "Paste Location"));
1859       Вызывает SetSplinePointProperty(ESplinePointProperty::Location, NewLocation, EAxisList::All, true)
1861     Выходит из ближайшего цикла или switch — break;
1863   Ветка ESplinePointProperty::Rotation
1865     Объявляет — FVector3f NewRotation;
1866     Вызывает PastedText.ReplaceInline(TEXT("Pitch="), TEXT("X="))
1867     Вызывает PastedText.ReplaceInline(TEXT("Yaw="), TEXT("Y="))
1868     Вызывает PastedText.ReplaceInline(TEXT("Roll="), TEXT("Z="))
1869     Если (NewRotation.InitFromString(PastedText))
1871       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteRotation", "Paste Rotation"));
1872       Вызывает SetSplinePointProperty(ESplinePointProperty::Rotation, NewRotation, EAxisList::All, true)
1874     Выходит из ближайшего цикла или switch — break;
1876   Ветка ESplinePointProperty::Scale
1878     Объявляет — FVector3f NewScale;
1879     Если (NewScale.InitFromString(PastedText))
1881       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteScale", "Paste Scale"));
1882       Вызывает SetSplinePointProperty(ESplinePointProperty::Scale, NewScale, EAxisList::All, true)
1884     Выходит из ближайшего цикла или switch — break;
1886   Ветка ESplinePointProperty::ArriveTangent
1888     Объявляет — FVector3f NewArrive;
1889     Если (NewArrive.InitFromString(PastedText))
1891       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteArriveTangent", "Paste Arrive Tangent"));
1892       Вызывает SetSplinePointProperty(ESplinePointProperty::ArriveTangent, NewArrive, EAxisList::All, true)
1894     Выходит из ближайшего цикла или switch — break;
1896   Ветка ESplinePointProperty::LeaveTangent
1898     Объявляет — FVector3f NewLeave;
1899     Если (NewLeave.InitFromString(PastedText))
1901       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteLeaveTangent", "Paste Leave Tangent"));
1902       Вызывает SetSplinePointProperty(ESplinePointProperty::LeaveTangent, NewLeave, EAxisList::All, true)
1904     Выходит из ближайшего цикла или switch — break;
1906   Ветка ESplinePointProperty::Type
1908     Объявляет — ESelectInfo::Type DummySelectInfo = ESelectInfo::Direct;
1909     Вызывает OnSplinePointTypeChanged(MakeShared<FString>(InText), DummySelectInfo)
1910     Выходит из ближайшего цикла или switch — break;
1912   Ветка default
1913     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1029331"></a>

## FSplinePointDetails::OnBeginPositionSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1917 · function

```
void FSplinePointDetails::OnBeginPositionSlider()
```

AST · строки 1917–1922

```
1919 Записывает в bInSliderTransaction значение true
1920 Вызывает SplineComp->Modify()
1921 Вызывает GEditor->BeginTransaction(LOCTEXT("SetSplinePointPosition", "Set spline point position"))
```

<a id="sym-1029332"></a>

## FSplinePointDetails::OnBeginScaleSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1924 · function

```
void FSplinePointDetails::OnBeginScaleSlider()
```

AST · строки 1924–1929

```
1926 Записывает в bInSliderTransaction значение true
1927 Вызывает SplineComp->Modify()
1928 Вызывает GEditor->BeginTransaction(LOCTEXT("SetSplinePointScale", "Set spline point scale"))
```

<a id="sym-1029333"></a>

## FSplinePointDetails::OnEndSlider

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1931 · function

```
void FSplinePointDetails::OnEndSlider(FVector::FReal)
```

AST · строки 1931–1935

```
1933 Записывает в bInSliderTransaction значение false
1934 Вызывает GEditor->EndTransaction()
```

<a id="sym-1029334"></a>

## FSplinePointDetails::ConvertToLUFEuler

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1937 · function

```
FVector FSplinePointDetails::ConvertToLUFEuler(const FQuat & RotationQuaternion) const
```

AST · строки 1937–1958

```
1939 Объявляет — const TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> VerseEulerRads = RotationQuaternion.GetNormalized().ToLUFEuler();
1942 Объявляет — auto SanitizeFloat = [](FQuat::FReal Val)->FQuat::FReal { if (FMath::IsNearlyZero(Val)) { return 0.0; } return Val; };
1951 Объявляет — const FVector VerseEulerRadsV { SanitizeFloat(VerseEulerRads.Get<0>()), SanitizeFloat(VerseEulerRads.Get<1>()), SanitizeFloat(VerseEulerRads.Get<2>()) };
1957 Возвращает FMath::RadiansToDegrees(VerseEulerRadsV)
```

<a id="sym-1029335"></a>

## FSplinePointDetails::ConvertToLUFEuler::__anon9ad1d3280302

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1943 · function

```
FQuat::FReal FSplinePointDetails::ConvertToLUFEuler::__anon9ad1d3280302(FQuat::FReal Val)
```

Лямбда AST · строки 1943–1949

```
1942 Захват лямбды — []
1944 Если (FMath::IsNearlyZero(Val))
1946   Возвращает 0.0
1948 Возвращает Val
```

<a id="sym-1029336"></a>

## FSplinePointDetails::ConvertFromLUFEuler

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1960 · function

```
FQuat FSplinePointDetails::ConvertFromLUFEuler(const FVector & RotationEuler) const
```

AST · строки 1960–1975

```
1962 Объявляет — const FVector RotationRads = FMath::DegreesToRadians(RotationEuler);
1964 Объявляет — const TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> RotationRadsT = { RotationRads.X, RotationRads.Y, RotationRads.Z };
1972 Объявляет — FQuat Quat = FQuat::MakeFromLUFEuler(RotationRadsT);
1973 Вызывает Quat.Normalize()
1974 Возвращает Quat
```

<a id="sym-1029337"></a>

## FSplineComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1979 · function

```
TSharedRef<IDetailCustomization> FSplineComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSplineComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1979–1982

```
1981 Возвращает MakeShareable(new FSplineComponentDetails)
```

<a id="sym-1029338"></a>

## FSplineComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.cpp, строка 1984 · function

```
void FSplineComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1984–2006

```
1987 Перебор — for (FName& PropertyName : USplineComponent::GetSplinePropertyNames())
1989   Объявляет — TSharedPtr<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyName);
1990   Вызывает Property->MarkHiddenByCustomization()
1993 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
1994 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
1996 Если (ObjectsBeingCustomized.Num() == 1)
1998   Если (USplineComponent* SplineComp = Cast<USplineComponent>(ObjectsBeingCustomized[0]))
2001     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Selected Points", FText::GetEmpty(), ECategoryPriority::Important);
2002     Объявляет — TSharedRef<FSplinePointDetails> SplinePointDetails = MakeShareable(new FSplinePointDetails(SplineComp));
2003     Вызывает Category.AddCustomBuilder(SplinePointDetails)
```

<a id="sym-1029339"></a>

## FSplineComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FSplineComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029337)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029340"></a>

## FSplineComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/SplineComponentDetails.h, строка 17 · prototype

```
void FSplineComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029338)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029341"></a>

## FStaticMeshActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.cpp, строка 43 · function

```
TSharedRef<IDetailCustomization> FStaticMeshActorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FStaticMeshActorDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable( new FStaticMeshActorDetails )
```

<a id="sym-1029342"></a>

## FStaticMeshActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.cpp, строка 48 · function

```
void FStaticMeshActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 48–161

```
50 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
52 Объявляет — const FLevelEditorCommands& Commands = LevelEditor.GetLevelEditorCommands();
53 Объявляет — TSharedRef<const FUICommandList> CommandBindings = LevelEditor.GetGlobalLevelEditorActions();
55 Объявляет — FMenuBuilder BlockingVolumeBuilder( true, CommandBindings );
57 Вызывает BlockingVolumeBuilder.BeginSection("StaticMeshActorDetailsBlockingVolume")
59 Вызывает BlockingVolumeBuilder.AddMenuEntry( Commands.CreateBoundingBoxVolume, NAME_None, LOCTEXT("CreateBlockingVolume", "Blocking Volume") )
61 Вызывает BlockingVolumeBuilder.EndSection()
63 Вызывает BlockingVolumeBuilder.BeginSection("StaticMeshActorDetailsBlockingVolume2")
65 Вызывает BlockingVolumeBuilder.AddMenuEntry( Commands.CreateHeavyConvexVolume, NAME_None, LOCTEXT("CreateHeavyConvexVolume", "Heavy Convex Volume") )
66 Вызывает BlockingVolumeBuilder.AddMenuEntry( Commands.CreateNormalConvexVolume, NAME_None,LOCTEXT("CreateNormalConvexVolume", "Normal Convex Volume") )
67 Вызывает BlockingVolumeBuilder.AddMenuEntry( Commands.CreateLightConvexVolume, NAME_None, LOCTEXT("CreateLightConvexVolume", "Light Convex Volume") )
68 Вызывает BlockingVolumeBuilder.AddMenuEntry( Commands.CreateRoughConvexVolume, NAME_None, LOCTEXT("CreateRoughConvexVolume", "Rough Convex Volume") )
70 Вызывает BlockingVolumeBuilder.EndSection()
73 Объявляет — IDetailCategoryBuilder& StaticMeshCategory = DetailBuilder.EditCategory( "StaticMesh" );
76 Объявляет — const bool bForAdvanced = true;
78 Объявляет — const FText CreateBlockingVolumeString = LOCTEXT("BlockingVolumeMenu", "Create Blocking Volume");
80 Операция — StaticMeshCategory.AddCustomRow( CreateBlockingVolumeString, bForAdvanced ) .NameContent() [ SNullWidget::NullWidget ] .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SComboButton) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("CreateBlockingVolumeTooltip", "Creates a blocking volume from the static mesh")) .ButtonContent() [ SNew( STextBlock ) .Text( CreateBlockingVolumeString ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .MenuContent() [ BlockingVolumeBuilder.MakeWidget() ] ]
106 Объявляет — auto RetrieveSelectedStaticMeshComponents = [](const TArray<TWeakObjectPtr<UObject>>& SelectedObjects) { TArray<UStaticMeshComponent*> StaticMeshComponents; for (TWeakObjectPtr<UObject> WeakObject : SelectedObjects) { if (WeakObject.IsValid()) { UObject* Object = WeakObject.Get(); if (AStaticMeshActor* Actor = Cast<AStaticMeshActor>(Object)) { if (UStaticMeshComponent* SMC = Actor->GetStaticMeshComponent()) { if (SMC->GetStaticMesh()) { StaticMeshComponents.Add(SMC); } } } } } return StaticMeshComponents; };
131 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
132 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
133 Объявляет — IDetailCategoryBuilder& MaterialsCategory = DetailBuilder.EditCategory("Materials");
134 Объявляет — FDetailWidgetRow& ButtonRow = MaterialsCategory.AddCustomRow(LOCTEXT("RowLabel", "BakeMaterials"), true);
135 Операция — ButtonRow.ValueWidget [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .Text(LOCTEXT("BakeLabel", "Bake Materials")) .OnClicked_Lambda([RetrieveSelectedStaticMeshComponents, Objects]() -> FReply { const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities(); TArray<UStaticMeshComponent*> StaticMeshComponents = RetrieveSelectedStaticMeshComponents(Objects); for (UStaticMeshComponent* Component : StaticMeshComponents) { MeshMergeUtilities.BakeMaterialsForComponent(Component); } return FReply::Handled(); }) .IsEnabled_Lambda([RetrieveSelectedStaticMeshComponents, Objects]() -> bool { return !RetrieveSelectedStaticMeshComponents(Objects).IsEmpty(); }) ] ]
```

<a id="sym-1029343"></a>

## FStaticMeshActorDetails::CustomizeDetails::__anon615423180102

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.cpp, строка 107 · function

```
FStaticMeshActorDetails::CustomizeDetails::__anon615423180102(const TArray<TWeakObjectPtr<UObject>>& SelectedObjects)
```

Лямбда AST · строки 107–128

```
106 Захват лямбды — []
108 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
109 Перебор — for (TWeakObjectPtr<UObject> WeakObject : SelectedObjects)
111   Если (WeakObject.IsValid())
113     Объявляет — UObject* Object = WeakObject.Get();
114     Если (AStaticMeshActor* Actor = Cast<AStaticMeshActor>(Object))
116       Если (UStaticMeshComponent* SMC = Actor->GetStaticMeshComponent())
118         Если (SMC->GetStaticMesh())
120           Вызывает StaticMeshComponents.Add(SMC)
127 Возвращает StaticMeshComponents
```

<a id="sym-1029344"></a>

## FStaticMeshActorDetails::CustomizeDetails::__anon615423180202

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.cpp, строка 144 · function

```
FReply FStaticMeshActorDetails::CustomizeDetails::__anon615423180202()
```

Лямбда AST · строки 144–153

```
143 Захват лямбды — [RetrieveSelectedStaticMeshComponents, Objects]
145 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
146 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents = RetrieveSelectedStaticMeshComponents(Objects);
147 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
149   Вызывает MeshMergeUtilities.BakeMaterialsForComponent(Component)
152 Возвращает FReply::Handled()
```

<a id="sym-1029345"></a>

## FStaticMeshActorDetails::CustomizeDetails::__anon615423180302

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.cpp, строка 155 · function

```
bool FStaticMeshActorDetails::CustomizeDetails::__anon615423180302()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [RetrieveSelectedStaticMeshComponents, Objects]
156 Возвращает !RetrieveSelectedStaticMeshComponents(Objects).IsEmpty()
```

<a id="sym-1029346"></a>

## FStaticMeshActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FStaticMeshActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029341)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029347"></a>

## FStaticMeshActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StaticMeshActorDetails.h, строка 17 · prototype

```
void FStaticMeshActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029342)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029348"></a>

## FStaticMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FStaticMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FStaticMeshComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable( new FStaticMeshComponentDetails )
```

<a id="sym-1029349"></a>

## FStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 42 · function

```
void FStaticMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 42–209

```
45 Объявляет — IDetailCategoryBuilder& StaticMeshCategory = DetailBuilder.EditCategory("StaticMesh", FText::GetEmpty(), ECategoryPriority::Important);
48 Записывает в StaticMeshProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, StaticMesh))
49 Если (StaticMeshProperty->IsValidHandle())
51   Объявляет — IDetailPropertyRow& StaticMeshRow = StaticMeshCategory.AddProperty(StaticMeshProperty.ToSharedRef());
53   Объявляет — TSharedPtr<IPropertyHandle> StaticMeshHandle = StaticMeshProperty;
54   Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectEntryBox = SNew(SObjectPropertyEntryBox) .PropertyHandle(StaticMeshProperty) .AllowedClass(UStaticMesh::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .CustomButtonSlot() [ PropertyCustomizationHelpers::MakeCustomButton( FAppStyle::Get().GetBrush("Icons.WarningWithColor"), FSimpleDelegate::CreateLambda([StaticMeshHandle]() { if (!StaticMeshHandle.IsValid()) { return; } TArray<UObject*> OuterObjects; StaticMeshHandle->GetOuterObjects(OuterObjects); TArray<UMeshComponent*> ComponentsToClean; for (UObject* Obj : OuterObjects) { if (UMeshComponent* MeshComp = Cast<UMeshComponent>(Obj)) { if (MeshComp->GetNumOverrideMaterials() > MeshComp->GetNumMaterials()) { ComponentsToClean.Add(MeshComp); } } } if (ComponentsToClean.Num() > 0) { FScopedTransaction Transaction(LOCTEXT("CleanUpOverrideMaterials", "Clean Up Override Materials")); for (UMeshComponent* MeshComp : ComponentsToClean) { MeshComp->Modify(); MeshComp->CleanUpOverrideMaterials(); } } }), LOCTEXT("CleanUpOverrideMaterialsToolTip", "Clean up override materials that exceed the mesh material count"), true, TAttribute<EVisibility>::CreateLambda([StaticMeshHandle]() { if (!StaticMeshHandle.IsValid()) { return EVisibility::Collapsed; } TArray<UObject*> OuterObjects; StaticMeshHandle->GetOuterObjects(OuterObjects); for (UObject* Obj : OuterObjects) { if (UMeshComponent* MeshComp = Cast<UMeshComponent>(Obj)) { if (MeshComp->GetNumOverrideMaterials() > MeshComp->GetNumMaterials()) { return EVisibility::Visible; } } } return EVisibility::Collapsed; })) ];
123   Объявляет — float MinWidth, MaxWidth;
124   Вызывает ObjectEntryBox->GetDesiredWidth(MinWidth, MaxWidth)
126   Операция — StaticMeshRow.CustomWidget() .NameContent() [ StaticMeshProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(MinWidth) .MaxDesiredWidth(MaxWidth) [ ObjectEntryBox ]
139 Объявляет — TSharedRef<IPropertyHandle> UseDefaultCollision = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, bUseDefaultCollision));
140 Вызывает UseDefaultCollision->MarkHiddenByCustomization()
142 Объявляет — IDetailCategoryBuilder& LightingCategory = DetailBuilder.EditCategory("Lighting");
145 Записывает в OverrideLightResProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, OverriddenLightMapRes))
148 Объявляет — IDetailPropertyRow& OverrideLightResRow = LightingCategory.AddProperty(OverrideLightResProperty);
151 Объявляет — TSharedRef<SWidget> ValueWidget = OverrideLightResProperty->CreatePropertyValueWidget();
154 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
164 Операция — OverrideLightResRow.CustomWidget() .NameContent() [ // Use the default lightmap property name OverrideLightResProperty->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FStaticMeshComponentDetails::HandleNoticeSwitcherWidgetIndex) + SWidgetSwitcher::Slot() // Slot 0, the single common value for static mesh lightmap resolutions. [ SNew(SNumericEntryBox<int32>) .ToolTipText(OverrideLightResProperty->GetToolTipText()) .IsEnabled(false) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FStaticMeshComponentDetails::GetStaticMeshLightResValue) ] + SWidgetSwitcher::Slot() // Slot 1, the editor for when overrides are enabled [ ValueWidget ] + SWidgetSwitcher::Slot() // Slot 2, the editor for when we are missing one or more static meshes. .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(OverrideLightResProperty->GetToolTipText()) .IsEnabled(false) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DetailsMissingStaticMesh", "Missing StaticMesh!")) ] + SWidgetSwitcher::Slot() // Slot 3, the editor for when we have multiple heterogenous values. .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(OverrideLightResProperty->GetToolTipText()) .IsEnabled(false) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DetailsMultipleValues", "Multiple Values")) ] ]
```

<a id="sym-1029350"></a>

## FStaticMeshComponentDetails::CustomizeDetails::__anonabdbffb20102

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 64 · function

```
FStaticMeshComponentDetails::CustomizeDetails::__anonabdbffb20102()
```

Лямбда AST · строки 64–95

```
63 Захват лямбды — [StaticMeshHandle]
65 Если (!StaticMeshHandle.IsValid())
67   Завершает вызов без значения
70 Объявляет — TArray<UObject*> OuterObjects;
71 Вызывает StaticMeshHandle->GetOuterObjects(OuterObjects)
73 Объявляет — TArray<UMeshComponent*> ComponentsToClean;
74 Перебор — for (UObject* Obj : OuterObjects)
76   Если (UMeshComponent* MeshComp = Cast<UMeshComponent>(Obj))
78     Если (MeshComp->GetNumOverrideMaterials() > MeshComp->GetNumMaterials())
80       Вызывает ComponentsToClean.Add(MeshComp)
85 Если (ComponentsToClean.Num() > 0)
87   Объявляет — FScopedTransaction Transaction(LOCTEXT("CleanUpOverrideMaterials", "Clean Up Override Materials"));
89   Перебор — for (UMeshComponent* MeshComp : ComponentsToClean)
91     Вызывает MeshComp->Modify()
92     Вызывает MeshComp->CleanUpOverrideMaterials()
```

<a id="sym-1029351"></a>

## FStaticMeshComponentDetails::CustomizeDetails::__anonabdbffb20202

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 99 · function

```
FStaticMeshComponentDetails::CustomizeDetails::__anonabdbffb20202()
```

Лямбда AST · строки 99–120

```
98 Захват лямбды — [StaticMeshHandle]
100 Если (!StaticMeshHandle.IsValid())
102   Возвращает EVisibility::Collapsed
105 Объявляет — TArray<UObject*> OuterObjects;
106 Вызывает StaticMeshHandle->GetOuterObjects(OuterObjects)
108 Перебор — for (UObject* Obj : OuterObjects)
110   Если (UMeshComponent* MeshComp = Cast<UMeshComponent>(Obj))
112     Если (MeshComp->GetNumOverrideMaterials() > MeshComp->GetNumMaterials())
114       Возвращает EVisibility::Visible
119 Возвращает EVisibility::Collapsed
```

<a id="sym-1029352"></a>

## FStaticMeshComponentDetails::GetStaticMeshLightResValue

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 211 · function

```
TOptional<int32> FStaticMeshComponentDetails::GetStaticMeshLightResValue() const
```

AST · строки 211–225

```
215 Объявляет — TOptional<int32> DefaultResolution = 0;
216 Цикл — for (int32 i = 0; i < ObjectsCustomized.Num() && DefaultResolution == 0; i++)
218   Объявляет — UStaticMeshComponent* Component = Cast<UStaticMeshComponent>(ObjectsCustomized[i].Get());
219   Если (Component != nullptr && Component->GetStaticMesh() != nullptr)
221     Записывает в DefaultResolution значение Component->GetStaticMesh()->GetLightMapResolution()
224 Возвращает DefaultResolution
```

<a id="sym-1029353"></a>

## FStaticMeshComponentDetails::HandleNoticeSwitcherWidgetIndex

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.cpp, строка 227 · function

```
int FStaticMeshComponentDetails::HandleNoticeSwitcherWidgetIndex() const
```

AST · строки 227–308

```
230 Объявляет — bool bOverrideEnabled = false;
231 Объявляет — FPropertyAccess::Result AccessResultOverrideEnabled = FPropertyAccess::Fail;
232 Объявляет — bool bOverrideFound = false;
236 Объявляет — FPropertyAccess::Result AccessResultOverride = FPropertyAccess::Success;
237 Объявляет — bool bHasMissingStaticMeshes = false;
238 Объявляет — int32 OverrideLightRes = -1;
239 Вызывает check(ObjectsCustomized.Num() > 0)
240 Цикл — for (int32 i = 0; i < ObjectsCustomized.Num(); i++)
242   Объявляет — UStaticMeshComponent* Component = Cast<UStaticMeshComponent>(ObjectsCustomized[i].Get());
243   Если (Component != nullptr)
245     Если (Component->GetStaticMesh() == nullptr)
247       Записывает в bHasMissingStaticMeshes значение true
248       Записывает в AccessResultOverride значение FPropertyAccess::MultipleValues
250     Иначе
252       Если (bOverrideFound == false)
254         Записывает в AccessResultOverrideEnabled значение FPropertyAccess::Success
255         Записывает в bOverrideEnabled значение Component->bOverrideLightMapRes
256         Записывает в bOverrideFound значение true
258       Иначе
258         Если (bOverrideEnabled != Component->bOverrideLightMapRes)
260           Записывает в AccessResultOverrideEnabled значение FPropertyAccess::MultipleValues
263       Объявляет — int32 CurrentStaticLightRes = Component->GetStaticMesh()->GetLightMapResolution();
264       Если (OverrideLightRes == -1)
266         Записывает в OverrideLightRes значение CurrentStaticLightRes
268       Иначе
268         Если (CurrentStaticLightRes != OverrideLightRes)
270           Записывает в AccessResultOverride значение FPropertyAccess::MultipleValues
288 Если (bHasMissingStaticMeshes)
290   Возвращает 2
292 Иначе
292   Если (AccessResultOverrideEnabled == FPropertyAccess::MultipleValues)
294     Возвращает 3
296   Иначе
296     Если (AccessResultOverride == FPropertyAccess::MultipleValues && bOverrideEnabled == false)
298       Возвращает 3
300     Иначе
300       Если (bOverrideEnabled == false)
302         Возвращает 0
304       Иначе
306         Возвращает 1
```

<a id="sym-1029354"></a>

## FStaticMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FStaticMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029348)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029355"></a>

## FStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.h, строка 24 · prototype

```
void FStaticMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029349)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029356"></a>

## FStaticMeshComponentDetails::HandleNoticeSwitcherWidgetIndex

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.h, строка 30 · prototype

```
int FStaticMeshComponentDetails::HandleNoticeSwitcherWidgetIndex() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029353)

Комментарий исходника

```
@return Which UI to show whether or not override lightmap res is enabled
```

<a id="sym-1029357"></a>

## FStaticMeshComponentDetails::GetStaticMeshLightResValue

Source/Editor/DetailCustomizations/Private/StaticMeshComponentDetails.h, строка 35 · prototype

```
TOptional<int32> FStaticMeshComponentDetails::GetStaticMeshLightResValue() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029352)

Комментарий исходника

```
@return Accessor for the static mesh's light resolution value.
```

<a id="sym-1029358"></a>

## FStereoLayerComponentCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.cpp, строка 8 · function

```
TSharedRef<IDetailCustomization> FStereoLayerComponentCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStereoLayerComponentCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает MakeShareable(new FStereoLayerComponentCustomization)
```

<a id="sym-1029359"></a>

## FStereoLayerComponentCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.cpp, строка 13 · function

```
void FStereoLayerComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 13–32

```
15 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
16 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
17 Если (ObjectsBeingCustomized.Num() != 1)
19   Завершает вызов без значения
22 Объявляет — const UStereoLayerComponent* StereoLayerComponent = Cast<UStereoLayerComponent>(ObjectsBeingCustomized[0]);
23 Объявляет — TSharedRef<IPropertyHandle> SupportsDepthHandle = DetailBuilder.GetProperty(TEXT("bSupportsDepth"));
24 Если (!ensure(StereoLayerComponent) || !ensure(SupportsDepthHandle->IsValidHandle()))
26   Завершает вызов без значения
29 Записывает в WeakComponent значение MakeWeakObjectPtr(StereoLayerComponent)
31 Вызывает DetailBuilder.EditDefaultProperty(SupportsDepthHandle)->EditCondition(TAttribute<bool>(this, &FStereoLayerComponentCustomization::ShouldEnableDepthSupport), NULL)
```

<a id="sym-1029360"></a>

## FStereoLayerComponentCustomization::ShouldEnableDepthSupport

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.cpp, строка 34 · function

```
bool FStereoLayerComponentCustomization::ShouldEnableDepthSupport() const
```

AST · строки 34–37

```
36 Возвращает WeakComponent.IsValid() && WeakComponent->GetStereoLayerType() == EStereoLayerType::SLT_WorldLocked
```

<a id="sym-1029361"></a>

## FStereoLayerComponentCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FStereoLayerComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029358)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029362"></a>

## FStereoLayerComponentCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.h, строка 18 · prototype

```
void FStereoLayerComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029359)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029363"></a>

## FStereoLayerComponentCustomization::ShouldEnableDepthSupport

Source/Editor/DetailCustomizations/Private/StereoLayerComponentCustomization.h, строка 21 · prototype

```
bool FStereoLayerComponentCustomization::ShouldEnableDepthSupport() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029360)

<a id="sym-1029364"></a>

## FSubScriptStructOfCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.cpp, строка 18 · function

```
void FSubScriptStructOfCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–66

```
20 Записывает в PropertyHandle значение InPropertyHandle
22 Объявляет — const FString& MetaStructName1 = PropertyHandle->GetMetaData("MetaStruct");
23 Объявляет — const FString& MetaStructName2 = PropertyHandle->GetMetaData("BaseStruct");
24 Объявляет — const bool bAllowNone = !(PropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear);
25 Объявляет — const bool bShowTreeView = PropertyHandle->HasMetaData("ShowTreeView");
26 Объявляет — const bool bHideViewOptions = PropertyHandle->HasMetaData("HideViewOptions");
27 Объявляет — const bool bShowDisplayNames = PropertyHandle->HasMetaData("ShowDisplayNames");
30 Объявляет — const UScriptStruct* MetaScriptStruct = nullptr;
31 Если (!MetaStructName1.IsEmpty())
33   Объявляет — TArray<const UScriptStruct*> Structs = PropertyCustomizationHelpers::GetStructsFromMetadataString(MetaStructName1);
34   Если (Structs.Num() >= 1)
36     Записывает в MetaScriptStruct значение Structs[0]
39 Иначе
39   Если (!MetaStructName2.IsEmpty())
41     Объявляет — TArray<const UScriptStruct*> Structs = PropertyCustomizationHelpers::GetStructsFromMetadataString(MetaStructName2);
42     Если (Structs.Num() >= 1)
44       Записывает в MetaScriptStruct значение Structs[0]
48 Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SStructPropertyEntryBox) .MetaStruct(MetaScriptStruct) .AllowNone(bAllowNone) .HideViewOptions(bHideViewOptions) .ShowDisplayNames(bShowDisplayNames) .ShowTreeView(bShowTreeView) .SelectedStruct(this, &FSubScriptStructOfCustomization::HandleGetScriptStruct) .OnSetStruct(this, &FSubScriptStructOfCustomization::HandleSetScriptStruct) ]
```

<a id="sym-1029365"></a>

## FSubScriptStructOfCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.cpp, строка 68 · function

```
void FSubScriptStructOfCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1029366"></a>

## FSubScriptStructOfCustomization::HandleGetScriptStruct

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.cpp, строка 72 · function

```
const UScriptStruct * FSubScriptStructOfCustomization::HandleGetScriptStruct() const
```

AST · строки 72–87

```
74 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
76   Вызывает check(StructProperty->Struct == TBaseStructure<FSubScriptStructOf>::Get())
78   Объявляет — TArray<void*> RawData;
79   Вызывает PropertyHandle->AccessRawData(RawData)
81   Если (RawData.Num() >= 1 && RawData[0])
83     Возвращает static_cast<FSubScriptStructOf*>(RawData[0])->Get()
86 Возвращает nullptr
```

<a id="sym-1029367"></a>

## FSubScriptStructOfCustomization::HandleSetScriptStruct

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.cpp, строка 89 · function

```
void FSubScriptStructOfCustomization::HandleSetScriptStruct(const UScriptStruct * NewStruct)
```

AST · строки 89–107

```
91 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
93   Вызывает check(StructProperty->Struct == TBaseStructure<FSubScriptStructOf>::Get())
95   Объявляет — FSubScriptStructOf DefaultSubScriptStructOf;
97   Объявляет — TArray<void*> RawData;
98   Вызывает PropertyHandle->AccessRawData(RawData)
99   Объявляет — FSubScriptStructOf* PreviousValue = RawData.Num() == 1 ? static_cast<FSubScriptStructOf*>(RawData[0]) : &DefaultSubScriptStructOf;
101   Объявляет — FSubScriptStructOf NewValue = const_cast<UScriptStruct*>(NewStruct);
103   Объявляет — FString TextValue;
104   Вызывает StructProperty->Struct->ExportText(TextValue, &NewValue, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
105   Вызывает ensure(PropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1029368"></a>

## FSubScriptStructOfCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FSubScriptStructOfCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSubScriptStructOfCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FSubScriptStructOfCustomization)
```

<a id="sym-1029369"></a>

## FSubScriptStructOfCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.h, строка 26 · prototype

```
void FSubScriptStructOfCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029364)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029370"></a>

## FSubScriptStructOfCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.h, строка 27 · prototype

```
void FSubScriptStructOfCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029365)

<a id="sym-1029371"></a>

## FSubScriptStructOfCustomization::HandleGetScriptStruct

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.h, строка 31 · prototype

```
const UScriptStruct * FSubScriptStructOfCustomization::HandleGetScriptStruct() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029366)

Комментарий исходника

```
@return The struct currently set on this reference
```

<a id="sym-1029372"></a>

## FSubScriptStructOfCustomization::HandleSetScriptStruct

Source/Editor/DetailCustomizations/Private/SubScriptStructOfCustomization.h, строка 33 · prototype

```
void FSubScriptStructOfCustomization::HandleSetScriptStruct(const UScriptStruct * newStruct)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029367)

Комментарий исходника

```
Set the struct used by this reference
```

<a id="sym-1029373"></a>

## FTemplateStringStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 17 · function

```
void FTemplateStringStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1029374"></a>

## FTemplateStringStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 21 · function

```
void FTemplateStringStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–46

```
23 Записывает в TemplateStringProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTemplateString, Template))
24 Вызывает check(TemplateStringProperty)
26 Записывает в ResolvedStringProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTemplateString, Resolved))
27 Вызывает check(ResolvedStringProperty)
29 Вызывает StructPropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FTemplateStringStructCustomization::OnResetToDefault))
31 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(STemplateStringEditableTextBox) .ToolTipText_Raw(this, &FTemplateStringStructCustomization::GetToolTip) .Text_Raw(this, &FTemplateStringStructCustomization::GetText) .ResolvedText_Raw(this, &FTemplateStringStructCustomization::GetResolvedText) .OnTextChanged(this, &FTemplateStringStructCustomization::SetText) ]
```

<a id="sym-1029375"></a>

## FTemplateStringStructCustomization::GetText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 48 · function

```
FText FTemplateStringStructCustomization::GetText() const
```

AST · строки 48–59

```
50 Если (TemplateStringProperty.IsValid())
52   Объявляет — FString TemplateString;
53   Вызывает TemplateStringProperty->GetValue(TemplateString)
55   Возвращает FText::FromString(TemplateString)
58 Возвращает FText::GetEmpty()
```

<a id="sym-1029376"></a>

## FTemplateStringStructCustomization::GetResolvedText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 61 · function

```
FText FTemplateStringStructCustomization::GetResolvedText() const
```

AST · строки 61–76

```
63 Если (ResolvedStringProperty.IsValid())
65   Объявляет — FText ResolvedString;
66   Вызывает ResolvedStringProperty->GetValue(ResolvedString)
68   Если (!ResolvedString.IsEmpty())
70     Возвращает ResolvedString
75 Возвращает GetText()
```

<a id="sym-1029377"></a>

## FTemplateStringStructCustomization::SetText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 78 · function

```
void FTemplateStringStructCustomization::SetText(const FText & InNewText) const
```

AST · строки 78–84

```
80 Если (TemplateStringProperty.IsValid())
82   Вызывает TemplateStringProperty->SetValue(InNewText.ToString())
```

<a id="sym-1029378"></a>

## FTemplateStringStructCustomization::GetToolTip

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 86 · function

```
FText FTemplateStringStructCustomization::GetToolTip() const
```

AST · строки 86–119

```
88 Объявляет — static const FText EmptyText = FText::GetEmpty();
90 Если (TemplateStringProperty.IsValid())
92   Если (CachedTooltip.IsEmpty())
94     Объявляет — FTextBuilder TextBuilder;
95     Если (TemplateStringProperty->GetParentHandle().IsValid())
97       Вызывает TextBuilder.AppendLine(TemplateStringProperty->GetParentHandle()->GetToolTipText())
100     Объявляет — const TArray<FString>& ValidArgs = GetValidArguments();
101     Если (!ValidArgs.IsEmpty())
103       Вызывает TextBuilder.AppendLine(LOCTEXT("ValidArgs_ToolTipHeading", "Valid Arguments:"))
104       Вызывает TextBuilder.Indent()
106       Перебор — for(const FString& Arg : ValidArgs)
108         Вызывает TextBuilder.AppendLine(Arg)
112     Записывает в CachedTooltip значение TextBuilder.ToText()
115   Возвращает CachedTooltip
118 Возвращает EmptyText
```

<a id="sym-1029379"></a>

## FTemplateStringStructCustomization::GetValidArguments

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 121 · function

```
const TArray<FString> & FTemplateStringStructCustomization::GetValidArguments() const
```

Границы Ctags · строки 121–140

```
123 Объявляет — static TArray<FString> EmptyArray;
125 Если (TemplateStringProperty.IsValid())
127   Если (ValidArguments.IsEmpty())
129     Если (TemplateStringProperty->GetParentHandle()->HasMetaData(TEXT("ValidArgs")))
131       Объявляет — const FString ValidArgStr = TemplateStringProperty->GetParentHandle()->GetMetaData(TEXT("ValidArgs"));
132       Вызывает ValidArgStr.ParseIntoArrayWS(ValidArguments, TEXT(","), true)
136   Возвращает ValidArguments
139 Возвращает EmptyArray
```

<a id="sym-1029380"></a>

## FTemplateStringStructCustomization::OnResetToDefault

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.cpp, строка 142 · function

```
void FTemplateStringStructCustomization::OnResetToDefault()
```

AST · строки 142–153

```
144 Если (TemplateStringProperty.IsValid())
146   Вызывает TemplateStringProperty->ResetToDefault()
149 Если (ResolvedStringProperty.IsValid())
151   Вызывает ResolvedStringProperty->ResetToDefault()
```

<a id="sym-1029381"></a>

## FTemplateStringStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FTemplateStringStructCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FTemplateStringStructCustomization())
```

<a id="sym-1029382"></a>

## FTemplateStringStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 31 · prototype

```
void FTemplateStringStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029373)

<a id="sym-1029383"></a>

## FTemplateStringStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 32 · prototype

```
void FTemplateStringStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029374)

<a id="sym-1029384"></a>

## FTemplateStringStructCustomization::GetText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 36 · prototype

```
FText FTemplateStringStructCustomization::GetText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029375)

Комментарий исходника

```
Get the property string value (as FText).
```

<a id="sym-1029385"></a>

## FTemplateStringStructCustomization::GetResolvedText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 39 · prototype

```
FText FTemplateStringStructCustomization::GetResolvedText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029376)

Комментарий исходника

```
Get the property string value (as FText).
```

<a id="sym-1029386"></a>

## FTemplateStringStructCustomization::SetText

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 42 · prototype

```
void FTemplateStringStructCustomization::SetText(const FText & InNewText) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029377)

Комментарий исходника

```
Set the property string value (from FText).
```

<a id="sym-1029387"></a>

## FTemplateStringStructCustomization::GetToolTip

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 45 · prototype

```
FText FTemplateStringStructCustomization::GetToolTip() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029378)

Комментарий исходника

```
Get/Create tooltip, with list of valid arguments.
```

<a id="sym-1029388"></a>

## FTemplateStringStructCustomization::GetValidArguments

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 48 · prototype

```
const TArray<FString> & FTemplateStringStructCustomization::GetValidArguments() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029379)

Комментарий исходника

```
Get the list of valid arguments.
```

<a id="sym-1029389"></a>

## FTemplateStringStructCustomization::OnResetToDefault

Source/Editor/DetailCustomizations/Private/TemplateStringStructCustomization.h, строка 51 · prototype

```
void FTemplateStringStructCustomization::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029380)

Комментарий исходника

```
Custom behavior that clears both the Template and Resolved strings.
```

<a id="sym-1029390"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::FEditableTextPropertyHandle

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 17 · function

```
__anon66aa50a20111::FEditableTextPropertyHandle::FEditableTextPropertyHandle(const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedPtr<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 17–23

```
18 Инициализирует — : PropertyHandle(InPropertyHandle) , PropertyUtilities(InPropertyUtilities)
21 Объявляет — static const FName NAME_MaxLength = "MaxLength";
22 Записывает в MaxLength значение PropertyHandle->IsValidHandle() ? PropertyHandle->GetIntMetaData(NAME_MaxLength) : 0
```

<a id="sym-1029391"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::IsMultiLineText

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 25 · function

```
bool __anon66aa50a20111::FEditableTextPropertyHandle::IsMultiLineText() const
```

AST · строки 25–29

```
27 Объявляет — static const FName NAME_MultiLine = "MultiLine";
28 Возвращает PropertyHandle->IsValidHandle() && PropertyHandle->GetBoolMetaData(NAME_MultiLine)
```

<a id="sym-1029392"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::IsPassword

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 31 · function

```
bool __anon66aa50a20111::FEditableTextPropertyHandle::IsPassword() const
```

AST · строки 31–35

```
33 Объявляет — static const FName NAME_PasswordField = "PasswordField";
34 Возвращает PropertyHandle->IsValidHandle() && PropertyHandle->GetBoolMetaData(NAME_PasswordField)
```

<a id="sym-1029393"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::IsReadOnly

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 37 · function

```
bool __anon66aa50a20111::FEditableTextPropertyHandle::IsReadOnly() const
```

AST · строки 37–40

```
39 Возвращает !PropertyHandle->IsValidHandle() || PropertyHandle->IsEditConst()
```

<a id="sym-1029394"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::IsDefaultValue

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 42 · function

```
bool __anon66aa50a20111::FEditableTextPropertyHandle::IsDefaultValue() const
```

AST · строки 42–45

```
44 Возвращает PropertyHandle->IsValidHandle() && !PropertyHandle->DiffersFromDefault()
```

<a id="sym-1029395"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::GetToolTipText

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 47 · function

```
FText __anon66aa50a20111::FEditableTextPropertyHandle::GetToolTipText() const
```

AST · строки 47–52

```
49 Возвращает (PropertyHandle->IsValidHandle()) ? PropertyHandle->GetToolTipText() : FText::GetEmpty()
```

<a id="sym-1029396"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::GetNumTexts

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 54 · function

```
int32 __anon66aa50a20111::FEditableTextPropertyHandle::GetNumTexts() const
```

AST · строки 54–59

```
56 Возвращает (PropertyHandle->IsValidHandle()) ? PropertyHandle->GetNumPerObjectValues() : 0
```

<a id="sym-1029397"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::GetText

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 61 · function

```
FText __anon66aa50a20111::FEditableTextPropertyHandle::GetText(const int32 InIndex) const
```

AST · строки 61–77

```
63 Если (PropertyHandle->IsValidHandle())
65   Объявляет — FString ObjectValue;
66   Если (PropertyHandle->GetPerObjectValue(InIndex, ObjectValue) == FPropertyAccess::Success)
68     Объявляет — FText TextValue;
69     Если (FTextStringHelper::ReadFromBuffer(*ObjectValue, TextValue))
71       Возвращает TextValue
76 Возвращает FText::GetEmpty()
```

<a id="sym-1029398"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::SetText

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 79 · function

```
void __anon66aa50a20111::FEditableTextPropertyHandle::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 79–87

```
81 Если (PropertyHandle->IsValidHandle())
83   Объявляет — FString ObjectValue;
84   Вызывает FTextStringHelper::WriteToBuffer(ObjectValue, InText)
85   Вызывает PropertyHandle->SetPerObjectValue(InIndex, ObjectValue)
```

<a id="sym-1029399"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::IsValidText

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 89 · function

```
bool __anon66aa50a20111::FEditableTextPropertyHandle::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

AST · строки 89–98

```
91 Если (MaxLength > 0 && InText.ToString().Len() > MaxLength)
93   Записывает в OutErrorMsg значение FText::Format(NSLOCTEXT("PropertyEditor", "PropertyTextTooLongError", "This value is too long ({0}/{1} characters)"), InText.ToString().Len(), MaxLength)
94   Возвращает false
97 Возвращает true
```

<a id="sym-1029400"></a>

## __anon66aa50a20111::FEditableTextPropertyHandle::GetStableTextId

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 101 · function

```
void __anon66aa50a20111::FEditableTextPropertyHandle::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

AST · строки 101–135

```
103 Если (PropertyHandle->IsValidHandle())
105   Объявляет — static const FName NAME_UniqueIdWhenEditedOnDefault = "UniqueIdWhenEditedOnDefault";
106   Объявляет — static const FName NAME_UniqueIdWhenEditedOnInstance = "UniqueIdWhenEditedOnInstance";
108   Объявляет — UPackage* PropertyPackage = nullptr;
109   Объявляет — bool bForceUniqueId = false;
114   Объявляет — TArray<UObject*> PropertyObjects;
115   Вызывает PropertyHandle->GetOuterObjects(PropertyObjects)
117   Если (PropertyObjects.IsValidIndex(InIndex) && PropertyObjects[InIndex])
119     Записывает в PropertyPackage значение PropertyObjects[InIndex]->GetPackage()
120     Записывает в bForceUniqueId значение PropertyHandle->HasMetaData(PropertyObjects[InIndex]->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) ? NAME_UniqueIdWhenEditedOnDefault : NAME_UniqueIdWhenEditedOnInstance)
123   Если (!PropertyPackage || PropertyPackage == GetTransientPackage())
125     Объявляет — TArray<UPackage*> PropertyPackages;
126     Вызывает PropertyHandle->GetOuterPackages(PropertyPackages)
128     Вызывает check(PropertyPackages.IsValidIndex(InIndex))
129     Записывает в PropertyPackage значение PropertyPackages[InIndex]
132   Вызывает ensureAlwaysMsgf(PropertyPackage, TEXT("A package must be available for key stabilization to work correctly. Did you forget to set the package on a FStructOnScope?"))
133   Вызывает StaticStableTextId(PropertyPackage, InEditAction, InTextSource, InProposedNamespace, bForceUniqueId ? FString() : InProposedKey, OutStableNamespace, OutStableKey)
```

<a id="sym-1029401"></a>

## FTextCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 147 · function

```
void FTextCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

AST · строки 147–164

```
149 Объявляет — TSharedRef<IEditableTextProperty> EditableTextProperty = MakeShareable(new FEditableTextPropertyHandle(InPropertyHandle, PropertyTypeCustomizationUtils.GetPropertyUtilities()));
150 Объявляет — const bool bIsMultiLine = EditableTextProperty->IsMultiLineText();
152 Операция — HeaderRow.FilterString(InPropertyHandle->GetPropertyDisplayName()) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(bIsMultiLine ? 250.f : 125.f) .MaxDesiredWidth(600.f) [ SNew(STextPropertyEditableTextBox, EditableTextProperty) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ]
```

<a id="sym-1029402"></a>

## FTextCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TextCustomization.cpp, строка 166 · function

```
void FTextCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

AST · строки 166–169

```
167 Пустое тело функции.
```

<a id="sym-1029403"></a>

## FTextCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/TextCustomization.h, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FTextCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FTextCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MakeShareable( new FTextCustomization )
```

<a id="sym-1029404"></a>

## FTextCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TextCustomization.h, строка 16 · prototype

```
void FTextCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029401)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029405"></a>

## FTextCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TextCustomization.h, строка 17 · prototype

```
void FTextCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029402)

<a id="sym-1029406"></a>

## FTextureCubeArrayDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FTextureCubeArrayDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTextureCubeArrayDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FTextureCubeArrayDetails)
```

<a id="sym-1029407"></a>

## FTextureCubeArrayDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 22 · function

```
void FTextureCubeArrayDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–69

```
24 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
25 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
27 Если (Objects.Num() != 1)
29   Завершает вызов без значения
32 Записывает в TextureCubeArrayPtr значение Cast<UTextureCubeArray>(Objects[0].Get())
33 Если (!TextureCubeArrayPtr.IsValid())
35   Завершает вызов без значения
38 Объявляет — IDetailCategoryBuilder& SourceCubeCategory = DetailBuilder.EditCategory("SourceCube");
41 Вызывает SourceCubeCategory.AddCustomRow(LOCTEXT("MismatchWarningFilter", "Mismatch Warning"), false) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.f, 4.f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message_Lambda([this]() -> FText { return GetErrorText(); }) ] ] .Visibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { return GetErrorVisibility(); }))
58 Объявляет — TSharedPtr<IPropertyHandle> SourceTexturesHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UTextureCubeArray, SourceTextures));
61 Если (SourceTexturesHandle.IsValid() && SourceTexturesHandle->IsValidHandle())
63   Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShareable(new FDetailArrayBuilder(SourceTexturesHandle.ToSharedRef()));
65   Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FTextureCubeArrayDetails::OnGenerateArrayElementWidget))
67   Вызывает SourceCubeCategory.AddCustomBuilder(ArrayBuilder, false)
```

<a id="sym-1029408"></a>

## FTextureCubeArrayDetails::CustomizeDetails::__anone93d5af90102

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 49 · function

```
FText FTextureCubeArrayDetails::CustomizeDetails::__anone93d5af90102()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [this]
49 Возвращает GetErrorText()
```

<a id="sym-1029409"></a>

## FTextureCubeArrayDetails::CustomizeDetails::__anone93d5af90202

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 53 · function

```
EVisibility FTextureCubeArrayDetails::CustomizeDetails::__anone93d5af90202()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Возвращает GetErrorVisibility()
```

<a id="sym-1029410"></a>

## FTextureCubeArrayDetails::OnGenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 71 · function

```
void FTextureCubeArrayDetails::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> ElementHandle,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 71–101

```
74 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(ElementHandle);
76 Объявляет — TSharedPtr<SWidget> NameWidget;
77 Объявляет — TSharedPtr<SWidget> ValueWidget;
78 Объявляет — FDetailWidgetRow Row;
79 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
81 Вызывает SAssignNew(ValueWidget, SObjectPropertyEntryBox) .PropertyHandle(ElementHandle) .AllowedClass(UTextureCube::StaticClass()) .AllowClear(true) .DisplayThumbnail(true) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FTextureCubeArrayDetails::ShouldFilterCubeAsset, ElementIndex))
88 Операция — PropertyRow.CustomWidget() .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
```

<a id="sym-1029411"></a>

## FindFirstValidSource

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 103 · function

```
const FTextureSource * FindFirstValidSource(const UTextureCubeArray * Tex)
```

AST · строки 103–115

```
105 Объявляет — const FTextureSource* FirstValidSource = nullptr;
106 Перебор — for (const TObjectPtr<UTextureCube>& SourceTexture : Tex->SourceTextures)
108   Если (SourceTexture && SourceTexture->Source.IsValid())
110     Записывает в FirstValidSource значение &SourceTexture->Source
111     Выходит из ближайшего цикла или switch — break;
114 Возвращает FirstValidSource
```

<a id="sym-1029412"></a>

## FTextureCubeArrayDetails::ShouldFilterCubeAsset

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 117 · function

```
bool FTextureCubeArrayDetails::ShouldFilterCubeAsset(const FAssetData & AssetData,int32 ElementIndex) const
```

AST · строки 117–173

```
119 Если (!TextureCubeArrayPtr.IsValid())
121   Возвращает false
124 Объявляет — const TArray<TObjectPtr<UTextureCube>>& SourceTextures = TextureCubeArrayPtr->SourceTextures;
132 Объявляет — const FTextureSource* ReferenceSource = nullptr;
133 Цикл — for (int32 i = 0; i < SourceTextures.Num(); ++i)
135   Если (i != ElementIndex && SourceTextures[i] && SourceTextures[i]->Source.IsValid())
137     Записывает в ReferenceSource значение &SourceTextures[i]->Source
138     Выходит из ближайшего цикла или switch — break;
142 Если (!ReferenceSource)
144   Возвращает false
148 Объявляет — FString DimensionsStr;
149 Если (!AssetData.GetTagValue(FName("Dimensions"), DimensionsStr))
151   Возвращает false
155 Объявляет — int32 CandidateSizeX = 0;
156 Объявляет — int32 CandidateSizeY = 0;
158 Объявляет — TArray<FString> Parts;
159 Вызывает DimensionsStr.ParseIntoArray(Parts, TEXT("x"), true)
160 Если (Parts.Num() >= 2)
162   Записывает в CandidateSizeX значение FCString::Atoi(*Parts[0])
163   Записывает в CandidateSizeY значение FCString::Atoi(*Parts[1])
167 Если (CandidateSizeX != ReferenceSource->GetSizeX() || CandidateSizeY != ReferenceSource->GetSizeY())
169   Возвращает true
172 Возвращает false
```

<a id="sym-1029413"></a>

## FTextureCubeArrayDetails::GetErrorVisibility

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 175 · function

```
EVisibility FTextureCubeArrayDetails::GetErrorVisibility() const
```

AST · строки 175–204

```
177 Если (!TextureCubeArrayPtr.IsValid())
179   Возвращает EVisibility::Collapsed
182 Объявляет — const FTextureSource* FirstValidSource;
183 Если (!(FirstValidSource = FindFirstValidSource(TextureCubeArrayPtr.Get())))
185   Возвращает EVisibility::Collapsed
188 Перебор — for (const TObjectPtr<UTextureCube>& Tex : TextureCubeArrayPtr->SourceTextures)
190   Если (!Tex || !Tex->Source.IsValid())
192     Переходит к следующей итерации — continue;
195   Если (Tex->Source.GetSizeX() != FirstValidSource->GetSizeX() || Tex->Source.GetSizeY() != FirstValidSource->GetSizeY() || Tex->Source.GetNumSlices() != FirstValidSource->GetNumSlices())
199     Возвращает EVisibility::Visible
203 Возвращает EVisibility::Collapsed
```

<a id="sym-1029414"></a>

## FTextureCubeArrayDetails::GetErrorText

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.cpp, строка 206 · function

```
FText FTextureCubeArrayDetails::GetErrorText() const
```

AST · строки 206–288

```
208 Если (!TextureCubeArrayPtr.IsValid())
210   Возвращает FText::GetEmpty()
213 Объявляет — const TArray<TObjectPtr<UTextureCube>>& SourceTextures = TextureCubeArrayPtr->SourceTextures;
216 Объявляет — const UTextureCube* FirstValid = nullptr;
217 Перебор — for (const TObjectPtr<UTextureCube>& Tex : SourceTextures)
219   Если (Tex && Tex->Source.IsValid())
221     Записывает в FirstValid значение Tex
222     Выходит из ближайшего цикла или switch — break;
226 Если (!FirstValid)
228   Возвращает FText::GetEmpty()
231 Объявляет — const int32 ExpectedSizeX = (int32)FirstValid->Source.GetSizeX();
232 Объявляет — const int32 ExpectedSizeY = (int32)FirstValid->Source.GetSizeY();
233 Объявляет — const int32 ExpectedSlices = FirstValid->Source.GetNumSlices();
234 Объявляет — const TCHAR* ExpectedType = ExpectedSlices == 6 ? TEXT("Cubemap") : TEXT("LongLat");
239 Объявляет — const UTextureCube* FirstMismatch = nullptr;
240 Объявляет — TStringBuilder<256> MismatchedIndices;
241 Цикл — for (int32 SourceTextureIndex = 0; SourceTextureIndex < SourceTextures.Num(); SourceTextureIndex++)
243   Объявляет — const TObjectPtr<UTextureCube>& Tex = SourceTextures[SourceTextureIndex];
244   Если (!Tex || !Tex->Source.IsValid())
246     Переходит к следующей итерации — continue;
249   Если (Tex->Source.GetSizeX() != ExpectedSizeX || Tex->Source.GetSizeY() != ExpectedSizeY || Tex->Source.GetNumSlices() != ExpectedSlices)
253     Если (!FirstMismatch)
255       Записывает в FirstMismatch значение Tex
258     Если (MismatchedIndices.Len() == 0)
260       Вызывает MismatchedIndices.Appendf(TEXT("%d"), SourceTextureIndex)
262     Иначе
264       Вызывает MismatchedIndices.Appendf(TEXT(", %d"), SourceTextureIndex)
271 Если (!FirstMismatch)
273   Возвращает FText::GetEmpty()
276 Возвращает FText::Format( LOCTEXT("SizeMismatchError", "Texture size or layout mismatch:\nExpected:  {0}x{1} ({2})  '{3}'\nMismatch:  {4}x{5} ({6})  '{7}'.\nMismatch indices: {8}"), FText::AsNumber(ExpectedSizeX), FText::AsNumber(ExpectedSizeY), FText::FromString(ExpectedType), FText::FromString(FirstValid->GetName()), FText::AsNumber(FirstMismatch->Source.GetSizeX()), FText::AsNumber(FirstMismatch->Source.GetSizeY()), FText::FromString(FirstMismatch->Source.GetNumSlices() == 6 ? TEXT("Cubemap") : TEXT("LongLat")), FText::FromString(FirstMismatch->GetName()), FText::FromString(MismatchedIndices.GetData()))
```

<a id="sym-1029415"></a>

## FTextureCubeArrayDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FTextureCubeArrayDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029406)

<a id="sym-1029416"></a>

## FTextureCubeArrayDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 20 · prototype

```
void FTextureCubeArrayDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029407)

<a id="sym-1029417"></a>

## FTextureCubeArrayDetails::ShouldFilterCubeAsset

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 24 · prototype

```
bool FTextureCubeArrayDetails::ShouldFilterCubeAsset(const FAssetData & AssetData,int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029412)

Комментарий исходника

```
Filter for array element asset pickers - blocks cubemaps that don't match the first entry's size/format.
```

<a id="sym-1029418"></a>

## FTextureCubeArrayDetails::OnGenerateArrayElementWidget

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 27 · prototype

```
void FTextureCubeArrayDetails::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> ElementHandle,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029410)

Комментарий исходника

```
Generates custom widget per array element with the filtered asset picker.
```

<a id="sym-1029419"></a>

## FTextureCubeArrayDetails::GetErrorText

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 30 · prototype

```
FText FTextureCubeArrayDetails::GetErrorText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029414)

Комментарий исходника

```
Dynamic error text describing which textures mismatch.
```

<a id="sym-1029420"></a>

## FTextureCubeArrayDetails::GetErrorVisibility

Source/Editor/DetailCustomizations/Private/TextureCubeArrayDetails.h, строка 33 · prototype

```
EVisibility FTextureCubeArrayDetails::GetErrorVisibility() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029413)

Комментарий исходника

```
Visible only when there's a size/format mismatch in the array.
```

<a id="sym-1029421"></a>

## FDeviceProfileTextureLODSettingsDetails::FDeviceProfileTextureLODSettingsDetails

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 47 · function

```
FDeviceProfileTextureLODSettingsDetails::FDeviceProfileTextureLODSettingsDetails(IDetailLayoutBuilder * InDetailBuilder)
```

AST · строки 47–59

```
48 Инициализирует — : DetailBuilder(InDetailBuilder)
50 Записывает в TextureLODSettingsPropertyNameHandle значение DetailBuilder->GetProperty("TextureLODGroups", UTextureLODSettings::StaticClass())
51 Записывает в LODGroupsArrayHandle значение TextureLODSettingsPropertyNameHandle->AsArray()
53 Объявляет — TArray<UObject*> OuterObjects;
54 Вызывает TextureLODSettingsPropertyNameHandle->GetOuterObjects(OuterObjects)
55 Если (OuterObjects.Num() == 1)
57   Записывает в DeviceProfile значение CastChecked<UDeviceProfile>(OuterObjects[0])
```

<a id="sym-1029422"></a>

## FDeviceProfileTextureLODSettingsDetails::CreateTextureGroupEntryRow

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 62 · function

```
void FDeviceProfileTextureLODSettingsDetails::CreateTextureGroupEntryRow(int32 GroupId,IDetailCategoryBuilder & DetailCategoryBuilder)
```

AST · строки 62–67

```
64 Объявляет — TSharedRef<IPropertyHandle> LODGroupElementHandle = LODGroupsArrayHandle->GetElement(GroupId);
66 Вызывает DetailCategoryBuilder.AddCustomBuilder(MakeShareable(new FTextureLODGroupLayout(DeviceProfile, (TextureGroup)GroupId)))
```

<a id="sym-1029423"></a>

## FDeviceProfileTextureLODSettingsDetails::CreateTextureLODSettingsPropertyView

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 70 · function

```
void FDeviceProfileTextureLODSettingsDetails::CreateTextureLODSettingsPropertyView()
```

AST с фрагментами · строки 70–79

```
72 Вызывает DetailBuilder->HideProperty(TextureLODSettingsPropertyNameHandle)
74 Объявляет — IDetailCategoryBuilder& TextureLODSettingsDetailCategory = DetailBuilder->EditCategory("Texture LOD Settings");
76 Операция — #define SETUPLODGROUP(GroupId) CreateTextureGroupEntryRow(GroupId, TextureLODSettingsDetailCategory);
77 Вызывает FOREACH_ENUM_TEXTUREGROUP(SETUPLODGROUP)
78 Операция — #undef SETUPLODGROUP
```

<a id="sym-1029424"></a>

## FTextureLODGroupLayout::FTextureLODGroupLayout

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 85 · function

```
FTextureLODGroupLayout::FTextureLODGroupLayout(const UDeviceProfile * InDeviceProfile,TextureGroup InGroupId)
```

AST с фрагментами · строки 85–92

```
87 Записывает в LodGroup значение &InDeviceProfile->GetTextureLODSettings()->GetTextureLODGroup(InGroupId)
89 Операция — #define POPULATE_MIPGENSETTINGS(MipGenSettingsId) AddToAvailableMipGenSettings(MipGenSettingsId);
90 Вызывает FOREACH_ENUM_TEXTUREMIPGENSETTINGS(POPULATE_MIPGENSETTINGS)
91 Операция — #undef POPULATE_MIPGENSETTINGS
```

<a id="sym-1029425"></a>

## FTextureLODGroupLayout::~FTextureLODGroupLayout

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 95 · function

```
FTextureLODGroupLayout::~FTextureLODGroupLayout()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1029426"></a>

## FTextureLODGroupLayout::AddToAvailableMipGenSettings

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 100 · function

```
void FTextureLODGroupLayout::AddToAvailableMipGenSettings(TextureMipGenSettings MipGenSettingsId)
```

AST · строки 100–103

```
102 Вызывает MipGenSettingsComboList.Add(MakeShareable(new TextureMipGenSettings(MipGenSettingsId)))
```

<a id="sym-1029427"></a>

## FTextureLODGroupLayout::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 105 · function

```
void FTextureLODGroupLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 105–116

```
107 Объявляет — UEnum* TextureGroupEnum = StaticEnum<TextureGroup>();
108 Объявляет — const FString& LODGroupName = TextureGroupEnum->GetMetaData(TEXT("DisplayName"), LodGroup->Group);
110 Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text(FText::FromString(LODGroupName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1029428"></a>

## FTextureLODGroupLayout::GenerateChildContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 120 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FTextureLODGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 120–310

```
124 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MinLODSize", "Min LOD Size")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinLODSize", "Min LOD Size")) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(1) .MaxValue(8192) .Value(this, &FTextureLODGroupLayout::GetMinLODSize) .OnValueChanged(this, &FTextureLODGroupLayout::OnMinLODSizeChanged) .OnValueCommitted(this, &FTextureLODGroupLayout::OnMinLODSizeCommitted) ]
144 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MaxLODSize", "Max LOD Size")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxLODSize", "Max LOD Size")) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(1) .MaxValue(8192) .Value(this, &FTextureLODGroupLayout::GetMaxLODSize) .OnValueChanged(this, &FTextureLODGroupLayout::OnMaxLODSizeChanged) .OnValueCommitted(this, &FTextureLODGroupLayout::OnMaxLODSizeCommitted) ]
164 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MaxLODSizeVT", "Max LOD Size VT")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxLODSizeVT", "Max LOD Size VT")) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(32768) .Value(this, &FTextureLODGroupLayout::GetMaxLODSizeVT) .OnValueChanged(this, &FTextureLODGroupLayout::OnMaxLODSizeVTChanged) .OnValueCommitted(this, &FTextureLODGroupLayout::OnMaxLODSizeVTCommitted) ]
185 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LODBias", "LOD Bias")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LODBias", "LOD Bias")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(-MAX_TEXTURE_MIP_COUNT) .MaxValue(MAX_TEXTURE_MIP_COUNT) .Value(this, &FTextureLODGroupLayout::GetLODBias) .OnValueChanged(this, &FTextureLODGroupLayout::OnLODBiasChanged) .OnValueCommitted(this, &FTextureLODGroupLayout::OnLODBiasCommitted) ]
205 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LODBiasVT_Row", "LOD Bias VT")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LODBiasVT_Name", "LOD Bias VT")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(-MAX_TEXTURE_MIP_COUNT) .MaxValue(MAX_TEXTURE_MIP_COUNT) .Value(this, &FTextureLODGroupLayout::GetLODBiasVT) .OnValueChanged(this, &FTextureLODGroupLayout::OnLODBiasVTChanged) .OnValueCommitted(this, &FTextureLODGroupLayout::OnLODBiasVTCommitted) ]
227 Объявляет — TSharedPtr<FName> NamePointPtr = MakeShareable(new FName(NAME_Point));
228 Вызывает FilterComboList.Add(NamePointPtr)
229 Объявляет — TSharedPtr<FName> NameLinearPtr = MakeShareable(new FName(NAME_Linear));
230 Вызывает FilterComboList.Add(NameLinearPtr)
231 Объявляет — TSharedPtr<FName> NameAnisoPtr = MakeShareable(new FName(NAME_Aniso));
232 Вызывает FilterComboList.Add(NameAnisoPtr)
234 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MinMagFilter", "MinMag Filter")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinMagFilter", "MinMag Filter")) ] .ValueContent() [ SNew(SComboBox< TSharedPtr<FName> >) .OptionsSource(&FilterComboList) .OnGenerateWidget(this, &FTextureLODGroupLayout::MakeMinMagFilterComboWidget) .OnSelectionChanged(this, &FTextureLODGroupLayout::OnMinMagFilterChanged) .ContentPadding(0.f) .Content() [ SNew(STextBlock) .Text(this, &FTextureLODGroupLayout::GetMinMagFilterComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FTextureLODGroupLayout::GetMinMagFilterComboBoxToolTip) ] ]
259 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MipFilter", "Mip Filter")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MipFilter", "Mip Filter")) ] .ValueContent() [ SNew(SComboBox< TSharedPtr<FName> >) .OptionsSource(&FilterComboList) .OnGenerateWidget(this, &FTextureLODGroupLayout::MakeMipFilterComboWidget) .OnSelectionChanged(this, &FTextureLODGroupLayout::OnMipFilterChanged) .ContentPadding(0.f) .Content() [ SNew(STextBlock) .Text(this, &FTextureLODGroupLayout::GetMipFilterComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FTextureLODGroupLayout::GetMipFilterComboBoxToolTip) ] ]
286 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MipGenSettings", "Mip Gen Settings")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MipGenSettings", "Mip Gen Settings")) ] .ValueContent() [ SNew(SComboBox< TSharedPtr<TextureMipGenSettings> >) .OptionsSource(&MipGenSettingsComboList) .OnGenerateWidget(this, &FTextureLODGroupLayout::MakeMipGenSettingsComboWidget) .OnSelectionChanged(this, &FTextureLODGroupLayout::OnMipGenSettingsChanged) .ContentPadding(0.f) .Content() [ SNew(STextBlock) .Text(this, &FTextureLODGroupLayout::GetMipGenSettingsComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FTextureLODGroupLayout::GetMipGenSettingsComboBoxToolTip) ] ]
```

<a id="sym-1029429"></a>

## FTextureLODGroupLayout::GetMinLODSize

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 314 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION uint32 FTextureLODGroupLayout::GetMinLODSize() const
```

AST · строки 314–317

```
316 Возвращает LodGroup->MinLODSize
```

<a id="sym-1029430"></a>

## FTextureLODGroupLayout::OnMinLODSizeChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 319 · function

```
void FTextureLODGroupLayout::OnMinLODSizeChanged(uint32 NewValue)
```

Выполняет присваивание LodGroup->MinLODSize из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–322

```
321 Записывает в LodGroup->MinLODSize значение NewValue
```

<a id="sym-1029431"></a>

## FTextureLODGroupLayout::OnMinLODSizeCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 324 · function

```
void FTextureLODGroupLayout::OnMinLODSizeCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

Передаёт управление OnMinLODSizeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 324–331

```
330 Вызывает OnMinLODSizeChanged(NewValue)
```

<a id="sym-1029432"></a>

## FTextureLODGroupLayout::GetMaxLODSize

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 334 · function

```
uint32 FTextureLODGroupLayout::GetMaxLODSize() const
```

AST · строки 334–337

```
336 Возвращает LodGroup->MaxLODSize
```

<a id="sym-1029433"></a>

## FTextureLODGroupLayout::OnMaxLODSizeChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 339 · function

```
void FTextureLODGroupLayout::OnMaxLODSizeChanged(uint32 NewValue)
```

Выполняет присваивание LodGroup->MaxLODSize из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в LodGroup->MaxLODSize значение NewValue
```

<a id="sym-1029434"></a>

## FTextureLODGroupLayout::OnMaxLODSizeCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 344 · function

```
void FTextureLODGroupLayout::OnMaxLODSizeCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

Передаёт управление OnMaxLODSizeChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 344–351

```
350 Вызывает OnMaxLODSizeChanged(NewValue)
```

<a id="sym-1029435"></a>

## FTextureLODGroupLayout::GetMaxLODSizeVT

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 354 · function

```
uint32 FTextureLODGroupLayout::GetMaxLODSizeVT() const
```

AST · строки 354–357

```
356 Возвращает LodGroup->MaxLODSize_VT
```

<a id="sym-1029436"></a>

## FTextureLODGroupLayout::OnMaxLODSizeVTChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 359 · function

```
void FTextureLODGroupLayout::OnMaxLODSizeVTChanged(uint32 NewValue)
```

Выполняет присваивание LodGroup->MaxLODSize_VT из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–362

```
361 Записывает в LodGroup->MaxLODSize_VT значение NewValue
```

<a id="sym-1029437"></a>

## FTextureLODGroupLayout::OnMaxLODSizeVTCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 364 · function

```
void FTextureLODGroupLayout::OnMaxLODSizeVTCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

Передаёт управление OnMaxLODSizeVTChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает OnMaxLODSizeVTChanged(NewValue)
```

<a id="sym-1029438"></a>

## FTextureLODGroupLayout::GetLODBias

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 370 · function

```
int32 FTextureLODGroupLayout::GetLODBias() const
```

AST · строки 370–373

```
372 Возвращает LodGroup->LODBias
```

<a id="sym-1029439"></a>

## FTextureLODGroupLayout::OnLODBiasChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 375 · function

```
void FTextureLODGroupLayout::OnLODBiasChanged(int32 NewValue)
```

Выполняет присваивание LodGroup->LODBias из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–378

```
377 Записывает в LodGroup->LODBias значение NewValue
```

<a id="sym-1029440"></a>

## FTextureLODGroupLayout::OnLODBiasCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 380 · function

```
void FTextureLODGroupLayout::OnLODBiasCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

Передаёт управление OnLODBiasChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 380–387

```
386 Вызывает OnLODBiasChanged(NewValue)
```

<a id="sym-1029441"></a>

## FTextureLODGroupLayout::GetLODBiasVT

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 389 · function

```
int32 FTextureLODGroupLayout::GetLODBiasVT() const
```

AST · строки 389–392

```
391 Возвращает LodGroup->LODBias_VT
```

<a id="sym-1029442"></a>

## FTextureLODGroupLayout::OnLODBiasVTChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 394 · function

```
void FTextureLODGroupLayout::OnLODBiasVTChanged(int32 NewValue)
```

Выполняет присваивание LodGroup->LODBias_VT из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в LodGroup->LODBias_VT значение NewValue
```

<a id="sym-1029443"></a>

## FTextureLODGroupLayout::OnLODBiasVTCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 399 · function

```
void FTextureLODGroupLayout::OnLODBiasVTCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

Передаёт управление OnLODBiasVTChanged с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает OnLODBiasVTChanged(NewValue)
```

<a id="sym-1029444"></a>

## FTextureLODGroupLayout::MakeMinMagFilterComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 405 · function

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMinMagFilterComboWidget(TSharedPtr<FName> InItem)
```

AST · строки 405–408

```
407 Возвращает SNew(STextBlock).Text(FText::FromName(*InItem)).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1029445"></a>

## FTextureLODGroupLayout::OnMinMagFilterChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 410 · function

```
void FTextureLODGroupLayout::OnMinMagFilterChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 410–418

```
413 Если (SelectInfo != ESelectInfo::Direct)
415   Объявляет — FName NewValue = *NewSelection.Get();
416   Записывает в LodGroup->MinMagFilter значение NewValue
```

<a id="sym-1029446"></a>

## FTextureLODGroupLayout::GetMinMagFilterComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 420 · function

```
FText FTextureLODGroupLayout::GetMinMagFilterComboBoxToolTip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает FText::GetEmpty()
```

<a id="sym-1029447"></a>

## FTextureLODGroupLayout::GetMinMagFilterComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 425 · function

```
FText FTextureLODGroupLayout::GetMinMagFilterComboBoxContent() const
```

Возвращает результат FText::FromName с аргументами LodGroup->MinMagFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает FText::FromName(LodGroup->MinMagFilter)
```

<a id="sym-1029448"></a>

## FTextureLODGroupLayout::MakeMipFilterComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 431 · function

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMipFilterComboWidget(TSharedPtr<FName> InItem)
```

AST · строки 431–434

```
433 Возвращает SNew(STextBlock).Text(FText::FromName(*InItem)).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1029449"></a>

## FTextureLODGroupLayout::OnMipFilterChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 436 · function

```
void FTextureLODGroupLayout::OnMipFilterChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 436–444

```
439 Если (SelectInfo != ESelectInfo::Direct)
441   Объявляет — FName NewValue = *NewSelection.Get();
442   Записывает в LodGroup->MipFilter значение NewValue
```

<a id="sym-1029450"></a>

## FTextureLODGroupLayout::GetMipFilterComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 446 · function

```
FText FTextureLODGroupLayout::GetMipFilterComboBoxToolTip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает FText::GetEmpty()
```

<a id="sym-1029451"></a>

## FTextureLODGroupLayout::GetMipFilterComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 451 · function

```
FText FTextureLODGroupLayout::GetMipFilterComboBoxContent() const
```

Возвращает результат FText::FromName с аргументами LodGroup->MipFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FText::FromName(LodGroup->MipFilter)
```

<a id="sym-1029452"></a>

## FTextureLODGroupLayout::MakeMipGenSettingsComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 457 · function

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMipGenSettingsComboWidget(TSharedPtr<TextureMipGenSettings> InItem)
```

AST · строки 457–463

```
459 Объявляет — UEnum* TextureGroupEnum = StaticEnum<TextureMipGenSettings>();
460 Объявляет — const FString& MipGenSettingsName = TextureGroupEnum->GetMetaData(TEXT("DisplayName"), TextureGroupEnum->GetIndexByValue(*InItem.Get()));
462 Возвращает SNew(STextBlock).Text(FText::FromString(MipGenSettingsName)).Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1029453"></a>

## FTextureLODGroupLayout::OnMipGenSettingsChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 465 · function

```
void FTextureLODGroupLayout::OnMipGenSettingsChanged(TSharedPtr<TextureMipGenSettings> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 465–473

```
468 Если (SelectInfo != ESelectInfo::Direct)
470   Объявляет — TextureMipGenSettings NewValue = *NewSelection.Get();
471   Записывает в LodGroup->MipGenSettings значение NewValue
```

<a id="sym-1029454"></a>

## FTextureLODGroupLayout::GetMipGenSettingsComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 475 · function

```
FText FTextureLODGroupLayout::GetMipGenSettingsComboBoxToolTip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает FText::GetEmpty()
```

<a id="sym-1029455"></a>

## FTextureLODGroupLayout::GetMipGenSettingsComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.cpp, строка 480 · function

```
FText FTextureLODGroupLayout::GetMipGenSettingsComboBoxContent() const
```

AST · строки 480–486

```
482 Объявляет — UEnum* TextureGroupEnum = StaticEnum<TextureMipGenSettings>();
483 Объявляет — const FString& MipGenSettingsName = TextureGroupEnum->GetMetaData(TEXT("DisplayName"), TextureGroupEnum->GetIndexByValue(LodGroup->MipGenSettings));
485 Возвращает FText::FromString(MipGenSettingsName)
```

<a id="sym-1029456"></a>

## FTextureLODGroupLayout::FTextureLODGroupLayout

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 31 · prototype

```
FTextureLODGroupLayout::FTextureLODGroupLayout(const class UDeviceProfile * InDeviceProfile,TextureGroup GroupId)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029424)

<a id="sym-1029457"></a>

## FTextureLODGroupLayout::~FTextureLODGroupLayout

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 32 · prototype

```
FTextureLODGroupLayout::~FTextureLODGroupLayout()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029425)

<a id="sym-1029458"></a>

## FTextureLODGroupLayout::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 35 · function

```
void FTextureLODGroupLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1029459"></a>

## FTextureLODGroupLayout::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 36 · prototype

```
void FTextureLODGroupLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029427)

<a id="sym-1029460"></a>

## FTextureLODGroupLayout::GenerateChildContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 37 · prototype

```
void FTextureLODGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1029461"></a>

## FTextureLODGroupLayout::Tick

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 38 · function

```
void FTextureLODGroupLayout::Tick(float DeltaTime)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1029462"></a>

## FTextureLODGroupLayout::RequiresTick

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 39 · function

```
bool FTextureLODGroupLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1029463"></a>

## FTextureLODGroupLayout::GetName

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 40 · function

```
FName FTextureLODGroupLayout::GetName() const
```

AST · строки 40–40

```
40 Объявляет — static FName TextureLODGroup("TextureLODGroup");
40 Возвращает TextureLODGroup
```

<a id="sym-1029464"></a>

## FTextureLODGroupLayout::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 41 · function

```
bool FTextureLODGroupLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1029465"></a>

## FTextureLODGroupLayout::GetMinLODSize

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 47 · prototype

```
uint32 FTextureLODGroupLayout::GetMinLODSize() const
```

Комментарий исходника

```
Controls for the Min LOD Size property editing
```

<a id="sym-1029466"></a>

## FTextureLODGroupLayout::OnMinLODSizeChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 48 · prototype

```
void FTextureLODGroupLayout::OnMinLODSizeChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029430)

<a id="sym-1029467"></a>

## FTextureLODGroupLayout::OnMinLODSizeCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 49 · prototype

```
void FTextureLODGroupLayout::OnMinLODSizeCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029431)

<a id="sym-1029468"></a>

## FTextureLODGroupLayout::GetMaxLODSize

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 52 · prototype

```
uint32 FTextureLODGroupLayout::GetMaxLODSize() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029432)

Комментарий исходника

```
Controls for the Max LOD Size property editing
```

<a id="sym-1029469"></a>

## FTextureLODGroupLayout::OnMaxLODSizeChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 53 · prototype

```
void FTextureLODGroupLayout::OnMaxLODSizeChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029433)

<a id="sym-1029470"></a>

## FTextureLODGroupLayout::OnMaxLODSizeCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 54 · prototype

```
void FTextureLODGroupLayout::OnMaxLODSizeCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029434)

<a id="sym-1029471"></a>

## FTextureLODGroupLayout::GetMaxLODSizeVT

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 57 · prototype

```
uint32 FTextureLODGroupLayout::GetMaxLODSizeVT() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029435)

Комментарий исходника

```
Controls for the Max LOD Size VT property editing
```

<a id="sym-1029472"></a>

## FTextureLODGroupLayout::OnMaxLODSizeVTChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 58 · prototype

```
void FTextureLODGroupLayout::OnMaxLODSizeVTChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029436)

<a id="sym-1029473"></a>

## FTextureLODGroupLayout::OnMaxLODSizeVTCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 59 · prototype

```
void FTextureLODGroupLayout::OnMaxLODSizeVTCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029437)

<a id="sym-1029474"></a>

## FTextureLODGroupLayout::GetLODBias

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 62 · prototype

```
int32 FTextureLODGroupLayout::GetLODBias() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029438)

Комментарий исходника

```
Controls for the LOD Bias property editing
```

<a id="sym-1029475"></a>

## FTextureLODGroupLayout::OnLODBiasChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 63 · prototype

```
void FTextureLODGroupLayout::OnLODBiasChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029439)

<a id="sym-1029476"></a>

## FTextureLODGroupLayout::OnLODBiasCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 64 · prototype

```
void FTextureLODGroupLayout::OnLODBiasCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029440)

<a id="sym-1029477"></a>

## FTextureLODGroupLayout::GetLODBiasVT

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 67 · prototype

```
int32 FTextureLODGroupLayout::GetLODBiasVT() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029441)

Комментарий исходника

```
Controls for the LOD Bias VT property editing
```

<a id="sym-1029478"></a>

## FTextureLODGroupLayout::OnLODBiasVTChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 68 · prototype

```
void FTextureLODGroupLayout::OnLODBiasVTChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029442)

<a id="sym-1029479"></a>

## FTextureLODGroupLayout::OnLODBiasVTCommitted

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 69 · prototype

```
void FTextureLODGroupLayout::OnLODBiasVTCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029443)

<a id="sym-1029480"></a>

## FTextureLODGroupLayout::MakeMinMagFilterComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 72 · prototype

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMinMagFilterComboWidget(TSharedPtr<FName> InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029444)

Комментарий исходника

```
Controls for the MinMag Filter property editing
```

<a id="sym-1029481"></a>

## FTextureLODGroupLayout::OnMinMagFilterChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 73 · prototype

```
void FTextureLODGroupLayout::OnMinMagFilterChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029445)

<a id="sym-1029482"></a>

## FTextureLODGroupLayout::GetMinMagFilterComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 74 · prototype

```
FText FTextureLODGroupLayout::GetMinMagFilterComboBoxContent() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029447)

<a id="sym-1029483"></a>

## FTextureLODGroupLayout::GetMinMagFilterComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 75 · prototype

```
FText FTextureLODGroupLayout::GetMinMagFilterComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029446)

<a id="sym-1029484"></a>

## FTextureLODGroupLayout::MakeMipFilterComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 78 · prototype

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMipFilterComboWidget(TSharedPtr<FName> InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029448)

Комментарий исходника

```
Controls for the Mip Filter property editing
```

<a id="sym-1029485"></a>

## FTextureLODGroupLayout::OnMipFilterChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 79 · prototype

```
void FTextureLODGroupLayout::OnMipFilterChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029449)

<a id="sym-1029486"></a>

## FTextureLODGroupLayout::GetMipFilterComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 80 · prototype

```
FText FTextureLODGroupLayout::GetMipFilterComboBoxContent() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029451)

<a id="sym-1029487"></a>

## FTextureLODGroupLayout::GetMipFilterComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 81 · prototype

```
FText FTextureLODGroupLayout::GetMipFilterComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029450)

<a id="sym-1029488"></a>

## FTextureLODGroupLayout::MakeMipGenSettingsComboWidget

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 84 · prototype

```
TSharedRef<SWidget> FTextureLODGroupLayout::MakeMipGenSettingsComboWidget(TSharedPtr<TextureMipGenSettings> InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029452)

Комментарий исходника

```
Controls for the MipGenSettings property editing
```

<a id="sym-1029489"></a>

## FTextureLODGroupLayout::OnMipGenSettingsChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 85 · prototype

```
void FTextureLODGroupLayout::OnMipGenSettingsChanged(TSharedPtr<TextureMipGenSettings> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029453)

<a id="sym-1029490"></a>

## FTextureLODGroupLayout::GetMipGenSettingsComboBoxContent

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 86 · prototype

```
FText FTextureLODGroupLayout::GetMipGenSettingsComboBoxContent() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029455)

<a id="sym-1029491"></a>

## FTextureLODGroupLayout::GetMipGenSettingsComboBoxToolTip

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 87 · prototype

```
FText FTextureLODGroupLayout::GetMipGenSettingsComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029454)

<a id="sym-1029492"></a>

## FTextureLODGroupLayout::AddToAvailableMipGenSettings

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 99 · prototype

```
void FTextureLODGroupLayout::AddToAvailableMipGenSettings(TextureMipGenSettings MipGenSettingsId)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029426)

Комментарий исходника

```
Populate the Mip Gen Settings Combo Options
```

<a id="sym-1029493"></a>

## FDeviceProfileTextureLODSettingsDetails::FDeviceProfileTextureLODSettingsDetails

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 119 · prototype

```
FDeviceProfileTextureLODSettingsDetails::FDeviceProfileTextureLODSettingsDetails(IDetailLayoutBuilder * InDetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029421)

Комментарий исходника

```
Constructor for the parent property details view

@param InDetailsBuilder Where we are adding our property view to
```

<a id="sym-1029494"></a>

## FDeviceProfileTextureLODSettingsDetails::CreateTextureLODSettingsPropertyView

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 125 · prototype

```
void FDeviceProfileTextureLODSettingsDetails::CreateTextureLODSettingsPropertyView()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029423)

Комментарий исходника

```
Create the parent property view for the device profile
```

<a id="sym-1029495"></a>

## FDeviceProfileTextureLODSettingsDetails::CreateTextureGroupEntryRow

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 130 · prototype

```
void FDeviceProfileTextureLODSettingsDetails::CreateTextureGroupEntryRow(int32 GroupId,IDetailCategoryBuilder & DetailGroup)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029422)

Комментарий исходника

```
Create an editor for the provided LOD Group
```

<a id="sym-1029496"></a>

## FDeviceProfileTextureLODSettingsDetails::OnTextureLODSettingsPropertyChanged

Source/Editor/DetailCustomizations/Private/TextureLODSettingsDetails.h, строка 137 · prototype

```
void FDeviceProfileTextureLODSettingsDetails::OnTextureLODSettingsPropertyChanged()
```

Комментарий исходника

```
Delegate used when the device profiles parent is updated from any source.
```

<a id="sym-1029497"></a>

## FTimecodeDetailsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.cpp, строка 31 · function

```
void FTimecodeDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 31–54

```
33 Записывает в TimecodeProperty значение PropertyHandle
35 Операция — ChildBuilder.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FTimecodeDetailsCustomization::OnGetTimecodeText) .OnTextCommitted(this, &FTimecodeDetailsCustomization::OnTimecodeTextCommitted) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly_Lambda([this]() { return TimecodeProperty.IsValid() ? !TimecodeProperty->IsEditable() : false; }) ]
```

<a id="sym-1029498"></a>

## FTimecodeDetailsCustomization::CustomizeChildren::__anon80f193ed0102

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.cpp, строка 50 · function

```
FTimecodeDetailsCustomization::CustomizeChildren::__anon80f193ed0102()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Возвращает TimecodeProperty.IsValid() ? !TimecodeProperty->IsEditable() : false
```

<a id="sym-1029499"></a>

## FTimecodeDetailsCustomization::OnGetTimecodeText

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.cpp, строка 56 · function

```
FText FTimecodeDetailsCustomization::OnGetTimecodeText() const
```

AST · строки 56–68

```
58 Объявляет — TArray<void*> RawData;
59 Вызывает TimecodeProperty->AccessRawData(RawData)
61 Если (RawData.Num())
63   Объявляет — FString CurrentValue = ((FTimecode*)RawData[0])->ToString();
64   Возвращает FText::FromString(CurrentValue)
67 Возвращает FText::GetEmpty()
```

<a id="sym-1029500"></a>

## FTimecodeDetailsCustomization::OnTimecodeTextCommitted

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.cpp, строка 70 · function

```
void FTimecodeDetailsCustomization::OnTimecodeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 70–120

```
72 Объявляет — TArray<void*> RawData;
73 Вызывает TimecodeProperty->AccessRawData(RawData)
75 Если (RawData.Num())
77   Объявляет — TArray<FString> Splits;
78   Вызывает InText.ToString().ParseIntoArray(Splits, TEXT(":"))
80   Объявляет — const int NumSplits = Splits.Num();
81   Если (NumSplits > 0 && NumSplits <= 4)
83     Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetTimecodeProperty", "Edit {0}"), TimecodeProperty->GetPropertyDisplayName()))
85     Вызывает TimecodeProperty->NotifyPreChange()
86     Записывает в ((FTimecode*)RawData[0])->Hours значение FCString::Atoi(*Splits[0])
87     Записывает в ((FTimecode*)RawData[0])->Minutes значение NumSplits > 1 ? FCString::Atoi(*Splits[1]) : 0
89     Если (NumSplits > 2)
91       Объявляет — TArray<FString> SubSplits;
92       Вызывает Splits[2].ParseIntoArray(SubSplits, TEXT(";"))
94       Объявляет — const int NumSubSplits = SubSplits.Num();
96       Записывает в ((FTimecode*) RawData[0])->bDropFrameFormat значение NumSubSplits != 1 ? true : false
98       Если (((FTimecode*) RawData[0])->bDropFrameFormat)
100         Записывает в ((FTimecode*) RawData[0])->Seconds значение FCString::Atoi(*SubSplits[0])
101         Записывает в ((FTimecode*) RawData[0])->Frames значение NumSubSplits > 1 ? FCString::Atoi(*SubSplits[1]) : 0
103       Иначе
105         Записывает в ((FTimecode*) RawData[0])->Seconds значение FCString::Atoi(*Splits[2])
106         Записывает в ((FTimecode*) RawData[0])->Frames значение NumSplits > 3 ? FCString::Atoi(*Splits[3]) : 0
110     Вызывает TimecodeProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
111     Вызывает TimecodeProperty->NotifyFinishedChangingProperties()
113     Вызывает GEditor->EndTransaction()
115   Иначе
117     Вызывает UE_LOGF(LogTemp, Error, "Unexpected timecode format. Expected 4 values, got %d", Splits.Num())
```

<a id="sym-1029501"></a>

## FTimecodeDetailsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FTimecodeDetailsCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FTimecodeDetailsCustomization>()
```

<a id="sym-1029502"></a>

## FTimecodeDetailsCustomization::FTimecodeDetailsCustomization

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 25 · function

```
FTimecodeDetailsCustomization::FTimecodeDetailsCustomization()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1029503"></a>

## FTimecodeDetailsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 30 · function

```
void FTimecodeDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1029504"></a>

## FTimecodeDetailsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 31 · prototype

```
void FTimecodeDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029497)

<a id="sym-1029505"></a>

## FTimecodeDetailsCustomization::OnGetTimecodeText

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 34 · prototype

```
FText FTimecodeDetailsCustomization::OnGetTimecodeText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029499)

<a id="sym-1029506"></a>

## FTimecodeDetailsCustomization::OnTimecodeTextCommitted

Source/Editor/DetailCustomizations/Private/TimecodeDetailsCustomization.h, строка 35 · prototype

```
void FTimecodeDetailsCustomization::OnTimecodeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029500)

<a id="sym-1029507"></a>

## FTimespanStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 28 · function

```
void FTimespanStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1029508"></a>

## FTimespanStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 34 · function

```
void FTimespanStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–58

```
36 Записывает в PropertyHandle значение StructPropertyHandle
37 Записывает в InputValid значение true
39 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .IsEnabled(!PropertyHandle->IsEditConst()) .ForegroundColor(this, &FTimespanStructCustomization::HandleTextBoxForegroundColor) .OnTextChanged(this, &FTimespanStructCustomization::HandleTextBoxTextChanged) .OnTextCommitted(this, &FTimespanStructCustomization::HandleTextBoxTextCommited) .SelectAllTextOnCommit(true) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(this, &FTimespanStructCustomization::HandleTextBoxText) ]
```

<a id="sym-1029509"></a>

## FTimespanStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 64 · function

```
FSlateColor FTimespanStructCustomization::HandleTextBoxForegroundColor() const
```

AST · строки 64–74

```
66 Если (InputValid)
68   Объявляет — static const FName DefaultForeground("Colors.Foreground");
69   Возвращает FAppStyle::Get().GetSlateColor(DefaultForeground)
72 Объявляет — static const FName Red("Colors.AccentRed");
73 Возвращает FAppStyle::Get().GetSlateColor(Red)
```

<a id="sym-1029510"></a>

## FTimespanStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 77 · function

```
FText FTimespanStructCustomization::HandleTextBoxText() const
```

AST · строки 77–100

```
79 Объявляет — TArray<void*> RawData;
80 Вызывает PropertyHandle->AccessRawData(RawData)
82 Если (RawData.Num() != 1)
84   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
87 Если (RawData[0] == nullptr)
89   Возвращает FText::GetEmpty()
92 Объявляет — FString ValueString;
94 Если (!((FTimespan*)RawData[0])->ExportTextItem(ValueString, FTimespan::Zero(), NULL, 0, NULL))
96   Возвращает FText::GetEmpty()
99 Возвращает FText::FromString(ValueString)
```

<a id="sym-1029511"></a>

## FTimespanStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 103 · function

```
void FTimespanStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

AST · строки 103–107

```
105 Объявляет — FTimespan Timespan;
106 Записывает в InputValid значение FTimespan::Parse(NewText.ToString(), Timespan)
```

<a id="sym-1029512"></a>

## FTimespanStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.cpp, строка 110 · function

```
void FTimespanStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 110–130

```
112 Объявляет — FTimespan ParsedTimespan;
113 Записывает в InputValid значение FTimespan::Parse(NewText.ToString(), ParsedTimespan)
115 Если (InputValid && PropertyHandle.IsValid())
117   Объявляет — TArray<void*> RawData;
119   Вызывает PropertyHandle->AccessRawData(RawData)
120   Вызывает PropertyHandle->NotifyPreChange()
122   Перебор — for (auto RawDataInstance : RawData)
124     Записывает в *(FTimespan*)RawDataInstance значение ParsedTimespan
127   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
128   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1029513"></a>

## FTimespanStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> FTimespanStructCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FTimespanStructCustomization())
```

<a id="sym-1029514"></a>

## FTimespanStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 36 · prototype

```
void FTimespanStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029507)

<a id="sym-1029515"></a>

## FTimespanStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 37 · prototype

```
void FTimespanStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029508)

<a id="sym-1029516"></a>

## FTimespanStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 42 · prototype

```
FSlateColor FTimespanStructCustomization::HandleTextBoxForegroundColor() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029509)

Комментарий исходника

```
Handles getting the text color of the editable text box.
```

<a id="sym-1029517"></a>

## FTimespanStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 45 · prototype

```
FText FTimespanStructCustomization::HandleTextBoxText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029510)

Комментарий исходника

```
Handles getting the text to be displayed in the editable text box.
```

<a id="sym-1029518"></a>

## FTimespanStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 48 · prototype

```
void FTimespanStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029511)

Комментарий исходника

```
Handles changing the value in the editable text box.
```

<a id="sym-1029519"></a>

## FTimespanStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Private/TimespanStructCustomization.h, строка 51 · prototype

```
void FTimespanStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029512)

Комментарий исходника

```
Handles committing the text in the editable text box.
```

<a id="sym-1029520"></a>

## FVector4StructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FVector4StructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVector4StructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FVector4StructCustomization)
```

<a id="sym-1029521"></a>

## FVector4StructCustomization::FVector4StructCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 21 · function

```
FVector4StructCustomization::FVector4StructCustomization()
```

AST · строки 21–25

```
22 Инициализирует — : FMathStructCustomization() , ColorGradingVectorCustomization(nullptr)
24 Пустое тело функции.
```

<a id="sym-1029522"></a>

## FVector4StructCustomization::~FVector4StructCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 27 · function

```
FVector4StructCustomization::~FVector4StructCustomization()
```

Выполняет присваивание ColorGradingVectorCustomization из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–31

```
30 Записывает в ColorGradingVectorCustomization значение nullptr
```

<a id="sym-1029523"></a>

## FVector4StructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 33 · function

```
void FVector4StructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 33–54

```
35 Объявляет — FProperty* Property = StructPropertyHandle->GetProperty();
36 Если (Property)
38   Объявляет — const FString& ColorGradingModeString = Property->GetMetaData(TEXT("ColorGradingMode"));
39   Если (!ColorGradingModeString.IsEmpty())
42     Объявляет — TSharedPtr<FColorGradingVectorCustomization> ColorGradingCustomization = GetOrCreateColorGradingVectorCustomization(StructPropertyHandle);
45     Вызывает ColorGradingVectorCustomization->CustomizeChildren(StructBuilder, StructCustomizationUtils)
48     Завершает вызов без значения
53 Вызывает FMathStructCustomization::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
```

<a id="sym-1029524"></a>

## FVector4StructCustomization::GetOrCreateColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 56 · function

```
TSharedPtr<FColorGradingVectorCustomization> FVector4StructCustomization::GetOrCreateColorGradingVectorCustomization(TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 56–68

```
59 Если (!ColorGradingVectorCustomization.IsValid())
61   Объявляет — TArray<TWeakPtr<IPropertyHandle>> WeakChildArray;
62   Вызывает WeakChildArray.Append(SortedChildHandles)
64   Записывает в ColorGradingVectorCustomization значение MakeShareable(new FColorGradingVectorCustomization(StructPropertyHandle, WeakChildArray))
67 Возвращает ColorGradingVectorCustomization
```

<a id="sym-1029525"></a>

## FVector4StructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.cpp, строка 70 · function

```
void FVector4StructCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 70–90

```
72 Объявляет — FProperty* Property = StructPropertyHandle->GetProperty();
73 Если (Property)
75   Объявляет — const FString& ColorGradingModeString = Property->GetMetaData(TEXT("ColorGradingMode"));
76   Если (!ColorGradingModeString.IsEmpty())
79     Объявляет — TSharedPtr<FColorGradingVectorCustomization> ColorGradingCustomization = GetOrCreateColorGradingVectorCustomization(StructPropertyHandle);
81     Вызывает ColorGradingVectorCustomization->MakeHeaderRow(Row, StaticCastSharedRef<FVector4StructCustomization>(AsShared()))
84     Завершает вызов без значения
89 Вызывает FMathStructCustomization::MakeHeaderRow(StructPropertyHandle, Row)
```

<a id="sym-1029526"></a>

## FVector4StructCustomization::FVector4StructCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 23 · prototype

```
FVector4StructCustomization::FVector4StructCustomization()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029521)

<a id="sym-1029527"></a>

## FVector4StructCustomization::~FVector4StructCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 24 · prototype

```
FVector4StructCustomization::~FVector4StructCustomization()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029522)

<a id="sym-1029528"></a>

## FVector4StructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 26 · prototype

```
TSharedRef<IPropertyTypeCustomization> FVector4StructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029520)

Комментарий исходника

```
@return A new instance of this class
```

<a id="sym-1029529"></a>

## FVector4StructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 31 · prototype

```
void FVector4StructCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029525)

<a id="sym-1029530"></a>

## FVector4StructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 32 · prototype

```
void FVector4StructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029523)

<a id="sym-1029531"></a>

## FVector4StructCustomization::GetOrCreateColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/Vector4StructCustomization.h, строка 36 · prototype

```
TSharedPtr<FColorGradingVectorCustomization> FVector4StructCustomization::GetOrCreateColorGradingVectorCustomization(TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029524)

Комментарий исходника

```
We specialize the detail display of color grading vector property. The color grading mode is specified inside the metadata of the FProperty
```

<a id="sym-1029532"></a>

## FVectorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/VectorStructCustomization.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FVectorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVectorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FVectorStructCustomization)
```

<a id="sym-1029533"></a>

## FVectorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/VectorStructCustomization.cpp, строка 29 · function

```
void FVectorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 29–35

```
31 Если (UE::Editor::DetailCustomizations::Private::ShowVector3Children.GetValueOnGameThread())
33   Вызывает FMathStructCustomization::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
```

<a id="sym-1029534"></a>

## FVectorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Private/VectorStructCustomization.cpp, строка 37 · function

```
void FVectorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

AST · строки 37–94

```
39 Объявляет — static const FName X("X");
40 Объявляет — static const FName Y("Y");
41 Объявляет — static const FName Z("Z");
43 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty());
44 Если (!ensureMsgf(StructProperty, TEXT("Vector customization only supports UScriptStruct.")))
46   Завершает вызов без значения
49 Объявляет — constexpr int32 NumberOfElements = 3;
50 Объявляет — TSharedPtr<IPropertyHandle> VectorChildren[NumberOfElements];
52 Объявляет — uint32 NumChildren;
53 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
55 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
57   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
58   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
60   Если (PropertyName == X)
62     Вызывает ChildHandle->SetPropertyDisplayName(AxisDisplayInfo::GetAxisDisplayName(EAxisList::X))
63     Вызывает ChildHandle->SetToolTipText(AxisDisplayInfo::GetAxisDisplayName(EAxisList::X))
65     Записывает в VectorChildren[0] значение ChildHandle
67   Иначе
67     Если (PropertyName == Y)
69       Вызывает ChildHandle->SetPropertyDisplayName(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Y))
70       Вызывает ChildHandle->SetToolTipText(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Y))
72       Записывает в VectorChildren[1] значение ChildHandle
74     Иначе
74       Если (PropertyName == Z)
76         Вызывает ChildHandle->SetPropertyDisplayName(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Z))
77         Вызывает ChildHandle->SetToolTipText(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Z))
79         Записывает в VectorChildren[2] значение ChildHandle
81       Иначе
83         Вызывает ensureMsgf(false, TEXT("The property doesn't exist. Vector customization supports X,Y,Z properties. %s"), *StructProperty->Struct->GetFullName())
87 Цикл — for (int32 Index = 0; Index < NumberOfElements; ++Index)
89   Если (ensureMsgf(VectorChildren[Index], TEXT("Missing a property. Vector customization supports X,Y,Z properties. %s"), *StructProperty->Struct->GetFullName()))
91     Вызывает OutChildren.Add(VectorChildren[Index].ToSharedRef())
```

<a id="sym-1029535"></a>

## GetFriendlyNameFromWindowsShaderPlatform

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 56 · function

```
FText GetFriendlyNameFromWindowsShaderPlatform(FName InShaderPlatformName)
```

AST · строки 56–92

```
58 Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatNameToShaderPlatform(InShaderPlatformName);
60 Объявляет — FText FriendlyRHIName;
61 Выбор ветви — switch (ShaderPlatform)
63   Ветка SP_PCD3D_SM6
64     Записывает в FriendlyRHIName значение LOCTEXT("DirectX12", "DirectX 12 (SM6)")
65     Выходит из ближайшего цикла или switch — break;
66   Ветка SP_PCD3D_SM5
67     Записывает в FriendlyRHIName значение LOCTEXT("DirectX11", "DirectX 11 & 12 (SM5)")
68     Выходит из ближайшего цикла или switch — break;
69   Ветка SP_PCD3D_ES3_1
70     Записывает в FriendlyRHIName значение LOCTEXT("DirectXMobile", "DirectX Mobile Emulation (Mobile)")
71     Выходит из ближайшего цикла или switch — break;
72   Ветка SP_VULKAN_SM5
73     Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM5", "Vulkan (SM5)")
74     Выходит из ближайшего цикла или switch — break;
75   Ветка SP_VULKAN_SM6
76     Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM6", "Vulkan (SM6)")
77     Выходит из ближайшего цикла или switch — break;
79   Ветка SP_OPENGL_PCES3_1
80   Ветка SP_VULKAN_PCES3_1
82     Записывает в FriendlyRHIName значение FText::GetEmpty()
83     Выходит из ближайшего цикла или switch — break;
85   Ветка default
86     Вызывает UE_LOGF(LogEngine, Warning, "Unknown Windows target RHI %ls", *InShaderPlatformName.ToString())
87     Записывает в FriendlyRHIName значение LOCTEXT("UnknownRHI", "UnknownRHI")
88     Выходит из ближайшего цикла или switch — break;
91 Возвращает FriendlyRHIName
```

<a id="sym-1029536"></a>

## GetFriendlyNameForWindowsShaderPlatformCheckbox

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 94 · function

```
FText GetFriendlyNameForWindowsShaderPlatformCheckbox(FName InShaderPlatformName)
```

AST · строки 94–118

```
96 Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatNameToShaderPlatform(InShaderPlatformName);
98 Объявляет — FText FriendlyName;
100 Выбор ветви — switch (ShaderPlatform)
102   Ветка SP_PCD3D_SM6
103   Ветка SP_VULKAN_SM6
104     Записывает в FriendlyName значение LOCTEXT("SM6", "SM6")
105     Выходит из ближайшего цикла или switch — break;
106   Ветка SP_PCD3D_SM5
107   Ветка SP_VULKAN_SM5
108     Записывает в FriendlyName значение LOCTEXT("SM5", "SM5")
109     Выходит из ближайшего цикла или switch — break;
110   Ветка SP_PCD3D_ES3_1
111     Записывает в FriendlyName значение LOCTEXT("Mobile", "Mobile")
112     Выходит из ближайшего цикла или switch — break;
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
117 Возвращает FriendlyName
```

<a id="sym-1029537"></a>

## FilterShaderPlatform_D3D12

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 120 · function

```
bool FilterShaderPlatform_D3D12(FName InShaderPlatform)
```

AST · строки 120–123

```
122 Возвращает InShaderPlatform == NAME_PCD3D_SM6 || InShaderPlatform == NAME_PCD3D_SM5 || InShaderPlatform == NAME_PCD3D_ES3_1
```

<a id="sym-1029538"></a>

## FilterShaderPlatform_D3D11

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 125 · function

```
bool FilterShaderPlatform_D3D11(FName InShaderPlatform)
```

AST · строки 125–128

```
127 Возвращает InShaderPlatform == NAME_PCD3D_SM5 || InShaderPlatform == NAME_PCD3D_ES3_1
```

<a id="sym-1029539"></a>

## FilterShaderPlatform_Vulkan

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 130 · function

```
bool FilterShaderPlatform_Vulkan(FName InShaderPlatform)
```

AST · строки 130–133

```
132 Возвращает InShaderPlatform == NAME_VULKAN_SM5 || InShaderPlatform == NAME_VULKAN_SM6
```

<a id="sym-1029540"></a>

## FWindowsTargetSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 135 · function

```
TSharedRef<IDetailCustomization> FWindowsTargetSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWindowsTargetSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает MakeShareable(new FWindowsTargetSettingsDetails)
```

<a id="sym-1029541"></a>

## GetWindowsSplashFilename

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 150 · function

```
FString GetWindowsSplashFilename(EWindowsImageScope::Type Scope,bool bIsEditorSplash)
```

AST · строки 150–175

```
152 Объявляет — FString Filename;
154 Если (Scope == EWindowsImageScope::Engine)
156   Записывает в Filename значение FPaths::EngineContentDir()
158 Иначе
160   Записывает в Filename значение FPaths::ProjectContentDir()
163 Если (bIsEditorSplash)
165   Обновляет Filename операцией /= с WindowsTargetSettingsDetailsConstants::EditorSplashFileName
167 Иначе
169   Обновляет Filename операцией /= с WindowsTargetSettingsDetailsConstants::GameSplashFileName
172 Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
174 Возвращает Filename
```

<a id="sym-1029542"></a>

## GetWindowsIconFilename

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 178 · function

```
FString GetWindowsIconFilename(EWindowsImageScope::Type Scope)
```

AST · строки 178–198

```
180 Если (Scope == EWindowsImageScope::Engine)
182   Объявляет — FString Filename = FPaths::EngineDir() / FString(TEXT("Build/Windows/Resources/Default.ico"));
183   Возвращает FPaths::ConvertRelativePathToFull(Filename)
185 Иначе
187   Объявляет — FString Filename = FPaths::ProjectDir() / TEXT("Build/Windows/Application.ico");
188   Если (!FPaths::FileExists(Filename))
190     Объявляет — FString LegacyFilename = FPaths::GameSourceDir() / FString(FApp::GetProjectName()) / FString(TEXT("Resources/Windows")) / FString(FApp::GetProjectName()) + TEXT(".ico");
191     Если (FPaths::FileExists(LegacyFilename))
193       Записывает в Filename значение LegacyFilename
196   Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1029543"></a>

## FWindowsTargetSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 200 · function

```
void FWindowsTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 200–331

```
203 Объявляет — ITargetPlatformSettings* TargetPlatformSettings = FModuleManager::GetModuleChecked<ITargetPlatformSettingsModule>("WindowsTargetPlatformSettings").GetTargetPlatformSettings()[0];
205 Записывает в D3D12TargetShaderFormatsDetails значение MakeShareable(new FShaderFormatsPropertyDetails(&DetailBuilder, TEXT("D3D12TargetedShaderFormats"), TEXT("D3D12 Targeted Shader Formats")))
206 Вызывает D3D12TargetShaderFormatsDetails->CreateTargetShaderFormatsPropertyView(TargetPlatformSettings, &GetFriendlyNameForWindowsShaderPlatformCheckbox, &FilterShaderPlatform_D3D12, ECategoryPriority::Important)
208 Записывает в D3D11TargetShaderFormatsDetails значение MakeShareable(new FShaderFormatsPropertyDetails(&DetailBuilder, TEXT("D3D11TargetedShaderFormats"), TEXT("D3D11 Targeted Shader Formats")))
209 Вызывает D3D11TargetShaderFormatsDetails->CreateTargetShaderFormatsPropertyView(TargetPlatformSettings, &GetFriendlyNameForWindowsShaderPlatformCheckbox, &FilterShaderPlatform_D3D11, ECategoryPriority::Important)
211 Записывает в VulkanTargetShaderFormatsDetails значение MakeShareable(new FShaderFormatsPropertyDetails(&DetailBuilder, TEXT("VulkanTargetedShaderFormats"), TEXT("Vulkan Targeted Shader Formats")))
212 Вызывает VulkanTargetShaderFormatsDetails->CreateTargetShaderFormatsPropertyView(TargetPlatformSettings, &GetFriendlyNameForWindowsShaderPlatformCheckbox, &FilterShaderPlatform_Vulkan, ECategoryPriority::Important)
214 Вызывает UE::ShaderPlatformConfigEditor::AddShaderPlatformConfigs(DetailBuilder, TargetPlatformSettings)
217 Объявляет — const FText EditorSplashDesc(LOCTEXT("EditorSplashLabel", "Editor Splash"));
218 Объявляет — IDetailCategoryBuilder& SplashCategoryBuilder = DetailBuilder.EditCategory(TEXT("Splash"));
219 Объявляет — FDetailWidgetRow& EditorSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(EditorSplashDesc);
221 Объявляет — const FString EditorSplash_TargetImagePath = GetWindowsSplashFilename(EWindowsImageScope::GameOverride, true);
222 Объявляет — const FString EditorSplash_DefaultImagePath = GetWindowsSplashFilename(EWindowsImageScope::Engine, true);
224 Объявляет — TArray<FString> ImageExtensions;
225 Вызывает ImageExtensions.Add(TEXT("png"))
226 Вызывает ImageExtensions.Add(TEXT("jpg"))
227 Вызывает ImageExtensions.Add(TEXT("bmp"))
229 Операция — EditorSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(EditorSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, EditorSplash_DefaultImagePath, EditorSplash_TargetImagePath) .FileDescription(EditorSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FWindowsTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FWindowsTargetSettingsDetails::HandlePostExternalIconCopy)) .DeleteTargetWhenDefaultChosen(true) .FileExtensions(ImageExtensions) .DeletePreviousTargetWhenExtensionChanges(true) ] ]
261 Объявляет — const FText GameSplashDesc(LOCTEXT("GameSplashLabel", "Game Splash"));
262 Объявляет — FDetailWidgetRow& GameSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(GameSplashDesc);
263 Объявляет — const FString GameSplash_TargetImagePath = GetWindowsSplashFilename(EWindowsImageScope::GameOverride, false);
264 Объявляет — const FString GameSplash_DefaultImagePath = GetWindowsSplashFilename(EWindowsImageScope::Engine, false);
266 Операция — GameSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(GameSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GameSplash_DefaultImagePath, GameSplash_TargetImagePath) .FileDescription(GameSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FWindowsTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FWindowsTargetSettingsDetails::HandlePostExternalIconCopy)) .DeleteTargetWhenDefaultChosen(true) .FileExtensions(ImageExtensions) .DeletePreviousTargetWhenExtensionChanges(true) ] ]
298 Объявляет — IDetailCategoryBuilder& IconsCategoryBuilder = DetailBuilder.EditCategory(TEXT("Icon"));
299 Объявляет — FDetailWidgetRow& GameIconWidgetRow = IconsCategoryBuilder.AddCustomRow(LOCTEXT("GameIconLabel", "Game Icon"));
300 Операция — GameIconWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("GameIconLabel", "Game Icon")) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GetWindowsIconFilename(EWindowsImageScope::Engine), GetWindowsIconFilename(EWindowsImageScope::GameOverride)) .FileDescription(GameSplashDesc) .OnPreExternalImageCopy(FOnPreExternalImageCopy::CreateSP(this, &FWindowsTargetSettingsDetails::HandlePreExternalIconCopy)) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FWindowsTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FWindowsTargetSettingsDetails::HandlePostExternalIconCopy)) ] ]
330 Вызывает AudioPluginWidgetManager.BuildAudioCategory(DetailBuilder, TEXT("Windows"))
```

<a id="sym-1029544"></a>

## FWindowsTargetSettingsDetails::HandlePreExternalIconCopy

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 333 · function

```
bool FWindowsTargetSettingsDetails::HandlePreExternalIconCopy(const FString & InChosenImage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-1029545"></a>

## FWindowsTargetSettingsDetails::GetPickerPath

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 339 · function

```
FString FWindowsTargetSettingsDetails::GetPickerPath()
```

AST · строки 339–342

```
341 Возвращает FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)
```

<a id="sym-1029546"></a>

## FWindowsTargetSettingsDetails::HandlePostExternalIconCopy

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 345 · function

```
bool FWindowsTargetSettingsDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

AST · строки 345–349

```
347 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InChosenImage))
348 Возвращает true
```

<a id="sym-1029547"></a>

## FWindowsTargetSettingsDetails::HandleAudioStreamCachingToggled

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 351 · function

```
void FWindowsTargetSettingsDetails::HandleAudioStreamCachingToggled(ECheckBoxState EnableStreamCaching,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 351–358

```
353 Вызывает PropertyHandle->SetValue(EnableStreamCaching == ECheckBoxState::Checked)
355 Ветка препроцессора — #if WITH_ENGINE
356   Вызывает IStreamingManager::Get().OnAudioStreamingParamsChanged()
```

<a id="sym-1029548"></a>

## FWindowsTargetSettingsDetails::GetAudioStreamCachingToggled

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.cpp, строка 360 · function

```
ECheckBoxState FWindowsTargetSettingsDetails::GetAudioStreamCachingToggled(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 360–373

```
362 Объявляет — bool bEnabled = false;
363 Вызывает PropertyHandle->GetValue(bEnabled)
365 Если (bEnabled)
367   Возвращает ECheckBoxState::Checked
369 Иначе
371   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1029549"></a>

## FWindowsTargetSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FWindowsTargetSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029540)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029550"></a>

## FWindowsTargetSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 27 · prototype

```
void FWindowsTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029543)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1029551"></a>

## FWindowsTargetSettingsDetails::HandlePreExternalIconCopy

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 31 · prototype

```
bool FWindowsTargetSettingsDetails::HandlePreExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029544)

Комментарий исходника

```
Delegate handler for before an icon is copied
```

<a id="sym-1029552"></a>

## FWindowsTargetSettingsDetails::GetPickerPath

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 34 · prototype

```
FString FWindowsTargetSettingsDetails::GetPickerPath()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029545)

Комментарий исходника

```
Delegate handler to get the path to start picking from
```

<a id="sym-1029553"></a>

## FWindowsTargetSettingsDetails::HandlePostExternalIconCopy

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 37 · prototype

```
bool FWindowsTargetSettingsDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029546)

Комментарий исходника

```
Delegate handler to set the path to start picking from
```

<a id="sym-1029554"></a>

## FWindowsTargetSettingsDetails::HandleAudioStreamCachingToggled

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 40 · prototype

```
void FWindowsTargetSettingsDetails::HandleAudioStreamCachingToggled(ECheckBoxState bEnableStreamCaching,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029547)

Комментарий исходника

```
Handles when Stream Caching is toggled.
```

<a id="sym-1029555"></a>

## FWindowsTargetSettingsDetails::GetAudioStreamCachingToggled

Source/Editor/DetailCustomizations/Private/WindowsTargetSettingsDetails.h, строка 43 · prototype

```
ECheckBoxState FWindowsTargetSettingsDetails::GetAudioStreamCachingToggled(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029548)

Комментарий исходника

```
This gets the current value of the audio stream caching bool property.
```

<a id="sym-1029556"></a>

## FWorldSettingsDetails::~FWorldSettingsDetails

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 70 · function

```
FWorldSettingsDetails::~FWorldSettingsDetails()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1029557"></a>

## FWorldSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 77 · function

```
void FWorldSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 77–87

```
79 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("GameMode");
80 Вызывает CustomizeGameInfoProperty("DefaultGameMode", DetailBuilder, Category)
82 Вызывает AddLightmapCustomization(DetailBuilder)
84 Вызывает AddWorldCustomization(DetailBuilder)
86 Вызывает DetailBuilder.HideProperty(AActor::GetHiddenPropertyName(), AActor::StaticClass())
```

<a id="sym-1029558"></a>

## FWorldSettingsDetails::CustomizeGameInfoProperty

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 94 · function

```
void FWorldSettingsDetails::CustomizeGameInfoProperty(const FName & PropertyName,IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 94–106

```
97 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsCustomized;
98 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
99 Объявляет — UObject* ObjectCustomized = (ObjectsCustomized.Num() > 0) ? ObjectsCustomized[0].Get() : NULL;
102 Записывает в GameInfoModeCustomizer значение MakeShareable(new FGameModeInfoCustomizer(ObjectCustomized, PropertyName))
105 Вызывает GameInfoModeCustomizer->CustomizeGameModeSetting(DetailBuilder, CategoryBuilder)
```

<a id="sym-1029559"></a>

## FWorldSettingsDetails::AddLightmapCustomization

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 109 · function

```
void FWorldSettingsDetails::AddLightmapCustomization(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 109–116

```
111 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Lightmass");
113 Объявляет — TSharedRef<FLightmapCustomNodeBuilder> LightMapGroupBuilder = MakeShareable(new FLightmapCustomNodeBuilder(DetailBuilder.GetThumbnailPool()));
114 Объявляет — const bool bForAdvanced = true;
115 Вызывает Category.AddCustomBuilder(LightMapGroupBuilder, bForAdvanced)
```

<a id="sym-1029560"></a>

## FWorldSettingsDetails::AddWorldCustomization

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 118 · function

```
void FWorldSettingsDetails::AddWorldCustomization(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 118–234

```
120 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
121 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
122 Объявляет — ULevel* CustomizedLevel = nullptr;
123 Если (CustomizedObjects.Num() > 0)
125   Если (AWorldSettings* WorldSettings = Cast<AWorldSettings>(CustomizedObjects[0]))
127     Записывает в CustomizedLevel значение WorldSettings->GetLevel()
128     Записывает в SelectedWorldSettings значение WorldSettings
133 Объявляет — TArray<TSharedRef<IPropertyHandle>> PropertiesToHide;
134 Вызывает PropertiesToHide.Add(DetailBuilder.GetProperty(AActor::GetRuntimeGridPropertyName(), AActor::StaticClass()))
135 Вызывает PropertiesToHide.Add(DetailBuilder.GetProperty(AActor::GetIsSpatiallyLoadedPropertyName(), AActor::StaticClass()))
136 Перебор — for (TSharedRef<IPropertyHandle> Property : PropertiesToHide)
138   Вызывает DetailBuilder.HideProperty(Property)
141 Если (CustomizedLevel)
143   Объявляет — IDetailCategoryBuilder& WorldCategory = DetailBuilder.EditCategory("World");
145   Операция — WorldCategory.AddCustomRow(LOCTEXT("LevelUseExternalActorsRow", "LevelUseExternalActors"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LevelUseExternalActors", "Use External Actors")) .ToolTipText(LOCTEXT("ActorPackagingMode_ToolTip", "Use external actors, new actor spawned in this level will be external and existing external actors will be loaded on load.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FWorldSettingsDetails::IsUseExternalActorsEnabled, CustomizedLevel) ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FWorldSettingsDetails::OnUseExternalActorsChanged, CustomizedLevel) .IsChecked(this, &FWorldSettingsDetails::IsUseExternalActorsChecked, CustomizedLevel) .IsEnabled(this, &FWorldSettingsDetails::IsUseExternalActorsEnabled, CustomizedLevel) ]
163   Объявляет — const bool bIsUsingActorFolders = CustomizedLevel->IsUsingActorFolders();
164   Операция — WorldCategory.AddCustomRow(LOCTEXT("LevelUseActorFoldersRow", "LevelUseActorFolders"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LevelUseActorFolders", "Use Actor Folder Objects")) .ToolTipText(LOCTEXT("LevelUseActorFolders_ToolTip", "Use actor folder objects, actor folders of this level will be persistent in their own object.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FWorldSettingsDetails::IsUsingActorFoldersEnabled, CustomizedLevel) ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FWorldSettingsDetails::OnUseActorFoldersChanged, CustomizedLevel) .IsChecked(this, &FWorldSettingsDetails::IsUsingActorFoldersChecked, CustomizedLevel) .IsEnabled(this, &FWorldSettingsDetails::IsUsingActorFoldersEnabled, CustomizedLevel) ]
182   Если (IsPartitionedWorld(CustomizedLevel))
184     Объявляет — IDetailCategoryBuilder& WorldPartitionCategory = DetailBuilder.EditCategory("WorldPartition");
186     Операция — WorldPartitionCategory.AddCustomRow(LOCTEXT("DefaultWorldPartitionSettingsRow", "DefaultWorldPartitionSettings"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DefaultWorldPartitionSettings", "Default World Partition Settings")) .ToolTipText(LOCTEXT("DefaultWorldPartitionSettings_ToolTip", "Save or Reset the current World Partition default editor state")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([CustomizedLevel]() { FScopedTransaction Transaction(LOCTEXT("ResetDefaultWorldPartitionSettings", "Reset Default World Partition Settings")); CustomizedLevel->GetWorldSettings()->ResetDefaultWorldPartitionSettings(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("ResetButtonText", "Reset")) .ToolTipText(LOCTEXT("ResetButtonToolTip", "Reset World Partition default editor state")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([CustomizedLevel]() { FScopedTransaction Transaction(LOCTEXT("SaveDefaultWorldPartitionSettings", "Save Default World Partition Settings")); CustomizedLevel->GetWorldSettings()->SaveDefaultWorldPartitionSettings(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("SaveButtonText", "Save")) .ToolTipText(LOCTEXT("SaveButtonToolTip", "Save current World Partition editor state as map default")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-1029561"></a>

## FWorldSettingsDetails::AddWorldCustomization::__anon4d5e14230102

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 202 · function

```
FWorldSettingsDetails::AddWorldCustomization::__anon4d5e14230102()
```

Лямбда AST · строки 202–206

```
201 Захват лямбды — [CustomizedLevel]
203 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetDefaultWorldPartitionSettings", "Reset Default World Partition Settings"));
204 Вызывает CustomizedLevel->GetWorldSettings()->ResetDefaultWorldPartitionSettings()
205 Возвращает FReply::Handled()
```

<a id="sym-1029562"></a>

## FWorldSettingsDetails::AddWorldCustomization::__anon4d5e14230202

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 219 · function

```
FWorldSettingsDetails::AddWorldCustomization::__anon4d5e14230202()
```

Лямбда AST · строки 219–223

```
218 Захват лямбды — [CustomizedLevel]
220 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveDefaultWorldPartitionSettings", "Save Default World Partition Settings"));
221 Вызывает CustomizedLevel->GetWorldSettings()->SaveDefaultWorldPartitionSettings()
222 Возвращает FReply::Handled()
```

<a id="sym-1029563"></a>

## FWorldSettingsDetails::OnUseActorFoldersChanged

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 236 · function

```
void FWorldSettingsDetails::OnUseActorFoldersChanged(ECheckBoxState BoxState,ULevel * Level)
```

AST · строки 236–242

```
238 Если (Level && (BoxState == ECheckBoxState::Checked))
240   Вызывает Level->SetUseActorFolders(true, /*bInteractiveMode*/ true)
```

<a id="sym-1029564"></a>

## FWorldSettingsDetails::IsUsingActorFoldersChecked

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 244 · function

```
ECheckBoxState FWorldSettingsDetails::IsUsingActorFoldersChecked(ULevel * Level) const
```

AST · строки 244–247

```
246 Возвращает Level->IsUsingActorFolders() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1029565"></a>

## FWorldSettingsDetails::IsUsingActorFoldersEnabled

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 249 · function

```
bool FWorldSettingsDetails::IsUsingActorFoldersEnabled(ULevel * Level) const
```

AST · строки 249–252

```
251 Возвращает !Level->IsUsingActorFolders()
```

<a id="sym-1029566"></a>

## FWorldSettingsDetails::OnUseExternalActorsChanged

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 254 · function

```
void FWorldSettingsDetails::OnUseExternalActorsChanged(ECheckBoxState BoxState,ULevel * Level)
```

AST · строки 254–284

```
256 Если (Level != nullptr)
259   Объявляет — UPackage* LevelPackage = Level->GetOutermost();
260   Если (LevelPackage == GetTransientPackage() || LevelPackage->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(LevelPackage->GetName()))
264     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UseExternalActorsSaveMap", "You need to save the level before enabling the `Use External Actors` option."))
265     Завершает вызов без значения
268   Объявляет — FText MessageTitle(LOCTEXT("ConvertActorPackagingDialog", "Convert Actors Packaging"));
269   Объявляет — FText PackagingMode = !Level->IsUsingExternalActors() ? LOCTEXT("ExternalActors", "External") : LOCTEXT("InternalActors", "Internal");
270   Объявляет — FText Message = FText::Format(LOCTEXT("ConvertActorPackagingMsg", "Do you want to convert all actors to {0} packaging as well?"), PackagingMode);
271   Объявляет — EAppReturnType::Type ConvertAnswer = FMessageDialog::Open(EAppMsgType::YesNo, Message, MessageTitle);
273   Если (ConvertAnswer == EAppReturnType::Yes)
275     Вызывает Level->Modify()
276     Вызывает Level->ConvertAllActorsToPackaging(BoxState == ECheckBoxState::Checked)
278     Если (Level->IsUsingExternalActors())
280       Вызывает Level->SetUseActorFolders(true)
```

<a id="sym-1029567"></a>

## FWorldSettingsDetails::IsUseExternalActorsChecked

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 286 · function

```
ECheckBoxState FWorldSettingsDetails::IsUseExternalActorsChecked(ULevel * Level) const
```

AST · строки 286–289

```
288 Возвращает Level->IsUsingExternalActors() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1029568"></a>

## FWorldSettingsDetails::IsPartitionedWorld

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 291 · function

```
bool FWorldSettingsDetails::IsPartitionedWorld(ULevel * Level) const
```

AST · строки 291–294

```
293 Возвращает UWorld::IsPartitionedWorld(Level->GetWorld())
```

<a id="sym-1029569"></a>

## FWorldSettingsDetails::IsUseExternalActorsEnabled

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 296 · function

```
bool FWorldSettingsDetails::IsUseExternalActorsEnabled(ULevel * Level) const
```

AST · строки 296–299

```
298 Возвращает !IsPartitionedWorld(Level)
```

<a id="sym-1029570"></a>

## FLightmapCustomNodeBuilder::FLightmapCustomNodeBuilder

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 301 · function

```
FLightmapCustomNodeBuilder::FLightmapCustomNodeBuilder(const TSharedPtr<FAssetThumbnailPool> & InThumbnailPool)
```

Выполняет присваивание ThumbnailPool из InThumbnailPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в ThumbnailPool значение InThumbnailPool
```

<a id="sym-1029571"></a>

## FLightmapCustomNodeBuilder::~FLightmapCustomNodeBuilder

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 307 · function

```
FLightmapCustomNodeBuilder::~FLightmapCustomNodeBuilder()
```

AST · строки 307–311

```
309 Вызывает FEditorDelegates::OnLightingBuildKept.RemoveAll(this)
310 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1029572"></a>

## FLightmapCustomNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 314 · function

```
void FLightmapCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 314–320

```
316 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
318 Вызывает FEditorDelegates::OnLightingBuildKept.AddSP(this, &FLightmapCustomNodeBuilder::HandleLightingBuildKept)
319 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &FLightmapCustomNodeBuilder::HandleNewCurrentLevel)
```

<a id="sym-1029573"></a>

## FLightmapCustomNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 323 · function

```
void FLightmapCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 323–338

```
325 Операция — NodeRow.NameContent() [ SNew( STextBlock ) .Text( LOCTEXT("LightmapHeaderRowContent", "Lightmaps") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
332 Операция — NodeRow.ValueContent() [ SNew( STextBlock ) .Text( this, &FLightmapCustomNodeBuilder::GetLightmapCountText ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
```

<a id="sym-1029574"></a>

## FLightmapCustomNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 341 · function

```
void FLightmapCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 341–354

```
343 Вызывает RefreshLightmapItems()
345 Перебор — for(TSharedPtr<FLightmapItem>& Item : LightmapItems)
347   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LightMapsFilter", "Lightmaps")) .WholeRowContent() .HAlign(HAlign_Fill) [ MakeLightMapList(Item) ]
```

<a id="sym-1029575"></a>

## FLightmapCustomNodeBuilder::GetLightmapCountText

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 357 · function

```
FText FLightmapCustomNodeBuilder::GetLightmapCountText() const
```

AST · строки 357–360

```
359 Возвращает FText::Format( LOCTEXT("LightmapHeaderRowCount", "{0} Lightmap(s)"), FText::AsNumber(LightmapItems.Num()) )
```

<a id="sym-1029576"></a>

## FLightmapCustomNodeBuilder::HandleLightingBuildKept

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 363 · function

```
void FLightmapCustomNodeBuilder::HandleLightingBuildKept()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1029577"></a>

## FLightmapCustomNodeBuilder::HandleNewCurrentLevel

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 368 · function

```
void FLightmapCustomNodeBuilder::HandleNewCurrentLevel()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1029578"></a>

## FLightmapCustomNodeBuilder::MakeLightMapList

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 374 · function

```
TSharedRef<SWidget> FLightmapCustomNodeBuilder::MakeLightMapList(TSharedPtr<FLightmapItem> LightMapItem)
```

AST · строки 374–444

```
376 Если ( !ensure(LightMapItem.IsValid()) )
378   Возвращает SNullWidget::NullWidget
381 Объявляет — const uint32 ThumbnailResolution = 64;
382 Объявляет — const uint32 ThumbnailBoxPadding = 4;
383 Объявляет — UObject* LightMapObject = FindObject<UObject>(NULL, *LightMapItem->ObjectPath);
384 Объявляет — FAssetData LightMapAssetData(LightMapObject);
386 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
387 Записывает в ThumbnailConfig.bAllowFadeIn значение true
389 Объявляет — TWeakPtr<FLightmapItem> LightmapWeakPtr = LightMapItem;
390 Возвращает SNew(SBorder) .BorderImage(nullptr) .Padding(0.0f) .OnMouseButtonUp(this, &FLightmapCustomNodeBuilder::OnMouseButtonUp, LightmapWeakPtr) .OnMouseDoubleClick(this, &FLightmapCustomNodeBuilder::OnLightMapListMouseButtonDoubleClick, LightmapWeakPtr) [ SNew(SHorizontalBox) // Viewport +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailResolution + ThumbnailBoxPadding * 2) ) .HeightOverride( static_cast<float>(ThumbnailResolution + ThumbnailBoxPadding * 2) ) [ // Drop shadow border SNew(SBorder) .Padding(ThumbnailBoxPadding) .BorderImage( FAppStyle::GetBrush("ContentBrowser.ThumbnailShadow") ) [ LightMapItem->Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 1.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(LightMapAssetData.AssetName) ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 1.f) [ // Class SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(LightMapAssetData.AssetClassPath.ToString())) ] ] ]
```

<a id="sym-1029579"></a>

## FLightmapCustomNodeBuilder::OnGetLightMapContextMenuContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 447 · function

```
TSharedPtr<SWidget> FLightmapCustomNodeBuilder::OnGetLightMapContextMenuContent(TSharedPtr<FLightmapItem> Lightmap)
```

AST · строки 447–468

```
449 Если (Lightmap.IsValid() )
451   Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, NULL);
453   Вызывает MenuBuilder.BeginSection("LightMapsContextMenuSection", LOCTEXT("LightMapsContextMenuHeading", "Options") )
455   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ViewLightmapLabel", "View Lightmap"), LOCTEXT("ViewLightmapTooltip", "Opens the texture editor with this lightmap."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FLightmapCustomNodeBuilder::ExecuteViewLightmap, Lightmap->ObjectPath)) )
462   Вызывает MenuBuilder.EndSection()
464   Возвращает MenuBuilder.MakeWidget()
467 Возвращает nullptr
```

<a id="sym-1029580"></a>

## FLightmapCustomNodeBuilder::OnMouseButtonUp

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 471 · function

```
FReply FLightmapCustomNodeBuilder::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<FLightmapItem> Lightmap)
```

AST · строки 471–488

```
473 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
475   Объявляет — TSharedPtr<SWidget> MenuContent = OnGetLightMapContextMenuContent(Lightmap.Pin());
477   Если (MenuContent.IsValid() && MouseEvent.GetEventPath() != nullptr)
479     Объявляет — const FVector2D& SummonLocation = MouseEvent.GetScreenSpacePosition();
480     Объявляет — FWidgetPath WidgetPath = *MouseEvent.GetEventPath();
481     Вызывает FSlateApplication::Get().PushMenu(WidgetPath.Widgets.Last().Widget, WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
484   Возвращает FReply::Handled()
487 Возвращает FReply::Unhandled()
```

<a id="sym-1029581"></a>

## FLightmapCustomNodeBuilder::OnLightMapListMouseButtonDoubleClick

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 490 · function

```
FReply FLightmapCustomNodeBuilder::OnLightMapListMouseButtonDoubleClick(const FGeometry & MyGeom,const FPointerEvent & PointerEvent,TWeakPtr<FLightmapItem> SelectedLightmap)
```

AST · строки 490–498

```
492 Если ( ensure(SelectedLightmap.IsValid()) )
494   Вызывает ExecuteViewLightmap(SelectedLightmap.Pin()->ObjectPath)
497 Возвращает FReply::Handled()
```

<a id="sym-1029582"></a>

## FLightmapCustomNodeBuilder::ExecuteViewLightmap

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 501 · function

```
void FLightmapCustomNodeBuilder::ExecuteViewLightmap(FString SelectedLightmapPath)
```

AST · строки 501–508

```
503 Объявляет — UObject* LightMapObject = FindObject<UObject>(NULL, *SelectedLightmapPath);
504 Если ( LightMapObject )
506   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LightMapObject)
```

<a id="sym-1029583"></a>

## FLightmapCustomNodeBuilder::RefreshLightmapItems

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.cpp, строка 510 · function

```
void FLightmapCustomNodeBuilder::RefreshLightmapItems()
```

AST · строки 510–534

```
512 Вызывает LightmapItems.Empty()
514 Объявляет — FWorldContext& Context = GEditor->GetEditorWorldContext();
515 Объявляет — UWorld* World = Context.World();
516 Если ( World )
518   Объявляет — TArray<UTexture2D*> LightMapsAndShadowMaps;
519   Вызывает World->GetLightMapsAndShadowMaps(World->GetCurrentLevel(), LightMapsAndShadowMaps, false)
521   Цикл — for ( auto ObjIt = LightMapsAndShadowMaps.CreateConstIterator(); ObjIt; ++ObjIt )
523     Объявляет — UTexture2D* CurrentObject = *ObjIt;
524     Если (CurrentObject)
526       Объявляет — FAssetData AssetData = FAssetData(CurrentObject);
527       Объявляет — const uint32 ThumbnailResolution = 64;
528       Объявляет — TSharedPtr<FAssetThumbnail> LightMapThumbnail = MakeShareable( new FAssetThumbnail( AssetData, ThumbnailResolution, ThumbnailResolution, ThumbnailPool ) );
529       Объявляет — TSharedPtr<FLightmapItem> NewItem = MakeShareable( new FLightmapItem(CurrentObject->GetPathName(), LightMapThumbnail) );
530       Вызывает LightmapItems.Add(NewItem)
```

<a id="sym-1029584"></a>

## FWorldSettingsDetails::~FWorldSettingsDetails

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 40 · prototype

```
FWorldSettingsDetails::~FWorldSettingsDetails()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029556)

<a id="sym-1029585"></a>

## FWorldSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 44 · prototype

```
void FWorldSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029557)

<a id="sym-1029586"></a>

## FWorldSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 53 · function

```
TSharedRef<IDetailCustomization> FWorldSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeShareable(new FWorldSettingsDetails)
```

<a id="sym-1029587"></a>

## FWorldSettingsDetails::CustomizeGameInfoProperty

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 67 · prototype

```
void FWorldSettingsDetails::CustomizeGameInfoProperty(const FName & PropertyName,IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029558)

Комментарий исходника

```
Customizes an AGameInfo property with the given name.

@param PropertyName The property to customize.
@param DetailBuilder The detail builder.
@param CategoryBuilder The category builder
```

<a id="sym-1029588"></a>

## FWorldSettingsDetails::AddLightmapCustomization

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 74 · prototype

```
void FWorldSettingsDetails::AddLightmapCustomization(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029559)

Комментарий исходника

```
Adds the lightmap customization to the Lightmass section

@param DetailBuilder The detail builder.
```

<a id="sym-1029589"></a>

## FWorldSettingsDetails::AddWorldCustomization

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 80 · prototype

```
void FWorldSettingsDetails::AddWorldCustomization(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029560)

Комментарий исходника

```
Add customization to the World section
@param DetailBuilder the detail builder.
```

<a id="sym-1029590"></a>

## FWorldSettingsDetails::IsPartitionedWorld

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 84 · prototype

```
bool FWorldSettingsDetails::IsPartitionedWorld(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029568)

Комментарий исходника

```
return true if level's owning world is partitioned.
```

<a id="sym-1029591"></a>

## FWorldSettingsDetails::OnUseExternalActorsChanged

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 87 · prototype

```
void FWorldSettingsDetails::OnUseExternalActorsChanged(ECheckBoxState State,ULevel * Level)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029566)

Комментарий исходника

```
Called when `ULevel::bUseExternalActors` changes.
```

<a id="sym-1029592"></a>

## FWorldSettingsDetails::IsUseExternalActorsChecked

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 90 · prototype

```
ECheckBoxState FWorldSettingsDetails::IsUseExternalActorsChecked(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029567)

Комментарий исходника

```
return the state of `ULevel::bUseExternalActors`.
```

<a id="sym-1029593"></a>

## FWorldSettingsDetails::IsUseExternalActorsEnabled

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 93 · prototype

```
bool FWorldSettingsDetails::IsUseExternalActorsEnabled(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029569)

Комментарий исходника

```
return true if the state of 'ULevel::bUseExternalActors' can be changed.
```

<a id="sym-1029594"></a>

## FWorldSettingsDetails::OnUseActorFoldersChanged

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 96 · prototype

```
void FWorldSettingsDetails::OnUseActorFoldersChanged(ECheckBoxState BoxState,ULevel * Level)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029563)

Комментарий исходника

```
Called when `ULevel::bUseActorFolders` changes.
```

<a id="sym-1029595"></a>

## FWorldSettingsDetails::IsUsingActorFoldersChecked

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 99 · prototype

```
ECheckBoxState FWorldSettingsDetails::IsUsingActorFoldersChecked(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029564)

Комментарий исходника

```
return the state of `ULevel::bUseActorFolders`.
```

<a id="sym-1029596"></a>

## FWorldSettingsDetails::IsUsingActorFoldersEnabled

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 102 · prototype

```
bool FWorldSettingsDetails::IsUsingActorFoldersEnabled(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029565)

Комментарий исходника

```
return true if the state of 'ULevel::bUseActorFolders' can be changed.
```

<a id="sym-1029597"></a>

## FWorldSettingsDetails::HandleAssetDropTargetIsAssetAcceptableForDrop

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 105 · prototype

```
bool FWorldSettingsDetails::HandleAssetDropTargetIsAssetAcceptableForDrop(const UObject * InObject) const
```

Комментарий исходника

```
Handles checking whether a given asset is acceptable for drag-and-drop.
```

<a id="sym-1029598"></a>

## FWorldSettingsDetails::HandleAssetDropped

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 108 · prototype

```
void FWorldSettingsDetails::HandleAssetDropped(UObject * Object,TSharedRef<IPropertyHandle> GameInfoProperty)
```

Комментарий исходника

```
Handles dropping an asset.
```

<a id="sym-1029599"></a>

## FLightmapCustomNodeBuilder::FLightmapCustomNodeBuilder

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 121 · prototype

```
FLightmapCustomNodeBuilder::FLightmapCustomNodeBuilder(const TSharedPtr<FAssetThumbnailPool> & InThumbnailPool)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029570)

<a id="sym-1029600"></a>

## FLightmapCustomNodeBuilder::~FLightmapCustomNodeBuilder

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 122 · prototype

```
FLightmapCustomNodeBuilder::~FLightmapCustomNodeBuilder()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029571)

<a id="sym-1029601"></a>

## FLightmapCustomNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 127 · prototype

```
void FLightmapCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029572)

Комментарий исходника

```
IDetailCustomNodeBuilder interface
```

<a id="sym-1029602"></a>

## FLightmapCustomNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 128 · prototype

```
void FLightmapCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029573)

<a id="sym-1029603"></a>

## FLightmapCustomNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 129 · prototype

```
void FLightmapCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029574)

<a id="sym-1029604"></a>

## FLightmapCustomNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 130 · function

```
void FLightmapCustomNodeBuilder::Tick(float DeltaTime)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1029605"></a>

## FLightmapCustomNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 131 · function

```
bool FLightmapCustomNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1029606"></a>

## FLightmapCustomNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 132 · function

```
FName FLightmapCustomNodeBuilder::GetName() const
```

AST · строки 132–132

```
132 Возвращает FName(TEXT("Lightmaps"))
```

<a id="sym-1029607"></a>

## FLightmapCustomNodeBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 133 · function

```
bool FLightmapCustomNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1029608"></a>

## FLightmapCustomNodeBuilder::FLightmapItem::FLightmapItem

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 142 · function

```
FLightmapCustomNodeBuilder::FLightmapItem::FLightmapItem(const FString & InObjectPath,const TSharedPtr<class FAssetThumbnail> & InThumbnail)
```

AST · строки 142–145

```
143 Инициализирует — : ObjectPath(InObjectPath) , Thumbnail(InThumbnail)
145 Пустое тело функции.
```

<a id="sym-1029609"></a>

## FLightmapCustomNodeBuilder::GetLightmapCountText

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 149 · prototype

```
FText FLightmapCustomNodeBuilder::GetLightmapCountText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029575)

Комментарий исходника

```
Handler for the lightmap count text in the right hand column
```

<a id="sym-1029610"></a>

## FLightmapCustomNodeBuilder::HandleLightingBuildKept

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 152 · prototype

```
void FLightmapCustomNodeBuilder::HandleLightingBuildKept()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029576)

Комментарий исходника

```
Handler for when lighting has been rebuilt and kept
```

<a id="sym-1029611"></a>

## FLightmapCustomNodeBuilder::HandleNewCurrentLevel

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 155 · prototype

```
void FLightmapCustomNodeBuilder::HandleNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029577)

Комментарий исходника

```
Handler for when the current level changes
```

<a id="sym-1029612"></a>

## FLightmapCustomNodeBuilder::MakeLightMapList

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 158 · prototype

```
TSharedRef<SWidget> FLightmapCustomNodeBuilder::MakeLightMapList(TSharedPtr<FLightmapItem> AssetItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029578)

Комментарий исходника

```
Handler for light map list view widget creation
```

<a id="sym-1029613"></a>

## FLightmapCustomNodeBuilder::OnGetLightMapContextMenuContent

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 161 · prototype

```
TSharedPtr<SWidget> FLightmapCustomNodeBuilder::OnGetLightMapContextMenuContent(TSharedPtr<FLightmapItem> Lightmap)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029579)

Комментарий исходника

```
Handler for context menus
```

<a id="sym-1029614"></a>

## FLightmapCustomNodeBuilder::OnMouseButtonUp

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 164 · prototype

```
FReply FLightmapCustomNodeBuilder::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<FLightmapItem> Lightmap)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029580)

Комментарий исходника

```
Handler for right clicking an item
```

<a id="sym-1029615"></a>

## FLightmapCustomNodeBuilder::OnLightMapListMouseButtonDoubleClick

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 167 · prototype

```
FReply FLightmapCustomNodeBuilder::OnLightMapListMouseButtonDoubleClick(const FGeometry & MyGeom,const FPointerEvent & PointerEvent,TWeakPtr<FLightmapItem> SelectedLightmap)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029581)

Комментарий исходника

```
Handler for double clicking an item
```

<a id="sym-1029616"></a>

## FLightmapCustomNodeBuilder::ExecuteViewLightmap

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 170 · prototype

```
void FLightmapCustomNodeBuilder::ExecuteViewLightmap(FString SelectedLightmapPath)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029582)

Комментарий исходника

```
Handler for when "View" is selected in the light map list
```

<a id="sym-1029617"></a>

## FLightmapCustomNodeBuilder::RefreshLightmapItems

Source/Editor/DetailCustomizations/Private/WorldSettingsDetails.h, строка 173 · prototype

```
void FLightmapCustomNodeBuilder::RefreshLightmapItems()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029583)

Комментарий исходника

```
Refreshes the list of lightmaps to display
```

<a id="sym-1029618"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/DetailCustomizations/Public/ActorDetailsDelegates.h, строка 10 · prototype

```
DECLARE_DELEGATE_RetVal(const TArray<TWeakObjectPtr<AActor>> &,FGetSelectedActors)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<TWeakObjectPtr<AActor>> &,FGetSelectedActors). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1029619"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/DetailCustomizations/Public/ActorDetailsDelegates.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FExtendActorDetails,class IDetailLayoutBuilder &,const FGetSelectedActors &)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FExtendActorDetails,class IDetailLayoutBuilder &,const FGetSelectedActors &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1029620"></a>

## FColorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 41 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FColorStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026570)

<a id="sym-1029621"></a>

## FColorStructCustomization::~FColorStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 42 · prototype

```
UE_API FColorStructCustomization::~FColorStructCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026573)

<a id="sym-1029622"></a>

## FColorStructCustomization::FColorStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 46 · function

```
FColorStructCustomization::FColorStructCustomization()
```

AST · строки 46–54

```
47 Инициализирует — : bIsLinearColor(false) , bIgnoreAlpha(false) , bIsInlineColorPickerVisible(false) , bIsInteractive(false) , bIsInBlueprint(false) , bDontUpdateWhileEditing(false)
53 Пустое тело функции.
```

<a id="sym-1029623"></a>

## FColorStructCustomization::GetColorAsLinear

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 65 · prototype

```
UE_API FPropertyAccess::Result FColorStructCustomization::GetColorAsLinear(FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026591)

Комментарий исходника

```
Get the color used by this struct as a linear color value
@param InColor To be filled with the color value used by this struct, or white if this struct is being used to edit multiple values
@return The result of trying to get the color value
```

<a id="sym-1029624"></a>

## FColorStructCustomization::TypeSupportsAlpha

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 71 · function

```
bool FColorStructCustomization::TypeSupportsAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1029625"></a>

## FColorStructCustomization::GatherSavedPreColorPickerColors

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 76 · prototype

```
UE_API void FColorStructCustomization::GatherSavedPreColorPickerColors()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026576)

Комментарий исходника

```
Stores the colors from the property into SavedPreColorPickerColors
```

<a id="sym-1029626"></a>

## FColorStructCustomization::SetLastPickerColorString

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 81 · prototype

```
UE_API void FColorStructCustomization::SetLastPickerColorString(const FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026580)

Комментарий исходника

```
Stores the color as a string in LastPickerColorString
```

<a id="sym-1029627"></a>

## FColorStructCustomization::ConvertToPerObjectColors

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 88 · prototype

```
UE_API TArray<FString> FColorStructCustomization::ConvertToPerObjectColors(const TArray<FLinearOrSrgbColor> & Colors) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026582)

Комментарий исходника

```
Converts Colors into strings
@param Colors Array of colors to convert
@return Array of colors converted to string
```

<a id="sym-1029628"></a>

## FColorStructCustomization::CreateColorWidget

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 93 · prototype

```
UE_API TSharedRef<SWidget> FColorStructCustomization::CreateColorWidget(TWeakPtr<IPropertyHandle>)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026574)

Комментарий исходника

```
Creates the color widget that when clicked spawns the color picker window.
```

<a id="sym-1029629"></a>

## FColorStructCustomization::GetMultipleValuesTextVisibility

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 99 · prototype

```
UE_API EVisibility FColorStructCustomization::GetMultipleValuesTextVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026592)

Комментарий исходника

```
Does this struct have multiple values?
@return EVisibility::Visible if it does, EVisibility::Collapsed otherwise
```

<a id="sym-1029630"></a>

## FColorStructCustomization::CreateColorPicker

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 107 · prototype

```
UE_API void FColorStructCustomization::CreateColorPicker(bool bUseAlpha)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026577)

Комментарий исходника

```
Creates a new color picker for interactively selecting the color

@param bUseAlpha If true alpha will be displayed, otherwise it is ignored
@param bOnlyRefreshOnOk If true the value of the property will only be refreshed when the user clicks OK in the color picker
```

<a id="sym-1029631"></a>

## FColorStructCustomization::CreateInlineColorPicker

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 110 · prototype

```
UE_API TSharedRef<SColorPicker> FColorStructCustomization::CreateInlineColorPicker(TWeakPtr<IPropertyHandle>)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026579)

Комментарий исходника

```
Creates a new color picker for interactively selecting color
```

<a id="sym-1029632"></a>

## FColorStructCustomization::OnSetColorFromColorPicker

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 117 · prototype

```
UE_API void FColorStructCustomization::OnSetColorFromColorPicker(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026581)

Комментарий исходника

```
Called when the property is set from the color picker 

@param NewColor The new color value
```

<a id="sym-1029633"></a>

## FColorStructCustomization::ResetColors

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 122 · prototype

```
UE_API void FColorStructCustomization::ResetColors()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026583)

Комментарий исходника

```
Called to reset all colors to before the color picker spawned
```

<a id="sym-1029634"></a>

## FColorStructCustomization::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 130 · prototype

```
UE_API void FColorStructCustomization::OnColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026584)

Комментарий исходника

```
Called when the user clicks cancel in the color picker
The values are reset to their original state when this happens

@param OriginalColor Original color of the property
```

<a id="sym-1029635"></a>

## FColorStructCustomization::OnColorPickerWindowClosed

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 135 · prototype

```
UE_API void FColorStructCustomization::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026585)

Комментарий исходника

```
Called when the color picker window is clsoed
```

<a id="sym-1029636"></a>

## FColorStructCustomization::OnColorPickerInteractiveBegin

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 140 · prototype

```
UE_API void FColorStructCustomization::OnColorPickerInteractiveBegin()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026586)

Комментарий исходника

```
Called when the user enters an interactive color change (dragging something in the picker)
```

<a id="sym-1029637"></a>

## FColorStructCustomization::OnColorPickerInteractiveEnd

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 145 · prototype

```
UE_API void FColorStructCustomization::OnColorPickerInteractiveEnd()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026587)

Комментарий исходника

```
Called when the user completes an interactive color change (dragging something in the picker)
```

<a id="sym-1029638"></a>

## FColorStructCustomization::OnGetColorForColorBlock

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 150 · prototype

```
UE_API FLinearColor FColorStructCustomization::OnGetColorForColorBlock() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026588)

Комментарий исходника

```
@return The color that should be displayed in the color block
```

<a id="sym-1029639"></a>

## FColorStructCustomization::OnGetSlateColorForBlock

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 155 · prototype

```
UE_API FSlateColor FColorStructCustomization::OnGetSlateColorForBlock() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026589)

Комментарий исходника

```
@return The color that should be displayed in the color block in slate color format
```

<a id="sym-1029640"></a>

## FColorStructCustomization::GetColorWidgetBorderColor

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 160 · prototype

```
UE_API FSlateColor FColorStructCustomization::GetColorWidgetBorderColor() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026590)

Комментарий исходника

```
@return The border color encompassing the entire color block
```

<a id="sym-1029641"></a>

## FColorStructCustomization::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 164 · prototype

```
UE_API FReply FColorStructCustomization::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026593)

Комментарий исходника

```
Called when the user clicks in the color block (opens inline color picker)
```

<a id="sym-1029642"></a>

## FColorStructCustomization::OnOpenFullColorPickerClicked

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 167 · prototype

```
UE_API FReply FColorStructCustomization::OnOpenFullColorPickerClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026594)

Комментарий исходника

```
Called when the user clicks on the the button to get the full color picker
```

<a id="sym-1029643"></a>

## FColorStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 173 · prototype

```
UE_API void FColorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026571)

<a id="sym-1029644"></a>

## FColorStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 174 · prototype

```
UE_API void FColorStructCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026572)

<a id="sym-1029645"></a>

## FColorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 175 · prototype

```
UE_API void FColorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026575)

<a id="sym-1029646"></a>

## FColorStructCustomization::FLinearOrSrgbColor::FLinearOrSrgbColor

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 181 · function

```
FColorStructCustomization::FLinearOrSrgbColor::FLinearOrSrgbColor(const FLinearColor & InLinearColor)
```

AST · строки 181–183

```
182 Инициализирует — : LinearColor(InLinearColor)
183 Пустое тело функции.
```

<a id="sym-1029647"></a>

## FColorStructCustomization::FLinearOrSrgbColor::FLinearOrSrgbColor

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 185 · function

```
FColorStructCustomization::FLinearOrSrgbColor::FLinearOrSrgbColor(const FColor & InSrgbColor)
```

AST · строки 185–187

```
186 Инициализирует — : SrgbColor(InSrgbColor)
187 Пустое тело функции.
```

<a id="sym-1029648"></a>

## FColorStructCustomization::FLinearOrSrgbColor::GetLinear

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 189 · function

```
FLinearColor FColorStructCustomization::FLinearOrSrgbColor::GetLinear() const
```

AST · строки 189–189

```
189 Возвращает LinearColor
```

<a id="sym-1029649"></a>

## FColorStructCustomization::FLinearOrSrgbColor::GetSrgb

Source/Editor/DetailCustomizations/Public/Customizations/ColorStructCustomization.h, строка 190 · function

```
FColor FColorStructCustomization::FLinearOrSrgbColor::GetSrgb() const
```

AST · строки 190–190

```
190 Возвращает SrgbColor
```

<a id="sym-1029650"></a>

## FCurveTableCustomizationLayout::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 57 · function

```
TSharedRef<IPropertyTypeCustomization> FCurveTableCustomizationLayout::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCurveTableCustomizationLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MakeShareable( new FCurveTableCustomizationLayout )
```

<a id="sym-1029651"></a>

## FCurveTableCustomizationLayout::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 63 · function

```
void FCurveTableCustomizationLayout::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 63–72

```
65 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
67 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget( FText::GetEmpty(), FText::GetEmpty() ) ]
```

<a id="sym-1029652"></a>

## FCurveTableCustomizationLayout::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 74 · function

```
void FCurveTableCustomizationLayout::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 74–111

```
77 Записывает в CurveTablePropertyHandle значение InStructPropertyHandle->GetChildHandle( "CurveTable" )
78 Записывает в RowNamePropertyHandle значение InStructPropertyHandle->GetChildHandle( "RowName" )
80 Если ( CurveTablePropertyHandle->IsValidHandle() && RowNamePropertyHandle->IsValidHandle() )
83   Вызывает StructCustomizationUtils.GetPropertyUtilities()->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FCurveTableCustomizationLayout::OnInitialRefresh))
85   Вызывает CreateCurveTableChildProperty(StructBuilder)
87   Объявляет — FSimpleDelegate OnCurveTableChangedDelegate = FSimpleDelegate::CreateSP( this, &FCurveTableCustomizationLayout::OnCurveTableChanged );
88   Вызывает CurveTablePropertyHandle->SetOnPropertyValueChanged( OnCurveTableChangedDelegate )
91   Операция — StructBuilder.AddCustomRow( NSLOCTEXT("CurveTable", "RowNameLabel", "Row Name" ) ) .NameContent() [ SNew( STextBlock ) .Text( NSLOCTEXT("CurveTable", "RowNameLabel", "Row Name" ) ) .Font( StructCustomizationUtils.GetRegularFont() ) ] .ValueContent() [ SAssignNew( RowNameComboButton, SComboButton ) .OnGetMenuContent( this, &FCurveTableCustomizationLayout::GetListContent ) .ContentPadding( FMargin( 2.0f, 2.0f ) ) .ButtonContent() [ SNew( STextBlock ) .Text( this, &FCurveTableCustomizationLayout::GetRowNameComboBoxContentText ) .ToolTipText( this, &FCurveTableCustomizationLayout::GetRowNameComboBoxContentText ) ] ]
```

<a id="sym-1029653"></a>

## FCurveTableCustomizationLayout::CreateCurveTableChildProperty

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 113 · function

```
void FCurveTableCustomizationLayout::CreateCurveTableChildProperty(IDetailChildrenBuilder & StructBuilder)
```

AST · строки 113–117

```
116 Вызывает StructBuilder.AddProperty( CurveTablePropertyHandle.ToSharedRef() )
```

<a id="sym-1029654"></a>

## FCurveTableCustomizationLayout::InitWidgetContent

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 121 · function

```
TSharedPtr<FString> FCurveTableCustomizationLayout::InitWidgetContent(bool bShouldModifyData)
```

AST · строки 121–175

```
123 Объявляет — TSharedPtr<FString> InitialValue;
125 Объявляет — FName RowName;
126 Объявляет — const FPropertyAccess::Result RowResult = RowNamePropertyHandle->GetValue( RowName );
127 Вызывает RowNames.Empty()
129 Если ( RowResult != FPropertyAccess::Fail )
132   Объявляет — UCurveTable* CurveTable = nullptr;
133   Вызывает CurveTablePropertyHandle->GetValue((UObject*&)CurveTable)
135   Если ( CurveTable != nullptr )
138     Цикл — for ( TMap<FName, FRealCurve*>::TConstIterator Iterator(CurveTable->GetRowMap()); Iterator; ++Iterator )
141       Объявляет — TSharedRef<FString> RowNameItem = MakeShareable(new FString(Iterator.Key().ToString()));
142       Вызывает RowNames.Add(RowNameItem)
145       Если ( Iterator.Key() == RowName )
147         Записывает в InitialValue значение RowNameItem
152   Если (!InitialValue.IsValid() && RowResult != FPropertyAccess::MultipleValues)
155     Записывает в InitialValue значение MakeShareable(new FString(TEXT("None")))
160   Если ( InitialValue.IsValid() && bShouldModifyData )
162     Объявляет — TArray<void*> RawData;
165     Вызывает RowNamePropertyHandle->AccessRawData(RawData)
166     Если ( RawData.Num() == 1 )
168       Объявляет — FName* RawFName = (FName*)RawData[0];
169       Записывает в *RawFName значение **InitialValue
174 Возвращает InitialValue
```

<a id="sym-1029655"></a>

## FCurveTableCustomizationLayout::GetListContent

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 178 · prototype

```
UE_API TSharedRef<SWidget> FCurveTableCustomizationLayout::GetListContent()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026995)

Комментарий исходника

```
Returns the ListView for the ComboButton
```

<a id="sym-1029656"></a>

## FCurveTableCustomizationLayout::OnInitialRefresh

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 181 · function

```
void FCurveTableCustomizationLayout::OnInitialRefresh()
```

AST · строки 181–189

```
183 Записывает в CurrentSelectedItem значение InitWidgetContent(false)
184 Если (RowNameComboListView.IsValid() && CurrentSelectedItem.IsValid())
186   Вызывает RowNameComboListView->SetSelection(CurrentSelectedItem)
187   Вызывает RowNameComboListView->RequestListRefresh()
```

<a id="sym-1029657"></a>

## FCurveTableCustomizationLayout::OnCurveTableChanged

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 192 · function

```
void FCurveTableCustomizationLayout::OnCurveTableChanged()
```

AST · строки 192–200

```
194 Записывает в CurrentSelectedItem значение InitWidgetContent(true)
195 Если (RowNameComboListView.IsValid())
197   Вызывает RowNameComboListView->SetSelection(CurrentSelectedItem)
198   Вызывает RowNameComboListView->RequestListRefresh()
```

<a id="sym-1029658"></a>

## FCurveTableCustomizationLayout::HandleRowNameComboBoxGenarateWidget

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 203 · function

```
TSharedRef<ITableRow> FCurveTableCustomizationLayout::HandleRowNameComboBoxGenarateWidget(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 203–210

```
205 Возвращает SNew( STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew( STextBlock ).Text( FText::FromString(*InItem) ) ]
```

<a id="sym-1029659"></a>

## FCurveTableCustomizationLayout::GetRowNameComboBoxContentText

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 213 · function

```
FText FCurveTableCustomizationLayout::GetRowNameComboBoxContentText() const
```

AST · строки 213–230

```
215 Объявляет — FName RowNameValue;
216 Объявляет — const FPropertyAccess::Result RowResult = RowNamePropertyHandle->GetValue( RowNameValue );
217 Если ( RowResult != FPropertyAccess::MultipleValues )
219   Объявляет — TSharedPtr<FString> SelectedRowName = CurrentSelectedItem;
220   Если ( SelectedRowName.IsValid() )
222     Возвращает FText::FromString(*SelectedRowName)
224   Иначе
226     Возвращает NSLOCTEXT( "CurveTableCustomization", "None", "None" )
229 Возвращает NSLOCTEXT( "CurveTableCustomization", "MultipleValues", "Multiple Values" )
```

<a id="sym-1029660"></a>

## FCurveTableCustomizationLayout::OnSelectionChanged

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 233 · function

```
void FCurveTableCustomizationLayout::OnSelectionChanged(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 233–244

```
235 Если ( SelectedItem.IsValid() )
237   Записывает в CurrentSelectedItem значение SelectedItem
238   Объявляет — FName NewValue = FName( **SelectedItem );
239   Вызывает RowNamePropertyHandle->SetValue( NewValue )
242   Вызывает RowNameComboButton->SetIsOpen( false )
```

<a id="sym-1029661"></a>

## FCurveTableCustomizationLayout::OnFilterTextChanged

Source/Editor/DetailCustomizations/Public/Customizations/CurveTableCustomization.h, строка 247 · function

```
void FCurveTableCustomizationLayout::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 247–274

```
249 Объявляет — FString CurrentFilterText = InFilterText.ToString();
251 Объявляет — FName RowName;
252 Объявляет — const FPropertyAccess::Result RowResult = RowNamePropertyHandle->GetValue( RowName );
253 Вызывает RowNames.Empty()
256 Объявляет — UCurveTable* CurveTable = nullptr;
257 Вызывает CurveTablePropertyHandle->GetValue( ( UObject*& )CurveTable )
259 Если ( CurveTable != nullptr )
262   Цикл — for( TMap<FName, FRealCurve*>::TConstIterator Iterator( CurveTable->GetRowMap() ); Iterator; ++Iterator )
265     Объявляет — FString RowString = Iterator.Key().ToString();
266     Если ( CurrentFilterText == TEXT("") || RowString.Contains(CurrentFilterText) )
268       Объявляет — TSharedRef<FString> RowNameItem = MakeShareable( new FString( RowString ) );
269       Вызывает RowNames.Add( RowNameItem )
273 Вызывает RowNameComboListView->RequestListRefresh()
```

<a id="sym-1029662"></a>

## FLinearColorRampCustomization::FLinearColorRampCustomization

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 17 · prototype

```
FLinearColorRampCustomization::FLinearColorRampCustomization()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1029663"></a>

## FLinearColorRampCustomization::FLinearColorRampCustomization

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 18 · prototype

```
FLinearColorRampCustomization::FLinearColorRampCustomization(const FLinearColorRampCustomizationArgs InArgs)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027873)

<a id="sym-1029664"></a>

## FLinearColorRampCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLinearColorRampCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027874)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1029665"></a>

## FLinearColorRampCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLinearColorRampCustomization::MakeInstance(const FLinearColorRampCustomizationArgs InArgs)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027875)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it, with arguments
```

<a id="sym-1029666"></a>

## FLinearColorRampCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 27 · prototype

```
void FLinearColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027876)

Комментарий исходника

```
~ Begin - IPropertyTypeCustomization interface
```

<a id="sym-1029667"></a>

## FLinearColorRampCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/LinearColorRampCustomization.h, строка 28 · function

```
void FLinearColorRampCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1029668"></a>

## FMathStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 34 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FMathStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028024)

<a id="sym-1029669"></a>

## FMathStructCustomization::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 37 · prototype

```
FMathStructCustomization::DECLARE_MULTICAST_DELEGATE_FourParams(FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1029670"></a>

## FMathStructCustomization::FMathStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 39 · function

```
FMathStructCustomization::FMathStructCustomization()
```

AST · строки 39–42

```
40 Инициализирует — : bIsUsingSlider(false) , bPreserveScaleRatio(false)
42 Пустое тело функции.
```

<a id="sym-1029671"></a>

## FMathStructCustomization::~FMathStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 44 · prototype

```
FMathStructCustomization::~FMathStructCustomization()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1029672"></a>

## FMathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 47 · prototype

```
UE_API void FMathStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028025)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1029673"></a>

## FMathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 48 · prototype

```
UE_API void FMathStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028026)

<a id="sym-1029674"></a>

## FMathStructCustomization::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 51 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & FMathStructCustomization::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnNumericEntryBoxDynamicSliderMaxValueChanged
```

<a id="sym-1029675"></a>

## FMathStructCustomization::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 52 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & FMathStructCustomization::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnNumericEntryBoxDynamicSliderMinValueChanged
```

<a id="sym-1029676"></a>

## FMathStructCustomization::OnDynamicSliderMaxValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 56 · prototype

```
void FMathStructCustomization::OnDynamicSliderMaxValueChanged(NumericType NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028043)

Комментарий исходника

```
Callback when the max/min spinner value are changed (only apply if SupportDynamicSliderMaxValue or SupportDynamicSliderMinValue are true)
```

<a id="sym-1029677"></a>

## FMathStructCustomization::OnDynamicSliderMinValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 59 · prototype

```
void FMathStructCustomization::OnDynamicSliderMinValueChanged(NumericType NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028044)

<a id="sym-1029678"></a>

## FMathStructCustomization::IsValueEnabled

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 66 · prototype

```
UE_API bool FMathStructCustomization::IsValueEnabled(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028052)

Комментарий исходника

```
Called to see if the value is enabled for editing

@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029679"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 89 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,FNumericMetadata<NumericType> & MetadataOut)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028041)

Комментарий исходника

```
Utility function that will extract common Math related numeric metadata
```

<a id="sym-1029680"></a>

## FMathStructCustomization::ExtractNumericMetadata

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 93 · prototype

```
void FMathStructCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<NumericType> & MinValue,TOptional<NumericType> & MaxValue,TOptional<NumericType> & SliderMinValue,TOptional<NumericType> & SliderMaxValue,NumericType & SliderExponent,NumericType & Delta,int32 & ShiftMouseMovePixelPerDelta,bool & bSupportDynamicSliderMaxValue,bool & bSupportDynamicSliderMinValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028036)

<a id="sym-1029681"></a>

## FMathStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 106 · prototype

```
UE_API void FMathStructCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028030)

Комментарий исходника

```
Makes the header row for the customization

@param StructPropertyHandle	Handle to the struct property
@param Row	The header row to add widgets to
```

<a id="sym-1029682"></a>

## FMathStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 114 · prototype

```
UE_API void FMathStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028035)

Комментарий исходника

```
Gets the sorted children for the struct

@param StructPropertyHandle	The handle to the struct property
@param OutChildren			The child array that should be populated in the order that children should be displayed
```

<a id="sym-1029683"></a>

## FMathStructCustomization::MakeChildWidget

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 122 · prototype

```
UE_API TSharedRef<SWidget> FMathStructCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028045)

Комментарий исходника

```
Constructs a widget for the property handle 

@param StructurePropertyHandle	handle of the struct property
@param PropertyHandle	Child handle of the struct property
```

<a id="sym-1029684"></a>

## FMathStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 133 · prototype

```
TOptional<NumericType> FMathStructCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028046)

Комментарий исходника

```
Gets the value as a float for the provided property handle

@param WeakHandlePtr	Handle to the property to get the value from
@return The value or unset if it could not be accessed
```

<a id="sym-1029685"></a>

## FMathStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 143 · prototype

```
void FMathStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028047)

Комментарий исходника

```
Called when the value is committed from the property editor

@param NewValue		The new value of the property as a float
@param CommitType	How the value was committed (unused)
@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029686"></a>

## FMathStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 153 · prototype

```
void FMathStructCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028048)

Комментарий исходника

```
Called when the value is changed in the property editor

@param NewValue		The new value of the property as a float
@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029687"></a>

## FMathStructCustomization::SetValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 163 · prototype

```
void FMathStructCustomization::SetValue(NumericType NewValue,EPropertyValueSetFlags::Type Flags,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028049)

Комментарий исходника

```
Called to set the value of the property handle.

@param NewValue		The new value of the property as a float
@param Flags         The flags to pass when setting the value on the property handle.
@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029688"></a>

## FMathStructCustomization::OnGetValueToolTip

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 172 · prototype

```
UE_API FText FMathStructCustomization::OnGetValueToolTip(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028050)

Комментарий исходника

```
Gets the tooltip for the value. Displays the property name and the current value

@praram WeakHandlePtr Handle to the property to get the value from
```

<a id="sym-1029689"></a>

## FMathStructCustomization::OnGetValueToolTipTextFormat

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 176 · prototype

```
UE_API TOptional<FTextFormat> FMathStructCustomization::OnGetValueToolTipTextFormat(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028051)

<a id="sym-1029690"></a>

## FMathStructCustomization::GetPreserveScaleRatioImage

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 179 · prototype

```
UE_API const FSlateBrush * FMathStructCustomization::GetPreserveScaleRatioImage() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028031)

Комментарий исходника

```
Gets the brush to use for the lock icon.
```

<a id="sym-1029691"></a>

## FMathStructCustomization::IsPreserveScaleRatioChecked

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 182 · prototype

```
UE_API ECheckBoxState FMathStructCustomization::IsPreserveScaleRatioChecked() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028032)

Комментарий исходника

```
Gets the checked value of the preserve scale ratio option
```

<a id="sym-1029692"></a>

## FMathStructCustomization::OnPreserveScaleRatioToggled

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 185 · prototype

```
UE_API void FMathStructCustomization::OnPreserveScaleRatioToggled(ECheckBoxState NewState,TWeakPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028033)

Комментарий исходника

```
Called when the user toggles preserve ratio.
```

<a id="sym-1029693"></a>

## FMathStructCustomization::OnNormalizeClicked

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 187 · prototype

```
UE_API FReply FMathStructCustomization::OnNormalizeClicked(TWeakPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028034)

<a id="sym-1029694"></a>

## FMathStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 192 · prototype

```
UE_API void FMathStructCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028053)

Комментарий исходника

```
Called when a value starts to be changed by a slider
```

<a id="sym-1029695"></a>

## FMathStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 196 · prototype

```
void FMathStructCustomization::OnEndSliderMovement(NumericType NewValue)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028054)

Комментарий исходника

```
Called when a value stops being changed by a slider
```

<a id="sym-1029696"></a>

## FMathStructCustomization::MakeNumericWidget

Source/Editor/DetailCustomizations/Public/Customizations/MathStructCustomizations.h, строка 199 · prototype

```
TSharedRef<SWidget> FMathStructCustomization::MakeNumericWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028042)

<a id="sym-1029697"></a>

## TProxyValue::TProxyValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 43 · function

```
TProxyValue::TProxyValue()
```

AST · строки 43–47

```
44 Инициализирует — : Value() , bIsSet(false)
46 Пустое тело функции.
```

<a id="sym-1029698"></a>

## TProxyValue::TProxyValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 49 · function

```
TProxyValue::TProxyValue(const ObjectType & InValue)
```

AST · строки 49–53

```
50 Инициализирует — : Value(InValue) , bIsSet(false)
52 Пустое тело функции.
```

<a id="sym-1029699"></a>

## TProxyValue::Set

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 59 · function

```
void TProxyValue::Set(const ObjectType & InValue)
```

AST · строки 59–63

```
61 Записывает в Value значение InValue
62 Записывает в bIsSet значение true
```

<a id="sym-1029700"></a>

## TProxyValue::Get

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 69 · function

```
const ObjectType & TProxyValue::Get() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Value
```

<a id="sym-1029701"></a>

## TProxyValue::Get

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 78 · function

```
ObjectType & TProxyValue::Get()
```

Границы Ctags · строки 78–81

```
80 Возвращает Value
```

<a id="sym-1029702"></a>

## TProxyValue::IsSet

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 87 · function

```
bool TProxyValue::IsSet() const
```

AST · строки 87–90

```
89 Возвращает bIsSet
```

<a id="sym-1029703"></a>

## TProxyValue::MarkAsSet

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 95 · function

```
void TProxyValue::MarkAsSet()
```

Выполняет присваивание bIsSet из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bIsSet значение true
```

<a id="sym-1029704"></a>

## TProxyProperty::TProxyProperty

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 115 · function

```
TProxyProperty::TProxyProperty(const TSharedRef<TProxyValue<ObjectType>> & InValue,PropertyType & InPropertyValue)
```

AST · строки 115–120

```
116 Инициализирует — : Value(InValue) , Property(InPropertyValue) , bIsSet(false)
119 Пустое тело функции.
```

<a id="sym-1029705"></a>

## TProxyProperty::Set

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 126 · function

```
void TProxyProperty::Set(const PropertyType & InPropertyValue)
```

AST · строки 126–131

```
128 Записывает в Property значение InPropertyValue
129 Вызывает Value->MarkAsSet()
130 Записывает в bIsSet значение true
```

<a id="sym-1029706"></a>

## TProxyProperty::Get

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 137 · function

```
const PropertyType & TProxyProperty::Get() const
```

Границы Ctags · строки 137–140

```
139 Возвращает Property
```

<a id="sym-1029707"></a>

## TProxyProperty::IsSet

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 146 · function

```
bool TProxyProperty::IsSet() const
```

AST · строки 146–149

```
148 Возвращает bIsSet
```

<a id="sym-1029708"></a>

## FMathStructProxyCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 170 · prototype

```
UE_API void FMathStructProxyCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028055)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029709"></a>

## FMathStructProxyCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 173 · prototype

```
UE_API void FMathStructProxyCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028056)

Комментарий исходника

```
FMathStructCustomization interface
```

<a id="sym-1029710"></a>

## FMathStructProxyCustomization::CacheValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 182 · prototype

```
bool FMathStructProxyCustomization::CacheValues(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029711"></a>

## FMathStructProxyCustomization::FlushValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 189 · prototype

```
bool FMathStructProxyCustomization::FlushValues(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029712"></a>

## FMathStructProxyCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 200 · prototype

```
TSharedRef<SWidget> FMathStructProxyCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & StructPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & Label,bool bRotationInDegrees=false,const FLinearColor & LabelColor=FCoreStyle::Get ().GetColor ("DefaultForeground"))
```

[Разбор связанной реализации](symbols-1030.md#sym-1029720)

Комментарий исходника

```
Helper function to make a numeric property widget to edit a proxy value.
@param	StructPropertyHandle	Property handle to the containing struct
@param	ProxyValue				The value we will be editing in the proxy data.
@param	Label					A label to use for this value.
@param	bRotationInDegrees		Whether this is to be used for a rotation value (configures sliders appropriately).
@return the newly created widget.
```

<a id="sym-1029713"></a>

## FMathStructProxyCustomization::OnGetValueToolTip

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 204 · prototype

```
FText FMathStructProxyCustomization::OnGetValueToolTip(TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue,FText Label) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028058)

<a id="sym-1029714"></a>

## FMathStructProxyCustomization::OnGetValueToolTipTextFormat

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 206 · prototype

```
TOptional<FTextFormat> FMathStructProxyCustomization::OnGetValueToolTipTextFormat(FText Label) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028059)

<a id="sym-1029715"></a>

## FMathStructProxyCustomization::OnGetValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 218 · prototype

```
TOptional<NumericType> FMathStructProxyCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029722)

Комментарий исходника

```
Gets the value as a float for the provided property handle

@param WeakHandlePtr	Handle to the property to get the value from
@param ProxyValue	Proxy value to get value from.
@return The value or unset if it could not be accessed
```

<a id="sym-1029716"></a>

## FMathStructProxyCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 228 · prototype

```
void FMathStructProxyCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029723)

Комментарий исходника

```
Called when the value is committed from the property editor

@param NewValue		The new value of the property as a float
@param CommitType	How the value was committed (unused)
@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029717"></a>

## FMathStructProxyCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 237 · prototype

```
void FMathStructProxyCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029724)

Комментарий исходника

```
Called when the value is changed in the property editor

@param NewValue		The new value of the property as a float
@param WeakHandlePtr	Handle to the property that the new value is for
```

<a id="sym-1029718"></a>

## FMathStructProxyCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 240 · prototype

```
void FMathStructProxyCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028057)

Комментарий исходника

```
Called when a value starts to be changed by a slider
```

<a id="sym-1029719"></a>

## FMathStructProxyCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 244 · prototype

```
void FMathStructProxyCustomization::OnEndSliderMovement(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029721)

Комментарий исходника

```
Called when a value stops being changed by a slider
```

<a id="sym-1029720"></a>

## FMathStructProxyCustomization::MakeNumericProxyWidget

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 252 · function

```
TSharedRef<SWidget> FMathStructProxyCustomization::MakeNumericProxyWidget(TSharedRef<IPropertyHandle> & StructPropertyHandle,TSharedRef<TProxyProperty<ProxyType,NumericType>> & ProxyValue,const FText & Label,bool bRotationInDegrees,const FLinearColor & LabelBackgroundColor)
```

AST · строки 252–291

```
259 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = StructPropertyHandle;
261 Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> TypeInterface = nullptr;
262 Если (FUnitConversion::Settings().ShouldDisplayUnits() && bRotationInDegrees)
264   Записывает в TypeInterface значение MakeShared<TNumericUnitTypeInterface<NumericType>>(EUnit::Degrees)
267 Возвращает SNew(SNumericEntryBox<NumericType>) .IsEnabled(this, &FMathStructProxyCustomization::IsValueEnabled, WeakHandlePtr) .Value(this, &FMathStructProxyCustomization::OnGetValue<ProxyType, NumericType>, WeakHandlePtr, ProxyValue) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FMathStructProxyCustomization::OnValueCommitted<ProxyType, NumericType>, WeakHandlePtr, ProxyValue) .OnValueChanged(this, &FMathStructProxyCustomization::OnValueChanged<ProxyType, NumericType>, WeakHandlePtr, ProxyValue) .OnBeginSliderMovement(this, &FMathStructProxyCustomization::OnBeginSliderMovement) .OnEndSliderMovement(this, &FMathStructProxyCustomization::OnEndSliderMovement<ProxyType, NumericType>, WeakHandlePtr, ProxyValue) // Only allow spin on handles with one object. Otherwise it is not clear what value to spin .AllowSpin(StructPropertyHandle->GetNumOuterObjects() == 1) .MinValue(TOptional<NumericType>()) .MaxValue(TOptional<NumericType>()) .MaxSliderValue(bRotationInDegrees ? 360.0f : TOptional<NumericType>()) .MinSliderValue(bRotationInDegrees ? 0.0f : TOptional<NumericType>()) .LabelPadding(FMargin(3)) .ToolTipTextFormat(this, &FMathStructProxyCustomization::OnGetValueToolTipTextFormat, Label) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .TypeInterface(TypeInterface) .Label() [ SNumericEntryBox<NumericType>::BuildNarrowColorLabel(LabelBackgroundColor) ]
```

<a id="sym-1029721"></a>

## FMathStructProxyCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 294 · function

```
void FMathStructProxyCustomization::OnEndSliderMovement(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 294–300

```
296 Записывает в bIsUsingSlider значение false
298 Вызывает ProxyValue->Set(NewValue)
299 Вызывает FlushValues(WeakHandlePtr)
```

<a id="sym-1029722"></a>

## FMathStructProxyCustomization::OnGetValue

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 303 · function

```
TOptional<NumericType> FMathStructProxyCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue) const
```

AST · строки 303–310

```
305 Если (CacheValues(WeakHandlePtr))
307   Возвращает ProxyValue->Get()
309 Возвращает TOptional<NumericType>()
```

<a id="sym-1029723"></a>

## FMathStructProxyCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 313 · function

```
void FMathStructProxyCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 313–320

```
315 Если (!bIsUsingSlider && !GIsTransacting)
317   Вызывает ProxyValue->Set(NewValue)
318   Вызывает FlushValues(WeakHandlePtr)
```

<a id="sym-1029724"></a>

## FMathStructProxyCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 323 · function

```
void FMathStructProxyCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr,TSharedRef<TProxyProperty<ProxyType,NumericType>> ProxyValue)
```

AST · строки 323–330

```
325 Если ( bIsUsingSlider )
327   Вызывает ProxyValue->Set(NewValue)
328   Вызывает FlushValues(WeakHandlePtr)
```

<a id="sym-1029725"></a>

## FMatrixStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 349 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMatrixStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028060)

<a id="sym-1029726"></a>

## FMatrixStructCustomization::FMatrixStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 352 · function

```
FMatrixStructCustomization::FMatrixStructCustomization()
```

AST · строки 352–367

```
353 Инициализирует — : CachedRotation(MakeShareable( new TProxyValue<UE::Math::TRotator<T>>(UE::Math::TRotator<T>::ZeroRotator))) , CachedRotationYaw(MakeShareable( new TProxyProperty<UE::Math::TRotator<T>, T>(CachedRotation, CachedRotation->Get().Yaw))) , CachedRotationPitch(MakeShareable( new TProxyProperty<UE::Math::TRotator<T>, T>(CachedRotation, CachedRotation->Get().Pitch))) , CachedRotationRoll(MakeShareable( new TProxyProperty<UE::Math::TRotator<T>, T>(CachedRotation, CachedRotation->Get().Roll))) , CachedTranslation(MakeShareable( new TProxyValue<UE::Math::TVector<T>>(UE::Math::TVector<T>::ZeroVector))) , CachedTranslationX(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedTranslation, CachedTranslation->Get().X))) , CachedTranslationY(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedTranslation, CachedTranslation->Get().Y))) , CachedTranslationZ(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedTranslation, CachedTranslation->Get().Z))) , CachedScale(MakeShareable( new TProxyValue<UE::Math::TVector<T>>(UE::Math::TVector<T>::ZeroVector))) , CachedScaleX(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedScale, CachedScale->Get().X))) , CachedScaleY(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedScale, CachedScale->Get().Y))) , CachedScaleZ(MakeShareable( new TProxyProperty<UE::Math::TVector<T>, T>(CachedScale, CachedScale->Get().Z))) , bUseLeftUpForwardAxisDisplayCoordinateSystem( false )
366 Пустое тело функции.
```

<a id="sym-1029727"></a>

## FMatrixStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 370 · prototype

```
UE_API void FMatrixStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028074)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029728"></a>

## FMatrixStructCustomization::CustomizeLocation

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 374 · prototype

```
void FMatrixStructCustomization::CustomizeLocation(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028062)

Комментарий исходника

```
Customization utility functions
```

<a id="sym-1029729"></a>

## FMatrixStructCustomization::CustomizeRotation

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 375 · prototype

```
void FMatrixStructCustomization::CustomizeRotation(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row,TOptional<FText> OverrideName=TOptional<FText>{})
```

[Разбор связанной реализации](symbols-1029.md#sym-1028066)

<a id="sym-1029730"></a>

## FMatrixStructCustomization::CustomizeScale

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 376 · prototype

```
void FMatrixStructCustomization::CustomizeScale(TSharedRef<class IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028070)

<a id="sym-1029731"></a>

## FMatrixStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 379 · prototype

```
UE_API void FMatrixStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028061)

Комментарий исходника

```
FMathStructCustomization interface
```

<a id="sym-1029732"></a>

## FMatrixStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 382 · prototype

```
UE_API bool FMatrixStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028079)

Комментарий исходника

```
FMathStructProxyCustomization interface
```

<a id="sym-1029733"></a>

## FMatrixStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 383 · prototype

```
UE_API bool FMatrixStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028080)

<a id="sym-1029734"></a>

## FMatrixStructCustomization::GetSwizzle

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 384 · prototype

```
UE_API FIntVector4 FMatrixStructCustomization::GetSwizzle() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028081)

<a id="sym-1029735"></a>

## FMatrixStructCustomization::OnCopy

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 386 · prototype

```
UE_API void FMatrixStructCustomization::OnCopy(FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028075)

<a id="sym-1029736"></a>

## FMatrixStructCustomization::OnPaste

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 387 · prototype

```
UE_API void FMatrixStructCustomization::OnPaste(FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028076)

<a id="sym-1029737"></a>

## FMatrixStructCustomization::PasteFromText

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 389 · prototype

```
void FMatrixStructCustomization::PasteFromText(const FString & InTag,const FString & InText,FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028078)

<a id="sym-1029738"></a>

## FMatrixStructCustomization::OnPasteFromText

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 395 · prototype

```
void FMatrixStructCustomization::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,FTransformField::Type Type,TWeakPtr<IPropertyHandle> PropertyHandlePtr)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028077)

<a id="sym-1029739"></a>

## FTransformStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 432 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTransformStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028082)

<a id="sym-1029740"></a>

## FTransformStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 436 · prototype

```
UE_API bool FTransformStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028083)

Комментарий исходника

```
FMathStructProxyCustomization interface
```

<a id="sym-1029741"></a>

## FTransformStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 437 · prototype

```
UE_API bool FTransformStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028084)

<a id="sym-1029742"></a>

## FTransformStructCustomization::GetSwizzle

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 438 · prototype

```
UE_API FIntVector4 FTransformStructCustomization::GetSwizzle() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028085)

<a id="sym-1029743"></a>

## FQuatStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 448 · prototype

```
TSharedRef<IPropertyTypeCustomization> FQuatStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028086)

<a id="sym-1029744"></a>

## FQuatStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 451 · prototype

```
UE_API void FQuatStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028088)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029745"></a>

## FQuatStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 454 · prototype

```
UE_API void FQuatStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028087)

Комментарий исходника

```
FMathStructCustomization interface
```

<a id="sym-1029746"></a>

## FQuatStructCustomization::CacheValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 458 · prototype

```
UE_API bool FQuatStructCustomization::CacheValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028089)

Комментарий исходника

```
FMathStructProxyCustomization interface
```

<a id="sym-1029747"></a>

## FQuatStructCustomization::FlushValues

Source/Editor/DetailCustomizations/Public/Customizations/MathStructProxyCustomizations.h, строка 459 · prototype

```
UE_API bool FQuatStructCustomization::FlushValues(TWeakPtr<IPropertyHandle> PropertyHandlePtr) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028090)

<a id="sym-1029748"></a>

## FMobilityCustomization::FMobilityCustomization

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 32 · prototype

```
UE_API FMobilityCustomization::FMobilityCustomization(TSharedPtr<IPropertyHandle> InMobilityHandle,uint8 InRestrictedMobilityBits,bool InForLight)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028153)

<a id="sym-1029749"></a>

## FMobilityCustomization::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 34 · prototype

```
UE_API void FMobilityCustomization::GenerateHeaderRowContent(FDetailWidgetRow & WidgetRow)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028155)

<a id="sym-1029750"></a>

## FMobilityCustomization::GetName

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 35 · prototype

```
UE_API FName FMobilityCustomization::GetName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028154)

<a id="sym-1029751"></a>

## FMobilityCustomization::GetPropertyHandle

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 36 · function

```
TSharedPtr<IPropertyHandle> FMobilityCustomization::GetPropertyHandle() const
```

AST · строки 36–36

```
36 Возвращает MobilityHandle
```

<a id="sym-1029752"></a>

## FMobilityCustomization::GetActiveMobility

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 40 · prototype

```
UE_API EComponentMobility::Type FMobilityCustomization::GetActiveMobility() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028156)

<a id="sym-1029753"></a>

## FMobilityCustomization::GetMobilityTextColor

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 41 · prototype

```
UE_API FSlateColor FMobilityCustomization::GetMobilityTextColor(EComponentMobility::Type InMobility) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028157)

<a id="sym-1029754"></a>

## FMobilityCustomization::OnMobilityChanged

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 42 · prototype

```
UE_API void FMobilityCustomization::OnMobilityChanged(EComponentMobility::Type InMobility)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028158)

<a id="sym-1029755"></a>

## FMobilityCustomization::GetMobilityToolTip

Source/Editor/DetailCustomizations/Public/Customizations/MobilityCustomization.h, строка 43 · prototype

```
UE_API FText FMobilityCustomization::GetMobilityToolTip() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028159)

<a id="sym-1029756"></a>

## FSlateBrushStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 20 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FSlateBrushStructCustomization::MakeInstance(bool bIncludePreview)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029087)

<a id="sym-1029757"></a>

## FSlateBrushStructCustomization::FSlateBrushStructCustomization

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 22 · prototype

```
UE_API FSlateBrushStructCustomization::FSlateBrushStructCustomization(bool bIncludePreview)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029088)

<a id="sym-1029758"></a>

## FSlateBrushStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 25 · prototype

```
UE_API void FSlateBrushStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029089)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029759"></a>

## FSlateBrushStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 27 · prototype

```
UE_API void FSlateBrushStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029090)

<a id="sym-1029760"></a>

## FSlateBrushStructCustomization::GetOutlineSettingsPropertyVisibility

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 33 · prototype

```
UE_API EVisibility FSlateBrushStructCustomization::GetOutlineSettingsPropertyVisibility() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029091)

Комментарий исходника

```
Get the Slate Brush outline settings property row visibility
```

<a id="sym-1029761"></a>

## FSlateBrushStructCustomization::GetTilingPropertyVisibility

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 38 · prototype

```
UE_API EVisibility FSlateBrushStructCustomization::GetTilingPropertyVisibility() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029092)

Комментарий исходника

```
Get the Slate Brush tiling property row visibility
```

<a id="sym-1029762"></a>

## FSlateBrushStructCustomization::GetMarginPropertyVisibility

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 43 · prototype

```
UE_API EVisibility FSlateBrushStructCustomization::GetMarginPropertyVisibility() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029093)

Комментарий исходника

```
Get the Slate Brush margin property row visibility
```

<a id="sym-1029763"></a>

## FSlateBrushStructCustomization::IsImageSizeResetToDefaultVisible

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 46 · prototype

```
UE_API bool FSlateBrushStructCustomization::IsImageSizeResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029094)

Комментарий исходника

```
Callback for determining image size reset button visibility
```

<a id="sym-1029764"></a>

## FSlateBrushStructCustomization::OnImageSizeResetToDefault

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 49 · prototype

```
UE_API void FSlateBrushStructCustomization::OnImageSizeResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029095)

Комментарий исходника

```
Callback for clicking the image size reset button
```

<a id="sym-1029765"></a>

## FSlateBrushStructCustomization::GetDefaultImageSize

Source/Editor/DetailCustomizations/Public/Customizations/SlateBrushCustomization.h, строка 52 · prototype

```
UE_API FVector2f FSlateBrushStructCustomization::GetDefaultImageSize() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029096)

Комментарий исходника

```
Gets the current default image size based on the current texture resource
```

<a id="sym-1029766"></a>

## FSlateFontInfoStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 35 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FSlateFontInfoStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029109)

<a id="sym-1029767"></a>

## FSlateFontInfoStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 38 · prototype

```
UE_API void FSlateFontInfoStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029110)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029768"></a>

## FSlateFontInfoStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 39 · prototype

```
UE_API void FSlateFontInfoStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029111)

<a id="sym-1029769"></a>

## FSlateFontInfoStructCustomization::AddFontSizeProperty

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 42 · prototype

```
UE_API void FSlateFontInfoStructCustomization::AddFontSizeProperty(IDetailChildrenBuilder & InStructBuilder)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029113)

<a id="sym-1029770"></a>

## FSlateFontInfoStructCustomization::IsFontSizeEnabled

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 43 · prototype

```
UE_API bool FSlateFontInfoStructCustomization::IsFontSizeEnabled() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029115)

<a id="sym-1029771"></a>

## FSlateFontInfoStructCustomization::OnFontSizeGetValue

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 46 · prototype

```
UE_API TOptional<float> FSlateFontInfoStructCustomization::OnFontSizeGetValue() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029119)

Комментарий исходника

```
@return The value or unset if properties with multiple values are viewed
```

<a id="sym-1029772"></a>

## FSlateFontInfoStructCustomization::OnFontSizeValueChanged

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 47 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontSizeValueChanged(float NewDisplayValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029120)

<a id="sym-1029773"></a>

## FSlateFontInfoStructCustomization::OnFontSizeValueCommitted

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 48 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontSizeValueCommitted(float NewDisplayValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029121)

<a id="sym-1029774"></a>

## FSlateFontInfoStructCustomization::OnFontSizeBeginSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 53 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontSizeBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029122)

Комментарий исходника

```
Called when the slider begins to move.  We create a transaction here to undo the property
```

<a id="sym-1029775"></a>

## FSlateFontInfoStructCustomization::OnFontSizeEndSliderMovement

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 58 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontSizeEndSliderMovement(float NewDisplayValue)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029123)

Комментарий исходника

```
Called when the slider stops moving.  We end the previously created transaction
```

<a id="sym-1029776"></a>

## FSlateFontInfoStructCustomization::GetFontSizeTooltipText

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 61 · prototype

```
UE_API FText FSlateFontInfoStructCustomization::GetFontSizeTooltipText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029116)

Комментарий исходника

```
@return a dynamic text explaining what the size does and showing the current Font DPI setting
```

<a id="sym-1029777"></a>

## FSlateFontInfoStructCustomization::ConvertFontSizeFromNativeToDisplay

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 63 · prototype

```
UE_API float FSlateFontInfoStructCustomization::ConvertFontSizeFromNativeToDisplay(float FontSize)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029117)

<a id="sym-1029778"></a>

## FSlateFontInfoStructCustomization::ConvertFontSizeFromDisplayToNative

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 64 · prototype

```
UE_API float FSlateFontInfoStructCustomization::ConvertFontSizeFromDisplayToNative(float FontSize)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029118)

<a id="sym-1029779"></a>

## FSlateFontInfoStructCustomization::OnFilterFontAsset

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 67 · prototype

```
UE_API bool FSlateFontInfoStructCustomization::OnFilterFontAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029124)

Комментарий исходника

```
Called to filter out invalid font assets
```

<a id="sym-1029780"></a>

## FSlateFontInfoStructCustomization::OnFontChanged

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 70 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029125)

Комментарий исходника

```
Called when the font object used by this FSlateFontInfo has been changed
```

<a id="sym-1029781"></a>

## FSlateFontInfoStructCustomization::IsFontEntryComboEnabled

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 73 · prototype

```
UE_API bool FSlateFontInfoStructCustomization::IsFontEntryComboEnabled() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029126)

Комментарий исходника

```
Called to see whether the font entry combo should be enabled
```

<a id="sym-1029782"></a>

## FSlateFontInfoStructCustomization::OnFontEntryComboOpening

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 76 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontEntryComboOpening()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029127)

Комментарий исходника

```
Called before the font entry combo is opened - used to update the list of available font entries
```

<a id="sym-1029783"></a>

## FSlateFontInfoStructCustomization::OnFontEntrySelectionChanged

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 79 · prototype

```
UE_API void FSlateFontInfoStructCustomization::OnFontEntrySelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029129)

Комментарий исходника

```
Called when the selection of the font entry combo is changed
```

<a id="sym-1029784"></a>

## FSlateFontInfoStructCustomization::MakeFontEntryWidget

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 82 · prototype

```
UE_API TSharedRef<SWidget> FSlateFontInfoStructCustomization::MakeFontEntryWidget(TSharedPtr<FName> InFontEntry)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029130)

Комментарий исходника

```
Make the widget for an entry in the font entry combo
```

<a id="sym-1029785"></a>

## FSlateFontInfoStructCustomization::GetFontEntryComboText

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 85 · prototype

```
UE_API FText FSlateFontInfoStructCustomization::GetFontEntryComboText() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029131)

Комментарий исходника

```
Get the text to use for the font entry combo button
```

<a id="sym-1029786"></a>

## FSlateFontInfoStructCustomization::GetActiveFontEntry

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 88 · prototype

```
UE_API FName FSlateFontInfoStructCustomization::GetActiveFontEntry() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029132)

Комментарий исходника

```
Get the name of the currently active font entry (may not be the selected entry if the entry is set to use "None")
```

<a id="sym-1029787"></a>

## FSlateFontInfoStructCustomization::GetFontInfoBeingEdited

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 91 · prototype

```
UE_API TArray<FSlateFontInfo * > FSlateFontInfoStructCustomization::GetFontInfoBeingEdited()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029133)

Комментарий исходника

```
Get the array of FSlateFontInfo instances this customization is currently editing
```

<a id="sym-1029788"></a>

## FSlateFontInfoStructCustomization::GetFontInfoBeingEdited

Source/Editor/DetailCustomizations/Public/Customizations/SlateFontInfoCustomization.h, строка 92 · prototype

```
UE_API TArray<const FSlateFontInfo * > FSlateFontInfoStructCustomization::GetFontInfoBeingEdited() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029134)

<a id="sym-1029789"></a>

## FVectorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/Customizations/VectorStructCustomization.h, строка 23 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FVectorStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029532)

Комментарий исходника

```
@return A new instance of this class
```

<a id="sym-1029790"></a>

## FVectorStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/Customizations/VectorStructCustomization.h, строка 28 · prototype

```
UE_API void FVectorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029533)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1029791"></a>

## FVectorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Public/Customizations/VectorStructCustomization.h, строка 31 · prototype

```
UE_API void FVectorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029534)

Комментарий исходника

```
FMathStructCustomization interface
```

<a id="sym-1029792"></a>

## FDetailCustomizationsModule::StartupModule

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 17 · prototype

```
void FDetailCustomizationsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027184)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1029793"></a>

## FDetailCustomizationsModule::ShutdownModule

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 22 · prototype

```
void FDetailCustomizationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027185)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1029794"></a>

## FDetailCustomizationsModule::SupportsDynamicReloading

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 29 · function

```
bool FDetailCustomizationsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-1029795"></a>

## FDetailCustomizationsModule::RegisterDevelopmentStatusWarningSuppression

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 37 · prototype

```
void FDetailCustomizationsModule::RegisterDevelopmentStatusWarningSuppression(FName ClassName)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027186)

Комментарий исходника

```
Suppresses the DevelopmentStatus warnings for the given class or any derived versions of this class
```

<a id="sym-1029796"></a>

## FDetailCustomizationsModule::UnregisterDevelopmentStatusWarningSuppression

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 41 · prototype

```
void FDetailCustomizationsModule::UnregisterDevelopmentStatusWarningSuppression(FName ClassName)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027187)

Комментарий исходника

```
Removes suppression of DevelopmentStatus warnings for the given class or any derived versions of this class
```

<a id="sym-1029797"></a>

## FDetailCustomizationsModule::IsDevelopmentStatusWarningSuppressed

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 43 · prototype

```
bool FDetailCustomizationsModule::IsDevelopmentStatusWarningSuppressed(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027188)

<a id="sym-1029798"></a>

## FDetailCustomizationsModule::RegisterPropertyTypeCustomizations

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 46 · prototype

```
void FDetailCustomizationsModule::RegisterPropertyTypeCustomizations()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027189)

<a id="sym-1029799"></a>

## FDetailCustomizationsModule::RegisterObjectCustomizations

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 47 · prototype

```
void FDetailCustomizationsModule::RegisterObjectCustomizations()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027190)

<a id="sym-1029800"></a>

## FDetailCustomizationsModule::RegisterSectionMappings

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 48 · prototype

```
void FDetailCustomizationsModule::RegisterSectionMappings()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027191)

<a id="sym-1029801"></a>

## FDetailCustomizationsModule::RegisterCustomClassLayout

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 56 · prototype

```
void FDetailCustomizationsModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027192)

Комментарий исходника

```
Registers a custom class

@param ClassName				The class name to register for property customization
@param DetailLayoutDelegate	The delegate to call to get the custom detail layout instance
```

<a id="sym-1029802"></a>

## FDetailCustomizationsModule::RegisterCustomPropertyTypeLayout

Source/Editor/DetailCustomizations/Public/DetailCustomizations.h, строка 64 · prototype

```
void FDetailCustomizationsModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027193)

Комментарий исходника

```
Registers a custom struct

@param StructName				The name of the struct to register for property customization
@param StructLayoutDelegate	The delegate to call to get the custom detail layout instance
```

<a id="sym-1029803"></a>

## FDetailsViewCategoryHiderCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/DetailsViewCategoryHiderCustomization.h, строка 8 · prototype

```
TSharedRef<IDetailCustomization> FDetailsViewCategoryHiderCustomization::MakeInstance(TArray<FName> && InCategoriesToHide)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027194)

<a id="sym-1029804"></a>

## FDetailsViewCategoryHiderCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/DetailsViewCategoryHiderCustomization.h, строка 9 · prototype

```
TSharedRef<IDetailCustomization> FDetailsViewCategoryHiderCustomization::MakeInstance(const TArrayView<FName> & InCategoriesToHide)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027195)

<a id="sym-1029805"></a>

## FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization

Source/Editor/DetailCustomizations/Public/DetailsViewCategoryHiderCustomization.h, строка 12 · prototype

```
FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization(TArray<FName> && InCategoriesToHide)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027196)

<a id="sym-1029806"></a>

## FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization

Source/Editor/DetailCustomizations/Public/DetailsViewCategoryHiderCustomization.h, строка 13 · prototype

```
FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization(const TArrayView<FName> & InCategoriesToHide)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027197)

<a id="sym-1029807"></a>

## FDetailsViewCategoryHiderCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Public/DetailsViewCategoryHiderCustomization.h, строка 15 · prototype

```
void FDetailsViewCategoryHiderCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027198)

<a id="sym-1029808"></a>

## FDetailsViewWarningOrErrorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/DetailsViewWarningOrErrorCustomization.h, строка 10 · prototype

```
TSharedRef<IDetailCustomization> FDetailsViewWarningOrErrorCustomization::MakeInstance(const FName & InCategoryForInsertion,const FName & InRowTag,const FText & InWarningOrErrorLabel,const EMessageStyle InMessageStyle=EMessageStyle::Warning,ECategoryPriority::Type InCategoryPriority=ECategoryPriority::Uncommon)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027199)

<a id="sym-1029809"></a>

## FDetailsViewWarningOrErrorCustomization::FDetailsViewWarningOrErrorCustomization

Source/Editor/DetailCustomizations/Public/DetailsViewWarningOrErrorCustomization.h, строка 18 · prototype

```
FDetailsViewWarningOrErrorCustomization::FDetailsViewWarningOrErrorCustomization(const FName & InCategoryForInsertion,const FName & InRowTag,const FText & InWarningOrErrorLabel,const EMessageStyle InMessageStyle,const ECategoryPriority::Type InCategoryPriority)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027200)

<a id="sym-1029810"></a>

## FDetailsViewWarningOrErrorCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Public/DetailsViewWarningOrErrorCustomization.h, строка 25 · prototype

```
void FDetailsViewWarningOrErrorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027201)

<a id="sym-1029811"></a>

## WriteGuidToProperty

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 32 · prototype

```
void WriteGuidToProperty(TSharedPtr<IPropertyHandle> GuidPropertyHandle,const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027594)

Комментарий исходника

```
Writes the supplied GUID to the supplied property handle as one undoable transaction
```

<a id="sym-1029812"></a>

## FGuidStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 47 · function

```
TSharedRef<IPropertyTypeCustomization> FGuidStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGuidStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает MakeShareable(new FGuidStructCustomization)
```

<a id="sym-1029813"></a>

## FGuidStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 56 · prototype

```
void FGuidStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027584)

<a id="sym-1029814"></a>

## FGuidStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 57 · prototype

```
void FGuidStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027587)

<a id="sym-1029815"></a>

## FGuidStructCustomization::SetGuidValue

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 66 · prototype

```
void FGuidStructCustomization::SetGuidValue(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027588)

Комментарий исходника

```
Sets the property's value.

@param Guid The value to set.
```

<a id="sym-1029816"></a>

## FGuidStructCustomization::HandleGuidActionClicked

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 71 · prototype

```
void FGuidStructCustomization::HandleGuidActionClicked(EPropertyEditorGuidActions::Type Action)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027589)

Комментарий исходника

```
Callback for clicking an item in the quick-set menu.
```

<a id="sym-1029817"></a>

## FGuidStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 74 · prototype

```
FSlateColor FGuidStructCustomization::HandleTextBoxForegroundColor() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027590)

Комментарий исходника

```
Handles getting the text color of the editable text box.
```

<a id="sym-1029818"></a>

## FGuidStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 77 · prototype

```
FText FGuidStructCustomization::HandleTextBoxText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027591)

Комментарий исходника

```
Handles getting the text to be displayed in the editable text box.
```

<a id="sym-1029819"></a>

## FGuidStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 80 · prototype

```
void FGuidStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027592)

Комментарий исходника

```
Handles changing the value in the editable text box.
```

<a id="sym-1029820"></a>

## FGuidStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Public/GuidStructCustomization.h, строка 83 · prototype

```
void FGuidStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027593)

Комментарий исходника

```
Handles committing the text in the editable text box.
```

<a id="sym-1029821"></a>

## FKeyStructCustomization::FKeyStructCustomization

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 27 · prototype

```
UE_API FKeyStructCustomization::FKeyStructCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027796)

<a id="sym-1029822"></a>

## FKeyStructCustomization::UE_NONCOPYABLE

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 29 · prototype

```
FKeyStructCustomization::UE_NONCOPYABLE(FKeyStructCustomization)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1029823"></a>

## FKeyStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 34 · function

```
void FKeyStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1029824"></a>

## FKeyStructCustomization::ShouldInlineKey

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 35 · function

```
bool FKeyStructCustomization::ShouldInlineKey() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1029825"></a>

## FKeyStructCustomization::CustomizeHeaderOnlyWithButton

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 39 · prototype

```
UE_API void FKeyStructCustomization::CustomizeHeaderOnlyWithButton(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils,TSharedRef<SWidget> Button)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027801)

Комментарий исходника

```
Helper variant that generates the key struct in the header and appends a single button at the end
TODO: Is there a better way?
```

<a id="sym-1029826"></a>

## FKeyStructCustomization::SetDisplayIcon

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 44 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FKeyStructCustomization::SetDisplayIcon(bool bShouldDisplayIcon)
```

Выполняет присваивание bDisplayIcon из bShouldDisplayIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bDisplayIcon значение bShouldDisplayIcon
```

<a id="sym-1029827"></a>

## FKeyStructCustomization::GetDisplayIcon

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 51 · function

```
bool FKeyStructCustomization::GetDisplayIcon() const
```

AST · строки 51–54

```
53 Возвращает bDisplayIcon
```

<a id="sym-1029828"></a>

## FKeyStructCustomization::SetEnableKeySelector

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 58 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void FKeyStructCustomization::SetEnableKeySelector(bool bKeySelectorEnabled)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027797)

Комментарий исходника

```
Sets a bool for whether the key selector should be enabled or not
```

<a id="sym-1029829"></a>

## FKeyStructCustomization::GetEnableKeySelector

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 62 · function

```
bool FKeyStructCustomization::GetEnableKeySelector() const
```

AST · строки 62–65

```
64 Возвращает bEnableKeySelector
```

<a id="sym-1029830"></a>

## FKeyStructCustomization::SetDefaultKeyName

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 68 · function

```
void FKeyStructCustomization::SetDefaultKeyName(FString KeyName)
```

Выполняет присваивание DefaultKeyName из KeyName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в DefaultKeyName значение KeyName
```

<a id="sym-1029831"></a>

## FKeyStructCustomization::GetDefaultKeyName

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 74 · function

```
FString FKeyStructCustomization::GetDefaultKeyName() const
```

AST · строки 74–77

```
76 Возвращает DefaultKeyName
```

<a id="sym-1029832"></a>

## FKeyStructCustomization::SetDisabledKeySelectorToolTip

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 80 · function

```
void FKeyStructCustomization::SetDisabledKeySelectorToolTip(const FText & InToolTip)
```

Выполняет присваивание DisabledKeySelectorToolTip из InToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в DisabledKeySelectorToolTip значение InToolTip
```

<a id="sym-1029833"></a>

## FKeyStructCustomization::GetDisabledKeySelectorToolTip

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 86 · function

```
FText FKeyStructCustomization::GetDisabledKeySelectorToolTip() const
```

AST · строки 86–89

```
88 Возвращает DisabledKeySelectorToolTip
```

<a id="sym-1029834"></a>

## FKeyStructCustomization::SetKey

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 91 · prototype

```
UE_API void FKeyStructCustomization::SetKey(const FString & KeyName)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027798)

<a id="sym-1029835"></a>

## FKeyStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 100 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FKeyStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027799)

Комментарий исходника

```
Creates a new instance.

@return A new struct customization for Keys.
```

<a id="sym-1029836"></a>

## FKeyStructCustomization::GetCurrentKey

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 117 · prototype

```
UE_API TOptional<FKey> FKeyStructCustomization::GetCurrentKey() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027803)

Комментарий исходника

```
Gets the current Key being edited.
```

<a id="sym-1029837"></a>

## FKeyStructCustomization::OnKeyChanged

Source/Editor/DetailCustomizations/Public/KeyStructCustomization.h, строка 120 · prototype

```
UE_API void FKeyStructCustomization::OnKeyChanged(TSharedPtr<FKey> SelectedKey)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027804)

Комментарий исходника

```
Updates the property when a new key is selected.
```

<a id="sym-1029838"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnPlatformOverrideAction,FName)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnPlatformOverrideAction,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1029839"></a>

## FPerPlatformPropertyCustomNodeBuilder::FPerPlatformPropertyCustomNodeBuilder

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 60 · function

```
FPerPlatformPropertyCustomNodeBuilder::FPerPlatformPropertyCustomNodeBuilder(const FPerPlatformPropertyCustomNodeBuilderArgs & InArgs)
```

AST · строки 60–62

```
61 Инициализирует — : Args(InArgs)
62 Пустое тело функции.
```

<a id="sym-1029840"></a>

## FPerPlatformPropertyCustomNodeBuilder::Tick

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 64 · function

```
void FPerPlatformPropertyCustomNodeBuilder::Tick(float DeltaTime)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1029841"></a>

## FPerPlatformPropertyCustomNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 65 · function

```
bool FPerPlatformPropertyCustomNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1029842"></a>

## FPerPlatformPropertyCustomNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 67 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028397)

<a id="sym-1029843"></a>

## FPerPlatformPropertyCustomNodeBuilder::SetOnToggleExpansion

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 68 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::SetOnToggleExpansion(FOnToggleNodeExpansion InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028398)

<a id="sym-1029844"></a>

## FPerPlatformPropertyCustomNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 69 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & HeaderRow)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028399)

<a id="sym-1029845"></a>

## FPerPlatformPropertyCustomNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 70 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028400)

<a id="sym-1029846"></a>

## FPerPlatformPropertyCustomNodeBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 71 · function

```
bool FPerPlatformPropertyCustomNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1029847"></a>

## FPerPlatformPropertyCustomNodeBuilder::GetName

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 72 · prototype

```
UE_API FName FPerPlatformPropertyCustomNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028401)

<a id="sym-1029848"></a>

## FPerPlatformPropertyCustomNodeBuilder::OnAddPlatformOverride

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 74 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::OnAddPlatformOverride(FName PlatformName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028402)

<a id="sym-1029849"></a>

## FPerPlatformPropertyCustomNodeBuilder::OnRemovePlatformOverride

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 75 · prototype

```
UE_API bool FPerPlatformPropertyCustomNodeBuilder::OnRemovePlatformOverride(FName PlatformName)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028403)

<a id="sym-1029850"></a>

## FPerPlatformPropertyCustomNodeBuilder::AddPlatformToMenu

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 76 · prototype

```
UE_API void FPerPlatformPropertyCustomNodeBuilder::AddPlatformToMenu(const FName PlatformName,const FTextFormat Format,FMenuBuilder & AddPlatformMenuBuilder)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028404)

<a id="sym-1029851"></a>

## FPerPlatformPropertyCustomization::FPerPlatformPropertyCustomization

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 90 · function

```
FPerPlatformPropertyCustomization::FPerPlatformPropertyCustomization()
```

AST · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-1029852"></a>

## FPerPlatformPropertyCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 94 · function

```
void FPerPlatformPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1029853"></a>

## FPerPlatformPropertyCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 95 · prototype

```
void FPerPlatformPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028388)

<a id="sym-1029854"></a>

## FPerPlatformPropertyCustomization::MakeInstance

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 102 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformPropertyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1029.md#sym-1028396)

Комментарий исходника

```
Creates a new instance.

@return A new customization for FPerPlatform structs.
```

<a id="sym-1029855"></a>

## FPerPlatformPropertyCustomization::GetWidget

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 105 · prototype

```
TSharedRef<SWidget> FPerPlatformPropertyCustomization::GetWidget(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028392)

<a id="sym-1029856"></a>

## FPerPlatformPropertyCustomization::GetPlatformOverrideNames

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 106 · prototype

```
TArray<FName> FPerPlatformPropertyCustomization::GetPlatformOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-1029.md#sym-1028395)

<a id="sym-1029857"></a>

## FPerPlatformPropertyCustomization::AddPlatformOverride

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 107 · prototype

```
bool FPerPlatformPropertyCustomization::AddPlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028393)

<a id="sym-1029858"></a>

## FPerPlatformPropertyCustomization::RemovePlatformOverride

Source/Editor/DetailCustomizations/Public/PerPlatformPropertyCustomization.h, строка 108 · prototype

```
bool FPerPlatformPropertyCustomization::RemovePlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1029.md#sym-1028394)

<a id="sym-1029859"></a>

## ISplineMetadataDetails::GetName

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 15 · prototype

```
FName ISplineMetadataDetails::GetName() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029860"></a>

## ISplineMetadataDetails::GetDisplayName

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 16 · prototype

```
FText ISplineMetadataDetails::GetDisplayName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029861"></a>

## ISplineMetadataDetails::Update

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 17 · prototype

```
void ISplineMetadataDetails::Update(USplineComponent * InSplineComponent,const TSet<int32> & InSelectedKeys)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029862"></a>

## ISplineMetadataDetails::GenerateChildContent

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 18 · prototype

```
void ISplineMetadataDetails::GenerateChildContent(IDetailGroup & InGroup)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1029863"></a>

## USplineMetadataDetailsFactoryBase::Create

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 27 · prototype

```
TSharedPtr<ISplineMetadataDetails> USplineMetadataDetailsFactoryBase::Create()
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1029864"></a>

## USplineMetadataDetailsFactoryBase::GetMetadataClass

Source/Editor/DetailCustomizations/Public/SplineMetadataDetailsFactory.h, строка 28 · prototype

```
UClass * USplineMetadataDetailsFactoryBase::GetMetadataClass() const
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1029865"></a>

## SDeviceProfileDetailsPanel::Construct

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceProfileDetailsPanel::Construct(const FArguments & InArgs)
```

AST · строки 38–82

```
41 Записывает в DetailsViewBox значение SNew( SVerticalBox )
42 Вызывает RefreshUI()
44 Операция — ChildSlot [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Docking.Tab.ContentAreaBrush" ) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 2.0f ) ) .VAlign( VAlign_Bottom ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 4.0f, 0.0f ) [ SNew( SImage ) .Image( FAppStyle::GetBrush( "LevelEditor.Tabs.Details" ) ) ] + SHorizontalBox::Slot() .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("CVarsLabel", "Console Variables") ) .TextStyle( FAppStyle::Get(), "Docking.TabFont" ) ] ] + SVerticalBox::Slot() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ DetailsViewBox.ToSharedRef() ] ] ] ]
```

<a id="sym-1029866"></a>

## SDeviceProfileDetailsPanel::UpdateUIForProfile

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.cpp, строка 86 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceProfileDetailsPanel::UpdateUIForProfile(const TWeakObjectPtr<UDeviceProfile> InProfile)
```

AST · строки 86–90

```
88 Записывает в ViewingProfile значение InProfile
89 Вызывает RefreshUI()
```

<a id="sym-1029867"></a>

## SDeviceProfileDetailsPanel::RefreshUI

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.cpp, строка 93 · function

```
void SDeviceProfileDetailsPanel::RefreshUI()
```

AST · строки 93–200

```
95 Вызывает DetailsViewBox->ClearChildren()
98 Объявляет — FDetailsViewArgs DetailsViewArgs;
100 Записывает в DetailsViewArgs.bAllowSearch значение true
101 Записывает в DetailsViewArgs.bHideSelectionTip значение true
102 Записывает в DetailsViewArgs.bLockable значение false
103 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
104 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
105 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
106 Записывает в DetailsViewArgs.bShowOptions значение false
109 Записывает в SettingsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
111 Если ( ViewingProfile.IsValid() )
113   Объявляет — const FSlateBrush* DeviceProfileTypeIcon = FAppStyle::GetDefaultBrush();
114   Объявляет — TArray<ITargetPlatform*> TargetPlatforms = GetTargetPlatformManager()->GetTargetPlatforms();
115   Если (TargetPlatforms.Num())
117     Записывает в DeviceProfileTypeIcon значение FAppStyle::GetBrush(TargetPlatforms[0]->GetPlatformInfo().GetIconStyleName(EPlatformIconSize::Normal))
120   Вызывает SettingsView->SetObject(&*ViewingProfile)
122   Операция — DetailsViewBox->AddSlot() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .HAlign( HAlign_Left ) .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .Image(DeviceProfileTypeIcon) ] +SHorizontalBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( FText::Format( LOCTEXT( "SelectedDeviceProfileFmt", "{0} selected" ), FText::FromString(ViewingProfile->GetName()) ) ) ] ] ] /** * CVars part of the details panel */ + SVerticalBox::Slot() .Padding(4.0f) .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Docking.Tab.ContentAreaBrush" ) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding( FMargin( 4.0f ) ) [ SettingsView.ToSharedRef() ] ] ] ] ] ]
179 Иначе
182   Операция — DetailsViewBox->AddSlot() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign( VAlign_Top ) .HAlign( HAlign_Center ) .Padding( 4.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("SelectAProfile", "Select a device profile above...") ) ] ] ]
```

<a id="sym-1029868"></a>

## SDeviceProfileDetailsPanel::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.h, строка 26 · function

```
SDeviceProfileDetailsPanel::SLATE_BEGIN_ARGS(SDeviceProfileDetailsPanel)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1029869"></a>

## SDeviceProfileDetailsPanel::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.h, строка 27 · prototype

```
SDeviceProfileDetailsPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029870"></a>

## SDeviceProfileDetailsPanel::UpdateUIForProfile

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.h, строка 41 · prototype

```
void SDeviceProfileDetailsPanel::UpdateUIForProfile(const TWeakObjectPtr<UDeviceProfile> InProfile)
```

Комментарий исходника

```
Update the UI of the details panel with the provided device profile

@param In Profile The profile which the details panel should reflect
```

<a id="sym-1029871"></a>

## SDeviceProfileDetailsPanel::RefreshUI

Source/Editor/DeviceProfileEditor/Private/DetailsPanel/SDeviceProfileDetailsPanel.h, строка 46 · prototype

```
void SDeviceProfileDetailsPanel::RefreshUI()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029867)

Комментарий исходника

```
Refresh the UI of the details panel.
```

<a id="sym-1029872"></a>

## FConsoleVariableCellPresenter::FConsoleVariableCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 53 · function

```
FConsoleVariableCellPresenter::FConsoleVariableCellPresenter(TWeakObjectPtr<UDeviceProfile> InOwnerProfile,const FOnEditDeviceProfileCVarsRequestDelegate & OnCVarsEditRequest)
```

AST · строки 53–57

```
54 Инициализирует — : OwnerProfile(InOwnerProfile) , OnEditCVarsRequest(OnCVarsEditRequest)
56 Пустое тело функции.
```

<a id="sym-1029873"></a>

## FConsoleVariableCellPresenter::~FConsoleVariableCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 59 · function

```
FConsoleVariableCellPresenter::~FConsoleVariableCellPresenter()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1029874"></a>

## FConsoleVariableCellPresenter::HandleEditCVarsButtonPressed

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 66 · function

```
FReply FConsoleVariableCellPresenter::HandleEditCVarsButtonPressed()
```

AST · строки 66–70

```
68 Вызывает OnEditCVarsRequest.ExecuteIfBound(OwnerProfile)
69 Возвращает FReply::Handled()
```

<a id="sym-1029875"></a>

## FConsoleVariableCellPresenter::ConstructDisplayWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 75 · prototype

```
TSharedRef<class SWidget> FConsoleVariableCellPresenter::ConstructDisplayWidget()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029883)

Комментарий исходника

```
Begin IPropertyTableCellPresenter interface
```

<a id="sym-1029876"></a>

## FConsoleVariableCellPresenter::RequiresDropDown

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 77 · function

```
bool FConsoleVariableCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-1029877"></a>

## FConsoleVariableCellPresenter::ConstructEditModeCellWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 82 · function

```
TSharedRef<class SWidget> FConsoleVariableCellPresenter::ConstructEditModeCellWidget()
```

Возвращает результат ConstructDisplayWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ConstructDisplayWidget()
```

<a id="sym-1029878"></a>

## FConsoleVariableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 87 · function

```
TSharedRef<class SWidget> FConsoleVariableCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 87–90

```
89 Возвращает SNullWidget::NullWidget
```

<a id="sym-1029879"></a>

## FConsoleVariableCellPresenter::WidgetToFocusOnEdit

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 92 · function

```
TSharedRef<class SWidget> FConsoleVariableCellPresenter::WidgetToFocusOnEdit()
```

AST · строки 92–95

```
94 Возвращает SNullWidget::NullWidget
```

<a id="sym-1029880"></a>

## FConsoleVariableCellPresenter::HasReadOnlyEditMode

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 97 · function

```
bool FConsoleVariableCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–100

```
99 Возвращает true
```

<a id="sym-1029881"></a>

## FConsoleVariableCellPresenter::GetValueAsString

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 102 · function

```
FString FConsoleVariableCellPresenter::GetValueAsString()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("")
```

<a id="sym-1029882"></a>

## FConsoleVariableCellPresenter::GetValueAsText

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 107 · function

```
FText FConsoleVariableCellPresenter::GetValueAsText()
```

AST · строки 107–110

```
109 Возвращает FText::FromString(TEXT(""))
```

<a id="sym-1029883"></a>

## FConsoleVariableCellPresenter::ConstructDisplayWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 124 · function

```
TSharedRef<class SWidget> FConsoleVariableCellPresenter::ConstructDisplayWidget()
```

AST · строки 124–143

```
126 Возвращает SNew(SBorder) .Padding(0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Content() [ SNew(SButton) .OnClicked(this, &FConsoleVariableCellPresenter::HandleEditCVarsButtonPressed) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "DeviceDetails.EditButton") [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1029884"></a>

## FDeviceProfileConsoleVariableColumn::FDeviceProfileConsoleVariableColumn

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 146 · function

```
FDeviceProfileConsoleVariableColumn::FDeviceProfileConsoleVariableColumn()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1029885"></a>

## FDeviceProfileConsoleVariableColumn::Supports

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 151 · function

```
bool FDeviceProfileConsoleVariableColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 151–168

```
153 Если ( Column->GetDataSource()->IsValid() )
155   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
156   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
158     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
159     Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
160     Если (Property->GetName() == TEXT("CVars") && Property->IsA(FArrayProperty::StaticClass()))
162       Возвращает true
167 Возвращает false
```

<a id="sym-1029886"></a>

## FDeviceProfileConsoleVariableColumn::CreateColumnLabel

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 171 · function

```
TSharedPtr<SWidget> FDeviceProfileConsoleVariableColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 171–174

```
173 Возвращает NULL
```

<a id="sym-1029887"></a>

## FDeviceProfileConsoleVariableColumn::CreateCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.cpp, строка 177 · function

```
TSharedPtr<IPropertyTableCellPresenter> FDeviceProfileConsoleVariableColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 177–191

```
179 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
180 Если ( PropertyHandle.IsValid() )
182   Объявляет — TArray<UObject*> OuterObjects;
183   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
184   Если (OuterObjects.Num() == 1)
186     Возвращает MakeShareable(new FConsoleVariableCellPresenter(CastChecked<UDeviceProfile>(OuterObjects[0]),OnEditCVarsRequestDelegate))
190 Возвращает NULL
```

<a id="sym-1029888"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEditDeviceProfileCVarsRequestDelegate,const TWeakObjectPtr<UDeviceProfile> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEditDeviceProfileCVarsRequestDelegate,const TWeakObjectPtr<UDeviceProfile> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1029889"></a>

## FDeviceProfileConsoleVariableColumn::FDeviceProfileConsoleVariableColumn

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 29 · prototype

```
FDeviceProfileConsoleVariableColumn::FDeviceProfileConsoleVariableColumn()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029884)

<a id="sym-1029890"></a>

## FDeviceProfileConsoleVariableColumn::Supports

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 35 · prototype

```
bool FDeviceProfileConsoleVariableColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029885)

<a id="sym-1029891"></a>

## FDeviceProfileConsoleVariableColumn::CreateColumnLabel

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 36 · prototype

```
TSharedPtr<SWidget> FDeviceProfileConsoleVariableColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029886)

<a id="sym-1029892"></a>

## FDeviceProfileConsoleVariableColumn::CreateCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 37 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FDeviceProfileConsoleVariableColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029887)

<a id="sym-1029893"></a>

## FDeviceProfileConsoleVariableColumn::OnEditCVarsRequest

Source/Editor/DeviceProfileEditor/Private/DeviceProfileConsoleVariableColumn.h, строка 46 · function

```
FOnEditDeviceProfileCVarsRequestDelegate & FDeviceProfileConsoleVariableColumn::OnEditCVarsRequest()
```

Границы Ctags · строки 46–49

```
48 Возвращает OnEditCVarsRequestDelegate
```

<a id="sym-1029894"></a>

## IMPLEMENT_MODULE

Source/Editor/DeviceProfileEditor/Private/DeviceProfileEditorModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FDeviceProfileEditorModule,DeviceProfileEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1029895"></a>

## FDeviceProfileEditorModule::StartupModule

Source/Editor/DeviceProfileEditor/Private/DeviceProfileEditorModule.cpp, строка 25 · function

```
void FDeviceProfileEditorModule::StartupModule()
```

AST · строки 25–31

```
27 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DeviceProfileEditorName, FOnSpawnTab::CreateStatic(&FDeviceProfileEditorModule::SpawnDeviceProfileEditorTab)) .SetDisplayName( NSLOCTEXT("DeviceProfileEditor", "DeviceProfileEditorTitle", "Device Profiles") ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeviceDetails.Tabs.ProfileEditor")) .SetGroup( WorkspaceMenu::GetMenuStructure().GetDeveloperToolsPlatformsCategory() )
```

<a id="sym-1029896"></a>

## FDeviceProfileEditorModule::ShutdownModule

Source/Editor/DeviceProfileEditor/Private/DeviceProfileEditorModule.cpp, строка 34 · function

```
void FDeviceProfileEditorModule::ShutdownModule()
```

AST · строки 34–37

```
36 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DeviceProfileEditorName)
```

<a id="sym-1029897"></a>

## FDeviceProfileEditorModule::SpawnDeviceProfileEditorTab

Source/Editor/DeviceProfileEditor/Private/DeviceProfileEditorModule.cpp, строка 40 · function

```
TSharedRef<SDockTab> FDeviceProfileEditorModule::SpawnDeviceProfileEditorTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 40–50

```
42 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
45 Объявляет — const TSharedRef<SDeviceProfileEditor> DeviceProfileEditor = SNew(SDeviceProfileEditor);
47 Вызывает MajorTab->SetContent(DeviceProfileEditor)
49 Возвращает MajorTab
```

<a id="sym-1029898"></a>

## FTextureLODSettingsCellPresenter::FTextureLODSettingsCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 53 · function

```
FTextureLODSettingsCellPresenter::FTextureLODSettingsCellPresenter(TWeakObjectPtr<UDeviceProfile> InOwnerProfile,const FOnEditDeviceProfileTextureLODSettingsRequestDelegate & OnTextureLODSettingsEditRequest)
```

AST · строки 53–57

```
54 Инициализирует — : OwnerProfile(InOwnerProfile) , OnEditTextureLODSettingsRequest(OnTextureLODSettingsEditRequest)
56 Пустое тело функции.
```

<a id="sym-1029899"></a>

## FTextureLODSettingsCellPresenter::~FTextureLODSettingsCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 59 · function

```
FTextureLODSettingsCellPresenter::~FTextureLODSettingsCellPresenter()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1029900"></a>

## FTextureLODSettingsCellPresenter::HandleEditTextureLODSettingsButtonPressed

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 66 · function

```
FReply FTextureLODSettingsCellPresenter::HandleEditTextureLODSettingsButtonPressed()
```

AST · строки 66–70

```
68 Вызывает OnEditTextureLODSettingsRequest.ExecuteIfBound(OwnerProfile)
69 Возвращает FReply::Handled()
```

<a id="sym-1029901"></a>

## FTextureLODSettingsCellPresenter::ConstructDisplayWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 75 · prototype

```
TSharedRef<class SWidget> FTextureLODSettingsCellPresenter::ConstructDisplayWidget()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029909)

Комментарий исходника

```
Begin IPropertyTableCellPresenter interface
```

<a id="sym-1029902"></a>

## FTextureLODSettingsCellPresenter::RequiresDropDown

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 77 · function

```
bool FTextureLODSettingsCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-1029903"></a>

## FTextureLODSettingsCellPresenter::ConstructEditModeCellWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 82 · function

```
TSharedRef<class SWidget> FTextureLODSettingsCellPresenter::ConstructEditModeCellWidget()
```

Возвращает результат ConstructDisplayWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ConstructDisplayWidget()
```

<a id="sym-1029904"></a>

## FTextureLODSettingsCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 87 · function

```
TSharedRef<class SWidget> FTextureLODSettingsCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 87–90

```
89 Возвращает SNullWidget::NullWidget
```

<a id="sym-1029905"></a>

## FTextureLODSettingsCellPresenter::WidgetToFocusOnEdit

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 92 · function

```
TSharedRef<class SWidget> FTextureLODSettingsCellPresenter::WidgetToFocusOnEdit()
```

AST · строки 92–95

```
94 Возвращает SNullWidget::NullWidget
```

<a id="sym-1029906"></a>

## FTextureLODSettingsCellPresenter::HasReadOnlyEditMode

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 97 · function

```
bool FTextureLODSettingsCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–100

```
99 Возвращает true
```

<a id="sym-1029907"></a>

## FTextureLODSettingsCellPresenter::GetValueAsString

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 102 · function

```
FString FTextureLODSettingsCellPresenter::GetValueAsString()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("")
```

<a id="sym-1029908"></a>

## FTextureLODSettingsCellPresenter::GetValueAsText

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 107 · function

```
FText FTextureLODSettingsCellPresenter::GetValueAsText()
```

AST · строки 107–110

```
109 Возвращает FText::FromString(TEXT(""))
```

<a id="sym-1029909"></a>

## FTextureLODSettingsCellPresenter::ConstructDisplayWidget

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 124 · function

```
TSharedRef<class SWidget> FTextureLODSettingsCellPresenter::ConstructDisplayWidget()
```

AST · строки 124–143

```
126 Возвращает SNew(SBorder) .Padding(0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Content() [ SNew(SButton) .OnClicked(this, &FTextureLODSettingsCellPresenter::HandleEditTextureLODSettingsButtonPressed) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "DeviceDetails.EditButton") [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1029910"></a>

## FDeviceProfileTextureLODSettingsColumn::FDeviceProfileTextureLODSettingsColumn

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 146 · function

```
FDeviceProfileTextureLODSettingsColumn::FDeviceProfileTextureLODSettingsColumn()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1029911"></a>

## FDeviceProfileTextureLODSettingsColumn::Supports

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 151 · function

```
bool FDeviceProfileTextureLODSettingsColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 151–168

```
153 Если ( Column->GetDataSource()->IsValid() )
155   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
156   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
158     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
159     Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
160     Если (Property->GetName() == TEXT("TextureLODGroups") && Property->IsA(FArrayProperty::StaticClass()))
162       Возвращает true
167 Возвращает false
```

<a id="sym-1029912"></a>

## FDeviceProfileTextureLODSettingsColumn::CreateColumnLabel

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 171 · function

```
TSharedPtr<SWidget> FDeviceProfileTextureLODSettingsColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 171–174

```
173 Возвращает NULL
```

<a id="sym-1029913"></a>

## FDeviceProfileTextureLODSettingsColumn::CreateCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.cpp, строка 177 · function

```
TSharedPtr<IPropertyTableCellPresenter> FDeviceProfileTextureLODSettingsColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 177–191

```
179 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
180 Если (PropertyHandle.IsValid())
182   Объявляет — TArray<UObject*> OuterObjects;
183   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
184   Если (OuterObjects.Num() == 1)
186     Возвращает MakeShareable(new FTextureLODSettingsCellPresenter(CastChecked<UDeviceProfile>(OuterObjects[0]),OnEditTextureLODSettingsRequestDelegate))
190 Возвращает NULL
```

<a id="sym-1029914"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEditDeviceProfileTextureLODSettingsRequestDelegate,const TWeakObjectPtr<UDeviceProfile> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEditDeviceProfileTextureLODSettingsRequestDelegate,const TWeakObjectPtr<UDeviceProfile> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1029915"></a>

## FDeviceProfileTextureLODSettingsColumn::FDeviceProfileTextureLODSettingsColumn

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 29 · prototype

```
FDeviceProfileTextureLODSettingsColumn::FDeviceProfileTextureLODSettingsColumn()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029910)

<a id="sym-1029916"></a>

## FDeviceProfileTextureLODSettingsColumn::Supports

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 35 · prototype

```
bool FDeviceProfileTextureLODSettingsColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029911)

<a id="sym-1029917"></a>

## FDeviceProfileTextureLODSettingsColumn::CreateColumnLabel

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 36 · prototype

```
TSharedPtr<SWidget> FDeviceProfileTextureLODSettingsColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029912)

<a id="sym-1029918"></a>

## FDeviceProfileTextureLODSettingsColumn::CreateCellPresenter

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 37 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FDeviceProfileTextureLODSettingsColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029913)

<a id="sym-1029919"></a>

## FDeviceProfileTextureLODSettingsColumn::OnEditTextureLODSettingsRequest

Source/Editor/DeviceProfileEditor/Private/DeviceProfileTextureLODSettingsColumn.h, строка 46 · function

```
FOnEditDeviceProfileTextureLODSettingsRequestDelegate & FDeviceProfileTextureLODSettingsColumn::OnEditTextureLODSettingsRequest()
```

Границы Ctags · строки 46–49

```
48 Возвращает OnEditTextureLODSettingsRequestDelegate
```

<a id="sym-1029920"></a>

## SDeviceProfileCreateProfilePanel::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 41 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceProfileCreateProfilePanel::Construct(const FArguments & InArgs,TWeakObjectPtr<UDeviceProfileManager> InDeviceProfileManager)
```

AST · строки 41–224

```
43 Записывает в DeviceProfileManager значение InDeviceProfileManager
45 Записывает в SelectedDeviceProfileParent значение NULL
48 Объявляет — TArray<ITargetPlatform*> TargetPlatforms = GetTargetPlatformManager()->GetTargetPlatforms();
49 Цикл — for (int32 TargetPlatformIndex = 0; TargetPlatformIndex < TargetPlatforms.Num(); ++TargetPlatformIndex)
51   Объявляет — TSharedPtr<FString> DeviceProfileType = MakeShareable( new FString( TargetPlatforms[TargetPlatformIndex]->PlatformName() ) );
52   Вызывает DeviceProfileTypes.AddUnique(DeviceProfileType)
56 Операция — ChildSlot [ // Heading SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding( FMargin( 2.0f ) ) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 4.0f, 0.0f ) [ SNew( SImage ) .Image( FAppStyle::GetBrush( "LevelEditor.Tabs.Details" ) ) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Docking.TabFont" ) .Text( LOCTEXT("CreateAProfileLabel", "Create A Profile...") ) ] ] // Content +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ // Name entry SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding( FMargin( 4.0f ) ) .AutoHeight() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) .Text( LOCTEXT("EnterProfileNameLabel", "Profile Name:") ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew( DeviceProfileNameTextBox, SEditableTextBox ) .HintText( LOCTEXT("EnterProfileName", "Enter a new profile name...") ) .ToolTipText( LOCTEXT("EnterProfileName", "Enter a new profile name...") ) ] ] ] // Profile Type +SVerticalBox::Slot() .Padding( FMargin( 4.0f ) ) .AutoHeight() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) .Text( LOCTEXT("EnterProfileTypeLabel", "Profile Type:") ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(DeviceProfileTypesComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource( &DeviceProfileTypes ) .OnGenerateWidget( this, &SDeviceProfileCreateProfilePanel::HandleProfileTypeComboBoxGenarateWidget ) .OnSelectionChanged(this, &SDeviceProfileCreateProfilePanel::HandleProfileTypeChanged) .Content() [ SNew(STextBlock) .Text( this, &SDeviceProfileCreateProfilePanel::SetProfileTypeComboBoxContent ) ] ] ] ] // Parent +SVerticalBox::Slot() .Padding( FMargin( 4.0f ) ) .AutoHeight() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) .Text( LOCTEXT("EnterProfileParentLabel", "Select a parent:") ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ParentObjectComboBox, SComboBox<UDeviceProfile*>) .OptionsSource( &AvailableBaseObjects ) .OnGenerateWidget( this, &SDeviceProfileCreateProfilePanel::HandleBaseComboBoxGenerateWidget ) .IsEnabled( this, &SDeviceProfileCreateProfilePanel::IsBaseProfileComboBoxEnabled ) .OnSelectionChanged( this, &SDeviceProfileCreateProfilePanel::HandleBaseProfileSelectionChanged ) .Content() [ SNew(STextBlock) .Text( this, &SDeviceProfileCreateProfilePanel::SetBaseProfileComboBoxContent ) ] ] ] ] // Create profile button! +SVerticalBox::Slot() .HAlign(HAlign_Right) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew( SButton ) .OnClicked( this, &SDeviceProfileCreateProfilePanel::HandleCreateDeviceProfileButtonClicked ) .IsEnabled( this, &SDeviceProfileCreateProfilePanel::IsCreateProfileButtonEnabled ) .ToolTipText( LOCTEXT("CreateNewDeviceProfileTooltip", "Create this Device Profile...") ) .Content() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew( STextBlock ) .Text( LOCTEXT("CreateNewDeviceProfile", "Create Profile") ) ] ] ] ] ] ] ]
```

<a id="sym-1029921"></a>

## SDeviceProfileCreateProfilePanel::SetProfileTypeComboBoxContent

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 229 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SDeviceProfileCreateProfilePanel::SetProfileTypeComboBoxContent() const
```

AST · строки 229–232

```
231 Возвращает SelectedDeviceProfileType.IsValid() ? FText::FromString(*SelectedDeviceProfileType) : LOCTEXT("SelectType", "Choose a device profile type...")
```

<a id="sym-1029922"></a>

## SDeviceProfileCreateProfilePanel::HandleProfileTypeChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 235 · function

```
void SDeviceProfileCreateProfilePanel::HandleProfileTypeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 235–256

```
237 Вызывает AvailableBaseObjects.Empty()
238 Если ( NewSelection.IsValid() )
240   Цикл — for (decltype(DeviceProfileManager->Profiles)::TIterator DeviceProfileIt(DeviceProfileManager->Profiles); DeviceProfileIt; ++DeviceProfileIt)
242     Объявляет — UDeviceProfile* CurrentProfile = *DeviceProfileIt;
243     Если ( CurrentProfile->DeviceType == *NewSelection )
245       Вызывает AvailableBaseObjects.Add( CurrentProfile )
249 Вызывает ParentObjectComboBox->RefreshOptions()
251 Записывает в SelectedDeviceProfileType значение NewSelection
253 Записывает в SelectedDeviceProfileParent значение NULL
254 Вызывает ParentObjectComboBox->ClearSelection()
```

<a id="sym-1029923"></a>

## SDeviceProfileCreateProfilePanel::HandleProfileTypeComboBoxGenarateWidget

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 259 · function

```
TSharedRef<SWidget> SDeviceProfileCreateProfilePanel::HandleProfileTypeComboBoxGenarateWidget(TSharedPtr<FString> InItem)
```

AST · строки 259–267

```
261 Возвращает SNew(SBox) .Padding(DeviceProfileCreateProfileUIConstants::ListElementPadding) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ]
```

<a id="sym-1029924"></a>

## SDeviceProfileCreateProfilePanel::IsBaseProfileComboBoxEnabled

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 271 · function

```
bool SDeviceProfileCreateProfilePanel::IsBaseProfileComboBoxEnabled() const
```

AST · строки 271–274

```
273 Возвращает AvailableBaseObjects.Num() > 0
```

<a id="sym-1029925"></a>

## SDeviceProfileCreateProfilePanel::HandleBaseProfileSelectionChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 277 · function

```
void SDeviceProfileCreateProfilePanel::HandleBaseProfileSelectionChanged(UDeviceProfile * NewSelection,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание SelectedDeviceProfileParent из NewSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в SelectedDeviceProfileParent значение NewSelection
```

<a id="sym-1029926"></a>

## SDeviceProfileCreateProfilePanel::SetBaseProfileComboBoxContent

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 283 · function

```
FText SDeviceProfileCreateProfilePanel::SetBaseProfileComboBoxContent() const
```

AST · строки 283–286

```
285 Возвращает SelectedDeviceProfileParent.IsValid() ? FText::FromString(SelectedDeviceProfileParent->GetName()) : LOCTEXT("SelectParent", "Copy properties from...")
```

<a id="sym-1029927"></a>

## SDeviceProfileCreateProfilePanel::HandleBaseComboBoxGenerateWidget

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 289 · function

```
TSharedRef<SWidget> SDeviceProfileCreateProfilePanel::HandleBaseComboBoxGenerateWidget(UDeviceProfile * InItem)
```

AST · строки 289–297

```
291 Возвращает SNew(SBox) .Padding(DeviceProfileCreateProfileUIConstants::ListElementPadding) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetName())) ]
```

<a id="sym-1029928"></a>

## SDeviceProfileCreateProfilePanel::IsCreateProfileButtonEnabled

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 300 · function

```
bool SDeviceProfileCreateProfilePanel::IsCreateProfileButtonEnabled() const
```

AST · строки 300–303

```
302 Возвращает SelectedDeviceProfileType.IsValid() && !DeviceProfileNameTextBox->GetText().IsEmpty()
```

<a id="sym-1029929"></a>

## SDeviceProfileCreateProfilePanel::HandleCreateDeviceProfileButtonClicked

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 306 · function

```
FReply SDeviceProfileCreateProfilePanel::HandleCreateDeviceProfileButtonClicked()
```

AST · строки 306–314

```
308 Вызывает DeviceProfileManager->CreateProfile( *DeviceProfileNameTextBox->GetText().ToString(), *SelectedDeviceProfileType, SelectedDeviceProfileParent.IsValid() ? SelectedDeviceProfileParent->GetName() : TEXT("") )
311 Вызывает ResetComponentsState()
313 Возвращает FReply::Handled()
```

<a id="sym-1029930"></a>

## SDeviceProfileCreateProfilePanel::ResetComponentsState

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.cpp, строка 317 · function

```
void SDeviceProfileCreateProfilePanel::ResetComponentsState()
```

AST · строки 317–326

```
319 Записывает в SelectedDeviceProfileType значение NULL
320 Записывает в SelectedDeviceProfileParent значение NULL
322 Вызывает DeviceProfileNameTextBox->SetText( FText::FromString( TEXT( "" ) ) )
324 Вызывает DeviceProfileTypesComboBox->ClearSelection()
325 Вызывает ParentObjectComboBox->ClearSelection()
```

<a id="sym-1029931"></a>

## SDeviceProfileCreateProfilePanel::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 43 · function

```
SDeviceProfileCreateProfilePanel::SLATE_BEGIN_ARGS(SDeviceProfileCreateProfilePanel)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1029932"></a>

## SDeviceProfileCreateProfilePanel::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 44 · prototype

```
SDeviceProfileCreateProfilePanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029933"></a>

## SDeviceProfileCreateProfilePanel::IsCreateProfileButtonEnabled

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 57 · prototype

```
bool SDeviceProfileCreateProfilePanel::IsCreateProfileButtonEnabled() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029928)

Комментарий исходника

```
Is the create profile button enabled.

@return True if enabled, false otherwise
```

<a id="sym-1029934"></a>

## SDeviceProfileCreateProfilePanel::HandleCreateDeviceProfileButtonClicked

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 64 · prototype

```
FReply SDeviceProfileCreateProfilePanel::HandleCreateDeviceProfileButtonClicked()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029929)

Комментарий исходника

```
Handle create device profile button clicked.

@return whether the click was handled.
```

<a id="sym-1029935"></a>

## SDeviceProfileCreateProfilePanel::IsBaseProfileComboBoxEnabled

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 73 · prototype

```
bool SDeviceProfileCreateProfilePanel::IsBaseProfileComboBoxEnabled() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029924)

Комментарий исходника

```
Is the select a base profile selection available

@return true if enabled, false otherwise.
```

<a id="sym-1029936"></a>

## SDeviceProfileCreateProfilePanel::HandleBaseProfileSelectionChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 81 · prototype

```
void SDeviceProfileCreateProfilePanel::HandleBaseProfileSelectionChanged(UDeviceProfile * NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029925)

Комментарий исходника

```
Handle base selection changed.

@param NewSelection The newly selected device profile to use as a parent.
@param SelectionInfo The selection type.
```

<a id="sym-1029937"></a>

## SDeviceProfileCreateProfilePanel::SetBaseProfileComboBoxContent

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 88 · prototype

```
FText SDeviceProfileCreateProfilePanel::SetBaseProfileComboBoxContent() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029926)

Комментарий исходника

```
Set the base combo box content.

@return The device profile parent name.
```

<a id="sym-1029938"></a>

## SDeviceProfileCreateProfilePanel::HandleBaseComboBoxGenerateWidget

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 96 · prototype

```
TSharedRef<SWidget> SDeviceProfileCreateProfilePanel::HandleBaseComboBoxGenerateWidget(UDeviceProfile * InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029927)

Комментарий исходника

```
Handle base combo box generate widget.

@param InItem The device profile.
@return A text box holding the device profile name.
```

<a id="sym-1029939"></a>

## SDeviceProfileCreateProfilePanel::HandleProfileTypeChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 106 · prototype

```
void SDeviceProfileCreateProfilePanel::HandleProfileTypeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029922)

Комментарий исходника

```
Handle profile type changed.

@param NewSelection The newly selected device profile type.
@param SelectionInfoThe selection type.
```

<a id="sym-1029940"></a>

## SDeviceProfileCreateProfilePanel::SetProfileTypeComboBoxContent

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 113 · prototype

```
FText SDeviceProfileCreateProfilePanel::SetProfileTypeComboBoxContent() const
```

Комментарий исходника

```
Set the profile type combo box content.

@return The name of the class the created profile will be.
```

<a id="sym-1029941"></a>

## SDeviceProfileCreateProfilePanel::HandleProfileTypeComboBoxGenarateWidget

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 121 · prototype

```
TSharedRef<SWidget> SDeviceProfileCreateProfilePanel::HandleProfileTypeComboBoxGenarateWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029923)

Комментарий исходника

```
Handle profile type combo box generate widget.

@param The type of this in string format.
@return A text box holding the device profile name.
```

<a id="sym-1029942"></a>

## SDeviceProfileCreateProfilePanel::ResetComponentsState

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileCreateProfilePanel.h, строка 126 · prototype

```
void SDeviceProfileCreateProfilePanel::ResetComponentsState()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029930)

Комментарий исходника

```
Reset the components state.
```

<a id="sym-1029943"></a>

## SDeviceProfileSourceControl::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 78 · function

```
SDeviceProfileSourceControl::SLATE_BEGIN_ARGS(SDeviceProfileSourceControl)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1029944"></a>

## SDeviceProfileSourceControl::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 79 · prototype

```
SDeviceProfileSourceControl::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029945"></a>

## SDeviceProfileSourceControl::~SDeviceProfileSourceControl

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 87 · prototype

```
SDeviceProfileSourceControl::~SDeviceProfileSourceControl()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029951)

Комментарий исходника

```
Destructor.
```

<a id="sym-1029946"></a>

## SDeviceProfileSourceControl::HandleNoticeSwitcherWidgetIndex

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 92 · function

```
int32 SDeviceProfileSourceControl::HandleNoticeSwitcherWidgetIndex() const
```

Выбирает возвращаемое выражение по условию bIsDefaultConfigCheckOutNeeded. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 92–95

```
94 Возвращает bIsDefaultConfigCheckOutNeeded ? 1 : 0
```

<a id="sym-1029947"></a>

## SDeviceProfileSourceControl::HandleSaveDefaultsButtonPressed

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 102 · prototype

```
FReply SDeviceProfileSourceControl::HandleSaveDefaultsButtonPressed()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029952)

Комментарий исходника

```
Take action to check out the default device profile configuration file when requested.

@return Whether we handled the event.
```

<a id="sym-1029948"></a>

## SDeviceProfileSourceControl::HandleCheckoutButtonPressed

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 109 · prototype

```
FReply SDeviceProfileSourceControl::HandleCheckoutButtonPressed()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029953)

Комментарий исходника

```
Take action to check out the default device profile configuration file when requested.

@return Whether we handled the event.
```

<a id="sym-1029949"></a>

## SDeviceProfileSourceControl::IsCheckOutAvailable

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 117 · prototype

```
bool SDeviceProfileSourceControl::IsCheckOutAvailable() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029954)

Комментарий исходника

```
Check whether the SCC is enabled for the Checkout button to become available.

@return true if SCC is enabled, false otherwise.
```

<a id="sym-1029950"></a>

## SDeviceProfileSourceControl::Tick

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 124 · prototype

```
void SDeviceProfileSourceControl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029956)

<a id="sym-1029951"></a>

## SDeviceProfileSourceControl::~SDeviceProfileSourceControl

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 142 · function

```
SDeviceProfileSourceControl::~SDeviceProfileSourceControl()
```

AST · строки 142–145

```
143 Пустое тело функции.
```

<a id="sym-1029952"></a>

## SDeviceProfileSourceControl::HandleSaveDefaultsButtonPressed

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 148 · function

```
FReply SDeviceProfileSourceControl::HandleSaveDefaultsButtonPressed()
```

AST · строки 148–153

```
150 Вызывает UDeviceProfileManager::Get().SaveProfiles(true)
152 Возвращает FReply::Handled()
```

<a id="sym-1029953"></a>

## SDeviceProfileSourceControl::HandleCheckoutButtonPressed

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 156 · function

```
FReply SDeviceProfileSourceControl::HandleCheckoutButtonPressed()
```

AST · строки 156–176

```
158 Объявляет — FText ErrorMessage;
159 Перебор — for (const FString& AbsoluteConfigFilePath : AbsoluteConfigFilePaths)
161   Если (SettingsHelpers::IsCheckedOut(AbsoluteConfigFilePath, true))
163     Переходит к следующей итерации — continue;
166   Если (!SettingsHelpers::CheckOutOrAddFile(AbsoluteConfigFilePath, false, true, &ErrorMessage))
168     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SaveAsDefaultsSourceControlOperationFailed", "The revision control operation failed. Would you like to make it writable?")) == EAppReturnType::Yes)
170       Вызывает SettingsHelpers::MakeWritable(AbsoluteConfigFilePath, true)
175 Возвращает FReply::Handled()
```

<a id="sym-1029954"></a>

## SDeviceProfileSourceControl::IsCheckOutAvailable

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 179 · function

```
bool SDeviceProfileSourceControl::IsCheckOutAvailable() const
```

AST · строки 179–182

```
181 Возвращает ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable()
```

<a id="sym-1029955"></a>

## SDeviceProfileSourceControl::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 185 · function

```
void SDeviceProfileSourceControl::Construct(const FArguments & InArgs)
```

AST · строки 185–268

```
187 Записывает в LastDefaultConfigCheckOutTime значение 0.0
188 Записывает в bIsDefaultConfigCheckOutNeeded значение true
190 Объявляет — TArray<FString> AllConfigFiles;
191 Вызывает UDeviceProfileManager::Get().GetProfileConfigFiles(AllConfigFiles)
193 Перебор — for (const FString& Path : AllConfigFiles)
195   Вызывает AbsoluteConfigFilePaths.Add(FPaths::ConvertRelativePathToFull(Path))
198 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("RoundedWarning")) .Padding(8.0f) [ SNew(SBox) .VAlign(VAlign_Center) .Content() [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SDeviceProfileSourceControl::HandleNoticeSwitcherWidgetIndex) // Unlocked slot + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Unlock")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DeviceProfileEditorSCCUnlockedLabel", "The default device profile configuration is under Revision Control. This file is currently writable.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SDeviceProfileSourceControl::HandleSaveDefaultsButtonPressed) .Text(LOCTEXT("SaveAsDefaultButtonText", "Save as Default")) ] ] // Locked slot +SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Lock")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DeviceProfileEditorSCCLockedLabel", "The default device profile configuration is under Revision Control. This file is currently locked.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SDeviceProfileSourceControl::HandleCheckoutButtonPressed) .IsEnabled(this, &SDeviceProfileSourceControl::IsCheckOutAvailable) .Text(LOCTEXT("CheckOutButtonText", "Check Out File")) ] ] ] ] ]
```

<a id="sym-1029956"></a>

## SDeviceProfileSourceControl::Tick

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 271 · function

```
void SDeviceProfileSourceControl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 271–300

```
274 Если (InCurrentTime - LastDefaultConfigCheckOutTime >= 1.0f)
276   Записывает в bIsDefaultConfigCheckOutNeeded значение false
278   Перебор — for (const FString& AbsoluteConfigFilePath : AbsoluteConfigFilePaths)
280     Если (FPaths::FileExists(AbsoluteConfigFilePath))
282       Объявляет — bool bForceUpdate = !SourceControlUpdated.Contains(AbsoluteConfigFilePath);
283       Объявляет — bool bCheckedOut = SettingsHelpers::IsCheckedOut(AbsoluteConfigFilePath, bForceUpdate);
284       Если (bForceUpdate)
286         Вызывает SourceControlUpdated.Add(AbsoluteConfigFilePath)
290       Если ((ISourceControlModule::Get().IsEnabled() && !bCheckedOut) || IFileManager::Get().IsReadOnly(*AbsoluteConfigFilePath))
292         Записывает в bIsDefaultConfigCheckOutNeeded значение true
293         Выходит из ближайшего цикла или switch — break;
298   Записывает в LastDefaultConfigCheckOutTime значение InCurrentTime
```

<a id="sym-1029957"></a>

## SDeviceProfileEditor::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 303 · function

```
void SDeviceProfileEditor::Construct(const FArguments & InArgs)
```

AST · строки 303–383

```
305 Записывает в DeviceProfileManager значение &UDeviceProfileManager::Get()
308 Объявляет — TSharedRef<FWorkspaceItem> RootMenuGroup = FWorkspaceItem::NewGroup( LOCTEXT("RootMenuGroupName", "Root") );
309 Записывает в DeviceManagerMenuGroup значение RootMenuGroup->AddGroup(LOCTEXT("DeviceProfileEditorMenuGroupName", "Device Profile Editor Tabs"))
311 Объявляет — TSharedRef<SDockTab> DeviceProfilePropertyEditorTab = SNew(SDockTab) . TabRole( ETabRole::MajorTab ) . Label( LOCTEXT("TabTitle", "Device Profile Editor") ) . ToolTipText( LOCTEXT( "TabTitle_ToolTip", "The Device Profile Editor" ) );
317 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager( DeviceProfilePropertyEditorTab )
319 Вызывает TabManager->RegisterTabSpawner( DeviceProfileEditorTabName, FOnSpawnTab::CreateRaw( this, &SDeviceProfileEditor::HandleTabManagerSpawnTab, DeviceProfileEditorTabName) ) .SetDisplayName(LOCTEXT("DeviceProfilePropertyEditorLabel", "Device Profile Property Editor...")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeviceDetails.Tabs.ProfileEditor")) .SetGroup( DeviceManagerMenuGroup.ToSharedRef() )
325 Записывает в EditorTabStack значение FTabManager::NewStack() ->AddTab(DeviceProfileEditorTabName, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetForegroundTab(DeviceProfileEditorTabName)
331 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("DeviceProfileEditorLayout_v2.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( EditorTabStack.ToSharedRef() ) );
344 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
345 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(TabManager.ToSharedRef(), &FTabManager::PopulateTabSpawnerMenu, RootMenuGroup) )
352 Операция — ChildSlot [ // Create tab well where our property grid etc. will live SNew(SSplitter) + SSplitter::Slot() .Value(0.3f) [ CreateMainDeviceProfilePanel().ToSharedRef() ] + SSplitter::Slot() .Value(0.7f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SDeviceProfileSourceControl) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f,2.0f)) .AutoHeight() [ MenuBarBuilder.MakeWidget() ] + SVerticalBox::Slot() [ TabManager->RestoreFrom(Layout, TSharedPtr<SWindow>()).ToSharedRef() ] ] ]
```

<a id="sym-1029958"></a>

## SDeviceProfileEditor::~SDeviceProfileEditor

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 386 · function

```
SDeviceProfileEditor::~SDeviceProfileEditor()
```

AST · строки 386–397

```
388 Если ( DeviceProfileManager.IsValid() )
390   Вызывает DeviceProfileManager->SaveProfiles()
393 Если (TabManager.IsValid())
395   Вызывает TabManager->CloseAllAreas()
```

<a id="sym-1029959"></a>

## SDeviceProfileEditor::CreateMainDeviceProfilePanel

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 400 · function

```
TSharedPtr<SWidget> SDeviceProfileEditor::CreateMainDeviceProfilePanel()
```

AST · строки 400–429

```
402 Объявляет — TSharedPtr< SWidget > PanelWidget = SNew( SSplitter ) .Orientation( Orient_Vertical ) + SSplitter::Slot() .Value( 1.0f ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Docking.Tab.ContentAreaBrush" ) ) [ SAssignNew( DeviceProfileSelectionPanel, SDeviceProfileSelectionPanel, DeviceProfileManager ) .OnDeviceProfilePinned( this, &SDeviceProfileEditor::HandleDeviceProfilePinned ) .OnDeviceProfileUnpinned( this, &SDeviceProfileEditor::HandleDeviceProfileUnpinned ) .OnDeviceProfileViewAlone( this, &SDeviceProfileEditor::HandleDeviceProfileViewAlone ) ] ] + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Docking.Tab.ContentAreaBrush" ) ) [ SNew( STextBlock ) .AutoWrapText(true) .Text(LOCTEXT("CreateDeviceProfile", "To create a device profile, edit your project's DefaultDeviceProfiles.ini file. Make sure to add to or create a section called [DeviceProfileNameAndTypes]. See Engine/Config/BaseDeviceProfiles.ini for examples.")) ] ];
428 Возвращает PanelWidget
```

<a id="sym-1029960"></a>

## SDeviceProfileEditor::HandleTabManagerSpawnTab

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 432 · function

```
TSharedRef<SDockTab> SDeviceProfileEditor::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 432–510

```
434 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
436 Если ( TabIdentifier == DeviceProfileEditorTabName )
438   Записывает в TabWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SOverlay) + SOverlay::Slot() [ // Show the property editor SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.375f) [ SNew(SBorder) .Padding(2) .Content() [ SetupPropertyEditor() ] ] ] + SOverlay::Slot() [ // Conditionally draw a notification that indicates profiles should be pinned to be visible. SNew(SVerticalBox) .Visibility(this, &SDeviceProfileEditor::GetEmptyDeviceProfileGridNotificationVisibility) + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyEditor.AddColumnOverlay")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyEditor.RemoveColumn")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 3, 0)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyEditor.AddColumnMessage.Font")) .Text(LOCTEXT("GenericPropertiesTitle", "Pin Profiles to Add Columns")) .ColorAndOpacity(FAppStyle::GetColor("PropertyEditor.AddColumnMessage.Color")) ] ] ] ] ]
505 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-1029961"></a>

## SDeviceProfileEditor::HandleTabManagerSpawnSingleProfileTab

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 513 · function

```
TSharedRef<SDockTab> SDeviceProfileEditor::HandleTabManagerSpawnSingleProfileTab(const FSpawnTabArgs & Args,TWeakObjectPtr<UDeviceProfile> InDeviceProfile)
```

AST · строки 513–531

```
515 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
517 Записывает в TabWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SDeviceProfileEditorSingleProfileView, InDeviceProfile) ]
523 Объявляет — TSharedPtr< SDockTab > Tab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ];
530 Возвращает Tab.ToSharedRef()
```

<a id="sym-1029962"></a>

## SDeviceProfileEditor::HandleDeviceProfilePinned

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 534 · function

```
void SDeviceProfileEditor::HandleDeviceProfilePinned(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

AST · строки 534–543

```
536 Если ( !DeviceProfiles.Contains( DeviceProfile.Get() ) )
538   Вызывает DeviceProfiles.Add( DeviceProfile.Get() )
539   Вызывает RebuildPropertyTable()
541   Вызывает TabManager->TryInvokeTab(DeviceProfileEditorTabName)
```

<a id="sym-1029963"></a>

## SDeviceProfileEditor::HandleDeviceProfileUnpinned

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 546 · function

```
void SDeviceProfileEditor::HandleDeviceProfileUnpinned(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

AST · строки 546–555

```
548 Если ( DeviceProfiles.Contains( DeviceProfile.Get() ) )
550   Вызывает DeviceProfiles.Remove( DeviceProfile.Get() )
551   Вызывает RebuildPropertyTable()
553   Вызывает TabManager->TryInvokeTab(DeviceProfileEditorTabName)
```

<a id="sym-1029964"></a>

## SDeviceProfileEditor::HandleDeviceProfileViewAlone

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 558 · function

```
void SDeviceProfileEditor::HandleDeviceProfileViewAlone(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

AST · строки 558–573

```
560 Объявляет — FName TabId = DeviceProfile->GetFName();
562 Если ( !RegisteredTabIds.Contains( TabId ) )
564   Вызывает RegisteredTabIds.Add(TabId)
566   Вызывает TabManager->RegisterTabSpawner(TabId, FOnSpawnTab::CreateRaw(this, &SDeviceProfileEditor::HandleTabManagerSpawnSingleProfileTab, DeviceProfile)) .SetDisplayName(FText::FromName(TabId)) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeviceDetails.Tabs.ProfileEditorSingleProfile")) .SetGroup(DeviceManagerMenuGroup.ToSharedRef())
572 Вызывает TabManager->TryInvokeTab(TabId)
```

<a id="sym-1029965"></a>

## SDeviceProfileEditor::GetEmptyDeviceProfileGridNotificationVisibility

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 576 · function

```
EVisibility SDeviceProfileEditor::GetEmptyDeviceProfileGridNotificationVisibility() const
```

AST · строки 576–580

```
579 Возвращает PropertyTable->GetRows().Num() > 0 ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1029966"></a>

## SDeviceProfileEditor::SetupPropertyEditor

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 583 · function

```
TSharedRef<SWidget> SDeviceProfileEditor::SetupPropertyEditor()
```

AST · строки 583–606

```
585 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
587 Записывает в PropertyTable значение PropertyEditorModule.CreatePropertyTable()
588 Вызывает RebuildPropertyTable()
591 Объявляет — TSharedRef<FDeviceProfileConsoleVariableColumn> CVarsColumn = MakeShareable(new FDeviceProfileConsoleVariableColumn());
594 Вызывает CVarsColumn->OnEditCVarsRequest().BindRaw(this, &SDeviceProfileEditor::HandleDeviceProfileViewAlone)
597 Объявляет — TSharedRef<FDeviceProfileTextureLODSettingsColumn> TextureLODSettingsColumn = MakeShareable(new FDeviceProfileTextureLODSettingsColumn());
598 Вызывает TextureLODSettingsColumn->OnEditTextureLODSettingsRequest().BindRaw(this, &SDeviceProfileEditor::HandleDeviceProfileViewAlone)
601 Объявляет — TArray<TSharedRef<IPropertyTableCustomColumn>> CustomColumns;
602 Вызывает CustomColumns.Add(CVarsColumn)
603 Вызывает CustomColumns.Add(TextureLODSettingsColumn)
605 Возвращает PropertyEditorModule.CreatePropertyTableWidget(PropertyTable.ToSharedRef(), CustomColumns)
```

<a id="sym-1029967"></a>

## SDeviceProfileEditor::RebuildPropertyTable

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.cpp, строка 609 · function

```
void SDeviceProfileEditor::RebuildPropertyTable()
```

AST · строки 609–626

```
611 Вызывает PropertyTable->SetObjects( DeviceProfiles )
612 Вызывает PropertyTable->SetSelectionMode( ESelectionMode::None )
614 Вызывает PropertyTable->SetIsUserAllowedToChangeRoot( false )
616 Цикл — for (TFieldIterator<FProperty> DeviceProfilePropertyIter( UDeviceProfile::StaticClass() ); DeviceProfilePropertyIter; ++DeviceProfilePropertyIter)
618   Объявляет — TWeakFieldPtr< FProperty > DeviceProfileProperty = *DeviceProfilePropertyIter;
619   Если (DeviceProfileProperty->GetName() != TEXT("Parent") )
621     Вызывает PropertyTable->AddColumn(DeviceProfileProperty)
625 Вызывает PropertyTable->RequestRefresh()
```

<a id="sym-1029968"></a>

## SDeviceProfileEditor::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 35 · function

```
SDeviceProfileEditor::SLATE_BEGIN_ARGS(SDeviceProfileEditor)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1029969"></a>

## SDeviceProfileEditor::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 36 · prototype

```
SDeviceProfileEditor::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029970"></a>

## SDeviceProfileEditor::~SDeviceProfileEditor

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 45 · prototype

```
SDeviceProfileEditor::~SDeviceProfileEditor()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029958)

Комментарий исходника

```
Destructor
```

<a id="sym-1029971"></a>

## SDeviceProfileEditor::HandleTabManagerSpawnTab

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 55 · prototype

```
TSharedRef<SDockTab> SDeviceProfileEditor::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029960)

Комментарий исходника

```
Callback for spawning tabs.

@param Args The arguments used for the tab that is spawned.
@param TabIdentifier The ID of the tab we want to spawn.
```

<a id="sym-1029972"></a>

## SDeviceProfileEditor::HandleTabManagerSpawnSingleProfileTab

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 64 · prototype

```
TSharedRef<SDockTab> SDeviceProfileEditor::HandleTabManagerSpawnSingleProfileTab(const FSpawnTabArgs & Args,TWeakObjectPtr<UDeviceProfile> InDeviceProfile)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029961)

Комментарий исходника

```
Callback for spawning tabs.

@param Args The arguments used for the tab that is spawned.
@param InDeviceProfile The device profile the single editor is displaying information for.
```

<a id="sym-1029973"></a>

## SDeviceProfileEditor::HandleDeviceProfilePinned

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 73 · prototype

```
void SDeviceProfileEditor::HandleDeviceProfilePinned(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029962)

Комментарий исходника

```
Handle a device being pinned to the grid.

@param DeviceProfile The selected profile.
```

<a id="sym-1029974"></a>

## SDeviceProfileEditor::HandleDeviceProfileUnpinned

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 81 · prototype

```
void SDeviceProfileEditor::HandleDeviceProfileUnpinned(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029963)

Комментарий исходника

```
Handle the device being unpinned from the grid.

@param DeviceProfile The deselected profile.
```

<a id="sym-1029975"></a>

## SDeviceProfileEditor::HandleDeviceProfileViewAlone

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 89 · prototype

```
void SDeviceProfileEditor::HandleDeviceProfileViewAlone(const TWeakObjectPtr<UDeviceProfile> & DeviceProfile)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029964)

Комментарий исходника

```
Handle the device being unpinned from the grid.

@param DeviceProfile The profile that is to be viewed alone.
```

<a id="sym-1029976"></a>

## SDeviceProfileEditor::GetEmptyDeviceProfileGridNotificationVisibility

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 97 · prototype

```
EVisibility SDeviceProfileEditor::GetEmptyDeviceProfileGridNotificationVisibility() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029965)

Комментарий исходника

```
Get whether the notification which indicates that no profiles currently being viewed in the grid, should be visible.

@return Whether the Notification is visible or not.
```

<a id="sym-1029977"></a>

## SDeviceProfileEditor::SetupPropertyEditor

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 105 · prototype

```
TSharedRef<SWidget> SDeviceProfileEditor::SetupPropertyEditor()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029966)

Комментарий исходника

```
Setup the device profile property grid.

@return The widget containing the property grid.
```

<a id="sym-1029978"></a>

## SDeviceProfileEditor::CreateMainDeviceProfilePanel

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 114 · prototype

```
TSharedPtr<SWidget> SDeviceProfileEditor::CreateMainDeviceProfilePanel()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029959)

Комментарий исходника

```
Create the device profile panel which hosts the functionality to edit device profiles in the editor.

@return The slate widget which hosts the device profile manipulator.
```

<a id="sym-1029979"></a>

## SDeviceProfileEditor::RebuildPropertyTable

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditor.h, строка 118 · prototype

```
void SDeviceProfileEditor::RebuildPropertyTable()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029967)

Комментарий исходника

```
Rebuild the device profile property table.
```

<a id="sym-1029980"></a>

## SDeviceProfileEditorSingleProfileView::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditorSingleProfileView.cpp, строка 19 · function

```
void SDeviceProfileEditorSingleProfileView::Construct(const FArguments & InArgs,TWeakObjectPtr<UDeviceProfile> InDeviceProfileToView)
```

AST · строки 19–46

```
21 Записывает в EditingProfile значение InDeviceProfileToView
24 Объявляет — FDetailsViewArgs DetailsViewArgs;
26 Записывает в DetailsViewArgs.bAllowSearch значение false
27 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение false
28 Записывает в DetailsViewArgs.bHideSelectionTip значение true
29 Записывает в DetailsViewArgs.bLockable значение false
30 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
31 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
32 Записывает в DetailsViewArgs.bShowOptions значение false
35 Записывает в SettingsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
36 Вызывает SettingsView->SetObject(EditingProfile.Get())
38 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SettingsView.ToSharedRef() ] ]
```

<a id="sym-1029981"></a>

## SDeviceProfileEditorSingleProfileView::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditorSingleProfileView.h, строка 26 · function

```
SDeviceProfileEditorSingleProfileView::SLATE_BEGIN_ARGS(SDeviceProfileEditorSingleProfileView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1029982"></a>

## SDeviceProfileEditorSingleProfileView::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditorSingleProfileView.h, строка 27 · prototype

```
SDeviceProfileEditorSingleProfileView::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029983"></a>

## SDeviceProfileEditorSingleProfileView::~SDeviceProfileEditorSingleProfileView

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileEditorSingleProfileView.h, строка 34 · prototype

```
SDeviceProfileEditorSingleProfileView::~SDeviceProfileEditorSingleProfileView()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1029984"></a>

## SDeviceProfileSelectionRow::SLATE_BEGIN_ARGS

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 56 · function

```
SDeviceProfileSelectionRow::SLATE_BEGIN_ARGS(SDeviceProfileSelectionRow)
```

AST · строки 56–59

```
57 Инициализирует — : _OnDeviceProfilePinned() , _OnDeviceProfileUnpinned()
59 Пустое тело функции.
```

<a id="sym-1029985"></a>

## SDeviceProfileSelectionRow::SLATE_DEFAULT_SLOT

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 60 · prototype

```
SDeviceProfileSelectionRow::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1029986"></a>

## SDeviceProfileSelectionRow::GenerateWidgetForColumn

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 79 · prototype

```
TSharedRef<SWidget> SDeviceProfileSelectionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1030.md#sym-1029992)

Комментарий исходника

```
Generates the widget for the specified column.

@param ColumnName The name of the column to generate the widget for.
@return The widget.
```

<a id="sym-1029987"></a>

## SDeviceProfileSelectionRow::HandleDeviceProfilePinStateChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 88 · prototype

```
FReply SDeviceProfileSelectionRow::HandleDeviceProfilePinStateChanged()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029993)

Комментарий исходника

```
Handle a state change in the device profile pinning.

@return Whether the event was handled.
```

<a id="sym-1029988"></a>

## SDeviceProfileSelectionRow::ViewSingleProfile

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 96 · prototype

```
FReply SDeviceProfileSelectionRow::ViewSingleProfile()
```

[Разбор связанной реализации](symbols-1030.md#sym-1029994)

Комментарий исходника

```
Handle the view single profile button pressed.

@return Whether the event was handled.
```

<a id="sym-1029989"></a>

## SDeviceProfileSelectionRow::GetPinnedImage

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 103 · prototype

```
const FSlateBrush * SDeviceProfileSelectionRow::GetPinnedImage() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029995)

Комментарий исходника

```
Get the image for the pin of this item.

@return If the profile is pinned we want to indicate this by providing a different angle for the pin.
```

<a id="sym-1029990"></a>

## SDeviceProfileSelectionRow::GetProfileDisplayName

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 111 · prototype

```
FText SDeviceProfileSelectionRow::GetProfileDisplayName() const
```

[Разбор связанной реализации](symbols-1030.md#sym-1029996)

Комментарий исходника

```
Get the display profile name.

@return The profile display name.
```

<a id="sym-1029991"></a>

## SDeviceProfileSelectionRow::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 141 · function

```
void SDeviceProfileSelectionRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 141–158

```
143 Записывает в SelectedDeviceProfile значение InArgs._SelectedDeviceProfile
144 Вызывает check( SelectedDeviceProfile.IsValid() && TEXT("An invalid device profile was used for this row.") )
145 Записывает в bIsPinned значение SelectedDeviceProfile->bVisible
148 Записывает в OnDeviceProfilePinned значение InArgs._OnDeviceProfilePinned
149 Записывает в OnDeviceProfileUnpinned значение InArgs._OnDeviceProfileUnpinned
150 Записывает в OnDeviceProfileViewAlone значение InArgs._OnDeviceProfileViewAlone
152 Если ( bIsPinned )
154   Вызывает OnDeviceProfilePinned.ExecuteIfBound( SelectedDeviceProfile )
157 Вызывает SMultiColumnTableRow< TWeakObjectPtr< UDeviceProfile > >::Construct(SMultiColumnTableRow< TWeakObjectPtr< UDeviceProfile > >::FArguments().Padding(FMargin(0.f,2.f,0.f,0.f)), InOwnerTableView)
```

<a id="sym-1029992"></a>

## SDeviceProfileSelectionRow::GenerateWidgetForColumn

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 161 · function

```
TSharedRef<SWidget> SDeviceProfileSelectionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 161–205

```
163 Объявляет — TSharedPtr< SWidget > ColumnWidget;
165 Если ( ColumnName == TEXT( "Pin") )
168   Записывает в ColumnWidget значение SAssignNew( PinProfileButton, SButton ) .IsFocusable( false ) .ToolTipText(LOCTEXT("PinProfileColumnButtonToolTip", "Pin profile to device profile editor table")) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding( 0 ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .OnClicked( this, &SDeviceProfileSelectionRow::HandleDeviceProfilePinStateChanged ) [ SNew( SImage ) .Image( this, &SDeviceProfileSelectionRow::GetPinnedImage ) ]
181 Иначе
181   Если ( ColumnName == TEXT( "Name") )
184     Записывает в ColumnWidget значение SNew( STextBlock ) .Text( this, &SDeviceProfileSelectionRow::GetProfileDisplayName )
187   Иначе
187     Если (ColumnName == TEXT("View"))
189       Записывает в ColumnWidget значение SAssignNew(ViewProfileButton, SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ViewSingleProfileColumnButtonToolTip", "View this profile in it's own editor")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDeviceProfileSelectionRow::ViewSingleProfile) [ SNew(STextBlock) .Text(FText::FromString(TEXT("..."))) .Font(FAppStyle::GetFontStyle("BoldFont")) ]
204 Возвращает ColumnWidget.ToSharedRef()
```

<a id="sym-1029993"></a>

## SDeviceProfileSelectionRow::HandleDeviceProfilePinStateChanged

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 208 · function

```
FReply SDeviceProfileSelectionRow::HandleDeviceProfilePinStateChanged()
```

AST · строки 208–222

```
210 Записывает в bIsPinned значение !bIsPinned
212 Если ( bIsPinned )
214   Вызывает OnDeviceProfilePinned.ExecuteIfBound( SelectedDeviceProfile )
216 Иначе
218   Вызывает OnDeviceProfileUnpinned.ExecuteIfBound( SelectedDeviceProfile )
221 Возвращает FReply::Handled()
```

<a id="sym-1029994"></a>

## SDeviceProfileSelectionRow::ViewSingleProfile

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 225 · function

```
FReply SDeviceProfileSelectionRow::ViewSingleProfile()
```

AST · строки 225–229

```
227 Вызывает OnDeviceProfileViewAlone.ExecuteIfBound( SelectedDeviceProfile )
228 Возвращает FReply::Handled()
```

<a id="sym-1029995"></a>

## SDeviceProfileSelectionRow::GetPinnedImage

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 232 · function

```
const FSlateBrush * SDeviceProfileSelectionRow::GetPinnedImage() const
```

AST · строки 232–235

```
234 Возвращает bIsPinned ? FAppStyle::GetBrush( "PropertyEditor.RemoveColumn" ) : FAppStyle::GetBrush( "PropertyEditor.AddColumn" )
```

<a id="sym-1029996"></a>

## SDeviceProfileSelectionRow::GetProfileDisplayName

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 238 · function

```
FText SDeviceProfileSelectionRow::GetProfileDisplayName() const
```

AST · строки 238–241

```
240 Возвращает SelectedDeviceProfile.IsValid() ? FText::FromString(SelectedDeviceProfile->GetName()) : LOCTEXT("InvalidProfile", "Invalid Profile")
```

<a id="sym-1029997"></a>

## SDeviceProfileSelectionPanel::Construct

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 247 · function

```
void SDeviceProfileSelectionPanel::Construct(const FArguments & InArgs,TWeakObjectPtr<UDeviceProfileManager> InDeviceProfileManager)
```

AST · строки 247–297

```
249 Записывает в DeviceProfileManager значение InDeviceProfileManager
252 Записывает в OnDeviceProfilePinned значение InArgs._OnDeviceProfilePinned
253 Записывает в OnDeviceProfileUnpinned значение InArgs._OnDeviceProfileUnpinned
254 Записывает в OnDeviceProfileViewAlone значение InArgs._OnDeviceProfileViewAlone
257 Записывает в RegenerateProfileListDelegateHandle значение DeviceProfileManager->OnManagerUpdated().AddRaw( this, &SDeviceProfileSelectionPanel::RegenerateProfileList )
259 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding( FMargin( 2.0f ) ) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 4.0f, 0.0f ) [ SNew( SImage ) .Image( FAppStyle::GetBrush( "LevelEditor.Tabs.Details" ) ) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text( LOCTEXT("ExistingProfilesLabel", "Existing Device Profiles...") ) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SAssignNew( ListWidget, SVerticalBox ) ] ] ] ]
296 Вызывает RegenerateProfileList()
```

<a id="sym-1029998"></a>

## SDeviceProfileSelectionPanel::~SDeviceProfileSelectionPanel

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 300 · function

```
SDeviceProfileSelectionPanel::~SDeviceProfileSelectionPanel()
```

AST · строки 300–307

```
302 Если ( DeviceProfileManager.IsValid() )
305   Вызывает DeviceProfileManager->OnManagerUpdated().Remove( RegenerateProfileListDelegateHandle )
```

<a id="sym-1029999"></a>

## SDeviceProfileSelectionPanel::OnGenerateWidgetForDeviceProfile

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 310 · function

```
TSharedRef<ITableRow> SDeviceProfileSelectionPanel::OnGenerateWidgetForDeviceProfile(TWeakObjectPtr<UDeviceProfile> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 310–318

```
313 Возвращает SNew( SDeviceProfileSelectionRow, OwnerTable ) .SelectedDeviceProfile( InItem ) .OnDeviceProfilePinned( OnDeviceProfilePinned ) .OnDeviceProfileUnpinned( OnDeviceProfileUnpinned ) .OnDeviceProfileViewAlone( OnDeviceProfileViewAlone )
```

<a id="sym-1030000"></a>

## SDeviceProfileSelectionPanel::RegenerateProfileList

Source/Editor/DeviceProfileEditor/Private/SDeviceProfileSelectionPanel.cpp, строка 321 · function

```
void SDeviceProfileSelectionPanel::RegenerateProfileList()
```

AST · строки 321–366

```
323 Вызывает DeviceProfiles.Empty()
324 Цикл — for( auto It = DeviceProfileManager->Profiles.CreateIterator(); It; It++ )
326   Вызывает DeviceProfiles.Add(*It)
329 Если ( DeviceProfileManager.IsValid() )
331   Вызывает ListWidget->ClearChildren()
332   Операция — ListWidget->AddSlot() .Padding( FMargin(4.0f) ) [ // Create a list of device profiles of which we can select to view details and pin to property editor for editing SNew( SListView< TWeakObjectPtr<UDeviceProfile> > ) .ListItemsSource( &DeviceProfiles ) .SelectionMode( ESelectionMode::Single ) .OnGenerateRow( this, &SDeviceProfileSelectionPanel::OnGenerateWidgetForDeviceProfile ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( FName( "Pin" ) ) .FixedWidth( 32.0f ) [ // The pin icon doesn't need a title
					SNew( STextBlock )
					.Text( FText::GetEmpty() )
				]
				+ SHeaderRow::Column( FName( "Name" ) )
				.FillWidth( 0.95f )
				[
					SNew( STextBlock )
					.Text( LOCTEXT("NameColumn", "Name" ) )
				]
				+SHeaderRow::Column( FName( "View" ) )
				.FixedWidth( 32.0f )
				[
					// The view icon doesn't need a title SNew(STextBlock) .Text(FText::GetEmpty()) ] ) ]
```

