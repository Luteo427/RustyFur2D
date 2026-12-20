# Записи 202001–203000

[По модулям](README.md) · [Предыдущий том](symbols-0202.md) · [Следующий том](symbols-0204.md)

<a id="sym-202001"></a>

## SDependencyRow::OnSelectedVariantSetChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 177 · function

```
void SDependencyRow::OnSelectedVariantSetChanged(TSharedPtr<FText> NewItem,ESelectInfo::Type SelectType)
```

AST · строки 177–224

```
179 Объявляет — UVariant* ParentVariant = ParentVariantPtr.Get();
180 Если (!NewItem.IsValid() || !Dependency || !ParentVariant)
182   Завершает вызов без значения
185 Объявляет — ULevelVariantSets* LevelVariantSets = ParentVariant->GetTypedOuter<ULevelVariantSets>();
186 Если (!LevelVariantSets)
188   Завершает вызов без значения
191 Перебор — for (UVariantSet* VariantSet : LevelVariantSets->GetVariantSets())
193   Если (VariantSet && VariantSet->GetDisplayText().EqualTo(*NewItem))
195     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantSetDependencyChanged", "Make variant '{0}' depend on variant set '{0}'"), ParentVariant->GetDisplayText(), VariantSet->GetDisplayText() ));
201     Вызывает ParentVariant->Modify()
203     Записывает в Dependency->VariantSet значение VariantSet
204     Записывает в Dependency->Variant значение nullptr
211     Перебор — for ( UVariant* Variant : VariantSet->GetVariants() )
213       Если ( ParentVariant->IsValidDependency( Variant ) )
215         Записывает в Dependency->Variant значение Variant
216         Выходит из ближайшего цикла или switch — break;
220     Вызывает RebuildVariantOptions()
221     Завершает вызов без значения
```

<a id="sym-202002"></a>

## SDependencyRow::OnSelectedVariantChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 226 · function

```
void SDependencyRow::OnSelectedVariantChanged(TSharedPtr<FText> NewItem,ESelectInfo::Type SelectType)
```

AST · строки 226–255

```
228 Объявляет — UVariant* ParentVariant = ParentVariantPtr.Get();
229 Если (!NewItem.IsValid() || !Dependency || !ParentVariant)
231   Завершает вызов без значения
234 Объявляет — UVariantSet* DependencyVariantSet = Dependency->VariantSet.Get();
235 Если (!DependencyVariantSet)
237   Завершает вызов без значения
240 Перебор — for (UVariant* Variant : DependencyVariantSet->GetVariants())
242   Если (Variant && Variant->GetDisplayText().EqualTo(*NewItem))
244     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("VariantDependencyChanged", "Make variant '{0}' depend on variant '{0}'"), ParentVariant->GetDisplayText(), Variant->GetDisplayText() ));
250     Вызывает ParentVariant->Modify()
251     Записывает в Dependency->Variant значение Variant
252     Завершает вызов без значения
```

<a id="sym-202003"></a>

## SDependencyRow::GetSelectedVariantSetOption

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 257 · function

```
FText SDependencyRow::GetSelectedVariantSetOption() const
```

AST · строки 257–273

```
259 Если (Dependency)
261   Если (UVariantSet* DependencyVariantSet = Dependency->VariantSet.Get())
265     Если (DependencyVariantSet->GetPackage() != GetTransientPackage())
267       Возвращает DependencyVariantSet->GetDisplayText()
272 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-202004"></a>

## SDependencyRow::GetSelectedVariantOption

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 275 · function

```
FText SDependencyRow::GetSelectedVariantOption() const
```

AST · строки 275–289

```
277 Если (Dependency)
279   Если (UVariant* DependencyVariant = Dependency->Variant.Get())
281     Если (DependencyVariant->GetPackage() != GetTransientPackage())
283       Возвращает DependencyVariant->GetDisplayText()
288 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-202005"></a>

## SDependencyRow::GetDependentVariantSetText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 291 · function

```
FText SDependencyRow::GetDependentVariantSetText() const
```

AST · строки 291–302

```
293 Если (UVariant* ParentVariant = ParentVariantPtr.Get())
295   Если (UVariantSet* ParentVariantSet = ParentVariant->GetParent())
297     Возвращает ParentVariantSet->GetDisplayText()
301 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-202006"></a>

## SDependencyRow::GetDependentVariantText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 304 · function

```
FText SDependencyRow::GetDependentVariantText() const
```

AST · строки 304–312

```
306 Если (UVariant* ParentVariant = ParentVariantPtr.Get())
308   Возвращает ParentVariant->GetDisplayText()
311 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-202007"></a>

## SDependencyRow::RebuildVariantSetOptions

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 314 · function

```
void SDependencyRow::RebuildVariantSetOptions()
```

AST · строки 314–358

```
316 Вызывает VariantSetOptions.Reset()
318 Объявляет — UVariant* ParentVariant = ParentVariantPtr.Get();
319 Если (!Dependency || !ParentVariant)
321   Завершает вызов без значения
324 Объявляет — ULevelVariantSets* LevelVariantSets = ParentVariant->GetTypedOuter<ULevelVariantSets>();
325 Если (!LevelVariantSets)
327   Завершает вызов без значения
330 Объявляет — UVariantSet* ParentVariantSet = ParentVariant->GetParent();
332 Вызывает VariantSetOptions.Reserve(LevelVariantSets->GetNumVariantSets())
333 Перебор — for (const UVariantSet* VariantSet : LevelVariantSets->GetVariantSets())
336   Если (VariantSet == ParentVariantSet)
338     Переходит к следующей итерации — continue;
342   Объявляет — bool bHasValidVariant = false;
343   Перебор — for ( const UVariant* Variant : VariantSet->GetVariants() )
345     Если ( ParentVariant->IsValidDependency( Variant ) )
347       Записывает в bHasValidVariant значение true
348       Выходит из ближайшего цикла или switch — break;
351   Если ( !bHasValidVariant )
353     Переходит к следующей итерации — continue;
356   Вызывает VariantSetOptions.Add(MakeShared<FText>(VariantSet->GetDisplayText()))
```

<a id="sym-202008"></a>

## SDependencyRow::RebuildVariantOptions

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 360 · function

```
void SDependencyRow::RebuildVariantOptions()
```

AST · строки 360–386

```
362 Вызывает VariantOptions.Reset()
364 Объявляет — UVariant* ParentVariant = ParentVariantPtr.Get();
365 Если (!Dependency || !ParentVariant)
367   Завершает вызов без значения
370 Объявляет — UVariantSet* VariantSet = Dependency->VariantSet.Get();
371 Если (!VariantSet)
373   Завершает вызов без значения
376 Вызывает VariantOptions.Reserve(VariantSet->GetNumVariants())
377 Перебор — for (const UVariant* Variant : VariantSet->GetVariants())
379   Если (!ParentVariant->IsValidDependency(Variant))
381     Переходит к следующей итерации — continue;
384   Вызывает VariantOptions.Add(MakeShared<FText>(Variant->GetDisplayText()))
```

<a id="sym-202009"></a>

## SDependencyRow::OnEnableRowToggled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.cpp, строка 388 · function

```
FReply SDependencyRow::OnEnableRowToggled()
```

AST · строки 388–403

```
390 Объявляет — UVariant* ParentVariant = ParentVariantPtr.Get();
391 Если (Dependency && ParentVariant)
393   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ToggleDependencyTransaction", "Toggle a dependency for variant '{0}'"), ParentVariant->GetDisplayText() ));
398   Вызывает ParentVariant->Modify()
399   Записывает в Dependency->bEnabled значение !Dependency->bEnabled
402 Возвращает FReply::Handled()
```

<a id="sym-202010"></a>

## FVariantDependencyModel::FVariantDependencyModel

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 19 · function

```
FVariantDependencyModel::FVariantDependencyModel(TWeakObjectPtr<UVariant> InParentVariant,FVariantDependency * InDependency,bool bInIsDependent,bool bInIsDivider)
```

AST · строки 19–28

```
24 Инициализирует — : ParentVariant(InParentVariant) , Dependency(InDependency) , bIsDependent(bInIsDependent) , bIsDivider(bInIsDivider)
28 Пустое тело функции.
```

<a id="sym-202011"></a>

## SDependencyRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 41 · function

```
SDependencyRow::SLATE_BEGIN_ARGS(SDependencyRow)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-202012"></a>

## SDependencyRow::SLATE_END_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 42 · prototype

```
SDependencyRow::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-202013"></a>

## SDependencyRow::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 48 · prototype

```
void SDependencyRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FVariantDependencyModelPtr InDependencyModel,bool bInteractionEnabled)
```

[Разбор связанной реализации](symbols-0202.md#sym-201995)

<a id="sym-202014"></a>

## SDependencyRow::GenerateWidgetForColumn

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 50 · prototype

```
TSharedRef<SWidget> SDependencyRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0202.md#sym-201996)

<a id="sym-202015"></a>

## SDependencyRow::OnSelectedVariantSetChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 53 · prototype

```
void SDependencyRow::OnSelectedVariantSetChanged(TSharedPtr<FText> NewItem,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0203.md#sym-202001)

<a id="sym-202016"></a>

## SDependencyRow::OnSelectedVariantChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 54 · prototype

```
void SDependencyRow::OnSelectedVariantChanged(TSharedPtr<FText> NewItem,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0203.md#sym-202002)

<a id="sym-202017"></a>

## SDependencyRow::GetSelectedVariantSetOption

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 56 · prototype

```
FText SDependencyRow::GetSelectedVariantSetOption() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202003)

<a id="sym-202018"></a>

## SDependencyRow::GetSelectedVariantOption

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 57 · prototype

```
FText SDependencyRow::GetSelectedVariantOption() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202004)

<a id="sym-202019"></a>

## SDependencyRow::GetDependentVariantSetText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 59 · prototype

```
FText SDependencyRow::GetDependentVariantSetText() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202005)

<a id="sym-202020"></a>

## SDependencyRow::GetDependentVariantText

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 60 · prototype

```
FText SDependencyRow::GetDependentVariantText() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202006)

<a id="sym-202021"></a>

## SDependencyRow::RebuildVariantSetOptions

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 62 · prototype

```
void SDependencyRow::RebuildVariantSetOptions()
```

[Разбор связанной реализации](symbols-0203.md#sym-202007)

<a id="sym-202022"></a>

## SDependencyRow::RebuildVariantOptions

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 63 · prototype

```
void SDependencyRow::RebuildVariantOptions()
```

[Разбор связанной реализации](symbols-0203.md#sym-202008)

<a id="sym-202023"></a>

## SDependencyRow::OnEnableRowToggled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 65 · prototype

```
FReply SDependencyRow::OnEnableRowToggled()
```

[Разбор связанной реализации](symbols-0203.md#sym-202009)

<a id="sym-202024"></a>

## SDependencyRow::OnGetEyeIconVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SDependencyRow.h, строка 66 · prototype

```
EVisibility SDependencyRow::OnGetEyeIconVisibility() const
```

[Разбор связанной реализации](symbols-0202.md#sym-202000)

<a id="sym-202025"></a>

## FSplitterValues::FSplitterValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 70 · function

```
FSplitterValues::FSplitterValues(FString & InSerialized)
```

AST · строки 70–83

```
72 Объявляет — TArray<FString> SplitString;
73 Вызывает InSerialized.ParseIntoArray(SplitString, TEXT(";"))
75 Если (SplitString.Num() != 3)
77   Завершает вызов без значения
80 Записывает в VariantColumn значение FCString::Atof(*SplitString[0])
81 Записывает в PropertyNameColumn значение FCString::Atof(*SplitString[1])
82 Записывает в PropertyValueColumn значение FCString::Atof(*SplitString[2])
```

<a id="sym-202026"></a>

## FSplitterValues::ToString

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 85 · function

```
FString FSplitterValues::ToString()
```

AST · строки 85–90

```
87 Возвращает FString::SanitizeFloat(VariantColumn) + TEXT(";") + FString::SanitizeFloat(PropertyNameColumn) + TEXT(";") + FString::SanitizeFloat(PropertyValueColumn)
```

<a id="sym-202027"></a>

## SVariantManager::MakeAddButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 92 · function

```
TSharedRef<SWidget> SVariantManager::MakeAddButton()
```

AST · строки 92–98

```
94 Возвращает SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("VariantSetPlusText", "Variant Set")) .OnClicked(this, &SVariantManager::OnAddVariantSetClicked)
```

<a id="sym-202028"></a>

## SVariantManager::GetMenuContextForLevelVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 100 · function

```
TSharedRef<SWidget> SVariantManager::GetMenuContextForLevelVariantSets()
```

AST · строки 100–127

```
102 Объявляет — FMenuBuilder Builder(true, MakeShared<FUICommandList>());
104 Объявляет — FAssetData AssetData;
105 Если (TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin())
107   Записывает в AssetData значение FAssetData(VariantManager->GetCurrentLevelVariantSets())
110 Вызывает Builder.AddWidget(PropertyCustomizationHelpers::MakeAssetPickerWithMenu( AssetData, false, {ULevelVariantSets::StaticClass()}, {}, FOnShouldFilterAsset(), FOnAssetSelected::CreateLambda([this](const FAssetData& AssetData) { if (AssetData.IsValid()) { AssetViewUtils::OpenEditorForAsset(AssetData.GetAsset()); } }), FSimpleDelegate()), FText::GetEmpty())
126 Возвращает Builder.MakeWidget()
```

<a id="sym-202029"></a>

## SVariantManager::GetMenuContextForLevelVariantSets::__anon731270020102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 117 · function

```
SVariantManager::GetMenuContextForLevelVariantSets::__anon731270020102(const FAssetData& AssetData)
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [this]
118 Если (AssetData.IsValid())
120   Вызывает AssetViewUtils::OpenEditorForAsset(AssetData.GetAsset())
```

<a id="sym-202030"></a>

## SVariantManager::MakeLevelVariantSetsComboButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 129 · function

```
TSharedRef<SWidget> SVariantManager::MakeLevelVariantSetsComboButton()
```

AST · строки 129–237

```
131 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 8.0f, 2.0f) [ SNew(STextBlock) .Text(NSLOCTEXT("SVariantManager", "Asset", "Asset:")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDropWithReason_Static(&SVariantManager::OnAreAssetsAcceptableForVariantManager) .OnAssetsDropped(this, &SVariantManager::OnAssetDroppedForVariantManager) [ SNew(SComboButton) .OnGetMenuContent(this, &SVariantManager::GetMenuContextForLevelVariantSets) .ButtonContent() [ SNew(SBorder) .BorderBackgroundColor(FSlateColor(FColor::Black)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(FVariantManagerStyle::Get().GetBrush("VariantManager.Icon.Small")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16, 16)) ] +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() -> FText { TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin(); if (VarMan.IsValid() && VarMan->GetCurrentLevelVariantSets()) { return FText::FromName(VarMan->GetCurrentLevelVariantSets()->GetFName()); } return NSLOCTEXT("SVariantManager", "NoAssetSelected", "No asset selected"); }) .OverflowPolicy(GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis ? TOptional(ETextOverflowPolicy::MiddleEllipsis) : NullOpt) ] ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(LOCTEXT( "UseButtonToolTipText", "Use Selected Asset from Content Browser")) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Static(&SVariantManager::OnUseSelectedAssetFromContentBrowserForCurrentLevelVariantSet) .ContentPadding(0.0f) .IsFocusable(true) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Use")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(LOCTEXT( "BrowseButtonToolTipText", "Browse to Asset in Content Browser")) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked( this, &SVariantManager::OnBrowseToCurrentLevelVariantSet) .ContentPadding(0.0f) .IsFocusable(true) [ SNew( SImage ) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-202031"></a>

## SVariantManager::MakeLevelVariantSetsComboButton::__anon731270020202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 174 · function

```
FText SVariantManager::MakeLevelVariantSetsComboButton::__anon731270020202()
```

Лямбда AST · строки 174–182

```
173 Захват лямбды — [this]
175 Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
176 Если (VarMan.IsValid() && VarMan->GetCurrentLevelVariantSets())
178   Возвращает FText::FromName(VarMan->GetCurrentLevelVariantSets()->GetFName())
181 Возвращает NSLOCTEXT("SVariantManager", "NoAssetSelected", "No asset selected")
```

<a id="sym-202032"></a>

## SVariantManager::MakeCapturedPropertyRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 239 · function

```
TSharedRef<ITableRow> SVariantManager::MakeCapturedPropertyRow(TSharedPtr<FVariantManagerPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 239–242

```
241 Возвращает SNew(SVariantManagerTableRow, OwnerTable, StaticCastSharedPtr<FVariantManagerDisplayNode>(Item).ToSharedRef())
```

<a id="sym-202033"></a>

## SVariantManager::MakeCapturedPropertyRowWithColumns

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 244 · function

```
TSharedRef<ITableRow> SVariantManager::MakeCapturedPropertyRowWithColumns(TSharedPtr<FVariantManagerPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 244–249

```
248 Возвращает SNew(SVariantManagerMultiColumnPropertyTableRow, OwnerTable, Item.ToSharedRef())
```

<a id="sym-202034"></a>

## SVariantManager::OnPropertyListContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 251 · function

```
TSharedPtr<SWidget> SVariantManager::OnPropertyListContextMenuOpening() const
```

AST · строки 251–267

```
253 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
254 Вызывает CapturedPropertyListView->GetSelectedItems(SelectedNodes)
256 Если (SelectedNodes.Num() > 0)
258   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
259   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetPropertyListCommandBindings());
261   Вызывает SelectedNodes[0]->BuildContextMenu(MenuBuilder)
263   Возвращает MenuBuilder.MakeWidget()
266 Возвращает nullptr
```

<a id="sym-202035"></a>

## SVariantManager::OnOutlinerNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 269 · function

```
void SVariantManager::OnOutlinerNodeSelectionChanged()
```

Передаёт управление RefreshActorList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает RefreshActorList()
```

<a id="sym-202036"></a>

## SVariantManager::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 274 · function

```
void SVariantManager::Construct(const FArguments & InArgs,TSharedRef<FVariantManager> InVariantManager)
```

AST · строки 274–564

```
276 Записывает в VariantManagerPtr значение InVariantManager
278 Записывает в bAutoCaptureProperties значение false
280 Записывает в HeaderStyle значение &FAppStyle::Get().GetWidgetStyle<FTableColumnHeaderStyle>("TableView.Header.Column")
281 Записывает в SplitterStyle значение &FAppStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter")
283 Вызывает CreateCommandBindings()
285 Вызывает SAssignNew(NodeTreeView, SVariantManagerNodeTreeView, InVariantManager->GetNodeTree())
287 Вызывает SAssignNew(ActorListView, SVariantManagerActorListView, InVariantManager) .ListItemsSource(&DisplayedActors)
290 Объявляет — FString SplitterValuesString;
291 Если (GConfig->GetString(TEXT("VariantManager"), TEXT("SplitterValues"), SplitterValuesString, GEditorPerProjectIni))
293   Записывает в SplitterValues значение FSplitterValues(SplitterValuesString)
296 Записывает в PropertiesNameColumnWidth значение SplitterValues.PropertyNameColumn
297 Записывает в PropertiesValueColumnWidth значение 1.0f - SplitterValues.PropertyNameColumn
299 Записывает в PropertiesColumnSizeData.NameColumnWidth значение TAttribute<float>( this, &SVariantManager::OnGetPropertiesNameColumnWidth )
300 Записывает в PropertiesColumnSizeData.ValueColumnWidth значение TAttribute<float>( this, &SVariantManager::OnGetPropertiesValueColumnWidth )
301 Записывает в PropertiesColumnSizeData.OnSplitterNameColumnChanged значение SSplitter::FOnSlotResized::CreateLambda( [ this ]( float InNewWidth ) { PropertiesNameColumnWidth = InNewWidth; })
305 Записывает в PropertiesColumnSizeData.OnSplitterValueColumnChanged значение SSplitter::FOnSlotResized::CreateLambda([this](float InNewWidth) { PropertiesValueColumnWidth = InNewWidth; })
310 Вызывает InVariantManager->GetSelection().GetOnOutlinerNodeSelectionChanged().AddSP(this, &SVariantManager::OnOutlinerNodeSelectionChanged)
311 Вызывает InVariantManager->GetSelection().GetOnActorNodeSelectionChanged().AddSP(this, &SVariantManager::OnActorNodeSelectionChanged)
313 Вызывает UVariant::OnDependenciesUpdated.AddSP(this, &SVariantManager::OnVariantDependenciesUpdated)
316 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &SVariantManager::OnObjectTransacted)
317 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SVariantManager::OnObjectPropertyChanged)
318 Записывает в OnPreObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddRaw(this, &SVariantManager::OnPreObjectPropertyChanged)
320 Записывает в OnBeginPieHandle значение FEditorDelegates::BeginPIE.AddRaw(this, &SVariantManager::OnPieEvent)
321 Записывает в OnEndPieHandle значение FEditorDelegates::EndPIE.AddRaw(this, &SVariantManager::OnPieEvent)
323 Записывает в OnEditorSelectionChangedHandle значение USelection::SelectionChangedEvent.AddRaw(this, &SVariantManager::OnEditorSelectionChanged)
327 Записывает в OnBlueprintCompiledHandle значение GEditor->OnBlueprintCompiled().AddSP(this, &SVariantManager::OnBlueprintCompiled)
329 Записывает в OnVariantThumbnailUpdatedHandle значение UVariant::OnThumbnailUpdated.AddLambda([this](UVariant* Variant) { OnThumbnailChanged(Variant); })
334 Записывает в OnVariantSetThumbnailUpdatedHandle значение UVariantSet::OnThumbnailUpdated.AddLambda([this](UVariantSet* VariantSet) { OnThumbnailChanged(VariantSet); })
339 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
341   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
342   Записывает в OnMapChangedHandle значение LevelEditorModule.OnMapChanged().AddSP(this, &SVariantManager::OnMapChanged)
345 Вызывает RightTreeRootItems.Empty()
346 Вызывает RightTreeRootItems.Add(MakeShared<ERightTreeRowType>(ERightTreeRowType::DependenciesHeader))
348 Объявляет — TSharedPtr<SHeaderRow> CollapsedHeader = SNew( SHeaderRow ).Visibility( EVisibility::Collapsed );
350 Объявляет — TSharedRef< STreeView<TSharedRef<ERightTreeRowType>> > RightTree = SNew(STreeView<TSharedRef<ERightTreeRowType>>) .TreeItemsSource( &RightTreeRootItems ) .SelectionMode( ESelectionMode::None ) .HeaderRow( CollapsedHeader ) .AllowOverscroll( EAllowOverscroll::No ) .IsEnabled_Lambda([this]() { TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin(); if (PinnedVariantManager.IsValid()) { return PinnedVariantManager->GetSelection().GetSelectedOutlinerNodes().Num() > 0; } return false; }) .OnGenerateRow( this, &SVariantManager::GenerateRightTreeRow ) .OnGetChildren_Lambda([this]( TSharedRef<ERightTreeRowType> InRowType, TArray<TSharedRef<ERightTreeRowType>>& OutChildren ) { OutChildren.Empty(); if ( *InRowType == ERightTreeRowType::PropertiesHeader ) { OutChildren.Add( MakeShared<ERightTreeRowType>( ERightTreeRowType::PropertiesContent ) ); } else if ( *InRowType == ERightTreeRowType::DependenciesHeader ) { OutChildren.Add( MakeShared<ERightTreeRowType>( ERightTreeRowType::DependenciesContent ) ); } });
379 Перебор — for ( const TSharedRef<ERightTreeRowType>& Item : RightTreeRootItems )
381   Вызывает RightTree->SetItemExpansion(Item, true)
384 Объявляет — const float BorderThickness = FVariantManagerStyle::Get().GetFloat("VariantManager.Spacings.BorderThickness");
384 Операция — ;
386 Объявляет — const bool bUseNewAssetPicker = UE::VariantManager::Get_CVar_VariantManager_AssetPicker().GetValueOnGameThread();
387 Объявляет — TSharedRef<SWidget> VariantSetsComboBox = bUseNewAssetPicker ? MakeLevelVariantSetsComboButton() : SNullWidget::NullWidget;
388 Объявляет — TSharedRef<SWidget> OldSearchBox = bUseNewAssetPicker ? SNullWidget::NullWidget : SNew(SSearchBox) .HintText(LOCTEXT("VariantManagerFilterText", "Search Variant")) .OnTextChanged(this, &SVariantManager::OnOutlinerSearchChanged) .MinDesiredWidth(200);
392 Объявляет — TSharedRef<SWidget> NewSearchBox = !bUseNewAssetPicker ? SNullWidget::NullWidget : SNew(SSearchBox) .HintText(LOCTEXT("VariantManagerFilterText", "Search Variant")) .OnTextChanged(this, &SVariantManager::OnOutlinerSearchChanged) .MinDesiredWidth(200);
397 Операция — ChildSlot [ SNew(SVerticalBox) // Main header bar (+ Variant Set button and etc) +SVerticalBox::Slot() .MaxHeight(VM_COMMON_HEADER_MAX_HEIGHT) .AutoHeight() .Padding(FMargin(VM_COMMON_PADDING, VM_COMMON_PADDING, 0.0f, VM_COMMON_PADDING)) [ SNew(SBox) .HeightOverride(VM_COMMON_HEADER_MAX_HEIGHT) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, VM_COMMON_PADDING+2.0f, 1.f)) .AutoWidth() [ VariantSetsComboBox ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, VM_COMMON_PADDING+2.0f, 1.f)) .AutoWidth() [ MakeAddButton() ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ OldSearchBox ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(0.f, 0.f, VM_COMMON_PADDING+2.0f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(& FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .ToolTipText(LOCTEXT("AutoCaptureTooltip", "Enable or disable auto-capturing properties")) .IsChecked_Lambda([&bAutoCaptureProperties = bAutoCaptureProperties]() { return bAutoCaptureProperties ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bAutoCaptureProperties = bAutoCaptureProperties](const ECheckBoxState NewState) { bAutoCaptureProperties = NewState == ECheckBoxState::Checked; }) [ SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FVariantManagerStyle::Get().GetBrush("VariantManager.AutoCapture.Icon")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(8.f, 0.5f, 0.f, 0.f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle< FTextBlockStyle >("SmallButtonText")) .Justification(ETextJustify::Center) .Text(LOCTEXT("VariantManagerAutoCapture", "Auto Capture")) ] ] ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(3) .SeparatorImage(&SplitterStyle->HandleNormalBrush) ] + SVerticalBox::Slot() .VAlign( VAlign_Fill ) .FillHeight( 1.0f ) [ SNew(SBox) [ SAssignNew(MainSplitter, SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(BorderThickness) .HitDetectionSplitterHandleSize(BorderThickness) // VariantSet/Variant column +SSplitter::Slot() .Value(SplitterValues.VariantColumn) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(10, 7, 8, 8)) [ NewSearchBox ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, NodeTreeView.ToSharedRef()) [ SNew(SBox) // Very important to prevent the tree from expanding freely [ NodeTreeView.ToSharedRef() ] ] ] ] // Properties/Dependencies column + SSplitter::Slot() .Value( 1.0f - SplitterValues.VariantColumn ) [ SNew(SSplitter) .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(BorderThickness) .HitDetectionSplitterHandleSize(BorderThickness) + SSplitter::Slot() [ GenerateRightTreePropertiesRowContent() ] + SSplitter::Slot() [ RightTree ] ] ] ] ]
561 Вызывает SortItems()
563 Вызывает RefreshVariantTree()
```

<a id="sym-202037"></a>

## SVariantManager::Construct::__anon731270020302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 302 · function

```
SVariantManager::Construct::__anon731270020302( float InNewWidth )
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [ this ]
303 Записывает в PropertiesNameColumnWidth значение InNewWidth
```

<a id="sym-202038"></a>

## SVariantManager::Construct::__anon731270020402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 306 · function

```
SVariantManager::Construct::__anon731270020402(float InNewWidth)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Записывает в PropertiesValueColumnWidth значение InNewWidth
```

<a id="sym-202039"></a>

## SVariantManager::Construct::__anon731270020502

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 330 · function

```
SVariantManager::Construct::__anon731270020502(UVariant* Variant)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [this]
331 Вызывает OnThumbnailChanged(Variant)
```

<a id="sym-202040"></a>

## SVariantManager::Construct::__anon731270020602

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 335 · function

```
SVariantManager::Construct::__anon731270020602(UVariantSet* VariantSet)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this]
336 Вызывает OnThumbnailChanged(VariantSet)
```

<a id="sym-202041"></a>

## SVariantManager::Construct::__anon731270020702

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 356 · function

```
SVariantManager::Construct::__anon731270020702()
```

Лямбда AST · строки 356–363

```
355 Захват лямбды — [this]
357 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
358 Если (PinnedVariantManager.IsValid())
360   Возвращает PinnedVariantManager->GetSelection().GetSelectedOutlinerNodes().Num() > 0
362 Возвращает false
```

<a id="sym-202042"></a>

## SVariantManager::Construct::__anon731270020802

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 366 · function

```
SVariantManager::Construct::__anon731270020802( TSharedRef<ERightTreeRowType> InRowType, TArray<TSharedRef<ERightTreeRowType>>& OutChildren )
```

Лямбда AST · строки 366–376

```
365 Захват лямбды — [this]
367 Вызывает OutChildren.Empty()
368 Если ( *InRowType == ERightTreeRowType::PropertiesHeader )
370   Вызывает OutChildren.Add( MakeShared<ERightTreeRowType>( ERightTreeRowType::PropertiesContent ) )
372 Иначе
372   Если ( *InRowType == ERightTreeRowType::DependenciesHeader )
374     Вызывает OutChildren.Add( MakeShared<ERightTreeRowType>( ERightTreeRowType::DependenciesContent ) )
```

<a id="sym-202043"></a>

## SVariantManager::Construct::__anon731270020902

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 453 · function

```
SVariantManager::Construct::__anon731270020902()
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [&bAutoCaptureProperties = bAutoCaptureProperties]
454 Возвращает bAutoCaptureProperties ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-202044"></a>

## SVariantManager::Construct::__anon731270020a02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 457 · function

```
SVariantManager::Construct::__anon731270020a02(const ECheckBoxState NewState)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [&bAutoCaptureProperties = bAutoCaptureProperties]
458 Записывает в bAutoCaptureProperties значение NewState == ECheckBoxState::Checked
```

<a id="sym-202045"></a>

## SVariantManager::~SVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 566 · function

```
SVariantManager::~SVariantManager()
```

AST · строки 566–620

```
568 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
570 Вызывает GEditor->OnBlueprintCompiled().Remove(OnBlueprintCompiledHandle)
571 Вызывает OnBlueprintCompiledHandle.Reset()
573 Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
574 Вызывает OnObjectTransactedHandle.Reset()
576 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
577 Вызывает OnObjectPropertyChangedHandle.Reset()
579 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Remove(OnPreObjectPropertyChangedHandle)
580 Вызывает OnPreObjectPropertyChangedHandle.Reset()
582 Вызывает FEditorDelegates::BeginPIE.Remove(OnBeginPieHandle)
583 Вызывает OnBeginPieHandle.Reset()
585 Вызывает FEditorDelegates::EndPIE.Remove(OnEndPieHandle)
586 Вызывает OnEndPieHandle.Reset()
588 Вызывает USelection::SelectionChangedEvent.Remove(OnEditorSelectionChangedHandle)
589 Вызывает OnEditorSelectionChangedHandle.Reset()
591 Вызывает UVariant::OnDependenciesUpdated.RemoveAll(this)
593 Вызывает UVariant::OnThumbnailUpdated.Remove(OnVariantThumbnailUpdatedHandle)
594 Вызывает OnVariantThumbnailUpdatedHandle.Reset()
596 Вызывает UVariantSet::OnThumbnailUpdated.Remove(OnVariantSetThumbnailUpdatedHandle)
597 Вызывает OnVariantSetThumbnailUpdatedHandle.Reset()
599 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
601   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
602   Вызывает LevelEditorModule.OnMapChanged().Remove(OnMapChangedHandle)
603   Вызывает OnMapChangedHandle.Reset()
607 Если ( MainSplitter )
609   Объявляет — FChildren* MainSlots = MainSplitter->GetChildren();
610   Если (MainSlots->Num() > 0)
612     Объявляет — FSplitterValues Values;
613     Записывает в Values.VariantColumn значение MainSplitter->SlotAt(0).GetSizeValue()
614     Записывает в Values.PropertyNameColumn значение OnGetPropertiesNameColumnWidth()
615     Записывает в Values.PropertyValueColumn значение OnGetPropertiesValueColumnWidth()
617     Вызывает GConfig->SetString(TEXT("VariantManager"), TEXT("SplitterValues"), *Values.ToString(), GEditorPerProjectIni)
```

<a id="sym-202046"></a>

## SVariantManager::CreateCommandBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 622 · function

```
void SVariantManager::CreateCommandBindings()
```

AST · строки 622–811

```
624 Записывает в VariantTreeCommandBindings значение MakeShareable(new FUICommandList)
625 Записывает в ActorListCommandBindings значение MakeShareable(new FUICommandList)
626 Записывает в PropertyListCommandBindings значение MakeShareable(new FUICommandList)
628 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SVariantManager::CutSelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCutVariantTree) )
634 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SVariantManager::CopySelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCopyVariantTree) )
640 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SVariantManager::PasteSelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanPasteVariantTree) )
646 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SVariantManager::DeleteSelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanDeleteVariantTree) )
652 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SVariantManager::DuplicateSelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanDuplicateVariantTree) )
658 Вызывает VariantTreeCommandBindings->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SVariantManager::RenameSelectionVariantTree), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRenameVariantTree) )
664 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().AddVariantSetCommand, FExecuteAction::CreateSP(this, &SVariantManager::CreateNewVariantSet), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCreateNewVariantSet) )
670 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().SwitchOnSelectedVariantCommand, FExecuteAction::CreateSP(this, &SVariantManager::SwitchOnSelectedVariant), FCanExecuteAction::CreateSP(this, &SVariantManager::CanSwitchOnVariant) )
676 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().CreateThumbnailCommand, FExecuteAction::CreateSP(this, &SVariantManager::CreateThumbnail), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCreateThumbnail) )
682 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().SelectThumbnailAssetCommand, FExecuteAction::CreateSP(this, &SVariantManager::SelectThumbnailAsset), FCanExecuteAction::CreateSP(this, &SVariantManager::CanLoadThumbnail) )
688 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().LoadThumbnailCommand, FExecuteAction::CreateSP(this, &SVariantManager::LoadThumbnail), FCanExecuteAction::CreateSP(this, &SVariantManager::CanLoadThumbnail) )
694 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().ClearThumbnailCommand, FExecuteAction::CreateSP(this, &SVariantManager::ClearThumbnail), FCanExecuteAction::CreateSP(this, &SVariantManager::CanClearThumbnail) )
702 Вызывает VariantTreeCommandBindings->MapAction( FVariantManagerEditorCommands::Get().AddSelectedActorsCommand, FExecuteAction::CreateSP(this, &SVariantManager::AddEditorSelectedActorsToVariant), FCanExecuteAction::CreateSP(this, &SVariantManager::CanAddEditorSelectedActorsToVariant) )
708 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SVariantManager::CutSelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCutActorList) )
714 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SVariantManager::CopySelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCopyActorList) )
720 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SVariantManager::PasteSelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanPasteActorList) )
726 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SVariantManager::DeleteSelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanDeleteActorList) )
732 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SVariantManager::DuplicateSelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanDuplicateActorList) )
738 Вызывает ActorListCommandBindings->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SVariantManager::RenameSelectionActorList), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRenameActorList) )
746 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().AddSelectedActorsCommand, FExecuteAction::CreateSP(this, &SVariantManager::AddEditorSelectedActorsToVariant), FCanExecuteAction::CreateSP(this, &SVariantManager::CanAddEditorSelectedActorsToVariant) )
752 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().AddPropertyCaptures, FExecuteAction::CreateSP(this, &SVariantManager::CaptureNewPropertiesFromSelectedActors), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCaptureNewPropertiesFromSelectedActors) )
758 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().AddFunction, FExecuteAction::CreateSP(this, &SVariantManager::AddFunctionCaller), FCanExecuteAction::CreateSP(this, &SVariantManager::CanAddFunctionCaller) )
764 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RebindActorDisabled, FExecuteAction::CreateLambda([](){}), FCanExecuteAction::CreateLambda([](){ return false; }) )
770 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RebindToSelected, FExecuteAction::CreateSP(this, &SVariantManager::RebindToSelectedActor), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRebindToSelectedActor) )
776 Вызывает ActorListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RemoveActorBindings, FExecuteAction::CreateSP(this, &SVariantManager::RemoveActorBindings), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRemoveActorBindings) )
782 Вызывает PropertyListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().ApplyProperty, FExecuteAction::CreateSP(this, &SVariantManager::ApplyProperty), FCanExecuteAction::CreateSP(this, &SVariantManager::CanApplyProperty) )
788 Вызывает PropertyListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RecordProperty, FExecuteAction::CreateSP(this, &SVariantManager::RecordProperty), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRecordProperty) )
794 Вызывает PropertyListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RemoveCapture, FExecuteAction::CreateSP(this, &SVariantManager::RemoveCapture), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRemoveCapture) )
800 Вызывает PropertyListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().CallFunction, FExecuteAction::CreateSP(this, &SVariantManager::CallDirectorFunction), FCanExecuteAction::CreateSP(this, &SVariantManager::CanCallDirectorFunction) )
806 Вызывает PropertyListCommandBindings->MapAction( FVariantManagerEditorCommands::Get().RemoveFunction, FExecuteAction::CreateSP(this, &SVariantManager::RemoveDirectorFunctionCaller), FCanExecuteAction::CreateSP(this, &SVariantManager::CanRemoveDirectorFunctionCaller) )
```

<a id="sym-202047"></a>

## SVariantManager::CreateCommandBindings::__anon731270020b02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 766 · function

```
SVariantManager::CreateCommandBindings::__anon731270020b02()
```

Лямбда AST · строки 766–766

```
766 Захват лямбды — []
766 Пустое тело функции.
```

<a id="sym-202048"></a>

## SVariantManager::CreateCommandBindings::__anon731270020c02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 767 · function

```
SVariantManager::CreateCommandBindings::__anon731270020c02()
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — []
767 Возвращает false
```

<a id="sym-202049"></a>

## SVariantManager::AddEditorSelectedActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 813 · function

```
void SVariantManager::AddEditorSelectedActorsToVariant()
```

AST · строки 813–851

```
815 Объявляет — TArray<AActor*> Actors;
816 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
817 Цикл — for (FSelectionIterator SelectedObject(*Selection); SelectedObject; ++SelectedObject)
819   Если (AActor* SelectedActor = Cast<AActor>(*SelectedObject))
821     Вызывает Actors.Add(SelectedActor)
825 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
826 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>>& Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
828 Объявляет — TArray<UVariant*> SelectedVariants;
829 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : Nodes)
831   Если (Node->GetType() == EVariantManagerNodeType::Variant)
833     Объявляет — TSharedPtr<FVariantManagerVariantNode> SomeNodeAsVariant = StaticCastSharedRef<FVariantManagerVariantNode>(Node);
835     Если (SomeNodeAsVariant.IsValid())
837       Вызывает SelectedVariants.Add(&SomeNodeAsVariant->GetVariant())
842 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddEditorSelectedActorsToVariantTransaction", "Add {0} actor {0}|plural(one=binding,other=bindings) to {1} {1}|plural(one=variant,other=variants)"), Actors.Num(), SelectedVariants.Num() ));
848 Вызывает VariantManager->CreateObjectBindingsAndCaptures(Actors, SelectedVariants)
850 Вызывает RefreshActorList()
```

<a id="sym-202050"></a>

## SVariantManager::CanAddEditorSelectedActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 853 · function

```
bool SVariantManager::CanAddEditorSelectedActorsToVariant()
```

AST · строки 853–896

```
855 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
856 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>>& Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
859 Объявляет — TArray<UVariant*> SelectedVariants;
860 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : Nodes)
862   Если (Node->GetType() == EVariantManagerNodeType::Variant)
864     Объявляет — TSharedPtr<FVariantManagerVariantNode> SomeNodeAsVariant = StaticCastSharedRef<FVariantManagerVariantNode>(Node);
865     Если (SomeNodeAsVariant.IsValid())
867       Вызывает SelectedVariants.Add(&SomeNodeAsVariant->GetVariant())
873 Объявляет — TArray<TWeakObjectPtr<AActor>> SelectedActors;
874 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
875 Цикл — for (FSelectionIterator SelectedObject(*Selection); SelectedObject; ++SelectedObject)
877   Объявляет — AActor* SelectedActor = Cast<AActor>(*SelectedObject);
878   Если (SelectedActor)
880     Вызывает SelectedActors.Add(SelectedActor)
885 Перебор — for (UVariant* Var : SelectedVariants)
887   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
888   Вызывает VariantManager->CanAddActorsToVariant(SelectedActors, Var, ActorsWeCanAdd)
890   Если (ActorsWeCanAdd.Num() > 0)
892     Возвращает true
895 Возвращает false
```

<a id="sym-202051"></a>

## SVariantManager::CreateNewVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 898 · function

```
void SVariantManager::CreateNewVariantSet()
```

AST · строки 898–907

```
900 Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
901 Если (VarMan.IsValid())
903   Вызывает VarMan->CreateVariantSet(VarMan->GetCurrentLevelVariantSets())
905   Вызывает RefreshVariantTree()
```

<a id="sym-202052"></a>

## SVariantManager::CanCreateNewVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 909 · function

```
bool SVariantManager::CanCreateNewVariantSet()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 909–912

```
911 Возвращает true
```

<a id="sym-202053"></a>

## CopySelectionVariantTreeInternal

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 915 · function

```
void CopySelectionVariantTreeInternal(TSharedPtr<FVariantManager> VariantManager,TArray<UVariant * > & InCopiedVariants,TArray<UVariantSet * > & InCopiedVariantSets)
```

AST · строки 915–951

```
917 Вызывает FVariantManagerClipboard::Empty()
922 Объявляет — TArray<UVariant*> OriginalVariants;
923 Объявляет — TArray<UVariant*> NewVariants;
926 Перебор — for (UVariantSet* VariantSet : InCopiedVariantSets)
928   Объявляет — UVariantSet* NewVariantSet = DuplicateObject(VariantSet, nullptr);
929   Вызывает FVariantManagerClipboard::Push(NewVariantSet)
931   Вызывает OriginalVariants.Append(VariantSet->GetVariants())
932   Вызывает NewVariants.Append(NewVariantSet->GetVariants())
934 Перебор — for (UVariant* Variant : InCopiedVariants)
937   Если (InCopiedVariantSets.Contains(Variant->GetParent()))
939     Переходит к следующей итерации — continue;
943   Объявляет — UVariant* NewVariant = DuplicateObject(Variant, nullptr);
944   Вызывает FVariantManagerClipboard::Push(NewVariant)
946   Вызывает OriginalVariants.Add(Variant)
947   Вызывает NewVariants.Add(NewVariant)
950 Вызывает VariantManager->CopyVariantThumbnails(NewVariants, OriginalVariants)
```

<a id="sym-202054"></a>

## SVariantManager::CutSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 953 · function

```
void SVariantManager::CutSelectionVariantTree()
```

AST · строки 953–981

```
955 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
956 Если (!VariantManager.IsValid())
958   Завершает вызов без значения
961 Объявляет — TArray<UVariant*> CopiedVariants;
962 Объявляет — TArray<UVariantSet*> CopiedVariantSets;
963 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(CopiedVariants, CopiedVariantSets)
965 Вызывает CopySelectionVariantTreeInternal(VariantManager, CopiedVariants, CopiedVariantSets)
969 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("CutSelectionVariantTreeTransaction", "Cut {0} {0}|plural(one=variant,other=variants) and {1} variant {1}|plural(one=set,other=sets)"), CopiedVariants.Num(), CopiedVariantSets.Num() ));
976 Вызывает VariantManager->RemoveVariantsFromParent(CopiedVariants)
977 Вызывает VariantManager->RemoveVariantSetsFromParent(CopiedVariantSets)
979 Вызывает RefreshVariantTree()
980 Вызывает RefreshActorList()
```

<a id="sym-202055"></a>

## SVariantManager::CopySelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 983 · function

```
void SVariantManager::CopySelectionVariantTree()
```

AST · строки 983–996

```
985 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
986 Если (!VariantManager.IsValid())
988   Завершает вызов без значения
991 Объявляет — TArray<UVariant*> CopiedVariants;
992 Объявляет — TArray<UVariantSet*> CopiedVariantSets;
993 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(CopiedVariants, CopiedVariantSets)
995 Вызывает CopySelectionVariantTreeInternal(VariantManager, CopiedVariants, CopiedVariantSets)
```

<a id="sym-202056"></a>

## SVariantManager::PasteSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 998 · function

```
void SVariantManager::PasteSelectionVariantTree()
```

AST · строки 998–1110

```
1000 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1001 Если (!VariantManager.IsValid())
1003   Завершает вызов без значения
1006 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> SelectedNodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1007 Объявляет — ULevelVariantSets* LevelVarSets = VariantManager->GetCurrentLevelVariantSets();
1012 Объявляет — TArray<UVariant*> OriginalVariants;
1013 Объявляет — TArray<UVariant*> NewVariants;
1015 Объявляет — const TArray<TStrongObjectPtr<UVariantSet>>& CopiedVariantSets = FVariantManagerClipboard::GetVariantSets();
1016 Объявляет — const TArray<TStrongObjectPtr<UVariant>>& CopiedVariants = FVariantManagerClipboard::GetVariants();
1018 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("PasteSelectionVariantTreeTransaction", "Paste {0} {0}|plural(one=variant,other=variants) and {1} variant {1}|plural(one=set,other=sets)"), CopiedVariants.Num(), CopiedVariantSets.Num() ));
1025 Объявляет — TArray<UVariantSet*> VarSetsToAdd;
1026 Перебор — for (const TStrongObjectPtr<UVariantSet>& CopiedVarSet : CopiedVariantSets)
1029   Объявляет — UVariantSet* NewVariantSet = DuplicateObject(CopiedVarSet.Get(), nullptr);
1030   Вызывает VarSetsToAdd.Add(NewVariantSet)
1032   Вызывает OriginalVariants.Append(CopiedVarSet.Get()->GetVariants())
1033   Вызывает NewVariants.Append(NewVariantSet->GetVariants())
1035 Вызывает VariantManager->AddVariantSets(VarSetsToAdd, LevelVarSets)
1038 Если (CopiedVariants.Num() > 0)
1040   Объявляет — TSharedPtr<FVariantManagerVariantSetNode> FirstVarSetNodeWeFound(nullptr);
1043   Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& SelectedNode : SelectedNodes)
1045     Если (SelectedNode->GetType() == EVariantManagerNodeType::VariantSet)
1047       Записывает в FirstVarSetNodeWeFound значение StaticCastSharedRef<FVariantManagerVariantSetNode>(SelectedNode)
1048       Если (FirstVarSetNodeWeFound.IsValid())
1050         Выходит из ближайшего цикла или switch — break;
1057   Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& SelectedNode : SelectedNodes)
1059     Если (SelectedNode->GetType() == EVariantManagerNodeType::Variant)
1061       Объявляет — TSharedPtr<FVariantManagerVariantNode> SomeVariantNode = StaticCastSharedRef<FVariantManagerVariantNode>(SelectedNode);
1062       Если (SomeVariantNode.IsValid())
1064         Записывает в FirstVarSetNodeWeFound значение StaticCastSharedPtr<FVariantManagerVariantSetNode>(SomeVariantNode->GetParent())
1069   Объявляет — UVariantSet* TargetVarSet = nullptr;
1072   Если (FirstVarSetNodeWeFound.IsValid())
1074     Записывает в TargetVarSet значение &FirstVarSetNodeWeFound->GetVariantSet()
1076   Если (TargetVarSet == nullptr)
1078     Записывает в TargetVarSet значение VariantManager->CreateVariantSet(LevelVarSets)
1082   Объявляет — TArray<UVariant*> VariantsToAdd;
1083   Перебор — for (const TStrongObjectPtr<UVariant>& CopiedVariant : CopiedVariants)
1087     Объявляет — UVariantSet* ParentVariantSet = CopiedVariant.Get()->GetParent();
1088     Если (CopiedVariantSets.FindByPredicate([ParentVariantSet](const TStrongObjectPtr<UVariantSet>& VarSet) { return VarSet.Get() == ParentVariantSet; }))
1093       Переходит к следующей итерации — continue;
1097     Объявляет — UVariant* NewVariant = DuplicateObject(CopiedVariant.Get(), nullptr);
1098     Вызывает VariantsToAdd.Add(NewVariant)
1100     Вызывает OriginalVariants.Add(CopiedVariant.Get())
1101     Вызывает NewVariants.Add(NewVariant)
1103   Вызывает VariantManager->AddVariants(VariantsToAdd, TargetVarSet)
1106 Вызывает VariantManager->CopyVariantThumbnails(NewVariants, OriginalVariants)
1108 Вызывает RefreshVariantTree()
1109 Вызывает RefreshActorList()
```

<a id="sym-202057"></a>

## SVariantManager::PasteSelectionVariantTree::__anon731270020d02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1089 · function

```
SVariantManager::PasteSelectionVariantTree::__anon731270020d02(const TStrongObjectPtr<UVariantSet>& VarSet)
```

Лямбда AST · строки 1089–1091

```
1088 Захват лямбды — [ParentVariantSet]
1090 Возвращает VarSet.Get() == ParentVariantSet
```

<a id="sym-202058"></a>

## SVariantManager::DeleteSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1112 · function

```
void SVariantManager::DeleteSelectionVariantTree()
```

AST · строки 1112–1135

```
1114 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1115 Если (!VariantManager.IsValid())
1117   Завершает вызов без значения
1120 Объявляет — TArray<UVariant*> VariantsToDelete;
1121 Объявляет — TArray<UVariantSet*> VariantSetsToDelete;
1122 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(VariantsToDelete, VariantSetsToDelete)
1124 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("DeleteSelectionVariantTreeTransaction", "Delete {0} {0}|plural(one=variant,other=variants) and {1} variant {1}|plural(one=set,other=sets)"), VariantsToDelete.Num(), VariantSetsToDelete.Num() ));
1130 Вызывает VariantManager->RemoveVariantsFromParent(VariantsToDelete)
1131 Вызывает VariantManager->RemoveVariantSetsFromParent(VariantSetsToDelete)
1133 Вызывает RefreshVariantTree()
1134 Вызывает RefreshActorList()
```

<a id="sym-202059"></a>

## SVariantManager::DuplicateSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1137 · function

```
void SVariantManager::DuplicateSelectionVariantTree()
```

AST · строки 1137–1199

```
1139 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1140 Если (!VariantManager.IsValid())
1142   Завершает вызов без значения
1145 Объявляет — ULevelVariantSets* LevelVarSets = VariantManager->GetCurrentLevelVariantSets();
1148 Объявляет — TArray<UVariant*> VariantsToDuplicate;
1149 Объявляет — TArray<UVariantSet*> VariantSetsToDuplicate;
1150 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(VariantsToDuplicate, VariantSetsToDuplicate)
1155 Объявляет — TArray<UVariant*> OriginalVariants;
1156 Объявляет — TArray<UVariant*> NewVariants;
1158 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("DuplicateSelectionVariantTreeTransaction", "Duplicate {0} {0}|plural(one=variant,other=variants) and {1} variant {1}|plural(one=set,other=sets)"), VariantsToDuplicate.Num(), VariantSetsToDuplicate.Num() ));
1165 Перебор — for (UVariant* Variant : VariantsToDuplicate)
1167   Объявляет — UVariantSet* ParentVariantSet = Variant->GetParent();
1168   Если (VariantSetsToDuplicate.Contains(ParentVariantSet))
1170     Переходит к следующей итерации — continue;
1173   Объявляет — UVariant* NewVariant = DuplicateObject(Variant, nullptr);
1175   Вызывает OriginalVariants.Add(Variant)
1176   Вызывает NewVariants.Add(NewVariant)
1179   Объявляет — TArray<UVariant*> VariantsToAdd({NewVariant});
1180   Вызывает VariantManager->AddVariants(VariantsToAdd, ParentVariantSet)
1184 Объявляет — TArray<UVariantSet*> VarSetsToAdd;
1185 Перебор — for (UVariantSet* VariantSet : VariantSetsToDuplicate)
1187   Объявляет — UVariantSet* NewVariantSet = DuplicateObject(VariantSet, nullptr);
1189   Вызывает OriginalVariants.Append(VariantSet->GetVariants())
1190   Вызывает NewVariants.Append(NewVariantSet->GetVariants())
1192   Вызывает VarSetsToAdd.Add(NewVariantSet)
1194 Вызывает VariantManager->AddVariantSets(VarSetsToAdd, LevelVarSets)
1196 Вызывает VariantManager->CopyVariantThumbnails(NewVariants, OriginalVariants)
1198 Вызывает RefreshVariantTree()
```

<a id="sym-202060"></a>

## SVariantManager::RenameSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1201 · function

```
void SVariantManager::RenameSelectionVariantTree()
```

AST · строки 1201–1210

```
1203 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1204 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1206 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& SomeNode : Nodes)
1208   Вызывает SomeNode->StartRenaming()
```

<a id="sym-202061"></a>

## SVariantManager::CanCutVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1212 · function

```
bool SVariantManager::CanCutVariantTree()
```

AST · строки 1212–1218

```
1214 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1215 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1217 Возвращает Nodes.Num() > 0
```

<a id="sym-202062"></a>

## SVariantManager::CanCopyVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1220 · function

```
bool SVariantManager::CanCopyVariantTree()
```

AST · строки 1220–1226

```
1222 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1223 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1225 Возвращает Nodes.Num() > 0
```

<a id="sym-202063"></a>

## SVariantManager::CanPasteVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1228 · function

```
bool SVariantManager::CanPasteVariantTree()
```

AST · строки 1228–1231

```
1230 Возвращает (FVariantManagerClipboard::GetVariants().Num() + FVariantManagerClipboard::GetVariantSets().Num()) > 0
```

<a id="sym-202064"></a>

## SVariantManager::CanDeleteVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1233 · function

```
bool SVariantManager::CanDeleteVariantTree()
```

AST · строки 1233–1239

```
1235 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1236 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1238 Возвращает Nodes.Num() > 0
```

<a id="sym-202065"></a>

## SVariantManager::CanDuplicateVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1241 · function

```
bool SVariantManager::CanDuplicateVariantTree()
```

AST · строки 1241–1247

```
1243 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1244 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1246 Возвращает Nodes.Num() > 0
```

<a id="sym-202066"></a>

## SVariantManager::CanRenameVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1249 · function

```
bool SVariantManager::CanRenameVariantTree()
```

AST · строки 1249–1263

```
1251 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1252 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1254 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& SomeNode : Nodes)
1256   Если (!SomeNode->IsReadOnly())
1258     Возвращает true
1262 Возвращает false
```

<a id="sym-202067"></a>

## SVariantManager::CutSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1265 · function

```
void SVariantManager::CutSelectionActorList()
```

AST · строки 1265–1268

```
1266 Пустое тело функции.
```

<a id="sym-202068"></a>

## SVariantManager::CopySelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1270 · function

```
void SVariantManager::CopySelectionActorList()
```

AST · строки 1270–1273

```
1271 Пустое тело функции.
```

<a id="sym-202069"></a>

## SVariantManager::PasteSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1275 · function

```
void SVariantManager::PasteSelectionActorList()
```

AST · строки 1275–1278

```
1276 Пустое тело функции.
```

<a id="sym-202070"></a>

## SVariantManager::DeleteSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1280 · function

```
void SVariantManager::DeleteSelectionActorList()
```

AST · строки 1280–1283

```
1281 Пустое тело функции.
```

<a id="sym-202071"></a>

## SVariantManager::DuplicateSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1285 · function

```
void SVariantManager::DuplicateSelectionActorList()
```

AST · строки 1285–1288

```
1286 Пустое тело функции.
```

<a id="sym-202072"></a>

## SVariantManager::RenameSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1290 · function

```
void SVariantManager::RenameSelectionActorList()
```

AST · строки 1290–1293

```
1291 Пустое тело функции.
```

<a id="sym-202073"></a>

## SVariantManager::CanCutActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1295 · function

```
bool SVariantManager::CanCutActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1295–1298

```
1297 Возвращает true
```

<a id="sym-202074"></a>

## SVariantManager::CanCopyActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1300 · function

```
bool SVariantManager::CanCopyActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1300–1303

```
1302 Возвращает true
```

<a id="sym-202075"></a>

## SVariantManager::CanPasteActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1305 · function

```
bool SVariantManager::CanPasteActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1305–1308

```
1307 Возвращает true
```

<a id="sym-202076"></a>

## SVariantManager::CanDeleteActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1310 · function

```
bool SVariantManager::CanDeleteActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1310–1313

```
1312 Возвращает true
```

<a id="sym-202077"></a>

## SVariantManager::CanDuplicateActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1315 · function

```
bool SVariantManager::CanDuplicateActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1315–1318

```
1317 Возвращает true
```

<a id="sym-202078"></a>

## SVariantManager::CanRenameActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1320 · function

```
bool SVariantManager::CanRenameActorList()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1320–1323

```
1322 Возвращает true
```

<a id="sym-202079"></a>

## SVariantManager::SwitchOnSelectedVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1325 · function

```
void SVariantManager::SwitchOnSelectedVariant()
```

AST · строки 1325–1347

```
1327 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1328 Если (!VariantManager.IsValid())
1330   Завершает вызов без значения
1333 Объявляет — TArray<TSharedRef<FVariantManagerDisplayNode>> SelectedNodes = VariantManager->GetSelection().GetSelectedOutlinerNodes().Array();
1334 Вызывает NodeTreeView->SortAsDisplayed(SelectedNodes)
1336 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : SelectedNodes)
1338   Если (Node->GetType() == EVariantManagerNodeType::Variant)
1340     Объявляет — TSharedPtr<FVariantManagerVariantNode> VarNode = StaticCastSharedRef<FVariantManagerVariantNode>(Node);
1342     Объявляет — UVariant* Variant = &VarNode->GetVariant();
1344     Вызывает SwitchOnVariant(Variant)
```

<a id="sym-202080"></a>

## SVariantManager::CreateThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1349 · function

```
void SVariantManager::CreateThumbnail()
```

AST · строки 1349–1380

```
1351 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1352 Если (!VariantManager.IsValid())
1354   Завершает вызов без значения
1357 Объявляет — TArray<UVariant*> Vars;
1358 Объявляет — TArray<UVariantSet*> VarSets;
1359 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Vars, VarSets)
1360 Если (Vars.Num() + VarSets.Num() < 1)
1362   Завершает вызов без значения
1365 Объявляет — FScopedTransaction Transaction(LOCTEXT("CaptureThumbnailTransaction", "Capture viewport as a thumbnail for a variant or variant set"));
1367 Перебор — for (UVariant* Var : Vars)
1369   Вызывает Var->SetThumbnailFromEditorViewport()
1371   Если (UVariantSet* VarSet = Var->GetParent())
1373     Вызывает UpdateVariantSetThumbnail(VarSet)
1376 Перебор — for (UVariantSet* VarSet : VarSets)
1378   Вызывает VarSet->SetThumbnailFromEditorViewport()
```

<a id="sym-202081"></a>

## SVariantManager::SelectThumbnailAsset

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1382 · function

```
void SVariantManager::SelectThumbnailAsset()
```

AST · строки 1382–1424

```
1384 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1385 Если (!VariantManager.IsValid())
1387   Завершает вызов без значения
1390 Объявляет — TArray<UVariant*> Vars;
1391 Объявляет — TArray<UVariantSet*> VarSets;
1392 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Vars, VarSets)
1393 Если (Vars.Num() + VarSets.Num() < 1)
1395   Завершает вызов без значения
1398 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1399 Объявляет — FOpenAssetDialogConfig Config;
1400 Записывает в Config.bAllowMultipleSelection значение false
1401 Записывает в Config.DialogTitleOverride значение NSLOCTEXT("SVariantManager", "SelectAnAssetForThumbnail", "Select an Asset for Thumbnail")
1402 Объявляет — TArray<FAssetData> AssetDatas = ContentBrowser.CreateModalOpenAssetDialog(Config);
1403 Если (AssetDatas.Num() == 1)
1405   Если (UObject* ObjectThumbnail = AssetDatas[0].GetAsset())
1407     Объявляет — FScopedTransaction Transaction(LOCTEXT("SelectThumbnailAssetTransaction", "Select asset as a thumbnail for a variant or variant set"));
1409     Перебор — for (UVariant* Var : Vars)
1411       Вызывает Var->SetThumbnailFromObject(ObjectThumbnail)
1413       Если (UVariantSet* VarSet = Var->GetParent())
1415         Вызывает UpdateVariantSetThumbnail(VarSet)
1418     Перебор — for (UVariantSet* VarSet : VarSets)
1420       Вызывает VarSet->SetThumbnailFromObject(ObjectThumbnail)
```

<a id="sym-202082"></a>

## SVariantManager::LoadThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1426 · function

```
void SVariantManager::LoadThumbnail()
```

AST · строки 1426–1481

```
1428 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1429 Если (!VariantManager.IsValid())
1431   Завершает вызов без значения
1434 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1435 Если (DesktopPlatform == nullptr)
1437   Завершает вызов без значения
1440 Объявляет — TArray<UVariant*> Vars;
1441 Объявляет — TArray<UVariantSet*> VarSets;
1442 Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Vars, VarSets)
1443 Если (Vars.Num() + VarSets.Num() < 1)
1445   Завершает вызов без значения
1449 Объявляет — const FString Filter = TEXT("Image files (*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns)|*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns|All files (*.*)|*.*");
1450 Объявляет — TArray<FString> OutFiles;
1451 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1452 Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
1454 Объявляет — bool bPickedFile = DesktopPlatform->OpenFileDialog(ParentWindowHandle, LOCTEXT("LoadThumbnailFromFileTitle", "Choose a file for the thumbnail").ToString(), TEXT(""), TEXT(""), Filter, EFileDialogFlags::None, OutFiles);
1457 Если (!bPickedFile || OutFiles.Num() != 1)
1459   Завершает вызов без значения
1462 Объявляет — FString SourceImagePath = FPaths::ConvertRelativePathToFull(OutFiles[0]);
1464 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("LoadThumbnailTransaction", "Load file '{0}' as a thumbnail for a variant or variant set"), FText::FromString(SourceImagePath) ));
1468 Перебор — for (UVariant* Var : Vars)
1470   Вызывает Var->SetThumbnailFromFile(SourceImagePath)
1472   Если (UVariantSet* VarSet = Var->GetParent())
1474     Вызывает UpdateVariantSetThumbnail(VarSet)
1477 Перебор — for (UVariantSet* VarSet : VarSets)
1479   Вызывает VarSet->SetThumbnailFromFile(SourceImagePath)
```

<a id="sym-202083"></a>

## SVariantManager::ClearThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1483 · function

```
void SVariantManager::ClearThumbnail()
```

AST · строки 1483–1509

```
1485 Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
1486 Если (!VarMan.IsValid())
1488   Завершает вызов без значения
1491 Объявляет — TArray<UVariant*> SelectedVariants;
1492 Объявляет — TArray<UVariantSet*> SelectedVariantSets;
1493 Вызывает VarMan->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
1494 Если (SelectedVariants.Num() + SelectedVariantSets.Num() < 1)
1496   Завершает вызов без значения
1499 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearThumbnailTransaction", "Cleared variant thumbnails"));
1501 Перебор — for (UVariant* Variant : SelectedVariants)
1503   Вызывает Variant->SetThumbnailFromTexture(nullptr)
1505 Перебор — for (UVariantSet* VariantSet : SelectedVariantSets)
1507   Вызывает VariantSet->SetThumbnailFromTexture(nullptr)
```

<a id="sym-202084"></a>

## SVariantManager::UpdateVariantSetThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1511 · function

```
void SVariantManager::UpdateVariantSetThumbnail(UVariantSet * InVariantSet)
```

AST · строки 1511–1526

```
1513 Если (nullptr == InVariantSet || InVariantSet->GetThumbnail())
1515   Завершает вызов без значения
1518 Перебор — for (UVariant* Variant : InVariantSet->GetVariants())
1520   Если (UTexture2D* Thumbnail = Variant->GetThumbnail())
1522     Вызывает InVariantSet->SetThumbnailFromTexture(Thumbnail)
1523     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-202085"></a>

## SVariantManager::OnAssetDroppedForVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1528 · function

```
void SVariantManager::OnAssetDroppedForVariantManager(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

AST · строки 1528–1545

```
1530 Если (AssetDatas.IsValidIndex(0))
1532   Объявляет — const FAssetData& AssetData = AssetDatas[0];
1533   Если (AssetData.AssetClassPath != FTopLevelAssetPath(ULevelVariantSets::StaticClass()))
1535     Завершает вызов без значения
1537   Объявляет — UObject* Asset = AssetData.GetAsset();
1538   Объявляет — ULevelVariantSets* LevelVariantSets = Cast<ULevelVariantSets>(Asset);
1539   Если (!LevelVariantSets)
1541     Завершает вызов без значения
1543   Вызывает AssetViewUtils::OpenEditorForAsset(LevelVariantSets)
```

<a id="sym-202086"></a>

## SVariantManager::OnAreAssetsAcceptableForVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1547 · function

```
bool SVariantManager::OnAreAssetsAcceptableForVariantManager(TArrayView<FAssetData> Assets,FText & OutReason)
```

AST · строки 1547–1564

```
1549 Если (Assets.Num() != 1)
1551   Записывает в OutReason значение LOCTEXT("MultipleAssetsNotAllowed", "Please select only one asset.")
1552   Возвращает false
1555 Объявляет — FAssetData AssetData = Assets[0];
1557 Если (AssetData.AssetClassPath != FTopLevelAssetPath(ULevelVariantSets::StaticClass()))
1559   Записывает в OutReason значение LOCTEXT("LevelVariantSetsNotAllowed", "Only Level Variant Sets assets can be opened by Variant Manager.")
1560   Возвращает false
1563 Возвращает true
```

<a id="sym-202087"></a>

## SVariantManager::OnUseSelectedAssetFromContentBrowserForCurrentLevelVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1566 · function

```
FReply SVariantManager::OnUseSelectedAssetFromContentBrowserForCurrentLevelVariantSet()
```

AST · строки 1566–1586

```
1568 Объявляет — IContentBrowserSingleton& Singleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1568 Операция — ;
1569 Объявляет — TArray<FAssetData> ContentBrowserSelectedAssets;
1570 Вызывает Singleton.GetSelectedAssets(ContentBrowserSelectedAssets)
1572 Если (ContentBrowserSelectedAssets.Num() == 1)
1574   Объявляет — FAssetData SelectedAsset = ContentBrowserSelectedAssets[0];
1576   Если (SelectedAsset.IsInstanceOf(ULevelVariantSets::StaticClass()))
1578     Если (ULevelVariantSets* LevelVariantSets = Cast<ULevelVariantSets>(SelectedAsset.GetAsset()))
1580       Вызывает AssetViewUtils::OpenEditorForAsset(LevelVariantSets)
1585 Возвращает FReply::Handled()
```

<a id="sym-202088"></a>

## SVariantManager::OnBrowseToCurrentLevelVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1588 · function

```
FReply SVariantManager::OnBrowseToCurrentLevelVariantSet() const
```

AST · строки 1588–1602

```
1590 Если (TSharedPtr<FVariantManager> VariantManger = VariantManagerPtr.Pin())
1592   Если (ULevelVariantSets* LevelVariantSets = VariantManger->GetCurrentLevelVariantSets())
1594     Объявляет — TArray<FAssetData> AssetDataArray;
1595     Вызывает AssetDataArray.Add(FAssetData(LevelVariantSets))
1596     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1597     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(AssetDataArray)
1601 Возвращает FReply::Handled()
```

<a id="sym-202089"></a>

## SVariantManager::CanSwitchOnVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1604 · function

```
bool SVariantManager::CanSwitchOnVariant()
```

AST · строки 1604–1625

```
1606 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
1607 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>>& Nodes = VariantManager->GetSelection().GetSelectedOutlinerNodes();
1609 Объявляет — int32 NumVariants = 0;
1611 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& SomeNode : Nodes)
1613   Если (SomeNode->GetType() == EVariantManagerNodeType::Variant)
1615     Объявляет — TSharedPtr<FVariantManagerVariantNode> SomeNodeAsVariant = StaticCastSharedRef<FVariantManagerVariantNode>(SomeNode);
1617     Если (SomeNodeAsVariant.IsValid())
1619       Обновляет NumVariants операцией += с 1
1624 Возвращает NumVariants >= 1
```

<a id="sym-202090"></a>

## SVariantManager::CanCreateThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1627 · function

```
bool SVariantManager::CanCreateThumbnail()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1627–1630

```
1629 Возвращает true
```

<a id="sym-202091"></a>

## SVariantManager::CanLoadThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1632 · function

```
bool SVariantManager::CanLoadThumbnail()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1632–1635

```
1634 Возвращает true
```

<a id="sym-202092"></a>

## SVariantManager::CanClearThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1637 · function

```
bool SVariantManager::CanClearThumbnail()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1637–1640

```
1639 Возвращает true
```

<a id="sym-202093"></a>

## SVariantManager::CaptureNewPropertiesFromSelectedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1642 · function

```
void SVariantManager::CaptureNewPropertiesFromSelectedActors()
```

AST · строки 1642–1676

```
1644 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1645 Если (!PinnedVariantManager.IsValid())
1647   Завершает вызов без значения
1650 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1651 Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1653 Объявляет — TArray<UVariantObjectBinding*> SelectedBindings;
1654 Перебор — for (const TSharedRef<FVariantManagerActorNode>& ActorNode : SelectedActorNodes)
1656   Объявляет — UVariantObjectBinding* Binding = ActorNode->GetObjectBinding().Get();
1657   Если (Binding)
1659     Вызывает SelectedBindings.Add(Binding)
1663 Объявляет — int32 NumBindings = SelectedBindings.Num();
1664 Если (NumBindings == 0)
1666   Завершает вызов без значения
1669 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorNodeCaptureNewPropertiesTransaction", "Capture new properties for {0} actor {0}|plural(one=binding,other=bindings)"), NumBindings ));
1674 Вызывает PinnedVariantManager->CaptureNewProperties(SelectedBindings)
1675 Вызывает PinnedVariantManager->GetVariantManagerWidget()->RefreshPropertyList()
```

<a id="sym-202094"></a>

## SVariantManager::CanCaptureNewPropertiesFromSelectedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1678 · function

```
bool SVariantManager::CanCaptureNewPropertiesFromSelectedActors()
```

AST · строки 1678–1690

```
1680 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1681 Если (PinnedVariantManager.IsValid())
1683   Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1684   Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1686   Возвращает SelectedActorNodes.Num() > 0
1689 Возвращает false
```

<a id="sym-202095"></a>

## SVariantManager::AddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1692 · function

```
void SVariantManager::AddFunctionCaller()
```

AST · строки 1692–1723

```
1694 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1695 Если (!PinnedVariantManager.IsValid())
1697   Завершает вызов без значения
1700 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1701 Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1702 Если (SelectedActorNodes.Num() < 1)
1704   Завершает вызов без значения
1707 Объявляет — int32 NumNewCallers = SelectedActorNodes.Num();
1708 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddFunctionCaller", "Created {0} new function {0}|plural(one=caller,other=callers)"), NumNewCallers ));
1713 Перебор — for (const TSharedPtr<FVariantManagerActorNode> Node : SelectedActorNodes)
1715   Объявляет — UVariantObjectBinding* Binding = Node->GetObjectBinding().Get();
1716   Если (Binding)
1718     Вызывает PinnedVariantManager->CreateFunctionCaller({Binding})
1722 Вызывает RefreshPropertyList()
```

<a id="sym-202096"></a>

## SVariantManager::CanAddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1725 · function

```
bool SVariantManager::CanAddFunctionCaller()
```

AST · строки 1725–1737

```
1727 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1728 Если (!PinnedVariantManager.IsValid())
1730   Возвращает false
1733 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1734 Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1736 Возвращает SelectedActorNodes.Num() > 0
```

<a id="sym-202097"></a>

## SVariantManager::GetSelectedBindingAndEditorActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1739 · function

```
void SVariantManager::GetSelectedBindingAndEditorActor(UVariantObjectBinding * & OutSelectedBinding,UObject * & OutSelectedObject)
```

AST · строки 1739–1781

```
1741 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1742 Если (!PinnedVariantManager.IsValid())
1744   Завершает вызов без значения
1747 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1748 Объявляет — TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1749 Если (SelectedActorNodes.Num() != 1)
1751   Завершает вызов без значения
1754 Объявляет — TSharedRef<FVariantManagerActorNode> SelectedNode = *SelectedActorNodes.CreateIterator();
1755 Объявляет — TWeakObjectPtr<UVariantObjectBinding> SelectedBinding = SelectedNode->GetObjectBinding();
1756 Если (!SelectedBinding.IsValid())
1758   Завершает вызов без значения
1760 Записывает в OutSelectedBinding значение SelectedBinding.Get()
1763 Объявляет — TSet<UObject*> BoundObjects;
1764 Объявляет — UVariant* ParentVariant = SelectedBinding->GetParent();
1765 Перебор — for (const UVariantObjectBinding* Binding : ParentVariant->GetBindings())
1767   Вызывает BoundObjects.Add(Binding->GetObject())
1771 Объявляет — USelection* EditorSelection = GEditor->GetSelectedActors();
1772 Цикл — for (FSelectionIterator SelectedObjectIter(*EditorSelection); SelectedObjectIter; ++SelectedObjectIter)
1774   Объявляет — UObject* EditorSelectedObject = *SelectedObjectIter;
1775   Если (EditorSelectedObject && !BoundObjects.Contains(EditorSelectedObject))
1777     Записывает в OutSelectedObject значение EditorSelectedObject
1778     Завершает вызов без значения
```

<a id="sym-202098"></a>

## SVariantManager::RebindToSelectedActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1783 · function

```
void SVariantManager::RebindToSelectedActor()
```

AST · строки 1783–1800

```
1785 Объявляет — UVariantObjectBinding* SelectedBinding = nullptr;
1786 Объявляет — UObject* SelectedObject = nullptr;
1787 Вызывает GetSelectedBindingAndEditorActor(SelectedBinding, SelectedObject)
1789 Объявляет — AActor* SelectedActor = Cast<AActor>(SelectedObject);
1791 Если (SelectedBinding && SelectedActor)
1793   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RebindToSelectedTransaction", "Rebind variant to selected actor '{0}'"), FText::FromString(SelectedActor->GetActorLabel()) ));
1798   Вызывает SelectedBinding->SetObject(SelectedObject)
```

<a id="sym-202099"></a>

## SVariantManager::CanRebindToSelectedActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1802 · function

```
bool SVariantManager::CanRebindToSelectedActor()
```

AST · строки 1802–1814

```
1804 Объявляет — UVariantObjectBinding* SelectedBinding = nullptr;
1805 Объявляет — UObject* SelectedActor = nullptr;
1806 Вызывает GetSelectedBindingAndEditorActor(SelectedBinding, SelectedActor)
1808 Если (SelectedBinding && SelectedActor)
1810   Возвращает true
1813 Возвращает false
```

<a id="sym-202100"></a>

## SVariantManager::RemoveActorBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1816 · function

```
void SVariantManager::RemoveActorBindings()
```

AST · строки 1816–1844

```
1818 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1819 Если (PinnedVariantManager.IsValid())
1821   Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1822   Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1824   Объявляет — TArray<UVariantObjectBinding*> SelectedBindings;
1825   Перебор — for (const TSharedRef<FVariantManagerActorNode>& ActorNode : SelectedActorNodes)
1827     Объявляет — UVariantObjectBinding* Binding = ActorNode->GetObjectBinding().Get();
1828     Если (Binding)
1830       Вызывает SelectedBindings.Add(Binding)
1834   Объявляет — int32 NumBindings = SelectedBindings.Num();
1836   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorNodeRemoveTransaction", "Remove {0} actor {0}|plural(one=binding,other=bindings)"), NumBindings ));
1841   Вызывает PinnedVariantManager->RemoveObjectBindingsFromParent(SelectedBindings)
1842   Вызывает PinnedVariantManager->GetVariantManagerWidget()->RefreshActorList()
```

<a id="sym-202101"></a>

## SVariantManager::CanRemoveActorBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1846 · function

```
bool SVariantManager::CanRemoveActorBindings()
```

AST · строки 1846–1858

```
1848 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1849 Если (PinnedVariantManager.IsValid())
1851   Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
1852   Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = Selection.GetSelectedActorNodes();
1854   Возвращает SelectedActorNodes.Num() > 0
1857 Возвращает false
```

<a id="sym-202102"></a>

## SVariantManager::ApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1860 · function

```
void SVariantManager::ApplyProperty()
```

AST · строки 1860–1897

```
1862 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1863 Если (!PinnedVariantManager.IsValid())
1865   Завершает вызов без значения
1868 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
1869 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
1870 Если (NumNodes != 1)
1872   Завершает вызов без значения
1875 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
1876 Если (PropValues.Num() < 1 || !PropValues[0].IsValid())
1878   Завершает вызов без значения
1881 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ApplyPropertyTransaction", "Apply recorded data for property '{0}'"), FText::FromString(PropValues[0].Get()->GetLeafDisplayString())));
1885 Перебор — for (const TWeakObjectPtr<UPropertyValue>& WeakPropValue : PropValues)
1887   Если (!WeakPropValue.IsValid())
1889     Переходит к следующей итерации — continue;
1891   Вызывает PinnedVariantManager->ApplyProperty(WeakPropValue.Get())
1896 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-202103"></a>

## SVariantManager::RecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1899 · function

```
void SVariantManager::RecordProperty()
```

AST · строки 1899–1934

```
1901 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1902 Если (!PinnedVariantManager.IsValid())
1904   Завершает вызов без значения
1907 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
1908 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
1909 Если (NumNodes != 1)
1911   Завершает вызов без значения
1914 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
1915 Если (PropValues.Num() < 1 || !PropValues[0].IsValid())
1917   Завершает вызов без значения
1920 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ApplyPropertyTransaction", "Apply recorded data for property '{0}'"), FText::FromString(PropValues[0].Get()->GetLeafDisplayString())));
1924 Перебор — for (const TWeakObjectPtr<UPropertyValue>& WeakPropValue : PropValues)
1926   Если (!WeakPropValue.IsValid())
1928     Переходит к следующей итерации — continue;
1930   Вызывает PinnedVariantManager->RecordProperty(WeakPropValue.Get())
1933 Вызывает RefreshPropertyList()
```

<a id="sym-202104"></a>

## SVariantManager::RemoveCapture

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1936 · function

```
void SVariantManager::RemoveCapture()
```

AST · строки 1936–1970

```
1938 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1939 Если (!PinnedVariantManager.IsValid())
1941   Завершает вызов без значения
1944 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
1945 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
1946 Если (NumNodes != 1)
1948   Завершает вызов без значения
1951 Объявляет — TArray<UPropertyValue*> PropValuesToRemove;
1953 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
1954 Перебор — for (const TWeakObjectPtr<UPropertyValue>& WeakPropValue : PropValues)
1956   Если (!WeakPropValue.IsValid())
1958     Переходит к следующей итерации — continue;
1960   Вызывает PropValuesToRemove.Add(WeakPropValue.Get())
1963 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RemoveCaptureTransaction", "Remove {0} property {0}|plural(one=capture,other=captures)"), PropValuesToRemove.Num()));
1967 Вызывает PinnedVariantManager->RemovePropertyCapturesFromParent(PropValuesToRemove)
1969 Вызывает RefreshPropertyList()
```

<a id="sym-202105"></a>

## SVariantManager::CallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 1972 · function

```
void SVariantManager::CallDirectorFunction()
```

AST · строки 1972–2002

```
1974 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
1975 Если (!PinnedVariantManager.IsValid())
1977   Завершает вызов без значения
1980 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
1981 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
1982 Если (NumNodes != 1)
1984   Завершает вызов без значения
1987 Объявляет — FScopedTransaction Transaction(LOCTEXT("TriggerEventTransaction", "Trigger a captured event"));
1989 Перебор — for (const TSharedPtr<FVariantManagerPropertyNode>& Node : SelectedNodes)
1991   Если (Node->GetType() == EVariantManagerNodeType::Function)
1993     Объявляет — TSharedPtr<FVariantManagerFunctionPropertyNode> FunctionNode = StaticCastSharedPtr<FVariantManagerFunctionPropertyNode>(Node);
1994     Если (FunctionNode.IsValid())
1996       Объявляет — FName FunctionName = FunctionNode->GetFunctionCaller().FunctionName;
1997       Объявляет — UVariantObjectBinding* FunctionTarget = FunctionNode->GetObjectBinding().Get();
1998       Вызывает PinnedVariantManager->CallDirectorFunction(FunctionName, FunctionTarget)
```

<a id="sym-202106"></a>

## SVariantManager::RemoveDirectorFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2004 · function

```
void SVariantManager::RemoveDirectorFunctionCaller()
```

AST · строки 2004–2046

```
2006 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2007 Если (!PinnedVariantManager.IsValid())
2009   Завершает вызов без значения
2012 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
2013 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
2015 Объявляет — TMap<UVariantObjectBinding*, TArray<FFunctionCaller*>> FunctionCallers;
2016 Объявляет — int32 NumCallersWellRemove = 0;
2018 Перебор — for (const TSharedPtr<FVariantManagerPropertyNode>& Node : SelectedNodes)
2020   Если (Node->GetType() == EVariantManagerNodeType::Function)
2022     Объявляет — TSharedPtr<FVariantManagerFunctionPropertyNode> FunctionNode = StaticCastSharedPtr<FVariantManagerFunctionPropertyNode>(Node);
2023     Если (FunctionNode.IsValid())
2025       Объявляет — TArray<FFunctionCaller*>& Callers = FunctionCallers.FindOrAdd(FunctionNode->GetObjectBinding().Get());
2026       Вызывает Callers.Add(&FunctionNode->GetFunctionCaller())
2028       Операция — NumCallersWellRemove++
2033 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RemoveCallersTransaction", "Remove {0} function {0}|plural(one=caller,other=callers)"), NumCallersWellRemove));
2037 Перебор — for (auto& Pair : FunctionCallers)
2039   Объявляет — UVariantObjectBinding* Binding = Pair.Key;
2040   Объявляет — const TArray<FFunctionCaller*>& Callers = Pair.Value;
2042   Вызывает PinnedVariantManager->RemoveFunctionCallers(Callers, Binding)
2045 Вызывает RefreshPropertyList()
```

<a id="sym-202107"></a>

## SVariantManager::CanApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2048 · function

```
bool SVariantManager::CanApplyProperty()
```

AST · строки 2048–2064

```
2050 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
2051 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
2052 Если (NumNodes != 1)
2054   Возвращает false
2057 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
2058 Если (PropValues.Num() < 1 || !PropValues[0].IsValid())
2060   Возвращает false
2063 Возвращает true
```

<a id="sym-202108"></a>

## SVariantManager::CanRecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2066 · function

```
bool SVariantManager::CanRecordProperty()
```

AST · строки 2066–2082

```
2068 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
2069 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
2070 Если (NumNodes != 1)
2072   Возвращает false
2075 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
2076 Если (PropValues.Num() < 1 || !PropValues[0].IsValid())
2078   Возвращает false
2081 Возвращает true
```

<a id="sym-202109"></a>

## SVariantManager::CanRemoveCapture

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2084 · function

```
bool SVariantManager::CanRemoveCapture()
```

AST · строки 2084–2100

```
2086 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
2087 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
2088 Если (NumNodes != 1)
2090   Возвращает false
2093 Объявляет — const TArray<TWeakObjectPtr<UPropertyValue>>& PropValues = SelectedNodes[0]->GetPropertyValues();
2094 Если (PropValues.Num() < 1 || !PropValues[0].IsValid())
2096   Возвращает false
2099 Возвращает true
```

<a id="sym-202110"></a>

## SVariantManager::CanCallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2102 · function

```
bool SVariantManager::CanCallDirectorFunction()
```

AST · строки 2102–2133

```
2104 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2105 Если (!PinnedVariantManager.IsValid())
2107   Возвращает false
2110 Объявляет — TArray<TSharedPtr<FVariantManagerPropertyNode>> SelectedNodes;
2111 Объявляет — int32 NumNodes = CapturedPropertyListView->GetSelectedItems(SelectedNodes);
2112 Если (NumNodes != 1)
2114   Возвращает false
2117 Объявляет — FScopedTransaction Transaction(LOCTEXT("TriggerEventTransaction", "Trigger a captured event"));
2119 Перебор — for (const TSharedPtr<FVariantManagerPropertyNode>& Node : SelectedNodes)
2121   Если (Node->GetType() == EVariantManagerNodeType::Function)
2123     Объявляет — TSharedPtr<FVariantManagerFunctionPropertyNode> FunctionNode = StaticCastSharedPtr<FVariantManagerFunctionPropertyNode>(Node);
2124     Если (FunctionNode.IsValid())
2126       Объявляет — FFunctionCaller& Caller = FunctionNode->GetFunctionCaller();
2127       Возвращает Caller.IsValidFunction(Caller.GetFunctionEntry())
2132 Возвращает false
```

<a id="sym-202111"></a>

## SVariantManager::CanRemoveDirectorFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2135 · function

```
bool SVariantManager::CanRemoveDirectorFunctionCaller()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2135–2138

```
2137 Возвращает true
```

<a id="sym-202112"></a>

## SVariantManager::SwitchOnVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2140 · function

```
void SVariantManager::SwitchOnVariant(UVariant * Variant)
```

AST · строки 2140–2188

```
2142 Если (Variant == nullptr)
2144   Завершает вызов без значения
2147 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SwitchOnVariantTransaction", "Switch on variant '{0}'"), Variant->GetDisplayText()));
2151 Объявляет — bool bSomeFailedToResolve = false;
2152 Перебор — for (const UVariantObjectBinding* Binding : Variant->GetBindings())
2154   Если (!Binding->GetObject())
2156     Записывает в bSomeFailedToResolve значение true
2157     Выходит из ближайшего цикла или switch — break;
2160 Если (bSomeFailedToResolve)
2162   Объявляет — FNotificationInfo Error(FText::Format(LOCTEXT("UnresolvedActorsOnSwitchOnNotification", "Switched-on Variant '{0}' contains unresolved actor bindings!"), Variant->GetDisplayText()));
2164   Записывает в Error.ExpireDuration значение 5.0f
2165   Записывает в Error.bFireAndForget значение true
2166   Записывает в Error.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
2167   Вызывает FSlateNotificationManager::Get().AddNotification(Error)
2170 Вызывает Variant->SwitchOn()
2174 Вызывает GEditor->NoteSelectionChange()
2180 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([](float Time) { const bool bInvalidateHitProxies = false; GEditor->RedrawLevelEditingViewports( bInvalidateHitProxies ); return false; }) )
```

<a id="sym-202113"></a>

## SVariantManager::SwitchOnVariant::__anon731270020e02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2182 · function

```
SVariantManager::SwitchOnVariant::__anon731270020e02(float Time)
```

Лямбда AST · строки 2182–2186

```
2181 Захват лямбды — []
2183 Объявляет — const bool bInvalidateHitProxies = false;
2184 Вызывает GEditor->RedrawLevelEditingViewports( bInvalidateHitProxies )
2185 Возвращает false
```

<a id="sym-202114"></a>

## SVariantManager::SortDisplayNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2190 · function

```
void SVariantManager::SortDisplayNodes(TArray<TSharedRef<FVariantManagerDisplayNode>> & DisplayNodes)
```

AST · строки 2190–2237

```
2192 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2193 Если (!PinnedVariantManager.IsValid())
2195   Завершает вызов без значения
2198 Операция — struct NodeAndDisplayIndex { TSharedRef<FVariantManagerDisplayNode> Node; int32 DisplayIndex; }
2204 Объявляет — TArray<NodeAndDisplayIndex> SortedNodes;
2205 Вызывает SortedNodes.Reserve(DisplayNodes.Num())
2207 Перебор — for (TSharedRef<FVariantManagerDisplayNode>& DisplayNode : DisplayNodes)
2209   Объявляет — int32 Index = INDEX_NONE;
2211   Выбор ветви — switch (DisplayNode->GetType())
2213     Ветка EVariantManagerNodeType::Actor
2214       Записывает в Index значение DisplayedActors.Find(DisplayNode)
2215       Выходит из ближайшего цикла или switch — break;
2216     Ветка EVariantManagerNodeType::Variant
2217     Ветка EVariantManagerNodeType::VariantSet
2218       Записывает в Index значение NodeTreeView->GetDisplayIndexOfNode(DisplayNode)
2219       Выходит из ближайшего цикла или switch — break;
2220     Ветка default
2221       Выходит из ближайшего цикла или switch — break;
2224   Вызывает SortedNodes.Add({DisplayNode, Index})
2227 Вызывает SortedNodes.Sort([](const NodeAndDisplayIndex& A, const NodeAndDisplayIndex& B) { return A.DisplayIndex < B.DisplayIndex; })
2232 Вызывает DisplayNodes.Empty(DisplayNodes.Num())
2233 Перебор — for (const NodeAndDisplayIndex& SortedNode : SortedNodes)
2235   Вызывает DisplayNodes.Add(SortedNode.Node)
```

<a id="sym-202115"></a>

## SVariantManager::SortDisplayNodes::__anon731270020f02

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2228 · function

```
SVariantManager::SortDisplayNodes::__anon731270020f02(const NodeAndDisplayIndex& A, const NodeAndDisplayIndex& B)
```

Лямбда AST · строки 2228–2230

```
2227 Захват лямбды — []
2229 Возвращает A.DisplayIndex < B.DisplayIndex
```

<a id="sym-202116"></a>

## GetVariantsAndVariantSetsFromNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2240 · function

```
void GetVariantsAndVariantSetsFromNodes(const TArray<TSharedRef<FVariantManagerDisplayNode>> & InNodes,TSet<UVariant * > & OutVariants,TSet<UVariantSet * > & OutVariantSets)
```

AST · строки 2240–2263

```
2242 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DisplayNode : InNodes)
2244   Если (DisplayNode->GetType() == EVariantManagerNodeType::Variant)
2246     Объявляет — TSharedPtr<FVariantManagerVariantNode> DisplayNodeAsVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(DisplayNode);
2247     Если (DisplayNodeAsVarNode.IsValid())
2249       Вызывает OutVariants.Add(&DisplayNodeAsVarNode->GetVariant())
2250       Переходит к следующей итерации — continue;
2253   Иначе
2253     Если (DisplayNode->GetType() == EVariantManagerNodeType::VariantSet)
2255       Объявляет — TSharedPtr<FVariantManagerVariantSetNode> DisplayNodeAsVarSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(DisplayNode);
2256       Если (DisplayNodeAsVarSetNode.IsValid())
2258         Вызывает OutVariantSets.Add(&DisplayNodeAsVarSetNode->GetVariantSet())
2259         Переходит к следующей итерации — continue;
```

<a id="sym-202117"></a>

## SVariantManager::OnActorNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2265 · function

```
void SVariantManager::OnActorNodeSelectionChanged()
```

AST · строки 2265–2291

```
2267 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2268 Если (PinnedVariantManager.IsValid())
2271   Объявляет — TGuardValue<bool> Guard(bRespondToEditorSelectionEvents, false);
2273   Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>>& SelectedActorNodes = PinnedVariantManager->GetSelection().GetSelectedActorNodes();
2275   Вызывает GEditor->SelectNone(true, true)
2277   Перебор — for (const TSharedRef<FVariantManagerActorNode>& ActorNode : SelectedActorNodes)
2279     Объявляет — TWeakObjectPtr<UVariantObjectBinding> Binding = ActorNode->GetObjectBinding();
2280     Если (Binding.IsValid())
2282       Если (AActor* SelectedActor = Cast<AActor>(Binding->GetObject()))
2284         Вызывает GEditor->SelectActor(SelectedActor, true, true)
2290 Вызывает RefreshPropertyList()
```

<a id="sym-202118"></a>

## SVariantManager::OnVariantDependenciesUpdated

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2293 · function

```
void SVariantManager::OnVariantDependenciesUpdated(UVariant * ParentVariant)
```

AST · строки 2293–2315

```
2295 Если (!ParentVariant)
2297   Завершает вызов без значения
2300 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2301 Если (!PinnedVariantManager.IsValid())
2303   Завершает вызов без значения
2306 Объявляет — TArray<UVariant*> SelectedVariants;
2307 Объявляет — TArray<UVariantSet*> SelectedVariantSets;
2308 Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
2309 Если (!SelectedVariants.Contains(ParentVariant))
2311   Завершает вызов без значения
2314 Вызывает RefreshDependencyLists()
```

<a id="sym-202119"></a>

## SVariantManager::RefreshVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2317 · function

```
void SVariantManager::RefreshVariantTree()
```

AST · строки 2317–2395

```
2319 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2320 Если (!PinnedVariantManager.IsValid())
2322   Завершает вызов без значения
2324 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
2325 Объявляет — TSet<FString>& SelectedNodePaths = Selection.GetSelectedNodePaths();
2328 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DisplayNode : Selection.GetSelectedOutlinerNodes())
2330   Если (DisplayNode->GetType() == EVariantManagerNodeType::VariantSet)
2332     Объявляет — TSharedPtr<FVariantManagerVariantSetNode> DisplayNodeAsVarSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(DisplayNode);
2333     Если (DisplayNodeAsVarSetNode.IsValid())
2335       Вызывает SelectedNodePaths.Add(DisplayNodeAsVarSetNode->GetVariantSet().GetPathName())
2338   Иначе
2338     Если (DisplayNode->GetType() == EVariantManagerNodeType::Variant)
2340       Объявляет — TSharedPtr<FVariantManagerVariantNode> DisplayNodeAsVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(DisplayNode);
2341       Если (DisplayNodeAsVarNode.IsValid())
2343         Вызывает SelectedNodePaths.Add(DisplayNodeAsVarNode->GetVariant().GetPathName())
2349 Объявляет — TSet<UVariant*> OldSelectedVariants;
2350 Объявляет — TSet<UVariantSet*> OldSelectedVariantSets;
2351 Вызывает GetVariantsAndVariantSetsFromNodes(Selection.GetSelectedOutlinerNodes().Array(), OldSelectedVariants, OldSelectedVariantSets)
2353 Вызывает Selection.SuspendBroadcast()
2354 Вызывает Selection.EmptySelectedOutlinerNodes()
2356 Вызывает PinnedVariantManager->GetNodeTree()->Update()
2359 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DisplayNode : PinnedVariantManager->GetNodeTree()->GetRootNodes())
2361   Если (DisplayNode->GetType() == EVariantManagerNodeType::VariantSet)
2363     Объявляет — TSharedPtr<FVariantManagerVariantSetNode> DisplayNodeAsVarSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(DisplayNode);
2364     Если (DisplayNodeAsVarSetNode.IsValid())
2366       Если (SelectedNodePaths.Contains(DisplayNodeAsVarSetNode->GetVariantSet().GetPathName()))
2368         Вызывает Selection.AddToSelection(DisplayNode)
2371       Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& ChildDisplayNode : DisplayNodeAsVarSetNode->GetChildNodes())
2373         Если (ChildDisplayNode->GetType() == EVariantManagerNodeType::Variant)
2375           Объявляет — TSharedPtr<FVariantManagerVariantNode> ChildDisplayNodeAsVarNode = StaticCastSharedRef<FVariantManagerVariantNode>(ChildDisplayNode);
2376           Если (ChildDisplayNodeAsVarNode.IsValid())
2378             Если (SelectedNodePaths.Contains(ChildDisplayNodeAsVarNode->GetVariant().GetPathName()))
2380               Вызывает Selection.AddToSelection(ChildDisplayNode)
2390 Вызывает SelectedNodePaths.Empty()
2392 Вызывает NodeTreeView->UpdateTreeViewFromSelection()
2393 Вызывает NodeTreeView->Refresh()
2394 Вызывает Selection.ResumeBroadcast()
```

<a id="sym-202120"></a>

## SVariantManager::RefreshActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2397 · function

```
void SVariantManager::RefreshActorList()
```

AST · строки 2397–2496

```
2399 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2400 Если (!PinnedVariantManager.IsValid())
2402   Завершает вызов без значения
2404 Объявляет — FVariantManagerSelection& Selection = PinnedVariantManager->GetSelection();
2405 Объявляет — TSet<FString>& SelectedNodePaths = Selection.GetSelectedNodePaths();
2408 Перебор — for (const TSharedRef<FVariantManagerActorNode>& SelectedActorNode : Selection.GetSelectedActorNodes())
2410   Вызывает SelectedNodePaths.Add(SelectedActorNode->GetObjectBinding()->GetPathName())
2415 Вызывает CachedDisplayedActorPaths.Empty()
2418 Объявляет — TArray<UVariant*> SelectedVariants;
2419 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : Selection.GetSelectedOutlinerNodes())
2421   Если (Node->GetType() == EVariantManagerNodeType::VariantSet)
2423     Объявляет — TSharedRef<FVariantManagerVariantSetNode> NodeAsVarSet = StaticCastSharedRef<FVariantManagerVariantSetNode>(Node);
2424     Объявляет — const TArray<UVariant*>& Variants = NodeAsVarSet->GetVariantSet().GetVariants();
2426     Перебор — for (UVariant* Variant : Variants)
2428       Вызывает SelectedVariants.AddUnique(Variant)
2431   Иначе
2431     Если (Node->GetType() == EVariantManagerNodeType::Variant)
2433       Вызывает SelectedVariants.AddUnique(&StaticCastSharedRef<FVariantManagerVariantNode>(Node)->GetVariant())
2439 Объявляет — TArray<UVariantObjectBinding*> TargetBindings;
2440 Перебор — for (UVariant* Variant : SelectedVariants)
2442   Объявляет — const TArray<UVariantObjectBinding*>& Bindings = Variant->GetBindings();
2443   Если (Bindings.Num() > 0)
2445     Вызывает TargetBindings.Append(Bindings)
2449 Вызывает DisplayedActors.Empty()
2450 Перебор — for (UVariantObjectBinding* Binding : TargetBindings)
2452   Если (Binding == nullptr)
2454     Вызывает DisplayedActors.Add(MakeShareable(new FVariantManagerDisplayNode(nullptr, nullptr)))
2456   Иначе
2458     Вызывает DisplayedActors.Add(MakeShareable(new FVariantManagerActorNode(Binding, nullptr, VariantManagerPtr)))
2459     Вызывает CachedDisplayedActorPaths.Add(Binding->GetObjectPath())
2465 Вызывает Selection.SuspendBroadcast()
2466 Вызывает Selection.EmptySelectedActorNodes()
2467 Вызывает CachedSelectedActorPaths.Empty()
2469 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& DisplayedNode : DisplayedActors)
2471   Если (DisplayedNode->GetType() == EVariantManagerNodeType::Actor)
2473     Объявляет — const TSharedRef<FVariantManagerActorNode>& DisplayedActor = StaticCastSharedRef<FVariantManagerActorNode>(DisplayedNode);
2475     Объявляет — TWeakObjectPtr<UVariantObjectBinding> Binding = DisplayedActor->GetObjectBinding();
2476     Если (Binding.IsValid() && SelectedNodePaths.Contains(Binding->GetPathName()))
2478       Вызывает Selection.AddActorNodeToSelection(DisplayedActor)
2479       Вызывает CachedSelectedActorPaths.Add(Binding->GetObjectPath())
2484 Вызывает SelectedNodePaths.Empty()
2487 Вызывает ActorListView->UpdateListViewFromSelection()
2488 Вызывает ActorListView->RebuildList()
2489 Вызывает Selection.ResumeBroadcast()
2494 Вызывает RefreshPropertyList()
2495 Вызывает RefreshDependencyLists()
```

<a id="sym-202121"></a>

## SVariantManagerUtils::FPropertyPanelRow::FPropertyPanelRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2509 · function

```
SVariantManagerUtils::FPropertyPanelRow::FPropertyPanelRow(ERowType InRowType,TArray<UPropertyValue * > && InPropertyValues)
```

AST · строки 2509–2522

```
2510 Инициализирует — : PropertyValues(InPropertyValues) , FunctionCaller(nullptr) , Binding(nullptr) , RowType(InRowType) , DisplayOrder(UINT32_MAX)
2516 Вызывает ensure(RowType == ERowType::PropertyValue)
2518 Перебор — for (UPropertyValue* PropertyValue : PropertyValues)
2520   Записывает в DisplayOrder значение FMath::Min(DisplayOrder, PropertyValue->GetDisplayOrder())
```

<a id="sym-202122"></a>

## SVariantManagerUtils::FPropertyPanelRow::FPropertyPanelRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2524 · function

```
SVariantManagerUtils::FPropertyPanelRow::FPropertyPanelRow(ERowType InRowType,FFunctionCaller * InFunctionCaller,UVariantObjectBinding * InBinding)
```

AST · строки 2524–2533

```
2525 Инициализирует — : FunctionCaller(InFunctionCaller) , Binding(InBinding) , RowType(InRowType) , DisplayOrder(UINT32_MAX)
2530 Вызывает ensure(RowType == ERowType::FunctionCaller)
2532 Записывает в DisplayOrder значение FunctionCaller->GetDisplayOrder()
```

<a id="sym-202123"></a>

## SVariantManagerUtils::FPropertyPanelRow::GetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2535 · function

```
FName SVariantManagerUtils::FPropertyPanelRow::GetName() const
```

AST · строки 2535–2547

```
2537 Если (RowType == ERowType::PropertyValue && PropertyValues.Num() > 0)
2539   Возвращает *PropertyValues[0]->GetFullDisplayString()
2541 Иначе
2541   Если (RowType == ERowType::FunctionCaller && FunctionCaller)
2543     Возвращает FunctionCaller->FunctionName
2546 Возвращает NAME_None
```

<a id="sym-202124"></a>

## SVariantManager::RefreshPropertyList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2559 · function

```
void SVariantManager::RefreshPropertyList()
```

AST · строки 2559–2676

```
2562 Если ( CapturedPropertyListView == nullptr )
2564   Завершает вызов без значения
2567 Объявляет — FVariantManagerSelection& Selection = VariantManagerPtr.Pin()->GetSelection();
2569 Объявляет — TArray<UPropertyValue*> Properties;
2571 Объявляет — TArray<SVariantManagerUtils::FPropertyPanelRow> Rows;
2573 Перебор — for (const TSharedRef<FVariantManagerActorNode>& Node : Selection.GetSelectedActorNodes())
2575   Объявляет — UVariantObjectBinding* Binding = Node->GetObjectBinding().Get();
2576   Если (Binding == nullptr || Binding->GetObject() == nullptr)
2578     Переходит к следующей итерации — continue;
2581   Вызывает Properties.Append(Binding->GetCapturedProperties())
2584   Перебор — for (FFunctionCaller& Caller : Binding->GetFunctionCallers())
2586     Вызывает Rows.Emplace(SVariantManagerUtils::ERowType::FunctionCaller, &Caller, Binding)
2591 Объявляет — TMap<uint32, TArray<UPropertyValue*>> PropsByHash;
2592 Перебор — for (UPropertyValue* Property : Properties)
2594   Если (!Property)
2596     Переходит к следующей итерации — continue;
2599   Объявляет — uint32 Hash = Property->GetPropertyPathHash();
2600   Вызывает PropsByHash.FindOrAdd(Hash).Add(Property)
2604 Перебор — for (TTuple<uint32, TArray<UPropertyValue*>>& HashToPropArray : PropsByHash)
2606   Вызывает Rows.Emplace(SVariantManagerUtils::ERowType::PropertyValue, MoveTemp(HashToPropArray.Value))
2608 Вызывает PropsByHash.Reset()
2610 Вызывает Rows.Sort([](const SVariantManagerUtils::FPropertyPanelRow& Left, const SVariantManagerUtils::FPropertyPanelRow& Right) { if (Left.DisplayOrder == Right.DisplayOrder) { return Left.GetName().LexicalLess(Right.GetName()); } return Left.DisplayOrder < Right.DisplayOrder; })
2620 Вызывает DisplayedPropertyNodes.Empty()
2621 Перебор — for(SVariantManagerUtils::FPropertyPanelRow& Row : Rows)
2623   Если (Row.RowType == SVariantManagerUtils::ERowType::PropertyValue)
2625     Объявляет — TArray<UPropertyValue*>& Props = Row.PropertyValues;
2626     Если (Props.Num() < 1)
2628       Переходит к следующей итерации — continue;
2632     Объявляет — UPropertyValue* FirstProp = Props[0];
2633     Вызывает FirstProp->Resolve()
2635     Объявляет — UScriptStruct* Struct = FirstProp->GetStructPropertyStruct();
2636     Объявляет — UEnum* Enum = FirstProp->GetEnumPropertyEnum();
2638     Если (Struct)
2640       Объявляет — FName StructName = Struct->GetFName();
2641       Если (StructName == NAME_Color || StructName == NAME_LinearColor)
2643         Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerColorPropertyNode>(Props, VariantManagerPtr))
2645       Иначе
2647         Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerStructPropertyNode>(Props, VariantManagerPtr))
2650     Иначе
2650       Если (Enum)
2652         Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerEnumPropertyNode>(Props, VariantManagerPtr))
2654       Иначе
2654         Если (FirstProp->GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()) || FirstProp->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()) || FirstProp->GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
2658           Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerStringPropertyNode>(Props, VariantManagerPtr))
2660         Иначе
2660           Если (FirstProp->GetPropCategory() == EPropertyValueCategory::Option)
2662             Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerOptionPropertyNode>(Props, VariantManagerPtr))
2664           Иначе
2666             Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerPropertyNode>(Props, VariantManagerPtr))
2669   Иначе
2669     Если (Row.RowType == SVariantManagerUtils::ERowType::FunctionCaller && Row.Binding && Row.FunctionCaller)
2671       Вызывает DisplayedPropertyNodes.Add(MakeShared<FVariantManagerFunctionPropertyNode>(Row.Binding, *Row.FunctionCaller, VariantManagerPtr))
2675 Вызывает CapturedPropertyListView->RequestListRefresh()
```

<a id="sym-202125"></a>

## SVariantManager::RefreshPropertyList::__anon731270021002

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2611 · function

```
SVariantManager::RefreshPropertyList::__anon731270021002(const SVariantManagerUtils::FPropertyPanelRow& Left, const SVariantManagerUtils::FPropertyPanelRow& Right)
```

Лямбда AST · строки 2611–2618

```
2610 Захват лямбды — []
2612 Если (Left.DisplayOrder == Right.DisplayOrder)
2614   Возвращает Left.GetName().LexicalLess(Right.GetName())
2617 Возвращает Left.DisplayOrder < Right.DisplayOrder
```

<a id="sym-202126"></a>

## SVariantManager::RefreshDependencyLists

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2678 · function

```
void SVariantManager::RefreshDependencyLists()
```

AST · строки 2678–2733

```
2680 Если (!DependenciesList)
2682   Завершает вызов без значения
2685 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2686 Если (!PinnedVariantManager.IsValid())
2688   Завершает вызов без значения
2691 Вызывает DisplayedDependencies.Reset()
2693 Объявляет — TArray<UVariant*> SelectedVariants;
2694 Объявляет — TArray<UVariantSet*> SelectedVariantSets;
2695 Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
2696 Если (SelectedVariants.Num() == 1)
2698   Объявляет — UVariant* SelectedVariant = SelectedVariants[0];
2700   Цикл — for (int32 Index = 0; Index < SelectedVariant->GetNumDependencies(); ++Index)
2702     Объявляет — FVariantDependencyModelPtr Model = MakeShared<FVariantDependencyModel>( SelectedVariant, &SelectedVariant->GetDependency(Index), false, false);
2708     Вызывает DisplayedDependencies.Add(Model)
2711   Объявляет — const bool bOnlyEnabledDependencies = false;
2712   Объявляет — TArray<UVariant*> Dependents = SelectedVariant->GetDependents(PinnedVariantManager->GetCurrentLevelVariantSets(), bOnlyEnabledDependencies);
2714   Если (Dependents.Num() > 0)
2717     Вызывает DisplayedDependencies.Add(MakeShared<FVariantDependencyModel>(nullptr, nullptr, false, true))
2720   Перебор — for (UVariant* Dependent : Dependents)
2722     Объявляет — FVariantDependencyModelPtr Model = MakeShared<FVariantDependencyModel>( Dependent, nullptr, true, false);
2728     Вызывает DisplayedDependencies.Add(Model)
2732 Вызывает DependenciesList->RequestListRefresh()
```

<a id="sym-202127"></a>

## SVariantManager::UpdatePropertyDefaults

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2735 · function

```
void SVariantManager::UpdatePropertyDefaults()
```

AST · строки 2735–2757

```
2737 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
2738 Если (PinnedVariantManager.IsValid())
2740   Если (ULevelVariantSets* LVS = PinnedVariantManager->GetCurrentLevelVariantSets())
2742     Перебор — for (UVariantSet* VarSet : LVS->GetVariantSets())
2744       Перебор — for (UVariant* Var : VarSet->GetVariants())
2746         Перебор — for (UVariantObjectBinding* Binding : Var->GetBindings())
2748           Перебор — for (UPropertyValue* Prop : Binding->GetCapturedProperties())
2750             Вызывает Prop->ClearDefaultValue()
```

<a id="sym-202128"></a>

## SVariantManager::OnBlueprintCompiled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2759 · function

```
void SVariantManager::OnBlueprintCompiled()
```

AST · строки 2759–2765

```
2761 Вызывает RefreshPropertyList()
2764 Вызывает UpdatePropertyDefaults()
```

<a id="sym-202129"></a>

## SVariantManager::OnMapChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2767 · function

```
void SVariantManager::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 2767–2771

```
2769 Вызывает CachedAllActorPaths.Empty()
2770 Вызывает RefreshActorList()
```

<a id="sym-202130"></a>

## SVariantManager::OnOutlinerSearchChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2773 · function

```
void SVariantManager::OnOutlinerSearchChanged(const FText & Filter)
```

AST · строки 2773–2783

```
2775 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
2776 Если (VariantManager.IsValid())
2778   Объявляет — const FString& FilterString = Filter.ToString();
2780   Вызывает VariantManager->GetNodeTree()->FilterNodes(FilterString)
2781   Вызывает NodeTreeView->Refresh()
```

<a id="sym-202131"></a>

## SVariantManager::OnDragEnter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2785 · function

```
void SVariantManager::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2785–2787

```
2786 Пустое тело функции.
```

<a id="sym-202132"></a>

## SVariantManager::OnDragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2789 · function

```
void SVariantManager::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 2789–2791

```
2790 Пустое тело функции.
```

<a id="sym-202133"></a>

## SVariantManager::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2793 · function

```
FReply SVariantManager::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2793–2808

```
2807 Возвращает FReply::Unhandled()
```

<a id="sym-202134"></a>

## SVariantManager::OnDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2810 · function

```
FReply SVariantManager::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2810–2843

```
2842 Возвращает FReply::Unhandled()
```

<a id="sym-202135"></a>

## SVariantManager::OnKeyDown

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2845 · function

```
FReply SVariantManager::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2845–2863

```
2848 Если (VariantTreeCommandBindings->ProcessCommandBindings( InKeyEvent ))
2850   Возвращает FReply::Handled()
2853 Объявляет — const FKey Key = InKeyEvent.GetKey();
2855 Если (Key == EKeys::Enter)
2857   Вызывает SwitchOnSelectedVariant()
2859   Возвращает FReply::Handled()
2862 Возвращает FReply::Unhandled()
```

<a id="sym-202136"></a>

## SVariantManager::OnFocusChanging

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2865 · function

```
void SVariantManager::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 2865–2871

```
2866 Пустое тело функции.
```

<a id="sym-202137"></a>

## SVariantManager::OnAddVariantSetClicked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2873 · function

```
FReply SVariantManager::OnAddVariantSetClicked()
```

AST · строки 2873–2879

```
2875 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddVariantSetTransaction", "Create a new variant set"));
2877 Вызывает CreateNewVariantSet()
2878 Возвращает FReply::Handled()
```

<a id="sym-202138"></a>

## SVariantManager::OnSummonAddActorMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2881 · function

```
FReply SVariantManager::OnSummonAddActorMenu()
```

AST · строки 2881–3002

```
2883 Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
2884 Если (!VarMan.IsValid())
2886   Возвращает FReply::Unhandled()
2889 Объявляет — TArray<UVariant*> SelectedVariants;
2890 Объявляет — TArray<UVariantSet*> SelectedVariantSets;
2891 Вызывает VarMan->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
2892 Если (SelectedVariants.Num() + SelectedVariantSets.Num() == 0)
2894   Возвращает FReply::Unhandled()
2897 Перебор — for (UVariantSet* VarSet : SelectedVariantSets)
2899   Если (!VarSet)
2901     Переходит к следующей итерации — continue;
2904   Вызывает SelectedVariants.Append(VarSet->GetVariants())
2908 Объявляет — TArray<TSet<const AActor*>> BoundActorSets;
2909 Вызывает BoundActorSets.SetNum(SelectedVariants.Num())
2910 Цикл — for (int32 VariantIndex = 0; VariantIndex < SelectedVariants.Num(); ++VariantIndex)
2912   Объявляет — UVariant* SelectedVariant = SelectedVariants[VariantIndex];
2913   Если (!SelectedVariant)
2915     Переходит к следующей итерации — continue;
2918   Объявляет — const TArray<UVariantObjectBinding*>& Bindings = SelectedVariant->GetBindings();
2920   Объявляет — TSet<const AActor*>& BoundActors = BoundActorSets[VariantIndex];
2921   Вызывает BoundActors.Reserve(Bindings.Num())
2922   Перебор — for (UVariantObjectBinding* Binding : Bindings)
2924     Если (!Binding)
2926       Переходит к следующей итерации — continue;
2929     Если (AActor* BoundActor = Cast<AActor>(Binding->GetObject()))
2931       Вызывает BoundActors.Add(BoundActor)
2935 Объявляет — TSet<const AActor*> CommonActorSet;
2936 Если (BoundActorSets.Num() > 0)
2938   Записывает в CommonActorSet значение BoundActorSets[0]
2939   Цикл — for (int32 Index = 1; Index < BoundActorSets.Num(); ++Index)
2941     Записывает в CommonActorSet значение CommonActorSet.Intersect(BoundActorSets[Index])
2945 Объявляет — auto IsActorValidForAssignment = [CommonActorSet](const AActor* InActor) { return !CommonActorSet.Contains(InActor); };
2950 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
2951 Записывает в InitOptions.bShowHeaderRow значение true
2952 Записывает в InitOptions.bShowSearchBox значение true
2953 Записывает в InitOptions.bShowCreateNewFolder значение false
2954 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
2955 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
2956 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda( IsActorValidForAssignment ))
2959 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
2960 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew( SBox ) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([SelectedVariants, VarMan, this](AActor* Actor) { if (!Actor) { return; } FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(FText::Format( LOCTEXT("AddActorPlusTransaction", "Add actor '{0}' to selected variants"), FText::FromString(Actor->GetActorLabel()))); VarMan->CreateObjectBindings({Actor}, SelectedVariants); RefreshActorList(); }) ) ];
2988 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2989 Вызывает MenuBuilder.BeginSection(TEXT("ChooseActorSection"), LOCTEXT("ChooseActor", "Choose Actor:"))
2990 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
2992 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
2993 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuBuilder.MakeWidget(), MouseCursorLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
3001 Возвращает FReply::Handled()
```

<a id="sym-202139"></a>

## SVariantManager::OnSummonAddActorMenu::__anon731270021102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2946 · function

```
SVariantManager::OnSummonAddActorMenu::__anon731270021102(const AActor* InActor)
```

Лямбда AST · строки 2946–2948

```
2945 Захват лямбды — [CommonActorSet]
2947 Возвращает !CommonActorSet.Contains(InActor)
```

<a id="sym-202140"></a>

## SVariantManager::OnSummonAddActorMenu::__anon731270021202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 2968 · function

```
SVariantManager::OnSummonAddActorMenu::__anon731270021202(AActor* Actor)
```

Лямбда AST · строки 2968–2982

```
2967 Захват лямбды — [SelectedVariants, VarMan, this]
2969 Если (!Actor)
2971   Завершает вызов без значения
2974 Вызывает FSlateApplication::Get().DismissAllMenus()
2976 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddActorPlusTransaction", "Add actor '{0}' to selected variants"), FText::FromString(Actor->GetActorLabel())));
2980 Вызывает VarMan->CreateObjectBindings({Actor}, SelectedVariants)
2981 Вызывает RefreshActorList()
```

<a id="sym-202141"></a>

## SVariantManager::OnAddDependencyClicked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3004 · function

```
FReply SVariantManager::OnAddDependencyClicked()
```

AST · строки 3004–3029

```
3006 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
3007 Если (!PinnedVariantManager.IsValid())
3009   Возвращает FReply::Handled()
3012 Объявляет — TArray<UVariant*> Variants;
3013 Объявляет — TArray<UVariantSet*> VariantSets;
3014 Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Variants, VariantSets)
3015 Если (Variants.Num() == 1 && Variants[0] != nullptr)
3017   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddDependencyTransaction", "Add a dependency to variant '{0}'"), Variants[0]->GetDisplayText() ));
3022   Объявляет — UVariant* SelectedVariant = Variants[0];
3024   Объявляет — FVariantDependency Dependency;
3025   Вызывает SelectedVariant->AddDependency(Dependency)
3028 Возвращает FReply::Handled()
```

<a id="sym-202142"></a>

## AutoCaptureProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3033 · function

```
bool AutoCaptureProperty(FVariantManager * VarMan,AActor * TargetActor,const FString & PropertyPath,const FProperty * Property)
```

AST · строки 3033–3094

```
3037 Если (!VarMan || !TargetActor || TargetActor->HasAnyFlags(RF_Transient) || PropertyPath.IsEmpty())
3039   Возвращает false
3043 Объявляет — TArray<UVariant*> SelectedVariants;
3044 Объявляет — TArray<UVariantSet*> SelectedVariantSets;
3045 Вызывает VarMan->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
3046 Если (SelectedVariants.Num() < 1)
3048   Возвращает false
3052 Объявляет — TArray<AActor*> TargetActorArr{TargetActor};
3053 Объявляет — TArray<UVariantObjectBinding*> Bindings = VarMan->CreateObjectBindings(TargetActorArr, SelectedVariants);
3054 Если (Bindings.Num() < 1)
3056   Возвращает false
3060 Объявляет — TArray<TSharedPtr<FCapturableProperty>> OutProps;
3061 Вызывает VarMan->GetCapturableProperties(TargetActorArr, OutProps, PropertyPath, true)
3062 Если (OutProps.Num() == 0)
3064   Возвращает false
3067 Объявляет — TArray<UPropertyValue*> CreatedProps = VarMan->CreatePropertyCaptures(OutProps, {Bindings}, true);
3071 Объявляет — FProperty* FilterProperty = const_cast<FProperty*>(Property);
3072 Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
3074   Записывает в FilterProperty значение ArrayProp->Inner
3078 Объявляет — bool bIsSelectedOption = Cast<ASwitchActor>(TargetActor) && PropertyPath == SWITCH_ACTOR_SELECTED_OPTION_NAME;
3081 Перебор — for (UVariantObjectBinding* Binding : Bindings)
3083   Перебор — for (UPropertyValue* PropertyValue : Binding->GetCapturedProperties())
3085     Если ((FilterProperty && PropertyValue->ContainsProperty(FilterProperty)) || (Cast<UPropertyValueOption>(PropertyValue) && bIsSelectedOption))
3088       Вызывает PropertyValue->RecordDataFromResolvedObject()
3093 Возвращает true
```

<a id="sym-202143"></a>

## SVariantManagerUtils::GetAllActorPaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3099 · function

```
TSet<FString> SVariantManagerUtils::GetAllActorPaths(const ULevelVariantSets * LVS)
```

AST · строки 3099–3140

```
3101 Если (LVS == nullptr)
3103   Возвращает {}
3106 Объявляет — TSet<FString> Result;
3108 Перебор — for (const UVariantSet* VarSet : LVS->GetVariantSets())
3110   Если (VarSet == nullptr)
3112     Переходит к следующей итерации — continue;
3115   Перебор — for (const UVariant* Var : VarSet->GetVariants())
3117     Если (Var == nullptr)
3119       Переходит к следующей итерации — continue;
3122     Перебор — for (const UVariantObjectBinding* Binding : Var->GetBindings())
3124       Если (Binding == nullptr)
3126         Переходит к следующей итерации — continue;
3131       Если (UObject* Actor = Binding->GetObject())
3133         Вызывает Result.Add(Actor->GetPathName())
3139 Возвращает Result
```

<a id="sym-202144"></a>

## SVariantManagerUtils::ENUM_CLASS_FLAGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3151 · prototype

```
SVariantManagerUtils::ENUM_CLASS_FLAGS(EObjectType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-202145"></a>

## SVariantManagerUtils::GetObjectType

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3153 · function

```
EObjectType SVariantManagerUtils::GetObjectType(UObject * Object)
```

AST · строки 3153–3183

```
3155 Если (Object == nullptr)
3157   Возвращает EObjectType::None
3160 Объявляет — UClass* ObjectClass = Object->GetClass();
3161 Если (ObjectClass->IsChildOf(UPropertyValue::StaticClass()))
3163   Возвращает EObjectType::PropertyValue
3165 Иначе
3165   Если (ObjectClass->IsChildOf(UVariantObjectBinding::StaticClass()))
3167     Возвращает EObjectType::VariantObjectBinding
3169   Иначе
3169     Если (ObjectClass->IsChildOf(UVariant::StaticClass()))
3171       Возвращает EObjectType::Variant
3173     Иначе
3173       Если (ObjectClass->IsChildOf(UVariantSet::StaticClass()))
3175         Возвращает EObjectType::VariantSet
3177       Иначе
3177         Если (ObjectClass->IsChildOf(ULevelVariantSets::StaticClass()))
3179           Возвращает EObjectType::LevelVariantSets
3182 Возвращает EObjectType::None
```

<a id="sym-202146"></a>

## SVariantManager::OnObjectTransacted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3186 · function

```
void SVariantManager::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & Event)
```

AST · строки 3186–3281

```
3189 Если (Event.GetEventType() != ETransactionObjectEventType::Finalized)
3191   Завершает вызов без значения
3194 Если (Object == nullptr)
3196   Завершает вызов без значения
3199 Объявляет — SVariantManagerUtils::EObjectType ObjectType = SVariantManagerUtils::GetObjectType(Object);
3202 Если (EnumHasAnyFlags(ObjectType, SVariantManagerUtils::EObjectType::PropertyValue | SVariantManagerUtils::EObjectType::VariantObjectBinding | SVariantManagerUtils::EObjectType::Variant))
3206   Вызывает RefreshVariantTree()
3210 Если (EnumHasAnyFlags(ObjectType, SVariantManagerUtils::EObjectType::VariantObjectBinding | SVariantManagerUtils::EObjectType::Variant | SVariantManagerUtils::EObjectType::VariantSet | SVariantManagerUtils::EObjectType::LevelVariantSets))
3215   Вызывает CachedAllActorPaths.Empty()
3218 Объявляет — AActor* TargetActor = Cast<AActor>(Object);
3219 Если (TargetActor == nullptr)
3221   Если (UActorComponent* ObjectAsActorComponent = Cast<UActorComponent>(Object))
3223     Записывает в TargetActor значение ObjectAsActorComponent->GetOwner()
3228 Если (TargetActor != nullptr)
3230   Объявляет — FString ActorPath = TargetActor->GetPathName();
3234   Объявляет — FString ParentActorPath;
3235   Если (ASwitchActor* SwitchActorParent = Cast<ASwitchActor>(TargetActor->GetAttachParentActor()))
3237     Если (Object->IsA(USceneComponent::StaticClass()) && Event.GetChangedProperties().Contains(USceneComponent::GetVisiblePropertyName()))
3239       Записывает в ParentActorPath значение SwitchActorParent->GetPathName()
3240       Объявляет — bool bSwitchWasCapturedAlready = CachedDisplayedActorPaths.Contains(ParentActorPath);
3244       Если (bAutoCaptureProperties)
3246         Объявляет — TSharedPtr<FVariantManager> PinnedVarMan = VariantManagerPtr.Pin();
3247         Объявляет — bool bDidSomething = AutoCaptureProperty(PinnedVarMan.Get(), SwitchActorParent, SWITCH_ACTOR_SELECTED_OPTION_NAME, nullptr);
3249         Если (bDidSomething && !bSwitchWasCapturedAlready)
3251           Вызывает RefreshActorList()
3259   Если (CachedSelectedActorPaths.Contains(ActorPath) || CachedSelectedActorPaths.Contains(ParentActorPath))
3261     Вызывает RefreshPropertyList()
3265   Если (CachedAllActorPaths.Num() == 0)
3267     Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
3268     Если (VarMan.IsValid())
3270       Объявляет — TSet<FString> DiscoveredActorPaths = SVariantManagerUtils::GetAllActorPaths(VarMan->GetCurrentLevelVariantSets());
3271       Записывает в CachedAllActorPaths значение MoveTemp(DiscoveredActorPaths)
3276   Если (CachedAllActorPaths.Contains(ActorPath) || CachedAllActorPaths.Contains(ParentActorPath))
3278     Вызывает RefreshVariantTree()
```

<a id="sym-202147"></a>

## SVariantManagerUtils::ReconstructPropertyPath

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3297 · function

```
FReconstructionResult SVariantManagerUtils::ReconstructPropertyPath(UObject * SomeObject,FProperty * ParentProperty,FProperty * ChildProperty)
```

AST · строки 3297–3432

```
3299 Объявляет — FReconstructionResult Result;
3300 Если (!SomeObject || !ParentProperty)
3302   Возвращает Result
3305 Объявляет — FString ComponentPath;
3307 Объявляет — AActor* TargetActor = nullptr;
3308 Объявляет — USceneComponent* LeafComponent = Cast<USceneComponent>(SomeObject);
3309 Если (LeafComponent)
3311   Записывает в TargetActor значение LeafComponent->GetOwner()
3313 Иначе
3313   Если (UActorComponent* ObjAsActorComp = Cast<UActorComponent>(SomeObject))
3315     Записывает в TargetActor значение ObjAsActorComp->GetOwner()
3319     Записывает в ComponentPath значение ObjAsActorComp->GetName() + PATH_DELIMITER
3321   Иначе
3323     Записывает в TargetActor значение Cast<AActor>(SomeObject)
3325 Если (!TargetActor)
3327   Возвращает Result
3335 Если (TargetActor == SomeObject)
3337   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ParentProperty))
3339     Объявляет — void* ObjectContainer = ObjectProperty->ContainerPtrToValuePtr<void>(TargetActor);
3340     Объявляет — UObject* TargetObject = ObjectProperty->GetObjectPropertyValue(ObjectContainer);
3342     Если (USceneComponent* StartingSceneComp = Cast<USceneComponent>(TargetObject))
3344       Если (StartingSceneComp->GetOwner() == TargetActor)
3346         Записывает в LeafComponent значение StartingSceneComp
3349     Иначе
3349       Если (UActorComponent* StartingActorComp = Cast<UActorComponent>(TargetObject))
3351         Если (StartingActorComp->GetOwner() == TargetActor)
3355           Записывает в ComponentPath значение StartingActorComp->GetName() + PATH_DELIMITER
3356           Записывает в LeafComponent значение nullptr
3364 Объявляет — bool bIsBlueprintGeneratedClass = ((UObject*)TargetActor->GetClass())->IsA(UBlueprintGeneratedClass::StaticClass());
3367 Объявляет — USceneComponent* ComponentPointer = LeafComponent;
3368 Цикл с условием — while (ComponentPointer)
3370   Объявляет — USceneComponent* AttachParent = ComponentPointer->GetAttachParent();
3372   Объявляет — FString ComponentName;
3375   Если (AttachParent == nullptr || AttachParent->GetOwner() != TargetActor)
3381     Записывает в ComponentName значение bIsBlueprintGeneratedClass ? ComponentPointer->GetName() : ComponentPointer->GetClass()->GetDisplayNameText().ToString()
3385     Записывает в ComponentPointer значение nullptr
3387   Иначе
3389     Записывает в ComponentName значение ComponentPointer->GetName()
3390     Записывает в ComponentPointer значение AttachParent
3393   Записывает в ComponentPath значение ComponentName + PATH_DELIMITER + ComponentPath
3396 Объявляет — FString PropertyPath;
3398 Объявляет — FString ChildPropertyName = ChildProperty ? ChildProperty->GetDisplayNameText().ToString() : FString();
3399 Объявляет — static const TSet<FString> ProxyPropertyPaths{TEXT("Relative Location"), TEXT("Relative Rotation"), TEXT("Relative Scale 3D")};
3403 Если (ChildProperty == FVariantManagerUtils::GetOverrideMaterialsProperty())
3405   Если (UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(LeafComponent))
3408     Обновляет PropertyPath операцией += с TEXT("Material")
3413 Иначе
3413   Если (ComponentPath.IsEmpty() && ProxyPropertyPaths.Contains(ChildPropertyName))
3415     Объявляет — FString RootComponentName = bIsBlueprintGeneratedClass ? TargetActor->GetRootComponent()->GetName() : TargetActor->GetRootComponent()->GetClass()->GetDisplayNameText().ToString();
3419     Записывает в ComponentPath значение RootComponentName + PATH_DELIMITER
3420     Обновляет PropertyPath операцией += с ChildPropertyName
3422   Иначе
3424     Обновляет PropertyPath операцией += с ChildPropertyName
3427 Записывает в Result.TargetActor значение TargetActor
3428 Записывает в Result.LeafComponent значение LeafComponent
3429 Записывает в Result.PathActorToLeafComponent значение ComponentPath
3430 Записывает в Result.PathTailProperty значение PropertyPath
3431 Возвращает Result
```

<a id="sym-202148"></a>

## SVariantManager::OnObjectPropertyChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3435 · function

```
void SVariantManager::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

AST · строки 3435–3489

```
3437 Если (!bAutoCaptureProperties || !Object || !Event.Property)
3439   Завершает вызов без значения
3442 Объявляет — bool bIsStructProperty = Event.MemberProperty && Event.MemberProperty->IsA(FStructProperty::StaticClass());
3443 Объявляет — bool bIsBuiltIn = bIsStructProperty && FVariantManagerUtils::IsBuiltInStructProperty(Event.MemberProperty);
3444 Объявляет — FProperty* Prop = bIsBuiltIn? Event.MemberProperty : Event.Property;
3446 Объявляет — FString PropertyPath;
3447 Объявляет — AActor* TargetActor = nullptr;
3450 Цикл — for (int32 Index = CachedPropertyPathStack.Num() - 1; Index >= 0; --Index)
3452   Объявляет — const SVariantManager::FCachedPropertyPath& CachedPropertyPath = CachedPropertyPathStack[Index];
3454   Если (Object == CachedPropertyPath.Object && Event.Property == CachedPropertyPath.ChildProperty && Event.MemberProperty == CachedPropertyPath.ParentProperty)
3458     Записывает в PropertyPath значение CachedPropertyPath.Path
3459     Записывает в TargetActor значение CachedPropertyPath.TargetActor
3460     Вызывает CachedPropertyPathStack.RemoveAt(Index)
3461     Выходит из ближайшего цикла или switch — break;
3466 Если (PropertyPath.IsEmpty())
3468   Объявляет — SVariantManagerUtils::FReconstructionResult Result = SVariantManagerUtils::ReconstructPropertyPath(Object, Event.MemberProperty, Event.Property);
3469   Если (Result.TargetActor == nullptr)
3471     Вызывает UE_LOGF(LogVariantManager, Warning, "Failed to auto-expose property '%ls' for object '%ls'", Event.MemberProperty? *Event.MemberProperty->GetDisplayNameText().ToString() : TEXT("nullptr"), Object ? *Object->GetName() : TEXT("nullptr"))
3472     Завершает вызов без значения
3475   Записывает в PropertyPath значение Result.PathActorToLeafComponent + Result.PathTailProperty
3476   Записывает в TargetActor значение Result.TargetActor
3479 Если (PropertyPath.IsEmpty())
3481   Завершает вызов без значения
3484 Объявляет — bool bUpdatedSomething = AutoCaptureProperty(VariantManagerPtr.Pin().Get(), TargetActor, PropertyPath, Prop);
3485 Если (bUpdatedSomething)
3487   Вызывает RefreshActorList()
```

<a id="sym-202149"></a>

## SVariantManagerUtils::HashObjectAndPropChain

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3493 · function

```
int32 SVariantManagerUtils::HashObjectAndPropChain(UObject * Object,const class FEditPropertyChain & PropChain)
```

AST · строки 3493–3506

```
3495 Операция — using PropNode = TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode;
3497 Объявляет — int32 Hash = 7;
3498 Цикл — for (PropNode* Node = PropChain.GetHead(); Node; Node = Node->GetNextNode())
3500   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Node->GetValue()))
3503 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Object))
3505 Возвращает Hash
```

<a id="sym-202150"></a>

## SVariantManager::OnPreObjectPropertyChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3509 · function

```
void SVariantManager::OnPreObjectPropertyChanged(UObject * Object,const class FEditPropertyChain & PropChain)
```

AST · строки 3509–3639

```
3515 Если (!bAutoCaptureProperties || !Object)
3517   Завершает вызов без значения
3520 Объявляет — int32 Hash = SVariantManagerUtils::HashObjectAndPropChain(Object, PropChain);
3522 Объявляет — FProperty* ParentProp = PropChain.GetActiveMemberNode()->GetValue();
3523 Объявляет — FProperty* ChildProp = PropChain.GetActiveNode()->GetValue();
3525 Объявляет — SVariantManager::FCachedPropertyPath& CachedPropertyPath = CachedPropertyPaths.FindOrAdd(Hash);
3526 Объявляет — FString& Path = CachedPropertyPath.Path;
3527 Если (!CachedPropertyPath.Path.IsEmpty())
3529   Вызывает CachedPropertyPathStack.Push(CachedPropertyPath)
3530   Завершает вызов без значения
3533 Операция — using PropNode = TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode;
3534 Объявляет — PropNode* Head = PropChain.GetHead();
3535 Если (!Head || !Head->GetValue())
3537   Завершает вызов без значения
3540 Объявляет — PropNode* Tail = PropChain.GetTail();
3541 Если (!Tail || !Tail->GetValue())
3543   Завершает вызов без значения
3546 Объявляет — SVariantManagerUtils::FReconstructionResult Reconstruction = SVariantManagerUtils::ReconstructPropertyPath(Object, ParentProp, ChildProp);
3549 Цикл с условием — while (Head && Reconstruction.LeafComponent)
3551   Объявляет — FProperty* HeadProperty = Head->GetValue();
3553   Объявляет — bool bHeadPropertyInLeafComponent = false;
3554   Цикл — for (TFieldIterator<FProperty> PropertyIterator(Reconstruction.LeafComponent->GetClass()); PropertyIterator; ++PropertyIterator)
3556     Если (*PropertyIterator == HeadProperty)
3558       Записывает в bHeadPropertyInLeafComponent значение true
3559       Выходит из ближайшего цикла или switch — break;
3563   Если (bHeadPropertyInLeafComponent)
3565     Выходит из ближайшего цикла или switch — break;
3568   Записывает в Head значение Head->GetNextNode()
3573 Объявляет — bool bShowCategories = false;
3574 Объявляет — FString IntermediatePath = PATH_DELIMITER;
3575 Цикл — for (PropNode* Node = Head; Node; Node = Node->GetNextNode())
3577   Объявляет — FProperty* Prop = Node->GetValue();
3578   Если (!Prop)
3580     Завершает вызов без значения
3583   Объявляет — FString PropertyName = Prop->GetDisplayNameText().ToString();
3586   Если (bShowCategories)
3588     Объявляет — FString Category = Prop->GetMetaData(TEXT("Category"));
3589     Если (!Category.IsEmpty())
3591       Записывает в Category значение Category.Replace(TEXT("|"), PATH_DELIMITER)
3593       Объявляет — int32 LastDelimiterIndex = Category.Find(PATH_DELIMITER, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
3594       Объявляет — FString LastCategorySegment = (LastDelimiterIndex == INDEX_NONE) ? Category : Category.RightChop(LastDelimiterIndex + 1);
3596       Если (!IntermediatePath.EndsWith(PATH_DELIMITER + Category + PATH_DELIMITER) && LastCategorySegment != PropertyName)
3599         Обновляет IntermediatePath операцией += с Category + PATH_DELIMITER
3604   Если (Node == Tail)
3606     Выходит из ближайшего цикла или switch — break;
3609   Обновляет IntermediatePath операцией += с PropertyName + PATH_DELIMITER
3611   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Prop))
3613     Если (FVariantManagerUtils::IsBuiltInStructProperty(Prop))
3616       Вызывает Reconstruction.PathTailProperty.Empty()
3617       Вызывает IntermediatePath.RemoveFromEnd(PATH_DELIMITER)
3618       Выходит из ближайшего цикла или switch — break;
3620     Иначе
3620       Если (FVariantManagerUtils::IsWalkableStructProperty(Prop))
3622         Записывает в bShowCategories значение true
3625   Иначе
3627     Записывает в bShowCategories значение false
3630 Вызывает IntermediatePath.RemoveFromStart(PATH_DELIMITER)
3632 Записывает в CachedPropertyPath.Object значение Object
3633 Записывает в CachedPropertyPath.ParentProperty значение ParentProp
3634 Записывает в CachedPropertyPath.ChildProperty значение ChildProp
3635 Записывает в CachedPropertyPath.TargetActor значение Reconstruction.TargetActor
3636 Записывает в CachedPropertyPath.Path значение Reconstruction.PathActorToLeafComponent + IntermediatePath + Reconstruction.PathTailProperty
3638 Вызывает CachedPropertyPathStack.Push(CachedPropertyPath)
```

<a id="sym-202151"></a>

## SVariantManager::OnPieEvent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3641 · function

```
void SVariantManager::OnPieEvent(bool bIsSimulating)
```

AST · строки 3641–3673

```
3647 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
3648 Если (PinnedVariantManager.IsValid())
3650   Если (ULevelVariantSets* LVS = PinnedVariantManager->GetCurrentLevelVariantSets())
3652     Перебор — for (UVariantSet* VarSet : LVS->GetVariantSets())
3654       Перебор — for (UVariant* Var : VarSet->GetVariants())
3656         Перебор — for (UVariantObjectBinding* Binding : Var->GetBindings())
3658           Перебор — for (UPropertyValue* Prop : Binding->GetCapturedProperties())
3660             Вызывает Prop->ClearLastResolve()
3668 Вызывает CachedPropertyPaths.Empty()
3669 Вызывает CachedPropertyPathStack.Empty()
3671 Вызывает CachedAllActorPaths.Empty()
3672 Вызывает RefreshActorList()
```

<a id="sym-202152"></a>

## SVariantManager::ReorderPropertyNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3675 · function

```
void SVariantManager::ReorderPropertyNodes(const TArray<TSharedPtr<FVariantManagerPropertyNode>> & TheseNodes,TSharedPtr<FVariantManagerPropertyNode> Pivot,EItemDropZone RelativePosition)
```

AST · строки 3675–3701

```
3677 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderedPropertyTransaction", "Reorder property or function captures"));
3680 Перебор — for (const TSharedPtr<FVariantManagerPropertyNode>& ThisNode : TheseNodes)
3682   Вызывает DisplayedPropertyNodes.Remove(ThisNode)
3686 Объявляет — int32 Index = DisplayedPropertyNodes.IndexOfByKey(Pivot);
3687 Обновляет Index операцией += с RelativePosition == EItemDropZone::BelowItem ? 1 : 0
3688 Вызывает DisplayedPropertyNodes.Insert(TheseNodes, Index)
3691 Объявляет — uint32 Order = 0;
3692 Перебор — for (TSharedPtr<FVariantManagerPropertyNode>& DisplayedNode : DisplayedPropertyNodes)
3694   Если (DisplayedNode.IsValid())
3696     Вызывает DisplayedNode->SetDisplayOrder(Order++)
3700 Вызывает RefreshPropertyList()
```

<a id="sym-202153"></a>

## SVariantManager::GenerateRightTreeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3703 · function

```
TSharedRef<ITableRow> SVariantManager::GenerateRightTreeRow(TSharedRef<ERightTreeRowType> RowType,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 3703–3725

```
3705 Объявляет — TSharedRef<STableRow<TSharedRef<ERightTreeRowType>>> TableRow = SNew( STableRow<TSharedRef<ERightTreeRowType>>, OwnerTable );
3707 Объявляет — TSharedPtr<SWidget> RowContent = SNullWidget::NullWidget;
3708 Выбор ветви — switch ( *RowType )
3710   Ветка ERightTreeRowType::DependenciesHeader
3711     Записывает в RowContent значение GenerateRightTreeHeaderRowContent(*RowType, TableRow)
3712     Выходит из ближайшего цикла или switch — break;
3713   Ветка ERightTreeRowType::PropertiesContent
3714     Записывает в RowContent значение GenerateRightTreePropertiesRowContent()
3715     Выходит из ближайшего цикла или switch — break;
3716   Ветка ERightTreeRowType::DependenciesContent
3717     Записывает в RowContent значение GenerateRightTreeDependenciesRowContent()
3718     Выходит из ближайшего цикла или switch — break;
3719   Ветка default
3720     Выходит из ближайшего цикла или switch — break;
3723 Вызывает TableRow->SetRowContent(RowContent.ToSharedRef())
3724 Возвращает TableRow
```

<a id="sym-202154"></a>

## SVariantManager::GenerateRightTreeHeaderRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3727 · function

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreeHeaderRowContent(ERightTreeRowType RowType,TSharedRef<STableRow<TSharedRef<ERightTreeRowType>>> InTableRow)
```

AST · строки 3727–3819

```
3729 Объявляет — const bool bUseNewAssetPicker = UE::VariantManager::Get_CVar_VariantManager_AssetPicker().GetValueOnGameThread();
3731 Возвращает SNew(SBox) [ SNew(SBorder) .VAlign( VAlign_Center ) .HAlign(HAlign_Fill) .BorderImage(&HeaderStyle->NormalBrush) .Padding(FMargin(10, 7, 8, 8)) [ SNew(SHorizontalBox) .IsEnabled_Lambda([this]() { TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin(); if (PinnedVariantManager.IsValid()) { TArray<UVariant*> SelectedVariants; TArray<UVariantSet*> SelectedVariantSets; PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets); return SelectedVariants.Num() == 1; } return false; }) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SExpanderArrow, InTableRow).IndentAmount(FVariantManagerStyle::Get().GetFloat("VariantManager.Spacings.IndentAmount")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0f) [ bUseNewAssetPicker ? SNew(SRichTextBlock) .Text(LOCTEXT("Dependencies", "Dependencies")) : SNew(SRichTextBlock) .Text(LOCTEXT("Dependencies", "Dependencies")) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SVariantManager::OnAddDependencyClicked) .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddDependencyTooltip", "Add a new dependency to this variant")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(24.0f) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ SNew(SBox) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SVariantManager::OnDeleteSelectedDependencies) .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("DeleteDependency", "Delete selected dependencies")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] ]
```

<a id="sym-202155"></a>

## SVariantManager::GenerateRightTreeHeaderRowContent::__anon731270021302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3741 · function

```
SVariantManager::GenerateRightTreeHeaderRowContent::__anon731270021302()
```

Лямбда AST · строки 3741–3752

```
3740 Захват лямбды — [this]
3742 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
3743 Если (PinnedVariantManager.IsValid())
3745   Объявляет — TArray<UVariant*> SelectedVariants;
3746   Объявляет — TArray<UVariantSet*> SelectedVariantSets;
3747   Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
3749   Возвращает SelectedVariants.Num() == 1
3751 Возвращает false
```

<a id="sym-202156"></a>

## SVariantManager::OnDeleteSelectedDependencies

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3821 · function

```
FReply SVariantManager::OnDeleteSelectedDependencies()
```

AST · строки 3821–3855

```
3823 Объявляет — TArray<FVariantDependencyModelPtr> SelectedItems = DependenciesList->GetSelectedItems();
3825 Если (SelectedItems.Num() > 0)
3827   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteDependencies", "Delete variant dependencies"));
3829   Перебор — for (FVariantDependencyModelPtr Item : SelectedItems)
3831     Объявляет — UVariant* ParentVariant = Item->ParentVariant.Get();
3832     Если (Item->Dependency && ParentVariant)
3834       Объявляет — int32 DependencyIndex = INDEX_NONE;
3835       Цикл — for (int32 Index = 0; Index < ParentVariant->GetNumDependencies(); ++Index)
3837         Если (&ParentVariant->GetDependency(Index) == Item->Dependency)
3839           Записывает в DependencyIndex значение Index
3840           Выходит из ближайшего цикла или switch — break;
3844       Если (DependencyIndex != INDEX_NONE)
3848         Вызывает ParentVariant->DeleteDependency(DependencyIndex)
3854 Возвращает FReply::Handled()
```

<a id="sym-202157"></a>

## SVariantManager::GenerateRightTreePropertiesRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3857 · function

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreePropertiesRowContent()
```

AST · строки 3857–4067

```
3859 Объявляет — float BorderThickness = FVariantManagerStyle::Get().GetFloat("VariantManager.Spacings.BorderThickness");
3861 Объявляет — const bool bShowColumns = UE::VariantManager::Get_CVar_VariantManager_AssetPicker().GetValueOnAnyThread();
3863 Объявляет — TSharedPtr<SWidget> PropertyListWidget;
3865 Объявляет — float ActorsSplitterPrecent = 0.5f;
3866 Объявляет — float PropertiesSplitterPercent = 0.5f;
3868 Если (bShowColumns)
3870   Записывает в ActorsSplitterPrecent значение 0.2f
3871   Записывает в PropertiesSplitterPercent значение 0.8f
3873   Записывает в PropertyListWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(CapturedPropertyListView, SListView<TSharedPtr<FVariantManagerPropertyNode>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&DisplayedPropertyNodes) .OnContextMenuOpening(this, &SVariantManager::OnPropertyListContextMenuOpening) .OnGenerateRow_Static(&SVariantManager::MakeCapturedPropertyRowWithColumns) .Visibility(EVisibility::Visible) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(SVariantManagerMultiColumnPropertyTableRow::ColumnPath) .DefaultLabel(LOCTEXT("PathColumnHeader", "Path")) .SortMode(this, &SVariantManager::GetSortMode, SVariantManagerMultiColumnPropertyTableRow::ColumnPath) .SortPriority(this, &SVariantManager::GetSortPriority, SVariantManagerMultiColumnPropertyTableRow::ColumnPath) .OnSort(this, &SVariantManager::HandleSort) .FillWidth(0.2f) + SHeaderRow::Column(SVariantManagerMultiColumnPropertyTableRow::ColumnProperty) .DefaultLabel(LOCTEXT("PropertyColumnHeader", "Property")) .SortMode(this, &SVariantManager::GetSortMode, SVariantManagerMultiColumnPropertyTableRow::ColumnProperty) .SortPriority(this, &SVariantManager::GetSortPriority, SVariantManagerMultiColumnPropertyTableRow::ColumnProperty) .OnSort(this, &SVariantManager::HandleSort) .FillWidth(0.3f) + SHeaderRow::Column(SVariantManagerMultiColumnPropertyTableRow::ColumnValue) .DefaultLabel(LOCTEXT("ValueColumnHeader", "Value")) .FillWidth(0.5f) ) ]
3912 Иначе
3914   Записывает в PropertyListWidget значение SAssignNew(CapturedPropertyListView, SListView<TSharedPtr<FVariantManagerPropertyNode>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&DisplayedPropertyNodes) .OnContextMenuOpening(this, &SVariantManager::OnPropertyListContextMenuOpening) .OnGenerateRow_Static(&SVariantManager::MakeCapturedPropertyRow) .Visibility(EVisibility::Visible)
3923 Возвращает SNew( SBox ) [ // Actor column SAssignNew( PropertiesSplitter, SSplitter ) .Orientation( Orient_Horizontal ) .PhysicalSplitterHandleSize( BorderThickness ) .HitDetectionSplitterHandleSize( BorderThickness ) + SSplitter::Slot() .Value(ActorsSplitterPrecent) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(&HeaderStyle->NormalBrush) .Padding(FMargin(10, 7, 8, 8)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ActorsText", "Actors")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SVariantManager::OnSummonAddActorMenu) .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddActorPlusTooltip", "Add a new actor binding to selected variants")) .IsEnabled_Lambda([&VariantManagerPtr = VariantManagerPtr]() -> bool { if (TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin()) { TArray<UVariant*> Variants; TArray<UVariantSet*> VariantSets; VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Variants, VariantSets); if (Variants.Num() > 0) { return true; } for (const UVariantSet* Set : VariantSets) { if (Set && Set->GetNumVariants() > 0) { return true; } } } return false; }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ SNew(SBox) [ ActorListView.ToSharedRef() ] ] ] // Properties column + SSplitter::Slot() .Value(PropertiesSplitterPercent) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(&HeaderStyle->NormalBrush) .Padding(FMargin(10, 7, 8, 8)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("PropertiesText", "Properties")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("CapturePropertiesPlusTooltip", "Capture properties from the selected actor bindings")) .OnClicked_Lambda([this] { CaptureNewPropertiesFromSelectedActors(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .IsEnabled_Lambda([&VariantManagerPtr = VariantManagerPtr]() -> bool { if (TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin()) { return VariantManager->GetSelection().GetSelectedActorNodes().Num() > 0; } return false; }) ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) .FillHeight(1.0f) [ PropertyListWidget.ToSharedRef() ] ] ]
```

<a id="sym-202158"></a>

## SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 3963 · function

```
bool SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021402()
```

Лямбда AST · строки 3963–3984

```
3962 Захват лямбды — [&VariantManagerPtr = VariantManagerPtr]
3964 Если (TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin())
3966   Объявляет — TArray<UVariant*> Variants;
3967   Объявляет — TArray<UVariantSet*> VariantSets;
3968   Вызывает VariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Variants, VariantSets)
3970   Если (Variants.Num() > 0)
3972     Возвращает true
3975   Перебор — for (const UVariantSet* Set : VariantSets)
3977     Если (Set && Set->GetNumVariants() > 0)
3979       Возвращает true
3983 Возвращает false
```

<a id="sym-202159"></a>

## SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021502

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4038 · function

```
SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021502
```

Лямбда AST · строки 4038–4041

```
4037 Захват лямбды — [this]
4039 Вызывает CaptureNewPropertiesFromSelectedActors()
4040 Возвращает FReply::Handled()
```

<a id="sym-202160"></a>

## SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021602

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4048 · function

```
bool SVariantManager::GenerateRightTreePropertiesRowContent::__anon731270021602()
```

Лямбда AST · строки 4048–4054

```
4047 Захват лямбды — [&VariantManagerPtr = VariantManagerPtr]
4049 Если (TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin())
4051   Возвращает VariantManager->GetSelection().GetSelectedActorNodes().Num() > 0
4053 Возвращает false
```

<a id="sym-202161"></a>

## SVariantManager::GenerateRightTreeDependenciesRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4069 · function

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreeDependenciesRowContent()
```

AST · строки 4069–4122

```
4071 Возвращает SNew( SBox ) [ SNew(SVerticalBox) .IsEnabled_Lambda([this]() { TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin(); if (PinnedVariantManager.IsValid()) { TArray<UVariant*> SelectedVariants; TArray<UVariantSet*> SelectedVariantSets; PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets); return SelectedVariants.Num() == 1; } return false; }) + SVerticalBox::Slot() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(3) .SeparatorImage(&SplitterStyle->HandleNormalBrush) ] // Dependencies + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SBox) // Very important to prevent the tree from expanding freely [ SAssignNew(DependenciesList, SListView<FVariantDependencyModelPtr>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&DisplayedDependencies) .OnGenerateRow(this, &SVariantManager::GenerateDependencyRow, true) .HeaderRow(SNew(SHeaderRow) + SHeaderRow::Column(SDependencyRow::VisibilityColumn) .DefaultLabel(FText()) .FixedWidth(30) + SHeaderRow::Column(SDependencyRow::VariantSetColumn) .DefaultLabel(LOCTEXT("DependenciesVariantSetText", "Variant Set")) .FillWidth(0.5f) + SHeaderRow::Column(SDependencyRow::VariantColumn) .DefaultLabel(LOCTEXT("DependenciesVariantText", "Variant")) .FillWidth(0.5f)) .Visibility(EVisibility::Visible) ] ] ]
```

<a id="sym-202162"></a>

## SVariantManager::GenerateRightTreeDependenciesRowContent::__anon731270021702

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4076 · function

```
SVariantManager::GenerateRightTreeDependenciesRowContent::__anon731270021702()
```

Лямбда AST · строки 4076–4087

```
4075 Захват лямбды — [this]
4077 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
4078 Если (PinnedVariantManager.IsValid())
4080   Объявляет — TArray<UVariant*> SelectedVariants;
4081   Объявляет — TArray<UVariantSet*> SelectedVariantSets;
4082   Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
4084   Возвращает SelectedVariants.Num() == 1
4086 Возвращает false
```

<a id="sym-202163"></a>

## SVariantManager::GenerateDependencyRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4124 · function

```
TSharedRef<ITableRow> SVariantManager::GenerateDependencyRow(FVariantDependencyModelPtr Dependency,const TSharedRef<STableViewBase> & OwnerTable,bool bInteractionEnabled)
```

AST · строки 4124–4142

```
4126 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
4127 Если (!PinnedVariantManager.IsValid())
4129   Возвращает SNew(STableRow<FVariantDependencyModelPtr>, OwnerTable)
4132 Объявляет — TArray<UVariant*> Variants;
4133 Объявляет — TArray<UVariantSet*> VariantSets;
4134 Вызывает PinnedVariantManager->GetSelection().GetSelectedVariantsAndVariantSets(Variants, VariantSets)
4135 Если (Variants.Num() != 1 || Variants[0] == nullptr )
4137   Возвращает SNew(STableRow<FVariantDependencyModelPtr>, OwnerTable)
4140 Возвращает SNew(SDependencyRow, OwnerTable, Dependency, bInteractionEnabled) .IsEnabled(!Dependency->bIsDependent && !Dependency->bIsDivider)
```

<a id="sym-202164"></a>

## SVariantManager::OnEditorSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4144 · function

```
void SVariantManager::OnEditorSelectionChanged(UObject * NewSelection)
```

AST · строки 4144–4214

```
4146 Если (!bRespondToEditorSelectionEvents)
4148   Завершает вызов без значения
4151 Объявляет — USelection* Selection = Cast<USelection>(NewSelection);
4152 Если (!Selection)
4154   Завершает вызов без значения
4157 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
4158 Если (!PinnedVariantManager.IsValid())
4160   Завершает вызов без значения
4163 Объявляет — FVariantManagerSelection& VariantSelection = PinnedVariantManager->GetSelection();
4165 Объявляет — TArray<UObject*> SelectedActors;
4166 Вызывает Selection->GetSelectedObjects(AActor::StaticClass(), SelectedActors)
4167 Объявляет — TSet<UObject*> SelectedActorsSet{SelectedActors};
4169 Объявляет — TArray<UActorComponent*> SelectedComponents;
4170 Вызывает Selection->GetSelectedObjects<UActorComponent>(SelectedComponents)
4171 Перебор — for (UActorComponent* Component : SelectedComponents)
4173   Вызывает SelectedActorsSet.Add(Component->GetOwner())
4176 Вызывает SelectedActorsSet.Remove(nullptr)
4181 Если (SelectedActorsSet.Num() == 0)
4183   Завершает вызов без значения
4186 Вызывает VariantSelection.SuspendBroadcast()
4187 Перебор — for (TSharedRef<FVariantManagerDisplayNode>& DisplayedActor : DisplayedActors)
4189   Если (DisplayedActor->GetType() != EVariantManagerNodeType::Actor)
4191     Переходит к следующей итерации — continue;
4194   Объявляет — TSharedRef<FVariantManagerActorNode> ActorNode = StaticCastSharedRef<FVariantManagerActorNode>(DisplayedActor);
4195   Объявляет — TWeakObjectPtr<UVariantObjectBinding> ObjectBinding = ActorNode->GetObjectBinding();
4196   Если (!ObjectBinding.IsValid())
4198     Переходит к следующей итерации — continue;
4201   Объявляет — UObject* BindingObject = ObjectBinding->GetObject();
4202   Если (BindingObject && SelectedActorsSet.Contains(BindingObject))
4204     Вызывает VariantSelection.AddActorNodeToSelection(ActorNode)
4206   Иначе
4208     Вызывает VariantSelection.RemoveActorNodeFromSelection(ActorNode)
4211 Вызывает VariantSelection.ResumeBroadcast()
4213 Вызывает RefreshActorList()
```

<a id="sym-202165"></a>

## SVariantManager::OnThumbnailChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4216 · function

```
void SVariantManager::OnThumbnailChanged(UObject * VariantOrVariantSet)
```

AST · строки 4216–4228

```
4218 Объявляет — TSharedPtr<FVariantManager> PinnedVariantManager = VariantManagerPtr.Pin();
4219 Если (!PinnedVariantManager.IsValid() || !VariantOrVariantSet)
4221   Завершает вызов без значения
4224 Если (VariantOrVariantSet->GetOutermost() == PinnedVariantManager->GetCurrentLevelVariantSets()->GetOutermost())
4226   Вызывает RefreshVariantTree()
```

<a id="sym-202166"></a>

## SVariantManager::GetSortMode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4230 · function

```
EColumnSortMode::Type SVariantManager::GetSortMode(const FName ColumnName) const
```

AST · строки 4230–4233

```
4232 Возвращает ColumnName == SortColumn ? SortMode : EColumnSortMode::None
```

<a id="sym-202167"></a>

## SVariantManager::GetSortPriority

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4235 · function

```
EColumnSortPriority::Type SVariantManager::GetSortPriority(const FName ColumnName) const
```

AST · строки 4235–4238

```
4237 Возвращает ColumnName == SortColumn ? SortPriority : EColumnSortPriority::None
```

<a id="sym-202168"></a>

## SVariantManager::HandleSort

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4240 · function

```
void SVariantManager::HandleSort(const EColumnSortPriority::Type NewSortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 4240–4258

```
4245 Если (NewSortPriority == EColumnSortPriority::Primary)
4247   Записывает в SortColumn значение ColumnId
4248   Записывает в SortMode значение NewSortMode
4249   Записывает в SortPriority значение NewSortPriority
4252 Вызывает SortItems()
4254 Если (CapturedPropertyListView)
4256   Вызывает CapturedPropertyListView->RequestListRefresh()
```

<a id="sym-202169"></a>

## SVariantManager::SortItems

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4260 · function

```
void SVariantManager::SortItems()
```

AST · строки 4260–4286

```
4262 Объявляет — auto SortFn = [this](const TSharedPtr<FVariantManagerPropertyNode>& A, const TSharedPtr<FVariantManagerPropertyNode>& B) { if (SortColumn == SVariantManagerMultiColumnPropertyTableRow::ColumnPath) { if (A->GetSubPath() != B->GetSubPath()) { const bool bRet = A->GetSubPath() < B->GetSubPath(); return SortMode == EColumnSortMode::Ascending ? bRet : !bRet; } } else if (SortColumn == SVariantManagerMultiColumnPropertyTableRow::ColumnProperty) { if (A->GetPropertyName() != B->GetPropertyName()) { const bool bRet = A->GetPropertyName() < B->GetPropertyName(); return SortMode == EColumnSortMode::Ascending ? bRet : !bRet; } } return false; };
4285 Вызывает DisplayedPropertyNodes.Sort(SortFn)
```

<a id="sym-202170"></a>

## SVariantManager::SortItems::__anon731270021802

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp, строка 4263 · function

```
SVariantManager::SortItems::__anon731270021802(const TSharedPtr<FVariantManagerPropertyNode>& A, const TSharedPtr<FVariantManagerPropertyNode>& B)
```

Лямбда AST · строки 4263–4284

```
4262 Захват лямбды — [this]
4264 Если (SortColumn == SVariantManagerMultiColumnPropertyTableRow::ColumnPath)
4266   Если (A->GetSubPath() != B->GetSubPath())
4268     Объявляет — const bool bRet = A->GetSubPath() < B->GetSubPath();
4270     Возвращает SortMode == EColumnSortMode::Ascending ? bRet : !bRet
4273 Иначе
4273   Если (SortColumn == SVariantManagerMultiColumnPropertyTableRow::ColumnProperty)
4275     Если (A->GetPropertyName() != B->GetPropertyName())
4277       Объявляет — const bool bRet = A->GetPropertyName() < B->GetPropertyName();
4279       Возвращает SortMode == EColumnSortMode::Ascending ? bRet : !bRet
4283 Возвращает false
```

<a id="sym-202171"></a>

## FSplitterValues::FSplitterValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 46 · function

```
FSplitterValues::FSplitterValues()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-202172"></a>

## FSplitterValues::FSplitterValues

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 47 · prototype

```
FSplitterValues::FSplitterValues(FString & InSerialized)
```

[Разбор связанной реализации](symbols-0203.md#sym-202025)

<a id="sym-202173"></a>

## FSplitterValues::ToString

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 48 · prototype

```
FString FSplitterValues::ToString()
```

[Разбор связанной реализации](symbols-0203.md#sym-202026)

<a id="sym-202174"></a>

## SVariantManager::DECLARE_DELEGATE_OneParam

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 65 · function

```
SVariantManager::DECLARE_DELEGATE_OneParam(FOnToggleBoolOption,bool)
```

Границы Ctags · строки 65–67

```
67 Пустое тело функции.
```

<a id="sym-202175"></a>

## SVariantManager::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 69 · prototype

```
SVariantManager::SLATE_ARGUMENT(TSharedPtr<FExtender>,AddMenuExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Extender to use for the add menu.
```

<a id="sym-202176"></a>

## SVariantManager::~SVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 76 · prototype

```
SVariantManager::~SVariantManager()
```

[Разбор связанной реализации](symbols-0203.md#sym-202045)

<a id="sym-202177"></a>

## SVariantManager::CreateCommandBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 78 · prototype

```
void SVariantManager::CreateCommandBindings()
```

[Разбор связанной реализации](symbols-0203.md#sym-202046)

<a id="sym-202178"></a>

## SVariantManager::GetVariantTreeCommandBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 80 · function

```
TSharedPtr<FUICommandList> SVariantManager::GetVariantTreeCommandBindings() const
```

AST · строки 80–83

```
82 Возвращает VariantTreeCommandBindings
```

<a id="sym-202179"></a>

## SVariantManager::GetActorListCommandBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 85 · function

```
TSharedPtr<FUICommandList> SVariantManager::GetActorListCommandBindings() const
```

AST · строки 85–88

```
87 Возвращает ActorListCommandBindings
```

<a id="sym-202180"></a>

## SVariantManager::GetPropertyListCommandBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 90 · function

```
TSharedPtr<FUICommandList> SVariantManager::GetPropertyListCommandBindings() const
```

AST · строки 90–93

```
92 Возвращает PropertyListCommandBindings
```

<a id="sym-202181"></a>

## SVariantManager::AddEditorSelectedActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 96 · prototype

```
void SVariantManager::AddEditorSelectedActorsToVariant()
```

[Разбор связанной реализации](symbols-0203.md#sym-202049)

Комментарий исходника

```
Commands
```

<a id="sym-202182"></a>

## SVariantManager::CanAddEditorSelectedActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 97 · prototype

```
bool SVariantManager::CanAddEditorSelectedActorsToVariant()
```

[Разбор связанной реализации](symbols-0203.md#sym-202050)

<a id="sym-202183"></a>

## SVariantManager::CreateNewVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 99 · prototype

```
void SVariantManager::CreateNewVariantSet()
```

[Разбор связанной реализации](symbols-0203.md#sym-202051)

<a id="sym-202184"></a>

## SVariantManager::CanCreateNewVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 100 · prototype

```
bool SVariantManager::CanCreateNewVariantSet()
```

[Разбор связанной реализации](symbols-0203.md#sym-202052)

<a id="sym-202185"></a>

## SVariantManager::CutSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 102 · prototype

```
void SVariantManager::CutSelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202054)

<a id="sym-202186"></a>

## SVariantManager::CopySelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 103 · prototype

```
void SVariantManager::CopySelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202055)

<a id="sym-202187"></a>

## SVariantManager::PasteSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 104 · prototype

```
void SVariantManager::PasteSelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202056)

<a id="sym-202188"></a>

## SVariantManager::DeleteSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 105 · prototype

```
void SVariantManager::DeleteSelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202058)

<a id="sym-202189"></a>

## SVariantManager::DuplicateSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 106 · prototype

```
void SVariantManager::DuplicateSelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202059)

<a id="sym-202190"></a>

## SVariantManager::RenameSelectionVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 107 · prototype

```
void SVariantManager::RenameSelectionVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202060)

<a id="sym-202191"></a>

## SVariantManager::CanCutVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 109 · prototype

```
bool SVariantManager::CanCutVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202061)

<a id="sym-202192"></a>

## SVariantManager::CanCopyVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 110 · prototype

```
bool SVariantManager::CanCopyVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202062)

<a id="sym-202193"></a>

## SVariantManager::CanPasteVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 111 · prototype

```
bool SVariantManager::CanPasteVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202063)

<a id="sym-202194"></a>

## SVariantManager::CanDeleteVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 112 · prototype

```
bool SVariantManager::CanDeleteVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202064)

<a id="sym-202195"></a>

## SVariantManager::CanDuplicateVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 113 · prototype

```
bool SVariantManager::CanDuplicateVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202065)

<a id="sym-202196"></a>

## SVariantManager::CanRenameVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 114 · prototype

```
bool SVariantManager::CanRenameVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202066)

<a id="sym-202197"></a>

## SVariantManager::CutSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 116 · prototype

```
void SVariantManager::CutSelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202067)

<a id="sym-202198"></a>

## SVariantManager::CopySelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 117 · prototype

```
void SVariantManager::CopySelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202068)

<a id="sym-202199"></a>

## SVariantManager::PasteSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 118 · prototype

```
void SVariantManager::PasteSelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202069)

<a id="sym-202200"></a>

## SVariantManager::DeleteSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 119 · prototype

```
void SVariantManager::DeleteSelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202070)

<a id="sym-202201"></a>

## SVariantManager::DuplicateSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 120 · prototype

```
void SVariantManager::DuplicateSelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202071)

<a id="sym-202202"></a>

## SVariantManager::RenameSelectionActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 121 · prototype

```
void SVariantManager::RenameSelectionActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202072)

<a id="sym-202203"></a>

## SVariantManager::CanCutActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 123 · prototype

```
bool SVariantManager::CanCutActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202073)

<a id="sym-202204"></a>

## SVariantManager::CanCopyActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 124 · prototype

```
bool SVariantManager::CanCopyActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202074)

<a id="sym-202205"></a>

## SVariantManager::CanPasteActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 125 · prototype

```
bool SVariantManager::CanPasteActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202075)

<a id="sym-202206"></a>

## SVariantManager::CanDeleteActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 126 · prototype

```
bool SVariantManager::CanDeleteActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202076)

<a id="sym-202207"></a>

## SVariantManager::CanDuplicateActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 127 · prototype

```
bool SVariantManager::CanDuplicateActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202077)

<a id="sym-202208"></a>

## SVariantManager::CanRenameActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 128 · prototype

```
bool SVariantManager::CanRenameActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202078)

<a id="sym-202209"></a>

## SVariantManager::SwitchOnSelectedVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 130 · prototype

```
void SVariantManager::SwitchOnSelectedVariant()
```

[Разбор связанной реализации](symbols-0203.md#sym-202079)

<a id="sym-202210"></a>

## SVariantManager::CreateThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 131 · prototype

```
void SVariantManager::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202080)

<a id="sym-202211"></a>

## SVariantManager::SelectThumbnailAsset

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 132 · prototype

```
void SVariantManager::SelectThumbnailAsset()
```

[Разбор связанной реализации](symbols-0203.md#sym-202081)

<a id="sym-202212"></a>

## SVariantManager::LoadThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 133 · prototype

```
void SVariantManager::LoadThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202082)

<a id="sym-202213"></a>

## SVariantManager::ClearThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 134 · prototype

```
void SVariantManager::ClearThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202083)

<a id="sym-202214"></a>

## SVariantManager::CanSwitchOnVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 136 · prototype

```
bool SVariantManager::CanSwitchOnVariant()
```

[Разбор связанной реализации](symbols-0203.md#sym-202089)

<a id="sym-202215"></a>

## SVariantManager::CanCreateThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 137 · prototype

```
bool SVariantManager::CanCreateThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202090)

<a id="sym-202216"></a>

## SVariantManager::CanLoadThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 138 · prototype

```
bool SVariantManager::CanLoadThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202091)

<a id="sym-202217"></a>

## SVariantManager::CanClearThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 139 · prototype

```
bool SVariantManager::CanClearThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202092)

<a id="sym-202218"></a>

## SVariantManager::CaptureNewPropertiesFromSelectedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 141 · prototype

```
void SVariantManager::CaptureNewPropertiesFromSelectedActors()
```

[Разбор связанной реализации](symbols-0203.md#sym-202093)

<a id="sym-202219"></a>

## SVariantManager::CanCaptureNewPropertiesFromSelectedActors

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 142 · prototype

```
bool SVariantManager::CanCaptureNewPropertiesFromSelectedActors()
```

[Разбор связанной реализации](symbols-0203.md#sym-202094)

<a id="sym-202220"></a>

## SVariantManager::AddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 144 · prototype

```
void SVariantManager::AddFunctionCaller()
```

[Разбор связанной реализации](symbols-0203.md#sym-202095)

<a id="sym-202221"></a>

## SVariantManager::CanAddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 145 · prototype

```
bool SVariantManager::CanAddFunctionCaller()
```

[Разбор связанной реализации](symbols-0203.md#sym-202096)

<a id="sym-202222"></a>

## SVariantManager::RebindToSelectedActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 147 · prototype

```
void SVariantManager::RebindToSelectedActor()
```

[Разбор связанной реализации](symbols-0203.md#sym-202098)

<a id="sym-202223"></a>

## SVariantManager::CanRebindToSelectedActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 148 · prototype

```
bool SVariantManager::CanRebindToSelectedActor()
```

[Разбор связанной реализации](symbols-0203.md#sym-202099)

<a id="sym-202224"></a>

## SVariantManager::RemoveActorBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 150 · prototype

```
void SVariantManager::RemoveActorBindings()
```

[Разбор связанной реализации](symbols-0203.md#sym-202100)

<a id="sym-202225"></a>

## SVariantManager::CanRemoveActorBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 151 · prototype

```
bool SVariantManager::CanRemoveActorBindings()
```

[Разбор связанной реализации](symbols-0203.md#sym-202101)

<a id="sym-202226"></a>

## SVariantManager::ApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 153 · prototype

```
void SVariantManager::ApplyProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202102)

<a id="sym-202227"></a>

## SVariantManager::RecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 154 · prototype

```
void SVariantManager::RecordProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202103)

<a id="sym-202228"></a>

## SVariantManager::RemoveCapture

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 155 · prototype

```
void SVariantManager::RemoveCapture()
```

[Разбор связанной реализации](symbols-0203.md#sym-202104)

<a id="sym-202229"></a>

## SVariantManager::CallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 156 · prototype

```
void SVariantManager::CallDirectorFunction()
```

[Разбор связанной реализации](symbols-0203.md#sym-202105)

<a id="sym-202230"></a>

## SVariantManager::RemoveDirectorFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 157 · prototype

```
void SVariantManager::RemoveDirectorFunctionCaller()
```

[Разбор связанной реализации](symbols-0203.md#sym-202106)

<a id="sym-202231"></a>

## SVariantManager::CanApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 159 · prototype

```
bool SVariantManager::CanApplyProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202107)

<a id="sym-202232"></a>

## SVariantManager::CanRecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 160 · prototype

```
bool SVariantManager::CanRecordProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202108)

<a id="sym-202233"></a>

## SVariantManager::CanRemoveCapture

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 161 · prototype

```
bool SVariantManager::CanRemoveCapture()
```

[Разбор связанной реализации](symbols-0203.md#sym-202109)

<a id="sym-202234"></a>

## SVariantManager::CanCallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 162 · prototype

```
bool SVariantManager::CanCallDirectorFunction()
```

[Разбор связанной реализации](symbols-0203.md#sym-202110)

<a id="sym-202235"></a>

## SVariantManager::CanRemoveDirectorFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 163 · prototype

```
bool SVariantManager::CanRemoveDirectorFunctionCaller()
```

[Разбор связанной реализации](symbols-0203.md#sym-202111)

<a id="sym-202236"></a>

## SVariantManager::SwitchOnVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 165 · prototype

```
void SVariantManager::SwitchOnVariant(UVariant * Variant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202112)

<a id="sym-202237"></a>

## SVariantManager::GetSelectedBindingAndEditorActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 167 · prototype

```
void SVariantManager::GetSelectedBindingAndEditorActor(UVariantObjectBinding * & OutSelectedBinding,UObject * & OutSelectedObject)
```

[Разбор связанной реализации](symbols-0203.md#sym-202097)

<a id="sym-202238"></a>

## SVariantManager::SortDisplayNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 171 · prototype

```
void SVariantManager::SortDisplayNodes(TArray<TSharedRef<FVariantManagerDisplayNode>> & DisplayNodes)
```

[Разбор связанной реализации](symbols-0203.md#sym-202114)

Комментарий исходника

```
Sorts display nodes based on their order on the screen
Can be used to sort selected nodes
```

<a id="sym-202239"></a>

## SVariantManager::MakeAddButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 173 · prototype

```
TSharedRef<SWidget> SVariantManager::MakeAddButton()
```

[Разбор связанной реализации](symbols-0203.md#sym-202027)

<a id="sym-202240"></a>

## SVariantManager::GetMenuContextForLevelVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 174 · prototype

```
TSharedRef<SWidget> SVariantManager::GetMenuContextForLevelVariantSets()
```

[Разбор связанной реализации](symbols-0203.md#sym-202028)

<a id="sym-202241"></a>

## SVariantManager::MakeLevelVariantSetsComboButton

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 175 · prototype

```
TSharedRef<SWidget> SVariantManager::MakeLevelVariantSetsComboButton()
```

[Разбор связанной реализации](symbols-0203.md#sym-202030)

<a id="sym-202242"></a>

## SVariantManager::GetPropertiesColumnSizeData

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 177 · function

```
FVariantManagerPropertiesColumnSizeData & SVariantManager::GetPropertiesColumnSizeData()
```

Границы Ctags · строки 177–180

```
179 Возвращает PropertiesColumnSizeData
```

<a id="sym-202243"></a>

## SVariantManager::MakeCapturedPropertyRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 182 · prototype

```
TSharedRef<ITableRow> SVariantManager::MakeCapturedPropertyRow(TSharedPtr<FVariantManagerPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0203.md#sym-202032)

<a id="sym-202244"></a>

## SVariantManager::MakeCapturedPropertyRowWithColumns

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 183 · prototype

```
TSharedRef<ITableRow> SVariantManager::MakeCapturedPropertyRowWithColumns(TSharedPtr<FVariantManagerPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0203.md#sym-202033)

<a id="sym-202245"></a>

## SVariantManager::OnPropertyListContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 184 · prototype

```
TSharedPtr<SWidget> SVariantManager::OnPropertyListContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202034)

<a id="sym-202246"></a>

## SVariantManager::OnOutlinerNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 186 · prototype

```
void SVariantManager::OnOutlinerNodeSelectionChanged()
```

[Разбор связанной реализации](symbols-0203.md#sym-202035)

<a id="sym-202247"></a>

## SVariantManager::OnActorNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 187 · prototype

```
void SVariantManager::OnActorNodeSelectionChanged()
```

[Разбор связанной реализации](symbols-0203.md#sym-202117)

<a id="sym-202248"></a>

## SVariantManager::OnVariantDependenciesUpdated

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 188 · prototype

```
void SVariantManager::OnVariantDependenciesUpdated(UVariant * ParentVariant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202118)

<a id="sym-202249"></a>

## SVariantManager::RefreshVariantTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 191 · prototype

```
void SVariantManager::RefreshVariantTree()
```

[Разбор связанной реализации](symbols-0203.md#sym-202119)

Комментарий исходника

```
These completely refresh the data and the view for each display
```

<a id="sym-202250"></a>

## SVariantManager::RefreshActorList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 192 · prototype

```
void SVariantManager::RefreshActorList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202120)

<a id="sym-202251"></a>

## SVariantManager::RefreshPropertyList

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 193 · prototype

```
void SVariantManager::RefreshPropertyList()
```

[Разбор связанной реализации](symbols-0203.md#sym-202124)

<a id="sym-202252"></a>

## SVariantManager::RefreshDependencyLists

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 194 · prototype

```
void SVariantManager::RefreshDependencyLists()
```

[Разбор связанной реализации](symbols-0203.md#sym-202126)

<a id="sym-202253"></a>

## SVariantManager::UpdatePropertyDefaults

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 195 · prototype

```
void SVariantManager::UpdatePropertyDefaults()
```

[Разбор связанной реализации](symbols-0203.md#sym-202127)

<a id="sym-202254"></a>

## SVariantManager::OnBlueprintCompiled

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 197 · prototype

```
void SVariantManager::OnBlueprintCompiled()
```

[Разбор связанной реализации](symbols-0203.md#sym-202128)

<a id="sym-202255"></a>

## SVariantManager::OnMapChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 198 · prototype

```
void SVariantManager::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0203.md#sym-202129)

<a id="sym-202256"></a>

## SVariantManager::SupportsKeyboardFocus

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 200 · function

```
bool SVariantManager::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-202257"></a>

## SVariantManager::OnOutlinerSearchChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 205 · prototype

```
void SVariantManager::OnOutlinerSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0203.md#sym-202130)

<a id="sym-202258"></a>

## SVariantManager::OnDragEnter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 207 · prototype

```
void SVariantManager::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202131)

<a id="sym-202259"></a>

## SVariantManager::OnDragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 208 · prototype

```
void SVariantManager::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202132)

<a id="sym-202260"></a>

## SVariantManager::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 209 · prototype

```
FReply SVariantManager::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202133)

<a id="sym-202261"></a>

## SVariantManager::OnDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 210 · prototype

```
FReply SVariantManager::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202134)

<a id="sym-202262"></a>

## SVariantManager::OnKeyDown

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 211 · prototype

```
FReply SVariantManager::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202135)

<a id="sym-202263"></a>

## SVariantManager::OnFocusChanging

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 212 · prototype

```
void SVariantManager::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202136)

<a id="sym-202264"></a>

## SVariantManager::OnAddVariantSetClicked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 214 · prototype

```
FReply SVariantManager::OnAddVariantSetClicked()
```

[Разбор связанной реализации](symbols-0203.md#sym-202137)

<a id="sym-202265"></a>

## SVariantManager::OnSummonAddActorMenu

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 215 · prototype

```
FReply SVariantManager::OnSummonAddActorMenu()
```

[Разбор связанной реализации](symbols-0203.md#sym-202138)

<a id="sym-202266"></a>

## SVariantManager::OnAddDependencyClicked

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 216 · prototype

```
FReply SVariantManager::OnAddDependencyClicked()
```

[Разбор связанной реализации](symbols-0203.md#sym-202141)

<a id="sym-202267"></a>

## SVariantManager::OnDeleteSelectedDependencies

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 218 · prototype

```
FReply SVariantManager::OnDeleteSelectedDependencies()
```

[Разбор связанной реализации](symbols-0203.md#sym-202156)

<a id="sym-202268"></a>

## SVariantManager::OnGetPropertiesNameColumnWidth

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 221 · function

```
float SVariantManager::OnGetPropertiesNameColumnWidth() const
```

AST · строки 221–221

```
221 Возвращает PropertiesNameColumnWidth
```

<a id="sym-202269"></a>

## SVariantManager::OnGetPropertiesValueColumnWidth

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 222 · function

```
float SVariantManager::OnGetPropertiesValueColumnWidth() const
```

AST · строки 222–222

```
222 Возвращает PropertiesValueColumnWidth
```

<a id="sym-202270"></a>

## SVariantManager::OnObjectTransacted

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 224 · prototype

```
void SVariantManager::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-0203.md#sym-202146)

<a id="sym-202271"></a>

## SVariantManager::OnObjectPropertyChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 225 · prototype

```
void SVariantManager::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0203.md#sym-202148)

<a id="sym-202272"></a>

## SVariantManager::OnPreObjectPropertyChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 226 · prototype

```
void SVariantManager::OnPreObjectPropertyChanged(UObject * Object,const class FEditPropertyChain & PropChain)
```

[Разбор связанной реализации](symbols-0203.md#sym-202150)

<a id="sym-202273"></a>

## SVariantManager::OnPieEvent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 227 · prototype

```
void SVariantManager::OnPieEvent(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0203.md#sym-202151)

<a id="sym-202274"></a>

## SVariantManager::OnEditorSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 228 · prototype

```
void SVariantManager::OnEditorSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0203.md#sym-202164)

<a id="sym-202275"></a>

## SVariantManager::OnThumbnailChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 230 · prototype

```
void SVariantManager::OnThumbnailChanged(UObject * VariantOrVariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202165)

<a id="sym-202276"></a>

## SVariantManager::ReorderPropertyNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 232 · prototype

```
void SVariantManager::ReorderPropertyNodes(const TArray<TSharedPtr<FVariantManagerPropertyNode>> & TheseNodes,TSharedPtr<FVariantManagerPropertyNode> Pivot,EItemDropZone RelativePosition)
```

[Разбор связанной реализации](symbols-0203.md#sym-202152)

<a id="sym-202277"></a>

## SVariantManager::GenerateRightTreeRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 243 · prototype

```
TSharedRef<ITableRow> SVariantManager::GenerateRightTreeRow(TSharedRef<ERightTreeRowType> RowType,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0203.md#sym-202153)

<a id="sym-202278"></a>

## SVariantManager::GenerateRightTreeHeaderRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 244 · prototype

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreeHeaderRowContent(ERightTreeRowType RowType,TSharedRef<STableRow<TSharedRef<ERightTreeRowType>>> InTableRow)
```

[Разбор связанной реализации](symbols-0203.md#sym-202154)

<a id="sym-202279"></a>

## SVariantManager::GenerateRightTreePropertiesRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 245 · prototype

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreePropertiesRowContent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202157)

<a id="sym-202280"></a>

## SVariantManager::GenerateRightTreeDependenciesRowContent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 246 · prototype

```
TSharedRef<SWidget> SVariantManager::GenerateRightTreeDependenciesRowContent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202161)

<a id="sym-202281"></a>

## SVariantManager::GenerateDependencyRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 247 · prototype

```
TSharedRef<ITableRow> SVariantManager::GenerateDependencyRow(FVariantDependencyModelPtr Dependency,const TSharedRef<STableViewBase> & OwnerTable,bool bInteractionEnabled)
```

[Разбор связанной реализации](symbols-0203.md#sym-202163)

<a id="sym-202282"></a>

## SVariantManager::UpdateVariantSetThumbnail

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 251 · prototype

```
void SVariantManager::UpdateVariantSetThumbnail(UVariantSet * InVariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202084)

Комментарий исходника

```
Set thumbnail of variant set, if it does not have one, to be the same as first found
variant thumbnail
```

<a id="sym-202283"></a>

## SVariantManager::OnAssetDroppedForVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 253 · prototype

```
void SVariantManager::OnAssetDroppedForVariantManager(const FDragDropEvent & DragDropEvent,TArrayView<FAssetData> AssetDatas)
```

[Разбор связанной реализации](symbols-0203.md#sym-202085)

<a id="sym-202284"></a>

## SVariantManager::OnAreAssetsAcceptableForVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 254 · prototype

```
bool SVariantManager::OnAreAssetsAcceptableForVariantManager(TArrayView<FAssetData> Assets,FText & OutReason)
```

[Разбор связанной реализации](symbols-0203.md#sym-202086)

<a id="sym-202285"></a>

## SVariantManager::OnUseSelectedAssetFromContentBrowserForCurrentLevelVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 256 · prototype

```
FReply SVariantManager::OnUseSelectedAssetFromContentBrowserForCurrentLevelVariantSet()
```

[Разбор связанной реализации](symbols-0203.md#sym-202087)

<a id="sym-202286"></a>

## SVariantManager::OnBrowseToCurrentLevelVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 257 · prototype

```
FReply SVariantManager::OnBrowseToCurrentLevelVariantSet() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202088)

<a id="sym-202287"></a>

## SVariantManager::GetSortMode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 259 · prototype

```
EColumnSortMode::Type SVariantManager::GetSortMode(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202166)

<a id="sym-202288"></a>

## SVariantManager::GetSortPriority

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 260 · prototype

```
EColumnSortPriority::Type SVariantManager::GetSortPriority(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202167)

<a id="sym-202289"></a>

## SVariantManager::HandleSort

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 261 · prototype

```
void SVariantManager::HandleSort(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202168)

<a id="sym-202290"></a>

## SVariantManager::SortItems

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.h, строка 262 · prototype

```
void SVariantManager::SortItems()
```

[Разбор связанной реализации](symbols-0203.md#sym-202169)

<a id="sym-202291"></a>

## SVariantManagerActorListView::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 20 · function

```
void SVariantManagerActorListView::Construct(const FArguments & InArgs,TWeakPtr<FVariantManager> InVariantManagerPtr)
```

AST · строки 20–34

```
22 Записывает в VariantManagerPtr значение InVariantManagerPtr
23 Записывает в bCanDrop значение false
25 Вызывает SListView::Construct ( SListView::FArguments() .SelectionMode(ESelectionMode::Multi) .ListItemsSource(InArgs._ListItemsSource) .OnContextMenuOpening(this, &SVariantManagerActorListView::OnActorListContextMenuOpening) .OnGenerateRow(this, &SVariantManagerActorListView::OnGenerateActorRow) .Visibility(EVisibility::Visible) )
```

<a id="sym-202292"></a>

## SVariantManagerActorListView::OnDragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 36 · function

```
void SVariantManagerActorListView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 36–45

```
38 Записывает в bCanDrop значение false
40 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
41 Если (DecoratedDragDropOp.IsValid())
43   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
```

<a id="sym-202293"></a>

## SVariantManagerActorListView::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 47 · function

```
FReply SVariantManagerActorListView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 47–122

```
49 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> SceneActorDragDropOp = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
50 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
52 Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
53 Если (!VarMan.IsValid())
55   Возвращает FReply::Unhandled()
58 Если (SceneActorDragDropOp.IsValid())
60   Объявляет — FVariantManagerSelection& Selection = VarMan->GetSelection();
63   Объявляет — TArray<UVariant*> SelectedVariants;
64   Объявляет — TArray<UVariantSet*> SelectedVariantSets;
65   Вызывает Selection.GetSelectedVariantsAndVariantSets(SelectedVariants, SelectedVariantSets)
66   Перебор — for (UVariantSet* VarSet : SelectedVariantSets)
68     Вызывает SelectedVariants.Append(VarSet->GetVariants())
70   Объявляет — TSet<UVariant*> UniqueVariants = TSet<UVariant*>(SelectedVariants);
73   Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = SceneActorDragDropOp->Actors;
74   Объявляет — TSet<TWeakObjectPtr<AActor>> AllActorsWeCanAdd;
76   Объявляет — int32 VariantsThatCanAccept = 0;
77   Перебор — for (UVariant* Var : UniqueVariants)
79     Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWeCanAdd;
80     Вызывает VarMan->CanAddActorsToVariant(DraggedActors, Var, ActorsWeCanAdd)
82     Если (ActorsWeCanAdd.Num() > 0)
84       Обновляет VariantsThatCanAccept операцией += с 1
85       Вызывает AllActorsWeCanAdd.Append(ActorsWeCanAdd)
89   Объявляет — int32 NumActors = AllActorsWeCanAdd.Num();
91   Если (NumActors > 0)
93     Объявляет — FText NewHoverText = FText::Format( LOCTEXT("CanDropActors", "Bind {0} {0}|plural(one=actor,other=actors) to {1} selected {1}|plural(one=variant,other=variants)"), NumActors, VariantsThatCanAccept);
97     Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
99     Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
101     Записывает в bCanDrop значение true
103     Возвращает FReply::Handled()
105   Иначе
105     Если (SelectedVariants.Num() > 0 || SelectedVariantSets.Num() > 0)
107       Объявляет — FText NewHoverText = FText( LOCTEXT("AllActorsAlreadyBound", "Actors already bound to all selected variants"));
109       Объявляет — const FSlateBrush* NewHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
111       Вызывает DecoratedDragDropOp->SetToolTip(NewHoverText, NewHoverIcon)
113     Иначе
115       Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
119 Записывает в bCanDrop значение false
121 Возвращает FReply::Unhandled()
```

<a id="sym-202294"></a>

## SVariantManagerActorListView::OnDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 124 · function

```
FReply SVariantManagerActorListView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 124–174

```
126 Если (!bCanDrop)
128   Возвращает FReply::Unhandled()
131 Объявляет — TSharedPtr<FActorDragDropGraphEdOp> SceneActorDragDropOp = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>();
132 Если (SceneActorDragDropOp.IsValid())
134   Объявляет — TSharedPtr<FVariantManager> VarMan = VariantManagerPtr.Pin();
135   Если (VarMan.IsValid())
137     Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>>& Nodes = VarMan->GetSelection().GetSelectedOutlinerNodes();
140     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = SceneActorDragDropOp->Actors;
141     Объявляет — TArray<AActor*> DraggedRawActors;
142     Перебор — for (TWeakObjectPtr<AActor>& ActorWeakPtr : DraggedActors)
144       Вызывает DraggedRawActors.Add(ActorWeakPtr.Get())
148     Объявляет — TArray<UVariant*> SelectedVariants;
149     Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : Nodes)
151       Если (Node->GetType() == EVariantManagerNodeType::Variant)
153         Объявляет — TSharedPtr<FVariantManagerVariantNode> SomeNodeAsVariant = StaticCastSharedRef<FVariantManagerVariantNode>(Node);
154         Если (SomeNodeAsVariant.IsValid())
156           Вызывает SelectedVariants.Add(&SomeNodeAsVariant->GetVariant())
161     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ActorListViewDropVariants", "Drop {0} scene {0}|plural(one=actor,other=actors) on {1} {1}|plural(one=variant,other=variants)"), DraggedRawActors.Num(), SelectedVariants.Num()));
166     Вызывает VarMan->CreateObjectBindingsAndCaptures(DraggedRawActors, SelectedVariants)
168     Вызывает VarMan->GetVariantManagerWidget()->RefreshActorList()
169     Возвращает FReply::Handled()
173 Возвращает FReply::Unhandled()
```

<a id="sym-202295"></a>

## SVariantManagerActorListView::Private_SetItemSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 176 · function

```
void SVariantManagerActorListView::Private_SetItemSelection(TSharedRef<FVariantManagerDisplayNode> TheItem,bool bShouldBeSelected,bool bWasUserDirected)
```

AST · строки 176–180

```
178 Вызывает SListView::Private_SetItemSelection(TheItem, bShouldBeSelected, bWasUserDirected)
179 Вызывает UpdateSelectionFromListView()
```

<a id="sym-202296"></a>

## SVariantManagerActorListView::Private_ClearSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 182 · function

```
void SVariantManagerActorListView::Private_ClearSelection()
```

AST · строки 182–186

```
184 Вызывает SListView::Private_ClearSelection()
185 Вызывает UpdateSelectionFromListView()
```

<a id="sym-202297"></a>

## SVariantManagerActorListView::Private_SelectRangeFromCurrentTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 188 · function

```
void SVariantManagerActorListView::Private_SelectRangeFromCurrentTo(TSharedRef<FVariantManagerDisplayNode> InRangeSelectionEnd)
```

AST · строки 188–192

```
190 Вызывает SListView::Private_SelectRangeFromCurrentTo(InRangeSelectionEnd)
191 Вызывает UpdateSelectionFromListView()
```

<a id="sym-202298"></a>

## SVariantManagerActorListView::Private_SignalSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 194 · function

```
void SVariantManagerActorListView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 194–200

```
196 Вызывает SListView::Private_SignalSelectionChanged(SelectInfo)
198 Объявляет — FVariantManagerSelection& Selection = VariantManagerPtr.Pin()->GetSelection();
199 Вызывает Selection.RequestActorNodeSelectionChangedBroadcast()
```

<a id="sym-202299"></a>

## SVariantManagerActorListView::UpdateSelectionFromListView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 202 · function

```
void SVariantManagerActorListView::UpdateSelectionFromListView()
```

AST · строки 202–218

```
204 Объявляет — TArray<TSharedRef<FVariantManagerActorNode>> ListViewActorNodes;
206 Объявляет — TArray<TSharedRef<FVariantManagerDisplayNode>> ListViewSelectedNodes = GetSelectedItems();
207 Перебор — for (TSharedRef<FVariantManagerDisplayNode>& SelectedNode : ListViewSelectedNodes)
209   Если (SelectedNode->GetType() == EVariantManagerNodeType::Actor)
211     Объявляет — TSharedRef<FVariantManagerActorNode> SelectedActor = StaticCastSharedRef<FVariantManagerActorNode>(SelectedNode);
212     Вызывает ListViewActorNodes.Add(SelectedActor)
216 Объявляет — FVariantManagerSelection& Selection = VariantManagerPtr.Pin()->GetSelection();
217 Вызывает Selection.SetActorNodeSelectionTo(ListViewActorNodes, false)
```

<a id="sym-202300"></a>

## SVariantManagerActorListView::UpdateListViewFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 220 · function

```
void SVariantManagerActorListView::UpdateListViewFromSelection()
```

AST · строки 220–232

```
222 Объявляет — FVariantManagerSelection& Selection = VariantManagerPtr.Pin()->GetSelection();
223 Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>> SelectedActorNodes = Selection.GetSelectedActorNodes();
225 Объявляет — TSet<TSharedRef<FVariantManagerDisplayNode>> SelectedDisplayNodes;
226 Перебор — for (const TSharedRef<FVariantManagerActorNode>& SelectedActorNode : SelectedActorNodes)
228   Вызывает SelectedDisplayNodes.Add(StaticCastSharedRef<FVariantManagerDisplayNode>(SelectedActorNode))
231 Записывает в SelectedItems значение SelectedDisplayNodes
```

<a id="sym-202301"></a>

## SVariantManagerActorListView::OnGenerateActorRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 234 · function

```
TSharedRef<ITableRow> SVariantManagerActorListView::OnGenerateActorRow(TSharedRef<FVariantManagerDisplayNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SVariantManagerTableRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает SNew(SVariantManagerTableRow, OwnerTable, Item)
```

<a id="sym-202302"></a>

## SVariantManagerActorListView::OnActorListContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.cpp, строка 239 · function

```
TSharedPtr<SWidget> SVariantManagerActorListView::OnActorListContextMenuOpening()
```

AST · строки 239–254

```
241 Объявляет — TSharedPtr<FVariantManager> VariantManager = VariantManagerPtr.Pin();
244 Объявляет — const TSet<TSharedRef<FVariantManagerActorNode>> SelectedNodes = VariantManager->GetSelection().GetSelectedActorNodes();
245 Объявляет — auto SelectedNodesArray = SelectedNodes.Array();
246 Если (SelectedNodes.Num() > 0 && SelectedNodesArray[0]->IsSelectable())
248   Объявляет — FMenuBuilder MenuBuilder(true, VariantManager->GetVariantManagerWidget()->GetActorListCommandBindings());
249   Вызывает SelectedNodesArray[0]->BuildContextMenu(MenuBuilder)
250   Возвращает MenuBuilder.MakeWidget()
253 Возвращает nullptr
```

<a id="sym-202303"></a>

## SVariantManagerActorListView::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 16 · function

```
SVariantManagerActorListView::SLATE_BEGIN_ARGS(SVariantManagerActorListView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-202304"></a>

## SVariantManagerActorListView::SLATE_ARGUMENT

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 17 · prototype

```
SVariantManagerActorListView::SLATE_ARGUMENT(const TArray<TSharedRef<FVariantManagerDisplayNode>> *,ListItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-202305"></a>

## SVariantManagerActorListView::OnDragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 22 · prototype

```
void SVariantManagerActorListView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202292)

<a id="sym-202306"></a>

## SVariantManagerActorListView::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 23 · prototype

```
FReply SVariantManagerActorListView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202293)

<a id="sym-202307"></a>

## SVariantManagerActorListView::OnDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 24 · prototype

```
FReply SVariantManagerActorListView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202294)

<a id="sym-202308"></a>

## SVariantManagerActorListView::Private_SetItemSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 30 · prototype

```
void SVariantManagerActorListView::Private_SetItemSelection(TSharedRef<FVariantManagerDisplayNode> TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202295)

Комментарий исходника

```
We override all of these because we want to behave like the rest of the engine: Highlight on mouse
down, but only select on release/mouse up. Besides, some of these fire one after the other like
clear + setItemSelection, which would break things in SVariantManager or cause unecessary updates.
The first three fire on mouse down and highlight, the last one fires on mouse up/key down/touch up and selects
```

<a id="sym-202309"></a>

## SVariantManagerActorListView::Private_ClearSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 31 · prototype

```
void SVariantManagerActorListView::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-0203.md#sym-202296)

<a id="sym-202310"></a>

## SVariantManagerActorListView::Private_SelectRangeFromCurrentTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 32 · prototype

```
void SVariantManagerActorListView::Private_SelectRangeFromCurrentTo(TSharedRef<FVariantManagerDisplayNode> InRangeSelectionEnd)
```

[Разбор связанной реализации](symbols-0203.md#sym-202297)

<a id="sym-202311"></a>

## SVariantManagerActorListView::Private_SignalSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 33 · prototype

```
void SVariantManagerActorListView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0203.md#sym-202298)

<a id="sym-202312"></a>

## SVariantManagerActorListView::UpdateSelectionFromListView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 35 · prototype

```
void SVariantManagerActorListView::UpdateSelectionFromListView()
```

[Разбор связанной реализации](symbols-0203.md#sym-202299)

<a id="sym-202313"></a>

## SVariantManagerActorListView::UpdateListViewFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 36 · prototype

```
void SVariantManagerActorListView::UpdateListViewFromSelection()
```

[Разбор связанной реализации](symbols-0203.md#sym-202300)

<a id="sym-202314"></a>

## SVariantManagerActorListView::OnGenerateActorRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 40 · prototype

```
TSharedRef<ITableRow> SVariantManagerActorListView::OnGenerateActorRow(TSharedRef<FVariantManagerDisplayNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0203.md#sym-202301)

<a id="sym-202315"></a>

## SVariantManagerActorListView::OnActorListContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerActorListView.h, строка 41 · prototype

```
TSharedPtr<SWidget> SVariantManagerActorListView::OnActorListContextMenuOpening()
```

[Разбор связанной реализации](symbols-0203.md#sym-202302)

<a id="sym-202316"></a>

## SVariantManagerNodeTreeView::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 21 · function

```
void SVariantManagerNodeTreeView::Construct(const FArguments & InArgs,const TSharedRef<FVariantManagerNodeTree> & InNodeTree)
```

AST · строки 21–39

```
23 Записывает в VariantManagerNodeTree значение InNodeTree
25 Объявляет — TSharedPtr<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow).Visibility(EVisibility::Collapsed);
27 Вызывает STreeView::Construct ( STreeView::FArguments() .TreeItemsSource(&RootNodes) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SVariantManagerNodeTreeView::OnGenerateRow) .OnGetChildren(this, &SVariantManagerNodeTreeView::OnGetChildren) .HeaderRow(HeaderRowWidget) .OnExpansionChanged(this, &SVariantManagerNodeTreeView::OnExpansionChanged) .AllowOverscroll(EAllowOverscroll::No) .OnContextMenuOpening(this, &SVariantManagerNodeTreeView::OnContextMenuOpening) )
```

<a id="sym-202317"></a>

## SVariantManagerNodeTreeView::GetDisplayIndexOfNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 41 · function

```
int32 SVariantManagerNodeTreeView::GetDisplayIndexOfNode(FDisplayNodeRef InNode)
```

Возвращает результат LinearizedItems.Find с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LinearizedItems.Find(InNode)
```

<a id="sym-202318"></a>

## SVariantManagerNodeTreeView::Refresh

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 46 · function

```
void SVariantManagerNodeTreeView::Refresh()
```

AST · строки 46–64

```
48 Вызывает RootNodes.Reset(VariantManagerNodeTree->GetRootNodes().Num())
50 Перебор — for (const FDisplayNodeRef& RootNode : VariantManagerNodeTree->GetRootNodes())
52   Если (RootNode->IsExpanded())
54     Вызывает SetItemExpansion(RootNode, true)
57   Если (!RootNode->IsHidden())
59     Вызывает RootNodes.Add(RootNode)
63 Вызывает RequestTreeRefresh()
```

<a id="sym-202319"></a>

## SVariantManagerNodeTreeView::SortAsDisplayed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 66 · function

```
void SVariantManagerNodeTreeView::SortAsDisplayed(TArray<FDisplayNodeRef> & Nodes)
```

AST · строки 66–80

```
68 Объявляет — const TArray<FDisplayNodeRef>& Linearized = this->LinearizedItems;
70 Объявляет — TMap<FDisplayNodeRef, int32> ItemIndices;
71 Цикл — for (int32 Index = 0; Index < Linearized.Num(); Index++)
73   Вызывает ItemIndices.Add(Linearized[Index], Index)
76 Вызывает Nodes.Sort([&ItemIndices](const FDisplayNodeRef& A, const FDisplayNodeRef& B) { return ItemIndices[A] < ItemIndices[B]; })
```

<a id="sym-202320"></a>

## SVariantManagerNodeTreeView::SortAsDisplayed::__anonb42341f30102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 77 · function

```
SVariantManagerNodeTreeView::SortAsDisplayed::__anonb42341f30102(const FDisplayNodeRef& A, const FDisplayNodeRef& B)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&ItemIndices]
78 Возвращает ItemIndices[A] < ItemIndices[B]
```

<a id="sym-202321"></a>

## SVariantManagerNodeTreeView::Private_SetItemSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 82 · function

```
void SVariantManagerNodeTreeView::Private_SetItemSelection(FDisplayNodeRef TheItem,bool bShouldBeSelected,bool bWasUserDirected)
```

AST · строки 82–86

```
84 Вызывает STreeView::Private_SetItemSelection(TheItem, bShouldBeSelected, bWasUserDirected)
85 Вызывает UpdateSelectionFromTreeView()
```

<a id="sym-202322"></a>

## SVariantManagerNodeTreeView::Private_ClearSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 88 · function

```
void SVariantManagerNodeTreeView::Private_ClearSelection()
```

AST · строки 88–92

```
90 Вызывает STreeView::Private_ClearSelection()
91 Вызывает UpdateSelectionFromTreeView()
```

<a id="sym-202323"></a>

## SVariantManagerNodeTreeView::Private_SelectRangeFromCurrentTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 94 · function

```
void SVariantManagerNodeTreeView::Private_SelectRangeFromCurrentTo(FDisplayNodeRef InRangeSelectionEnd)
```

AST · строки 94–98

```
96 Вызывает STreeView::Private_SelectRangeFromCurrentTo(InRangeSelectionEnd)
97 Вызывает UpdateSelectionFromTreeView()
```

<a id="sym-202324"></a>

## SVariantManagerNodeTreeView::Private_SignalSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 100 · function

```
void SVariantManagerNodeTreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 100–106

```
102 Вызывает STreeView::Private_SignalSelectionChanged(SelectInfo)
104 Объявляет — FVariantManagerSelection& Selection = VariantManagerNodeTree->GetVariantManager().GetSelection();
105 Вызывает Selection.RequestOutlinerNodeSelectionChangedBroadcast()
```

<a id="sym-202325"></a>

## SVariantManagerNodeTreeView::UpdateSelectionFromTreeView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 108 · function

```
void SVariantManagerNodeTreeView::UpdateSelectionFromTreeView()
```

AST · строки 108–112

```
110 Объявляет — FVariantManagerSelection& Selection = VariantManagerNodeTree->GetVariantManager().GetSelection();
111 Вызывает Selection.SetSelectionTo(GetSelectedItems(), false)
```

<a id="sym-202326"></a>

## SVariantManagerNodeTreeView::UpdateTreeViewFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 114 · function

```
void SVariantManagerNodeTreeView::UpdateTreeViewFromSelection()
```

AST · строки 114–128

```
116 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>>& SelectedNodes = VariantManagerNodeTree->GetVariantManager().GetSelection().GetSelectedOutlinerNodes();
118 Объявляет — FVariantManagerSelection& Selection = VariantManagerNodeTree->GetVariantManager().GetSelection();
122 Вызывает Selection.SuspendBroadcast()
123 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : SelectedNodes)
125   Вызывает STreeView::Private_SetItemSelection(Node, true, true)
127 Вызывает Selection.ResumeBroadcast()
```

<a id="sym-202327"></a>

## SVariantManagerNodeTreeView::OnExpansionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 130 · function

```
void SVariantManagerNodeTreeView::OnExpansionChanged(FDisplayNodeRef InItem,bool bIsExpanded)
```

Передаёт управление InItem->SetExpansionState с аргументами bIsExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает InItem->SetExpansionState(bIsExpanded)
```

<a id="sym-202328"></a>

## SVariantManagerNodeTreeView::OnGenerateRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 135 · function

```
TSharedRef<ITableRow> SVariantManagerNodeTreeView::OnGenerateRow(FDisplayNodeRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SVariantManagerTableRow, OwnerTable, InDisplayNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает SNew(SVariantManagerTableRow, OwnerTable, InDisplayNode)
```

<a id="sym-202329"></a>

## SVariantManagerNodeTreeView::OnGetChildren

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 140 · function

```
void SVariantManagerNodeTreeView::OnGetChildren(FDisplayNodeRef InParent,TArray<FDisplayNodeRef> & OutChildren) const
```

AST · строки 140–149

```
142 Перебор — for (const auto& Node : InParent->GetChildNodes())
144   Если (!Node->IsHidden())
146     Вызывает OutChildren.Add(Node)
```

<a id="sym-202330"></a>

## SVariantManagerNodeTreeView::OnContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.cpp, строка 151 · function

```
TSharedPtr<SWidget> SVariantManagerNodeTreeView::OnContextMenuOpening()
```

AST · строки 151–175

```
153 Объявляет — FVariantManager& VariantManager = VariantManagerNodeTree->GetVariantManager();
155 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
156 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, VariantManager.GetVariantManagerWidget()->GetVariantTreeCommandBindings());
158 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditSectionText", "Edit"))
159 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
160 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
161 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
162 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
163 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
164 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
165 Вызывает MenuBuilder.EndSection()
167 Объявляет — const TSet<TSharedRef<FVariantManagerDisplayNode>> SelectedNodes = VariantManager.GetSelection().GetSelectedOutlinerNodes();
168 Объявляет — auto SelectedNodesArray = SelectedNodes.Array();
169 Если (SelectedNodes.Num() > 0 && SelectedNodesArray[0]->IsSelectable())
171   Вызывает SelectedNodesArray[0]->BuildContextMenu(MenuBuilder)
174 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-202331"></a>

## SVariantManagerNodeTreeView::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 17 · function

```
SVariantManagerNodeTreeView::SLATE_BEGIN_ARGS(SVariantManagerNodeTreeView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-202332"></a>

## SVariantManagerNodeTreeView::SLATE_END_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 18 · prototype

```
SVariantManagerNodeTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-202333"></a>

## SVariantManagerNodeTreeView::GetDisplayIndexOfNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 22 · prototype

```
int32 SVariantManagerNodeTreeView::GetDisplayIndexOfNode(FDisplayNodeRef InNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202317)

<a id="sym-202334"></a>

## SVariantManagerNodeTreeView::Refresh

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 25 · prototype

```
void SVariantManagerNodeTreeView::Refresh()
```

[Разбор связанной реализации](symbols-0203.md#sym-202318)

Комментарий исходника

```
Caches the nodes the VariantManagerNodeTree is using and refreshes the display
```

<a id="sym-202335"></a>

## SVariantManagerNodeTreeView::SortAsDisplayed

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 29 · prototype

```
void SVariantManagerNodeTreeView::SortAsDisplayed(TArray<FDisplayNodeRef> & Nodes)
```

[Разбор связанной реализации](symbols-0203.md#sym-202319)

Комментарий исходника

```
Sorts the given nodes so that they are in the same order as they appear on the screen
This compares the given nodes with the STreeView's LinearizedItems
```

<a id="sym-202336"></a>

## SVariantManagerNodeTreeView::Private_SetItemSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 35 · prototype

```
void SVariantManagerNodeTreeView::Private_SetItemSelection(FDisplayNodeRef TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202321)

Комментарий исходника

```
We override all of these because we want to behave like the rest of the engine: Highlight on mouse
down, but only select on release/mouse up. Besides, some of these fire one after the other like
clear + setItemSelection, which would break things in SVariantManager or cause unecessary updates.
The first three fire on mouse down and highlight, the last one fires on mouse up/key down/touch up and selects
```

<a id="sym-202337"></a>

## SVariantManagerNodeTreeView::Private_ClearSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 36 · prototype

```
void SVariantManagerNodeTreeView::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-0203.md#sym-202322)

<a id="sym-202338"></a>

## SVariantManagerNodeTreeView::Private_SelectRangeFromCurrentTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 37 · prototype

```
void SVariantManagerNodeTreeView::Private_SelectRangeFromCurrentTo(FDisplayNodeRef InRangeSelectionEnd)
```

[Разбор связанной реализации](symbols-0203.md#sym-202323)

<a id="sym-202339"></a>

## SVariantManagerNodeTreeView::Private_SignalSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 38 · prototype

```
void SVariantManagerNodeTreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0203.md#sym-202324)

<a id="sym-202340"></a>

## SVariantManagerNodeTreeView::UpdateSelectionFromTreeView

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 42 · prototype

```
void SVariantManagerNodeTreeView::UpdateSelectionFromTreeView()
```

[Разбор связанной реализации](symbols-0203.md#sym-202325)

Комментарий исходника

```
Sets FVariantManagerSelection to whatever our STreeView has selected
Does not broadcast anything
```

<a id="sym-202341"></a>

## SVariantManagerNodeTreeView::UpdateTreeViewFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 43 · prototype

```
void SVariantManagerNodeTreeView::UpdateTreeViewFromSelection()
```

[Разбор связанной реализации](symbols-0203.md#sym-202326)

<a id="sym-202342"></a>

## SVariantManagerNodeTreeView::OnExpansionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 47 · prototype

```
void SVariantManagerNodeTreeView::OnExpansionChanged(FDisplayNodeRef InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0203.md#sym-202327)

<a id="sym-202343"></a>

## SVariantManagerNodeTreeView::OnGenerateRow

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 48 · prototype

```
TSharedRef<ITableRow> SVariantManagerNodeTreeView::OnGenerateRow(FDisplayNodeRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0203.md#sym-202328)

<a id="sym-202344"></a>

## SVariantManagerNodeTreeView::OnGetChildren

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 49 · prototype

```
void SVariantManagerNodeTreeView::OnGetChildren(FDisplayNodeRef InParent,TArray<FDisplayNodeRef> & OutChildren) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202329)

<a id="sym-202345"></a>

## SVariantManagerNodeTreeView::OnContextMenuOpening

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 50 · prototype

```
TSharedPtr<SWidget> SVariantManagerNodeTreeView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0203.md#sym-202330)

<a id="sym-202346"></a>

## SVariantManagerNodeTreeView::GetNodeTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerNodeTreeView.h, строка 52 · function

```
TSharedPtr<FVariantManagerNodeTree> SVariantManagerNodeTreeView::GetNodeTree()
```

AST · строки 52–55

```
54 Возвращает VariantManagerNodeTree
```

<a id="sym-202347"></a>

## SVariantManagerTableRow::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 17 · function

```
void SVariantManagerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<FVariantManagerDisplayNode> & InNode)
```

AST · строки 17–34

```
19 Записывает в Node значение InNode
20 Объявляет — bool bIsSelectable = InNode->IsSelectable();
22 Вызывает STableRow::Construct( STableRow::FArguments() .Padding(0) .Style(InNode->GetRowStyle()) .OnDragDetected(this, &SVariantManagerTableRow::DragDetected) .OnCanAcceptDrop(this, &SVariantManagerTableRow::CanAcceptDrop) .OnAcceptDrop(this, &SVariantManagerTableRow::AcceptDrop) .OnDragLeave(this, &SVariantManagerTableRow::DragLeave) .ShowSelection(bIsSelectable), OwnerTableView)
33 Вызывает SetRowContent(InNode->GetCustomOutlinerContent(SharedThis(this)))
```

<a id="sym-202348"></a>

## SVariantManagerTableRow::DragDetected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 36 · function

```
FReply SVariantManagerTableRow::DragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 36–126

```
38 Если (TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin())
40   Если (TSharedPtr<FVariantManager> VarMan = PinnedNode->GetVariantManager().Pin())
42     Объявляет — const FSlateBrush* Icon = PinnedNode->GetIconBrush();
44     Объявляет — FVariantManagerSelection& Selection = VarMan->GetSelection();
46     Объявляет — TArray<FDisplayNodeRef> DraggableNodes;
47     Объявляет — FText DefaultHoverText;
51     Выбор ветви — switch (PinnedNode->GetType())
53       Ветка EVariantManagerNodeType::Actor
55         Перебор — for (const FDisplayNodeRef SelectedNode : Selection.GetSelectedActorNodes())
57           Если (SelectedNode->CanDrag())
59             Вызывает DraggableNodes.Add(SelectedNode)
63         Объявляет — int32 NumNodes = DraggableNodes.Num();
64         Если (NumNodes > 1)
66           Записывает в Icon значение FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetOptionalIcon()
69         Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragActorNode", "{0} actor {0}|plural(one=binding,other=bindings)" ), NumNodes)
70         Выходит из ближайшего цикла или switch — break;
72       Ветка EVariantManagerNodeType::Function
73       Ветка EVariantManagerNodeType::Property
75         Если (PinnedNode.IsValid() && PinnedNode->CanDrag())
78           Вызывает ensure(DraggableNodes.Num() == 0)
80           Вызывает DraggableNodes.Add(PinnedNode.ToSharedRef())
81           Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragPropertyNode", "{0}"), PinnedNode->GetDisplayName())
83         Выходит из ближайшего цикла или switch — break;
85       Ветка EVariantManagerNodeType::Variant
86       Ветка EVariantManagerNodeType::VariantSet
88         Перебор — for (const FDisplayNodeRef& SelectedNode : Selection.GetSelectedOutlinerNodes())
90           Если (SelectedNode->CanDrag())
92             Вызывает DraggableNodes.Add(SelectedNode)
96         Объявляет — int32 NumNodes = DraggableNodes.Num();
98         Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragVariants", "{0} {0}|plural(one=variant,other=variants) and/or variant {0}|plural(one=set,other=sets)" ), NumNodes)
101         Выходит из ближайшего цикла или switch — break;
103       Ветка default
104         Выходит из ближайшего цикла или switch — break;
107     Если (DraggableNodes.Num() == 0)
109       Возвращает FReply::Unhandled()
112     Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
114       Вызывает VariantManagerWidget->SortDisplayNodes(DraggableNodes)
117     Объявляет — TSharedRef<FVariantManagerDragDropOp> DragDropOp = FVariantManagerDragDropOp::New(DraggableNodes);
118     Вызывает DragDropOp->SetToolTip(DefaultHoverText, Icon)
119     Вызывает DragDropOp->SetupDefaults()
121     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
125 Возвращает FReply::Unhandled()
```

<a id="sym-202349"></a>

## SVariantManagerTableRow::DragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 128 · function

```
void SVariantManagerTableRow::DragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 128–135

```
130 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
131 Если (DecoratedDragDropOp.IsValid())
133   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
```

<a id="sym-202350"></a>

## SVariantManagerTableRow::CanAcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 137 · function

```
TOptional<EItemDropZone> SVariantManagerTableRow::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,FDisplayNodeRef DisplayNode)
```

AST · строки 137–146

```
139 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
140 Если (PinnedNode.IsValid())
142   Возвращает PinnedNode->CanDrop(DragDropEvent, InItemDropZone)
145 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-202351"></a>

## SVariantManagerTableRow::AcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 148 · function

```
FReply SVariantManagerTableRow::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,FDisplayNodeRef DisplayNode)
```

AST · строки 148–158

```
150 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
151 Если (PinnedNode.IsValid())
153   Вызывает PinnedNode->Drop(DragDropEvent, InItemDropZone)
154   Возвращает FReply::Handled()
157 Возвращает FReply::Unhandled()
```

<a id="sym-202352"></a>

## SVariantManagerTableRow::OnMouseButtonDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 160 · function

```
FReply SVariantManagerTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 160–170

```
162 Вызывает STableRow::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
164 Если (TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin())
166   Возвращает PinnedNode->OnDoubleClick(InMyGeometry, InMouseEvent)
169 Возвращает FReply::Unhandled()
```

<a id="sym-202353"></a>

## SVariantManagerTableRow::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 173 · function

```
FReply SVariantManagerTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 173–185

```
175 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
176 Если (PinnedNode.IsValid())
178   Если (PinnedNode->GetType() == EVariantManagerNodeType::Spacer)
180     Возвращает FReply::Unhandled()
184 Возвращает STableRow::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-202354"></a>

## SVariantManagerMultiColumnPropertyTableRow::Construct

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 191 · function

```
void SVariantManagerMultiColumnPropertyTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<FVariantManagerPropertyNode> & InNode)
```

AST · строки 191–209

```
196 Записывает в Node значение InNode
197 Объявляет — bool bIsSelectable = InNode->IsSelectable();
199 Вызывает SMultiColumnTableRow::Construct( STableRow::FArguments() .Padding(0) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnDragDetected(this, &SVariantManagerMultiColumnPropertyTableRow::DragDetected) .OnCanAcceptDrop(this, &SVariantManagerMultiColumnPropertyTableRow::CanAcceptDrop) .OnAcceptDrop(this, &SVariantManagerMultiColumnPropertyTableRow::AcceptDrop) .OnDragLeave(this, &SVariantManagerMultiColumnPropertyTableRow::DragLeave) .ShowSelection(bIsSelectable), OwnerTableView)
```

<a id="sym-202355"></a>

## SVariantManagerMultiColumnPropertyTableRow::DragDetected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 211 · function

```
FReply SVariantManagerMultiColumnPropertyTableRow::DragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 211–301

```
213 Если (TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin())
215   Если (TSharedPtr<FVariantManager> VarMan = PinnedNode->GetVariantManager().Pin())
217     Объявляет — const FSlateBrush* Icon = PinnedNode->GetIconBrush();
219     Объявляет — FVariantManagerSelection& Selection = VarMan->GetSelection();
221     Объявляет — TArray<FDisplayNodeRef> DraggableNodes;
222     Объявляет — FText DefaultHoverText;
226     Выбор ветви — switch (PinnedNode->GetType())
228       Ветка EVariantManagerNodeType::Actor
230         Перебор — for (const FDisplayNodeRef SelectedNode : Selection.GetSelectedActorNodes())
232           Если (SelectedNode->CanDrag())
234             Вызывает DraggableNodes.Add(SelectedNode)
238         Объявляет — int32 NumNodes = DraggableNodes.Num();
239         Если (NumNodes > 1)
241           Записывает в Icon значение FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetOptionalIcon()
244         Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragActorNode", "{0} actor {0}|plural(one=binding,other=bindings)" ), NumNodes)
245         Выходит из ближайшего цикла или switch — break;
247       Ветка EVariantManagerNodeType::Function
248       Ветка EVariantManagerNodeType::Property
250         Если (PinnedNode.IsValid() && PinnedNode->CanDrag())
253           Вызывает ensure(DraggableNodes.Num() == 0)
255           Вызывает DraggableNodes.Add(PinnedNode.ToSharedRef())
256           Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragPropertyNode", "{0}"), PinnedNode->GetDisplayName())
258         Выходит из ближайшего цикла или switch — break;
260       Ветка EVariantManagerNodeType::Variant
261       Ветка EVariantManagerNodeType::VariantSet
263         Перебор — for (const FDisplayNodeRef& SelectedNode : Selection.GetSelectedOutlinerNodes())
265           Если (SelectedNode->CanDrag())
267             Вызывает DraggableNodes.Add(SelectedNode)
271         Объявляет — int32 NumNodes = DraggableNodes.Num();
273         Записывает в DefaultHoverText значение FText::Format(NSLOCTEXT("VariantManagerTableRow", "DragVariants", "{0} {0}|plural(one=variant,other=variants) and/or variant {0}|plural(one=set,other=sets)" ), NumNodes)
276         Выходит из ближайшего цикла или switch — break;
278       Ветка default
279         Выходит из ближайшего цикла или switch — break;
282     Если (DraggableNodes.Num() == 0)
284       Возвращает FReply::Unhandled()
287     Если (TSharedPtr<SVariantManager> VariantManagerWidget = VarMan->GetVariantManagerWidget())
289       Вызывает VariantManagerWidget->SortDisplayNodes(DraggableNodes)
292     Объявляет — TSharedRef<FVariantManagerDragDropOp> DragDropOp = FVariantManagerDragDropOp::New(DraggableNodes);
293     Вызывает DragDropOp->SetToolTip(DefaultHoverText, Icon)
294     Вызывает DragDropOp->SetupDefaults()
296     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
300 Возвращает FReply::Unhandled()
```

<a id="sym-202356"></a>

## SVariantManagerMultiColumnPropertyTableRow::DragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 303 · function

```
void SVariantManagerMultiColumnPropertyTableRow::DragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 303–310

```
305 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
306 Если (DecoratedDragDropOp.IsValid())
308   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
```

<a id="sym-202357"></a>

## SVariantManagerMultiColumnPropertyTableRow::CanAcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 312 · function

```
TOptional<EItemDropZone> SVariantManagerMultiColumnPropertyTableRow::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FVariantManagerPropertyNode> DisplayNode)
```

AST · строки 312–324

```
317 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
318 Если (PinnedNode.IsValid())
320   Возвращает PinnedNode->CanDrop(DragDropEvent, InItemDropZone)
323 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-202358"></a>

## SVariantManagerMultiColumnPropertyTableRow::AcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 326 · function

```
FReply SVariantManagerMultiColumnPropertyTableRow::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FVariantManagerPropertyNode> DisplayNode)
```

AST · строки 326–336

```
328 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
329 Если (PinnedNode.IsValid())
331   Вызывает PinnedNode->Drop(DragDropEvent, InItemDropZone)
332   Возвращает FReply::Handled()
335 Возвращает FReply::Unhandled()
```

<a id="sym-202359"></a>

## SVariantManagerMultiColumnPropertyTableRow::OnMouseButtonDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 338 · function

```
FReply SVariantManagerMultiColumnPropertyTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 338–348

```
340 Вызывает STableRow::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
342 Если (TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin())
344   Возвращает PinnedNode->OnDoubleClick(InMyGeometry, InMouseEvent)
347 Возвращает FReply::Unhandled()
```

<a id="sym-202360"></a>

## SVariantManagerMultiColumnPropertyTableRow::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 350 · function

```
FReply SVariantManagerMultiColumnPropertyTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 350–362

```
352 Объявляет — TSharedPtr<FVariantManagerDisplayNode> PinnedNode = Node.Pin();
353 Если (PinnedNode.IsValid())
355   Если (PinnedNode->GetType() == EVariantManagerNodeType::Spacer)
357     Возвращает FReply::Unhandled()
361 Возвращает STableRow::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-202361"></a>

## SVariantManagerMultiColumnPropertyTableRow::GenerateWidgetForColumn

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.cpp, строка 364 · function

```
TSharedRef<SWidget> SVariantManagerMultiColumnPropertyTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 364–419

```
366 Если (TSharedPtr<FVariantManagerPropertyNode> NodePtr = Node.Pin())
368   Если (InColumnName == ColumnPath)
370     Возвращает SNew(SBox) [ SNew(SHorizontalBox) .Visibility(EVisibility::HitTestInvisible) + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 2.0f, 0.0f) .MaxWidth(15.0f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FAppStyle::Get().GetBrush(NodePtr->IsActorProperty() ? "ClassIcon.Actor" : "ClassIcon.ActorComponent")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 2.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .Text(FText::FromString(NodePtr->GetSubPath())) ] ]
397   Иначе
397     Если (InColumnName == ColumnProperty)
399       Возвращает SNew(SBox) .VAlign(VAlign_Center) .Visibility(EVisibility::HitTestInvisible) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .Text(FText::FromString(NodePtr->GetPropertyName())) ]
408     Иначе
408       Если (InColumnName == ColumnValue)
410         Возвращает SNew(SBox) .VAlign(VAlign_Center) [ NodePtr->GetCustomValueContent() ]
418 Возвращает SNullWidget::NullWidget
```

<a id="sym-202362"></a>

## SVariantManagerTableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 17 · function

```
SVariantManagerTableRow::SLATE_BEGIN_ARGS(SVariantManagerTableRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-202363"></a>

## SVariantManagerTableRow::SLATE_END_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 18 · prototype

```
SVariantManagerTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-202364"></a>

## SVariantManagerTableRow::GetDisplayNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 22 · function

```
TSharedPtr<FVariantManagerDisplayNode> SVariantManagerTableRow::GetDisplayNode() const
```

Возвращает результат Node.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Node.Pin()
```

<a id="sym-202365"></a>

## SVariantManagerTableRow::DragDetected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 28 · prototype

```
FReply SVariantManagerTableRow::DragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202348)

Комментарий исходника

```
We subscribe these to base class STableRow's events
```

<a id="sym-202366"></a>

## SVariantManagerTableRow::DragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 29 · prototype

```
void SVariantManagerTableRow::DragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202349)

<a id="sym-202367"></a>

## SVariantManagerTableRow::CanAcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 30 · prototype

```
TOptional<EItemDropZone> SVariantManagerTableRow::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,FDisplayNodeRef DisplayNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202350)

<a id="sym-202368"></a>

## SVariantManagerTableRow::AcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 31 · prototype

```
FReply SVariantManagerTableRow::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,FDisplayNodeRef DisplayNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202351)

<a id="sym-202369"></a>

## SVariantManagerTableRow::OnMouseButtonDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 34 · prototype

```
FReply SVariantManagerTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202352)

Комментарий исходника

```
STableRow interface
```

<a id="sym-202370"></a>

## SVariantManagerTableRow::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 35 · prototype

```
FReply SVariantManagerTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202353)

<a id="sym-202371"></a>

## SVariantManagerMultiColumnPropertyTableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 52 · function

```
SVariantManagerMultiColumnPropertyTableRow::SLATE_BEGIN_ARGS(SVariantManagerMultiColumnPropertyTableRow)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-202372"></a>

## SVariantManagerMultiColumnPropertyTableRow::SLATE_END_ARGS

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 53 · prototype

```
SVariantManagerMultiColumnPropertyTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-202373"></a>

## SVariantManagerMultiColumnPropertyTableRow::GetDisplayNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 57 · function

```
TSharedPtr<FVariantManagerDisplayNode> SVariantManagerMultiColumnPropertyTableRow::GetDisplayNode() const
```

Возвращает результат Node.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Node.Pin()
```

<a id="sym-202374"></a>

## SVariantManagerMultiColumnPropertyTableRow::DragDetected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 63 · prototype

```
FReply SVariantManagerMultiColumnPropertyTableRow::DragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202355)

Комментарий исходника

```
We subscribe these to base class STableRow's events
```

<a id="sym-202375"></a>

## SVariantManagerMultiColumnPropertyTableRow::DragLeave

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 64 · prototype

```
void SVariantManagerMultiColumnPropertyTableRow::DragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202356)

<a id="sym-202376"></a>

## SVariantManagerMultiColumnPropertyTableRow::CanAcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 65 · prototype

```
TOptional<EItemDropZone> SVariantManagerMultiColumnPropertyTableRow::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FVariantManagerPropertyNode> DisplayNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202357)

<a id="sym-202377"></a>

## SVariantManagerMultiColumnPropertyTableRow::AcceptDrop

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 66 · prototype

```
FReply SVariantManagerMultiColumnPropertyTableRow::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FVariantManagerPropertyNode> DisplayNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202358)

<a id="sym-202378"></a>

## SVariantManagerMultiColumnPropertyTableRow::OnMouseButtonDoubleClick

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 69 · prototype

```
FReply SVariantManagerMultiColumnPropertyTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202359)

Комментарий исходника

```
STableRow interface
```

<a id="sym-202379"></a>

## SVariantManagerMultiColumnPropertyTableRow::OnDragOver

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 70 · prototype

```
FReply SVariantManagerMultiColumnPropertyTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0203.md#sym-202360)

<a id="sym-202380"></a>

## SVariantManagerMultiColumnPropertyTableRow::GenerateWidgetForColumn

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManagerTableRow.h, строка 73 · prototype

```
TSharedRef<SWidget> SVariantManagerMultiColumnPropertyTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202361)

<a id="sym-202381"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogVariantManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-202382"></a>

## FVariantManager::FVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 37 · function

```
FVariantManager::FVariantManager()
```

AST · строки 37–41

```
38 Инициализирует — : Selection(MakeShared< FVariantManagerSelection >()) , NodeTree(MakeShared< FVariantManagerNodeTree >(*this))
40 Пустое тело функции.
```

<a id="sym-202383"></a>

## FVariantManager::~FVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 43 · function

```
FVariantManager::~FVariantManager()
```

AST · строки 43–51

```
45 Если (GEditor)
47   Вызывает GEditor->UnregisterForUndo(this)
50 Вызывает VariantManagerWidget.Reset()
```

<a id="sym-202384"></a>

## FVariantManager::Close

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 53 · function

```
void FVariantManager::Close()
```

Передаёт управление VariantManagerWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает VariantManagerWidget.Reset()
```

<a id="sym-202385"></a>

## FVariantManager::InitVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 58 · function

```
void FVariantManager::InitVariantManager(ULevelVariantSets * InLevelVariantSets)
```

AST · строки 58–64

```
60 Записывает в CurrentLevelVariantSets значение InLevelVariantSets
63 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-202386"></a>

## FVariantManager::GetOrCreateDirectorBlueprint

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 66 · function

```
UBlueprint * FVariantManager::GetOrCreateDirectorBlueprint(ULevelVariantSets * InLevelVariantSets)
```

AST · строки 66–82

```
72 Объявляет — UBlueprint* Director = Cast<UBlueprint>(InLevelVariantSets->GetDirectorGeneratedBlueprint());
73 Если (!Director || !IsValidChecked(Director) || Director->IsUnreachable())
75   Объявляет — FName BlueprintName = "LevelVariantSetsDirector";
76   Записывает в Director значение FKismetEditorUtilities::CreateBlueprint(ULevelVariantSetsFunctionDirector::StaticClass(), InLevelVariantSets, BlueprintName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
78   Вызывает InLevelVariantSets->SetDirectorGeneratedBlueprint(Director)
81 Возвращает Director
```

<a id="sym-202387"></a>

## FVariantManager::CreateDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 84 · function

```
UK2Node_FunctionEntry * FVariantManager::CreateDirectorFunction(ULevelVariantSets * InLevelVariantSets,FName InFunctionName,UClass * PinClassType,bool bCreateWithArguments)
```

AST · строки 84–149

```
86 Объявляет — UBlueprint* Director = GetOrCreateDirectorBlueprint(InLevelVariantSets);
88 Объявляет — static FString DefaultEventName = "Function ";
89 Объявляет — FName UniqueGraphName = FBlueprintEditorUtils::FindUniqueKismetName(Director, InFunctionName.IsNone() ? DefaultEventName : InFunctionName.ToString());
91 Вызывает Director->Modify()
93 Объявляет — UEdGraph* Graph = FBlueprintEditorUtils::CreateNewGraph(Director, UniqueGraphName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
95 Объявляет — constexpr bool bIsUserCreated = false;
96 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(Director, Graph, bIsUserCreated, nullptr)
98 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
99 Вызывает Graph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
101 Если (ensure(EntryNodes.Num() == 1 && EntryNodes[0]))
103   Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
105   Объявляет — int32 ExtraFunctionFlags = ( FUNC_BlueprintCallable | FUNC_BlueprintEvent | FUNC_Public );
106   Вызывает EntryNode->AddExtraFlags(ExtraFunctionFlags)
108   Записывает в EntryNode->bIsEditable значение true
109   Записывает в EntryNode->MetaData.Category значение LOCTEXT("DefaultCategory", "Director functions")
110   Записывает в EntryNode->MetaData.bCallInEditor значение false
112   Записывает в EntryNode->NodeComment значение TEXT("Will be called by the Variant Manager when switching variants.\nThe target pin will receive a reference to the actor to which\nthis function caller is bound.\n\nYou can modify this target pin, either removing it\nor changing its type to another object reference type.\nIf you do, however, in order for a reference to the bound actor to be assigned\nto the pin, the actor must be of a type derived from the pin type.")
113   Записывает в EntryNode->bCommentBubblePinned значение true
114   Записывает в EntryNode->bCommentBubbleVisible значение true
116   Объявляет — FEdGraphPinType PinType;
117   Записывает в PinType.PinCategory значение PinClassType && PinClassType->IsChildOf(UInterface::StaticClass()) ? UEdGraphSchema_K2::PC_Interface : UEdGraphSchema_K2::PC_Object
118   Записывает в PinType.PinSubCategoryObject значение PinClassType ? PinClassType : UObject::StaticClass()
119   Вызывает EntryNode->CreateUserDefinedPin(TARGET_PIN_NAME, PinType, EGPD_Output, true)
121   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
122   Записывает в PinType.PinSubCategoryObject значение ULevelVariantSets::StaticClass()
123   Вызывает EntryNode->CreateUserDefinedPin(LEVEL_VARIANT_SETS_PIN_NAME, PinType, EGPD_Output, true)
125   Записывает в PinType.PinSubCategoryObject значение UVariantSet::StaticClass()
126   Вызывает EntryNode->CreateUserDefinedPin(VARIANT_SET_PIN_NAME, PinType, EGPD_Output, true)
128   Записывает в PinType.PinSubCategoryObject значение UVariant::StaticClass()
129   Вызывает EntryNode->CreateUserDefinedPin(VARIANT_PIN_NAME, PinType, EGPD_Output, true)
131   Если (bCreateWithArguments)
133     Объявляет — FEdGraphPinType ArgsPinType;
134     Записывает в ArgsPinType.PinCategory значение UEdGraphSchema_K2::PC_Name
135     Записывает в ArgsPinType.ContainerType значение EPinContainerType::Map
136     Записывает в ArgsPinType.PinSubCategory значение UEdGraphSchema_K2::PC_Name
137     Объявляет — FEdGraphPinType ValuePinType;
138     Записывает в ValuePinType.PinCategory значение UEdGraphSchema_K2::PC_String
139     Записывает в ArgsPinType.PinValueType значение FEdGraphTerminalType::FromPinType(ValuePinType)
140     Вызывает EntryNode->CreateUserDefinedPin(ARGUMENTS_PIN_NAME, ArgsPinType, EGPD_Output, true)
143   Вызывает EntryNode->ReconstructNode()
145   Возвращает EntryNode
148 Возвращает nullptr
```

<a id="sym-202388"></a>

## FVariantManager::CreateDirectorFunctionFromFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 151 · function

```
UK2Node_FunctionEntry * FVariantManager::CreateDirectorFunctionFromFunction(UFunction * QuickBindFunction,UClass * PinClassType,bool bCreateWithArguments)
```

AST · строки 151–204

```
153 Объявляет — FString DesiredNewEventName = FString(TEXT("Call ")) + QuickBindFunction->GetName();
156 Объявляет — UK2Node_FunctionEntry* NewFunctionEntry = CreateDirectorFunction(GetCurrentLevelVariantSets(), FName(*DesiredNewEventName), PinClassType, bCreateWithArguments);
157 Если (!ensure(NewFunctionEntry))
159   Возвращает nullptr
162 Записывает в NewFunctionEntry->bCommentBubblePinned значение false
163 Записывает в NewFunctionEntry->bCommentBubbleVisible значение false
165 Объявляет — UEdGraph* Graph = NewFunctionEntry->GetGraph();
168 Объявляет — UK2Node_CallFunction* CallFuncNode = NewObject<UK2Node_CallFunction>(Graph);
169 Записывает в CallFuncNode->NodePosX значение NewFunctionEntry->NodePosX + NewFunctionEntry->NodeWidth + 200
170 Записывает в CallFuncNode->NodePosY значение NewFunctionEntry->NodePosY
171 Вызывает CallFuncNode->CreateNewGuid()
172 Вызывает CallFuncNode->SetFromFunction(QuickBindFunction)
173 Вызывает CallFuncNode->PostPlacedNewNode()
174 Вызывает CallFuncNode->ReconstructNode()
176 Вызывает Graph->AddNode(CallFuncNode, false, false)
180 Объявляет — UEdGraphPin* ThenPin = NewFunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then);
181 Объявляет — UEdGraphPin* ExecPin = CallFuncNode->GetExecPin();
183 Если (ThenPin && ExecPin)
185   Объявляет — const UEdGraphSchema* Schema = ThenPin->GetSchema();
186   Вызывает Schema->TryCreateConnection(ThenPin, ExecPin)
191 Если (UEdGraphPin* SelfPin = CallFuncNode->FindPin(UEdGraphSchema_K2::PSC_Self))
193   Перебор — for (UEdGraphPin* Pin : NewFunctionEntry->Pins)
195     Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
197       Объявляет — const UEdGraphSchema* Schema = Pin->GetSchema();
198       Вызывает Schema->TryCreateConnection(Pin, SelfPin)
203 Возвращает NewFunctionEntry
```

<a id="sym-202389"></a>

## FVariantManager::CreateFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 206 · function

```
void FVariantManager::CreateFunctionCaller(const TArray<UVariantObjectBinding * > & Bindings)
```

AST · строки 206–218

```
210 Вызывает GetOrCreateDirectorBlueprint(GetCurrentLevelVariantSets())
212 Объявляет — TArray<FFunctionCaller> NoneFuncCaller = {FFunctionCaller()};
214 Перебор — for (UVariantObjectBinding* Binding : Bindings)
216   Вызывает AddFunctionCallers(NoneFuncCaller, Binding)
```

<a id="sym-202390"></a>

## FVariantManager::AddPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 220 · function

```
void FVariantManager::AddPropertyCaptures(const TArray<UPropertyValue * > & OfTheseProperties,UVariantObjectBinding * ToThisBinding)
```

AST · строки 220–228

```
222 Если (OfTheseProperties.Num() < 1)
224   Завершает вызов без значения
227 Вызывает ToThisBinding->AddCapturedProperties(OfTheseProperties)
```

<a id="sym-202391"></a>

## FVariantManager::AddObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 230 · function

```
void FVariantManager::AddObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant,int32 InsertionIndex,bool bReplaceOld)
```

AST · строки 230–259

```
232 Если (TheseBindings.Num() < 1)
234   Завершает вызов без значения
237 Объявляет — TArray<UVariantObjectBinding*> BindingsToAdd = TheseBindings;
241 Если (!bReplaceOld)
243   Объявляет — TSet<FString> ExistingBindingGuids;
244   Перебор — for (const UVariantObjectBinding* Binding : ToThisVariant->GetBindings())
246     Вызывает ExistingBindingGuids.Add(Binding->GetObjectPath())
249   Цикл — for (int32 Index = BindingsToAdd.Num() - 1; Index >= 0; Index--)
251     Если (ExistingBindingGuids.Contains(BindingsToAdd[Index]->GetObjectPath()))
253       Вызывает BindingsToAdd.RemoveAt(Index)
258 Вызывает ToThisVariant->AddBindings(BindingsToAdd, InsertionIndex)
```

<a id="sym-202392"></a>

## FVariantManager::AddVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 261 · function

```
void FVariantManager::AddVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex)
```

AST · строки 261–269

```
263 Если (TheseVariants.Num() < 1)
265   Завершает вызов без значения
268 Вызывает ToThisVariantSet->AddVariants(TheseVariants, InsertionIndex)
```

<a id="sym-202393"></a>

## FVariantManager::AddVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 271 · function

```
void FVariantManager::AddVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVarSets,int32 InsertionIndex)
```

AST · строки 271–279

```
273 Если (TheseVariantSets.Num() < 1)
275   Завершает вызов без значения
278 Вызывает ToThisLevelVarSets->AddVariantSets(TheseVariantSets, InsertionIndex)
```

<a id="sym-202394"></a>

## FVariantManager::AddFunctionCallers

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 281 · function

```
void FVariantManager::AddFunctionCallers(const TArray<FFunctionCaller> & Functions,UVariantObjectBinding * Binding)
```

Передаёт управление Binding->AddFunctionCallers с аргументами Functions. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает Binding->AddFunctionCallers(Functions)
```

<a id="sym-202395"></a>

## FVariantManager::RemovePropertyCapturesFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 286 · function

```
void FVariantManager::RemovePropertyCapturesFromParent(const TArray<UPropertyValue * > & TheseProps)
```

AST · строки 286–292

```
288 Перебор — for (UPropertyValue* Prop : TheseProps)
290   Вызывает Prop->GetParent()->RemoveCapturedProperties({Prop})
```

<a id="sym-202396"></a>

## FVariantManager::RemoveObjectBindingsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 294 · function

```
void FVariantManager::RemoveObjectBindingsFromParent(const TArray<UVariantObjectBinding * > & TheseBindings)
```

AST · строки 294–300

```
296 Перебор — for (UVariantObjectBinding* Binding : TheseBindings)
298   Вызывает Binding->GetParent()->RemoveBindings({Binding})
```

<a id="sym-202397"></a>

## FVariantManager::RemoveVariantsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 302 · function

```
void FVariantManager::RemoveVariantsFromParent(const TArray<UVariant * > & TheseVariants)
```

AST · строки 302–311

```
304 Перебор — for (UVariant* Variant : TheseVariants)
309   Вызывает Variant->GetParent()->RemoveVariants({Variant})
```

<a id="sym-202398"></a>

## FVariantManager::RemoveVariantSetsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 313 · function

```
void FVariantManager::RemoveVariantSetsFromParent(const TArray<UVariantSet * > & TheseVariantSets)
```

AST · строки 313–322

```
315 Перебор — for (UVariantSet* VariantSet : TheseVariantSets)
317   Если (ULevelVariantSets* Parent = VariantSet->GetParent())
319     Вызывает Parent->RemoveVariantSets({VariantSet})
```

<a id="sym-202399"></a>

## FVariantManager::RemoveFunctionCallers

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 324 · function

```
void FVariantManager::RemoveFunctionCallers(const TArray<FFunctionCaller * > & TheseCallers,UVariantObjectBinding * FromThisBinding)
```

Передаёт управление FromThisBinding->RemoveFunctionCallers с аргументами TheseCallers. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает FromThisBinding->RemoveFunctionCallers(TheseCallers)
```

<a id="sym-202400"></a>

## FVariantManager::MoveObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 329 · function

```
void FVariantManager::MoveObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant)
```

AST · строки 329–362

```
331 Если (TheseBindings.Num() < 1)
333   Завершает вызов без значения
337 Объявляет — TSet<UObject*> BoundObjects;
338 Перебор — for (UVariantObjectBinding* Binding : ToThisVariant->GetBindings())
340   Вызывает BoundObjects.Add(Binding->GetObject())
344 Объявляет — TArray<UVariantObjectBinding*> BindingsWeCanMove;
345 Перебор — for (UVariantObjectBinding* Binding : TheseBindings)
347   Если (!BoundObjects.Contains(Binding->GetObject()))
349     Вызывает BindingsWeCanMove.Add(Binding)
354 Объявляет — TArray<TStrongObjectPtr<UVariantObjectBinding>> PinArray;
355 Перебор — for (UVariantObjectBinding* RawPtr : BindingsWeCanMove)
357   Вызывает PinArray.Add(TStrongObjectPtr<UVariantObjectBinding>(RawPtr))
360 Вызывает RemoveObjectBindingsFromParent(BindingsWeCanMove)
361 Вызывает AddObjectBindings(BindingsWeCanMove, ToThisVariant)
```

<a id="sym-202401"></a>

## FVariantManager::MoveVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 364 · function

```
void FVariantManager::MoveVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex)
```

AST · строки 364–383

```
366 Если (TheseVariants.Num() < 1)
368   Завершает вызов без значения
372 Объявляет — TArray<TStrongObjectPtr<UVariant>> PinArray;
373 Перебор — for (UVariant* RawPtr : TheseVariants)
375   Вызывает PinArray.Add(TStrongObjectPtr<UVariant>(RawPtr))
380 Объявляет — TArray<FObjectThumbnail*> Thumbnails = GetVariantThumbnails(TheseVariants);
381 Вызывает AddVariants(TheseVariants, ToThisVariantSet, InsertionIndex)
382 Вызывает SetVariantThumbnails(Thumbnails, TheseVariants)
```

<a id="sym-202402"></a>

## FVariantManager::MoveVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 385 · function

```
void FVariantManager::MoveVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVariantSets,int32 InsertionIndex)
```

AST · строки 385–414

```
387 Если (TheseVariantSets.Num() < 1)
389   Завершает вызов без значения
393 Объявляет — TArray<TStrongObjectPtr<UVariantSet>> PinArray;
394 Перебор — for (UVariantSet* RawPtr : TheseVariantSets)
396   Вызывает PinArray.Add(TStrongObjectPtr<UVariantSet>(RawPtr))
399 Объявляет — TMap<const UVariantSet*, TArray<FObjectThumbnail*>> VariantThumbnails;
400 Перебор — for (const UVariantSet* VarSet : TheseVariantSets)
402   Вызывает VariantThumbnails.Add(VarSet, GetVariantThumbnails(VarSet->GetVariants()))
405 Вызывает AddVariantSets(TheseVariantSets, ToThisLevelVariantSets, InsertionIndex)
407 Перебор — for (const auto& Pair: VariantThumbnails)
409   Объявляет — const UVariantSet* VarSet = Pair.Key;
410   Объявляет — const TArray<FObjectThumbnail*>& Thumbs = Pair.Value;
412   Вызывает SetVariantThumbnails(Thumbs, VarSet->GetVariants())
```

<a id="sym-202403"></a>

## FVariantManager::DuplicateObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 416 · function

```
void FVariantManager::DuplicateObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant,int32 InsertionIndex)
```

AST · строки 416–430

```
418 Если (TheseBindings.Num() < 1)
420   Завершает вызов без значения
423 Объявляет — TArray<UVariantObjectBinding*> DuplicatedBindings;
424 Перебор — for (UVariantObjectBinding* RawPtr : TheseBindings)
426   Вызывает DuplicatedBindings.Add(DuplicateObject(RawPtr, nullptr))
429 Вызывает AddObjectBindings(DuplicatedBindings, ToThisVariant, InsertionIndex)
```

<a id="sym-202404"></a>

## FVariantManager::DuplicateVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 432 · function

```
void FVariantManager::DuplicateVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex)
```

AST · строки 432–450

```
434 Если (TheseVariants.Num() < 1)
436   Завершает вызов без значения
439 Объявляет — TArray<UVariant*> DuplicatedVariants;
440 Перебор — for (UVariant* RawPtr : TheseVariants)
442   Объявляет — UVariant* NewVar = DuplicateObject(RawPtr, nullptr);
443   Вызывает NewVar->SetDisplayText(RawPtr->GetDisplayText())
444   Вызывает DuplicatedVariants.Add(NewVar)
447 Вызывает AddVariants(DuplicatedVariants, ToThisVariantSet, InsertionIndex)
449 Вызывает CopyVariantThumbnails(DuplicatedVariants, TheseVariants)
```

<a id="sym-202405"></a>

## FVariantManager::DuplicateVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 452 · function

```
void FVariantManager::DuplicateVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVarSets,int32 InsertionIndex)
```

AST · строки 452–473

```
454 Если (TheseVariantSets.Num() < 1)
456   Завершает вызов без значения
459 Объявляет — TArray<UVariantSet*> DuplicatedVariantSets;
460 Перебор — for (UVariantSet* RawPtr : TheseVariantSets)
462   Объявляет — UVariantSet* NewVarSet = DuplicateObject(RawPtr, nullptr);
463   Вызывает NewVarSet->SetDisplayText(RawPtr->GetDisplayText())
464   Вызывает DuplicatedVariantSets.Add(NewVarSet)
467 Вызывает AddVariantSets(DuplicatedVariantSets, GetCurrentLevelVariantSets(), InsertionIndex)
469 Цикл — for (int32 VarSetIndex = 0; VarSetIndex < DuplicatedVariantSets.Num(); VarSetIndex++)
471   Вызывает CopyVariantThumbnails(DuplicatedVariantSets[VarSetIndex]->GetVariants(), TheseVariantSets[VarSetIndex]->GetVariants())
```

<a id="sym-202406"></a>

## FVariantManager::CreatePropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 475 · function

```
TArray<UPropertyValue * > FVariantManager::CreatePropertyCaptures(const TArray<TSharedPtr<FCapturableProperty>> & OfTheseProperties,const TArray<UVariantObjectBinding * > & InTheseBindings,bool bSilenceWarnings)
```

AST · строки 475–592

```
477 Если (OfTheseProperties.Num() < 1)
479   Возвращает TArray<UPropertyValue*>()
482 Объявляет — TArray<UPropertyValue*> AllNewPropVals;
484 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
486   Объявляет — TSet<FString> ExistingPropertyNames;
487   Объявляет — const TArray<UPropertyValue*>& ExistingProps = Binding->GetCapturedProperties();
488   Перебор — for (UPropertyValue* ExistingProp : ExistingProps)
490     Вызывает ExistingPropertyNames.Add(ExistingProp->GetFullDisplayString())
493   Объявляет — TArray<UPropertyValue*> NewPropVals;
496   Перебор — for (const TSharedPtr<FCapturableProperty>& PropAndDisplay : OfTheseProperties)
498     Если (ExistingPropertyNames.Contains(PropAndDisplay->DisplayName))
500       Если (!bSilenceWarnings)
502         Вызывает UE_LOGF(LogVariantManager, Log, "Ignoring attempt to capture property '%ls' as it is already captured for actor binding '%ls'", *PropAndDisplay->DisplayName, *Binding->GetObject()->GetName())
504       Переходит к следующей итерации — continue;
507     Объявляет — UPropertyValue* NewPropVal = nullptr;
508     Объявляет — FFieldClass* PropClass = nullptr;
510     Выбор ветви — switch (PropAndDisplay->CaptureType)
512       Ветка EPropertyValueCategory::Material
514         Записывает в NewPropVal значение NewObject<UPropertyValueMaterial>(GetTransientPackage(), UPropertyValueMaterial::StaticClass(), NAME_None, RF_Public|RF_Transactional)
515         Записывает в PropClass значение FObjectProperty::StaticClass()
516         Выходит из ближайшего цикла или switch — break;
518       Ветка EPropertyValueCategory::Color
520         Записывает в NewPropVal значение NewObject<UPropertyValueColor>(GetTransientPackage(), UPropertyValueColor::StaticClass(), NAME_None, RF_Public|RF_Transactional)
521         Записывает в PropClass значение FStructProperty::StaticClass()
522         Выходит из ближайшего цикла или switch — break;
524       Ветка EPropertyValueCategory::Option
526         Записывает в NewPropVal значение NewObject<UPropertyValueOption>(GetTransientPackage(), UPropertyValueOption::StaticClass(), NAME_None, RF_Public|RF_Transactional)
527         Записывает в PropClass значение FIntProperty::StaticClass()
528         Выходит из ближайшего цикла или switch — break;
530       Ветка default
532         Объявляет — const FProperty* LeafProp = PropAndDisplay->Prop.GetLeafMostProperty().Property.Get();
534         Если (LeafProp && LeafProp->GetClass()->IsChildOf(FSoftObjectProperty::StaticClass()))
536           Записывает в NewPropVal значение NewObject<UPropertyValueSoftObject>(GetTransientPackage(), UPropertyValueSoftObject::StaticClass(), NAME_None, RF_Public|RF_Transactional)
537           Записывает в PropClass значение FSoftObjectProperty::StaticClass()
539         Иначе
539           Если (LeafProp)
541             Записывает в NewPropVal значение NewObject<UPropertyValue>(GetTransientPackage(), UPropertyValue::StaticClass(), NAME_None, RF_Public|RF_Transactional)
542             Записывает в PropClass значение LeafProp->GetClass()
544           Иначе
546             Объявляет — UObject* BoundObject = Binding->GetObject();
547             Объявляет — FString ObjectName = BoundObject ? BoundObject->GetName() : TEXT("<invalid actor>");
549             Вызывает UE_LOGF(LogVariantManager, Error, "Failed to capture property with path '%ls' for actor '%ls'", *PropAndDisplay->DisplayName, *ObjectName)
551         Выходит из ближайшего цикла или switch — break;
555     Если (!NewPropVal || !PropClass)
557       Переходит к следующей итерации — continue;
560     Вызывает NewPropVal->Init(PropAndDisplay->ToCapturedPropSegmentArray(), PropClass, PropAndDisplay->DisplayName, PropAndDisplay->PropertySetterName, PropAndDisplay->CaptureType)
562     Объявляет — UObject* BoundObject = Binding->GetObject();
563     Объявляет — FString ObjectName = BoundObject->GetName();
564     Если (AActor* BoundActor = Cast<AActor>(BoundObject))
566       Записывает в ObjectName значение BoundActor->GetActorLabel()
569     Если (NewPropVal->Resolve(Binding->GetObject()))
571       Вызывает NewPropVals.Add(NewPropVal)
573     Иначе
573       Если (!bSilenceWarnings)
575         Вызывает UE_LOGF(LogVariantManager, Log, "Actor '%ls' does not have a property with path '%ls', so it will not be captured for this actor", *ObjectName, *NewPropVal->GetFullDisplayString())
579   Вызывает AllNewPropVals.Append(NewPropVals)
580   Вызывает AddPropertyCaptures(NewPropVals, Binding)
586 Перебор — for (UPropertyValue* PropVal : AllNewPropVals)
588   Вызывает PropVal->RecordDataFromResolvedObject()
591 Возвращает AllNewPropVals
```

<a id="sym-202407"></a>

## FVariantManager::MergeObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 594 · function

```
void FVariantManager::MergeObjectBindings(const UVariantObjectBinding * ThisBinding,UVariantObjectBinding * IntoThisBinding)
```

AST · строки 594–599

```
596 Объявляет — const TArray<UPropertyValue*>& PropsToAdd = ThisBinding->GetCapturedProperties();
598 Вызывает AddPropertyCaptures(PropsToAdd, IntoThisBinding)
```

<a id="sym-202408"></a>

## FVariantManager::MergeVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 601 · function

```
void FVariantManager::MergeVariants(const UVariant * ThisVar,UVariant * IntoThisVar)
```

AST · строки 601–634

```
603 Объявляет — const TArray<UVariantObjectBinding*>& SrcBindings = ThisVar->GetBindings();
604 Объявляет — const TArray<UVariantObjectBinding*>& DstBindings = IntoThisVar->GetBindings();
607 Объявляет — TMap<UObject*, UVariantObjectBinding*> DstBoundObjects;
608 Перебор — for (UVariantObjectBinding* Binding : DstBindings)
610   Объявляет — UObject* BindingsObject = Binding->GetObject();
611   Если (!BindingsObject)
613     Переходит к следующей итерации — continue;
616   Вызывает DstBoundObjects.Add(BindingsObject, Binding)
620 Перебор — for (UVariantObjectBinding* Binding : SrcBindings)
622   Объявляет — UObject* BindingsObject = Binding->GetObject();
623   Объявляет — UVariantObjectBinding** TargetBindingPtr = DstBoundObjects.Find(BindingsObject);
626   Если (TargetBindingPtr)
628     Вызывает MergeObjectBindings(Binding, *TargetBindingPtr)
633 Вызывает DuplicateObjectBindings(SrcBindings, IntoThisVar)
```

<a id="sym-202409"></a>

## FVariantManager::CreateTransformPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 636 · function

```
TArray<UPropertyValue * > FVariantManager::CreateTransformPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 636–655

```
638 Объявляет — TArray<UPropertyValue*> Result;
639 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
646   Объявляет — TArray<TSharedPtr<FCapturableProperty>> TransformProps;
647   Вызывает FVariantManagerPropertyCapturer::CaptureTransform({Binding->GetObject()}, TransformProps)
652   Вызывает Result.Append(CreatePropertyCaptures(TransformProps, {Binding}, true))
654 Возвращает Result
```

<a id="sym-202410"></a>

## FVariantManager::CreateLocationPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 657 · function

```
TArray<UPropertyValue * > FVariantManager::CreateLocationPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 657–667

```
659 Объявляет — TArray<UPropertyValue*> Result;
660 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
662   Объявляет — TArray<TSharedPtr<FCapturableProperty>> LocationProps;
663   Вызывает FVariantManagerPropertyCapturer::CaptureLocation({Binding->GetObject()}, LocationProps)
664   Вызывает Result.Append(CreatePropertyCaptures(LocationProps, {Binding}, true))
666 Возвращает Result
```

<a id="sym-202411"></a>

## FVariantManager::CreateRotationPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 669 · function

```
TArray<UPropertyValue * > FVariantManager::CreateRotationPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 669–679

```
671 Объявляет — TArray<UPropertyValue*> Result;
672 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
674   Объявляет — TArray<TSharedPtr<FCapturableProperty>> RotationProps;
675   Вызывает FVariantManagerPropertyCapturer::CaptureRotation({Binding->GetObject()}, RotationProps)
676   Вызывает Result.Append(CreatePropertyCaptures(RotationProps, {Binding}, true))
678 Возвращает Result
```

<a id="sym-202412"></a>

## FVariantManager::CreateScale3DPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 681 · function

```
TArray<UPropertyValue * > FVariantManager::CreateScale3DPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 681–691

```
683 Объявляет — TArray<UPropertyValue*> Result;
684 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
686   Объявляет — TArray<TSharedPtr<FCapturableProperty>> ScaleProps;
687   Вызывает FVariantManagerPropertyCapturer::CaptureScale3D({Binding->GetObject()}, ScaleProps)
688   Вызывает Result.Append(CreatePropertyCaptures(ScaleProps, {Binding}, true))
690 Возвращает Result
```

<a id="sym-202413"></a>

## FVariantManager::CreateVisibilityPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 693 · function

```
TArray<UPropertyValue * > FVariantManager::CreateVisibilityPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 693–712

```
695 Объявляет — TArray<UPropertyValue*> Result;
696 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
703   Объявляет — TArray<TSharedPtr<FCapturableProperty>> VisibilityProps;
704   Вызывает FVariantManagerPropertyCapturer::CaptureVisibility({Binding->GetObject()}, VisibilityProps)
709   Вызывает Result.Append(CreatePropertyCaptures(VisibilityProps, {Binding}, true))
711 Возвращает Result
```

<a id="sym-202414"></a>

## FVariantManager::CreateMaterialPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 714 · function

```
TArray<UPropertyValue * > FVariantManager::CreateMaterialPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

AST · строки 714–733

```
716 Объявляет — TArray<UPropertyValue*> Result;
717 Перебор — for (UVariantObjectBinding* Binding : InTheseBindings)
724   Объявляет — TArray<TSharedPtr<FCapturableProperty>> MatProps;
725   Вызывает FVariantManagerPropertyCapturer::CaptureMaterial({Binding->GetObject()}, MatProps)
730   Вызывает Result.Append(CreatePropertyCaptures(MatProps, {Binding}, true))
732 Возвращает Result
```

<a id="sym-202415"></a>

## FVariantManager::CreateObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 735 · function

```
TArray<UVariantObjectBinding * > FVariantManager::CreateObjectBindings(const TArray<AActor * > & OfTheseActors,const TArray<UVariant * > & InTheseVariants,int32 InsertionIndex)
```

AST · строки 735–794

```
737 Если (OfTheseActors.Num() < 1)
739   Возвращает TArray<UVariantObjectBinding*>()
742 Объявляет — TArray<UVariantObjectBinding*> AllNewBindings;
745 Перебор — for (UVariant* Variant : InTheseVariants)
747   Объявляет — TSet<UObject*> OfTheseObjects;
748   Перебор — for (AActor* Actor : OfTheseActors)
750     Вызывает OfTheseObjects.Add(Cast<UObject>(Actor))
753   Объявляет — TArray<UObject*> UnboundActors;
754   Вызывает CanAddActorsToVariant(OfTheseObjects.Array(), Variant, UnboundActors)
756   Объявляет — TArray<UVariantObjectBinding*> ExistingBindings = Variant->GetBindings();
757   Объявляет — TArray<UVariantObjectBinding*> VarBindingsToTheseActors;
758   Объявляет — TArray<UVariantObjectBinding*> NewBindings;
760   Перебор — for (UObject* SelectedActor : OfTheseObjects)
762     Если (UnboundActors.Contains(SelectedActor))
764       Объявляет — UVariantObjectBinding* NewBinding = NewObject<UVariantObjectBinding>(GetTransientPackage(), NAME_None, RF_Public|RF_Transactional);
765       Вызывает NewBinding->SetObject(SelectedActor)
767       Вызывает VarBindingsToTheseActors.Add(NewBinding)
768       Вызывает NewBindings.Add(NewBinding)
770     Иначе
773       Объявляет — UVariantObjectBinding** BindingPtr = ExistingBindings.FindByPredicate([SelectedActor](const UVariantObjectBinding* Binding) { return SelectedActor == Binding->GetObject(); });
778       Если (BindingPtr != nullptr)
780         Вызывает VarBindingsToTheseActors.Add(*BindingPtr)
782       Иначе
784         Вызывает UE_LOGF(LogVariantManager, Error, "When creating object bindings, variant '%ls' seems to have a binding, but we can't retrieve it!", *SelectedActor->GetName())
789   Вызывает AddObjectBindings(NewBindings, Variant, InsertionIndex)
790   Вызывает AllNewBindings.Append(VarBindingsToTheseActors)
793 Возвращает AllNewBindings
```

<a id="sym-202416"></a>

## FVariantManager::CreateObjectBindings::__anonabab032f0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 774 · function

```
FVariantManager::CreateObjectBindings::__anonabab032f0102(const UVariantObjectBinding* Binding)
```

Лямбда AST · строки 774–776

```
773 Захват лямбды — [SelectedActor]
775 Возвращает SelectedActor == Binding->GetObject()
```

<a id="sym-202417"></a>

## FVariantManager::CreateObjectBindingsAndCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 796 · function

```
TArray<UVariantObjectBinding * > FVariantManager::CreateObjectBindingsAndCaptures(const TArray<AActor * > & OfTheseActors,const TArray<UVariant * > & InTheseVariants,int32 InsertionIndex)
```

AST · строки 796–866

```
798 Если (OfTheseActors.Num() < 1)
800   Возвращает TArray<UVariantObjectBinding*>()
803 Объявляет — TSet<UObject*> AllActors;
804 Перебор — for (AActor* Actor : OfTheseActors)
806   Вызывает AllActors.Add(Cast<UObject>(Actor))
810 Объявляет — TSharedPtr<SCaptureDialog> CaptureDialog = SCaptureDialog::OpenCaptureDialogAsModalWindow(ECaptureDialogType::ActorAndProperty, AllActors.Array());
811 Объявляет — TArray<TSharedPtr<FCapturableProperty>> SelectedProperties = CaptureDialog->GetCurrentCheckedProperties();
812 Объявляет — TArray<UObject*> SelectedActors = CaptureDialog->GetCurrentCheckedActors();
813 Если (!CaptureDialog->GetUserAccepted() || SelectedActors.Num() == 0)
815   Возвращает TArray<UVariantObjectBinding*>()
818 Объявляет — TArray<UVariantObjectBinding*> AllNewBindings;
819 Объявляет — TArray<UVariantObjectBinding*> VarBindingsToTheseActors;
822 Перебор — for (UVariant* Variant : InTheseVariants)
824   Объявляет — TArray<UObject*> UnboundActors;
825   Вызывает CanAddActorsToVariant(SelectedActors, Variant, UnboundActors)
827   Объявляет — TArray<UVariantObjectBinding*> ExistingBindings = Variant->GetBindings();
828   Объявляет — TArray<UVariantObjectBinding*> NewBindings;
830   Перебор — for (UObject* SelectedActor : SelectedActors)
832     Если (UnboundActors.Contains(SelectedActor))
834       Объявляет — UVariantObjectBinding* NewBinding = NewObject<UVariantObjectBinding>(GetTransientPackage(), NAME_None, RF_Public|RF_Transactional);
835       Вызывает NewBinding->SetObject(SelectedActor)
837       Вызывает VarBindingsToTheseActors.Add(NewBinding)
838       Вызывает NewBindings.Add(NewBinding)
840     Иначе
843       Объявляет — UVariantObjectBinding** BindingPtr = ExistingBindings.FindByPredicate([SelectedActor](const UVariantObjectBinding* Binding) { return SelectedActor == Binding->GetObject(); });
848       Если (BindingPtr != nullptr)
850         Вызывает VarBindingsToTheseActors.Add(*BindingPtr)
852       Иначе
854         Вызывает UE_LOGF(LogVariantManager, Error, "When creating object bindings, variant '%ls' seems to have a binding, but we can't retrieve it!", *SelectedActor->GetName())
859   Вызывает AddObjectBindings(NewBindings, Variant, InsertionIndex)
860   Вызывает AllNewBindings.Append(NewBindings)
863 Вызывает CreatePropertyCaptures(SelectedProperties, VarBindingsToTheseActors)
865 Возвращает AllNewBindings
```

<a id="sym-202418"></a>

## FVariantManager::CreateObjectBindingsAndCaptures::__anonabab032f0202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 844 · function

```
FVariantManager::CreateObjectBindingsAndCaptures::__anonabab032f0202(const UVariantObjectBinding* Binding)
```

Лямбда AST · строки 844–846

```
843 Захват лямбды — [SelectedActor]
845 Возвращает SelectedActor == Binding->GetObject()
```

<a id="sym-202419"></a>

## FVariantManager::CreateVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 868 · function

```
UVariant * FVariantManager::CreateVariant(UVariantSet * ToThisSet)
```

AST · строки 868–880

```
870 Если (!ToThisSet)
872   Возвращает nullptr
875 Объявляет — UVariant* NewVariant = NewObject<UVariant>(GetTransientPackage(), UVariant::StaticClass(), NAME_None, RF_Public|RF_Transactional);
877 Вызывает AddVariants({NewVariant}, ToThisSet)
879 Возвращает NewVariant
```

<a id="sym-202420"></a>

## FVariantManager::CreateVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 882 · function

```
UVariantSet * FVariantManager::CreateVariantSet(ULevelVariantSets * InThisLevelVariantSets)
```

AST · строки 882–894

```
884 Если (!InThisLevelVariantSets)
886   Возвращает nullptr
889 Объявляет — UVariantSet* NewVariantSet = NewObject<UVariantSet>(GetTransientPackage(), UVariantSet::StaticClass(), NAME_None, RF_Public|RF_Transactional);
891 Вызывает AddVariantSets({NewVariantSet}, InThisLevelVariantSets)
893 Возвращает NewVariantSet
```

<a id="sym-202421"></a>

## FVariantManager::GetVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 897 · function

```
TArray<FObjectThumbnail * > FVariantManager::GetVariantThumbnails(const TArray<UVariant * > SrcArray)
```

AST · строки 897–927

```
899 Объявляет — TArray<FObjectThumbnail*> Result;
900 Вызывает Result.Reserve(SrcArray.Num())
902 Перебор — for (UVariant* Src : SrcArray)
904   Объявляет — FName ObjectFullName = FName(*Src->GetFullName());
905   Объявляет — FObjectThumbnail* SrcThumbnail = ThumbnailTools::GetThumbnailForObject(Src);
908   Если (SrcThumbnail == nullptr)
910     Объявляет — FThumbnailMap LoadedThumbnails;
911     Если (ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ObjectFullName}, LoadedThumbnails))
913       Записывает в SrcThumbnail значение LoadedThumbnails.Find(ObjectFullName)
916       Если (SrcThumbnail != nullptr)
918         Записывает в SrcThumbnail значение ThumbnailTools::CacheThumbnail(ObjectFullName.ToString(), SrcThumbnail, Src->GetOutermost())
923   Вызывает Result.Add(SrcThumbnail)
926 Возвращает Result
```

<a id="sym-202422"></a>

## FVariantManager::SetVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 929 · function

```
void FVariantManager::SetVariantThumbnails(const TArray<FObjectThumbnail * > Thumbnails,const TArray<UVariant * > Variants)
```

AST · строки 929–966

```
931 Цикл — for (int32 Index = 0; Index < Variants.Num(); Index++)
933   Объявляет — const UVariant* Dst = Variants[Index];
934   Объявляет — FObjectThumbnail* SrcThumbnail = Thumbnails[Index];
936   Объявляет — FAssetData CurrentAsset(Dst);
938   Объявляет — const FString PackageName = CurrentAsset.PackageName.ToString();
940   Объявляет — UPackage* AssetPackage = FindObject<UPackage>( nullptr, *PackageName );
941   Если ( ensure(AssetPackage) )
943     Объявляет — FObjectThumbnail* NewThumbnail = ThumbnailTools::CacheThumbnail(Dst->GetFullName(), SrcThumbnail, Dst->GetOutermost());
947     Если (NewThumbnail)
950       Вызывает AssetPackage->MarkPackageDirty()
953       Вызывает NewThumbnail->MarkAsDirty()
956       Если ( CurrentAsset.IsAssetLoaded() )
958         Вызывает CurrentAsset.GetAsset()->PostEditChange()
962       Вызывает NewThumbnail->SetCreatedAfterCustomThumbsEnabled()
```

<a id="sym-202423"></a>

## FVariantManager::CopyVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 968 · function

```
void FVariantManager::CopyVariantThumbnails(const TArray<UVariant * > DstArray,const TArray<UVariant * > SrcArray)
```

AST · строки 968–979

```
970 Вызывает ensure(DstArray.Num() == SrcArray.Num())
971 Если (DstArray.Num() < 1)
973   Завершает вызов без значения
976 Объявляет — TArray<FObjectThumbnail*> SrcThumbnails = GetVariantThumbnails(SrcArray);
978 Вызывает SetVariantThumbnails(SrcThumbnails, DstArray)
```

<a id="sym-202424"></a>

## FVariantManager::RecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 981 · function

```
void FVariantManager::RecordProperty(UPropertyValue * Prop) const
```

AST · строки 981–989

```
983 Если (!Prop)
985   Завершает вызов без значения
988 Вызывает Prop->RecordDataFromResolvedObject()
```

<a id="sym-202425"></a>

## FVariantManager::ApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 991 · function

```
void FVariantManager::ApplyProperty(UPropertyValue * Prop) const
```

AST · строки 991–999

```
993 Если (!Prop)
995   Завершает вызов без значения
998 Вызывает Prop->ApplyDataToResolvedObject()
```

<a id="sym-202426"></a>

## FVariantManager::CallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1001 · function

```
void FVariantManager::CallDirectorFunction(FName FunctionName,UVariantObjectBinding * TargetObject) const
```

AST · строки 1001–1007

```
1003 Если (TargetObject && !FunctionName.IsNone())
1005   Вызывает TargetObject->ExecuteTargetFunction(FunctionName)
```

<a id="sym-202427"></a>

## FVariantManager::CanAddActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1009 · function

```
void FVariantManager::CanAddActorsToVariant(const TArray<TWeakObjectPtr<AActor>> & InActors,const UVariant * InVariant,TArray<TWeakObjectPtr<AActor>> & OutActorsWeCanAdd)
```

AST · строки 1009–1025

```
1011 Объявляет — TSet<UObject*> BoundObjects;
1012 Перебор — for (UVariantObjectBinding* Binding : InVariant->GetBindings())
1014   Вызывает BoundObjects.Add(Binding->GetObject())
1017 Вызывает OutActorsWeCanAdd.Empty()
1018 Перебор — for (const TWeakObjectPtr<AActor>& Actor : InActors)
1020   Если (!BoundObjects.Contains(Actor.Get()))
1022     Вызывает OutActorsWeCanAdd.Add(Actor)
```

<a id="sym-202428"></a>

## FVariantManager::CanAddActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1027 · function

```
void FVariantManager::CanAddActorsToVariant(const TArray<UObject * > & InActors,const UVariant * InVariant,TArray<UObject * > & OutActorsWeCanAdd)
```

AST · строки 1027–1043

```
1029 Объявляет — TSet<UObject*> BoundObjects;
1030 Перебор — for (UVariantObjectBinding* Binding : InVariant->GetBindings())
1032   Вызывает BoundObjects.Add(Binding->GetObject())
1035 Вызывает OutActorsWeCanAdd.Empty()
1036 Перебор — for (UObject* Actor : InActors)
1038   Если (!BoundObjects.Contains(Actor))
1040     Вызывает OutActorsWeCanAdd.Add(Actor)
```

<a id="sym-202429"></a>

## FVariantManager::PostUndo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1045 · function

```
void FVariantManager::PostUndo(bool bSuccess)
```

AST · строки 1045–1053

```
1047 Если (VariantManagerWidget.IsValid())
1049   Вызывает VariantManagerWidget->RefreshVariantTree()
1050   Вызывает VariantManagerWidget->RefreshActorList()
1051   Вызывает VariantManagerWidget->RefreshPropertyList()
```

<a id="sym-202430"></a>

## FVariantManager::CaptureNewProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1055 · function

```
void FVariantManager::CaptureNewProperties(const TArray<UVariantObjectBinding * > & Bindings)
```

AST · строки 1055–1075

```
1059 Объявляет — TSet<UObject*> BoundObjects;
1060 Перебор — for (UVariantObjectBinding* Binding : Bindings)
1062   Объявляет — UObject* Object = Binding->GetObject();
1063   Если (Object)
1065     Вызывает BoundObjects.Add(Object)
1069 Объявляет — TSharedPtr<SCaptureDialog> CaptureDialog = SCaptureDialog::OpenCaptureDialogAsModalWindow(ECaptureDialogType::Property, BoundObjects.Array());
1070 Объявляет — TArray<TSharedPtr<FCapturableProperty>> CapturedProperties = CaptureDialog->GetCurrentCheckedProperties();
1071 Если (CaptureDialog->GetUserAccepted())
1073   Вызывает CreatePropertyCaptures(CapturedProperties, Bindings)
```

<a id="sym-202431"></a>

## FVariantManager::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1077 · function

```
void FVariantManager::GetCapturableProperties(const TArray<AActor * > & Actors,TArray<TSharedPtr<FCapturableProperty>> & OutProperties,FString TargetPropertyPath,bool bCaptureAllArrayIndices)
```

AST · строки 1077–1088

```
1079 Объявляет — TSet<UObject*> BoundObjects;
1080 Перебор — for (AActor* Actor : Actors)
1082   Вызывает BoundObjects.Add(Actor)
1085 Объявляет — TArray<UObject*> BoundObjectsArr = BoundObjects.Array();
1087 Вызывает FVariantManagerPropertyCapturer::CaptureProperties(BoundObjectsArr, OutProperties, TargetPropertyPath, bCaptureAllArrayIndices)
```

<a id="sym-202432"></a>

## FVariantManager::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1090 · function

```
void FVariantManager::GetCapturableProperties(const TArray<UClass * > & Classes,TArray<TSharedPtr<FCapturableProperty>> & OutProperties,FString TargetPropertyPath,bool bCaptureAllArrayIndices)
```

AST · строки 1090–1101

```
1092 Объявляет — TSet<UObject*> BoundObjects;
1093 Перебор — for (UClass* Class : Classes)
1095   Вызывает BoundObjects.Add(Class)
1098 Объявляет — TArray<UObject*> BoundObjectsArr = BoundObjects.Array();
1100 Вызывает FVariantManagerPropertyCapturer::CaptureProperties(BoundObjectsArr, OutProperties, TargetPropertyPath, bCaptureAllArrayIndices)
```

<a id="sym-202433"></a>

## FVariantManager::GetVariantManagerWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1103 · function

```
TSharedPtr<SVariantManager> FVariantManager::GetVariantManagerWidget()
```

AST · строки 1103–1111

```
1105 Если (!VariantManagerWidget.IsValid())
1107   Записывает в VariantManagerWidget значение SNew(SVariantManager, SharedThis(this))
1110 Возвращает VariantManagerWidget
```

<a id="sym-202434"></a>

## FVariantManager::AddReferencedObjects

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManager.cpp, строка 1113 · function

```
void FVariantManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CurrentLevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 1113–1116

```
1115 Вызывает Collector.AddReferencedObject(CurrentLevelVariantSets)
```

<a id="sym-202435"></a>

## UVariantManagerBlueprintLibrary::UVariantManagerBlueprintLibrary

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 26 · function

```
UVariantManagerBlueprintLibrary::UVariantManagerBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–30

```
27 Инициализирует — : Super(ObjectInitializer)
29 Вызывает GetVariantManager()
```

<a id="sym-202436"></a>

## UVariantManagerBlueprintLibrary::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 32 · function

```
FVariantManager & UVariantManagerBlueprintLibrary::GetVariantManager()
```

Границы Ctags · строки 32–40

```
34 Если (!VariantManager.IsValid())
36   Записывает в VariantManager значение MakeUnique<FVariantManager>()
39 Возвращает *VariantManager.Get()
```

<a id="sym-202437"></a>

## UVariantManagerBlueprintLibrary::CreateLevelVariantSetsAsset

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 42 · function

```
ULevelVariantSets * UVariantManagerBlueprintLibrary::CreateLevelVariantSetsAsset(const FString & AssetName,const FString & AssetPath)
```

AST · строки 42–46

```
44 Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = FModuleManager::LoadModuleChecked<IVariantManagerContentEditorModule>(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME);
45 Возвращает Cast<ULevelVariantSets>(ContentEditorModule.CreateLevelVariantSetsAsset(AssetName, AssetPath))
```

<a id="sym-202438"></a>

## UVariantManagerBlueprintLibrary::CreateLevelVariantSetsActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 48 · function

```
ALevelVariantSetsActor * UVariantManagerBlueprintLibrary::CreateLevelVariantSetsActor(ULevelVariantSets * LevelVariantSetsAsset)
```

AST · строки 48–57

```
50 Если (LevelVariantSetsAsset == nullptr)
52   Возвращает nullptr
55 Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = FModuleManager::LoadModuleChecked<IVariantManagerContentEditorModule>(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME);
56 Возвращает Cast<ALevelVariantSetsActor>(ContentEditorModule.GetOrCreateLevelVariantSetsActor(LevelVariantSetsAsset))
```

<a id="sym-202439"></a>

## UVariantManagerBlueprintLibrary::AddVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 62 · function

```
void UVariantManagerBlueprintLibrary::AddVariantSet(ULevelVariantSets * LevelVariantSets,UVariantSet * VariantSet)
```

AST · строки 62–70

```
64 Если (LevelVariantSets == nullptr || VariantSet == nullptr)
66   Завершает вызов без значения
69 Вызывает GetVariantManager().AddVariantSets({VariantSet}, LevelVariantSets)
```

<a id="sym-202440"></a>

## UVariantManagerBlueprintLibrary::AddVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 72 · function

```
void UVariantManagerBlueprintLibrary::AddVariant(UVariantSet * VariantSet,UVariant * Variant)
```

AST · строки 72–80

```
74 Если (VariantSet == nullptr || Variant == nullptr)
76   Завершает вызов без значения
79 Вызывает GetVariantManager().AddVariants({Variant}, VariantSet)
```

<a id="sym-202441"></a>

## UVariantManagerBlueprintLibrary::AddActorBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 82 · function

```
void UVariantManagerBlueprintLibrary::AddActorBinding(UVariant * Variant,AActor * Actor)
```

AST · строки 82–90

```
84 Если (Variant == nullptr || Actor == nullptr)
86   Завершает вызов без значения
89 Вызывает GetVariantManager().CreateObjectBindings({Actor}, {Variant})
```

<a id="sym-202442"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 95 · function

```
void UVariantManagerBlueprintLibrary::RemoveVariantSet(ULevelVariantSets * LevelVariantSets,UVariantSet * VariantSet)
```

AST · строки 95–103

```
97 Если (LevelVariantSets == nullptr || VariantSet == nullptr)
99   Завершает вызов без значения
102 Вызывает GetVariantManager().RemoveVariantSetsFromParent({VariantSet})
```

<a id="sym-202443"></a>

## UVariantManagerBlueprintLibrary::RemoveVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 105 · function

```
void UVariantManagerBlueprintLibrary::RemoveVariant(UVariantSet * VariantSet,UVariant * Variant)
```

AST · строки 105–113

```
107 Если (VariantSet == nullptr || Variant == nullptr)
109   Завершает вызов без значения
112 Вызывает GetVariantManager().RemoveVariantsFromParent({Variant})
```

<a id="sym-202444"></a>

## UVariantManagerBlueprintLibrary::RemoveActorBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 115 · function

```
void UVariantManagerBlueprintLibrary::RemoveActorBinding(UVariant * Variant,AActor * Actor)
```

AST · строки 115–138

```
117 Если (Variant == nullptr || Actor == nullptr)
119   Завершает вызов без значения
122 Объявляет — UVariantObjectBinding* TargetBinding = nullptr;
124 Объявляет — const TArray<UVariantObjectBinding*>& Bindings = Variant->GetBindings();
125 Перебор — for (UVariantObjectBinding* Binding : Bindings)
127   Если (Binding->GetObject() == Actor)
129     Записывает в TargetBinding значение Binding
130     Выходит из ближайшего цикла или switch — break;
134 Если (TargetBinding)
136   Вызывает GetVariantManager().RemoveObjectBindingsFromParent({TargetBinding})
```

<a id="sym-202445"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantSetByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 143 · function

```
void UVariantManagerBlueprintLibrary::RemoveVariantSetByName(ULevelVariantSets * LevelVariantSets,const FString & VariantSetName)
```

AST · строки 143–154

```
145 Если (LevelVariantSets == nullptr)
147   Завершает вызов без значения
150 Если (UVariantSet* VarSet = LevelVariantSets->GetVariantSetByName(VariantSetName))
152   Вызывает GetVariantManager().RemoveVariantSetsFromParent({VarSet})
```

<a id="sym-202446"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 156 · function

```
void UVariantManagerBlueprintLibrary::RemoveVariantByName(UVariantSet * VariantSet,const FString & VariantName)
```

AST · строки 156–167

```
158 Если (VariantSet == nullptr)
160   Завершает вызов без значения
163 Если (UVariant* Var = VariantSet->GetVariantByName(VariantName))
165   Вызывает GetVariantManager().RemoveVariantsFromParent({Var})
```

<a id="sym-202447"></a>

## UVariantManagerBlueprintLibrary::RemoveActorBindingByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 169 · function

```
void UVariantManagerBlueprintLibrary::RemoveActorBindingByName(UVariant * Variant,const FString & ActorName)
```

AST · строки 169–180

```
171 Если (Variant == nullptr)
173   Завершает вызов без значения
176 Если (UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
178   Вызывает GetVariantManager().RemoveObjectBindingsFromParent({Binding})
```

<a id="sym-202448"></a>

## UVariantManagerBlueprintLibrary::Record

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 185 · function

```
void UVariantManagerBlueprintLibrary::Record(UPropertyValue * PropVal)
```

AST · строки 185–193

```
187 Если (PropVal == nullptr)
189   Завершает вызов без значения
192 Вызывает PropVal->RecordDataFromResolvedObject()
```

<a id="sym-202449"></a>

## UVariantManagerBlueprintLibrary::Apply

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 195 · function

```
void UVariantManagerBlueprintLibrary::Apply(UPropertyValue * PropVal)
```

AST · строки 195–203

```
197 Если (PropVal == nullptr)
199   Завершает вызов без значения
202 Вызывает PropVal->ApplyDataToResolvedObject()
```

<a id="sym-202450"></a>

## UVariantManagerBlueprintLibrary::GetPropertyTypeString

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 207 · function

```
FString UVariantManagerBlueprintLibrary::GetPropertyTypeString(UPropertyValue * PropVal)
```

AST · строки 207–282

```
209 Если (PropVal == nullptr)
211   Вызывает UE_LOGF(LogVariantManager, Error, "Input UPropertyValue was nullptr!")
212   Возвращает FString()
215 Объявляет — FFieldClass* PropClass = PropVal->GetPropertyClass();
216 Если (PropClass->IsChildOf(FStructProperty::StaticClass()))
218   Если (UStruct* Struct = PropVal->GetStructPropertyStruct())
220     Если ( Struct->GetFName() == NAME_Rotator )
222       Возвращает TEXT("rotator")
224     Иначе
224       Если ( Struct->GetFName() == NAME_Color )
226         Возвращает TEXT("color")
228       Иначе
228         Если ( Struct->GetFName() == NAME_LinearColor )
230           Возвращает TEXT("linear_color")
232         Иначе
232           Если ( Struct->GetFName() == NAME_Vector )
234             Возвращает TEXT("vector")
236           Иначе
236             Если ( Struct->GetFName() == NAME_Quat )
238               Возвращает TEXT("quat")
240             Иначе
240               Если ( Struct->GetFName() == NAME_Vector4 )
242                 Возвращает TEXT("vector4")
244               Иначе
244                 Если ( Struct->GetFName() == NAME_Vector2D )
246                   Возвращает TEXT("vector2d")
248                 Иначе
248                   Если ( Struct->GetFName() == NAME_IntPoint )
250                     Возвращает TEXT("int_point")
254 Иначе
254   Если (PropClass->IsChildOf(FNumericProperty::StaticClass()))
256     Если (PropVal->IsNumericPropertyFloatingPoint())
258       Возвращает TEXT("float")
260     Иначе
262       Возвращает TEXT("int")
265   Иначе
265     Если (PropClass->IsChildOf(FBoolProperty::StaticClass()))
267       Возвращает TEXT("bool")
269     Иначе
269       Если (PropClass->IsChildOf(FStrProperty::StaticClass()) || PropClass->IsChildOf(FTextProperty::StaticClass()) || PropClass->IsChildOf(FNameProperty::StaticClass()))
273         Возвращает TEXT("string")
275       Иначе
275         Если (PropClass->IsChildOf(FObjectProperty::StaticClass()) || PropClass->IsChildOf(FInterfaceProperty::StaticClass()))
277           Возвращает TEXT("object")
280 Вызывает UE_LOGF(LogVariantManager, Error, "Invalid property type for UPropertyValue '%ls'!", *PropVal->GetFullDisplayString())
281 Возвращает FString()
```

<a id="sym-202451"></a>

## UVariantManagerBlueprintLibrary::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 285 · function

```
TArray<FString> UVariantManagerBlueprintLibrary::GetCapturableProperties(UObject * ActorOrClass)
```

AST · строки 285–313

```
287 Если (ActorOrClass == nullptr)
289   Возвращает {}
292 Объявляет — TArray<FString> Result;
293 Объявляет — TArray<TSharedPtr<FCapturableProperty>> OutProps;
294 Объявляет — const bool bCaptureAllArrayIndices = false;
295 Объявляет — FString TargetPropertyPath;
297 Если (AActor* Actor = Cast<AActor>(ActorOrClass))
299   Вызывает GetVariantManager().GetCapturableProperties({Actor}, OutProps, TargetPropertyPath, bCaptureAllArrayIndices)
301 Иначе
301   Если (UClass* Class = Cast<UClass>(ActorOrClass))
303     Вызывает GetVariantManager().GetCapturableProperties({Class}, OutProps, TargetPropertyPath, bCaptureAllArrayIndices)
306 Вызывает Result.Reserve(OutProps.Num())
307 Перебор — for (const TSharedPtr<FCapturableProperty>& PropPtr : OutProps)
309   Вызывает Result.Add(PropPtr->DisplayName)
312 Возвращает Result
```

<a id="sym-202452"></a>

## UVariantManagerBlueprintLibrary::CaptureProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 315 · function

```
UPropertyValue * UVariantManagerBlueprintLibrary::CaptureProperty(UVariant * Variant,AActor * Actor,FString PropertyPath)
```

AST · строки 315–370

```
317 Если (Variant == nullptr)
319   Вызывает UE_LOGF(LogVariantManager, Error, "Variant was null!")
320   Возвращает nullptr
323 Если (Actor == nullptr)
325   Вызывает UE_LOGF(LogVariantManager, Error, "Actor was null!")
326   Возвращает nullptr
329 Если (PropertyPath.IsEmpty())
331   Вызывает UE_LOGF(LogVariantManager, Error, "PropertyPath was empty!")
332   Возвращает nullptr
335 Объявляет — UVariantObjectBinding* TargetBinding = nullptr;
337 Объявляет — const TArray<UVariantObjectBinding*>& Bindings = Variant->GetBindings();
338 Перебор — for (UVariantObjectBinding* Binding : Bindings)
340   Если (Binding->GetObject() == Actor)
342     Записывает в TargetBinding значение Binding
343     Выходит из ближайшего цикла или switch — break;
347 Если (TargetBinding == nullptr)
349   Вызывает UE_LOGF(LogVariantManager, Error, "Variant '%ls' does not have a binding to actor '%ls'. Use 'variant.add_actor_binding(actor)' to create one", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
350   Возвращает nullptr
353 Объявляет — const bool bCaptureAllArrayIndices = false;
354 Объявляет — TArray<TSharedPtr<FCapturableProperty>> OutProps;
355 Вызывает GetVariantManager().GetCapturableProperties({Actor}, OutProps, PropertyPath, bCaptureAllArrayIndices)
357 Если (OutProps.Num() < 1)
359   Вызывает UE_LOGF(LogVariantManager, Error, "Actor '%ls' does not have a property with path '%ls'!", *Actor->GetActorLabel(), *PropertyPath)
360   Возвращает nullptr
363 Объявляет — TArray<UPropertyValue*> CreatedProps = GetVariantManager().CreatePropertyCaptures(OutProps, {TargetBinding});
364 Если (CreatedProps.Num() > 0)
366   Возвращает CreatedProps[0]
369 Возвращает nullptr
```

<a id="sym-202453"></a>

## UVariantManagerBlueprintLibrary::AddDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 372 · function

```
int32 UVariantManagerBlueprintLibrary::AddDependency(UVariant * Variant,FVariantDependency & Dependency)
```

AST · строки 372–380

```
374 Если ( Variant )
376   Возвращает Variant->AddDependency(Dependency)
379 Возвращает INDEX_NONE
```

<a id="sym-202454"></a>

## UVariantManagerBlueprintLibrary::SetDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 382 · function

```
void UVariantManagerBlueprintLibrary::SetDependency(UVariant * Variant,int32 Index,FVariantDependency & Dependency)
```

AST · строки 382–388

```
384 Если ( Variant )
386   Вызывает Variant->SetDependency(Index, Dependency)
```

<a id="sym-202455"></a>

## UVariantManagerBlueprintLibrary::DeleteDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 390 · function

```
void UVariantManagerBlueprintLibrary::DeleteDependency(UVariant * Variant,int32 Index)
```

AST · строки 390–396

```
392 Если ( Variant )
394   Вызывает Variant->DeleteDependency(Index)
```

<a id="sym-202456"></a>

## UVariantManagerBlueprintLibrary::GetDependencies

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 398 · function

```
TArray<FVariantDependency> UVariantManagerBlueprintLibrary::GetDependencies(UVariant * Variant)
```

AST · строки 398–411

```
400 Объявляет — TArray<FVariantDependency> Dependencies;
402 Если (Variant)
404   Цикл — for (int Index = 0; Index < Variant->GetNumDependencies(); ++Index)
406     Вызывает Dependencies.Add(Variant->GetDependency(Index))
410 Возвращает Dependencies
```

<a id="sym-202457"></a>

## UVariantManagerBlueprintLibrary::GetCapturedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 413 · function

```
TArray<UPropertyValue * > UVariantManagerBlueprintLibrary::GetCapturedProperties(UVariant * Variant,AActor * Actor)
```

AST · строки 413–437

```
415 Если (Variant == nullptr || Actor == nullptr)
417   Возвращает {}
420 Объявляет — TArray<UPropertyValue*> Result;
421 Перебор — for (UVariantObjectBinding* Binding : Variant->GetBindings())
423   Если (AActor* ValidActor = Cast<AActor>(Binding->GetObject()))
425     Если (ValidActor == Actor)
427       Перебор — for (UPropertyValue* Prop : Binding->GetCapturedProperties())
429         Вызывает Result.Add(Prop)
431       Выходит из ближайшего цикла или switch — break;
436 Возвращает Result
```

<a id="sym-202458"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 439 · function

```
void UVariantManagerBlueprintLibrary::RemoveCapturedProperty(UVariant * Variant,AActor * Actor,UPropertyValue * Property)
```

AST · строки 439–447

```
441 Если (Variant == nullptr || Actor == nullptr || Property == nullptr)
443   Завершает вызов без значения
446 Вызывает GetVariantManager().RemovePropertyCapturesFromParent({Property})
```

<a id="sym-202459"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 449 · function

```
void UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName(UVariant * Variant,AActor * Actor,FString PropertyPath)
```

AST · строки 449–475

```
451 Если (Variant == nullptr || Actor == nullptr)
453   Завершает вызов без значения
456 Объявляет — UVariantObjectBinding* const* FoundBindingPtr = Variant->GetBindings().FindByPredicate([Actor](const UVariantObjectBinding* Binding) { AActor* ThisActor = Cast<AActor>(Binding->GetObject()); return ThisActor && ThisActor == Actor; });
462 Если (FoundBindingPtr)
464   Объявляет — const TArray<UPropertyValue*>& Properties = (*FoundBindingPtr)->GetCapturedProperties();
465   Объявляет — UPropertyValue* const* FoundPropPtr = Properties.FindByPredicate([&PropertyPath](const UPropertyValue* ThisProp) { return ThisProp && ThisProp->GetFullDisplayString() == PropertyPath; });
470   Если (FoundPropPtr)
472     Вызывает GetVariantManager().RemovePropertyCapturesFromParent({*FoundPropPtr})
```

<a id="sym-202460"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName::__anon94d92c190102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 457 · function

```
UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName::__anon94d92c190102(const UVariantObjectBinding* Binding)
```

Лямбда AST · строки 457–460

```
456 Захват лямбды — [Actor]
458 Объявляет — AActor* ThisActor = Cast<AActor>(Binding->GetObject());
459 Возвращает ThisActor && ThisActor == Actor
```

<a id="sym-202461"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName::__anon94d92c190202

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 466 · function

```
UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName::__anon94d92c190202(const UPropertyValue* ThisProp)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [&PropertyPath]
467 Возвращает ThisProp && ThisProp->GetFullDisplayString() == PropertyPath
```

<a id="sym-202462"></a>

## SetPropertyValueImpl

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 478 · function

```
void SetPropertyValueImpl(UPropertyValue * Property,T InValue)
```

AST · строки 478–486

```
480 Если (Property == nullptr)
482   Завершает вызов без значения
485 Вызывает Property->SetRecordedData((uint8*)&InValue, sizeof(T))
```

<a id="sym-202463"></a>

## GetPropertyValueImpl

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 493 · function

```
T GetPropertyValueImpl(UPropertyValue * Property,T InDefaultValue)
```

AST · строки 493–516

```
495 Если (Property == nullptr)
497   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from an invalid property!")
498   Возвращает InDefaultValue
501 Если (!Property->HasRecordedData())
503   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from property '%ls', which does not have any!", *Property->GetFullDisplayString())
504   Возвращает InDefaultValue
507 Если (Property->GetValueSizeInBytes() < sizeof(T))
509   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from property '%ls', but size of property data is less then needed!", *Property->GetFullDisplayString())
510   Возвращает InDefaultValue
513 Объявляет — T Result;
514 Вызывает FMemory::Memcpy(&Result, Property->GetRecordedData().GetData(), sizeof(T))
515 Возвращает Result
```

<a id="sym-202464"></a>

## GetPropertyValueRefTypeImpl

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 524 · function

```
T GetPropertyValueRefTypeImpl(UPropertyValue * Property,T InDefaultValue)
```

AST · строки 524–545

```
526 Если (Property == nullptr)
528   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from an invalid property!")
529   Возвращает InDefaultValue
532 Если (!Property->HasRecordedData())
534   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from property '%ls', which does not have any!", *Property->GetFullDisplayString())
535   Возвращает InDefaultValue
538 Если (Property->GetValueSizeInBytes() != sizeof(T))
540   Вызывает UE_LOGF(LogVariantManager, Error, "Tried to access recorded data from property '%ls' as a type with size %llu, but the recorded data has size %d!", *Property->GetFullDisplayString(), sizeof(T), Property->GetValueSizeInBytes())
541   Возвращает InDefaultValue
544 Возвращает *((const T*)Property->GetRecordedData().GetData())
```

<a id="sym-202465"></a>

## UVariantManagerBlueprintLibrary::SetValueBool

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 547 · function

```
void UVariantManagerBlueprintLibrary::SetValueBool(UPropertyValue * Property,bool InValue)
```

AST · строки 547–565

```
549 Если (Property == nullptr)
551   Завершает вызов без значения
554 Объявляет — int32 SizeInValue = sizeof(bool);
555 Объявляет — int32 PropValSize = Property->GetValueSizeInBytes();
557 Если (SizeInValue == PropValSize && Property->GetPropertyClass()->IsChildOf(FBoolProperty::StaticClass()))
559   Вызывает SetPropertyValueImpl(Property, InValue)
561 Иначе
563   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a bool as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202466"></a>

## UVariantManagerBlueprintLibrary::GetValueBool

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 567 · function

```
bool UVariantManagerBlueprintLibrary::GetValueBool(UPropertyValue * Property)
```

Возвращает результат GetPropertyValueImpl с аргументами Property, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает GetPropertyValueImpl(Property, false)
```

<a id="sym-202467"></a>

## UVariantManagerBlueprintLibrary::SetValueInt

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 572 · function

```
void UVariantManagerBlueprintLibrary::SetValueInt(UPropertyValue * Property,int32 InValue)
```

AST · строки 572–620

```
574 Если (Property == nullptr)
576   Завершает вызов без значения
579 Объявляет — FFieldClass* PropertyClass = Property->GetPropertyClass();
583 Если (PropertyClass->IsChildOf(FIntProperty::StaticClass()))
585   Вызывает SetPropertyValueImpl(Property, InValue)
587 Иначе
587   Если (PropertyClass->IsChildOf(FByteProperty::StaticClass()))
589     Вызывает SetPropertyValueImpl(Property, static_cast<uint8>(InValue))
591   Иначе
591     Если (PropertyClass->IsChildOf(FUInt64Property::StaticClass()))
593       Вызывает SetPropertyValueImpl(Property, static_cast<uint64>(InValue))
595     Иначе
595       Если (PropertyClass->IsChildOf(FUInt32Property::StaticClass()))
597         Вызывает SetPropertyValueImpl(Property, static_cast<uint32>(InValue))
599       Иначе
599         Если (PropertyClass->IsChildOf(FUInt16Property::StaticClass()))
601           Вызывает SetPropertyValueImpl(Property, static_cast<uint16>(InValue))
604         Иначе
604           Если (PropertyClass->IsChildOf(FInt64Property::StaticClass()))
606             Вызывает SetPropertyValueImpl(Property, static_cast<int64>(InValue))
608           Иначе
608             Если (PropertyClass->IsChildOf(FInt16Property::StaticClass()))
610               Вызывает SetPropertyValueImpl(Property, static_cast<int16>(InValue))
612             Иначе
612               Если (PropertyClass->IsChildOf(FInt8Property::StaticClass()))
614                 Вызывает SetPropertyValueImpl(Property, static_cast<int8>(InValue))
616               Иначе
618                 Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set an integer as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *PropertyClass->GetName())
```

<a id="sym-202468"></a>

## UVariantManagerBlueprintLibrary::GetValueInt

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 622 · function

```
int32 UVariantManagerBlueprintLibrary::GetValueInt(UPropertyValue * Property)
```

AST · строки 622–667

```
624 Если (Property == nullptr)
626   Возвращает 0
629 Объявляет — FFieldClass* PropertyClass = Property->GetPropertyClass();
633 Если (PropertyClass->IsChildOf(FIntProperty::StaticClass()))
635   Возвращает GetPropertyValueImpl<int32>(Property, 0)
637 Иначе
637   Если (PropertyClass->IsChildOf(FByteProperty::StaticClass()))
639     Возвращает static_cast<int32>(GetPropertyValueImpl<uint8>(Property, 0))
641   Иначе
641     Если (PropertyClass->IsChildOf(FUInt64Property::StaticClass()))
643       Возвращает static_cast<int32>(GetPropertyValueImpl<uint64>(Property, 0))
645     Иначе
645       Если (PropertyClass->IsChildOf(FUInt32Property::StaticClass()))
647         Возвращает static_cast<int32>(GetPropertyValueImpl<uint32>(Property, 0))
649       Иначе
649         Если (PropertyClass->IsChildOf(FUInt16Property::StaticClass()))
651           Возвращает static_cast<int32>(GetPropertyValueImpl<uint16>(Property, 0))
653         Иначе
653           Если (PropertyClass->IsChildOf(FInt64Property::StaticClass()))
655             Возвращает static_cast<int32>(GetPropertyValueImpl<int64>(Property, 0))
657           Иначе
657             Если (PropertyClass->IsChildOf(FInt16Property::StaticClass()))
659               Возвращает static_cast<int32>(GetPropertyValueImpl<int16>(Property, 0))
661             Иначе
661               Если (PropertyClass->IsChildOf(FInt8Property::StaticClass()))
663                 Возвращает static_cast<int32>(GetPropertyValueImpl<int8>(Property, 0))
666 Возвращает 0
```

<a id="sym-202469"></a>

## UVariantManagerBlueprintLibrary::SetValueFloat

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 669 · function

```
void UVariantManagerBlueprintLibrary::SetValueFloat(UPropertyValue * Property,float InValue)
```

AST · строки 669–690

```
671 Если (Property == nullptr)
673   Завершает вызов без значения
676 Объявляет — FFieldClass* PropertyClass = Property->GetPropertyClass();
678 Если (PropertyClass->IsChildOf(FFloatProperty::StaticClass()))
680   Вызывает SetPropertyValueImpl(Property, InValue)
682 Иначе
682   Если (PropertyClass->IsChildOf(FDoubleProperty::StaticClass()))
684     Вызывает SetPropertyValueImpl(Property, static_cast<double>(InValue))
686   Иначе
688     Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a float as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *PropertyClass->GetName())
```

<a id="sym-202470"></a>

## UVariantManagerBlueprintLibrary::GetValueFloat

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 692 · function

```
float UVariantManagerBlueprintLibrary::GetValueFloat(UPropertyValue * Property)
```

AST · строки 692–711

```
694 Если (Property == nullptr)
696   Возвращает 0.0f
699 Объявляет — FFieldClass* PropertyClass = Property->GetPropertyClass();
701 Если (PropertyClass->IsChildOf(FFloatProperty::StaticClass()))
703   Возвращает GetPropertyValueImpl<float>(Property, 0.0f)
705 Иначе
705   Если (PropertyClass->IsChildOf(FDoubleProperty::StaticClass()))
707     Возвращает static_cast<float>(GetPropertyValueImpl<double>(Property, 0.0))
710 Возвращает 0.0f
```

<a id="sym-202471"></a>

## UVariantManagerBlueprintLibrary::SetValueObject

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 713 · function

```
void UVariantManagerBlueprintLibrary::SetValueObject(UPropertyValue * Property,UObject * InValue)
```

AST · строки 713–729

```
715 Если (Property == nullptr || InValue == nullptr)
717   Завершает вызов без значения
720 Объявляет — FFieldClass* PropClass = Property->GetPropertyClass();
721 Если (PropClass->IsChildOf(FObjectProperty::StaticClass()) || PropClass->IsChildOf(FInterfaceProperty::StaticClass()))
723   Вызывает SetPropertyValueImpl(Property, InValue)
725 Иначе
727   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set an UObject as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202472"></a>

## UVariantManagerBlueprintLibrary::GetValueObject

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 731 · function

```
UObject * UVariantManagerBlueprintLibrary::GetValueObject(UPropertyValue * Property)
```

AST · строки 731–734

```
733 Возвращает GetPropertyValueImpl(Property, (UObject*)nullptr)
```

<a id="sym-202473"></a>

## UVariantManagerBlueprintLibrary::SetValueString

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 736 · function

```
void UVariantManagerBlueprintLibrary::SetValueString(UPropertyValue * Property,const FString & InValue)
```

AST · строки 736–759

```
738 Если (Property == nullptr)
740   Завершает вызов без значения
743 Если (Property->GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()))
745   Вызывает SetPropertyValueImpl(Property, InValue)
747 Иначе
747   Если (Property->GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
749     Вызывает SetPropertyValueImpl(Property, FText::FromString(InValue))
751   Иначе
751     Если (Property->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
753       Вызывает SetPropertyValueImpl(Property, FName(*InValue))
755     Иначе
757       Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a string as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202474"></a>

## UVariantManagerBlueprintLibrary::GetValueString

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 761 · function

```
FString UVariantManagerBlueprintLibrary::GetValueString(UPropertyValue * Property)
```

AST · строки 761–782

```
763 Если (Property == nullptr)
765   Возвращает FString()
768 Если (Property->GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()))
770   Возвращает GetPropertyValueRefTypeImpl(Property, FString())
772 Иначе
772   Если (Property->GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
774     Возвращает GetPropertyValueRefTypeImpl(Property, FText()).ToString()
776   Иначе
776     Если (Property->GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
778       Возвращает GetPropertyValueRefTypeImpl(Property, FName()).ToString()
781 Возвращает FString()
```

<a id="sym-202475"></a>

## UVariantManagerBlueprintLibrary::SetValueRotator

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 784 · function

```
void UVariantManagerBlueprintLibrary::SetValueRotator(UPropertyValue * Property,FRotator InValue)
```

AST · строки 784–800

```
786 Если (Property == nullptr)
788   Завершает вызов без значения
791 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
792 Если (Struct && Struct->GetFName() == NAME_Rotator)
794   Вызывает SetPropertyValueImpl(Property, InValue)
796 Иначе
798   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Rotator as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202476"></a>

## UVariantManagerBlueprintLibrary::GetValueRotator

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 802 · function

```
FRotator UVariantManagerBlueprintLibrary::GetValueRotator(UPropertyValue * Property)
```

AST · строки 802–805

```
804 Возвращает GetPropertyValueImpl(Property, FRotator())
```

<a id="sym-202477"></a>

## UVariantManagerBlueprintLibrary::SetValueColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 807 · function

```
void UVariantManagerBlueprintLibrary::SetValueColor(UPropertyValue * Property,FColor InValue)
```

AST · строки 807–823

```
809 Если (Property == nullptr)
811   Завершает вызов без значения
814 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
815 Если (Struct && Struct->GetFName() == NAME_Color)
817   Вызывает SetPropertyValueImpl(Property, InValue)
819 Иначе
821   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Color as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202478"></a>

## UVariantManagerBlueprintLibrary::GetValueColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 825 · function

```
FColor UVariantManagerBlueprintLibrary::GetValueColor(UPropertyValue * Property)
```

AST · строки 825–828

```
827 Возвращает GetPropertyValueImpl(Property, FColor())
```

<a id="sym-202479"></a>

## UVariantManagerBlueprintLibrary::SetValueLinearColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 830 · function

```
void UVariantManagerBlueprintLibrary::SetValueLinearColor(UPropertyValue * Property,FLinearColor InValue)
```

AST · строки 830–846

```
832 Если (Property == nullptr)
834   Завершает вызов без значения
837 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
838 Если (Struct && Struct->GetFName() == NAME_LinearColor)
840   Вызывает SetPropertyValueImpl(Property, InValue)
842 Иначе
844   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a LinearColor as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202480"></a>

## UVariantManagerBlueprintLibrary::GetValueLinearColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 848 · function

```
FLinearColor UVariantManagerBlueprintLibrary::GetValueLinearColor(UPropertyValue * Property)
```

AST · строки 848–851

```
850 Возвращает GetPropertyValueImpl(Property, FLinearColor())
```

<a id="sym-202481"></a>

## UVariantManagerBlueprintLibrary::SetValueVector

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 853 · function

```
void UVariantManagerBlueprintLibrary::SetValueVector(UPropertyValue * Property,FVector InValue)
```

AST · строки 853–869

```
855 Если (Property == nullptr)
857   Завершает вызов без значения
860 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
861 Если (Struct && Struct->GetFName() == NAME_Vector)
863   Вызывает SetPropertyValueImpl(Property, InValue)
865 Иначе
867   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Vector as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202482"></a>

## UVariantManagerBlueprintLibrary::GetValueVector

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 871 · function

```
FVector UVariantManagerBlueprintLibrary::GetValueVector(UPropertyValue * Property)
```

AST · строки 871–874

```
873 Возвращает GetPropertyValueImpl(Property, FVector())
```

<a id="sym-202483"></a>

## UVariantManagerBlueprintLibrary::SetValueQuat

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 876 · function

```
void UVariantManagerBlueprintLibrary::SetValueQuat(UPropertyValue * Property,FQuat InValue)
```

AST · строки 876–892

```
878 Если (Property == nullptr)
880   Завершает вызов без значения
883 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
884 Если (Struct && Struct->GetFName() == NAME_Quat)
886   Вызывает SetPropertyValueImpl(Property, InValue)
888 Иначе
890   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Quat as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202484"></a>

## UVariantManagerBlueprintLibrary::GetValueQuat

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 894 · function

```
FQuat UVariantManagerBlueprintLibrary::GetValueQuat(UPropertyValue * Property)
```

AST · строки 894–897

```
896 Возвращает GetPropertyValueImpl(Property, FQuat())
```

<a id="sym-202485"></a>

## UVariantManagerBlueprintLibrary::SetValueVector4

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 899 · function

```
void UVariantManagerBlueprintLibrary::SetValueVector4(UPropertyValue * Property,FVector4 InValue)
```

AST · строки 899–915

```
901 Если (Property == nullptr)
903   Завершает вызов без значения
906 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
907 Если (Struct && Struct->GetFName() == NAME_Vector4)
909   Вызывает SetPropertyValueImpl(Property, InValue)
911 Иначе
913   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Vector4 as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202486"></a>

## UVariantManagerBlueprintLibrary::GetValueVector4

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 917 · function

```
FVector4 UVariantManagerBlueprintLibrary::GetValueVector4(UPropertyValue * Property)
```

AST · строки 917–920

```
919 Возвращает GetPropertyValueImpl(Property, FVector4())
```

<a id="sym-202487"></a>

## UVariantManagerBlueprintLibrary::SetValueVector2D

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 922 · function

```
void UVariantManagerBlueprintLibrary::SetValueVector2D(UPropertyValue * Property,FVector2D InValue)
```

AST · строки 922–938

```
924 Если (Property == nullptr)
926   Завершает вызов без значения
929 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
930 Если (Struct && Struct->GetFName() == NAME_Vector2D)
932   Вызывает SetPropertyValueImpl(Property, InValue)
934 Иначе
936   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set a Vector2D as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202488"></a>

## UVariantManagerBlueprintLibrary::GetValueVector2D

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 940 · function

```
FVector2D UVariantManagerBlueprintLibrary::GetValueVector2D(UPropertyValue * Property)
```

AST · строки 940–943

```
942 Возвращает GetPropertyValueImpl(Property, FVector2D())
```

<a id="sym-202489"></a>

## UVariantManagerBlueprintLibrary::SetValueIntPoint

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 945 · function

```
void UVariantManagerBlueprintLibrary::SetValueIntPoint(UPropertyValue * Property,FIntPoint InValue)
```

AST · строки 945–961

```
947 Если (Property == nullptr)
949   Завершает вызов без значения
952 Объявляет — UScriptStruct* Struct = Property->GetStructPropertyStruct();
953 Если (Struct && Struct->GetFName() == NAME_IntPoint)
955   Вызывает SetPropertyValueImpl(Property, InValue)
957 Иначе
959   Вызывает UE_LOGF(LogVariantManager, Error, "Cannot set an IntPoint as the value of '%ls', which is a %ls!", *Property->GetFullDisplayString(), *Property->GetPropertyClass()->GetName())
```

<a id="sym-202490"></a>

## UVariantManagerBlueprintLibrary::GetValueIntPoint

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 963 · function

```
FIntPoint UVariantManagerBlueprintLibrary::GetValueIntPoint(UPropertyValue * Property)
```

AST · строки 963–966

```
965 Возвращает GetPropertyValueImpl(Property, FIntPoint())
```

<a id="sym-202491"></a>

## UVariantManagerBlueprintLibrary::GetOrCreateDirectorBlueprint

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 968 · function

```
UBlueprint * UVariantManagerBlueprintLibrary::GetOrCreateDirectorBlueprint(UVariant * Variant)
```

AST · строки 968–994

```
970 Если (Variant)
972   Если (UVariantSet* VariantSet = Variant->GetParent())
974     Если (ULevelVariantSets* LevelVariantSets = VariantSet->GetParent())
976       Вызывает GetVariantManager().InitVariantManager(LevelVariantSets)
978       Возвращает GetVariantManager().GetOrCreateDirectorBlueprint(LevelVariantSets)
981     Вызывает UE_LOGF(LogVariantManager, Error, "VariantSet '%ls' does not have a parent LevelVariantSets!", *VariantSet->GetDisplayText().ToString())
983   Иначе
985     Вызывает UE_LOGF(LogVariantManager, Error, "Variant '%ls' does not have a parent VariantSet!", *Variant->GetDisplayText().ToString())
988 Иначе
990   Вызывает UE_LOGF(LogVariantManager, Error, "Variant was null!")
993 Возвращает nullptr
```

<a id="sym-202492"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerNames

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 996 · function

```
TArray<FName> UVariantManagerBlueprintLibrary::GetFunctionCallerNames(UVariant * Variant,AActor * Actor)
```

AST · строки 996–1023

```
998 Если (Variant == nullptr || Actor == nullptr)
1000   Вызывает UE_LOGF(LogVariantManager, Error, "Variant or Actor was null!")
1002   Возвращает {}
1005 Объявляет — TArray<FName> FunctionCallerNames;
1007 Объявляет — const FString ActorName = Actor->GetName();
1008 Если (UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
1010   Объявляет — const TArray<FFunctionCaller>& FunctionCallers = Binding->GetFunctionCallers();
1012   Вызывает Algo::Transform(FunctionCallers, FunctionCallerNames, [](const FFunctionCaller& Caller) { return Caller.FunctionName; })
1017 Иначе
1019   Вызывает UE_LOGF(LogVariantManager, Warning, "Variant '%ls' does not have a binding for actor '%ls'!", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1022 Возвращает FunctionCallerNames
```

<a id="sym-202493"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerNames::__anon94d92c190302

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1013 · function

```
UVariantManagerBlueprintLibrary::GetFunctionCallerNames::__anon94d92c190302(const FFunctionCaller& Caller)
```

Лямбда AST · строки 1013–1015

```
1012 Захват лямбды — []
1014 Возвращает Caller.FunctionName
```

<a id="sym-202494"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1025 · function

```
bool UVariantManagerBlueprintLibrary::GetFunctionCallerArguments(UVariant * Variant,AActor * Actor,FName FunctionName,TMap<FName,FString> & Arguments)
```

AST · строки 1025–1060

```
1031 Вызывает Arguments.Empty()
1033 Если (Variant == nullptr || Actor == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1035   Вызывает UE_LOGF(LogVariantManager, Error, "Variant, Actor, or FunctionName was not specified!")
1036   Возвращает false
1039 Объявляет — const FString ActorName = Actor->GetName();
1040 Если (const UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
1042   Объявляет — const TArray<FFunctionCaller>& FunctionCallers = Binding->GetFunctionCallers();
1043   Если (const FFunctionCaller* FoundCaller = FunctionCallers.FindByPredicate([&FunctionName](const FFunctionCaller& Caller) { return Caller.FunctionName == FunctionName; }))
1048     Записывает в Arguments значение FoundCaller->FunctionArguments
1049     Возвращает true
1052   Вызывает UE_LOGF(LogVariantManager, Warning, "Function caller '%ls' not found in variant '%ls' for actor '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1054 Иначе
1056   Вызывает UE_LOGF(LogVariantManager, Warning, "Variant '%ls' does not have a binding for actor '%ls'!", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1059 Возвращает false
```

<a id="sym-202495"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerArguments::__anon94d92c190402

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1044 · function

```
UVariantManagerBlueprintLibrary::GetFunctionCallerArguments::__anon94d92c190402(const FFunctionCaller& Caller)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — [&FunctionName]
1045 Возвращает Caller.FunctionName == FunctionName
```

<a id="sym-202496"></a>

## UVariantManagerBlueprintLibrary::CreateFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1062 · function

```
bool UVariantManagerBlueprintLibrary::CreateFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName,EVariantFunctionCallerSignature Signature)
```

AST · строки 1062–1238

```
1068 Если (Variant == nullptr || Actor == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1070   Вызывает UE_LOGF(LogVariantManager, Error, "Variant, Actor, or FunctionName was not specified!")
1071   Возвращает false
1074 Объявляет — const FString ActorName = Actor->GetName();
1075 Объявляет — UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName);
1076 Если (Binding)
1078   Если (CheckTheFunctionSignature(Variant, Actor, FunctionName, Signature))
1080     Вызывает UE_LOGF(LogVariantManager, Display, "Function caller '%ls' with matching signature already exists in variant '%ls' for actor '%ls', forwarding to AddFunctionCaller...", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1082     Возвращает AddFunctionCaller(Variant, Actor, FunctionName)
1085 Иначе
1087   Объявляет — TArray<UVariantObjectBinding*> Bindings = GetVariantManager().CreateObjectBindings({Actor}, {Variant});
1088   Если (Bindings.Num() == 1)
1090     Записывает в Binding значение Bindings[0]
1094 Если (Binding)
1096   Если (UVariantSet* VariantSet = Variant->GetParent())
1098     Если (ULevelVariantSets* LevelVariantSets = VariantSet->GetParent())
1100       Вызывает GetVariantManager().InitVariantManager(LevelVariantSets)
1102       Если (UBlueprint* Director = GetVariantManager().GetOrCreateDirectorBlueprint(LevelVariantSets))
1104         Вызывает Director->Modify()
1105         Если (UEdGraph* Graph = FBlueprintEditorUtils::CreateNewGraph(Director, FunctionName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass()))
1107           Объявляет — constexpr bool bIsUserCreated = true;
1108           Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(Director, Graph, bIsUserCreated, nullptr)
1110           Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1111           Вызывает Graph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
1113           Если (ensure(EntryNodes.Num() == 1 && EntryNodes[0]))
1115             Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
1117             Объявляет — int32 ExtraFunctionFlags = ( FUNC_BlueprintCallable | FUNC_BlueprintEvent | FUNC_Public );
1118             Вызывает EntryNode->AddExtraFlags(ExtraFunctionFlags)
1120             Записывает в EntryNode->bIsEditable значение true
1121             Записывает в EntryNode->MetaData.Category значение NSLOCTEXT("VariantManagerLibrary", "DefaultCategory", "Director functions")
1122             Записывает в EntryNode->MetaData.bCallInEditor значение false
1124             Записывает в EntryNode->NodeComment значение TEXT("Will be called by the Variant Manager when switching variants.\nThe target pin will receive a reference to the actor to which\nthis function caller is bound.\n\nYou can modify this target pin, either removing it\nor changing its type to another object reference type.\nIf you do, however, in order for a reference to the bound actor to be assigned\nto the pin, the actor must be of a type derived from the pin type.")
1125             Записывает в EntryNode->bCommentBubblePinned значение true
1126             Записывает в EntryNode->bCommentBubbleVisible значение true
1128             Выбор ветви — switch (Signature)
1130               Ветка EVariantFunctionCallerSignature::Static
1132                 Вызывает EntryNode->AddExtraFlags(FUNC_BlueprintPure)
1133                 Вызывает EntryNode->ReconstructNode()
1135                 Выходит из ближайшего цикла или switch — break;
1136               Ветка EVariantFunctionCallerSignature::NoParameters
1138                 Выходит из ближайшего цикла или switch — break;
1139               Ветка EVariantFunctionCallerSignature::OneParameter
1141                 Объявляет — FEdGraphPinType PinType;
1142                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1143                 Записывает в PinType.PinSubCategoryObject значение UObject::StaticClass()
1144                 Вызывает EntryNode->CreateUserDefinedPin(TARGET_PIN_NAME, PinType, EGPD_Output, true)
1146                 Вызывает EntryNode->ReconstructNode()
1148                 Выходит из ближайшего цикла или switch — break;
1149               Ветка EVariantFunctionCallerSignature::OneParameterWithArgs
1152                 Объявляет — FEdGraphPinType PinType;
1153                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1154                 Записывает в PinType.PinSubCategoryObject значение UObject::StaticClass()
1155                 Вызывает EntryNode->CreateUserDefinedPin(TARGET_PIN_NAME, PinType, EGPD_Output, true)
1158                 Объявляет — FEdGraphPinType PinType;
1159                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
1160                 Записывает в PinType.ContainerType значение EPinContainerType::Map
1161                 Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Name
1162                 Объявляет — FEdGraphPinType ValuePinType;
1163                 Записывает в ValuePinType.PinCategory значение UEdGraphSchema_K2::PC_String
1164                 Записывает в PinType.PinValueType значение FEdGraphTerminalType::FromPinType(ValuePinType)
1165                 Вызывает EntryNode->CreateUserDefinedPin(ARGUMENTS_PIN_NAME, PinType, EGPD_Output, true)
1167                 Вызывает EntryNode->ReconstructNode()
1169                 Выходит из ближайшего цикла или switch — break;
1170               Ветка EVariantFunctionCallerSignature::FourParameters
1172                 Объявляет — FEdGraphPinType PinType;
1173                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1174                 Записывает в PinType.PinSubCategoryObject значение UObject::StaticClass()
1175                 Вызывает EntryNode->CreateUserDefinedPin(TARGET_PIN_NAME, PinType, EGPD_Output, true)
1177                 Записывает в PinType.PinSubCategoryObject значение ULevelVariantSets::StaticClass()
1178                 Вызывает EntryNode->CreateUserDefinedPin(LEVEL_VARIANT_SETS_PIN_NAME, PinType, EGPD_Output, true)
1180                 Записывает в PinType.PinSubCategoryObject значение UVariantSet::StaticClass()
1181                 Вызывает EntryNode->CreateUserDefinedPin(VARIANT_SET_PIN_NAME, PinType, EGPD_Output, true)
1183                 Записывает в PinType.PinSubCategoryObject значение UVariant::StaticClass()
1184                 Вызывает EntryNode->CreateUserDefinedPin(VARIANT_PIN_NAME, PinType, EGPD_Output, true)
1186                 Вызывает EntryNode->ReconstructNode()
1188                 Выходит из ближайшего цикла или switch — break;
1189               Ветка EVariantFunctionCallerSignature::FourParametersWithArgs
1192                 Объявляет — FEdGraphPinType PinType;
1193                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1194                 Записывает в PinType.PinSubCategoryObject значение UObject::StaticClass()
1195                 Вызывает EntryNode->CreateUserDefinedPin(TARGET_PIN_NAME, PinType, EGPD_Output, true)
1197                 Записывает в PinType.PinSubCategoryObject значение ULevelVariantSets::StaticClass()
1198                 Вызывает EntryNode->CreateUserDefinedPin(LEVEL_VARIANT_SETS_PIN_NAME, PinType, EGPD_Output, true)
1200                 Записывает в PinType.PinSubCategoryObject значение UVariantSet::StaticClass()
1201                 Вызывает EntryNode->CreateUserDefinedPin(VARIANT_SET_PIN_NAME, PinType, EGPD_Output, true)
1203                 Записывает в PinType.PinSubCategoryObject значение UVariant::StaticClass()
1204                 Вызывает EntryNode->CreateUserDefinedPin(VARIANT_PIN_NAME, PinType, EGPD_Output, true)
1207                 Объявляет — FEdGraphPinType PinType;
1208                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
1209                 Записывает в PinType.ContainerType значение EPinContainerType::Map
1210                 Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Name
1211                 Объявляет — FEdGraphPinType ValuePinType;
1212                 Записывает в ValuePinType.PinCategory значение UEdGraphSchema_K2::PC_String
1213                 Записывает в PinType.PinValueType значение FEdGraphTerminalType::FromPinType(ValuePinType)
1214                 Вызывает EntryNode->CreateUserDefinedPin(ARGUMENTS_PIN_NAME, PinType, EGPD_Output, true)
1217                 Вызывает EntryNode->ReconstructNode()
1219                 Выходит из ближайшего цикла или switch — break;
1223             Вызывает FKismetEditorUtilities::CompileBlueprint(Director, EBlueprintCompileOptions::None, nullptr)
1225             Возвращает AddFunctionCaller(Variant, Actor, FunctionName)
1232 Иначе
1234   Вызывает UE_LOGF(LogVariantManager, Error, "Failed to create a binding for actor '%ls' in variant '%ls' when trying to create a function caller!", *Actor->GetActorLabel(), *Variant->GetDisplayText().ToString())
1237 Возвращает false
```

<a id="sym-202497"></a>

## UVariantManagerBlueprintLibrary::AddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1240 · function

```
bool UVariantManagerBlueprintLibrary::AddFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName)
```

AST · строки 1240–1326

```
1245 Если (Variant == nullptr || Actor == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1247   Вызывает UE_LOGF(LogVariantManager, Error, "Variant, Actor, or FunctionName was not specified!")
1248   Возвращает false
1251 Объявляет — const FString ActorName = Actor->GetName();
1252 Если (UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
1254   Объявляет — TArray<FFunctionCaller>& FunctionCallers = Binding->GetFunctionCallers();
1255   Если (FFunctionCaller* FoundCaller = FunctionCallers.FindByPredicate([&FunctionName](const FFunctionCaller& Caller) { return Caller.FunctionName == FunctionName; }))
1260     Вызывает UE_LOGF(LogVariantManager, Warning, "Function caller '%ls' already exists in variant '%ls' for actor '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1262     Возвращает false
1265   Если (UVariantSet* VariantSet = Variant->GetParent())
1267     Если (ULevelVariantSets* LevelVariantSets = VariantSet->GetParent())
1269       Если (UBlueprint* Blueprint = Cast<UBlueprint>(LevelVariantSets->GetDirectorGeneratedBlueprint()))
1271         Объявляет — UK2Node_FunctionEntry* ThisFunc = nullptr;
1273         Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1274         Перебор — for (UEdGraph* FunctionGraph : Blueprint->FunctionGraphs)
1276           Если (FunctionGraph->GetName() == FunctionName)
1278             Вызывает EntryNodes.Reset()
1279             Вызывает FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryNodes)
1280             Если (EntryNodes.Num() == 1)
1282               Если (UK2Node_FunctionEntry* EntryNode = EntryNodes[0])
1284                 Если (FFunctionCaller::IsValidFunction(EntryNode))
1286                   Записывает в ThisFunc значение EntryNode
1287                   Выходит из ближайшего цикла или switch — break;
1294         Если (ThisFunc)
1296           Объявляет — FFunctionCaller NewCaller;
1297           Записывает в NewCaller.FunctionName значение FunctionName
1298           Вызывает NewCaller.SetFunctionEntry(ThisFunc)
1299           Вызывает Binding->Modify()
1300           Вызывает Binding->AddFunctionCallers({ NewCaller })
1302           Возвращает true
1305         Вызывает UE_LOGF(LogVariantManager, Warning, "Could not find function entry node for function '%ls' in the director blueprint for variant '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString())
1308       Вызывает UE_LOGF(LogVariantManager, Warning, "Function '%ls' does not match any supported signatures for function callers in variant '%ls' for actor '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1310     Иначе
1312       Вызывает UE_LOGF(LogVariantManager, Error, "VariantSet '%ls' does not have a parent LevelVariantSets!", *VariantSet->GetDisplayText().ToString())
1315   Иначе
1317     Вызывает UE_LOGF(LogVariantManager, Error, "Variant '%ls' does not have a parent VariantSet!", *Variant->GetDisplayText().ToString())
1320 Иначе
1322   Вызывает UE_LOGF(LogVariantManager, Warning, "Variant '%ls' does not have a binding for actor '%ls'!", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1325 Возвращает false
```

<a id="sym-202498"></a>

## UVariantManagerBlueprintLibrary::AddFunctionCaller::__anon94d92c190502

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1256 · function

```
UVariantManagerBlueprintLibrary::AddFunctionCaller::__anon94d92c190502(const FFunctionCaller& Caller)
```

Лямбда AST · строки 1256–1258

```
1255 Захват лямбды — [&FunctionName]
1257 Возвращает Caller.FunctionName == FunctionName
```

<a id="sym-202499"></a>

## UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1328 · function

```
bool UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments(UVariant * Variant,AActor * Actor,FName FunctionName,const TMap<FName,FString> & Arguments)
```

AST · строки 1328–1362

```
1334 Если (Variant == nullptr || Actor == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1336   Вызывает UE_LOGF(LogVariantManager, Error, "Variant, Actor, or FunctionName was not specified!")
1337   Возвращает false
1340 Объявляет — const FString ActorName = Actor->GetName();
1341 Если (UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
1343   Объявляет — TArray<FFunctionCaller>& FunctionCallers = Binding->GetFunctionCallers();
1344   Если (FFunctionCaller* FoundCaller = FunctionCallers.FindByPredicate([&FunctionName](const FFunctionCaller& Caller) { return Caller.FunctionName == FunctionName; }))
1349     Вызывает Binding->Modify()
1350     Записывает в FoundCaller->FunctionArguments значение Arguments
1351     Возвращает true
1354   Вызывает UE_LOGF(LogVariantManager, Warning, "Function caller '%ls' not found in variant '%ls' for actor '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1356 Иначе
1358   Вызывает UE_LOGF(LogVariantManager, Warning, "Variant '%ls' does not have a binding for actor '%ls'!", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1361 Возвращает false
```

<a id="sym-202500"></a>

## UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments::__anon94d92c190602

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1345 · function

```
UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments::__anon94d92c190602(const FFunctionCaller& Caller)
```

Лямбда AST · строки 1345–1347

```
1344 Захват лямбды — [&FunctionName]
1346 Возвращает Caller.FunctionName == FunctionName
```

<a id="sym-202501"></a>

## UVariantManagerBlueprintLibrary::RemoveFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1364 · function

```
bool UVariantManagerBlueprintLibrary::RemoveFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName)
```

AST · строки 1364–1397

```
1369 Если (Variant == nullptr || Actor == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1371   Вызывает UE_LOGF(LogVariantManager, Error, "Variant, Actor, or FunctionName was not specified!")
1372   Возвращает false
1375 Объявляет — const FString ActorName = Actor->GetName();
1376 Если (UVariantObjectBinding* Binding = Variant->GetBindingByName(ActorName))
1378   Объявляет — TArray<FFunctionCaller>& FunctionCallers = Binding->GetFunctionCallers();
1379   Если (FFunctionCaller* FoundCaller = FunctionCallers.FindByPredicate([&FunctionName](const FFunctionCaller& Caller) { return Caller.FunctionName == FunctionName; }))
1384     Вызывает Binding->Modify()
1385     Вызывает Binding->RemoveFunctionCallers({ FoundCaller })
1386     Возвращает true
1389   Вызывает UE_LOGF(LogVariantManager, Warning, "Function caller '%ls' not found in variant '%ls' for actor '%ls'!", *FunctionName.ToString(), *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1391 Иначе
1393   Вызывает UE_LOGF(LogVariantManager, Warning, "Variant '%ls' does not have a binding for actor '%ls'!", *Variant->GetDisplayText().ToString(), *Actor->GetActorLabel())
1396 Возвращает false
```

<a id="sym-202502"></a>

## UVariantManagerBlueprintLibrary::RemoveFunctionCaller::__anon94d92c190702

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1380 · function

```
UVariantManagerBlueprintLibrary::RemoveFunctionCaller::__anon94d92c190702(const FFunctionCaller& Caller)
```

Лямбда AST · строки 1380–1382

```
1379 Захват лямбды — [&FunctionName]
1381 Возвращает Caller.FunctionName == FunctionName
```

<a id="sym-202503"></a>

## __anon94d92c190811::IsObjectParam

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1401 · function

```
bool __anon94d92c190811::IsObjectParam(TFieldIterator<FProperty> & It)
```

AST · строки 1401–1433

```
1403 Если (It)
1405   Объявляет — FProperty* Property = *It;
1408   Если (Property->HasAnyPropertyFlags(CPF_Parm))
1411     Если (!Property->HasAnyPropertyFlags(CPF_ReturnParm))
1414       Если (Property->HasAnyPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm))
1417         Возвращает false
1421       Если (Property->IsA(FObjectProperty::StaticClass()))
1423         Если (FObjectProperty* ObjectProp = CastField<FObjectProperty>(Property))
1425           Возвращает true
1432 Возвращает false
```

<a id="sym-202504"></a>

## __anon94d92c190811::IsArgsParam

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1435 · function

```
bool __anon94d92c190811::IsArgsParam(TFieldIterator<FProperty> & It)
```

AST · строки 1435–1467

```
1437 Если (It)
1439   Объявляет — FProperty* Property = *It;
1442   Если (Property->HasAnyPropertyFlags(CPF_Parm))
1445     Если (!Property->HasAnyPropertyFlags(CPF_ReturnParm))
1448       Если (Property->HasAnyPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm))
1451         Возвращает false
1454       Если (FMapProperty* MapProp = CastField<FMapProperty>(Property))
1456         Если (CastField<FNameProperty>(MapProp->KeyProp) && CastField<FStrProperty>(MapProp->ValueProp))
1459           Возвращает true
1466 Возвращает false
```

<a id="sym-202505"></a>

## __anon94d92c190811::IsObjectParamOfClass

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1469 · function

```
bool __anon94d92c190811::IsObjectParamOfClass(TFieldIterator<FProperty> & It,const UClass * Class)
```

AST · строки 1469–1504

```
1471 Если (It && Class)
1473   Объявляет — FProperty* Property = *It;
1476   Если (Property->HasAnyPropertyFlags(CPF_Parm))
1479     Если (!Property->HasAnyPropertyFlags(CPF_ReturnParm))
1482       Если (Property->HasAnyPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm))
1485         Возвращает false
1489       Если (Property->IsA(FObjectProperty::StaticClass()))
1491         Если (FObjectProperty* ObjectProp = CastField<FObjectProperty>(Property))
1493           Если (ObjectProp->PropertyClass == Class)
1495             Возвращает true
1503 Возвращает false
```

<a id="sym-202506"></a>

## UVariantManagerBlueprintLibrary::CheckTheFunctionSignature

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerBlueprintLibrary.cpp, строка 1507 · function

```
bool UVariantManagerBlueprintLibrary::CheckTheFunctionSignature(UVariant * Variant,AActor * BoundActor,FName FunctionName,EVariantFunctionCallerSignature Signature)
```

AST · строки 1507–1633

```
1509 Если (Variant == nullptr || FunctionName.IsNone() || !FunctionName.IsValid())
1511   Вызывает UE_LOGF(LogVariantManager, Error, "Variant or FunctionName was not specified!")
1512   Возвращает false
1515 Если (UVariantSet* VariantSet = Variant->GetParent())
1517   Если (ULevelVariantSets* LevelVariantSets = VariantSet->GetParent())
1519     Если (UObject* DirectorInstance = LevelVariantSets->GetDirectorGeneratedClass())
1521       Если (UFunction* Function = DirectorInstance->FindFunction(FunctionName))
1523         Выбор ветви — switch (Signature)
1525           Ветка EVariantFunctionCallerSignature::Static
1526             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 0)
1529               Возвращает true
1531             Выходит из ближайшего цикла или switch — break;
1532           Ветка EVariantFunctionCallerSignature::NoParameters
1533             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 0)
1537               Возвращает true
1539             Выходит из ближайшего цикла или switch — break;
1540           Ветка EVariantFunctionCallerSignature::OneParameter
1541             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 1)
1545               Объявляет — TFieldIterator<FProperty> It(Function);
1547               Если (IsObjectParam(It))
1549                 Возвращает true
1552               Возвращает false
1554             Выходит из ближайшего цикла или switch — break;
1555           Ветка EVariantFunctionCallerSignature::OneParameterWithArgs
1556             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 2)
1560               Объявляет — TFieldIterator<FProperty> It(Function);
1562               Если (IsObjectParam(It))
1564                 Операция — ++It
1565                 Если (IsArgsParam(It))
1567                   Возвращает true
1571             Выходит из ближайшего цикла или switch — break;
1572           Ветка EVariantFunctionCallerSignature::FourParameters
1573             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 4)
1577               Объявляет — TFieldIterator<FProperty> It(Function);
1579               Если (IsObjectParam(It))
1581                 Операция — ++It
1582                 Если (IsObjectParamOfClass(It, ULevelVariantSets::StaticClass()))
1584                   Операция — ++It
1585                   Если (IsObjectParamOfClass(It, UVariantSet::StaticClass()))
1587                     Операция — ++It
1588                     Если (IsObjectParamOfClass(It, UVariant::StaticClass()))
1590                       Возвращает true
1596             Выходит из ближайшего цикла или switch — break;
1597           Ветка EVariantFunctionCallerSignature::FourParametersWithArgs
1598             Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !Function->HasAnyFunctionFlags(FUNC_BlueprintPure) && Function->NumParms == 5)
1602               Объявляет — TFieldIterator<FProperty> It(Function);
1604               Если (IsObjectParam(It))
1606                 Операция — ++It
1607                 Если (IsObjectParamOfClass(It, ULevelVariantSets::StaticClass()))
1609                   Операция — ++It
1610                   Если (IsObjectParamOfClass(It, UVariantSet::StaticClass()))
1612                     Операция — ++It
1613                     Если (IsObjectParamOfClass(It, UVariant::StaticClass()))
1615                       Операция — ++It
1616                       Если (IsArgsParam(It))
1618                         Возвращает true
1625             Выходит из ближайшего цикла или switch — break;
1632 Возвращает false
```

<a id="sym-202507"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 15 · function

```
void FVariantManagerClipboard::Push(UVariant * Variant)
```

AST · строки 15–18

```
17 Вызывает StoredVariants.Add(TStrongObjectPtr<UVariant>(Variant))
```

<a id="sym-202508"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 19 · function

```
void FVariantManagerClipboard::Push(UVariantSet * VariantSet)
```

AST · строки 19–22

```
21 Вызывает StoredVariantSets.Add(TStrongObjectPtr<UVariantSet>(VariantSet))
```

<a id="sym-202509"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 23 · function

```
void FVariantManagerClipboard::Push(UVariantObjectBinding * ObjectBinding)
```

AST · строки 23–26

```
25 Вызывает StoredObjectBindings.Add(TStrongObjectPtr<UVariantObjectBinding>(ObjectBinding))
```

<a id="sym-202510"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 27 · function

```
void FVariantManagerClipboard::Push(const TArray<UVariant * > & Variants)
```

AST · строки 27–34

```
29 Вызывает StoredVariants.Reserve(Variants.Num())
30 Перебор — for (UVariant* Variant : Variants)
32   Вызывает Push(Variant)
```

<a id="sym-202511"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 35 · function

```
void FVariantManagerClipboard::Push(const TArray<UVariantSet * > & VariantSets)
```

AST · строки 35–42

```
37 Вызывает StoredVariantSets.Reserve(VariantSets.Num())
38 Перебор — for (UVariantSet* VariantSet : VariantSets)
40   Вызывает Push(VariantSet)
```

<a id="sym-202512"></a>

## FVariantManagerClipboard::Push

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 43 · function

```
void FVariantManagerClipboard::Push(const TArray<UVariantObjectBinding * > & ObjectBindings)
```

AST · строки 43–50

```
45 Вызывает StoredObjectBindings.Reserve(ObjectBindings.Num())
46 Перебор — for (UVariantObjectBinding* ObjectBinding : ObjectBindings)
48   Вызывает Push(ObjectBinding)
```

<a id="sym-202513"></a>

## FVariantManagerClipboard::GetVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 51 · function

```
const TArray<TStrongObjectPtr<UVariant>> & FVariantManagerClipboard::GetVariants()
```

Границы Ctags · строки 51–54

```
53 Возвращает StoredVariants
```

<a id="sym-202514"></a>

## FVariantManagerClipboard::GetVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 55 · function

```
const TArray<TStrongObjectPtr<UVariantSet>> & FVariantManagerClipboard::GetVariantSets()
```

Границы Ctags · строки 55–58

```
57 Возвращает StoredVariantSets
```

<a id="sym-202515"></a>

## FVariantManagerClipboard::GetObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 59 · function

```
const TArray<TStrongObjectPtr<UVariantObjectBinding>> & FVariantManagerClipboard::GetObjectBindings()
```

Границы Ctags · строки 59–62

```
61 Возвращает StoredObjectBindings
```

<a id="sym-202516"></a>

## FVariantManagerClipboard::EmptyVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 63 · function

```
void FVariantManagerClipboard::EmptyVariants()
```

Передаёт управление StoredVariants.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает StoredVariants.Empty()
```

<a id="sym-202517"></a>

## FVariantManagerClipboard::EmptyVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 67 · function

```
void FVariantManagerClipboard::EmptyVariantSets()
```

Передаёт управление StoredVariantSets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает StoredVariantSets.Empty()
```

<a id="sym-202518"></a>

## FVariantManagerClipboard::EmptyObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 71 · function

```
void FVariantManagerClipboard::EmptyObjectBindings()
```

Передаёт управление StoredObjectBindings.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает StoredObjectBindings.Empty()
```

<a id="sym-202519"></a>

## FVariantManagerClipboard::Empty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerClipboard.h, строка 75 · function

```
void FVariantManagerClipboard::Empty()
```

AST · строки 75–80

```
77 Вызывает EmptyVariants()
78 Вызывает EmptyVariantSets()
79 Вызывает EmptyObjectBindings()
```

<a id="sym-202520"></a>

## FVariantManagerDragDropOp::New

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerDragDropOp.cpp, строка 9 · function

```
TSharedRef<FVariantManagerDragDropOp> FVariantManagerDragDropOp::New(TArray<TSharedRef<FVariantManagerDisplayNode>> & InDraggedNodes)
```

AST · строки 9–17

```
11 Объявляет — TSharedRef<FVariantManagerDragDropOp> NewOp = MakeShareable(new FVariantManagerDragDropOp);
13 Записывает в NewOp->DraggedNodes значение InDraggedNodes
14 Вызывает NewOp->Construct()
16 Возвращает NewOp
```

<a id="sym-202521"></a>

## FVariantManagerDragDropOp::GetDraggedNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerDragDropOp.cpp, строка 19 · function

```
TArray<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerDragDropOp::GetDraggedNodes()
```

Границы Ctags · строки 19–22

```
21 Возвращает DraggedNodes
```

<a id="sym-202522"></a>

## FVariantManagerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerDragDropOp.h, строка 14 · prototype

```
FVariantManagerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVariantManagerDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-202523"></a>

## FVariantManagerDragDropOp::GetDraggedNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerDragDropOp.h, строка 18 · prototype

```
TArray<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerDragDropOp::GetDraggedNodes()
```

[Разбор связанной реализации](symbols-0203.md#sym-202521)

<a id="sym-202524"></a>

## FVariantManagerDragDropOp::FVariantManagerDragDropOp

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerDragDropOp.h, строка 23 · function

```
FVariantManagerDragDropOp::FVariantManagerDragDropOp()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-202525"></a>

## FVariantManagerEditorCommands::FVariantManagerEditorCommands

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerEditorCommands.cpp, строка 8 · function

```
FVariantManagerEditorCommands::FVariantManagerEditorCommands()
```

AST · строки 8–11

```
9 Инициализирует — : TCommands<FVariantManagerEditorCommands>("FVariantManagerEditorCommands", LOCTEXT("VariantManagerEditor", "Variant Manager Editor"), NAME_None, "VariantManagerEditorStyle")
10 Пустое тело функции.
```

<a id="sym-202526"></a>

## FVariantManagerEditorCommands::RegisterCommands

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerEditorCommands.cpp, строка 13 · function

```
void FVariantManagerEditorCommands::RegisterCommands()
```

AST · строки 13–33

```
15 Вызывает UI_COMMAND(CreateVariantManagerCommand, "Add Variant Manager", "Create a new variant manager asset, and place an instance of it in this level", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(AddVariantSetCommand, "Create new Variant Set", "Creates a new variant set at the bottom of the list", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(AddSelectedActorsCommand, "Add selected actors", "Creates a new variant set at the bottom of the list", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(SwitchOnSelectedVariantCommand, "Switch on", "Applies a single variant's values to all its captured properties", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(CreateThumbnailCommand, "Set from viewport", "Sets the thumbnail to what is currently shown on the viewport", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(SelectThumbnailAssetCommand, "Set from asset...", "Use an asset to serve as the thumbnail", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(LoadThumbnailCommand, "Set from file", "Load an image to serve as the thumbnail", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ClearThumbnailCommand, "Clear", "Resets the thumbnail to default", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(AddPropertyCaptures, "Add properties", "Capture new properties from the selected actors to this variant", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(AddFunction, "Add function caller", "Add a function caller to execute blueprint code or trigger events when this variant is switched on", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(RebindActorDisabled, "Rebind to other Actor", "Actors can only be rebound one at a time!", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(RebindToSelected, "Bind selected", "Rebind to the first selected actor", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(RemoveActorBindings, "Remove", "Remove the actor binding from its variant", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ApplyProperty, "Apply recorded value", "Applies the recorded value of this property to the bound actor", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(RecordProperty, "Record current value", "Updates the recorded value with the current value of this property in the bound actor", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(RemoveCapture, "Remove capture", "Stop tracking this property", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(CallFunction, "Call", "Call this director function", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(RemoveFunction, "Remove function caller", "Remove this function caller", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-202527"></a>

## FVariantManagerEditorCommands::FVariantManagerEditorCommands

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerEditorCommands.h, строка 14 · prototype

```
FVariantManagerEditorCommands::FVariantManagerEditorCommands()
```

[Разбор связанной реализации](symbols-0203.md#sym-202525)

Комментарий исходника

```
Default constructor.
```

<a id="sym-202528"></a>

## FVariantManagerEditorCommands::RegisterCommands

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerEditorCommands.h, строка 17 · prototype

```
void FVariantManagerEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0203.md#sym-202526)

Комментарий исходника

```
Initialize commands
```

<a id="sym-202529"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVariantManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-202530"></a>

## FVariantManagerModule::StartupModule

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 23 · function

```
void FVariantManagerModule::StartupModule()
```

AST · строки 23–46

```
25 Вызывает FVariantManagerEditorCommands::Register()
27 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
31 Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = FModuleManager::LoadModuleChecked<IVariantManagerContentEditorModule>(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME);
32 Объявляет — FOnLevelVariantSetsEditor LevelVariantSetsEditorDelegate = FOnLevelVariantSetsEditor::CreateStatic( FVariantManagerModule::OnLevelVariantSetsEditor );
33 Вызывает ContentEditorModule.RegisterOnLevelVariantSetsDelegate( LevelVariantSetsEditorDelegate )
39 Записывает в OnTabManagerChangedSubscription значение LevelEditorModule.OnTabManagerChanged().AddLambda([ &LevelEditorModule ]() { RegisterTabSpawner( LevelEditorModule.GetLevelEditorTabManager() ); })
45 Вызывает FVariantManagerUtils::RegisterForHotReload()
```

<a id="sym-202531"></a>

## FVariantManagerModule::StartupModule::__anonf4a83af50102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 40 · function

```
FVariantManagerModule::StartupModule::__anonf4a83af50102()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [ &LevelEditorModule ]
41 Вызывает RegisterTabSpawner( LevelEditorModule.GetLevelEditorTabManager() )
```

<a id="sym-202532"></a>

## FVariantManagerModule::ShutdownModule

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 48 · function

```
void FVariantManagerModule::ShutdownModule()
```

AST · строки 48–61

```
50 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
51 Вызывает LevelEditorModule.OnTabManagerChanged().Remove(OnTabManagerChangedSubscription)
53 Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = FModuleManager::LoadModuleChecked<IVariantManagerContentEditorModule>(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME);
54 Вызывает ContentEditorModule.UnregisterOnLevelVariantSetsDelegate()
56 Вызывает UnregisterTabSpawner( LevelEditorModule.GetLevelEditorTabManager() )
58 Вызывает FVariantManagerUtils::UnregisterForHotReload()
60 Вызывает FVariantManagerEditorCommands::Unregister()
```

<a id="sym-202533"></a>

## FVariantManagerModule::CreateVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 63 · function

```
TSharedRef<FVariantManager> FVariantManagerModule::CreateVariantManager(ULevelVariantSets * InLevelVariantSets)
```

AST · строки 63–69

```
65 Объявляет — TSharedRef<FVariantManager> VariantManager = MakeShareable(new FVariantManager);
66 Вызывает VariantManager->InitVariantManager(InLevelVariantSets)
68 Возвращает VariantManager
```

<a id="sym-202534"></a>

## FVariantManagerModule::RegisterTabSpawner

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 71 · function

```
void FVariantManagerModule::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager)
```

AST · строки 71–89

```
73 Если ( !TabManager )
75   Завершает вызов без значения
78 Если ( TabManager->HasTabSpawner( FLevelVariantSetsEditorToolkit::GetVariantManagerTabID() ) )
80   Вызывает UnregisterTabSpawner( TabManager )
83 Объявляет — const FName VariantManagerStyleSetName = FVariantManagerStyle::Get().GetStyleSetName();
85 Вызывает TabManager->RegisterTabSpawner( FLevelVariantSetsEditorToolkit::GetVariantManagerTabID(), FOnSpawnTab::CreateStatic( &FVariantManagerModule::HandleTabManagerSpawnTab ) ) .SetDisplayName( LOCTEXT("VariantManagerMainTab", "Variant Manager") ) .SetGroup( WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory() ) .SetIcon( FSlateIcon(VariantManagerStyleSetName, "VariantManager.Icon.Small") )
```

<a id="sym-202535"></a>

## FVariantManagerModule::UnregisterTabSpawner

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 91 · function

```
void FVariantManagerModule::UnregisterTabSpawner(const TSharedPtr<FTabManager> & TabManager)
```

AST · строки 91–99

```
93 Если ( !TabManager )
95   Завершает вызов без значения
98 Вызывает TabManager->UnregisterTabSpawner( FLevelVariantSetsEditorToolkit::GetVariantManagerTabID() )
```

<a id="sym-202536"></a>

## FVariantManagerModule::HandleTabManagerSpawnTab

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 101 · function

```
TSharedRef<SDockTab> FVariantManagerModule::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 101–108

```
103 Возвращает SNew(SDockTab) .Label(LOCTEXT("VariantManagerMainTitle", "Variant Manager")) .TabColorScale( FLevelVariantSetsEditorToolkit::GetWorldCentricTabColorScaleStatic() ) .ContentPadding(FMargin(0)) .TabRole(ETabRole::PanelTab)
```

<a id="sym-202537"></a>

## FVariantManagerModule::OnLevelVariantSetsEditor

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 110 · function

```
void FVariantManagerModule::OnLevelVariantSetsEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & EditWithinLevelEditor,class ULevelVariantSets * LevelVariantSets)
```

AST · строки 110–114

```
112 Объявляет — TSharedRef<FLevelVariantSetsEditorToolkit> Toolkit = MakeShareable(new FLevelVariantSetsEditorToolkit());
113 Вызывает Toolkit->Initialize(Mode, EditWithinLevelEditor, LevelVariantSets)
```

<a id="sym-202538"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerModule.cpp, строка 120 · prototype

```
IMPLEMENT_MODULE(FVariantManagerModule,VariantManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-202539"></a>

## FVariantManagerNodeTree::Empty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 12 · function

```
void FVariantManagerNodeTree::Empty()
```

AST · строки 12–17

```
14 Вызывает RootNodes.Empty()
15 Вызывает FilteredNodes.Empty()
16 Записывает в HoveredNode значение nullptr
```

<a id="sym-202540"></a>

## FVariantManagerNodeTree::Update

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 19 · function

```
void FVariantManagerNodeTree::Update()
```

AST · строки 19–48

```
21 Записывает в HoveredNode значение nullptr
23 Вызывает Empty()
25 Объявляет — TArray<TSharedRef<FVariantManagerVariantSetNode>> VariantSetNodes;
28 Объявляет — const TArray<UVariantSet*>& VariantSets = VariantManager.GetCurrentLevelVariantSets()->GetVariantSets();
29 Перебор — for (UVariantSet* VariantSet : VariantSets)
31   Объявляет — TSharedRef<FVariantManagerVariantSetNode> NewVarSetNode = MakeShareable(new FVariantManagerVariantSetNode(*VariantSet, nullptr, SharedThis(this)));
33   Перебор — for (UVariant* Variant : VariantSet->GetVariants())
35     Объявляет — TSharedRef<FVariantManagerVariantNode> NewVarNode = MakeShareable(new FVariantManagerVariantNode(*Variant, NewVarSetNode, SharedThis(this)));
37     Вызывает NewVarSetNode->AddChild(NewVarNode)
38     Вызывает NewVarNode->SetParent(NewVarSetNode)
41   Вызывает VariantSetNodes.Add(NewVarSetNode)
44 Вызывает RootNodes.Append(VariantSetNodes)
47 Вызывает FilterNodes( FilterString )
```

<a id="sym-202541"></a>

## FVariantManagerNodeTree::GetRootNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 50 · function

```
const TArray<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerNodeTree::GetRootNodes() const
```

Границы Ctags · строки 50–53

```
52 Возвращает RootNodes
```

<a id="sym-202542"></a>

## FVariantManagerNodeTree::IsNodeFiltered

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 55 · function

```
bool FVariantManagerNodeTree::IsNodeFiltered(const TSharedRef<const FVariantManagerDisplayNode> Node) const
```

Возвращает результат FilteredNodes.Contains с аргументами  Node . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FilteredNodes.Contains( Node )
```

<a id="sym-202543"></a>

## AddChildNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 60 · function

```
void AddChildNodes(const TSharedRef<FVariantManagerDisplayNode> & StartNode,TSet<TSharedRef<const FVariantManagerDisplayNode>> & OutFilteredNodes)
```

AST · строки 60–68

```
62 Вызывает OutFilteredNodes.Add(StartNode)
64 Перебор — for (TSharedRef<FVariantManagerDisplayNode> ChildNode : StartNode->GetChildNodes())
66   Вызывает AddChildNodes(ChildNode, OutFilteredNodes)
```

<a id="sym-202544"></a>

## AddFilteredNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 70 · function

```
void AddFilteredNode(const TSharedRef<FVariantManagerDisplayNode> & StartNode,TSet<TSharedRef<const FVariantManagerDisplayNode>> & OutFilteredNodes)
```

Передаёт управление AddChildNodes с аргументами StartNode, OutFilteredNodes. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает AddChildNodes(StartNode, OutFilteredNodes)
```

<a id="sym-202545"></a>

## AddParentNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 75 · function

```
void AddParentNodes(const TSharedRef<FVariantManagerDisplayNode> & StartNode,TSet<TSharedRef<const FVariantManagerDisplayNode>> & OutFilteredNodes)
```

AST · строки 75–83

```
77 Объявляет — TSharedPtr<FVariantManagerDisplayNode> ParentNode = StartNode->GetParent();
78 Если (ParentNode.IsValid())
80   Вызывает OutFilteredNodes.Add(ParentNode.ToSharedRef())
81   Вызывает AddParentNodes(ParentNode.ToSharedRef(), OutFilteredNodes)
```

<a id="sym-202546"></a>

## FilterNodesRecursive

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 93 · function

```
bool FilterNodesRecursive(FVariantManager & VariantManager,const TSharedRef<FVariantManagerDisplayNode> & StartNode,const TArray<FString> & FilterStrings,TSet<TSharedRef<const FVariantManagerDisplayNode>> & OutFilteredNodes)
```

AST · строки 93–136

```
96 Объявляет — bool bPassedTextFilter = true;
99 Перебор — for (const FString& String : FilterStrings)
101   Если (!StartNode->GetDisplayName().ToString().Contains(String))
103     Записывает в bPassedTextFilter значение false
104     Выходит из ближайшего цикла или switch — break;
109 Объявляет — bool bInFilter = false;
111 Если (bPassedTextFilter)
114   Вызывает AddFilteredNode(StartNode, OutFilteredNodes)
116   Записывает в bInFilter значение true
120 Объявляет — const TArray<TSharedRef<FVariantManagerDisplayNode>>& ChildNodes = StartNode->GetChildNodes();
122 Перебор — for (const auto& Node : ChildNodes)
125   Обновляет bPassedTextFilter операцией |= с FilterNodesRecursive(VariantManager, Node, FilterStrings, OutFilteredNodes)
127   Если (bPassedTextFilter && !bInFilter)
129     Вызывает AddParentNodes(Node, OutFilteredNodes)
131     Записывает в bInFilter значение true
135 Возвращает bPassedTextFilter
```

<a id="sym-202547"></a>

## FVariantManagerNodeTree::FilterNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 138 · function

```
void FVariantManagerNodeTree::FilterNodes(const FString & InFilter)
```

AST · строки 138–163

```
140 Вызывает FilteredNodes.Empty()
142 Если (InFilter.IsEmpty())
145   Вызывает FilterString.Empty()
147 Иначе
150   Объявляет — TArray<FString> FilterStrings;
152   Записывает в FilterString значение InFilter
154   Вызывает FilterString.TrimStartAndEndInline()
155   Вызывает FilterString.ParseIntoArray(FilterStrings, TEXT(" "), true /*bCullEmpty*/)
157   Цикл — for (auto It = RootNodes.CreateIterator(); It; ++It)
160     Вызывает FilterNodesRecursive(VariantManager, *It, FilterStrings, FilteredNodes)
```

<a id="sym-202548"></a>

## FVariantManagerNodeTree::SetHoveredNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 165 · function

```
void FVariantManagerNodeTree::SetHoveredNode(const TSharedPtr<FVariantManagerDisplayNode> & InHoveredNode)
```

AST · строки 165–171

```
167 Если (InHoveredNode != HoveredNode)
169   Записывает в HoveredNode значение InHoveredNode
```

<a id="sym-202549"></a>

## FVariantManagerNodeTree::GetHoveredNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.cpp, строка 173 · function

```
const TSharedPtr<FVariantManagerDisplayNode> & FVariantManagerNodeTree::GetHoveredNode() const
```

Границы Ctags · строки 173–176

```
175 Возвращает HoveredNode
```

<a id="sym-202550"></a>

## FVariantManagerNodeTree::DECLARE_MULTICAST_DELEGATE

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 19 · prototype

```
FVariantManagerNodeTree::DECLARE_MULTICAST_DELEGATE(FOnUpdated)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-202551"></a>

## FVariantManagerNodeTree::FVariantManagerNodeTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 21 · function

```
FVariantManagerNodeTree::FVariantManagerNodeTree(class FVariantManager & InVariantManager)
```

AST · строки 21–23

```
22 Инициализирует — : VariantManager( InVariantManager )
23 Пустое тело функции.
```

<a id="sym-202552"></a>

## FVariantManagerNodeTree::Empty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 25 · prototype

```
void FVariantManagerNodeTree::Empty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202539)

<a id="sym-202553"></a>

## FVariantManagerNodeTree::Update

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 29 · prototype

```
void FVariantManagerNodeTree::Update()
```

[Разбор связанной реализации](symbols-0203.md#sym-202540)

Комментарий исходника

```
Creates display nodes for all variant sets and variants that pass the filter
and adds them to RootNodes. Doesn't update anything else
```

<a id="sym-202554"></a>

## FVariantManagerNodeTree::GetRootNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 30 · prototype

```
const TArray<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerNodeTree::GetRootNodes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202541)

<a id="sym-202555"></a>

## FVariantManagerNodeTree::HasActiveFilter

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 32 · function

```
bool FVariantManagerNodeTree::HasActiveFilter() const
```

AST · строки 32–32

```
32 Возвращает !FilterString.IsEmpty()
```

<a id="sym-202556"></a>

## FVariantManagerNodeTree::IsNodeFiltered

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 33 · prototype

```
bool FVariantManagerNodeTree::IsNodeFiltered(const TSharedRef<const FVariantManagerDisplayNode> Node) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202542)

<a id="sym-202557"></a>

## FVariantManagerNodeTree::FilterNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 34 · prototype

```
void FVariantManagerNodeTree::FilterNodes(const FString & InFilter)
```

[Разбор связанной реализации](symbols-0203.md#sym-202547)

<a id="sym-202558"></a>

## FVariantManagerNodeTree::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 36 · function

```
FVariantManager & FVariantManagerNodeTree::GetVariantManager()
```

Границы Ctags · строки 36–36

```
36 Возвращает VariantManager
```

<a id="sym-202559"></a>

## FVariantManagerNodeTree::SetHoveredNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 38 · prototype

```
void FVariantManagerNodeTree::SetHoveredNode(const TSharedPtr<FVariantManagerDisplayNode> & InHoveredNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202548)

<a id="sym-202560"></a>

## FVariantManagerNodeTree::GetHoveredNode

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerNodeTree.h, строка 39 · prototype

```
const TSharedPtr<FVariantManagerDisplayNode> & FVariantManagerNodeTree::GetHoveredNode() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202549)

<a id="sym-202561"></a>

## FPropertyCaptureHelper::FPropertyCaptureHelper

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 17 · prototype

```
FPropertyCaptureHelper::FPropertyCaptureHelper(const TArray<UObject * > & InObject,EPropertyValueCategory CategoriesToCapture,FString InTargetPropertyPath=FString (),bool bCaptureAllArrayIndices=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202568)

<a id="sym-202562"></a>

## FPropertyCaptureHelper::CaptureProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 20 · prototype

```
TArray<TSharedPtr<FCapturableProperty>> & FPropertyCaptureHelper::CaptureProperties()
```

[Разбор связанной реализации](symbols-0203.md#sym-202575)

Комментарий исходника

```
Captures properties that fit set categories from the given objects (both set in constructor)
```

<a id="sym-202563"></a>

## FPropertyCaptureHelper::CaptureActorExceptionProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 24 · prototype

```
void FPropertyCaptureHelper::CaptureActorExceptionProperties(const AActor * Actor,FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames)
```

[Разбор связанной реализации](symbols-0203.md#sym-202569)

<a id="sym-202564"></a>

## FPropertyCaptureHelper::CaptureComponentExceptionProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 25 · prototype

```
void FPropertyCaptureHelper::CaptureComponentExceptionProperties(const UActorComponent * Component,FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames)
```

[Разбор связанной реализации](symbols-0203.md#sym-202570)

<a id="sym-202565"></a>

## FPropertyCaptureHelper::CanCaptureProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 27 · prototype

```
bool FPropertyCaptureHelper::CanCaptureProperty(const UStruct * ContainerClass,const FProperty * Property,FName & OutSetterFunctionName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202572)

<a id="sym-202566"></a>

## FPropertyCaptureHelper::CaptureProp

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 28 · prototype

```
void FPropertyCaptureHelper::CaptureProp(FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames,FName PropertySetterName=FName (),EPropertyValueCategory InCaptureType=EPropertyValueCategory::Generic)
```

[Разбор связанной реализации](symbols-0203.md#sym-202573)

<a id="sym-202567"></a>

## FPropertyCaptureHelper::GetAllPropertyPathsRecursive

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 30 · prototype

```
void FPropertyCaptureHelper::GetAllPropertyPathsRecursive(const void * ValuePtr,const UStruct * PropertySource,FPropertyPath PropertyPath,FString PrettyPathString,TArray<FString> ComponentNames)
```

[Разбор связанной реализации](symbols-0203.md#sym-202574)

<a id="sym-202568"></a>

## FPropertyCaptureHelper::FPropertyCaptureHelper

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 63 · function

```
FPropertyCaptureHelper::FPropertyCaptureHelper(const TArray<UObject * > & InObjects,EPropertyValueCategory InCategoriesToCapture,FString InTargetPropertyPath,bool bInCaptureAllArrayIndices)
```

AST · строки 63–76

```
64 Инициализирует — : TargetPropertyPath(InTargetPropertyPath) , bCaptureAllArrayIndices(bInCaptureAllArrayIndices) , CategoriesToCapture(InCategoriesToCapture) , TargetObjects(InObjects)
70 Записывает в bJustRootComponent значение !EnumHasAnyFlags(InCategoriesToCapture, EPropertyValueCategory::Generic)
72 Объявляет — const TCHAR* Delimiter = PATH_DELIMITER;
74 Вызывает SegmentedTargetPropertyPath.Empty()
75 Вызывает TargetPropertyPath.ParseIntoArray(SegmentedTargetPropertyPath, &Delimiter, 1, true)
```

<a id="sym-202569"></a>

## FPropertyCaptureHelper::CaptureActorExceptionProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 78 · function

```
void FPropertyCaptureHelper::CaptureActorExceptionProperties(const AActor * Actor,FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames)
```

AST · строки 78–100

```
80 Если ( CapturedPaths.Contains( PrettyPathString ) )
82   Завершает вызов без значения
85 Объявляет — const ASwitchActor* SwitchActor = Cast<const ASwitchActor>( Actor );
86 Если ( SwitchActor && (TargetPropertyPath.IsEmpty() || TargetPropertyPath == SWITCH_ACTOR_SELECTED_OPTION_NAME ) && EnumHasAnyFlags( CategoriesToCapture, EPropertyValueCategory::Option ) )
90   Объявляет — FString DisplayString = PrettyPathString + SWITCH_ACTOR_SELECTED_OPTION_NAME;
93   Объявляет — const bool bChecked = false;
96   Объявляет — TSharedPtr<FCapturableProperty> NewCapture = MakeShared<FCapturableProperty>( DisplayString, PropertyPath, ComponentNames, bChecked, FName(), EPropertyValueCategory::Option );
97   Вызывает CapturedPropertyPaths.Add( NewCapture )
98   Вызывает CapturedPaths.Add( PrettyPathString )
```

<a id="sym-202570"></a>

## FPropertyCaptureHelper::CaptureComponentExceptionProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 102 · function

```
void FPropertyCaptureHelper::CaptureComponentExceptionProperties(const UActorComponent * Component,FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames)
```

AST · строки 102–204

```
104 Если (const UMeshComponent* ComponentAsMeshComponent = Cast<const UMeshComponent>(Component))
106   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::Material))
108     Объявляет — int32 NumMats = ComponentAsMeshComponent->GetNumMaterials();
109     Объявляет — const static FString MatString = FString(TEXT("Material["));
111     Объявляет — FArrayProperty* OverrideMatsProp = FVariantManagerUtils::GetOverrideMaterialsProperty();
112     Вызывает PropertyPath.AddProperty(FPropertyInfo(OverrideMatsProp))
114     Объявляет — FPropertyInfo LeafInfo(OverrideMatsProp->Inner);
116     Цикл — for (int32 Index = 0; Index < NumMats; Index++)
118       Объявляет — FString DisplayString = PrettyPathString + MatString + FString::FromInt(Index) + FString(TEXT("]"));
120       Записывает в LeafInfo.ArrayIndex значение Index
121       Вызывает PropertyPath.AddProperty(LeafInfo)
122       Вызывает ComponentNames.Add(FString())
123       Вызывает ComponentNames.Add(FString())
124       Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(), EPropertyValueCategory::Material)
125       Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
126       Вызывает ComponentNames.Pop()
127       Вызывает ComponentNames.Pop()
130     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
134 Если (const USceneComponent* ComponentAsSceneComponent = Cast<const USceneComponent>(Component))
136   Объявляет — FString DisplayString;
138   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::RelativeLocation))
140     Объявляет — FStructProperty* RelativeLocationProp = FVariantManagerUtils::GetRelativeLocationProperty();
142     Вызывает PropertyPath.AddProperty(FPropertyInfo(RelativeLocationProp))
143     Вызывает ComponentNames.Add(FString())
144     Записывает в DisplayString значение PrettyPathString + FString(TEXT("Relative Location"))
145     Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(TEXT("SetRelativeLocation")), EPropertyValueCategory::RelativeLocation)
146     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
147     Вызывает ComponentNames.Pop()
150   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::RelativeRotation))
152     Объявляет — FStructProperty* RelativeRotationProp = FVariantManagerUtils::GetRelativeRotationProperty();
154     Вызывает PropertyPath.AddProperty(FPropertyInfo(RelativeRotationProp))
155     Вызывает ComponentNames.Add(FString())
156     Записывает в DisplayString значение PrettyPathString + FString(TEXT("Relative Rotation"))
157     Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(TEXT("SetRelativeRotation")), EPropertyValueCategory::RelativeRotation)
158     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
159     Вызывает ComponentNames.Pop()
162   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::RelativeScale3D))
164     Объявляет — FStructProperty* RelativeScale3DProp = FVariantManagerUtils::GetRelativeScale3DProperty();
166     Вызывает PropertyPath.AddProperty(FPropertyInfo(RelativeScale3DProp))
167     Вызывает ComponentNames.Add(FString())
169     Записывает в DisplayString значение PrettyPathString + FString(TEXT("Relative Scale 3D"))
170     Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(TEXT("SetRelativeScale3D")), EPropertyValueCategory::RelativeScale3D)
171     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
172     Вызывает ComponentNames.Pop()
175   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::Visibility))
177     Объявляет — FBoolProperty* VisibilityProp = FVariantManagerUtils::GetVisibilityProperty();
179     Вызывает PropertyPath.AddProperty(FPropertyInfo(VisibilityProp))
180     Вызывает ComponentNames.Add(FString())
181     Записывает в DisplayString значение PrettyPathString + FString(TEXT("Visible"))
182     Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(TEXT("SetVisibility")), EPropertyValueCategory::Visibility)
183     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
184     Вызывает ComponentNames.Pop()
188 Если (const ULightComponent* ComponentAsLightComponent = Cast<const ULightComponent>(Component))
190   Объявляет — FString DisplayString;
192   Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::Color))
194     Объявляет — FStructProperty* LightColorProp = FVariantManagerUtils::GetLightColorProperty();
196     Вызывает PropertyPath.AddProperty(FPropertyInfo(LightColorProp))
197     Вызывает ComponentNames.Add(FString())
198     Записывает в DisplayString значение PrettyPathString + FString(TEXT("Light Color"))
199     Вызывает CaptureProp(PropertyPath, DisplayString, ComponentNames, FName(TEXT("SetLightColor")), EPropertyValueCategory::Color)
200     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
201     Вызывает ComponentNames.Pop()
```

<a id="sym-202571"></a>

## IsHiddenFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 206 · function

```
bool IsHiddenFunction(const UStruct * PropertyStructure,const FString & FunctionName)
```

AST · строки 206–217

```
208 Объявляет — static const FName HideFunctionsName(TEXT("HideFunctions"));
210 Объявляет — TArray<FString> HideFunctions;
211 Если (const UClass* Class = Cast<const UClass>(PropertyStructure))
213   Вызывает Class->GetHideFunctions(HideFunctions)
216 Возвращает HideFunctions.Contains(FunctionName)
```

<a id="sym-202572"></a>

## FPropertyCaptureHelper::CanCaptureProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 219 · function

```
bool FPropertyCaptureHelper::CanCaptureProperty(const UStruct * ContainerClass,const FProperty * Property,FName & OutSetterFunctionName)
```

AST · строки 219–324

```
221 Если (EnumHasAnyFlags(CategoriesToCapture, EPropertyValueCategory::Generic))
224   Если (Property->HasAllPropertyFlags(CPF_Edit | CPF_BlueprintVisible) && !Property->HasAnyPropertyFlags(CPF_EditorOnly | CPF_Deprecated | CPF_DisableEditOnInstance))
227     Если (!Property->HasAnyPropertyFlags(CPF_EditConst | CPF_BlueprintReadOnly))
229       Записывает в OutSetterFunctionName значение FName()
230       Возвращает true
233     Иначе
233       Если (Property->HasAllPropertyFlags(CPF_BlueprintReadOnly))
236         Объявляет — FString PropertyVarName = Property->GetName();
239         Если (PropertyVarName == TEXT("bAutoActivate"))
241           Записывает в OutSetterFunctionName значение FName()
242           Возвращает false
247         Если (Property->GetClass()->IsChildOf(FBoolProperty::StaticClass()))
249           Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
252         Объявляет — static const FString Set(TEXT("Set"));
253         Объявляет — const FString FunctionString = Set + PropertyVarName;
254         Объявляет — FName FunctionName = FName(*FunctionString);
256         Объявляет — UFunction* Function = nullptr;
257         Если (const UClass* Class = Cast<const UClass>(ContainerClass))
259           Записывает в Function значение Class->FindFunctionByName(FunctionName)
262         Объявляет — static const FName DeprecatedFunctionName(TEXT("DeprecatedFunction"));
263         Объявляет — bool bFoundValidFunction = Function && !Function->HasMetaData(DeprecatedFunctionName) && Function->HasAllFunctionFlags(FUNC_BlueprintCallable) && !IsHiddenFunction(ContainerClass, FunctionString);
271         Если (bFoundValidFunction)
273           Цикл — for( TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_OutParm|CPF_ReturnParm); ++It)
275             Объявляет — FProperty* PropertyParam = *It;
276             Вызывает checkSlow(PropertyParam)
277             Объявляет — bool bParamCanBeHandled = false;
279             Если (PropertyParam->SameType(Property))
281               Если (Property->GetClass()->IsChildOf(FStructProperty::StaticClass()))
283                 Если (CastField<FStructProperty>(Property)->Struct == CastField<FStructProperty>(PropertyParam)->Struct)
285                   Записывает в bParamCanBeHandled значение true
288               Иначе
290                 Записывает в bParamCanBeHandled значение true
294             Если (!bParamCanBeHandled)
296               Объявляет — FString Default;
297               Вызывает UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, PropertyParam, Default)
298               Если (!Default.IsEmpty())
300                 Записывает в bParamCanBeHandled значение true
304             Если (!bParamCanBeHandled)
307               Записывает в bFoundValidFunction значение false
308               Выходит из ближайшего цикла или switch — break;
313         Если (bFoundValidFunction)
315           Записывает в OutSetterFunctionName значение FunctionName
316           Возвращает true
322 Записывает в OutSetterFunctionName значение FName()
323 Возвращает false
```

<a id="sym-202573"></a>

## FPropertyCaptureHelper::CaptureProp

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 326 · function

```
void FPropertyCaptureHelper::CaptureProp(FPropertyPath & PropertyPath,FString & PrettyPathString,TArray<FString> & ComponentNames,FName PropertySetterName,EPropertyValueCategory InCaptureType)
```

AST · строки 326–366

```
328 Если (CapturedPaths.Contains(PrettyPathString))
330   Завершает вызов без значения
338 Объявляет — bool bFitsTarget = false;
339 Если (!TargetPropertyPath.IsEmpty() && PropertyPath.GetNumProperties() > 0)
341   Объявляет — FString StringToCompare;
343   Если (bCaptureAllArrayIndices && PropertyPath.GetLeafMostProperty().ArrayIndex != INDEX_NONE)
345     Объявляет — int32 OpenBracketIndex;
346     Вызывает PrettyPathString.FindLastChar(TEXT('['), OpenBracketIndex)
347     Если (OpenBracketIndex != INDEX_NONE)
349       Записывает в StringToCompare значение PrettyPathString.Left(OpenBracketIndex)
352   Иначе
354     Записывает в StringToCompare значение PrettyPathString
357   Записывает в bFitsTarget значение (StringToCompare == TargetPropertyPath)
360 Если (TargetPropertyPath.IsEmpty() || bFitsTarget)
362   Объявляет — TSharedPtr<FCapturableProperty> NewCapture = MakeShared<FCapturableProperty>(PrettyPathString, PropertyPath, ComponentNames, false, PropertySetterName, InCaptureType);
363   Вызывает CapturedPropertyPaths.Add(NewCapture)
364   Вызывает CapturedPaths.Add(PrettyPathString)
```

<a id="sym-202574"></a>

## FPropertyCaptureHelper::GetAllPropertyPathsRecursive

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 368 · function

```
void FPropertyCaptureHelper::GetAllPropertyPathsRecursive(const void * ValuePtr,const UStruct * PropertySource,FPropertyPath PropertyPath,FString PrettyPathString,TArray<FString> ComponentNames)
```

AST · строки 368–582

```
370 Объявляет — FName PropertySetterName;
373 Цикл — for (TFieldIterator<FProperty> PropertyIterator(PropertySource); PropertyIterator; ++PropertyIterator)
375   Объявляет — FProperty* Property = *PropertyIterator;
377   Если (Property)
379     Объявляет — FString PrettyString = Property->GetDisplayNameText().ToString();
383     Если (const UScriptStruct* Struct = Cast<UScriptStruct>(PropertySource))
385       Объявляет — FString Category = Property->GetMetaData(TEXT("Category"));
386       Если (!Category.IsEmpty())
388         Записывает в Category значение Category.Replace(TEXT("|"), PATH_DELIMITER)
390         Объявляет — int32 LastDelimiterIndex = Category.Find(PATH_DELIMITER, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
391         Объявляет — FString LastCategorySegment = (LastDelimiterIndex == INDEX_NONE)? Category : Category.RightChop(LastDelimiterIndex+1);
396         Если (!PrettyPathString.EndsWith(PATH_DELIMITER + Category + PATH_DELIMITER) && LastCategorySegment != PrettyString)
399           Записывает в PrettyString значение Category + PATH_DELIMITER + PrettyString
405     Объявляет — FPropertyInfo PropInfo = FPropertyInfo(Property);
406     Вызывает PropertyPath.AddProperty(PropInfo)
408     Обновляет PrettyPathString операцией += с PrettyString
409     Вызывает ComponentNames.Add(FString())
412     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
414       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ValuePtr));
415       Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
418         Вызывает PropertyPath.AddProperty(FPropertyInfo(ArrayProperty->Inner, Index))
419         Объявляет — FString InnerPrettyString = FString::Printf(TEXT("[%d]"), Index);
420         Обновляет PrettyPathString операцией += с InnerPrettyString
421         Вызывает ComponentNames.Add(FString())
424         Если (FStructProperty* StructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
427           Если (CanCaptureProperty(PropertySource, ArrayProperty, PropertySetterName) && FVariantManagerUtils::IsBuiltInStructProperty(ArrayProperty->Inner))
430             Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
434         Иначе
434           Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner))
436             Объявляет — void* ObjectContainer = ArrayHelper.GetRawPtr(Index);
437             Объявляет — UObject* Object = ObjectProperty->GetObjectPropertyValue(ObjectContainer);
438             Если (UActorComponent* ObjAsComponent = Cast<UActorComponent>(Object))
443               Если (ObjAsComponent->GetOwner() == CurrentOwnerObject && !CapturedComponents.Contains(ObjAsComponent) && !ObjAsComponent->HasAnyFlags(RF_Transient))
445                 Объявляет — FString NameString = ObjAsComponent->GetName();
446                 Записывает в ComponentNames[ComponentNames.Num()-1] значение NameString
449                 Объявляет — FString PrettyPathWithComponentName = PrettyPathString;
450                 Вызывает PrettyPathWithComponentName.RemoveFromEnd(InnerPrettyString)
451                 Вызывает PrettyPathWithComponentName.RemoveFromEnd(PrettyString)
452                 Обновляет PrettyPathWithComponentName операцией += с NameString
453                 Обновляет PrettyPathWithComponentName операцией += с PATH_DELIMITER
455                 Вызывает CapturedComponents.Add(ObjAsComponent)
460                 Если (!bJustRootComponent)
462                   Вызывает CaptureComponentExceptionProperties(ObjAsComponent, PropertyPath, PrettyPathWithComponentName, ComponentNames)
464                   Если (TargetPropertyPath.IsEmpty() || TargetPropertyPath.StartsWith(PrettyPathWithComponentName))
466                     Вызывает GetAllPropertyPathsRecursive(Object, Object->GetClass(), PropertyPath, PrettyPathWithComponentName, ComponentNames)
472             Иначе
472               Если (CanCaptureProperty(PropertySource, ArrayProperty, PropertySetterName))
474                 Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
479           Иначе
479             Если (CanCaptureProperty(PropertySource, ArrayProperty, PropertySetterName))
481               Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
484         Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
485         Вызывает PrettyPathString.RemoveFromEnd(InnerPrettyString)
486         Вызывает ComponentNames.Pop()
490     Иначе
490       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
492         Объявляет — bool bIsBuiltIn = FVariantManagerUtils::IsBuiltInStructProperty(Property);
493         Если (CanCaptureProperty(PropertySource, Property, PropertySetterName) && bIsBuiltIn)
495           Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
497         Иначе
497           Если (!bIsBuiltIn)
499             Объявляет — UScriptStruct* Struct = StructProperty->Struct;
500             Объявляет — const void* StructAddressInValuePtr = StructProperty->ContainerPtrToValuePtr<const void>(ValuePtr);
502             Если (FVariantManagerUtils::IsWalkableStructProperty(Property) && !Property->HasAnyPropertyFlags(CPF_EditorOnly | CPF_Deprecated | CPF_DisableEditOnInstance))
505               Обновляет PrettyPathString операцией += с PATH_DELIMITER
506               Вызывает GetAllPropertyPathsRecursive(StructAddressInValuePtr, Struct, PropertyPath, PrettyPathString, ComponentNames)
507               Вызывает PrettyPathString.RemoveFromEnd(PATH_DELIMITER)
512       Иначе
512         Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
514           Объявляет — const void* ObjectContainer = ObjectProperty->ContainerPtrToValuePtr<const void>(ValuePtr);
515           Объявляет — const UObject* Object = ObjectProperty->GetObjectPropertyValue(ObjectContainer);
516           Если (const UActorComponent* ObjAsComponent = Cast<const UActorComponent>(Object))
519             Объявляет — bool bIsRootComponentProperty = (ObjAsComponent->IsA(USceneComponent::StaticClass()) && Property->GetName() == TEXT("RootComponent"));
524             Объявляет — bool bCanCaptureComponent = true;
525             Объявляет — const AActor* OwnerActor = Cast<const AActor>(CurrentOwnerObject);
526             Если (OwnerActor->IsValidLowLevel() && bJustRootComponent && ObjAsComponent != OwnerActor->GetRootComponent())
528               Записывает в bCanCaptureComponent значение false
534             Если (ObjAsComponent->GetOwner() == CurrentOwnerObject && !CapturedComponents.Contains(ObjAsComponent) && !ObjAsComponent->HasAnyFlags(RF_Transient) && bIsRootComponentProperty && bCanCaptureComponent)
540               Объявляет — FString NameString = ObjAsComponent->GetName();
541               Записывает в ComponentNames[ComponentNames.Num()-1] значение NameString
543               Объявляет — FString ComponentPrettyPath;
544               Если (!ObjAsComponent->HasAnyFlags(RF_DefaultSubObject))
548                 Записывает в ComponentPrettyPath значение NameString + PATH_DELIMITER
550               Иначе
554                 Записывает в ComponentPrettyPath значение ObjAsComponent->GetClass()->GetDisplayNameText().ToString() + PATH_DELIMITER
557               Вызывает CapturedComponents.Add(ObjAsComponent)
558               Вызывает CaptureComponentExceptionProperties(ObjAsComponent, PropertyPath, ComponentPrettyPath, ComponentNames)
560               Если (TargetPropertyPath.IsEmpty() || TargetPropertyPath.StartsWith(ComponentPrettyPath))
562                 Вызывает GetAllPropertyPathsRecursive(Object, Object->GetClass(), PropertyPath, ComponentPrettyPath, ComponentNames)
566           Иначе
566             Если (CanCaptureProperty(PropertySource, Property, PropertySetterName))
568               Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
572         Иначе
572           Если (CanCaptureProperty(PropertySource, Property, PropertySetterName))
574             Вызывает CaptureProp(PropertyPath, PrettyPathString, ComponentNames, PropertySetterName)
577     Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
578     Вызывает PrettyPathString.RemoveFromEnd(PrettyString)
579     Вызывает ComponentNames.Pop()
```

<a id="sym-202575"></a>

## FPropertyCaptureHelper::CaptureProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 584 · function

```
TArray<TSharedPtr<FCapturableProperty>> & FPropertyCaptureHelper::CaptureProperties()
```

Границы Ctags · строки 584–625

```
586 Объявляет — FPropertyPath InitialPropertyPath;
587 Объявляет — FString InitialPrettyString;
588 Объявляет — TArray<FString> InitialComponentNames;
590 Перебор — for (UObject* TargetObject : TargetObjects)
592   Вызывает ensure(TargetObject->IsValidLowLevel())
594   Объявляет — const void* TargetInstance = nullptr;
595   Объявляет — const UStruct* TargetClass = nullptr;
598   Если (UClass* AsClass = Cast<UClass>(TargetObject))
600     Объявляет — const UObject* CDO = AsClass->GetDefaultObject();
602     Записывает в TargetClass значение AsClass
603     Записывает в TargetInstance значение CDO
604     Записывает в CurrentOwnerObject значение CDO
607   Иначе
609     Записывает в TargetClass значение TargetObject->GetClass()
610     Записывает в TargetInstance значение TargetObject
611     Записывает в CurrentOwnerObject значение TargetObject
614   Вызывает CaptureActorExceptionProperties((AActor*)TargetInstance, InitialPropertyPath, InitialPrettyString, InitialComponentNames)
616   Вызывает GetAllPropertyPathsRecursive(TargetInstance, TargetClass, InitialPropertyPath, InitialPrettyString, InitialComponentNames)
619 Вызывает CapturedPropertyPaths.Sort([](const TSharedPtr<FCapturableProperty>& A, const TSharedPtr<FCapturableProperty>& B) { return A->DisplayName < B->DisplayName; })
624 Возвращает CapturedPropertyPaths
```

<a id="sym-202576"></a>

## FPropertyCaptureHelper::CaptureProperties::__anonaf24fa7a0102

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 620 · function

```
FPropertyCaptureHelper::CaptureProperties::__anonaf24fa7a0102(const TSharedPtr<FCapturableProperty>& A, const TSharedPtr<FCapturableProperty>& B)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — []
621 Возвращает A->DisplayName < B->DisplayName
```

<a id="sym-202577"></a>

## FVariantManagerPropertyCapturer::CaptureProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 627 · function

```
void FVariantManagerPropertyCapturer::CaptureProperties(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps,FString TargetPropertyPath,bool bCaptureAllArrayIndices)
```

AST · строки 627–633

```
629 Объявляет — EPropertyValueCategory All = (EPropertyValueCategory)~0;
631 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, All, TargetPropertyPath, bCaptureAllArrayIndices);
632 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202578"></a>

## FVariantManagerPropertyCapturer::CaptureVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 635 · function

```
void FVariantManagerPropertyCapturer::CaptureVisibility(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 635–639

```
637 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::Visibility);
638 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202579"></a>

## FVariantManagerPropertyCapturer::CaptureTransform

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 641 · function

```
void FVariantManagerPropertyCapturer::CaptureTransform(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 641–646

```
643 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::RelativeLocation | EPropertyValueCategory::RelativeRotation | EPropertyValueCategory::RelativeScale3D);
645 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202580"></a>

## FVariantManagerPropertyCapturer::CaptureLocation

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 648 · function

```
void FVariantManagerPropertyCapturer::CaptureLocation(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 648–652

```
650 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::RelativeLocation);
651 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202581"></a>

## FVariantManagerPropertyCapturer::CaptureRotation

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 654 · function

```
void FVariantManagerPropertyCapturer::CaptureRotation(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 654–658

```
656 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::RelativeRotation);
657 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202582"></a>

## FVariantManagerPropertyCapturer::CaptureScale3D

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 660 · function

```
void FVariantManagerPropertyCapturer::CaptureScale3D(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 660–664

```
662 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::RelativeScale3D);
663 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202583"></a>

## FVariantManagerPropertyCapturer::CaptureMaterial

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.cpp, строка 666 · function

```
void FVariantManagerPropertyCapturer::CaptureMaterial(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

AST · строки 666–670

```
668 Объявляет — FPropertyCaptureHelper Helper = FPropertyCaptureHelper(InObjectsToCapture, EPropertyValueCategory::Material);
669 Записывает в OutCapturedProps значение Helper.CaptureProperties()
```

<a id="sym-202584"></a>

## FVariantManagerPropertyCapturer::CaptureProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 25 · prototype

```
void FVariantManagerPropertyCapturer::CaptureProperties(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps,FString TargetPropertyPath=FString (),bool bCaptureAllArrayIndices=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202577)

Комментарий исходника

```
Returns in OutCaptureProps a FCapturableProperty struct for the union of each and any viable property we can find on all
InObjectsToCapture.
TargetPropertyPath: When this is given it will only capture properties that have this *exact* property path
bCaptureAllArrayIndices: If true and if we have a TargetPropertyPath, a path like 'Tags[2]' will lead to the capturing of all
						    array indices of 'Tags', so 'Tags[0]', 'Tags[1]', 'Tags[2]', etc. If false, only 'Tags[2]' will be captured.
```

<a id="sym-202585"></a>

## FVariantManagerPropertyCapturer::CaptureVisibility

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 31 · prototype

```
void FVariantManagerPropertyCapturer::CaptureVisibility(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202578)

Комментарий исходника

```
Returns in OutCaptureProps the FCapturableProperty corresponding to the Visibility property of all USceneComponents that
we find in InObjectsToCapture
```

<a id="sym-202586"></a>

## FVariantManagerPropertyCapturer::CaptureTransform

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 37 · prototype

```
void FVariantManagerPropertyCapturer::CaptureTransform(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202579)

Комментарий исходника

```
Returns in OutCaptureProps the FCapturablePropertys corresponding to the transform properties of all USceneComponents that
we find in InObjectsToCapture
```

<a id="sym-202587"></a>

## FVariantManagerPropertyCapturer::CaptureLocation

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 38 · prototype

```
void FVariantManagerPropertyCapturer::CaptureLocation(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202580)

<a id="sym-202588"></a>

## FVariantManagerPropertyCapturer::CaptureRotation

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 39 · prototype

```
void FVariantManagerPropertyCapturer::CaptureRotation(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202581)

<a id="sym-202589"></a>

## FVariantManagerPropertyCapturer::CaptureScale3D

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 40 · prototype

```
void FVariantManagerPropertyCapturer::CaptureScale3D(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202582)

<a id="sym-202590"></a>

## FVariantManagerPropertyCapturer::CaptureMaterial

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerPropertyCapturer.h, строка 46 · prototype

```
void FVariantManagerPropertyCapturer::CaptureMaterial(const TArray<UObject * > & InObjectsToCapture,TArray<TSharedPtr<FCapturableProperty>> & OutCapturedProps)
```

[Разбор связанной реализации](symbols-0203.md#sym-202583)

Комментарий исходника

```
Returns in OutCaptureProps the FCapturablePropertys corresponding to the material properties of all UMeshComponents that
we find in InObjectsToCapture
```

<a id="sym-202591"></a>

## FVariantManagerSelection::FVariantManagerSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 9 · function

```
FVariantManagerSelection::FVariantManagerSelection()
```

AST · строки 9–13

```
10 Инициализирует — : SuspendBroadcastCount(0) , bOutlinerNodeSelectionChangedBroadcastPending(false)
12 Пустое тело функции.
```

<a id="sym-202592"></a>

## FVariantManagerSelection::GetSelectedOutlinerNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 15 · function

```
TSet<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerSelection::GetSelectedOutlinerNodes()
```

Границы Ctags · строки 15–18

```
17 Возвращает SelectedOutlinerNodes
```

<a id="sym-202593"></a>

## FVariantManagerSelection::GetSelectedActorNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 20 · function

```
TSet<TSharedRef<FVariantManagerActorNode>> & FVariantManagerSelection::GetSelectedActorNodes()
```

Границы Ctags · строки 20–23

```
22 Возвращает SelectedActorNodes
```

<a id="sym-202594"></a>

## FVariantManagerSelection::GetSelectedVariantsAndVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 25 · function

```
void FVariantManagerSelection::GetSelectedVariantsAndVariantSets(TArray<UVariant * > & OutVariants,TArray<UVariantSet * > & OutVariantSets)
```

AST · строки 25–46

```
27 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : SelectedOutlinerNodes)
29   Если (Node->GetType() == EVariantManagerNodeType::Variant)
31     Объявляет — TSharedPtr<FVariantManagerVariantNode> NodeAsVar = StaticCastSharedRef<FVariantManagerVariantNode>(Node);
32     Если (NodeAsVar.IsValid())
34       Вызывает OutVariants.Add(&NodeAsVar->GetVariant())
37   Иначе
37     Если (Node->GetType() == EVariantManagerNodeType::VariantSet)
39       Объявляет — TSharedPtr<FVariantManagerVariantSetNode> NodeAsVarSetNode = StaticCastSharedRef<FVariantManagerVariantSetNode>(Node);
40       Если (NodeAsVarSetNode.IsValid())
42         Вызывает OutVariantSets.Add(&NodeAsVarSetNode->GetVariantSet())
```

<a id="sym-202595"></a>

## FVariantManagerSelection::GetOnOutlinerNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 48 · function

```
FVariantManagerSelection::FOnSelectionChanged & FVariantManagerSelection::GetOnOutlinerNodeSelectionChanged()
```

Границы Ctags · строки 48–51

```
50 Возвращает OnOutlinerNodeSelectionChanged
```

<a id="sym-202596"></a>

## FVariantManagerSelection::GetOnActorNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 53 · function

```
FVariantManagerSelection::FOnSelectionChanged & FVariantManagerSelection::GetOnActorNodeSelectionChanged()
```

Границы Ctags · строки 53–56

```
55 Возвращает OnActorNodeSelectionChanged
```

<a id="sym-202597"></a>

## FVariantManagerSelection::GetBoundObjectsGuids

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 58 · function

```
TArray<FGuid> FVariantManagerSelection::GetBoundObjectsGuids()
```

AST · строки 58–62

```
60 Объявляет — TArray<FGuid> OutGuids;
61 Возвращает OutGuids
```

<a id="sym-202598"></a>

## FVariantManagerSelection::AddToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 64 · function

```
void FVariantManagerSelection::AddToSelection(TSharedRef<FVariantManagerDisplayNode> OutlinerNode)
```

AST · строки 64–72

```
66 Вызывает SelectedOutlinerNodes.Add(OutlinerNode)
67 Вызывает OutlinerNode->SetSelected(true)
68 Если ( IsBroadcasting() )
70   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202599"></a>

## FVariantManagerSelection::AddActorNodeToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 74 · function

```
void FVariantManagerSelection::AddActorNodeToSelection(TSharedRef<FVariantManagerActorNode> ActorNode)
```

AST · строки 74–82

```
76 Вызывает SelectedActorNodes.Add(ActorNode)
77 Вызывает ActorNode->SetSelected(true)
78 Если (IsBroadcasting())
80   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202600"></a>

## FVariantManagerSelection::AddToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 84 · function

```
void FVariantManagerSelection::AddToSelection(const TArray<TSharedRef<FVariantManagerDisplayNode>> & OutlinerNodes)
```

AST · строки 84–96

```
86 Вызывает SelectedOutlinerNodes.Append(OutlinerNodes)
87 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : OutlinerNodes)
89   Вызывает Node->SetSelected(true)
92 Если (IsBroadcasting())
94   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202601"></a>

## FVariantManagerSelection::AddActorNodeToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 98 · function

```
void FVariantManagerSelection::AddActorNodeToSelection(const TArray<TSharedRef<FVariantManagerActorNode>> & ActorNodes)
```

AST · строки 98–110

```
100 Вызывает SelectedActorNodes.Append(ActorNodes)
101 Перебор — for (const TSharedRef<FVariantManagerActorNode>& Node : ActorNodes)
103   Вызывает Node->SetSelected(true)
106 Если (IsBroadcasting())
108   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202602"></a>

## FVariantManagerSelection::RemoveFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 112 · function

```
void FVariantManagerSelection::RemoveFromSelection(TSharedRef<FVariantManagerDisplayNode> OutlinerNode)
```

AST · строки 112–120

```
114 Вызывает SelectedOutlinerNodes.Remove(OutlinerNode)
115 Вызывает OutlinerNode->SetSelected(false)
116 Если ( IsBroadcasting() )
118   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202603"></a>

## FVariantManagerSelection::RemoveActorNodeFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 122 · function

```
void FVariantManagerSelection::RemoveActorNodeFromSelection(TSharedRef<FVariantManagerActorNode> ActorNode)
```

AST · строки 122–130

```
124 Вызывает SelectedActorNodes.Remove(ActorNode)
125 Вызывает ActorNode->SetSelected(false)
126 Если (IsBroadcasting())
128   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202604"></a>

## FVariantManagerSelection::SetSelectionTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 132 · function

```
void FVariantManagerSelection::SetSelectionTo(const TArray<TSharedRef<FVariantManagerDisplayNode>> & OutlinerNodes,bool bFireBroadcast)
```

AST · строки 132–154

```
134 Объявляет — TSet<TSharedRef<FVariantManagerDisplayNode>> InSet(OutlinerNodes);
136 Объявляет — TSet<TSharedRef<FVariantManagerDisplayNode>> NodesToSelect = InSet.Difference(SelectedOutlinerNodes);
137 Перебор — for (TSharedRef<FVariantManagerDisplayNode>& NodeToSelect : NodesToSelect)
139   Вызывает SelectedOutlinerNodes.Add(NodeToSelect)
140   Вызывает NodeToSelect->SetSelected(true)
143 Объявляет — TSet<TSharedRef<FVariantManagerDisplayNode>> NodesToDeSelect = SelectedOutlinerNodes.Difference(InSet);
144 Перебор — for (TSharedRef<FVariantManagerDisplayNode>& NodeToDeSelect : NodesToDeSelect)
146   Вызывает SelectedOutlinerNodes.Remove(NodeToDeSelect)
147   Вызывает NodeToDeSelect->SetSelected(false)
150 Если (bFireBroadcast && IsBroadcasting() && (NodesToSelect.Num() > 0 || NodesToDeSelect.Num() > 0))
152   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202605"></a>

## FVariantManagerSelection::SetActorNodeSelectionTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 156 · function

```
void FVariantManagerSelection::SetActorNodeSelectionTo(const TArray<TSharedRef<FVariantManagerActorNode>> & ActorNodes,bool bFireBroadcast)
```

AST · строки 156–178

```
158 Объявляет — TSet<TSharedRef<FVariantManagerActorNode>> InSet(ActorNodes);
160 Объявляет — TSet<TSharedRef<FVariantManagerActorNode>> NodesToSelect = InSet.Difference(SelectedActorNodes);
161 Перебор — for (TSharedRef<FVariantManagerActorNode>& NodeToSelect : NodesToSelect)
163   Вызывает SelectedActorNodes.Add(NodeToSelect)
164   Вызывает NodeToSelect->SetSelected(true)
167 Объявляет — TSet<TSharedRef<FVariantManagerActorNode>> NodesToDeselect = SelectedActorNodes.Difference(InSet);
168 Перебор — for (TSharedRef<FVariantManagerActorNode>& NodeToDeSelect : NodesToDeselect)
170   Вызывает SelectedActorNodes.Remove(NodeToDeSelect)
171   Вызывает NodeToDeSelect->SetSelected(false)
174 Если (bFireBroadcast && IsBroadcasting() && (NodesToSelect.Num() > 0 || NodesToDeselect.Num() > 0))
176   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202606"></a>

## FVariantManagerSelection::GetSelectedNodePaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 180 · function

```
TSet<FString> & FVariantManagerSelection::GetSelectedNodePaths()
```

Границы Ctags · строки 180–183

```
182 Возвращает SelectedNodePaths
```

<a id="sym-202607"></a>

## FVariantManagerSelection::IsSelected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 185 · function

```
bool FVariantManagerSelection::IsSelected(const TSharedRef<FVariantManagerDisplayNode> OutlinerNode) const
```

Возвращает результат SelectedOutlinerNodes.Contains с аргументами OutlinerNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает SelectedOutlinerNodes.Contains(OutlinerNode)
```

<a id="sym-202608"></a>

## FVariantManagerSelection::Empty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 190 · function

```
void FVariantManagerSelection::Empty()
```

AST · строки 190–194

```
192 Вызывает EmptySelectedOutlinerNodes()
193 Вызывает EmptySelectedActorNodes()
```

<a id="sym-202609"></a>

## FVariantManagerSelection::EmptySelectedOutlinerNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 196 · function

```
void FVariantManagerSelection::EmptySelectedOutlinerNodes()
```

AST · строки 196–213

```
198 Если (!SelectedOutlinerNodes.Num())
200   Завершает вызов без значения
203 Перебор — for (const TSharedRef<FVariantManagerDisplayNode>& Node : SelectedOutlinerNodes)
205   Вызывает Node->SetSelected(false)
208 Вызывает SelectedOutlinerNodes.Empty()
209 Если ( IsBroadcasting() )
211   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202610"></a>

## FVariantManagerSelection::EmptySelectedActorNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 215 · function

```
void FVariantManagerSelection::EmptySelectedActorNodes()
```

AST · строки 215–232

```
217 Если (!SelectedActorNodes.Num())
219   Завершает вызов без значения
222 Перебор — for (const TSharedRef<FVariantManagerActorNode>& Node : SelectedActorNodes)
224   Вызывает Node->SetSelected(false)
227 Вызывает SelectedActorNodes.Empty()
228 Если (IsBroadcasting())
230   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202611"></a>

## FVariantManagerSelection::SuspendBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 235 · function

```
void FVariantManagerSelection::SuspendBroadcast()
```

AST · строки 235–238

```
237 Операция — SuspendBroadcastCount++
```

<a id="sym-202612"></a>

## FVariantManagerSelection::ResumeBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 240 · function

```
void FVariantManagerSelection::ResumeBroadcast()
```

AST · строки 240–244

```
242 Операция — SuspendBroadcastCount--
243 Вызывает checkf(SuspendBroadcastCount >= 0, TEXT("Suspend/Resume broadcast mismatch!"))
```

<a id="sym-202613"></a>

## FVariantManagerSelection::IsBroadcasting

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 246 · function

```
bool FVariantManagerSelection::IsBroadcasting()
```

Результат определяет оператор == для левого операнда SuspendBroadcastCount и правого операнда 0.

AST · строки 246–249

```
248 Возвращает SuspendBroadcastCount == 0
```

<a id="sym-202614"></a>

## FVariantManagerSelection::RequestOutlinerNodeSelectionChangedBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 251 · function

```
void FVariantManagerSelection::RequestOutlinerNodeSelectionChangedBroadcast()
```

AST · строки 251–257

```
253 Если (IsBroadcasting())
255   Вызывает OnOutlinerNodeSelectionChanged.Broadcast()
```

<a id="sym-202615"></a>

## FVariantManagerSelection::RequestActorNodeSelectionChangedBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.cpp, строка 259 · function

```
void FVariantManagerSelection::RequestActorNodeSelectionChangedBroadcast()
```

AST · строки 259–265

```
261 Если (IsBroadcasting())
263   Вызывает OnActorNodeSelectionChanged.Broadcast()
```

<a id="sym-202616"></a>

## FVariantManagerSelection::FVariantManagerSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 22 · prototype

```
FVariantManagerSelection::FVariantManagerSelection()
```

[Разбор связанной реализации](symbols-0203.md#sym-202591)

<a id="sym-202617"></a>

## FVariantManagerSelection::GetSelectedOutlinerNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 25 · prototype

```
TSet<TSharedRef<FVariantManagerDisplayNode>> & FVariantManagerSelection::GetSelectedOutlinerNodes()
```

[Разбор связанной реализации](symbols-0203.md#sym-202592)

Комментарий исходника

```
Gets a set of the selected outliner nodes.
```

<a id="sym-202618"></a>

## FVariantManagerSelection::GetSelectedActorNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 26 · prototype

```
TSet<TSharedRef<FVariantManagerActorNode>> & FVariantManagerSelection::GetSelectedActorNodes()
```

[Разбор связанной реализации](symbols-0203.md#sym-202593)

<a id="sym-202619"></a>

## FVariantManagerSelection::GetSelectedVariantsAndVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 28 · prototype

```
void FVariantManagerSelection::GetSelectedVariantsAndVariantSets(TArray<UVariant * > & OutVariants,TArray<UVariantSet * > & OutVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202594)

<a id="sym-202620"></a>

## FVariantManagerSelection::AddToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 30 · prototype

```
void FVariantManagerSelection::AddToSelection(TSharedRef<FVariantManagerDisplayNode> OutlinerNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202598)

<a id="sym-202621"></a>

## FVariantManagerSelection::AddToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 31 · prototype

```
void FVariantManagerSelection::AddToSelection(const TArray<TSharedRef<FVariantManagerDisplayNode>> & OutlinerNodes)
```

[Разбор связанной реализации](symbols-0203.md#sym-202600)

<a id="sym-202622"></a>

## FVariantManagerSelection::AddActorNodeToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 33 · prototype

```
void FVariantManagerSelection::AddActorNodeToSelection(TSharedRef<FVariantManagerActorNode> ActorNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202599)

<a id="sym-202623"></a>

## FVariantManagerSelection::AddActorNodeToSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 34 · prototype

```
void FVariantManagerSelection::AddActorNodeToSelection(const TArray<TSharedRef<FVariantManagerActorNode>> & ActorNodes)
```

[Разбор связанной реализации](symbols-0203.md#sym-202601)

<a id="sym-202624"></a>

## FVariantManagerSelection::RemoveFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 36 · prototype

```
void FVariantManagerSelection::RemoveFromSelection(TSharedRef<FVariantManagerDisplayNode> OutlinerNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202602)

<a id="sym-202625"></a>

## FVariantManagerSelection::RemoveActorNodeFromSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 37 · prototype

```
void FVariantManagerSelection::RemoveActorNodeFromSelection(TSharedRef<FVariantManagerActorNode> ActorNode)
```

[Разбор связанной реализации](symbols-0203.md#sym-202603)

<a id="sym-202626"></a>

## FVariantManagerSelection::SetSelectionTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 39 · prototype

```
void FVariantManagerSelection::SetSelectionTo(const TArray<TSharedRef<FVariantManagerDisplayNode>> & OutlinerNodes,bool bFireBroadcast=true)
```

[Разбор связанной реализации](symbols-0203.md#sym-202604)

<a id="sym-202627"></a>

## FVariantManagerSelection::SetActorNodeSelectionTo

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 40 · prototype

```
void FVariantManagerSelection::SetActorNodeSelectionTo(const TArray<TSharedRef<FVariantManagerActorNode>> & ActorNodes,bool bFireBroadcast=true)
```

[Разбор связанной реализации](symbols-0203.md#sym-202605)

<a id="sym-202628"></a>

## FVariantManagerSelection::GetSelectedNodePaths

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 47 · prototype

```
TSet<FString> & FVariantManagerSelection::GetSelectedNodePaths()
```

[Разбор связанной реализации](symbols-0203.md#sym-202606)

Комментарий исходника

```
These manage paths to selected objects using ObjectNames
(e.g. ULevelVariantSets_2/UVariantSets_5/UVariant_1/UVariantObjectBinding_7)
Used to preserve selection during tree/list updates
(e.g. add a new object binding, add it to this, then refresh
tree to have it immediately selected)
```

<a id="sym-202629"></a>

## FVariantManagerSelection::IsSelected

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 50 · prototype

```
bool FVariantManagerSelection::IsSelected(const TSharedRef<FVariantManagerDisplayNode> OutlinerNode) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202607)

Комментарий исходника

```
Returns whether or not the outliner node is selected.
```

<a id="sym-202630"></a>

## FVariantManagerSelection::Empty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 53 · prototype

```
void FVariantManagerSelection::Empty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202608)

Комментарий исходника

```
Empties all selections.
```

<a id="sym-202631"></a>

## FVariantManagerSelection::EmptySelectedOutlinerNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 56 · prototype

```
void FVariantManagerSelection::EmptySelectedOutlinerNodes()
```

[Разбор связанной реализации](symbols-0203.md#sym-202609)

Комментарий исходника

```
Empties the outliner node selection.
```

<a id="sym-202632"></a>

## FVariantManagerSelection::EmptySelectedActorNodes

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 57 · prototype

```
void FVariantManagerSelection::EmptySelectedActorNodes()
```

[Разбор связанной реализации](symbols-0203.md#sym-202610)

<a id="sym-202633"></a>

## FVariantManagerSelection::GetOnOutlinerNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 60 · prototype

```
FOnSelectionChanged & FVariantManagerSelection::GetOnOutlinerNodeSelectionChanged()
```

[Разбор связанной реализации](symbols-0203.md#sym-202595)

Комментарий исходника

```
Gets a multicast delegate which is called when the outliner node selection changes.
```

<a id="sym-202634"></a>

## FVariantManagerSelection::GetOnActorNodeSelectionChanged

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 61 · prototype

```
FOnSelectionChanged & FVariantManagerSelection::GetOnActorNodeSelectionChanged()
```

[Разбор связанной реализации](symbols-0203.md#sym-202596)

<a id="sym-202635"></a>

## FVariantManagerSelection::GetBoundObjectsGuids

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 64 · prototype

```
TArray<FGuid> FVariantManagerSelection::GetBoundObjectsGuids()
```

[Разбор связанной реализации](symbols-0203.md#sym-202597)

Комментарий исходника

```
Helper function to get an array of FGuid of bound objects on return
```

<a id="sym-202636"></a>

## FVariantManagerSelection::SuspendBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 67 · prototype

```
void FVariantManagerSelection::SuspendBroadcast()
```

[Разбор связанной реализации](symbols-0203.md#sym-202611)

Комментарий исходника

```
Suspend the broadcast of selection change notifications.
```

<a id="sym-202637"></a>

## FVariantManagerSelection::ResumeBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 70 · prototype

```
void FVariantManagerSelection::ResumeBroadcast()
```

[Разбор связанной реализации](symbols-0203.md#sym-202612)

Комментарий исходника

```
Resume the broadcast of selection change notifications.
```

<a id="sym-202638"></a>

## FVariantManagerSelection::RequestOutlinerNodeSelectionChangedBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 72 · prototype

```
void FVariantManagerSelection::RequestOutlinerNodeSelectionChangedBroadcast()
```

[Разбор связанной реализации](symbols-0203.md#sym-202614)

<a id="sym-202639"></a>

## FVariantManagerSelection::RequestActorNodeSelectionChangedBroadcast

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 73 · prototype

```
void FVariantManagerSelection::RequestActorNodeSelectionChangedBroadcast()
```

[Разбор связанной реализации](symbols-0203.md#sym-202615)

<a id="sym-202640"></a>

## FVariantManagerSelection::IsBroadcasting

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerSelection.h, строка 77 · prototype

```
bool FVariantManagerSelection::IsBroadcasting()
```

[Разбор связанной реализации](symbols-0203.md#sym-202613)

Комментарий исходника

```
When true, selection change notifications should be broadcasted.
```

<a id="sym-202641"></a>

## FVariantManagerStyle::FVariantManagerStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.cpp, строка 11 · function

```
FVariantManagerStyle::FVariantManagerStyle()
```

AST · строки 11–65

```
11 Инициализирует — : FSlateStyleSet("VariantManagerEditorStyle")
13 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("VariantManager")))
15   Вызывает SetContentRoot(Plugin->GetContentDir())
19 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
20 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
21 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
22 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
25 Вызывает Set( "VariantManager.Panels.LightBackgroundColor", FLinearColor( FColor( 96, 96, 96, 255 ) ) )
28 Вызывает Set( "VariantManager.Panels.ContentBackgroundColor", FLinearColor( FColor( 62, 62, 62, 255 ) ) )
31 Вызывает Set( "VariantManager.Panels.HeaderBackgroundColor", FLinearColor( FColor( 48, 48, 48, 255 ) ) )
34 Вызывает Set( "VariantManager.Spacings.BorderThickness", 4.0f )
37 Вызывает Set( "VariantManager.Spacings.IndentAmount", 10.0f )
39 Вызывает Set( "VariantManager.Icon.Small", new IMAGE_BRUSH_SVG("VariantManager", Icon16x16) )
40 Вызывает Set( "VariantManager.Icon", new IMAGE_BRUSH_SVG("VariantManager_64", Icon64x64) )
41 Вызывает Set( "VariantManager.VariantSet", new IMAGE_BRUSH_SVG("VariantSet_64", Icon64x64) )
42 Вызывает Set( "VariantManager.VariantSet.Small", new IMAGE_BRUSH_SVG("VariantSet_16", Icon16x16) )
43 Вызывает Set( "VariantManager.Variant", new IMAGE_BRUSH_SVG("Variant_64", Icon64x64) )
44 Вызывает Set( "VariantManager.Variant.Small", new IMAGE_BRUSH_SVG("Variant_16", Icon16x16) )
46 Вызывает Set( "VariantManager.AddFunction", new IMAGE_BRUSH_SVG("AddFunction_16", Icon16x16) )
47 Вызывает Set( "VariantManager.AddBinding", new IMAGE_BRUSH_SVG("AddBinding_16", Icon16x16) )
49 Вызывает Set("VariantManager.AutoCapture.Icon", new IMAGE_BRUSH_SVG("AutoCapture", Icon20x20))
51 Вызывает SetContentRoot(FPaths::EngineContentDir())
53 Вызывает Set("VariantManager.IconFavorite", new IMAGE_BRUSH_SVG("/Slate/Starship/Common/Favorite", Icon16x16))
55 Объявляет — const FCheckBoxStyle RadioButtonStyle = FCheckBoxStyle() .SetUncheckedImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-off", Icon16x16)) .SetUncheckedHoveredImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-off", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUncheckedPressedImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-off", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-on", Icon16x16)) .SetCheckedHoveredImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-on", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedPressedImage(IMAGE_BRUSH_SVG("/Slate/Starship/CoreWidgets/CheckBox/radio-on", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)));
62 Вызывает Set("VariantManager.VariantRadioButton", RadioButtonStyle)
64 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-202642"></a>

## FVariantManagerStyle::GetAppStyleSetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.cpp, строка 67 · function

```
const FName FVariantManagerStyle::GetAppStyleSetName()
```

Возвращает результат FName с аргументами "VariantManagerEditorStyle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FName("VariantManagerEditorStyle")
```

<a id="sym-202643"></a>

## FVariantManagerStyle::FVariantManagerStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.h, строка 11 · prototype

```
FVariantManagerStyle::FVariantManagerStyle()
```

[Разбор связанной реализации](symbols-0203.md#sym-202641)

<a id="sym-202644"></a>

## FVariantManagerStyle::~FVariantManagerStyle

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.h, строка 13 · function

```
FVariantManagerStyle::~FVariantManagerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-202645"></a>

## FVariantManagerStyle::GetAppStyleSetName

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.h, строка 18 · prototype

```
const FName FVariantManagerStyle::GetAppStyleSetName()
```

[Разбор связанной реализации](symbols-0203.md#sym-202642)

<a id="sym-202646"></a>

## FVariantManagerStyle::Get

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerStyle.h, строка 20 · function

```
FVariantManagerStyle & FVariantManagerStyle::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FVariantManagerStyle Inst;
23 Возвращает Inst
```

<a id="sym-202647"></a>

## FVariantManagerUtils::RegisterForHotReload

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 22 · function

```
void FVariantManagerUtils::RegisterForHotReload()
```

AST · строки 22–25

```
24 Записывает в OnHotReloadHandle значение FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.AddStatic(&FVariantManagerUtils::InvalidateCache)
```

<a id="sym-202648"></a>

## FVariantManagerUtils::UnregisterForHotReload

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 27 · function

```
void FVariantManagerUtils::UnregisterForHotReload()
```

AST · строки 27–31

```
29 Вызывает FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.Remove(OnHotReloadHandle)
30 Вызывает OnHotReloadHandle.Reset()
```

<a id="sym-202649"></a>

## FVariantManagerUtils::IsBuiltInStructProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 33 · function

```
bool FVariantManagerUtils::IsBuiltInStructProperty(const FProperty * Property)
```

AST · строки 33–54

```
35 Объявляет — bool bIsBuiltIn = false;
37 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
38 Если (StructProp && StructProp->Struct)
40   Объявляет — FName StructName = StructProp->Struct->GetFName();
42   Записывает в bIsBuiltIn значение StructName == NAME_Rotator || StructName == NAME_Color || StructName == NAME_LinearColor || StructName == NAME_Vector || StructName == NAME_Quat || StructName == NAME_Vector4 || StructName == NAME_Vector2D || StructName == NAME_IntPoint
53 Возвращает bIsBuiltIn
```

<a id="sym-202650"></a>

## FVariantManagerUtils::IsWalkableStructProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 56 · function

```
bool FVariantManagerUtils::IsWalkableStructProperty(const FProperty * Property)
```

AST · строки 56–79

```
58 Объявляет — const static TSet<FName> WalkableStructNames { GET_STRUCT_NAME_CHECKED(PostProcessSettings), GET_STRUCT_NAME_CHECKED(CameraLookatTrackingSettings), GET_STRUCT_NAME_CHECKED(CameraFilmbackSettings), GET_STRUCT_NAME_CHECKED(CameraLensSettings), GET_STRUCT_NAME_CHECKED(CameraFocusSettings), GET_STRUCT_NAME_CHECKED(CameraTrackingFocusSettings) };
68 Объявляет — bool bIsWalkable = false;
70 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
71 Если (StructProp && StructProp->Struct)
73   Объявляет — FName StructName = StructProp->Struct->GetFName();
75   Записывает в bIsWalkable значение WalkableStructNames.Contains(StructName)
78 Возвращает bIsWalkable
```

<a id="sym-202651"></a>

## FVariantManagerUtils::GetOverrideMaterialsProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 81 · function

```
FArrayProperty * FVariantManagerUtils::GetOverrideMaterialsProperty()
```

AST · строки 81–89

```
83 Если (!OverrideMaterialsProperty)
85   Записывает в OverrideMaterialsProperty значение FindFProperty<FArrayProperty>( UMeshComponent::StaticClass(), GET_MEMBER_NAME_CHECKED( UMeshComponent, OverrideMaterials ) )
88 Возвращает OverrideMaterialsProperty
```

<a id="sym-202652"></a>

## FVariantManagerUtils::GetRelativeLocationProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 91 · function

```
FStructProperty * FVariantManagerUtils::GetRelativeLocationProperty()
```

AST · строки 91–99

```
93 Если (!RelativeLocationProperty)
95   Записывает в RelativeLocationProperty значение FindFProperty<FStructProperty>( USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName() )
98 Возвращает RelativeLocationProperty
```

<a id="sym-202653"></a>

## FVariantManagerUtils::GetRelativeRotationProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 101 · function

```
FStructProperty * FVariantManagerUtils::GetRelativeRotationProperty()
```

AST · строки 101–109

```
103 Если (!RelativeRotationProperty)
105   Записывает в RelativeRotationProperty значение FindFProperty<FStructProperty>( USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName() )
108 Возвращает RelativeRotationProperty
```

<a id="sym-202654"></a>

## FVariantManagerUtils::GetRelativeScale3DProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 111 · function

```
FStructProperty * FVariantManagerUtils::GetRelativeScale3DProperty()
```

AST · строки 111–119

```
113 Если (!RelativeScale3DProperty)
115   Записывает в RelativeScale3DProperty значение FindFProperty<FStructProperty>( USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName() )
118 Возвращает RelativeScale3DProperty
```

<a id="sym-202655"></a>

## FVariantManagerUtils::GetVisibilityProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 121 · function

```
FBoolProperty * FVariantManagerUtils::GetVisibilityProperty()
```

AST · строки 121–129

```
123 Если (!VisiblityProperty)
125   Записывает в VisiblityProperty значение FindFProperty<FBoolProperty>( USceneComponent::StaticClass(), USceneComponent::GetVisiblePropertyName() )
128 Возвращает VisiblityProperty
```

<a id="sym-202656"></a>

## FVariantManagerUtils::GetLightColorProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 131 · function

```
FStructProperty * FVariantManagerUtils::GetLightColorProperty()
```

AST · строки 131–139

```
133 Если (!LightColorProperty)
135   Записывает в LightColorProperty значение FindFProperty<FStructProperty>( ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED( ULightComponent, LightColor ) )
138 Возвращает LightColorProperty
```

<a id="sym-202657"></a>

## FVariantManagerUtils::InvalidateCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.cpp, строка 141 · function

```
void FVariantManagerUtils::InvalidateCache()
```

AST · строки 141–150

```
143 Записывает в OverrideMaterialsProperty значение nullptr
144 Записывает в RelativeLocationProperty значение nullptr
145 Записывает в RelativeRotationProperty значение nullptr
146 Записывает в RelativeScale3DProperty значение nullptr
147 Записывает в VisiblityProperty значение nullptr
148 Записывает в LightColorProperty значение nullptr
149 Записывает в DefaultLightColorProperty значение nullptr
```

<a id="sym-202658"></a>

## FVariantManagerUtils::RegisterForHotReload

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 19 · prototype

```
void FVariantManagerUtils::RegisterForHotReload()
```

[Разбор связанной реализации](symbols-0203.md#sym-202647)

Комментарий исходника

```
Invalidate our cached pointers whenever a hot reload happens, as the
classes that own those UPropertys might be reinstanced
```

<a id="sym-202659"></a>

## FVariantManagerUtils::UnregisterForHotReload

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 20 · prototype

```
void FVariantManagerUtils::UnregisterForHotReload()
```

[Разбор связанной реализации](symbols-0203.md#sym-202648)

<a id="sym-202660"></a>

## FVariantManagerUtils::IsBuiltInStructProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 24 · prototype

```
bool FVariantManagerUtils::IsBuiltInStructProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202649)

Комментарий исходника

```
Returns true if Property is a FStructProperty with a Struct
of type FVector, FColor, FRotator, FQuat, etc
```

<a id="sym-202661"></a>

## FVariantManagerUtils::IsWalkableStructProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 28 · prototype

```
bool FVariantManagerUtils::IsWalkableStructProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202650)

Комментарий исходника

```
Returns true if Property is a FStructProperty with a Struct
that the Variant Manager is allowed to capture specific properties from
```

<a id="sym-202662"></a>

## FVariantManagerUtils::GetOverrideMaterialsProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 31 · prototype

```
FArrayProperty * FVariantManagerUtils::GetOverrideMaterialsProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202651)

Комментарий исходника

```
Returns the OverrideMaterials property of the UMeshComponent class
```

<a id="sym-202663"></a>

## FVariantManagerUtils::GetRelativeLocationProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 34 · prototype

```
FStructProperty * FVariantManagerUtils::GetRelativeLocationProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202652)

Комментарий исходника

```
Returns the RelativeLocation property of the USceneComponent class
```

<a id="sym-202664"></a>

## FVariantManagerUtils::GetRelativeRotationProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 37 · prototype

```
FStructProperty * FVariantManagerUtils::GetRelativeRotationProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202653)

Комментарий исходника

```
Returns the RelativeRotation property of the USceneComponent class
```

<a id="sym-202665"></a>

## FVariantManagerUtils::GetRelativeScale3DProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 40 · prototype

```
FStructProperty * FVariantManagerUtils::GetRelativeScale3DProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202654)

Комментарий исходника

```
Returns the RelativeScale3D property of the USceneComponent class
```

<a id="sym-202666"></a>

## FVariantManagerUtils::GetVisibilityProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 43 · prototype

```
FBoolProperty * FVariantManagerUtils::GetVisibilityProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202655)

Комментарий исходника

```
Returns the bVisible property of the USceneComponent class
```

<a id="sym-202667"></a>

## FVariantManagerUtils::GetLightColorProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 46 · prototype

```
FStructProperty * FVariantManagerUtils::GetLightColorProperty()
```

[Разбор связанной реализации](symbols-0203.md#sym-202656)

Комментарий исходника

```
Returns the LightColor property of the ULightComponent class
```

<a id="sym-202668"></a>

## FVariantManagerUtils::InvalidateCache

Plugins/Enterprise/VariantManager/Source/VariantManager/Private/VariantManagerUtils.h, строка 50 · prototype

```
void FVariantManagerUtils::InvalidateCache()
```

[Разбор связанной реализации](symbols-0203.md#sym-202657)

Комментарий исходника

```
Invalidates all of our cached FProperty pointers
```

<a id="sym-202669"></a>

## FCapturableProperty::FCapturableProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/CapturableProperty.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FCapturableProperty::FCapturableProperty()
```

AST · строки 19–24

```
20 Инициализирует — : Checked(false) , Favorite(false) , CaptureType(EPropertyValueCategory::Undefined)
23 Пустое тело функции.
```

<a id="sym-202670"></a>

## FCapturableProperty::FCapturableProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/CapturableProperty.h, строка 25 · function

```
FCapturableProperty::FCapturableProperty(const FString & InDisplayName,const FPropertyPath & InPropPath,const TArray<FString> & InComponentNames,bool InChecked,FName InPropertySetterName,EPropertyValueCategory InCaptureType)
```

AST · строки 25–51

```
26 Инициализирует — : DisplayName(InDisplayName) , Prop(InPropPath) , Checked(InChecked) , Favorite(false) , CaptureType(InCaptureType) , ComponentNames(InComponentNames) , PropertySetterName(InPropertySetterName)
34 Объявляет — int32 Index = INDEX_NONE;
35 Записывает в PropertyName значение InDisplayName
37 Если (InDisplayName.FindLastChar(TEXT('/'), Index))
39   Если (Index >= 1 && InDisplayName.Len() > Index)
41     Записывает в SubPath значение InDisplayName.Left(Index).TrimStartAndEnd()
42     Записывает в PropertyName значение InDisplayName.Right(InDisplayName.Len() - Index - 1)
46 Если (SubPath.IsEmpty())
48   Записывает в SubPath значение TEXT("Actor")
49   Записывает в bIsActor значение true
```

<a id="sym-202671"></a>

## FCapturableProperty::ToCapturedPropSegmentArray

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/CapturableProperty.h, строка 67 · function

```
TArray<FCapturedPropSegment> FCapturableProperty::ToCapturedPropSegmentArray()
```

AST · строки 67–91

```
69 Объявляет — int32 NumSegs = Prop.GetNumProperties();
70 Вызывает check(ComponentNames.Num() == NumSegs)
72 Объявляет — TArray<FCapturedPropSegment> Result;
73 Вызывает Result.Reserve(NumSegs)
75 Цикл — for (int32 Index = 0; Index < NumSegs; Index++)
77   Объявляет — const FPropertyInfo& PropInfo = Prop.GetPropertyInfo(Index);
79   Объявляет — FString& ComponentName = ComponentNames[Index];
82   Объявляет — FCapturedPropSegment NewSegment;
83   Записывает в NewSegment.PropertyName значение PropInfo.Property->GetName()
84   Записывает в NewSegment.PropertyIndex значение ComponentName.IsEmpty() ? PropInfo.ArrayIndex : 0
85   Записывает в NewSegment.ComponentName значение ComponentName
87   Вызывает Result.Add(NewSegment)
90 Возвращает Result
```

<a id="sym-202672"></a>

## FVariantManager::FVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 31 · prototype

```
FVariantManager::FVariantManager()
```

[Разбор связанной реализации](symbols-0203.md#sym-202382)

<a id="sym-202673"></a>

## FVariantManager::~FVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 33 · prototype

```
FVariantManager::~FVariantManager()
```

[Разбор связанной реализации](symbols-0203.md#sym-202383)

<a id="sym-202674"></a>

## FVariantManager::Close

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 35 · prototype

```
void FVariantManager::Close()
```

[Разбор связанной реализации](symbols-0203.md#sym-202384)

<a id="sym-202675"></a>

## FVariantManager::InitVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 37 · prototype

```
void FVariantManager::InitVariantManager(ULevelVariantSets * InLevelVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202385)

<a id="sym-202676"></a>

## FVariantManager::CaptureNewProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 39 · prototype

```
void FVariantManager::CaptureNewProperties(const TArray<UVariantObjectBinding * > & Bindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202430)

<a id="sym-202677"></a>

## FVariantManager::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 40 · prototype

```
void FVariantManager::GetCapturableProperties(const TArray<AActor * > & Actors,TArray<TSharedPtr<FCapturableProperty>> & OutProperties,FString TargetPropertyPath=FString (),bool bCaptureAllArrayIndices=true)
```

[Разбор связанной реализации](symbols-0203.md#sym-202431)

<a id="sym-202678"></a>

## FVariantManager::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 41 · prototype

```
void FVariantManager::GetCapturableProperties(const TArray<UClass * > & Classes,TArray<TSharedPtr<FCapturableProperty>> & OutProperties,FString TargetPropertyPath=FString (),bool bCaptureAllArrayIndices=true)
```

[Разбор связанной реализации](symbols-0203.md#sym-202432)

<a id="sym-202679"></a>

## FVariantManager::GetOrCreateDirectorBlueprint

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 45 · prototype

```
UBlueprint * FVariantManager::GetOrCreateDirectorBlueprint(ULevelVariantSets * InLevelVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202386)

Комментарий исходника

```
Sets up the blueprint class deriving from the function director that we'll use.
Do this here as it uses editor-only code
```

<a id="sym-202680"></a>

## FVariantManager::CreateDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 46 · prototype

```
UK2Node_FunctionEntry * FVariantManager::CreateDirectorFunction(ULevelVariantSets * InLevelVariantSets,FName InFunctionName,UClass * PinClassType,bool bCreateWithArguments)
```

[Разбор связанной реализации](symbols-0203.md#sym-202387)

<a id="sym-202681"></a>

## FVariantManager::CreateDirectorFunctionFromFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 47 · prototype

```
UK2Node_FunctionEntry * FVariantManager::CreateDirectorFunctionFromFunction(UFunction * QuickBindFunction,UClass * PinClassType,bool bCreateWithArguments)
```

[Разбор связанной реализации](symbols-0203.md#sym-202388)

<a id="sym-202682"></a>

## FVariantManager::CreateFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 48 · prototype

```
void FVariantManager::CreateFunctionCaller(const TArray<UVariantObjectBinding * > & Bindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202389)

<a id="sym-202683"></a>

## FVariantManager::AddPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 51 · prototype

```
void FVariantManager::AddPropertyCaptures(const TArray<UPropertyValue * > & OfThisProperty,UVariantObjectBinding * ToThisBinding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202390)

Комментарий исходника

```
Adds existing items to existing containers
```

<a id="sym-202684"></a>

## FVariantManager::AddObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 52 · prototype

```
void FVariantManager::AddObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant,int32 InsertionIndex=INDEX_NONE,bool bReplaceOld=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202391)

<a id="sym-202685"></a>

## FVariantManager::AddVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 53 · prototype

```
void FVariantManager::AddVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202392)

<a id="sym-202686"></a>

## FVariantManager::AddVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 54 · prototype

```
void FVariantManager::AddVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVarSets,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202393)

<a id="sym-202687"></a>

## FVariantManager::AddFunctionCallers

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 55 · prototype

```
void FVariantManager::AddFunctionCallers(const TArray<FFunctionCaller> & Functions,UVariantObjectBinding * Binding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202394)

<a id="sym-202688"></a>

## FVariantManager::RemovePropertyCapturesFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 58 · prototype

```
void FVariantManager::RemovePropertyCapturesFromParent(const TArray<UPropertyValue * > & ThisProp)
```

[Разбор связанной реализации](symbols-0203.md#sym-202395)

Комментарий исходника

```
Removes existing items from existing containers
```

<a id="sym-202689"></a>

## FVariantManager::RemoveObjectBindingsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 59 · prototype

```
void FVariantManager::RemoveObjectBindingsFromParent(const TArray<UVariantObjectBinding * > & ThisBinding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202396)

<a id="sym-202690"></a>

## FVariantManager::RemoveVariantsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 60 · prototype

```
void FVariantManager::RemoveVariantsFromParent(const TArray<UVariant * > & ThisVariant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202397)

<a id="sym-202691"></a>

## FVariantManager::RemoveVariantSetsFromParent

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 61 · prototype

```
void FVariantManager::RemoveVariantSetsFromParent(const TArray<UVariantSet * > & ThisVariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202398)

<a id="sym-202692"></a>

## FVariantManager::RemoveFunctionCallers

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 62 · prototype

```
void FVariantManager::RemoveFunctionCallers(const TArray<FFunctionCaller * > & TheseCallers,UVariantObjectBinding * FromThisBinding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202399)

<a id="sym-202693"></a>

## FVariantManager::MoveObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 65 · prototype

```
void FVariantManager::MoveObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202400)

Комментарий исходника

```
Remove existing items from their parents and add them to existing containers
```

<a id="sym-202694"></a>

## FVariantManager::MoveVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 66 · prototype

```
void FVariantManager::MoveVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202401)

<a id="sym-202695"></a>

## FVariantManager::MoveVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 67 · prototype

```
void FVariantManager::MoveVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVariantSets,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202402)

<a id="sym-202696"></a>

## FVariantManager::DuplicateObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 70 · prototype

```
void FVariantManager::DuplicateObjectBindings(const TArray<UVariantObjectBinding * > & TheseBindings,UVariant * ToThisVariant,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202403)

Комментарий исходника

```
Duplicate existing items to existing containers
```

<a id="sym-202697"></a>

## FVariantManager::DuplicateVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 71 · prototype

```
void FVariantManager::DuplicateVariants(const TArray<UVariant * > & TheseVariants,UVariantSet * ToThisVariantSet,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202404)

<a id="sym-202698"></a>

## FVariantManager::DuplicateVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 72 · prototype

```
void FVariantManager::DuplicateVariantSets(const TArray<UVariantSet * > & TheseVariantSets,ULevelVariantSets * ToThisLevelVarSets,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202405)

<a id="sym-202699"></a>

## FVariantManager::MergeObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 75 · prototype

```
void FVariantManager::MergeObjectBindings(const UVariantObjectBinding * ThisBinding,UVariantObjectBinding * IntoThisBinding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202407)

Комментарий исходника

```
Adds all children from one container to the other container, if it doesn't already have them
```

<a id="sym-202700"></a>

## FVariantManager::MergeVariants

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 76 · prototype

```
void FVariantManager::MergeVariants(const UVariant * ThisVar,UVariant * IntoThisVar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202408)

<a id="sym-202701"></a>

## FVariantManager::CreatePropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 79 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreatePropertyCaptures(const TArray<TSharedPtr<FCapturableProperty>> & OfTheseProperties,const TArray<UVariantObjectBinding * > & InTheseBindings,bool bSilenceWarnings=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202406)

Комментарий исходника

```
Creates new items and add them to existing containers
```

<a id="sym-202702"></a>

## FVariantManager::CreateTransformPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 80 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateTransformPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202409)

<a id="sym-202703"></a>

## FVariantManager::CreateLocationPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 81 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateLocationPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202410)

<a id="sym-202704"></a>

## FVariantManager::CreateRotationPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 82 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateRotationPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202411)

<a id="sym-202705"></a>

## FVariantManager::CreateScale3DPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 83 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateScale3DPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202412)

<a id="sym-202706"></a>

## FVariantManager::CreateVisibilityPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 84 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateVisibilityPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202413)

<a id="sym-202707"></a>

## FVariantManager::CreateMaterialPropertyCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 85 · prototype

```
TArray<UPropertyValue * > FVariantManager::CreateMaterialPropertyCaptures(const TArray<UVariantObjectBinding * > & InTheseBindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202414)

<a id="sym-202708"></a>

## FVariantManager::CreateObjectBindings

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 86 · prototype

```
TArray<UVariantObjectBinding * > FVariantManager::CreateObjectBindings(const TArray<AActor * > & OfTheseActors,const TArray<UVariant * > & InTheseVariants,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202415)

<a id="sym-202709"></a>

## FVariantManager::CreateObjectBindingsAndCaptures

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 87 · prototype

```
TArray<UVariantObjectBinding * > FVariantManager::CreateObjectBindingsAndCaptures(const TArray<AActor * > & OfTheseActors,const TArray<UVariant * > & InTheseVariants,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202417)

<a id="sym-202710"></a>

## FVariantManager::CreateVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 88 · prototype

```
UVariant * FVariantManager::CreateVariant(UVariantSet * InThisVariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202419)

<a id="sym-202711"></a>

## FVariantManager::CreateVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 89 · prototype

```
UVariantSet * FVariantManager::CreateVariantSet(ULevelVariantSets * InThisLevelVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202420)

<a id="sym-202712"></a>

## FVariantManager::GetVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 93 · prototype

```
TArray<FObjectThumbnail * > FVariantManager::GetVariantThumbnails(const TArray<UVariant * > SrcArray)
```

[Разбор связанной реализации](symbols-0203.md#sym-202421)

Комментарий исходника

```
Thumbnail operations
Returns one for each variant. These can be nullptr
```

<a id="sym-202713"></a>

## FVariantManager::SetVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 95 · prototype

```
void FVariantManager::SetVariantThumbnails(const TArray<FObjectThumbnail * > Thumbnails,const TArray<UVariant * > Variants)
```

[Разбор связанной реализации](symbols-0203.md#sym-202422)

Комментарий исходника

```
Expects one for each variant. Accepts nullptr (will clear any previous thumbnail when setting)
```

<a id="sym-202714"></a>

## FVariantManager::CopyVariantThumbnails

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 96 · prototype

```
void FVariantManager::CopyVariantThumbnails(TArray<UVariant * > DstArray,const TArray<UVariant * > SrcArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 449](symbols-0203.md#sym-202404) · [строка 471](symbols-0203.md#sym-202405)

<a id="sym-202715"></a>

## FVariantManager::RecordProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 99 · prototype

```
void FVariantManager::RecordProperty(UPropertyValue * Prop) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202424)

Комментарий исходника

```
Captured property handling
```

<a id="sym-202716"></a>

## FVariantManager::ApplyProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 100 · prototype

```
void FVariantManager::ApplyProperty(UPropertyValue * Prop) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202425)

<a id="sym-202717"></a>

## FVariantManager::CallDirectorFunction

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 103 · prototype

```
void FVariantManager::CallDirectorFunction(FName FunctionName,UVariantObjectBinding * TargetObject) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202426)

Комментарий исходника

```
Function handling
```

<a id="sym-202718"></a>

## FVariantManager::PostUndo

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 106 · prototype

```
void FVariantManager::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0203.md#sym-202429)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-202719"></a>

## FVariantManager::PostRedo

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 107 · function

```
void FVariantManager::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает PostUndo(bSuccess)
```

<a id="sym-202720"></a>

## FVariantManager::CanAddActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 113 · prototype

```
void FVariantManager::CanAddActorsToVariant(const TArray<TWeakObjectPtr<AActor>> & InActors,const UVariant * InVariant,TArray<TWeakObjectPtr<AActor>> & OutActorsWeCanAdd)
```

[Разбор связанной реализации](symbols-0203.md#sym-202427)

Комментарий исходника

```
Returns which actors we can add to an existing UVariant, since we only allow one per actor per variant
We can force add/replace with AddObjectBindings, but this allows us to check how many will be added, which
is used for tooltips and feedback
```

<a id="sym-202721"></a>

## FVariantManager::CanAddActorsToVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 114 · prototype

```
void FVariantManager::CanAddActorsToVariant(const TArray<UObject * > & InActors,const UVariant * InVariant,TArray<UObject * > & OutActorsWeCanAdd)
```

[Разбор связанной реализации](symbols-0203.md#sym-202428)

<a id="sym-202722"></a>

## FVariantManager::GetVariantManagerWidget

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 116 · prototype

```
TSharedPtr<SVariantManager> FVariantManager::GetVariantManagerWidget()
```

[Разбор связанной реализации](symbols-0203.md#sym-202433)

<a id="sym-202723"></a>

## FVariantManager::GetCurrentLevelVariantSets

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 118 · function

```
ULevelVariantSets * FVariantManager::GetCurrentLevelVariantSets()
```

Возвращает результат CurrentLevelVariantSets.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает CurrentLevelVariantSets.Get()
```

<a id="sym-202724"></a>

## FVariantManager::GetNodeTree

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 124 · function

```
TSharedRef<FVariantManagerNodeTree> FVariantManager::GetNodeTree()
```

AST · строки 124–127

```
126 Возвращает NodeTree
```

<a id="sym-202725"></a>

## FVariantManager::GetSelection

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 129 · function

```
FVariantManagerSelection & FVariantManager::GetSelection()
```

Границы Ctags · строки 129–132

```
131 Возвращает Selection.ToSharedRef().Get()
```

<a id="sym-202726"></a>

## FVariantManager::AddReferencedObjects

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 135 · prototype

```
void FVariantManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0203.md#sym-202434)

Комментарий исходника

```
~ FGCObject Interface
```

<a id="sym-202727"></a>

## FVariantManager::GetReferencerName

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManager.h, строка 136 · function

```
FString FVariantManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FVariantManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает TEXT("FVariantManager")
```

<a id="sym-202728"></a>

## UVariantManagerBlueprintLibrary::GetVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 40 · prototype

```
FVariantManager & UVariantManagerBlueprintLibrary::GetVariantManager()
```

[Разбор связанной реализации](symbols-0203.md#sym-202436)

Комментарий исходника

```
Gets or initializes and returns Variant Manager
```

<a id="sym-202729"></a>

## UVariantManagerBlueprintLibrary::CreateLevelVariantSetsAsset

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 46 · prototype

```
ULevelVariantSets * UVariantManagerBlueprintLibrary::CreateLevelVariantSetsAsset(const FString & AssetName,const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0203.md#sym-202437)

Комментарий исходника

```
Creates a new LevelVariantSetsAsset named AssetName (e.g. 'MyLevelVariantSets') in the content path AssetPath (e.g. '/Game')
```

<a id="sym-202730"></a>

## UVariantManagerBlueprintLibrary::CreateLevelVariantSetsActor

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 50 · prototype

```
ALevelVariantSetsActor * UVariantManagerBlueprintLibrary::CreateLevelVariantSetsActor(ULevelVariantSets * LevelVariantSetsAsset)
```

[Разбор связанной реализации](symbols-0203.md#sym-202438)

Комментарий исходника

```
Creates a new ALevelVariantSetsActor in the current scene and assigns LevelVariantSetsAsset to it
```

<a id="sym-202731"></a>

## UVariantManagerBlueprintLibrary::GetCapturableProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 55 · prototype

```
TArray<FString> UVariantManagerBlueprintLibrary::GetCapturableProperties(UObject * ActorOrClass)
```

[Разбор связанной реализации](symbols-0203.md#sym-202451)

Комментарий исходника

```
Returns a property path for all the properties we can capture for an actor. Will also
handle receiving the actor's class instead.
```

<a id="sym-202732"></a>

## UVariantManagerBlueprintLibrary::AddVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 62 · prototype

```
void UVariantManagerBlueprintLibrary::AddVariantSet(ULevelVariantSets * LevelVariantSets,UVariantSet * VariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202439)

Комментарий исходника

```
Adds VariantSet to the LevelVariantSets' list of VariantSets
```

<a id="sym-202733"></a>

## UVariantManagerBlueprintLibrary::AddVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 66 · prototype

```
void UVariantManagerBlueprintLibrary::AddVariant(UVariantSet * VariantSet,UVariant * Variant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202440)

Комментарий исходника

```
Adds Variant to the VariantSet's list of Variants
```

<a id="sym-202734"></a>

## UVariantManagerBlueprintLibrary::AddActorBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 70 · prototype

```
void UVariantManagerBlueprintLibrary::AddActorBinding(UVariant * Variant,AActor * Actor)
```

[Разбор связанной реализации](symbols-0203.md#sym-202441)

Комментарий исходника

```
Binds the Actor to the Variant, internally creating a VariantObjectBinding
```

<a id="sym-202735"></a>

## UVariantManagerBlueprintLibrary::CaptureProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 75 · prototype

```
UPropertyValue * UVariantManagerBlueprintLibrary::CaptureProperty(UVariant * Variant,AActor * Actor,FString PropertyPath)
```

[Разбор связанной реализации](symbols-0203.md#sym-202452)

Комментарий исходника

```
Finds the actor binding to Actor within Variant and tries capturing a property with PropertyPath
Returns the captured UPropertyValue if succeeded or nullptr if it failed.
```

<a id="sym-202736"></a>

## UVariantManagerBlueprintLibrary::AddDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 80 · prototype

```
int32 UVariantManagerBlueprintLibrary::AddDependency(UVariant * Variant,FVariantDependency & Dependency)
```

[Разбор связанной реализации](symbols-0203.md#sym-202453)

<a id="sym-202737"></a>

## UVariantManagerBlueprintLibrary::SetDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 83 · prototype

```
void UVariantManagerBlueprintLibrary::SetDependency(UVariant * Variant,int32 Index,FVariantDependency & Dependency)
```

[Разбор связанной реализации](symbols-0203.md#sym-202454)

<a id="sym-202738"></a>

## UVariantManagerBlueprintLibrary::DeleteDependency

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 86 · prototype

```
void UVariantManagerBlueprintLibrary::DeleteDependency(UVariant * Variant,int32 Index)
```

[Разбор связанной реализации](symbols-0203.md#sym-202455)

<a id="sym-202739"></a>

## UVariantManagerBlueprintLibrary::GetDependencies

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 89 · prototype

```
TArray<FVariantDependency> UVariantManagerBlueprintLibrary::GetDependencies(UVariant * Variant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202456)

<a id="sym-202740"></a>

## UVariantManagerBlueprintLibrary::GetCapturedProperties

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 96 · prototype

```
TArray<UPropertyValue * > UVariantManagerBlueprintLibrary::GetCapturedProperties(UVariant * Variant,AActor * Actor)
```

[Разбор связанной реализации](symbols-0203.md#sym-202457)

Комментарий исходника

```
Returns which properties have been captured for this actor in Variant
```

<a id="sym-202741"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantSet

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 103 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveVariantSet(ULevelVariantSets * LevelVariantSets,UVariantSet * VariantSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202442)

Комментарий исходника

```
Removes VariantSet from LevelVariantSets, if that is its parent
```

<a id="sym-202742"></a>

## UVariantManagerBlueprintLibrary::RemoveVariant

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 107 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveVariant(UVariantSet * VariantSet,UVariant * Variant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202443)

Комментарий исходника

```
Removes Variant from VariantSet, if that is its parent
```

<a id="sym-202743"></a>

## UVariantManagerBlueprintLibrary::RemoveActorBinding

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 111 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveActorBinding(UVariant * Variant,AActor * Actor)
```

[Разбор связанной реализации](symbols-0203.md#sym-202444)

Комментарий исходника

```
Removes an actor binding to Actor from Variant, if it exists
```

<a id="sym-202744"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedProperty

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 115 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveCapturedProperty(UVariant * Variant,AActor * Actor,UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202458)

Комментарий исходника

```
Removes a property capture from an actor binding within Variant, if it exists
```

<a id="sym-202745"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantSetByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 122 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveVariantSetByName(ULevelVariantSets * LevelVariantSets,const FString & VariantSetName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202445)

Комментарий исходника

```
Looks for a variant set with VariantSetName within LevelVariantSets and removes it, if it exists
```

<a id="sym-202746"></a>

## UVariantManagerBlueprintLibrary::RemoveVariantByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 126 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveVariantByName(UVariantSet * VariantSet,const FString & VariantName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202446)

Комментарий исходника

```
Looks for a variant with VariantName within VariantSet and removes it, if it exists
```

<a id="sym-202747"></a>

## UVariantManagerBlueprintLibrary::RemoveActorBindingByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 130 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveActorBindingByName(UVariant * Variant,const FString & ActorName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202447)

Комментарий исходника

```
Looks for an actor binding to an actor with ActorLabel within Variant and removes it, if it exists
```

<a id="sym-202748"></a>

## UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 134 · prototype

```
void UVariantManagerBlueprintLibrary::RemoveCapturedPropertyByName(UVariant * Variant,AActor * Actor,FString PropertyPath)
```

[Разбор связанной реализации](symbols-0203.md#sym-202459)

Комментарий исходника

```
Removes property capture with PropertyPath from Actor's binding within Variant, if it exists
```

<a id="sym-202749"></a>

## UVariantManagerBlueprintLibrary::Record

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 141 · prototype

```
void UVariantManagerBlueprintLibrary::Record(UPropertyValue * PropVal)
```

[Разбор связанной реализации](symbols-0203.md#sym-202448)

Комментарий исходника

```
Records new data for PropVal from the actor from which it was captured
```

<a id="sym-202750"></a>

## UVariantManagerBlueprintLibrary::Apply

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 145 · prototype

```
void UVariantManagerBlueprintLibrary::Apply(UPropertyValue * PropVal)
```

[Разбор связанной реализации](symbols-0203.md#sym-202449)

Комментарий исходника

```
Applies the recorded data from PropVal to the actor from which it was captured
```

<a id="sym-202751"></a>

## UVariantManagerBlueprintLibrary::GetPropertyTypeString

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 149 · prototype

```
FString UVariantManagerBlueprintLibrary::GetPropertyTypeString(UPropertyValue * PropVal)
```

[Разбор связанной реализации](symbols-0203.md#sym-202450)

Комментарий исходника

```
This allows the scripting language to get the type of the C++ property its dealing with
```

<a id="sym-202752"></a>

## UVariantManagerBlueprintLibrary::SetValueBool

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 154 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueBool(UPropertyValue * Property,bool InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202465)

<a id="sym-202753"></a>

## UVariantManagerBlueprintLibrary::GetValueBool

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 157 · prototype

```
bool UVariantManagerBlueprintLibrary::GetValueBool(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202466)

<a id="sym-202754"></a>

## UVariantManagerBlueprintLibrary::SetValueInt

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 160 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueInt(UPropertyValue * Property,int32 InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202467)

<a id="sym-202755"></a>

## UVariantManagerBlueprintLibrary::GetValueInt

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 163 · prototype

```
int32 UVariantManagerBlueprintLibrary::GetValueInt(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202468)

<a id="sym-202756"></a>

## UVariantManagerBlueprintLibrary::SetValueFloat

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 166 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueFloat(UPropertyValue * Property,float InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202469)

<a id="sym-202757"></a>

## UVariantManagerBlueprintLibrary::GetValueFloat

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 169 · prototype

```
float UVariantManagerBlueprintLibrary::GetValueFloat(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202470)

<a id="sym-202758"></a>

## UVariantManagerBlueprintLibrary::SetValueObject

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 172 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueObject(UPropertyValue * Property,UObject * InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202471)

<a id="sym-202759"></a>

## UVariantManagerBlueprintLibrary::GetValueObject

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 175 · prototype

```
UObject * UVariantManagerBlueprintLibrary::GetValueObject(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202472)

<a id="sym-202760"></a>

## UVariantManagerBlueprintLibrary::SetValueString

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 178 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueString(UPropertyValue * Property,const FString & InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202473)

<a id="sym-202761"></a>

## UVariantManagerBlueprintLibrary::GetValueString

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 181 · prototype

```
FString UVariantManagerBlueprintLibrary::GetValueString(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202474)

<a id="sym-202762"></a>

## UVariantManagerBlueprintLibrary::SetValueRotator

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 184 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueRotator(UPropertyValue * Property,FRotator InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202475)

<a id="sym-202763"></a>

## UVariantManagerBlueprintLibrary::GetValueRotator

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 187 · prototype

```
FRotator UVariantManagerBlueprintLibrary::GetValueRotator(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202476)

<a id="sym-202764"></a>

## UVariantManagerBlueprintLibrary::SetValueColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 190 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueColor(UPropertyValue * Property,FColor InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202477)

<a id="sym-202765"></a>

## UVariantManagerBlueprintLibrary::GetValueColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 193 · prototype

```
FColor UVariantManagerBlueprintLibrary::GetValueColor(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202478)

<a id="sym-202766"></a>

## UVariantManagerBlueprintLibrary::SetValueLinearColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 196 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueLinearColor(UPropertyValue * Property,FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202479)

<a id="sym-202767"></a>

## UVariantManagerBlueprintLibrary::GetValueLinearColor

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 199 · prototype

```
FLinearColor UVariantManagerBlueprintLibrary::GetValueLinearColor(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202480)

<a id="sym-202768"></a>

## UVariantManagerBlueprintLibrary::SetValueVector

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 202 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueVector(UPropertyValue * Property,FVector InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202481)

<a id="sym-202769"></a>

## UVariantManagerBlueprintLibrary::GetValueVector

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 205 · prototype

```
FVector UVariantManagerBlueprintLibrary::GetValueVector(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202482)

<a id="sym-202770"></a>

## UVariantManagerBlueprintLibrary::SetValueQuat

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 208 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueQuat(UPropertyValue * Property,FQuat InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202483)

<a id="sym-202771"></a>

## UVariantManagerBlueprintLibrary::GetValueQuat

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 211 · prototype

```
FQuat UVariantManagerBlueprintLibrary::GetValueQuat(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202484)

<a id="sym-202772"></a>

## UVariantManagerBlueprintLibrary::SetValueVector4

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 214 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueVector4(UPropertyValue * Property,FVector4 InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202485)

<a id="sym-202773"></a>

## UVariantManagerBlueprintLibrary::GetValueVector4

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 217 · prototype

```
FVector4 UVariantManagerBlueprintLibrary::GetValueVector4(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202486)

<a id="sym-202774"></a>

## UVariantManagerBlueprintLibrary::SetValueVector2D

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 220 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueVector2D(UPropertyValue * Property,FVector2D InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202487)

<a id="sym-202775"></a>

## UVariantManagerBlueprintLibrary::GetValueVector2D

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 223 · prototype

```
FVector2D UVariantManagerBlueprintLibrary::GetValueVector2D(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202488)

<a id="sym-202776"></a>

## UVariantManagerBlueprintLibrary::SetValueIntPoint

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 226 · prototype

```
void UVariantManagerBlueprintLibrary::SetValueIntPoint(UPropertyValue * Property,FIntPoint InValue)
```

[Разбор связанной реализации](symbols-0203.md#sym-202489)

<a id="sym-202777"></a>

## UVariantManagerBlueprintLibrary::GetValueIntPoint

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 229 · prototype

```
FIntPoint UVariantManagerBlueprintLibrary::GetValueIntPoint(UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0203.md#sym-202490)

<a id="sym-202778"></a>

## UVariantManagerBlueprintLibrary::GetOrCreateDirectorBlueprint

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 232 · prototype

```
UBlueprint * UVariantManagerBlueprintLibrary::GetOrCreateDirectorBlueprint(UVariant * Variant)
```

[Разбор связанной реализации](symbols-0203.md#sym-202491)

<a id="sym-202779"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerNames

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 235 · prototype

```
TArray<FName> UVariantManagerBlueprintLibrary::GetFunctionCallerNames(UVariant * Variant,AActor * Actor)
```

[Разбор связанной реализации](symbols-0203.md#sym-202492)

<a id="sym-202780"></a>

## UVariantManagerBlueprintLibrary::GetFunctionCallerArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 238 · prototype

```
bool UVariantManagerBlueprintLibrary::GetFunctionCallerArguments(UVariant * Variant,AActor * Actor,FName FunctionName,TMap<FName,FString> & Arguments)
```

[Разбор связанной реализации](symbols-0203.md#sym-202494)

<a id="sym-202781"></a>

## UVariantManagerBlueprintLibrary::CreateFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 241 · prototype

```
bool UVariantManagerBlueprintLibrary::CreateFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName,EVariantFunctionCallerSignature Signature)
```

[Разбор связанной реализации](symbols-0203.md#sym-202496)

<a id="sym-202782"></a>

## UVariantManagerBlueprintLibrary::AddFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 244 · prototype

```
bool UVariantManagerBlueprintLibrary::AddFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202497)

<a id="sym-202783"></a>

## UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 247 · prototype

```
bool UVariantManagerBlueprintLibrary::UpdateFunctionCallerArguments(UVariant * Variant,AActor * Actor,FName FunctionName,const TMap<FName,FString> & Arguments)
```

[Разбор связанной реализации](symbols-0203.md#sym-202499)

<a id="sym-202784"></a>

## UVariantManagerBlueprintLibrary::RemoveFunctionCaller

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 250 · prototype

```
bool UVariantManagerBlueprintLibrary::RemoveFunctionCaller(UVariant * Variant,AActor * Actor,FName FunctionName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202501)

<a id="sym-202785"></a>

## UVariantManagerBlueprintLibrary::CheckTheFunctionSignature

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerBlueprintLibrary.h, строка 253 · prototype

```
bool UVariantManagerBlueprintLibrary::CheckTheFunctionSignature(UVariant * Variant,AActor * BoundActor,FName FunctionName,EVariantFunctionCallerSignature Signature)
```

[Разбор связанной реализации](symbols-0203.md#sym-202506)

<a id="sym-202786"></a>

## IVariantManagerModule::Get

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerModule.h, строка 15 · function

```
IVariantManagerModule & IVariantManagerModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<IVariantManagerModule>(VARIANTMANAGERMODULE_MODULE_NAME)
```

<a id="sym-202787"></a>

## IVariantManagerModule::IsAvailable

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerModule.h, строка 20 · function

```
bool IVariantManagerModule::IsAvailable()
```

AST · строки 20–23

```
22 Возвращает FModuleManager::Get().IsModuleLoaded(VARIANTMANAGERMODULE_MODULE_NAME)
```

<a id="sym-202788"></a>

## IVariantManagerModule::CreateVariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/Public/VariantManagerModule.h, строка 25 · prototype

```
TSharedRef<FVariantManager> IVariantManagerModule::CreateVariantManager(ULevelVariantSets * InLevelVariantSets)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-202789"></a>

## FFunctionCaller::GetFunctionEntry

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 19 · function

```
UK2Node_FunctionEntry * FFunctionCaller::GetFunctionEntry() const
```

AST · строки 19–22

```
21 Возвращает CastChecked<UK2Node_FunctionEntry>(FunctionEntry.Get(), ECastCheckedType::NullAllowed)
```

<a id="sym-202790"></a>

## FFunctionCaller::SetFunctionEntry

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 24 · function

```
void FFunctionCaller::SetFunctionEntry(UK2Node_FunctionEntry * InFunctionEntry)
```

AST · строки 24–28

```
26 Записывает в FunctionEntry значение InFunctionEntry
27 Вызывает CacheFunctionName()
```

<a id="sym-202791"></a>

## FFunctionCaller::CanHaveArguments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 30 · function

```
bool FFunctionCaller::CanHaveArguments() const
```

AST · строки 30–41

```
32 Если (IsBoundToBlueprint())
34   Если (UK2Node_FunctionEntry* Function = GetFunctionEntry())
36     Возвращает CanHaveArguments(Function)
40 Возвращает false
```

<a id="sym-202792"></a>

## __anon03221d4e0111::IsTargetPinValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 45 · function

```
bool __anon03221d4e0111::IsTargetPinValid(const TSharedPtr<FUserPinInfo> & TargetPin)
```

AST · строки 45–51

```
47 Возвращает TargetPin.IsValid() && !TargetPin->PinType.bIsReference && (TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object || TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
```

<a id="sym-202793"></a>

## __anon03221d4e0111::IsLevelVariantSetsPinValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 53 · function

```
bool __anon03221d4e0111::IsLevelVariantSetsPinValid(const TSharedPtr<FUserPinInfo> & TargetPin)
```

AST · строки 53–59

```
55 Возвращает TargetPin.IsValid() && !TargetPin->PinType.bIsReference && TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && TargetPin->PinType.PinSubCategoryObject == ULevelVariantSets::StaticClass()
```

<a id="sym-202794"></a>

## __anon03221d4e0111::IsVariantSetPinValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 61 · function

```
bool __anon03221d4e0111::IsVariantSetPinValid(const TSharedPtr<FUserPinInfo> & TargetPin)
```

AST · строки 61–67

```
63 Возвращает TargetPin.IsValid() && !TargetPin->PinType.bIsReference && TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && TargetPin->PinType.PinSubCategoryObject == UVariantSet::StaticClass()
```

<a id="sym-202795"></a>

## __anon03221d4e0111::IsVariantPinValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 69 · function

```
bool __anon03221d4e0111::IsVariantPinValid(const TSharedPtr<FUserPinInfo> & TargetPin)
```

AST · строки 69–75

```
71 Возвращает TargetPin.IsValid() && !TargetPin->PinType.bIsReference && TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && TargetPin->PinType.PinSubCategoryObject == UVariant::StaticClass()
```

<a id="sym-202796"></a>

## __anon03221d4e0111::IsArgumentsPinValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 77 · function

```
bool __anon03221d4e0111::IsArgumentsPinValid(const TSharedPtr<FUserPinInfo> & TargetPin)
```

AST · строки 77–84

```
79 Возвращает TargetPin.IsValid() && !TargetPin->PinType.bIsReference && TargetPin->PinType.IsMap() && TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name && TargetPin->PinType.PinValueType.TerminalCategory == UEdGraphSchema_K2::PC_String
```

<a id="sym-202797"></a>

## FFunctionCaller::CanHaveArguments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 88 · function

```
bool FFunctionCaller::CanHaveArguments(UK2Node_FunctionEntry * Function)
```

AST · строки 88–116

```
90 Если (Function)
92   Если (Function->UserDefinedPins.Num() == 2)
94     Объявляет — TSharedPtr<FUserPinInfo> TargetPin = Function->UserDefinedPins[0];
95     Объявляет — TSharedPtr<FUserPinInfo> ArgumentsPin = Function->UserDefinedPins[1];
97     Возвращает IsTargetPinValid(TargetPin) && IsArgumentsPinValid(ArgumentsPin)
99   Иначе
99     Если (Function->UserDefinedPins.Num() == 5)
101       Объявляет — TSharedPtr<FUserPinInfo> TargetPin = Function->UserDefinedPins[0];
102       Объявляет — TSharedPtr<FUserPinInfo> LevelVariantSetsPin = Function->UserDefinedPins[1];
103       Объявляет — TSharedPtr<FUserPinInfo> VariantSetPin = Function->UserDefinedPins[2];
104       Объявляет — TSharedPtr<FUserPinInfo> VariantPin = Function->UserDefinedPins[3];
105       Объявляет — TSharedPtr<FUserPinInfo> ArgumentsPin = Function->UserDefinedPins[4];
107       Возвращает IsTargetPinValid(TargetPin) && IsLevelVariantSetsPinValid(LevelVariantSetsPin) && IsVariantSetPinValid(VariantSetPin) && IsVariantPinValid(VariantPin) && IsArgumentsPinValid(ArgumentsPin)
115 Возвращает false
```

<a id="sym-202798"></a>

## FFunctionCaller::IsBoundToBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 118 · function

```
bool FFunctionCaller::IsBoundToBlueprint() const
```

AST · строки 118–121

```
120 Возвращает IsValidFunction(GetFunctionEntry())
```

<a id="sym-202799"></a>

## FFunctionCaller::IsValidFunction

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 123 · function

```
bool FFunctionCaller::IsValidFunction(UK2Node_FunctionEntry * Function)
```

AST · строки 123–172

```
125 Если (!IsValid(Function) || !IsValid(Function->GetGraph()))
127   Возвращает false
129 Иначе
129   Если (Function->UserDefinedPins.Num() == 0)
131     Возвращает true
133   Иначе
133     Если (Function->UserDefinedPins.Num() == 1)
135       Возвращает IsTargetPinValid(Function->UserDefinedPins[0])
137     Иначе
137       Если (Function->UserDefinedPins.Num() == 2)
139         Объявляет — TSharedPtr<FUserPinInfo> TargetPin = Function->UserDefinedPins[0];
140         Объявляет — TSharedPtr<FUserPinInfo> ArgumentsPin = Function->UserDefinedPins[1];
142         Возвращает IsTargetPinValid(TargetPin) && IsArgumentsPinValid(ArgumentsPin)
144       Иначе
144         Если (Function->UserDefinedPins.Num() == 4)
146           Объявляет — TSharedPtr<FUserPinInfo> TargetPin = Function->UserDefinedPins[0];
147           Объявляет — TSharedPtr<FUserPinInfo> LevelVariantSetsPin = Function->UserDefinedPins[1];
148           Объявляет — TSharedPtr<FUserPinInfo> VariantSetPin = Function->UserDefinedPins[2];
149           Объявляет — TSharedPtr<FUserPinInfo> VariantPin = Function->UserDefinedPins[3];
151           Возвращает IsTargetPinValid(TargetPin) && IsLevelVariantSetsPinValid(LevelVariantSetsPin) && IsVariantSetPinValid(VariantSetPin) && IsVariantPinValid(VariantPin)
156         Иначе
156           Если (Function->UserDefinedPins.Num() == 5)
158             Объявляет — TSharedPtr<FUserPinInfo> TargetPin = Function->UserDefinedPins[0];
159             Объявляет — TSharedPtr<FUserPinInfo> LevelVariantSetsPin = Function->UserDefinedPins[1];
160             Объявляет — TSharedPtr<FUserPinInfo> VariantSetPin = Function->UserDefinedPins[2];
161             Объявляет — TSharedPtr<FUserPinInfo> VariantPin = Function->UserDefinedPins[3];
162             Объявляет — TSharedPtr<FUserPinInfo> ArgumentsPin = Function->UserDefinedPins[4];
164             Возвращает IsTargetPinValid(TargetPin) && IsLevelVariantSetsPinValid(LevelVariantSetsPin) && IsVariantSetPinValid(VariantSetPin) && IsVariantPinValid(VariantPin) && IsArgumentsPinValid(ArgumentsPin)
171 Возвращает false
```

<a id="sym-202800"></a>

## FFunctionCaller::GetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 174 · function

```
uint32 FFunctionCaller::GetDisplayOrder() const
```

AST · строки 174–177

```
176 Возвращает DisplayOrder
```

<a id="sym-202801"></a>

## FFunctionCaller::SetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 179 · function

```
void FFunctionCaller::SetDisplayOrder(uint32 InDisplayOrder)
```

Выполняет присваивание DisplayOrder из InDisplayOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в DisplayOrder значение InDisplayOrder
```

<a id="sym-202802"></a>

## FFunctionCaller::CacheFunctionName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 184 · function

```
void FFunctionCaller::CacheFunctionName()
```

AST · строки 184–198

```
186 Объявляет — UK2Node_FunctionEntry* Node = GetFunctionEntry();
188 Записывает в FunctionName значение NAME_None
190 Если (IsValidFunction(Node))
192   Объявляет — UEdGraph* Graph = Node->GetGraph();
193   Если (Graph)
195     Записывает в FunctionName значение Graph->GetFName()
```

<a id="sym-202803"></a>

## FFunctionCaller::PostSerialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/FunctionCaller.cpp, строка 203 · function

```
void FFunctionCaller::PostSerialize(const FArchive & Ar)
```

AST · строки 203–211

```
205 Ветка препроцессора — #if WITH_EDITORONLY_DATA
206   Если (Ar.IsLoading() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
208     Вызывает CacheFunctionName()
```

<a id="sym-202804"></a>

## UE::LevelVariantSets::Private::ResetVariantSetDependents

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 34 · function

```
void UE::LevelVariantSets::Private::ResetVariantSetDependents(UVariantSet * VariantSet)
```

AST · строки 34–65

```
36 Если ( !VariantSet )
38   Завершает вызов без значения
41 Объявляет — ULevelVariantSets* LevelVariantSets = VariantSet->GetTypedOuter<ULevelVariantSets>();
42 Если ( !LevelVariantSets )
44   Завершает вызов без значения
47 Перебор — for ( UVariant* Variant : VariantSet->GetVariants() )
49   Объявляет — const bool bOnlyEnabledDependencies = false;
50   Перебор — for ( UVariant* Dependent : Variant->GetDependents( LevelVariantSets, bOnlyEnabledDependencies ) )
52     Цикл — for ( int32 DependencyIndex = Dependent->GetNumDependencies() - 1; DependencyIndex >= 0; --DependencyIndex )
54       Объявляет — FVariantDependency& Dependency = Dependent->GetDependency( DependencyIndex );
55       Объявляет — UVariant* TargetVariant = Dependency.Variant.Get();
56       Если ( TargetVariant == Variant )
60         Вызывает Dependent->DeleteDependency( DependencyIndex )
```

<a id="sym-202805"></a>

## ULevelVariantSets::ULevelVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 70 · function

```
ULevelVariantSets::ULevelVariantSets(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–79

```
71 Инициализирует — : Super(ObjectInitializer)
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (!IsTemplate())
76     Вызывает SubscribeToEditorDelegates()
```

<a id="sym-202806"></a>

## ULevelVariantSets::BeginDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 82 · function

```
void ULevelVariantSets::BeginDestroy()
```

AST · строки 82–89

```
84 Вызывает Super::BeginDestroy()
85 Ветка препроцессора — #if WITH_EDITOR
86   Вызывает UnsubscribeToEditorDelegates()
87   Вызывает UnsubscribeToDirectorCompiled()
```

<a id="sym-202807"></a>

## ULevelVariantSets::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 91 · function

```
void ULevelVariantSets::Serialize(FArchive & Ar)
```

AST · строки 91–101

```
93 Вызывает Super::Serialize(Ar)
95 Ветка препроцессора — #if WITH_EDITOR
96   Если (Ar.IsLoading())
98     Вызывает SubscribeToDirectorCompiled()
```

<a id="sym-202808"></a>

## ULevelVariantSets::AddVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 103 · function

```
void ULevelVariantSets::AddVariantSets(const TArray<UVariantSet * > & NewVariantSets,int32 Index)
```

AST · строки 103–186

```
105 Вызывает Modify()
107 Если (Index == INDEX_NONE)
109   Записывает в Index значение VariantSets.Num()
112 Объявляет — TSet<FString> OldNames;
113 Перебор — for (UVariantSet* VarSet : VariantSets)
115   Вызывает OldNames.Add(VarSet->GetDisplayText().ToString())
119 Вызывает VariantSets.Insert(NewVariantSets, Index)
121 Объявляет — bool bIsMoveOperation = false;
122 Объявляет — TSet<ULevelVariantSets*> ParentsModified;
123 Перебор — for (UVariantSet* NewVarSet : NewVariantSets)
125   Если (NewVarSet == nullptr)
127     Переходит к следующей итерации — continue;
130   Объявляет — ULevelVariantSets* OldParent = NewVarSet->GetParent();
132   Если (OldParent)
134     Если (OldParent != this)
136       Вызывает OldParent->RemoveVariantSets({NewVarSet})
138     Иначе
140       Записывает в bIsMoveOperation значение true
144   Вызывает NewVarSet->Modify()
145   Вызывает NewVarSet->Rename(nullptr, this, REN_DontCreateRedirectors)
148   Объявляет — FString IncomingName = NewVarSet->GetDisplayText().ToString();
149   Если (OldParent != this && OldNames.Contains(IncomingName))
151     Вызывает NewVarSet->SetDisplayText(FText::FromString(GetUniqueVariantSetName(IncomingName)))
156 Если (bIsMoveOperation)
158   Объявляет — TSet<UVariantSet*> SetOfNewVariantSets = TSet<UVariantSet*>(NewVariantSets);
161   Цикл — for (int32 SweepIndex = Index-1; SweepIndex >= 0; SweepIndex--)
163     Если (SetOfNewVariantSets.Contains(VariantSets[SweepIndex]))
165       Записывает в VariantSets[SweepIndex] значение nullptr
169   Цикл — for (int32 SweepIndex = Index + NewVariantSets.Num(); SweepIndex < VariantSets.Num(); SweepIndex++)
171     Если (SetOfNewVariantSets.Contains(VariantSets[SweepIndex]))
173       Записывает в VariantSets[SweepIndex] значение nullptr
178   Цикл — for (int32 IterIndex = VariantSets.Num() - 1; IterIndex >= 0; IterIndex--)
180     Если (VariantSets[IterIndex] == nullptr)
182       Вызывает VariantSets.RemoveAt(IterIndex)
```

<a id="sym-202809"></a>

## ULevelVariantSets::GetVariantSetIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 188 · function

```
int32 ULevelVariantSets::GetVariantSetIndex(UVariantSet * VarSet)
```

AST · строки 188–196

```
190 Если (VarSet == nullptr)
192   Возвращает INDEX_NONE
195 Возвращает VariantSets.Find(VarSet)
```

<a id="sym-202810"></a>

## ULevelVariantSets::GetVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 198 · function

```
const TArray<UVariantSet * > & ULevelVariantSets::GetVariantSets() const
```

Границы Ctags · строки 198–201

```
200 Возвращает VariantSets
```

<a id="sym-202811"></a>

## ULevelVariantSets::RemoveVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 203 · function

```
void ULevelVariantSets::RemoveVariantSets(const TArray<UVariantSet * > InVariantSets)
```

AST · строки 203–213

```
205 Вызывает Modify()
207 Перебор — for (UVariantSet* VariantSet : InVariantSets)
209   Вызывает VariantSets.Remove(VariantSet)
210   Вызывает UE::LevelVariantSets::Private::ResetVariantSetDependents( VariantSet )
211   Вызывает VariantSet->Rename(nullptr, GetTransientPackage())
```

<a id="sym-202812"></a>

## ULevelVariantSets::GetUniqueVariantSetName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 215 · function

```
FString ULevelVariantSets::GetUniqueVariantSetName(const FString & InPrefix)
```

AST · строки 215–251

```
217 Объявляет — TSet<FString> UniqueNames;
218 Перебор — for (UVariantSet* VariantSet : VariantSets)
220   Вызывает UniqueNames.Add(VariantSet->GetDisplayText().ToString())
223 Если (!UniqueNames.Contains(InPrefix))
225   Возвращает InPrefix
228 Объявляет — FString VarSetName = FString(InPrefix);
231 Объявляет — FString LastChar = VarSetName.Right(1);
232 Цикл с условием — while (LastChar.IsNumeric())
234   Вызывает VarSetName.LeftChopInline(1, EAllowShrinking::No)
235   Записывает в LastChar значение VarSetName.Right(1)
239 Если (UniqueNames.Contains(VarSetName) || VarSetName.IsEmpty())
241   Объявляет — int32 Suffix = 0;
242   Цикл с условием — while (UniqueNames.Contains(VarSetName + FString::FromInt(Suffix)))
244     Обновляет Suffix операцией += с 1
247   Записывает в VarSetName значение VarSetName + FString::FromInt(Suffix)
250 Возвращает VarSetName
```

<a id="sym-202813"></a>

## ULevelVariantSets::GetDirectorInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 253 · function

```
UObject * ULevelVariantSets::GetDirectorInstance(UObject * WorldContext)
```

AST · строки 253–336

```
255 Если (WorldContext == nullptr || !IsValidChecked(WorldContext) || WorldContext->IsUnreachable() || !WorldContext->GetWorld())
257   Возвращает nullptr
262 Объявляет — UWorld* TargetWorld = WorldContext->GetWorld();
265 Объявляет — TWeakObjectPtr<UObject> FoundDirector = WorldToDirectorInstance.FindRef( TargetWorld );
266 Если ( FoundDirector.IsValid() )
268   Возвращает FoundDirector.Get()
272 Объявляет — ALevelVariantSetsActor* DirectorOuter = nullptr;
275 Объявляет — TArray<AActor*> FoundActors;
276 Вызывает UGameplayStatics::GetAllActorsOfClass(TargetWorld, ALevelVariantSetsActor::StaticClass(), FoundActors)
277 Перебор — for (AActor* Actor : FoundActors)
285   Если ( Actor->GetTypedOuter<UWorld>() != TargetWorld )
287     Переходит к следующей итерации — continue;
290   Объявляет — ALevelVariantSetsActor* ActorAsLVSActor = Cast<ALevelVariantSetsActor>(Actor);
291   Если (ActorAsLVSActor && ActorAsLVSActor->GetLevelVariantSets() == this)
293     Записывает в DirectorOuter значение ActorAsLVSActor
294     Выходит из ближайшего цикла или switch — break;
299 Если (DirectorOuter == nullptr)
301   Объявляет — FVector Location(0.0f, 0.0f, 0.0f);
302   Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
303   Объявляет — FActorSpawnParameters SpawnInfo;
304   Записывает в SpawnInfo.OverrideLevel значение TargetWorld->PersistentLevel
305   Объявляет — ALevelVariantSetsActor* NewActor = TargetWorld->SpawnActor<ALevelVariantSetsActor>(Location, Rotation, SpawnInfo);
306   Вызывает NewActor->SetLevelVariantSets(this)
307   Записывает в DirectorOuter значение NewActor
310 Если (DirectorOuter == nullptr)
312   Возвращает nullptr
315 Объявляет — ULevelVariantSetsFunctionDirector* TargetDirector = nullptr;
316 Если ( TObjectPtr<ULevelVariantSetsFunctionDirector>* ExistingDirector = DirectorOuter->DirectorInstances.Find( DirectorClass ) )
318   Записывает в TargetDirector значение *ExistingDirector
320 Если ( !TargetDirector )
322   Записывает в TargetDirector значение NewObject<ULevelVariantSetsFunctionDirector>(DirectorOuter, DirectorClass, NAME_None, RF_Transient)
323   Вызывает DirectorOuter->DirectorInstances.Add( DirectorClass, TargetDirector )
326 Вызывает TargetDirector->GetOnDestroy().AddLambda([this](ULevelVariantSetsFunctionDirector* Director) { if (this->IsValidLowLevel() && IsValidChecked(this) && !this->IsUnreachable()) { HandleDirectorDestroyed(Director); } })
334 Вызывает WorldToDirectorInstance.Add( TargetWorld, TargetDirector )
335 Возвращает TargetDirector
```

<a id="sym-202814"></a>

## ULevelVariantSets::GetDirectorInstance::__anon34d39ea10102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 327 · function

```
ULevelVariantSets::GetDirectorInstance::__anon34d39ea10102(ULevelVariantSetsFunctionDirector* Director)
```

Лямбда AST · строки 327–332

```
326 Захват лямбды — [this]
328 Если (this->IsValidLowLevel() && IsValidChecked(this) && !this->IsUnreachable())
330   Вызывает HandleDirectorDestroyed(Director)
```

<a id="sym-202815"></a>

## ULevelVariantSets::GetNumVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 338 · function

```
int32 ULevelVariantSets::GetNumVariantSets()
```

Возвращает результат VariantSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает VariantSets.Num()
```

<a id="sym-202816"></a>

## ULevelVariantSets::GetVariantSet

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 343 · function

```
UVariantSet * ULevelVariantSets::GetVariantSet(int32 VariantSetIndex)
```

AST · строки 343–351

```
345 Если (VariantSets.IsValidIndex(VariantSetIndex))
347   Возвращает VariantSets[VariantSetIndex]
350 Возвращает nullptr
```

<a id="sym-202817"></a>

## ULevelVariantSets::GetVariantSetByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 353 · function

```
UVariantSet * ULevelVariantSets::GetVariantSetByName(FString VariantSetName)
```

AST · строки 353–365

```
355 Объявляет — TObjectPtr<UVariantSet>* VarSetPtr = VariantSets.FindByPredicate([VariantSetName](const UVariantSet* VarSet) { return VarSet && VarSet->GetDisplayText().ToString() == VariantSetName; });
360 Если (VarSetPtr)
362   Возвращает *VarSetPtr
364 Возвращает nullptr
```

<a id="sym-202818"></a>

## ULevelVariantSets::GetVariantSetByName::__anon34d39ea10202

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 356 · function

```
ULevelVariantSets::GetVariantSetByName::__anon34d39ea10202(const UVariantSet* VarSet)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [VariantSetName]
357 Возвращает VarSet && VarSet->GetDisplayText().ToString() == VariantSetName
```

<a id="sym-202819"></a>

## ULevelVariantSets::GetVariantSetIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 367 · function

```
int32 ULevelVariantSets::GetVariantSetIndex(FString VariantSetName) const
```

AST · строки 367–373

```
369 Возвращает VariantSets.IndexOfByPredicate([VariantSetName](const UVariantSet* VarSet) { return VarSet && VarSet->GetDisplayText().ToString() == VariantSetName; })
```

<a id="sym-202820"></a>

## ULevelVariantSets::GetVariantSetIndex::__anon34d39ea10302

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 370 · function

```
ULevelVariantSets::GetVariantSetIndex::__anon34d39ea10302(const UVariantSet* VarSet)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [VariantSetName]
371 Возвращает VarSet && VarSet->GetDisplayText().ToString() == VariantSetName
```

<a id="sym-202821"></a>

## ULevelVariantSets::SetDirectorGeneratedBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 376 · function

```
void ULevelVariantSets::SetDirectorGeneratedBlueprint(UObject * InDirectorBlueprint)
```

AST · строки 376–388

```
378 Объявляет — UBlueprint* InBP = Cast<UBlueprint>(InDirectorBlueprint);
379 Если (!InBP)
381   Завершает вызов без значения
384 Записывает в DirectorBlueprint значение InBP
385 Записывает в DirectorClass значение CastChecked<UBlueprintGeneratedClass>(InBP->GeneratedClass)
387 Вызывает SubscribeToDirectorCompiled()
```

<a id="sym-202822"></a>

## ULevelVariantSets::GetDirectorGeneratedBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 390 · function

```
UObject * ULevelVariantSets::GetDirectorGeneratedBlueprint()
```

AST · строки 390–393

```
392 Возвращает DirectorBlueprint
```

<a id="sym-202823"></a>

## ULevelVariantSets::GetDirectorGeneratedClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 395 · function

```
UBlueprintGeneratedClass * ULevelVariantSets::GetDirectorGeneratedClass()
```

AST · строки 395–398

```
397 Возвращает DirectorClass
```

<a id="sym-202824"></a>

## ULevelVariantSets::OnDirectorBlueprintRecompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 400 · function

```
void ULevelVariantSets::OnDirectorBlueprintRecompiled(UBlueprint * InBP)
```

AST · строки 400–412

```
402 Перебор — for (UVariantSet* VarSet : VariantSets)
404   Перебор — for (UVariant* Var : VarSet->GetVariants())
406     Перебор — for (UVariantObjectBinding* Binding : Var->GetBindings())
408       Вызывает Binding->UpdateFunctionCallerNames()
```

<a id="sym-202825"></a>

## ULevelVariantSets::GetWorldContext

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 414 · function

```
UWorld * ULevelVariantSets::GetWorldContext(int32 & OutPIEInstanceID)
```

AST · строки 414–424

```
416 Если (CurrentWorld == nullptr)
418   Записывает в CurrentWorld значение ComputeCurrentWorld(CurrentPIEInstanceID)
419   Вызывает check(CurrentWorld)
422 Записывает в OutPIEInstanceID значение CurrentPIEInstanceID
423 Возвращает CurrentWorld
```

<a id="sym-202826"></a>

## ULevelVariantSets::ResetWorldContext

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 426 · function

```
void ULevelVariantSets::ResetWorldContext()
```

Выполняет присваивание CurrentWorld из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 426–429

```
428 Записывает в CurrentWorld значение nullptr
```

<a id="sym-202827"></a>

## ULevelVariantSets::OnPieEvent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 431 · function

```
void ULevelVariantSets::OnPieEvent(bool bIsSimulating)
```

Передаёт управление ResetWorldContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает ResetWorldContext()
```

<a id="sym-202828"></a>

## ULevelVariantSets::OnMapChange

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 436 · function

```
void ULevelVariantSets::OnMapChange(uint32 MapChangeFlags)
```

Передаёт управление ResetWorldContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает ResetWorldContext()
```

<a id="sym-202829"></a>

## ULevelVariantSets::ComputeCurrentWorld

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 441 · function

```
UWorld * ULevelVariantSets::ComputeCurrentWorld(int32 & OutPIEInstanceID)
```

AST · строки 441–467

```
443 Объявляет — UWorld* EditorWorld = nullptr;
444 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
447   Если (Context.WorldType == EWorldType::PIE)
449     Объявляет — UWorld* ThisWorld = Context.World();
450     Если (ThisWorld)
452       Записывает в OutPIEInstanceID значение Context.PIEInstance
453       Возвращает ThisWorld
458   Иначе
458     Если (Context.WorldType == EWorldType::Editor | Context.WorldType == EWorldType::Game)
460       Записывает в EditorWorld значение Context.World()
464 Вызывает check(EditorWorld)
465 Записывает в OutPIEInstanceID значение INDEX_NONE
466 Возвращает EditorWorld
```

<a id="sym-202830"></a>

## ULevelVariantSets::SubscribeToEditorDelegates

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 469 · function

```
void ULevelVariantSets::SubscribeToEditorDelegates()
```

AST · строки 469–478

```
471 Вызывает FEditorDelegates::MapChange.AddUObject(this, &ULevelVariantSets::OnMapChange)
474 Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &ULevelVariantSets::OnPieEvent)
477 Записывает в EndPlayDelegateHandle значение FGameDelegates::Get().GetEndPlayMapDelegate().AddUObject(this, &ULevelVariantSets::OnMapChange, (uint32)0)
```

<a id="sym-202831"></a>

## ULevelVariantSets::UnsubscribeToEditorDelegates

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 480 · function

```
void ULevelVariantSets::UnsubscribeToEditorDelegates()
```

AST · строки 480–485

```
482 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
483 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
484 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().Remove(EndPlayDelegateHandle)
```

<a id="sym-202832"></a>

## ULevelVariantSets::SubscribeToDirectorCompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 487 · function

```
void ULevelVariantSets::SubscribeToDirectorCompiled()
```

AST · строки 487–494

```
489 Объявляет — UBlueprint* DirectorBP = Cast<UBlueprint>(DirectorBlueprint);
490 Если (DirectorBP && IsValidChecked(DirectorBP) && !DirectorBP->IsUnreachable())
492   Записывает в OnBlueprintCompiledHandle значение DirectorBP->OnCompiled().AddUObject(this, &ULevelVariantSets::OnDirectorBlueprintRecompiled)
```

<a id="sym-202833"></a>

## ULevelVariantSets::UnsubscribeToDirectorCompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 496 · function

```
void ULevelVariantSets::UnsubscribeToDirectorCompiled()
```

AST · строки 496–503

```
498 Объявляет — UBlueprint* DirectorBP = Cast<UBlueprint>(DirectorBlueprint);
499 Если (DirectorBP && IsValidChecked(DirectorBP) && !DirectorBP->IsUnreachable())
501   Вызывает DirectorBP->OnCompiled().Remove(OnBlueprintCompiledHandle)
```

<a id="sym-202834"></a>

## ULevelVariantSets::HandleDirectorDestroyed

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSets.cpp, строка 506 · function

```
void ULevelVariantSets::HandleDirectorDestroyed(ULevelVariantSetsFunctionDirector * Director)
```

AST · строки 506–520

```
508 Если (!IsValid(Director))
510   Завершает вызов без значения
513 Цикл — for (TMap<UWorld*, TWeakObjectPtr<UObject>>::TIterator Iter(WorldToDirectorInstance); Iter; ++Iter )
515   Если (Iter->Value.IsValid() && Iter->Value == Director)
517     Вызывает Iter.RemoveCurrent()
```

<a id="sym-202835"></a>

## ALevelVariantSetsActor::ALevelVariantSetsActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsActor.cpp, строка 11 · function

```
ALevelVariantSetsActor::ALevelVariantSetsActor(const FObjectInitializer & Init)
```

AST · строки 11–16

```
12 Инициализирует — : Super(Init)
14 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
15 Записывает в RootComponent значение SceneComponent
```

<a id="sym-202836"></a>

## ALevelVariantSetsActor::GetLevelVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsActor.cpp, строка 18 · function

```
ULevelVariantSets * ALevelVariantSetsActor::GetLevelVariantSets(bool bLoad)
```

AST · строки 18–43

```
20 Если (LevelVariantSets.IsValid())
22   Объявляет — ULevelVariantSets* VarSets = Cast<ULevelVariantSets>(LevelVariantSets.ResolveObject());
23   Если (VarSets)
25     Возвращает VarSets
28   Если (bLoad)
30     Если (IsAsyncLoading())
32       Вызывает LoadPackageAsync(LevelVariantSets.GetLongPackageName())
33       Возвращает nullptr
35     Иначе
37       Возвращает Cast<ULevelVariantSets>(LevelVariantSets.TryLoad())
42 Возвращает nullptr
```

<a id="sym-202837"></a>

## ALevelVariantSetsActor::SetLevelVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsActor.cpp, строка 45 · function

```
void ALevelVariantSetsActor::SetLevelVariantSets(ULevelVariantSets * InVariantSets)
```

Выполняет присваивание LevelVariantSets из InVariantSets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в LevelVariantSets значение InVariantSets
```

<a id="sym-202838"></a>

## ALevelVariantSetsActor::SwitchOnVariantByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsActor.cpp, строка 50 · function

```
bool ALevelVariantSetsActor::SwitchOnVariantByName(FString VariantSetName,FString VariantName)
```

AST · строки 50–72

```
52 Объявляет — ULevelVariantSets* LevelVarSets = GetLevelVariantSets(true);
53 Если (LevelVarSets)
55   Перебор — for (UVariantSet* VarSet : LevelVarSets->GetVariantSets())
57     Если (VarSet->GetDisplayText().ToString() == VariantSetName)
59       Перебор — for (UVariant* Var : VarSet->GetVariants())
61         Если (Var->GetDisplayText().ToString() == VariantName)
63           Вызывает Var->SwitchOn()
64           Возвращает true
71 Возвращает false
```

<a id="sym-202839"></a>

## ALevelVariantSetsActor::SwitchOnVariantByIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsActor.cpp, строка 74 · function

```
bool ALevelVariantSetsActor::SwitchOnVariantByIndex(int32 VariantSetIndex,int32 VariantIndex)
```

AST · строки 74–92

```
76 Объявляет — ULevelVariantSets* LevelVarSets = GetLevelVariantSets(true);
77 Если (LevelVarSets)
79   Объявляет — UVariantSet* VarSet = LevelVarSets->GetVariantSet(VariantSetIndex);
80   Если (VarSet)
82     Объявляет — UVariant* Var = VarSet->GetVariant(VariantIndex);
83     Если (Var)
85       Вызывает Var->SwitchOn()
86       Возвращает true
91 Возвращает false
```

<a id="sym-202840"></a>

## ULevelVariantSetsFunctionDirector::GetWorld

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/LevelVariantSetsFunctionDirector.cpp, строка 8 · function

```
UWorld * ULevelVariantSetsFunctionDirector::GetWorld() const
```

AST · строки 8–11

```
10 Возвращает GetTypedOuter<UWorld>()
```

<a id="sym-202841"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogVariantContent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-202842"></a>

## UE::PropertyValue::Private::ConvertRecordedValueSizes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 32 · function

```
void UE::PropertyValue::Private::ConvertRecordedValueSizes(size_t TargetStructSize,TArray<uint8> & ValueBytes)
```

AST · строки 32–50

```
34 Объявляет — const int32 NumElements = ValueBytes.Num() / sizeof( OldType );
35 Вызывает ensure( ValueBytes.Num() % sizeof( OldType ) == 0 )
36 Вызывает ensure( TargetStructSize == NumElements * sizeof( NewType ) )
38 Объявляет — TArray<uint8> ConvertedRecordedData;
39 Вызывает ConvertedRecordedData.SetNumZeroed( TargetStructSize )
41 Объявляет — const OldType* OldValues = reinterpret_cast< const OldType* >( ValueBytes.GetData() );
42 Объявляет — NewType* NewValues = reinterpret_cast< NewType* >( ConvertedRecordedData.GetData() );
44 Цикл — for ( int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex )
46   Записывает в *NewValues++ значение static_cast< NewType >( *OldValues++ )
49 Записывает в ValueBytes значение MoveTemp( ConvertedRecordedData )
```

<a id="sym-202843"></a>

## UE::PropertyValue::Private::GetTargetStructElementSize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 52 · function

```
size_t UE::PropertyValue::Private::GetTargetStructElementSize(UScriptStruct * StructClass)
```

AST · строки 52–80

```
54 Если ( StructClass )
56   Объявляет — FName StructName = StructClass->GetFName();
57   Если ( StructName == NAME_Vector )
59     Возвращает sizeof( FVector::X )
61   Иначе
61     Если ( StructName == NAME_Rotator )
63       Возвращает sizeof( FRotator::Pitch )
65     Иначе
65       Если ( StructName == NAME_Quat )
67         Возвращает sizeof( FQuat::X )
69       Иначе
69         Если ( StructName == NAME_Vector4 )
71           Возвращает sizeof( FVector4::X )
73         Иначе
73           Если ( StructName == NAME_Vector2D )
75             Возвращает sizeof( FVector2D::X )
79 Возвращает 0
```

<a id="sym-202844"></a>

## UE::PropertyValue::Private::UpdateRecordedDataSizesIfNeeded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 85 · function

```
void UE::PropertyValue::Private::UpdateRecordedDataSizesIfNeeded(UScriptStruct * StructClass,TArray<uint8> & ValueBytes)
```

AST · строки 85–105

```
87 Если ( !StructClass )
89   Завершает вызов без значения
92 Объявляет — const size_t TargetStructSize = StructClass->GetCppStructOps()->GetSize();
93 Объявляет — const size_t TargetElementSize = GetTargetStructElementSize( StructClass );
94 Если ( TargetElementSize && TargetStructSize && TargetStructSize != ValueBytes.Num() )
96   Если ( TargetElementSize == sizeof( double ) )
98     Вызывает ConvertRecordedValueSizes<float, double>( TargetStructSize, ValueBytes )
100   Иначе
100     Если ( TargetElementSize == sizeof( float ) )
102       Вызывает ConvertRecordedValueSizes<double, float>( TargetStructSize, ValueBytes )
```

<a id="sym-202845"></a>

## IsEnumIndexValid

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 112 · function

```
bool IsEnumIndexValid(UEnum * Enum,int32 Index)
```

AST · строки 112–125

```
114 Если (Enum)
116   Объявляет — FName EntryName = Enum->GetNameByIndex(Index);
118   Объявляет — bool bIsInvalidEntry = (EntryName == NAME_None);
119   Объявляет — bool bIndexIsMAXEntry = Enum->ContainsExistingMax() && (EntryName.ToString().EndsWith(TEXT("_MAX"), ESearchCase::CaseSensitive));
121   Возвращает (!bIsInvalidEntry && !bIndexIsMAXEntry)
124 Возвращает false
```

<a id="sym-202846"></a>

## EnumValueBytesToIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 130 · function

```
int32 EnumValueBytesToIndex(UEnum * Enum,const TArray<uint8> & ValueBytes,bool bEnumIsSignedInt)
```

AST · строки 130–204

```
132 Объявляет — const uint8* DataPointer = ValueBytes.GetData();
133 Объявляет — int64 EnumValue = 0;
134 Объявляет — int32 Size = ValueBytes.Num();
136 Если (bEnumIsSignedInt)
138   Выбор ветви — switch (Size)
140     Ветка sizeof(int8)
142       Объявляет — int8 CastValue = *(int8*)DataPointer;
143       Записывает в EnumValue значение static_cast<int64>(CastValue)
144       Выходит из ближайшего цикла или switch — break;
146     Ветка sizeof(int16)
148       Объявляет — int16 CastValue = *(int16*)DataPointer;
149       Записывает в EnumValue значение static_cast<int64>(CastValue)
150       Выходит из ближайшего цикла или switch — break;
152     Ветка sizeof(int32)
154       Объявляет — int32 CastValue = *(int32*)DataPointer;
155       Записывает в EnumValue значение static_cast<int64>(CastValue)
156       Выходит из ближайшего цикла или switch — break;
158     Ветка sizeof(int64)
160       Объявляет — int64 CastValue = *(int64*)DataPointer;
161       Записывает в EnumValue значение CastValue
162       Выходит из ближайшего цикла или switch — break;
164     Ветка default
165       Вызывает UE_LOGF(LogVariantContent, Error, "Invalid size for signed int value: %d", Size)
166       Возвращает INDEX_NONE
169 Иначе
171   Выбор ветви — switch (Size)
173     Ветка sizeof(uint8)
175       Объявляет — uint8 CastValue = *(uint8*)DataPointer;
176       Записывает в EnumValue значение static_cast<int64>(CastValue)
177       Выходит из ближайшего цикла или switch — break;
179     Ветка sizeof(uint16)
181       Объявляет — uint16 CastValue = *(uint16*)DataPointer;
182       Записывает в EnumValue значение static_cast<int64>(CastValue)
183       Выходит из ближайшего цикла или switch — break;
185     Ветка sizeof(uint32)
187       Объявляет — uint32 CastValue = *(uint32*)DataPointer;
188       Записывает в EnumValue значение static_cast<int64>(CastValue)
189       Выходит из ближайшего цикла или switch — break;
191     Ветка sizeof(uint64)
193       Объявляет — uint64 CastValue = *(int64*)DataPointer;
194       Записывает в EnumValue значение static_cast<int64>(CastValue)
195       Выходит из ближайшего цикла или switch — break;
197     Ветка default
198       Вызывает UE_LOGF(LogVariantContent, Error, "Invalid size for unsigned int value: %d", Size)
199       Возвращает INDEX_NONE
203 Возвращает Enum->GetIndexByValue(EnumValue)
```

<a id="sym-202847"></a>

## EnumIndexToValueBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 207 · function

```
TArray<uint8> EnumIndexToValueBytes(UEnum * Enum,int32 Index,int32 Size,bool bEnumIsSignedInt)
```

AST · строки 207–291

```
209 Объявляет — TArray<uint8> NewValueBytes;
210 Вызывает NewValueBytes.SetNumZeroed(Size)
213 Если (!IsEnumIndexValid(Enum, Index))
215   Возвращает NewValueBytes
218 Объявляет — int64 EnumVal = Enum->GetValueByIndex(Index);
223 Если (bEnumIsSignedInt)
225   Выбор ветви — switch (Size)
227     Ветка sizeof(int8)
229       Объявляет — int8 CastValue = static_cast<int8>(EnumVal);
230       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
231       Выходит из ближайшего цикла или switch — break;
233     Ветка sizeof(int16)
235       Объявляет — int16 CastValue = static_cast<int16>(EnumVal);
236       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
237       Выходит из ближайшего цикла или switch — break;
239     Ветка sizeof(int32)
241       Объявляет — int32 CastValue = static_cast<int32>(EnumVal);
242       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
243       Выходит из ближайшего цикла или switch — break;
245     Ветка sizeof(int64)
247       Объявляет — int64 CastValue = static_cast<int64>(EnumVal);
248       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
249       Выходит из ближайшего цикла или switch — break;
251     Ветка default
252       Вызывает UE_LOGF(LogVariantContent, Error, "Invalid size for signed int value: %d", Size)
253       Возвращает NewValueBytes
256 Иначе
258   Выбор ветви — switch (Size)
260     Ветка sizeof(uint8)
262       Объявляет — uint8 CastValue = static_cast<uint8>(EnumVal);
263       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
264       Выходит из ближайшего цикла или switch — break;
266     Ветка sizeof(uint16)
268       Объявляет — uint16 CastValue = static_cast<uint16>(EnumVal);
269       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
270       Выходит из ближайшего цикла или switch — break;
272     Ветка sizeof(uint32)
274       Объявляет — uint32 CastValue = static_cast<uint32>(EnumVal);
275       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
276       Выходит из ближайшего цикла или switch — break;
278     Ветка sizeof(uint64)
280       Объявляет — uint64 CastValue = static_cast<uint64>(EnumVal);
281       Вызывает FMemory::Memcpy(NewValueBytes.GetData(), (uint8*)(&CastValue), Size)
282       Выходит из ближайшего цикла или switch — break;
284     Ветка default
285       Вызывает UE_LOGF(LogVariantContent, Error, "Invalid size for unsigned int value: %d", Size)
286       Возвращает NewValueBytes
290 Возвращает NewValueBytes
```

<a id="sym-202848"></a>

## UPropertyValue::UPropertyValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 293 · function

```
UPropertyValue::UPropertyValue(const FObjectInitializer & ObjectInitializer)
```

AST · строки 293–303

```
294 Инициализирует — : Super(ObjectInitializer) , LeafPropertyClass(nullptr)
297 Ветка препроцессора — #if WITH_EDITOR
298   Если (GIsEditor)
300     Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UPropertyValue::OnPIEEnded)
```

<a id="sym-202849"></a>

## UPropertyValue::Init

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 305 · function

```
void UPropertyValue::Init(const TArray<FCapturedPropSegment> & InCapturedPropSegments,FFieldClass * InLeafPropertyClass,const FString & InFullDisplayString,const FName & InPropertySetterName,EPropertyValueCategory InCategory)
```

AST · строки 305–322

```
307 Записывает в CapturedPropSegments значение InCapturedPropSegments
308 Записывает в LeafPropertyClass значение InLeafPropertyClass
309 Записывает в FullDisplayString значение InFullDisplayString
310 Записывает в PropertySetterName значение InPropertySetterName
311 Записывает в PropCategory значение InCategory
313 Если (PropertySetterName == TEXT("SetRelativeLocation") || PropertySetterName == TEXT("SetRelativeRotation"))
315   Записывает в PropertySetterName значение FName(*(TEXT("K2_") + PropertySetterName.ToString()))
318 Вызывает ClearLastResolve()
319 Вызывает ValueBytes.Empty()
320 Вызывает DefaultValue.Empty()
321 Вызывает TempObjPtr.Reset()
```

<a id="sym-202850"></a>

## UPropertyValue::BeginDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 324 · function

```
void UPropertyValue::BeginDestroy()
```

AST · строки 324–331

```
326 Вызывает Super::BeginDestroy()
328 Ветка препроцессора — #if WITH_EDITOR
329   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-202851"></a>

## UPropertyValue::OnPIEEnded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 335 · function

```
void UPropertyValue::OnPIEEnded(const bool bIsSimulatingInEditor)
```

Передаёт управление ClearLastResolve без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает ClearLastResolve()
```

<a id="sym-202852"></a>

## UPropertyValue::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 342 · function

```
UVariantObjectBinding * UPropertyValue::GetParent() const
```

AST · строки 342–345

```
344 Возвращает Cast<UVariantObjectBinding>(GetOuter())
```

<a id="sym-202853"></a>

## UPropertyValue::GetPropertyPathHash

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 347 · function

```
uint32 UPropertyValue::GetPropertyPathHash()
```

AST · строки 347–357

```
349 Объявляет — uint32 Hash = 0;
350 Перебор — for (const FCapturedPropSegment& Seg : CapturedPropSegments)
352   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Seg.PropertyName))
353   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Seg.PropertyIndex))
354   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Seg.ComponentName))
356 Возвращает Hash
```

<a id="sym-202854"></a>

## UPropertyValue::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 359 · function

```
void UPropertyValue::Serialize(FArchive & Ar)
```

AST · строки 359–506

```
361 Вызывает Super::Serialize(Ar)
363 Вызывает Ar.UsingCustomVersion(FVariantManagerObjectVersion::GUID)
364 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
365 Объявляет — int32 CustomVersion = Ar.CustomVer(FVariantManagerObjectVersion::GUID);
367 Если (Ar.CustomVer(FCoreObjectVersion::GUID) >= FCoreObjectVersion::FProperties)
369   Операция — Ar << LeafPropertyClass
371 Иначе
371   Если (Ar.IsLoading() && LeafPropertyClass_DEPRECATED)
373     Записывает в LeafPropertyClass значение FFieldClass::GetNameToFieldClassMap().FindRef(LeafPropertyClass_DEPRECATED->GetFName())
376 Если (Ar.IsSaving())
378   Операция — Ar << TempObjPtr
380   Если (CustomVersion >= FVariantManagerObjectVersion::CorrectSerializationOfFStringBytes)
383     Операция — Ar << TempName
384     Операция — Ar << TempStr
385     Операция — Ar << TempText
387   Иначе
387     Если (CustomVersion >= FVariantManagerObjectVersion::CorrectSerializationOfFNameBytes)
389       Объявляет — FName Name;
390       Если (FFieldClass* PropClass = GetPropertyClass())
392         Если (PropClass->IsChildOf(FNameProperty::StaticClass()))
394           Записывает в Name значение *((FName*)ValueBytes.GetData())
398       Операция — Ar << Name
401 Иначе
401   Если (Ar.IsLoading())
403     Вызывает DefaultValue.Empty()
405     Если (PropertySetterName == TEXT("SetRelativeLocation") || PropertySetterName == TEXT("SetRelativeRotation"))
407       Записывает в PropertySetterName значение FName(*(TEXT("K2_") + PropertySetterName.ToString()))
410     Операция — Ar << TempObjPtr
414     Если (CustomVersion < FVariantManagerObjectVersion::SerializePropertiesAsNames)
416       Вызывает UE_LOGF(LogVariantContent, Warning, "Captured property '%ls' was created with an older Unreal Studio version (4.21 or less). A conversion to the new storage format is required and will be attempted. There may be some data loss.", *FullDisplayString)
418       Объявляет — int32 NumDeprecatedProps = Properties_DEPRECATED.Num();
419       Если (NumDeprecatedProps > 0)
423         Объявляет — TFieldPath<FProperty> LastProp = Properties_DEPRECATED.Last();
424         Записывает в LeafPropertyClass значение FFieldClass::GetNameToFieldClassMap().FindRef(LastProp->GetClass()->GetFName())
426         Вызывает CapturedPropSegments.Reserve(NumDeprecatedProps)
427         Объявляет — int32 Index = 0;
428         Цикл — for (Index = 0; Index < NumDeprecatedProps; Index++)
430           Объявляет — TFieldPath<FProperty> Prop = Properties_DEPRECATED[Index];
431           Если (Prop == nullptr || !Prop->IsValidLowLevel() || !PropertyIndices_DEPRECATED.IsValidIndex(Index))
433             Выходит из ближайшего цикла или switch — break;
436           Объявляет — FCapturedPropSegment* NewSeg = new(CapturedPropSegments) FCapturedPropSegment;
437           Записывает в NewSeg->PropertyName значение Prop->GetName()
438           Записывает в NewSeg->PropertyIndex значение PropertyIndices_DEPRECATED[Index]
442         Если (Index == NumDeprecatedProps)
444           Вызывает Properties_DEPRECATED.Reset()
445           Вызывает PropertyIndices_DEPRECATED.Reset()
447         Иначе
449           Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to convert property '%ls'! Captured data will be ignored and property will fail to resolve.", *FullDisplayString)
450           Вызывает CapturedPropSegments.Reset()
455     Если (CustomVersion >= FVariantManagerObjectVersion::CorrectSerializationOfFStringBytes)
457       Операция — Ar << TempName
458       Операция — Ar << TempStr
459       Операция — Ar << TempText
461       Если (FFieldClass* PropClass = GetPropertyClass())
463         Если (PropClass->IsChildOf(FNameProperty::StaticClass()))
465           Вызывает SetRecordedDataInternal((uint8*)&TempName, sizeof(FName))
467         Иначе
467           Если (PropClass->IsChildOf(FStrProperty::StaticClass()))
469             Вызывает SetRecordedDataInternal((uint8*)&TempStr, sizeof(FString))
471           Иначе
471             Если (PropClass->IsChildOf(FTextProperty::StaticClass()))
473               Вызывает SetRecordedDataInternal((uint8*)&TempText, sizeof(FText))
476       Иначе
479         Записывает в bHasRecordedData значение false
482     Иначе
482       Если (CustomVersion >= FVariantManagerObjectVersion::CorrectSerializationOfFNameBytes)
484         Объявляет — FName Name;
485         Операция — Ar << Name
487         Если (FFieldClass* PropClass = GetPropertyClass())
489           Если (PropClass == FNameProperty::StaticClass())
491             Вызывает SetRecordedDataInternal((uint8*)&Name, sizeof(FName))
494         Иначе
497           Записывает в bHasRecordedData значение false
501     Если (UEnum* Enum = GetEnumPropertyEnum())
503       Вызывает SanitizeRecordedEnumData()
```

<a id="sym-202855"></a>

## UPropertyValue::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 508 · function

```
bool UPropertyValue::Resolve(UObject * Object)
```

AST · строки 508–582

```
510 Если (Object == nullptr)
512   Объявляет — UVariantObjectBinding* Parent = GetParent();
513   Если (Parent)
515     Записывает в Object значение Parent->GetObject()
519 Если (Object == nullptr)
521   Возвращает false
524 Если (CapturedPropSegments.Num() == 0)
526   Возвращает false
529 Объявляет — const bool bStartedUnresolved = !HasValidResolve();
531 Записывает в ParentContainerObject значение Object
532 Если (!ResolvePropertiesRecursive(Object->GetClass(), Object, 0))
534   Возвращает false
539 Если (LeafPropertyClass == nullptr && LeafProperty != nullptr)
541   Записывает в LeafPropertyClass значение LeafProperty->GetClass()
544 Если (ParentContainerClass)
546   Если (const UClass* Class = Cast<const UClass>(ParentContainerClass))
548     Записывает в PropertySetter значение Class->FindFunctionByName(PropertySetterName)
549     Если (PropertySetter)
551       Объявляет — FFieldClass* ThisClass = GetPropertyClass();
552       Объявляет — bool bFoundParameterWithClassType = false;
554       Цикл — for (TFieldIterator<FProperty> It(PropertySetter); It; ++It)
556         Объявляет — FProperty* Prop = *It;
558         Если (ThisClass == Prop->GetClass())
560           Записывает в bFoundParameterWithClassType значение true
565       Если (!bFoundParameterWithClassType)
567         Вызывает UE_LOGF(LogVariantContent, Error, "Property setter does not have a parameter that can receive an object of the property type (%ls)!", *ThisClass->GetName())
568         Записывает в PropertySetter значение nullptr
574 Если ( bStartedUnresolved && HasValidResolve() && bHasRecordedData )
578   Вызывает UE::PropertyValue::Private::UpdateRecordedDataSizesIfNeeded( GetStructPropertyStruct(), ValueBytes )
581 Возвращает true
```

<a id="sym-202856"></a>

## UPropertyValue::HasValidResolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 584 · function

```
bool UPropertyValue::HasValidResolve() const
```

AST · строки 584–613

```
586 Если (ParentContainerAddress == nullptr || ParentContainerClass == nullptr)
588   Возвращает false
595 Если (!ParentContainerClass->IsA(UScriptStruct::StaticClass()))
597   Если (UObject* Container = (UObject*)ParentContainerAddress)
601     Если (!GUObjectArray.IsValid(this) || !Container->GetClass() || !IsValidChecked(Container) || Container->IsUnreachable() || Container->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
607       Возвращает false
612 Возвращает true
```

<a id="sym-202857"></a>

## UPropertyValue::ClearLastResolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 615 · function

```
void UPropertyValue::ClearLastResolve()
```

AST · строки 615–621

```
617 Записывает в LeafProperty значение nullptr
618 Записывает в ParentContainerClass значение nullptr
619 Записывает в ParentContainerAddress значение nullptr
620 Записывает в PropertyValuePtr значение nullptr
```

<a id="sym-202858"></a>

## UPropertyValue::GetPropertyParentContainerAddress

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 623 · function

```
void * UPropertyValue::GetPropertyParentContainerAddress() const
```

AST · строки 623–626

```
625 Возвращает ParentContainerAddress
```

<a id="sym-202859"></a>

## UPropertyValue::GetPropertyParentContainerClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 628 · function

```
UStruct * UPropertyValue::GetPropertyParentContainerClass() const
```

AST · строки 628–631

```
630 Возвращает ParentContainerClass
```

<a id="sym-202860"></a>

## UPropertyValue::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 633 · function

```
TArray<uint8> UPropertyValue::GetDataFromResolvedObject() const
```

AST · строки 633–655

```
635 Объявляет — int32 PropertySizeBytes = GetValueSizeInBytes();
636 Объявляет — TArray<uint8> CurrentData;
637 Вызывает CurrentData.SetNumZeroed(PropertySizeBytes)
639 Если (!HasValidResolve())
641   Возвращает CurrentData
644 Если (FBoolProperty* PropAsBool = CastField<FBoolProperty>(LeafProperty))
646   Объявляет — bool* BytesAddress = (bool*)CurrentData.GetData();
647   Записывает в *BytesAddress значение PropAsBool->GetPropertyValue(PropertyValuePtr)
649 Иначе
651   Вызывает FMemory::Memcpy(CurrentData.GetData(), PropertyValuePtr, PropertySizeBytes)
654 Возвращает CurrentData
```

<a id="sym-202861"></a>

## UPropertyValue::RecordDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 657 · function

```
void UPropertyValue::RecordDataFromResolvedObject()
```

AST · строки 657–688

```
659 Если (!Resolve())
661   Завершает вызов без значения
664 Объявляет — TArray<uint8> NewData = GetDataFromResolvedObject();
665 Вызывает SetRecordedData(NewData.GetData(), NewData.Num())
668 Ветка препроцессора — #if WITH_EDITOR
669   Если (PropertySetter && PropertySetterParameterDefaults.Num() == 0)
671     Цикл — for (TFieldIterator<FProperty> It(PropertySetter); It; ++It)
673       Объявляет — FProperty* Prop = *It;
674       Объявляет — FString Defaults;
677       Вызывает UEdGraphSchema_K2::FindFunctionParameterDefaultValue(PropertySetter, Prop, Defaults)
679       Если (!Defaults.IsEmpty())
681         Вызывает PropertySetterParameterDefaults.Add(Prop->GetName(), Defaults)
687 Вызывает OnPropertyRecorded.Broadcast()
```

<a id="sym-202862"></a>

## UPropertyValue::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 690 · function

```
void UPropertyValue::ApplyDataToResolvedObject()
```

AST · строки 690–791

```
692 Если (!HasRecordedData() || !Resolve())
694   Завершает вызов без значения
698 Объявляет — UObject* ContainerOwnerObject = nullptr;
699 Если (UVariantObjectBinding* Parent = GetParent())
701   Если (UObject* OwnerActor = Parent->GetObject())
703     Вызывает OwnerActor->SetFlags(RF_Transactional)
704     Вызывает OwnerActor->Modify()
705     Записывает в ContainerOwnerObject значение OwnerActor
710 Объявляет — UObject* ContainerObject = nullptr;
711 Если (ParentContainerObject && ParentContainerObject->IsA(UActorComponent::StaticClass()))
713   Вызывает ParentContainerObject->SetFlags(RF_Transactional)
714   Вызывает ParentContainerObject->Modify()
715   Записывает в ContainerObject значение ParentContainerObject
718 Если (PropertySetter)
721   Объявляет — UObject* TargetObject = ( UObject* ) ParentContainerAddress;
728   Если ( PropertySetter->GetName() == TEXT( "K2_SetRelativeRotation" ) )
730     Если ( const FRotator* RecordedRotator = reinterpret_cast<const FRotator*>( GetRecordedData().GetData() ) )
732       Если ( USceneComponent* Comp = Cast<USceneComponent>( TargetObject ) )
734         Вызывает Comp->SetRelativeRotationExact( *RecordedRotator )
738   Иначе
740     Вызывает ApplyViaFunctionSetter( TargetObject )
745 Иначе
745   Если (FBoolProperty* PropAsBool = CastField<FBoolProperty>(LeafProperty))
747     Объявляет — bool* ValueBytesAsBool = (bool*)ValueBytes.GetData();
748     Вызывает PropAsBool->SetPropertyValue(PropertyValuePtr, *ValueBytesAsBool)
750   Иначе
750     Если (FEnumProperty* PropAsEnum = CastField<FEnumProperty>(LeafProperty))
752       Объявляет — FNumericProperty* UnderlyingProp = PropAsEnum->GetUnderlyingProperty();
753       Объявляет — int32 PropertySizeBytes = UnderlyingProp->GetElementSize();
755       Вызывает ValueBytes.SetNum(PropertySizeBytes)
756       Вызывает FMemory::Memcpy(PropertyValuePtr, ValueBytes.GetData(), PropertySizeBytes)
758     Иначе
758       Если (FNameProperty* PropAsName = CastField<FNameProperty>(LeafProperty))
760         Объявляет — FName Value = GetNamePropertyName();
761         Вызывает PropAsName->SetPropertyValue(PropertyValuePtr, Value)
763       Иначе
763         Если (FStrProperty* PropAsStr = CastField<FStrProperty>(LeafProperty))
765           Объявляет — FString Value = GetStrPropertyString();
766           Вызывает PropAsStr->SetPropertyValue(PropertyValuePtr, Value)
768         Иначе
768           Если (FTextProperty* PropAsText = CastField<FTextProperty>(LeafProperty))
770             Объявляет — FText Value = GetTextPropertyText();
771             Вызывает PropAsText->SetPropertyValue(PropertyValuePtr, Value)
773           Иначе
776             Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
777             Вызывает FMemory::Memcpy(PropertyValuePtr, RecordedData.GetData(), GetValueSizeInBytes())
780 Ветка препроцессора — #if WITH_EDITOR
781   Если (ContainerObject)
783     Вызывает ContainerObject->PostEditChange()
785   Если (ContainerOwnerObject && ContainerOwnerObject != ContainerObject)
787     Вызывает ContainerOwnerObject->PostEditChange()
790 Вызывает OnPropertyApplied.Broadcast()
```

<a id="sym-202863"></a>

## UPropertyValue::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 793 · function

```
FFieldClass * UPropertyValue::GetPropertyClass() const
```

AST · строки 793–796

```
795 Возвращает LeafPropertyClass
```

<a id="sym-202864"></a>

## UPropertyValue::GetPropCategory

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 798 · function

```
EPropertyValueCategory UPropertyValue::GetPropCategory() const
```

AST · строки 798–801

```
800 Возвращает PropCategory
```

<a id="sym-202865"></a>

## UPropertyValue::GetStructPropertyStruct

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 803 · function

```
UScriptStruct * UPropertyValue::GetStructPropertyStruct() const
```

AST · строки 803–812

```
805 Объявляет — FProperty* Prop = GetProperty();
806 Если (FStructProperty* StructProp = CastField<FStructProperty>(Prop))
808   Возвращает StructProp->Struct
811 Возвращает nullptr
```

<a id="sym-202866"></a>

## UPropertyValue::GetObjectPropertyObjectClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 814 · function

```
UClass * UPropertyValue::GetObjectPropertyObjectClass() const
```

AST · строки 814–822

```
816 Если (FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>(GetProperty()))
818   Возвращает ObjProp->PropertyClass
821 Возвращает nullptr
```

<a id="sym-202867"></a>

## UPropertyValue::GetEnumPropertyEnum

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 824 · function

```
UEnum * UPropertyValue::GetEnumPropertyEnum() const
```

AST · строки 824–837

```
826 Объявляет — FProperty* Property = GetProperty();
827 Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(Property))
829   Возвращает EnumProp->GetEnum()
831 Иначе
831   Если (FNumericProperty* NumProp = CastField<FNumericProperty>(Property))
833     Возвращает NumProp->GetIntPropertyEnum()
836 Возвращает nullptr
```

<a id="sym-202868"></a>

## UPropertyValue::ContainsProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 839 · function

```
bool UPropertyValue::ContainsProperty(const FProperty * Prop) const
```

AST · строки 839–842

```
841 Возвращает LeafProperty && LeafProperty == Prop
```

<a id="sym-202869"></a>

## UPropertyValue::GetCapturedPropSegments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 844 · function

```
const TArray<FCapturedPropSegment> & UPropertyValue::GetCapturedPropSegments() const
```

Границы Ctags · строки 844–847

```
846 Возвращает CapturedPropSegments
```

<a id="sym-202870"></a>

## UPropertyValue::GetValidEnumsFromPropertyOverride

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 850 · function

```
TArray<FName> UPropertyValue::GetValidEnumsFromPropertyOverride()
```

AST · строки 850–876

```
852 Объявляет — UEnum* Enum = GetEnumPropertyEnum();
853 Если (Enum == nullptr)
855   Возвращает TArray<FName>()
858 Объявляет — TArray<FName> ValidEnumValues;
860 Ветка препроцессора — #if WITH_EDITOR
861   Объявляет — static const FName ValidEnumValuesName("ValidEnumValues");
862   Если (LeafProperty->HasMetaData(ValidEnumValuesName))
864     Объявляет — TArray<FString> ValidEnumValuesAsString;
866     Вызывает LeafProperty->GetMetaData(ValidEnumValuesName).ParseIntoArray(ValidEnumValuesAsString, TEXT(","))
867     Перебор — for(auto& Value : ValidEnumValuesAsString)
869       Вызывает Value.TrimStartInline()
870       Вызывает ValidEnumValues.Add(*Enum->GenerateFullEnumName(*Value))
875 Возвращает ValidEnumValues
```

<a id="sym-202871"></a>

## UPropertyValue::GetEnumDocumentationLink

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 879 · function

```
FString UPropertyValue::GetEnumDocumentationLink()
```

AST · строки 879–913

```
881 Ветка препроцессора — #if WITH_EDITOR
882   Если (LeafProperty != nullptr)
884     Объявляет — const FByteProperty* ByteProperty = CastField<FByteProperty>(LeafProperty);
885     Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(LeafProperty);
886     Если (ByteProperty || EnumProperty || (LeafProperty->IsA(FStrProperty::StaticClass()) && LeafProperty->HasMetaData(TEXT("Enum"))))
888       Объявляет — UEnum* Enum = nullptr;
889       Если (ByteProperty)
891         Записывает в Enum значение ByteProperty->Enum
893       Иначе
893         Если (EnumProperty)
895           Записывает в Enum значение EnumProperty->GetEnum()
897         Иначе
900           Объявляет — const FString& EnumName = LeafProperty->GetMetaData(TEXT("Enum"));
901           Записывает в Enum значение UClass::TryFindTypeSlow<UEnum>(EnumName, EFindFirstObjectOptions::ExactClass)
904       Если (Enum)
906         Возвращает FString::Printf(TEXT("Shared/Enums/%s"), *Enum->GetName())
912 Возвращает TEXT("")
```

<a id="sym-202872"></a>

## UPropertyValue::GetRecordedDataAsEnumIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 915 · function

```
int32 UPropertyValue::GetRecordedDataAsEnumIndex()
```

AST · строки 915–941

```
917 Объявляет — UEnum* Enum = GetEnumPropertyEnum();
918 Если (!Enum)
920   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid enum for enum property '%ls'", *GetFullDisplayString())
921   Возвращает INDEX_NONE
924 Если (!HasRecordedData())
926   Вызывает UE_LOGF(LogVariantContent, Error, "Enum property '%ls' has no recorded data!", *GetFullDisplayString())
927   Возвращает INDEX_NONE
930 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
931 Вызывает ensure(RecordedData.Num() == GetValueSizeInBytes())
933 Объявляет — bool bEnumIsSignedInt = IsNumericPropertySigned();
934 Если (!bEnumIsSignedInt && !IsNumericPropertyUnsigned())
936   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid underlying format for enum property!")
937   Возвращает INDEX_NONE
940 Возвращает EnumValueBytesToIndex(Enum, RecordedData, bEnumIsSignedInt)
```

<a id="sym-202873"></a>

## UPropertyValue::SanitizeRecordedEnumData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 943 · function

```
void UPropertyValue::SanitizeRecordedEnumData()
```

AST · строки 943–966

```
945 Объявляет — UEnum* Enum = GetEnumPropertyEnum();
946 Если (!Enum)
948   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid enum for enum property '%ls'", *GetFullDisplayString())
949   Завершает вызов без значения
952 Объявляет — int32 CurrentIndex = GetRecordedDataAsEnumIndex();
953 Если (!IsEnumIndexValid(Enum, CurrentIndex))
955   Если (IsEnumIndexValid(Enum, 0))
958     Вызывает SetRecordedDataFromEnumIndex(0)
960   Иначе
962     Вызывает UE_LOGF(LogVariantContent, Error, "Enum property '%ls' points to an enum that doesn't have any valid values!", *GetFullDisplayString())
963     Завершает вызов без значения
```

<a id="sym-202874"></a>

## UPropertyValue::SetRecordedDataFromEnumIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 968 · function

```
void UPropertyValue::SetRecordedDataFromEnumIndex(int32 Index)
```

AST · строки 968–998

```
970 Объявляет — UEnum* Enum = GetEnumPropertyEnum();
971 Если (!Enum)
973   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid enum for enum property '%ls'", *GetFullDisplayString())
974   Завершает вызов без значения
977 Если (!IsEnumIndexValid(Enum, Index))
979   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid index for enum '%ls'!", *Enum->GetName())
980   Завершает вызов без значения
983 Объявляет — bool bEnumIsSignedInt = IsNumericPropertySigned();
984 Если (!bEnumIsSignedInt && !IsNumericPropertyUnsigned())
986   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid underlying format for enum property!")
987   Завершает вызов без значения
990 Объявляет — int32 Size = GetValueSizeInBytes();
991 Объявляет — TArray<uint8> NewValueBytes = EnumIndexToValueBytes(Enum, Index, Size, bEnumIsSignedInt);
993 Вызывает ensure(NewValueBytes.Num() == Size)
995 Вызывает Modify()
997 Вызывает SetRecordedDataInternal(NewValueBytes.GetData(), Size)
```

<a id="sym-202875"></a>

## UPropertyValue::IsNumericPropertySigned

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1000 · function

```
bool UPropertyValue::IsNumericPropertySigned()
```

AST · строки 1000–1014

```
1002 Объявляет — FProperty* Prop = GetProperty();
1003 Если (FNumericProperty* NumericProp = CastField<FNumericProperty>(Prop))
1005   Возвращает NumericProp->IsInteger() && NumericProp->CanHoldValue(-1)
1007 Иначе
1007   Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(Prop))
1009     Записывает в NumericProp значение EnumProp->GetUnderlyingProperty()
1010     Возвращает NumericProp->IsInteger() && NumericProp->CanHoldValue(-1)
1013 Возвращает false
```

<a id="sym-202876"></a>

## UPropertyValue::IsNumericPropertyUnsigned

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1016 · function

```
bool UPropertyValue::IsNumericPropertyUnsigned()
```

AST · строки 1016–1030

```
1018 Объявляет — FProperty* Prop = GetProperty();
1019 Если (FNumericProperty* NumericProp = CastField<FNumericProperty>(Prop))
1021   Возвращает NumericProp->IsInteger() && !NumericProp->CanHoldValue(-1)
1023 Иначе
1023   Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(Prop))
1025     Записывает в NumericProp значение EnumProp->GetUnderlyingProperty()
1026     Возвращает NumericProp->IsInteger() && !NumericProp->CanHoldValue(-1)
1029 Возвращает false
```

<a id="sym-202877"></a>

## UPropertyValue::IsNumericPropertyFloatingPoint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1032 · function

```
bool UPropertyValue::IsNumericPropertyFloatingPoint()
```

AST · строки 1032–1046

```
1034 Объявляет — FProperty* Prop = GetProperty();
1035 Если (FNumericProperty* NumericProp = CastField<FNumericProperty>(Prop))
1037   Возвращает NumericProp->IsFloatingPoint()
1039 Иначе
1039   Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(Prop))
1041     Записывает в NumericProp значение EnumProp->GetUnderlyingProperty()
1042     Возвращает NumericProp->IsFloatingPoint()
1045 Возвращает false
```

<a id="sym-202878"></a>

## UPropertyValue::GetNamePropertyName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1048 · function

```
const FName & UPropertyValue::GetNamePropertyName() const
```

Границы Ctags · строки 1048–1051

```
1050 Возвращает TempName
```

<a id="sym-202879"></a>

## UPropertyValue::GetStrPropertyString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1053 · function

```
const FString & UPropertyValue::GetStrPropertyString() const
```

Границы Ctags · строки 1053–1056

```
1055 Возвращает TempStr
```

<a id="sym-202880"></a>

## UPropertyValue::GetTextPropertyText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1058 · function

```
const FText & UPropertyValue::GetTextPropertyText() const
```

Границы Ctags · строки 1058–1061

```
1060 Возвращает TempText
```

<a id="sym-202881"></a>

## UPropertyValue::GetPropertyName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1063 · function

```
FName UPropertyValue::GetPropertyName() const
```

AST · строки 1063–1072

```
1065 Объявляет — FProperty* Prop = GetProperty();
1066 Если (Prop)
1068   Возвращает Prop->GetFName()
1071 Возвращает FName()
```

<a id="sym-202882"></a>

## UPropertyValue::GetPropertyTooltip

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1074 · function

```
FText UPropertyValue::GetPropertyTooltip() const
```

AST · строки 1074–1085

```
1076 Ветка препроцессора — #if WITH_EDITOR
1077   Объявляет — FProperty* Prop = GetProperty();
1078   Если (Prop)
1080     Возвращает Prop->GetToolTipText()
1084 Возвращает FText()
```

<a id="sym-202883"></a>

## UPropertyValue::GetFullDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1087 · function

```
const FString & UPropertyValue::GetFullDisplayString() const
```

Границы Ctags · строки 1087–1090

```
1089 Возвращает FullDisplayString
```

<a id="sym-202884"></a>

## UPropertyValue::GetLeafDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1092 · function

```
FString UPropertyValue::GetLeafDisplayString() const
```

AST · строки 1092–1103

```
1094 Объявляет — FString LeftString;
1095 Объявляет — FString RightString;
1097 Если (FullDisplayString.Split(PATH_DELIMITER, &LeftString, &RightString, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
1099   Возвращает RightString
1102 Возвращает FullDisplayString
```

<a id="sym-202885"></a>

## UPropertyValue::GetBaseDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1105 · function

```
FString UPropertyValue::GetBaseDisplayString() const
```

AST · строки 1105–1116

```
1107 Объявляет — FString LeftString;
1108 Объявляет — FString RightString;
1110 Если (FullDisplayString.Split(PATH_DELIMITER, &LeftString, &RightString, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
1112   Возвращает LeftString
1115 Возвращает FullDisplayString
```

<a id="sym-202886"></a>

## UPropertyValue::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1118 · function

```
int32 UPropertyValue::GetValueSizeInBytes() const
```

AST · строки 1118–1132

```
1120 Объявляет — FProperty* Prop = GetProperty();
1121 Если (FEnumProperty* PropAsEnumProp = CastField<FEnumProperty>(Prop))
1123   Возвращает PropAsEnumProp->GetUnderlyingProperty()->GetElementSize()
1125 Иначе
1125   Если (Prop)
1127     Возвращает Prop->GetElementSize()
1130 Вызывает UE_LOGF(LogVariantContent, Warning, "Returning size zero for PropertyValue '%ls'", *GetFullDisplayString())
1131 Возвращает 0
```

<a id="sym-202887"></a>

## UPropertyValue::GetPropertyOffsetInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1134 · function

```
int32 UPropertyValue::GetPropertyOffsetInBytes() const
```

AST · строки 1134–1145

```
1136 Объявляет — FProperty* Prop = GetProperty();
1137 Если (Prop)
1139   Возвращает Prop->GetOffset_ForInternal()
1143 Вызывает UE_LOGF(LogVariantContent, Warning, "Returning offset zero for PropertyValue '%ls'", *GetFullDisplayString())
1144 Возвращает 0
```

<a id="sym-202888"></a>

## UPropertyValue::HasRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1147 · function

```
bool UPropertyValue::HasRecordedData() const
```

AST · строки 1147–1150

```
1149 Возвращает bHasRecordedData
```

<a id="sym-202889"></a>

## UPropertyValue::GetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1152 · function

```
const TArray<uint8> & UPropertyValue::GetRecordedData()
```

Границы Ctags · строки 1152–1181

```
1154 Вызывает ValueBytes.SetNum(GetValueSizeInBytes())
1158 Объявляет — FFieldClass* PropClass = GetPropertyClass();
1159 Если (bHasRecordedData && PropClass && PropClass->IsChildOf(FObjectPropertyBase::StaticClass()) && !TempObjPtr.IsNull())
1161   Объявляет — UObject* Obj = TempObjPtr.LoadSynchronous();
1162   Если ( Obj && Obj->IsValidLowLevel() && Obj->IsA( GetObjectPropertyObjectClass() ) )
1164     Вызывает SetRecordedDataInternal((uint8*)&Obj, sizeof(UObject*))
1166   Иначе
1168     Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to find object with the correct class at path '%ls' for property '%ls'. Value will be ignored.", *TempObjPtr.ToString(), *FullDisplayString )
1174     Вызывает ValueBytes.SetNumUninitialized( GetValueSizeInBytes() )
1175     Вызывает FMemory::Memset( ValueBytes.GetData(), 0, ValueBytes.Num() )
1176     Записывает в bHasRecordedData значение false
1180 Возвращает ValueBytes
```

<a id="sym-202890"></a>

## UPropertyValue::SetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1183 · function

```
void UPropertyValue::SetRecordedData(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset)
```

AST · строки 1183–1227

```
1185 Вызывает Modify()
1187 Если (NumBytes > 0)
1192   Если (NumBytes == sizeof(FName) && GetPropertyClass()->IsChildOf(FNameProperty::StaticClass()))
1194     Записывает в TempName значение *((FName*)NewDataBytes)
1195     Вызывает SetRecordedDataInternal((uint8*)&TempName, NumBytes, Offset)
1197   Иначе
1197     Если (NumBytes == sizeof(FString) && GetPropertyClass()->IsChildOf(FStrProperty::StaticClass()))
1199       Записывает в TempStr значение *((FString*)NewDataBytes)
1200       Вызывает SetRecordedDataInternal((uint8*)&TempStr, NumBytes, Offset)
1202     Иначе
1202       Если (NumBytes == sizeof(FText) && GetPropertyClass()->IsChildOf(FTextProperty::StaticClass()))
1204         Записывает в TempText значение *((FText*)NewDataBytes)
1205         Вызывает SetRecordedDataInternal((uint8*)&TempText, NumBytes, Offset)
1207       Иначе
1209         Вызывает SetRecordedDataInternal(NewDataBytes, NumBytes, Offset)
1214         Объявляет — FFieldClass* PropClass = GetPropertyClass();
1215         Если (PropClass && PropClass->IsChildOf(FObjectPropertyBase::StaticClass()))
1217           Объявляет — UObject* Obj = *( ( UObject** ) ValueBytes.GetData() );
1218           Записывает в TempObjPtr значение Obj
1221         Если (UEnum* Enum = GetEnumPropertyEnum())
1223           Вызывает SanitizeRecordedEnumData()
```

<a id="sym-202891"></a>

## UPropertyValue::GetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1230 · function

```
uint32 UPropertyValue::GetDisplayOrder() const
```

AST · строки 1230–1233

```
1232 Возвращает DisplayOrder
```

<a id="sym-202892"></a>

## UPropertyValue::SetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1235 · function

```
void UPropertyValue::SetDisplayOrder(uint32 InDisplayOrder)
```

AST · строки 1235–1245

```
1237 Если (InDisplayOrder == DisplayOrder)
1239   Завершает вызов без значения
1242 Вызывает Modify()
1244 Записывает в DisplayOrder значение InDisplayOrder
```

<a id="sym-202893"></a>

## UPropertyValue::SetRecordedDataInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1248 · function

```
void UPropertyValue::SetRecordedDataInternal(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset)
```

AST · строки 1248–1262

```
1250 Если (NumBytes <= 0)
1252   Завершает вызов без значения
1255 Если (ValueBytes.Num() < NumBytes + Offset)
1257   Вызывает ValueBytes.SetNumUninitialized(NumBytes+Offset)
1260 Вызывает FMemory::Memcpy(ValueBytes.GetData() + Offset, NewDataBytes, NumBytes)
1261 Записывает в bHasRecordedData значение true
```

<a id="sym-202894"></a>

## UPropertyValue::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1264 · function

```
const TArray<uint8> & UPropertyValue::GetDefaultValue()
```

Границы Ctags · строки 1264–1346

```
1266 Если (DefaultValue.Num() == 0)
1268   Если (UVariantObjectBinding* Binding = GetParent())
1270     Если (UObject* Object = Binding->GetObject())
1272       Объявляет — int32 NumBytes = GetValueSizeInBytes();
1273       Вызывает DefaultValue.SetNumZeroed(NumBytes)
1275       Если (Resolve(Object->GetClass()->GetDefaultObject()))
1277         Если (FBoolProperty* PropAsBool = CastField<FBoolProperty>(LeafProperty))
1279           Объявляет — bool* DefaultValueAsBoolPtr = (bool*)DefaultValue.GetData();
1280           Записывает в *DefaultValueAsBoolPtr значение PropAsBool->GetPropertyValue(PropertyValuePtr)
1282         Иначе
1284           Если (FEnumProperty* PropAsEnum = CastField<FEnumProperty>(LeafProperty))
1286             Объявляет — FNumericProperty* UnderlyingProp = PropAsEnum->GetUnderlyingProperty();
1287             Записывает в NumBytes значение UnderlyingProp->GetElementSize()
1291           Если (PropertyValuePtr)
1293             Если (FSoftObjectProperty* PropAsSoft = CastField<FSoftObjectProperty>(LeafProperty))
1295               Объявляет — UObject* DefaultObj = PropAsSoft->LoadObjectPropertyValue(PropertyValuePtr);
1296               Вызывает FMemory::Memcpy(DefaultValue.GetData(), (uint8*)&DefaultObj, NumBytes)
1298             Иначе
1300               Вызывает FMemory::Memcpy(DefaultValue.GetData(), PropertyValuePtr, NumBytes)
1308           Если (UEnum* Enum = GetEnumPropertyEnum())
1310             Объявляет — bool bEnumIsSignedInt = IsNumericPropertySigned();
1311             Если (!bEnumIsSignedInt && !IsNumericPropertyUnsigned())
1313               Вызывает UE_LOGF(LogVariantContent, Error, "Invalid underlying format for enum property!")
1314               Возвращает DefaultValue
1317             Объявляет — int32 Size = GetValueSizeInBytes();
1318             Объявляет — int32 Index = EnumValueBytesToIndex(Enum, DefaultValue, bEnumIsSignedInt);
1319             Если (!IsEnumIndexValid(Enum, Index))
1321               Если (IsEnumIndexValid(Enum, 0))
1323                 Объявляет — TArray<uint8> SanitizedDefault = EnumIndexToValueBytes(Enum, 0, Size, bEnumIsSignedInt);
1325                 Вызывает ensure(SanitizedDefault.Num() == Size)
1326                 Вызывает Swap(SanitizedDefault, DefaultValue)
1328               Иначе
1330                 Вызывает UE_LOGF(LogVariantContent, Error, "Enum property '%ls' points to an enum that doesn't have any valid values!", *GetFullDisplayString())
1339       Вызывает ClearLastResolve()
1340       Вызывает Resolve()
1345 Возвращает DefaultValue
```

<a id="sym-202895"></a>

## UPropertyValue::ClearDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1348 · function

```
void UPropertyValue::ClearDefaultValue()
```

Передаёт управление DefaultValue.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1348–1351

```
1350 Вызывает DefaultValue.Empty()
```

<a id="sym-202896"></a>

## UPropertyValue::IsRecordedDataCurrent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1353 · function

```
bool UPropertyValue::IsRecordedDataCurrent()
```

AST · строки 1353–1420

```
1355 Если (!Resolve())
1357   Возвращает false
1360 Если (!HasRecordedData())
1362   Возвращает false
1365 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
1366 Объявляет — TArray<uint8> CurrentData = GetDataFromResolvedObject();
1368 Объявляет — FFieldClass* PropClass = GetPropertyClass();
1369 Если (PropClass)
1373   Если (PropClass->IsChildOf(FNameProperty::StaticClass()))
1375     Объявляет — FName CurrentFName = *((FName*)CurrentData.GetData());
1376     Возвращает TempName.IsEqual(CurrentFName)
1378   Иначе
1378     Если (PropClass->IsChildOf(FStrProperty::StaticClass()))
1380       Объявляет — FString CurrentFString = *((FString*)CurrentData.GetData());
1381       Возвращает TempStr.Equals(CurrentFString)
1383     Иначе
1383       Если (PropClass->IsChildOf(FTextProperty::StaticClass()))
1385         Объявляет — FText CurrentFText = *((FText*)CurrentData.GetData());
1386         Возвращает TempText.EqualTo(CurrentFText)
1396 Если (PropCategory == EPropertyValueCategory::RelativeRotation)
1398   Объявляет — const FRotator* RecordedRotator = (const FRotator*)RecordedData.GetData();
1399   Объявляет — const FRotator* CurrentRotator = (const FRotator*)CurrentData.GetData();
1404   Если ( RecordedRotator && CurrentRotator )
1406     Объявляет — const FQuat RecordedQuat = RecordedRotator->Quaternion();
1407     Объявляет — const FQuat CurrentQuat = CurrentRotator->Quaternion();
1408     Возвращает RecordedQuat.Equals( CurrentQuat )
1411 Иначе
1411   Если (PropCategory == EPropertyValueCategory::RelativeLocation || PropCategory == EPropertyValueCategory::RelativeScale3D)
1413     Объявляет — const FVector* RecordedVec = (const FVector*)RecordedData.GetData();
1414     Объявляет — const FVector* CurrentVec = (const FVector*)CurrentData.GetData();
1416     Возвращает RecordedVec->Equals(*CurrentVec)
1419 Возвращает RecordedData == CurrentData
```

<a id="sym-202897"></a>

## UPropertyValue::GetOnPropertyApplied

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1422 · function

```
FOnPropertyApplied & UPropertyValue::GetOnPropertyApplied()
```

Границы Ctags · строки 1422–1425

```
1424 Возвращает OnPropertyApplied
```

<a id="sym-202898"></a>

## UPropertyValue::GetOnPropertyRecorded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1427 · function

```
FOnPropertyRecorded & UPropertyValue::GetOnPropertyRecorded()
```

Границы Ctags · строки 1427–1430

```
1429 Возвращает OnPropertyRecorded
```

<a id="sym-202899"></a>

## UPropertyValue::GetProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1432 · function

```
FProperty * UPropertyValue::GetProperty() const
```

AST · строки 1432–1435

```
1434 Возвращает LeafProperty
```

<a id="sym-202900"></a>

## UPropertyValue::ApplyViaFunctionSetter

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1437 · function

```
void UPropertyValue::ApplyViaFunctionSetter(UObject * TargetObject)
```

AST · строки 1437–1543

```
1441 Если (!TargetObject)
1443   Вызывает UE_LOGF(LogVariantContent, Error, "Trying to apply via function setter with a nullptr target object! (UPropertyValue: %ls)", *GetFullDisplayString())
1444   Завершает вызов без значения
1446 Если (!PropertySetter)
1448   Вызывает UE_LOGF(LogVariantContent, Error, "Trying to apply via function setter with a nullptr function setter! (UPropertyValue: %ls)", *GetFullDisplayString())
1449   Завершает вызов без значения
1452 Объявляет — FProperty* LastParameter = nullptr;
1455 Цикл — for ( TFieldIterator<FProperty> It(PropertySetter); It && (It->PropertyFlags&(CPF_Parm|CPF_ReturnParm)) == CPF_Parm; ++It )
1457   Записывает в LastParameter значение *It
1461 Объявляет — uint8* Parms = (uint8*)FMemory_Alloca(PropertySetter->ParmsSize);
1462 Вызывает FMemory::Memzero( Parms, PropertySetter->ParmsSize )
1464 Цикл — for (TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
1466   Объявляет — FProperty* LocalProp = *It;
1467   Вызывает checkSlow(LocalProp)
1468   Если (!LocalProp->HasAnyPropertyFlags(CPF_ZeroConstructor))
1470     Вызывает LocalProp->InitializeValue_InContainer(Parms)
1474 Объявляет — const uint32 ExportFlags = PPF_None;
1475 Объявляет — int32 NumParamsEvaluated = 0;
1476 Объявляет — bool bAppliedRecordedData = false;
1478 Объявляет — FFieldClass* ThisValueClass = GetPropertyClass();
1479 Объявляет — int32 ThisValueSize = GetValueSizeInBytes();
1480 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
1482 Цикл — for( TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_OutParm|CPF_ReturnParm); ++It, NumParamsEvaluated++ )
1484   Объявляет — FProperty* PropertyParam = *It;
1485   Вызывает checkSlow(PropertyParam)
1488   Объявляет — FString* Defaults = PropertySetterParameterDefaults.Find(PropertyParam->GetName());
1489   Если (Defaults)
1491     Объявляет — const TCHAR* Result = PropertyParam->ImportText_Direct( **Defaults, PropertyParam->ContainerPtrToValuePtr<uint8>(Parms), NULL, ExportFlags );
1492     Если (!Result)
1494       Вызывает UE_LOGF(LogVariantContent, Error, "Failed at applying the default value for parameter '%ls' of PropertyValue '%ls'", *PropertyParam->GetName(), *GetFullDisplayString())
1499   Если (!bAppliedRecordedData && PropertyParam->GetClass() == ThisValueClass)
1501     Объявляет — bool bParamMatchesThisProperty = true;
1503     Если (ThisValueClass->IsChildOf(FStructProperty::StaticClass()))
1505       Объявляет — UScriptStruct* ThisStruct = GetStructPropertyStruct();
1506       Объявляет — UScriptStruct* PropStruct = CastField<FStructProperty>(PropertyParam)->Struct;
1508       Записывает в bParamMatchesThisProperty значение (ThisStruct == PropStruct)
1511     Если (bParamMatchesThisProperty)
1513       Объявляет — uint8* StartAddr = It->ContainerPtrToValuePtr<uint8>(Parms);
1514       Вызывает FMemory::Memcpy(StartAddr, RecordedData.GetData(), ThisValueSize)
1515       Записывает в bAppliedRecordedData значение true
1521 Если (PropertySetter->GetName() == TEXT("SetVisibility") && PropertySetter->ParmsSize == 2 && Parms)
1523   Записывает в Parms[1] значение true
1528 Если (bAppliedRecordedData)
1530   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1531   Вызывает TargetObject->ProcessEvent(PropertySetter, Parms)
1533 Иначе
1535   Вызывает UE_LOGF(LogVariantContent, Error, "Did not find a parameter that could receive our value of class %ls", *GetPropertyClass()->GetName())
1539 Цикл — for( TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm); ++It )
1541   Вызывает It->DestroyValue_InContainer(Parms)
```

<a id="sym-202901"></a>

## UPropertyValue::ResolveUSCSNodeRecursive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1545 · function

```
bool UPropertyValue::ResolveUSCSNodeRecursive(const USCS_Node * Node,int32 SegmentIndex)
```

AST · строки 1545–1567

```
1549 Если (SegmentIndex >= (CapturedPropSegments.Num() - 1))
1551   Возвращает ResolvePropertiesRecursive(Node->ComponentClass, Node->ComponentTemplate, SegmentIndex)
1555 Объявляет — FCapturedPropSegment& Seg = CapturedPropSegments[SegmentIndex];
1556 Объявляет — FString TargetComponentNameSuffixed = Seg.ComponentName + TEXT("_GEN_VARIABLE");
1557 Перебор — for (const USCS_Node* ChildNode : Node->GetChildNodes())
1559   Если (ChildNode->ComponentClass->IsChildOf(UActorComponent::StaticClass()) && TargetComponentNameSuffixed == ChildNode->ComponentTemplate->GetName())
1562     Возвращает ResolveUSCSNodeRecursive(ChildNode, SegmentIndex + 1)
1566 Возвращает false
```

<a id="sym-202902"></a>

## UPropertyValue::ResolvePropertiesRecursive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1569 · function

```
bool UPropertyValue::ResolvePropertiesRecursive(UStruct * ContainerClass,void * ContainerAddress,int32 SegmentIndex)
```

AST · строки 1569–1815

```
1573 Объявляет — FCapturedPropSegment& Seg = CapturedPropSegments[SegmentIndex];
1575 Объявляет — const int32 ArrayIndex = Seg.PropertyIndex == INDEX_NONE ? 0 : Seg.PropertyIndex;
1577 Если (SegmentIndex == 0)
1579   Записывает в ParentContainerClass значение ContainerClass
1580   Записывает в ParentContainerAddress значение ContainerAddress
1583 Объявляет — FProperty* Property = FindFProperty<FProperty>(ContainerClass, *Seg.PropertyName);
1584 Если (Property)
1587   Если (SegmentIndex < (CapturedPropSegments.Num()-1))
1590     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
1594       Если ( UObject* CurrentObject = ObjectProperty->GetPropertyValue_InContainer(ContainerAddress, ArrayIndex) )
1596         Записывает в ParentContainerClass значение CurrentObject->GetClass()
1597         Записывает в ParentContainerAddress значение CurrentObject
1598         Записывает в ParentContainerObject значение CurrentObject
1600         Возвращает ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1)
1606       Иначе
1606         Если (UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(ContainerClass))
1608           Если ((void*)GeneratedClass->GetDefaultObject() == ContainerAddress)
1610             Объявляет — const TArray<USCS_Node*>& BPNodes = GeneratedClass->SimpleConstructionScript->GetAllNodes();
1613             Объявляет — FString TargetComponentNameSuffixed = Seg.ComponentName + TEXT("_GEN_VARIABLE");
1615             Перебор — for (USCS_Node* BPNode : BPNodes)
1617               Если (BPNode->ComponentClass->IsChildOf(ObjectProperty->PropertyClass) && TargetComponentNameSuffixed == BPNode->ComponentTemplate->GetName())
1620                 Записывает в ParentContainerClass значение BPNode->ComponentClass
1621                 Записывает в ParentContainerAddress значение BPNode->ComponentTemplate
1622                 Записывает в ParentContainerObject значение BPNode->ComponentTemplate
1624                 Возвращает ResolvePropertiesRecursive(BPNode->ComponentClass, BPNode->ComponentTemplate, SegmentIndex + 1)
1631     Иначе
1631       Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
1633         Объявляет — FWeakObjectPtr WeakObject = WeakObjectProperty->GetPropertyValue_InContainer(ContainerAddress, ArrayIndex);
1637         Если ( UObject* CurrentObject = WeakObject.Get() )
1639           Записывает в ParentContainerClass значение CurrentObject->GetClass()
1640           Записывает в ParentContainerAddress значение CurrentObject
1641           Записывает в ParentContainerObject значение CurrentObject
1643           Возвращает ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1)
1647       Иначе
1647         Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
1649           Объявляет — FSoftObjectPtr SoftObject = SoftObjectProperty->GetPropertyValue_InContainer(ContainerAddress, ArrayIndex);
1653           Если ( UObject* CurrentObject = SoftObject.Get() )
1655             Записывает в ParentContainerClass значение CurrentObject->GetClass()
1656             Записывает в ParentContainerAddress значение CurrentObject
1657             Записывает в ParentContainerObject значение CurrentObject
1659             Возвращает ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1)
1665         Иначе
1665           Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
1667             Объявляет — void* StructAddress = StructProp->ContainerPtrToValuePtr<void>(ContainerAddress, ArrayIndex);
1669             Записывает в ParentContainerClass значение StructProp->Struct
1670             Записывает в ParentContainerAddress значение StructAddress
1672             Возвращает ResolvePropertiesRecursive(StructProp->Struct, StructAddress, SegmentIndex + 1)
1674           Иначе
1674             Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
1681               Объявляет — FCapturedPropSegment NextSeg = CapturedPropSegments[SegmentIndex+1];
1683               Объявляет — int32 InnerArrayIndex = NextSeg.PropertyIndex == INDEX_NONE ? 0 : NextSeg.PropertyIndex;
1685               Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ContainerAddress));
1689               Если (!ArrayHelper.IsValidIndex(InnerArrayIndex))
1691                 Возвращает false
1699               Если (SegmentIndex == CapturedPropSegments.Num() - 2)
1701                 Записывает в LeafProperty значение ArrayProp->Inner
1702                 Записывает в PropertyValuePtr значение ArrayHelper.GetRawPtr(InnerArrayIndex)
1704                 Возвращает true
1707               Если ( FStructProperty* ArrayOfStructsProp = CastField<FStructProperty>(ArrayProp->Inner) )
1709                 Объявляет — void* StructAddress = static_cast<void*>(ArrayHelper.GetRawPtr(InnerArrayIndex));
1711                 Записывает в ParentContainerClass значение ArrayOfStructsProp->Struct
1712                 Записывает в ParentContainerAddress значение StructAddress
1715                 Возвращает ResolvePropertiesRecursive(ArrayOfStructsProp->Struct, StructAddress, SegmentIndex + 2)
1717               Если ( FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProp->Inner) )
1726                 Если (!NextSeg.ComponentName.IsEmpty())
1728                   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ArrayHelper.Num(); ComponentIndex++)
1730                     Объявляет — void* ObjPtrContainer = ArrayHelper.GetRawPtr(ComponentIndex);
1731                     Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ObjPtrContainer);
1733                     Если (CurrentObject && CurrentObject->IsA(UActorComponent::StaticClass()) && CurrentObject->GetName() == NextSeg.ComponentName)
1735                       Записывает в ParentContainerClass значение CurrentObject->GetClass()
1736                       Записывает в ParentContainerAddress значение CurrentObject
1737                       Записывает в ParentContainerObject значение CurrentObject
1740                       Возвращает ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 2)
1748                 Иначе
1751                   Если (ArrayHelper.IsValidIndex(InnerArrayIndex))
1753                     Объявляет — void* ObjPtrContainer = ArrayHelper.GetRawPtr(InnerArrayIndex);
1754                     Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ObjPtrContainer);
1755                     Если (CurrentObject && CurrentObject->IsA(UActorComponent::StaticClass()))
1757                       Если (ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 2))
1759                         Записывает в ParentContainerClass значение CurrentObject->GetClass()
1760                         Записывает в ParentContainerAddress значение CurrentObject
1761                         Записывает в ParentContainerObject значение CurrentObject
1762                         Записывает в NextSeg.ComponentName значение CurrentObject->GetName()
1763                         Возвращает true
1769                   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ArrayHelper.Num(); ComponentIndex++)
1772                     Если (ComponentIndex == InnerArrayIndex)
1774                       Переходит к следующей итерации — continue;
1777                     Объявляет — void* ObjPtrContainer = ArrayHelper.GetRawPtr(ComponentIndex);
1778                     Объявляет — UObject* CurrentObject = InnerObjectProperty->GetObjectPropertyValue(ObjPtrContainer);
1779                     Если (CurrentObject && CurrentObject->IsA(UActorComponent::StaticClass()))
1781                       Если (ResolvePropertiesRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 2))
1783                         Записывает в ParentContainerClass значение CurrentObject->GetClass()
1784                         Записывает в ParentContainerAddress значение CurrentObject
1785                         Записывает в ParentContainerObject значение CurrentObject
1786                         Записывает в NextSeg.ComponentName значение CurrentObject->GetName()
1787                         Возвращает true
1794             Иначе
1794               Если ( FSetProperty* SetProperty = CastField<FSetProperty>(Property) )
1798               Иначе
1798                 Если ( FMapProperty* MapProperty = CastField<FMapProperty>(Property) )
1804   Иначе
1806     Записывает в LeafProperty значение Property
1807     Записывает в PropertyValuePtr значение LeafProperty->ContainerPtrToValuePtr<uint8>(ContainerAddress, ArrayIndex)
1809     Возвращает true
1813 Вызывает ClearLastResolve()
1814 Возвращает false
```

<a id="sym-202903"></a>

## UPropertyValueTransform::UPropertyValueTransform

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1817 · function

```
UPropertyValueTransform::UPropertyValueTransform(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1817–1820

```
1818 Инициализирует — : Super(ObjectInitializer)
1819 Пустое тело функции.
```

<a id="sym-202904"></a>

## UPropertyValueTransform::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1822 · function

```
void UPropertyValueTransform::Serialize(FArchive & Ar)
```

AST · строки 1822–1847

```
1824 Вызывает Super::Serialize(Ar)
1827 Если (this->HasAnyFlags(RF_ClassDefaultObject))
1829   Завершает вызов без значения
1832 Выбор ветви — switch (PropCategory)
1834   Ветка EPropertyValueCategory::RelativeLocation
1835     Записывает в PropertySetterName значение FName(TEXT("K2_SetRelativeLocation"))
1836     Выходит из ближайшего цикла или switch — break;
1837   Ветка EPropertyValueCategory::RelativeRotation
1838     Записывает в PropertySetterName значение FName(TEXT("K2_SetRelativeRotation"))
1839     Выходит из ближайшего цикла или switch — break;
1840   Ветка EPropertyValueCategory::RelativeScale3D
1841     Записывает в PropertySetterName значение FName(TEXT("SetRelativeScale3D"))
1842     Выходит из ближайшего цикла или switch — break;
1843   Ветка default
1844     Вызывает UE_LOGF(LogVariantContent, Error, "Problem serializing old PropertyValueTransform '%ls'", *GetFullDisplayString())
1845     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-202905"></a>

## UPropertyValueVisibility::UPropertyValueVisibility

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1849 · function

```
UPropertyValueVisibility::UPropertyValueVisibility(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1849–1852

```
1850 Инициализирует — : Super(ObjectInitializer)
1851 Пустое тело функции.
```

<a id="sym-202906"></a>

## UPropertyValueVisibility::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValue.cpp, строка 1854 · function

```
void UPropertyValueVisibility::Serialize(FArchive & Ar)
```

AST · строки 1854–1873

```
1856 Вызывает Super::Serialize(Ar)
1859 Если (this->HasAnyFlags(RF_ClassDefaultObject))
1861   Завершает вызов без значения
1864 Выбор ветви — switch (PropCategory)
1866   Ветка EPropertyValueCategory::Visibility
1867     Записывает в PropertySetterName значение FName(TEXT("SetVisibility"))
1868     Выходит из ближайшего цикла или switch — break;
1869   Ветка default
1870     Вызывает UE_LOGF(LogVariantContent, Error, "Problem serializing old PropertyValueVisibility '%ls'", *GetFullDisplayString())
1871     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-202907"></a>

## UPropertyValueColor::UPropertyValueColor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueColor.cpp, строка 14 · function

```
UPropertyValueColor::UPropertyValueColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-202908"></a>

## UPropertyValueColor::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueColor.cpp, строка 19 · function

```
TArray<uint8> UPropertyValueColor::GetDataFromResolvedObject() const
```

AST · строки 19–45

```
21 Объявляет — int32 PropertySizeBytes = GetValueSizeInBytes();
22 Объявляет — TArray<uint8> CurrentData;
23 Вызывает CurrentData.SetNumZeroed(PropertySizeBytes)
25 Если (!HasValidResolve())
27   Возвращает CurrentData
31 Если (PropertySetterName == TEXT("SetLightColor"))
33   Объявляет — ULightComponent* ContainerObject = (ULightComponent*) ParentContainerAddress;
34   Если (!ContainerObject || !ContainerObject->IsValidLowLevel())
36     Вызывает UE_LOGF(LogVariantContent, Error, "UPropertyValueColor '%ls' does not have a ULightComponent as parent address!", *GetFullDisplayString())
37     Возвращает CurrentData
40   Объявляет — FLinearColor Col = ContainerObject->GetLightColor();
41   Вызывает FMemory::Memcpy(CurrentData.GetData(), &Col, PropertySizeBytes)
44 Возвращает CurrentData
```

<a id="sym-202909"></a>

## UPropertyValueColor::GetStructPropertyStruct

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueColor.cpp, строка 47 · function

```
UScriptStruct * UPropertyValueColor::GetStructPropertyStruct() const
```

AST · строки 47–52

```
49 Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
50 Объявляет — static UScriptStruct* LinearColorScriptStruct = FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("LinearColor"));
51 Возвращает LinearColorScriptStruct
```

<a id="sym-202910"></a>

## UPropertyValueColor::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueColor.cpp, строка 54 · function

```
int32 UPropertyValueColor::GetValueSizeInBytes() const
```

Возвращает результат sizeof с аргументами FLinearColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает sizeof(FLinearColor)
```

<a id="sym-202911"></a>

## UPropertyValueMaterial::UPropertyValueMaterial

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 17 · function

```
UPropertyValueMaterial::UPropertyValueMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-202912"></a>

## UPropertyValueMaterial::GetMaterial

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 22 · function

```
UMaterialInterface * UPropertyValueMaterial::GetMaterial()
```

AST · строки 22–33

```
24 Если (!HasRecordedData())
26   Возвращает nullptr
31 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
32 Возвращает *(UMaterialInterface**)RecordedData.GetData()
```

<a id="sym-202913"></a>

## UPropertyValueMaterial::SetMaterial

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 35 · function

```
void UPropertyValueMaterial::SetMaterial(UMaterialInterface * Mat)
```

AST · строки 35–41

```
37 Если (Mat && Mat->IsValidLowLevel())
39   Вызывает SetRecordedData((uint8*)&Mat, GetValueSizeInBytes())
```

<a id="sym-202914"></a>

## UPropertyValueMaterial::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 43 · function

```
bool UPropertyValueMaterial::Resolve(UObject * Object)
```

AST · строки 43–103

```
45 Если (Object == nullptr)
47   Объявляет — UVariantObjectBinding* Parent = GetParent();
48   Если (Parent)
50     Записывает в Object значение Parent->GetObject()
54 Если (Object == nullptr)
56   Возвращает false
59 Если (CapturedPropSegments.Num() == 0)
61   Возвращает false
68 Объявляет — FCapturedPropSegment OverrideInner = CapturedPropSegments.Pop();
69 Записывает в ParentContainerObject значение Object
70 Объявляет — bool bResolveSucceeded = ResolvePropertiesRecursive(Object->GetClass(), Object, 0);
71 Вызывает CapturedPropSegments.Add(OverrideInner)
73 Если (!bResolveSucceeded)
75   Возвращает false
78 Если (UMeshComponent* ContainerObject = (UMeshComponent*) ParentContainerAddress)
80   Объявляет — int32 NumSegs = CapturedPropSegments.Num();
81   Если (NumSegs < 1)
83     Возвращает false
87   Объявляет — int32 MatIndex = CapturedPropSegments[NumSegs-1].PropertyIndex;
88   Если (!ContainerObject->GetMaterialSlotNames().IsValidIndex(MatIndex))
90     Возвращает false
93 Иначе
95   Возвращает false
99 Записывает в PropertyValuePtr значение nullptr
100 Записывает в LeafProperty значение nullptr
101 Записывает в PropertySetter значение nullptr
102 Возвращает true
```

<a id="sym-202915"></a>

## UPropertyValueMaterial::ContainsProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 105 · function

```
bool UPropertyValueMaterial::ContainsProperty(const FProperty * Prop) const
```

AST · строки 105–116

```
107 Если (OverrideMaterialsProperty == nullptr)
109   Если (FArrayProperty* ArrayProp = FindFProperty<FArrayProperty>(UMeshComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials)))
111     Записывает в OverrideMaterialsProperty значение ArrayProp->Inner
115 Возвращает OverrideMaterialsProperty ? Prop == OverrideMaterialsProperty : false
```

<a id="sym-202916"></a>

## UPropertyValueMaterial::GetPropertyParentContainerClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 118 · function

```
UStruct * UPropertyValueMaterial::GetPropertyParentContainerClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-202917"></a>

## UPropertyValueMaterial::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 123 · function

```
TArray<uint8> UPropertyValueMaterial::GetDataFromResolvedObject() const
```

AST · строки 123–152

```
125 Объявляет — TArray<uint8> CurrentData;
126 Объявляет — int32 PropertySizeBytes = GetValueSizeInBytes();
127 Вызывает CurrentData.SetNumZeroed(PropertySizeBytes)
129 Если (!HasValidResolve())
131   Возвращает CurrentData
134 Объявляет — UMeshComponent* ContainerObject = (UMeshComponent*) ParentContainerAddress;
135 Если (!ContainerObject)
137   Вызывает UE_LOGF(LogVariantContent, Error, "UPropertyValueMaterial '%ls' does not have a UMeshComponent as parent address!", *GetFullDisplayString())
138   Возвращает CurrentData
141 Объявляет — int32 NumSegs = CapturedPropSegments.Num();
142 Если (NumSegs < 1)
144   Возвращает CurrentData
147 Объявляет — int32 MatIndex = CapturedPropSegments[NumSegs-1].PropertyIndex;
148 Объявляет — UMaterialInterface* Mat = ContainerObject->GetMaterial(MatIndex);
150 Вызывает FMemory::Memcpy(CurrentData.GetData(), (uint8*)&Mat, PropertySizeBytes)
151 Возвращает CurrentData
```

<a id="sym-202918"></a>

## UPropertyValueMaterial::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 154 · function

```
void UPropertyValueMaterial::ApplyDataToResolvedObject()
```

AST · строки 154–213

```
156 Если (!HasRecordedData())
158   Завершает вызов без значения
161 Если (!Resolve())
163   Завершает вызов без значения
167 Объявляет — UObject* ContainerOwnerObject = nullptr;
168 Если (UVariantObjectBinding* Parent = GetParent())
170   Объявляет — UObject* OwnerActor = Parent->GetObject();
171   Если (OwnerActor)
173     Вызывает OwnerActor->SetFlags(RF_Transactional)
174     Вызывает OwnerActor->Modify()
175     Записывает в ContainerOwnerObject значение OwnerActor
180 Объявляет — UMeshComponent* ContainerObject = nullptr;
181 Если (UMeshComponent* MeshComponent = (UMeshComponent*) ParentContainerAddress)
183   Если (MeshComponent)
185     Вызывает MeshComponent->SetFlags(RF_Transactional)
186     Вызывает MeshComponent->Modify()
187     Записывает в ContainerObject значение MeshComponent
191 Если (!ContainerObject)
193   Вызывает UE_LOGF(LogVariantContent, Error, "UPropertyValueMaterial '%ls' does not have a UMeshComponent as parent address!", *GetFullDisplayString())
194   Завершает вызов без значения
198 Объявляет — UMaterialInterface* Mat = *((UMaterialInterface**)GetRecordedData().GetData());
199 Если ( !Mat )
201   Вызывает UE_LOGF( LogVariantContent, Error, "Failed to apply recorded data from UPropertyValueMaterial '%ls'!", *GetFullDisplayString() )
202   Завершает вызов без значения
205 Объявляет — int32 NumSegs = CapturedPropSegments.Num();
206 Если (NumSegs > 0)
208   Объявляет — int32 MatIndex = CapturedPropSegments[NumSegs-1].PropertyIndex;
209   Вызывает ContainerObject->SetMaterial(MatIndex, Mat)
212 Вызывает OnPropertyApplied.Broadcast()
```

<a id="sym-202919"></a>

## UPropertyValueMaterial::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 215 · function

```
FFieldClass * UPropertyValueMaterial::GetPropertyClass() const
```

Возвращает результат FObjectProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает FObjectProperty::StaticClass()
```

<a id="sym-202920"></a>

## UPropertyValueMaterial::GetObjectPropertyObjectClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 220 · function

```
UClass * UPropertyValueMaterial::GetObjectPropertyObjectClass() const
```

Возвращает результат UMaterialInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает UMaterialInterface::StaticClass()
```

<a id="sym-202921"></a>

## UPropertyValueMaterial::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 225 · function

```
int32 UPropertyValueMaterial::GetValueSizeInBytes() const
```

Возвращает результат sizeof с аргументами UMaterialInterface*. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает sizeof(UMaterialInterface*)
```

<a id="sym-202922"></a>

## UPropertyValueMaterial::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueMaterial.cpp, строка 230 · function

```
const TArray<uint8> & UPropertyValueMaterial::GetDefaultValue()
```

Границы Ctags · строки 230–271

```
232 Если (DefaultValue.Num() == 0)
234   Если (UVariantObjectBinding* Binding = GetParent())
236     Если (UObject* Object = Binding->GetObject())
238       Объявляет — int32 NumBytes = GetValueSizeInBytes();
239       Вызывает DefaultValue.SetNumZeroed(NumBytes)
241       Если (Resolve(Object->GetClass()->GetDefaultObject()))
243         Если (UMeshComponent* ContainerObject = (UMeshComponent*) ParentContainerAddress)
245           Объявляет — int32 NumSegs = CapturedPropSegments.Num();
246           Если (NumSegs > 0)
248             Объявляет — int32 MatIndex = CapturedPropSegments[NumSegs-1].PropertyIndex;
250             Если (!ContainerObject->GetMaterialSlotNames().IsValidIndex(MatIndex))
252               Вызывает UE_LOGF(LogVariantContent, Warning, "Tried to fetch non-existent material with index %d for object '%ls'! Setting default as nullptr instead", MatIndex, *Object->GetName())
256             Объявляет — UMaterialInterface* DefaultMat = ContainerObject->GetMaterial(MatIndex);
257             Вызывает FMemory::Memcpy(DefaultValue.GetData(), &DefaultMat, NumBytes)
264       Вызывает ClearLastResolve()
265       Вызывает Resolve()
270 Возвращает DefaultValue
```

<a id="sym-202923"></a>

## UPropertyValueOption::UPropertyValueOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 13 · function

```
UPropertyValueOption::UPropertyValueOption(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-202924"></a>

## UPropertyValueOption::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 18 · function

```
bool UPropertyValueOption::Resolve(UObject * Object)
```

AST · строки 18–38

```
20 Если (Object == nullptr)
22   Объявляет — UVariantObjectBinding* Parent = GetParent();
23   Если (Parent)
25     Записывает в Object значение Parent->GetObject()
29 Если (ASwitchActor* SwitchActor = Cast<ASwitchActor>(Object))
31   Записывает в ParentContainerClass значение ASwitchActor::StaticClass()
32   Записывает в ParentContainerAddress значение SwitchActor
33   Возвращает true
36 Вызывает ClearLastResolve()
37 Возвращает false
```

<a id="sym-202925"></a>

## UPropertyValueOption::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 40 · function

```
TArray<uint8> UPropertyValueOption::GetDataFromResolvedObject() const
```

AST · строки 40–58

```
42 Объявляет — int32 PropertySizeBytes = GetValueSizeInBytes();
43 Объявляет — TArray<uint8> CurrentData;
44 Вызывает CurrentData.SetNumZeroed(PropertySizeBytes)
46 Если (!HasValidResolve())
48   Возвращает CurrentData
52 Объявляет — ASwitchActor* ResolvedObject = (ASwitchActor*)ParentContainerAddress;
54 Объявляет — int32 SelectedIndex = ResolvedObject->GetSelectedOption();
55 Вызывает FMemory::Memcpy(CurrentData.GetData(), &SelectedIndex, GetValueSizeInBytes())
57 Возвращает CurrentData
```

<a id="sym-202926"></a>

## UPropertyValueOption::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 60 · function

```
void UPropertyValueOption::ApplyDataToResolvedObject()
```

AST · строки 60–73

```
62 Если (!HasRecordedData() || !Resolve())
64   Завершает вызов без значения
68 Объявляет — ASwitchActor* ResolvedObject = (ASwitchActor*)ParentContainerAddress;
70 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
71 Объявляет — int32 RecordedOption = *((int32*)RecordedData.GetData());
72 Вызывает ResolvedObject->SelectOption(RecordedOption)
```

<a id="sym-202927"></a>

## UPropertyValueOption::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 75 · function

```
const TArray<uint8> & UPropertyValueOption::GetDefaultValue()
```

Границы Ctags · строки 75–85

```
77 Если (DefaultValue.Num() == 0)
79   Объявляет — int32 IndexNone = INDEX_NONE;
80   Вызывает DefaultValue.SetNumUninitialized(sizeof(int32))
81   Вызывает FMemory::Memcpy(DefaultValue.GetData(), &IndexNone, sizeof(IndexNone))
84 Возвращает DefaultValue
```

<a id="sym-202928"></a>

## UPropertyValueOption::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueOption.cpp, строка 87 · function

```
int32 UPropertyValueOption::GetValueSizeInBytes() const
```

Возвращает результат sizeof с аргументами int32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает sizeof(int32)
```

<a id="sym-202929"></a>

## UPropertyValueSoftObject::UPropertyValueSoftObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 16 · function

```
UPropertyValueSoftObject::UPropertyValueSoftObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-202930"></a>

## UPropertyValueSoftObject::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 21 · function

```
int32 UPropertyValueSoftObject::GetValueSizeInBytes() const
```

Возвращает результат sizeof с аргументами UObject*. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает sizeof(UObject*)
```

<a id="sym-202931"></a>

## UPropertyValueSoftObject::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 26 · function

```
FFieldClass * UPropertyValueSoftObject::GetPropertyClass() const
```

Возвращает результат FSoftObjectProperty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FSoftObjectProperty::StaticClass()
```

<a id="sym-202932"></a>

## UPropertyValueSoftObject::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 31 · function

```
void UPropertyValueSoftObject::ApplyDataToResolvedObject()
```

AST · строки 31–83

```
33 Если (!HasRecordedData() || !Resolve())
35   Завершает вызов без значения
39 Объявляет — UObject* ContainerOwnerObject = nullptr;
40 Если (UVariantObjectBinding* Parent = GetParent())
42   Если (UObject* OwnerActor = Parent->GetObject())
44     Вызывает OwnerActor->SetFlags(RF_Transactional)
45     Вызывает OwnerActor->Modify()
46     Записывает в ContainerOwnerObject значение OwnerActor
51 Объявляет — UObject* ContainerObject = nullptr;
52 Если (ParentContainerObject && ParentContainerObject->IsA(UActorComponent::StaticClass()))
54   Вызывает ParentContainerObject->SetFlags(RF_Transactional)
55   Вызывает ParentContainerObject->Modify()
56   Записывает в ContainerObject значение ParentContainerObject
59 Если (PropertySetter)
62   Вызывает ApplyViaFunctionSetter((UObject*)ParentContainerAddress)
64 Иначе
64   Если (FSoftObjectProperty* SoftProperty = CastField<FSoftObjectProperty>(GetProperty()))
67     Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
68     Объявляет — UObject* RecordedPtr = *((UObject**)RecordedData.GetData());
69     Вызывает SoftProperty->SetObjectPropertyValue(PropertyValuePtr, RecordedPtr)
72 Ветка препроцессора — #if WITH_EDITOR
73   Если (ContainerObject)
75     Вызывает ContainerObject->PostEditChange()
77   Если (ContainerOwnerObject && ContainerOwnerObject != ContainerObject)
79     Вызывает ContainerOwnerObject->PostEditChange()
82 Вызывает OnPropertyApplied.Broadcast()
```

<a id="sym-202933"></a>

## UPropertyValueSoftObject::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 85 · function

```
TArray<uint8> UPropertyValueSoftObject::GetDataFromResolvedObject() const
```

AST · строки 85–103

```
87 Объявляет — int32 PropertySizeBytes = GetValueSizeInBytes();
88 Объявляет — TArray<uint8> CurrentData;
89 Вызывает CurrentData.SetNumZeroed(PropertySizeBytes)
91 Если (!HasValidResolve())
93   Возвращает CurrentData
96 Если (FSoftObjectProperty* SoftProperty = CastField<FSoftObjectProperty>(GetProperty()))
98   Объявляет — UObject* CurrentObj = SoftProperty->GetObjectPropertyValue(PropertyValuePtr);
99   Вызывает FMemory::Memcpy(CurrentData.GetData(), (uint8*)&CurrentObj, PropertySizeBytes)
102 Возвращает CurrentData
```

<a id="sym-202934"></a>

## UPropertyValueSoftObject::ApplyViaFunctionSetter

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 105 · function

```
void UPropertyValueSoftObject::ApplyViaFunctionSetter(UObject * TargetObject)
```

AST · строки 105–221

```
109 Если (!TargetObject)
111   Вызывает UE_LOGF(LogVariantContent, Error, "Trying to apply via function setter with a nullptr target object! (UPropertyValue: %ls)", *GetFullDisplayString())
112   Завершает вызов без значения
114 Если (!PropertySetter)
116   Вызывает UE_LOGF(LogVariantContent, Error, "Trying to apply via function setter with a nullptr function setter! (UPropertyValue: %ls)", *GetFullDisplayString())
117   Завершает вызов без значения
120 Объявляет — FProperty* LastParameter = nullptr;
123 Цикл — for ( TFieldIterator<FProperty> It(PropertySetter); It && (It->PropertyFlags&(CPF_Parm|CPF_ReturnParm)) == CPF_Parm; ++It )
125   Записывает в LastParameter значение *It
129 Объявляет — uint8* Parms = (uint8*)FMemory_Alloca(PropertySetter->ParmsSize);
130 Вызывает FMemory::Memzero( Parms, PropertySetter->ParmsSize )
132 Цикл — for (TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
134   Объявляет — FProperty* LocalProp = *It;
135   Вызывает checkSlow(LocalProp)
136   Если (!LocalProp->HasAnyPropertyFlags(CPF_ZeroConstructor))
138     Вызывает LocalProp->InitializeValue_InContainer(Parms)
142 Объявляет — const uint32 ExportFlags = PPF_None;
143 Объявляет — int32 NumParamsEvaluated = 0;
144 Объявляет — bool bAppliedRecordedData = false;
146 Объявляет — FFieldClass* ThisValueClass = GetPropertyClass();
147 Объявляет — int32 ThisValueSize = GetValueSizeInBytes();
148 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
149 Объявляет — UObject* RecordedPtr = *((UObject**)RecordedData.GetData());
151 Цикл — for( TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm) && !It->HasAnyPropertyFlags(CPF_OutParm|CPF_ReturnParm); ++It, NumParamsEvaluated++ )
153   Объявляет — FProperty* PropertyParam = *It;
154   Вызывает checkSlow(PropertyParam)
157   Объявляет — FString* Defaults = PropertySetterParameterDefaults.Find(PropertyParam->GetName());
158   Если (Defaults)
160     Объявляет — const TCHAR* Result = PropertyParam->ImportText_Direct( **Defaults, PropertyParam->ContainerPtrToValuePtr<uint8>(Parms), NULL, ExportFlags );
161     Если (!Result)
163       Вызывает UE_LOGF(LogVariantContent, Error, "Failed at applying the default value for parameter '%ls' of PropertyValue '%ls'", *PropertyParam->GetName(), *GetFullDisplayString())
168   Если (!bAppliedRecordedData && PropertyParam->GetClass() == ThisValueClass)
170     Объявляет — bool bParamMatchesThisProperty = true;
172     Если (ThisValueClass->IsChildOf(FStructProperty::StaticClass()))
174       Объявляет — UScriptStruct* ThisStruct = GetStructPropertyStruct();
175       Объявляет — UScriptStruct* PropStruct = CastField<FStructProperty>(PropertyParam)->Struct;
177       Записывает в bParamMatchesThisProperty значение (ThisStruct == PropStruct)
180     Если (bParamMatchesThisProperty)
182       Объявляет — uint8* StartAddr = It->ContainerPtrToValuePtr<uint8>(Parms);
184       Если (FSoftObjectProperty* SoftPropertyParam = CastField<FSoftObjectProperty>(PropertyParam))
186         Вызывает SoftPropertyParam->SetObjectPropertyValue(StartAddr, RecordedPtr)
188       Иначе
190         Вызывает FMemory::Memcpy(StartAddr, RecordedData.GetData(), ThisValueSize)
193       Записывает в bAppliedRecordedData значение true
199 Если (PropertySetter->GetName() == TEXT("SetVisibility") && PropertySetter->ParmsSize == 2 && Parms)
201   Записывает в Parms[1] значение true
206 Если (bAppliedRecordedData)
208   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
209   Вызывает TargetObject->ProcessEvent(PropertySetter, Parms)
211 Иначе
213   Вызывает UE_LOGF(LogVariantContent, Error, "Did not find a parameter that could receive our value of class %ls", *GetPropertyClass()->GetName())
217 Цикл — for( TFieldIterator<FProperty> It(PropertySetter); It && It->HasAnyPropertyFlags(CPF_Parm); ++It )
219   Вызывает It->DestroyValue_InContainer(Parms)
```

<a id="sym-202935"></a>

## PropertyValueSoftImpl::UnFixupForPIE

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 230 · function

```
FSoftObjectPath PropertyValueSoftImpl::UnFixupForPIE(FSoftObjectPath & PIEPath,int32 PIEInstanceID)
```

AST · строки 230–240

```
232 Объявляет — FString Path = PIEPath.ToString();
233 Если (FPackageName::GetLongPackageAssetName(Path).StartsWith(PLAYWORLD_PACKAGE_PREFIX))
235   Объявляет — FString PIEPrefix = FString::Printf(TEXT("%s_%d_"), PLAYWORLD_PACKAGE_PREFIX, PIEInstanceID);
236   Записывает в Path значение Path.Replace(*PIEPrefix, TEXT(""), ESearchCase::CaseSensitive)
239 Возвращает FSoftObjectPath{Path}
```

<a id="sym-202936"></a>

## UPropertyValueSoftObject::IsRecordedDataCurrent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 243 · function

```
bool UPropertyValueSoftObject::IsRecordedDataCurrent()
```

AST · строки 243–283

```
245 Если (!Resolve())
247   Возвращает false
250 Если (!HasRecordedData())
252   Возвращает false
255 Объявляет — const TArray<uint8>& RecordedData = GetRecordedData();
256 Объявляет — TArray<uint8> CurrentData = GetDataFromResolvedObject();
258 Ветка препроцессора — #if WITH_EDITOR
262   Если (ULevelVariantSets* LVS = GetTypedOuter<ULevelVariantSets>())
264     Объявляет — int32 PIEInstanceID;
265     Объявляет — UWorld* World = LVS->GetWorldContext(PIEInstanceID);
267     Если (PIEInstanceID != INDEX_NONE)
269       Объявляет — UObject* RecordedObj = *((UObject**)RecordedData.GetData());
270       Объявляет — UObject* CurrentObj = *((UObject**)CurrentData.GetData());
272       Объявляет — FSoftObjectPath CurrentPath = CurrentObj;
273       Объявляет — FSoftObjectPath RecordedPath = RecordedObj;
276       Записывает в CurrentPath значение PropertyValueSoftImpl::UnFixupForPIE(CurrentPath, PIEInstanceID)
277       Возвращает CurrentPath == RecordedPath
282 Возвращает RecordedData == CurrentData
```

<a id="sym-202937"></a>

## UPropertyValueSoftObject::SetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/PropertyValueSoftObject.cpp, строка 285 · function

```
void UPropertyValueSoftObject::SetRecordedData(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset)
```

AST с фрагментами · строки 285–322

```
287 Если (NumBytes != sizeof(UObject*))
289   Вызывает UE_LOG(LogVariantContent, Log, TEXT("Attempting to set a UPropertyValueSoftObject with data that is %d bytes long, instead of %" SIZE_T_FMT "! It should receive just an object pointer, and not a full FSoftObjectPtr!"), NumBytes, sizeof(UObject*))
290   Завершает вызов без значения
293 Ветка препроцессора — #if WITH_EDITOR
294   Если (ULevelVariantSets* LVS = GetTypedOuter<ULevelVariantSets>())
296     Объявляет — int32 PIEInstanceID;
297     Объявляет — UWorld* World = LVS->GetWorldContext(PIEInstanceID);
299     Если (PIEInstanceID != INDEX_NONE)
303       Объявляет — UObject* NewObj = *((UObject**)NewDataBytes);
304       Объявляет — FSoftObjectPath Path = NewObj;
305       Записывает в Path значение PropertyValueSoftImpl::UnFixupForPIE(Path, PIEInstanceID)
309       Объявляет — UObject* EditorObj = Path.TryLoad();
310       Если (NewObj != nullptr && EditorObj == nullptr)
312         Вызывает UE_LOGF(LogVariantContent, Error, "Failed to record Actor '%ls' into property '%ls': The actor could not be found in the Editor world. Note that it is not possible to record references to temporary actors!", *NewObj->GetName(), *GetFullDisplayString())
315       Вызывает Super::SetRecordedData((uint8*)&EditorObj, NumBytes, Offset)
316       Завершает вызов без значения
321 Вызывает Super::SetRecordedData(NewDataBytes, NumBytes, Offset)
```

<a id="sym-202938"></a>

## SwitchActorImpl::DiscoverSelectedOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 10 · function

```
int32 SwitchActorImpl::DiscoverSelectedOption(const TArray<AActor * > & Actors)
```

AST · строки 10–34

```
12 Объявляет — int32 SingleVisibleChildIndex = INDEX_NONE;
13 Цикл — for (int32 Index = 0; Index < Actors.Num(); ++Index)
15   Объявляет — const AActor* Actor = Actors[Index];
16   Если (USceneComponent* ActorRoot = Actor->GetRootComponent())
18     Если (ActorRoot->IsVisible())
20       Если (SingleVisibleChildIndex == INDEX_NONE)
22         Записывает в SingleVisibleChildIndex значение Index
24       Иначе
26         Записывает в SingleVisibleChildIndex значение INDEX_NONE
27         Выходит из ближайшего цикла или switch — break;
33 Возвращает SingleVisibleChildIndex
```

<a id="sym-202939"></a>

## ASwitchActor::ASwitchActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 37 · function

```
ASwitchActor::ASwitchActor(const FObjectInitializer & Init)
```

AST · строки 37–44

```
38 Инициализирует — : Super(Init)
40 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
41 Вызывает SceneComponent->SetMobility(EComponentMobility::Static)
43 Записывает в RootComponent значение SceneComponent
```

<a id="sym-202940"></a>

## ASwitchActor::GetOptions

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 46 · function

```
TArray<AActor * > ASwitchActor::GetOptions() const
```

AST · строки 46–60

```
48 Объявляет — const bool bResetArray = false;
49 Объявляет — TArray<AActor*> Result;
50 Вызывает GetAttachedActors(Result, bResetArray)
54 Вызывает Algo::Sort(Result, [](const AActor* LHS, const AActor* RHS) { return LHS->GetName() < RHS->GetName(); })
59 Возвращает Result
```

<a id="sym-202941"></a>

## ASwitchActor::GetOptions::__anon979555a00102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 55 · function

```
ASwitchActor::GetOptions::__anon979555a00102(const AActor* LHS, const AActor* RHS)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Возвращает LHS->GetName() < RHS->GetName()
```

<a id="sym-202942"></a>

## ASwitchActor::GetSelectedOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 62 · function

```
int32 ASwitchActor::GetSelectedOption() const
```

AST · строки 62–65

```
64 Возвращает LastSelectedOption
```

<a id="sym-202943"></a>

## ASwitchActor::SelectOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 67 · function

```
void ASwitchActor::SelectOption(int32 OptionIndex)
```

AST · строки 67–103

```
69 Объявляет — TArray<AActor*> Actors = GetOptions();
71 Если (!Actors.IsValidIndex(OptionIndex))
73   Завершает вызов без значения
76 Вызывает Modify()
80 Объявляет — bool bOurVisibility = this->GetRootComponent()->GetVisibleFlag();
82 Цикл — for (int32 Index = 0; Index < Actors.Num(); ++Index)
84   Объявляет — AActor* Actor = Actors[Index];
85   Если (ASwitchActor* ChildSwitchActor = Cast<ASwitchActor>(Actor))
87     Вызывает ChildSwitchActor->SetVisibility(bOurVisibility && Index == OptionIndex)
89   Иначе
89     Если (Actor)
91       Если (USceneComponent* ActorRootComponent = Actor->GetRootComponent())
93         Вызывает ActorRootComponent->Modify()
95         Объявляет — const bool bPropagateToChildren = true;
96         Вызывает ActorRootComponent->SetVisibility(bOurVisibility && Index == OptionIndex, bPropagateToChildren)
101 Записывает в LastSelectedOption значение OptionIndex
102 Вызывает OnSwitchActorSwitch.Broadcast(OptionIndex)
```

<a id="sym-202944"></a>

## ASwitchActor::GetOnSwitchDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 105 · function

```
FOnSwitchActorSwitch & ASwitchActor::GetOnSwitchDelegate()
```

Границы Ctags · строки 105–108

```
107 Возвращает OnSwitchActorSwitch
```

<a id="sym-202945"></a>

## ASwitchActor::SetVisibility

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 110 · function

```
void ASwitchActor::SetVisibility(bool bVisible)
```

AST · строки 110–117

```
112 Вызывает Modify()
114 Объявляет — const bool bPropagateToChildren = true;
115 Вызывает this->GetRootComponent()->SetVisibility(bVisible, bPropagateToChildren)
116 Вызывает SelectOption(LastSelectedOption)
```

<a id="sym-202946"></a>

## ASwitchActor::PostLoad

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/SwitchActor.cpp, строка 119 · function

```
void ASwitchActor::PostLoad()
```

AST · строки 119–127

```
121 Вызывает Super::PostLoad()
123 Если (LastSelectedOption == INDEX_NONE)
125   Записывает в LastSelectedOption значение SwitchActorImpl::DiscoverSelectedOption(GetOptions())
```

<a id="sym-202947"></a>

## ThumbnailGeneratorImpl::RenderSceneToTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 31 · function

```
void ThumbnailGeneratorImpl::RenderSceneToTexture(FSceneInterface * Scene,const FVector & ViewOrigin,const FMatrix & ViewRotationMatrix,const FMatrix & ProjectionMatrix,FIntPoint TargetSize,float TargetGamma,TArray<FColor> & OutSamples)
```

AST · строки 31–77

```
40 Объявляет — UTextureRenderTarget2D* RenderTargetTexture = NewObject<UTextureRenderTarget2D>();
41 Вызывает RenderTargetTexture->AddToRoot()
42 Записывает в RenderTargetTexture->ClearColor значение FLinearColor::Transparent
43 Записывает в RenderTargetTexture->TargetGamma значение TargetGamma
44 Вызывает RenderTargetTexture->InitCustomFormat(TargetSize.X, TargetSize.Y, PF_B8G8R8A8, false)
46 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTargetTexture->GameThread_GetRenderTargetResource();
48 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(RenderTargetResource, Scene, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime::GetTimeSinceAppStart()) );
53 Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamily, /* GlobalResolutionFraction = */ 1.0f))
56 Объявляет — FSceneViewInitOptions ViewInitOptions;
57 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, TargetSize.X, TargetSize.Y))
58 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
59 Записывает в ViewInitOptions.ViewOrigin значение ViewOrigin
60 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
61 Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
63 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
64 Вызывает ViewFamily.Views.Add(NewView)
66 Объявляет — FCanvas Canvas(RenderTargetResource, NULL, FGameTime::GetTimeSinceAppStart(), Scene->GetFeatureLevel());
67 Вызывает Canvas.Clear(FLinearColor::Transparent)
68 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, &ViewFamily)
71 Вызывает OutSamples.SetNumUninitialized(TargetSize.X * TargetSize.Y)
72 Вызывает RenderTargetResource->ReadPixelsPtr(OutSamples.GetData(), FReadSurfaceDataFlags(), FIntRect(0, 0, TargetSize.X, TargetSize.Y))
73 Вызывает FlushRenderingCommands()
75 Вызывает RenderTargetTexture->RemoveFromRoot()
76 Записывает в RenderTargetTexture значение nullptr
```

<a id="sym-202948"></a>

## ThumbnailGeneratorImpl::IsPixelFormatResizeable

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 79 · function

```
bool ThumbnailGeneratorImpl::IsPixelFormatResizeable(EPixelFormat PixelFormat)
```

AST · строки 79–87

```
81 Возвращает PixelFormat == PF_A8R8G8B8 || PixelFormat == PF_R8G8B8A8 || PixelFormat == PF_B8G8R8A8 || PixelFormat == PF_R8G8B8A8_SNORM || PixelFormat == PF_R8G8B8A8_UINT
```

<a id="sym-202949"></a>

## ThumbnailGeneratorImpl::CreateTextureFromBulkData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 91 · function

```
UTexture2D * ThumbnailGeneratorImpl::CreateTextureFromBulkData(uint32 Width,uint32 Height,const void * Bytes,uint64 NumBytes,EPixelFormat PixelFormat,bool bSetSourceData=false)
```

AST с фрагментами · строки 91–134

```
93 Объявляет — UTexture2D* Texture = UTexture2D::CreateTransient(Width, Height, PixelFormat);
94 Если (Texture)
96   Ветка препроцессора — #if WITH_EDITOR
97     Если ( bSetSourceData && IsPixelFormatResizeable(PixelFormat) )
101       Вызывает Texture->Source.Init( Width, Height, /*NumSlices=*/ 1, /*NumMips=*/ 1, TSF_BGRA8 )
103       Объявляет — uint8* MipData = Texture->Source.LockMip( 0 );
104       Цикл — for ( uint32 Y = 0; Y < Height; Y++ )
106         Объявляет — uint64 Index = ( Height - 1 - Y ) * Width * sizeof( FColor );
107         Объявляет — uint8* DestPtr = &MipData[ Index ];
109         Вызывает FMemory::Memcpy( DestPtr, reinterpret_cast< const uint8* >( Bytes ) + Index, Width * sizeof( FColor ) )
111       Вызывает Texture->Source.UnlockMip( 0 )
113       Записывает в Texture->SRGB значение true
114       Записывает в Texture->CompressionSettings значение TC_EditorIcon
115       Записывает в Texture->MipGenSettings значение TMGS_FromTextureGroup
116       Записывает в Texture->DeferCompression значение true
117       Вызывает Texture->PostEditChange()
119     Фрагмент с неоднозначным синтаксисом — else
122   Объявляет — void* Data = Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
124   Вызывает FMemory::Memcpy(Data, Bytes, NumBytes)
126   Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
128   Вызывает Texture->GetPlatformData()->SetNumSlices(1)
129   Вызывает Texture->UpdateResource()
133 Возвращает Texture
```

<a id="sym-202950"></a>

## ThumbnailGenerator::GenerateThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 137 · function

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromTexture(UTexture2D * Texture)
```

AST · строки 137–226

```
139 Если ( !Texture )
141   Возвращает nullptr
145 Ветка препроцессора — #if WITH_EDITOR
146   Вызывает FTextureCompilingManager::Get().FinishCompilation( { Texture } )
148 Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
149 Вызывает Texture->WaitForStreaming()
151 Объявляет — int32 TargetWidth = Texture->GetSizeX();
152 Объявляет — int32 TargetHeight = Texture->GetSizeY();
154 Если (TargetWidth == 0 || TargetHeight == 0 || !Texture->GetResource())
156   Вызывает UE_LOGF(LogVariantContent, Error, "Failed create a thumbnail from texture '%ls'", *Texture->GetName())
157   Возвращает nullptr
160 Если (TargetWidth > VARIANT_MANAGER_THUMBNAIL_SIZE || TargetHeight > VARIANT_MANAGER_THUMBNAIL_SIZE)
162   Если (TargetWidth >= TargetHeight)
164     Записывает в TargetHeight значение (int)(VARIANT_MANAGER_THUMBNAIL_SIZE * TargetHeight / (float)TargetWidth)
165     Записывает в TargetWidth значение VARIANT_MANAGER_THUMBNAIL_SIZE
167   Иначе
169     Записывает в TargetWidth значение (int)(VARIANT_MANAGER_THUMBNAIL_SIZE * TargetWidth / (float)TargetHeight)
170     Записывает в TargetHeight значение VARIANT_MANAGER_THUMBNAIL_SIZE
174 Объявляет — UTextureRenderTarget2D* RenderTargetTexture = NewObject<UTextureRenderTarget2D>();
175 Вызывает RenderTargetTexture->AddToRoot()
176 Записывает в RenderTargetTexture->ClearColor значение FLinearColor::Transparent
177 Записывает в RenderTargetTexture->TargetGamma значение 0.f
178 Вызывает RenderTargetTexture->InitCustomFormat(TargetWidth, TargetHeight, PF_B8G8R8A8, false)
180 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTargetTexture->GameThread_GetRenderTargetResource();
182 Объявляет — const double Time = FApp::GetCurrentTime() - GStartTime;
183 Объявляет — FCanvas Canvas(RenderTargetResource, NULL, FGameTime::GetTimeSinceAppStart(), GWorld->Scene->GetFeatureLevel());
184 Вызывает Canvas.Clear(FLinearColor::Black)
186 Объявляет — const bool bAlphaBlend = false;
188 Вызывает Canvas.DrawTile( 0.0f, 0.0f, (float)TargetWidth, (float)TargetHeight, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White, Texture->GetResource(), bAlphaBlend)
200 Вызывает Canvas.Flush_GameThread()
203 Объявляет — TArray<FColor> CapturedImage;
204 Вызывает CapturedImage.SetNumUninitialized(TargetWidth * TargetHeight)
205 Вызывает RenderTargetResource->ReadPixelsPtr(CapturedImage.GetData(), FReadSurfaceDataFlags(), FIntRect(0, 0, TargetWidth, TargetHeight))
207 Вызывает RenderTargetTexture->RemoveFromRoot()
208 Записывает в RenderTargetTexture значение nullptr
210 Объявляет — const bool bSetSourceData = true;
211 Объявляет — UTexture2D* Thumbnail = ThumbnailGeneratorImpl::CreateTextureFromBulkData( TargetWidth, TargetHeight, (void*)CapturedImage.GetData(), CapturedImage.Num() * sizeof(FColor), PF_B8G8R8A8, bSetSourceData );
220 Если (Thumbnail == nullptr)
222   Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to generate thumbnail from texture '%ls'", *Texture->GetName())
225 Возвращает Thumbnail
```

<a id="sym-202951"></a>

## ThumbnailGenerator::GenerateThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 228 · function

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromFile(FString FilePath)
```

AST · строки 228–239

```
230 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*FilePath))
232   Если (UTexture2D* OriginalTexture = FImageUtils::ImportFileAsTexture2D(FilePath))
234     Возвращает GenerateThumbnailFromTexture(OriginalTexture)
238 Возвращает nullptr
```

<a id="sym-202952"></a>

## ThumbnailGenerator::GenerateThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 241 · function

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees,float MinZ,float Gamma)
```

AST · строки 241–286

```
243 Если (!WorldContextObject)
245   Возвращает nullptr
248 Объявляет — UWorld* World = WorldContextObject->GetWorld();
249 Если (!World)
251   Возвращает nullptr
254 Объявляет — FSceneInterface* Scene = World->Scene;
256 Объявляет — TArray<FColor> CapturedImage;
257 Вызывает CapturedImage.SetNumUninitialized(VARIANT_MANAGER_THUMBNAIL_SIZE * VARIANT_MANAGER_THUMBNAIL_SIZE)
259 Объявляет — FIntPoint Size{VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE};
261 Вызывает ThumbnailGeneratorImpl::RenderSceneToTexture( Scene, CameraTransform.GetTranslation(), FInverseRotationMatrix(CameraTransform.Rotator()) * FInverseRotationMatrix(FRotator(0, -90, 90)), FReversedZPerspectiveMatrix(FOVDegrees * 2, 1, 1, MinZ), Size, Gamma, CapturedImage)
270 Объявляет — const bool bSetSourceData = true;
271 Объявляет — UTexture2D* Thumbnail = ThumbnailGeneratorImpl::CreateTextureFromBulkData( VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, ( void* ) CapturedImage.GetData(), CapturedImage.Num() * sizeof( FColor ), PF_B8G8R8A8, bSetSourceData );
280 Если (Thumbnail == nullptr)
282   Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to resize texture thumbnail texture from camera!")
285 Возвращает Thumbnail
```

<a id="sym-202953"></a>

## ThumbnailGenerator::GenerateThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 288 · function

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromEditorViewport()
```

AST · строки 288–344

```
290 Ветка препроцессора — #if WITH_EDITOR
292   Если ( !GIsEditor || !GEditor )
294     Возвращает nullptr
297   Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
299   Если (!GCurrentLevelEditingViewportClient || !Viewport)
301     Возвращает nullptr
304   Объявляет — FLevelEditorViewportClient* OldViewportClient = GCurrentLevelEditingViewportClient;
306   Записывает в GCurrentLevelEditingViewportClient значение nullptr
307   Вызывает Viewport->Draw()
309   Объявляет — uint32 SrcWidth = Viewport->GetSizeXY().X;
310   Объявляет — uint32 SrcHeight = Viewport->GetSizeXY().Y;
311   Объявляет — TArray<FColor> OrigBitmap;
312   Если (!Viewport->ReadPixels(OrigBitmap) || OrigBitmap.Num() != SrcWidth * SrcHeight)
314     Возвращает nullptr
318   Объявляет — TArray<FColor> ScaledBitmap;
319   Вызывает FImageUtils::CropAndScaleImage(SrcWidth, SrcHeight, VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, OrigBitmap, ScaledBitmap)
322   Записывает в GCurrentLevelEditingViewportClient значение OldViewportClient
323   Вызывает Viewport->Draw()
325   Объявляет — const bool bSetSourceData = true;
326   Объявляет — UTexture2D* Thumbnail = ThumbnailGeneratorImpl::CreateTextureFromBulkData( VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, (void*)ScaledBitmap.GetData(), ScaledBitmap.Num() * sizeof(FColor), PF_B8G8R8A8, bSetSourceData );
335   Если (Thumbnail == nullptr)
337     Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to create thumbnail texture from viewport!")
340   Возвращает Thumbnail
341   Ветка препроцессора — #else
342     Возвращает nullptr
```

<a id="sym-202954"></a>

## ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/ThumbnailGenerator.cpp, строка 346 · function

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail(UObject * Object)
```

AST · строки 346–405

```
348 Ветка препроцессора — #if WITH_EDITOR
349   Если ( !Object || !GIsEditor || !GEditor )
351     Возвращает nullptr
355   Объявляет — FName ObjectName = *Object->GetFullName();
356   Объявляет — FThumbnailMap Map;
357   Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ObjectName}, Map)
359   Объявляет — FObjectThumbnail* OldThumbnail = Map.Find(ObjectName);
360   Если (OldThumbnail && !OldThumbnail->IsEmpty())
362     Объявляет — const TArray<uint8>& OldBytes = OldThumbnail->GetUncompressedImageData();
364     Объявляет — TArray<FColor> OldColors;
365     Вызывает OldColors.SetNumUninitialized(OldBytes.Num() / sizeof(FColor))
366     Вызывает FMemory::Memcpy(OldColors.GetData(), OldBytes.GetData(), OldBytes.Num())
369     Объявляет — int32 Width = OldThumbnail->GetImageWidth();
370     Объявляет — int32 Height = OldThumbnail->GetImageHeight();
371     Если (Width != VARIANT_MANAGER_THUMBNAIL_SIZE || Height != VARIANT_MANAGER_THUMBNAIL_SIZE)
373       Объявляет — TArray<FColor> ResizedColors;
374       Вызывает ResizedColors.SetNum(VARIANT_MANAGER_THUMBNAIL_SIZE * VARIANT_MANAGER_THUMBNAIL_SIZE)
376       Объявляет — const bool bLinearSpace = true;
377       Объявляет — const bool bForceOpaqueOutput = false;
378       Вызывает FImageUtils::ImageResize( Width, Height, OldColors, VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, ResizedColors, bLinearSpace, bForceOpaqueOutput )
380       Записывает в OldColors значение MoveTemp(ResizedColors)
383     Объявляет — FCreateTexture2DParameters Params;
384     Записывает в Params.bDeferCompression значение true
386     Объявляет — const bool bSetSourceData = true;
387     Объявляет — UTexture2D* Thumbnail = ThumbnailGeneratorImpl::CreateTextureFromBulkData( VARIANT_MANAGER_THUMBNAIL_SIZE, VARIANT_MANAGER_THUMBNAIL_SIZE, (void*)OldColors.GetData(), OldColors.Num() * sizeof(FColor), PF_B8G8R8A8, bSetSourceData );
396     Если (Thumbnail == nullptr)
398       Вызывает UE_LOGF(LogVariantContent, Warning, "Failed to create thumbnail texture from object '%ls'!", *Object->GetName())
401     Возвращает Thumbnail
404 Возвращает nullptr
```

<a id="sym-202955"></a>

## FVariantImpl::IsValidDependencyRecursive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 26 · function

```
bool FVariantImpl::IsValidDependencyRecursive(const UVariant * This,const UVariant * Other,TSet<const UVariant * > & ParentStack)
```

AST · строки 26–54

```
28 Если (!Other || Other == This || ParentStack.Contains(Other))
30   Возвращает false
33 Вызывает ParentStack.Add(Other)
35 Перебор — for (const FVariantDependency& Dependency : Other->Dependencies)
37   Объявляет — const UVariant* OtherDependency = Dependency.Variant.Get();
38   Если ( OtherDependency == nullptr )
42     Переходит к следующей итерации — continue;
45   Если (!FVariantImpl::IsValidDependencyRecursive(This, OtherDependency, ParentStack))
47     Возвращает false
51 Вызывает ParentStack.Remove(Other)
53 Возвращает true
```

<a id="sym-202956"></a>

## UVariant::UVariant

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 57 · function

```
UVariant::UVariant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–64

```
58 Инициализирует — : Super(ObjectInitializer)
60 Записывает в DisplayText значение FText::FromString(TEXT("Variant"))
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в bTriedRestoringOldThumbnail значение false
```

<a id="sym-202957"></a>

## UVariant::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 66 · function

```
UVariantSet * UVariant::GetParent()
```

AST · строки 66–69

```
68 Возвращает Cast<UVariantSet>(GetOuter())
```

<a id="sym-202958"></a>

## UVariant::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 71 · function

```
void UVariant::Serialize(FArchive & Ar)
```

AST · строки 71–94

```
73 Вызывает Super::Serialize(Ar)
75 Вызывает Ar.UsingCustomVersion(FVariantManagerObjectVersion::GUID)
76 Объявляет — int32 CustomVersion = Ar.CustomVer(FVariantManagerObjectVersion::GUID);
78 Если (CustomVersion < FVariantManagerObjectVersion::CategoryFlagsAndManualDisplayText)
81   Если (Ar.IsLoading())
83     Если (!DisplayText_DEPRECATED.IsEmpty())
85       Записывает в DisplayText значение DisplayText_DEPRECATED
86       Записывает в DisplayText_DEPRECATED значение FText()
90 Иначе
92   Операция — Ar << DisplayText
```

<a id="sym-202959"></a>

## UVariant::SetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 96 · function

```
void UVariant::SetDisplayText(const FText & NewDisplayText)
```

AST · строки 96–101

```
98 Вызывает Modify()
100 Записывает в DisplayText значение NewDisplayText
```

<a id="sym-202960"></a>

## UVariant::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 103 · function

```
FText UVariant::GetDisplayText() const
```

AST · строки 103–106

```
105 Возвращает DisplayText
```

<a id="sym-202961"></a>

## UVariant::AddBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 108 · function

```
void UVariant::AddBindings(const TArray<UVariantObjectBinding * > & NewBindings,int32 Index)
```

AST · строки 108–189

```
110 Вызывает Modify()
112 Если (Index == INDEX_NONE)
114   Записывает в Index значение ObjectBindings.Num()
118 Вызывает ObjectBindings.Insert(NewBindings, Index)
120 Объявляет — bool bIsMoveOperation = false;
121 Объявляет — TSet<UVariant*> ParentsModified;
122 Перебор — for (UVariantObjectBinding* NewBinding : NewBindings)
124   Если (NewBinding == nullptr)
126     Переходит к следующей итерации — continue;
129   Объявляет — UVariant* OldParent = NewBinding->GetParent();
131   Если (OldParent)
133     Если (OldParent != this)
135       Если (!ParentsModified.Contains(OldParent))
137         Вызывает OldParent->Modify()
138         Вызывает ParentsModified.Add(OldParent)
140       Вызывает OldParent->ObjectBindings.RemoveSingle(NewBinding)
142     Иначе
144       Записывает в bIsMoveOperation значение true
148   Вызывает NewBinding->Modify()
149   Вызывает NewBinding->Rename(nullptr, this, REN_DontCreateRedirectors)
153 Если (!bIsMoveOperation)
155   Завершает вызов без значения
158 Объявляет — TSet<FString> NewBindingPaths = TSet<FString>();
159 Перебор — for (UVariantObjectBinding* NewBinding : NewBindings)
161   Вызывает NewBindingPaths.Add(NewBinding->GetObjectPath())
165 Цикл — for (int32 SweepIndex = Index-1; SweepIndex >= 0; SweepIndex--)
167   Если (NewBindingPaths.Contains(ObjectBindings[SweepIndex]->GetObjectPath()))
169     Записывает в ObjectBindings[SweepIndex] значение nullptr
173 Цикл — for (int32 SweepIndex = Index + NewBindings.Num(); SweepIndex < ObjectBindings.Num(); SweepIndex++)
175   Если (NewBindingPaths.Contains(ObjectBindings[SweepIndex]->GetObjectPath()))
177     Записывает в ObjectBindings[SweepIndex] значение nullptr
182 Цикл — for (int32 IterIndex = ObjectBindings.Num() - 1; IterIndex >= 0; IterIndex--)
184   Если (ObjectBindings[IterIndex] == nullptr)
186     Вызывает ObjectBindings.RemoveAt(IterIndex)
```

<a id="sym-202962"></a>

## UVariant::GetBindingIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 191 · function

```
int32 UVariant::GetBindingIndex(UVariantObjectBinding * Binding)
```

AST · строки 191–199

```
193 Если (Binding == nullptr)
195   Возвращает INDEX_NONE
198 Возвращает ObjectBindings.Find(Binding)
```

<a id="sym-202963"></a>

## UVariant::GetBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 201 · function

```
const TArray<UVariantObjectBinding * > & UVariant::GetBindings() const
```

Границы Ctags · строки 201–204

```
203 Возвращает ObjectBindings
```

<a id="sym-202964"></a>

## UVariant::RemoveBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 206 · function

```
void UVariant::RemoveBindings(const TArray<UVariantObjectBinding * > & Bindings)
```

AST · строки 206–214

```
208 Вызывает Modify()
210 Перебор — for (UVariantObjectBinding* Binding : Bindings)
212   Вызывает ObjectBindings.RemoveSingle(Binding)
```

<a id="sym-202965"></a>

## UVariant::GetNumActors

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 216 · function

```
int32 UVariant::GetNumActors()
```

Возвращает результат ObjectBindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ObjectBindings.Num()
```

<a id="sym-202966"></a>

## UVariant::GetActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 221 · function

```
AActor * UVariant::GetActor(int32 ActorIndex)
```

AST · строки 221–234

```
223 Если (ObjectBindings.IsValidIndex(ActorIndex))
225   Объявляет — UVariantObjectBinding* Binding = ObjectBindings[ActorIndex];
226   Объявляет — UObject* Obj = Binding->GetObject();
227   Если (AActor* Actor = Cast<AActor>(Obj))
229     Возвращает Actor
233 Возвращает nullptr
```

<a id="sym-202967"></a>

## UVariant::GetBindingByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 236 · function

```
UVariantObjectBinding * UVariant::GetBindingByName(const FString & ActorName)
```

AST · строки 236–250

```
238 Объявляет — TObjectPtr<UVariantObjectBinding>* FoundBindingPtr = ObjectBindings.FindByPredicate([&ActorName](const UVariantObjectBinding* Binding) { UObject* ThisActor = Binding->GetObject(); return ThisActor && ThisActor->GetName() == ActorName; });
244 Если (FoundBindingPtr)
246   Возвращает *FoundBindingPtr
249 Возвращает nullptr
```

<a id="sym-202968"></a>

## UVariant::GetBindingByName::__anondfc926aa0102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 239 · function

```
UVariant::GetBindingByName::__anondfc926aa0102(const UVariantObjectBinding* Binding)
```

Лямбда AST · строки 239–242

```
238 Захват лямбды — [&ActorName]
240 Объявляет — UObject* ThisActor = Binding->GetObject();
241 Возвращает ThisActor && ThisActor->GetName() == ActorName
```

<a id="sym-202969"></a>

## UVariant::SwitchOn

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 252 · function

```
void UVariant::SwitchOn()
```

AST · строки 252–281

```
254 Если (GetPackage() == GetTransientPackage())
256   Завершает вызов без значения
259 Перебор — for ( const FVariantDependency& Dependency : Dependencies )
261   Если ( !Dependency.bEnabled )
263     Переходит к следующей итерации — continue;
266   Если ( UVariant* Variant = Dependency.Variant.Get() )
268     Вызывает Variant->SwitchOn()
272 Перебор — for (UVariantObjectBinding* Binding : ObjectBindings)
274   Перебор — for (UPropertyValue* PropCapture : Binding->GetCapturedProperties())
276     Вызывает PropCapture->ApplyDataToResolvedObject()
279   Вызывает Binding->ExecuteAllTargetFunctions()
```

<a id="sym-202970"></a>

## UVariant::IsActive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 283 · function

```
bool UVariant::IsActive()
```

AST · строки 283–302

```
285 Если (ObjectBindings.Num() == 0)
287   Возвращает false
290 Перебор — for (UVariantObjectBinding* Binding : ObjectBindings)
292   Перебор — for (UPropertyValue* PropCapture : Binding->GetCapturedProperties())
294     Если (!PropCapture->IsRecordedDataCurrent())
296       Возвращает false
301 Возвращает true
```

<a id="sym-202971"></a>

## UVariant::SetThumbnailFromObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 304 · function

```
void UVariant::SetThumbnailFromObject(UObject * ObjectThumbnail)
```

AST · строки 304–317

```
306 Если (ObjectThumbnail == nullptr)
308   Вызывает SetThumbnailInternal(nullptr)
310 Иначе
312   Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail(ObjectThumbnail))
314     Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-202972"></a>

## UVariant::SetThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 319 · function

```
void UVariant::SetThumbnailFromTexture(UTexture2D * Texture)
```

AST · строки 319–332

```
321 Если (Texture == nullptr)
323   Вызывает SetThumbnailInternal(nullptr)
325 Иначе
327   Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromTexture(Texture))
329     Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-202973"></a>

## UVariant::SetThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 334 · function

```
void UVariant::SetThumbnailFromFile(FString FilePath)
```

AST · строки 334–340

```
336 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromFile(FilePath))
338   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-202974"></a>

## UVariant::SetThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 342 · function

```
void UVariant::SetThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees,float MinZ,float Gamma)
```

AST · строки 342–348

```
344 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromCamera(WorldContextObject, CameraTransform, FOVDegrees, MinZ, Gamma))
346   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-202975"></a>

## UVariant::SetThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 350 · function

```
void UVariant::SetThumbnailFromEditorViewport()
```

AST · строки 350–356

```
352 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromEditorViewport())
354   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-202976"></a>

## UVariant::GetThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 358 · function

```
UTexture2D * UVariant::GetThumbnail()
```

AST · строки 358–369

```
360 Ветка препроцессора — #if WITH_EDITOR
361   Если (Thumbnail == nullptr && !bTriedRestoringOldThumbnail)
363     Записывает в Thumbnail значение ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail(this)
364     Записывает в bTriedRestoringOldThumbnail значение true
368 Возвращает Thumbnail
```

<a id="sym-202977"></a>

## UVariant::SetThumbnailInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 371 · function

```
void UVariant::SetThumbnailInternal(UTexture2D * NewThumbnail)
```

AST · строки 371–384

```
373 Вызывает Modify()
374 Записывает в Thumbnail значение NewThumbnail
376 Если (NewThumbnail)
379   Вызывает NewThumbnail->Rename(nullptr, this)
380   Вызывает NewThumbnail->ClearFlags( RF_Transient | RF_Standalone )
383 Вызывает UVariant::OnThumbnailUpdated.Broadcast(this)
```

<a id="sym-202978"></a>

## UVariant::GetDependents

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 386 · function

```
TArray<UVariant * > UVariant::GetDependents(ULevelVariantSets * LevelVariantSets,bool bOnlyEnabledDependencies)
```

AST · строки 386–420

```
388 Объявляет — TArray<UVariant*> Result;
389 Если ( !LevelVariantSets )
391   Возвращает Result
394 Перебор — for ( UVariantSet* VariantSet : LevelVariantSets->GetVariantSets() )
396   Если ( !VariantSet )
398     Переходит к следующей итерации — continue;
401   Перебор — for ( UVariant* Variant : VariantSet->GetVariants() )
403     Если ( !Variant )
405       Переходит к следующей итерации — continue;
408     Перебор — for ( FVariantDependency& Dependency : Variant->Dependencies )
410       Объявляет — UVariant* TargetVariant = Dependency.Variant.Get();
411       Если ( (Dependency.bEnabled || !bOnlyEnabledDependencies) && TargetVariant == this )
413         Вызывает Result.Add(Variant)
419 Возвращает Result
```

<a id="sym-202979"></a>

## UVariant::IsValidDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 422 · function

```
bool UVariant::IsValidDependency(const UVariant * Other) const
```

AST · строки 422–426

```
424 Объявляет — TSet<const UVariant*> ParentStack;
425 Возвращает FVariantImpl::IsValidDependencyRecursive(this, Other, ParentStack)
```

<a id="sym-202980"></a>

## UVariant::AddDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 428 · function

```
int32 UVariant::AddDependency(FVariantDependency & Dependency)
```

AST · строки 428–441

```
430 Объявляет — UVariant* Variant = Dependency.Variant.Get();
431 Если (Variant && !IsValidDependency(Variant))
433   Вызывает UE_LOGF(LogVariantContent, Error, "Cannot add variant '%ls' as a dependency of '%ls'! Cycles were detected!", *Variant->GetDisplayText().ToString(), *GetDisplayText().ToString())
434   Возвращает INDEX_NONE
437 Вызывает Modify()
438 Объявляет — int32 NewIndex = Dependencies.Add(Dependency);
439 Вызывает UVariant::OnDependenciesUpdated.Broadcast(this)
440 Возвращает NewIndex
```

<a id="sym-202981"></a>

## UVariant::GetDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 443 · function

```
FVariantDependency & UVariant::GetDependency(int32 Index)
```

Возвращает результат индексирования Dependencies значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Dependencies.

Границы Ctags · строки 443–446

```
445 Возвращает Dependencies[Index]
```

<a id="sym-202982"></a>

## UVariant::SetDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 448 · function

```
void UVariant::SetDependency(int32 Index,FVariantDependency & Dependency)
```

AST · строки 448–469

```
450 Если (Dependencies.IsValidIndex(Index))
452   Объявляет — UVariant* Variant = Dependency.Variant.Get();
453   Если (Variant && !IsValidDependency(Variant))
455     Вызывает UE_LOGF(LogVariantContent, Error, "Cannot set variant '%ls' as a dependency of '%ls'! Cycles were detected!", *Variant->GetDisplayText().ToString(), *GetDisplayText().ToString())
458     Завершает вызов без значения
461   Вызывает Modify()
462   Записывает в Dependencies[Index] значение Dependency
463   Вызывает UVariant::OnDependenciesUpdated.Broadcast(this)
465 Иначе
467   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid dependency index '%d'! Note: Variant '%ls' has '%d' dependencies", Index, *GetDisplayText().ToString(), GetNumDependencies())
```

<a id="sym-202983"></a>

## UVariant::DeleteDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 471 · function

```
void UVariant::DeleteDependency(int32 Index)
```

AST · строки 471–483

```
473 Если (Dependencies.IsValidIndex(Index))
475   Вызывает Modify()
476   Вызывает Dependencies.RemoveAt(Index)
477   Вызывает UVariant::OnDependenciesUpdated.Broadcast(this)
479 Иначе
481   Вызывает UE_LOGF(LogVariantContent, Error, "Invalid dependency index '%d'! Note: Variant '%ls' has '%d' dependencies", Index, *GetDisplayText().ToString(), GetNumDependencies())
```

<a id="sym-202984"></a>

## UVariant::GetNumDependencies

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/Variant.cpp, строка 485 · function

```
int32 UVariant::GetNumDependencies()
```

Возвращает результат Dependencies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает Dependencies.Num()
```

<a id="sym-202985"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantManagerContentLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVariantContent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-202986"></a>

## FVariantManagerContentModule::StartupModule

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantManagerContentModule.cpp, строка 12 · function

```
void FVariantManagerContentModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-202987"></a>

## FVariantManagerContentModule::ShutdownModule

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantManagerContentModule.cpp, строка 16 · function

```
void FVariantManagerContentModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-202988"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantManagerContentModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FVariantManagerContentModule,VariantManagerContent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-202989"></a>

## FVariantManagerObjectVersion::FVariantManagerObjectVersion

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantManagerObjectVersion.h, строка 34 · function

```
FVariantManagerObjectVersion::FVariantManagerObjectVersion()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-202990"></a>

## UVariantObjectBinding::UVariantObjectBinding

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 24 · function

```
UVariantObjectBinding::UVariantObjectBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-202991"></a>

## UVariantObjectBinding::SetObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 29 · function

```
void UVariantObjectBinding::SetObject(UObject * InObject)
```

AST с фрагментами · строки 29–37

```
31 Вызывает Modify()
33 Записывает в ObjectPtr значение InObject
34 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LazyObjectPtr_DEPRECATED = InObject;
36 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-202992"></a>

## UVariantObjectBinding::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 39 · function

```
UVariant * UVariantObjectBinding::GetParent()
```

AST · строки 39–42

```
41 Возвращает Cast<UVariant>(GetOuter())
```

<a id="sym-202993"></a>

## UVariantObjectBinding::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 44 · function

```
void UVariantObjectBinding::Serialize(FArchive & Ar)
```

AST · строки 44–70

```
46 Вызывает Super::Serialize(Ar)
48 Вызывает Ar.UsingCustomVersion(FVariantManagerObjectVersion::GUID)
49 Объявляет — int32 CustomVersion = Ar.CustomVer(FVariantManagerObjectVersion::GUID);
51 Если (Ar.IsLoading())
53   Если (CustomVersion < FVariantManagerObjectVersion::StoreDisplayOrder)
55     Ветка препроцессора — #if WITH_EDITORONLY_DATA
58       Объявляет — uint32 DisplayOrder = 0;
59       Перебор — for (UPropertyValue* Property : CapturedProperties)
61         Вызывает Property->SetDisplayOrder(++DisplayOrder)
63       Перебор — for (FFunctionCaller& FunctionCaller : FunctionCallers)
65         Вызывает FunctionCaller.SetDisplayOrder(++DisplayOrder)
```

<a id="sym-202994"></a>

## UVariantObjectBinding::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 72 · function

```
FText UVariantObjectBinding::GetDisplayText() const
```

AST · строки 72–92

```
74 Объявляет — AActor* Actor = Cast<AActor>(GetObject());
75 Если (Actor)
77   Ветка препроцессора — #if WITH_EDITOR
78     Объявляет — const FString& Label = Actor->GetActorLabel();
79     Ветка препроцессора — #else
80       Объявляет — const FString& Label = Actor->GetName();
82   Записывает в CachedActorLabel значение Label
83   Возвращает FText::FromString(Label)
86 Если (!CachedActorLabel.IsEmpty())
88   Возвращает FText::FromString(CachedActorLabel)
91 Возвращает FText::FromString(TEXT("<Unloaded binding>"))
```

<a id="sym-202995"></a>

## UVariantObjectBinding::GetObjectPath

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 94 · function

```
FString UVariantObjectBinding::GetObjectPath() const
```

Возвращает результат ObjectPtr.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает ObjectPtr.ToString()
```

<a id="sym-202996"></a>

## UVariantObjectBinding::GetObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 99 · function

```
UObject * UVariantObjectBinding::GetObject() const
```

AST с фрагментами · строки 99–167

```
101 Если (ObjectPtr.IsValid())
103   Объявляет — FSoftObjectPath TempPtr = ObjectPtr;
121   Ветка препроцессора — #if WITH_EDITOR
122     Объявляет — ULevelVariantSets* LVS = GetTypedOuter<ULevelVariantSets>();
123     Если (LVS)
125       Объявляет — int32 PIEInstanceID;
126       Объявляет — UWorld* World = LVS->GetWorldContext(PIEInstanceID);
128       Если (PIEInstanceID != INDEX_NONE)
130         Вызывает TempPtr.FixupForPIE(PIEInstanceID)
135   Объявляет — UObject* Obj = TempPtr.ResolveObject();
136   Если (IsValid(Obj) && !Obj->IsUnreachable())
138     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LazyObjectPtr_DEPRECATED = Obj;
140     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Obj;
152   Иначе
154     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UObject* LazyObject = LazyObjectPtr_DEPRECATED.Get();
156     Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
166 Возвращает nullptr
```

<a id="sym-202997"></a>

## UVariantObjectBinding::AddCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 169 · function

```
void UVariantObjectBinding::AddCapturedProperties(const TArray<UPropertyValue * > & NewProperties)
```

AST · строки 169–212

```
171 Вызывает Modify()
173 Объявляет — TSet<FString> ExistingProperties;
174 Перебор — for (UPropertyValue* Prop : CapturedProperties)
176   Вызывает ExistingProperties.Add(Prop->GetFullDisplayString())
179 Ветка препроцессора — #if WITH_EDITORONLY_DATA
180   Объявляет — uint32 MaxDisplayOrder = 0;
181   Перебор — for (UPropertyValue* NewProp : CapturedProperties)
183     Записывает в MaxDisplayOrder значение FMath::Max(MaxDisplayOrder, NewProp->GetDisplayOrder())
187 Объявляет — bool bIsMoveOperation = false;
188 Объявляет — TSet<UVariantObjectBinding*> ParentsModified;
189 Перебор — for (UPropertyValue* NewProp : NewProperties)
191   Если (NewProp == nullptr)
193     Переходит к следующей итерации — continue;
196   Если (ExistingProperties.Contains(NewProp->GetFullDisplayString()))
198     Переходит к следующей итерации — continue;
201   Вызывает NewProp->Modify()
202   Вызывает NewProp->Rename(nullptr, this, REN_DontCreateRedirectors)
204   Вызывает CapturedProperties.Add(NewProp)
206   Ветка препроцессора — #if WITH_EDITORONLY_DATA
207     Вызывает NewProp->SetDisplayOrder(++MaxDisplayOrder)
211 Вызывает SortCapturedProperties()
```

<a id="sym-202998"></a>

## UVariantObjectBinding::GetCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 214 · function

```
const TArray<UPropertyValue * > & UVariantObjectBinding::GetCapturedProperties() const
```

Границы Ctags · строки 214–217

```
216 Возвращает CapturedProperties
```

<a id="sym-202999"></a>

## UVariantObjectBinding::RemoveCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 219 · function

```
void UVariantObjectBinding::RemoveCapturedProperties(const TArray<UPropertyValue * > & Properties)
```

AST · строки 219–229

```
221 Вызывает Modify()
223 Перебор — for (UPropertyValue* Prop : Properties)
225   Вызывает CapturedProperties.RemoveSingle(Prop)
228 Вызывает SortCapturedProperties()
```

<a id="sym-203000"></a>

## UVariantObjectBinding::SortCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 231 · function

```
void UVariantObjectBinding::SortCapturedProperties()
```

AST · строки 231–247

```
233 Ветка препроцессора — #if WITH_EDITORONLY_DATA
234   Вызывает CapturedProperties.Sort([](const UPropertyValue& A, const UPropertyValue& B) { uint32 OrderA = A.GetDisplayOrder(); uint32 OrderB = B.GetDisplayOrder(); if (OrderA == OrderB) { return A.GetFullDisplayString() < B.GetFullDisplayString(); } return OrderA < OrderB; })
```

