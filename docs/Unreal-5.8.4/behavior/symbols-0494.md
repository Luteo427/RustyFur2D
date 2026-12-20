# Записи 493001–494000

[По модулям](README.md) · [Предыдущий том](symbols-0493.md) · [Следующий том](symbols-0495.md)

<a id="sym-493001"></a>

## SDNAImportDialogWidget::GetSelectedMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 30 · prototype

```
TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> SDNAImportDialogWidget::GetSelectedMaterial()
```

[Разбор связанной реализации](symbols-0493.md#sym-492991)

<a id="sym-493002"></a>

## SDNAImportDialogWidget::MakeComboWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 34 · prototype

```
TSharedRef<SWidget> SDNAImportDialogWidget::MakeComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492984)

<a id="sym-493003"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 14 · function

```
void SMetaHumanCharacterEditorAccentRegionsPanel::Construct(const FArguments & InArgs)
```

AST · строки 14–66

```
16 Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
18 Записывает в RegionClickedDelegate значение InArgs._OnRegionClicked
19 Записывает в SelectedRegion значение InArgs._SelectedRegion
21 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f, 0.5f)) .Offset(FMargin(0.f, 0.f)) .AutoSize(true) [ SNew(SImage) .DesiredSizeOverride(FVector2D(200.f, 270.f)) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Skin.Accents.Head"))) ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SConstraintCanvas) +SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f, 0.5f)) .Offset(FMargin(-100.f, -135.f)) .AutoSize(true) [ SAssignNew(AccentRegionsCanvas, SCanvas) ] ] ] ]
64 Объявляет — const TArray<FMetaHumanCharacterEditorAccentRegionInfo> AccentRegionsInfos = CreateAccentRegionsInfoArray();
65 Вызывает MakeAccentRegionsCanvas(AccentRegionsInfos)
```

<a id="sym-493004"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::GetSelectedRegion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 68 · function

```
EMetaHumanCharacterAccentRegion SMetaHumanCharacterEditorAccentRegionsPanel::GetSelectedRegion() const
```

AST · строки 68–71

```
70 Возвращает SelectedRegion.IsSet() ? SelectedRegion.Get() : EMetaHumanCharacterAccentRegion::Count
```

<a id="sym-493005"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::MakeAccentRegionsCanvas

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 73 · function

```
void SMetaHumanCharacterEditorAccentRegionsPanel::MakeAccentRegionsCanvas(const TArray<FMetaHumanCharacterEditorAccentRegionInfo> AccentRegionsInfos)
```

AST · строки 73–96

```
75 Если (AccentRegionsCanvas.IsValid() && !AccentRegionsInfos.IsEmpty())
77   Перебор — for(const FMetaHumanCharacterEditorAccentRegionInfo& AccentRegionInfo : AccentRegionsInfos)
79     Объявляет — const FString StyleNameAsString = TEXT("Skin.Accents.") + AccentRegionInfo.Name.ToString();
80     Объявляет — const FName StyleName = *StyleNameAsString;
82     Операция — AccentRegionsCanvas->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Position(AccentRegionInfo.Position) .Size(AccentRegionInfo.Size) [ SNew(SCheckBox) .Style(FMetaHumanCharacterEditorStyle::Get(), StyleName) .ToolTipText(AccentRegionInfo.Label) .IsChecked(this, &SMetaHumanCharacterEditorAccentRegionsPanel::IsRegionSelected, AccentRegionInfo.Type) .OnCheckStateChanged(this, &SMetaHumanCharacterEditorAccentRegionsPanel::OnRegionCheckedStateChanged, AccentRegionInfo.Type) ]
```

<a id="sym-493006"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::CreateAccentRegionsInfoArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 98 · function

```
TArray<FMetaHumanCharacterEditorAccentRegionInfo> SMetaHumanCharacterEditorAccentRegionsPanel::CreateAccentRegionsInfoArray() const
```

AST · строки 98–199

```
100 Объявляет — TArray<FMetaHumanCharacterEditorAccentRegionInfo> AccentRegionsInfos;
103 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo ScalpRegionInfo;
104 Записывает в ScalpRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Scalp
105 Записывает в ScalpRegionInfo.Name значение TEXT("Scalp")
106 Записывает в ScalpRegionInfo.Label значение LOCTEXT("ScalpTooltip", "Scalp")
107 Записывает в ScalpRegionInfo.Position значение FVector2D(100.f, 15.f)
108 Записывает в ScalpRegionInfo.Size значение FVector2D(120.f, 30.f)
109 Вызывает AccentRegionsInfos.Add(ScalpRegionInfo)
112 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo ForeheadRegionInfo;
113 Записывает в ForeheadRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Forehead
114 Записывает в ForeheadRegionInfo.Name значение TEXT("Forehead")
115 Записывает в ForeheadRegionInfo.Label значение LOCTEXT("ForeheadTooltip", "Forehead")
116 Записывает в ForeheadRegionInfo.Position значение FVector2D(100.f, 55.f)
117 Записывает в ForeheadRegionInfo.Size значение FVector2D(165.f, 59.f)
118 Вызывает AccentRegionsInfos.Add(ForeheadRegionInfo)
121 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo NoseRegionInfo;
122 Записывает в NoseRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Nose
123 Записывает в NoseRegionInfo.Name значение TEXT("Nose")
124 Записывает в NoseRegionInfo.Label значение LOCTEXT("NoseTooltip", "Nose")
125 Записывает в NoseRegionInfo.Position значение FVector2D(100.f, 140.f)
126 Записывает в NoseRegionInfo.Size значение FVector2D(50.f, 80.f)
127 Вызывает AccentRegionsInfos.Add(NoseRegionInfo)
130 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo UnderEyeLeftRegionInfo;
131 Записывает в UnderEyeLeftRegionInfo.Type значение EMetaHumanCharacterAccentRegion::UnderEye
132 Записывает в UnderEyeLeftRegionInfo.Name значение TEXT("UnderEyeLeft")
133 Записывает в UnderEyeLeftRegionInfo.Label значение LOCTEXT("UnderEyeLeftTooltip", "Under Eye")
134 Записывает в UnderEyeLeftRegionInfo.Position значение FVector2D(52.f, 150.f)
135 Записывает в UnderEyeLeftRegionInfo.Size значение FVector2D(55, 40.f)
136 Вызывает AccentRegionsInfos.Add(UnderEyeLeftRegionInfo)
138 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo UnderEyeRightRegionInfo;
139 Записывает в UnderEyeRightRegionInfo.Type значение EMetaHumanCharacterAccentRegion::UnderEye
140 Записывает в UnderEyeRightRegionInfo.Name значение TEXT("UnderEyeRight")
141 Записывает в UnderEyeRightRegionInfo.Label значение LOCTEXT("UnderEyeRightTooltip", "Under Eye")
142 Записывает в UnderEyeRightRegionInfo.Position значение FVector2D(150.f, 150.f)
143 Записывает в UnderEyeRightRegionInfo.Size значение FVector2D(55, 40.f)
144 Вызывает AccentRegionsInfos.Add(UnderEyeRightRegionInfo)
147 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo EarLeftRegionInfo;
148 Записывает в EarLeftRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Ears
149 Записывает в EarLeftRegionInfo.Name значение TEXT("EarLeft")
150 Записывает в EarLeftRegionInfo.Label значение LOCTEXT("EarLeftTooltip", "Ear")
151 Записывает в EarLeftRegionInfo.Position значение FVector2D(10.f, 155.f)
152 Записывает в EarLeftRegionInfo.Size значение FVector2D(21.f, 70.f)
153 Вызывает AccentRegionsInfos.Add(EarLeftRegionInfo)
155 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo EarRightRegionInfo;
156 Записывает в EarRightRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Ears
157 Записывает в EarRightRegionInfo.Name значение TEXT("EarRight")
158 Записывает в EarRightRegionInfo.Label значение LOCTEXT("EarRightTooltip", "Ear")
159 Записывает в EarRightRegionInfo.Position значение FVector2D(190.f, 155.f)
160 Записывает в EarRightRegionInfo.Size значение FVector2D(21.f, 70.f)
161 Вызывает AccentRegionsInfos.Add(EarRightRegionInfo)
164 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo CheekLeftRegionInfo;
165 Записывает в CheekLeftRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Cheeks
166 Записывает в CheekLeftRegionInfo.Name значение TEXT("CheekLeft")
167 Записывает в CheekLeftRegionInfo.Label значение LOCTEXT("CheekLeftTooltip", "Cheek")
168 Записывает в CheekLeftRegionInfo.Position значение FVector2D(43.5f, 200.f)
169 Записывает в CheekLeftRegionInfo.Size значение FVector2D(44.f, 90.f)
170 Вызывает AccentRegionsInfos.Add(CheekLeftRegionInfo)
172 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo CheekRightRegionInfo;
173 Записывает в CheekRightRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Cheeks
174 Записывает в CheekRightRegionInfo.Name значение TEXT("CheekRight")
175 Записывает в CheekRightRegionInfo.Label значение LOCTEXT("CheekRightTooltip", "Cheek")
176 Записывает в CheekRightRegionInfo.Position значение FVector2D(155.f, 200.f)
177 Записывает в CheekRightRegionInfo.Size значение FVector2D(44.f, 90.f)
178 Вызывает AccentRegionsInfos.Add(CheekRightRegionInfo)
181 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo LipsRegionInfo;
182 Записывает в LipsRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Lips
183 Записывает в LipsRegionInfo.Name значение TEXT("Lips")
184 Записывает в LipsRegionInfo.Label значение LOCTEXT("LipsTooltip", "Lips")
185 Записывает в LipsRegionInfo.Position значение FVector2D(100.f, 215.f)
186 Записывает в LipsRegionInfo.Size значение FVector2D(81.f, 46.f)
187 Вызывает AccentRegionsInfos.Add( LipsRegionInfo)
190 Объявляет — FMetaHumanCharacterEditorAccentRegionInfo ChinRegionInfo;
191 Записывает в ChinRegionInfo.Type значение EMetaHumanCharacterAccentRegion::Chin
192 Записывает в ChinRegionInfo.Name значение TEXT("Chin")
193 Записывает в ChinRegionInfo.Label значение LOCTEXT("ChinTooltip", "Chin")
194 Записывает в ChinRegionInfo.Size значение FVector2D(81.f, 30.f)
195 Записывает в ChinRegionInfo.Position значение FVector2D(100.f, 250.f)
196 Вызывает AccentRegionsInfos.Add(ChinRegionInfo)
198 Возвращает AccentRegionsInfos
```

<a id="sym-493007"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::IsRegionSelected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 201 · function

```
ECheckBoxState SMetaHumanCharacterEditorAccentRegionsPanel::IsRegionSelected(EMetaHumanCharacterAccentRegion InRegion) const
```

AST · строки 201–204

```
203 Возвращает (InRegion == SelectedRegion.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-493008"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::OnRegionCheckedStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.cpp, строка 206 · function

```
void SMetaHumanCharacterEditorAccentRegionsPanel::OnRegionCheckedStateChanged(ECheckBoxState InState,EMetaHumanCharacterAccentRegion InRegion)
```

AST · строки 206–213

```
208 Если (InState == ECheckBoxState::Checked)
210   Записывает в SelectedRegion значение InRegion
211   Вызывает RegionClickedDelegate.ExecuteIfBound(InRegion)
```

<a id="sym-493009"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 39 · function

```
SMetaHumanCharacterEditorAccentRegionsPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorAccentRegionsPanel)
```

AST · строки 39–41

```
40 Инициализирует — : _SelectedRegion(EMetaHumanCharacterAccentRegion::Scalp)
41 Пустое тело функции.
```

<a id="sym-493010"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 42 · prototype

```
SMetaHumanCharacterEditorAccentRegionsPanel::SLATE_ATTRIBUTE(EMetaHumanCharacterAccentRegion,SelectedRegion)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-493011"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::GetSelectedRegion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 50 · prototype

```
EMetaHumanCharacterAccentRegion SMetaHumanCharacterEditorAccentRegionsPanel::GetSelectedRegion() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493004)

Комментарий исходника

```
Gets the currently selected Accent Region.
```

<a id="sym-493012"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::MakeAccentRegionsCanvas

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 54 · prototype

```
void SMetaHumanCharacterEditorAccentRegionsPanel::MakeAccentRegionsCanvas(const TArray<FMetaHumanCharacterEditorAccentRegionInfo> AccentRegionsInfos)
```

[Разбор связанной реализации](symbols-0494.md#sym-493005)

Комментарий исходника

```
Makes the Accent Regions main canvas widget.
```

<a id="sym-493013"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::CreateAccentRegionsInfoArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 57 · prototype

```
TArray<FMetaHumanCharacterEditorAccentRegionInfo> SMetaHumanCharacterEditorAccentRegionsPanel::CreateAccentRegionsInfoArray() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493006)

Комментарий исходника

```
Creates the array of Accent Regions info used to correctly create the widget.
```

<a id="sym-493014"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::IsRegionSelected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 60 · prototype

```
ECheckBoxState SMetaHumanCharacterEditorAccentRegionsPanel::IsRegionSelected(EMetaHumanCharacterAccentRegion InRegion) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493007)

Комментарий исходника

```
Gets the check box state which tells if a specific Accent Region is selected or not.
```

<a id="sym-493015"></a>

## SMetaHumanCharacterEditorAccentRegionsPanel::OnRegionCheckedStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAccentRegionsPanel.h, строка 63 · prototype

```
void SMetaHumanCharacterEditorAccentRegionsPanel::OnRegionCheckedStateChanged(ECheckBoxState InState,EMetaHumanCharacterAccentRegion InRegion)
```

[Разбор связанной реализации](symbols-0494.md#sym-493008)

Комментарий исходника

```
Called when the check box state of a specific Accent Region has been changed.
```

<a id="sym-493016"></a>

## FMetaHumanCharacterAssetViewStatus::FMetaHumanCharacterAssetViewStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 63 · function

```
FMetaHumanCharacterAssetViewStatus::FMetaHumanCharacterAssetViewStatus()
```

AST · строки 63–67

```
64 Инициализирует — : Label(TEXT("")) , SlotLabel(TEXT(""))
66 Пустое тело функции.
```

<a id="sym-493017"></a>

## FMetaHumanCharacterAssetViewItem::FMetaHumanCharacterAssetViewItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 69 · function

```
FMetaHumanCharacterAssetViewItem::FMetaHumanCharacterAssetViewItem(const FAssetData & InAssetData,const FName & InSlotName,const FMetaHumanPaletteItemKey & InPaletteItemKey,TSharedPtr<FAssetThumbnailPool> InAssetThumbnailPool,bool bInIsValid)
```

AST · строки 69–89

```
74 Инициализирует — : AssetData(InAssetData) , SlotName(InSlotName) , PaletteItemKey(InPaletteItemKey) , bIsValid(bInIsValid)
79 Если (InAssetThumbnailPool)
81   Записывает в Thumbnail значение MakeShared<FAssetThumbnail>( AssetData, UE::MetaHuman::Private::ThumbnailSize, UE::MetaHuman::Private::ThumbnailSize, InAssetThumbnailPool)
87   Вызывает Thumbnail->SetRealTime(true)
```

<a id="sym-493018"></a>

## FMetaHumanCharacterAssetViewItem::~FMetaHumanCharacterAssetViewItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 91 · function

```
FMetaHumanCharacterAssetViewItem::~FMetaHumanCharacterAssetViewItem()
```

AST · строки 91–98

```
93 Если (ThumbnailImageOverride.IsValid())
95   Вызывает ThumbnailImageOverride.Reset()
96   Записывает в ThumbnailImageOverride значение nullptr
```

<a id="sym-493019"></a>

## FMetaHumanCharacterAssetViewItemDragDropOp::New

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 100 · function

```
TSharedRef<FMetaHumanCharacterAssetViewItemDragDropOp> FMetaHumanCharacterAssetViewItemDragDropOp::New(FAssetData AssetData,UActorFactory * ActorFactory,TSharedPtr<FMetaHumanCharacterAssetViewItem> AssetItem)
```

AST · строки 100–109

```
103 Объявляет — TSharedRef<FMetaHumanCharacterAssetViewItemDragDropOp> Operation = MakeShareable(new FMetaHumanCharacterAssetViewItemDragDropOp);
104 Вызывает Operation->Init({ AssetData }, TArray<FString>(), ActorFactory)
105 Записывает в Operation->AssetItem значение AssetItem
106 Вызывает Operation->Construct()
108 Возвращает Operation
```

<a id="sym-493020"></a>

## SMetaHumanCharacterAssetViewItem::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 111 · function

```
void SMetaHumanCharacterAssetViewItem::Construct(const FArguments & InArgs)
```

AST · строки 111–342

```
113 Записывает в bShowThumbnailType значение InArgs._ShowThumbnailType
115 Записывает в AssetThumbnail значение InArgs._AssetThumbnail
116 Записывает в AssetItem значение InArgs._AssetItem
118 Записывает в IsSelected значение InArgs._IsSelected
119 Записывает в IsChecked значение InArgs._IsChecked
120 Записывает в IsAvailable значение InArgs._IsAvailable
121 Записывает в IsActive значение InArgs._IsActive
123 Записывает в OnOverrideThumbnailNameDelegate значение InArgs._OnOverrideThumbnailName
124 Записывает в OnOverrideThumbnailDelegate значение InArgs._OnOverrideThumbnail
125 Записывает в OnDeletedDelegate значение InArgs._OnDeleted
126 Записывает в CanDeleteDelegate значение InArgs._CanDelete
127 Записывает в OnDeletedFolderDelegate значение InArgs._OnDeletedFolder
128 Записывает в CanDeleteFolderDelegate значение InArgs._CanDeleteFolder
129 Записывает в OnApplyHeadOnlyDelegate значение InArgs._OnApplyHeadOnly
130 Записывает в OnApplyBodyOnlyDelegate значение InArgs._OnApplyBodyOnly
132 Записывает в Thumbnail значение GenerateThumbnailWidget()
134 Объявляет — using namespace UE::MetaHuman::Private;
136 Объявляет — constexpr float AssetViewWidgetsBorderPadding = 4.f;
137 Объявляет — constexpr float AssetViewWidgetsShadowPadding = 5.f;
138 Объявляет — constexpr float AssetViewWidgetsNameWidgetPadding = 8.f;
139 Объявляет — constexpr float MaxHeightNameArea = 128.f;
140 Объявляет — constexpr FLinearColor StateOverlayBorderColor = FLinearColor(0.015f, 0.015f, 0.015f, .8f);
142 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
143 Объявляет — const TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetItem->AssetData.GetClass()).Pin();
144 Объявляет — FLinearColor AssetColor = FLinearColor::White;
145 Если (AssetTypeActions.IsValid())
147   Записывает в AssetColor значение AssetTypeActions->GetTypeColor()
150 Операция — ChildSlot .Padding(FMargin(0.0f, 0.0f, AssetViewWidgetsShadowPadding, AssetViewWidgetsShadowPadding)) [ // Drop shadow border SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, AssetViewWidgetsShadowPadding, AssetViewWidgetsShadowPadding)) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Padding(0) .BorderImage(this, &SMetaHumanCharacterAssetViewItem::GetNameAreaBackgroundImage) .ToolTipText(this, &SMetaHumanCharacterAssetViewItem::GetThumbnailName) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // The remainder of the space is reserved for the name. SNew(SBox) .WidthOverride(ThumbnailSize) .HeightOverride(ThumbnailSize) .Padding(TileThumbnailPadding) [ SNew(SOverlay) // The actual thumbnail +SOverlay::Slot() .Padding(1.f) [ Thumbnail.ToSharedRef() ] // Asset Color +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(AssetColor) .Padding(FMargin(0.f, 2.f, 0.f, 0.f)) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetAssetColorVisibility) ] // Extra state + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(SBox) .MaxDesiredHeight(22.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 4.f) [ SNew(SBorder) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Rounded.WhiteBrush"))) .BorderBackgroundColor(StateOverlayBorderColor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetStatesOverlayBorderVisibility) [ SNew(SHorizontalBox) // Dirty state icon +SHorizontalBox::Slot() .Padding(1.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(14.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ContentDirty")) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetDirtyIconVisibility) ] ] // Supported state icon + SHorizontalBox::Slot() .Padding(1.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ContentSupported")) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetAvailableIconVisibility) ] ] // Checked state icon + SHorizontalBox::Slot() .Padding(1.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(14.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ContentChecked")) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetCheckedIconVisibility) ] ] // Active state icon + SHorizontalBox::Slot() .Padding(1.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ContentActive")) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetActiveIconVisibility) ] ] ] ] ] // Thumbnail type check box + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SOverlay) .Visibility(this, &SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckBoxVisibility) + SOverlay::Slot() [ SNew(SBox) .WidthOverride(22.f) .HeightOverride(22.f) .Padding(0.f, 2.f, 2.f, 0.f) [ SNew(SCheckBox) .IsChecked(this, &SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckState) .OnCheckStateChanged(this, &SMetaHumanCharacterAssetViewItem::OnThumbnailTypeCheckStateChanged) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .ToolTipText(LOCTEXT("MetaHumanAssetViewsPanel_ThumbnailTypeCheckBox_Tooltip", "Click on the head icon to toggle visualization of the head on the thumbnail on or off.")) .UncheckedImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.DefaultBrush")) .Type(ESlateCheckBoxType::ToggleButton) ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 1.f, .5f, 0.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ThumbnailType")) .DesiredSizeOverride(FVector2D(16.f, 18.f)) .Visibility(EVisibility::HitTestInvisible) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(AssetViewWidgetsNameWidgetPadding, AssetViewWidgetsNameWidgetPadding, 0.0f, 0.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .HeightOverride(TileTextSize) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ContentBrowser.AssetTileViewNameFont")) .Text(this, &SMetaHumanCharacterAssetViewItem::GetThumbnailName) .OverflowPolicy(ETextOverflowPolicy::MultilineEllipsis) .ColorAndOpacity(this, &SMetaHumanCharacterAssetViewItem::GetNameAreaTextColor) ] ] ] ] ] ]
```

<a id="sym-493021"></a>

## SMetaHumanCharacterAssetViewItem::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 344 · function

```
FReply SMetaHumanCharacterAssetViewItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 344–357

```
346 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
348   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
349   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GenerateAssetItemContextMenu(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
353   Возвращает FReply::Handled()
356 Возвращает FReply::Unhandled()
```

<a id="sym-493022"></a>

## SMetaHumanCharacterAssetViewItem::OnDragDetected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 359 · function

```
FReply SMetaHumanCharacterAssetViewItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 359–367

```
361 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
363   Записывает в bDraggedOver значение true
366 Возвращает FReply::Unhandled()
```

<a id="sym-493023"></a>

## SMetaHumanCharacterAssetViewItem::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 369 · function

```
void SMetaHumanCharacterAssetViewItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDraggedOver из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–372

```
371 Записывает в bDraggedOver значение false
```

<a id="sym-493024"></a>

## SMetaHumanCharacterAssetViewItem::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 374 · function

```
void SMetaHumanCharacterAssetViewItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDraggedOver из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 374–377

```
376 Записывает в bDraggedOver значение false
```

<a id="sym-493025"></a>

## SMetaHumanCharacterAssetViewItem::OnDragOver

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 379 · function

```
FReply SMetaHumanCharacterAssetViewItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 379–383

```
381 Записывает в bDraggedOver значение true
382 Возвращает FReply::Handled()
```

<a id="sym-493026"></a>

## SMetaHumanCharacterAssetViewItem::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 385 · function

```
FReply SMetaHumanCharacterAssetViewItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 385–393

```
387 Если (bDraggedOver)
389   Записывает в bDraggedOver значение false
392 Возвращает FReply::Unhandled()
```

<a id="sym-493027"></a>

## SMetaHumanCharacterAssetViewItem::GenerateThumbnailWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 395 · function

```
TSharedRef<SWidget> SMetaHumanCharacterAssetViewItem::GenerateThumbnailWidget()
```

AST · строки 395–460

```
397 Объявляет — constexpr FLinearColor ThumbnailBackgrounColor = FLinearColor(0.01f, 0.01f, 0.01f, 1.f);
398 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNew(SBorder) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Rounded.WhiteBrush"))) .BorderBackgroundColor(ThumbnailBackgrounColor) .Padding(-1.f, -1.f, -1.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetDefaultBrush()) ];
408 Если (!AssetItem.IsValid() || !AssetThumbnail.IsValid())
410   Возвращает ThumbnailWidget.ToSharedRef()
413 Вызывает OnOverrideThumbnailDelegate.ExecuteIfBound(AssetItem)
415 Если (AssetItem->ThumbnailImageOverride.IsValid() && AssetItem->AssetData.IsValid())
417   Записывает в ThumbnailWidget значение SNew(SOverlay) // Thumbnail image section + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Rounded.WhiteBrush"))) .BorderBackgroundColor(ThumbnailBackgrounColor) .Padding(-1.f, -1.f, -1.f, 0.f) [ SNew(SImage) .Image(this, &SMetaHumanCharacterAssetViewItem::GetThumbnailImageOverrideBrush) ] ]
433 Иначе
435   Объявляет — FAssetThumbnailConfig ThumbnailConfig;
436   Записывает в ThumbnailConfig.bAllowFadeIn значение true
437   Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение false
438   Записывает в ThumbnailConfig.AllowAssetSpecificThumbnailOverlay значение true
439   Записывает в ThumbnailConfig.ShowAssetColor значение true
440   Записывает в ThumbnailConfig.AllowAssetStatusThumbnailOverlay значение true
441   Записывает в ThumbnailConfig.AssetBorderImageOverride значение TAttribute<const FSlateBrush*>::CreateSP(this, &SMetaHumanCharacterAssetViewItem::GetAssetAreaOverlayBackgroundImage)
443   Записывает в ThumbnailWidget значение SNew(SBorder) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Rounded.WhiteBrush"))) .BorderBackgroundColor(ThumbnailBackgrounColor) .Padding(-1.f, -1.f, -1.f, 0.f) [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ]
453   Если (const TSharedPtr<IToolTip>& ThumbnailTooltip = ThumbnailWidget->GetToolTip())
455     Вызывает SetToolTip(ThumbnailTooltip)
459 Возвращает ThumbnailWidget.ToSharedRef()
```

<a id="sym-493028"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 462 · function

```
TSharedRef<SWidget> SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu()
```

AST · строки 462–536

```
464 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
465 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
467 Вызывает MenuBuilder.BeginSection("OptionsSection", LOCTEXT("OptionsSection", "Options"))
469 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("AssetViewItem_RemoveAsset_Label", "Remove Asset"), LOCTEXT("AssetViewItem_RemoveAsset_Tooltip", "Removes this asset"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this]() { OnDeletedDelegate.ExecuteIfBound(AssetItem); }), FCanExecuteAction::CreateLambda([this]() { if (CanDeleteDelegate.IsBound()) { return CanDeleteDelegate.Execute(AssetItem); } return false; }) ), NAME_None, EUserInterfaceActionType::Button )
494 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("AssetViewsView_RemoveFolder_Label", "Remove Folder"), LOCTEXT("AssetViewsView_RemoveFolder_Tooltip", "Remove this folder from the Project Settings monitored paths"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this]() { OnDeletedFolderDelegate.ExecuteIfBound(AssetItem); }), FCanExecuteAction::CreateLambda([this]() { if (CanDeleteFolderDelegate.IsBound()) { return CanDeleteFolderDelegate.Execute(AssetItem); } return false; }) ), NAME_None, EUserInterfaceActionType::Button )
519 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AssetViewItem_ApplyHeadOnly_Label", "Apply Head Only"), LOCTEXT("AssetViewItem_ApplyHeadOnly_Tooltip", "Apply only the head part of this preset"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanCharacterAssetViewItem::OnApplyHeadOnlyClicked)) )
526 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AssetViewItem_ApplyBodyOnly_Label", "Apply Body Only"), LOCTEXT("AssetViewItem_ApplyBodyOnly_Tooltip", "Apply only the body part of this preset"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanCharacterAssetViewItem::OnApplyBodyOnlyClicked)) )
533 Вызывает MenuBuilder.EndSection()
535 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-493029"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 477 · function

```
SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70102()
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [this]
478 Вызывает OnDeletedDelegate.ExecuteIfBound(AssetItem)
```

<a id="sym-493030"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 481 · function

```
SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70202()
```

Лямбда AST · строки 481–488

```
480 Захват лямбды — [this]
482 Если (CanDeleteDelegate.IsBound())
484   Возвращает CanDeleteDelegate.Execute(AssetItem)
487 Возвращает false
```

<a id="sym-493031"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 502 · function

```
SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70302()
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [this]
503 Вызывает OnDeletedFolderDelegate.ExecuteIfBound(AssetItem)
```

<a id="sym-493032"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 506 · function

```
SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu::__anoncc510bb70402()
```

Лямбда AST · строки 506–513

```
505 Захват лямбды — [this]
507 Если (CanDeleteFolderDelegate.IsBound())
509   Возвращает CanDeleteFolderDelegate.Execute(AssetItem)
512 Возвращает false
```

<a id="sym-493033"></a>

## SMetaHumanCharacterAssetViewItem::OnApplyHeadOnlyClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 538 · function

```
void SMetaHumanCharacterAssetViewItem::OnApplyHeadOnlyClicked()
```

Передаёт управление OnApplyHeadOnlyDelegate.ExecuteIfBound с аргументами AssetItem. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает OnApplyHeadOnlyDelegate.ExecuteIfBound(AssetItem)
```

<a id="sym-493034"></a>

## SMetaHumanCharacterAssetViewItem::OnApplyBodyOnlyClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 543 · function

```
void SMetaHumanCharacterAssetViewItem::OnApplyBodyOnlyClicked()
```

Передаёт управление OnApplyBodyOnlyDelegate.ExecuteIfBound с аргументами AssetItem. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает OnApplyBodyOnlyDelegate.ExecuteIfBound(AssetItem)
```

<a id="sym-493035"></a>

## SMetaHumanCharacterAssetViewItem::GetAssetAreaOverlayBackgroundImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 548 · function

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetAssetAreaOverlayBackgroundImage() const
```

AST · строки 548–572

```
550 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
551 Объявляет — const bool bIsHoveredOrDraggedOver = IsHovered() || bDraggedOver || (Thumbnail.IsValid() && Thumbnail->IsHovered());
552 Если (bIsSelected && bIsHoveredOrDraggedOver)
554   Объявляет — static const FLazyName SelectedHover("ContentBrowser.AssetTileItem.AssetBorderSelectedHoverBackground");
555   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
557 Иначе
557   Если (bIsSelected)
559     Объявляет — static const FLazyName Selected("ContentBrowser.AssetTileItem.AssetBorderSelectedBackground");
560     Возвращает FAppStyle::Get().GetBrush(Selected)
562   Иначе
562     Если (bIsHoveredOrDraggedOver)
564       Объявляет — static const FLazyName Hovered("ContentBrowser.AssetTileItem.AssetBorderHoverBackground");
565       Возвращает FAppStyle::Get().GetBrush(Hovered)
567     Иначе
569       Объявляет — static const FLazyName Normal("AssetThumbnail.AssetBorder");
570       Возвращает FAppStyle::Get().GetBrush(Normal)
```

<a id="sym-493036"></a>

## SMetaHumanCharacterAssetViewItem::GetNameAreaBackgroundImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 574 · function

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetNameAreaBackgroundImage() const
```

AST · строки 574–599

```
576 Объявляет — const FName SelectedHover = "ContentBrowser.AssetTileItem.AssetContentSelectedHoverBackground";
577 Объявляет — const FName Selected = "ContentBrowser.AssetTileItem.AssetContentSelectedBackground";
578 Объявляет — const FName Hovered = "ContentBrowser.AssetTileItem.AssetContentHoverBackground";
579 Объявляет — const FName Normal = "ContentBrowser.AssetTileItem.AssetContent";
581 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
582 Объявляет — const bool bIsHoveredOrDraggedOver = IsHovered() || bDraggedOver || (Thumbnail.IsValid() && Thumbnail->IsHovered());
583 Если (bIsSelected && bIsHoveredOrDraggedOver)
585   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
587 Иначе
587   Если (bIsSelected)
589     Возвращает FAppStyle::Get().GetBrush(Selected)
591   Иначе
591     Если (bIsHoveredOrDraggedOver)
593       Возвращает FAppStyle::Get().GetBrush(Hovered)
595     Иначе
597       Возвращает FAppStyle::Get().GetBrush(Normal)
```

<a id="sym-493037"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailImageOverrideBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 601 · function

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetThumbnailImageOverrideBrush() const
```

AST · строки 601–609

```
603 Если (AssetItem.IsValid() && AssetItem->ThumbnailImageOverride.IsValid() && AssetItem->AssetData.IsValid())
605   Возвращает AssetItem->ThumbnailImageOverride->GetSlateBrush()
608 Возвращает FAppStyle::GetDefaultBrush()
```

<a id="sym-493038"></a>

## SMetaHumanCharacterAssetViewItem::GetNameAreaTextColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 611 · function

```
FSlateColor SMetaHumanCharacterAssetViewItem::GetNameAreaTextColor() const
```

AST · строки 611–621

```
613 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
614 Объявляет — const bool bIsHoveredOrDraggedOver = IsHovered() || bDraggedOver || (Thumbnail.IsValid() && Thumbnail->IsHovered());
615 Если (bIsSelected || bIsHoveredOrDraggedOver)
617   Возвращает FStyleColors::White
620 Возвращает FSlateColor::UseForeground()
```

<a id="sym-493039"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 623 · function

```
FText SMetaHumanCharacterAssetViewItem::GetThumbnailName() const
```

AST · строки 623–636

```
625 Объявляет — FText ThumbnailName = FText::FromName(AssetItem->AssetData.AssetName);
626 Если (OnOverrideThumbnailNameDelegate.IsBound())
628   Объявляет — FText NameFromProperty = OnOverrideThumbnailNameDelegate.Execute(AssetItem);
629   Если (!NameFromProperty.IsEmpty())
631     Записывает в ThumbnailName значение NameFromProperty
635 Возвращает ThumbnailName
```

<a id="sym-493040"></a>

## SMetaHumanCharacterAssetViewItem::IsItemDirty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 638 · function

```
bool SMetaHumanCharacterAssetViewItem::IsItemDirty() const
```

AST · строки 638–652

```
640 Объявляет — TArray<UPackage*> DirtyPackages;
641 Вызывает UEditorLoadingAndSavingUtils::GetDirtyContentPackages(DirtyPackages)
643 Перебор — for (UPackage* Package : DirtyPackages)
645   Если (Package && Package->GetName() == AssetItem->AssetData.PackageName)
647     Возвращает Package->IsDirty()
651 Возвращает false
```

<a id="sym-493041"></a>

## SMetaHumanCharacterAssetViewItem::IsItemChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 654 · function

```
bool SMetaHumanCharacterAssetViewItem::IsItemChecked() const
```

AST · строки 654–657

```
656 Возвращает IsChecked.IsBound() && IsChecked.Execute(AssetItem)
```

<a id="sym-493042"></a>

## SMetaHumanCharacterAssetViewItem::IsItemAvailable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 659 · function

```
bool SMetaHumanCharacterAssetViewItem::IsItemAvailable() const
```

AST · строки 659–668

```
661 Объявляет — bool bIsAvailable = true;
662 Если (IsAvailable.IsBound())
664   Записывает в bIsAvailable значение IsAvailable.Execute(AssetItem)
667 Возвращает bIsAvailable
```

<a id="sym-493043"></a>

## SMetaHumanCharacterAssetViewItem::IsItemActive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 670 · function

```
bool SMetaHumanCharacterAssetViewItem::IsItemActive() const
```

AST · строки 670–673

```
672 Возвращает IsActive.IsBound() && IsActive.Execute(AssetItem)
```

<a id="sym-493044"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 675 · function

```
ECheckBoxState SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckState() const
```

AST · строки 675–678

```
677 Возвращает AssetItem.IsValid() && AssetItem->ThumbnailType == EMetaHumanCharacterThumbnailCameraPosition::Face ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-493045"></a>

## SMetaHumanCharacterAssetViewItem::OnThumbnailTypeCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 680 · function

```
void SMetaHumanCharacterAssetViewItem::OnThumbnailTypeCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 680–687

```
682 Если (AssetItem.IsValid() && AssetItem->AssetData.IsValid())
684   Записывает в AssetItem->ThumbnailType значение NewState == ECheckBoxState::Checked ? EMetaHumanCharacterThumbnailCameraPosition::Face : EMetaHumanCharacterThumbnailCameraPosition::Body
685   Вызывает OnOverrideThumbnailDelegate.ExecuteIfBound(AssetItem)
```

<a id="sym-493046"></a>

## SMetaHumanCharacterAssetViewItem::GetAssetColorVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 689 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetAssetColorVisibility() const
```

AST · строки 689–697

```
691 Объявляет — const bool bIsVisible = OnOverrideThumbnailDelegate.IsBound() && AssetItem.IsValid() && AssetItem->ThumbnailImageOverride.IsValid();
696 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493047"></a>

## SMetaHumanCharacterAssetViewItem::GetDirtyIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 699 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetDirtyIconVisibility() const
```

AST · строки 699–702

```
701 Возвращает IsItemDirty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493048"></a>

## SMetaHumanCharacterAssetViewItem::GetCheckedIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 704 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetCheckedIconVisibility() const
```

AST · строки 704–707

```
706 Возвращает IsItemChecked() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493049"></a>

## SMetaHumanCharacterAssetViewItem::GetAvailableIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 709 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetAvailableIconVisibility() const
```

AST · строки 709–712

```
711 Возвращает IsItemAvailable() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-493050"></a>

## SMetaHumanCharacterAssetViewItem::GetActiveIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 714 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetActiveIconVisibility() const
```

AST · строки 714–717

```
716 Возвращает IsItemActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493051"></a>

## SMetaHumanCharacterAssetViewItem::GetStatesOverlayBorderVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 719 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetStatesOverlayBorderVisibility() const
```

AST · строки 719–728

```
721 Объявляет — const bool bIsVisible = IsItemDirty() || IsItemChecked() || !IsItemAvailable() || IsItemActive();
727 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-493052"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 730 · function

```
EVisibility SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckBoxVisibility() const
```

Выбирает возвращаемое выражение по условию bShowThumbnailType. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 730–733

```
732 Возвращает bShowThumbnailType ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493053"></a>

## SMetaHumanCharacterEditorAssetsView::SMetaHumanCharacterEditorAssetsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 735 · function

```
SMetaHumanCharacterEditorAssetsView::SMetaHumanCharacterEditorAssetsView()
```

AST · строки 735–738

```
736 Инициализирует — : ListItems(MakeShared<UE::Slate::Containers::TObservableArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>>>())
737 Пустое тело функции.
```

<a id="sym-493054"></a>

## SMetaHumanCharacterEditorAssetsView::~SMetaHumanCharacterEditorAssetsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 740 · function

```
SMetaHumanCharacterEditorAssetsView::~SMetaHumanCharacterEditorAssetsView()
```

AST · строки 740–746

```
742 Перебор — for (const FMetaHumanCharacterAssetsSection& Section : Sections)
744   Вызывает FMetaHumanCharacterAssetObserver::Get().UnsubscribeFromObserver(Section.SlotName, SubscriberHandle)
```

<a id="sym-493055"></a>

## SMetaHumanCharacterEditorAssetsView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 748 · function

```
void SMetaHumanCharacterEditorAssetsView::Construct(const FArguments & InArgs)
```

AST · строки 748–873

```
750 Объявляет — using namespace UE::MetaHuman::Private;
752 Записывает в Sections значение InArgs._Sections
753 Записывает в SelectionMode значение InArgs._SelectionMode
754 Записывает в ExcludedObjects значение InArgs._ExcludedObjects
755 Записывает в SlotName значение InArgs._SlotName
756 Записывает в Label значение InArgs._Label
757 Записывает в MaxHeight значение InArgs._MaxHeight
759 Записывает в AssetViewToolPanel значение InArgs._AssetViewToolPanel
760 Записывает в SlotToolPanel значение InArgs._SlotToolPanel
762 Записывает в bAutoHeight значение InArgs._AutoHeight
763 Записывает в bAllowDragging значение InArgs._AllowDragging
764 Записывает в bAllowDropping значение InArgs._AllowDropping
765 Записывает в bShowThumbnailType значение InArgs._ShowThumbnailType
766 Записывает в bHasVirtualFolder значение InArgs._HasVirtualFolder
768 Записывает в OnOverrideThumbnailDelegate значение InArgs._OnOverrideThumbnail
769 Записывает в OnOverrideThumbnailNameDelegate значение InArgs._OnOverrideThumbnailName
770 Записывает в OnProcessDroppedItemDelegate значение InArgs._OnProcessDroppedItem
771 Записывает в OnProcessDroppedFoldersDelegate значение InArgs._OnProcessDroppedFolders
772 Записывает в OnPopulateItemsDelegate значение InArgs._OnPopulateItems
773 Записывает в OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
774 Записывает в OnItemActivatedDelegate значение InArgs._OnItemActivated
775 Записывает в OnItemDeletedDelegate значение InArgs._OnItemDeleted
776 Записывает в CanDeleteItemDelegate значение InArgs._CanDeleteItem
777 Записывает в OnFolderDeletedDelegate значение InArgs._OnFolderDeleted
778 Записывает в CanDeleteFolderDelegate значение InArgs._CanDeleteFolder
779 Записывает в OnHandleVirtualItemDelegate значение InArgs._OnHadleVirtualItem
781 Записывает в IsItemCompatible значение InArgs._IsItemCompatible
782 Записывает в IsItemChecked значение InArgs._IsItemChecked
783 Записывает в IsItemAvailable значение InArgs._IsItemAvailable
784 Записывает в IsItemActive значение InArgs._IsItemActive
785 Записывает в OnItemApplyHeadOnlyDelegate значение InArgs._OnItemApplyHeadOnly
786 Записывает в OnItemApplyBodyOnlyDelegate значение InArgs._OnItemApplyBodyOnly
788 Записывает в AssetThumbnailPool значение MakeShared<FAssetThumbnailPool>(ThumbnailPoolSize)
790 Перебор — for (const FMetaHumanCharacterAssetsSection& Section : Sections)
792   Если (Section.bPureVirtual)
794     Переходит к следующей итерации — continue;
797   Вызывает FMetaHumanCharacterAssetObserver::Get().StartObserving(FName(Section.ContentDirectoryToMonitor.Path))
798   Записывает в SubscriberHandle значение FMetaHumanCharacterAssetObserver::Get().SubscribeToObserver( FName(Section.ContentDirectoryToMonitor.Path), FOnObservedDirectoryChanged::CreateSPLambda(this, [this](const FMetaHumanObserverChanges& InChanges) { PopulateListItems(InChanges); }))
807 Объявляет — TSharedPtr<SVerticalBox> ContainerBox;
809 Операция — ChildSlot [ SAssignNew(ContainerBox, SVerticalBox) +SVerticalBox::Slot() .MinHeight(40.f) [ SNew(SBox) [ SAssignNew(TileView, STileView<TSharedPtr<FMetaHumanCharacterAssetViewItem>>) .SelectionMode(SelectionMode) .ListItemsSource(ListItems) .ItemWidth(TileSize) .ItemHeight(TileSize + TileTextSize) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile(this, &SMetaHumanCharacterEditorAssetsView::OnGenerateTile) .OnMouseButtonDoubleClick(OnItemActivatedDelegate) .OnSelectionChanged(OnSelectionChangedDelegate) .Visibility_Lambda([this, InArgs]() { const bool bIsVisible = InArgs._Visibility.IsBound() && InArgs._Visibility.Get() == EVisibility::Visible && !ListItems.Get().IsEmpty(); return bIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(4.f) .AutoHeight() [ SNew(SBox) .MinDesiredHeight(40.f) .Visibility(this, &SMetaHumanCharacterEditorAssetsView::GetDroppingAreaVisibility) .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("DragAssetHint", "Drag a Folder or compatible Asset here.")) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) .ColorAndOpacity(FStyleColors::AccentGray) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ] ]
859 Если (ContainerBox.IsValid())
861   Объявляет — SVerticalBox::FSlot& Slot = ContainerBox->GetSlot(0);
862   Если (bAutoHeight)
864     Вызывает Slot.SetAutoHeight()
866   Иначе
868     Вызывает Slot.SetMaxHeight(MaxHeight)
872 Вызывает PopulateListItems({})
```

<a id="sym-493056"></a>

## SMetaHumanCharacterEditorAssetsView::Construct::__anoncc510bb70502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 802 · function

```
SMetaHumanCharacterEditorAssetsView::Construct::__anoncc510bb70502(const FMetaHumanObserverChanges& InChanges)
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [this]
803 Вызывает PopulateListItems(InChanges)
```

<a id="sym-493057"></a>

## SMetaHumanCharacterEditorAssetsView::Construct::__anoncc510bb70602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 828 · function

```
SMetaHumanCharacterEditorAssetsView::Construct::__anoncc510bb70602()
```

Лямбда AST · строки 828–835

```
827 Захват лямбды — [this, InArgs]
829 Объявляет — const bool bIsVisible = InArgs._Visibility.IsBound() && InArgs._Visibility.Get() == EVisibility::Visible && !ListItems.Get().IsEmpty();
834 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493058"></a>

## SMetaHumanCharacterEditorAssetsView::GetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 875 · function

```
float SMetaHumanCharacterEditorAssetsView::GetScrollOffset() const
```

AST · строки 875–878

```
877 Возвращает TileView.IsValid() ? TileView->GetScrollOffset() : 0.f
```

<a id="sym-493059"></a>

## SMetaHumanCharacterEditorAssetsView::SetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 880 · function

```
void SMetaHumanCharacterEditorAssetsView::SetScrollOffset(float InScrollOffset)
```

AST · строки 880–886

```
882 Если (TileView.IsValid())
884   Вызывает TileView->SetScrollOffset(InScrollOffset)
```

<a id="sym-493060"></a>

## SMetaHumanCharacterEditorAssetsView::IsExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 888 · function

```
bool SMetaHumanCharacterEditorAssetsView::IsExpanded() const
```

AST · строки 888–898

```
890 Объявляет — bool bIsExpanded = false;
891 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorToolPanel> ToolPanel = StaticCastSharedPtr<SMetaHumanCharacterEditorToolPanel>(AssetViewToolPanel.Pin());
892 Если (ToolPanel.IsValid() && ToolPanel->GetType() == SMetaHumanCharacterEditorToolPanel::StaticWidgetClass().GetWidgetType())
894   Записывает в bIsExpanded значение ToolPanel->IsExpanded()
897 Возвращает bIsExpanded
```

<a id="sym-493061"></a>

## SMetaHumanCharacterEditorAssetsView::SetExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 900 · function

```
void SMetaHumanCharacterEditorAssetsView::SetExpanded(bool bExpand)
```

AST · строки 900–907

```
902 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorToolPanel> ToolPanel = StaticCastSharedPtr<SMetaHumanCharacterEditorToolPanel>(AssetViewToolPanel.Pin());
903 Если (ToolPanel.IsValid() && ToolPanel->GetType() == SMetaHumanCharacterEditorToolPanel::StaticWidgetClass().GetWidgetType())
905   Вызывает ToolPanel->SetExpanded(bExpand)
```

<a id="sym-493062"></a>

## SMetaHumanCharacterEditorAssetsView::IsSlotExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 909 · function

```
bool SMetaHumanCharacterEditorAssetsView::IsSlotExpanded() const
```

AST · строки 909–919

```
911 Объявляет — bool bIsExpanded = false;
912 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorToolPanel> ToolPanel = StaticCastSharedPtr<SMetaHumanCharacterEditorToolPanel>(SlotToolPanel.Pin());
913 Если (ToolPanel.IsValid() && ToolPanel->GetType() == SMetaHumanCharacterEditorToolPanel::StaticWidgetClass().GetWidgetType())
915   Записывает в bIsExpanded значение ToolPanel->IsExpanded()
918 Возвращает bIsExpanded
```

<a id="sym-493063"></a>

## SMetaHumanCharacterEditorAssetsView::SetSlotExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 921 · function

```
void SMetaHumanCharacterEditorAssetsView::SetSlotExpanded(bool bExpand)
```

AST · строки 921–928

```
923 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorToolPanel> ToolPanel = StaticCastSharedPtr<SMetaHumanCharacterEditorToolPanel>(SlotToolPanel.Pin());
924 Если (ToolPanel.IsValid() && ToolPanel->GetType() == SMetaHumanCharacterEditorToolPanel::StaticWidgetClass().GetWidgetType())
926   Вызывает ToolPanel->SetExpanded(bExpand)
```

<a id="sym-493064"></a>

## SMetaHumanCharacterEditorAssetsView::PopulateListItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 930 · function

```
void SMetaHumanCharacterEditorAssetsView::PopulateListItems(const FMetaHumanObserverChanges & InChanges)
```

AST · строки 930–966

```
932 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
933 Если (OnPopulateItemsDelegate.IsBound())
935   Перебор — for (const FMetaHumanCharacterAssetsSection& Section : Sections)
937     Вызывает Items.Append(OnPopulateItemsDelegate.Execute(Section, InChanges))
941 Вызывает ListItems->Reset(Items.Num())
942 Перебор — for (const FMetaHumanCharacterAssetViewItem& Item : Items)
944   Если (Item.AssetData.PackageName == FName(*GetTransientPackage()->GetName()))
946     Переходит к следующей итерации — continue;
950   Объявляет — const FSoftObjectPath AssetPath = Item.AssetData.GetSoftObjectPath();
951   Объявляет — const bool bIsAlreadyContained = ListItems->ContainsByPredicate( [AssetPath](const TSharedPtr<FMetaHumanCharacterAssetViewItem>& ItemPtr) { return ItemPtr.IsValid() && ItemPtr->AssetData.GetSoftObjectPath() == AssetPath; }) > 0;
957   Если (!bIsAlreadyContained)
959     Объявляет — const TSharedRef<FMetaHumanCharacterAssetViewItem> AssetItem = MakeShared<FMetaHumanCharacterAssetViewItem>(Item.AssetData, Item.SlotName, Item.PaletteItemKey, AssetThumbnailPool, Item.bIsValid);
960     Если (IsAssetFiltered(AssetItem))
962       Вызывает ListItems->Add(AssetItem)
```

<a id="sym-493065"></a>

## SMetaHumanCharacterEditorAssetsView::PopulateListItems::__anoncc510bb70702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 953 · function

```
SMetaHumanCharacterEditorAssetsView::PopulateListItems::__anoncc510bb70702(const TSharedPtr<FMetaHumanCharacterAssetViewItem>& ItemPtr)
```

Лямбда AST · строки 953–955

```
952 Захват лямбды — [AssetPath]
954 Возвращает ItemPtr.IsValid() && ItemPtr->AssetData.GetSoftObjectPath() == AssetPath
```

<a id="sym-493066"></a>

## SMetaHumanCharacterEditorAssetsView::SetFilter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 968 · function

```
void SMetaHumanCharacterEditorAssetsView::SetFilter(const FText & InNewSearchText)
```

AST · строки 968–980

```
970 Если (InNewSearchText.IsEmptyOrWhitespace())
972   Вызывает SearchText.Empty()
974 Иначе
976   Записывает в SearchText значение InNewSearchText.ToString()
979 Вызывает PopulateListItems({})
```

<a id="sym-493067"></a>

## SMetaHumanCharacterEditorAssetsView::SetItemSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 982 · function

```
void SMetaHumanCharacterEditorAssetsView::SetItemSelection(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem,bool bSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 982–988

```
984 Если (InItem.IsValid() && TileView.IsValid())
986   Вызывает TileView->SetItemSelection(InItem, bSelected, SelectInfo)
```

<a id="sym-493068"></a>

## SMetaHumanCharacterEditorAssetsView::ClearSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 990 · function

```
void SMetaHumanCharacterEditorAssetsView::ClearSelection()
```

AST · строки 990–996

```
992 Если (TileView.IsValid())
994   Вызывает TileView->ClearSelection()
```

<a id="sym-493069"></a>

## SMetaHumanCharacterEditorAssetsView::GetSelectedItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 998 · function

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetsView::GetSelectedItems() const
```

Возвращает результат TileView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–1001

```
1000 Возвращает TileView->GetSelectedItems()
```

<a id="sym-493070"></a>

## SMetaHumanCharacterEditorAssetsView::GetItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1003 · function

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetsView::GetItems() const
```

AST · строки 1003–1012

```
1005 Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items;
1006 Если (TileView.IsValid())
1008   Записывает в Items значение TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>>(TileView->GetItems().GetData(), TileView->GetItems().Num())
1011 Возвращает Items
```

<a id="sym-493071"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1014 · function

```
void SMetaHumanCharacterEditorAssetsView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDraggedOver из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1014–1017

```
1016 Записывает в bDraggedOver значение true
```

<a id="sym-493072"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1019 · function

```
void SMetaHumanCharacterEditorAssetsView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDraggedOver из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1019–1022

```
1021 Записывает в bDraggedOver значение false
```

<a id="sym-493073"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragOver

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1023 · function

```
FReply SMetaHumanCharacterEditorAssetsView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1023–1031

```
1025 Если (!bDraggedOver)
1027   Записывает в bDraggedOver значение true
1030 Возвращает FReply::Unhandled()
```

<a id="sym-493074"></a>

## SMetaHumanCharacterEditorAssetsView::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1033 · function

```
FReply SMetaHumanCharacterEditorAssetsView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1033–1139

```
1035 Записывает в bDraggedOver значение false
1036 Если (Sections.IsEmpty() || !bAllowDropping || DragDropEvent.GetOperationAs<FMetaHumanCharacterAssetViewItemDragDropOp>().IsValid())
1038   Возвращает FReply::Handled()
1041 Объявляет — TArray<FAssetData> AssetDataArray;
1042 Объявляет — const TSharedPtr<FContentBrowserDataDragDropOp> ContentBrowserDragDropOperation = DragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>();
1043 Если (ContentBrowserDragDropOperation.IsValid())
1045   Вызывает AssetDataArray.Append(ContentBrowserDragDropOperation->GetAssets())
1047   Объявляет — const TArray<FContentBrowserItem>& DroppedFolders = ContentBrowserDragDropOperation->GetDraggedFolders();
1048   Вызывает OnProcessDroppedFoldersDelegate.ExecuteIfBound(DroppedFolders, Sections[0])
1050 Иначе
1052   Возвращает FReply::Handled()
1055 Если (AssetDataArray.IsEmpty())
1057   Возвращает FReply::Handled()
1061 Объявляет — TUniquePtr<FScopedTransaction> Transaction;
1062 Перебор — for (const FAssetData& AssetData : AssetDataArray)
1064   Если (!AssetData.IsValid())
1066     Переходит к следующей итерации — continue;
1069   Объявляет — const FString AssetPath = AssetData.PackagePath.ToString();
1070   Объявляет — UObject* AssetObject = AssetData.GetAsset();
1071   Объявляет — FAssetData ProcessedAssetData = AssetData;
1072   Если (OnProcessDroppedItemDelegate.IsBound())
1074     Записывает в AssetObject значение OnProcessDroppedItemDelegate.Execute(AssetData)
1075     Записывает в ProcessedAssetData значение FAssetData(AssetObject)
1078   Если (!AssetObject || ExcludedObjects.Contains(AssetObject))
1080     Переходит к следующей итерации — continue;
1083   Объявляет — bool bIsCompatible = false;
1084   Если (IsItemCompatible.IsBound())
1086     Записывает в bIsCompatible значение Algo::AnyOf(Sections, [this, ProcessedAssetData](const FMetaHumanCharacterAssetsSection& Section) { const bool bIsItemValid = true; const TSharedRef<FMetaHumanCharacterAssetViewItem> NewAssetItem = MakeShared<FMetaHumanCharacterAssetViewItem>(ProcessedAssetData, Section.SlotName, FMetaHumanPaletteItemKey(), AssetThumbnailPool, bIsItemValid); return IsItemCompatible.Execute(NewAssetItem, Section); })
1093   Иначе
1095     Записывает в bIsCompatible значение Algo::AnyOf(Sections, [AssetObject](const FMetaHumanCharacterAssetsSection& Section) { return Section.ClassesToFilter.Contains(AssetObject->GetClass()); })
1101   Если (!bIsCompatible)
1103     Переходит к следующей итерации — continue;
1106   Объявляет — bool bIsAlreadyContained = ListItems->ContainsByPredicate([ProcessedAssetData](const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item) { return Item.IsValid() && Item->AssetData.ToSoftObjectPath() == ProcessedAssetData.ToSoftObjectPath(); }) > 0;
1111   Если (bIsAlreadyContained)
1113     Переходит к следующей итерации — continue;
1116   Если (bHasVirtualFolder)
1118     Если (!Transaction.IsValid())
1120       Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("MetaHumanCharacter_AddAssetViewItems", "Add Items"))
1123     Объявляет — const UObject* SavedObject = SaveAssetToSectionFolder(ProcessedAssetData, AssetPath);
1124     Если (SavedObject)
1126       Записывает в ProcessedAssetData значение FAssetData(SavedObject)
1127       Вызывает HandleVirtualFolderAsset(ProcessedAssetData)
1130   Иначе
1130     Если (Sections.Num() == 1)
1132       Объявляет — constexpr bool bAllowMoving = true;
1133       Вызывает SaveAssetToSectionFolder(ProcessedAssetData, Sections[0].ContentDirectoryToMonitor.Path, bAllowMoving)
1137 Вызывает PopulateListItems({})
1138 Возвращает FReply::Handled()
```

<a id="sym-493075"></a>

## SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1087 · function

```
SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70802(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 1087–1091

```
1086 Захват лямбды — [this, ProcessedAssetData]
1088 Объявляет — const bool bIsItemValid = true;
1089 Объявляет — const TSharedRef<FMetaHumanCharacterAssetViewItem> NewAssetItem = MakeShared<FMetaHumanCharacterAssetViewItem>(ProcessedAssetData, Section.SlotName, FMetaHumanPaletteItemKey(), AssetThumbnailPool, bIsItemValid);
1090 Возвращает IsItemCompatible.Execute(NewAssetItem, Section)
```

<a id="sym-493076"></a>

## SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1096 · function

```
SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70902(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 1096–1098

```
1095 Захват лямбды — [AssetObject]
1097 Возвращает Section.ClassesToFilter.Contains(AssetObject->GetClass())
```

<a id="sym-493077"></a>

## SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1107 · function

```
SMetaHumanCharacterEditorAssetsView::OnDrop::__anoncc510bb70a02(const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item)
```

Лямбда AST · строки 1107–1109

```
1106 Захват лямбды — [ProcessedAssetData]
1108 Возвращает Item.IsValid() && Item->AssetData.ToSoftObjectPath() == ProcessedAssetData.ToSoftObjectPath()
```

<a id="sym-493078"></a>

## SMetaHumanCharacterEditorAssetsView::IsAssetFiltered

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1141 · function

```
bool SMetaHumanCharacterEditorAssetsView::IsAssetFiltered(const TSharedPtr<FMetaHumanCharacterAssetViewItem> & InAssetItem) const
```

AST · строки 1141–1164

```
1143 Объявляет — bool bIsFiltered = true;
1145 Объявляет — const FAssetData& AssetData = InAssetItem.IsValid() ? InAssetItem->AssetData : FAssetData();
1146 Если (!SearchText.IsEmpty() && AssetData.IsValid())
1148   Обновляет bIsFiltered операцией &= с AssetData.AssetName.ToString().ToLower().Contains(SearchText.ToLower()) || (OnOverrideThumbnailNameDelegate.IsBound() && OnOverrideThumbnailNameDelegate.Execute(InAssetItem).ToString().ToLower().Contains(SearchText.ToLower()))
1154 Если (!ExcludedObjects.IsEmpty() && AssetData.IsValid())
1156   Обновляет bIsFiltered операцией &= с !ExcludedObjects.ContainsByPredicate( [AssetData](const TWeakObjectPtr<UObject>& Object) { return Object.IsValid() && FSoftObjectPath(Object.Get()) == AssetData.GetSoftObjectPath(); })
1163 Возвращает bIsFiltered
```

<a id="sym-493079"></a>

## SMetaHumanCharacterEditorAssetsView::IsAssetFiltered::__anoncc510bb70b02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1158 · function

```
SMetaHumanCharacterEditorAssetsView::IsAssetFiltered::__anoncc510bb70b02(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [AssetData]
1159 Возвращает Object.IsValid() && FSoftObjectPath(Object.Get()) == AssetData.GetSoftObjectPath()
```

<a id="sym-493080"></a>

## SMetaHumanCharacterEditorAssetsView::OnGenerateTile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1166 · function

```
TSharedRef<ITableRow> SMetaHumanCharacterEditorAssetsView::OnGenerateTile(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 1166–1212

```
1168 Объявляет — using namespace UE::MetaHuman::Private;
1170 Если (!ensure(InItem.IsValid()))
1172   Возвращает SNew(STableRow<TSharedPtr<FMetaHumanCharacterAssetViewItem>>, OwnerTable)
1175 Объявляет — const UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetDefault<UMetaHumanCharacterEditorSettings>();
1176 Если (MetaHumanEditorSettings)
1178   Записывает в InItem->ThumbnailType значение MetaHumanEditorSettings->PresetsThumbnailType
1181 Объявляет — const TSharedRef<FAssetThumbnail> AssetThumbnail = InItem->Thumbnail.ToSharedRef();
1182 Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
1184 Объявляет — TSharedPtr<STableRow<TSharedPtr<FMetaHumanCharacterAssetViewItem>>> TableRowWidget;
1185 Вызывает SAssignNew(TableRowWidget, STableRow<TSharedPtr<FMetaHumanCharacterAssetViewItem>>, OwnerTable) .Style(FMetaHumanCharacterEditorStyle::Get(), "MetaHumanCharacterEditorTools.AssetView") .Padding(4.f) .Cursor(bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default) .OnDragDetected(this, &SMetaHumanCharacterEditorAssetsView::OnDraggingAssetItem)
1191 Объявляет — TSharedRef<SMetaHumanCharacterAssetViewItem> Item = SNew(SMetaHumanCharacterAssetViewItem) .ShowThumbnailType(bShowThumbnailType) .AssetItem(InItem) .AssetThumbnail(AssetThumbnail) .IsSelected(FIsSelected::CreateSP(TableRowWidget.Get(), &STableRow<TSharedPtr<FMetaHumanCharacterAssetViewItem>>::IsSelected)) .IsChecked(IsItemChecked) .IsAvailable(IsItemAvailable) .IsActive(IsItemActive) .OnOverrideThumbnail(OnOverrideThumbnailDelegate) .OnOverrideThumbnailName(OnOverrideThumbnailNameDelegate) .OnDeleted(OnItemDeletedDelegate) .CanDelete(CanDeleteItemDelegate) .OnDeletedFolder(this, &SMetaHumanCharacterEditorAssetsView::OnDeletedFolder) .CanDeleteFolder(this, &SMetaHumanCharacterEditorAssetsView::CanDeleteFolder) .OnApplyHeadOnly(OnItemApplyHeadOnlyDelegate) .OnApplyBodyOnly(OnItemApplyBodyOnlyDelegate) .ToolTipText(LOCTEXT("AssetViewItem_Tooltip", "Double click to apply to MetaHuman."));
1210 Вызывает TableRowWidget->SetContent(Item)
1211 Возвращает TableRowWidget.ToSharedRef()
```

<a id="sym-493081"></a>

## SMetaHumanCharacterEditorAssetsView::OnDeletedFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1214 · function

```
void SMetaHumanCharacterEditorAssetsView::OnDeletedFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem) const
```

AST · строки 1214–1220

```
1216 Если (InItem.IsValid() && Sections.Num() == 1 && !Sections[0].bPureVirtual)
1218   Вызывает OnFolderDeletedDelegate.ExecuteIfBound(Sections[0])
```

<a id="sym-493082"></a>

## SMetaHumanCharacterEditorAssetsView::CanDeleteFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1222 · function

```
bool SMetaHumanCharacterEditorAssetsView::CanDeleteFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem) const
```

AST · строки 1222–1230

```
1224 Если (!InItem.IsValid() || Sections.Num() != 1 || Sections[0].bPureVirtual || !CanDeleteFolderDelegate.IsBound())
1226   Возвращает false
1229 Возвращает CanDeleteFolderDelegate.Execute(InItem, Sections[0])
```

<a id="sym-493083"></a>

## SMetaHumanCharacterEditorAssetsView::OnDraggingAssetItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1232 · function

```
FReply SMetaHumanCharacterEditorAssetsView::OnDraggingAssetItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 1232–1248

```
1234 Если (bAllowDragging && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1236   Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems = GetSelectedItems();
1237   Если (SelectedItems.Num() > 0)
1239     Объявляет — const TSharedPtr<FMetaHumanCharacterAssetViewItem> FirstSelectedItem = SelectedItems[0];
1240     Объявляет — const FAssetData& AssetData = FirstSelectedItem->AssetData;
1242     Объявляет — const TSharedRef<FAssetDragDropOp> DragDropOp = FMetaHumanCharacterAssetViewItemDragDropOp::New(AssetData, nullptr, FirstSelectedItem);
1243     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1247 Возвращает FReply::Unhandled()
```

<a id="sym-493084"></a>

## SMetaHumanCharacterEditorAssetsView::GetDroppingAreaVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1250 · function

```
EVisibility SMetaHumanCharacterEditorAssetsView::GetDroppingAreaVisibility() const
```

Выбирает возвращаемое выражение по условию bAllowDropping. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1250–1253

```
1252 Возвращает bAllowDropping ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493085"></a>

## SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1255 · function

```
void SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset(const FAssetData & AssetData)
```

AST · строки 1255–1281

```
1257 Объявляет — using namespace UE::MetaHuman::Private;
1259 Если (!AssetData.IsValid())
1261   Завершает вызов без значения
1264 Если (ListItems->ContainsByPredicate([AssetData](const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item) { return Item.IsValid() && Item->AssetData.ToSoftObjectPath() == AssetData.ToSoftObjectPath(); }) > 0)
1269   Завершает вызов без значения
1272 Объявляет — FMetaHumanPaletteItemKey PaletteKey;
1273 Если (AssetData.IsAssetLoaded())
1275   Записывает в PaletteKey значение FMetaHumanPaletteItemKey::FromPrincipalAsset(TSoftObjectPtr<UObject>(AssetData.GetAsset()), NAME_None)
1278 Объявляет — const bool bIsItemValid = true;
1279 Объявляет — const TSharedRef<FMetaHumanCharacterAssetViewItem> NewAssetItem = MakeShared<FMetaHumanCharacterAssetViewItem>(AssetData, SlotName, PaletteKey, AssetThumbnailPool, bIsItemValid);
1280 Вызывает OnHandleVirtualItemDelegate.ExecuteIfBound(NewAssetItem)
```

<a id="sym-493086"></a>

## SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset::__anoncc510bb70c02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1265 · function

```
SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset::__anoncc510bb70c02(const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item)
```

Лямбда AST · строки 1265–1267

```
1264 Захват лямбды — [AssetData]
1266 Возвращает Item.IsValid() && Item->AssetData.ToSoftObjectPath() == AssetData.ToSoftObjectPath()
```

<a id="sym-493087"></a>

## SMetaHumanCharacterEditorAssetsView::SaveAssetToSectionFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1283 · function

```
UObject * SMetaHumanCharacterEditorAssetsView::SaveAssetToSectionFolder(const FAssetData & AssetData,const FString & FolderPath,bool bAllowMoving)
```

AST · строки 1283–1313

```
1285 Объявляет — UObject* AssetObject = AssetData.GetAsset();
1286 Объявляет — FString LocalFolderPath;
1287 Если (!AssetObject || !FPackageName::TryConvertGameRelativePackagePathToLocalPath(FolderPath, LocalFolderPath))
1289   Возвращает nullptr
1292 Если (!IFileManager::Get().DirectoryExists(*LocalFolderPath))
1294   Возвращает nullptr
1297 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
1298 Объявляет — const UPackage* TransientPackage = GetTransientPackage();
1299 Объявляет — const FString AssetName = AssetObject->GetName();
1301 Если (AssetObject->GetPackage() == TransientPackage)
1303   Вызывает AssetObject->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
1304   Записывает в AssetObject значение AssetTools.DuplicateAsset(AssetName, FolderPath, AssetObject)
1306 Иначе
1306   Если (bAllowMoving)
1308     Объявляет — const FAssetRenameData RenameData(AssetObject, FolderPath, AssetName);
1309     Вызывает AssetTools.RenameAssets({ RenameData })
1312 Возвращает AssetObject
```

<a id="sym-493088"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::~SMetaHumanCharacterEditorAssetViewsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1315 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::~SMetaHumanCharacterEditorAssetViewsPanel()
```

AST · строки 1315–1324

```
1317 Объявляет — const FName MenuName = GetSettingsMenuName();
1319 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1320 Если (ToolMenus->IsMenuRegistered(MenuName))
1322   Вызывает ToolMenus->RemoveMenu(MenuName)
```

<a id="sym-493089"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1326 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::Construct(const FArguments & InArgs)
```

AST · строки 1326–1414

```
1328 Записывает в AssetViewSections значение InArgs._AssetViewSections
1329 Записывает в ExcludedObjects значение InArgs._ExcludedObjects
1330 Записывает в VirtualFolderClassesToFilter значение InArgs._VirtualFolderClassesToFilter
1332 Записывает в bAutoHeight значение InArgs._AutoHeight
1333 Записывает в bAllowDragging значение InArgs._AllowDragging
1334 Записывает в bAllowSlots значение InArgs._AllowSlots
1335 Записывает в bAllowMultiSelection значение InArgs._AllowMultiSelection
1336 Записывает в bAllowSlotMultiSelection значение InArgs._AllowSlotMultiSelection
1337 Записывает в bShowThumbnailType значение InArgs._ShowThumbnailType
1339 Записывает в OnGetCustomMenuOptionsDelegate значение InArgs._OnGetCustomMenuOptions
1340 Записывает в OnOverrideSlotNameDelegate значение InArgs._OnOverrideSlotName
1341 Записывает в OnOverrideThumbnailDelegate значение InArgs._OnOverrideThumbnail
1342 Записывает в OnOverrideThumbnailNameDelegate значение InArgs._OnOverrideThumbnailName
1343 Записывает в OnProcessDroppedItemDelegate значение InArgs._OnProcessDroppedItem
1344 Записывает в OnProcessDroppedFoldersDelegate значение InArgs._OnProcessDroppedFolders
1345 Записывает в OnPopulateAssetViewsItemsDelegate значение InArgs._OnPopulateAssetViewsItems
1346 Записывает в OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
1347 Записывает в OnItemActivatedDelegate значение InArgs._OnItemActivated
1348 Записывает в OnItemDeletedDelegate значение InArgs._OnItemDeleted
1349 Записывает в CanDeleteItemDelegate значение InArgs._CanDeleteItem
1350 Записывает в OnFolderDeletedDelegate значение InArgs._OnFolderDeleted
1351 Записывает в CanDeleteFolderDelegate значение InArgs._CanDeleteFolder
1352 Записывает в OnHandleVirtualItemDelegate значение InArgs._OnHadleVirtualItem
1354 Записывает в IsItemCompatible значение InArgs._IsItemCompatible
1355 Записывает в IsItemChecked значение InArgs._IsItemChecked
1356 Записывает в IsItemAvailable значение InArgs._IsItemAvailable
1357 Записывает в IsItemActive значение InArgs._IsItemActive
1358 Записывает в OnItemApplyHeadOnlyDelegate значение InArgs._OnItemApplyHeadOnly
1359 Записывает в OnItemApplyBodyOnlyDelegate значение InArgs._OnItemApplyBodyOnly
1361 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar section + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Search Box section +SHorizontalBox::Slot() .Padding(2.f, 0.f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnSearchBoxTextChanged) ] // Settings button section + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HasDownArrow(true) .OnGetMenuContent(this, &SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget) .ToolTipText(LOCTEXT("AssetViewSettingsButtonTooltip", "Assets management options")) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] // Asset Views section + SVerticalBox::Slot() .Padding(2.f, 6.f) .AutoHeight() [ SAssignNew(AssetViewSlotsBox, SVerticalBox) ] ]
1406 Вызывает MakeAssetViewsPanel()
1409 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
1410 Если (bShowThumbnailType && !MetaHumanEditorSettings->GetOnThumbnailTypeChanged().IsBoundToObject(this))
1412   Вызывает MetaHumanEditorSettings->GetOnThumbnailTypeChanged().AddSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnThumbnailTypeChanged)
```

<a id="sym-493090"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAllItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1416 · function

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetViewsPanel::GetAllItems() const
```

AST · строки 1416–1436

```
1418 Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> AllItems;
1419 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
1421   Если (!AssetView.IsValid())
1423     Переходит к следующей итерации — continue;
1426   Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = AssetView->GetItems();
1427   Если (Items.IsEmpty())
1429     Переходит к следующей итерации — continue;
1432   Вызывает AllItems.Append(Items)
1435 Возвращает AllItems
```

<a id="sym-493091"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetSelectedItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1438 · function

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetViewsPanel::GetSelectedItems() const
```

AST · строки 1438–1458

```
1440 Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems;
1441 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
1443   Если (!AssetView.IsValid())
1445     Переходит к следующей итерации — continue;
1448   Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = AssetView->GetSelectedItems();
1449   Если (Items.IsEmpty())
1451     Переходит к следующей итерации — continue;
1454   Вызывает SelectedItems.Append(Items)
1457 Возвращает SelectedItems
```

<a id="sym-493092"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetOwnerAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1460 · function

```
TSharedPtr<SMetaHumanCharacterEditorAssetsView> SMetaHumanCharacterEditorAssetViewsPanel::GetOwnerAssetView(TSharedPtr<FMetaHumanCharacterAssetViewItem> InSelectedItem) const
```

AST · строки 1460–1477

```
1462 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
1464   Если (!AssetView.IsValid())
1466     Переходит к следующей итерации — continue;
1469   Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = AssetView->GetItems();
1470   Если (Items.Contains(InSelectedItem))
1472     Возвращает AssetView
1476 Возвращает nullptr
```

<a id="sym-493093"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1479 · function

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsPanelStatus() const
```

AST · строки 1479–1489

```
1481 Объявляет — FMetaHumanCharacterAssetViewsPanelStatus Status;
1482 Записывает в Status.bShowFolders значение bShowFolders
1483 Если (SearchBox.IsValid())
1485   Записывает в Status.FilterText значение SearchBox->GetText()
1488 Возвращает Status
```

<a id="sym-493094"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1491 · function

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsStatusArray() const
```

AST · строки 1491–1523

```
1493 Объявляет — TArray<FMetaHumanCharacterAssetViewStatus> StatusArray;
1494 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
1496   Если (!AssetView.IsValid())
1498     Переходит к следующей итерации — continue;
1501   Объявляет — TArray<FSoftObjectPath> SelectedItemPaths;
1502   Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = AssetView->GetSelectedItems();
1503   Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item : Items)
1505     Если (Item.IsValid())
1507       Вызывает SelectedItemPaths.AddUnique(Item->AssetData.ToSoftObjectPath())
1511   Объявляет — FMetaHumanCharacterAssetViewStatus AssetViewStatus;
1512   Записывает в AssetViewStatus.Label значение AssetView->GetLabel()
1513   Записывает в AssetViewStatus.SlotLabel значение AssetView->GetSlotName().ToString()
1514   Записывает в AssetViewStatus.ScrollOffset значение AssetView->GetScrollOffset()
1515   Записывает в AssetViewStatus.bIsExpanded значение AssetView->IsExpanded()
1516   Записывает в AssetViewStatus.bIsSlotExpanded значение AssetView->IsSlotExpanded()
1517   Записывает в AssetViewStatus.SelectedItemsPaths значение SelectedItemPaths
1519   Вызывает StatusArray.Add(AssetViewStatus)
1522 Возвращает StatusArray
```

<a id="sym-493095"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1525 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

AST · строки 1525–1536

```
1527 Если (SearchBox.IsValid())
1529   Вызывает SearchBox->SetText(Status.FilterText)
1532 Если (bShowFolders != Status.bShowFolders)
1534   Вызывает ToggleShowFolders()
```

<a id="sym-493096"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1538 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

AST · строки 1538–1589

```
1540 Если (StatusArray.IsEmpty())
1542   Завершает вызов без значения
1545 Перебор — for (const FMetaHumanCharacterAssetViewStatus& Status : StatusArray)
1547   Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetsView>* AssetViewPtr = Algo::FindByPredicate(AssetViews, [Status](const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView) { return AssetView.IsValid() && AssetView->GetLabel() == Status.Label; });
1554   Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetsView> AssetView = AssetViewPtr ? (*AssetViewPtr) : nullptr;
1555   Если (!AssetView.IsValid())
1557     Переходит к следующей итерации — continue;
1560   Вызывает AssetView->SetExpanded(Status.bIsExpanded)
1561   Вызывает AssetView->SetSlotExpanded(Status.bIsSlotExpanded)
1562   Вызывает AssetView->SetScrollOffset(Status.ScrollOffset)
1564   Если (Status.SelectedItemsPaths.IsEmpty())
1566     Переходит к следующей итерации — continue;
1569   Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = AssetView->GetItems();
1570   Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item : Items)
1572     Если (!Item.IsValid())
1574       Переходит к следующей итерации — continue;
1577     Объявляет — const bool bSelectItem = Status.SelectedItemsPaths.ContainsByPredicate( [Item](const FSoftObjectPath& SelectedItemPath) { return Item->AssetData.ToSoftObjectPath() == SelectedItemPath; });
1583     Если (bSelectItem)
1585       Вызывает AssetView->SetItemSelection(Item, bSelectItem, ESelectInfo::Direct)
```

<a id="sym-493097"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus::__anoncc510bb70d02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1550 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus::__anoncc510bb70d02(const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView)
```

Лямбда AST · строки 1550–1552

```
1549 Захват лямбды — [Status]
1551 Возвращает AssetView.IsValid() && AssetView->GetLabel() == Status.Label
```

<a id="sym-493098"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus::__anoncc510bb70e02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1579 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus::__anoncc510bb70e02(const FSoftObjectPath& SelectedItemPath)
```

Лямбда AST · строки 1579–1581

```
1578 Захват лямбды — [Item]
1580 Возвращает Item->AssetData.ToSoftObjectPath() == SelectedItemPath
```

<a id="sym-493099"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::RequestRefresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1591 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::RequestRefresh()
```

AST · строки 1591–1597

```
1593 Если (!RefreshAssetViewsTimerHandle.IsValid())
1595   Записывает в RefreshAssetViewsTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::Refresh))
```

<a id="sym-493100"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnKeyDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1599 · function

```
FReply SMetaHumanCharacterEditorAssetViewsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1599–1623

```
1601 Если (InKeyEvent.GetKey() != EKeys::Delete)
1603   Возвращает FReply::Handled()
1606 Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems = GetSelectedItems();
1607 Если (SelectedItems.IsEmpty())
1609   Возвращает FReply::Handled()
1612 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MetaHumanCharacter_DeleteAssetViewItems", "Delete Items"));
1613 Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& SelectedItem : SelectedItems)
1615   Если (SelectedItem.IsValid())
1617     Вызывает OnItemDeletedDelegate.ExecuteIfBound(SelectedItem)
1621 Вызывает RequestRefresh()
1622 Возвращает FReply::Handled()
```

<a id="sym-493101"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::ThumbnailToTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1625 · function

```
UTexture2D * SMetaHumanCharacterEditorAssetViewsPanel::ThumbnailToTexture(const FObjectThumbnail * InThumbnailObject)
```

AST · строки 1625–1638

```
1627 Если (InThumbnailObject)
1629   Возвращает UTexture2D::CreateTransient( InThumbnailObject->GetImageWidth(), InThumbnailObject->GetImageHeight(), FImageCoreUtils::GetPixelFormatForRawImageFormat(InThumbnailObject->GetImage().Format), NAME_None, InThumbnailObject->GetUncompressedImageData())
1637 Возвращает nullptr
```

<a id="sym-493102"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1640 · function

```
UTexture2D * SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData(const FAssetData & InAssetData,EMetaHumanCharacterThumbnailCameraPosition InCameraPosition)
```

AST · строки 1640–1654

```
1642 Объявляет — UTexture2D* Texture = nullptr;
1643 Объявляет — const FString ObjectPath = InAssetData.GetObjectPathString();
1644 Объявляет — const FName ThumbnailPath = UMetaHumanCharacter::GetThumbnailPathInPackage(ObjectPath, InCameraPosition);
1645 Объявляет — FThumbnailMap ThumbnailMap;
1646 Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ ThumbnailPath }, ThumbnailMap)
1648 Если (FObjectThumbnail* ThumbnailObject = ThumbnailMap.Find(ThumbnailPath))
1650   Возвращает ThumbnailToTexture(ThumbnailObject)
1653 Возвращает Texture
```

<a id="sym-493103"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1656 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::PostUndo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает RequestRefresh()
```

<a id="sym-493104"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1661 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::PostRedo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1661–1664

```
1663 Вызывает RequestRefresh()
```

<a id="sym-493105"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::MakeAssetViewsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1666 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::MakeAssetViewsPanel()
```

AST · строки 1666–1686

```
1668 Если (!AssetViewSlotsBox.IsValid())
1670   Завершает вызов без значения
1673 Вызывает AssetViewSlotsBox->ClearChildren()
1674 Вызывает AssetViews.Empty()
1676 Вызывает PopulateSlotNames()
1678 Перебор — for (const FName& SlotName : AssetViewsSlotNames)
1680   Операция — AssetViewSlotsBox->AddSlot() .AutoHeight() [ GenerateAssetViewsSlot(SlotName) ]
```

<a id="sym-493106"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1688 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot(const FName & SlotName)
```

AST · строки 1688–1789

```
1690 Объявляет — using namespace UE::MetaHuman::Private;
1692 Объявляет — const FName FullSlotName = OnOverrideSlotNameDelegate.IsBound() ? OnOverrideSlotNameDelegate.Execute(SlotName) : *GenericSlotText.ToString();
1693 Объявляет — TArray<FMetaHumanCharacterAssetsSection> Sections = GetSectionsBySlotName(SlotName);
1696 Объявляет — FMetaHumanCharacterAssetsSection IndividualAssetsSection;
1697 Записывает в IndividualAssetsSection.SlotName значение SlotName
1698 Записывает в IndividualAssetsSection.ContentDirectoryToMonitor.Path значение VirtualFolderText.ToString()
1699 Записывает в IndividualAssetsSection.ClassesToFilter значение VirtualFolderClassesToFilter
1700 Записывает в IndividualAssetsSection.bPureVirtual значение true
1701 Вызывает Sections.Insert(IndividualAssetsSection, 0)
1703 Объявляет — const TSharedRef<SVerticalBox> AssetViewsBox = SNew(SVerticalBox);
1704 Объявляет — TSharedPtr<SWidget> AssetViewsSlotWidget = AssetViewsBox;
1705 Если (bAllowSlots)
1707   Операция — SAssignNew(AssetViewsSlotWidget, SMetaHumanCharacterEditorToolPanel) .Label(FText::FromName(FullSlotName != NAME_None ? FullSlotName : *GenericSlotText.ToString())) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Top) .IconBrush(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.AssetViewSlot"))) .RoundedBorders(false) .HeaderContent() [ GenerateSectionToolbar() ] .Content() [ AssetViewsBox ]
1722 Объявляет — const bool bShowSingleFolder = !bShowFolders || Algo::AllOf(Sections, [](const FMetaHumanCharacterAssetsSection& Section) { return Section.bPureVirtual; });
1730 Если (bShowSingleFolder)
1732   Объявляет — const TSharedRef<SMetaHumanCharacterEditorToolPanel> AssetViewToolPanel = SNew(SMetaHumanCharacterEditorToolPanel) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Label(MultiFolderText) .RoundedBorders(!bAllowSlots) .Padding(8.f) .HeaderContent() [ GenerateSectionToolbar() ];
1743   Объявляет — constexpr bool bHasVirtualFolder = true;
1744   Объявляет — const TSharedRef<SWidget> AssetView = GenerateAssetView(Sections, SlotName, AssetViewToolPanel, AssetViewsSlotWidget, bHasVirtualFolder);
1745   Вызывает AssetViewToolPanel->SetContent(AssetView)
1748   Операция — AssetViewsBox->AddSlot() .Padding(-6.f, -4.f) .AutoHeight() [ AssetViewToolPanel ]
1755 Иначе
1758   Перебор — for (const FMetaHumanCharacterAssetsSection& Section : Sections)
1760     Объявляет — const bool bHasVirtualFolder = Section.bPureVirtual;
1761     Объявляет — const FString FolderName = Section.ContentDirectoryToMonitor.Path;
1762     Объявляет — const FSlateBrush* FolderIcon = bHasVirtualFolder ? nullptr : FAppStyle::Get().GetBrush(TEXT("Icons.FolderClosed"));
1764     Объявляет — const TSharedRef<SMetaHumanCharacterEditorToolPanel> AssetViewToolPanel = SNew(SMetaHumanCharacterEditorToolPanel) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .IconBrush(FolderIcon) .Label(FText::FromString(FolderName)) .RoundedBorders(!bAllowSlots) .Padding(8.f) .HeaderContent() [ GenerateSectionToolbar() ];
1776     Объявляет — const TSharedRef<SWidget> AssetView = GenerateAssetView({ Section }, SlotName, AssetViewToolPanel, AssetViewsSlotWidget, bHasVirtualFolder);
1777     Вызывает AssetViewToolPanel->SetContent(AssetView)
1779     Операция — AssetViewsBox->AddSlot() .Padding(-6.f, -4.f) .AutoHeight() [ AssetViewToolPanel ]
1788 Возвращает AssetViewsSlotWidget.ToSharedRef()
```

<a id="sym-493107"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot::__anoncc510bb70f02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1726 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot::__anoncc510bb70f02(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 1726–1728

```
1725 Захват лямбды — []
1727 Возвращает Section.bPureVirtual
```

<a id="sym-493108"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1791 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView(const TArray<FMetaHumanCharacterAssetsSection> & Sections,const FName & SlotName,const TSharedPtr<SWidget> & AssetViewToolPanel,const TSharedPtr<SWidget> & SlotToolPanel,bool bHasVirtualFolder)
```

AST · строки 1791–1835

```
1793 Объявляет — const FString Label = GenerateAssetViewNameLabel(Sections, SlotName, bHasVirtualFolder);
1795 Объявляет — const TSharedRef<SMetaHumanCharacterEditorArrowButton> ArrowButton = SNew(SMetaHumanCharacterEditorArrowButton);
1796 Объявляет — const TSharedRef<SMetaHumanCharacterEditorAssetsView> NewAssetView = SNew(SMetaHumanCharacterEditorAssetsView) .Label(Label) .SlotName(SlotName) .Sections(Sections) .ExcludedObjects(ExcludedObjects) .SelectionMode(bAllowMultiSelection ? ESelectionMode::Multi : ESelectionMode::Single) .AutoHeight(bAutoHeight) .AssetViewToolPanel(AssetViewToolPanel) .SlotToolPanel(SlotToolPanel) .AllowDragging(bAllowDragging) .AllowDropping(bHasVirtualFolder) .ShowThumbnailType(bShowThumbnailType) .HasVirtualFolder(bHasVirtualFolder) .OnOverrideThumbnail(OnOverrideThumbnailDelegate) .OnOverrideThumbnailName(OnOverrideThumbnailNameDelegate) .OnProcessDroppedItem(OnProcessDroppedItemDelegate) .OnProcessDroppedFolders(OnProcessDroppedFoldersDelegate) .IsItemCompatible(IsItemCompatible) .IsItemChecked(IsItemChecked) .IsItemAvailable(IsItemAvailable) .IsItemActive(IsItemActive) .OnPopulateItems(OnPopulateAssetViewsItemsDelegate) .OnSelectionChanged(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged) .OnItemActivated(OnItemActivatedDelegate) .OnItemDeleted(OnItemDeletedDelegate) .CanDeleteItem(CanDeleteItemDelegate) .OnHadleVirtualItem(OnHandleVirtualItemDelegate) .OnFolderDeleted(OnFolderDeletedDelegate) .CanDeleteFolder(CanDeleteFolderDelegate) .OnItemApplyHeadOnly(OnItemApplyHeadOnlyDelegate) .OnItemApplyBodyOnly(OnItemApplyBodyOnlyDelegate) .Visibility_Lambda([ArrowButton]() { return ArrowButton->IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed; });
1833 Вызывает AssetViews.Add(NewAssetView)
1834 Возвращает NewAssetView
```

<a id="sym-493109"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView::__anoncc510bb71002

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1829 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView::__anoncc510bb71002()
```

Лямбда AST · строки 1829–1831

```
1828 Захват лямбды — [ArrowButton]
1830 Возвращает ArrowButton->IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493110"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSectionToolbar

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1837 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateSectionToolbar() const
```

AST · строки 1837–1854

```
1839 Объявляет — const TSharedRef<SWidget> ToolbarWidget = SNew(SHorizontalBox) /* + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.LoadedLayer"))) ] ]*/;
1853 Возвращает ToolbarWidget
```

<a id="sym-493111"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1856 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget()
```

AST · строки 1856–1952

```
1858 Объявляет — const FName MenuName = GetSettingsMenuName();
1860 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1861 Если (!ToolMenus->IsMenuRegistered(MenuName))
1863   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName);
1864   Объявляет — FToolMenuSection& Section = Menu->AddSection("OptionsSection", LOCTEXT("OptionsSection", "Options"));
1866   Вызывает Section.AddMenuEntry ( TEXT("Show Folders"), LOCTEXT("AssetViewsPanel_ShowFoldersOption_Label", "Show Folders"), LOCTEXT("AssetViewsPanel_ShowFolders_Tooltip", "Toggle showing assets under their containing folders, or pooled and sorted alphabetically"), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::ToggleShowFolders), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowFolders; }) ), EUserInterfaceActionType::ToggleButton )
1881   Если (bShowThumbnailType)
1883     Вызывает Section.AddSubMenu( TEXT("ThumbnailType"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeLabel", "Thumbnail Type"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeToolTip", "Set the default thumbnail type for all the assets"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->FindOrAddSection("ThumbailType"); auto AddRadioButtonEntryLambda = [this, &SubSection](FName Name, FText Label, EMetaHumanCharacterThumbnailCameraPosition Value) { SubSection.AddMenuEntry( Name, Label, FText::GetEmpty(), FSlateIcon(), FToolUIActionChoice(FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType, Value), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked, Value) )), EUserInterfaceActionType::RadioButton ); }; AddRadioButtonEntryLambda(TEXT("Face"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeFace", "Face"), EMetaHumanCharacterThumbnailCameraPosition::Face); AddRadioButtonEntryLambda(TEXT("Body"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeBody", "Body"), EMetaHumanCharacterThumbnailCameraPosition::Body); }) )
1914   Если (OnGetCustomMenuOptionsDelegate.IsBound())
1916     Вызывает Section.AddSeparator(NAME_None)
1917     Вызывает OnGetCustomMenuOptionsDelegate.Execute(Section)
1920   Вызывает Section.AddSeparator(NAME_None)
1921   Вызывает Section.AddMenuEntry ( TEXT("Refresh Thumbnails"), LOCTEXT("AssetViewsPanel_Refresh Thumbnails_Label", "Refresh Thumbnails"), LOCTEXT("AssetViewsPanel_Refresh Thumbnails_Tooltip", "Refreshes Thumbnails for all assets"), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::RequestRefresh) ), EUserInterfaceActionType::Button )
1934   Вызывает Section.AddMenuEntry ( TEXT("Open Project Settings"), LOCTEXT("AssetViewsPanel_OpenProjectSettingsOption_Label", "Open Project Settings"), LOCTEXT("AssetViewsPanel_OpenProjectSettingsOption_Tooltip", "Configure Project Settings to edit or removed what folders are being monitored for content"), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::OpenProjectSettings) ), EUserInterfaceActionType::Button )
1948 Объявляет — FToolMenuContext Context;
1949 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
1951 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-493112"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1876 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71102()
```

Лямбда AST · строки 1876–1876

```
1876 Захват лямбды — [this]
1876 Возвращает bShowFolders
```

<a id="sym-493113"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1888 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71202(UToolMenu* SubMenu)
```

Лямбда AST · строки 1888–1910

```
1887 Захват лямбды — [this]
1889 Объявляет — FToolMenuSection& SubSection = SubMenu->FindOrAddSection("ThumbailType");
1891 Объявляет — auto AddRadioButtonEntryLambda = [this, &SubSection](FName Name, FText Label, EMetaHumanCharacterThumbnailCameraPosition Value) { SubSection.AddMenuEntry( Name, Label, FText::GetEmpty(), FSlateIcon(), FToolUIActionChoice(FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType, Value), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked, Value) )), EUserInterfaceActionType::RadioButton ); };
1908 Вызывает AddRadioButtonEntryLambda(TEXT("Face"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeFace", "Face"), EMetaHumanCharacterThumbnailCameraPosition::Face)
1909 Вызывает AddRadioButtonEntryLambda(TEXT("Body"), LOCTEXT("BlendToolPanelMenuOptions_ThumbnailTypeBody", "Body"), EMetaHumanCharacterThumbnailCameraPosition::Body)
```

<a id="sym-493114"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71202::__anoncc510bb71302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1892 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget::__anoncc510bb71202::__anoncc510bb71302(FName Name, FText Label, EMetaHumanCharacterThumbnailCameraPosition Value)
```

Лямбда AST · строки 1892–1906

```
1891 Захват лямбды — [this, &SubSection]
1893 Вызывает SubSection.AddMenuEntry( Name, Label, FText::GetEmpty(), FSlateIcon(), FToolUIActionChoice(FUIAction ( FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType, Value), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked, Value) )), EUserInterfaceActionType::RadioButton )
```

<a id="sym-493115"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewNameLabel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1954 · function

```
FString SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewNameLabel(const TArray<FMetaHumanCharacterAssetsSection> & Sections,const FName & SlotName,bool bHasVirtualFolder) const
```

AST · строки 1954–1978

```
1956 Объявляет — FString NameLabel;
1957 Если (Sections.IsEmpty())
1959   Возвращает NameLabel
1962 Если (SlotName != NAME_None)
1964   Вызывает NameLabel.Append(SlotName.ToString())
1967 Если (Sections.Num() == 1)
1969   Вызывает NameLabel.Append(Sections[0].ContentDirectoryToMonitor.Path)
1971 Иначе
1973   Объявляет — using namespace UE::MetaHuman::Private;
1974   Вызывает NameLabel.Append(MultiFolderText.ToString())
1977 Возвращает NameLabel
```

<a id="sym-493116"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PopulateSlotNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1980 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::PopulateSlotNames()
```

AST · строки 1980–1994

```
1982 Вызывает AssetViewsSlotNames.Reset()
1983 Если (AssetViewSections.Get().IsEmpty() || !bAllowSlots)
1985   Вызывает AssetViewsSlotNames.AddUnique(NAME_None)
1987 Иначе
1989   Перебор — for (const FMetaHumanCharacterAssetsSection& Section : AssetViewSections.Get())
1991     Вызывает AssetViewsSlotNames.AddUnique(Section.SlotName)
```

<a id="sym-493117"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetSectionsBySlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 1996 · function

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorAssetViewsPanel::GetSectionsBySlotName(const FName & SlotName) const
```

AST · строки 1996–2008

```
1998 Объявляет — TArray<FMetaHumanCharacterAssetsSection> Sections;
1999 Перебор — for (const FMetaHumanCharacterAssetsSection& Section : AssetViewSections.Get())
2001   Если (Section.SlotName == SlotName)
2003     Вызывает Sections.AddUnique(Section)
2007 Возвращает Sections
```

<a id="sym-493118"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnSearchBoxTextChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2010 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnSearchBoxTextChanged(const FText & InText)
```

AST · строки 2010–2019

```
2012 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
2014   Если (AssetView.IsValid())
2016     Вызывает AssetView->SetFilter(InText)
```

<a id="sym-493119"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2021 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged(TSharedPtr<FMetaHumanCharacterAssetViewItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 2021–2054

```
2023 Если (!InSelectedItem.IsValid() || InSelectInfo == ESelectInfo::Direct)
2025   Завершает вызов без значения
2028 Если (!bAllowSlotMultiSelection)
2030   Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorAssetsView>& AssetView : AssetViews)
2032     Если (!AssetView.IsValid())
2034       Переходит к следующей итерации — continue;
2037     Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems = AssetView->GetSelectedItems();
2038     Объявляет — const bool bIsSelectedItemInAssetView = SelectedItems.ContainsByPredicate( [InSelectedItem](const TSharedPtr<FMetaHumanCharacterAssetViewItem>& SelectedItem) { return SelectedItem.IsValid() && SelectedItem->AssetData == InSelectedItem->AssetData; });
2044     Если (bIsSelectedItemInAssetView || SelectedItems.IsEmpty())
2046       Переходит к следующей итерации — continue;
2049     Вызывает AssetView->ClearSelection()
2053 Вызывает OnSelectionChangedDelegate.ExecuteIfBound(InSelectedItem, InSelectInfo)
```

<a id="sym-493120"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged::__anoncc510bb71402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2040 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged::__anoncc510bb71402(const TSharedPtr<FMetaHumanCharacterAssetViewItem>& SelectedItem)
```

Лямбда AST · строки 2040–2042

```
2039 Захват лямбды — [InSelectedItem]
2041 Возвращает SelectedItem.IsValid() && SelectedItem->AssetData == InSelectedItem->AssetData
```

<a id="sym-493121"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnThumbnailTypeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2056 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnThumbnailTypeChanged()
```

AST · строки 2056–2073

```
2058 Объявляет — const UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetDefault<UMetaHumanCharacterEditorSettings>();
2059 Если (!MetaHumanEditorSettings)
2061   Завершает вызов без значения
2064 Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Items = GetAllItems();
2065 Перебор — for (TSharedPtr<FMetaHumanCharacterAssetViewItem> Item : Items)
2067   Если (Item.IsValid())
2069     Записывает в Item->ThumbnailType значение MetaHumanEditorSettings->PresetsThumbnailType
2070     Вызывает OnOverrideThumbnailDelegate.ExecuteIfBound(Item)
```

<a id="sym-493122"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2075 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType(EMetaHumanCharacterThumbnailCameraPosition NewThumbnailType)
```

AST · строки 2075–2083

```
2077 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
2078 Если (MetaHumanEditorSettings)
2080   Записывает в MetaHumanEditorSettings->PresetsThumbnailType значение NewThumbnailType
2081   Вызывает MetaHumanEditorSettings->GetOnThumbnailTypeChanged().Broadcast()
```

<a id="sym-493123"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2085 · function

```
ECheckBoxState SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked(EMetaHumanCharacterThumbnailCameraPosition ThumbnailType) const
```

AST · строки 2085–2089

```
2087 Объявляет — const UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetDefault<UMetaHumanCharacterEditorSettings>();
2088 Возвращает MetaHumanEditorSettings && MetaHumanEditorSettings->PresetsThumbnailType == ThumbnailType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-493124"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OpenProjectSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2091 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::OpenProjectSettings()
```

AST · строки 2091–2102

```
2093 Объявляет — const UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetDefault<UMetaHumanCharacterEditorSettings>();
2094 Если (MetaHumanEditorSettings)
2096   Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
2097   Вызывает SettingsModule.ShowViewer( MetaHumanEditorSettings->GetContainerName(), MetaHumanEditorSettings->GetCategoryName(), MetaHumanEditorSettings->GetSectionName())
```

<a id="sym-493125"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::ToggleShowFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2104 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::ToggleShowFolders()
```

AST · строки 2104–2109

```
2106 Записывает в bShowFolders значение !bShowFolders
2108 Вызывает Refresh()
```

<a id="sym-493126"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::Refresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.cpp, строка 2111 · function

```
void SMetaHumanCharacterEditorAssetViewsPanel::Refresh()
```

AST · строки 2111–2134

```
2113 Вызывает RefreshAssetViewsTimerHandle.Invalidate()
2116 Объявляет — const FMetaHumanCharacterAssetViewsPanelStatus Status = GetAssetViewsPanelStatus();
2117 Объявляет — const TArray<FMetaHumanCharacterAssetViewStatus> StatusArray = GetAssetViewsStatusArray();
2120 Записывает в bShowFolders значение Status.bShowFolders
2123 Вызывает MakeAssetViewsPanel()
2126 Если (SearchBox.IsValid())
2128   Вызывает SearchBox->SetText(Status.FilterText)
2129   Вызывает OnSearchBoxTextChanged(Status.FilterText)
2133 Вызывает UpdateAssetViewsStatus(StatusArray)
```

<a id="sym-493127"></a>

## FMetaHumanCharacterAssetViewStatus::FMetaHumanCharacterAssetViewStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 37 · prototype

```
FMetaHumanCharacterAssetViewStatus::FMetaHumanCharacterAssetViewStatus()
```

[Разбор связанной реализации](symbols-0494.md#sym-493016)

<a id="sym-493128"></a>

## FMetaHumanCharacterAssetViewItem::FMetaHumanCharacterAssetViewItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 50 · prototype

```
FMetaHumanCharacterAssetViewItem::FMetaHumanCharacterAssetViewItem(const FAssetData & InAssetData,const FName & InSlotName,const FMetaHumanPaletteItemKey & InPaletteItemKey,TSharedPtr<FAssetThumbnailPool> InAssetThumbnailPool,bool bInIsValid)
```

[Разбор связанной реализации](symbols-0494.md#sym-493017)

<a id="sym-493129"></a>

## FMetaHumanCharacterAssetViewItem::~FMetaHumanCharacterAssetViewItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 55 · prototype

```
FMetaHumanCharacterAssetViewItem::~FMetaHumanCharacterAssetViewItem()
```

[Разбор связанной реализации](symbols-0494.md#sym-493018)

<a id="sym-493130"></a>

## FMetaHumanCharacterAssetViewItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 70 · prototype

```
FMetaHumanCharacterAssetViewItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FMetaHumanCharacterAssetViewItemDragDropOp,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-493131"></a>

## FMetaHumanCharacterAssetViewItemDragDropOp::New

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 73 · prototype

```
TSharedRef<FMetaHumanCharacterAssetViewItemDragDropOp> FMetaHumanCharacterAssetViewItemDragDropOp::New(FAssetData AssetData,UActorFactory * ActorFactory,TSharedPtr<FMetaHumanCharacterAssetViewItem> AssetItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493019)

<a id="sym-493132"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 76 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FName,FMetaHumanCharacterEditorOnOverrideName,const FName &)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FMetaHumanCharacterEditorOnOverrideName,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493133"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 78 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FMetaHumanCharacterOnOverrideThumbnailName,TSharedPtr<FMetaHumanCharacterAssetViewItem>)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FMetaHumanCharacterOnOverrideThumbnailName,TSharedPtr<FMetaHumanCharacterAssetViewItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493134"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 80 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TArray<FMetaHumanCharacterAssetViewItem>,FMetaHumanCharacterEditorOnPopulateItems,const FMetaHumanCharacterAssetsSection &,const FMetaHumanObserverChanges &)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FMetaHumanCharacterAssetViewItem>,FMetaHumanCharacterEditorOnPopulateItems,const FMetaHumanCharacterAssetsSection &,const FMetaHumanObserverChanges &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-493135"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 82 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(UObject *,FMetaHumanCharacterEditorOnProcessAssetData,const FAssetData &)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (UObject *,FMetaHumanCharacterEditorOnProcessAssetData,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493136"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 84 · prototype

```
DECLARE_DELEGATE_TwoParams(FMetaHumanCharacterEditorOnProcessFolders,const TArray<FContentBrowserItem>,const FMetaHumanCharacterAssetsSection &)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterEditorOnProcessFolders,const TArray<FContentBrowserItem>,const FMetaHumanCharacterAssetsSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493137"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 86 · prototype

```
DECLARE_DELEGATE_TwoParams(FMetaHumanCharacterEditorOnItemSelectionChanged,TSharedPtr<FMetaHumanCharacterAssetViewItem>,ESelectInfo::Type)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterEditorOnItemSelectionChanged,TSharedPtr<FMetaHumanCharacterAssetViewItem>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493138"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 88 · prototype

```
DECLARE_DELEGATE_OneParam(FMetaHumanCharacterEditorAssetViewItemDelegate,TSharedPtr<FMetaHumanCharacterAssetViewItem>)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterEditorAssetViewItemDelegate,TSharedPtr<FMetaHumanCharacterAssetViewItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493139"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 90 · prototype

```
DECLARE_DELEGATE_OneParam(FMetaHumanCharacterEditorAssetViewSectionDelegate,const FMetaHumanCharacterAssetsSection &)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterEditorAssetViewSectionDelegate,const FMetaHumanCharacterAssetsSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493140"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 92 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FMetaHumanCharacterEditorOnGetItemState,TSharedPtr<FMetaHumanCharacterAssetViewItem>)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMetaHumanCharacterEditorOnGetItemState,TSharedPtr<FMetaHumanCharacterAssetViewItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493141"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 94 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FMetaHumanCharacterEditorOnGetSectionState,TSharedPtr<FMetaHumanCharacterAssetViewItem>,const FMetaHumanCharacterAssetsSection &)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMetaHumanCharacterEditorOnGetSectionState,TSharedPtr<FMetaHumanCharacterAssetViewItem>,const FMetaHumanCharacterAssetsSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-493142"></a>

## SMetaHumanCharacterAssetViewItem::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 100 · function

```
SMetaHumanCharacterAssetViewItem::SLATE_BEGIN_ARGS(SMetaHumanCharacterAssetViewItem)
```

AST · строки 100–102

```
101 Инициализирует — : _ShowThumbnailType(false)
102 Пустое тело функции.
```

<a id="sym-493143"></a>

## SMetaHumanCharacterAssetViewItem::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 105 · prototype

```
SMetaHumanCharacterAssetViewItem::SLATE_ARGUMENT(bool,ShowThumbnailType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
True if the thumbnail type toggle should be shown in the item.
```

<a id="sym-493144"></a>

## SMetaHumanCharacterAssetViewItem::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 155 · prototype

```
FReply SMetaHumanCharacterAssetViewItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493021)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-493145"></a>

## SMetaHumanCharacterAssetViewItem::OnDragDetected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 156 · prototype

```
FReply SMetaHumanCharacterAssetViewItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493022)

<a id="sym-493146"></a>

## SMetaHumanCharacterAssetViewItem::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 157 · prototype

```
void SMetaHumanCharacterAssetViewItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493023)

<a id="sym-493147"></a>

## SMetaHumanCharacterAssetViewItem::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 158 · prototype

```
void SMetaHumanCharacterAssetViewItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493024)

<a id="sym-493148"></a>

## SMetaHumanCharacterAssetViewItem::OnDragOver

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 159 · prototype

```
FReply SMetaHumanCharacterAssetViewItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493025)

<a id="sym-493149"></a>

## SMetaHumanCharacterAssetViewItem::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 160 · prototype

```
FReply SMetaHumanCharacterAssetViewItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493026)

<a id="sym-493150"></a>

## SMetaHumanCharacterAssetViewItem::GenerateThumbnailWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 165 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterAssetViewItem::GenerateThumbnailWidget()
```

[Разбор связанной реализации](symbols-0494.md#sym-493027)

Комментарий исходника

```
Generates the thumbnail widget for this item.
```

<a id="sym-493151"></a>

## SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 168 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterAssetViewItem::GenerateAssetItemContextMenu()
```

[Разбор связанной реализации](symbols-0494.md#sym-493028)

Комментарий исходника

```
Generates the context menu for this item.
```

<a id="sym-493152"></a>

## SMetaHumanCharacterAssetViewItem::OnApplyHeadOnlyClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 171 · prototype

```
void SMetaHumanCharacterAssetViewItem::OnApplyHeadOnlyClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493033)

Комментарий исходника

```
Executes the OnApplyHeadOnly delegate for this item.
```

<a id="sym-493153"></a>

## SMetaHumanCharacterAssetViewItem::OnApplyBodyOnlyClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 174 · prototype

```
void SMetaHumanCharacterAssetViewItem::OnApplyBodyOnlyClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493034)

Комментарий исходника

```
Executes the OnApplyBodyOnly delegate for this item.
```

<a id="sym-493154"></a>

## SMetaHumanCharacterAssetViewItem::GetContextMenuName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 177 · function

```
FName SMetaHumanCharacterAssetViewItem::GetContextMenuName() const
```

AST · строки 177–177

```
177 Возвращает FName(TEXT("MetaHumanCharacter.AssetViewItem.ContextMenu"))
```

<a id="sym-493155"></a>

## SMetaHumanCharacterAssetViewItem::GetAssetAreaOverlayBackgroundImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 180 · prototype

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetAssetAreaOverlayBackgroundImage() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493035)

Комментарий исходника

```
Gets the asset area overlay background brush.
```

<a id="sym-493156"></a>

## SMetaHumanCharacterAssetViewItem::GetNameAreaBackgroundImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 183 · prototype

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetNameAreaBackgroundImage() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493036)

Комментарий исходника

```
Gets the name area background brush.
```

<a id="sym-493157"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailImageOverrideBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 186 · prototype

```
const FSlateBrush * SMetaHumanCharacterAssetViewItem::GetThumbnailImageOverrideBrush() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493037)

Комментарий исходника

```
Gets the thumbnail image brush.
```

<a id="sym-493158"></a>

## SMetaHumanCharacterAssetViewItem::GetNameAreaTextColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 189 · prototype

```
FSlateColor SMetaHumanCharacterAssetViewItem::GetNameAreaTextColor() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493038)

Комментарий исходника

```
Gets the color for the name area text.
```

<a id="sym-493159"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 192 · prototype

```
FText SMetaHumanCharacterAssetViewItem::GetThumbnailName() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493039)

Комментарий исходника

```
Gets the thumbnail name for current item
```

<a id="sym-493160"></a>

## SMetaHumanCharacterAssetViewItem::IsItemDirty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 195 · prototype

```
bool SMetaHumanCharacterAssetViewItem::IsItemDirty() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493040)

Комментарий исходника

```
True is the item asset is dirty.
```

<a id="sym-493161"></a>

## SMetaHumanCharacterAssetViewItem::IsItemChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 198 · prototype

```
bool SMetaHumanCharacterAssetViewItem::IsItemChecked() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493041)

Комментарий исходника

```
True is the item asset is checked.
```

<a id="sym-493162"></a>

## SMetaHumanCharacterAssetViewItem::IsItemAvailable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 201 · prototype

```
bool SMetaHumanCharacterAssetViewItem::IsItemAvailable() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493042)

Комментарий исходника

```
True is the item asset is available.
```

<a id="sym-493163"></a>

## SMetaHumanCharacterAssetViewItem::IsItemActive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 204 · prototype

```
bool SMetaHumanCharacterAssetViewItem::IsItemActive() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493043)

Комментарий исходника

```
True is the item asset is active.
```

<a id="sym-493164"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 207 · prototype

```
ECheckBoxState SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckState() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493044)

Комментарий исходника

```
Gets the thumbnail type check state.
```

<a id="sym-493165"></a>

## SMetaHumanCharacterAssetViewItem::OnThumbnailTypeCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 210 · prototype

```
void SMetaHumanCharacterAssetViewItem::OnThumbnailTypeCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0494.md#sym-493045)

Комментарий исходника

```
Called when the thumbnail type check state is changed.
```

<a id="sym-493166"></a>

## SMetaHumanCharacterAssetViewItem::GetAssetColorVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 213 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetAssetColorVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493046)

Комментарий исходника

```
Gets the visibility of the thumbnail chip border image.
```

<a id="sym-493167"></a>

## SMetaHumanCharacterAssetViewItem::GetDirtyIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 216 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetDirtyIconVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493047)

Комментарий исходника

```
Gets the visibility of the dirty state icon.
```

<a id="sym-493168"></a>

## SMetaHumanCharacterAssetViewItem::GetCheckedIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 219 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetCheckedIconVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493048)

Комментарий исходника

```
Gets the visibility of the checked state icon.
```

<a id="sym-493169"></a>

## SMetaHumanCharacterAssetViewItem::GetAvailableIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 222 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetAvailableIconVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493049)

Комментарий исходника

```
Gets the visibility of the available state icon.
```

<a id="sym-493170"></a>

## SMetaHumanCharacterAssetViewItem::GetActiveIconVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 225 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetActiveIconVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493050)

Комментарий исходника

```
Gets the visibility of the active state icon.
```

<a id="sym-493171"></a>

## SMetaHumanCharacterAssetViewItem::GetStatesOverlayBorderVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 228 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetStatesOverlayBorderVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493051)

Комментарий исходника

```
Gets the visibility of the states overlay border.
```

<a id="sym-493172"></a>

## SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 231 · prototype

```
EVisibility SMetaHumanCharacterAssetViewItem::GetThumbnailTypeCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493052)

Комментарий исходника

```
Gets the visibility of the thumbnail type check box.
```

<a id="sym-493173"></a>

## SMetaHumanCharacterEditorAssetsView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 289 · function

```
SMetaHumanCharacterEditorAssetsView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorAssetsView)
```

AST · строки 289–298

```
290 Инициализирует — : _SelectionMode(ESelectionMode::Single) , _SlotName(NAME_None) , _MaxHeight(320.f) , _AutoHeight(false) , _AllowDragging(true) , _AllowDropping(false) , _ShowThumbnailType(false) , _HasVirtualFolder(false)
298 Пустое тело функции.
```

<a id="sym-493174"></a>

## SMetaHumanCharacterEditorAssetsView::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 301 · prototype

```
SMetaHumanCharacterEditorAssetsView::SLATE_ARGUMENT(TArray<FMetaHumanCharacterAssetsSection>,Sections)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The assets sections this view is based on.
```

<a id="sym-493175"></a>

## SMetaHumanCharacterEditorAssetsView::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 376 · prototype

```
SMetaHumanCharacterEditorAssetsView::SLATE_EVENT(FMetaHumanCharacterEditorOnGetSectionState,IsItemCompatible)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to get whether the item is compatible with a section.
```

<a id="sym-493176"></a>

## SMetaHumanCharacterEditorAssetsView::~SMetaHumanCharacterEditorAssetsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 399 · prototype

```
SMetaHumanCharacterEditorAssetsView::~SMetaHumanCharacterEditorAssetsView()
```

[Разбор связанной реализации](symbols-0494.md#sym-493054)

Комментарий исходника

```
Destructor.
```

<a id="sym-493177"></a>

## SMetaHumanCharacterEditorAssetsView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 402 · prototype

```
void SMetaHumanCharacterEditorAssetsView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0494.md#sym-493055)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-493178"></a>

## SMetaHumanCharacterEditorAssetsView::GetSelectedItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 405 · prototype

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetsView::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493069)

Комментарий исходника

```
Gets the array of selected items of the view.
```

<a id="sym-493179"></a>

## SMetaHumanCharacterEditorAssetsView::GetItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 408 · prototype

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetsView::GetItems() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493070)

Комментарий исходника

```
Gets the array of items of the view.
```

<a id="sym-493180"></a>

## SMetaHumanCharacterEditorAssetsView::GetLabel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 411 · function

```
FString SMetaHumanCharacterEditorAssetsView::GetLabel() const
```

AST · строки 411–411

```
411 Возвращает Label
```

<a id="sym-493181"></a>

## SMetaHumanCharacterEditorAssetsView::GetSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 414 · function

```
FName SMetaHumanCharacterEditorAssetsView::GetSlotName() const
```

AST · строки 414–414

```
414 Возвращает SlotName
```

<a id="sym-493182"></a>

## SMetaHumanCharacterEditorAssetsView::GetAssetViewToolPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 417 · function

```
TSharedPtr<SWidget> SMetaHumanCharacterEditorAssetsView::GetAssetViewToolPanel() const
```

AST · строки 417–417

```
417 Возвращает AssetViewToolPanel.IsValid() ? AssetViewToolPanel.Pin() : nullptr
```

<a id="sym-493183"></a>

## SMetaHumanCharacterEditorAssetsView::GetSlotToolPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 420 · function

```
TSharedPtr<SWidget> SMetaHumanCharacterEditorAssetsView::GetSlotToolPanel() const
```

AST · строки 420–420

```
420 Возвращает SlotToolPanel.IsValid() ? SlotToolPanel.Pin() : nullptr
```

<a id="sym-493184"></a>

## SMetaHumanCharacterEditorAssetsView::GetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 423 · prototype

```
float SMetaHumanCharacterEditorAssetsView::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493058)

Комментарий исходника

```
Gets the current scroll offset of the view.
```

<a id="sym-493185"></a>

## SMetaHumanCharacterEditorAssetsView::SetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 426 · prototype

```
void SMetaHumanCharacterEditorAssetsView::SetScrollOffset(float InScrollOffset)
```

[Разбор связанной реализации](symbols-0494.md#sym-493059)

Комментарий исходника

```
Sets the scroll offset of the view.
```

<a id="sym-493186"></a>

## SMetaHumanCharacterEditorAssetsView::IsExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 429 · prototype

```
bool SMetaHumanCharacterEditorAssetsView::IsExpanded() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493060)

Комментарий исходника

```
Gets the current expansions state of this asset view.
```

<a id="sym-493187"></a>

## SMetaHumanCharacterEditorAssetsView::SetExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 432 · prototype

```
void SMetaHumanCharacterEditorAssetsView::SetExpanded(bool bExpand)
```

[Разбор связанной реализации](symbols-0494.md#sym-493061)

Комментарий исходника

```
Sets the expansion state of the view.
```

<a id="sym-493188"></a>

## SMetaHumanCharacterEditorAssetsView::IsSlotExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 435 · prototype

```
bool SMetaHumanCharacterEditorAssetsView::IsSlotExpanded() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493062)

Комментарий исходника

```
Gets the current expansions state of the slot this asset view belongs.
```

<a id="sym-493189"></a>

## SMetaHumanCharacterEditorAssetsView::SetSlotExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 438 · prototype

```
void SMetaHumanCharacterEditorAssetsView::SetSlotExpanded(bool bExpand)
```

[Разбор связанной реализации](symbols-0494.md#sym-493063)

Комментарий исходника

```
Sets the expansion state of the slot this view belongs.
```

<a id="sym-493190"></a>

## SMetaHumanCharacterEditorAssetsView::PopulateListItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 441 · prototype

```
void SMetaHumanCharacterEditorAssetsView::PopulateListItems(const FMetaHumanObserverChanges & InChanges)
```

[Разбор связанной реализации](symbols-0494.md#sym-493064)

Комментарий исходника

```
Populates the list items array.
```

<a id="sym-493191"></a>

## SMetaHumanCharacterEditorAssetsView::SetFilter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 444 · prototype

```
void SMetaHumanCharacterEditorAssetsView::SetFilter(const FText & InNewSearchText)
```

[Разбор связанной реализации](symbols-0494.md#sym-493066)

Комментарий исходника

```
Sets the text filter for the view.
```

<a id="sym-493192"></a>

## SMetaHumanCharacterEditorAssetsView::SetItemSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 447 · prototype

```
void SMetaHumanCharacterEditorAssetsView::SetItemSelection(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem,bool bSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0494.md#sym-493067)

Комментарий исходника

```
Sets the given item as selected, if valid.
```

<a id="sym-493193"></a>

## SMetaHumanCharacterEditorAssetsView::ClearSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 450 · prototype

```
void SMetaHumanCharacterEditorAssetsView::ClearSelection()
```

[Разбор связанной реализации](symbols-0494.md#sym-493068)

Комментарий исходника

```
Clears the selection.
```

<a id="sym-493194"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 453 · prototype

```
void SMetaHumanCharacterEditorAssetsView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493071)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-493195"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 454 · prototype

```
void SMetaHumanCharacterEditorAssetsView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493072)

<a id="sym-493196"></a>

## SMetaHumanCharacterEditorAssetsView::OnDragOver

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 455 · prototype

```
FReply SMetaHumanCharacterEditorAssetsView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493073)

<a id="sym-493197"></a>

## SMetaHumanCharacterEditorAssetsView::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 456 · prototype

```
FReply SMetaHumanCharacterEditorAssetsView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493074)

<a id="sym-493198"></a>

## SMetaHumanCharacterEditorAssetsView::IsAssetFiltered

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 461 · prototype

```
bool SMetaHumanCharacterEditorAssetsView::IsAssetFiltered(const TSharedPtr<FMetaHumanCharacterAssetViewItem> & InAssetItem) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493078)

Комментарий исходника

```
True if the given asset data needs to be filtered.
```

<a id="sym-493199"></a>

## SMetaHumanCharacterEditorAssetsView::OnGenerateTile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 464 · prototype

```
TSharedRef<ITableRow> SMetaHumanCharacterEditorAssetsView::OnGenerateTile(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493080)

Комментарий исходника

```
Called each time an asset view tile is generated.
```

<a id="sym-493200"></a>

## SMetaHumanCharacterEditorAssetsView::OnDeletedFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 467 · prototype

```
void SMetaHumanCharacterEditorAssetsView::OnDeletedFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493081)

Комментарий исходника

```
Called when a folder has been deleted.
```

<a id="sym-493201"></a>

## SMetaHumanCharacterEditorAssetsView::CanDeleteFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 470 · prototype

```
bool SMetaHumanCharacterEditorAssetsView::CanDeleteFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493082)

Комментарий исходника

```
Called to get whether a folder can be deleted or not.
```

<a id="sym-493202"></a>

## SMetaHumanCharacterEditorAssetsView::OnDraggingAssetItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 473 · prototype

```
FReply SMetaHumanCharacterEditorAssetsView::OnDraggingAssetItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493083)

Комментарий исходника

```
Called when an asset view item is being dragged.
```

<a id="sym-493203"></a>

## SMetaHumanCharacterEditorAssetsView::GetDroppingAreaVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 476 · prototype

```
EVisibility SMetaHumanCharacterEditorAssetsView::GetDroppingAreaVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493084)

Комментарий исходника

```
Gets the visibility of the dropping area widgets.
```

<a id="sym-493204"></a>

## SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 479 · prototype

```
void SMetaHumanCharacterEditorAssetsView::HandleVirtualFolderAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0494.md#sym-493085)

Комментарий исходника

```
Handles the assets in the VirtualFolderItems array.
```

<a id="sym-493205"></a>

## SMetaHumanCharacterEditorAssetsView::SaveAssetToSectionFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 482 · prototype

```
UObject * SMetaHumanCharacterEditorAssetsView::SaveAssetToSectionFolder(const FAssetData & AssetData,const FString & FolderPath,bool bAllowMoving=false)
```

[Разбор связанной реализации](symbols-0494.md#sym-493087)

Комментарий исходника

```
Saves an asset in the given folder path, if valid.
```

<a id="sym-493206"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 582 · function

```
SMetaHumanCharacterEditorAssetViewsPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorAssetViewsPanel)
```

AST · строки 582–589

```
583 Инициализирует — : _AutoHeight(false) , _AllowDragging(true) , _AllowSlots(true) , _AllowMultiSelection(false) , _AllowSlotMultiSelection(true) , _ShowThumbnailType(false)
589 Пустое тело функции.
```

<a id="sym-493207"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 592 · prototype

```
SMetaHumanCharacterEditorAssetViewsPanel::SLATE_ATTRIBUTE(TArray<FMetaHumanCharacterAssetsSection>,AssetViewSections)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The array of sections used for creating asset views.
```

<a id="sym-493208"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 661 · prototype

```
SMetaHumanCharacterEditorAssetViewsPanel::SLATE_EVENT(FMetaHumanCharacterEditorOnGetSectionState,IsItemCompatible)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to get whether the item is compatible with a section.
```

<a id="sym-493209"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 684 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0494.md#sym-493089)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-493210"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAllItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 687 · prototype

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetViewsPanel::GetAllItems() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493090)

Комментарий исходника

```
Gets the array of all asset view items of this panel.
```

<a id="sym-493211"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetSelectedItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 690 · prototype

```
TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SMetaHumanCharacterEditorAssetViewsPanel::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493091)

Комментарий исходника

```
Gets the array of selected asset view items of this panel.
```

<a id="sym-493212"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetOwnerAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 693 · prototype

```
TSharedPtr<SMetaHumanCharacterEditorAssetsView> SMetaHumanCharacterEditorAssetViewsPanel::GetOwnerAssetView(TSharedPtr<FMetaHumanCharacterAssetViewItem> InSelectedItem) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493092)

Комментарий исходника

```
Gets the owner asset view of the given item, if valid.
```

<a id="sym-493213"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 696 · prototype

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsPanelStatus() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493093)

Комментарий исходника

```
Gets the status parameters of this panel.
```

<a id="sym-493214"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 699 · prototype

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorAssetViewsPanel::GetAssetViewsStatusArray() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493094)

Комментарий исходника

```
Gets an array of all the asset views status parameters.
```

<a id="sym-493215"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 702 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

[Разбор связанной реализации](symbols-0494.md#sym-493095)

Комментарий исходника

```
Sets the status of the panel according to the given parameters.
```

<a id="sym-493216"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 705 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::UpdateAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

[Разбор связанной реализации](symbols-0494.md#sym-493096)

Комментарий исходника

```
Sets the status of the asset views according to the given map.
```

<a id="sym-493217"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::RequestRefresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 708 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::RequestRefresh()
```

[Разбор связанной реализации](symbols-0494.md#sym-493099)

Комментарий исходника

```
Requests the refreshing of the panel.
```

<a id="sym-493218"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnKeyDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 711 · prototype

```
FReply SMetaHumanCharacterEditorAssetViewsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493100)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-493219"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 715 · prototype

```
UTexture2D * SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData(const FAssetData & InAssetData,EMetaHumanCharacterThumbnailCameraPosition InCameraPosition)
```

[Разбор связанной реализации](symbols-0494.md#sym-493102)

Комментарий исходника

```
Loads the thumbnail of an asset as a texture, using the given camera position.
```

<a id="sym-493220"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 719 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0494.md#sym-493103)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-493221"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 720 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0494.md#sym-493104)

<a id="sym-493222"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::MakeAssetViewsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 725 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::MakeAssetViewsPanel()
```

[Разбор связанной реализации](symbols-0494.md#sym-493105)

Комментарий исходника

```
Makes the asset views panel, using the stored parameters.
```

<a id="sym-493223"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 728 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewsSlot(const FName & SlotName)
```

[Разбор связанной реализации](symbols-0494.md#sym-493106)

Комментарий исходника

```
Generates an asset view slot with the given slot name.
```

<a id="sym-493224"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 731 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetView(const TArray<FMetaHumanCharacterAssetsSection> & Sections,const FName & SlotName,const TSharedPtr<SWidget> & AssetViewToolPanel=nullptr,const TSharedPtr<SWidget> & SlotToolPanel=nullptr,bool bHasVirtualFolder=false)
```

[Разбор связанной реализации](symbols-0494.md#sym-493108)

Комментарий исходника

```
Generates an asset view slot with the given slot name.
```

<a id="sym-493225"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSectionToolbar

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 734 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateSectionToolbar() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493110)

Комментарий исходника

```
Generates the toolbar for an asset view section.
```

<a id="sym-493226"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 737 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorAssetViewsPanel::GenerateSettingsMenuWidget()
```

[Разбор связанной реализации](symbols-0494.md#sym-493111)

Комментарий исходника

```
Generates the settings menu widget for this panel.
```

<a id="sym-493227"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewNameLabel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 740 · prototype

```
FString SMetaHumanCharacterEditorAssetViewsPanel::GenerateAssetViewNameLabel(const TArray<FMetaHumanCharacterAssetsSection> & Sections,const FName & SlotName,bool bHasVirtualFolder=false) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493115)

Комментарий исходника

```
Generates an asset view name label using the given parameters.
```

<a id="sym-493228"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::PopulateSlotNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 743 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::PopulateSlotNames()
```

[Разбор связанной реализации](symbols-0494.md#sym-493116)

Комментарий исходника

```
Populates the slot names array.
```

<a id="sym-493229"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetSectionsBySlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 746 · prototype

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorAssetViewsPanel::GetSectionsBySlotName(const FName & SlotName) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493117)

Комментарий исходника

```
Gets the owner section of the slot with the given slot name.
```

<a id="sym-493230"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::GetSettingsMenuName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 749 · function

```
FName SMetaHumanCharacterEditorAssetViewsPanel::GetSettingsMenuName() const
```

AST · строки 749–749

```
749 Возвращает FName(TEXT("MetaHumanCharacter.AssetViewsPanel.Menu"))
```

<a id="sym-493231"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnSearchBoxTextChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 752 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnSearchBoxTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0494.md#sym-493118)

Комментарий исходника

```
Called when the search box text has changed.
```

<a id="sym-493232"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 755 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnItemSelectionChanged(TSharedPtr<FMetaHumanCharacterAssetViewItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0494.md#sym-493119)

Комментарий исходника

```
Called when the item selection of and asset view has changed.
```

<a id="sym-493233"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnThumbnailTypeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 758 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnThumbnailTypeChanged()
```

[Разбор связанной реализации](symbols-0494.md#sym-493121)

Комментарий исходника

```
Called when the thumbnail type has changed.
```

<a id="sym-493234"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 761 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::OnSetCharacterThumbnailType(EMetaHumanCharacterThumbnailCameraPosition NewThumbnailType)
```

[Разбор связанной реализации](symbols-0494.md#sym-493122)

Комментарий исходника

```
Called when the user changes the thumbnail type to be displayed for the character.
```

<a id="sym-493235"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 764 · prototype

```
ECheckBoxState SMetaHumanCharacterEditorAssetViewsPanel::IsCharacterThumbnailTypeChecked(EMetaHumanCharacterThumbnailCameraPosition ThumbnailType) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493123)

Комментарий исходника

```
Gets the check state of the given thumbnail type.
```

<a id="sym-493236"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::OpenProjectSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 767 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::OpenProjectSettings()
```

[Разбор связанной реализации](symbols-0494.md#sym-493124)

Комментарий исходника

```
Opens the project settings menu.
```

<a id="sym-493237"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::ToggleShowFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 770 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::ToggleShowFolders()
```

[Разбор связанной реализации](symbols-0494.md#sym-493125)

Комментарий исходника

```
Toggles the show folders option state.
```

<a id="sym-493238"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::Refresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 773 · prototype

```
void SMetaHumanCharacterEditorAssetViewsPanel::Refresh()
```

[Разбор связанной реализации](symbols-0494.md#sym-493126)

Комментарий исходника

```
Refreshes the panel asset views widgets.
```

<a id="sym-493239"></a>

## SMetaHumanCharacterEditorAssetViewsPanel::ThumbnailToTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorAssetViewsPanel.h, строка 776 · prototype

```
UTexture2D * SMetaHumanCharacterEditorAssetViewsPanel::ThumbnailToTexture(const class FObjectThumbnail * InThumbnailObject)
```

[Разбор связанной реализации](symbols-0494.md#sym-493101)

Комментарий исходника

```
Gets the thumbnail texture from a given thumbnail object.
```

<a id="sym-493240"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 40 · function

```
void SMetaHumanCharacterEditorBlendToolThumbnail::Construct(const FArguments & InArgs,int32 InItemIndex)
```

AST · строки 40–122

```
42 Записывает в OnItemContentSetDelegate значение InArgs._OnItemContentSet
43 Записывает в OnItemDeletedDelegate значение InArgs._OnItemDeleted
45 Записывает в ItemIndex значение InItemIndex
47 Записывает в DefaultBrush значение FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.DefaultBrush")
48 Записывает в SelectedBrush значение FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.SelectedBrush")
50 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(128)
51 Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(nullptr, 112.f, 112.f, ThumbnailPool)
53 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
54 Записывает в ThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::AssetName
56 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SMetaHumanCharacterEditorBlendToolThumbnail::GetBorderBrush) .Padding(2.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(100.f) .WidthOverride(100.f) [ SNew(SOverlay) // Thumbnail main section +SOverlay::Slot() [ SAssignNew(ThumbnailContainerBox, SBox) [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ] // Thumbnail overlay section + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SVerticalBox) // Thumbnail delete button section +SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SMetaHumanCharacterEditorBlendToolThumbnail::OnDeleteButtonClicked) .Visibility(this, &SMetaHumanCharacterEditorBlendToolThumbnail::GetDeleteButtonVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.X")) ] ] ] ] ] // Thumbnail Label section + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailNameAsText) .Font(FAppStyle::GetFontStyle("ContentBrowser.AssetTileViewNameFont")) .OverflowPolicy(ETextOverflowPolicy::MultilineEllipsis) ] ] ]
```

<a id="sym-493241"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailAssetData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 124 · function

```
FAssetData SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailAssetData() const
```

AST · строки 124–133

```
126 Объявляет — FAssetData AssetData;
127 Если (AssetThumbnail.IsValid())
129   Записывает в AssetData значение AssetThumbnail->GetAssetData()
132 Возвращает AssetData
```

<a id="sym-493242"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 135 · function

```
void SMetaHumanCharacterEditorBlendToolThumbnail::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 135–140

```
137 Записывает в bIsDragging значение true
139 Вызывает ChildSlot.SetPadding(FMargin(-2.f))
```

<a id="sym-493243"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 142 · function

```
void SMetaHumanCharacterEditorBlendToolThumbnail::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 142–147

```
144 Записывает в bIsDragging значение false
146 Вызывает ChildSlot.SetPadding(FMargin(0.f))
```

<a id="sym-493244"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 149 · function

```
FReply SMetaHumanCharacterEditorBlendToolThumbnail::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 149–167

```
151 Записывает в bIsDragging значение false
153 Объявляет — TSharedPtr<FMetaHumanCharacterAssetViewItemDragDropOp> AssetDragDropOperation = DragDropEvent.GetOperationAs<FMetaHumanCharacterAssetViewItemDragDropOp>();
154 Если (!AssetDragDropOperation.IsValid() || !AssetThumbnail.IsValid() || !ThumbnailContainerBox.IsValid())
156   Возвращает FReply::Handled()
159 Объявляет — const TSharedPtr<FMetaHumanCharacterAssetViewItem>& AssetItem = AssetDragDropOperation->AssetItem;
160 Если (!AssetItem.IsValid())
162   Возвращает FReply::Handled()
165 Вызывает SetContent(AssetItem)
166 Возвращает FReply::Handled()
```

<a id="sym-493245"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::SetContent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 169 · function

```
void SMetaHumanCharacterEditorBlendToolThumbnail::SetContent(const TSharedPtr<FMetaHumanCharacterAssetViewItem> & InAssetItem)
```

AST · строки 169–191

```
171 Если (!InAssetItem.IsValid() || !AssetThumbnail.IsValid() || !ThumbnailContainerBox.IsValid())
173   Завершает вызов без значения
176 Объявляет — const FAssetData& AssetData = InAssetItem->AssetData;
177 Вызывает AssetThumbnail->SetAsset(AssetData)
178 Если (InAssetItem->ThumbnailImageOverride.IsValid())
180   Вызывает ThumbnailContainerBox->SetContent(GenerateThumbnailWidget(InAssetItem))
182 Иначе
184   Вызывает AssetThumbnail->SetRealTime(true)
185   Вызывает AssetThumbnail->RefreshThumbnail()
187   Вызывает ThumbnailContainerBox->SetContent(AssetThumbnail->MakeThumbnailWidget())
190 Вызывает OnItemContentSetDelegate.ExecuteIfBound(AssetData, ItemIndex)
```

<a id="sym-493246"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 193 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget(TSharedPtr<FMetaHumanCharacterAssetViewItem> AssetItem)
```

AST · строки 193–251

```
195 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNew(SImage) .Image(FAppStyle::GetDefaultBrush());
199 Если (!AssetItem.IsValid() || !AssetItem->ThumbnailImageOverride.IsValid())
201   Возвращает ThumbnailWidget.ToSharedRef()
204 Объявляет — const UObject* AssetItemObject = AssetItem->AssetData.GetAsset();
206 Если (IsValid(AssetItemObject))
208   Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
209   Объявляет — const TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetItemObject->GetClass()).Pin();
210   Объявляет — FLinearColor AssetColor = FLinearColor::White;
211   Если (AssetTypeActions.IsValid())
213     Записывает в AssetColor значение AssetTypeActions->GetTypeColor()
216   Записывает в ThumbnailWidget значение SNew(SOverlay) // Thumbnail image section + SOverlay::Slot() [ SNew(SImage) .Image_Lambda([AssetItem]() -> const FSlateBrush* { if (AssetItem.IsValid()) { return FDeferredCleanupSlateBrush::TrySlateBrush(AssetItem->ThumbnailImageOverride); } return nullptr; }) ] // Color strip section + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SBox) .HeightOverride(2.f) .Padding(1.8f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(AssetColor) ] ]
250 Возвращает ThumbnailWidget.ToSharedRef()
```

<a id="sym-493247"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget::__anon57723e6c0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 224 · function

```
const FSlateBrush * SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget::__anon57723e6c0102()
```

Лямбда AST · строки 224–231

```
223 Захват лямбды — [AssetItem]
225 Если (AssetItem.IsValid())
227   Возвращает FDeferredCleanupSlateBrush::TrySlateBrush(AssetItem->ThumbnailImageOverride)
230 Возвращает nullptr
```

<a id="sym-493248"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 253 · function

```
const FSlateBrush * SMetaHumanCharacterEditorBlendToolThumbnail::GetBorderBrush() const
```

AST · строки 253–256

```
255 Возвращает IsHovered() || bIsDragging ? SelectedBrush : DefaultBrush
```

<a id="sym-493249"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailNameAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 258 · function

```
FText SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailNameAsText() const
```

AST · строки 258–269

```
260 Объявляет — const FText InvalidNameText = LOCTEXT("BlendToolPanel_InvalidNameText", "None");
262 Если (AssetThumbnail.IsValid())
264   Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
265   Возвращает IsValid(AssetData.GetAsset()) ? FText::FromName(AssetData.AssetName) : InvalidNameText
268 Возвращает InvalidNameText
```

<a id="sym-493250"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetDeleteButtonVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 271 · function

```
EVisibility SMetaHumanCharacterEditorBlendToolThumbnail::GetDeleteButtonVisibility() const
```

AST · строки 271–274

```
273 Возвращает AssetThumbnail.IsValid() && IsValid(AssetThumbnail->GetAsset()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-493251"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDeleteButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 276 · function

```
FReply SMetaHumanCharacterEditorBlendToolThumbnail::OnDeleteButtonClicked()
```

AST · строки 276–287

```
278 Если (AssetThumbnail.IsValid())
280   Вызывает AssetThumbnail->SetAsset(nullptr)
281   Вызывает AssetThumbnail->RefreshThumbnail()
283   Вызывает ThumbnailContainerBox->SetContent(AssetThumbnail->MakeThumbnailWidget())
285 Вызывает OnItemDeletedDelegate.ExecuteIfBound(ItemIndex)
286 Возвращает FReply::Handled()
```

<a id="sym-493252"></a>

## SMetaHumanCharacterEditorBlendToolPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 289 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::Construct(const FArguments & InArgs,UMetaHumanCharacter * InCharacter,UMetaHumanCharacterEditorMeshBlendTool * InBlendTool)
```

AST · строки 289–591

```
291 Записывает в VirtualFolderSlotName значение InArgs._VirtualFolderSlotName
292 Записывает в OnItemActivatedDelegate значение InArgs._OnItemActivated
293 Записывает в OnOverrideItemThumbnailDelegate значение InArgs._OnOverrideItemThumbnail
294 Записывает в OnFilterAssetDataDelegate значение InArgs._OnFilterAssetData
295 Записывает в OnItemApplyHeadOnlyDelegate значение InArgs._OnItemApplyHeadOnly
296 Записывает в OnItemApplyBodyOnlyDelegate значение InArgs._OnItemApplyBodyOnly
298 Записывает в CharacterWeakPtr значение InCharacter
299 Записывает в BlendToolWeakPtr значение InBlendTool
301 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
302 Если (!MetaHumanEditorSettings->GetOnPresetsDirectoriesChanged().IsBoundToObject(this))
304   Вызывает MetaHumanEditorSettings->GetOnPresetsDirectoriesChanged().BindSP(this, &SMetaHumanCharacterEditorBlendToolPanel::OnPresetsDirectoriesChanged)
307 Объявляет — const auto CreateBlendToolThumbnail = [this, InArgs](int32 InItemIndex) { const TSharedRef<SMetaHumanCharacterEditorBlendToolThumbnail> BlendToolThumbnail = SNew(SMetaHumanCharacterEditorBlendToolThumbnail, InItemIndex) .OnItemContentSet(InArgs._OnItemContentSet) .OnItemDeleted(InArgs._OnItemDeleted) .ToolTipText(LOCTEXT("BlendToolThumbnailToolTip", "Drag up to three different MetaHuman presets here to be able to mix and match their features on your current MetaHuman.")); BlendToolThumbnails.Add(BlendToolThumbnail); return BlendToolThumbnail; };
319 Операция — ChildSlot [ SNew(SVerticalBox) // Blend Tool Thumbnails section + SVerticalBox::Slot() .Padding(0.f, 20.f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) // Left side - Overlay with background and buttons + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) // Background image section + SOverlay::Slot() [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.BlendTool.Human"))) ] // Buttons section + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0,7,0,0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed, true) .ToolTipText(LOCTEXT("CameraFocusHeadButtonToolTip", "Click to focus the camera on the head.")) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.BlendTool.Camera"))) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0,40,0,0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed, false) .ToolTipText(LOCTEXT("CameraFocusBodyButtonToolTip", "Click to focus the camera on the body.")) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.BlendTool.Camera"))) ] ] ] ] // Right side - Thumbnails section + SHorizontalBox::Slot() .AutoWidth() .Padding(20,10,0,10) [ SNew(SVerticalBox) // Head thumbnails and circle + SVerticalBox::Slot() [ SNew(SOverlay) // Background image section + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(250.f, 250.f)) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.BlendTool.Circle"))) ] // Thumbnails section + SOverlay::Slot() .Padding(4.f) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(0.f, -80.f)) .AutoSize(true) [ SNew(SBox) .WidthOverride(100.f) .HeightOverride(130.f) [ CreateBlendToolThumbnail(0) ] ] + SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-90.f, 70.f)) .AutoSize(true) [ SNew(SBox) .WidthOverride(100.f) .HeightOverride(130.f) [ CreateBlendToolThumbnail(1) ] ] + SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(90.f, 70.f)) .AutoSize(true) [ SNew(SBox) .WidthOverride(100.f) .HeightOverride(130.f) [ CreateBlendToolThumbnail(2) ] ] ] ] ] ] // Reset buttons + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorBlendToolPanel::OnResetHeadButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("BlendToolViewResetHeadToolTip", "Resets all head blend and sculpt parameters back to their default values, clearing any manual head customisation.")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BlendToolViewResetHeadText", "Reset Head")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] + SHorizontalBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorBlendToolPanel::OnResetBodyButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("BlendToolViewResetBodyToolTip", "Resets all body blend, sculpt and parameter settings back to their default values, clearing any manual body customisation.")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BlendToolViewResetBodyText", "Reset Body")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ] // New Preset button + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorBlendToolPanel::OnSavePresetButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("BlendToolViewSavePresetToolTip", "Saves the current MetaHuman configuration as a named preset in your personal library, so it can be reused or blended from in future sessions.")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BlendToolViewNewPresetText", "New Preset")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] // Presets View section + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(AssetViewsPanel, SMetaHumanCharacterEditorAssetViewsPanel) .AllowDragging(true) .AllowSlots(false) .AllowMultiSelection(false) .AllowSlotMultiSelection(false) .ShowThumbnailType(true) .AssetViewSections(this, &SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections) .ExcludedObjects({ InCharacter }) .VirtualFolderClassesToFilter({ UMetaHumanCharacter::StaticClass() }) .OnPopulateAssetViewsItems(this, &SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems) .OnProcessDroppedFolders(this, &SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders) .OnItemDeleted(this, &SMetaHumanCharacterEditorBlendToolPanel::OnBlendToolVirtualItemDeleted) .CanDeleteItem(this, &SMetaHumanCharacterEditorBlendToolPanel::CanDeleteBlendToolVirtualItem) .OnFolderDeleted(this, &SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted) .CanDeleteFolder(this, &SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder) .OnHadleVirtualItem(this, &SMetaHumanCharacterEditorBlendToolPanel::OnHandleBlendVirtualItem) .OnItemActivated(OnItemActivatedDelegate) .OnOverrideThumbnail(OnOverrideItemThumbnailDelegate) .OnItemApplyHeadOnly(OnItemApplyHeadOnlyDelegate) .OnItemApplyBodyOnly(OnItemApplyBodyOnlyDelegate) ] ]
```

<a id="sym-493253"></a>

## SMetaHumanCharacterEditorBlendToolPanel::Construct::__anon57723e6c0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 308 · function

```
SMetaHumanCharacterEditorBlendToolPanel::Construct::__anon57723e6c0202(int32 InItemIndex)
```

Лямбда AST · строки 308–317

```
307 Захват лямбды — [this, InArgs]
309 Объявляет — const TSharedRef<SMetaHumanCharacterEditorBlendToolThumbnail> BlendToolThumbnail = SNew(SMetaHumanCharacterEditorBlendToolThumbnail, InItemIndex) .OnItemContentSet(InArgs._OnItemContentSet) .OnItemDeleted(InArgs._OnItemDeleted) .ToolTipText(LOCTEXT("BlendToolThumbnailToolTip", "Drag up to three different MetaHuman presets here to be able to mix and match their features on your current MetaHuman."));
315 Вызывает BlendToolThumbnails.Add(BlendToolThumbnail)
316 Возвращает BlendToolThumbnail
```

<a id="sym-493254"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetBlendableItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 593 · function

```
TArray<FAssetData> SMetaHumanCharacterEditorBlendToolPanel::GetBlendableItems() const
```

AST · строки 593–611

```
595 Объявляет — TArray<FAssetData> ItemsData;
596 Перебор — for (const TSharedPtr<SMetaHumanCharacterEditorBlendToolThumbnail>& BlendToolThumbnail : BlendToolThumbnails)
598   Если (!BlendToolThumbnail.IsValid())
600     Переходит к следующей итерации — continue;
603   Объявляет — const FAssetData AssetData = BlendToolThumbnail->GetThumbnailAssetData();
604   Если (AssetData.IsValid())
606     Вызывает ItemsData.Add(AssetData)
610 Возвращает ItemsData
```

<a id="sym-493255"></a>

## SMetaHumanCharacterEditorBlendToolPanel::RestorePresets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 613 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::RestorePresets(const TArray<TSoftObjectPtr<UMetaHumanCharacter>> & InPresets)
```

AST · строки 613–643

```
615 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
617 Цикл — for (int32 Index = 0; Index < InPresets.Num(); ++Index)
619   Если (!BlendToolThumbnails.IsValidIndex(Index))
621     Выходит из ближайшего цикла или switch — break;
624   Объявляет — const TSoftObjectPtr<UMetaHumanCharacter>& Preset = InPresets[Index];
625   Если (Preset.IsNull())
627     Переходит к следующей итерации — continue;
630   Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(Preset.ToSoftObjectPath());
631   Если (!AssetData.IsValid())
633     Переходит к следующей итерации — continue;
636   Объявляет — TSharedPtr<FMetaHumanCharacterAssetViewItem> AssetItem = MakeShared<FMetaHumanCharacterAssetViewItem>(AssetData, NAME_None, FMetaHumanPaletteItemKey{}, nullptr, true);
637   Вызывает OnOverrideItemThumbnailDelegate.ExecuteIfBound(AssetItem)
638   Если (BlendToolThumbnails[Index].IsValid())
640     Вызывает BlendToolThumbnails[Index]->SetContent(AssetItem)
```

<a id="sym-493256"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetCharacterIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 645 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorBlendToolPanel::GetCharacterIndividualAssets() const
```

AST · строки 645–675

```
647 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
649 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.IsValid() ? CharacterWeakPtr.Get() : nullptr;
650 Если (!Character)
652   Возвращает Items
655 Объявляет — const FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(VirtualFolderSlotName);
656 Если (!IndividualAssets)
658   Возвращает Items
661 Перебор — for (TSoftObjectPtr<UMetaHumanCharacter> Item : IndividualAssets->Characters)
663   Если (!Item.IsValid())
665     Переходит к следующей итерации — continue;
668   Объявляет — const FAssetData AssetData = FAssetData(Item.Get());
669   Объявляет — const bool bIsItemValid = true;
670   Объявляет — const FMetaHumanCharacterAssetViewItem AssetItem(AssetData, NAME_None, FMetaHumanPaletteItemKey(), nullptr, bIsItemValid);
671   Вызывает Items.Add(AssetItem)
674 Возвращает Items
```

<a id="sym-493257"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 677 · function

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections() const
```

AST · строки 677–730

```
679 Объявляет — TArray<FMetaHumanCharacterAssetsSection> Sections;
681 Объявляет — auto MakeSection = [](const FDirectoryPath& PathToMonitor) { const TArray<TSubclassOf<UObject>> ClassesToFiler = { UMetaHumanCharacter::StaticClass() }; FMetaHumanCharacterAssetsSection Section; Section.ClassesToFilter = ClassesToFiler; Section.ContentDirectoryToMonitor = PathToMonitor; Section.SlotName = NAME_None; return Section; };
694 Если (FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled())
696   Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* Settings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
697   Перебор — for (const FDirectoryPath& Path : Settings->PresetDirectories)
699     Вызывает Sections.AddUnique(MakeSection(Path))
704 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
705 Перебор — for (const FDirectoryPath& Path : Settings->PresetsDirectories)
707   Вызывает Sections.AddUnique(MakeSection(Path))
711 Возвращает Sections.FilterByPredicate([](const FMetaHumanCharacterAssetsSection& Section) { FString LongPackageName; // Check if we provided the long package name if (!FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName)) { return false; } if (Section.ClassesToFilter.IsEmpty()) { return false; } return true; })
```

<a id="sym-493258"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections::__anon57723e6c0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 682 · function

```
SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections::__anon57723e6c0302(const FDirectoryPath& PathToMonitor)
```

Лямбда AST · строки 682–691

```
681 Захват лямбды — []
683 Объявляет — const TArray<TSubclassOf<UObject>> ClassesToFiler = { UMetaHumanCharacter::StaticClass() };
685 Объявляет — FMetaHumanCharacterAssetsSection Section;
686 Записывает в Section.ClassesToFilter значение ClassesToFiler
687 Записывает в Section.ContentDirectoryToMonitor значение PathToMonitor
688 Записывает в Section.SlotName значение NAME_None
690 Возвращает Section
```

<a id="sym-493259"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections::__anon57723e6c0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 712 · function

```
SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections::__anon57723e6c0402(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 712–729

```
711 Захват лямбды — []
713 Объявляет — FString LongPackageName;
716 Если (!FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName))
720   Возвращает false
723 Если (Section.ClassesToFilter.IsEmpty())
725   Возвращает false
728 Возвращает true
```

<a id="sym-493260"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 732 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

AST · строки 732–770

```
734 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
736 Если (InSection.ContentDirectoryToMonitor.Path == TEXT("Individual Assets"))
738   Вызывает Items.Append(GetCharacterIndividualAssets())
739   Возвращает Items
742 Объявляет — TArray<FAssetData> FoundAssets;
743 Вызывает FMetaHumanCharacterAssetObserver::Get().GetAssets( FName(InSection.ContentDirectoryToMonitor.Path), TSet(InSection.ClassesToFilter), FoundAssets)
749 Вызывает FoundAssets.Sort([](const FAssetData& AssetA, const FAssetData& AssetB) { return AssetA.AssetName.Compare(AssetB.AssetName) < 0; })
754 Перебор — for (const FAssetData& Asset : FoundAssets)
756   Объявляет — bool bFilterAsset = false;
757   Если (OnFilterAssetDataDelegate.IsBound())
759     Записывает в bFilterAsset значение OnFilterAssetDataDelegate.Execute(Asset)
762   Если (!bFilterAsset)
764     Объявляет — const bool bIsItemValid = true;
765     Вызывает Items.Add(FMetaHumanCharacterAssetViewItem(Asset, InSection.SlotName, FMetaHumanPaletteItemKey(), nullptr, bIsItemValid))
769 Возвращает Items
```

<a id="sym-493261"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems::__anon57723e6c0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 750 · function

```
SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems::__anon57723e6c0502(const FAssetData& AssetA, const FAssetData& AssetB)
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — []
751 Возвращает AssetA.AssetName.Compare(AssetB.AssetName) < 0
```

<a id="sym-493262"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 772 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 772–806

```
774 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
775 Если (!MetaHumanEditorSettings || Items.IsEmpty())
777   Завершает вызов без значения
780 Перебор — for (const FContentBrowserItem& Item : Items)
782   Если (!Item.IsFolder())
784     Переходит к следующей итерации — continue;
787   Объявляет — const FString Path = Item.GetInternalPath().ToString();
788   Объявляет — const bool bAlreadyContinsPath = MetaHumanEditorSettings->PresetsDirectories.ContainsByPredicate( [Path, InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == Path; });
795   Если (!bAlreadyContinsPath)
797     Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, PresetsDirectories));
798     Вызывает MetaHumanEditorSettings->PreEditChange(Property)
800     Вызывает MetaHumanEditorSettings->PresetsDirectories.Add(FDirectoryPath(Path))
802     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
803     Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-493263"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders::__anon57723e6c0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 791 · function

```
SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders::__anon57723e6c0602(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — [Path, InSection]
792 Возвращает DirectoryPath.Path == Path
```

<a id="sym-493264"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnBlendToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 808 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::OnBlendToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 808–830

```
810 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.IsValid() ? CharacterWeakPtr.Get() : nullptr;
811 Если (!AssetViewsPanel.IsValid() || !Character || !Item.IsValid())
813   Завершает вызов без значения
816 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
817 Объявляет — FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(VirtualFolderSlotName);
818 Если (!CharacterItem || !IndividualAssets)
820   Завершает вызов без значения
823 Если (IndividualAssets->Characters.Contains(CharacterItem))
825   Вызывает Character->Modify()
826   Вызывает IndividualAssets->Characters.Remove(TNotNull<UMetaHumanCharacter*>(CharacterItem))
828   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-493265"></a>

## SMetaHumanCharacterEditorBlendToolPanel::CanDeleteBlendToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 832 · function

```
bool SMetaHumanCharacterEditorBlendToolPanel::CanDeleteBlendToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 832–848

```
834 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.IsValid() ? CharacterWeakPtr.Get() : nullptr;
835 Если (!Character || !Item.IsValid() || !Item->AssetData.IsAssetLoaded())
837   Возвращает false
840 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
841 Объявляет — FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(VirtualFolderSlotName);
842 Если (!CharacterItem || !IndividualAssets)
844   Возвращает false
847 Возвращает IndividualAssets->Characters.Contains(CharacterItem)
```

<a id="sym-493266"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 850 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

AST · строки 850–869

```
852 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
853 Если (!MetaHumanEditorSettings)
855   Завершает вызов без значения
858 Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, PresetsDirectories));
859 Вызывает MetaHumanEditorSettings->PreEditChange(Property)
861 Вызывает MetaHumanEditorSettings->PresetsDirectories.SetNum(Algo::RemoveIf(MetaHumanEditorSettings->PresetsDirectories, [InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path; }))
867 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
868 Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-493267"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted::__anon57723e6c0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 863 · function

```
SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted::__anon57723e6c0702(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — [InSection]
864 Возвращает DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path
```

<a id="sym-493268"></a>

## SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 871 · function

```
bool SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 871–884

```
873 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
874 Если (!MetaHumanEditorSettings)
876   Возвращает false
879 Возвращает Algo::FindByPredicate(MetaHumanEditorSettings->PresetsDirectories, [InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path; }) != nullptr
```

<a id="sym-493269"></a>

## SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder::__anon57723e6c0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 881 · function

```
SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder::__anon57723e6c0802(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 881–883

```
880 Захват лямбды — [InSection]
882 Возвращает DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path
```

<a id="sym-493270"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnHandleBlendVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 886 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::OnHandleBlendVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 886–906

```
888 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.IsValid() ? CharacterWeakPtr.Get() : nullptr;
889 Если (!Character || !Item.IsValid())
891   Завершает вызов без значения
894 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
895 Если (!CharacterItem)
897   Завершает вызов без значения
900 Объявляет — FMetaHumanCharacterIndividualAssets& IndividualAssets = Character->CharacterIndividualAssets.FindOrAdd(VirtualFolderSlotName);
901 Если (!IndividualAssets.Characters.Contains(CharacterItem))
903   Вызывает Character->Modify()
904   Вызывает IndividualAssets.Characters.Add(TNotNull<UMetaHumanCharacter*>(CharacterItem))
```

<a id="sym-493271"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPresetsDirectoriesChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 908 · function

```
void SMetaHumanCharacterEditorBlendToolPanel::OnPresetsDirectoriesChanged()
```

AST · строки 908–914

```
910 Если (AssetViewsPanel.IsValid())
912   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-493272"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 916 · function

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed(bool bShouldFocusFace)
```

AST · строки 916–937

```
918 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.Get();
919 Если (!Character)
921   Возвращает FReply::Handled()
924 Объявляет — UMetaHumanCharacterEditorSubsystem* MetaHumanCharacterEditorSubsystem = UMetaHumanCharacterEditorSubsystem::Get();
925 Если (!MetaHumanCharacterEditorSubsystem)
927   Возвращает FReply::Handled()
930 Объявляет — const EMetaHumanCharacterCameraFrame FrameToFocus = bShouldFocusFace ? EMetaHumanCharacterCameraFrame::Face : EMetaHumanCharacterCameraFrame::Body;
934 Вызывает MetaHumanCharacterEditorSubsystem->OnCameraFocusRequested(Character).ExecuteIfBound(Character, FrameToFocus)
936 Возвращает FReply::Handled()
```

<a id="sym-493273"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnSavePresetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 939 · function

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnSavePresetButtonClicked()
```

AST с фрагментами · строки 939–1067

```
941 Объявляет — UMetaHumanCharacter* Character = CharacterWeakPtr.Get();
942 Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
943 Если (!Character || !Subsystem)
945   Возвращает FReply::Handled()
949 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
951 Объявляет — FString OutPackageName;
952 Объявляет — FString OutAssetName;
953 Вызывает AssetTools.CreateUniqueAssetName( FPackageName::GetLongPackagePath(Character->GetPackage()->GetPathName()) / Character->GetName(), TEXT(""), OutPackageName, OutAssetName)
957 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
958 Записывает в SaveAssetDialogConfig.DefaultPath значение FPackageName::GetLongPackagePath(OutPackageName)
959 Записывает в SaveAssetDialogConfig.DefaultAssetName значение OutAssetName
960 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UMetaHumanCharacter::StaticClass()->GetClassPathName())
961 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
962 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SavePresetTitle", "Save Blended Preset")
964 Объявляет — const FString AssetPathAndName = IContentBrowserSingleton::Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
965 Если (AssetPathAndName.IsEmpty())
967   Возвращает FReply::Handled()
970 Объявляет — const FString SaveAssetName = FPackageName::ObjectPathToPathWithinPackage(AssetPathAndName);
971 Объявляет — const FString SaveAssetDir = FPackageName::GetLongPackagePath(AssetPathAndName);
974 Объявляет — const FString TargetObjectPath = FString::Printf(TEXT("%s.%s"), *(SaveAssetDir / SaveAssetName), *SaveAssetName);
975 Если (FindObject<UObject>(nullptr, *TargetObjectPath) == Character)
977   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("SavePresetOverSelfMessage", "The blended preset cannot overwrite the MetaHuman Character currently being edited. Choose a different path."), LOCTEXT("SavePresetOverSelfTitle", "Save Blended Preset"))
981   Возвращает FReply::Handled()
985 Объявляет — UObject* DuplicatedObject = AssetTools.DuplicateAsset(SaveAssetName, SaveAssetDir, Character);
986 Объявляет — UMetaHumanCharacter* NewCharacter = Cast<UMetaHumanCharacter>(DuplicatedObject);
987 Если (!NewCharacter)
989   Возвращает FReply::Handled()
995 Объявляет — TSharedRef<const FMetaHumanCharacterIdentity::FState> FaceState = Subsystem->GetFaceState(Character);
996 Объявляет — FSharedBuffer FaceStateData;
997 Вызывает FaceState->Serialize(FaceStateData)
998 Вызывает NewCharacter->SetFaceStateData(FaceStateData)
999 Записывает в NewCharacter->FaceEvaluationSettings.GlobalDelta значение FaceState->GetSettings().GlobalVertexDeltaScale()
1000 Записывает в NewCharacter->FaceEvaluationSettings.HighFrequencyDelta значение FaceState->GetSettings().GlobalHighFrequencyScale()
1001 Записывает в NewCharacter->FaceEvaluationSettings.HeadScale значение FaceState->GetFaceScale()
1003 Объявляет — TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> BodyState = Subsystem->GetBodyState(Character);
1004 Объявляет — FSharedBuffer BodyStateData;
1005 Вызывает BodyState->Serialize(BodyStateData)
1006 Вызывает NewCharacter->SetBodyStateData(BodyStateData)
1008 Объявляет — UPackage* NewPackage = NewCharacter->GetPackage();
1009 Если (!NewPackage)
1011   Возвращает FReply::Handled()
1014 Если (!Subsystem->TryAddObjectToEdit(NewCharacter))
1016   Возвращает FReply::Handled()
1018 Операция — ON_SCOPE_EXIT { Subsystem->RemoveObjectToEdit(NewCharacter); }
1025 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename( NewPackage->GetName(), FPackageName::GetAssetPackageExtension());
1027 Объявляет — FSavePackageArgs SaveArgs;
1028 Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
1029 Вызывает UPackage::SavePackage(NewPackage, NewCharacter, *PackageFilename, SaveArgs)
1033 Объявляет — FMetaHumanCharacterIndividualAssets& IndividualAssets = Character->CharacterIndividualAssets.FindOrAdd(VirtualFolderSlotName);
1035 Если (!IndividualAssets.Characters.Contains(NewCharacter))
1037   Вызывает IndividualAssets.Characters.Insert(TNotNull<UMetaHumanCharacter*>(NewCharacter), 0)
1038   Вызывает Character->Modify()
1042 Если (AssetViewsPanel.IsValid())
1044   Объявляет — FMetaHumanCharacterAssetViewsPanelStatus PanelStatus = AssetViewsPanel->GetAssetViewsPanelStatus();
1045   Записывает в PanelStatus.bShowFolders значение true
1046   Вызывает AssetViewsPanel->UpdateAssetViewsPanelStatus(PanelStatus)
1051   Объявляет — TArray<FMetaHumanCharacterAssetViewStatus> ViewStatusArray = AssetViewsPanel->GetAssetViewsStatusArray();
1052   Перебор — for (FMetaHumanCharacterAssetViewStatus& ViewStatus : ViewStatusArray)
1054     Если (ViewStatus.Label == TEXT("Individual Assets") || ViewStatus.Label == TEXT("My Presets"))
1056       Записывает в ViewStatus.bIsExpanded значение true
1059   Вызывает AssetViewsPanel->UpdateAssetViewsStatus(ViewStatusArray)
1063   Вызывает AssetViewsPanel->RequestRefresh()
1066 Возвращает FReply::Handled()
```

<a id="sym-493274"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnResetHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 1069 · function

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnResetHeadButtonClicked()
```

AST · строки 1069–1076

```
1071 Если (UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(BlendToolWeakPtr.Get()))
1073   Вызывает FaceTool->ResetFace()
1075 Возвращает FReply::Handled()
```

<a id="sym-493275"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnResetBodyButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.cpp, строка 1078 · function

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnResetBodyButtonClicked()
```

AST · строки 1078–1087

```
1080 Объявляет — const UMetaHumanCharacterEditorHeadAndBodyBlendTool* BodyBlendTool = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendTool>(BlendToolWeakPtr.Get());
1081 Если (IsValid(BodyBlendTool))
1083   Объявляет — UMetaHumanCharacterEditorHeadAndBodyParameterProperties* HeadAndBodyParameterProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>(BodyBlendTool->GetHeadAndBodyParameterProperties());
1084   Вызывает HeadAndBodyParameterProperties->ResetBody()
1086 Возвращает FReply::Handled()
```

<a id="sym-493276"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 21 · prototype

```
DECLARE_DELEGATE_TwoParams(FMetaHumanCharacterOnBlendToolThumbnailContentSet,const FAssetData &,int32)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterOnBlendToolThumbnailContentSet,const FAssetData &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493277"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FMetaHumanCharacterOnBlendToolThumbnailContentDeleted,int32)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterOnBlendToolThumbnailContentDeleted,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493278"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FMetaHumanCharacterFilterAssetData,const FAssetData &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMetaHumanCharacterFilterAssetData,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493279"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 29 · function

```
SMetaHumanCharacterEditorBlendToolThumbnail::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorBlendToolThumbnail)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-493280"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 33 · prototype

```
SMetaHumanCharacterEditorBlendToolThumbnail::SLATE_EVENT(FMetaHumanCharacterOnBlendToolThumbnailContentSet,OnItemContentSet)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when an item's content is set in this widget.
```

<a id="sym-493281"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailAssetData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 44 · prototype

```
FAssetData SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailAssetData() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493241)

Комментарий исходника

```
Gets the asset data displayed by this widget.
```

<a id="sym-493282"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::SetContent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 47 · prototype

```
void SMetaHumanCharacterEditorBlendToolThumbnail::SetContent(const TSharedPtr<FMetaHumanCharacterAssetViewItem> & InAssetItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493245)

Комментарий исходника

```
Sets the content of this thumbnail widget from the given asset item.
```

<a id="sym-493283"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDragEnter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 51 · prototype

```
void SMetaHumanCharacterEditorBlendToolThumbnail::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493242)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-493284"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDragLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 52 · prototype

```
void SMetaHumanCharacterEditorBlendToolThumbnail::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493243)

<a id="sym-493285"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDrop

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 53 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolThumbnail::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493244)

<a id="sym-493286"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 59 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolThumbnail::GenerateThumbnailWidget(TSharedPtr<FMetaHumanCharacterAssetViewItem> AssetItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493246)

Комментарий исходника

```
Generates the thumbnail widget for this item.
```

<a id="sym-493287"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::OnDeleteButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 62 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolThumbnail::OnDeleteButtonClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493251)

Комментарий исходника

```
Called when the delete button is clicked.
```

<a id="sym-493288"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetDeleteButtonVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 65 · prototype

```
EVisibility SMetaHumanCharacterEditorBlendToolThumbnail::GetDeleteButtonVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493250)

Комментарий исходника

```
Gets the visibility of the delete button.
```

<a id="sym-493289"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 68 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorBlendToolThumbnail::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493248)

Комментарий исходника

```
Gets the border brush of this widget.
```

<a id="sym-493290"></a>

## SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailNameAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 71 · prototype

```
FText SMetaHumanCharacterEditorBlendToolThumbnail::GetThumbnailNameAsText() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493249)

Комментарий исходника

```
Gets the thumbnail name label as a text.
```

<a id="sym-493291"></a>

## SMetaHumanCharacterEditorBlendToolPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 105 · function

```
SMetaHumanCharacterEditorBlendToolPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorBlendToolPanel)
```

AST · строки 105–107

```
106 Инициализирует — : _VirtualFolderSlotName(NAME_None)
107 Пустое тело функции.
```

<a id="sym-493292"></a>

## SMetaHumanCharacterEditorBlendToolPanel::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 110 · prototype

```
SMetaHumanCharacterEditorBlendToolPanel::SLATE_ARGUMENT(FName,VirtualFolderSlotName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Name identifier used for handling operations with virtual assets.
```

<a id="sym-493293"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 139 · function

```
TSharedPtr<SMetaHumanCharacterEditorAssetViewsPanel> SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsPanel() const
```

AST · строки 139–139

```
139 Возвращает AssetViewsPanel
```

<a id="sym-493294"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetBlendableItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 142 · prototype

```
TArray<FAssetData> SMetaHumanCharacterEditorBlendToolPanel::GetBlendableItems() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493254)

Комментарий исходника

```
Gets the array of current blendable items displayed by this panel.
```

<a id="sym-493295"></a>

## SMetaHumanCharacterEditorBlendToolPanel::RestorePresets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 145 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::RestorePresets(const TArray<TSoftObjectPtr<UMetaHumanCharacter>> & InPresets)
```

[Разбор связанной реализации](symbols-0494.md#sym-493255)

Комментарий исходника

```
Restores thumbnail content from saved soft object pointers.
```

<a id="sym-493296"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetCharacterIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 163 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorBlendToolPanel::GetCharacterIndividualAssets() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493256)

Комментарий исходника

```
Gets and array of items containing the stored Character individual assets.
```

<a id="sym-493297"></a>

## SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 166 · prototype

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorBlendToolPanel::GetAssetViewsSections() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493257)

Комментарий исходника

```
Gets the sections array for the wardrobe asset views panel.
```

<a id="sym-493298"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 169 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorBlendToolPanel::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

[Разбор связанной реализации](symbols-0494.md#sym-493260)

Комментарий исходника

```
Called when to populate asset views with items.
```

<a id="sym-493299"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 172 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493262)

Комментарий исходника

```
Called to process an array of dropped folders in the asset views panel.
```

<a id="sym-493300"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnBlendToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 175 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::OnBlendToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0494.md#sym-493264)

Комментарий исходника

```
Called when the given item has been deleted.
```

<a id="sym-493301"></a>

## SMetaHumanCharacterEditorBlendToolPanel::CanDeleteBlendToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 178 · prototype

```
bool SMetaHumanCharacterEditorBlendToolPanel::CanDeleteBlendToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493265)

Комментарий исходника

```
True if the given item can be deleted.
```

<a id="sym-493302"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 181 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::OnPresetsPathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

[Разбор связанной реализации](symbols-0494.md#sym-493266)

Комментарий исходника

```
Called when the folder has been deleted.
```

<a id="sym-493303"></a>

## SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 184 · prototype

```
bool SMetaHumanCharacterEditorBlendToolPanel::CanDeletePresetsPathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493268)

Комментарий исходника

```
True if the given folder can be deleted.
```

<a id="sym-493304"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnHandleBlendVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 187 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::OnHandleBlendVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0494.md#sym-493270)

Комментарий исходника

```
Called when the given item has been moved in a virtual folder.
```

<a id="sym-493305"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnPresetsDirectoriesChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 190 · prototype

```
void SMetaHumanCharacterEditorBlendToolPanel::OnPresetsDirectoriesChanged()
```

[Разбор связанной реализации](symbols-0494.md#sym-493271)

Комментарий исходника

```
Called when the Project Settings selected directory paths have been changed.
```

<a id="sym-493306"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 193 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnCameraFocusButtonPressed(bool bShouldFocusFace)
```

[Разбор связанной реализации](symbols-0494.md#sym-493272)

Комментарий исходника

```
Called when the user presses the camera button to focus either face or body
```

<a id="sym-493307"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnSavePresetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 196 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnSavePresetButtonClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493273)

Комментарий исходника

```
Called when the Save Preset button is clicked.
```

<a id="sym-493308"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnResetHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 202 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnResetHeadButtonClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493274)

Комментарий исходника

```
Reset the head to its default state.
```

<a id="sym-493309"></a>

## SMetaHumanCharacterEditorBlendToolPanel::OnResetBodyButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorBlendToolPanel.h, строка 205 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolPanel::OnResetBodyButtonClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493275)

Комментарий исходника

```
Reset the body to its default state.
```

<a id="sym-493310"></a>

## SCustomColorPicker::UpdateColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 37 · function

```
void SCustomColorPicker::UpdateColor(const FLinearColor & InNewColor)
```

Передаёт управление SetNewTargetColorRGB с аргументами InNewColor. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SetNewTargetColorRGB(InNewColor)
```

<a id="sym-493311"></a>

## SMetaHumanCharacterEditorColorPaletteTile::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 43 · function

```
void SMetaHumanCharacterEditorColorPaletteTile::Construct(const FArguments & InArgs)
```

AST · строки 43–75

```
45 Записывает в Color значение InArgs._Color
46 Записывает в TileIndex значение InArgs._TileIndex
48 Записывает в bIsSelectedAttribute значение InArgs._IsSelected
50 Записывает в OnTileSelectedDelegate значение InArgs._OnTileSelected
52 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(1.5f)) .BorderImage(this, &SMetaHumanCharacterEditorColorPaletteTile::GetTileBorderBrush) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &SMetaHumanCharacterEditorColorPaletteTile::GetTileSize) .HeightOverride(this, &SMetaHumanCharacterEditorColorPaletteTile::GetTileSize) [ SNew(SColorBlock) .Color(Color) .UseSRGB(InArgs._UseSRGBInColorBlock) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .ShowBackgroundForAlpha(true) .CornerRadius(FVector4(4.f, 4.f, 4.f, 4.f)) .OnMouseButtonDown(this, &SMetaHumanCharacterEditorColorPaletteTile::OnTileClicked) ] ] ]
```

<a id="sym-493312"></a>

## SMetaHumanCharacterEditorColorPaletteTile::OnTileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 77 · function

```
FReply SMetaHumanCharacterEditorColorPaletteTile::OnTileClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 77–81

```
79 Вызывает OnTileSelectedDelegate.ExecuteIfBound(Color, TileIndex)
80 Возвращает FReply::Handled()
```

<a id="sym-493313"></a>

## SMetaHumanCharacterEditorColorPaletteTile::GetTileBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 83 · function

```
const FSlateBrush * SMetaHumanCharacterEditorColorPaletteTile::GetTileBorderBrush() const
```

AST · строки 83–100

```
85 Если (IsSelected())
87   Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.SelectedBrush")
89 Иначе
91   Если (IsHovered())
93     Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.WhiteBrush")
95   Иначе
97     Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.DefaultBrush")
```

<a id="sym-493314"></a>

## SMetaHumanCharacterEditorColorPaletteTile::GetTileSize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 102 · function

```
FOptionalSize SMetaHumanCharacterEditorColorPaletteTile::GetTileSize() const
```

AST · строки 102–106

```
104 Объявляет — using namespace UE::MetaHuman::Private;
105 Возвращает IsHovered() ? FOptionalSize(HoveredTileSize) : FOptionalSize(DefaultTileSize)
```

<a id="sym-493315"></a>

## SMetaHumanCharacterEditorColorPalette::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 108 · function

```
void SMetaHumanCharacterEditorColorPalette::Construct(const FArguments & InArgs)
```

AST · строки 108–128

```
110 Записывает в DefaultColor значение InArgs._PaletteDefaultColor
111 Записывает в SelectedColor значение InArgs._SelectedColor.IsSet() ? InArgs._SelectedColor : DefaultColor.Get()
112 Записывает в PaletteRows значение InArgs._PaletteRows
113 Записывает в PaletteColumns значение InArgs._PaletteColumns
114 Записывает в bUseSRGBInColorBlock значение InArgs._UseSRGBInColorBlock
116 Записывает в OnPaletteTileSelectedDelegate значение InArgs._OnPaletteTileSelected
117 Записывает в OnComputeVariantColorDelegate значение InArgs._OnComputeVariantColor
119 Операция — ChildSlot [ SAssignNew(GridPanel, SUniformGridPanel) .MinDesiredSlotHeight(40.f) .MinDesiredSlotWidth(40.f) .SlotPadding(4.f) ]
127 Вызывает MakeColorPalette()
```

<a id="sym-493316"></a>

## SMetaHumanCharacterEditorColorPalette::MakeColorPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 130 · function

```
void SMetaHumanCharacterEditorColorPalette::MakeColorPalette()
```

AST · строки 130–174

```
132 Если (PaletteRows == 0 || PaletteColumns == 0 || !GridPanel.IsValid())
134   Завершает вызов без значения
137 Цикл — for (uint32 Y = 0; Y < PaletteRows; Y++)
139   Цикл — for (uint32 X = 0; X < PaletteColumns; X++)
141     Объявляет — const uint32 TileIndex = Y * PaletteColumns + X;
142     Объявляет — FLinearColor TileColor = DefaultColor.Get();
143     Если (OnComputeVariantColorDelegate.IsBound())
145       Записывает в TileColor значение OnComputeVariantColorDelegate.Execute(DefaultColor.Get(), TileIndex, PaletteColumns, PaletteRows, .1f, .1f)
148     Объявляет — const TSharedRef<SMetaHumanCharacterEditorColorPaletteTile> Tile = SNew(SMetaHumanCharacterEditorColorPaletteTile) .Color(TileColor) .TileIndex(TileIndex) .IsSelected_Lambda([this, TileColor] { return SelectedColor.Get() == TileColor; }) .UseSRGBInColorBlock(bUseSRGBInColorBlock) .OnTileSelected(this, &SMetaHumanCharacterEditorColorPalette::OnColorSelectionChanged);
159     Операция — GridPanel->AddSlot(X, Y) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(36.f) .HeightOverride(36.f) [ Tile ] ]
171     Вызывает PaletteTiles.Add(Tile)
```

<a id="sym-493317"></a>

## SMetaHumanCharacterEditorColorPalette::MakeColorPalette::__anonfcf2e2c50102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 153 · function

```
SMetaHumanCharacterEditorColorPalette::MakeColorPalette::__anonfcf2e2c50102
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this, TileColor]
154 Возвращает SelectedColor.Get() == TileColor
```

<a id="sym-493318"></a>

## SMetaHumanCharacterEditorColorPalette::OnColorSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 176 · function

```
void SMetaHumanCharacterEditorColorPalette::OnColorSelectionChanged(FLinearColor InColor,int32 TileIndex)
```

Передаёт управление OnPaletteTileSelectedDelegate.ExecuteIfBound с аргументами InColor, TileIndex. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает OnPaletteTileSelectedDelegate.ExecuteIfBound(InColor, TileIndex)
```

<a id="sym-493319"></a>

## SMetaHumanCharacterEditorColorPalettePicker::~SMetaHumanCharacterEditorColorPalettePicker

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 181 · function

```
SMetaHumanCharacterEditorColorPalettePicker::~SMetaHumanCharacterEditorColorPalettePicker()
```

AST · строки 181–187

```
183 Если (Window.IsValid())
185   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-493320"></a>

## SMetaHumanCharacterEditorColorPalettePicker::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 189 · function

```
void SMetaHumanCharacterEditorColorPalettePicker::Construct(const FArguments & InArgs)
```

AST · строки 189–224

```
191 Записывает в DefaultColor значение InArgs._PaletteDefaultColor
192 Записывает в SelectedColor значение InArgs._SelectedColor.IsSet() ? InArgs._SelectedColor : DefaultColor.Get()
194 Записывает в NumPaletteColumns значение InArgs._PaletteColumns
195 Записывает в NumPaletteRows значение InArgs._PaletteRows
197 Записывает в Label значение InArgs._PaletteLabel
198 Записывает в ULabelOverride значение InArgs._ULabelOverride
199 Записывает в VLabelOverride значение InArgs._VLabelOverride
200 Записывает в bUseSRGBInColorBlock значение InArgs._UseSRGBInColorBlock
202 Записывает в OnPaletteColorSelectionChangedDelegate значение InArgs._OnPaletteColorSelectionChanged
203 Записывает в OnComputeVariantColorDelegate значение InArgs._OnComputeVariantColor
205 Записывает в TextureUV значение FVector2f(.5f, .5f)
206 Записывает в ColorPickerTexture значение TStrongObjectPtr<UTexture2D>{ InArgs._ColorPickerTexture }
207 Если (ColorPickerTexture.IsValid())
209   Объявляет — const bool bImageRead = FImageUtils::GetTexture2DSourceImage(ColorPickerTexture.Get(), TextureImageData);
210   Вызывает check(bImageRead)
213 Операция — ChildSlot [ SNew(SColorBlock) .Color(SelectedColor) .UseSRGB(InArgs._UseSRGBInColorBlock) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .ShowBackgroundForAlpha(true) .CornerRadius(FVector4(2.f, 2.f, 2.f, 2.f)) .OnMouseButtonDown(this, &SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked) ]
```

<a id="sym-493321"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 226 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker()
```

AST · строки 226–350

```
228 Объявляет — TSharedPtr<SWidget> CustomPickerWidget = SNullWidget::NullWidget;
229 Если (ColorPickerTexture.IsValid())
231   Операция — SAssignNew(CustomPickerWidget, SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin{ 16.0, 16.0 }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SUVColorSwatch) .UV_Lambda([this]() {return TextureUV.Get(); }) .ColorPickerTexture(ColorPickerTexture.Get()) .OnUVChanged(this, &SMetaHumanCharacterEditorColorPalettePicker::OnTextureUVChanged) ] // U Slider and Label +SVerticalBox::Slot() .Padding(1.0f, 5.0f) [ SNew(SHorizontalBox) // U Label Section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(0.2f) .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(ULabelOverride) ] // U Slider Section + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.8f) .Padding(4.0f, 2.0f, 80.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .PreventThrottling(true) .MaxFractionalDigits(2) .LinearDeltaSensitivity(1.0) .Value_Lambda([this] { return TextureUV.Get().X; }) .OnValueChanged_Lambda([this](float NewUValue) { const bool bIsInteractive = true; OnTextureUVChanged(FVector2f(NewUValue, TextureUV.Get().Y), bIsInteractive); }) .OnValueCommitted_Lambda([this](float NewUValue, ETextCommit::Type InType) { const bool bIsInteractive = false; OnTextureUVChanged(FVector2f(NewUValue, TextureUV.Get().Y), bIsInteractive); }) ] ] // V Label and Slider +SVerticalBox::Slot() .Padding(1.0f, 5.0f) [ SNew(SHorizontalBox) // V Label Section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(0.2f) .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(VLabelOverride) ] // V Slider Section + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.8f) .Padding(4.0f, 2.0f, 80.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .PreventThrottling(true) .MaxFractionalDigits(2) .LinearDeltaSensitivity(1.0) .Value_Lambda([this] {return TextureUV.Get().Y; }) .OnValueChanged_Lambda([this](float NewVValue) { const bool bIsInteractive = true; OnTextureUVChanged(FVector2f{ TextureUV.Get().X, NewVValue }, bIsInteractive); }) .OnValueCommitted_Lambda([this](float NewVValue, ETextCommit::Type InType) { const bool bIsInteractive = false; OnTextureUVChanged(FVector2f{ TextureUV.Get().X, NewVValue }, bIsInteractive); }) ] ] ]
349 Возвращает CustomPickerWidget.ToSharedRef()
```

<a id="sym-493322"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 240 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50202()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this]
240 Возвращает TextureUV.Get()
```

<a id="sym-493323"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 282 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50302
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Возвращает TextureUV.Get().X
```

<a id="sym-493324"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 284 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50402(float NewUValue)
```

Лямбда AST · строки 284–287

```
283 Захват лямбды — [this]
285 Объявляет — const bool bIsInteractive = true;
286 Вызывает OnTextureUVChanged(FVector2f(NewUValue, TextureUV.Get().Y), bIsInteractive)
```

<a id="sym-493325"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 289 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50502(float NewUValue, ETextCommit::Type InType)
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — [this]
290 Объявляет — const bool bIsInteractive = false;
291 Вызывает OnTextureUVChanged(FVector2f(NewUValue, TextureUV.Get().Y), bIsInteractive)
```

<a id="sym-493326"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 333 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50602
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [this]
333 Возвращает TextureUV.Get().Y
```

<a id="sym-493327"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 335 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50702(float NewVValue)
```

Лямбда AST · строки 335–338

```
334 Захват лямбды — [this]
336 Объявляет — const bool bIsInteractive = true;
337 Вызывает OnTextureUVChanged(FVector2f{ TextureUV.Get().X, NewVValue }, bIsInteractive)
```

<a id="sym-493328"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 340 · function

```
SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker::__anonfcf2e2c50802(float NewVValue, ETextCommit::Type InType)
```

Лямбда AST · строки 340–343

```
339 Захват лямбды — [this]
341 Объявляет — const bool bIsInteractive = false;
342 Вызывает OnTextureUVChanged(FVector2f{ TextureUV.Get().X, NewVValue }, bIsInteractive)
```

<a id="sym-493329"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 352 · function

```
FReply SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 352–489

```
354 Если (Window.IsValid())
356   Возвращает FReply::Handled()
360 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
361 Объявляет — const FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
363 Объявляет — const FVector2D DefaultWindowSize{ 450.f, 250.f };
364 Объявляет — const bool bAutoAdjustForDPIScale = true;
365 Объявляет — const FVector2D ProposedPlacement = FVector2D::ZeroVector;
366 Объявляет — const FVector2D AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, DefaultWindowSize, bAutoAdjustForDPIScale, ProposedPlacement, Orient_Horizontal);
368 Операция — SAssignNew(Window, SWindow) .AutoCenter(EAutoCenter::None) .ScreenPosition(AdjustedSummonLocation) .SupportsMaximize(false) .SupportsMinimize(false) .MinWidth(450.f) .MinHeight(250.f) .SizingRule(ESizingRule::Autosized) .ClientSize(DefaultWindowSize) .Title(Label) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin{ 8.f, 8.f }) [ SNew(SVerticalBox) // Toolbar section +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .MinWidth(450.f) .AutoWidth() [ SNew(SSegmentedControl<EColorPalettePickerMode>) .UniformPadding(FMargin{ 4.f, 8.f }) .Value_Lambda([this]() { return Mode; }) .OnValueChanged(this, &SMetaHumanCharacterEditorColorPalettePicker::OnPalettePickerModeChanged) +SSegmentedControl<EColorPalettePickerMode>::Slot(EColorPalettePickerMode::Preset) .Text(LOCTEXT("MetaHumanCharacterColorPalettePicker_PresetLabel", "PRESET")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) +SSegmentedControl<EColorPalettePickerMode>::Slot(EColorPalettePickerMode::Custom) .Text(LOCTEXT("MetaHumanCharacterColorPalettePicker_CustomLabel", "CUSTOM")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) ] ] // Palette section +SVerticalBox::Slot() .AutoHeight() .Padding(8.f) [ SNew(SHorizontalBox) // Preset Palette section +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility, EColorPalettePickerMode::Preset) [ SAssignNew(ColorPalette,SMetaHumanCharacterEditorColorPalette) .PaletteDefaultColor(DefaultColor) .PaletteColumns(NumPaletteColumns) .PaletteRows(NumPaletteRows) .SelectedColor(SelectedColor) .UseSRGBInColorBlock(bUseSRGBInColorBlock) .OnPaletteTileSelected(this, &SMetaHumanCharacterEditorColorPalettePicker::OnPaletteColorSelectionChanged) .OnComputeVariantColor(OnComputeVariantColorDelegate) ] ] // Custom Palette section +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility, EColorPalettePickerMode::Custom) [ SNew(SVerticalBox) // Color picker section +SVerticalBox::Slot() .AutoHeight() .Padding(8.f) [ SAssignNew(CustomColorPicker, SCustomColorPicker) .TargetColorAttribute(SelectedColor) .UseAlpha(true) .ExpandAdvancedSection(false) .OnlyRefreshOnMouseUp(false) .OnlyRefreshOnOk(false) .ParentWindow(Window) .sRGBOverride(bUseSRGBInColorBlock) .OnColorPickerWindowClosed(this, &SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed) .OnColorCommitted_Lambda([this](FLinearColor NewColor) { OnPaletteColorSelectionChanged(NewColor, INDEX_NONE); }) ] // Custom Texture section + SVerticalBox::Slot() .AutoHeight() [ GenerateCustomTextureUVPicker() ] ] ] ] ] ]
481 Вызывает Window->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed))
484 Объявляет — FWidgetPath WidgetPath;
485 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(SharedThis(this), WidgetPath)
486 Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), WidgetPath.GetWindow())
488 Возвращает FReply::Handled()
```

<a id="sym-493330"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked::__anonfcf2e2c50902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 397 · function

```
SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked::__anonfcf2e2c50902()
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [this]
397 Возвращает Mode
```

<a id="sym-493331"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked::__anonfcf2e2c50a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 464 · function

```
SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked::__anonfcf2e2c50a02(FLinearColor NewColor)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [this]
465 Вызывает OnPaletteColorSelectionChanged(NewColor, INDEX_NONE)
```

<a id="sym-493332"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnPalettePickerModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 491 · function

```
void SMetaHumanCharacterEditorColorPalettePicker::OnPalettePickerModeChanged(EColorPalettePickerMode NewMode)
```

AST · строки 491–503

```
493 Записывает в Mode значение NewMode
495 Если (ColorPalette.IsValid() && Mode == EColorPalettePickerMode::Custom)
497   Если (CustomColorPicker.IsValid())
500     Вызывает CustomColorPicker->UpdateColor(SelectedColor.Get())
```

<a id="sym-493333"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnPaletteColorSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 505 · function

```
void SMetaHumanCharacterEditorColorPalettePicker::OnPaletteColorSelectionChanged(FLinearColor InColor,int32 TileIndex)
```

Передаёт управление OnPaletteColorSelectionChangedDelegate.ExecuteIfBound с аргументами InColor, TileIndex. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает OnPaletteColorSelectionChangedDelegate.ExecuteIfBound(InColor, TileIndex)
```

<a id="sym-493334"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnTextureUVChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 510 · function

```
void SMetaHumanCharacterEditorColorPalettePicker::OnTextureUVChanged(const FVector2f & InUV,bool bInIsDragging)
```

AST · строки 510–530

```
512 Объявляет — const float U = FMath::Clamp(InUV.X, 0.f, 1.f);
513 Объявляет — const float V = FMath::Clamp(InUV.Y, 0.f, 1.f);
514 Записывает в TextureUV значение FVector2f(U, V)
516 Объявляет — const int32 Width = TextureImageData.GetWidth();
517 Объявляет — const int32 Height = TextureImageData.GetHeight();
518 Если (Width <= 0 || Height <= 0)
520   Завершает вызов без значения
523 Объявляет — const int32 X = FMath::Min(FMath::FloorToInt(U * Width), Width - 1);
524 Объявляет — const int32 Y = FMath::Min(FMath::FloorToInt(V * Height), Height - 1);
526 Объявляет — const TConstArrayView<FColor> Pixels = TextureImageData.AsBGRA8();
527 Объявляет — const int32 Index = Y * Width + X;
528 Объявляет — const FLinearColor NewSelectedColor = Pixels[Index];
529 Вызывает OnPaletteColorSelectionChanged(NewSelectedColor)
```

<a id="sym-493335"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 532 · function

```
void SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

Выполняет присваивание Window из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–535

```
534 Записывает в Window значение nullptr
```

<a id="sym-493336"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.cpp, строка 537 · function

```
EVisibility SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility(EColorPalettePickerMode InMode) const
```

AST · строки 537–541

```
539 Объявляет — const bool bIsVisible = Mode == InMode;
540 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493337"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 13 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnColorTileSelected,FLinearColor Color,int32 TileIndex)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorTileSelected,FLinearColor Color,int32 TileIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493338"></a>

## DECLARE_DELEGATE_RetVal_SixParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_SixParams(FLinearColor,FOnComputeVariantColor,const FLinearColor & InColor,int32 InColorIndex,int32 InShowColumns,int32 InShowRows,float InSaturationShift,float InValueShift)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FLinearColor,FOnComputeVariantColor,const FLinearColor & InColor,int32 InColorIndex,int32 InShowColumns,int32 InShowRows,float InSaturationShift,float InValueShift). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:99  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-493339"></a>

## SMetaHumanCharacterEditorColorPaletteTile::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 27 · function

```
SMetaHumanCharacterEditorColorPaletteTile::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorColorPaletteTile)
```

AST · строки 27–32

```
28 Инициализирует — : _Color(FLinearColor::Transparent) , _TileIndex(INDEX_NONE) , _UseSRGBInColorBlock(true) , _IsSelected(false)
32 Пустое тело функции.
```

<a id="sym-493340"></a>

## SMetaHumanCharacterEditorColorPaletteTile::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 35 · prototype

```
SMetaHumanCharacterEditorColorPaletteTile::SLATE_ARGUMENT(FLinearColor,Color)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The color displayed by the tile.
```

<a id="sym-493341"></a>

## SMetaHumanCharacterEditorColorPaletteTile::GetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 55 · function

```
const FLinearColor & SMetaHumanCharacterEditorColorPaletteTile::GetColor() const
```

Границы Ctags · строки 55–55

```
55 Возвращает Color
```

<a id="sym-493342"></a>

## SMetaHumanCharacterEditorColorPaletteTile::IsSelected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 58 · function

```
bool SMetaHumanCharacterEditorColorPaletteTile::IsSelected() const
```

Возвращает результат bIsSelectedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает bIsSelectedAttribute.Get()
```

<a id="sym-493343"></a>

## SMetaHumanCharacterEditorColorPaletteTile::OnTileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 62 · prototype

```
FReply SMetaHumanCharacterEditorColorPaletteTile::OnTileClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493312)

Комментарий исходника

```
Called when this tile is clicked.
```

<a id="sym-493344"></a>

## SMetaHumanCharacterEditorColorPaletteTile::GetTileBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 65 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorColorPaletteTile::GetTileBorderBrush() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493313)

Комментарий исходника

```
Gets the tile border brush according to its state.
```

<a id="sym-493345"></a>

## SMetaHumanCharacterEditorColorPaletteTile::GetTileSize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 68 · prototype

```
FOptionalSize SMetaHumanCharacterEditorColorPaletteTile::GetTileSize() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493314)

Комментарий исходника

```
Gets the tile size according to its state.
```

<a id="sym-493346"></a>

## SMetaHumanCharacterEditorColorPalette::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 85 · function

```
SMetaHumanCharacterEditorColorPalette::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorColorPalette)
```

AST · строки 85–91

```
86 Инициализирует — : _PaletteDefaultColor(FLinearColor::Transparent) , _SelectedColor(FLinearColor::Transparent) , _PaletteRows(5) , _PaletteColumns(7) , _UseSRGBInColorBlock(true)
91 Пустое тело функции.
```

<a id="sym-493347"></a>

## SMetaHumanCharacterEditorColorPalette::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 93 · prototype

```
SMetaHumanCharacterEditorColorPalette::SLATE_ATTRIBUTE(FLinearColor,PaletteDefaultColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The default color used for deriving the palette colors from.
```

<a id="sym-493348"></a>

## SMetaHumanCharacterEditorColorPalette::MakeColorPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 120 · prototype

```
void SMetaHumanCharacterEditorColorPalette::MakeColorPalette()
```

[Разбор связанной реализации](symbols-0494.md#sym-493316)

Комментарий исходника

```
Makes the color palette deriving the colors from the DefaultColor.
```

<a id="sym-493349"></a>

## SMetaHumanCharacterEditorColorPalette::OnColorSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 123 · prototype

```
void SMetaHumanCharacterEditorColorPalette::OnColorSelectionChanged(FLinearColor InColor,int32 TileIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0494.md#sym-493318)

Комментарий исходника

```
Called when the selected color has changed.
```

<a id="sym-493350"></a>

## SMetaHumanCharacterEditorColorPalettePicker::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 151 · function

```
SMetaHumanCharacterEditorColorPalettePicker::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorColorPalettePicker)
```

AST · строки 151–159

```
152 Инициализирует — : _PaletteDefaultColor(FLinearColor::Transparent) , _SelectedColor(FLinearColor::Transparent) , _PaletteLabel(NSLOCTEXT("SMetaHumanCharacterEditorColorPalettePicker", "PalettePickerLabel", "Palette Picker")) , _PaletteColumns(7) , _PaletteRows(5) , _ColorPickerTexture{ nullptr } , _UseSRGBInColorBlock(true)
159 Пустое тело функции.
```

<a id="sym-493351"></a>

## SMetaHumanCharacterEditorColorPalettePicker::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 162 · prototype

```
SMetaHumanCharacterEditorColorPalettePicker::SLATE_ATTRIBUTE(FLinearColor,PaletteDefaultColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The default color used for deriving the palette colors from.
```

<a id="sym-493352"></a>

## SMetaHumanCharacterEditorColorPalettePicker::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 198 · prototype

```
void SMetaHumanCharacterEditorColorPalettePicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0494.md#sym-493320)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-493353"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 202 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorColorPalettePicker::GenerateCustomTextureUVPicker()
```

[Разбор связанной реализации](symbols-0494.md#sym-493321)

Комментарий исходника

```
Generates a texture UV picker, if the ColorPickerTexture is valid.
```

<a id="sym-493354"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 205 · prototype

```
FReply SMetaHumanCharacterEditorColorPalettePicker::OnColorBlockClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493329)

Комментарий исходника

```
Called when the color block is clicked.
```

<a id="sym-493355"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnPalettePickerModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 208 · prototype

```
void SMetaHumanCharacterEditorColorPalettePicker::OnPalettePickerModeChanged(EColorPalettePickerMode NewMode)
```

[Разбор связанной реализации](symbols-0494.md#sym-493332)

Комментарий исходника

```
Called when the mode of the palette picker has changed.
```

<a id="sym-493356"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnPaletteColorSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 211 · prototype

```
void SMetaHumanCharacterEditorColorPalettePicker::OnPaletteColorSelectionChanged(FLinearColor InColor,int32 InTileIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0494.md#sym-493333)

Комментарий исходника

```
Called when the selected color of the palette picker has changed.
```

<a id="sym-493357"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnTextureUVChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 214 · prototype

```
void SMetaHumanCharacterEditorColorPalettePicker::OnTextureUVChanged(const FVector2f & InUV,bool bInIsDragging)
```

[Разбор связанной реализации](symbols-0494.md#sym-493334)

Комментарий исходника

```
Called when the texture's UV coordinates of the UV picker have changed.
```

<a id="sym-493358"></a>

## SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 217 · prototype

```
void SMetaHumanCharacterEditorColorPalettePicker::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0494.md#sym-493335)

Комментарий исходника

```
Called when the picker window has been closed.
```

<a id="sym-493359"></a>

## SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorColorPalettePicker.h, строка 220 · prototype

```
EVisibility SMetaHumanCharacterEditorColorPalettePicker::GetColorPalettePickerModeVisibility(EColorPalettePickerMode InMode) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493336)

Комментарий исходника

```
Gets the visibility of the pickers, according to the given palette picker mode.
```

<a id="sym-493360"></a>

## SMetaHumanCharacterEditorComboBox::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 17 · function

```
SMetaHumanCharacterEditorComboBox::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,uint8)
```

Границы Ctags · строки 17–19

```
19 Пустое тело функции.
```

<a id="sym-493361"></a>

## SMetaHumanCharacterEditorComboBox::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 24 · function

```
SMetaHumanCharacterEditorComboBox::SLATE_ATTRIBUTE(TEnum,CurrentValue)
```

Границы Ctags · строки 24–74

```
34 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
35 Записывает в CurrentValue значение InArgs._CurrentValue
36 Записывает в ComboBoxOptions значение GetEnumOptions()
38 Вызывает check(CurrentValue.IsSet())
39 Вызывает check(OnSelectionChanged.IsBound())
40 Вызывает check(!ComboBoxOptions.IsEmpty())
42 Объявляет — TSharedPtr<TEnum> InitiallySelectedItem = nullptr;
43 Перебор — for (const TSharedPtr<TEnum>& ItemPtr : ComboBoxOptions)
45   Если (!ItemPtr.IsValid())
47     Переходит к следующей итерации — continue;
50   Объявляет — const TEnum Item = *ItemPtr.Get();
51   Если (Item == CurrentValue.Get())
53     Записывает в InitiallySelectedItem значение ItemPtr
54     Выходит из ближайшего цикла или switch — break;
58 Операция — ChildSlot [ SAssignNew(ComboBox, SComboBox<TSharedPtr<TEnum>>) .OptionsSource(&ComboBoxOptions) .InitiallySelectedItem(InitiallySelectedItem) .OnGenerateWidget(this, &SMetaHumanCharacterEditorComboBox::OnGenerateWidget) .OnSelectionChanged(this, &SMetaHumanCharacterEditorComboBox::OnComboBoxSelectionChanged) .IsEnabled(InArgs._IsEnabled) .Content() [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorComboBox::GetSelectedEnumNameAsText) .ToolTipText(this, &SMetaHumanCharacterEditorComboBox::GetSelectedEnumToolTipAsText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-493362"></a>

## SMetaHumanCharacterEditorComboBox::SetSelectedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 77 · function

```
void SMetaHumanCharacterEditorComboBox::SetSelectedItem(TEnum InItem,const bool bExecuteOnSelectionChanged=true) const
```

AST · строки 77–106

```
79 Объявляет — TSharedPtr<TEnum> ItemToSelect = nullptr;
80 Перебор — for (const TSharedPtr<TEnum>& ItemPtr : ComboBoxOptions)
82   Если (!ItemPtr.IsValid())
84     Переходит к следующей итерации — continue;
87   Объявляет — const TEnum Item = *ItemPtr.Get();
88   Если (Item == InItem)
90     Записывает в ItemToSelect значение ItemPtr
91     Выходит из ближайшего цикла или switch — break;
95 Если (ComboBox.IsValid() && ItemToSelect.IsValid())
97   Если (ComboBox->GetSelectedItem() != ItemToSelect)
99     Вызывает ComboBox->SetSelectedItem(ItemToSelect)
100     Если (bExecuteOnSelectionChanged)
102       Вызывает OnSelectionChanged.ExecuteIfBound(static_cast<FEnumType>(InItem))
```

<a id="sym-493363"></a>

## SMetaHumanCharacterEditorComboBox::GetEnumNameText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 110 · function

```
FText SMetaHumanCharacterEditorComboBox::GetEnumNameText(int64 EnumIndex) const
```

AST · строки 110–114

```
112 Объявляет — const UEnum* EnumPtr = StaticEnum<TEnum>();
113 Возвращает EnumPtr ? EnumPtr->GetDisplayNameTextByValue(EnumIndex) : FText::GetEmpty()
```

<a id="sym-493364"></a>

## SMetaHumanCharacterEditorComboBox::GetEnumToolTipText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 117 · function

```
FText SMetaHumanCharacterEditorComboBox::GetEnumToolTipText(int64 EnumIndex) const
```

AST · строки 117–121

```
119 Объявляет — const UEnum* EnumPtr = StaticEnum<TEnum>();
120 Возвращает EnumPtr ? EnumPtr->GetToolTipTextByIndex(EnumIndex) : FText::GetEmpty()
```

<a id="sym-493365"></a>

## SMetaHumanCharacterEditorComboBox::GetSelectedEnumNameAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 124 · function

```
FText SMetaHumanCharacterEditorComboBox::GetSelectedEnumNameAsText() const
```

AST · строки 124–134

```
126 Объявляет — const TSharedPtr<TEnum> SelectedItem = ComboBox.IsValid() ? ComboBox->GetSelectedItem() : nullptr;
127 Если (SelectedItem.IsValid())
129   Объявляет — const int64 ItemValue = static_cast<int64>(static_cast<FEnumType>(*SelectedItem.Get()));
130   Возвращает GetEnumNameText(ItemValue)
133 Возвращает FText::GetEmpty()
```

<a id="sym-493366"></a>

## SMetaHumanCharacterEditorComboBox::GetSelectedEnumToolTipAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 137 · function

```
FText SMetaHumanCharacterEditorComboBox::GetSelectedEnumToolTipAsText() const
```

AST · строки 137–147

```
139 Объявляет — const TSharedPtr<TEnum> SelectedItem = ComboBox.IsValid() ? ComboBox->GetSelectedItem() : nullptr;
140 Если (SelectedItem.IsValid())
142   Объявляет — const int64 ItemValue = static_cast<int64>(static_cast<FEnumType>(*SelectedItem.Get()));
143   Возвращает GetEnumToolTipText(ItemValue)
146 Возвращает FText::GetEmpty()
```

<a id="sym-493367"></a>

## SMetaHumanCharacterEditorComboBox::GetEnumOptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 150 · function

```
TArray<TSharedPtr<TEnum>> SMetaHumanCharacterEditorComboBox::GetEnumOptions()
```

AST · строки 150–179

```
152 Объявляет — TArray<TSharedPtr<TEnum>> Options;
154 Объявляет — UEnum* EnumPtr = StaticEnum<TEnum>();
155 Если (!EnumPtr)
157   Возвращает Options
160 Объявляет — const int32 NumEnums = EnumPtr->NumEnums();
161 Цикл — for (int32 Index = 0; Index < NumEnums; ++Index)
163   Объявляет — const FString EnumName = EnumPtr->GetNameStringByIndex(Index);
164   Если (EnumName.EndsWith(TEXT("MAX")))
166     Переходит к следующей итерации — continue;
169   Если (EnumPtr->HasMetaData(TEXT("Hidden"), Index))
171     Переходит к следующей итерации — continue;
174   Объявляет — TEnum EnumValue = static_cast<TEnum>(EnumPtr->GetValueByIndex(Index));
175   Вызывает Options.Add(MakeShared<TEnum>(EnumValue))
178 Возвращает Options
```

<a id="sym-493368"></a>

## SMetaHumanCharacterEditorComboBox::OnGenerateWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 182 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorComboBox::OnGenerateWidget(TSharedPtr<TEnum> InItem)
```

AST · строки 182–195

```
184 Вызывает check(InItem.IsValid())
186 Объявляет — const int64 ItemValue = static_cast<int64>(static_cast<FEnumType>(*InItem.Get()));
187 Объявляет — const FText EnumNameText = GetEnumNameText(ItemValue);
188 Объявляет — const FText EnumToolTipText = GetEnumToolTipText(ItemValue);
190 Возвращает SNew(STextBlock) .Text(EnumNameText) .ToolTipText(EnumToolTipText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-493369"></a>

## SMetaHumanCharacterEditorComboBox::OnComboBoxSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 198 · function

```
void SMetaHumanCharacterEditorComboBox::OnComboBoxSelectionChanged(TSharedPtr<TEnum> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 198–205

```
200 Если (InItem.IsValid() && InSelectInfo != ESelectInfo::Direct)
202   Объявляет — const uint8 Item = static_cast<FEnumType>(*InItem);
203   Вызывает OnSelectionChanged.ExecuteIfBound(Item)
```

<a id="sym-493370"></a>

## SMetaHumanCharacterEditorComboBox::Tick

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorComboBox.h, строка 207 · function

```
void SMetaHumanCharacterEditorComboBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 207–215

```
209 Если (!ComboBox->GetSelectedItem().IsValid() || CurrentValue.Get() != *ComboBox->GetSelectedItem().Get())
213   Вызывает SetSelectedItem(CurrentValue.Get(), /* bExecuteOnSelectionChanged */ false)
```

<a id="sym-493371"></a>

## GetBodyTypeSubRangeByHeight

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 11 · function

```
TArray<EMetaHumanBodyType> GetBodyTypeSubRangeByHeight(int32 InHeight)
```

AST · строки 11–33

```
13 Объявляет — TArray<EMetaHumanBodyType> BodyTypeSubRange;
14 Если (InHeight == 0)
16   Записывает в BodyTypeSubRange значение { EMetaHumanBodyType::f_srt_unw, EMetaHumanBodyType::m_srt_unw, EMetaHumanBodyType::f_srt_nrw, EMetaHumanBodyType::m_srt_nrw, EMetaHumanBodyType::f_srt_ovw, EMetaHumanBodyType::m_srt_ovw}
20 Иначе
20   Если (InHeight == 1)
22     Записывает в BodyTypeSubRange значение { EMetaHumanBodyType::f_med_unw, EMetaHumanBodyType::m_med_unw, EMetaHumanBodyType::f_med_nrw, EMetaHumanBodyType::m_med_nrw, EMetaHumanBodyType::f_med_ovw, EMetaHumanBodyType::m_med_ovw}
26   Иначе
28     Записывает в BodyTypeSubRange значение { EMetaHumanBodyType::f_tal_unw, EMetaHumanBodyType::m_tal_unw, EMetaHumanBodyType::f_tal_nrw, EMetaHumanBodyType::m_tal_nrw, EMetaHumanBodyType::f_tal_ovw, EMetaHumanBodyType::m_tal_ovw}
32 Возвращает BodyTypeSubRange
```

<a id="sym-493372"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 35 · function

```
void SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct(const FArguments & InArgs)
```

AST · строки 35–92

```
37 Записывает в FixedCompatabilityProperties значение InArgs._FixedCompatabilityProperties
38 Записывает в OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FixedCompatibilityHeight", "Height")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4) .FillWidth(true) [ SNew(SSlider) .MinValue(0) .MaxValue(2) .StepSize(1) .MouseUsesStep(true) .Style(&FAppStyle::Get().GetWidgetStyle<FSliderStyle>("AnimBlueprint.AssetPlayerSlider")) .Value_Lambda([this] { return GetHeightValue(); }) .OnValueChanged_Lambda([this](float NewHeight) { int32 HeightValue = static_cast<int32>(NewHeight); OnHeightValueChanged(HeightValue); }) ] ] + SVerticalBox::Slot() .Padding(4.f) [ SAssignNew(TileView, SMetaHumanCharacterEditorTileView<EMetaHumanBodyType>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorFixedCompatibilityPanel::GetFixedCompatabilityBodyBrush) .OnSelectionChanged(InArgs._OnSelectionChanged) .InitiallySelectedItem(FixedCompatabilityProperties->MetaHumanBodyType) .ExcludedItems({EMetaHumanBodyType::BlendableBody}) ] ]
91 Вызывает OnHeightValueChanged(GetHeightValue())
```

<a id="sym-493373"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct::__anon514be1930102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 69 · function

```
SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct::__anon514be1930102
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает GetHeightValue()
```

<a id="sym-493374"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct::__anon514be1930202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 73 · function

```
SMetaHumanCharacterEditorFixedCompatibilityPanel::Construct::__anon514be1930202(float NewHeight)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Объявляет — int32 HeightValue = static_cast<int32>(NewHeight);
75 Вызывает OnHeightValueChanged(HeightValue)
```

<a id="sym-493375"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::UpdateItemListFromProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 94 · function

```
void SMetaHumanCharacterEditorFixedCompatibilityPanel::UpdateItemListFromProperties()
```

AST · строки 94–97

```
96 Вызывает TileView->SetItemsSource(GetBodyTypeSubRangeByHeight(GetHeightValue()), FixedCompatabilityProperties->MetaHumanBodyType)
```

<a id="sym-493376"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::GetHeightValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 99 · function

```
int32 SMetaHumanCharacterEditorFixedCompatibilityPanel::GetHeightValue() const
```

AST · строки 99–106

```
101 Если (FixedCompatabilityProperties.IsValid())
103   Возвращает FixedCompatabilityProperties->GetHeightIndex()
105 Возвращает 1
```

<a id="sym-493377"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::OnHeightValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 108 · function

```
void SMetaHumanCharacterEditorFixedCompatibilityPanel::OnHeightValueChanged(int32 HeightValue)
```

AST · строки 108–115

```
110 Если (FixedCompatabilityProperties.IsValid())
112   Записывает в FixedCompatabilityProperties->Height значение static_cast<EMetaHumanCharacterFixedBodyToolHeight>(HeightValue)
113   Вызывает UpdateItemListFromProperties()
```

<a id="sym-493378"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::GetFixedCompatabilityBodyBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.cpp, строка 117 · function

```
const FSlateBrush * SMetaHumanCharacterEditorFixedCompatibilityPanel::GetFixedCompatabilityBodyBrush(uint8 InItem)
```

AST · строки 117–122

```
119 Объявляет — const FString FixedBodyName = StaticEnum<EMetaHumanBodyType>()->GetAuthoredNameStringByValue(InItem);
120 Объявляет — const FString FixedBodyBrushName = FString::Format(TEXT("Legacy.Body.{0}"), { FixedBodyName });
121 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*FixedBodyBrushName)
```

<a id="sym-493379"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 17 · function

```
SMetaHumanCharacterEditorFixedCompatibilityPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorFixedCompatibilityPanel)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-493380"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 20 · prototype

```
SMetaHumanCharacterEditorFixedCompatibilityPanel::SLATE_ARGUMENT(UMetaHumanCharacterFixedCompatibilityBodyProperties *,FixedCompatabilityProperties)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-493381"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::UpdateItemListFromProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 29 · prototype

```
void SMetaHumanCharacterEditorFixedCompatibilityPanel::UpdateItemListFromProperties()
```

[Разбор связанной реализации](symbols-0494.md#sym-493375)

<a id="sym-493382"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::GetHeightValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 32 · prototype

```
int32 SMetaHumanCharacterEditorFixedCompatibilityPanel::GetHeightValue() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493376)

<a id="sym-493383"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::OnHeightValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 33 · prototype

```
void SMetaHumanCharacterEditorFixedCompatibilityPanel::OnHeightValueChanged(int32 HeightValue)
```

[Разбор связанной реализации](symbols-0494.md#sym-493377)

<a id="sym-493384"></a>

## SMetaHumanCharacterEditorFixedCompatibilityPanel::GetFixedCompatabilityBodyBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorFixedCompatibilityPanel.h, строка 34 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorFixedCompatibilityPanel::GetFixedCompatabilityBodyBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493378)

<a id="sym-493385"></a>

## TParametricTypeInterface::TParametricTypeInterface

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 20 · function

```
TParametricTypeInterface::TParametricTypeInterface(TAttribute<NumericType> InMinValue,TAttribute<NumericType> InMaxValue,float InSliderDistance)
```

AST · строки 20–23

```
21 Инициализирует — : MinValue(InMinValue), MaxValue(InMaxValue), SliderDistance(InSliderDistance)
22 Пустое тело функции.
```

<a id="sym-493386"></a>

## TParametricTypeInterface::ToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 26 · function

```
FString TParametricTypeInterface::ToString(const NumericType & SliderValue) const
```

AST · строки 26–31

```
28 Объявляет — float Fraction = SliderValue / SliderDistance;
29 Объявляет — NumericType OutValue = Fraction * (MaxValue.Get() - MinValue.Get()) + MinValue.Get();
30 Возвращает TDefaultNumericTypeInterface<NumericType>::ToString(OutValue)
```

<a id="sym-493387"></a>

## TParametricTypeInterface::FromString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 33 · function

```
TOptional<NumericType> TParametricTypeInterface::FromString(const FString & InString,const NumericType & InExistingValue)
```

AST · строки 33–42

```
35 Объявляет — TOptional<NumericType> Result = TDefaultNumericTypeInterface<NumericType>::FromString(InString, InExistingValue);
36 Если (Result.IsSet())
38   Объявляет — float Fraction = FMath::GetRangePct(FVector2f(MinValue.Get(), MaxValue.Get()), Result.GetValue());
39   Записывает в Result значение static_cast<NumericType>(Fraction * SliderDistance)
41 Возвращает Result
```

<a id="sym-493388"></a>

## SMetaHumanCharacterEditorParametricSpinBox::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 50 · function

```
void SMetaHumanCharacterEditorParametricSpinBox::Construct(const FArguments & InArgs)
```

AST · строки 50–78

```
52 Записывает в ValueAttribute значение InArgs._Value
53 Записывает в OnValueChanged значение InArgs._OnValueChanged
54 Записывает в OnGetDisplayValue значение InArgs._OnGetDisplayValue
56 Записывает в MinValue значение InArgs._MinValue
57 Записывает в MaxValue значение InArgs._MaxValue
59 Записывает в InterfaceAttr значение MakeShared<TParametricTypeInterface<NumericType>>(MinValue, MaxValue, SliderDistance)
61 Операция — ChildSlot [ SAssignNew(SpinBox, SSpinBox<float>) .Style(InArgs._SpinBoxStyle) .Font(InArgs._Font) .Value(this, &SMetaHumanCharacterEditorParametricSpinBox::GetSliderValue) .OnValueChanged(this, &SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueChanged, false) .OnValueCommitted(this, &SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueCommitted) .MaxFractionalDigits(2) .MaxValue(SliderMaxValue) .MinValue(SliderMinValue) .OnBeginSliderMovement(InArgs._OnBeginSliderMovement) .OnGetDisplayValue(this, &SMetaHumanCharacterEditorParametricSpinBox::GetDisplayText) .ToolTipText(InArgs._ToolTip) .TypeInterface(InterfaceAttr) .IsEnabled(InArgs._IsEnabled) ]
```

<a id="sym-493389"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetSliderValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 81 · function

```
float SMetaHumanCharacterEditorParametricSpinBox::GetSliderValue() const
```

AST · строки 81–85

```
83 Объявляет — float Fraction = FMath::GetRangePct(FVector2f(MinValue.Get(), MaxValue.Get()), ValueAttribute.Get());
84 Возвращает FMath::Clamp(Fraction * SliderDistance, SliderMinValue, SliderMaxValue)
```

<a id="sym-493390"></a>

## SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 88 · function

```
void SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueChanged(float NewValue,bool bCommit) const
```

AST · строки 88–97

```
90 Объявляет — float PrevValue = SpinBox->GetValue();
91 Если (FMath::Abs(NewValue- PrevValue) > UE_KINDA_SMALL_NUMBER || bCommit)
93   Объявляет — float Fraction = NewValue / SliderDistance;
94   Объявляет — NumericType OutValue = Fraction * (MaxValue.Get() - MinValue.Get()) + MinValue.Get();
95   Вызывает OnValueChanged.ExecuteIfBound(OutValue, bCommit)
```

<a id="sym-493391"></a>

## SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueCommitted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 100 · function

```
void SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueCommitted(float NewValue,ETextCommit::Type CommitType) const
```

Передаёт управление OnSliderValueChanged с аргументами NewValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает OnSliderValueChanged(NewValue, true)
```

<a id="sym-493392"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetOutputValueText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 106 · function

```
FText SMetaHumanCharacterEditorParametricSpinBox::GetOutputValueText() const
```

AST · строки 106–109

```
108 Возвращает FText::AsNumber(ValueAttribute.Get())
```

<a id="sym-493393"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetDisplayText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 112 · function

```
TOptional<FText> SMetaHumanCharacterEditorParametricSpinBox::GetDisplayText(float Value) const
```

AST · строки 112–123

```
114 Объявляет — float Fraction = Value / SliderDistance;
115 Объявляет — NumericType OutValue = Fraction * (MaxValue.Get() - MinValue.Get()) + MinValue.Get();
117 Если (OnGetDisplayValue.IsBound())
119   Возвращает OnGetDisplayValue.Execute(OutValue)
122 Возвращает FText::AsNumber(OutValue)
```

<a id="sym-493394"></a>

## SMetaHumanCharacterEditorParametricConstraintView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 125 · function

```
void SMetaHumanCharacterEditorParametricConstraintView::Construct(const FArguments & InArgs)
```

AST · строки 125–184

```
127 Записывает в ConstraintName значение InArgs._ConstraintName
128 Записывает в TargetMeasurement значение InArgs._TargetMeasurement
129 Записывает в ActualMeasurement значение InArgs._ActualMeasurement
130 Записывает в IsPinned значение InArgs._IsPinned
131 Записывает в OnBeginConstraintEditingDelegate значение InArgs._OnBeginConstraintEditing
132 Записывает в OnParametricConstraintChangedDelegate значение InArgs._OnParametricConstraintChanged
134 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InArgs._ToolTip) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(120.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(InArgs._Label) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(3.f, 0.f) [ SNew(SMetaHumanCharacterEditorParametricSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .MinValue(InArgs._MinValue) .MaxValue(InArgs._MaxValue) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .Value(this, &SMetaHumanCharacterEditorParametricConstraintView::GetParametricValue) .OnBeginSliderMovement(this, &SMetaHumanCharacterEditorParametricConstraintView::OnBeginConstraintEditing) .OnValueChanged(this, &SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged) .OnEndSliderMovement(this, &SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged) .OnGetDisplayValue(this, &SMetaHumanCharacterEditorParametricConstraintView::GetDisplayText) .IsEnabled(InArgs._IsEnabled) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .AutoWidth() [ SNew(SCheckBox) .Style(FMetaHumanCharacterEditorStyle::Get(), TEXT("MetaHumanCharacterEditorTools.ParametricBody.CheckBox")) .Visibility(InArgs._PinVisibility) .IsChecked(this, &SMetaHumanCharacterEditorParametricConstraintView::GetConstraintChecked) .OnCheckStateChanged(this, &SMetaHumanCharacterEditorParametricConstraintView::OnConstraintPinnedChanged) ] ]
```

<a id="sym-493395"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetDisplayText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 186 · function

```
TOptional<FText> SMetaHumanCharacterEditorParametricConstraintView::GetDisplayText(float TargetValue) const
```

AST · строки 186–211

```
188 Объявляет — FText DisplayText;
190 Объявляет — FNumberFormattingOptions FormatOptions;
191 Записывает в FormatOptions.MinimumIntegralDigits значение 1
192 Записывает в FormatOptions.MaximumFractionalDigits значение 2
193 Записывает в FormatOptions.MinimumFractionalDigits значение 2
195 Если (IsPinned.Get() && ActualMeasurement.IsSet())
197   Объявляет — FText TargetValueText = FText::AsNumber(TargetValue, &FormatOptions);
198   Объявляет — FText ActualValueText = FText::AsNumber(ActualMeasurement.Get(), &FormatOptions);
199   Записывает в DisplayText значение FText::Format(LOCTEXT("ParametricConstraintValueDisplay", "{0} ({1} actual)"), TargetValue, ActualValueText)
201 Иначе
201   Если (ActualMeasurement.IsSet())
203     Записывает в DisplayText значение FText::AsNumber(ActualMeasurement.Get(), &FormatOptions)
205   Иначе
207     Записывает в DisplayText значение FText::AsNumber(TargetValue, &FormatOptions)
210 Возвращает DisplayText
```

<a id="sym-493396"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetParametricValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 213 · function

```
float SMetaHumanCharacterEditorParametricConstraintView::GetParametricValue() const
```

AST · строки 213–217

```
215 Объявляет — float MeasurementValue = IsPinned.Get() ? TargetMeasurement.Get() : ActualMeasurement.Get();
216 Возвращает MeasurementValue
```

<a id="sym-493397"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 219 · function

```
void SMetaHumanCharacterEditorParametricConstraintView::OnBeginConstraintEditing() const
```

Передаёт управление OnBeginConstraintEditingDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает OnBeginConstraintEditingDelegate.ExecuteIfBound()
```

<a id="sym-493398"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 224 · function

```
void SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged(const float Value,bool bCommit) const
```

AST · строки 224–228

```
226 Объявляет — const bool bIsPinned = true;
227 Вызывает OnParametricConstraintChangedDelegate.ExecuteIfBound(Value, bIsPinned, bCommit)
```

<a id="sym-493399"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetConstraintChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 230 · function

```
ECheckBoxState SMetaHumanCharacterEditorParametricConstraintView::GetConstraintChecked() const
```

AST · строки 230–233

```
232 Возвращает IsPinned.Get() ? (ECheckBoxState::Checked) : ECheckBoxState::Unchecked
```

<a id="sym-493400"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnConstraintPinnedChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 235 · function

```
void SMetaHumanCharacterEditorParametricConstraintView::OnConstraintPinnedChanged(ECheckBoxState CheckState) const
```

AST · строки 235–240

```
237 Объявляет — bool bIsChecked = CheckState == ECheckBoxState::Checked;
238 Объявляет — const bool bCommit = true;
239 Вызывает OnParametricConstraintChangedDelegate.ExecuteIfBound(TargetMeasurement.Get(), bIsChecked, bCommit)
```

<a id="sym-493401"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 242 · function

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::Construct(const FArguments & InArgs)
```

AST · строки 242–275

```
244 Если (InArgs._ListItemsSource)
246   Записывает в ItemsSource значение *InArgs._ListItemsSource
249 Записывает в OnBeginConstraintEditingDelegate значение InArgs._OnBeginConstraintEditing
250 Записывает в OnConstraintsChangedDelegate значение InArgs._OnConstraintsChanged
251 Записывает в DiagnosticView значение InArgs._DiagnosticsView
253 Операция — ChildSlot [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(InArgs._Label) .Padding(InArgs._Padding) .Content() [ SAssignNew(ListView, SListView<FMetaHumanCharacterBodyConstraintItemPtr>) .ListItemsSource(&ItemsSource) .SelectionMode(ESelectionMode::None) .ListViewStyle(FMetaHumanCharacterEditorStyle::Get(), TEXT("MetaHumanCharacterEditorTools.ParametricBody.TableView")) .OnGenerateRow(this, &SMetaHumanCharacterEditorParametricConstraintsPanel::MakeConstraintRowWidget) ] .HeaderContent() [ SNew(SCheckBox) .Style(FMetaHumanCharacterEditorStyle::Get(), TEXT("MetaHumanCharacterEditorTools.ParametricBody.CheckBox")) .Visibility(DiagnosticView ? EVisibility::Hidden : EVisibility::Visible) .OnCheckStateChanged(this, &SMetaHumanCharacterEditorParametricConstraintsPanel::OnGroupPinCheckStateChanged) .IsChecked(this, &SMetaHumanCharacterEditorParametricConstraintsPanel::GetGroupPinCheckState) ] ]
```

<a id="sym-493402"></a>

## GetLabelForConstraintName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 277 · function

```
FText GetLabelForConstraintName(const FName & ConstraintName)
```

AST · строки 277–411

```
279 Объявляет — FText LabelText;
280 Если (ConstraintName == "Masculine/Feminine")
282   Записывает в LabelText значение LOCTEXT("Masculine/FeminineLabelText", "Masculine/Feminine")
284 Иначе
284   Если (ConstraintName == "Muscularity")
286     Записывает в LabelText значение LOCTEXT("MuscularityLabelText", "Muscularity")
288   Иначе
288     Если (ConstraintName == "Fat")
290       Записывает в LabelText значение LOCTEXT("FatLabelText", "Fat")
292     Иначе
292       Если (ConstraintName == "Height")
294         Записывает в LabelText значение LOCTEXT("HeightLabelText", "Height")
296       Иначе
296         Если (ConstraintName == "Across Shoulder")
298           Записывает в LabelText значение LOCTEXT("AcrossShoulderLabelText", "Across Shoulder")
300         Иначе
300           Если (ConstraintName == "Shoulder to Apex")
302             Записывает в LabelText значение LOCTEXT("ShoulderToApexLabelText", "Shoulder to Apex")
304           Иначе
304             Если (ConstraintName == "Front Interscye Length")
306               Записывает в LabelText значение LOCTEXT("FrontInterscyeLengthLabelText", "Front Interscye Length")
308             Иначе
308               Если (ConstraintName == "Chest")
310                 Записывает в LabelText значение LOCTEXT("ChestLabelText", "Chest")
312               Иначе
312                 Если (ConstraintName == "Bust")
314                   Записывает в LabelText значение LOCTEXT("BustLabelText", "Bust")
316                 Иначе
316                   Если (ConstraintName == "Bust Span")
318                     Записывает в LabelText значение LOCTEXT("BustSpanLabelText", "Bust Span")
320                   Иначе
320                     Если (ConstraintName == "Underbust")
322                       Записывает в LabelText значение LOCTEXT("UnderbustLabelText", "Underbust")
324                     Иначе
324                       Если (ConstraintName == "Neck to Waist")
326                         Записывает в LabelText значение LOCTEXT("NeckToWaistLabelText", "Neck to Waist")
328                       Иначе
328                         Если (ConstraintName == "Waist")
330                           Записывает в LabelText значение LOCTEXT("WaistLabelText", "Waist")
332                         Иначе
332                           Если (ConstraintName == "High Hip")
334                             Записывает в LabelText значение LOCTEXT("HighHipLabelText", "High Hip")
336                           Иначе
336                             Если (ConstraintName == "Hip")
338                               Записывает в LabelText значение LOCTEXT("HipLabelText", "Hip")
340                             Иначе
340                               Если (ConstraintName == "Neck")
342                                 Записывает в LabelText значение LOCTEXT("NeckLabelText", "Neck")
344                               Иначе
344                                 Если (ConstraintName == "Neck Base")
346                                   Записывает в LabelText значение LOCTEXT("NeckBaseLabelText", "Neck Base")
348                                 Иначе
348                                   Если (ConstraintName == "Neck Length")
350                                     Записывает в LabelText значение LOCTEXT("NeckLengthLabelText", "Neck Length")
352                                   Иначе
352                                     Если (ConstraintName == "Upper Arm Length")
354                                       Записывает в LabelText значение LOCTEXT("UpperArmLengthLabelText", "Upper Arm Length")
356                                     Иначе
356                                       Если (ConstraintName == "Lower Arm Length")
358                                         Записывает в LabelText значение LOCTEXT("LowerArmLengthLabelText", "Lower Arm Length")
360                                       Иначе
360                                         Если (ConstraintName == "Forearm")
362                                           Записывает в LabelText значение LOCTEXT("ForearmLabelText", "Forearm")
364                                         Иначе
364                                           Если (ConstraintName == "Bicep")
366                                             Записывает в LabelText значение LOCTEXT("BicepLabelText", "Bicep")
368                                           Иначе
368                                             Если (ConstraintName == "Elbow")
370                                               Записывает в LabelText значение LOCTEXT("ElbowLabelText", "Elbow")
372                                             Иначе
372                                               Если (ConstraintName == "Wrist")
374                                                 Записывает в LabelText значение LOCTEXT("WristLabelText", "Wrist")
376                                               Иначе
376                                                 Если (ConstraintName == "Hand Circumference")
378                                                   Записывает в LabelText значение LOCTEXT("HandCircumferenceLabelText", "Hand Circumference")
380                                                 Иначе
380                                                   Если (ConstraintName == "Inseam")
382                                                     Записывает в LabelText значение LOCTEXT("InseamLabelText", "Inseam")
384                                                   Иначе
384                                                     Если (ConstraintName == "Thigh")
386                                                       Записывает в LabelText значение LOCTEXT("ThighLabelText", "Thigh")
388                                                     Иначе
388                                                       Если (ConstraintName == "Knee")
390                                                         Записывает в LabelText значение LOCTEXT("KneeLabelText", "Knee")
392                                                       Иначе
392                                                         Если (ConstraintName == "Calf")
394                                                           Записывает в LabelText значение LOCTEXT("CalfLabelText", "Calf")
396                                                         Иначе
396                                                           Если (ConstraintName == "Shoulder Height")
398                                                             Записывает в LabelText значение LOCTEXT("ShoulderHeightLabelText", "Shoulder Height")
400                                                           Иначе
400                                                             Если (ConstraintName == "Rise")
402                                                               Записывает в LabelText значение LOCTEXT("RiseLabelText", "Rise")
404                                                             Иначе
407                                                               Записывает в LabelText значение FText::FromName(ConstraintName)
410 Возвращает LabelText
```

<a id="sym-493403"></a>

## GetToolTipForConstraintName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 413 · function

```
FText GetToolTipForConstraintName(const FName & ConstraintName)
```

AST · строки 413–543

```
415 Объявляет — FText ToolTipText;
416 Если (ConstraintName == "Masculine/Feminine")
418   Записывает в ToolTipText значение LOCTEXT("Masculine/FeminineToolTipText", "Broadly define masculine or feminine traits")
420 Иначе
420   Если (ConstraintName == "Muscularity")
422     Записывает в ToolTipText значение LOCTEXT("MuscularityToolTipText", "Makes changes to global muscle mass")
424   Иначе
424     Если (ConstraintName == "Fat")
426       Записывает в ToolTipText значение LOCTEXT("FatToolTipText", "Makes changes to global fat mass")
428     Иначе
428       Если (ConstraintName == "Height")
430         Записывает в ToolTipText значение LOCTEXT("HeightToolTipText", "Specify height (cm)")
432       Иначе
432         Если (ConstraintName == "Across Shoulder")
434           Записывает в ToolTipText значение LOCTEXT("AcrossShoulderToolTipText", "Specify shoulder width (cm). When used in conjunction with Front Interscye, can help define shoulder shaping.")
436         Иначе
436           Если (ConstraintName == "Shoulder to Apex")
438             Записывает в ToolTipText значение LOCTEXT("ShoulderToApexToolTipText", "Specify shoulder to apex (cm). Effects chest shaping.")
440           Иначе
440             Если (ConstraintName == "Front Interscye Length")
442               Записывает в ToolTipText значение LOCTEXT("FrontInterscyeLengthToolTipText", "Specify front interscye width (cm). When used in conjunction with Across Shoulders, can help define chest shaping.")
444             Иначе
444               Если (ConstraintName == "Bust " || ConstraintName == "Chest")
446                 Записывает в ToolTipText значение LOCTEXT("ChestToolTipText", "Specify chest/bust circumference (cm). When used in conjunction with Underbust helps separate back and cup measurements.")
448               Иначе
448                 Если (ConstraintName == "Bust Span")
450                   Записывает в ToolTipText значение LOCTEXT("BustSpanToolTipText", "Specify bust span (cm)")
452                 Иначе
452                   Если (ConstraintName == "Underbust")
454                     Записывает в ToolTipText значение LOCTEXT("UnderbustToolTipText", "Specify underbust circumference (cm). When used in conjunction with Bust helps separate back and cup measurements.")
456                   Иначе
456                     Если (ConstraintName == "Neck to Waist")
458                       Записывает в ToolTipText значение LOCTEXT("NeckToWaistToolTipText", "Specify neck to waist length (cm).")
460                     Иначе
460                       Если (ConstraintName == "Waist")
462                         Записывает в ToolTipText значение LOCTEXT("WaistToolTipText", "Specify waist circumference (cm)")
464                       Иначе
464                         Если (ConstraintName == "High Hip")
466                           Записывает в ToolTipText значение LOCTEXT("HighHipToolTipText", "Specify high hip circumference (cm). Useful as a shaping modifier in conjunction with Hip.")
468                         Иначе
468                           Если (ConstraintName == "Hip")
470                             Записывает в ToolTipText значение LOCTEXT("HipToolTipText", "Specify hip circumference (cm)")
472                           Иначе
472                             Если (ConstraintName == "Neck")
474                               Записывает в ToolTipText значение LOCTEXT("NeckToolTipText", "Specify neck circumference (cm)")
476                             Иначе
476                               Если (ConstraintName == "Neck Base")
478                                 Записывает в ToolTipText значение LOCTEXT("NeckBaseToolTipText", "Specify neck base circumference (cm)")
480                               Иначе
480                                 Если (ConstraintName == "Neck Length")
482                                   Записывает в ToolTipText значение LOCTEXT("NeckLengthToolTipText", "Specify neck length (cm)")
484                                 Иначе
484                                   Если (ConstraintName == "Upper Arm Length")
486                                     Записывает в ToolTipText значение LOCTEXT("UpperArmLengthToolTipText", "Specify upper arm length (cm)")
488                                   Иначе
488                                     Если (ConstraintName == "Lower Arm Length")
490                                       Записывает в ToolTipText значение LOCTEXT("LowerArmLengthToolTipText", "Specify lower arm length (cm)")
492                                     Иначе
492                                       Если (ConstraintName == "Forearm")
494                                         Записывает в ToolTipText значение LOCTEXT("ForearmToolTipText", "Specify forearm circumference (cm)")
496                                       Иначе
496                                         Если (ConstraintName == "Bicep")
498                                           Записывает в ToolTipText значение LOCTEXT("BicepToolTipText", "Specify bicep circumference (cm)")
500                                         Иначе
500                                           Если (ConstraintName == "Elbow")
502                                             Записывает в ToolTipText значение LOCTEXT("ElbowToolTipText", "Specify elbow circumference (cm)")
504                                           Иначе
504                                             Если (ConstraintName == "Wrist")
506                                               Записывает в ToolTipText значение LOCTEXT("WristToolTipText", "Specify wrist circumference (cm)")
508                                             Иначе
508                                               Если (ConstraintName == "Hand Circumference")
510                                                 Записывает в ToolTipText значение LOCTEXT("HandCircumferenceToolTipText", "Specify hand circumference (cm)")
512                                               Иначе
512                                                 Если (ConstraintName == "Inseam")
514                                                   Записывает в ToolTipText значение LOCTEXT("InseamToolTipText", "Specify floor to crotch length (cm). When used in conjunction with Height, can be used to define upper/lower body height ratio.")
516                                                 Иначе
516                                                   Если (ConstraintName == "Thigh")
518                                                     Записывает в ToolTipText значение LOCTEXT("ThighToolTipText", "Specify thigh circumference (cm)")
520                                                   Иначе
520                                                     Если (ConstraintName == "Knee")
522                                                       Записывает в ToolTipText значение LOCTEXT("KneeToolTipText", "Specify knee circumference (cm)")
524                                                     Иначе
524                                                       Если (ConstraintName == "Calf")
526                                                         Записывает в ToolTipText значение LOCTEXT("CalfToolTipText", "Specify calf circumference (cm)")
528                                                       Иначе
528                                                         Если (ConstraintName == "Shoulder Height")
530                                                           Записывает в ToolTipText значение LOCTEXT("ShoulderHeightToolTipText", "Floor to shoulder height (read only)")
532                                                         Иначе
532                                                           Если (ConstraintName == "Rise")
534                                                             Записывает в ToolTipText значение LOCTEXT("RiseToolTipText", "Top of waistband in front, to top of waistband at the back (read only)")
536                                                           Иначе
539                                                             Записывает в ToolTipText значение FText::FromName(ConstraintName)
542 Возвращает ToolTipText
```

<a id="sym-493404"></a>

## SParametricConstraintTableRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 549 · function

```
SParametricConstraintTableRow::SLATE_BEGIN_ARGS(SParametricConstraintTableRow)
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-493405"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 551 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT(FMetaHumanCharacterBodyConstraintItemPtr,ConstraintItem)
```

Границы Ctags · строки 551–616

```
566 Записывает в ConstraintItem значение InArgs._ConstraintItem
567 Записывает в OnBeginConstraintEditingDelegate значение InArgs._OnBeginConstraintEditing
568 Записывает в OnConstraintsChangedDelegate значение InArgs._OnConstraintsChanged
570 Если (ConstraintItem.IsValid())
572   Вызывает STableRow<FMetaHumanCharacterBodyConstraintItemPtr>::Construct( STableRow<FMetaHumanCharacterBodyConstraintItemPtr>::FArguments() .ShowSelection(false) .Style(InArgs._Style) .Content() [ SNew(SMetaHumanCharacterEditorParametricConstraintView) .ConstraintName(ConstraintItem->Name) .Label(GetLabelForConstraintName(ConstraintItem->Name)) .ToolTip(GetToolTipForConstraintName(ConstraintItem->Name)) .PinVisibility(InArgs._PinVisibility) .IsEnabled(InArgs._IsEnabled) .MinValue_Lambda([this]() { return ConstraintItem->MinMeasurement; }) .MaxValue_Lambda([this]() { return ConstraintItem->MaxMeasurement; }) .TargetMeasurement_Lambda([this]() { return ConstraintItem->TargetMeasurement; }) .OnBeginConstraintEditing_Lambda([this]() { OnBeginConstraintEditingDelegate.ExecuteIfBound(); }) .OnParametricConstraintChanged_Lambda([this](float NewValue, bool bIsPinned, bool bCommit) { ConstraintItem->TargetMeasurement = NewValue; ConstraintItem->bIsActive = bIsPinned; OnConstraintsChangedDelegate.ExecuteIfBound(bCommit); }) .ActualMeasurement_Lambda([this]() { return ConstraintItem->ActualMeasurement; }) .IsPinned_Lambda([this]() { return ConstraintItem->bIsActive; }) ], InOwnerTableView)
```

<a id="sym-493406"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 585 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0102()
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [this]
586 Возвращает ConstraintItem->MinMeasurement
```

<a id="sym-493407"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 589 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0202()
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [this]
590 Возвращает ConstraintItem->MaxMeasurement
```

<a id="sym-493408"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 593 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0302()
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [this]
594 Возвращает ConstraintItem->TargetMeasurement
```

<a id="sym-493409"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 597 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0402()
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [this]
598 Вызывает OnBeginConstraintEditingDelegate.ExecuteIfBound()
```

<a id="sym-493410"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 601 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0502(float NewValue, bool bIsPinned, bool bCommit)
```

Лямбда AST · строки 601–605

```
600 Захват лямбды — [this]
602 Записывает в ConstraintItem->TargetMeasurement значение NewValue
603 Записывает в ConstraintItem->bIsActive значение bIsPinned
604 Вызывает OnConstraintsChangedDelegate.ExecuteIfBound(bCommit)
```

<a id="sym-493411"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 607 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0602()
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — [this]
608 Возвращает ConstraintItem->ActualMeasurement
```

<a id="sym-493412"></a>

## SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 611 · function

```
SParametricConstraintTableRow::SLATE_ARGUMENT::__anon32f2c27c0702()
```

Лямбда AST · строки 611–613

```
610 Захват лямбды — [this]
612 Возвращает ConstraintItem->bIsActive
```

<a id="sym-493413"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::MakeConstraintRowWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 624 · function

```
TSharedRef<ITableRow> SMetaHumanCharacterEditorParametricConstraintsPanel::MakeConstraintRowWidget(FMetaHumanCharacterBodyConstraintItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 624–633

```
626 Возвращает SNew(SParametricConstraintTableRow, OwnerTable) .ConstraintItem(Item) .Style(FMetaHumanCharacterEditorStyle::Get(), TEXT("MetaHumanCharacterEditorTools.ParametricBody.TableRow")) .OnBeginConstraintEditing(this, &SMetaHumanCharacterEditorParametricConstraintsPanel::OnBeginConstraintEditing) .OnConstraintsChanged(this, &SMetaHumanCharacterEditorParametricConstraintsPanel::OnConstraintChanged) .PinVisibility(DiagnosticView ? EVisibility::Hidden : EVisibility::Visible) .IsEnabled(!DiagnosticView)
```

<a id="sym-493414"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnGroupPinCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 635 · function

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnGroupPinCheckStateChanged(ECheckBoxState CheckState)
```

AST · строки 635–665

```
637 Объявляет — bool bGroupHasPinnedItems = false;
638 Объявляет — bool bGroupHasUnpinnedItems = false;
639 Перебор — for (const FMetaHumanCharacterBodyConstraintItemPtr& Item : ItemsSource)
641   Если (Item->bIsActive)
643     Записывает в bGroupHasPinnedItems значение true
645   Иначе
647     Записывает в bGroupHasUnpinnedItems значение true
652 Объявляет — bool bGroupActive = CheckState == ECheckBoxState::Checked;
653 Если (bGroupHasPinnedItems && bGroupHasUnpinnedItems)
655   Записывает в bGroupActive значение true
658 Перебор — for (const FMetaHumanCharacterBodyConstraintItemPtr& Item : ItemsSource)
660   Записывает в Item->bIsActive значение bGroupActive
663 Объявляет — const bool bCommit = true;
664 Вызывает OnConstraintChanged(bCommit)
```

<a id="sym-493415"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 667 · function

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnBeginConstraintEditing()
```

Передаёт управление OnBeginConstraintEditingDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 667–670

```
669 Вызывает OnBeginConstraintEditingDelegate.ExecuteIfBound()
```

<a id="sym-493416"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnConstraintChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 672 · function

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnConstraintChanged(bool bCommit)
```

Передаёт управление OnConstraintsChangedDelegate.ExecuteIfBound с аргументами bCommit. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает OnConstraintsChangedDelegate.ExecuteIfBound(bCommit)
```

<a id="sym-493417"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::GetGroupPinCheckState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.cpp, строка 677 · function

```
ECheckBoxState SMetaHumanCharacterEditorParametricConstraintsPanel::GetGroupPinCheckState() const
```

AST · строки 677–696

```
679 Объявляет — ECheckBoxState GroupPinState = ECheckBoxState::Unchecked;
680 Объявляет — bool bAllPinned = true;
681 Перебор — for (const FMetaHumanCharacterBodyConstraintItemPtr& Item : ItemsSource)
683   Если (Item->bIsActive)
685     Записывает в GroupPinState значение ECheckBoxState::Undetermined
687   Записывает в bAllPinned значение bAllPinned & Item->bIsActive
690 Если (bAllPinned)
692   Записывает в GroupPinState значение ECheckBoxState::Checked
695 Возвращает GroupPinState
```

<a id="sym-493418"></a>

## SMetaHumanCharacterEditorParametricSpinBox::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 20 · prototype

```
SMetaHumanCharacterEditorParametricSpinBox::DECLARE_DELEGATE_TwoParams(FOnValueChanged,NumericType,bool bCommit)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType,bool bCommit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493419"></a>

## SMetaHumanCharacterEditorParametricSpinBox::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 23 · prototype

```
SMetaHumanCharacterEditorParametricSpinBox::DECLARE_DELEGATE_RetVal_OneParam(TOptional<FText>,FOnGetDisplayValue,NumericType)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FText>,FOnGetDisplayValue,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493420"></a>

## SMetaHumanCharacterEditorParametricSpinBox::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 26 · function

```
SMetaHumanCharacterEditorParametricSpinBox::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorParametricSpinBox<NumericType>)
```

AST · строки 26–29

```
27 Инициализирует — : _MinValue(TNumericLimits<NumericType>::Lowest()) , _MaxValue(TNumericLimits<NumericType>::Max())
29 Пустое тело функции.
```

<a id="sym-493421"></a>

## SMetaHumanCharacterEditorParametricSpinBox::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 32 · prototype

```
SMetaHumanCharacterEditorParametricSpinBox::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Font color and opacity
```

<a id="sym-493422"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetSliderValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 61 · prototype

```
float SMetaHumanCharacterEditorParametricSpinBox::GetSliderValue() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493389)

<a id="sym-493423"></a>

## SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 62 · prototype

```
void SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueChanged(float NewValue,bool bCommit) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493390)

<a id="sym-493424"></a>

## SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueCommitted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 63 · prototype

```
void SMetaHumanCharacterEditorParametricSpinBox::OnSliderValueCommitted(float NewValue,ETextCommit::Type CommitType) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493391)

<a id="sym-493425"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetOutputValueText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 64 · prototype

```
FText SMetaHumanCharacterEditorParametricSpinBox::GetOutputValueText() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493392)

<a id="sym-493426"></a>

## SMetaHumanCharacterEditorParametricSpinBox::GetDisplayText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 65 · prototype

```
TOptional<FText> SMetaHumanCharacterEditorParametricSpinBox::GetDisplayText(float Value) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493393)

<a id="sym-493427"></a>

## SMetaHumanCharacterEditorParametricConstraintView::DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 88 · prototype

```
SMetaHumanCharacterEditorParametricConstraintView::DECLARE_DELEGATE_ThreeParams(FOnParametricConstraintChanged,float TargetMeasurement,bool bIsPinned,bool bCommit)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnParametricConstraintChanged,float TargetMeasurement,bool bIsPinned,bool bCommit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-493428"></a>

## SMetaHumanCharacterEditorParametricConstraintView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 91 · function

```
SMetaHumanCharacterEditorParametricConstraintView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorParametricConstraintView)
```

AST · строки 91–93

```
92 Инициализирует — : _IsEnabled(true)
93 Пустое тело функции.
```

<a id="sym-493429"></a>

## SMetaHumanCharacterEditorParametricConstraintView::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 95 · prototype

```
SMetaHumanCharacterEditorParametricConstraintView::SLATE_ATTRIBUTE(float,TargetMeasurement)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-493430"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetDisplayText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 126 · prototype

```
TOptional<FText> SMetaHumanCharacterEditorParametricConstraintView::GetDisplayText(float TargetValue) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493395)

<a id="sym-493431"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetParametricValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 127 · prototype

```
float SMetaHumanCharacterEditorParametricConstraintView::GetParametricValue() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493396)

<a id="sym-493432"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 128 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintView::OnBeginConstraintEditing() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493397)

<a id="sym-493433"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 129 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintView::OnConstraintTargetChanged(const float Value,bool bCommit) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493398)

<a id="sym-493434"></a>

## SMetaHumanCharacterEditorParametricConstraintView::GetConstraintChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 130 · prototype

```
ECheckBoxState SMetaHumanCharacterEditorParametricConstraintView::GetConstraintChecked() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493399)

<a id="sym-493435"></a>

## SMetaHumanCharacterEditorParametricConstraintView::OnConstraintPinnedChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 131 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintView::OnConstraintPinnedChanged(ECheckBoxState CheckState) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493400)

<a id="sym-493436"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 144 · prototype

```
SMetaHumanCharacterEditorParametricConstraintsPanel::DECLARE_DELEGATE_OneParam(FOnConstraintChanged,bool)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConstraintChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493437"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 147 · function

```
SMetaHumanCharacterEditorParametricConstraintsPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorParametricConstraintsPanel)
```

AST · строки 147–150

```
148 Инициализирует — : _ListItemsSource(nullptr) , _Padding(FMargin(0.f))
150 Пустое тело функции.
```

<a id="sym-493438"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 152 · prototype

```
SMetaHumanCharacterEditorParametricConstraintsPanel::SLATE_ARGUMENT(const TArray<FMetaHumanCharacterBodyConstraintItemPtr> *,ListItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-493439"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::MakeConstraintRowWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 168 · prototype

```
TSharedRef<ITableRow> SMetaHumanCharacterEditorParametricConstraintsPanel::MakeConstraintRowWidget(FMetaHumanCharacterBodyConstraintItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0494.md#sym-493413)

<a id="sym-493440"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnGroupPinCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 169 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnGroupPinCheckStateChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-0494.md#sym-493414)

<a id="sym-493441"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 170 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnBeginConstraintEditing()
```

[Разбор связанной реализации](symbols-0494.md#sym-493415)

<a id="sym-493442"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::OnConstraintChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 171 · prototype

```
void SMetaHumanCharacterEditorParametricConstraintsPanel::OnConstraintChanged(bool bCommit)
```

[Разбор связанной реализации](symbols-0494.md#sym-493416)

<a id="sym-493443"></a>

## SMetaHumanCharacterEditorParametricConstraintsPanel::GetGroupPinCheckState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorParametricView.h, строка 172 · prototype

```
ECheckBoxState SMetaHumanCharacterEditorParametricConstraintsPanel::GetGroupPinCheckState() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493417)

<a id="sym-493444"></a>

## SMetaHumanCharacterEditorTeethSlider::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 14 · function

```
void SMetaHumanCharacterEditorTeethSlider::Construct(const FArguments & InArgs)
```

AST · строки 14–82

```
16 Записывает в MinValue значение InArgs._MinValue
17 Записывает в MaxValue значение InArgs._MaxValue
19 Записывает в Orientation значение InArgs._Orientation
20 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
21 Записывает в OnMouseCaptureBeginDelegate значение InArgs._OnMouseCaptureBegin
23 Объявляет — const FSlateRenderTransform RenderTransform = Orientation == EOrientation::Orient_Horizontal ? FSlateRenderTransform() : FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(-90.f)));
28 Объявляет — const float BoxWidth = (Orientation == EOrientation::Orient_Horizontal) ? 90.f : 20.f;
29 Объявляет — const float BoxHeight = (Orientation == EOrientation::Orient_Horizontal) ? 20.f : 90.f;
31 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .Image(this, &SMetaHumanCharacterEditorTeethSlider::GetElipseBrush) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .RenderTransformPivot(FVector2D(0.5f, 0.5f)) .RenderTransform(RenderTransform) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Teeth.Arrow"))) .Visibility(this, &SMetaHumanCharacterEditorTeethSlider::GetArrowVisibility) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(BoxWidth) .HeightOverride(BoxHeight) [ SAssignNew(Slider, SSlider) .ToolTipText(InArgs._ToolTipText) .MouseUsesStep(true) .StepSize(.001) .IndentHandle(false) .Style(FMetaHumanCharacterEditorStyle::Get(), TEXT("MetaHumanCharacterEditorTools.Teeth.Slider")) .MinValue(MinValue) .MaxValue(MaxValue) .PreventThrottling(true) .Value(InArgs._Value) .OnValueChanged(this, &SMetaHumanCharacterEditorTeethSlider::OnValueChanged) .SliderBarColor(FLinearColor::Transparent) .SliderHandleColor(FLinearColor::Transparent) .OnMouseCaptureBegin(this, &SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureBegin) .OnMouseCaptureEnd(this, &SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureEnd) .Orientation(Orientation) ] ] ]
```

<a id="sym-493445"></a>

## SMetaHumanCharacterEditorTeethSlider::OnValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 84 · function

```
void SMetaHumanCharacterEditorTeethSlider::OnValueChanged(float NewValue)
```

AST · строки 84–91

```
86 Если (Slider.IsValid())
88   Объявляет — constexpr bool bIsInteractive = true;
89   Вызывает OnValueChangedDelegate.ExecuteIfBound(NewValue, bIsInteractive)
```

<a id="sym-493446"></a>

## SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureBegin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 93 · function

```
void SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureBegin()
```

AST · строки 93–105

```
95 Записывает в bIsDragging значение true
97 Если (Slider.IsValid())
99   Вызывает Slider->SetSliderBarColor(FLinearColor::White)
100   Вызывает Slider->SetSliderHandleColor(FLinearColor::White)
101   Вызывает Slider->SetCursor(EMouseCursor::None)
104 Вызывает OnMouseCaptureBeginDelegate.ExecuteIfBound()
```

<a id="sym-493447"></a>

## SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureEnd

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 107 · function

```
void SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureEnd()
```

AST · строки 107–120

```
109 Записывает в bIsDragging значение false
111 Если (Slider.IsValid())
113   Вызывает Slider->SetSliderBarColor(FLinearColor::Transparent)
114   Вызывает Slider->SetSliderHandleColor(FLinearColor::Transparent)
115   Вызывает Slider->SetCursor(EMouseCursor::Default)
117   Объявляет — constexpr bool bIsInteractive = false;
118   Вызывает OnValueChangedDelegate.ExecuteIfBound(Slider->GetValue(), bIsInteractive)
```

<a id="sym-493448"></a>

## SMetaHumanCharacterEditorTeethSlider::GetElipseBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 122 · function

```
const FSlateBrush * SMetaHumanCharacterEditorTeethSlider::GetElipseBrush() const
```

AST · строки 122–128

```
124 Возвращает bIsDragging ? FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Teeth.FullElipse")) : FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Teeth.EmptyElipse"))
```

<a id="sym-493449"></a>

## SMetaHumanCharacterEditorTeethSlider::GetArrowVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 130 · function

```
EVisibility SMetaHumanCharacterEditorTeethSlider::GetArrowVisibility() const
```

Выбирает возвращаемое выражение по условию bIsDragging. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::Visible.

AST · строки 130–133

```
132 Возвращает bIsDragging ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-493450"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 135 · function

```
void SMetaHumanCharacterEditorTeethSlidersPanel::Construct(const FArguments & InArgs)
```

AST · строки 135–178

```
137 Записывает в OnGetTeethSliderPropertyValueDelegate значение InArgs._OnGetTeethSliderValue
138 Записывает в OnTeethSliderPropertyEditedDelegate значение InArgs._OnTeethSliderPropertyEdited
139 Записывает в OnTeethSliderValueChangedDelegate значение InArgs._OnTeethSliderValueChanged
141 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(FAnchors(0.5f, 0.5f)) .Offset(FMargin(0.f, 0.f)) .AutoSize(true) [ SNew(SImage) .DesiredSizeOverride(FVector2D(320.f, 260.f)) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Teeth.Preview"))) ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TeethSlidersCanvas, SConstraintCanvas) ] ] ]
177 Вызывает MakeTeethSlidersCanvas()
```

<a id="sym-493451"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::MakeTeethSlidersCanvas

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 180 · function

```
void SMetaHumanCharacterEditorTeethSlidersPanel::MakeTeethSlidersCanvas()
```

AST · строки 180–286

```
182 Если (!TeethSlidersCanvas.IsValid())
184   Завершает вызов без значения
188 Объявляет — FProperty* NarrownessProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, Narrowness));
189 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-140.f, -30.f)) .AutoSize(true) [ CreateTeethPropertySlider(NarrownessProperty, Orient_Horizontal) ]
198 Объявляет — FProperty* RecedingGumsProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, RecedingGums));
199 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-75.f, -30.f)) .AutoSize(true) [ CreateTeethPropertySlider(RecedingGumsProperty, Orient_Vertical) ]
208 Объявляет — FProperty* PolycanineProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, Polycanine));
209 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-25.f, -30.f)) .AutoSize(true) [ CreateTeethPropertySlider(PolycanineProperty, Orient_Vertical) ]
218 Объявляет — FProperty* ToothLengthProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, ToothLength));
219 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(70.f, -15.f)) .AutoSize(true) [ CreateTeethPropertySlider(ToothLengthProperty, Orient_Vertical) ]
228 Объявляет — FProperty* UpperShiftProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, UpperShift));
229 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(70.f, -75.f)) .AutoSize(true) [ CreateTeethPropertySlider(UpperShiftProperty, Orient_Horizontal) ]
238 Объявляет — FProperty* OverbiteProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, Overbite));
239 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(120.f, -40.f)) .AutoSize(true) [ CreateTeethPropertySlider(OverbiteProperty, Orient_Horizontal) ]
248 Объявляет — FProperty* WornDownProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, WornDown));
249 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-100.f, 40.f)) .AutoSize(true) [ CreateTeethPropertySlider(WornDownProperty, Orient_Vertical) ]
258 Объявляет — FProperty* ToothSpacingProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, ToothSpacing));
259 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(-25.f, 70.f)) .AutoSize(true) [ CreateTeethPropertySlider(ToothSpacingProperty, Orient_Horizontal) ]
268 Объявляет — FProperty* LowerShiftProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, LowerShift));
269 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(40.f, 80.f)) .AutoSize(true) [ CreateTeethPropertySlider(LowerShiftProperty, Orient_Horizontal) ]
278 Объявляет — FProperty* OverjetProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, Overjet));
279 Операция — TeethSlidersCanvas->AddSlot() .Anchors(FAnchors(0.5f)) .Offset(FMargin(130.f, 20.f)) .AutoSize(true) [ CreateTeethPropertySlider(OverjetProperty, Orient_Horizontal) ]
```

<a id="sym-493452"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::CreateTeethPropertySlider

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 288 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorTeethSlidersPanel::CreateTeethPropertySlider(FProperty * Property,EOrientation Orientation)
```

AST · строки 288–317

```
290 Если (!Property)
292   Возвращает SNullWidget::NullWidget
295 Объявляет — float MinValue = 0.f;
296 Объявляет — float MaxValue = 1.f;
297 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
298 Если (NumericProperty)
300   Объявляет — const FString& MinValueAsString = Property->GetMetaData(TEXT("ClampMin"));
301   Объявляет — const FString& MaxValueAsString = Property->GetMetaData(TEXT("ClampMax"));
302   Записывает в MinValue значение FCString::Atoi(*MinValueAsString)
303   Записывает в MaxValue значение FCString::Atoi(*MaxValueAsString)
306 Объявляет — const TSharedRef<SWidget> TeethPropertySlider = SNew(SMetaHumanCharacterEditorTeethSlider) .ToolTipText(Property->GetDisplayNameText()) .Orientation(Orientation) .MinValue(MinValue) .MaxValue(MaxValue) .Value(this, &SMetaHumanCharacterEditorTeethSlidersPanel::GetTeethSliderValue, Property) .OnValueChanged(this, &SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderValueChanged, Property) .OnMouseCaptureBegin(this, &SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderMouseCaptureBegin, Property);
316 Возвращает TeethPropertySlider
```

<a id="sym-493453"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::GetTeethSliderValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 319 · function

```
float SMetaHumanCharacterEditorTeethSlidersPanel::GetTeethSliderValue(FProperty * Property) const
```

AST · строки 319–327

```
321 Если (Property && OnGetTeethSliderPropertyValueDelegate.IsBound())
323   Возвращает OnGetTeethSliderPropertyValueDelegate.Execute(Property).GetValue()
326 Возвращает 0.f
```

<a id="sym-493454"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 329 · function

```
void SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderValueChanged(const float Value,bool bIsInteractive,FProperty * Property)
```

Передаёт управление OnTeethSliderValueChangedDelegate.ExecuteIfBound с аргументами Value, bIsInteractive, Property. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает OnTeethSliderValueChangedDelegate.ExecuteIfBound(Value, bIsInteractive, Property)
```

<a id="sym-493455"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderMouseCaptureBegin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.cpp, строка 334 · function

```
void SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderMouseCaptureBegin(FProperty * Property)
```

Передаёт управление OnTeethSliderPropertyEditedDelegate.ExecuteIfBound с аргументами Property. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает OnTeethSliderPropertyEditedDelegate.ExecuteIfBound(Property)
```

<a id="sym-493456"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TOptional<float>,FOnGetTeethSliderPropertyValue,FProperty *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<float>,FOnGetTeethSliderPropertyValue,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-493457"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 14 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnTeethSliderPropertyValueChanged,float InValue,bool bInIsInteractive,FProperty *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTeethSliderPropertyValueChanged,float InValue,bool bInIsInteractive,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-493458"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 15 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnTeethSliderValueChanged,float InValue,bool bInIsInteractive)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTeethSliderValueChanged,float InValue,bool bInIsInteractive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493459"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTeethSliderPropertyEdited,FProperty *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTeethSliderPropertyEdited,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493460"></a>

## SMetaHumanCharacterEditorTeethSlider::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 22 · function

```
SMetaHumanCharacterEditorTeethSlider::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorTeethSlider)
```

AST · строки 22–26

```
23 Инициализирует — : _MinValue(0.f) , _MaxValue(1.f) , _Orientation(EOrientation::Orient_Horizontal)
26 Пустое тело функции.
```

<a id="sym-493461"></a>

## SMetaHumanCharacterEditorTeethSlider::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 29 · prototype

```
SMetaHumanCharacterEditorTeethSlider::SLATE_ATTRIBUTE(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A value that drives where the slider handle appears.
```

<a id="sym-493462"></a>

## SMetaHumanCharacterEditorTeethSlider::OnValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 53 · prototype

```
void SMetaHumanCharacterEditorTeethSlider::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0494.md#sym-493445)

Комментарий исходника

```
Called when the value of the slider changes.
```

<a id="sym-493463"></a>

## SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureBegin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 56 · prototype

```
void SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0494.md#sym-493446)

Комментарий исходника

```
Called when mouse capture on the slider begins.
```

<a id="sym-493464"></a>

## SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureEnd

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 59 · prototype

```
void SMetaHumanCharacterEditorTeethSlider::OnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0494.md#sym-493447)

Комментарий исходника

```
Called when mouse capture on the slider ends.
```

<a id="sym-493465"></a>

## SMetaHumanCharacterEditorTeethSlider::GetElipseBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 62 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorTeethSlider::GetElipseBrush() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493448)

Комментарий исходника

```
Gets the slider's elipse brush.
```

<a id="sym-493466"></a>

## SMetaHumanCharacterEditorTeethSlider::GetArrowVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 65 · prototype

```
EVisibility SMetaHumanCharacterEditorTeethSlider::GetArrowVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493449)

Комментарий исходника

```
Gets the visibility of slider's arrow.
```

<a id="sym-493467"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 85 · function

```
SMetaHumanCharacterEditorTeethSlidersPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorTeethSlidersPanel)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-493468"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 89 · prototype

```
SMetaHumanCharacterEditorTeethSlidersPanel::SLATE_EVENT(FOnGetTeethSliderPropertyValue,OnGetTeethSliderValue)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to get the teeth slider value.
```

<a id="sym-493469"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::MakeTeethSlidersCanvas

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 104 · prototype

```
void SMetaHumanCharacterEditorTeethSlidersPanel::MakeTeethSlidersCanvas()
```

[Разбор связанной реализации](symbols-0494.md#sym-493451)

Комментарий исходника

```
Makes the Teeth Slider main canvas widget.
```

<a id="sym-493470"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::CreateTeethPropertySlider

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 107 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorTeethSlidersPanel::CreateTeethPropertySlider(FProperty * Property,EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0494.md#sym-493452)

Комментарий исходника

```
Creates the slider for showing the Teeth properties.
```

<a id="sym-493471"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::GetTeethSliderValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 110 · prototype

```
float SMetaHumanCharacterEditorTeethSlidersPanel::GetTeethSliderValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493453)

Комментарий исходника

```
Gets the value of the teeth slider assigned to the given property.
```

<a id="sym-493472"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 113 · prototype

```
void SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderValueChanged(const float Value,bool bIsInteractive,FProperty * Property)
```

[Разбор связанной реализации](symbols-0494.md#sym-493454)

Комментарий исходника

```
Called when the value of a teeth slider has changed.
```

<a id="sym-493473"></a>

## SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderMouseCaptureBegin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTeethSlidersPanel.h, строка 116 · prototype

```
void SMetaHumanCharacterEditorTeethSlidersPanel::OnTeethSliderMouseCaptureBegin(FProperty * Property)
```

[Разбор связанной реализации](symbols-0494.md#sym-493455)

Комментарий исходника

```
Called when the mouse capture of a teeth slider begins.
```

<a id="sym-493474"></a>

## SMetaHumanCharacterEditorTextComboBox::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 5 · function

```
void SMetaHumanCharacterEditorTextComboBox::Construct(const SMetaHumanCharacterEditorTextComboBox::FArguments & InArgs,const TArray<TSharedPtr<FString>> & InComboBoxOptions,const TSharedPtr<FString> & InInitiallySelectedItem)
```

AST · строки 5–29

```
7 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
8 Записывает в OnSelectionChangedItem значение InArgs._OnSelectionChangedItem
9 Записывает в PlaceholderText значение InArgs._PlaceholderText
10 Записывает в ComboBoxOptions значение InComboBoxOptions
12 Вызывает check(OnSelectionChanged.IsBound() || OnSelectionChangedItem.IsBound())
14 Операция — ChildSlot [ SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ComboBoxOptions) .InitiallySelectedItem(InInitiallySelectedItem) .OnGenerateWidget(this, &SMetaHumanCharacterEditorTextComboBox::OnGenerateWidget) .OnSelectionChanged(this, &SMetaHumanCharacterEditorTextComboBox::OnComboBoxSelectionChanged) .IsEnabled(InArgs._IsEnabled) .Content() [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorTextComboBox::GetSelectedItemAsText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-493475"></a>

## SMetaHumanCharacterEditorTextComboBox::SetSelectedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 31 · function

```
void SMetaHumanCharacterEditorTextComboBox::SetSelectedItem(const int32 InIdx)
```

AST · строки 31–42

```
33 Если (ComboBox.IsValid() && InIdx >= 0 && InIdx < ComboBoxOptions.Num())
35   Если (ComboBox->GetSelectedItem() != ComboBoxOptions[InIdx])
37     Вызывает ComboBox->SetSelectedItem(ComboBoxOptions[InIdx])
38     Вызывает OnSelectionChanged.ExecuteIfBound(InIdx)
39     Вызывает OnSelectionChangedItem.ExecuteIfBound(*ComboBoxOptions[InIdx])
```

<a id="sym-493476"></a>

## SMetaHumanCharacterEditorTextComboBox::SetOptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 44 · function

```
void SMetaHumanCharacterEditorTextComboBox::SetOptions(const TArray<TSharedPtr<FString>> & InComboBoxOptions)
```

AST · строки 44–51

```
46 Записывает в ComboBoxOptions значение InComboBoxOptions
47 Если (ComboBox.IsValid())
49   Вызывает ComboBox->RefreshOptions()
```

<a id="sym-493477"></a>

## SMetaHumanCharacterEditorTextComboBox::ClearSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 53 · function

```
void SMetaHumanCharacterEditorTextComboBox::ClearSelection() const
```

AST · строки 53–59

```
55 Если (ComboBox.IsValid())
57   Вызывает ComboBox->ClearSelection()
```

<a id="sym-493478"></a>

## SMetaHumanCharacterEditorTextComboBox::OnGenerateWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 61 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorTextComboBox::OnGenerateWidget(TSharedPtr<FString> InItem)
```

AST · строки 61–69

```
63 Вызывает check(InItem.IsValid())
65 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-493479"></a>

## SMetaHumanCharacterEditorTextComboBox::OnComboBoxSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 71 · function

```
void SMetaHumanCharacterEditorTextComboBox::OnComboBoxSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 71–86

```
73 Если (InItem.IsValid() && InSelectInfo != ESelectInfo::Direct)
75   Объявляет — int32 SelectedIdx = -1;
76   Цикл — for (int32 Idx = 0; Idx < ComboBoxOptions.Num(); ++Idx)
78     Если (ComboBoxOptions[Idx] == InItem)
80       Записывает в SelectedIdx значение Idx
83   Вызывает OnSelectionChanged.ExecuteIfBound(SelectedIdx)
84   Вызывает OnSelectionChangedItem.ExecuteIfBound(*InItem)
```

<a id="sym-493480"></a>

## SMetaHumanCharacterEditorTextComboBox::GetSelectedItemAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.cpp, строка 88 · function

```
FText SMetaHumanCharacterEditorTextComboBox::GetSelectedItemAsText() const
```

AST · строки 88–97

```
90 Объявляет — const TSharedPtr<FString> SelectedItem = ComboBox.IsValid() ? ComboBox->GetSelectedItem() : nullptr;
91 Если (SelectedItem.IsValid() && !SelectedItem->IsEmpty())
93   Возвращает FText::FromString(*SelectedItem.Get())
96 Возвращает PlaceholderText.Get(FText::GetEmpty())
```

<a id="sym-493481"></a>

## SMetaHumanCharacterEditorTextComboBox::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 13 · function

```
SMetaHumanCharacterEditorTextComboBox::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,int32)
```

Границы Ctags · строки 13–16

```
16 Пустое тело функции.
```

<a id="sym-493482"></a>

## SMetaHumanCharacterEditorTextComboBox::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 19 · prototype

```
SMetaHumanCharacterEditorTextComboBox::SLATE_ATTRIBUTE(FText,PlaceholderText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Placeholder text when no option is selected.
```

<a id="sym-493483"></a>

## SMetaHumanCharacterEditorTextComboBox::SetSelectedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 32 · prototype

```
void SMetaHumanCharacterEditorTextComboBox::SetSelectedItem(const int32 InIdx)
```

[Разбор связанной реализации](symbols-0494.md#sym-493475)

<a id="sym-493484"></a>

## SMetaHumanCharacterEditorTextComboBox::SetOptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 34 · prototype

```
void SMetaHumanCharacterEditorTextComboBox::SetOptions(const TArray<TSharedPtr<FString>> & InComboBoxOptions)
```

[Разбор связанной реализации](symbols-0494.md#sym-493476)

<a id="sym-493485"></a>

## SMetaHumanCharacterEditorTextComboBox::ClearSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 36 · prototype

```
void SMetaHumanCharacterEditorTextComboBox::ClearSelection() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493477)

<a id="sym-493486"></a>

## SMetaHumanCharacterEditorTextComboBox::OnGenerateWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 42 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorTextComboBox::OnGenerateWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493478)

Комментарий исходника

```
Generated the Combo Box widget for the given item.
```

<a id="sym-493487"></a>

## SMetaHumanCharacterEditorTextComboBox::OnComboBoxSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 45 · prototype

```
void SMetaHumanCharacterEditorTextComboBox::OnComboBoxSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0494.md#sym-493479)

Комментарий исходника

```
Called when the combo box selection has changed.
```

<a id="sym-493488"></a>

## SMetaHumanCharacterEditorTextComboBox::GetSelectedItemAsText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTextComboBox.h, строка 48 · prototype

```
FText SMetaHumanCharacterEditorTextComboBox::GetSelectedItemAsText() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493480)

Комментарий исходника

```
Gets the name of the currently selected item as text.
```

<a id="sym-493489"></a>

## SMetaHumanCharacterEditorTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 22 · function

```
SMetaHumanCharacterEditorTileView::DECLARE_DELEGATE_RetVal_OneParam(const FSlateBrush *,FOnGetSlateBrush,uint8)
```

Границы Ctags · строки 22–27

```
27 Пустое тело функции.
```

<a id="sym-493490"></a>

## SMetaHumanCharacterEditorTileView::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 30 · function

```
SMetaHumanCharacterEditorTileView::SLATE_ATTRIBUTE(bool,IsFocusable)
```

Границы Ctags · строки 30–95

```
49 Записывает в OnGetSlateBrush значение InArgs._OnGetSlateBrush
50 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
52 Вызывает check(OnGetSlateBrush.IsBound())
53 Вызывает check(OnSelectionChanged.IsBound())
55 Записывает в ExcludedItems значение InArgs._ExcludedItems
57 Объявляет — const TEnum InitiallySelectedItem = InArgs._InitiallySelectedItem.IsSet() ? InArgs._InitiallySelectedItem.Get() : static_cast<TEnum>(0);
59 Объявляет — TSharedPtr<TEnum> InitialItem = nullptr;
60 Вызывает TileViewItems.Empty()
63 Перебор — for (TEnum Option : TEnumRange<TEnum>())
65   Если (ExcludedItems.Contains(Option))
67     Переходит к следующей итерации — continue;
70   Объявляет — TSharedPtr<TEnum> Item = TileViewItems.Add_GetRef(MakeShared<TEnum>(Option));
71   Если (Option == InitiallySelectedItem)
73     Записывает в InitialItem значение Item
77 Операция — ChildSlot [ SAssignNew(TileView, STileView<TSharedPtr<TEnum>>) .ListItemsSource(&TileViewItems) .SelectionMode(ESelectionMode::Single) .ItemAlignment(EListItemAlignment::EvenlyDistributed) .ClearSelectionOnClick(false) .OnGenerateTile(this, &SMetaHumanCharacterEditorTileView::OnGenerateTile) .OnSelectionChanged(this, &SMetaHumanCharacterEditorTileView::OnTileSelectionChanged) .IsEnabled(InArgs._IsEnabled) .IsFocusable(InArgs._IsFocusable) ]
91 Если (InitialItem.IsValid())
93   Вызывает TileView->SetSelection(InitialItem)
```

<a id="sym-493491"></a>

## SMetaHumanCharacterEditorTileView::SetItemsSource

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 98 · function

```
void SMetaHumanCharacterEditorTileView::SetItemsSource(const TArray<TEnum> & InEnumItems,TEnum SelectedItem)
```

AST · строки 98–122

```
100 Объявляет — TSharedPtr<TEnum> InitialItem = nullptr;
101 Вызывает TileViewItems.Empty()
103 Перебор — for (TEnum Option : InEnumItems)
105   Если (ExcludedItems.Contains(Option))
107     Переходит к следующей итерации — continue;
110   Объявляет — TSharedPtr<TEnum> Item = TileViewItems.Add_GetRef(MakeShared<TEnum>(Option));
111   Если (Option == SelectedItem)
113     Записывает в InitialItem значение Item
117 Вызывает TileView->RequestListRefresh()
118 Если (InitialItem.IsValid())
120   Вызывает TileView->SetSelection(InitialItem)
```

<a id="sym-493492"></a>

## SMetaHumanCharacterEditorTileView::GetTileView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 124 · function

```
TSharedPtr<STileView<TSharedPtr<TEnum>>> SMetaHumanCharacterEditorTileView::GetTileView() const
```

AST · строки 124–127

```
126 Возвращает TileView
```

<a id="sym-493493"></a>

## SMetaHumanCharacterEditorTileView::GetTileViewItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 129 · function

```
const TArray<TSharedPtr<TEnum>> & SMetaHumanCharacterEditorTileView::GetTileViewItems() const
```

Границы Ctags · строки 129–132

```
131 Возвращает TileViewItems
```

<a id="sym-493494"></a>

## SMetaHumanCharacterEditorTileView::ClearSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 134 · function

```
void SMetaHumanCharacterEditorTileView::ClearSelection()
```

AST · строки 134–140

```
136 Если (TileView.IsValid())
138   Вызывает TileView->ClearSelection()
```

<a id="sym-493495"></a>

## SMetaHumanCharacterEditorTileView::OnGenerateTile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 144 · function

```
TSharedRef<ITableRow> SMetaHumanCharacterEditorTileView::OnGenerateTile(TSharedPtr<TEnum> InItem,const TSharedRef<class STableViewBase> & InOwnerTable) const
```

AST · строки 144–165

```
146 Вызывает check(InItem.IsValid())
148 Объявляет — const FSlateBrush* Brush = OnGetSlateBrush.Execute(static_cast<uint8>(*InItem));
149 Объявляет — FText LabelText = UEnum::GetDisplayValueAsText(*InItem);
150 Если (const UEnum* Enum = StaticEnum<TEnum>())
152   Записывает в LabelText значение Enum->GetDisplayNameTextByValue(static_cast<int64>(static_cast<FEnumType>(*InItem)))
155 Возвращает SNew(STableRow<TSharedPtr<TEnum>>, InOwnerTable) .Padding(4.0f) .Style(FMetaHumanCharacterEditorStyle::Get(), "MetaHumanCharacterEditorTools.TableViewRow") .Content() [ SNew(SImage) .Image(Brush) .ToolTipText(LabelText) ]
```

<a id="sym-493496"></a>

## SMetaHumanCharacterEditorTileView::OnTileSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorTileView.h, строка 168 · function

```
void SMetaHumanCharacterEditorTileView::OnTileSelectionChanged(TSharedPtr<TEnum> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 168–179

```
170 Если (InItem.IsValid() && InSelectInfo != ESelectInfo::Direct)
176   Объявляет — const uint8 Item = static_cast<FEnumType>(*InItem);
177   Вызывает OnSelectionChanged.ExecuteIfBound(Item)
```

<a id="sym-493497"></a>

## SMetaHumanCharacterEditorArrowButton::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 17 · function

```
void SMetaHumanCharacterEditorArrowButton::Construct(const FArguments & InArgs)
```

AST · строки 17–39

```
19 Записывает в bIsExpanded значение InArgs._IsExpanded
21 Операция — ChildSlot [ SAssignNew(Button, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ClickMethod(EButtonClickMethod::MouseDown) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(InArgs._ToolTipText) .OnClicked(this, &SMetaHumanCharacterEditorArrowButton::OnArrowButtonClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &SMetaHumanCharacterEditorArrowButton::GetArrowButtonImage) ] ]
```

<a id="sym-493498"></a>

## SMetaHumanCharacterEditorArrowButton::OnArrowButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 41 · function

```
FReply SMetaHumanCharacterEditorArrowButton::OnArrowButtonClicked()
```

AST · строки 41–46

```
43 Записывает в bIsExpanded значение !bIsExpanded
45 Возвращает FReply::Handled()
```

<a id="sym-493499"></a>

## SMetaHumanCharacterEditorArrowButton::GetArrowButtonImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 48 · function

```
const FSlateBrush * SMetaHumanCharacterEditorArrowButton::GetArrowButtonImage() const
```

AST · строки 48–77

```
50 Если (!Button.IsValid())
52   Возвращает nullptr
55 Если (bIsExpanded)
57   Если (Button->IsHovered())
59     Возвращает FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")
61   Иначе
63     Возвращает FAppStyle::GetBrush("TreeArrow_Expanded")
66 Иначе
68   Если (Button->IsHovered())
70     Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")
72   Иначе
74     Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed")
```

<a id="sym-493500"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 79 · function

```
SLATE_IMPLEMENT_WIDGET(SMetaHumanCharacterEditorToolPanel)
```

Границы Ctags · строки 79–82

```
81 Пустое тело функции.
```

<a id="sym-493501"></a>

## SMetaHumanCharacterEditorToolPanel::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 84 · function

```
void SMetaHumanCharacterEditorToolPanel::Construct(const FArguments & InArgs)
```

AST · строки 84–233

```
86 Записывает в LabelAttribute значение InArgs._Label
87 Записывает в bRoundedBorders значение InArgs._RoundedBorders
89 Записывает в HierarchyLevel значение InArgs._HierarchyLevel
90 Записывает в IconBrushAttribute значение InArgs._IconBrush
92 Объявляет — const FLinearColor TopLevelBorderLabelColor = FLinearColor(.03f, .03f, .03f, 1.f);
93 Объявляет — const FLinearColor MidLevelBorderLabelColor = FLinearColor(.02f, .02f, .02f, 1.f);
94 Объявляет — const FLinearColor LowLevelBorderLabelColor = FLinearColor(.015f, .015f, .015f, 1.f);
96 Объявляет — const FLinearColor TopLevelBorderBackgroundColor = FLinearColor(.02f, .02f, .02f, 1.f);
97 Объявляет — const FLinearColor MidLevelBorderBackgroundColor = FLinearColor(.015f, .015f, .015f, 1.f);
98 Объявляет — const FLinearColor LowLevelBorderBackgroundColor = FLinearColor(.005f, .005f, .005f, 1.f);
100 Объявляет — FLinearColor BorderLabelColor;
101 Объявляет — FLinearColor BorderBackgroundColor;
102 Выбор ветви — switch (HierarchyLevel)
104   Ветка EMetaHumanCharacterEditorPanelHierarchyLevel::Top
105     Записывает в BorderLabelColor значение TopLevelBorderLabelColor
106     Записывает в BorderBackgroundColor значение TopLevelBorderBackgroundColor
107     Выходит из ближайшего цикла или switch — break;
108   Ветка EMetaHumanCharacterEditorPanelHierarchyLevel::Middle
109     Записывает в BorderLabelColor значение MidLevelBorderLabelColor
110     Записывает в BorderBackgroundColor значение MidLevelBorderBackgroundColor
111     Выходит из ближайшего цикла или switch — break;
112   Ветка EMetaHumanCharacterEditorPanelHierarchyLevel::Low
113     Записывает в BorderLabelColor значение LowLevelBorderLabelColor
114     Записывает в BorderBackgroundColor значение LowLevelBorderBackgroundColor
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
117     Записывает в BorderLabelColor значение TopLevelBorderLabelColor
118     Записывает в BorderBackgroundColor значение TopLevelBorderBackgroundColor
119     Выходит из ближайшего цикла или switch — break;
122 Операция — ChildSlot .Padding(InArgs._Padding) [ SNew(SBorder) .BorderImage(this, &SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush) .BorderBackgroundColor(BorderBackgroundColor) .Visibility(InArgs._Visibility) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(-2.f) [ SNew(SBox) .HeightOverride(24.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(.5f) [ SNew(SBorder) .BorderImage(this, &SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush) .BorderBackgroundColor(BorderLabelColor) ] + SVerticalBox::Slot() .FillHeight(.5f) [ SNew(SBorder) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.WhiteBrush")) .BorderBackgroundColor(BorderLabelColor) .Visibility(this, &SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility) ] ] +SOverlay::Slot() [ SNew(SBox) .HeightOverride(24.f) [ SNew(SBorder) .BorderImage(this, &SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush) .BorderBackgroundColor(BorderLabelColor) .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SAssignNew(ArrowButton, SMetaHumanCharacterEditorArrowButton) .IsExpanded(InArgs._IsExpanded) ] + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(IconBrushAttribute) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .Visibility(IconBrushAttribute.IsSet() ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(LabelAttribute) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(2.f, 0.f) [ SNew(SBox) [ InArgs._HeaderContent.Widget ] ] ] ] ] ] ] + SVerticalBox::Slot() .Padding(0.f, 2.f, 0.f, 0.f) .AutoHeight() [ SAssignNew(ContentBox, SBox) .Visibility(this, &SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility) [ InArgs._Content.Widget ] ] ] ]
```

<a id="sym-493502"></a>

## SMetaHumanCharacterEditorToolPanel::IsExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 235 · function

```
bool SMetaHumanCharacterEditorToolPanel::IsExpanded() const
```

AST · строки 235–238

```
237 Возвращает ArrowButton.IsValid() && ArrowButton->IsExpanded()
```

<a id="sym-493503"></a>

## SMetaHumanCharacterEditorToolPanel::SetExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 240 · function

```
void SMetaHumanCharacterEditorToolPanel::SetExpanded(bool bExpand)
```

AST · строки 240–246

```
242 Если (ArrowButton.IsValid())
244   Вызывает ArrowButton->SetExpanded(bExpand)
```

<a id="sym-493504"></a>

## SMetaHumanCharacterEditorToolPanel::GetLabel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 248 · function

```
FText SMetaHumanCharacterEditorToolPanel::GetLabel() const
```

AST · строки 248–251

```
250 Возвращает LabelAttribute.IsSet() ? LabelAttribute.Get() : FText::GetEmpty()
```

<a id="sym-493505"></a>

## SMetaHumanCharacterEditorToolPanel::SetContent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 253 · function

```
void SMetaHumanCharacterEditorToolPanel::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 253–259

```
255 Если (ContentBox.IsValid())
257   Вызывает ContentBox->SetContent(InContent)
```

<a id="sym-493506"></a>

## SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 261 · function

```
const FSlateBrush * SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush() const
```

AST · строки 261–267

```
263 Возвращает bRoundedBorders ? FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.Rounded.WhiteBrush") : FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.WhiteBrush")
```

<a id="sym-493507"></a>

## SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.cpp, строка 269 · function

```
EVisibility SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility() const
```

AST · строки 269–272

```
271 Возвращает IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-493508"></a>

## SMetaHumanCharacterEditorArrowButton::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 24 · function

```
SMetaHumanCharacterEditorArrowButton::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorArrowButton)
```

AST · строки 24–26

```
25 Инициализирует — : _IsExpanded(true)
26 Пустое тело функции.
```

<a id="sym-493509"></a>

## SMetaHumanCharacterEditorArrowButton::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 29 · prototype

```
SMetaHumanCharacterEditorArrowButton::SLATE_ARGUMENT(bool,IsExpanded)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
True if this button is in expand state
```

<a id="sym-493510"></a>

## SMetaHumanCharacterEditorArrowButton::IsExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 37 · function

```
bool SMetaHumanCharacterEditorArrowButton::IsExpanded() const
```

AST · строки 37–37

```
37 Возвращает bIsExpanded
```

<a id="sym-493511"></a>

## SMetaHumanCharacterEditorArrowButton::SetExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 40 · function

```
void SMetaHumanCharacterEditorArrowButton::SetExpanded(bool bExpand)
```

Выполняет присваивание bIsExpanded из bExpand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsExpanded значение bExpand
```

<a id="sym-493512"></a>

## SMetaHumanCharacterEditorArrowButton::OnArrowButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 44 · prototype

```
FReply SMetaHumanCharacterEditorArrowButton::OnArrowButtonClicked()
```

[Разбор связанной реализации](symbols-0494.md#sym-493498)

Комментарий исходника

```
Called when this button is clicked.
```

<a id="sym-493513"></a>

## SMetaHumanCharacterEditorArrowButton::GetArrowButtonImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 47 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorArrowButton::GetArrowButtonImage() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493499)

Комментарий исходника

```
Gets the brush for this Button, according to the current state.
```

<a id="sym-493514"></a>

## SMetaHumanCharacterEditorToolPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 62 · function

```
SMetaHumanCharacterEditorToolPanel::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorToolPanel)
```

AST · строки 62–69

```
63 Инициализирует — : _Content() , _HeaderContent() , _HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Top) , _RoundedBorders(true) , _IsExpanded(true) , _Padding(FMargin(0.f))
69 Пустое тело функции.
```

<a id="sym-493515"></a>

## SMetaHumanCharacterEditorToolPanel::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 72 · function

```
SMetaHumanCharacterEditorToolPanel::SLATE_ATTRIBUTE(FText,Label)
```

Границы Ctags · строки 72–99

```
97 Записывает в _Padding значение FMargin(Uniform)
98 Возвращает *this
```

<a id="sym-493516"></a>

## SMetaHumanCharacterEditorToolPanel::Padding

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 101 · function

```
FArguments & SMetaHumanCharacterEditorToolPanel::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 101–105

```
103 Записывает в _Padding значение FMargin(Horizontal, Vertical)
104 Возвращает *this
```

<a id="sym-493517"></a>

## SMetaHumanCharacterEditorToolPanel::Padding

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 107 · function

```
FArguments & SMetaHumanCharacterEditorToolPanel::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 107–111

```
109 Записывает в _Padding значение FMargin(Left, Top, Right, Bottom)
110 Возвращает *this
```

<a id="sym-493518"></a>

## SMetaHumanCharacterEditorToolPanel::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 113 · prototype

```
SMetaHumanCharacterEditorToolPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-493519"></a>

## SMetaHumanCharacterEditorToolPanel::IsExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 119 · prototype

```
bool SMetaHumanCharacterEditorToolPanel::IsExpanded() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493502)

Комментарий исходника

```
Gets whether this panel is in expanded state
```

<a id="sym-493520"></a>

## SMetaHumanCharacterEditorToolPanel::SetExpanded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 122 · prototype

```
void SMetaHumanCharacterEditorToolPanel::SetExpanded(bool bExpand)
```

[Разбор связанной реализации](symbols-0494.md#sym-493503)

Комментарий исходника

```
Sets the expansion state of this panel
```

<a id="sym-493521"></a>

## SMetaHumanCharacterEditorToolPanel::GetLabel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 125 · prototype

```
FText SMetaHumanCharacterEditorToolPanel::GetLabel() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493504)

Комментарий исходника

```
Gets the label text of this panel
```

<a id="sym-493522"></a>

## SMetaHumanCharacterEditorToolPanel::SetContent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 128 · prototype

```
void SMetaHumanCharacterEditorToolPanel::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493505)

Комментарий исходника

```
Sets the content of this panel
```

<a id="sym-493523"></a>

## SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 132 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorToolPanel::GetPanelBorderBrush() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493506)

Комментарий исходника

```
Gets the panel border brush, according to the RoundedBorders attribute.
```

<a id="sym-493524"></a>

## SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SMetaHumanCharacterEditorToolPanel.h, строка 135 · prototype

```
EVisibility SMetaHumanCharacterEditorToolPanel::GetContentSlotVisibility() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493507)

Комментарий исходника

```
Gets the visibility of the content slot, according to the arrow button state.
```

<a id="sym-493525"></a>

## SUVColorSwatch::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 20 · function

```
void SUVColorSwatch::Construct(const FArguments & InArgs)
```

AST · строки 20–41

```
22 Вызывает check(InArgs._ColorPickerTexture)
24 Записывает в UV значение InArgs._UV
25 Записывает в OnUVChangedDelegate значение InArgs._OnUVChanged
27 Записывает в CrosshairBrush значение FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("Skin.SkinTone.Crosshair"))
29 Записывает в ColorPickerTexture значение InArgs._ColorPickerTexture
31 Объявляет — const FVector2f TextureSize(ColorPickerTexture->GetSizeX(), ColorPickerTexture->GetSizeY());
33 Вызывает ColorPickerBrush.SetResourceObject(ColorPickerTexture.Get())
34 Вызывает ColorPickerBrush.SetImageSize(TextureSize / 2.0f)
36 Операция — ChildSlot [ SNew(SImage) .Image(&ColorPickerBrush) ]
```

<a id="sym-493526"></a>

## SUVColorSwatch::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 43 · function

```
FReply SUVColorSwatch::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 43–62

```
45 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
47   Записывает в bIsDragging значение true
49   Объявляет — const FVector2f MousePos = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
50   Объявляет — const FVector2f NewUV = MousePos / InGeometry.GetLocalSize();
52   Вызывает OnUVChangedDelegate.ExecuteIfBound(NewUV, bIsDragging)
54   Возвращает FReply::Handled() .PreventThrottling() .CaptureMouse(SharedThis(this)) .UseHighPrecisionMouseMovement(SharedThis(this)) .SetUserFocus(SharedThis(this), EFocusCause::Mouse)
61 Возвращает FReply::Unhandled()
```

<a id="sym-493527"></a>

## SUVColorSwatch::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 64 · function

```
FReply SUVColorSwatch::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 64–86

```
66 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture())
68   Записывает в bIsDragging значение false
70   Объявляет — const FVector2f MousePos = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
71   Объявляет — FVector2f NewUV = MousePos / InGeometry.GetLocalSize();
74   Записывает в NewUV.X значение FMath::Clamp(NewUV.X, 0.0f, 1.0f)
75   Записывает в NewUV.Y значение FMath::Clamp(NewUV.Y, 0.0f, 1.0f)
77   Вызывает OnUVChangedDelegate.ExecuteIfBound(NewUV, bIsDragging)
80   Возвращает FReply::Handled() .ReleaseMouseCapture() .SetMousePos(InGeometry.LocalToAbsolute(NewUV * InGeometry.GetLocalSize()).IntPoint())
85 Возвращает FReply::Unhandled()
```

<a id="sym-493528"></a>

## SUVColorSwatch::OnMouseLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 88 · function

```
void SUVColorSwatch::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 88–96

```
90 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
95 Записывает в bIsDragging значение false
```

<a id="sym-493529"></a>

## SUVColorSwatch::OnMouseMove

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 98 · function

```
FReply SUVColorSwatch::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 98–115

```
100 Если (!HasMouseCapture())
102   Возвращает FReply::Unhandled()
105 Если (!bIsDragging)
107   Записывает в bIsDragging значение true
110 Объявляет — const FVector2f MousePos = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
111 Объявляет — const FVector2f NewUV = MousePos / InGeometry.GetLocalSize();
112 Вызывает OnUVChangedDelegate.ExecuteIfBound(NewUV, bIsDragging)
114 Возвращает FReply::Handled().PreventThrottling()
```

<a id="sym-493530"></a>

## SUVColorSwatch::OnCursorQuery

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 117 · function

```
FCursorReply SUVColorSwatch::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 117–122

```
119 Возвращает bIsDragging ? FCursorReply::Cursor(EMouseCursor::None) : FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-493531"></a>

## SUVColorSwatch::OnPaint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 124 · function

```
int32 SUVColorSwatch::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 124–151

```
132 Объявляет — int32 LayerId = SCompoundWidget::OnPaint(InArgs, InAllottedGeometry, InWidgetClippingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled);
140 Операция — LayerId++
142 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
143 Объявляет — const FVector2f UVPixelPos = FMath::Lerp(FVector2f::ZeroVector, LocalSize, UV.Get());
144 Объявляет — const FVector2f CrosshairBrushSize = CrosshairBrush->GetImageSize();
145 Объявляет — const FVector2f CrosshairPos = UVPixelPos - (CrosshairBrushSize / 2.0f);
146 Объявляет — const FGeometry CrosshairGeometry = InAllottedGeometry.MakeChild(CrosshairBrushSize, FSlateLayoutTransform{ CrosshairPos });
148 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, CrosshairGeometry.ToPaintGeometry(), CrosshairBrush)
150 Возвращает LayerId
```

<a id="sym-493532"></a>

## SUVColorPicker::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 153 · function

```
void SUVColorPicker::Construct(const FArguments & InArgs)
```

AST · строки 153–178

```
155 Записывает в UV значение InArgs._UV
156 Записывает в ColorPickerTexture значение TStrongObjectPtr<UTexture2D>{ InArgs._ColorPickerTexture }
157 Записывает в ColorPickerLabel значение InArgs._ColorPickerLabel
158 Записывает в ULabelOverride значение InArgs._ULabelOverride
159 Записывает в VLabelOverride значение InArgs._VLabelOverride
160 Записывает в OnUVChangedDelegate значение InArgs._OnUVChanged
162 Вызывает check(ColorPickerTexture)
164 Объявляет — const bool bImageRead = FImageUtils::GetTexture2DSourceImage(ColorPickerTexture.Get(), TextureImageData);
165 Вызывает check(bImageRead)
167 Операция — ChildSlot [ SNew(SColorBlock) .Color(this, &SUVColorPicker::SampleTexture) .UseSRGB(InArgs._bUseSRGBInColorBlock) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .ShowBackgroundForAlpha(true) .CornerRadius(FVector4(2.f, 2.f, 2.f, 2.f)) .OnMouseButtonDown(this, &SUVColorPicker::OnUVColorBlockClicked) ]
```

<a id="sym-493533"></a>

## SUVColorPicker::OnUVColorBlockClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 180 · function

```
FReply SUVColorPicker::OnUVColorBlockClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 180–359

```
182 Если (Window.IsValid())
184   Вызывает Window->RequestDestroyWindow()
188 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
189 Объявляет — const FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
191 Объявляет — const FVector2D DefaultWindowSize{ 450.0, 250.0 };
192 Объявляет — const bool bAutoAdjustForDPIScale = true;
193 Объявляет — const FVector2D ProposedPlacement = FVector2D::ZeroVector;
194 Объявляет — const FVector2D AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, DefaultWindowSize, bAutoAdjustForDPIScale, ProposedPlacement, Orient_Horizontal);
200 Операция — SAssignNew(Window, SWindow) .AutoCenter(EAutoCenter::None) .ScreenPosition(AdjustedSummonLocation) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(DefaultWindowSize) .Title(ColorPickerLabel) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin{ 16.0, 16.0 }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SUVColorSwatch) .UV(UV) .ColorPickerTexture(ColorPickerTexture.Get()) .OnUVChanged(OnUVChangedDelegate) ] // U Slider and Label +SVerticalBox::Slot() .Padding(1.0f, 5.0f) [ SNew(SHorizontalBox) // U Label Section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(0.2f) .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this] { if (ULabelOverride.IsSet() && !ULabelOverride.Get().IsEmptyOrWhitespace()) { return ULabelOverride.Get(); } else { return LOCTEXT("DefaultULabel", "U"); } }) ] // U Slider Section + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.8f) .Padding(4.0f, 2.0f, 80.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .PreventThrottling(true) .MaxFractionalDigits(2) .LinearDeltaSensitivity(1.0) .Value_Lambda([this] { return UV.Get().X; }) .OnValueChanged_Lambda([this](float NewUValue) { const bool bIsInteractive = true; OnUVChangedDelegate.ExecuteIfBound(FVector2f{ NewUValue, UV.Get().Y }, bIsInteractive); }) .OnValueCommitted_Lambda([this](float NewUValue, ETextCommit::Type InType) { const bool bIsInteractive = false; OnUVChangedDelegate.ExecuteIfBound(FVector2f{ NewUValue, UV.Get().Y }, bIsInteractive); }) ] ] // V Label and Slider +SVerticalBox::Slot() .Padding(1.0f, 5.0f) [ SNew(SHorizontalBox) // V Label Section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(0.2f) .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this] { if (VLabelOverride.IsSet() && !VLabelOverride.Get().IsEmptyOrWhitespace()) { return VLabelOverride.Get(); } else { return LOCTEXT("DefaultVLabel", "V"); } }) ] // V Slider Section + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.8f) .Padding(4.0f, 2.0f, 80.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .PreventThrottling(true) .MaxFractionalDigits(2) .LinearDeltaSensitivity(1.0) .Value_Lambda([this] { return UV.Get().Y; }) .OnValueChanged_Lambda([this](float NewVValue) { const bool bIsInteractive = true; OnUVChangedDelegate.ExecuteIfBound(FVector2f{ UV.Get().X, NewVValue }, bIsInteractive); }) .OnValueCommitted_Lambda([this](float NewVValue, ETextCommit::Type InType) { const bool bIsInteractive = false; OnUVChangedDelegate.ExecuteIfBound(FVector2f{ UV.Get().X, NewVValue }, bIsInteractive); }) ] ] ] ]
354 Объявляет — FWidgetPath WidgetPath;
355 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(SharedThis(this), WidgetPath)
356 Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), WidgetPath.GetWindow())
358 Возвращает FReply::Handled()
```

<a id="sym-493534"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 239 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0102
```

Лямбда AST · строки 239–248

```
238 Захват лямбды — [this]
240 Если (ULabelOverride.IsSet() && !ULabelOverride.Get().IsEmptyOrWhitespace())
242   Возвращает ULabelOverride.Get()
244 Иначе
246   Возвращает LOCTEXT("DefaultULabel", "U")
```

<a id="sym-493535"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 271 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0202
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [this]
272 Возвращает UV.Get().X
```

<a id="sym-493536"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 275 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0302(float NewUValue)
```

Лямбда AST · строки 275–278

```
274 Захват лямбды — [this]
276 Объявляет — const bool bIsInteractive = true;
277 Вызывает OnUVChangedDelegate.ExecuteIfBound(FVector2f{ NewUValue, UV.Get().Y }, bIsInteractive)
```

<a id="sym-493537"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 280 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0402(float NewUValue, ETextCommit::Type InType)
```

Лямбда AST · строки 280–283

```
279 Захват лямбды — [this]
281 Объявляет — const bool bIsInteractive = false;
282 Вызывает OnUVChangedDelegate.ExecuteIfBound(FVector2f{ NewUValue, UV.Get().Y }, bIsInteractive)
```

<a id="sym-493538"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 303 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0502
```

Лямбда AST · строки 303–312

```
302 Захват лямбды — [this]
304 Если (VLabelOverride.IsSet() && !VLabelOverride.Get().IsEmptyOrWhitespace())
306   Возвращает VLabelOverride.Get()
308 Иначе
310   Возвращает LOCTEXT("DefaultVLabel", "V")
```

<a id="sym-493539"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 335 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0602
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this]
336 Возвращает UV.Get().Y
```

<a id="sym-493540"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 339 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0702(float NewVValue)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [this]
340 Объявляет — const bool bIsInteractive = true;
341 Вызывает OnUVChangedDelegate.ExecuteIfBound(FVector2f{ UV.Get().X, NewVValue }, bIsInteractive)
```

<a id="sym-493541"></a>

## SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 344 · function

```
SUVColorPicker::OnUVColorBlockClicked::__anon6b14c66d0802(float NewVValue, ETextCommit::Type InType)
```

Лямбда AST · строки 344–347

```
343 Захват лямбды — [this]
345 Объявляет — const bool bIsInteractive = false;
346 Вызывает OnUVChangedDelegate.ExecuteIfBound(FVector2f{ UV.Get().X, NewVValue }, bIsInteractive)
```

<a id="sym-493542"></a>

## SUVColorPicker::SampleTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 361 · function

```
FLinearColor SUVColorPicker::SampleTexture() const
```

AST · строки 361–371

```
363 Объявляет — const FVector2f UVValue = FVector2f(FMath::Clamp(UV.Get().X, 0.f, 1.f), FMath::Clamp(UV.Get().Y, 0.f, 1.f));
365 Объявляет — const FInt64Vector2 PixelCoords = { FMath::RoundToInt((TextureImageData.GetWidth() - 1) * UVValue.X), FMath::RoundToInt((TextureImageData.GetHeight() - 1) * UVValue.Y) };
370 Возвращает TextureImageData.AsBGRA8()[PixelCoords.X + PixelCoords.Y * TextureImageData.GetWidth()]
```

<a id="sym-493543"></a>

## SUVColorPicker::~SUVColorPicker

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.cpp, строка 373 · function

```
SUVColorPicker::~SUVColorPicker()
```

AST · строки 373–379

```
375 Если (Window.IsValid())
377   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-493544"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 9 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnUVChanged,const FVector2f & InUV,bool bInIsDragging)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUVChanged,const FVector2f & InUV,bool bInIsDragging). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493545"></a>

## SUVColorSwatch::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 18 · function

```
SUVColorSwatch::SLATE_BEGIN_ARGS(SUVColorSwatch)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-493546"></a>

## SUVColorSwatch::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 21 · prototype

```
SUVColorSwatch::SLATE_ATTRIBUTE(FVector2f,UV)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The UV attribute used get the current UV value to display
```

<a id="sym-493547"></a>

## SUVColorSwatch::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 29 · prototype

```
SUVColorSwatch::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-493548"></a>

## SUVColorSwatch::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 34 · prototype

```
FReply SUVColorSwatch::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493526)

Комментарий исходника

```
~Begin SCompoundWidget overrides
```

<a id="sym-493549"></a>

## SUVColorSwatch::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 35 · prototype

```
FReply SUVColorSwatch::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493527)

<a id="sym-493550"></a>

## SUVColorSwatch::OnMouseLeave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 36 · prototype

```
void SUVColorSwatch::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493528)

<a id="sym-493551"></a>

## SUVColorSwatch::OnMouseMove

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 37 · prototype

```
FReply SUVColorSwatch::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493529)

<a id="sym-493552"></a>

## SUVColorSwatch::OnCursorQuery

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 38 · prototype

```
FCursorReply SUVColorSwatch::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493530)

<a id="sym-493553"></a>

## SUVColorSwatch::OnPaint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 39 · prototype

```
int32 SUVColorSwatch::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0494.md#sym-493531)

<a id="sym-493554"></a>

## SUVColorPicker::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 79 · function

```
SUVColorPicker::SLATE_BEGIN_ARGS(SUVColorPicker)
```

AST · строки 79–81

```
80 Инициализирует — : _bUseSRGBInColorBlock(true)
81 Пустое тело функции.
```

<a id="sym-493555"></a>

## SUVColorPicker::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 84 · prototype

```
SUVColorPicker::SLATE_ATTRIBUTE(FVector2f,UV)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The UV value currently displayed by the widget
```

<a id="sym-493556"></a>

## SUVColorPicker::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 108 · prototype

```
void SUVColorPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0494.md#sym-493532)

<a id="sym-493557"></a>

## SUVColorPicker::OnUVColorBlockClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 113 · prototype

```
FReply SUVColorPicker::OnUVColorBlockClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0494.md#sym-493533)

Комментарий исходника

```
Called the color block is clicked
```

<a id="sym-493558"></a>

## SUVColorPicker::SampleTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/SUVColorPicker.h, строка 116 · prototype

```
FLinearColor SUVColorPicker::SampleTexture() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493542)

Комментарий исходника

```
Samples the texture image data using the current UV values
```

<a id="sym-493559"></a>

## UE::MetaHuman::Private::GetWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 22 · function

```
const UMetaHumanWardrobeItem * UE::MetaHuman::Private::GetWardrobeItem(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

AST · строки 22–30

```
24 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Target);
25 Если (!WardrobeItem)
27   Вызывает Report->AddError({FText::Format(LOCTEXT("InvalidWardrobeItem", "The object {0} is not a valid Wardrobe Item"), FText::FromName(Target->GetFName()))})
29 Возвращает WardrobeItem
```

<a id="sym-493560"></a>

## UE::MetaHuman::Private::CheckPrincipalItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 32 · function

```
void UE::MetaHuman::Private::CheckPrincipalItem(TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,TNotNull<const UObject * > MainAsset,TNotNull<UMetaHumanAssetReport * > Report)
```

AST · строки 32–42

```
34 Объявляет — FFormatNamedArguments Args;
35 Вызывает Args.Add(TEXT("WardrobeItemName"), FText::FromString(WardrobeItem->GetName()))
36 Вызывает Args.Add(TEXT("MainAssetName"), FText::FromString(MainAsset->GetName()))
38 Если (WardrobeItem->PrincipalAsset.Get() != MainAsset)
40   Вызывает Report->AddError({FText::Format(LOCTEXT("WardrobeItemDoesNotReferencePrincipalAsset", "The WardrobeItem {WardrobeItemName} does not reference {MainAssetName} as its Principal Asset."), Args)})
```

<a id="sym-493561"></a>

## UE::MetaHuman::Private::WardrobeItemHasClothingMask

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 44 · function

```
bool UE::MetaHuman::Private::WardrobeItemHasClothingMask(TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem)
```

AST · строки 44–65

```
46 Если (const UMetaHumanItemEditorPipeline* EditorPipeline = WardrobeItem->GetEditorPipeline())
49   Если (const FStructProperty* BodyHiddenFaceMapTextureProp = CastField<FStructProperty>(EditorPipeline->GetClass()->FindPropertyByName(TEXT("BodyHiddenFaceMapTexture"))))
51     Если (FProperty* TextureProp = BodyHiddenFaceMapTextureProp->Struct->FindPropertyByName(TEXT("Texture")))
53       Объявляет — const void* StructValuePtr = BodyHiddenFaceMapTextureProp->ContainerPtrToValuePtr<void>(EditorPipeline);
54       Объявляет — UTexture2D* Texture = nullptr;
55       Вызывает TextureProp->GetValue_InContainer(StructValuePtr, &Texture)
56       Если (Texture)
58         Возвращает true
64 Возвращает false
```

<a id="sym-493562"></a>

## UE::MetaHuman::Private::CheckClothingMask

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 67 · function

```
void UE::MetaHuman::Private::CheckClothingMask(TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,TNotNull<UMetaHumanAssetReport * > Report)
```

AST · строки 67–75

```
69 Если (!WardrobeItemHasClothingMask(WardrobeItem))
72   Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingFaceCullingMap", "The WardrobeItem {0} does not have a Body Hidden Face Map set."), FText::FromName(WardrobeItem->GetFName())), WardrobeItem})
```

<a id="sym-493563"></a>

## UMetaHumanCharacterTypesVerification::VerifyGroomWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 79 · function

```
void UMetaHumanCharacterTypesVerification::VerifyGroomWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > GroomBindingAsset,UMetaHumanAssetReport * Report)
```

AST · строки 79–99

```
81 Объявляет — using namespace UE::MetaHuman::Private;
83 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = GetWardrobeItem(Target, Report);
84 Если (!WardrobeItem)
86   Завершает вызов без значения
89 Вызывает check(Cast<UGroomBindingAsset>(GroomBindingAsset))
91 Вызывает CheckPrincipalItem(WardrobeItem, GroomBindingAsset, Report)
93 Объявляет — const TObjectPtr<const UMetaHumanItemPipeline> Pipeline = WardrobeItem->GetPipeline();
95 Если (!IsValid(Pipeline) || !Pipeline->GetClass()->IsChildOf(UMetaHumanGroomPipeline::StaticClass()))
97   Вызывает Report->AddError({FText::Format(LOCTEXT("IncorrectGroomPipeline", "The WardrobeItem {0} should use a pipeline derived from UMetaHumanGroomPipeline or the default pipeline."), FText::FromName(WardrobeItem->GetFName()))})
```

<a id="sym-493564"></a>

## UMetaHumanCharacterTypesVerification::VerifySkelMeshClothingWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 100 · function

```
void UMetaHumanCharacterTypesVerification::VerifySkelMeshClothingWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > SkeletalMesh,UMetaHumanAssetReport * Report)
```

AST · строки 100–120

```
102 Объявляет — using namespace UE::MetaHuman::Private;
104 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = GetWardrobeItem(Target, Report);
105 Если (!WardrobeItem)
107   Завершает вызов без значения
110 Вызывает check(Cast<USkeletalMesh>(SkeletalMesh))
112 Вызывает CheckPrincipalItem(WardrobeItem, SkeletalMesh, Report)
114 Объявляет — const TObjectPtr<const UMetaHumanItemPipeline> Pipeline = WardrobeItem->GetPipeline();
116 Если (!IsValid(Pipeline) || !Pipeline->GetClass()->IsChildOf(UMetaHumanSkeletalMeshPipeline::StaticClass()))
118   Вызывает Report->AddError({FText::Format(LOCTEXT("IncorrectSkelMeshPipeline", "The WardrobeItem {0} should use a pipeline derived from UMetaHumanSkeletalMeshPipeline or the default pipeline."), FText::FromName(WardrobeItem->GetFName()))})
```

<a id="sym-493565"></a>

## UMetaHumanCharacterTypesVerification::VerifyOutfitWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 121 · function

```
void UMetaHumanCharacterTypesVerification::VerifyOutfitWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > OutfitAsset,UMetaHumanAssetReport * Report)
```

AST · строки 121–141

```
123 Объявляет — using namespace UE::MetaHuman::Private;
125 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = GetWardrobeItem(Target, Report);
126 Если (!WardrobeItem)
128   Завершает вызов без значения
131 Вызывает check(Cast<UChaosOutfitAsset>(OutfitAsset))
133 Вызывает CheckPrincipalItem(WardrobeItem, OutfitAsset, Report)
134 Вызывает CheckClothingMask(WardrobeItem, Report)
136 Объявляет — const TObjectPtr<const UMetaHumanItemPipeline> Pipeline = WardrobeItem->GetPipeline();
137 Если (!IsValid(Pipeline) || !Pipeline->GetClass()->IsChildOf(UMetaHumanOutfitPipeline::StaticClass()))
139   Вызывает Report->AddError({FText::Format(LOCTEXT("IncorrectOutfitPipeline", "The WardrobeItem {0} should use a pipeline derived from UMetaHumanOutfitPipeline or the default pipeline."), FText::FromName(WardrobeItem->GetFName()))})
```

<a id="sym-493566"></a>

## UMetaHumanCharacterTypesVerification::VerifyOutfitAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 143 · function

```
void UMetaHumanCharacterTypesVerification::VerifyOutfitAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

AST · строки 143–185

```
145 Объявляет — FFormatNamedArguments Args;
146 Вызывает Args.Add(TEXT("TargetName"), FText::FromName(Target->GetFName()))
148 Объявляет — const UChaosOutfitAsset* OutfitAsset = Cast<UChaosOutfitAsset>(Target);
149 Если (!OutfitAsset)
151   Завершает вызов без значения
155 Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = OutfitAsset->GetDataflowInstance().GetVariables().GetArrayRef(TEXT("SizedOutfitSource"));
157 Если (Result.HasValue())
159   Цикл — for (int32 SourceIndex = 0; SourceIndex < Result.GetValue().Num(); SourceIndex++)
161     Вызывает Args.Add(TEXT("SourceIndex"), SourceIndex)
162     Объявляет — const TValueOrError<FStructView, EPropertyBagResult> ItemResult = Result.GetValue().GetValueStruct(SourceIndex);
163     Если (ItemResult.HasValue())
165       Объявляет — FChaosSizedOutfitSource& OutfitSource = ItemResult.GetValue().Get<FChaosSizedOutfitSource>();
166       Если (OutfitSource.SourceBodyParts.IsEmpty())
168         Вызывает Report->AddError({FText::Format(LOCTEXT("OutfitAssetMissingBodyParts", "The Asset {TargetName} is missing body parts for Sized Outfit Source {SourceIndex}."), Args)})
170       Иначе
173         Если (!OutfitSource.SourceBodyParts[0].GetName().EndsWith("CombinedSkelMesh"))
175           Вызывает Report->AddWarning({FText::Format(LOCTEXT("OutfitAssetBodyPartsNotComplete", "Sized Outfit Source {SourceIndex} for {TargetName} may not be using a combined skel mesh (Body and Head)."), Args)})
```

<a id="sym-493567"></a>

## UMetaHumanCharacterTypesVerification::VerifyMetaHumanCharacterAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 187 · function

```
void UMetaHumanCharacterTypesVerification::VerifyMetaHumanCharacterAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-493568"></a>

## UMetaHumanCharacterTypesVerification::GetDetailsForClothingAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.cpp, строка 191 · function

```
FClothingAssetDetails UMetaHumanCharacterTypesVerification::GetDetailsForClothingAsset(TNotNull<const UObject * > Target)
```

AST · строки 191–214

```
193 Объявляет — using namespace UE::MetaHuman::Private;
195 Объявляет — FClothingAssetDetails Details;
196 Если (const UChaosOutfitAsset* OutfitAsset = Cast<UChaosOutfitAsset>(Target))
198   Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = OutfitAsset->GetDataflowInstance().GetVariables().GetArrayRef(TEXT("SizedOutfitSource"));
200   Если (Result.HasValue() && Result.GetValue().Num())
202     Записывает в Details.bResizesWithBlendableBodies значение true
206 Объявляет — UPackage* Package = Target->GetPackage();
207 Вызывает check(Package)
208 Объявляет — FName WardrobeItemPackage = UMetaHumanAssetManager::GetWardrobeItemPackage(Package->GetFName());
209 Если (const UMetaHumanWardrobeItem* WardrobeItem = LoadObject<UMetaHumanWardrobeItem>(nullptr, *WardrobeItemPackage.ToString()))
211   Записывает в Details.bHasClothingMask значение WardrobeItemHasClothingMask(WardrobeItem)
213 Возвращает Details
```

<a id="sym-493569"></a>

## UMetaHumanCharacterTypesVerification::VerifyGroomWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 18 · prototype

```
void UMetaHumanCharacterTypesVerification::VerifyGroomWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > GroomBindingAsset,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0494.md#sym-493563)

<a id="sym-493570"></a>

## UMetaHumanCharacterTypesVerification::VerifySkelMeshClothingWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 19 · prototype

```
void UMetaHumanCharacterTypesVerification::VerifySkelMeshClothingWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > SkeletalMesh,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0494.md#sym-493564)

<a id="sym-493571"></a>

## UMetaHumanCharacterTypesVerification::VerifyOutfitWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 20 · prototype

```
void UMetaHumanCharacterTypesVerification::VerifyOutfitWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > OutfitAsset,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0494.md#sym-493565)

<a id="sym-493572"></a>

## UMetaHumanCharacterTypesVerification::VerifyOutfitAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 21 · prototype

```
void UMetaHumanCharacterTypesVerification::VerifyOutfitAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0494.md#sym-493566)

<a id="sym-493573"></a>

## UMetaHumanCharacterTypesVerification::VerifyMetaHumanCharacterAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 22 · prototype

```
void UMetaHumanCharacterTypesVerification::VerifyMetaHumanCharacterAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0494.md#sym-493567)

<a id="sym-493574"></a>

## UMetaHumanCharacterTypesVerification::GetDetailsForClothingAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterTypesVerification.h, строка 23 · prototype

```
FClothingAssetDetails UMetaHumanCharacterTypesVerification::GetDetailsForClothingAsset(TNotNull<const UObject * > Target)
```

[Разбор связанной реализации](symbols-0494.md#sym-493568)

<a id="sym-493575"></a>

## UMetaHumanCharacterValidationContext::ValidateWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 28 · function

```
bool UMetaHumanCharacterValidationContext::ValidateWardrobeItem(const class UMetaHumanWardrobeItem * InWardrobeItem)
```

AST · строки 28–131

```
30 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMetaHumanCharacterValidationContext::ValidateWardrobeItem)
32 Объявляет — FMetaHumanVerificationOptions VerificationOptions;
33 Записывает в VerificationOptions.bVerbose значение false
34 Записывает в VerificationOptions.bTreatWarningsAsErrors значение false
38 Записывает в VerificationOptions.bVerifyPackagingRules значение false
40 Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> AssetReport{ NewObject<UMetaHumanAssetReport>() };
41 Вызывает AssetReport->SetSilent(bSilent)
43 Объявляет — UObject* PrincipalAsset = InWardrobeItem->PrincipalAsset.LoadSynchronous();
45 Если (IsValid(PrincipalAsset))
47   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMetaHumanCharacterValidationContext::ValidateWardrobeItem_ExtensionVerification)
53   Объявляет — UMetaHumanCharacterTypesVerification* ExtensionVerification = NewObject<UMetaHumanCharacterTypesVerification>();
54   Если (PrincipalAsset->IsA<USkeletalMesh>())
56     Вызывает ExtensionVerification->VerifySkelMeshClothingWardrobeItem(InWardrobeItem, PrincipalAsset, AssetReport.Get())
58   Иначе
58     Если (PrincipalAsset->IsA<UGroomBindingAsset>())
60       Вызывает ExtensionVerification->VerifyGroomWardrobeItem(InWardrobeItem, PrincipalAsset, AssetReport.Get())
62     Иначе
62       Если (PrincipalAsset->IsA<UChaosOutfitAsset>())
64         Вызывает ExtensionVerification->VerifyOutfitWardrobeItem(InWardrobeItem, PrincipalAsset, AssetReport.Get())
70 Объявляет — UMetaHumanVerificationRuleCollection* VerificationCollection = NewObject<UMetaHumanVerificationRuleCollection>();
71 Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyObjectValid>())
73 Если (IsValid(PrincipalAsset))
75   Если (PrincipalAsset->IsA<UGroomBindingAsset>())
78     Объявляет — UVerifyMetaHumanGroom* GroomRule = NewObject<UVerifyMetaHumanGroom>();
79     Записывает в GroomRule->bDetailedGroomingMeshVerification значение false
80     Записывает в GroomRule->bVerifyGroomToMeshAlignment значение false
81     Записывает в GroomRule->bVerifyCardsStrandsAlignment значение false
82     Записывает в GroomRule->bVerifyMeshesStrandsAlignment значение false
83     Вызывает VerificationCollection->AddVerificationRule(GroomRule)
85   Иначе
85     Если (PrincipalAsset->IsA<UChaosOutfitAsset>())
87       Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanOutfitClothing>())
89     Иначе
89       Если (PrincipalAsset->IsA<USkeletalMesh>())
91         Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanSkeletalClothing>())
96 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMetaHumanCharacterValidationContext::ValidateWardrobeItem_ApplyAllRules)
97 Вызывает VerificationCollection->ApplyAllRules(PrincipalAsset, AssetReport.Get(), VerificationOptions)
100 Объявляет — const EMetaHumanOperationResult ReportResult = AssetReport->GetReportResult();
102 Если (ReportResult == EMetaHumanOperationResult::Failure)
104   Если (ObjectBeingValidated != InWardrobeItem)
106     Объявляет — TSharedRef<FTokenizedMessage> BeginMessage = AddMessage(EMessageSeverity::Info);
107     Вызывает BeginMessage->SetIdentifier(InWardrobeItem->GetFName())
108     Вызывает BeginMessage->AddText(LOCTEXT("BeginWardrobeItemValidation", "Validation report for Wardrobe Item"))
109     Вызывает BeginMessage->AddToken(FUObjectToken::Create(InWardrobeItem))
114   Объявляет — const TArray<TSharedRef<FTokenizedMessage>> NewTokenizedMessages = AssetReport->GenerateTokenizedMessageReport();
115   Перебор — for (const TSharedRef<FTokenizedMessage>& TokenizedMessage : NewTokenizedMessages)
118     Объявляет — TSharedRef<FTokenizedMessage> NewMessage = AddMessage(TokenizedMessage->GetSeverity());
119     Вызывает NewMessage->SetIdentifier(InWardrobeItem->GetFName())
120     Вызывает NewMessage->AddToken(FUObjectToken::Create(InWardrobeItem))
122     Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageTokens = TokenizedMessage->GetMessageTokens();
123     Перебор — for (const TSharedRef<IMessageToken>& Token : MessageTokens)
125       Вызывает NewMessage->AddToken(Token)
130 Возвращает ReportResult == EMetaHumanOperationResult::Success
```

<a id="sym-493576"></a>

## UMetaHumanCharacterValidationContext::BeginReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 134 · function

```
UMetaHumanCharacterValidationContext * UMetaHumanCharacterValidationContext::BeginReport(const FBeginReportParams & InReportParams)
```

AST · строки 134–151

```
136 Объявляет — UMetaHumanCharacterValidationContext* ValidationContext2 = NewObject<UMetaHumanCharacterValidationContext>();
137 Записывает в ValidationContext2->bSilent значение InReportParams.bSilent
139 Если (IsValid(InReportParams.ObjectToValidate))
141   Объявляет — TSharedRef<FTokenizedMessage> BeginMessage = ValidationContext2->AddMessage(EMessageSeverity::Info);
142   Записывает в ValidationContext2->ObjectBeingValidated значение InReportParams.ObjectToValidate
145   Вызывает BeginMessage->SetIdentifier(InReportParams.ObjectToValidate->GetFName())
146   Вызывает BeginMessage->AddText(LOCTEXT("BeginValidationPrefix", "Validation report for"))
147   Вызывает BeginMessage->AddToken(FUObjectToken::Create(InReportParams.ObjectToValidate))
150 Возвращает ValidationContext2
```

<a id="sym-493577"></a>

## UMetaHumanCharacterValidationContext::AddMessage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 153 · function

```
TSharedRef<FTokenizedMessage> UMetaHumanCharacterValidationContext::AddMessage(EMessageSeverity::Type InSeverity)
```

AST · строки 153–156

```
155 Возвращает TokenizedMessages.Add_GetRef(FTokenizedMessage::Create(InSeverity))
```

<a id="sym-493578"></a>

## UMetaHumanCharacterValidationContext::GetMessages

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 158 · function

```
const TArray<TSharedRef<FTokenizedMessage>> & UMetaHumanCharacterValidationContext::GetMessages() const
```

Границы Ctags · строки 158–161

```
160 Возвращает TokenizedMessages
```

<a id="sym-493579"></a>

## UMetaHumanCharacterValidationContext::CancelReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 163 · function

```
void UMetaHumanCharacterValidationContext::CancelReport()
```

Выполняет присваивание bCancelled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в bCancelled значение true
```

<a id="sym-493580"></a>

## UMetaHumanCharacterValidationContext::EndReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 168 · function

```
void UMetaHumanCharacterValidationContext::EndReport()
```

AST · строки 168–191

```
170 Если (!bCancelled)
172   Объявляет — const bool bHasWarningsOrErrors = Algo::AnyOf(TokenizedMessages, [](const TSharedRef<FTokenizedMessage>& Message) { return Message->GetSeverity() < EMessageSeverity::Info; });
177   Если (bHasWarningsOrErrors)
179     Объявляет — FMessageLog MessageLog(UE::MetaHuman::MessageLogName);
180     Вызывает MessageLog.AddMessages(TokenizedMessages)
182     Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
183     Если (!Settings->bSuppressMessageLogWhenValidatingItems)
185       Вызывает MessageLog.Open()
190 Вызывает MarkAsGarbage()
```

<a id="sym-493581"></a>

## UMetaHumanCharacterValidationContext::EndReport::__anon50fcfc490102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/Verification/MetaHumanCharacterValidation.cpp, строка 173 · function

```
UMetaHumanCharacterValidationContext::EndReport::__anon50fcfc490102(const TSharedRef<FTokenizedMessage>& Message)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — []
174 Возвращает Message->GetSeverity() < EMessageSeverity::Info
```

<a id="sym-493582"></a>

## AMetaHumanCharacterEditorActor::AMetaHumanCharacterEditorActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 28 · prototype

```
AMetaHumanCharacterEditorActor::AMetaHumanCharacterEditorActor()
```

[Разбор связанной реализации](symbols-0490.md#sym-489031)

<a id="sym-493583"></a>

## AMetaHumanCharacterEditorActor::PostRegisterAllComponents

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 31 · prototype

```
void AMetaHumanCharacterEditorActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0490.md#sym-489032)

Комментарий исходника

```
~Begin AActor interface
```

<a id="sym-493584"></a>

## AMetaHumanCharacterEditorActor::OnConstruction

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 32 · prototype

```
void AMetaHumanCharacterEditorActor::OnConstruction(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0490.md#sym-489033)

<a id="sym-493585"></a>

## AMetaHumanCharacterEditorActor::InitializeMetaHumanCharacterEditorActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 36 · prototype

```
void AMetaHumanCharacterEditorActor::InitializeMetaHumanCharacterEditorActor(TNotNull<const UMetaHumanInstance * > InCharacterInstance,TNotNull<UMetaHumanCharacter * > InCharacter,TNotNull<USkeletalMesh * > InFaceMesh,TNotNull<USkeletalMesh * > InBodyMesh,int32 InNumLODs,const TArray<int32> & InFaceLODMapping,const TArray<int32> & InBodyLODMapping)
```

[Разбор связанной реализации](symbols-0490.md#sym-489036)

Комментарий исходника

```
Begin IMetaHumanCharacterEditorActorInterface
```

<a id="sym-493586"></a>

## AMetaHumanCharacterEditorActor::SetForcedLOD

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 45 · prototype

```
void AMetaHumanCharacterEditorActor::SetForcedLOD(int32 InForcedLOD)
```

[Разбор связанной реализации](symbols-0490.md#sym-489037)

<a id="sym-493587"></a>

## AMetaHumanCharacterEditorActor::GetCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 47 · prototype

```
TNotNull<UMetaHumanCharacter * > AMetaHumanCharacterEditorActor::GetCharacter() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489038)

<a id="sym-493588"></a>

## AMetaHumanCharacterEditorActor::GetFaceComponent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 48 · prototype

```
TNotNull<const USkeletalMeshComponent * > AMetaHumanCharacterEditorActor::GetFaceComponent() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489039)

<a id="sym-493589"></a>

## AMetaHumanCharacterEditorActor::GetBodyComponent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 49 · prototype

```
TNotNull<const USkeletalMeshComponent * > AMetaHumanCharacterEditorActor::GetBodyComponent() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489040)

<a id="sym-493590"></a>

## AMetaHumanCharacterEditorActor::OnFaceMeshUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 50 · prototype

```
void AMetaHumanCharacterEditorActor::OnFaceMeshUpdated()
```

[Разбор связанной реализации](symbols-0490.md#sym-489041)

<a id="sym-493591"></a>

## AMetaHumanCharacterEditorActor::OnBodyMeshUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 51 · prototype

```
void AMetaHumanCharacterEditorActor::OnBodyMeshUpdated()
```

[Разбор связанной реализации](symbols-0490.md#sym-489042)

<a id="sym-493592"></a>

## AMetaHumanCharacterEditorActor::SetActorDrivingAnimationMode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 52 · prototype

```
void AMetaHumanCharacterEditorActor::SetActorDrivingAnimationMode(EMetaHumanActorDrivingAnimationMode InDrivingAnimationMode)
```

[Разбор связанной реализации](symbols-0490.md#sym-489043)

<a id="sym-493593"></a>

## AMetaHumanCharacterEditorActor::SetDrivingSkeletalMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 53 · prototype

```
void AMetaHumanCharacterEditorActor::SetDrivingSkeletalMesh(USkeletalMeshComponent * DrivingSkelMeshComponent)
```

[Разбор связанной реализации](symbols-0490.md#sym-489044)

<a id="sym-493594"></a>

## AMetaHumanCharacterEditorActor::UpdateFaceComponentMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 54 · prototype

```
void AMetaHumanCharacterEditorActor::UpdateFaceComponentMesh(USkeletalMesh * InFaceMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489045)

<a id="sym-493595"></a>

## AMetaHumanCharacterEditorActor::UpdateBodyComponentMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 55 · prototype

```
void AMetaHumanCharacterEditorActor::UpdateBodyComponentMesh(USkeletalMesh * InBodyMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489046)

<a id="sym-493596"></a>

## AMetaHumanCharacterEditorActor::ReinitAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 56 · prototype

```
void AMetaHumanCharacterEditorActor::ReinitAnimation()
```

[Разбор связанной реализации](symbols-0490.md#sym-489034)

<a id="sym-493597"></a>

## AMetaHumanCharacterEditorActor::ResetAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 57 · prototype

```
void AMetaHumanCharacterEditorActor::ResetAnimation()
```

[Разбор связанной реализации](symbols-0490.md#sym-489035)

<a id="sym-493598"></a>

## AMetaHumanCharacterEditorActor::SetHairVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 58 · prototype

```
void AMetaHumanCharacterEditorActor::SetHairVisibilityState(EMetaHumanHairVisibilityState State)
```

[Разбор связанной реализации](symbols-0490.md#sym-489047)

<a id="sym-493599"></a>

## AMetaHumanCharacterEditorActor::SetClothingVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 59 · prototype

```
void AMetaHumanCharacterEditorActor::SetClothingVisibilityState(EMetaHumanClothingVisibilityState State,UMaterialInterface * OverrideMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0490.md#sym-489048)

<a id="sym-493600"></a>

## AMetaHumanCharacterEditorActor::SetShowNormalsOnFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 60 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowNormalsOnFace(const bool InShowNormals)
```

[Разбор связанной реализации](symbols-0490.md#sym-489050)

<a id="sym-493601"></a>

## AMetaHumanCharacterEditorActor::SetShowNormalsOnBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 61 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowNormalsOnBody(const bool InShowNormals)
```

[Разбор связанной реализации](symbols-0490.md#sym-489051)

<a id="sym-493602"></a>

## AMetaHumanCharacterEditorActor::SetShowTangentsOnFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 62 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowTangentsOnFace(const bool InShowTangents)
```

[Разбор связанной реализации](symbols-0490.md#sym-489052)

<a id="sym-493603"></a>

## AMetaHumanCharacterEditorActor::SetShowTangentsOnBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 63 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowTangentsOnBody(const bool InShowTangents)
```

[Разбор связанной реализации](symbols-0490.md#sym-489053)

<a id="sym-493604"></a>

## AMetaHumanCharacterEditorActor::SetShowBinormalsOnFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 64 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowBinormalsOnFace(const bool InShowBinormals)
```

[Разбор связанной реализации](symbols-0490.md#sym-489054)

<a id="sym-493605"></a>

## AMetaHumanCharacterEditorActor::SetShowBinormalsOnBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 65 · prototype

```
void AMetaHumanCharacterEditorActor::SetShowBinormalsOnBody(const bool InShowBinormals)
```

[Разбор связанной реализации](symbols-0490.md#sym-489055)

<a id="sym-493606"></a>

## AMetaHumanCharacterEditorActor::Blueprint_SetHairVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 72 · prototype

```
void AMetaHumanCharacterEditorActor::Blueprint_SetHairVisibilityState(EMetaHumanHairVisibilityState State)
```

Явное объявление · строки 72–72

```
72 Объявляет событие AMetaHumanCharacterEditorActor::Blueprint_SetHairVisibilityState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-493607"></a>

## AMetaHumanCharacterEditorActor::Blueprint_SetClothingVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 82 · prototype

```
void AMetaHumanCharacterEditorActor::Blueprint_SetClothingVisibilityState(EMetaHumanClothingVisibilityState State,UMaterialInterface * OverrideMaterial)
```

Явное объявление · строки 82–82

```
82 Объявляет событие AMetaHumanCharacterEditorActor::Blueprint_SetClothingVisibilityState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-493608"></a>

## AMetaHumanCharacterEditorActor::OnRiggingStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorActor.h, строка 87 · prototype

```
void AMetaHumanCharacterEditorActor::OnRiggingStateChanged()
```

[Разбор связанной реализации](symbols-0490.md#sym-489049)

Комментарий исходника

```
Called when the character rigging state changes
```

<a id="sym-493609"></a>

## FMetaHumanCharacterEditorModule::GetChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 12 · prototype

```
FMetaHumanCharacterEditorModule & FMetaHumanCharacterEditorModule::GetChecked()
```

[Разбор связанной реализации](symbols-0490.md#sym-489245)

<a id="sym-493610"></a>

## FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 15 · prototype

```
bool FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled()
```

[Разбор связанной реализации](symbols-0490.md#sym-489246)

Комментарий исходника

```
Returns true if the optional MetaHuman Content has been installed with the Engine and is available to the plugin
```

<a id="sym-493611"></a>

## FMetaHumanCharacterEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 18 · prototype

```
void FMetaHumanCharacterEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0490.md#sym-489247)

Комментарий исходника

```
~Begin IModuleInterface interface
```

<a id="sym-493612"></a>

## FMetaHumanCharacterEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 19 · prototype

```
void FMetaHumanCharacterEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0490.md#sym-489248)

<a id="sym-493613"></a>

## FMetaHumanCharacterEditorModule::DECLARE_EVENT_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 22 · prototype

```
FMetaHumanCharacterEditorModule::DECLARE_EVENT_OneParam(FMetaHumanCharacterEditorModule,FOnRegisterLayoutExtensions,class FLayoutExtender &)
```

Явное объявление · строки 22–22

```
Объявляет событие. Аргументы объявления — (FMetaHumanCharacterEditorModule,FOnRegisterLayoutExtensions,class FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-493614"></a>

## FMetaHumanCharacterEditorModule::OnRegisterLayoutExtensions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorModule.h, строка 23 · function

```
FOnRegisterLayoutExtensions & FMetaHumanCharacterEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 23–26

```
25 Возвращает RegisterLayoutExtensions
```

<a id="sym-493615"></a>

## FMetaHumanCharacterRenderingQualityProfile::FMetaHumanCharacterRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorRenderingQualitySettings.h, строка 58 · prototype

```
FMetaHumanCharacterRenderingQualityProfile::FMetaHumanCharacterRenderingQualityProfile(const FString & InProfileName=TEXT (""))
```

[Разбор связанной реализации](symbols-0490.md#sym-489251)

<a id="sym-493616"></a>

## FMetaHumanCharacterRenderingQualityProfile::FMetaHumanCharacterRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorRenderingQualitySettings.h, строка 59 · prototype

```
FMetaHumanCharacterRenderingQualityProfile::FMetaHumanCharacterRenderingQualityProfile(const FString & InProfileName,const bool bInMetaHumanCharacterDefault,const FMetaHumanCharacterViewportRenderingFlags & InViewportRenderingFlags)
```

[Разбор связанной реализации](symbols-0490.md#sym-489252)

<a id="sym-493617"></a>

## UMetaHumanCharacterRenderingQualityProfileProxy::PreEditChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorRenderingQualitySettings.h, строка 87 · prototype

```
void UMetaHumanCharacterRenderingQualityProfileProxy::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0490.md#sym-489253)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-493618"></a>

## UMetaHumanCharacterRenderingQualityProfileProxy::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorRenderingQualitySettings.h, строка 88 · prototype

```
void UMetaHumanCharacterRenderingQualityProfileProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0490.md#sym-489254)

<a id="sym-493619"></a>

## UMetaHumanCharacterRenderingQualityProfileProxy::SetActiveProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorRenderingQualitySettings.h, строка 91 · prototype

```
void UMetaHumanCharacterRenderingQualityProfileProxy::SetActiveProfile(const FMetaHumanCharacterRenderingQualityProfile & InProfile)
```

[Разбор связанной реализации](symbols-0490.md#sym-489255)

<a id="sym-493620"></a>

## UMetaHumanCharacterEditorSettings::UMetaHumanCharacterEditorSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 43 · prototype

```
UMetaHumanCharacterEditorSettings::UMetaHumanCharacterEditorSettings()
```

[Разбор связанной реализации](symbols-0490.md#sym-489257)

Комментарий исходника

```
Constructor
```

<a id="sym-493621"></a>

## UMetaHumanCharacterEditorSettings::PostInitProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 46 · prototype

```
void UMetaHumanCharacterEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0490.md#sym-489256)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-493622"></a>

## UMetaHumanCharacterEditorSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 47 · prototype

```
void UMetaHumanCharacterEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0490.md#sym-489266)

<a id="sym-493623"></a>

## UMetaHumanCharacterEditorSettings::PostTransacted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 48 · prototype

```
void UMetaHumanCharacterEditorSettings::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0490.md#sym-489268)

<a id="sym-493624"></a>

## UMetaHumanCharacterEditorSettings::CanEditChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 49 · prototype

```
bool UMetaHumanCharacterEditorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489269)

<a id="sym-493625"></a>

## UMetaHumanCharacterEditorSettings::GetContainerName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 53 · function

```
FName UMetaHumanCharacterEditorSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FName("Project")
```

<a id="sym-493626"></a>

## UMetaHumanCharacterEditorSettings::GetCategoryName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 54 · function

```
FName UMetaHumanCharacterEditorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FName("Plugins")
```

<a id="sym-493627"></a>

## UMetaHumanCharacterEditorSettings::GetSectionName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 55 · function

```
FName UMetaHumanCharacterEditorSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MetaHumanCharacter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FName("MetaHumanCharacter")
```

<a id="sym-493628"></a>

## UMetaHumanCharacterEditorSettings::GetSectionText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 57 · prototype

```
FText UMetaHumanCharacterEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489270)

<a id="sym-493629"></a>

## UMetaHumanCharacterEditorSettings::GetSectionDescription

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 58 · prototype

```
FText UMetaHumanCharacterEditorSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489271)

<a id="sym-493630"></a>

## UMetaHumanCharacterEditorSettings::ShouldUseVirtualTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 64 · prototype

```
const bool UMetaHumanCharacterEditorSettings::ShouldUseVirtualTextures() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489272)

Комментарий исходника

```
@brief Whether or not we should use virtual textures in the MetaHuman Character Editor
```

<a id="sym-493631"></a>

## UMetaHumanCharacterEditorSettings::GetOnPresetsDirectoriesChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 67 · function

```
FSimpleDelegate & UMetaHumanCharacterEditorSettings::GetOnPresetsDirectoriesChanged()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnPresetsDirectoriesChanged
```

<a id="sym-493632"></a>

## UMetaHumanCharacterEditorSettings::GetOnThumbnailTypeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 70 · function

```
FSimpleMulticastDelegate & UMetaHumanCharacterEditorSettings::GetOnThumbnailTypeChanged()
```

Границы Ctags · строки 70–70

```
70 Возвращает OnThumbnailTypeChanged
```

<a id="sym-493633"></a>

## UMetaHumanCharacterEditorSettings::MakeUniqueKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 72 · prototype

```
FString UMetaHumanCharacterEditorSettings::MakeUniqueKey(const FString & InDesiredKey,TFunctionRef<bool (const FString &)> KeyExists)
```

[Разбор связанной реализации](symbols-0490.md#sym-489273)

<a id="sym-493634"></a>

## UMetaHumanCharacterEditorSettings::ShowInvalidOperationError

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 74 · prototype

```
void UMetaHumanCharacterEditorSettings::ShowInvalidOperationError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-0490.md#sym-489276)

<a id="sym-493635"></a>

## UMetaHumanCharacterEditorSettings::IsReservedLightingEnvironmentName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 77 · prototype

```
bool UMetaHumanCharacterEditorSettings::IsReservedLightingEnvironmentName(const FString & InName)
```

[Разбор связанной реализации](symbols-0490.md#sym-489277)

Комментарий исходника

```
Returns true if the given name matches a built-in lighting environment name (e.g. Studio, Fireside, etc.)
```

<a id="sym-493636"></a>

## UMetaHumanCharacterEditorSettings::ResolveDefaultLightingEnvironment

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 87 · prototype

```
void UMetaHumanCharacterEditorSettings::ResolveDefaultLightingEnvironment(EMetaHumanCharacterEnvironment & OutEnvironment,FString & OutCustomPresetKey,TSoftObjectPtr<UWorld> & OutCustomPresetWorld) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489279)

Комментарий исходника

```
Resolves DefaultLightingEnvironment into an environment enum and (when applicable) the matching custom preset.
Falls back to Studio if the name is invalid or the matching preset is empty/null. Guarantees that when
OutEnvironment == Custom, OutCustomPresetKey and OutCustomPresetWorld both refer to a valid (non-null) preset.
@param OutEnvironment 		The resolved environment enum value
@param OutCustomPresetKey 	If the resolved environment is Custom, the preset key; otherwise empty
@param OutCustomPresetWorld 	If the resolved environment is Custom, the preset world asset; otherwise null
```

<a id="sym-493637"></a>

## UMetaHumanCharacterEditorSettings::CustomLightPresetAssetsFilter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 91 · prototype

```
bool UMetaHumanCharacterEditorSettings::CustomLightPresetAssetsFilter(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489274)

<a id="sym-493638"></a>

## UMetaHumanCharacterEditorSettings::GetDefaultLightingEnvironmentOptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 94 · prototype

```
TArray<FName> UMetaHumanCharacterEditorSettings::GetDefaultLightingEnvironmentOptions() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489278)

<a id="sym-493639"></a>

## UMetaHumanCharacterEditorSettings::OnAssetRemoved

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 96 · prototype

```
void UMetaHumanCharacterEditorSettings::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489275)

<a id="sym-493640"></a>

## UMetaHumanCharacterEditorSettings::GetAllRenderingQualityProfiles

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 222 · prototype

```
TArray<FMetaHumanCharacterRenderingQualityProfile> UMetaHumanCharacterEditorSettings::GetAllRenderingQualityProfiles() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489258)

Комментарий исходника

```
Returns all rendering quality profiles, with defaults first followed by user profiles
```

<a id="sym-493641"></a>

## UMetaHumanCharacterEditorSettings::GetAllRenderingQualityProfilesNum

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 225 · prototype

```
int32 UMetaHumanCharacterEditorSettings::GetAllRenderingQualityProfilesNum() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489259)

<a id="sym-493642"></a>

## UMetaHumanCharacterEditorSettings::GetRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 229 · prototype

```
FMetaHumanCharacterRenderingQualityProfile UMetaHumanCharacterEditorSettings::GetRenderingQualityProfile(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489260)

Комментарий исходника

```
Returns the rendering quality profile at the given combined index
```

<a id="sym-493643"></a>

## UMetaHumanCharacterEditorSettings::SetRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 233 · prototype

```
void UMetaHumanCharacterEditorSettings::SetRenderingQualityProfile(const int32 InIndex,const FMetaHumanCharacterRenderingQualityProfile & InProfile)
```

[Разбор связанной реализации](symbols-0490.md#sym-489261)

Комментарий исходника

```
Sets the rendering quality profile at the given combined index, routing to default or user array based on bMetaHumanCharacterDefault
```

<a id="sym-493644"></a>

## UMetaHumanCharacterEditorSettings::AddUserRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 237 · prototype

```
void UMetaHumanCharacterEditorSettings::AddUserRenderingQualityProfile(const FMetaHumanCharacterRenderingQualityProfile & InProfile)
```

[Разбор связанной реализации](symbols-0490.md#sym-489262)

Комментарий исходника

```
Adds a new user rendering quality profile
```

<a id="sym-493645"></a>

## UMetaHumanCharacterEditorSettings::RemoveUserRenderingQualityProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 241 · prototype

```
bool UMetaHumanCharacterEditorSettings::RemoveUserRenderingQualityProfile(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0490.md#sym-489263)

Комментарий исходника

```
Removes the user rendering quality profile at the given index. Returns false if index is invalid
```

<a id="sym-493646"></a>

## UMetaHumanCharacterEditorSettings::GetUserRenderingQualityProfileIndex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 245 · prototype

```
int32 UMetaHumanCharacterEditorSettings::GetUserRenderingQualityProfileIndex(const int32 InCombinedIndex) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489264)

Комментарий исходника

```
Converts a combined profile index to a user profile index. Returns INDEX_NONE if the index falls within the default profiles range
```

<a id="sym-493647"></a>

## UMetaHumanCharacterEditorSettings::IsValidRenderingQualityProfileIndex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 249 · prototype

```
bool UMetaHumanCharacterEditorSettings::IsValidRenderingQualityProfileIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489265)

Комментарий исходника

```
Returns true if the given combined index is valid across both default and user profiles
```

<a id="sym-493648"></a>

## UMetaHumanCharacterEditorSettings::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSettings.h, строка 260 · prototype

```
UMetaHumanCharacterEditorSettings::DECLARE_MULTICAST_DELEGATE(FOnWardrobePathsChanged)
```

Явное объявление · строки 260–260

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWardrobePathsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-493649"></a>

## FRemoveRigCommandChange::FRemoveRigCommandChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 60 · prototype

```
FRemoveRigCommandChange::FRemoveRigCommandChange(const TArray<uint8> & InOldDNABuffer,TSharedRef<const FMetaHumanCharacterIdentity::FState> InOldState,const TArray<uint8> & InOldBodyDNABuffer,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InOldBodyState,TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489304)

<a id="sym-493650"></a>

## FRemoveRigCommandChange::ToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 68 · function

```
FString FRemoveRigCommandChange::ToString() const
```

AST · строки 68–71

```
70 Возвращает FString(TEXT("Remove Rig"))
```

<a id="sym-493651"></a>

## FRemoveRigCommandChange::Apply

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 73 · function

```
void FRemoveRigCommandChange::Apply(UObject * InObject)
```

Передаёт управление ApplyChange с аргументами InObject, NewDNABuffer, NewState, NewBodyDNABuffer, NewBodyState. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает ApplyChange(InObject, NewDNABuffer, NewState, NewBodyDNABuffer, NewBodyState)
```

<a id="sym-493652"></a>

## FRemoveRigCommandChange::Revert

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 78 · function

```
void FRemoveRigCommandChange::Revert(UObject * InObject)
```

Передаёт управление ApplyChange с аргументами InObject, OldDNABuffer, OldState, OldBodyDNABuffer, OldBodyState. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает ApplyChange(InObject, OldDNABuffer, OldState, OldBodyDNABuffer, OldBodyState)
```

<a id="sym-493653"></a>

## FRemoveRigCommandChange::HasExpired

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 83 · prototype

```
bool FRemoveRigCommandChange::HasExpired(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489305)

<a id="sym-493654"></a>

## FRemoveRigCommandChange::ApplyChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 89 · prototype

```
void FRemoveRigCommandChange::ApplyChange(UObject * InObject,const TArray<uint8> & InDNABuffer,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState,const TArray<uint8> & InBodyDNABuffer,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InBodyState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489306)

<a id="sym-493655"></a>

## FAutoRigCommandChange::FAutoRigCommandChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 115 · prototype

```
FAutoRigCommandChange::FAutoRigCommandChange(const TArray<uint8> & InOldDNABuffer,TSharedRef<const FMetaHumanCharacterIdentity::FState> InOldState,const TArray<uint8> & InOldBodyDNABuffer,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InOldBodyState,TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489307)

<a id="sym-493656"></a>

## FAutoRigCommandChange::ToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 123 · function

```
FString FAutoRigCommandChange::ToString() const
```

AST · строки 123–126

```
125 Возвращает FString(TEXT("Apply Auto-rig"))
```

<a id="sym-493657"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 196 · prototype

```
FOnNotifyLightingEnvironmentChanged DECLARE_DELEGATE_OneParam(FOnStudioLightRotationChanged,float InRotation)
```

Явное объявление · строки 196–196

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStudioLightRotationChanged,float InRotation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493658"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 197 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStudioBackgroundColorChanged,const FLinearColor & InBackgroundColor)
```

Явное объявление · строки 197–197

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStudioBackgroundColorChanged,const FLinearColor & InBackgroundColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493659"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 199 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAsyncMeshConformCompleted,bool bSuccess,bool bWasCancelled)
```

Явное объявление · строки 199–199

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncMeshConformCompleted,bool bSuccess,bool bWasCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493660"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 200 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCameraFocusRequested,UMetaHumanCharacter *,EMetaHumanCharacterCameraFrame)
```

Явное объявление · строки 200–200

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCameraFocusRequested,UMetaHumanCharacter *,EMetaHumanCharacterCameraFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-493661"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 201 · prototype

```
DECLARE_DELEGATE_OneParam(FOnViewportToolbarRenderingQualityProfileChange,int32)
```

Явное объявление · строки 201–201

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewportToolbarRenderingQualityProfileChange,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493662"></a>

## FMetaHumanCharacterEditorData::FMetaHumanCharacterEditorData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 211 · function

```
FMetaHumanCharacterEditorData::FMetaHumanCharacterEditorData(TNotNull<USkeletalMesh * > InFaceMesh,TNotNull<USkeletalMesh * > InBodyMesh,TSharedRef<class FDNAToSkelMeshMap> InFaceDnaToSkelMeshMap,TSharedRef<class FDNAToSkelMeshMap> InBodyDnaToSkelMeshMap,TSharedRef<FMetaHumanCharacterIdentity::FState> InFaceState,TSharedRef<FMetaHumanCharacterBodyIdentity::FState> InBodyState)
```

AST · строки 211–225

```
218 Инициализирует — : FaceMesh(InFaceMesh) , BodyMesh(InBodyMesh) , FaceDnaToSkelMeshMap(InFaceDnaToSkelMeshMap) , BodyDnaToSkelMeshMap(InBodyDnaToSkelMeshMap) , FaceState(InFaceState) , BodyState(InBodyState)
224 Пустое тело функции.
```

<a id="sym-493663"></a>

## FMetaHumanCharacterEditorData::FMetaHumanCharacterEditorData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 229 · prototype

```
FMetaHumanCharacterEditorData::FMetaHumanCharacterEditorData()
```

[Разбор связанной реализации](symbols-0490.md#sym-489303)

Комментарий исходника

```
DO NOT USE.
For Unreal internals only. Default-constructed instances are not considered valid.
```

<a id="sym-493664"></a>

## UMetaHumanCharacterEditorSubsystem::IsTickable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 500 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489323)

Комментарий исходника

```
~FTickableEditorObject interface
```

<a id="sym-493665"></a>

## UMetaHumanCharacterEditorSubsystem::Tick

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 501 · prototype

```
void UMetaHumanCharacterEditorSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0490.md#sym-489324)

<a id="sym-493666"></a>

## UMetaHumanCharacterEditorSubsystem::GetStatId

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 502 · prototype

```
TStatId UMetaHumanCharacterEditorSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489329)

<a id="sym-493667"></a>

## UMetaHumanCharacterEditorSubsystem::Initialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 510 · prototype

```
void UMetaHumanCharacterEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0490.md#sym-489308)

Комментарий исходника

```

Subsystem Initialization

~Begin USubsystem interface
```

<a id="sym-493668"></a>

## UMetaHumanCharacterEditorSubsystem::Get

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 516 · prototype

```
UMetaHumanCharacterEditorSubsystem * UMetaHumanCharacterEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0490.md#sym-489330)

Комментарий исходника

```
Utility for obtaining a pointer to the global instance of this subsystem in the editor.
```

<a id="sym-493669"></a>

## UMetaHumanCharacterEditorSubsystem::TryAddObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 529 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryAddObjectToEdit(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489331)

Комментарий исходника

```
Registers an object to be edited. The first object registered will
also load the Texture Synthesis model to make it to be used

Most functions taking a Character on this class require the Character to be registered for
editing first.

Call RemoveObjectToEdit when done editing. If TryAddObjectToEdit returns false, the 
Character is not registered, so there's no need to call RemoveObjectToEdit.
```

<a id="sym-493670"></a>

## UMetaHumanCharacterEditorSubsystem::IsObjectAddedForEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 533 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsObjectAddedForEditing(const UMetaHumanCharacter * InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489334)

Комментарий исходника

```
Returns true if the object is registered for editing
```

<a id="sym-493671"></a>

## UMetaHumanCharacterEditorSubsystem::RemoveObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 541 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RemoveObjectToEdit(const UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489343)

Комментарий исходника

```
Tells the subsystem that a character is no longer being edited.
Unloads the texture synthesis model when the last object being
edited is removed from the subsystem
```

<a id="sym-493672"></a>

## UMetaHumanCharacterEditorSubsystem::ResetTextureSynthesis

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 546 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ResetTextureSynthesis()
```

[Разбор связанной реализации](symbols-0490.md#sym-489342)

Комментарий исходника

```
Clears all internal model data for Texture Synthesis and re-loads the model using the path in the settings
```

<a id="sym-493673"></a>

## UMetaHumanCharacterEditorSubsystem::GetPreviewCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 559 · prototype

```
UMetaHumanCollection * UMetaHumanCharacterEditorSubsystem::GetPreviewCollection(const UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489317)

Комментарий исходника

```
Returns the Collection used to build the Character's preview.

If the Character is not being actively edited (i.e. TryAddObjectToEdit hasn't been called)
this will return nullptr, otherwise it will always return a valid Collection.

@param InCharacter	The character whose preview Collection is requested.
@return				The preview Collection, or nullptr if InCharacter is null
					or has not been added for editing.
```

<a id="sym-493674"></a>

## UMetaHumanCharacterEditorSubsystem::OnEditPreviewCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 568 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnEditPreviewCollection(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489318)

Комментарий исходника

```
Any code that modifies the preview collection for a Character must call this function
afterwards, in order to propagate the edits back to the Character asset.

@param InCharacter	The character whose preview Collection was edited.
```

<a id="sym-493675"></a>

## UMetaHumanCharacterEditorSubsystem::RunCharacterEditorPipelineForPreview

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 572 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RunCharacterEditorPipelineForPreview(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489319)

Комментарий исходника

```
Runs the editor pipeline (Preview quality) for the given character. Use whenever changes are made that should be reflected in the preview
```

<a id="sym-493676"></a>

## UMetaHumanCharacterEditorSubsystem::GetMetaHumanCharacterEditorData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 575 · prototype

```
const TSharedRef<FMetaHumanCharacterEditorData> * UMetaHumanCharacterEditorSubsystem::GetMetaHumanCharacterEditorData(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489322)

Комментарий исходника

```
Gets a readonly view on the character editor data
```

<a id="sym-493677"></a>

## UMetaHumanCharacterEditorSubsystem::CreateEditorDataForCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 589 · prototype

```
TSharedPtr<FMetaHumanCharacterEditorData> UMetaHumanCharacterEditorSubsystem::CreateEditorDataForCharacter(TNotNull<const UMetaHumanCharacter * > InCharacter,const FEditorDataForCharacterCreationParams & InParams,TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & OutSynthesizedFaceTextures,TMap<EBodyTextureType,TObjectPtr<class UTexture2D>> & OutBodyTextures,UE::Tasks::FTask InFaceTextureSynthesizerLoadTask={})
```

[Разбор связанной реализации](symbols-0490.md#sym-489337)

Комментарий исходника

```
Initializes the editing state for a Character without registering it.

Textures are guaranteed to be created by this function, but not necessarily filled with
correct image data yet unless bBlockUntilComplete is true.

@param InCharacter The character to create the editor data for
@param InParams The collection of input parameters that affect editor data creation
@param OutSynthesizedFaceTextures will receive the set of textures for the Character.
@param OutBodyTextures will receive the set of bodytextures for the Character.
@param InFaceTextureSynthesizerLoadTask optional, task to track whether the FaceTextureSynthesizer has finished initialization
```

<a id="sym-493678"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterFaceMeshFromDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 604 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::UpdateCharacterFaceMeshFromDNA(TNotNull<UObject * > InGeneratedAssetsOuter,const TSharedPtr<IDNAReader> & InDNAReader,TSharedRef<FMetaHumanCharacterEditorData> & OutCharacterData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489338)

Комментарий исходника

```
Updates character face by creating facial SkeletalMesh from DNA through DNA Interchange system and attaches it to CharacterData->FaceMesh.

@param InGeneratedAssetsOuter Outer package for created facial skeletal mesh
@param InDNAReader DNA to create skeletal mesh from
@param OutCharacterData CharacterData to update face mesh for
@return True if updated successfully, else false
```

<a id="sym-493679"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterBodyMeshFromDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 609 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateCharacterBodyMeshFromDNA(TNotNull<UObject * > InGeneratedAssetsOuter,const TSharedPtr<IDNAReader> & InDNAReader,TSharedRef<FMetaHumanCharacterEditorData> & OutCharacterData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489340)

Комментарий исходника

```
Creates body SkeletalMesh from DNA through DNA Interchange system and attaches it to CharacterData->BodyMesh.
```

<a id="sym-493680"></a>

## UMetaHumanCharacterEditorSubsystem::InitializeIdentityStateForFaceAndBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 612 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::InitializeIdentityStateForFaceAndBody(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedPtr<FMetaHumanCharacterIdentity::FState> & OutFaceState,TSharedPtr<FMetaHumanCharacterBodyIdentity::FState> & OutBodyState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489336)

Комментарий исходника

```
* Setting up and returning the Face and Body states for the character */
```

<a id="sym-493681"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceAndBodySkeletalMeshes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 616 · prototype

```
void UMetaHumanCharacterEditorSubsystem::GetFaceAndBodySkeletalMeshes(TNotNull<const UMetaHumanCharacter * > InCharacter,const FEditorDataForCharacterCreationParams & InParams,USkeletalMesh * & OutFaceMesh,USkeletalMesh * & OutBodyMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489335)

Комментарий исходника

```
Creates Face and Body mesh either by duplicating content browser assets or Interchange system from stored or loaded DNA data
```

<a id="sym-493682"></a>

## UMetaHumanCharacterEditorSubsystem::UpdatePendingSynthesizedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 623 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdatePendingSynthesizedTextures(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & OutSynthesizedFaceTextures)
```

[Разбор связанной реализации](symbols-0490.md#sym-489325)

Комментарий исходника

```
Fills in textures with image data for any pending textures that are ready.

This should be called repeatedly while textures are pending.
```

<a id="sym-493683"></a>

## UMetaHumanCharacterEditorSubsystem::UpdatePendingHighResBodyTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 628 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdatePendingHighResBodyTextures(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TMap<EBodyTextureType,TObjectPtr<UTexture2D>> & OutBodyTextures)
```

[Разбор связанной реализации](symbols-0490.md#sym-489327)

<a id="sym-493684"></a>

## UMetaHumanCharacterEditorSubsystem::WaitForSynthesizedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 634 · prototype

```
void UMetaHumanCharacterEditorSubsystem::WaitForSynthesizedTextures(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & OutSynthesizedFaceTextures,TMap<EBodyTextureType,TObjectPtr<UTexture2D>> & OutBodyTextures)
```

[Разбор связанной реализации](symbols-0490.md#sym-489328)

Комментарий исходника

```
Block until all textures are filled with image data
```

<a id="sym-493685"></a>

## UMetaHumanCharacterEditorSubsystem::SaveCharacterThumbnails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 641 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SaveCharacterThumbnails(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489312)

Комментарий исходника

```
Updates thumbnail assets for the given character.
```

<a id="sym-493686"></a>

## UMetaHumanCharacterEditorSubsystem::CreateEditorDataSKMsFromCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 644 · prototype

```
TSharedPtr<FMetaHumanCharacterEditorData> UMetaHumanCharacterEditorSubsystem::CreateEditorDataSKMsFromCharacter(TNotNull<const UMetaHumanCharacter * > InCharacter,const FEditorDataForCharacterCreationParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489314)

Комментарий исходника

```
Creates the MetaHumanCharacterEditorData generating the Face and Body SKMs as needed.
```

<a id="sym-493687"></a>

## UMetaHumanCharacterEditorSubsystem::SetupEditorDataSKMsFromCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 649 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetupEditorDataSKMsFromCharacter(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<FMetaHumanCharacterEditorData> CharacterData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489315)

Комментарий исходника

```
Updates the Face and Body SKMs from the input Character data and state
```

<a id="sym-493688"></a>

## UMetaHumanCharacterEditorSubsystem::GenerateCharacterTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 652 · prototype

```
void UMetaHumanCharacterEditorSubsystem::GenerateCharacterTextures(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<FMetaHumanCharacterEditorData> CharacterData,TMap<EFaceTextureType,TObjectPtr<class UTexture2D>> & OutSynthesizedFaceTextures,TMap<EBodyTextureType,TObjectPtr<class UTexture2D>> & OutBodyTextures)
```

[Разбор связанной реализации](symbols-0490.md#sym-489316)

Комментарий исходника

```
Generate the texture objects from the input Character properties
```

<a id="sym-493689"></a>

## UMetaHumanCharacterEditorSubsystem::InitializeMetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 666 · prototype

```
void UMetaHumanCharacterEditorSubsystem::InitializeMetaHumanCharacter(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489345)

Комментарий исходника

```
Initializes all properties from the given MetaHumanCharacter that require loading data from various sources
```

<a id="sym-493690"></a>

## UMetaHumanCharacterEditorSubsystem::CreateMetaHumanCharacterEditorActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 676 · prototype

```
TScriptInterface<IMetaHumanCharacterEditorActorInterface> UMetaHumanCharacterEditorSubsystem::CreateMetaHumanCharacterEditorActor(TNotNull<UMetaHumanCharacter * > InCharacter,TNotNull<class UWorld * > InWorld)
```

[Разбор связанной реализации](symbols-0490.md#sym-489346)

Комментарий исходника

```
Spawns and initializes an actor implementing IMetaHumanCharacterEditorActorInterface in the given world.

The actor will have the all of its components initialized from the state stored in the MetaHumanCharacter Asset.

This function will try to spawn the actor specified by the selected MetaHuman Character Pipeline, but falls back
to a default actor type if that fails, so it's guaranteed to return a valid actor.
```

<a id="sym-493691"></a>

## UMetaHumanCharacterEditorSubsystem::SpawnMetaHumanActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 685 · prototype

```
AActor * UMetaHumanCharacterEditorSubsystem::SpawnMetaHumanActor(UMetaHumanCharacter * InCharacter,bool bKeepTransient=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489350)

Комментарий исходника

```
@brief Spawns a MetaHuman Editor Actor in the main editor level

The spawned actor will reflect any changes made to the character while its added to the subsystem
@param bKeepTransient If true, the spawned actor retains its RF_Transient flag and will not persist in the level
```

<a id="sym-493692"></a>

## UMetaHumanCharacterEditorSubsystem::TryGetMetaHumanCharacterEditorActorClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 694 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryGetMetaHumanCharacterEditorActorClass(TNotNull<const UMetaHumanCharacter * > InCharacter,TSubclassOf<AActor> & OutActorClass,FText & OutFailureReason) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489354)

Комментарий исходника

```
Gets the class of actor that will be spawned by CreateMetaHumanCharacterEditorActor if there
are no errors.

If CreateMetaHumanCharacterEditorActor would fall back to spawning a default actor type, this 
function will return false and OutActorClass will be set to null.
```

<a id="sym-493693"></a>

## UMetaHumanCharacterEditorSubsystem::CreateMetaHumanInvisibleDrivingActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 702 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CreateMetaHumanInvisibleDrivingActor(TNotNull<const UMetaHumanCharacter * > InCharacter,TScriptInterface<IMetaHumanCharacterEditorActorInterface> InEditorActorInterface,TNotNull<class UWorld * > InWorld)
```

[Разбор связанной реализации](symbols-0490.md#sym-489351)

Комментарий исходника

```
Create invisible driving actor.
The invisible driving actor is used to play preview animations on the archetype skeletal meshes for which our animations have been recorded for. This is needed for retargeting.
We use the invisible driving actor to drive the pose in the right proportions and then retarget it onto the preview MetaHuman. This avoids artefacts from inline retargeting while
we can leave the MH Blueprint like it is. Curves will be propagated over as well.
```

<a id="sym-493694"></a>

## UMetaHumanCharacterEditorSubsystem::GetInvisibleDrivingActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 707 · prototype

```
TObjectPtr<class AMetaHumanInvisibleDrivingActor> UMetaHumanCharacterEditorSubsystem::GetInvisibleDrivingActor(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489352)

Комментарий исходника

```
Get the invisible driving actor given the character.
```

<a id="sym-493695"></a>

## UMetaHumanCharacterEditorSubsystem::RemoveTexturesAndRigs

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 714 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::RemoveTexturesAndRigs(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489353)

Комментарий исходника

```
Removes all data that is not needed to be in the character to make it a preset.
Removes any stored textures and rigs.
The caller is responsible for making sure the character is not opened for edit, returns false if the conversion failed
```

<a id="sym-493696"></a>

## UMetaHumanCharacterEditorSubsystem::TryGenerateCharacterAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 733 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryGenerateCharacterAssets(TNotNull<const UMetaHumanCharacter * > InCharacter,UObject * InOuterForGeneratedAssets,FMetaHumanCharacterGeneratedAssets & OutGeneratedAssets)
```

[Разбор связанной реализации](symbols-0490.md#sym-489355)

Комментарий исходника

```
Generates assets, such as meshes and textures, so that other code systems can render the 
Character.

All generated objects must have the provided InOuterForGeneratedAssets as their Outer, and
be added to the Metadata array on OutGeneratedAssets. If InOuterForGeneratedAssets is
nullptr, the Transient Package will be used as an Outer.

If asset generation fails, the function will return false and OutGeneratedAssets will be 
empty. Some assets may have been generated but they will not be referenced from 
OutGeneratedAssets.
```

<a id="sym-493697"></a>

## UMetaHumanCharacterEditorSubsystem::TryGenerateCharacterAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 738 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryGenerateCharacterAssets(TNotNull<const UMetaHumanCharacter * > InCharacter,UObject * InOuterForGeneratedAssets,const FMetaHumanCharacterGeneratedAssetOptions & InOptions,FMetaHumanCharacterGeneratedAssets & OutGeneratedAssets)
```

[Разбор связанной реализации](symbols-0490.md#sym-489356)

<a id="sym-493698"></a>

## UMetaHumanCharacterEditorSubsystem::TryGetCharacterPreviewAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 751 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryGetCharacterPreviewAssets(TNotNull<const UMetaHumanCharacter * > InCharacter,FMetaHumanCharacterPreviewAssets & OutPreviewAssets)
```

[Разбор связанной реализации](symbols-0490.md#sym-489359)

Комментарий исходника

```
Fetches editor-owned assets needed for the preview build, such as the meshes being actively
edited by the Character asset editor.

These assets are still owned by the editor and must NOT be modified by callers of this 
function.
```

<a id="sym-493699"></a>

## UMetaHumanCharacterEditorSubsystem::TryGetCharacterPreviewAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 755 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TryGetCharacterPreviewAssets(TNotNull<const UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterPreviewAssetOptions & InOptions,FMetaHumanCharacterPreviewAssets & OutPreviewAssets)
```

[Разбор связанной реализации](symbols-0490.md#sym-489360)

<a id="sym-493700"></a>

## UMetaHumanCharacterEditorSubsystem::CanBuildMetaHuman

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 764 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::CanBuildMetaHuman(TNotNull<const UMetaHumanCharacter * > InCharacter,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0490.md#sym-489362)

Комментарий исходника

```
Checks if MetaHuman character is ready for building. If the character cannot be built,
outputs the error message describing the reason why.
```

<a id="sym-493701"></a>

## UMetaHumanCharacterEditorSubsystem::CanBuildMetaHuman

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 777 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::CanBuildMetaHuman(const UMetaHumanCharacter * InCharacter,bool bInLogError=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489363)

Комментарий исходника

```
@brief Checks if MetaHuman character is ready for assembly.

If the character is not ready a message with the reason why 
can be printed in the logs using bInLogError.

@param InCharacter The character to verify
@param bInLogError Set to log an error message if the character can't be built
@return true if the character can be built and false otherwise
```

<a id="sym-493702"></a>

## UMetaHumanCharacterEditorSubsystem::BuildMetaHuman

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 788 · prototype

```
void UMetaHumanCharacterEditorSubsystem::BuildMetaHuman(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterEditorBuildParameters & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489364)

Комментарий исходника

```
@brief Assemble a MetaHuman Character.

Which type of assembly and configuration options can be set using InParams

@param InCharacter The character to be assembled. The character must be opened for edit or the build will fail
@param InParams Parameter that determine which type of build to make
```

<a id="sym-493703"></a>

## UMetaHumanCharacterEditorSubsystem::GetTranslucentClothingMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 791 · prototype

```
class:UMaterialInterface * UMetaHumanCharacterEditorSubsystem::GetTranslucentClothingMaterial() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489366)

Комментарий исходника

```
Returns the material to apply to clothing when it should be translucent
```

<a id="sym-493704"></a>

## UMetaHumanCharacterEditorSubsystem::SetClothingVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 794 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetClothingVisibilityState(TNotNull<UMetaHumanCharacter * > InCharacter,EMetaHumanClothingVisibilityState InState,bool bUpdateMaterialHiddenFaces)
```

[Разбор связанной реализации](symbols-0490.md#sym-489507)

Комментарий исходника

```
Sets the clothing visibility state on any character actor and optionally updates the body material with character data hidden face map
```

<a id="sym-493705"></a>

## UMetaHumanCharacterEditorSubsystem::GetClothingVisibilityState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 797 · prototype

```
EMetaHumanClothingVisibilityState UMetaHumanCharacterEditorSubsystem::GetClothingVisibilityState(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489509)

Комментарий исходника

```
Gets the clothing visibility state on any character actor
```

<a id="sym-493706"></a>

## UMetaHumanCharacterEditorSubsystem::IsCharacterOutfitSelected

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 802 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsCharacterOutfitSelected(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489367)

Комментарий исходника

```
Returns true when the input Character has an outfit applied in the currently active edit sesssion
```

<a id="sym-493707"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceArchetypeMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 807 · prototype

```
USkeletalMesh * UMetaHumanCharacterEditorSubsystem::GetFaceArchetypeMesh(EMetaHumanCharacterTemplateType InTemplateType,UObject * OuterForGeneratedAssets=GetTransientPackageAsObject ())
```

[Разбор связанной реализации](symbols-0490.md#sym-489465)

Комментарий исходника

```
Returns the Face Archetype Mesh for the given template type
```

<a id="sym-493708"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyArchetypeMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 812 · prototype

```
USkeletalMesh * UMetaHumanCharacterEditorSubsystem::GetBodyArchetypeMesh(EMetaHumanCharacterTemplateType InTemplateType,UObject * OuterForGeneratedAssets=GetTransientPackageAsObject ())
```

[Разбор связанной реализации](symbols-0490.md#sym-489466)

Комментарий исходника

```
Returns the Body Archetype Mesh for the given template type
```

<a id="sym-493709"></a>

## UMetaHumanCharacterEditorSubsystem::CreateCombinedFaceAndBodyMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 819 · prototype

```
USkeletalMesh * UMetaHumanCharacterEditorSubsystem::CreateCombinedFaceAndBodyMesh(TNotNull<const UMetaHumanCharacter * > InCharacter,const FString & InAssetPathAndName,const bool bOverwriteExisting=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489467)

Комментарий исходника

```
Returns combined face and body mesh for the given character.

The requirement is that the character has both face and body DNAs.
```

<a id="sym-493710"></a>

## UMetaHumanCharacterEditorSubsystem::IsTextureSynthesisEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 829 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsTextureSynthesisEnabled() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489468)

Комментарий исходника

```
Returns if the subsystem is able synthesize textures
```

<a id="sym-493711"></a>

## UMetaHumanCharacterEditorSubsystem::GetSkinTone

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 834 · prototype

```
FLinearColor UMetaHumanCharacterEditorSubsystem::GetSkinTone(const FVector2f & UV) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489419)

Комментарий исходника

```
Gets the skin tone texture color as rgb value
```

<a id="sym-493712"></a>

## UMetaHumanCharacterEditorSubsystem::GetOrCreateSkinToneTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 840 · prototype

```
TWeakObjectPtr<class UTexture2D> UMetaHumanCharacterEditorSubsystem::GetOrCreateSkinToneTexture()
```

[Разбор связанной реализации](symbols-0490.md#sym-489420)

Комментарий исходника

```
Get or create the skin tone texture suitable to be used in the skin tone picker UI
The caller is responsible for keeping a reference to the returned texture or it may be GC'ed
```

<a id="sym-493713"></a>

## UMetaHumanCharacterEditorSubsystem::EstimateSkinTone

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 847 · prototype

```
FVector2f UMetaHumanCharacterEditorSubsystem::EstimateSkinTone(const FLinearColor & InSkinTone,const int HFIndex) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489421)

Комментарий исходника

```
Estimates the skin tone UI values from an sRGB colour.
Note that the estimation will be done using the currently loaded texture synthesis model.
@param InSkinTone is assumed to be in sRGB space
```

<a id="sym-493714"></a>

## UMetaHumanCharacterEditorSubsystem::GetMaxHighFrequencyIndex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 852 · prototype

```
int32 UMetaHumanCharacterEditorSubsystem::GetMaxHighFrequencyIndex() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489422)

Комментарий исходника

```
Get the maximum value for the HF index the model supports
```

<a id="sym-493715"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceEvaluationSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 857 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyFaceEvaluationSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterFaceEvaluationSettings & InFaceEvaluationSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489445)

Комментарий исходника

```
Updates the face evaluation settings (vertex deltas and vertex geometry delta) of all the actors associated with the given character.
```

<a id="sym-493716"></a>

## UMetaHumanCharacterEditorSubsystem::CommitFaceEvaluationSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 862 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitFaceEvaluationSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterFaceEvaluationSettings & InFaceEvaluationSettings)
```

[Разбор связанной реализации](symbols-0490.md#sym-489446)

Комментарий исходника

```
Set all the face evaluation settings to the character and apply the changes to all the registered actors.
```

<a id="sym-493717"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceTextureAttributeMap

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 867 · prototype

```
const FMetaHumanFaceTextureAttributeMap & UMetaHumanCharacterEditorSubsystem::GetFaceTextureAttributeMap() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489447)

Комментарий исходника

```
Gets the texture attribute map associated with the face texture synthesizer.
```

<a id="sym-493718"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyHeadModelSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 873 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyHeadModelSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterHeadModelSettings & InHeadModelSettings,bool bIgnoreGrooms=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489448)

Комментарий исходника

```
Updates the Head Model (Eyelashes) of all the actors associated with the given character.
bIgnoreGrooms flag is used to skip groom toggling when the focus is only geometry and materials.
```

<a id="sym-493719"></a>

## UMetaHumanCharacterEditorSubsystem::CommitHeadModelSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 882 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitHeadModelSettings(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterHeadModelSettings & InHeadModelSettings)
```

[Разбор связанной реализации](symbols-0490.md#sym-489449)

Комментарий исходника

```
Set all the Head Model settings to the character and apply the changes to all the registered actors.
```

<a id="sym-493720"></a>

## UMetaHumanCharacterEditorSubsystem::ToggleEyelashesGrooms

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 887 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ToggleEyelashesGrooms(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterEyelashesProperties & InEyelashesProperties)
```

[Разбор связанной реализации](symbols-0490.md#sym-489450)

Комментарий исходника

```
Applies or removes eyelashes grooms according to properties.
```

<a id="sym-493721"></a>

## UMetaHumanCharacterEditorSubsystem::ApplySkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 892 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplySkinSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterSkinSettings & InSkinSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489452)

Комментарий исходника

```
Updates the Skin material of all the actors associated with the given character.
```

<a id="sym-493722"></a>

## UMetaHumanCharacterEditorSubsystem::CommitSkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 902 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitSkinSettings(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterSkinSettings & InSkinSettings)
```

[Разбор связанной реализации](symbols-0490.md#sym-489434)

Комментарий исходника

```
Set all the skin settings to the character and apply the changes to all registered actors.
This will synthesize textures if needed based on skin settings. This will also discard any
high resolution textures currently stored in the Character
```

<a id="sym-493723"></a>

## UMetaHumanCharacterEditorSubsystem::RequestHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 906 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RequestHighResolutionTextures(TNotNull<UMetaHumanCharacter * > InCharacter,ERequestTextureResolution InResolution)
```

[Разбор связанной реализации](symbols-0490.md#sym-489435)

<a id="sym-493724"></a>

## UMetaHumanCharacterEditorSubsystem::RequestTextureSources

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 917 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RequestTextureSources(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterTextureRequestParams & InParams=FMetaHumanCharacterTextureRequestParams ())
```

[Разбор связанной реализации](symbols-0490.md#sym-489436)

Комментарий исходника

```
@brief Request high resolution textures for the given character.

This function does nothing if there is already a pending request

@param InCharacter The character to request the textures for
@param InParams Parameters to control the request
```

<a id="sym-493725"></a>

## UMetaHumanCharacterEditorSubsystem::IsRequestingHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 922 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsRequestingHighResolutionTextures(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489438)

Комментарий исходника

```
Returns true if there is pending request for high resolution textures
```

<a id="sym-493726"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterPreviewMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 930 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateCharacterPreviewMaterial(TNotNull<UMetaHumanCharacter * > InCharacter,EMetaHumanCharacterSkinPreviewMaterial InPreviewMaterial,bool bWritePersistentState=true) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489423)

Комментарий исходника

```
Update the currently active preview material for the character.

@param bWritePersistentState  When true (default), the new preview material is written to UMetaHumanCharacter::PreviewMaterialType and the asset package
                              is marked dirty. Pass false for transient/visualization-only.
```

<a id="sym-493727"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateTranslucencyOnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 935 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateTranslucencyOnActor(TNotNull<UMetaHumanCharacter * > InCharacter,float InTranslucency)
```

[Разбор связанной реализации](symbols-0490.md#sym-489424)

Комментарий исходника

```
Update translucency on matcap material used in Import Tool, this won't work if character doesn't have matcap material applied
```

<a id="sym-493728"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateMatcapMaterialColorOnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 940 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateMatcapMaterialColorOnActor(TNotNull<UMetaHumanCharacter * > InCharacter,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0490.md#sym-489426)

Комментарий исходника

```
Update color on matcap material used in Import Tool, this won't work if character doesn't have matcap material applied
```

<a id="sym-493729"></a>

## UMetaHumanCharacterEditorSubsystem::SetGuideTexturesOnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 945 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetGuideTexturesOnActor(TNotNull<UMetaHumanCharacter * > InCharacter,bool bShowGuides)
```

[Разбор связанной реализации](symbols-0490.md#sym-489428)

Комментарий исходника

```
Set guide textures on matcap material used in Import Tool, this won't work if character doesn't have matcap material applied
```

<a id="sym-493730"></a>

## UMetaHumanCharacterEditorSubsystem::CompareFaceTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 953 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::CompareFaceTextures(const UMetaHumanCharacter * InCharacter1,const UMetaHumanCharacter * InCharacter2,int32 InPixelTolerance)
```

[Разбор связанной реализации](symbols-0490.md#sym-489374)

Комментарий исходника

```
Compare the face textures for the two supplied characters
Does NOT require the characters to have been added for edit
Returns true if face textures are identical to within the specified tolerance for each channel of each pixel, false otherwise
```

<a id="sym-493731"></a>

## UMetaHumanCharacterEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 957 · prototype

```
UMetaHumanCharacterEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FMetaHumanOnDownloadingTexturesStateChanged,TNotNull<const UMetaHumanCharacter * >)
```

Явное объявление · строки 957–957

```
Объявляет многоадресный делегат. Аргументы объявления — (FMetaHumanOnDownloadingTexturesStateChanged,TNotNull<const UMetaHumanCharacter * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-493732"></a>

## UMetaHumanCharacterEditorSubsystem::StoreSynthesizedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 965 · prototype

```
void UMetaHumanCharacterEditorSubsystem::StoreSynthesizedTextures(TNotNull<UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489430)

Комментарий исходника

```
Stores the synthesized textures in the character asset to be serialized
```

<a id="sym-493733"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateActorsSkinPreviewMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 970 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateActorsSkinPreviewMaterial(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,EMetaHumanCharacterSkinPreviewMaterial InPreviewMaterialType,const FMetaHumanCharacterSkinSettings * InSkinSettings=nullptr)
```

[Разбор связанной реализации](symbols-0490.md#sym-489431)

Комментарий исходника

```
Update the preview material for the actors corresponding to the character data
```

<a id="sym-493734"></a>

## UMetaHumanCharacterEditorSubsystem::ApplySkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 984 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplySkinSettings(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterSkinSettings & InSkinSettings,bool bInForceUseExistingTextures,const FMetaHumanCharacterSkinTextureSet & InFinalSkinTextureSet,TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & InOutSynthesizedFaceTextures,bool & bOutTexturesHaveBeenRegenerated) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489453)

Комментарий исходника

```
Updates the editing state of the Character with the given skin settings.

Compares the new skin settings to those in the Character Data to determine whether to
re-synthesize textures, etc.

If bInForceUseExistingTextures is true, this function will assume the current textures are
up to date and will not re-synthesize them even if the new skin settings don't match the 
stored settings. 

bOutTexturesHaveBeenRegenerated will be set to true if textures were re-synthesized.
```

<a id="sym-493735"></a>

## UMetaHumanCharacterEditorSubsystem::ApplySkinProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1003 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplySkinProperties(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterSkinProperties & InSkinProperties,TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & InOutSynthesizedFaceTextures,const TMap<EBodyTextureType,TObjectPtr<UTexture2D>> & InBodyTextures) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489461)

Комментарий исходника

```
Synthesizes textures and updates face state with high frequency data.

This function doesn't compare the new state to the existing state, so only call it if the
textures and HF data need updating.

@param InCharacterData the character data struct to apply the settings to
@param InSkinProperties parameters for the texture synthesis model
@param InOutSynthesizedFaceTextures synthesized textures to be updated
@param InOutBodyTextures the set of body textures to update the body material with
```

<a id="sym-493736"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateSkinTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1010 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateSkinTextures(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterSkinProperties & InSkinProperties,const FMetaHumanCharacterSkinTextureSet & InSkinTextureSet) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489454)

Комментарий исходника

```
Updates material parameters to set textures and skin tone. Needs to be called if new texture objects are being used.
```

<a id="sym-493737"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesRequestCompleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1018 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesRequestCompleted(TSharedPtr<UE::MetaHuman::FFaceHighFrequencyData> InResponse,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489439)

Комментарий исходника

```
Handles a high resolution texture response.
Stores the new textures in the character and update any live character actors
```

<a id="sym-493738"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesRequestFailed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1023 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesRequestFailed(EMetaHumanServiceRequestResult InResult,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489440)

Комментарий исходника

```
Handles a high resolution texture request failure
```

<a id="sym-493739"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesProgressUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1028 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionTexturesProgressUpdated(float InPercentage,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489441)

Комментарий исходника

```
Updates the progress of the texture download notification
```

<a id="sym-493740"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesRequestCompleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1034 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesRequestCompleted(TSharedPtr<UE::MetaHuman::FBodyHighFrequencyData> InResponse,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489442)

Комментарий исходника

```
Handles a high resolution body texture response.
Stores the new textures in the character and update any live character actors
```

<a id="sym-493741"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesRequestFailed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1039 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesRequestFailed(EMetaHumanServiceRequestResult InResult,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489443)

Комментарий исходника

```
Handles a high resolution body texture request failure
```

<a id="sym-493742"></a>

## UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesProgressUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1044 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnHighResolutionBodyTexturesProgressUpdated(float InPercentage,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489444)

Комментарий исходника

```
Updates the progress of the body texture download notification
```

<a id="sym-493743"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyEyesSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1054 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyEyesSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterEyesSettings & InEyesSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489455)

Комментарий исходника

```
Updates the editing state of the Character with the given eyes settings
```

<a id="sym-493744"></a>

## UMetaHumanCharacterEditorSubsystem::CommitEyesSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1063 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitEyesSettings(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterEyesSettings & InEyesSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489457)

Комментарий исходника

```
@brief Commits the eyes settings to the character and updates the associated actors

@param InCharacter The character in which the eyes settings are going to be committed
@param InEyesSettings the eyes settings to commit to the character
```

<a id="sym-493745"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyEyesSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1070 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyEyesSettings(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterEyesSettings & InEyesSettings)
```

[Разбор связанной реализации](symbols-0490.md#sym-489456)

Комментарий исходника

```
Utility function to apply the eyes settings in the character data and update the eyes material with the eyes settings
```

<a id="sym-493746"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyMakeupSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1080 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyMakeupSettings(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterMakeupSettings & InMakeupSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489458)

Комментарий исходника

```
Updates the editing state of the Character with the given makeup settings
```

<a id="sym-493747"></a>

## UMetaHumanCharacterEditorSubsystem::CommitMakeupSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1089 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitMakeupSettings(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterMakeupSettings & InMakeupSettings) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489460)

Комментарий исходника

```
@brief Commits the makeup settings to the character and updates the associated actors

@param InCharacter The character in which the makeup settings are going to be commited
@param InMakeupSettings the makeup settings to commit to the character
```

<a id="sym-493748"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyMakeupSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1099 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyMakeupSettings(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterMakeupSettings & InMakeupSettings)
```

[Разбор связанной реализации](symbols-0490.md#sym-489459)

Комментарий исходника

```
@brief Utility function to apply the makeup settings in the character data and update the face material with the makeup settings

@param InCharacterData Character Editor Data containing the materials to be updated
@param InMakeupSettings The makeup settings to apply to the materials
```

<a id="sym-493749"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1109 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyFaceState(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489368)

Комментарий исходника

```
Applies the given state in the MetaHuman Character Actors registered against the character.
```

<a id="sym-493750"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1117 · prototype

```
TSharedRef<const FMetaHumanCharacterIdentity::FState> UMetaHumanCharacterEditorSubsystem::GetFaceState(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489370)

Комментарий исходника

```
Provides read-only access to the current face editing state.

If edits have been made since the last call to CommitFaceState, this will be different from
Character's stored face state.
```

<a id="sym-493751"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceDnaToSkelMeshMap

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1122 · prototype

```
TSharedRef<const FDNAToSkelMeshMap> UMetaHumanCharacterEditorSubsystem::GetFaceDnaToSkelMeshMap(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489417)

Комментарий исходника

```
Provides read-only access to the FDNAToSkelMeshMap for the current face editing state.
```

<a id="sym-493752"></a>

## UMetaHumanCharacterEditorSubsystem::CopyFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1129 · prototype

```
TSharedRef<FMetaHumanCharacterIdentity::FState> UMetaHumanCharacterEditorSubsystem::CopyFaceState(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489371)

Комментарий исходника

```
Creates a copy of the current face editing state.

Same as GetFaceState, but creates a copy owned by the caller for convenience.
```

<a id="sym-493753"></a>

## UMetaHumanCharacterEditorSubsystem::CommitFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1136 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitFaceState(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489372)

Комментарий исходника

```
Commits the Face State into the Character asset in order to be serialized when the asset is saved.

Also updates the face editing state.
```

<a id="sym-493754"></a>

## UMetaHumanCharacterEditorSubsystem::CommitFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1144 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitFaceState(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489373)

Комментарий исходника

```
Commits the Face State of the given Character to be serialized. This needs to be done after after using the
sculpting or blending APIs to persist the changes
Requires the character to be added for edit using TryAddObjectToEdit
```

<a id="sym-493755"></a>

## UMetaHumanCharacterEditorSubsystem::CompareFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1152 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::CompareFaceState(const UMetaHumanCharacter * InCharacter1,const UMetaHumanCharacter * InCharacter2,float InTolerance) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489375)

Комментарий исходника

```
Evaluate the face state for each of the supplied characters, and compare the vertices and vertex normals
Requires the characters to have been added for edit using TryAddObjectToEdit
Returns true if all corresponding vertices and vertex normals are within InTolerance of each other in terms of vector norm
```

<a id="sym-493756"></a>

## UMetaHumanCharacterEditorSubsystem::OnFaceStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1160 · prototype

```
FSimpleMulticastDelegate & UMetaHumanCharacterEditorSubsystem::OnFaceStateChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489418)

Комментарий исходника

```
Returns a reference to a delegate that fires whenever the face editing state of the given character is modified.

May only be called if the Character is registered using TryAddObjectToEdit.
```

<a id="sym-493757"></a>

## UMetaHumanCharacterEditorSubsystem::AlignFaceDNAWithBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1171 · prototype

```
TSharedPtr<IDNAReader> UMetaHumanCharacterEditorSubsystem::AlignFaceDNAWithBody(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedPtr<IDNAReader> InFaceDNAReader,bool bUpdateDescendentFaceJoints=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489377)

Комментарий исходника

```
Adapts the given face DNA to fit the character's current body, returning the corrected DNA. 
Performs CopyBodyJointsToFace and UpdateFaceSkinWeightsFromBodyAndVertexNormals on the input DNA.

@param InCharacter Character whose body the DNA is being aligned to
@param InFaceDNAReader Face DNA to align
@param bUpdateDescendentFaceJoints If true, descendent face joints are updated from body joints
@return Aligned DNA, or the input DNA unchanged if alignment cannot be performed (no body or incompatible)
```

<a id="sym-493758"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1181 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedRef<IDNAReader> InFaceDNAReader,ELodUpdateOption InLodUpdateOption=ELodUpdateOption::All)
```

[Разбор связанной реализации](symbols-0490.md#sym-489378)

Комментарий исходника

```
Updates the face editing state and SkelMesh from the given DNA. Does NOT modify the DNA.

@param InCharacter Character to update face DNA for
@param InFaceDNAReader DNA to apply (must be non-null)
@param InLodUpdateOption Chooses which LODs in the SkelMesh are updated
@return true if the face mesh was successfully updated, false otherwise
```

<a id="sym-493759"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1188 · prototype

```
TSharedPtr<IDNAReader> UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedPtr<IDNAReader> InFaceDNAReader,bool & bOutUpdatedFaceMesh,ELodUpdateOption InLodUpdateOption=ELodUpdateOption::All)
```

[Разбор связанной реализации](symbols-0490.md#sym-489379)

Комментарий исходника

```
@deprecated Body-aligns and applies the DNA. Use AlignFaceDNAWithBody + ApplyFaceDNA(TSharedRef, …) instead.
The new ApplyFaceDNA does not modify the DNA, callers that need alignment should call AlignFaceDNAWithBody explicitly.
```

<a id="sym-493760"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1195 · prototype

```
TSharedPtr<IDNAReader> UMetaHumanCharacterEditorSubsystem::ApplyFaceDNA(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedPtr<IDNAReader> InFaceDNAReader,ELodUpdateOption InLodUpdateOption=ELodUpdateOption::All)
```

[Разбор связанной реализации](symbols-0490.md#sym-489380)

Комментарий исходника

```
@deprecated Body-aligns and applies the DNA. Use AlignFaceDNAWithBody + ApplyFaceDNA(TSharedRef, …) instead.
The new ApplyFaceDNA does not modify the DNA, callers that need alignment should call AlignFaceDNAWithBody explicitly.
```

<a id="sym-493761"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1200 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ImportFaceDNA(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedPtr<IDNAReader> InFaceDNAReader)
```

[Разбор связанной реализации](symbols-0490.md#sym-489385)

Комментарий исходника

```
Create a face skeletal mesh from the imported DNA.
```

<a id="sym-493762"></a>

## UMetaHumanCharacterEditorSubsystem::EnableSkeletalPostProcessing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1207 · prototype

```
void UMetaHumanCharacterEditorSubsystem::EnableSkeletalPostProcessing(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489381)

Комментарий исходника

```
Enable skeletal post-processing.
This will enable running the face and body rig and correctives.
```

<a id="sym-493763"></a>

## UMetaHumanCharacterEditorSubsystem::DisableSkeletalPostProcessing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1214 · prototype

```
void UMetaHumanCharacterEditorSubsystem::DisableSkeletalPostProcessing(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489382)

Комментарий исходника

```
Disable skeletal post-processing.
This will enable running the face and body rig and correctives.
```

<a id="sym-493764"></a>

## UMetaHumanCharacterEditorSubsystem::EnableAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1221 · prototype

```
void UMetaHumanCharacterEditorSubsystem::EnableAnimation(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489383)

Комментарий исходника

```
Enable animation.
This will connect the preview character to the invisible driving actor.
```

<a id="sym-493765"></a>

## UMetaHumanCharacterEditorSubsystem::DisableAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1228 · prototype

```
void UMetaHumanCharacterEditorSubsystem::DisableAnimation(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489384)

Комментарий исходника

```
Disable animation.
This will disconnect the preview character from the invisible driving actor.
```

<a id="sym-493766"></a>

## UMetaHumanCharacterEditorSubsystem::CommitFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1233 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitFaceDNA(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TSharedRef<class IDNAReader> InFaceDNAReader)
```

[Разбор связанной реализации](symbols-0490.md#sym-489386)

Комментарий исходника

```
Commits the Face DNA into the Character asset in order to be serialized when the asset is saved.
```

<a id="sym-493767"></a>

## UMetaHumanCharacterEditorSubsystem::ResetCharacterFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1238 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ResetCharacterFace(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489387)

Комментарий исходника

```
Reset character face.
```

<a id="sym-493768"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceGizmos

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1243 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::GetFaceGizmos(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489388)

Комментарий исходника

```
Returns the list of Face Gizmo positions from the Character's state
```

<a id="sym-493769"></a>

## UMetaHumanCharacterEditorSubsystem::SetFaceGizmoPosition

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1249 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::SetFaceGizmoPosition(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState,int32 InGizmoIndex,const FVector3f & InPosition,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0490.md#sym-489389)

Комментарий исходника

```
Sets the face gizmo to an exact position.
This function updates the character's Face mesh and returns the list of updated gizmo positions
```

<a id="sym-493770"></a>

## UMetaHumanCharacterEditorSubsystem::SetFaceGizmoRotation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1255 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::SetFaceGizmoRotation(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState,int32 InGizmoIndex,const FVector3f & InRotation,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0490.md#sym-489390)

Комментарий исходника

```
Sets the face gizmo to an exact rotation.
This function updates the character's Face mesh and returns the list of updated gizmo positions
```

<a id="sym-493771"></a>

## UMetaHumanCharacterEditorSubsystem::SetFaceGizmoScale

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1261 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::SetFaceGizmoScale(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState,int32 InGizmoIndex,float InScale,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0490.md#sym-489391)

Комментарий исходника

```
Scales the given gizmo.
This function updates the character's Face mesh and returns the list of updated gizmo positions
```

<a id="sym-493772"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceLandmarks

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1266 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::GetFaceLandmarks(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489392)

Комментарий исходника

```
Returns the list of Face Landmark positions from the Character's state
```

<a id="sym-493773"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceLandmarks

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1277 · prototype

```
void UMetaHumanCharacterEditorSubsystem::GetFaceLandmarks(const UMetaHumanCharacter * InCharacter,TArray<FVector> & OutFaceLandmarks) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489393)

Комментарий исходника

```
@brief Gets the positions of the face landmarks for a given character.

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to obtain the landmarks for
@param OutFaceLandmarks the list with the face landmarks positions
```

<a id="sym-493774"></a>

## UMetaHumanCharacterEditorSubsystem::TranslateFaceLandmark

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1283 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::TranslateFaceLandmark(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterIdentity::FState> InState,int32 InLandmarkIndex,const FVector3f & InDelta,bool bInTranslateSymmetrically)
```

[Разбор связанной реализации](symbols-0490.md#sym-489395)

Комментарий исходника

```
Translates the given landmark by a delta.
This function updates the character's Face mesh and returns the list of updated landmark positions
```

<a id="sym-493775"></a>

## UMetaHumanCharacterEditorSubsystem::TranslateFaceLandmarks

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1297 · prototype

```
void UMetaHumanCharacterEditorSubsystem::TranslateFaceLandmarks(const UMetaHumanCharacter * InCharacter,const TArray<int32> & InLandmarkIndices,const TArray<FVector> & InDeltas)
```

[Разбор связанной реализации](symbols-0490.md#sym-489396)

Комментарий исходника

```
@brief Translates the face landmarks by the given deltas

Requires the character to be added for edit using TryAddObjectToEdit
The number of landmark indices and deltas must match


@param InCharacter the character to translate the landmarks for
@param InLandmarkIndices The index of each landmark to be translated
@param InDeltas the list of translation deltas to apply to each landmark
```

<a id="sym-493776"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1308 · prototype

```
void UMetaHumanCharacterEditorSubsystem::GetFaceModelCoefficients(const UMetaHumanCharacter * InCharacter,TArray<float> & OutCoefficients) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489397)

Комментарий исходника

```
@brief Gets the coefficients of the underlying face model for the given character.

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to obtain the coefficients for
@param OutCoefficients The coefficients array to fill
```

<a id="sym-493777"></a>

## UMetaHumanCharacterEditorSubsystem::SetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1319 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetFaceModelCoefficients(const UMetaHumanCharacter * InCharacter,const TArray<float> & InCoefficients)
```

[Разбор связанной реализации](symbols-0490.md#sym-489398)

Комментарий исходника

```
@brief Sets the coefficients of the underlying face model for the given character.

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to update
@param InCoefficients The coefficients to apply
```

<a id="sym-493778"></a>

## UMetaHumanCharacterEditorSubsystem::SelectFaceVertex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1324 · prototype

```
int32 UMetaHumanCharacterEditorSubsystem::SelectFaceVertex(TNotNull<const UMetaHumanCharacter * > InCharacter,const FRay & InRay,FVector & OutHitVertex,FVector & OutHitNormal)
```

[Разбор связанной реализации](symbols-0490.md#sym-489399)

Комментарий исходника

```
Selects a vertex on the face by intersecting the ray with the current face mesh.
```

<a id="sym-493779"></a>

## UMetaHumanCharacterEditorSubsystem::AddFaceLandmark

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1329 · prototype

```
void UMetaHumanCharacterEditorSubsystem::AddFaceLandmark(TNotNull<const UMetaHumanCharacter * > InCharacter,int32 InMeshVertexIndex)
```

[Разбор связанной реализации](symbols-0490.md#sym-489400)

Комментарий исходника

```
Adds additional custom landmark manipulator on a given mesh surface point.
```

<a id="sym-493780"></a>

## UMetaHumanCharacterEditorSubsystem::RemoveFaceLandmark

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1334 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RemoveFaceLandmark(TNotNull<const UMetaHumanCharacter * > InCharacter,int32 InLandmarkIndex)
```

[Разбор связанной реализации](symbols-0490.md#sym-489401)

Комментарий исходника

```
Removes selected landmark manipulator.
```

<a id="sym-493781"></a>

## UMetaHumanCharacterEditorSubsystem::BlendFaceRegion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1339 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::BlendFaceRegion(TNotNull<const UMetaHumanCharacter * > InCharacter,int32 InRegionIndex,const TSharedPtr<const FMetaHumanCharacterIdentity::FState> & InStartState,const TArray<TSharedPtr<const FMetaHumanCharacterIdentity::FState>> & InPresetStates,TConstArrayView<float> InPresetWeights,EBlendOptions InBlendOptions,bool bInBlendSymmetrically)
```

[Разбор связанной реализации](symbols-0490.md#sym-489402)

Комментарий исходника

```
Blends Face region though preset states.
```

<a id="sym-493782"></a>

## UMetaHumanCharacterEditorSubsystem::AutoRigFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1345 · prototype

```
void UMetaHumanCharacterEditorSubsystem::AutoRigFace(TNotNull<UMetaHumanCharacter * > InCharacter,const UE::MetaHuman::ERigType InRigType)
```

[Разбор связанной реализации](symbols-0490.md#sym-489405)

Комментарий исходника

```
Method which handles calls to AutoRigService.
```

<a id="sym-493783"></a>

## UMetaHumanCharacterEditorSubsystem::RequestAutoRigging

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1356 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RequestAutoRigging(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterAutoRiggingRequestParams & InParams=FMetaHumanCharacterAutoRiggingRequestParams ())
```

[Разбор связанной реализации](symbols-0490.md#sym-489406)

Комментарий исходника

```
@brief Make a request to auto-rig a character

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to be auto-rigged
@param InParams Parameters to control the auto-rigging process
```

<a id="sym-493784"></a>

## UMetaHumanCharacterEditorSubsystem::RemoveFaceRig

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1365 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RemoveFaceRig(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489403)

Комментарий исходника

```
Remove the face rig from InCharacter, reverting the face mesh back to the
archetype DNA and unregistering any morph targets.

@param InCharacter Character to remove the face rig from. No-op if null.
```

<a id="sym-493785"></a>

## UMetaHumanCharacterEditorSubsystem::RemoveBodyRig

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1370 · prototype

```
void UMetaHumanCharacterEditorSubsystem::RemoveBodyRig(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489404)

Комментарий исходника

```
Remove the body rig from InCharacter
```

<a id="sym-493786"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateEyelashesVariantFromProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1375 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateEyelashesVariantFromProperties(TSharedRef<FMetaHumanCharacterIdentity::FState> InOutFaceState,const FMetaHumanCharacterEyelashesProperties & InEyelashesProperties) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489413)

Комментарий исходника

```
Utility function that sets the eyelashes variant to the input state based on the eyelashes type property
```

<a id="sym-493787"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateTeethVariantFromProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1381 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateTeethVariantFromProperties(TSharedRef<FMetaHumanCharacterIdentity::FState> InOutFaceState,const FMetaHumanCharacterTeethProperties & InTeethProperties,bool bInUseExpressions=true) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489414)

Комментарий исходника

```
Utility function that sets the teeth variant to the input state based on the teeth type property
Also allows the user to turn off the (teeth) expressions at the end of using the tool
```

<a id="sym-493788"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateHFVariantFromSkinProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1386 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateHFVariantFromSkinProperties(TSharedRef<FMetaHumanCharacterIdentity::FState> InOutFaceState,const FMetaHumanCharacterSkinProperties & InSkinProperties) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489416)

Комментарий исходника

```
Utility function that sets the high frequency variant to the input state based on the skin texture property
```

<a id="sym-493789"></a>

## UMetaHumanCharacterEditorSubsystem::IsAutoRiggingFace

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1391 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsAutoRiggingFace(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489408)

Комментарий исходника

```
Returns true if there is an active request to auto rig the face of the given character
```

<a id="sym-493790"></a>

## UMetaHumanCharacterEditorSubsystem::GetRiggingState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1396 · prototype

```
EMetaHumanCharacterRigState UMetaHumanCharacterEditorSubsystem::GetRiggingState(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489361)

Комментарий исходника

```
Get the rigging state for the supplied character
```

<a id="sym-493791"></a>

## UMetaHumanCharacterEditorSubsystem::FitStateToTargetVertices

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1403 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitStateToTargetVertices(TNotNull<UMetaHumanCharacter * > InCharacter,const TMap<EHeadFitToTargetMeshes,TArray<FVector3f>> & InTargetVertices,const FFitToTargetOptions & InFitToTargetOptions)
```

[Разбор связанной реализации](symbols-0490.md#sym-489542)

Комментарий исходника

```
Fit the state to the supplied target vertices, which will use whatever part(s) the user has supplied to fit the model
EHeadFitToTargetMeshes::Head vertices must always be supplied in the InTargetVertices, using the supplied fitting options.
Returns true if successful, false otherwise
```

<a id="sym-493792"></a>

## UMetaHumanCharacterEditorSubsystem::FitStateToTargetVertices

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1415 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitStateToTargetVertices(UMetaHumanCharacter * InCharacter,const FMetaHumanCharacterFitToVerticesParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489543)

Комментарий исходника

```
@brief Fit the character to the supplied vertices.

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to be fitted
@param InParams Parameters to control the fitting process as well as the meshes
@return true if successful, false otherwise
```

<a id="sym-493793"></a>

## UMetaHumanCharacterEditorSubsystem::FitToFaceDna

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1420 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitToFaceDna(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedRef<class IDNAReader> InFaceDna,const FFitToTargetOptions & InFitToTargetOptions)
```

[Разбор связанной реализации](symbols-0490.md#sym-489541)

Комментарий исходника

```
Fit the state to the supplied face DNA, using the supplied fitting options. Returns true if successful, false otherwise
```

<a id="sym-493794"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromIdentity

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1425 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromIdentity(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TNotNull<const class UMetaHumanIdentity * > InMetaHumanIdentity,const FImportFromIdentityParams & InImportParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489548)

Комментарий исходника

```
Fits the Character face state to the conformed mesh of the input Identity asset
```

<a id="sym-493795"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromIdentity

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1437 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromIdentity(UMetaHumanCharacter * InMetaHumanCharacter,const class UMetaHumanIdentity * InMetaHumanIdentity,const FImportFromIdentityParams & InImportParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489550)

Комментарий исходника

```
Fits the Character face state to the conformed mesh of the input Identity asset.
Suitable for use from Python and Blueprints.

@param InMetaHumanCharacter  The character to import into
@param InMetaHumanIdentity   The MetaHuman Identity asset to import from
@param InImportParams        Options controlling the import
@return EImportErrorCode::Success on success, otherwise an error code describing the failure
```

<a id="sym-493796"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromFaceDna

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1442 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromFaceDna(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TSharedRef<class IDNAReader> InFaceDna,const FImportFromDNAParams & InImportParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489546)

Комментарий исходника

```
Either fits the Character face state to the input face DNA, or imports the DNA as-is, depending on options
```

<a id="sym-493797"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromFaceDna

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1455 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromFaceDna(UMetaHumanCharacter * InCharacter,const FString & InDNAFilePath,const FImportFromDNAParams & InImportParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489547)

Комментарий исходника

```
@brief Either fits the Character face state to the input face DNA, or imports the DNA as-is, depending on options

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to import the DNA to
@param InDNAFilePath Path to the DNA file to be imported
@param InImportParams Options for how to perform the import operation
@return code indicating success or failure
```

<a id="sym-493798"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromTemplate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1474 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromTemplate(UMetaHumanCharacter * InCharacter,UObject * InTemplateMesh,UObject * InTemplateLeftEyeMesh,UObject * InTemplateRightEyeMesh,UObject * InTemplateTeethMesh,const FImportFromTemplateParams & InImportParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489551)

Комментарий исходника

```
@brief Fits the Character face state to the conformed mesh of the input asset, which must be a SkelMesh or Static Mesh which has the correct number of vertices.

In addition, the user can (optionally) in the case of a StaticMesh pass in up to three additional meshes for left eye, right eye and teeth, which if not
null will be used in the fitting. Note that for the StaticMesh, if the extra meshes are present, they will be used and the flags in the import options will be ignored. 
Eye and Teeth meshes must contain the correct number of vertices for a MetaHuman.

@param InCharacter The character to import the template mesh(es) to
@param InTemplateMesh The head mesh (either StaticMesh or SkelMesh) which much match the topology of a MetaHuman head mesh
@param InTemplateLeftEyeMesh If not nullptr, must be a StaticMesh for the left eye which much match the topology of a MetaHuman left eye mesh
@param InTemplateRightEyeMesh If not nullptr, must be a StaticMesh for the right eye which much match the topology of a MetaHuman right eye mesh
@param InTemplateTeethMesh If not nullptr, must be a StaticMesh for the teeth which much match the topology of a MetaHuman teeth mesh
@param InImportParams the parameters used during the fitting process
@return code indicating success or failure
```

<a id="sym-493799"></a>

## UMetaHumanCharacterEditorSubsystem::InitializeFromPreset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1481 · prototype

```
void UMetaHumanCharacterEditorSubsystem::InitializeFromPreset(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TNotNull<const UMetaHumanCharacter * > InPresetCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489552)

Комментарий исходника

```
Initializes metahuman character using selected preset character.
```

<a id="sym-493800"></a>

## UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceRequestCompleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1487 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceRequestCompleted(const UE::MetaHuman::FAutorigResponse & InResponse,TObjectKey<UMetaHumanCharacter> InCharacterKey,const UE::MetaHuman::ERigType InRigType)
```

[Разбор связанной реализации](symbols-0490.md#sym-489409)

Комментарий исходника

```
Called when an AutoRigging request completes
```

<a id="sym-493801"></a>

## UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceRequestFailed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1492 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceRequestFailed(EMetaHumanServiceRequestResult InResult,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489411)

Комментарий исходника

```
Handles a high resolution texture request failure
```

<a id="sym-493802"></a>

## UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceProgressUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1497 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnAutoRigFaceProgressUpdated(float InPercentage,TObjectKey<UMetaHumanCharacter> InCharacterKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489410)

Комментарий исходника

```
Updates the progress of an AutoRigging request
```

<a id="sym-493803"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1504 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyFaceState(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TSharedRef<FMetaHumanCharacterIdentity::FState> InState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489369)

Комментарий исходника

```
Sets the given face state on the Character Data.

Note that this function takes ownership of InState, unlike the public overload that takes a copy of it.
```

<a id="sym-493804"></a>

## UMetaHumanCharacterEditorSubsystem::ApplySkinPropertiesToFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1507 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplySkinPropertiesToFaceState(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterSkinProperties & InSkinProperties) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489415)

Комментарий исходника

```
Updates the face editing state from the given skin properties
```

<a id="sym-493805"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyEyelashesAndTeethPropertiesToFaceState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1510 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyEyelashesAndTeethPropertiesToFaceState(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanCharacterEyelashesProperties & InEyelashesProperties,const FMetaHumanCharacterTeethProperties & InTeethProperties,bool bInUpdateEyelashes,bool bInUpdateTeeth,ELodUpdateOption InUpdateOption) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489412)

Комментарий исходника

```
Updates the face editing state from the given eyelashes and teeth properties
```

<a id="sym-493806"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateFaceMeshInternal

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1518 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateFaceMeshInternal(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanRigEvaluatedState & InVerticesAndNormals,ELodUpdateOption InUpdateOption)
```

[Разбор связанной реализации](symbols-0490.md#sym-489462)

Комментарий исходника

```
Updates the Face Mesh of the Character using state stored in the actor and the given vertices and vertex normals
This function does not evaluate the model and purely updates the skeletal mesh. It is the caller
responsibility to call Evaluate and obtain the vertices and normals to pass to this function.
```

<a id="sym-493807"></a>

## UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1523 · prototype

```
void UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBody(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const TArray<FVector3f> & InTeethVertices,const TArray<FVector3f> & InLeftEyeVertices,const TArray<FVector3f> & InRightEyeVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489571)

Комментарий исходника

```
Core implementation shared by both FitFaceStateFromBody overloads.
 Drives the head from the body vertices, then fits any supplied teeth/eye
 vertex arrays into the bind frame and calls FitToTarget.
```

<a id="sym-493808"></a>

## UMetaHumanCharacterEditorSubsystem::GetDataForConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1531 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetDataForConforming(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TNotNull<UObject * > InTemplateMesh,UObject * InTemplateLeftEyeMesh,UObject * InTemplateRightEyeMesh,UObject * InTemplateTeethMesh,const FImportFromTemplateParams & InImportParams,TMap<EHeadFitToTargetMeshes,TArray<FVector3f>> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489553)

Комментарий исходника

```
Get the data for performing import from template mesh
```

<a id="sym-493809"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1552 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyBodyState(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InState,EBodyMeshUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-0490.md#sym-489472)

Комментарий исходника

```
Applies the given custom body state to MetaHuman Character Actors registered against the character.
Evaluates the state and updates the body mesh, updates the character's body mesh state using the state stored in the character

The subsystem takes a copy of the passed-in state and uses the copy, so InState will not be modified.
```

<a id="sym-493810"></a>

## UMetaHumanCharacterEditorSubsystem::CommitBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1558 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitBodyState(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InState,EBodyMeshUpdateMode InUpdateMode=EBodyMeshUpdateMode::Full)
```

[Разбор связанной реализации](symbols-0490.md#sym-489474)

Комментарий исходника

```
Commits the Body State into the Character asset in order to be serialized when the asset is saved.
If there are live Character actors registered against the subsystem, also update their face state.
```

<a id="sym-493811"></a>

## UMetaHumanCharacterEditorSubsystem::CompareBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1566 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::CompareBodyState(const UMetaHumanCharacter * InCharacter1,const UMetaHumanCharacter * InCharacter2,float InTolerance) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489376)

Комментарий исходника

```
Evaluate the body state for each of the supplied characters, and compare the vertices and vertex normals
Requires the characters to have been added for edit using TryAddObjectToEdit
Returns true if all corresponding vertices and vertex normals are within InTolerance of each other in terms of vector norm
```

<a id="sym-493812"></a>

## UMetaHumanCharacterEditorSubsystem::CommitBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1574 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitBodyState(UMetaHumanCharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489475)

Комментарий исходника

```
Commits the Body State of the given Character to be serialized. This needs to be done after after using the
sculpting or blending APIs to persist the changes
Requires the character to be added for edit using TryAddObjectToEdit
```

<a id="sym-493813"></a>

## UMetaHumanCharacterEditorSubsystem::OnBodyStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1581 · prototype

```
FSimpleMulticastDelegate & UMetaHumanCharacterEditorSubsystem::OnBodyStateChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489476)

Комментарий исходника

```
Returns a reference to a delegate that fires whenever the body editing state of the given character is modified.

May only be called if the Character is registered using TryAddObjectToEdit.
```

<a id="sym-493814"></a>

## UMetaHumanCharacterEditorSubsystem::OnTargetMeshKeyPointsChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1589 · prototype

```
FSimpleMulticastDelegate & UMetaHumanCharacterEditorSubsystem::OnTargetMeshKeyPointsChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489477)

Комментарий исходника

```
Returns a reference to a delegate that fires whenever the target-mesh keypoints collection on
the given character is modified including undo/redo of keypoint changes.

May only be called if the Character is registered using TryAddObjectToEdit.
```

<a id="sym-493815"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1597 · prototype

```
TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> UMetaHumanCharacterEditorSubsystem::GetBodyState(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489478)

Комментарий исходника

```
Provides read-only access to the current body editing state.

If edits have been made since the last call to CommitBodyState, this will be different from
Character's stored body state.
```

<a id="sym-493816"></a>

## UMetaHumanCharacterEditorSubsystem::CopyBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1604 · prototype

```
TSharedRef<FMetaHumanCharacterBodyIdentity::FState> UMetaHumanCharacterEditorSubsystem::CopyBodyState(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489479)

Комментарий исходника

```
Creates a copy of the current body editing state.

Same as GetBodyState, but creates a copy owned by the caller for convenience.
```

<a id="sym-493817"></a>

## UMetaHumanCharacterEditorSubsystem::SetToTargetPosedState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1611 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::SetToTargetPosedState(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489480)

Комментарий исходника

```
Sets the character state to the character's posed state 

Used to restore a character's posed state if one has been stored during import for the target mesh key
```

<a id="sym-493818"></a>

## UMetaHumanCharacterEditorSubsystem::SetBodyGlobalDeltaScale

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1618 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetBodyGlobalDeltaScale(TNotNull<UMetaHumanCharacter * > InCharacter,float InBodyGlobalDelta) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489481)

Комментарий исходника

```
Sets the body vertex and joint global delta scale
```

<a id="sym-493819"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyGlobalDeltaScale

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1623 · prototype

```
float UMetaHumanCharacterEditorSubsystem::GetBodyGlobalDeltaScale(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489482)

Комментарий исходника

```
Gets the body vertex and joint global delta scale
```

<a id="sym-493820"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyBodyDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1628 · prototype

```
TSharedPtr<IDNAReader> UMetaHumanCharacterEditorSubsystem::ApplyBodyDNA(TNotNull<const UMetaHumanCharacter * > InCharacter,TSharedRef<IDNAReader> InBodyDNAReader,bool bImportMesh=true)
```

[Разбор связанной реализации](symbols-0490.md#sym-489483)

Комментарий исходника

```
Updates the body editing state with the given DNA. Optionally importing the mesh from DNA via interchange
```

<a id="sym-493821"></a>

## UMetaHumanCharacterEditorSubsystem::CommitBodyDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1634 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitBodyDNA(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TSharedRef<class IDNAReader> InBodyDNAReader,bool bFixedBodyType=true)
```

[Разбор связанной реализации](symbols-0490.md#sym-489484)

Комментарий исходника

```
Commits the Body DNA into the Character asset in order to be serialized when the asset is saved,
Sets the Character as having a fixed body type with bFixedBodyType. Fixed types import the mesh from DNA via interchange
```

<a id="sym-493822"></a>

## UMetaHumanCharacterEditorSubsystem::ParametricFitToDnaBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1639 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ParametricFitToDnaBody(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489485)

Комментарий исходника

```
Fits the Character body state to the fixed body DNA
```

<a id="sym-493823"></a>

## UMetaHumanCharacterEditorSubsystem::ParametricFitToCompatibilityBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1644 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ParametricFitToCompatibilityBody(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489486)

Комментарий исходника

```
Fits the Character body state to the current fixed compatibility body
```

<a id="sym-493824"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromBodyDna

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1651 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromBodyDna(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TSharedRef<class IDNAReader> InBodyDna,const FImportBodyFromDNAParams & InImportOptions)
```

[Разбор связанной реализации](symbols-0490.md#sym-489487)

Комментарий исходника

```
Either fits the Character body state to the input body DNA, or imports the DNA as-is, depending on options
```

<a id="sym-493825"></a>

## UMetaHumanCharacterEditorSubsystem::ImportFromBodyTemplate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1662 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportFromBodyTemplate(UMetaHumanCharacter * InMetaHumanCharacter,UObject * InTemplateMesh,EMetaHumanCharacterBodyFitOptions InBodyFitOptions)
```

[Разбор связанной реализации](symbols-0490.md#sym-489488)

Комментарий исходника

```
@brief Fits the Character body state to the conformed mesh of the input asset, which must be a SkelMesh or Static Mesh which has the correct number of vertices.
	 
@param InMetaHumanCharacter The character to import the body template mesh to
@param InTemplateMesh The mesh (either StaticMesh or SkelMesh) which much match the topology of a MetaHuman body or combined head and body mesh
@param InBodyFitOptions the fitting options used during the fitting process
@return code indicating success or failure
```

<a id="sym-493826"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1668 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming(UMetaHumanCharacter * InMetaHumanCharacter,UObject * InBodyTemplateMesh,UObject * InHeadTemplateMesh,bool bInMatchVerticesByUVs,TArray<FVector3f> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489566)

Комментарий исходника

```
Get the mesh for performing import from body template
```

<a id="sym-493827"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1682 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming(UMetaHumanCharacter * InMetaHumanCharacter,UObject * InBodyTemplateMesh,UObject * InHeadTemplateMesh,bool bInMatchVerticesByUVs,TArray<FVector> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489555)

Комментарий исходника

```
@brief Blueprint exposed version of the GetMeshForBodyConforming function

@param InMetaHumanCharacter The character to import the body template mesh to
@param InBodyTemplateMesh The mesh (either StaticMesh or SkelMesh) which much match the topology of a MetaHuman body or combined head and body mesh	 
@param InHeadTemplateMesh The mesh (either StaticMesh or SkelMesh) which much match the topology of a MetaHuman head mesh
@param bInMatchVerticesByUVs flag which if set to true uses UV matching to match the vertices, otherwise requires exactly matching SkelMesh
@param OutVertices On completion contains the body mesh vertices
@return code indicating success or failure
```

<a id="sym-493828"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConformingFromTemplate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1685 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConformingFromTemplate(UMetaHumanCharacter * InMetaHumanCharacter,UObject * InBodyTemplateMesh,UObject * InHeadTemplateMesh,bool bInMatchVerticesByUVs,TArray<FVector3f> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489592)

<a id="sym-493829"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1691 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConforming(UMetaHumanCharacter * InMetaHumanCharacter,TSharedRef<IDNAReader> BodyDNA,TSharedPtr<IDNAReader> HeadDNA,TArray<FVector3f> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489558)

Комментарий исходника

```
Get the mesh for performing import from body template
```

<a id="sym-493830"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConformingFromDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1703 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetMeshForBodyConformingFromDNA(UMetaHumanCharacter * InMetaHumanCharacter,const FString & InBodyDnaFilePath,const FString & InHeadDnaFilePath,TArray<FVector3f> & OutVertices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489557)

Комментарий исходника

```
Get the body mesh vertices for conforming, from DNA file paths.

@param InMetaHumanCharacter  The character to conform
@param InBodyDnaFilePath     Absolute file path to the body DNA file
@param InHeadDnaFilePath     Absolute file path to the head DNA file (optional, pass empty string to omit)
@param OutVertices           On success, contains the body mesh vertices
@return EImportErrorCode::Success on success, otherwise an error code describing the failure
```

<a id="sym-493831"></a>

## UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1708 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming(USkeletalMesh * InTemplateMesh,TArray<FVector3f> & OutJointWorldTranslations,TArray<FVector3f> & OutJointRotations)
```

[Разбор связанной реализации](symbols-0490.md#sym-489565)

Комментарий исходника

```
Get the joints for performing import from body template
```

<a id="sym-493832"></a>

## UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1720 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming(USkeletalMesh * InTemplateMesh,TArray<FVector> & OutJointWorldTranslations,TArray<FVector> & OutJointRotations)
```

[Разбор связанной реализации](symbols-0490.md#sym-489561)

Комментарий исходника

```
@brief Blueprint exposed version of the GetJointsForBodyConforming function

@param InTemplateMesh The mesh to be conformed which much match the topology of a MetaHuman body or combined head and body mesh
@param OutJointWorldTranslations On completion contains the body joint world translations
@param OutJointRotations On completion contains the body joint rotations
@return code indicating success or failure
```

<a id="sym-493833"></a>

## UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConformingFromTemplate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1723 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConformingFromTemplate(USkeletalMesh * InTemplateMesh,TArray<FVector3f> & OutJointWorldTranslations,TArray<FVector3f> & OutJointRotations)
```

[Разбор связанной реализации](symbols-0490.md#sym-489593)

<a id="sym-493834"></a>

## UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1729 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConforming(TSharedRef<IDNAReader> BodyDNA,TArray<FVector3f> & OutJointWorldTranslations,TArray<FVector3f> & OutJointRotations)
```

[Разбор связанной реализации](symbols-0490.md#sym-489560)

Комментарий исходника

```
Get the joints for performing import from body template
```

<a id="sym-493835"></a>

## UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConformingFromDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1741 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::GetJointsForBodyConformingFromDNA(const FString & InBodyDnaFilePath,TArray<FVector3f> & OutJointWorldTranslations,TArray<FVector3f> & OutJointRotations)
```

[Разбор связанной реализации](symbols-0490.md#sym-489564)

Комментарий исходника

```
Get the body joint data for conforming, from a DNA file path.
Suitable for use from Python and Blueprints.

@param InBodyDnaFilePath             Absolute file path to the body DNA file
@param OutJointWorldTranslations     On success, contains the body joint world translations
@param OutJointRotations             On success, contains the body joint rotations
@return EImportErrorCode::Success on success, otherwise an error code describing the failure
```

<a id="sym-493836"></a>

## UMetaHumanCharacterEditorSubsystem::ConformBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1744 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ConformBody(UMetaHumanCharacter * InMetaHumanCharacter,const TArray<FVector3f> & InVertices,const TArray<FVector3f> & InJointRotations,bool bTargetIsInAPose,bool bEstimateJointsFromMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489567)

Комментарий исходника

```
Conforms the body mesh to target parameters
```

<a id="sym-493837"></a>

## UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethTemplate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1757 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethTemplate(UMetaHumanCharacter * InMetaHumanCharacter,UObject * InTeethMesh,UObject * InLeftEyeMesh,UObject * InRightEyeMesh,bool bInMatchVerticesByUVs)
```

[Разбор связанной реализации](symbols-0490.md#sym-489568)

Комментарий исходника

```
Updates the face state to fit the current body state, and optionally re-fits teeth and/or eyes
using vertices extracted from the supplied template mesh objects. Call this after ConformBody.
@param InMetaHumanCharacter  The character whose face state will be updated.
@param InTeethMesh           Optional static or skeletal mesh in MetaHuman teeth topology. Pass null to skip.
@param InLeftEyeMesh         Optional static or skeletal mesh in MetaHuman left eye topology. Pass null to skip.
@param InRightEyeMesh        Optional static or skeletal mesh in MetaHuman right eye topology. Pass null to skip.
@param bInMatchVerticesByUVs When true, use UV correspondence to map template vertices to the DNA archetype order.
@return true if the face state was successfully updated.
```

<a id="sym-493838"></a>

## UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1772 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethDNA(UMetaHumanCharacter * InMetaHumanCharacter,TSharedRef<class IDNAReader> InFaceDna)
```

[Разбор связанной реализации](symbols-0490.md#sym-489569)

Комментарий исходника

```
Updates the face state to fit the current body state, then re-fits teeth and eyes using
vertex positions read directly from a face DNA reader. The head shape is driven by the body,
not the DNA — only teeth (mesh index 1), left eye (3), and right eye (4) are taken from the DNA.
Call this after ConformBody.
@param InMetaHumanCharacter  The character whose face state will be updated.
@param InFaceDna             DNA reader to extract teeth and eye vertices from.
@return true if the face state was successfully updated.
```

<a id="sym-493839"></a>

## UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1784 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitFaceStateFromBodyWithEyesTeethDNA(UMetaHumanCharacter * InMetaHumanCharacter,const FString & InFaceDnaFilePath)
```

[Разбор связанной реализации](symbols-0490.md#sym-489570)

Комментарий исходника

```
Updates the face state to fit the current body state, then re-fits teeth and eyes using
vertex positions read from a face DNA file. The head shape is driven by the body,
not the DNA — only teeth (mesh index 1), left eye (3), and right eye (4) are taken from the DNA.
Call this after ConformBody.
@param InMetaHumanCharacter  The character whose face state will be updated.
@param InFaceDnaFilePath     Path to the face DNA file to extract teeth and eye vertices from.
@return true if the face state was successfully updated.
```

<a id="sym-493840"></a>

## UMetaHumanCharacterEditorSubsystem::ConformTargetMeshesAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1787 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ConformTargetMeshesAsync(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FConformTargetParams & InConformTargetParams,bool bBlocking=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489572)

Комментарий исходника

```
Conforms the body and head meshes to target meshes
```

<a id="sym-493841"></a>

## UMetaHumanCharacterEditorSubsystem::GetMeshDataForConforming

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1797 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::GetMeshDataForConforming(UObject * InMesh,TArray<FVector3f> & OutVertices,TArray<int32> & OutTriangleIndices)
```

[Разбор связанной реализации](symbols-0490.md#sym-489590)

Комментарий исходника

```
Extract topology vertices and triangle indices from a static or skeletal mesh.
Uses the MeshDescription to return the same data that the interactive conform tool uses internally.
@param InMesh The source mesh (UStaticMesh or USkeletalMesh)
@param OutVertices Topology vertex positions
@param OutTriangleIndices Triangle indices (3 per triangle, referencing OutVertices)
@return true if extraction succeeded
```

<a id="sym-493842"></a>

## UMetaHumanCharacterEditorSubsystem::ConformToTargetMeshes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1811 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ConformToTargetMeshes(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FConformTargetParams & InConformTargetParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489588)

Комментарий исходника

```
Synchronously conforms the body and head meshes to target parameters.
Python/Blueprint-friendly wrapper around ConformTargetMeshesAsync that
runs with bBlocking=true and returns the solver result.
@param InMetaHumanCharacter The character to conform. Must be open for editing.
@param InTargetMeshKey Identifies which target mesh slot (body / head / combined) the
                      conform applies to. Used as the per-mesh key for target-pose state
                      storage so successive conforms against different meshes don't
                      overwrite each other.
@param InConformTargetParams Solver inputs: target mesh data, keypoints, face tracking, solver settings.
@return true if the conform solver succeeded; false on invalid input or solve failure.
```

<a id="sym-493843"></a>

## UMetaHumanCharacterEditorSubsystem::TrackFaceLandmarksFromImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1825 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::TrackFaceLandmarksFromImage(const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,TMap<FString,FTrackingPoints> & OutCurveTrackingPoints)
```

[Разбор связанной реализации](symbols-0490.md#sym-489589)

Комментарий исходника

```
Run face landmark detection on an image and return tracking contour curves.
Use with a front-facing portrait of the target mesh — typically a SceneCapture2D
render. The first call after editor start synchronously loads the face contour
tracker NNE models (the default tracker asset), so it can take several seconds;
subsequent calls hit the cached models and are fast.
@param InImageData Raw pixel data (BGRA8); length must equal InWidth * InHeight.
@param InWidth Image width in pixels.
@param InHeight Image height in pixels.
@param OutCurveTrackingPoints Named contour curves (2D points in image space).
@return true if any landmarks were detected; false on invalid input, model load failure, or no face found.
```

<a id="sym-493844"></a>

## UMetaHumanCharacterEditorSubsystem::AlignToTargetMeshesAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1828 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::AlignToTargetMeshesAsync(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FConformTargetParams & InConformTargetParams,bool bBlocking=false)
```

[Разбор связанной реализации](symbols-0490.md#sym-489575)

Комментарий исходника

```
Rigidly aligns the character state to the target meshes
```

<a id="sym-493845"></a>

## UMetaHumanCharacterEditorSubsystem::CommitPosedStateAsAPose

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1833 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitPosedStateAsAPose(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey)
```

[Разбор связанной реализации](symbols-0490.md#sym-489578)

Комментарий исходника

```
After conforming body state in pose, finalizes body and face states by evaluating solved body state in MetaHuman A Pose, and updating face state from it.
```

<a id="sym-493846"></a>

## UMetaHumanCharacterEditorSubsystem::AlignToTargetMeshes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1839 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::AlignToTargetMeshes(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FConformTargetParams & InConformTargetParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489591)

Комментарий исходника

```
Synchronously aligns tthe body and head meshes to target meshes 
Python/Blueprint-friendly wrapper that calls AlignToTargetMeshesAsync in blocking mode.
```

<a id="sym-493847"></a>

## UMetaHumanCharacterEditorSubsystem::IsAsyncConformPending

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1842 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsAsyncConformPending(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489579)

Комментарий исходника

```
Returns if Async Conform process is pending
```

<a id="sym-493848"></a>

## UMetaHumanCharacterEditorSubsystem::IsBodyStateMatchingTargetPosedState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1845 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsBodyStateMatchingTargetPosedState(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489580)

Комментарий исходника

```
Returns if the body state is currently matching the target posed state for the given target mesh key
```

<a id="sym-493849"></a>

## UMetaHumanCharacterEditorSubsystem::OnAsyncMeshConformIteration

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1852 · prototype

```
FOnAsyncMeshConformIteration & UMetaHumanCharacterEditorSubsystem::OnAsyncMeshConformIteration(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489581)

Комментарий исходника

```
Returns a reference to a delegate that fires on each conform async iteration

May only be called if the Character is registered using TryAddObjectToEdit.
```

<a id="sym-493850"></a>

## UMetaHumanCharacterEditorSubsystem::OnAsyncMeshConformCompleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1859 · prototype

```
FOnAsyncMeshConformCompleted & UMetaHumanCharacterEditorSubsystem::OnAsyncMeshConformCompleted(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489582)

Комментарий исходника

```
Returns a reference to a delegate that fires whenever the conform async is completed.

May only be called if the Character is registered using TryAddObjectToEdit.
```

<a id="sym-493851"></a>

## UMetaHumanCharacterEditorSubsystem::RefineVerticesToTargeAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1862 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::RefineVerticesToTargeAsync(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FRefinementTargetParams & InRefinementTargetParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489583)

Комментарий исходника

```
Refines vertices to the target mesh
```

<a id="sym-493852"></a>

## UMetaHumanCharacterEditorSubsystem::CancelMeshAsyncProcess

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1865 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CancelMeshAsyncProcess(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489584)

Комментарий исходника

```
Cancels any async mesh import process
```

<a id="sym-493853"></a>

## UMetaHumanCharacterEditorSubsystem::CommitTargetMeshKeypoints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1869 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitTargetMeshKeypoints(UMetaHumanCharacter * InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FMetaHumanCharacterTargetKeyPoints & InTargetMeshKeyPoints,const TMap<FName,EKeyPointType> & InKeyPointTypes)
```

[Разбор связанной реализации](symbols-0490.md#sym-489585)

Комментарий исходника

```
Commit the target mesh keypoints to the character (filters out preset keypoints, only commits Custom)
```

<a id="sym-493854"></a>

## UMetaHumanCharacterEditorSubsystem::GetPresetBodyKeyPoints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1873 · prototype

```
TMap<FName,int32> UMetaHumanCharacterEditorSubsystem::GetPresetBodyKeyPoints(const UMetaHumanCharacter * InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489586)

Комментарий исходника

```
Get preset keypoints from MetaHumanCreator API (body or head) without committing them
```

<a id="sym-493855"></a>

## UMetaHumanCharacterEditorSubsystem::CommitTargetMeshTrackingResults

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1876 · prototype

```
void UMetaHumanCharacterEditorSubsystem::CommitTargetMeshTrackingResults(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FMetaHumanCharacterTargetTrackingResults & InTrackingResults)
```

[Разбор связанной реализации](symbols-0490.md#sym-489587)

Комментарий исходника

```
Commit the target mesh tracking results to the character
```

<a id="sym-493856"></a>

## UMetaHumanCharacterEditorSubsystem::ConformBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1890 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ConformBody(UMetaHumanCharacter * InMetaHumanCharacter,const TArray<FVector> & InVertices,const TArray<FVector> & InJointRotations,bool bRepose,bool bEstimateJointsFromMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489595)

Комментарий исходника

```
@brief Blueprint exposed version of the ConformBody functions

@param InMetaHumanCharacter The character to conform
@param InVertices The body vertices, obtained by calling GetMeshForBodyConforming
@param InJointRotations The body joint rotations, obtained by calling GetJointsForBodyConforming
@param bRepose If set to true, repose the body to the A pose after conformation, if false, leave as-is
@param bEstimateJointsFromMesh If set to true, estimate the hand and feet joints from the supplied mesh vertices; otherwise, leave alone.
@return true if successful, false otherwise
```

<a id="sym-493857"></a>

## UMetaHumanCharacterEditorSubsystem::ConformBodyToTarget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1893 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::ConformBodyToTarget(UMetaHumanCharacter * InMetaHumanCharacter,const TArray<FVector3f> & InVertices,const TArray<FVector3f> & InJointRotations,bool bTargetIsInAPose,bool bEstimateJointsFromMesh)
```

[Разбор связанной реализации](symbols-0490.md#sym-489594)

<a id="sym-493858"></a>

## UMetaHumanCharacterEditorSubsystem::SetBodyJoints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1897 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::SetBodyJoints(UMetaHumanCharacter * InMetaHumanCharacter,const TArray<FVector3f> & InComponentJointTranslations,const TArray<FVector3f> & InJointRotations,bool bImportHelperJoints)
```

[Разбор связанной реализации](symbols-0490.md#sym-489598)

Комментарий исходника

```
Set custom body joints
```

<a id="sym-493859"></a>

## UMetaHumanCharacterEditorSubsystem::SetBodyMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1901 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::SetBodyMesh(UMetaHumanCharacter * InMetaHumanCharacter,const TArray<FVector3f> & InVertices,bool bRepositionHelperJoints)
```

[Разбор связанной реализации](symbols-0490.md#sym-489599)

Комментарий исходника

```
Set custom body neutral mesh
```

<a id="sym-493860"></a>

## UMetaHumanCharacterEditorSubsystem::ImportBodyWholeRig

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1904 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportBodyWholeRig(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,TSharedRef<class IDNAReader> InBodyDna,TSharedPtr<IDNAReader> InHeadDna)
```

[Разбор связанной реализации](symbols-0490.md#sym-489600)

Комментарий исходника

```
Import body as a fully rigged Character  from DNA, sets character to a fixed body type
```

<a id="sym-493861"></a>

## UMetaHumanCharacterEditorSubsystem::ImportBodyWholeRig

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1908 · prototype

```
EImportErrorCode UMetaHumanCharacterEditorSubsystem::ImportBodyWholeRig(UMetaHumanCharacter * InMetaHumanCharacter,const FString & InBodyDnaFilePath,const FString & InHeadDnaFilePath)
```

[Разбор связанной реализации](symbols-0490.md#sym-489601)

Комментарий исходника

```
Import body as a fully rigged Character from DNA file paths, sets character to a fixed body type
```

<a id="sym-493862"></a>

## UMetaHumanCharacterEditorSubsystem::FitToBodyDna

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1914 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::FitToBodyDna(TNotNull<UMetaHumanCharacter * > InCharacter,TSharedRef<class IDNAReader> InBodyDna,EMetaHumanCharacterBodyFitOptions InBodyFitOptions)
```

[Разбор связанной реализации](symbols-0490.md#sym-489489)

Комментарий исходника

```
Fit the state to the supplied body DNA. Returns true if successful, false otherwise
```

<a id="sym-493863"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyConstraints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1927 · prototype

```
TArray<FMetaHumanCharacterBodyConstraint> UMetaHumanCharacterEditorSubsystem::GetBodyConstraints(const UMetaHumanCharacter * InCharacter,bool bScaleMeasurementRangesWithHeight=false) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489490)

Комментарий исходника

```
@brief Gets the list of body constrains from the underlying parametric body model

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter the character to retrieve the body constraints for
@param bScaleMeasurementRangesWithHeight scale the measurement ranges by height to help stay within realistic model proportions
@return the list of body constraints provided by the underlying parametric body model
```

<a id="sym-493864"></a>

## UMetaHumanCharacterEditorSubsystem::SetBodyConstraints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1938 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetBodyConstraints(const UMetaHumanCharacter * InCharacter,const TArray<FMetaHumanCharacterBodyConstraint> & InBodyConstraints)
```

[Разбор связанной реализации](symbols-0490.md#sym-489491)

Комментарий исходника

```
@brief Set body constraints and evaluate the parametric body

Requires the character to be added for edit using TryAddObjectToEdit

@param InCharacter The character to update the constraints
@param InBodyContrains The list of body constraints to apply to the character
```

<a id="sym-493865"></a>

## UMetaHumanCharacterEditorSubsystem::ResetParametricBody

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1943 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ResetParametricBody(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489492)

Комментарий исходника

```
Reset the parametric body
```

<a id="sym-493866"></a>

## UMetaHumanCharacterEditorSubsystem::SetMetaHumanBodyType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1948 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetMetaHumanBodyType(TNotNull<const UMetaHumanCharacter * > InCharacter,EMetaHumanBodyType InBodyType,EBodyMeshUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-0490.md#sym-489493)

Комментарий исходника

```
Sets the MetaHuman body on the body editing state
```

<a id="sym-493867"></a>

## UMetaHumanCharacterEditorSubsystem::IsFixedBodyType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1953 · prototype

```
bool UMetaHumanCharacterEditorSubsystem::IsFixedBodyType(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

Комментарий исходника

```
Is the body a fixed body type, either imported from dna as a whole rig, or a fixed compatibility body
```

<a id="sym-493868"></a>

## UMetaHumanCharacterEditorSubsystem::SelectBodyVertex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1958 · prototype

```
int32 UMetaHumanCharacterEditorSubsystem::SelectBodyVertex(TNotNull<const UMetaHumanCharacter * > InCharacter,const FRay & InRay,FVector & OutHitVertex,FVector & OutHitNormal) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489497)

Комментарий исходника

```
Selects a vertex on the body by intersecting the ray with the current body mesh.
```

<a id="sym-493869"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyGizmos

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1963 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::GetBodyGizmos(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489498)

Комментарий исходника

```
Returns the list of body region gizmo positions from the character's state
```

<a id="sym-493870"></a>

## UMetaHumanCharacterEditorSubsystem::BlendBodyRegion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1968 · prototype

```
TArray<FVector3f> UMetaHumanCharacterEditorSubsystem::BlendBodyRegion(TNotNull<const UMetaHumanCharacter * > InCharacter,int32 InRegionIndex,EBodyBlendOptions InBodyBlendOptions,const TSharedPtr<const FMetaHumanCharacterBodyIdentity::FState> & InStartState,const TArray<TSharedPtr<const FMetaHumanCharacterBodyIdentity::FState>> & InPresetStates,TConstArrayView<float> InPresetWeights)
```

[Разбор связанной реализации](symbols-0490.md#sym-489499)

Комментарий исходника

```
Blends Face region though preset states.
```

<a id="sym-493871"></a>

## UMetaHumanCharacterEditorSubsystem::SetEvaluateBodyPose

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1971 · prototype

```
void UMetaHumanCharacterEditorSubsystem::SetEvaluateBodyPose(UMetaHumanCharacter * InMetaHumanCharacter,bool bEvaluateBodyPose)
```

[Разбор связанной реализации](symbols-0490.md#sym-489500)

Комментарий исходника

```
Sets to evaluate a pose other than MetaHuman A pose from the state
```

<a id="sym-493872"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceEditMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1974 · prototype

```
TNotNull<const USkeletalMesh * > UMetaHumanCharacterEditorSubsystem::GetFaceEditMesh(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489501)

Комментарий исходника

```
Returns the face editing mesh for the character.
```

<a id="sym-493873"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyEditMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1977 · prototype

```
TNotNull<const USkeletalMesh * > UMetaHumanCharacterEditorSubsystem::GetBodyEditMesh(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489502)

Комментарий исходника

```
Returns the body editing mesh for the character.
```

<a id="sym-493874"></a>

## UMetaHumanCharacterEditorSubsystem::Debug_GetFaceEditMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1981 · prototype

```
TNotNull<const USkeletalMesh * > UMetaHumanCharacterEditorSubsystem::Debug_GetFaceEditMesh(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489503)

Комментарий исходника

```
@deprecated Use GetFaceEditMesh instead.
```

<a id="sym-493875"></a>

## UMetaHumanCharacterEditorSubsystem::Debug_GetBodyEditMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1985 · prototype

```
TNotNull<const USkeletalMesh * > UMetaHumanCharacterEditorSubsystem::Debug_GetBodyEditMesh(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489504)

Комментарий исходника

```
@deprecated Use GetBodyEditMesh instead.
```

<a id="sym-493876"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateBodyMeshInternal

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1989 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateBodyMeshInternal(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,const FMetaHumanRigEvaluatedState & InVerticesAndNormals,ELodUpdateOption InUpdateOption,bool bInUpdateDnaState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489495)

<a id="sym-493877"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateFaceFromBodyInternal

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 1995 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateFaceFromBodyInternal(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,ELodUpdateOption InUpdateOption,bool bInUpdateNeutral)
```

[Разбор связанной реализации](symbols-0490.md#sym-489496)

<a id="sym-493878"></a>

## UMetaHumanCharacterEditorSubsystem::ApplyBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2000 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ApplyBodyState(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TSharedRef<FMetaHumanCharacterBodyIdentity::FState> InState,EBodyMeshUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-0490.md#sym-489473)

<a id="sym-493879"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterIsFixedBodyType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2005 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateCharacterIsFixedBodyType(TNotNull<UMetaHumanCharacter * > InCharacter,bool bIsFixedBody)
```

[Разбор связанной реализации](symbols-0490.md#sym-489494)

Комментарий исходника

```
Updates the character's fixed body type, fixed bodies are either imported from dna as a whole rig, or a fixed compatibility body
```

<a id="sym-493880"></a>

## UMetaHumanCharacterEditorSubsystem::ForEachCharacterActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2010 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ForEachCharacterActor(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TFunction<void (TScriptInterface<class IMetaHumanCharacterEditorActorInterface>)> InFunc)
```

[Разбор связанной реализации](symbols-0490.md#sym-489519)

Комментарий исходника

```
Utility function that invokes a callback for each valid MetaHuman Character Editor Actor registered against the given MetaHuman Character
```

<a id="sym-493881"></a>

## UMetaHumanCharacterEditorSubsystem::GetOrCreateCharacterIdentity

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2022 · prototype

```
const FMetaHumanCharacterIdentityModels & UMetaHumanCharacterEditorSubsystem::GetOrCreateCharacterIdentity(EMetaHumanCharacterTemplateType InTemplateType)
```

Комментарий исходника

```
Returns the FMetaHumanCharacterIdentity of the given template type.
If the Identity for the template doesn't exist it will be created and cached in CharacterIdentities
```

<a id="sym-493882"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceIdentityTemplateModelPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2027 · prototype

```
FString UMetaHumanCharacterEditorSubsystem::GetFaceIdentityTemplateModelPath(EMetaHumanCharacterTemplateType InTemplateType)
```

[Разбор связанной реализации](symbols-0490.md#sym-489469)

Комментарий исходника

```
Returns the path to where the face models for the given template type are stored
```

<a id="sym-493883"></a>

## UMetaHumanCharacterEditorSubsystem::GetBodyIdentityModelPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2032 · prototype

```
FString UMetaHumanCharacterEditorSubsystem::GetBodyIdentityModelPath()
```

[Разбор связанной реализации](symbols-0490.md#sym-489470)

Комментарий исходника

```
Returns the path to where the body model is stored
```

<a id="sym-493884"></a>

## UMetaHumanCharacterEditorSubsystem::GetLegacyBodiesPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2037 · prototype

```
FString UMetaHumanCharacterEditorSubsystem::GetLegacyBodiesPath()
```

[Разбор связанной реализации](symbols-0490.md#sym-489471)

Комментарий исходника

```
Returns the path to where the legacy bodies are stored
```

<a id="sym-493885"></a>

## UMetaHumanCharacterEditorSubsystem::CreatePhysicsAssetForCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2046 · prototype

```
TObjectPtr<UPhysicsAsset> UMetaHumanCharacterEditorSubsystem::CreatePhysicsAssetForCharacter(TNotNull<const UMetaHumanCharacter * > InCharacter,TNotNull<UObject * > InOuter,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InBodyState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489505)

Комментарий исходника

```
Creates the physics asset using body state

@param InCharacter the character to generate the physics asset for
@param InOuter the object to use as the outer for the new physics asset
@param InBodyState the body state used to generate the physics asset
```

<a id="sym-493886"></a>

## UMetaHumanCharacterEditorSubsystem::UpdatePhysicsAssetFromBodyState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2052 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdatePhysicsAssetFromBodyState(TNotNull<UPhysicsAsset * > InPhysicsAsset,TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> InBodyState)
```

[Разбор связанной реализации](symbols-0490.md#sym-489506)

Комментарий исходника

```
Updates a physics asset using body state
```

<a id="sym-493887"></a>

## UMetaHumanCharacterEditorSubsystem::OnCharacterInstanceUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2057 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnCharacterInstanceUpdated(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489510)

Комментарий исходника

```
Called on instance updated. Updates head and body hidden face maps and materials
```

<a id="sym-493888"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterPreviewMaterialHiddenFacesMask

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2062 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateCharacterPreviewMaterialHiddenFacesMask(TNotNull<const UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489512)

Комментарий исходника

```
Updates hidden faces map on body material
```

<a id="sym-493889"></a>

## UMetaHumanCharacterEditorSubsystem::GetFaceAndBodyMeasurements

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2067 · prototype

```
TMap<FString,float> UMetaHumanCharacterEditorSubsystem::GetFaceAndBodyMeasurements(TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,bool bGetMeasuresFromDNA) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489514)

Комментарий исходника

```
Gets measurements from face and body, either from dna or from character state
```

<a id="sym-493890"></a>

## UMetaHumanCharacterEditorSubsystem::OnMeshImportIterationUpdate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2070 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnMeshImportIterationUpdate(float InPercentage,const FMetaHumanRigEvaluatedState & InBodyVerticesAndNormals,const FMetaHumanRigEvaluatedState & InFaceVerticesAndNormals,const TArray<FVector3f> & InJointPositions,const TArray<FRotator3f> & InJointRotations,const FText & InSolveMessage,TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489515)

Комментарий исходника

```
Called on async conform iteration to update character render data in scene
```

<a id="sym-493891"></a>

## UMetaHumanCharacterEditorSubsystem::OnMeshImportComplete

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2079 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnMeshImportComplete(bool bSuccess,bool bWasCancelled,const TSharedRef<FMetaHumanCharacterBodyIdentity::FState> & InBodyState,const TSharedRef<FMetaHumanCharacterIdentity::FState> & InFaceState,const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489516)

Комментарий исходника

```
Called on async conform completion to commit state
```

<a id="sym-493892"></a>

## UMetaHumanCharacterEditorSubsystem::OnMeshImportFailedNotifications

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2087 · prototype

```
void UMetaHumanCharacterEditorSubsystem::OnMeshImportFailedNotifications(TNotNull<UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489517)

Комментарий исходника

```
Called on async conform failure cases to set notifications
```

<a id="sym-493893"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateDebugBoneTransformsFromState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2090 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateDebugBoneTransformsFromState(const TSharedRef<FMetaHumanCharacterEditorData> & InCharacterData)
```

[Разбор связанной реализации](symbols-0490.md#sym-489518)

Комментарий исходника

```
Updates override debug bone transforms used to display body bones during conform
```

<a id="sym-493894"></a>

## UMetaHumanCharacterEditorSubsystem::GetUpdateOptionForEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2094 · prototype

```
ELodUpdateOption UMetaHumanCharacterEditorSubsystem::GetUpdateOptionForEditing()
```

[Разбор связанной реализации](symbols-0490.md#sym-489520)

<a id="sym-493895"></a>

## UMetaHumanCharacterEditorSubsystem::AddReferencedObjects

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2096 · prototype

```
void UMetaHumanCharacterEditorSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0490.md#sym-489521)

<a id="sym-493896"></a>

## UMetaHumanCharacterEditorSubsystem::ForEachCharacterActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2132 · prototype

```
void UMetaHumanCharacterEditorSubsystem::ForEachCharacterActor(TNotNull<const UMetaHumanCharacter * > InCharacter,TFunction<void (TScriptInterface<class IMetaHumanCharacterEditorActorInterface>)> InFunc)
```

[Разбор связанной реализации](symbols-0490.md#sym-489522)

Комментарий исходника

```
Utility function that invokes a callback for each valid MetaHuman Character Editor Actor registered against the given MetaHuman Character
```

<a id="sym-493897"></a>

## UMetaHumanCharacterEditorSubsystem::DestroyMetaHumanCharacterEditorActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2143 · prototype

```
void UMetaHumanCharacterEditorSubsystem::DestroyMetaHumanCharacterEditorActor(TScriptInterface<class IMetaHumanCharacterEditorActorInterface> InCharacterActor)
```

[Разбор связанной реализации](symbols-0490.md#sym-489348)

Комментарий исходника

```
Destroys an editor actor previously created via CreateMetaHumanCharacterEditorActor and unregisters it
from the character's actor list.

RemoveObjectToEdit already destroys all actors registered for the character, so callers that paired
Create with TryAddObjectToEdit / RemoveObjectToEdit do not need to invoke this directly. This is only
required when CreateMetaHumanCharacterEditorActor was called without going through TryAddObjectToEdit
(e.g. transient preview/thumbnail use cases) and the caller is responsible for tearing the actor down.
```

<a id="sym-493898"></a>

## UMetaHumanCharacterEditorSubsystem::OnLightTonemapperChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2149 · prototype

```
FOnNotifyLightingEnvironmentChanged & UMetaHumanCharacterEditorSubsystem::OnLightTonemapperChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489524)

Комментарий исходника

```

Editing environment changes from toolbar options
```

<a id="sym-493899"></a>

## UMetaHumanCharacterEditorSubsystem::OnLightEnvironmentChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2151 · prototype

```
FOnNotifyLightingEnvironmentChanged & UMetaHumanCharacterEditorSubsystem::OnLightEnvironmentChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489523)

<a id="sym-493900"></a>

## UMetaHumanCharacterEditorSubsystem::OnNotifyLightingEnvironmentChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2152 · prototype

```
FOnNotifyLightingEnvironmentChanged & UMetaHumanCharacterEditorSubsystem::OnNotifyLightingEnvironmentChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489525)

<a id="sym-493901"></a>

## UMetaHumanCharacterEditorSubsystem::OnLightRotationChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2154 · prototype

```
FOnStudioLightRotationChanged & UMetaHumanCharacterEditorSubsystem::OnLightRotationChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489526)

<a id="sym-493902"></a>

## UMetaHumanCharacterEditorSubsystem::OnBackgroundColorChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2156 · prototype

```
FOnStudioBackgroundColorChanged & UMetaHumanCharacterEditorSubsystem::OnBackgroundColorChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489527)

<a id="sym-493903"></a>

## UMetaHumanCharacterEditorSubsystem::OnPreviewMaterialChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2158 · prototype

```
FSimpleMulticastDelegate & UMetaHumanCharacterEditorSubsystem::OnPreviewMaterialChanged(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489528)

<a id="sym-493904"></a>

## UMetaHumanCharacterEditorSubsystem::OnCameraFocusRequested

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2160 · prototype

```
FOnCameraFocusRequested & UMetaHumanCharacterEditorSubsystem::OnCameraFocusRequested(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489529)

<a id="sym-493905"></a>

## UMetaHumanCharacterEditorSubsystem::OnViewportToolbarRenderingQualityProfileChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2162 · prototype

```
FOnViewportToolbarRenderingQualityProfileChange & UMetaHumanCharacterEditorSubsystem::OnViewportToolbarRenderingQualityProfileChange(TNotNull<const UMetaHumanCharacter * > InCharacter)
```

[Разбор связанной реализации](symbols-0490.md#sym-489530)

<a id="sym-493906"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateLightingEnvironment

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2173 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateLightingEnvironment(TNotNull<UMetaHumanCharacter * > InCharacter,EMetaHumanCharacterEnvironment InLightingEnvironment) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489532)

Комментарий исходника

```
!!!!DEPRECATED!!!!
USE NotifyLightingEnvironmentChanged
Updates the Environment Lighting studio.
This function executes an EnvironmentUpdate delegate which has a bound function inside of an EditorToolkit.
It is called when change happens inside a tile view which holds lighting studio options in toolbar menu or if tonemapper option changes,
or if user decides to use custom lighting environment.
```

<a id="sym-493907"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateTonemapperOption

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2183 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateTonemapperOption(TNotNull<UMetaHumanCharacter * > InCharacter,bool bInToneMapperEnabled) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489533)

Комментарий исходника

```
!!!!DEPRECATED!!!!
USE NotifyLightingEnvironmentChanged
Updates the Environment Lighting studio.
This function executes an EnvironmentUpdate delegate which has a bound function inside of an EditorToolkit.
It is called when change happens inside a tile view which holds lighting studio options in toolbar menu.
```

<a id="sym-493908"></a>

## UMetaHumanCharacterEditorSubsystem::NotifyLightingEnvironmentChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2189 · prototype

```
void UMetaHumanCharacterEditorSubsystem::NotifyLightingEnvironmentChanged(TNotNull<UMetaHumanCharacter * > InCharacter) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489534)

Комментарий исходника

```
Used for lighting scenario levels updates, including custom levels and post process levels, signals an update to editor toolkit
```

<a id="sym-493909"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateLightRotation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2194 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateLightRotation(TNotNull<UMetaHumanCharacter * > InCharacter,float InRotation) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489535)

<a id="sym-493910"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateBackgroundColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2199 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateBackgroundColor(TNotNull<UMetaHumanCharacter * > InCharacter,const FLinearColor & InBackgroundColor) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489536)

Комментарий исходника

```
Updates the background color of the lighting environment
```

<a id="sym-493911"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateCharacterLOD

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2204 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateCharacterLOD(TNotNull<UMetaHumanCharacter * > InCharacter,const EMetaHumanCharacterLOD NewLODValue) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489537)

Комментарий исходника

```
Updates the Character Level of detail shown in Editor.
```

<a id="sym-493912"></a>

## UMetaHumanCharacterEditorSubsystem::UpdateAlwaysUseHairCardsOption

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2209 · prototype

```
void UMetaHumanCharacterEditorSubsystem::UpdateAlwaysUseHairCardsOption(TNotNull<UMetaHumanCharacter * > InCharacter,bool bInAlwaysUseHairCards)
```

[Разбор связанной реализации](symbols-0490.md#sym-489539)

Комментарий исходника

```
Updates character actor groom components to always use cards instead of strands.
```

<a id="sym-493913"></a>

## UMetaHumanCharacterEditorSubsystem::NotifyViewportToolbarRenderingQualityProfileChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorSubsystem.h, строка 2215 · prototype

```
void UMetaHumanCharacterEditorSubsystem::NotifyViewportToolbarRenderingQualityProfileChange(TNotNull<UMetaHumanCharacter * > InCharacter,const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489531)

Комментарий исходника

```
Used for rendering quality profile update from viewport toolbar, signals an update to editor toolkit
```

<a id="sym-493914"></a>

## UMetaHumanCharacterEditorWardrobeSettings::SlotNameToCategoryName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterEditorWardrobeSettings.h, строка 38 · prototype

```
FText UMetaHumanCharacterEditorWardrobeSettings::SlotNameToCategoryName(const FName & InSlotName,const FText & InTextFallback=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-0490.md#sym-489864)

<a id="sym-493915"></a>

## UMetaHumanCharacterExportBlueprintLibrary::ExportDCC

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterExportBlueprintLibrary.h, строка 197 · prototype

```
void UMetaHumanCharacterExportBlueprintLibrary::ExportDCC(UMetaHumanCharacter * InCharacter,const FMetaHumanDCCExportParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489867)

Комментарий исходника

```
Export a MetaHuman character as a DCC package to an external folder on disk.

Generate an archive/directory containing the MetaHuman assets for consumption in DCC tools.
Character must be valid and rigged.
```

<a id="sym-493916"></a>

## UMetaHumanCharacterExportBlueprintLibrary::ExportDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterExportBlueprintLibrary.h, строка 207 · prototype

```
void UMetaHumanCharacterExportBlueprintLibrary::ExportDNA(UMetaHumanCharacter * InCharacter,const FMetaHumanDNAExportParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489872)

Комментарий исходника

```
Export MetaHuman DNA assets (head and/or body) to project content.

Creates standalone UDNA assets.
Character must be valid. Head DNA export requires face DNA.
At least one of bDNAHead/bDNABody must be true.
```

<a id="sym-493917"></a>

## UMetaHumanCharacterExportBlueprintLibrary::ExportGeometry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterExportBlueprintLibrary.h, строка 216 · prototype

```
void UMetaHumanCharacterExportBlueprintLibrary::ExportGeometry(UMetaHumanCharacter * InCharacter,const FMetaHumanGeometryExportParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489876)

Комментарий исходника

```
Export MetaHuman geometry (skeletal meshes) to project content.

Creates standalone skeletal mesh assets with persistent topology materials.
Character must be valid and open for editing. At least one mesh option in params must be true.
```

<a id="sym-493918"></a>

## UMetaHumanCharacterExportBlueprintLibrary::ExportMaterials

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterExportBlueprintLibrary.h, строка 226 · prototype

```
void UMetaHumanCharacterExportBlueprintLibrary::ExportMaterials(UMetaHumanCharacter * InCharacter,const FMetaHumanMaterialsExportParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489885)

Комментарий исходника

```
Export MetaHuman materials as persistent MIC assets to project content.

Generates character assets, persists textures, creates MICs for all face/body material slots,
and optionally applies the exported materials as overrides on the character asset.
Character must be valid and have high-resolution textures.
```

<a id="sym-493919"></a>

## UMetaHumanCharacterExportBlueprintLibrary::ExportPosedDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterExportBlueprintLibrary.h, строка 240 · prototype

```
void UMetaHumanCharacterExportBlueprintLibrary::ExportPosedDNA(UMetaHumanCharacter * InCharacter,const FMetaHumanPosedDNAExportParams & InParams)
```

[Разбор связанной реализации](symbols-0490.md#sym-489886)

Комментарий исходника

```
Export the combined posed DNA produced by a previous ConformToTargetMeshes call.

Reads the body posed state stored on the character under InParams.TargetMeshKey, converts
it to a combined head+body DNA via FState::StateToDna(BaseDNA, bIsCombine=true,
bUsePosedJoints=true), and writes it as a UDNA asset to ProjectPath and/or as a .dna file
to ExternalPath. This is the headless equivalent of the editor's "Save Pose" button under
the Mesh Import tool's manual solve actions.

Character must be valid and ConformToTargetMeshes must have run with a matching TargetMeshKey.
```

<a id="sym-493920"></a>

## UMetaHumanCharacterFactoryNew::UMetaHumanCharacterFactoryNew

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterFactoryNew.h, строка 16 · prototype

```
UMetaHumanCharacterFactoryNew::UMetaHumanCharacterFactoryNew()
```

[Разбор связанной реализации](symbols-0490.md#sym-489887)

<a id="sym-493921"></a>

## UMetaHumanCharacterFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterFactoryNew.h, строка 19 · prototype

```
UObject * UMetaHumanCharacterFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0490.md#sym-489888)

Комментарий исходника

```
~Begin UFactory interface
```

<a id="sym-493922"></a>

## UMetaHumanCharacterFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterFactoryNew.h, строка 20 · prototype

```
FText UMetaHumanCharacterFactoryNew::GetToolTip() const
```

[Разбор связанной реализации](symbols-0490.md#sym-489889)

<a id="sym-493923"></a>

## FMetaHumanCharacterThumbnailScene::FMetaHumanCharacterThumbnailScene

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 22 · prototype

```
FMetaHumanCharacterThumbnailScene::FMetaHumanCharacterThumbnailScene()
```

[Разбор связанной реализации](symbols-0491.md#sym-490498)

<a id="sym-493924"></a>

## FMetaHumanCharacterThumbnailScene::CreatePreview

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 24 · prototype

```
void FMetaHumanCharacterThumbnailScene::CreatePreview(UMetaHumanCharacter * InCharacter,EMetaHumanCharacterThumbnailCameraPosition InCameraPosition)
```

[Разбор связанной реализации](symbols-0491.md#sym-490499)

<a id="sym-493925"></a>

## FMetaHumanCharacterThumbnailScene::DestroyPreview

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 25 · prototype

```
void FMetaHumanCharacterThumbnailScene::DestroyPreview()
```

[Разбор связанной реализации](symbols-0491.md#sym-490501)

<a id="sym-493926"></a>

## FMetaHumanCharacterThumbnailScene::GetViewMatrixParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 30 · prototype

```
void FMetaHumanCharacterThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490502)

Комментарий исходника

```
~Begin FThumbnailPreviewScene interface
```

<a id="sym-493927"></a>

## FMetaHumanCharacterThumbnailScene::GetFOV

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 31 · prototype

```
float FMetaHumanCharacterThumbnailScene::GetFOV() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490503)

<a id="sym-493928"></a>

## UMetaHumanCharacterThumbnailRenderer::UMetaHumanCharacterThumbnailRenderer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 57 · prototype

```
UMetaHumanCharacterThumbnailRenderer::UMetaHumanCharacterThumbnailRenderer()
```

[Разбор связанной реализации](symbols-0491.md#sym-490504)

<a id="sym-493929"></a>

## UMetaHumanCharacterThumbnailRenderer::BeginDestroy

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 60 · prototype

```
void UMetaHumanCharacterThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0491.md#sym-490508)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-493930"></a>

## UMetaHumanCharacterThumbnailRenderer::CanVisualizeAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 64 · prototype

```
bool UMetaHumanCharacterThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0491.md#sym-490505)

Комментарий исходника

```
~Begin UDefaultSizedThumbnailRenderer interface
```

<a id="sym-493931"></a>

## UMetaHumanCharacterThumbnailRenderer::Draw

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 65 · prototype

```
void UMetaHumanCharacterThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,class FRenderTarget * InRenderTarget,class FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0491.md#sym-490506)

<a id="sym-493932"></a>

## UMetaHumanCharacterThumbnailRenderer::GetThumbnailRenderFrequency

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanCharacterThumbnailRenderer.h, строка 66 · prototype

```
EThumbnailRenderFrequency UMetaHumanCharacterThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490507)

<a id="sym-493933"></a>

## UE::MetaHuman::GeometryRemoval::TryCombineHiddenFaceMaps

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 27 · prototype

```
bool UE::MetaHuman::GeometryRemoval::TryCombineHiddenFaceMaps(TConstArrayView<FHiddenFaceMapImage> SourceMaps,FHiddenFaceMapImage & OutDestinationMap,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0490.md#sym-489991)

Комментарий исходника

```
Combines the source hidden face maps onto a provided destination map, so that multiple sets 
of hidden faces can be removed in one call.

OutDestinationMap will be initialized by this function.

Returns false if the inputs are invalid in some way (e.g. zero size source texture) and sets
OutFailureReason to an explanation for the failure.
```

<a id="sym-493934"></a>

## UE::MetaHuman::GeometryRemoval::TryConvertHiddenFaceMapTexturesToImages

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 38 · prototype

```
bool UE::MetaHuman::GeometryRemoval::TryConvertHiddenFaceMapTexturesToImages(TConstArrayView<FHiddenFaceMapTexture> SourceMaps,TArray<FHiddenFaceMapImage> & OutImages,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0490.md#sym-489994)

Комментарий исходника

```
Converts the provided textures to images and copies the accompanying settings over.

Any null textures will be skipped, in which case the resulting image array will be smaller
than the provided texture array.

Any failures in retrieving the image data from a non-null texture will cause this function
to fail and return false. OutFailureReason will be set to an explanation for the failure.
```

<a id="sym-493935"></a>

## UE::MetaHuman::GeometryRemoval::UpdateHiddenFaceMapTextureFromImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 46 · prototype

```
void UE::MetaHuman::GeometryRemoval::UpdateHiddenFaceMapTextureFromImage(const FImage & Image,TNotNull<UTexture2D * > Texture)
```

[Разбор связанной реализации](symbols-0490.md#sym-489995)

Комментарий исходника

```
Copies the image contents into the given texture.

Texture only needs to be a valid UTexture2D object. It doesn't need to be initialized 
in any particular way.
```

<a id="sym-493936"></a>

## UE::MetaHuman::GeometryRemoval::RemoveAndShrinkGeometry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 75 · prototype

```
bool UE::MetaHuman::GeometryRemoval::RemoveAndShrinkGeometry(TNotNull<USkeletalMesh * > SkeletalMesh,int32 LODIndex,const FHiddenFaceMapImage & HiddenFaceMap,TConstArrayView<FName> MaterialSlotsToProcess=TConstArrayView<FName> ())
```

[Разбор связанной реализации](symbols-0491.md#sym-490006)

Комментарий исходника

```
Removes and shrinks geometry in a skeletal mesh LOD according to the given HiddenFaceMap.

This is used to remove geometry that will be hidden, e.g. geometry of a body that is hidden
by the clothing being worn on the body. This is done to avoid wasting performance and memory
on geometry that will never be seen, but also to stop unseen geometry from intersecting with
the geometry in front of it, e.g. the body showing through the clothes due to Z-fighting or 
coarser geometry being used at lower LODs.

At the edges of the hidden area, e.g. around the edges of the clothes, there will be 
geometry that is partially visible and therefore can't be removed, but could still intersect
with geometry in front of it. For this reason, this function provides the ability to 
"shrink" geometry by moving it a small distance in the opposite direction of its normal.

HiddenFaceMap is an image and some settings that control which geometry will be removed or 
shrunk. For each vertex that's processed, the vertex's UV will be used to look up the image 
to determine what modification to make to the vertex, if any.

Note that for backwards compatibility with the previous geometry removal system, all three
color channels are sampled and the highest of the three values is used.

MaterialSlotsToProcess is an optional list of names of material slots (which correspond to 
mesh sections) to operate on. If the list is empty, all material slots will be processed.

To understand how the hidden face map pixel values are used, see the comments on
FHiddenFaceMapSettings.
```

<a id="sym-493937"></a>

## UE::MetaHuman::GeometryRemoval::SampleHiddenFaceMap

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 91 · prototype

```
float UE::MetaHuman::GeometryRemoval::SampleHiddenFaceMap(const FImage & Image,int32 PixelX,int32 PixelY)
```

[Разбор связанной реализации](symbols-0491.md#sym-490002)

Комментарий исходника

```
Samples a hidden face map image at the given pixel coordinates.
```

<a id="sym-493938"></a>

## UE::MetaHuman::GeometryRemoval::GetHiddenFaceMapPixelForUV

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 96 · prototype

```
FIntVector2 UE::MetaHuman::GeometryRemoval::GetHiddenFaceMapPixelForUV(const FVector2f & UV,float ResX,float ResY)
```

[Разбор связанной реализации](symbols-0491.md#sym-490003)

Комментарий исходника

```
Converts a UV coordinate to pixel coordinates in a hidden face map image.
```

<a id="sym-493939"></a>

## UE::MetaHuman::GeometryRemoval::ShouldHideTriangle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 108 · prototype

```
bool UE::MetaHuman::GeometryRemoval::ShouldHideTriangle(const FVector2f & UvA,const FVector2f & UvB,const FVector2f & UvC,const FImage & Image,float MaxCullValue)
```

[Разбор связанной реализации](symbols-0491.md#sym-490004)

Комментарий исходника

```
Returns true if the triangle (identified by its three UV coordinates) should be
hidden (fully hidden) according to the hidden face map.

A triangle is stripped only if every pixel that overlaps it has a value at or below
MaxCullValue. Pixel-triangle overlap is tested precisely, not just by bounding box.

UVs are wrapped to the 0-1 range internally. Triangles that cross an integer UV
boundary will be handled incorrectly (known limitation).
```

<a id="sym-493940"></a>

## UE::MetaHuman::GeometryRemoval::ComputeShrinkWeight

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 122 · prototype

```
float UE::MetaHuman::GeometryRemoval::ComputeShrinkWeight(float PixelValue,float MaxCullValue,float MinKeepValue)
```

[Разбор связанной реализации](symbols-0491.md#sym-490005)

Комментарий исходника

```
Computes the shrink weight for a pixel value.

Returns 0 if the pixel is at or above MinKeepValue (unaffected),
1 if at or below MaxCullValue (fully hidden / max shrink),
and linearly interpolates in between.
```

<a id="sym-493941"></a>

## UE::MetaHuman::GeometryRemoval::IsPixelCulled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanGeometryRemoval.h, строка 127 · function

```
bool UE::MetaHuman::GeometryRemoval::IsPixelCulled(float PixelValue,float MaxCullValue)
```

Результат определяет оператор <= для левого операнда PixelValue и правого операнда MaxCullValue.

AST · строки 127–130

```
129 Возвращает PixelValue <= MaxCullValue
```

<a id="sym-493942"></a>

## AMetaHumanInvisibleDrivingActor::AMetaHumanInvisibleDrivingActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 22 · prototype

```
AMetaHumanInvisibleDrivingActor::AMetaHumanInvisibleDrivingActor()
```

[Разбор связанной реализации](symbols-0491.md#sym-490008)

<a id="sym-493943"></a>

## AMetaHumanInvisibleDrivingActor::SetBodySkeletalMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 23 · prototype

```
void AMetaHumanInvisibleDrivingActor::SetBodySkeletalMesh(TNotNull<USkeletalMesh * > InBodyMesh) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490010)

<a id="sym-493944"></a>

## AMetaHumanInvisibleDrivingActor::SetDefaultBodySkeletalMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 24 · prototype

```
void AMetaHumanInvisibleDrivingActor::SetDefaultBodySkeletalMesh()
```

[Разбор связанной реализации](symbols-0491.md#sym-490009)

<a id="sym-493945"></a>

## AMetaHumanInvisibleDrivingActor::ResetAnimInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 25 · prototype

```
void AMetaHumanInvisibleDrivingActor::ResetAnimInstance()
```

[Разбор связанной реализации](symbols-0491.md#sym-490012)

<a id="sym-493946"></a>

## AMetaHumanInvisibleDrivingActor::InitPreviewAnimInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 26 · prototype

```
void AMetaHumanInvisibleDrivingActor::InitPreviewAnimInstance()
```

[Разбор связанной реализации](symbols-0491.md#sym-490014)

<a id="sym-493947"></a>

## AMetaHumanInvisibleDrivingActor::InitLiveLinkAnimInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 27 · prototype

```
void AMetaHumanInvisibleDrivingActor::InitLiveLinkAnimInstance()
```

[Разбор связанной реализации](symbols-0491.md#sym-490013)

<a id="sym-493948"></a>

## AMetaHumanInvisibleDrivingActor::PlayAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 29 · prototype

```
void AMetaHumanInvisibleDrivingActor::PlayAnimation() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490015)

<a id="sym-493949"></a>

## AMetaHumanInvisibleDrivingActor::PlayAnimationReverse

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 30 · prototype

```
void AMetaHumanInvisibleDrivingActor::PlayAnimationReverse() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490016)

<a id="sym-493950"></a>

## AMetaHumanInvisibleDrivingActor::PauseAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 31 · prototype

```
void AMetaHumanInvisibleDrivingActor::PauseAnimation() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490017)

<a id="sym-493951"></a>

## AMetaHumanInvisibleDrivingActor::StopAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 32 · prototype

```
void AMetaHumanInvisibleDrivingActor::StopAnimation() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490018)

<a id="sym-493952"></a>

## AMetaHumanInvisibleDrivingActor::ScrubAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 33 · prototype

```
void AMetaHumanInvisibleDrivingActor::ScrubAnimation(float NormalizedTime) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490019)

<a id="sym-493953"></a>

## AMetaHumanInvisibleDrivingActor::BeginAnimationScrubbing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 34 · prototype

```
void AMetaHumanInvisibleDrivingActor::BeginAnimationScrubbing() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490020)

<a id="sym-493954"></a>

## AMetaHumanInvisibleDrivingActor::EndAnimationScrubbing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 35 · prototype

```
void AMetaHumanInvisibleDrivingActor::EndAnimationScrubbing() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490021)

<a id="sym-493955"></a>

## AMetaHumanInvisibleDrivingActor::SetAnimationPlayRate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 36 · prototype

```
void AMetaHumanInvisibleDrivingActor::SetAnimationPlayRate(float NewPlayRate) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490022)

<a id="sym-493956"></a>

## AMetaHumanInvisibleDrivingActor::GetAnimationLength

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 37 · prototype

```
float AMetaHumanInvisibleDrivingActor::GetAnimationLength() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490023)

<a id="sym-493957"></a>

## AMetaHumanInvisibleDrivingActor::GetAnimationPlayState

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 38 · prototype

```
EMetaHumanCharacterAnimationPlayState AMetaHumanInvisibleDrivingActor::GetAnimationPlayState() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490024)

<a id="sym-493958"></a>

## AMetaHumanInvisibleDrivingActor::GetCurrentPlayTime

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 39 · prototype

```
float AMetaHumanInvisibleDrivingActor::GetCurrentPlayTime() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490025)

<a id="sym-493959"></a>

## AMetaHumanInvisibleDrivingActor::GetNumberOfAnimationKeys

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 40 · prototype

```
int32 AMetaHumanInvisibleDrivingActor::GetNumberOfAnimationKeys() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490026)

<a id="sym-493960"></a>

## AMetaHumanInvisibleDrivingActor::SetAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 42 · prototype

```
void AMetaHumanInvisibleDrivingActor::SetAnimation(UAnimSequence * FaceAnimSequence,UAnimSequence * BodyAnimSequence) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490027)

<a id="sym-493961"></a>

## AMetaHumanInvisibleDrivingActor::SetLiveLinkSubjectNameChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 44 · prototype

```
void AMetaHumanInvisibleDrivingActor::SetLiveLinkSubjectNameChanged(FName InLiveLinkSubjectName,bool bInitAnimInstance=true)
```

[Разбор связанной реализации](symbols-0491.md#sym-490011)

<a id="sym-493962"></a>

## AMetaHumanInvisibleDrivingActor::GetPreviewAnimInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanInvisibleDrivingActor.h, строка 46 · prototype

```
class:UMetaHumanCharacterAnimInstance * AMetaHumanInvisibleDrivingActor::GetPreviewAnimInstance() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490028)

<a id="sym-493963"></a>

## UMetaHumanRigLogicUnpackLibrary::UnpackRBFEvaluation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanRigLogicUnpackLibrary.h, строка 17 · prototype

```
bool UMetaHumanRigLogicUnpackLibrary::UnpackRBFEvaluation(UAnimBlueprint * AnimBlueprint,USkeletalMesh * SkeletalMesh,TNotNull<UObject * > GeneratedAssetOuter,bool UnpackFingerRBFToHalfRotationControlRig,TArray<uint16> & HalfRotationSolvers,TArray<FMetaHumanBodyRigLogicGeneratedAsset> & OutGeneratedAssets)
```

[Разбор связанной реализации](symbols-0491.md#sym-490030)

Комментарий исходника

```
Unpack a DNA file's RBF logic to the specified animation blueprint
```

<a id="sym-493964"></a>

## UMetaHumanRigLogicUnpackLibrary::UnpackControlRigEvaluation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanRigLogicUnpackLibrary.h, строка 20 · prototype

```
TObjectPtr<UControlRigBlueprint> UMetaHumanRigLogicUnpackLibrary::UnpackControlRigEvaluation(UAnimBlueprint * AnimBlueprint,USkeletalMesh * SkeletalMesh,TObjectPtr<UControlRigBlueprint> ControlRig,TNotNull<UObject * > GeneratedAssetOuter,bool UnpackSwingTwistEvaluation,TArray<uint16> & HalfRotationSolvers)
```

[Разбор связанной реализации](symbols-0491.md#sym-490035)

Комментарий исходника

```
Unpack a DNA file's SwingTwist logic to the specified animation blueprint
```

<a id="sym-493965"></a>

## UMetaHumanRigLogicUnpackLibrary::CreatePoseDriverNode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanRigLogicUnpackLibrary.h, строка 23 · prototype

```
UAnimGraphNode_PoseDriver * UMetaHumanRigLogicUnpackLibrary::CreatePoseDriverNode(const UAnimBlueprint * AnimBlueprint,bool bAutoConnect=true)
```

[Разбор связанной реализации](symbols-0491.md#sym-490036)

Комментарий исходника

```
Create a new PoseDriver node inside the specified animation blueprint. If AutoConnect is true then the new node will be connected to the Result node in the anim graph.
```

<a id="sym-493966"></a>

## UMetaHumanRigLogicUnpackLibrary::GetPoseDriverWithDrivers

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanRigLogicUnpackLibrary.h, строка 26 · prototype

```
UAnimGraphNode_PoseDriver * UMetaHumanRigLogicUnpackLibrary::GetPoseDriverWithDrivers(const TArray<FName> & DriverJointNames,const UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-0491.md#sym-490037)

Комментарий исходника

```
Try to get a specific PoseDriver node from the animation blueprint that has the specified driver joint names.
```

<a id="sym-493967"></a>

## UMetaHumanRigLogicUnpackLibrary::GetPoseDriverWithTag

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanRigLogicUnpackLibrary.h, строка 29 · prototype

```
UAnimGraphNode_PoseDriver * UMetaHumanRigLogicUnpackLibrary::GetPoseDriverWithTag(const FName & DriverTag,const UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-0491.md#sym-490038)

Комментарий исходника

```
Try to get a PoseDriver node from the animation blueprint that has the specified tag applied.
```

<a id="sym-493968"></a>

## UMetaHumanWardrobeItemThumbnailRenderer::CanVisualizeAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanWardrobeItemThumbnailRenderer.h, строка 20 · prototype

```
bool UMetaHumanWardrobeItemThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0491.md#sym-490039)

Комментарий исходника

```
~Begin UDefaultSizedThumbnailRenderer interface
```

<a id="sym-493969"></a>

## UMetaHumanWardrobeItemThumbnailRenderer::Draw

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/MetaHumanWardrobeItemThumbnailRenderer.h, строка 21 · prototype

```
void UMetaHumanWardrobeItemThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,class FRenderTarget * InRenderTarget,class FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0491.md#sym-490040)

<a id="sym-493970"></a>

## FMetaHumanCharacterBodyTextureUtils::GetSkinToneIndex

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 17 · prototype

```
int32 FMetaHumanCharacterBodyTextureUtils::GetSkinToneIndex(const FMetaHumanCharacterSkinProperties & InSkinProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490075)

<a id="sym-493971"></a>

## FMetaHumanCharacterBodyTextureUtils::GetBodySurfaceMapId

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 19 · prototype

```
int32 FMetaHumanCharacterBodyTextureUtils::GetBodySurfaceMapId(const FMetaHumanCharacterSkinProperties & InSkinProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490076)

<a id="sym-493972"></a>

## FMetaHumanCharacterBodyTextureUtils::InitBodyTextureData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 21 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::InitBodyTextureData(const FMetaHumanCharacterSkinProperties & InSkinProperties,const TMap<EBodyTextureType,FMetaHumanCharacterTextureInfo> & InTextureInfo,bool bInUseVirtualTextures,TMap<EBodyTextureType,TObjectPtr<UTexture2D>> & OutBodyTextures)
```

[Разбор связанной реализации](symbols-0491.md#sym-490077)

<a id="sym-493973"></a>

## FMetaHumanCharacterBodyTextureUtils::UpdateBodyTextureSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 26 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::UpdateBodyTextureSet(const TOptional<FMetaHumanCharacterSkinSettings> & InCharacterSkinSettings,const FMetaHumanCharacterSkinProperties & InSkinProperties,bool bInUseVirtualTextures,TMap<EBodyTextureType,FMetaHumanCharacterTextureInfo> & InOutTextureInfo,TMap<EBodyTextureType,TObjectPtr<class UTexture2D>> & InOutBodyTextures)
```

[Разбор связанной реализации](symbols-0491.md#sym-490078)

<a id="sym-493974"></a>

## FMetaHumanCharacterBodyTextureUtils::UpdateBodySkinBiasGain

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 32 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::UpdateBodySkinBiasGain(const FMetaHumanFaceTextureSynthesizer & InFaceTextureSynthesizer,FMetaHumanCharacterSkinProperties & InOutSkinProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490079)

<a id="sym-493975"></a>

## FMetaHumanCharacterBodyTextureUtils::GetSkinToneAndUpdateMaterials

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 37 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::GetSkinToneAndUpdateMaterials(const FMetaHumanCharacterSkinProperties & InSkinProperties,const FMetaHumanFaceTextureSynthesizer & InFaceTextureSynthesizer,const TMap<EBodyTextureType,TObjectPtr<class UTexture2D>> & InBodyTextures,const struct FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<UMaterialInstanceDynamic * > InBodyMID)
```

[Разбор связанной реализации](symbols-0491.md#sym-490080)

Комментарий исходника

```
Get the skin tone and update the body material with rgb bias parameters and textures. Updates the rgb bias and textures for the chest in the face material to match
```

<a id="sym-493976"></a>

## FMetaHumanCharacterBodyTextureUtils::SetMaterialHiddenFacesTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 43 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::SetMaterialHiddenFacesTexture(TNotNull<UMaterialInstanceDynamic * > InBodyMID,const UE::MetaHuman::GeometryRemoval::FHiddenFaceMapTexture & InHiddenFacesTexture)
```

[Разбор связанной реализации](symbols-0491.md#sym-490081)

<a id="sym-493977"></a>

## FMetaHumanCharacterBodyTextureUtils::SetMaterialHiddenFacesTextureNoOp

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 45 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::SetMaterialHiddenFacesTextureNoOp(TNotNull<UMaterialInstanceDynamic * > InBodyMID)
```

[Разбор связанной реализации](symbols-0491.md#sym-490082)

<a id="sym-493978"></a>

## FMetaHumanCharacterBodyTextureUtils::CreateBodyTextureFromSource

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 48 · prototype

```
UTexture2D * FMetaHumanCharacterBodyTextureUtils::CreateBodyTextureFromSource(EBodyTextureType InTextureType,FImageView InTextureImage,bool bInMakeVirtualIfSupported)
```

[Разбор связанной реализации](symbols-0491.md#sym-490083)

Комментарий исходника

```
See the similar functions in FMetaHumanCharacterTextureSynthesis
```

<a id="sym-493979"></a>

## FMetaHumanCharacterBodyTextureUtils::UpdateBodySkinTone

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 50 · prototype

```
void FMetaHumanCharacterBodyTextureUtils::UpdateBodySkinTone(const FMetaHumanCharacterSkinProperties & InSkinProperties,const FMetaHumanFaceTextureSynthesizer & InFaceTextureSynthesizer,const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<UMaterialInstanceDynamic * > InBodyMID)
```

[Разбор связанной реализации](symbols-0491.md#sym-490084)

<a id="sym-493980"></a>

## FMetaHumanCharacterBodyTextureUtils::UpdateBodyMaterialFromSkinProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBodyTextureUtils.h, строка 56 · prototype

```
UE_API void FMetaHumanCharacterBodyTextureUtils::UpdateBodyMaterialFromSkinProperties(const FMetaHumanCharacterSkinProperties & InSkinProperties,const TMap<EBodyTextureType,TObjectPtr<UTexture2D>> & InBodyTextures,const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<UMaterialInstanceDynamic * > InBodyMID)
```

[Разбор связанной реализации](symbols-0491.md#sym-490086)

<a id="sym-493981"></a>

## IMetaHumanCharacterBuildExtender::~IMetaHumanCharacterBuildExtender

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 90 · prototype

```
UE_API IMetaHumanCharacterBuildExtender::~IMetaHumanCharacterBuildExtender()
```

[Разбор связанной реализации](symbols-0491.md#sym-490103)

<a id="sym-493982"></a>

## IMetaHumanCharacterBuildExtender::GetMountPoints

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 94 · prototype

```
UE_API TSet<FString> IMetaHumanCharacterBuildExtender::GetMountPoints() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490104)

Комментарий исходника

```
Additional mount points so assets get considered by assembly.
```

<a id="sym-493983"></a>

## IMetaHumanCharacterBuildExtender::GetPackageRootsToCopyFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 97 · prototype

```
UE_API TSet<FName> IMetaHumanCharacterBuildExtender::GetPackageRootsToCopyFrom() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490105)

Комментарий исходника

```
Additional package root path like a plugin path to copy assets into Common. Assets within that package will be copied over to the project common folder.
```

<a id="sym-493984"></a>

## IMetaHumanCharacterBuildExtender::GetAnimationSystemOptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 100 · prototype

```
UE_API TArray<FName> IMetaHumanCharacterBuildExtender::GetAnimationSystemOptions() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490106)

Комментарий исходника

```
Get the additional animation system names the extender will add.
```

<a id="sym-493985"></a>

## IMetaHumanCharacterBuildExtender::IsUEFN

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 102 · prototype

```
UE_API bool IMetaHumanCharacterBuildExtender::IsUEFN() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490107)

<a id="sym-493986"></a>

## IMetaHumanCharacterBuildExtender::GetOverwritePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 103 · prototype

```
UE_API const TSoftClassPtr<UMetaHumanCollectionPipeline> IMetaHumanCharacterBuildExtender::GetOverwritePipeline(EMetaHumanDefaultPipelineType InPipelineType,EMetaHumanQualityLevel InQualityLevel)
```

[Разбор связанной реализации](symbols-0491.md#sym-490108)

<a id="sym-493987"></a>

## IMetaHumanCharacterBuildExtender::SetCommonPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 106 · prototype

```
UE_API void IMetaHumanCharacterBuildExtender::SetCommonPath(const FString & InCommonFolderPath)
```

[Разбор связанной реализации](symbols-0491.md#sym-490109)

Комментарий исходника

```
Inform the extender about the Common folder path.
```

<a id="sym-493988"></a>

## IMetaHumanCharacterBuildExtender::GetRootObjects

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 109 · prototype

```
UE_API TArray<UObject * > IMetaHumanCharacterBuildExtender::GetRootObjects(const FMetaHumanCharacterEditorBuildParameters & BuildParameters) const
```

[Разбор связанной реализации](symbols-0491.md#sym-490110)

Комментарий исходника

```
Manually copied, additional assets for cases where dependencies are created after duplication in the assembly process or there is no dependency from the actor blueprint at all.
```

<a id="sym-493989"></a>

## IMetaHumanCharacterBuildExtender::PostDuplicateDependencies

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 112 · prototype

```
UE_API void IMetaHumanCharacterBuildExtender::PostDuplicateDependencies(const FString & AssetBuildPath,TNotNull<UMetaHumanInstance * > CharacterInstance)
```

[Разбор связанной реализации](symbols-0491.md#sym-490111)

Комментарий исходника

```
Called after dependencies are duplicated, allowing extenders to perform custom modifications.
```

<a id="sym-493990"></a>

## UE::MetaHuman::FMergedMeshMapping::InitFromBodyFaceLODPairing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 124 · prototype

```
void UE::MetaHuman::FMergedMeshMapping::InitFromBodyFaceLODPairing(TConstArrayView<TPair<int32,int32>> BodyFaceLODPairing,int32 NumOriginalBodyLODs,int32 NumOriginalFaceLODs)
```

[Разбор связанной реализации](symbols-0491.md#sym-490102)

<a id="sym-493991"></a>

## UE::MetaHuman::FMergedMeshMapping::FLODVertexMap::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 128 · function

```
bool UE::MetaHuman::FMergedMeshMapping::FLODVertexMap::IsValid() const
```

Результат определяет оператор != для левого операнда MergedMeshLODIndex и правого операнда INDEX_NONE.

AST · строки 128–131

```
130 Возвращает MergedMeshLODIndex != INDEX_NONE
```

<a id="sym-493992"></a>

## FMetaHumanCharacterEditorBuild::BuildMetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 158 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::BuildMetaHumanCharacter(TNotNull<class UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterEditorBuildParameters & InParams)
```

[Разбор связанной реализации](symbols-0491.md#sym-490130)

Комментарий исходника

```
For a given MetaHumanCharacter assembles the MetaHuman Blueprint along with other
MetaHuman assets (palette and instance).
@param InMetaHumanCharacter Character that we want to build
@param InParams Parameters that control the build process
```

<a id="sym-493993"></a>

## FMetaHumanCharacterEditorBuild::StripLODsFromMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 168 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::StripLODsFromMesh(TNotNull<class USkeletalMesh * > InSkeletalMesh,const TArray<int32> & InLODsToKeep)
```

[Разбор связанной реализации](symbols-0491.md#sym-490137)

Комментарий исходника

```
Remove LODs from a Skeletal Mesh and DNA if one is attached

@param InLODsToKeep Which LODs to keep in the mesh. If InLODsToKeep is empty, any of the LOD indices in is invalid or if there are more values
				   than the number of LODs in the skeletal mesh, this function does nothing.
```

<a id="sym-493994"></a>

## FMetaHumanCharacterEditorBuild::DownsizeTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 173 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::DownsizeTexture(TNotNull<class UTexture * > InTexture,int32 InTargetResolution,TNotNull<const ITargetPlatform * > InTargetPlatform)
```

[Разбор связанной реализации](symbols-0491.md#sym-490140)

Комментарий исходника

```
Downsize a texture it is larger than the target resolution
```

<a id="sym-493995"></a>

## FMetaHumanCharacterEditorBuild::MergeHeadAndBody_CreateAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 181 · prototype

```
UE_API USkeletalMesh * FMetaHumanCharacterEditorBuild::MergeHeadAndBody_CreateAsset(TNotNull<class USkeletalMesh * > InFaceMesh,TNotNull<class USkeletalMesh * > InBodyMesh,const FString & InAssetPathAndName,ELodUpdateOption InLodUpdateOption=ELodUpdateOption::All,UE::MetaHuman::FMergedMeshMapping * OutMeshMapping=nullptr)
```

[Разбор связанной реализации](symbols-0491.md#sym-490141)

Комментарий исходника

```
Merges body and face skeletal meshes. Resulting mesh will have only joints from the
body and skin weights from the face will be transferred to the body joints.

Resulting mesh will be standalone asset.
```

<a id="sym-493996"></a>

## FMetaHumanCharacterEditorBuild::MergeHeadAndBody_CreateTransient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 194 · prototype

```
UE_API USkeletalMesh * FMetaHumanCharacterEditorBuild::MergeHeadAndBody_CreateTransient(TNotNull<USkeletalMesh * > InFaceMesh,TNotNull<USkeletalMesh * > InBodyMesh,UObject * InOuter,ELodUpdateOption InLodUpdateOption=ELodUpdateOption::All,UE::MetaHuman::FMergedMeshMapping * OutMeshMapping=nullptr)
```

[Разбор связанной реализации](symbols-0491.md#sym-490142)

Комментарий исходника

```
Merges body and face skeletal meshes. Resulting mesh will have only joints from the
body and skin weights from the face will be transferred to the body joints.

Resulting mesh will be transient object on the given outer.
```

<a id="sym-493997"></a>

## FMetaHumanCharacterEditorBuild::GetDefaultPipelineClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 210 · prototype

```
TSoftClassPtr<UMetaHumanCollectionPipeline> FMetaHumanCharacterEditorBuild::GetDefaultPipelineClass(EMetaHumanDefaultPipelineType InPipelineType,EMetaHumanQualityLevel InQualityLevel)
```

[Разбор связанной реализации](symbols-0491.md#sym-490128)

Комментарий исходника

```
@brief Gets the default pipeline class for the given pipeline type and quality.

Default pipeline classes are defined in UMetaHumanCharacterPaletteProjectSettings

@param InPipelineType the type of pipeline to search for
@param InQualityLevel the quality level for the given pipeline type to search for
@return UMetaHumanCollectionPipeline class or null if no class found
```

<a id="sym-493998"></a>

## FMetaHumanCharacterEditorBuild::ReportMessageLogErrors

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 215 · prototype

```
void FMetaHumanCharacterEditorBuild::ReportMessageLogErrors(bool bWasSuccessful,const FText & InSuccessMessageText,const FText & FailureMessageText)
```

[Разбор связанной реализации](symbols-0491.md#sym-490129)

Комментарий исходника

```
Helper to report errors to the message log of the MetaHuman editor module.
```

<a id="sym-493999"></a>

## FMetaHumanCharacterEditorBuild::DuplicateDepedenciesToNewRoot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 231 · prototype

```
UE_API bool FMetaHumanCharacterEditorBuild::DuplicateDepedenciesToNewRoot(const TSet<UObject * > & InDependencies,const FString & InDependencyRootPath,TSet<UObject * > & InOutObjectsToReplaceWithin,TMap<UObject *,UObject * > & OutDuplicatedDependencies,TFunction<bool (const UObject *)> InIsAssetSupported)
```

[Разбор связанной реализации](symbols-0491.md#sym-490124)

Комментарий исходника

```
Duplicates the dependency objects to input root path and resolves any references as needed.
If a dependency object already exists in the root folder then it is not duplicated.

@param InDependencies set of all dependency objects to be duplicated
@param InDependencyRootPath new root folder for the dependencies to be copied
@param InOutObjectsToReplaceWithin set with all objects that reference the dependencies and need to resolve their references
@param OutDuplicatedDependencies map for every dependency to its new referenced object
@param InIsAssetSupported Callable to check if an asset should be duplicated
@return true if all dependencies were duplicated successfully, false if a fatal conflict was detected
```

<a id="sym-494000"></a>

## FMetaHumanCharacterEditorBuild::DeleteMaterialInstanceChildren

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 246 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::DeleteMaterialInstanceChildren(TNotNull<UMaterialInterface * > InParentMI,const TSet<UObject * > * InProtectedAssets=nullptr)
```

[Разбор связанной реализации](symbols-0491.md#sym-490126)

Комментарий исходника

```
Helper that deletes and MIDs & MICs that are children of the input MI.

@param InParentMI         Parent material whose loaded child MIDs/MICs should be marked garbage.
@param InProtectedAssets  Optional set of objects to skip even if they would otherwise match
                          IsChildOf(InParentMI). Used by DuplicateDepedenciesToNewRoot to keep
                          the canonical targets it just produced or reused alive across the sweep.
```

